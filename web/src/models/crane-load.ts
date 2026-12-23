/**
 * What hangs on the tower crane's hook: a one cubic metre concrete bucket with a hand-worked clamshell gate, and a
 * bundle of reinforcing bars in a two-leg chain sling.
 *
 * Metres. The origin is the saddle of the hook and everything hangs below it.
 */
import * as THREE from "three";
import { PRESSURE_20, outline, type GearSpec } from "./gears";
import { Noise3, bar, cyl, grime, mats, paint, rng, smoothstep, tube, v3, type V3 } from "./kit";
import { LOAD } from "./crane-size";
import { pinSteel } from "./crane-mast";
import { TAU, angle, bolt, flat, member, rect, rusty, sides, slab, type XY } from "./crane-steel";
import { welding, type Weld } from "./crane-weld";
import { turn } from "./running";

const Y = v3(0, 1, 0);
const Z = v3(0, 0, 1);

/** Fresh concrete: dark, wet and full of stone. */
export const wetConcrete = () =>
  (fresh ??= grime(new THREE.MeshStandardMaterial({ name: "fresh", color: "#6d6a62", roughness: 0.6, metalness: 0, envMapIntensity: 0.7 }), { mudAmount: 0, dustAmount: 0, variation: 1, scale: 0.9 }));
let fresh: THREE.MeshStandardMaterial | undefined;

const R = LOAD.bucket.diameter / 2;
/** Heights below the saddle: rim, foot of the straight side, outlet, and the ring it stands on. */
export const BUCKET = { rim: -0.8, side: -1.17, outlet: -1.78, neck: 0.2, hinge: -1.82, hingeZ: 0.06, stand: -2.2 } as const;
/** The two jaws are held in step by toothed sectors on their hinges. */
const SECTOR: GearSpec = { teeth: 20, module: 0.006, pressure: PRESSURE_20, backlash: 0.0003 };

/** Depth of the concrete's surface below the saddle, and its radius, for a share of the bucket's volume. */
function level(fill: number): { y: number; r: number } {
  const wall = (y: number) => (y > BUCKET.side ? R : BUCKET.neck + ((R - BUCKET.neck) * (y - BUCKET.outlet)) / (BUCKET.side - BUCKET.outlet));
  let [y, v] = [BUCKET.outlet as number, 0];
  const step = 0.004;
  while (v < fill * LOAD.bucket.volume && y < BUCKET.rim - 0.01) {
    v += Math.PI * wall(y) ** 2 * step;
    y += step;
  }
  return { y, r: wall(y) - 0.006 };
}

