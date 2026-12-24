/**
 * The building site that the camera has come to with a truck, at its true size: a house slab as they are cast on the clay
 * of San Antonio, stiffened by beams in trenches and tensioned after it has set. There are forms on stakes, a sheet of
 * plastic, cables in blue sheaths both ways, pipes that stand up out of it, a trailer pump with its hose and the crew.
 *
 * Where the slab lies, how large it is and how much of it is placed are the engine's. What stands round it is ours.
 *
 * Metres. The slab's middle is over the origin on the ground, and the trucks come from +z. It is placed from the far end.
 */
import * as THREE from "three";
import type { Stand } from "../../models/building-size";
import { alu, timber } from "../../models/building-forms";
import { box, cyl, mats, node, paint, rng, v3 } from "../../models/kit";
import { HOSE_RADIUS, linePumpInSteps, OUTLET } from "../../models/line-pump";
import { NEAR, welding } from "../../models/pump-parts";
import { type Crew, crewInSteps } from "../../models/standing-crew";
import { NOISE } from "./fleet-walls";
import { clamp, mix, smooth } from "./stage";

/** Middle of the pump's hopper and of a truck that pours into it, metres from the near edge of the slab. */
export const PUMP_AT = 6.2;
export const TRUCK_AT = PUMP_AT + 7.25;
/** Middle of the bin that trucks wash out into, under the chute of one that stands beside the pump. */
const WASH_AT = 4.7;
/** How the chute hangs over the hopper. */
export const CHUTE_AT = { slope: (14 * Math.PI) / 180, fold: 1, extensions: 0, swing: 0 } as const;

/** Heights over the ground: the filled pad, the plastic on it, the cables on their chairs, and the slab's surface. */
const [PAD, PLASTIC, CABLE, TOP] = [0.24, 0.45, 0.505, 0.555];
/** Four inches of slab, and what the beams hold below it, come to the 150 mm that the volume is spread over. */
const BEAM = { every: 4.2, wide: 0.26, deep: 0.38 } as const;
/** Behind its own edge by these distances, m, the concrete is worked out: crowded where it slopes. */
const BACK = [-0.62, -0.5, -0.38, -0.26, -0.13, 0, 0.16, 0.36, 0.6, 0.9, 1.3, 1.8, 2.5, 3.6, 5.5, 9, 15, 24, 60];

export interface SiteWorks {
  readonly group: THREE.Group;
  /** `share` of the slab is placed. `pouring` when a truck lets out its load, `idle` when the crew waits for one, `over` when nothing more comes. */
  show(site: number, slab: readonly [wide: number, long: number], share: number, now: "pouring" | "idle" | "before" | "over"): void;
  /** Moves the crew on by `s` seconds. */
  step(s: number): void;
}

/** Smooth noise from 0 to 1 over a line. */
const wave = (x: number, seed: number) => {
  const h = (i: number) => {
    const v = Math.sin(i * 127.1 + seed * 311.7) * 43758.5453;
    return v - Math.floor(v);
  };
  const i = Math.floor(x);
  return mix(h(i), h(i + 1), smooth(x - i));
};

