/**
 * The road the truck drives: it stays at the origin and the country goes by. Everything repeats after some hundred metres,
 * so the road never ends, and what is moved back to the front is a copy of what stood there. The truck keeps to the right
 * of two lanes and faces +z, so the middle of the road lies on its left.
 */
import * as THREE from "three";
import { bakeFree, bar, box, cyl, mats, paint, rng, v3 } from "../../models/kit";
import { meadow, stalks, underfoot, type Herb, type Patch } from "../../models/meadow";
import { gloom, land, landInSteps, road, type Tracks } from "../../models/scenery";
import { sifted } from "../../models/sieve";
import { slowly } from "../../models/slowly";
import { shadeInSteps } from "../../models/tree-shade";
import { makeForest, prepareTrees, SPECIES, type ForestOptions, type Placement, type Species } from "../../models/trees";
import { Noise3 } from "../../models/maths";
import type { Surface } from "../../machines/mixer";
import { ACROSS, bale, EVERY, ROWS, SWATH } from "./hayfield";
import { distant } from "./hinterland";
import { nearTrees, WOODS } from "./mixer-yard";
import { breathe, mix } from "./stage";

/** The land and what stands on it repeat after this many metres, and the road's own grain after that many. */
const LAP = 4000 / 7;
const GRAIN = 1000 / 9;
/** How far there is road, ahead and behind. */
const REACH = 700;
const MIDDLE = 1.8;
const POLES = LAP / 12;
/** The fence of the field stands here, and its first swath begins here. */
const FENCE = MIDDLE + 12.5;
const HAY = FENCE + 2.2;
/** Waves to a lap, as a factor of z in GLSL. */
const turns = (n: number) => ((2 * Math.PI * n) / LAP).toFixed(5);
/** Oaks and gums that a farmer left in the field, cedars that birds sowed along the fence, and what fills a wood's edge. */
const FIELD: Species[] = ["whiteoak", "sweetgum", "redcedar"];
const DEEP: Species[] = ["whiteoak", "poplar", "sweetgum"];
const BRUSH: Species[] = ["redmaple", "sweetgum"];

export interface Drive {
  group: THREE.Group;
  /** Shows the place that lies `went` metres along the road. */
  at(went: number): void;
  surface(kind: Surface): void;
  /** Lays a bump with its middle at `went`, on the scale of `at`. */
  bump(went: number, length: number, height: number): void;
  /** Lets the wind through the grass of the verge for some seconds. */
  blow(seconds: number): void;
}