export interface Bucket {
  group: THREE.Group;
  /** Opens the gate from shut (0) to wide (1), and shows how full the bucket is. */
  set(gate: number, fill: number): void;
}
export function* makeBucket(fine: boolean): Generator<void, Bucket> {
  const group = new THREE.Group();
  const shell = new THREE.Group();
  const coat = paint("#c4501c", { rough: 0.55, coat: 0.15, mud: "#8f8c84", dust: "#a8a49a", mudAmount: 1, dustAmount: 0.9, scale: 0.55 });
  const splashed: Weld = { mudColour: "#8f8c84", dustColour: "#a8a49a", mudTop: -0.75, mudBottom: -2.1, mud: 0.8, dust: 0.7, under: 0.15 };
  const seg = fine ? 48 : 12;
  const { rim, side, outlet, neck, hinge, hingeZ, stand } = BUCKET;

  // Shell, inside and out, with a rolled rim and two hoops.
  turn(shell, coat, [[neck, outlet - 0.06], [neck, outlet], [R, side], [R, rim], [R - 0.005, rim], [R - 0.005, side], [neck - 0.005, outlet], [neck - 0.005, outlet - 0.06]], 0, 0, 0, { seg });
  if (fine) {
    const hoop = (r: number, y: number, t: number) => {
      const m = new THREE.Mesh(new THREE.TorusGeometry(r, t, 8, 56).rotateX(Math.PI / 2), coat);
      m.position.y = y;
      shell.add(m);
    };
    hoop(R + 0.004, rim, 0.02);
    hoop(R + 0.002, side, 0.011);
    hoop(neck + 0.012, outlet - 0.012, 0.012);
  }
  // Bail: a forged ring on the hook, two arms down to lugs on the shell, and a spreader.
  const link = new THREE.Mesh(new THREE.TorusGeometry(0.085, 0.017, fine ? 10 : 4, fine ? 28 : 8).scale(0.72, 1.35, 1).rotateY(0), pinSteel);
  link.position.y = -0.017 - 0.085 * 1.35 + 0.034;
  shell.add(link);
  const apex = -0.225;
  for (const s of sides) {
    const foot = v3(s * (R + 0.035), rim - 0.1, 0);
    if (fine) tube(shell, coat, [v3(0, apex + 0.03, 0), v3(s * 0.08, apex, 0), v3(s * (R - 0.02), rim + 0.13, 0), foot.clone().add(v3(0, 0.12, 0)), foot], 0.018, { radial: 10, seg: 30 });
    else member(shell, coat, rect(0.035, 0.035), v3(0, apex, 0), foot, Z, false);
    flat(shell, coat, [[-0.07, -0.16], [0.07, -0.16], [0.045, 0.06], [-0.045, 0.06]], 0.016, v3(s * (R + 0.012), rim - 0.1, 0), Z, Y);
    if (fine) bolt(shell, pinSteel, foot, v3(1, 0, 0), 0.09, 0.017, 10);
  }
  // Legs and the ring it stands on.
  const legs = fine ? 4 : 3;
  for (let i = 0; i < legs; i++) {
    const a = ((i + 0.5) / legs) * TAU;
    const out = v3(Math.sin(a), 0, Math.cos(a));
    const [top, foot] = [out.clone().multiplyScalar(R + 0.004).setY(side + 0.12), out.clone().multiplyScalar(0.56).setY(stand + 0.02)];
    member(shell, coat, fine ? angle(0.055, 0.007) : rect(0.05, 0.05), top, foot, out);
    if (fine) flat(shell, coat, [[-0.06, -0.12], [0.06, -0.12], [0.06, 0.1], [-0.06, 0.1]], 0.01, out.clone().multiplyScalar(R + 0.004).setY(side + 0.06), v3(out.z, 0, -out.x), Y);
  }
  const ring = new THREE.Mesh(new THREE.TorusGeometry(0.56, 0.022, fine ? 8 : 4, fine ? 44 : 10).rotateX(Math.PI / 2), coat);
  ring.position.y = stand + 0.022;
  shell.add(ring);
  // Hinge plates under the outlet carry both jaws' shafts.
  for (const s of sides) flat(shell, coat, [[-0.13, -0.05], [0.13, -0.05], [0.15, 0.03], [0.12, 0.13], [-0.12, 0.13], [-0.15, 0.03]], 0.012, v3(s * (neck + 0.045), hinge, 0), Z, Y);
  if (fine) {
    // A ladder rung and grab bar for the hand who guides it.
    for (const s of sides) tube(shell, coat, [v3(s * 0.2, side + 0.02, R), v3(s * 0.2, side + 0.0, R + 0.09), v3(s * 0.2, side - 0.02, R + 0.09)], 0.012, { radial: 7, seg: 8 });
    bar(shell, coat, v3(-0.2, side - 0.01, R + 0.09), v3(0.2, side - 0.01, R + 0.09), 0.013, 8);
    slab(shell, mats.white(), 0.24, 0.12, 0.003, 0, rim - 0.18, R + 0.0015);
  }
  group.add(yield* welding(shell, splashed));

  yield;
  /* Jaws: each a curved plate between two cheeks, on its own shaft. */
  const reach = 0.243;
  const inner = Math.atan2(hingeZ, 0.232);
  const jaw = function* (s: 1 | -1) {
    const g = new THREE.Group();
    const [from, to] = [-inner, 1.02];
    const n = fine ? 12 : 4;
    const arc = (r: number): XY[] => Array.from({ length: n + 1 }, (_, i): XY => {
      const a = from + ((to - from) * i) / n;
      return [s * Math.sin(a) * r, -Math.cos(a) * r];
    });
    flat(g, coat, [...arc(reach), ...arc(reach - 0.009).reverse()], 2 * (neck + 0.02), v3(), Z, Y);
    for (const x of sides) {
      flat(g, coat, [[s * -0.03, 0.03], [s * 0.05, 0.03], ...arc(reach - 0.004).reverse()], 0.01, v3(x * (neck + 0.025), 0, 0), Z, Y);
      cyl(g, pinSteel, 0.019, 0.1, x * (neck + 0.06), 0, 0, { axis: "x", seg: fine ? 14 : 5 });
    }
    if (fine) {
      // Toothed sector: a whole gear cut back to the half that meshes.
      const teeth = outline(SECTOR, 4).filter((p) => p.x * -s > -0.012);
      teeth.sort((p, q) => Math.atan2(p.y, -s * p.x) - Math.atan2(q.y, -s * q.x));
      flat(g, pinSteel, teeth.map((p): XY => [p.x, p.y]), 0.014, v3(neck + 0.068, 0, 0), Z, Y);
      member(g, coat, rect(0.03, 0.012), v3(-0.18, -Math.cos(0.5) * (reach + 0.004), s * Math.sin(0.5) * (reach + 0.004)), v3(0.18, -Math.cos(0.5) * (reach + 0.004), s * Math.sin(0.5) * (reach + 0.004)), Y);
    }
    if (s > 0) {
      // The hand lever, keyed to this jaw's shaft on the far side from the sectors.
      const x = -(neck + 0.1);
      const dir = (r: number, lift = 0) => v3(x, r * 0.42 + lift, -r * 0.907);
      member(g, coat, rect(0.014, 0.055), v3(x, 0, 0), dir(0.62), v3(1, 0, 0).cross(dir(1).setX(0)).normalize());
      if (fine) {
        tube(g, coat, [dir(0.55), dir(0.8), v3(x - 0.05, 0.98 * 0.42, -0.98 * 0.907)], 0.0165, { radial: 9, seg: 14 });
        tube(g, mats.black(), [dir(0.83).add(v3(-0.012, 0, 0)), v3(x - 0.05, 0.985 * 0.42, -0.985 * 0.907)], 0.021, { radial: 10, seg: 5 });
        cyl(g, coat, 0.036, 0.03, x, 0, 0, { axis: "x", seg: 18 });
      } else member(g, coat, rect(0.03, 0.03), dir(0.6), dir(0.98), Y);
    }
    const b = yield* welding(g, { ...splashed, mudTop: 0.2, mudBottom: -0.3, mud: 0.95, dust: 0.6 });
    b.position.set(0, hinge, s * hingeZ);
    group.add(b);
    return b;
  };
  const [front, back] = [yield* jaw(1), yield* jaw(-1)];

  yield;
  /* The concrete inside: its surface dishes over the outlet as it runs out. */
  const rings = fine ? 12 : 3;
  const round = fine ? 40 : 12;
  const top = new THREE.CircleGeometry(1, round).rotateX(-Math.PI / 2);
  const disc = new THREE.RingGeometry(0.001, 1, round, rings).rotateX(-Math.PI / 2);
  top.dispose();
  const p = disc.getAttribute("position") as THREE.BufferAttribute;
  const flat0 = Float32Array.from(p.array as Float32Array);
  disc.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(p.count * 3), 3));
  const surface = new THREE.Mesh(disc, wetConcrete());
  surface.receiveShadow = true;
  group.add(surface);
  const lumps = new Noise3(8);
  let was = -1;
  const show = (fill: number, open: boolean) => {
    const key = fill + (open ? 9 : 0);
    if (key === was) return;
    was = key;
    surface.visible = fill > 0.005;
    const { y, r } = level(fill);
    for (let i = 0; i < p.count; i++) {
      const [x, z] = [flat0[i * 3]!, flat0[i * 3 + 2]!];
      const q = Math.hypot(x, z);
      const sink = open ? 0.1 * (1 - smoothstep(0, 0.8, q)) : 0;
      p.setXYZ(i, x * r, y - sink + (0.02 * lumps.fbm(x * 5, fill * 6, z * 5, 3) + 0.012) * (1 - q ** 6), z * r);
    }
    p.needsUpdate = true;
    disc.computeVertexNormals();
  };
  return {
    group,
    set(gate, fill) {
      const a = Math.min(1, Math.max(0, gate)) * LOAD.bucket.gateMax;
      front.rotation.x = -a;
      back.rotation.x = a;
      show(fill, gate > 0.02);
    },
  };
}