/** Ground that has been filled and rolled, and the concrete by how long ago it came. */
function grounds() {
  const soil = new THREE.MeshStandardMaterial({ color: "#a39478", roughness: 0.96 });
  soil.onBeforeCompile = (s) => {
    s.vertexShader = s.vertexShader.replace("#include <common>", "#include <common>\nvarying vec3 vOwn;").replace("#include <begin_vertex>", "#include <begin_vertex>\nvOwn = position;");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", `#include <common>\nvarying vec3 vOwn;\n${NOISE}`)
      .replace("#include <color_fragment>", "#include <color_fragment>\n  diffuseColor.rgb *= (0.78 + 0.26 * noise(vOwn.xz * 0.9 + vOwn.y) + 0.16 * noise(vOwn.xz * 6.0)) * (0.92 + 0.16 * noise(vOwn.xz * 27.0));");
  };
  const uDry = { value: 0 };
  const wet = new THREE.MeshStandardMaterial({ color: "#8d897f", roughness: 0.6 });
  wet.onBeforeCompile = (s) => {
    s.uniforms.uDry = uDry;
    s.vertexShader = s.vertexShader.replace("#include <common>", "#include <common>\nattribute float back; varying vec3 vOwn;").replace("#include <begin_vertex>", "#include <begin_vertex>\nvOwn = vec3(position.x, back, position.z);");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", `#include <common>\nvarying vec3 vOwn; uniform float uDry;\n${NOISE}`)
      .replace(
        "#include <color_fragment>",
        `#include <color_fragment>
  float raw = 1.0 - smoothstep(1.0, 1.9, vOwn.y), old = max(uDry, smoothstep(5.0, 22.0, vOwn.y));
  float stones = noise(vOwn.xz * 21.0) * 0.6 + noise(vOwn.xz * 47.0) * 0.4;
  // Passes of the float, each as wide as its blade.
  float pass = 0.5 + 0.5 * cos(vOwn.z * 5.15 + 0.6 * noise(vOwn.xz * 0.5));
  float cloud = noise(vOwn.xz * 0.45) * 0.6 + noise(vOwn.xz * 1.7) * 0.4;
  diffuseColor.rgb *= mix(0.74 + 0.10 * cloud + 0.05 * pass * (1.0 - old), 0.60 + 0.42 * stones, raw);
  diffuseColor.rgb *= mix(1.0, 1.42 + 0.16 * cloud, old * smoothstep(0.35 - 0.3 * uDry, 0.8, cloud + old * 0.45));`,
      )
      // Water comes up behind the float and stands in thin sheets until the air has taken it.
      .replace("#include <roughnessmap_fragment>", "#include <roughnessmap_fragment>\n  roughnessFactor = mix(mix(0.62, 0.26, smoothstep(0.45, 0.7, cloud) * (1.0 - raw)), 0.9, old);");
  };
  return { soil, wet, uDry };
}

/** A hose through points that move, as one mesh. */
function hose(material: THREE.Material, radius: number, rings: number, round: number) {
  const g = new THREE.BufferGeometry();
  const [pos, nrm] = [new Float32Array((rings + 1) * (round + 1) * 3), new Float32Array((rings + 1) * (round + 1) * 3)];
  g.setAttribute("position", new THREE.BufferAttribute(pos, 3).setUsage(THREE.DynamicDrawUsage));
  g.setAttribute("normal", new THREE.BufferAttribute(nrm, 3).setUsage(THREE.DynamicDrawUsage));
  const index: number[] = [];
  for (let i = 0; i < rings; i++) for (let k = 0; k < round; k++) {
    const a = i * (round + 1) + k;
    index.push(a, a + round + 1, a + 1, a + 1, a + round + 1, a + round + 2);
  }
  g.setIndex(index);
  const mesh = new THREE.Mesh(g, material);
  mesh.frustumCulled = false;
  const curve = new THREE.CatmullRomCurve3([], false, "centripetal");
  const [at, next, along, side, up] = [v3(), v3(), v3(), v3(), v3()];
  return {
    mesh,
    lay(points: THREE.Vector3[]) {
      curve.points = points;
      side.set(1, 0, 0);
      curve.getPoint(0, at);
      for (let i = 0; i <= rings; i++) {
        if (i < rings) along.subVectors(curve.getPoint((i + 1) / rings, next), at).normalize();
        // The frame is carried along, so that it never turns over where the hose stands up.
        side.addScaledVector(along, -side.dot(along)).normalize();
        up.crossVectors(along, side);
        for (let k = 0; k <= round; k++) {
          const t = (k / round) * Math.PI * 2;
          const o = (i * (round + 1) + k) * 3;
          for (const [q, v] of [[0, "x"], [1, "y"], [2, "z"]] as const) {
            nrm[o + q] = side[v] * Math.cos(t) - up[v] * Math.sin(t);
            pos[o + q] = at[v] + nrm[o + q]! * radius;
          }
        }
        at.copy(next);
      }
      g.getAttribute("position").needsUpdate = g.getAttribute("normal").needsUpdate = true;
    },
  };
}