/** A piece of the roadside under concrete, a rectangle of the country itself, with the stone and the earth laid bare round it. */
export interface Paved {
  at: readonly [x0: number, z0: number, x1: number, z1: number];
  bare: Tracks;
  /** How far from it grass begins to stand, m. */
  verge: number;
}
export async function makeDrive(light: boolean, sunward: THREE.Vector3, paved?: Paved): Promise<Drive> {
  const group = new THREE.Group();
  const [country, lane] = [new THREE.Group(), new THREE.Group()];
  group.add(country, lane);

  /* ---------- Land ---------- */
  // Rolling ground that comes round again after a lap: noise read along a circle.
  const noise = new Noise3(19);
  const round = (z: number, r: number) => [Math.cos((z / LAP) * Math.PI * 2) * r, Math.sin((z / LAP) * Math.PI * 2) * r] as const;
  const field = (x: number, z: number) => {
    const [a, b] = round(z, 1.1);
    return noise.fbm(x / 150 + a, 3, b, 3);
  };
  const height = (x: number, z: number) => {
    const off = Math.abs(x - MIDDLE);
    // A shoulder, a shallow ditch, then fields that rise and fall.
    const ditch = off < 5 ? 0 : off < 8 ? -0.5 * (1 - Math.cos(((off - 5) / 3) * Math.PI * 2)) * 0.5 : 0;
    const far = Math.min(1, Math.max(0, (off - 14) / 130));
    return -0.07 + ditch + far * far * (12 + 26 * field(x, z));
  };
  const across: number[] = [];
  for (let d = 0; d < 1100; d += d < 9 ? 1 : d < 30 ? 3 : d < 210 ? 9 : d < 480 ? 30 : 110) across.push(d);
  const xs = [...across.slice(1).reverse().map((d) => MIDDLE - d), ...across.map((d) => MIDDLE + d)];
  const long = Math.round(LAP / 12);
  const rows = Math.ceil((2 * REACH + LAP) / (LAP / long));
  const at: number[] = [];
  const [uv, color, index]: number[][] = [[], [], []];
  const tones = ["#56683a", "#7c8348", "#6d7a3f"].map((c) => new THREE.Color(c));
  const c = new THREE.Color();
  for (let i = 0; i <= rows; i++) {
    if (i % 16 === 0) await breathe();
    for (const x of xs) {
      const z = -REACH + (i * LAP) / long;
      at.push(x, height(x, z), z);
      uv!.push(x * 0.5, z * 0.5);
      const [a, b] = round(z, 3);
      c.copy(tones[0]!).lerp(tones[1]!, Math.min(1, Math.max(0, noise.noise(x / 60 + a, 9, b) + 0.4))).lerp(tones[2]!, Math.abs(x - MIDDLE) < 9 ? 0.5 : 0);
      color!.push(c.r, c.g, c.b);
    }
  }
  for (let i = 0; i < rows; i++) for (let j = 0; j + 1 < xs.length; j++) {
    const p = i * xs.length + j;
    index!.push(p, p + xs.length, p + 1, p + 1, p + xs.length, p + xs.length + 1);
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
  g.setAttribute("uv", new THREE.Float32BufferAttribute(uv!, 2));
  g.setAttribute("color", new THREE.Float32BufferAttribute(color!, 3));
  g.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(at.length), 3));
  g.setIndex(index!);
  g.computeVertexNormals();
  await breathe();

  /* ---------- What stands along it ---------- */
  const r = rng(23);
  /** How far a place lies inside the woods, m. Fields run up to them, and on the side of the low sun they keep back. */
  const inWoods = (x: number, z: number) => {
    const [a, b] = round(z, 1.3);
    const wave = noise.fbm(a * 1.4, x > MIDDLE ? 20 : 30, b * 1.4, 3) + 0.25 * noise.noise(a * 9, 4, b * 9);
    return Math.abs(x - MIDDLE) - (x > MIDDLE ? 92 + 62 * wave : 122 + 34 * wave);
  };
  /** Trees on a loose grid over one lap, wherever `where` lets them stand. */
  const grid = (apart: number, mix_: readonly Species[], size: readonly [number, number], where: (x: number, z: number) => boolean): Placement[] => {
    const out: Placement[] = [];
    const n = Math.round(LAP / apart);
    for (let i = 0; i < n; i++)
      for (let k = -Math.ceil(205 / apart); k * apart <= 205; k++) {
        const [x, z] = [MIDDLE + (k + (r() - 0.5) * 0.9) * apart, ((i + 0.5 + (r() - 0.5) * 0.9) * LAP) / n];
        const species = mix_[Math.floor(r() * mix_.length)]!;
        const high = SPECIES[species].height * mix(size[0], size[1], r());
        if (where(x, z)) out.push({ species, x, z, y: height(x, z), height: high, yaw: r() * 6.28 });
      }
    return out;
  };
  const rim = 13;
  const dark = (t: Placement) => ({ ...t, dim: gloom(inWoods(t.x, t.z)) });
  const strip = grid(light ? 10 : 7.5, WOODS, [0.62, 0.92], (x, z) => inWoods(x, z) > 1 && inWoods(x, z) < rim).map(dark);
  const behind = grid(light ? 19 : 14, DEEP, [0.8, 1.02], (x, z) => inWoods(x, z) >= rim && inWoods(x, z) < (x > MIDDLE ? 95 : 40)).map(dark);
  // The low limbs of the front rows hide the rest of the strip, where coarser trees do.
  const inFront = (t: Placement) => inWoods(t.x, t.z) < 9;
  const edge = strip.filter(inFront);
  const deep = [...behind, ...strip.filter((t) => !inFront(t)).map((t) => ({ ...t, species: DEEP.includes(t.species) ? t.species : DEEP[0]! }))];
  // It comes up in clumps along the edge, and behind a crest, where the land falls away and light gets in under the crowns.
  const brushy = (x: number, z: number) => {
    const deep = inWoods(x, z);
    if (Math.abs(deep - 0.5) < 3.5) return noise.noise(x / 9, 7, z / 9) > -0.18;
    return deep > 6 && deep < 62 && x > MIDDLE && height(x + 26, z) < height(x, z) - 0.3 && r() < 0.55;
  };
  // Bushes: many stems from the ground, which a sapling sunk to its lowest limbs looks like.
  const brush = grid(light ? 5.5 : 3.6, BRUSH, [0.07, 0.27], brushy).map((t) => ({ ...t, y: t.y! - t.height! * 0.24, crown: t.height! * 0.46 }));
  const single: Placement[] = [];
  while (single.length < (light ? 9 : 14)) {
    const [x, z] = [MIDDLE + 32 + r() * 72, r() * LAP];
    if (inWoods(x, z) > -14 || single.some((t) => Math.hypot(t.x - x, t.z - z) < 34)) continue;
    const species = FIELD[Math.floor(r() * FIELD.length)]!;
    single.push({ species, x, z, y: height(x, z), height: SPECIES[species].height * mix(0.36, 0.62, r()), yaw: r() * 6.28 });
  }
  for (let i = 0; i < (light ? 10 : 17); i++) {
    const [x, z] = [MIDDLE + 13.4 + r() * 1.2, r() * LAP];
    single.push({ species: "redcedar", x, z, y: height(x, z), height: mix(1.8, 6.5, r() ** 1.4), yaw: r() * 6.28 });
  }
  // The field behind the fence is hay, cut and baled: three swaths to a windrow and a bale every 118 m of it.
  const mownTo = (z: number) => MIDDLE + 85 - inWoods(MIDDLE + 92, z);
  const bales: { x: number; z: number; turn: number; tint: number }[] = [];
  let gone = EVERY * 0.4;
  for (let x = HAY + 1.5 * SWATH; x < 175; x += SWATH * ROWS)
    for (let z = 0; z < LAP; z += 2) {
      if (x > mownTo(z) - 4 || single.some((t) => Math.hypot(t.x - x, t.z - z) < 7) || (gone += 2) < EVERY) continue;
      gone -= EVERY * (0.93 + 0.14 * r());
      // It rolls a little as it leaves the baler, and comes to lie across the swath.
      bales.push({ x: x + r() - 0.5, z, turn: (r() - 0.5) * 0.5, tint: 0.9 + 0.2 * r() });
    }
  await breathe();
  const close = nearTrees(light);
  const { edge: far, deep: back, brush: low } = distant(light);
  await Promise.all([prepareTrees(WOODS, far), prepareTrees(DEEP, back), prepareTrees(BRUSH, low), prepareTrees(FIELD, close)]);
  const [roll, straw] = [bale(!light), new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.95 })];
  const [place, shade] = [new THREE.Matrix4(), new THREE.Color()];
  // Half a lap at a time, so that what lies behind the camera isn't drawn.
  const [first, count] = [-REACH, Math.ceil((2 * REACH + LAP) / (LAP / 2))];
  for (let part = 0; part < count; part++) {
    const from = first + (part * LAP) / 2;
    const here = (list: readonly Placement[]) =>
      list.flatMap((t) => {
        const z = t.z + Math.ceil((from - t.z) / LAP) * LAP;
        return z < from + LAP / 2 ? [{ ...t, z }] : [];
      });
    for (const [list, options] of [[edge, far], [deep, back], [brush, low], [single, close]] as const) {
      const placed = here(list);
      if (placed.length) country.add(makeForest(placed, options).group);
      await breathe();
    }
    const rolls = bales.flatMap((b) => {
      const z = b.z + Math.ceil((from - b.z) / LAP) * LAP;
      return z < from + LAP / 2 ? [{ ...b, z }] : [];
    });
    const mesh = new THREE.InstancedMesh(roll, straw, rolls.length);
    rolls.forEach(({ x, z, turn, tint }, i) => {
      mesh.setMatrixAt(i, place.makeRotationY(turn).setPosition(x, height(x, z), z));
      mesh.setColorAt(i, shade.setScalar(tint));
    });
    mesh.name = "bales";
    mesh.receiveShadow = true;
    if (rolls.length) country.add(sifted(mesh));
  }
  const ground = await slowly(landInSteps({
    kind: "grass",
    radius: 1,
    ...(paved ? { tracks: paved.bare, dry: true } : {}),
    shade: await slowly(
      shadeInSteps({
        trees: [...edge, ...deep, ...brush, ...single],
        litter: [...edge, ...deep].map((t) => [t.x, t.z, light ? 13 : 10] as const),
        mown: { from: (z) => [HAY, mownTo(z)], but: single.map((t) => [t.x, t.z, 2.4] as const) },
        things: bales.map((b) => [b.x, b.z, ACROSS, ACROSS / 2] as const),
        sunward,
        height,
        at: [MIDDLE - 200, 0],
        size: [400, LAP],
        dots: light ? [256, 384] : [512, 768],
      }),
    ),
  }));
  ground.geometry.dispose();
  ground.geometry = g;
  (ground.material as THREE.MeshStandardMaterial).normalScale.setScalar(0.3);
  country.add(ground);
  await breathe();

  // A mower keeps the shoulders short once a month. Beyond its cut, and under the fence, everything grows as it likes. The
  // patches fit a lap, so none jumps after one.
  const [x0, z0, x1, z1] = (paved?.at ?? []).map((v) => v.toFixed(2));
  const off = `abs(mP.x - ${MIDDLE.toFixed(1)})`;
  // Stems are too thin to see from the road, and the heads of flowers close by would lie on the concrete like litter.
  const cleared = paved ? ` * smoothstep(3.4, 4.8, max(max(${x0} - mP.x, mP.x - ${x1}), max(${z0} - mP.y, mP.y - ${z1})))` : "";
  const unpaved = paved ? ` * smoothstep(${(paved.verge - 0.45).toFixed(2)}, ${(paved.verge + 0.45).toFixed(2)}, max(max(${x0} - mP.x, mP.x - ${x1}), max(${z0} - mP.y, mP.y - ${z1})) + 0.2 * sin(mP.y * ${turns(89)}) * sin(mP.y * ${turns(211)} + 1.3))` : "";
  /** 1 where it stands uncut: from 8.5 m off the road's middle on the right, and round the fence on the left. */
  const rough = `${paved ? `smoothstep(1.6, 2.8, max(max(${x0} - mP.x, mP.x - ${x1}), max(${z0} - mP.y, mP.y - ${z1}))) * ` : ""}(mP.x < ${MIDDLE.toFixed(1)} ? smoothstep(8.2, 9.4, ${off} + 0.5 * sin(mP.y * ${turns(47)})) : smoothstep(1.5, 0.7, abs(mP.x - ${FENCE.toFixed(1)})))`;
  const lie: Patch = {
    side: LAP / 9,
    y: -0.07,
    rise: `-0.25 * (1.0 - cos((clamp(${off}, 5.0, 8.0) - 5.0) * 2.0944)) + 12.0 * pow(max(0.0, ${off} - 14.0) / 130.0, 2.0)`,
  };
  /** Where it stands uncut: a strip on the right as wide as the camera sees from above it, and the fence. */
  const band = `(spot.x < 0.86 ? mix(-25.0, -6.2, spot.x / 0.86) : mix(${(FENCE - 1.4).toFixed(1)}, ${(FENCE + 1.4).toFixed(1)}, (spot.x - 0.86) / 0.14))`;
  const grown = [
    meadow({ ...lie, tufts: light ? 3000 : 14000, tall: 0.24, thick: `smoothstep(4.6, 5.3, ${off}) * mix(0.7, 1.3, ${rough}) * (mP.x > ${HAY.toFixed(1)} ? 0.4 : 1.0)${unpaved}` }),
    meadow({ ...lie, band, tufts: light ? 4200 : 9000, tall: 0.46, limp: 0.4, thick: `${rough}${unpaved}`, name: "rough" }),
    // Every kind keeps to patches of its own, which come round again after a lap.
    ...(
      [
        ["fescue", 6500, 2600, 13, 0.21, -0.6],
        ["daisy", 1700, 800, 17, 0.33, 0.12],
        ["lace", 1000, 0, 11, 0.27, 0.25],
        ["clover", 1100, 0, 23, 0.41, 0.15],
      ] as [Herb, number, number, number, number, number][]
    ).flatMap(([kind, many, few, k, across, bar]) =>
      (light ? few : many)
        ? [
            stalks(kind, light ? few : many, {
              ...lie,
              band,
              thick: `${rough} * step(${bar.toFixed(2)} + 0.9 * (spot.z - 0.5), sin(mP.y * ${turns(k)} + 1.7 * sin(mP.x * ${across})) * sin(mP.x * ${(across * 1.7).toFixed(3)} + 1.3 * sin(mP.y * ${turns(2 * k + 5)})))${kind === "fescue" ? unpaved : cleared}`,
            }),
          ]
        : [],
    ),
  ];
  const blow = underfoot(grown, 24);
  for (const g of grown) country.add(g.mesh);
  await breathe();

  // Power line: poles of 11 m with a crossarm and a transformer here and there, wires that hang between them.
  const poles = new THREE.Group();
  const timber = paint("#6f5b45", { rough: 0.95, coat: 0 });
  const wires: number[] = [];
  const px = MIDDLE + 9.8;
  for (let i = 0; i * POLES < 2 * REACH + LAP; i++) {
    const z = -REACH + i * POLES;
    const y = height(px, z);
    cyl(poles, timber, 0.15, 10.6, px, y + 5.3, z, { seg: light ? 6 : 10 });
    box(poles, timber, 2.4, 0.11, 0.09, px, y + 10, z, { r: 0 });
    if (Math.round((z + REACH) / POLES) % 4 === 1) cyl(poles, mats.steel(), 0.24, 0.9, px + 0.42, y + 8.5, z, { seg: 14 });
    for (const [dx, up] of [[-1.1, 10.12], [0, 10.7], [1.1, 10.12], [0, 7.4]] as const) {
      cyl(poles, mats.steel(), 0.035, 0.14, px + dx, y + up, z, { seg: 6 });
      const next = height(px, z + POLES);
      for (let k = 0; k < 8; k++) for (const u of [k / 8, (k + 1) / 8]) wires.push(px + dx, mix(y, next, u) + up + 0.08 - 3.2 * u * (1 - u), z + u * POLES);
    }
  }
  await breathe();
  country.add(bakeFree(poles, { mudTop: 0.6, mudBottom: 0, mud: 0.3, dust: 0.3 }));
  const line = new THREE.LineSegments(new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(wires, 3)), new THREE.LineBasicMaterial({ color: "#23211f" }));
  country.add(line);
  // Fence of the field on the left: posts and three strands.
  await breathe();
  const fence = new THREE.Group();
  const fx = FENCE;
  const step = LAP / 160;
  for (let z = -240; z < 260 + LAP; z += step) bar(fence, timber, v3(fx, height(fx, z) - 0.1, z), v3(fx, height(fx, z) + 1.25, z), 0.055, 5);
  const strands: number[] = [];
  for (let z = -240; z < 260 + LAP; z += step) for (const y of [0.45, 0.8, 1.15]) strands.push(fx, height(fx, z) + y, z, fx, height(fx, z + step) + y, z + step);
  await breathe();
  country.add(bakeFree(fence, { mudTop: 0.6, mudBottom: 0, mud: 0.5, dust: 0.3 }));
  country.add(new THREE.LineSegments(new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(strands, 3)), new THREE.LineBasicMaterial({ color: "#77736c" })));
  await breathe();

  /* ---------- Road ---------- */
  const straight: [number, number][] = [[MIDDLE, -REACH], [MIDDLE, REACH + GRAIN]];
  // The middle of a lane lies at 0, where the wheels are.
  const asphalt = road(straight, { lanes: 2, width: 9.8, lift: -0.062 });
  lane.add(asphalt);
  await breathe();
  const dirt = road(straight, { lanes: 2, width: 9.8, lift: -0.062, marks: false });
  const loose = land({ kind: "gravel", radius: 1 });
  (loose.material as THREE.MeshStandardMaterial).normalScale.setScalar(1.1);
  dirt.traverse((o) => {
    if (o instanceof THREE.Mesh) o.material = loose.material;
  });
  dirt.visible = false;
  lane.add(dirt);
  await breathe();

  /* ---------- Bumps ---------- */
  const patch = new THREE.MeshStandardMaterial({ color: "#2f2f30", roughness: 0.85 });
  const white = new THREE.MeshStandardMaterial({ color: "#e6e2d6", roughness: 0.6 });
  const humps = Array.from({ length: 3 }, () => {
    const h = new THREE.Group();
    h.visible = false;
    group.add(h);
    return { h, at: 0 };
  });
  let turn = 0;
  const hump = (length: number, high: number) => {
    const [n, w] = [28, 3.5];
    const up = (z: number) => (high / 2) * (1 + Math.cos((2 * Math.PI * z) / length));
    const strip = (x0: number, x1: number, z0: number, z1: number, lift: number, skew: number) => {
      const p: number[] = [];
      const ix: number[] = [];
      for (let i = 0; i <= n; i++) for (const [x, k] of [[x0, 0], [x1, 1]] as const) {
        const z = z0 + ((z1 - z0) * i) / n + skew * k;
        p.push(x, (Math.abs(z) < length / 2 ? up(z) : 0) + lift, z);
      }
      for (let i = 0; i < n; i++) ix.push(2 * i, 2 * i + 2, 2 * i + 1, 2 * i + 1, 2 * i + 2, 2 * i + 3);
      const s = new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(p, 3)).setIndex(ix);
      s.computeVertexNormals();
      return s;
    };
    const list = [new THREE.Mesh(strip(-w / 2, w / 2, -length / 2, length / 2, 0.004, 0), patch)];
    // White arrows up the slope that the truck meets first, as on a street's speed hump.
    for (const x of [-1, 1]) for (const s of [-1, 1]) list.push(new THREE.Mesh(strip(Math.min(x, x + s * 0.55), Math.max(x, x + s * 0.55), -length / 2 + 0.15, -length / 2 + 0.55, 0.009, s * 0.7), white));
    for (const m of list) m.receiveShadow = true;
    return list;
  };

  return {
    group,
    at(went) {
      country.position.z = -(went % LAP);
      lane.position.z = -(went % GRAIN);
      for (const b of humps) {
        b.h.position.z = b.at - went;
        if (b.h.position.z < -REACH) b.h.visible = false;
      }
    },
    surface(kind) {
      asphalt.visible = kind !== "gravel";
      dirt.visible = kind === "gravel";
    },
    bump(went, length, high) {
      const b = humps[turn++ % humps.length]!;
      for (const m of [...b.h.children] as THREE.Mesh[]) {
        m.geometry.dispose();
        m.removeFromParent();
      }
      b.h.add(...hump(length, high));
      b.at = went;
      b.h.visible = true;
    },
    blow,
  };
}