/* ---------- Rebar ---------- */

let ribs: THREE.DataTexture | undefined;
/** Deformations on a bar: slanted lugs between two long ribs. v runs one lug pitch, u once round. */
function ribMap(): THREE.DataTexture {
  if (ribs) return ribs;
  const n = 32;
  const px = new Uint8Array(n * n * 4);
  const h = (u: number, v: number) => {
    const q = ((u % 1) + 1) % 1;
    const spine = Math.max(0, 1 - Math.min(Math.abs(q - 0.25), Math.abs(q - 0.75)) * 22);
    const w = (((v + (q < 0.5 ? q : 1 - q) * 1.1) % 1) + 1) % 1;
    return Math.max(spine, Math.max(0, 1 - Math.abs(w - 0.5) * 5));
  };
  for (let j = 0; j < n; j++)
    for (let i = 0; i < n; i++) {
      const [u, v, e] = [i / n, j / n, 1 / n];
      const q = v3((h(u - e, v) - h(u + e, v)) * 1.1, (h(u, v - e) - h(u, v + e)) * 1.1, 1).normalize();
      px.set([q.x * 127 + 128, q.y * 127 + 128, q.z * 127 + 128, 255], (j * n + i) * 4);
    }
  ribs = new THREE.DataTexture(px, n, n);
  ribs.wrapS = ribs.wrapT = THREE.RepeatWrapping;
  ribs.magFilter = THREE.LinearFilter;
  ribs.minFilter = THREE.LinearMipmapLinearFilter;
  ribs.generateMipmaps = true;
  ribs.anisotropy = 8;
  ribs.needsUpdate = true;
  return ribs;
}
let barMat: THREE.MeshStandardMaterial | undefined;
/** Mill-black bar a few weeks in the weather. Its uv runs once round and once for each lug. */
export const rebarMat = () => {
  if (barMat) return barMat;
  barMat = rusty("#6f4a33", 0.5, 0.68);
  barMat.name = "rebar";
  barMat.normalMap = ribMap();
  barMat.normalScale = new THREE.Vector2(1.2, 1.2);
  return barMat;
};
/** A length of deformed bar through points, `r` thick, with uvs for `rebarMat`. */
export function rebar(parent: THREE.Object3D, pts: V3[], r: number, seg = 6, caps = true): THREE.Mesh {
  const [pos, nrm, uv, index]: [number[], number[], number[], number[]] = [[], [], [], []];
  const [t, x, y, last] = [v3(), v3(), v3(), v3(0.31, 0.9, 0.31)];
  let s = 0;
  pts.forEach((p, i) => {
    const [a, b] = [pts[Math.max(0, i - 1)]!, pts[Math.min(pts.length - 1, i + 1)]!];
    t.subVectors(b, a).normalize();
    x.copy(last).addScaledVector(t, -last.dot(t));
    if (x.lengthSq() < 1e-3) x.set(1, 0, 0).addScaledVector(t, -t.x);
    x.normalize();
    last.copy(x);
    y.crossVectors(t, x);
    if (i) s += p.distanceTo(pts[i - 1]!);
    for (let k = 0; k <= seg; k++) {
      const q = (k / seg) * TAU;
      const [c, d] = [Math.cos(q), Math.sin(q)];
      const n = [x.x * c + y.x * d, x.y * c + y.y * d, x.z * c + y.z * d] as const;
      pos.push(p.x + n[0] * r, p.y + n[1] * r, p.z + n[2] * r);
      nrm.push(...n);
      uv.push(k / seg, s / (r * 1.3));
      if (i && k < seg) {
        const o = (i - 1) * (seg + 1) + k;
        index.push(o, o + 1, o + seg + 1, o + 1, o + seg + 2, o + seg + 1);
      }
    }
  });
  if (caps)
    for (const [i, s] of [[0, -1], [pts.length - 1, 1]] as const) {
      const c = pos.length / 3;
      t.subVectors(pts[Math.min(pts.length - 1, i + 1)]!, pts[Math.max(0, i - 1)]!).normalize().multiplyScalar(s);
      for (let k = 0; k < seg; k++) {
        const o = (i * (seg + 1) + k) * 3;
        pos.push(pos[o]!, pos[o + 1]!, pos[o + 2]!);
        nrm.push(t.x, t.y, t.z);
        uv.push(0.5, 0);
      }
      for (let k = 1; k < seg - 1; k++) index.push(c, ...(s > 0 ? [c + k, c + k + 1] : [c + k + 1, c + k]));
    }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute(nrm, 3));
  g.setAttribute("uv", new THREE.Float32BufferAttribute(uv, 2));
  g.setIndex(index);
  const m = new THREE.Mesh(g, rebarMat());
  parent.add(m);
  return m;
}