export function* siteInSteps(light: boolean): Generator<void, SiteWorks> {
  const group = new THREE.Group();
  const { soil, wet, uDry } = grounds();
  const [wood, blue, pvc, poly, rust] = [
    timber(),
    new THREE.MeshStandardMaterial({ color: "#1d4f9e", roughness: 0.45 }),
    new THREE.MeshStandardMaterial({ color: "#e6e6e0", roughness: 0.5 }),
    new THREE.MeshStandardMaterial({ color: "#191b1d", roughness: 0.62, envMapIntensity: 0.6, side: THREE.DoubleSide }),
    new THREE.MeshStandardMaterial({ color: "#7a4a30", roughness: 0.85 }),
  ];
  const many = (g: THREE.BufferGeometry, m: THREE.Material, most: number) => {
    const o = new THREE.InstancedMesh(g, m, most);
    o.frustumCulled = false;
    o.castShadow = o.receiveShadow = true;
    o.count = 0;
    group.add(o);
    return o;
  };
  const cube = new THREE.BoxGeometry(1, 1, 1);
  // The kit's paints read how worn each point is.
  const worn = (g: THREE.BufferGeometry) => g.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(g.getAttribute("position").count * 3), 3));
  const boards = many(worn(cube.clone()), wood, 420);
  const cables = many(new THREE.CylinderGeometry(0.0085, 0.0085, 1, light ? 4 : 6, 1).rotateZ(Math.PI / 2), blue, 90);
  const bars = many(new THREE.CylinderGeometry(0.008, 0.008, 1, 4, 1).rotateZ(Math.PI / 2), rust, 90);
  const pipes = many(new THREE.CylinderGeometry(0.055, 0.055, 1, light ? 7 : 12, 1).translate(0, 0.5, 0), pvc, 26);
  const hold = (geometry: THREE.BufferGeometry, m: THREE.Material) => {
    const o = new THREE.Mesh(geometry, m);
    o.castShadow = o.receiveShadow = true;
    o.frustumCulled = false;
    group.add(o);
    return o;
  };
  const pad = hold(new THREE.BufferGeometry(), soil);
  const film = hold(new THREE.BufferGeometry(), poly);
  film.castShadow = false;
  yield;

  /* ---------- What is there from the morning on ---------- */
  const across = light ? 22 : 56;
  const count = (across + 1) * BACK.length;
  const cast = new THREE.BufferGeometry();
  const [at, back] = [new THREE.BufferAttribute(new Float32Array(count * 3), 3).setUsage(THREE.DynamicDrawUsage), new THREE.BufferAttribute(new Float32Array(count), 1)];
  cast.setAttribute("position", at);
  cast.setAttribute("back", back);
  {
    const index: number[] = [];
    for (let j = 0; j + 1 < BACK.length; j++) for (let i = 0; i < across; i++) {
      const a = j * (across + 1) + i;
      index.push(a, a + 1, a + across + 1, a + 1, a + across + 2, a + across + 1);
    }
    cast.setIndex(index);
    BACK.forEach((d, j) => {
      for (let i = 0; i <= across; i++) back.setX(j * (across + 1) + i, d);
    });
  }
  const concrete = hold(cast, wet);
  concrete.castShadow = false;

  const { group: pump, fill } = yield* linePumpInSteps(light ? { ...NEAR, seg: (n) => Math.max(5, Math.round(n * 0.3)) } : NEAR);
  group.add(pump);
  yield;
  /** What else stands about: a bin to wash out into, lumber, and the toilet that every site has. */
  const [about, stores] = [node(group), node(group)];
  {
    const g = new THREE.Group();
    const steel = paint("#59636a", { rough: 0.6, coat: 0.1 });
    // The bin, open on top, with slurry in it.
    for (const s of [-1, 1]) {
      box(g, steel, 2.5, 0.62, 0.05, -6, 0.36, WASH_AT + s * 1.1, { r: 0 });
      box(g, steel, 0.05, 0.62, 2.2, -6 + s * 1.23, 0.36, WASH_AT, { r: 0 });
      for (let i = 0; i < 5; i++) box(g, steel, 0.06, 0.6, 0.06, -7 + i * 0.5, 0.35, WASH_AT + s * 1.15, { r: 0 });
    }
    box(g, steel, 2.44, 0.04, 2.16, -6, 0.07, WASH_AT, { r: 0 });
    box(g, paint("#8f8c84", { rough: 0.7, coat: 0 }), 2.4, 0.3, 2.14, -6, 0.22, WASH_AT, { r: 0 });
    about.add(yield* welding(NEAR, g, { mudTop: 0.5, mudBottom: 0, mud: 0.5, dust: 0.5 }));
  }
  {
    yield;
    // Beside the slab, from its edge on: the toilet, with a door in a frame, a vent and a white roof.
    const g = new THREE.Group();
    const [green, white] = [paint("#2f7d5b", { rough: 0.55, coat: 0.2 }), paint("#e2e3df", { rough: 0.5, coat: 0.3 })];
    const [x, z] = [3.6, 0.4];
    box(g, dark(), 1.16, 0.12, 1.22, x, 0.08, z, { r: 0 });
    box(g, green, 1.1, 1.95, 1.14, x, 1.12, z, { r: 0.03 });
    box(g, white, 1.18, 0.16, 1.24, x, 2.17, z, { r: 0.06 });
    box(g, white, 0.02, 1.7, 0.72, x - 0.56, 1.08, z, { r: 0.006 });
    cyl(g, dark(), 0.05, 0.4, x + 0.4, 2.35, z + 0.42, { seg: 10 });
    // Lumber on bearers, and rolls of plastic.
    const r = rng(5);
    for (const q of [-1.4, 1.4]) box(g, timber(), 1.2, 0.1, 0.1, 4.2, 0.05, -3.6 + q, { r: 0 });
    for (let j = 0; j < 4; j++) for (let k = 0; k < 9 - j; k++) box(g, timber(), 0.1, 0.04, 3.6 + r() * 0.5, 3.72 + k * 0.108 + j * 0.03, 0.12 + j * 0.045, -3.6 + (r() - 0.5) * 0.25, { r: 0 });
    for (const k of [0, 1]) cyl(g, mats.black(), 0.13, 2.1, 5.3 + k * 0.28, 0.13, -3.9 + k * 0.1, { axis: "z", seg: 14 });
    // A spare float lies on the pile.
    box(g, alu(), 0.2, 0.025, 1.22, 4.05, 0.33, -3.4, { ry: 0.3, r: 0 });
    stores.add(yield* welding(NEAR, g, { mudTop: 0.5, mudBottom: 0, mud: 0.5, dust: 0.5 }));
  }
  yield;
  const pipeline = hose(mats.black(), HOSE_RADIUS, light ? 60 : 130, light ? 5 : 9);
  worn(pipeline.mesh.geometry);
  group.add(pipeline.mesh);

  const first: Stand[] = (["hose", "rake", "strike", "strike", "float", "watch"] as const).map((job, i) => ({ at: [i * 1.4 - 3, 0, 2], face: 0, job }));
  const crew: Crew = yield* crewInSteps({ detail: light ? "light" : "full" }, light ? first.slice(0, 5) : first);
  group.add(crew.group);
  group.traverse((o) => {
    if (o instanceof THREE.Mesh && o !== film && o !== concrete) o.castShadow = o.receiveShadow = true;
  });

  /* ---------- Setting out a slab ---------- */
  const [m4, turned, spot, size, X] = [new THREE.Matrix4(), new THREE.Quaternion(), v3(), v3(), v3(1, 0, 0)];
  const put = (o: THREE.InstancedMesh, from: THREE.Vector3, to: THREE.Vector3, h: number, w: number) => {
    if (o.count >= o.instanceMatrix.count) return;
    const long = spot.subVectors(to, from).length();
    turned.setFromUnitVectors(X, spot.normalize());
    o.setMatrixAt(o.count++, m4.compose(spot.addVectors(from, to).multiplyScalar(0.5), turned, size.set(long, h, w)));
  };
  let laid = -1;
  let [wide, long] = [10, 12];
  const setOut = (site: number, w: number, l: number) => {
    [laid, wide, long] = [site, w, l];
    const [a, b] = [w / 2, l / 2];
    for (const o of [boards, cables, bars, pipes]) o.count = 0;
    const r = rng(site * 7 + 3);
    /* The pad, with sides that run out. */
    {
      const [i, o] = [0.95, 3.6];
      const ring = (d: number, y: number): [number, number, number][] => [[-a - d, y, -b - d], [a + d, y, -b - d], [a + d, y, b + d], [-a - d, y, b + d]];
      const [e, t, u] = [ring(-0.02, PAD), ring(i, PAD), ring(o, -0.7)];
      const pos: number[] = [];
      const quad = (p: readonly number[], q: readonly number[], s: readonly number[], v: readonly number[]) => pos.push(...p, ...q, ...s, ...p, ...s, ...v);
      // Its top inside the forms is under the plastic.
      for (let k = 0; k < 4; k++) for (const [far, near] of [[u, t], [t, e]] as const) quad(far[(k + 1) % 4]!, far[k]!, near[k]!, near[(k + 1) % 4]!);
      pad.geometry.dispose();
      pad.geometry = new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
      pad.geometry.computeVertexNormals();
    }
    /* Trenches for the beams: along the edges, and every few metres both ways. */
    const beams = (half: number) => {
      const n = Math.max(2, Math.round((2 * half) / BEAM.every));
      return Array.from({ length: n + 1 }, (_, k) => mix(-half + BEAM.wide / 2 + 0.02, half - BEAM.wide / 2 - 0.02, k / n));
    };
    const [bx, bz] = [beams(a), beams(b)];
    const lines = (half: number, list: number[]) => {
      const out = [-half, half];
      for (const c of list) out.push(...[-1, 1].flatMap((s) => [c + s * (BEAM.wide / 2 - 0.02), c + s * (BEAM.wide / 2 + 0.03)]));
      for (let v = -half + 0.4; v < half; v += 0.4 + 0.1 * r()) out.push(v);
      return [...new Set(out.filter((v) => v >= -half && v <= half))].sort((p, q) => p - q);
    };
    const deep = (v: number, list: number[]) => (list.some((c) => Math.abs(v - c) < BEAM.wide / 2) ? BEAM.deep : 0);
    {
      const [xs, zs] = [lines(a, bx), lines(b, bz)];
      const pos: number[] = [];
      const index: number[] = [];
      zs.forEach((z, j) =>
        xs.forEach((x, i) => {
          const d = Math.max(deep(x, bx), deep(z, bz));
          // The sheet never lies quite flat.
          pos.push(x, PLASTIC - d + 0.022 * (wave(x * 2.1 + z * 0.7, 3) + wave(z * 2.6 - x * 0.4, 8) - 1), z);
          if (i && j) {
            const k = j * xs.length + i;
            index.push(k - xs.length - 1, k - 1, k - xs.length, k - xs.length, k - 1, k);
          }
        }),
      );
      film.geometry.dispose();
      film.geometry = new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(pos, 3)).setIndex(index);
      film.geometry.computeVertexNormals();
    }
    /* Forms: planks on edge, each held by stakes and braced to the ground. */
    const thick = 0.038;
    for (const s of [-1, 1]) {
      const [x, z] = [s * (a + thick / 2), s * (b + thick / 2)];
      put(boards, v3(-a - thick, (PAD + TOP) / 2 + 0.005, z), v3(a + thick, (PAD + TOP) / 2 + 0.005, z), TOP - PAD + 0.01, thick);
      put(boards, v3(x, (PAD + TOP) / 2 + 0.005, -b), v3(x, (PAD + TOP) / 2 + 0.005, b), TOP - PAD + 0.01, thick);
      const props = (length: number, place: (k: number, out: number, y: number) => THREE.Vector3) => {
        const n = Math.ceil(length / 1.2);
        for (let k = 0; k <= n; k++) {
          const v = mix(-length / 2 + 0.15, length / 2 - 0.15, k / n);
          put(boards, place(v, 0.06, -0.1), place(v, 0.06, TOP + 0.02), 0.04, 0.06);
          put(boards, place(v, 0.62, PAD - 0.02), place(v, 0.08, TOP - 0.04), 0.038, 0.06);
          put(boards, place(v, 0.62, -0.1), place(v, 0.62, PAD + 0.14), 0.04, 0.05);
        }
      };
      props(w, (v, out, y) => v3(v, y, s * (b + thick + out)));
      props(l, (v, out, y) => v3(s * (a + thick + out), y, v));
    }
    /* Cables: their ends stick out through the forms, to be pulled a week later. */
    const strand = (half: number, reach: number, put_: (v: number, reach: number) => [THREE.Vector3, THREE.Vector3]) => {
      const n = Math.round((2 * half) / 1.15);
      for (let k = 0; k < n; k++) put(cables, ...put_(mix(-half, half, (k + 0.5) / n) + 0.06 * (r() - 0.5), reach), 1, 1);
    };
    strand(a, b + 0.4, (v, q) => [v3(v, CABLE, -q), v3(v, CABLE, q)]);
    strand(b, a + 0.4, (v, q) => [v3(-q, CABLE + 0.018, v), v3(q, CABLE + 0.018, v)]);
    // Two bars at the bottom of every beam, and two at its top.
    for (const y of [PLASTIC - BEAM.deep + 0.08, PLASTIC - 0.02])
      for (const e of [-0.07, 0.07]) {
        for (const x of bx) put(bars, v3(x + e, y, -b + 0.08), v3(x + e, y, b - 0.08), 1, 1);
        for (const z of bz) put(bars, v3(-a + 0.08, y + 0.02, z + e), v3(a - 0.08, y + 0.02, z + e), 1, 1);
      }
    /* Drains and sleeves come up in two or three places: a kitchen and the baths. */
    for (let q = 0; q < 3; q++) {
      const [x, z, along] = [(r() - 0.5) * w * 0.62, (q - 1) * l * 0.28 + (r() - 0.5) * 1.5, r() > 0.5];
      for (let k = 0; k < 4 + q; k++) {
        const [e, f] = [k * 0.42 + r() * 0.12, (k % 2) * 0.35];
        const thin = k % 3 === 1 ? 0.45 : 1;
        pipes.setMatrixAt(pipes.count++, m4.compose(spot.set(x + (along ? e : f), PLASTIC - 0.1, z + (along ? f : e)), turned.identity(), size.set(thin, 0.6 + 0.35 * r(), thin)));
      }
    }
    for (const o of [boards, cables, bars, pipes]) o.instanceMatrix.needsUpdate = true;
    pump.position.set(0, 0, b + PUMP_AT);
    about.position.set(0, 0, b);
    stores.position.set(a, 0, b);
  };

  /* ---------- As the day goes on ---------- */
  let [clock, was, sweep, wasSweep] = [0, -1, 0, 9];
  const stands: Stand[] = [];
  let jump = true;
  const tops = (d: number) => smooth(clamp((d + 0.62) / 1.05));
  const pour = (front: number, full: boolean) => {
    const [a, b] = [wide / 2, long / 2];
    BACK.forEach((d, j) => {
      for (let i = 0; i <= across; i++) {
        const x = mix(-a, a, i / across);
        // It bulges out where the hose is, and is ragged all along.
        const edge = front + 0.75 * Math.exp(-(((x - sweep) / 1.5) ** 2)) + 0.5 * (wave(x * 0.9 + front * 0.6, 1) - 0.5) + 0.16 * (wave(x * 3.7, 2) - 0.5);
        const z = clamp(edge - d, -b, b);
        // Against the forms it stands as high as what lies behind them would.
        const real = full ? 9 : edge - z;
        const raw = clamp(1 - (real - 0.7) / 0.9) * tops(real);
        const y = PLASTIC - 0.03 + (TOP - PLASTIC + 0.03) * tops(real) + (full ? 0 : raw * (0.075 * (wave(x * 2.9 + z * 1.3, 4) + wave(z * 3.3 - x * 1.9, 5) - 1) + 0.1 * Math.exp(-(((x - sweep) / 0.6) ** 2) - ((real - 0.4) / 0.6) ** 2)));
        at.setXYZ(j * (across + 1) + i, x, Math.min(y, real > 2 ? TOP : 9), z);
      }
    });
    at.needsUpdate = true;
    cast.computeVertexNormals();
  };
  let state: "pouring" | "idle" | "before" | "over" = "before";
  let front = 0;
  const places = () => {
    stands.length = 0;
    const [a, b] = [wide / 2, long / 2];
    const busy = state === "pouring" || state === "idle";
    if (busy) {
      const ahead = Math.min(front + 1.15, b + 0.75);
      const foot = ahead > b ? PAD : PLASTIC;
      stands.push({ at: [sweep, foot, ahead], face: Math.PI, job: "hose" });
      const side = sweep > 0 ? -1 : 1;
      const [rx, rz] = [sweep + side * 1.7, Math.min(front + 0.9, b + 0.6)];
      stands.push({ at: [rx, rz > b ? PAD : PLASTIC, rz], face: Math.atan2(sweep - rx, front - 0.2 - rz), job: "rake" });
      // The two at the straightedge walk backwards in what has just been placed.
      const strike = front - 1.25;
      const middle = clamp(-sweep * 0.7, -a + 2, a - 2);
      if (strike > -b + 0.4) for (const e of [0, -1.2]) stands.push({ at: [middle + e + 0.6, TOP - 0.1, strike], face: Math.PI, job: "strike" });
      if (front - 4 > -b + 0.6) stands.push({ at: [-a - 0.5, PAD, front - 4], face: Math.PI / 2, job: "float" });
    } else if (state === "over") stands.push({ at: [-a - 0.5, PAD, -b + long * (0.5 + 0.4 * Math.sin(clock * 0.03))], face: Math.PI / 2, job: "float" });
    else stands.push({ at: [a * 0.3, PLASTIC, -b * 0.2], face: 0.6, job: "rake" });
    if (!light) stands.push({ at: [1.75, 0, b + PUMP_AT - 1.4], face: -2.5, job: "watch" });
    crew.set(stands, jump);
    jump = false;
  };
  const line = () => {
    const b = long / 2;
    const z0 = b + PUMP_AT;
    const points = [v3(OUTLET[0], OUTLET[1], z0 + OUTLET[2]), v3(OUTLET[0] + 0.05, 0.05, z0 - 2.4), v3(1.0, 0.05, b + 2.4)];
    const hands = crew.hands();
    if (hands && (state === "pouring" || state === "idle")) {
      const out = hands.z > b;
      if (!out) {
        points.push(v3(0.8, PAD + 0.06, b + 0.8), v3(0.72, TOP + 0.08, b + 0.02), v3(0.7, CABLE + 0.06, b - 0.7));
        // It lies in long bends over the cables, and he drags it with him.
        const run = b - 1.2 - (hands.z + 1.9);
        const n = Math.max(0, Math.floor(run / 2.2));
        for (let k = 1; k <= n; k++) points.push(v3(mix(0.7, hands.x + 0.3, k / (n + 1)) + (k % 2 ? 0.45 : -0.45) * clamp(run / 9), CABLE + 0.06, b - 1.2 - (run * k) / (n + 1)));
      }
      const floor = out ? PAD + 0.06 : CABLE + 0.06;
      points.push(v3(hands.x + 0.34, floor, hands.z + 1.6), v3(hands.x + 0.3, floor + 0.32, hands.z + 0.85), v3(hands.x + 0.1, hands.y + 0.05, hands.z + 0.24), hands.clone(), v3(hands.x, hands.y - 0.32, hands.z - 0.12), v3(hands.x, hands.y - 0.6, hands.z - 0.16));
    } else points.push(v3(2.0, 0.05, b + 1.7), v3(3.2, 0.05, b + 2.2), v3(3.4, 0.05, b + 3.6), v3(2.5, 0.05, b + 4.1));
    pipeline.lay(points);
  };

  return {
    group,
    show(site, slab, share, now) {
      if (site !== laid) {
        setOut(site, slab[0], slab[1]);
        was = -1;
        jump = true;
      }
      const full = share >= 1 || now === "over";
      state = full ? "over" : now;
      front = -long / 2 + (long + 0.8) * clamp(share) - 0.35;
      concrete.visible = share > 0;
      uDry.value = full ? 0.75 : 0;
      fill.visible = state === "pouring" || state === "idle";
      if (Math.abs(share - was) > 0.0006 || Math.abs(sweep - wasSweep) > 0.03 || full !== was >= 1) {
        // Somebody moved the clock.
        if (Math.abs(share - was) > 0.12) jump = true;
        [was, wasSweep] = [full ? Math.max(1, share) : share, sweep];
        if (concrete.visible) pour(front, full);
      }
    },
    step(s) {
      clock += s;
      if (state === "pouring") sweep = (wide / 2 - 1.7) * Math.sin(clock * 0.11);
      places();
      crew.step(s);
      line();
    },
  };
}
const dark = () => mats.dark();