/** A chain of welded links laid along a path. */
function chain(parent: THREE.Object3D, paths: V3[][], wire: number, pitch: number) {
  const spots: [V3, V3, number][] = [];
  for (const path of paths) {
    const curve = new THREE.CatmullRomCurve3(path, false, "centripetal");
    const n = Math.max(1, Math.round(curve.getLength() / pitch));
    for (let i = 0; i < n; i++) spots.push([curve.getPointAt((i + 0.5) / n), curve.getTangentAt((i + 0.5) / n), i]);
  }
  // One link: a loop three pitches of wire long inside, lying in the x–y plane.
  const link = new THREE.TorusGeometry(pitch * 0.5, wire, 5, 9);
  const a = link.getAttribute("position");
  for (let i = 0; i < a.count; i++) a.setX(i, a.getX(i) * 0.82 + 0);
  for (let i = 0; i < a.count; i++) a.setY(i, a.getY(i) * 1.32);
  link.computeVertexNormals();
  link.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(a.count * 3).fill(0.12), 3));
  const m = new THREE.InstancedMesh(link, pinSteel, spots.length);
  const [q, tw, m4] = [new THREE.Quaternion(), new THREE.Quaternion(), new THREE.Matrix4()];
  spots.forEach(([at, dir, i], k) => {
    q.setFromUnitVectors(Y, dir.clone().normalize());
    tw.setFromAxisAngle(Y, i % 2 ? Math.PI / 2 : 0);
    m.setMatrixAt(k, m4.compose(at, q.multiply(tw), v3(1, 1, 1)));
  });
  m.castShadow = m.receiveShadow = true;
  parent.add(m);
}

/** Sixty bars, tied, hanging in a chain sling that is choked round them at two places. They lie along x. */
export function* makeRebarLoad(fine: boolean): Generator<void, THREE.Group> {
  const group = new THREE.Group();
  const g = new THREE.Group();
  const { length, bar: d, drop } = LOAD.rebar;
  const grip = 1.45;
  const y0 = -drop + 0.12;
  const r = rng(41);
  // Held at two places, a bundle sags a little between them and droops at its ends.
  const sag = (x: number) => (Math.abs(x) < grip ? -0.012 * (1 - (x / grip) ** 2) : -0.05 * ((Math.abs(x) - grip) / (length / 2 - grip)) ** 2);
  if (fine) {
    const spots: XY[] = [];
    // Close-packed, five to ten in a row, flattened where the chain does not reach.
    for (let row = -4; row <= 4; row++) {
      const n = 9 - Math.abs(row) - (row > 2 ? 1 : 0);
      for (let i = 0; i < n; i++) spots.push([(i - (n - 1) / 2) * d * 1.02, row * d * 0.88]);
    }
    for (const [z, y] of spots.slice(0, LOAD.rebar.bars)) {
      const [slip, wander, w2] = [(r() - 0.5) * 0.09, (r() - 0.5) * 0.02, (r() - 0.5) * 0.02];
      const xs = [-3, -2.4, -1.45, -0.7, 0, 0.7, 1.45, 2.4, 3];
      rebar(g, xs.map((x) => {
        const loose = Math.max(0, (Math.abs(x) - grip) / 1.5) ** 1.5;
        return v3(x + slip, y0 + y * (1 + loose * 0.3) + sag(x) + wander * loose, z * (1 + loose * 0.5) + w2 * loose);
      }), d / 2, 5);
    }
    yield;
    for (const x of [-2.5, -0.5, 0.55, 2.45]) {
      const hoop = new THREE.Mesh(new THREE.TorusGeometry(0.093, 0.0022, 4, 22).rotateY(Math.PI / 2), pinSteel);
      hoop.position.set(x, y0 + sag(x), 0);
      g.add(hoop);
      hoop.clone().translateX(0.02);
    }
    slab(g, mats.yellow(), 0.002, 0.07, 0.11, -length / 2 - 0.03, y0 - 0.13, 0.03, 0.4);
    const ring = new THREE.Mesh(new THREE.TorusGeometry(0.075, 0.014, 9, 26).scale(0.72, 1.35, 1), pinSteel);
    ring.position.y = -0.014 - 0.075 * 1.35 + 0.028;
    g.add(ring);
    for (const s of sides) {
      // Grab hooks where each leg closes on itself.
      const top = v3(s * grip * 0.93, y0 + 0.2, 0.0);
      flat(g, mats.red(), [[-0.03, -0.05], [0.03, -0.05], [0.036, 0.02], [0.012, 0.055], [-0.012, 0.055], [-0.036, 0.02]], 0.018, top, Z, Y);
    }
    yield;
  } else {
    cyl(g, rebarMat(), 0.085, length, 0, y0, 0, { axis: "x", seg: 7 });
    for (const s of sides) member(g, pinSteel, rect(0.03, 0.03), v3(s * 0.02, -0.18, 0), v3(s * grip, y0 + 0.1, 0), Z, false);
  }
  group.add(yield* welding(g, { mudTop: -9, mudBottom: -10, mud: 0, dust: 0.3 }));
  if (fine)
    chain(
      group,
      sides.flatMap((s) => {
        const knot = v3(s * grip * 0.93, y0 + 0.2, 0);
        const wrapped = Array.from({ length: 13 }, (_, i) => {
          const a = Math.PI / 2 - 0.35 - ((TAU - 0.7) * i) / 12;
          return v3(s * grip, y0 + sag(grip) + Math.sin(a) * 0.104, Math.cos(a) * 0.104);
        });
        return [[v3(s * 0.03, -0.205, 0), knot.clone().lerp(v3(0, -0.2, 0), 0.5).add(v3(0, -0.008, 0)), knot], [knot.clone().add(v3(0, -0.02, 0.015)), ...wrapped, knot.clone().add(v3(0, -0.02, -0.015))]];
      }),
      0.0045,
      0.028,
    );
  return group;
}
