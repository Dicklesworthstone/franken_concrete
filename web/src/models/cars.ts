/**
 * Cars, pickups and vans for kerbs, car parks and open lanes.
 *
 * A body is one skin drawn round the car. Its outline from above is a superellipse, its sides, nose and tail each lean by
 * their own profile, and the wheel arches are cut out of its lower edge as true arcs. Glass sits in frames between real
 * pillars, over seats and a dashboard where the car stands near. Wheels are parts of their own: they turn by the way the
 * car has gone over their radius, and the front ones steer by the bend it drives.
 *
 * Outside sizes, wheelbases and tyres are those of common American models: a sedan of 4.9 m, a crossover of 4.7, a
 * crew-cab pickup of 5.9 with a bed of five and a half feet, a cargo van of 6.0. No maker's shape is copied.
 *
 * Metres. y is up, +z forward, +x to the driver's left.
 */
import * as THREE from "three";
import { bakingFree, bar, box, cyl, mats, node, paint, rng, sphere, v3 } from "./kit";
import { silhouette, type Shadows } from "./gather";
import { clamp01, lerp } from "./maths";
import { TAU, copies, welding, type Detail } from "./pump-parts";
import { alu, bright, chassis, turn } from "./running";
import { type Copies, Sieve } from "./sieve";
import { atOnce } from "./slowly";
import { shadesOf, shadeUnder } from "./under";

export type CarKind = "sedan" | "wagon" | "pickup" | "van";
/** How close a car is seen: beside the camera, along a street, or small in the distance. */
export type Sight = "near" | "street" | "far";

export type Curve = readonly (readonly [number, number])[];
type P = [number, number, number];
/** A window's or a panel's edges along the side: where it begins and ends at the belt, and at the roof. */
type Bay = { of: "glass" | "paint" | "black"; foot: [number, number]; head: [number, number] };

interface Shape {
  long: number;
  /** Half the width of the body, and of the glasshouse at the belt and at the roof. */
  half: number;
  houseFoot: number;
  houseHead: number;
  /** How square the outline is from above, at the nose and at the tail. */
  square: [nose: number, tail: number];
  sill: number;
  /** How far the shoulder rolls in under the glasshouse. */
  shoulder: number;
  /** Height of the shoulder by the distance from the middle of the car. */
  belt: Curve;
  /** How far the skin stands in from the outline, by its height between sill and shoulder. A pickup's leaves room for its bumpers. */
  nose: Curve;
  tail: Curve;
  /** Rise of the bonnet from its edge to the middle. */
  crown: number;
  /** Middle of the windscreen and of the rear window, at the belt and at the roof, and how far their ends sweep back. */
  front: { foot: number; head: number; sweep: [number, number] };
  back: { foot: number; head: number; sweep: [number, number]; of: "glass" | "paint" };
  bays: Bay[];
  roof: number;
  axles: [rear: number, front: number];
  tyre: { r: number; w: number; rim: number };
  arch: number;
  /** The open bed of a pickup, from its tailgate to the cab. */
  bed?: [number, number];
  doors: number[];
  handles: number[];
}

/** How long a car is, and half as wide, m. */
export const sizeOf = (kind: CarKind): { long: number; half: number } => SHAPES[kind];
/** Everything about its form, for `cars-far.ts`. */
export const shapeOf = (kind: CarKind): Shape => SHAPES[kind];
const SHAPES: Record<CarKind, Shape> = {
  sedan: {
    long: 4.9, half: 0.92, houseFoot: 0.8, houseHead: 0.585, square: [5, 5.6], sill: 0.2, shoulder: 0.07,
    belt: [[-2.45, 0.99], [-2.1, 1.05], [-1.5, 1.045], [0.4, 0.97], [1.1, 0.955], [1.9, 0.83], [2.45, 0.67]],
    nose: [[0, 0.13], [0.12, 0.05], [0.3, 0], [0.5, 0.01], [0.7, 0.04], [0.86, 0.085], [0.95, 0.135], [1, 0.22]],
    tail: [[0, 0.15], [0.14, 0.05], [0.32, 0], [0.46, 0.012], [0.52, 0.05], [0.84, 0.045], [0.95, 0.03], [1, 0.08]],
    crown: 0.06,
    front: { foot: 1.2, head: 0.27, sweep: [0.3, 0.13] },
    back: { foot: -1.78, head: -0.98, sweep: [0.2, 0.1], of: "glass" },
    bays: [
      { of: "glass", foot: [0.8, -0.05], head: [0.08, -0.11] },
      { of: "black", foot: [-0.05, -0.15], head: [-0.11, -0.2] },
      { of: "glass", foot: [-0.15, -1.12], head: [-0.2, -0.8] },
    ],
    roof: 1.445, axles: [-1.39, 1.435], tyre: { r: 0.335, w: 0.225, rim: 0.235 }, arch: 0.385,
    doors: [0.86, -0.1, -0.98], handles: [0.06, -0.82],
  },
  wagon: {
    long: 4.7, half: 0.93, houseFoot: 0.83, houseHead: 0.64, square: [5.2, 6.8], sill: 0.25, shoulder: 0.065,
    belt: [[-2.35, 1.08], [-1.2, 1.09], [0.4, 1.05], [1.2, 1.04], [1.9, 0.95], [2.35, 0.8]],
    nose: [[0, 0.12], [0.12, 0.04], [0.28, 0], [0.45, 0.012], [0.6, 0.04], [0.86, 0.07], [1, 0.2]],
    tail: [[0, 0.13], [0.14, 0.03], [0.3, 0], [0.42, 0.012], [0.48, 0.06], [0.9, 0.07], [1, 0.1]],
    crown: 0.06,
    front: { foot: 1.24, head: 0.36, sweep: [0.3, 0.13] },
    back: { foot: -2.2, head: -1.9, sweep: [0.13, 0.1], of: "glass" },
    bays: [
      { of: "glass", foot: [0.85, -0.02], head: [0.17, -0.09] },
      { of: "black", foot: [-0.02, -0.12], head: [-0.09, -0.18] },
      { of: "glass", foot: [-0.12, -0.98], head: [-0.18, -0.92] },
      { of: "black", foot: [-0.98, -1.06], head: [-0.92, -0.99] },
      { of: "glass", foot: [-1.06, -1.72], head: [-0.99, -1.42] },
    ],
    roof: 1.67, axles: [-1.27, 1.43], tyre: { r: 0.355, w: 0.235, rim: 0.24 }, arch: 0.415,
    doors: [0.9, -0.07, -0.98], handles: [0.1, -0.8],
  },
  pickup: {
    long: 5.9, half: 1.0, houseFoot: 0.88, houseHead: 0.7, square: [7, 11], sill: 0.4, shoulder: 0.07,
    belt: [[-2.95, 1.3], [-1.02, 1.3], [0.9, 1.24], [1.7, 1.24], [2.5, 1.19], [2.95, 1.09]],
    nose: [[0, 0.14], [0.1, 0.08], [0.3, 0.08], [0.4, 0.09], [0.9, 0.09], [1, 0.17]],
    tail: [[0, 0.11], [0.1, 0.09], [0.95, 0.09], [1, 0.1]],
    crown: 0.07,
    front: { foot: 1.68, head: 0.86, sweep: [0.24, 0.12] },
    back: { foot: -0.96, head: -0.82, sweep: [0.05, 0.05], of: "glass" },
    bays: [
      { of: "glass", foot: [1.32, 0.22], head: [0.68, 0.18] },
      { of: "black", foot: [0.22, 0.12], head: [0.18, 0.09] },
      { of: "glass", foot: [0.12, -0.74], head: [0.09, -0.66] },
    ],
    roof: 1.95, axles: [-1.7, 1.99], tyre: { r: 0.41, w: 0.275, rim: 0.25 }, arch: 0.49,
    bed: [-2.79, -1.04], doors: [1.38, 0.17, -0.84], handles: [0.34, -0.68],
  },
  van: {
    long: 6.0, half: 1.02, houseFoot: 0.985, houseHead: 0.86, square: [5, 14], sill: 0.36, shoulder: 0.03,
    belt: [[-3, 1.36], [1.4, 1.36], [2.1, 1.3], [2.6, 1.13], [3, 0.94]],
    nose: [[0, 0.1], [0.12, 0.03], [0.3, 0], [0.42, 0.02], [0.8, 0.09], [1, 0.22]],
    tail: [[0, 0.03], [0.1, 0.01], [1, 0.02]],
    crown: 0.05,
    front: { foot: 2.28, head: 1.36, sweep: [0.34, 0.15] },
    back: { foot: -2.95, head: -2.9, sweep: [0.03, 0.03], of: "paint" },
    bays: [{ of: "glass", foot: [1.84, 0.98], head: [1.14, 0.96] }],
    roof: 2.53, axles: [-1.78, 1.97], tyre: { r: 0.36, w: 0.235, rim: 0.215 }, arch: 0.425,
    doors: [1.9, 0.92, -0.42], handles: [1.08, 0.72],
  },
};
/** Where a line is pressed into the doors, as a share of their height. The skin has an edge there. */
const LINE = 0.72;
/** The same inset for all sides: tucked in at the sill, and a finger deep at the line. */
const SIDE: Curve = [[0, 0.06], [0.1, 0.03], [0.28, 0.006], [0.45, 0], [LINE, 0.012], [0.76, 0.006], [1, 0.01]];
/** And the shoulder above, as shares of how far it rolls in. */
const ROLL: Curve = [[0.74, 0], [0.88, 0.2], [0.95, 0.44], [1, 1]];
const read = (c: Curve, x: number) => {
  if (x <= c[0]![0]) return c[0]![1];
  for (let i = 1; i < c.length; i++) if (x <= c[i]![0]) return lerp(c[i - 1]![1], c[i]![1], (x - c[i - 1]![0]) / (c[i]![0] - c[i - 1]![0]));
  return c.at(-1)![1];
};

/**
 * A skin over the left half and its mirror image over the right. Columns run from the nose back, rows from below up and
 * on to the middle, which faces the skin outward. Points on the middle line look straight up or ahead.
 */
function skin(parent: THREE.Object3D, m: THREE.Material, columns: number, rows: number, at: (c: number, r: number) => P, both = true) {
  const n = columns * rows;
  const [pos, nrm, index] = [new Float32Array(n * 6), new Float32Array(n * 6), [] as number[]];
  for (let c = 0; c < columns; c++) for (let r = 0; r < rows; r++) pos.set(at(c, r), (c * rows + r) * 3);
  const [a, b, q] = [v3(), v3(), v3()];
  const get = (v: THREE.Vector3, i: number) => v.fromArray(pos, i * 3);
  const face = (i: number, j: number, k: number) => {
    get(q, i);
    get(a, j).sub(q);
    get(b, k).sub(q);
    a.cross(b);
    if (a.lengthSq() < 1e-14) return;
    index.push(i, j, k);
    for (const v of [i, j, k]) for (let d = 0; d < 3; d++) nrm[v * 3 + d]! += a.getComponent(d);
  };
  for (let c = 0; c + 1 < columns; c++)
    for (let r = 0; r + 1 < rows; r++) {
      const [i, j] = [c * rows + r, (c + 1) * rows + r];
      face(i, j, j + 1);
      face(i, j + 1, i + 1);
    }
  for (let i = 0; i < n; i++) {
    a.fromArray(nrm, i * 3);
    if (Math.abs(pos[i * 3]!) < 1e-4) a.x = 0;
    a.normalize().toArray(nrm, i * 3);
    pos.set([-pos[i * 3]!, pos[i * 3 + 1]!, pos[i * 3 + 2]!], (n + i) * 3);
    nrm.set([-a.x, a.y, a.z], (n + i) * 3);
  }
  const half = index.length;
  if (both) for (let i = 0; i < half; i += 3) index.push(n + index[i]!, n + index[i + 2]!, n + index[i + 1]!);
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.BufferAttribute(both ? pos : pos.slice(0, n * 3), 3));
  g.setAttribute("normal", new THREE.BufferAttribute(both ? nrm : nrm.slice(0, n * 3), 3));
  g.setIndex(index);
  const mesh = new THREE.Mesh(g, m);
  parent.add(mesh);
  return mesh;
}

/* ---------- Materials ---------- */

/** Stands for the car's own colour until the painted parts are joined. */
const COAT = new THREE.MeshStandardMaterial();
const black = () => paint("#101112", { rough: 0.35, coat: 0.5, variation: 0.2 });
const plastic = () => paint("#1b1c1d", { rough: 0.78, coat: 0, variation: 0.3 });
const cloth = () => paint("#2a2b2d", { rough: 0.95, coat: 0, variation: 0.3 });
const red = () => paint("#b3141a", { rough: 0.08, coat: 1, variation: 0 });
const clear = () => paint("#c9d0d4", { rough: 0.06, coat: 1, metal: 0.55, variation: 0 });
const housing = () => paint("#7d878d", { rough: 0.16, coat: 1, metal: 0.7, variation: 0 });
const white = () => paint("#dcddd8", { rough: 0.4, coat: 0.3, variation: 0 });
const dark = () => paint("#0b0b0c", { rough: 0.95, coat: 0, variation: 0 });
let tint: THREE.MeshStandardMaterial | undefined;
/** Privacy glass that shows the seats behind it and the sky on it. */
const tinted = () => (tint ??= Object.assign(new THREE.MeshStandardMaterial({ name: "car glass", color: "#0d1415", roughness: 0.03, metalness: 0, envMapIntensity: 1.5, transparent: true, opacity: 0.62 }), { depthWrite: false }));

/* ---------- The body ---------- */

const DETAIL: Record<Sight, Detail> = {
  near: { fine: true, seg: (n) => n, grain: 0 },
  street: { fine: false, round: true, seg: (n) => Math.max(8, Math.round(n * 0.4)), grain: 0 },
  far: { fine: false, seg: (n) => Math.max(6, Math.round(n * 0.25)), grain: 0 },
};

function body(kind: CarKind, sight: Sight): [coat: THREE.Group, trim: THREE.Group] {
  const s = SHAPES[kind];
  const near = sight === "near";
  const far = sight === "far";
  const by = <T>(n: T, m: T, f: T): T => (near ? n : far ? f : m);
  const [coat, trim] = [new THREE.Group(), new THREE.Group()];
  const l = s.long / 2;
  const glass = near ? tinted() : mats.glass();

  /* The outline from above, by an angle that runs from the nose (0) round the left side to the tail (half a turn). */
  const outline = (t: number) => {
    const [c, e] = [Math.cos(t), t < Math.PI / 2 ? s.square[0] : s.square[1]];
    const [x, z] = [s.half * Math.sin(t) ** (2 / e), Math.sign(c) * l * Math.abs(c) ** (2 / e)];
    const [nx, nz] = [(x / s.half) ** (e - 1) / s.half, (Math.sign(c) * (Math.abs(z) / l) ** (e - 1)) / l];
    const q = Math.hypot(nx, nz);
    return { x, z, nx: nx / q, nz: nz / q };
  };
  const atZ = (z: number) => {
    const e = z > 0 ? s.square[0] : s.square[1];
    const t = Math.acos(clamp01(Math.abs(z) / l) ** (e / 2));
    return z > 0 ? t : Math.PI - t;
  };
  const atX = (x: number, front: boolean) => {
    const t = Math.asin(clamp01(x / s.half) ** (s.square[front ? 0 : 1] / 2));
    return front ? t : Math.PI - t;
  };
  const beltAt = (z: number) => read(s.belt, z);
  /** A point of the skin: round the car by angle, up it by the share of the way from sill to shoulder. */
  const on = (t: number, h: number, lift = 0): P => {
    const o = outline(t);
    const inset = (h: number) => (read(SIDE, h) + s.shoulder * read(ROLL, h)) * o.nx ** 2 + read(o.nz > 0 ? s.nose : s.tail, h) * o.nz ** 2;
    const d = inset(h) - lift;
    return [Math.max(0, o.x - o.nx * d), lerp(s.sill, beltAt(o.z - o.nz * inset(1)), h), o.z - o.nz * d];
  };
  const cabBack = s.back.foot - 0.02;
  /** Half the width of what stands on the shoulder at `z`: the glasshouse, or the open bed. */
  const inner = (z: number) => {
    if (s.bed && z > s.bed[0] && z < s.bed[1]) return s.half - 0.19;
    const { front: f, back: b } = s;
    if (z > f.foot || z < b.foot) return 0;
    const end = z > f.foot - f.sweep[0] ? Math.sqrt((f.foot - z) / f.sweep[0]) : z < b.foot + b.sweep[0] ? Math.sqrt((z - b.foot) / b.sweep[0]) : 1;
    return end * (s.houseFoot - 0.02);
  };
  const noseEnd = l - read(s.nose, 1);
  /** Height of the bonnet, the boot lid or the shoulder at a point of it. `edge` is where it meets the skin. */
  const topAt = (z: number, x: number, edge: number) => {
    const back = clamp01((noseEnd - z) / 0.8);
    const rise = s.crown * back * (2 - back) * (z < cabBack ? (s.bed ? 0 : clamp01((z + l) / 0.4)) : 1);
    return beltAt(z) + rise * (1 - (x / Math.max(edge, 0.01)) ** 2);
  };

  /* Where the skin's columns stand: at the ends by width, along the sides by length, and close together in the arches. */
  const columns: { t: number; low: number }[] = [];
  for (const x of by([0, 0.12, 0.25, 0.4, 0.55, 0.68, 0.78, 0.86, 0.92, 0.96], [0, 0.3, 0.58, 0.78, 0.9, 0.96], [0, 0.5, 0.85])) for (const front of [true, false]) {
    const t = atX(x * s.half, front);
    if (s.axles.every((a) => Math.abs(outline(t).z - a) > s.arch + 0.01)) columns.push({ t, low: s.sill });
  }
  const reach = by(0.13, 0.28, 0.6);
  const [r, R] = [s.tyre.r, s.arch];
  for (let z = -l * 0.82; z < l * 0.82; z += reach) if (s.axles.every((a) => Math.abs(z - a) > R + 0.04)) columns.push({ t: atZ(z), low: s.sill });
  const steps = by(18, 10, 6);
  for (const a of s.axles) {
    for (const k of [1, -1]) columns.push({ t: atZ(a + k * (R + 0.0008)), low: s.sill });
    for (let i = 0; i <= steps; i++) {
      const w = (i / steps) * Math.PI;
      columns.push({ t: atZ(a + Math.cos(w) * R), low: r + Math.sin(w) * R });
    }
  }
  if (s.bed) for (const z of s.bed) for (const k of [1, -1]) columns.push({ t: atZ(z + k * 0.0008), low: s.sill });
  columns.sort((p, q) => p.t - q.t);
  const lows = by([0, 0.12, 0.25, 0.4, 0.55, 0.7, 0.85, 1], [0, 0.18, 0.45, 0.75, 1], [0, 0.5, 1]);
  skin(coat, COAT, columns.length, lows.length, (c, i) => {
    const { t, low } = columns[c]!;
    const y0 = clamp01((low - s.sill) / (beltAt(outline(t).z) - s.sill));
    return on(t, lerp(y0, LINE, lows[i]!));
  });
  /* Across nose and tail the skin's upper edge runs nearly straight, so the lines over the bonnet and the lid are spread evenly from there. */
  const rims = columns.map(({ t }) => on(t, 1));
  const middle = rims.map(([, , z], c) => {
    const o = outline(columns[c]!.t);
    const front = o.z > 0;
    const limit = s.half * 0.9;
    if (o.x > limit) return z;
    const corner = front ? rims.find((_, i) => outline(columns[i]!.t).x > limit)! : rims.findLast((_, i) => outline(columns[i]!.t).x > limit)!;
    return lerp((front ? rims[0]! : rims.at(-1)!)[2], corner[2], (o.x / limit) ** 2);
  });
  const highs = by([LINE, 0.76, 0.82, 0.88, 0.93, 0.97, 1], [LINE, 0.82, 0.93, 1], [LINE, 0.9, 1]);
  const over = by([0.05, 0.14, 0.3, 0.5, 0.75, 1], [0.12, 0.5, 1], [0.25, 1]);
  skin(coat, COAT, columns.length, highs.length + over.length, (c, i) => {
    const { t } = columns[c]!;
    if (i < highs.length) return on(t, highs[i]!);
    const k = over[i - highs.length]!;
    const [x, , z0] = rims[c]!;
    const z = lerp(z0, middle[c]!, k);
    const at = lerp(x, Math.min(x, inner(z0)), k);
    return [at, topAt(z, at, x), z];
  });

  /** A piece laid on the skin between two angles and two heights, each height given at both ends of the piece. */
  const laid = (parent: THREE.Object3D, m: THREE.Material, [t0, t1]: [number, number], [a0, a1]: [number, number], [b0, b1]: [number, number], lift = 0.004, thick = false, n = by(16, 7, 3)) => {
    const tall = by(6, 3, 2);
    const rows = thick ? [[0, 0], [0.04, 1], [0.5, 1], [0.96, 1], [1, 0]] : Array.from({ length: tall + 1 }, (_, i) => [i / tall, 1]);
    return skin(parent, m, n + 1, rows.length, (c, i) => {
      const k = c / n;
      const [h, up] = rows[i]! as [number, number];
      return on(lerp(t0, t1, k), lerp(lerp(a0, a1, k), lerp(b0, b1, k), h), up * lift);
    });
  };

  /* ---------- Glasshouse ---------- */

  const [f, b] = [s.front, s.back];
  const lid = s.roof - 0.06;
  type Edge = [foot: P, head: P];
  const wide = (z: number) => Math.min(s.houseFoot, on(atZ(z), 1)[0] - 0.001);
  const ends = (x: number, e: typeof f | typeof b, dir: number): Edge => {
    const [x0, x1] = [x * (wide(e.foot - dir * e.sweep[0]) - 0.03), x * (s.houseHead - 0.03)];
    const [z0, z1] = [e.foot - dir * e.sweep[0] * x * x, e.head - dir * e.sweep[1] * x * x];
    return [[x0, topAt(z0, x0, s.half - 0.07) - 0.012, z0], [x1, lid, z1]];
  };
  const side = (z0: number, z1: number): Edge => [
    [wide(z0), topAt(z0, wide(z0), s.half - 0.07) - 0.012, z0],
    [s.houseHead, lid, z1],
  ];
  const mix = (p: P, q: P, k: number): P => [lerp(p[0], q[0], k), lerp(p[1], q[1], k), lerp(p[2], q[2], k)];
  /** Upper ends of all pieces from the front round to the back: the edge the roof hangs on. */
  const eaves: P[] = [];
  /** One piece of the wall between two edges, curved outward a little like real glass. */
  const piece = (of: Bay["of"], edges: Edge[], ahead: number) => {
    const up = by([0, 0.045, 0.3, 0.6, 0.93, 1], [0, 0.06, 0.92, 1], [0, 1]);
    const widest = Math.max(...edges.map((e) => e[0][0]));
    const bulge = (e: Edge, h: number, lift = 0): P => {
      const p = mix(e[0], e[1], h);
      const o = 0.02 * 4 * h * (1 - h) + lift;
      // Straight ahead in the middle of a screen, and sideways where it meets the pillar.
      const k = ahead ? clamp01(e[0][0] / widest) : 1;
      return [p[0] + k * o, p[1], p[2] + ahead * (1 - k * k) * o];
    };
    for (const e of edges) eaves.push(e[1]);
    const wall = (parent: THREE.Object3D, m: THREE.Material, list: Edge[], rows: number[], lift = 0) => skin(parent, m, list.length, rows.length, (c, i) => bulge(list[c]!, rows[i]!, lift));
    if (of === "paint") return void wall(coat, COAT, edges, up);
    if (of === "black") return void wall(trim, black(), edges, up);
    if (far) return void wall(trim, glass, edges, up);
    // Glass in its frame: a black seal below, a strip of the body above, and a black edge on each side.
    wall(trim, black(), edges, up.slice(0, 2));
    wall(coat, COAT, edges, up.slice(-2));
    const [first, last] = [edges[0]!, edges.at(-1)!];
    const long = Math.hypot(first[0][0] - last[0][0], first[0][2] - last[0][2]);
    const rim = Math.min(0.2, 0.025 / long);
    const cut = (p: Edge, q: Edge, k: number): Edge => [mix(p[0], q[0], k), mix(p[1], q[1], k)];
    const [start, end] = [ahead ? first : cut(first, edges[1]!, rim * (edges.length - 1)), cut(last, edges.at(-2)!, rim * (edges.length - 1))];
    const mid = up.slice(1, -1);
    if (!ahead) wall(trim, black(), [first, start], mid);
    wall(trim, black(), [end, last], mid);
    wall(trim, glass, [start, ...edges.slice(1, -1), end], mid).userData.noShadow = near;
  };
  const across = by([0, 0.2, 0.4, 0.6, 0.8, 1], [0, 0.35, 0.7, 1], [0, 0.6, 1]);
  const corner = (p: Edge, q: Edge): Edge[] => {
    const n = by(4, 2, 1);
    return Array.from({ length: n + 1 }, (_, i) => {
      const k = i / n;
      // Round the corner both edges point at.
      const bend = (a: P, c: P): P => {
        const w: P = [Math.max(a[0], c[0]), lerp(a[1], c[1], 0.5), Math.abs(a[0]) < Math.abs(c[0]) ? a[2] : c[2]];
        return mix(mix(a, w, k), mix(w, c, k), k);
      };
      return [bend(p[0], q[0]), bend(p[1], q[1])];
    });
  };
  piece("glass", across.map((x) => ends(x, f, 1)), 1);
  const bays = s.bays.map((bay) => ({ of: bay.of, a: side(bay.foot[0], bay.head[0]), z: side(bay.foot[1], bay.head[1]) }));
  piece("paint", corner(ends(1, f, 1), bays[0]!.a), 0);
  for (const bay of bays) {
    const n = bay.of === "black" ? 1 : by(4, 2, 1);
    piece(bay.of, Array.from({ length: n + 1 }, (_, i) => [mix(bay.a[0], bay.z[0], i / n), mix(bay.a[1], bay.z[1], i / n)] as Edge), 0);
  }
  const tailEnd = ends(1, b, -1);
  const post = side(tailEnd[0][2] + 0.07, tailEnd[1][2] + 0.06);
  const last = s.bays.at(-1)!;
  const span = by(8, 5, 2);
  piece("paint", Array.from({ length: span + 1 }, (_, i) => {
    // Closer together toward the corner.
    const k = 1 - (1 - i / span) ** 2;
    return side(lerp(last.foot[1], post[0][2], k), lerp(last.head[1], post[1][2], k));
  }), 0);
  piece("paint", corner(post, tailEnd), 0);
  piece(b.of, [...across].reverse().map((x) => ends(x, b, -1)), -1);
  // The roof: rounded over its edge, then nearly flat.
  const rise = by([0, 0.03, 0.09, 0.2, 0.45, 1], [0, 0.07, 0.3, 1], [0, 0.2, 1]);
  const eased = (u: number) => clamp01(u) * (2 - clamp01(u));
  skin(coat, COAT, eaves.length, rise.length, (c, i) => {
    const [x0, y, z] = eaves[c]!;
    const x = x0 * (1 - rise[i]!);
    // It rises by how far a point stands from the side, and from the screens, whose edges bow.
    const out = clamp01(x / (s.houseHead - 0.03)) ** 2;
    const within = Math.min(f.head - f.sweep[1] * out - z, z - b.head - b.sweep[1] * out);
    return [x, y + 0.06 * (1 - clamp01(x / s.houseHead) ** 3) * eased(within / 0.4), z];
  });

  /* ---------- Wheel arches, floor and what shows below ---------- */

  const well = by(16, 8, 5);
  const deep = s.half - s.tyre.w - 0.12;
  for (const a of s.axles) {
    const rim = (i: number, x: number): P => {
      const w = (i / well) * Math.PI;
      return [x, i === 0 || i === well ? s.sill : r + Math.sin(w) * R, a + Math.cos(w) * R];
    };
    // Seen from the wheel: its roof looks down, its back wall looks out.
    skin(trim, dark(), well + 1, 2, (c, i) => rim(well - c, i ? deep : on(atZ(rim(well - c, 0)[2]), 0.3)[0] - 0.004));
    skin(trim, dark(), well + 1, 2, (c, i) => (i ? rim(c, deep) : [deep, s.sill, rim(c, deep)[2]]));
    // The lip, which on a crossover and a pickup is a broad one of black plastic.
    const broad = kind === "wagon" || kind === "pickup";
    if (!far)
      skin(broad ? trim : coat, broad ? plastic() : COAT, well + 1, 3, (c, i) => {
        const w = (c / well) * Math.PI;
        const q = R + [0, 0.012, broad ? 0.055 : 0.028][i]!;
        const [y, z] = [Math.max(s.sill, r + Math.sin(w) * q), a + Math.cos(w) * q];
        const h = clamp01((y - s.sill) / (beltAt(z) - s.sill));
        return [on(atZ(z), h, [-0.012, broad ? 0.016 : 0.009, 0.001][i]!)[0], y, z];
      });
  }
  // The floor closes the skin from below, and narrows between the wheels.
  skin(trim, dark(), columns.length, 2, (c, i) => {
    const { t, low } = columns[c]!;
    const [x, y, z] = on(t, 0);
    return i ? [low > s.sill ? Math.min(x, deep) : x, y, z] : [0, y, z];
  });
  if (kind === "pickup" || kind === "van") {
    const [rear] = s.axles;
    cyl(trim, chassis, 0.045, s.half * 1.5, 0, r, rear, { axis: "x", seg: by(16, 8, 6) });
    if (!far) {
      box(trim, chassis, 0.3, 0.26, 0.3, 0.08, r, rear, { r: 0.08 });
      for (const k of [1, -1]) box(trim, chassis, 0.08, 0.13, s.long - 0.9, k * 0.42, s.sill - 0.03, 0);
      box(trim, plastic(), 0.5, 0.2, 0.7, -0.35, s.sill - 0.02, -0.4);
    }
  }
  // Steps below the doors of a pickup, and the black sills of the others.
  if (kind === "pickup" && !far) for (const k of [1, -1]) box(trim, plastic(), 0.15, 0.045, 2.15, k * (s.half - 0.02), s.sill - 0.04, 0.22, { r: 0.015 });
  if (kind === "wagon" && !far) laid(trim, plastic(), [atZ(s.axles[1] - R - 0.01), atZ(s.axles[0] + R + 0.01)], [0.01, 0.01], [0.16, 0.16], 0.008);

  /* ---------- Nose and tail ---------- */

  const truck = kind === "pickup";
  const [F, T] = [(x: number) => atX(x * s.half, true), (x: number) => atX(x * s.half, false)];
  const Z = atZ;
  const lampTop = { sedan: 0.86, wagon: 0.88, pickup: 0.9, van: 0.86 }[kind];
  const lampLow = { sedan: 0.68, wagon: 0.72, pickup: 0.62, van: 0.56 }[kind];
  const inside = { sedan: 0.6, wagon: 0.62, pickup: 0.68, van: 0.64 }[kind];
  const wrap = Z(l - { sedan: 0.62, wagon: 0.55, pickup: 0.3, van: 0.6 }[kind]);
  laid(trim, housing(), [F(inside), wrap], [lampLow, lampLow + 0.1], [lampTop - 0.02, lampTop + 0.04], 0.005);
  if (!far) {
    // Two reflectors behind each lens, and the strip of the daytime light.
    const lens = (x: number, h: number, size: number) => {
      const p = on(F(x), h, -0.72 * size);
      for (const k of [1, -1]) sphere(trim, clear(), size, k * p[0], p[1], p[2], { seg: by(22, 10, 6) });
    };
    const mid = (lampLow + lampTop) / 2;
    lens(inside + 0.09, mid, truck ? 0.07 : 0.05);
    lens(inside + 0.2, mid + 0.02, truck ? 0.06 : 0.045);
    laid(trim, clear(), [F(inside + 0.02), lerp(F(inside), wrap, 0.92)], [lampLow + 0.015, lampLow + 0.105], [lampLow + 0.045, lampLow + 0.135], 0.009);
  }
  const grille: [number, number] = { sedan: [0.44, 0.72], wagon: [0.5, 0.84], pickup: [0.44, 0.87], van: [0.5, 0.74] }[kind] as [number, number];
  laid(trim, dark(), [0, F(inside - 0.03)], [grille[0], grille[0] + 0.03], [grille[1], grille[1] - 0.04], 0.004);
  if (!far) {
    const bars = by(truck ? 5 : 7, 3, 0);
    for (let i = 0; i < bars; i++) {
      const h = lerp(grille[0] + 0.03, grille[1] - 0.05, (i + 0.5) / bars);
      const w = ((grille[1] - grille[0]) / bars) * 0.22;
      laid(trim, truck ? bright : black(), [0, F(inside - 0.05)], [h - w, h - w + 0.012], [h + w, h + w - 0.004], 0.011);
    }
    const [x, y, z] = on(0, lerp(grille[0], grille[1], 0.55), 0.018);
    cyl(trim, bright, truck ? 0.075 : 0.05, 0.012, x, y, z, { axis: "z", seg: by(24, 10, 6) });
  }
  if (truck) {
    // Bright bumpers that stand clear of the body, with their steps and the tow hitch.
    laid(trim, bright, [0, Z(l - 0.42)], [0.04, 0.08], [0.33, 0.31], 0.075, true, by(12, 6, 3));
    laid(trim, plastic(), [0, F(0.52)], [0.09, 0.09], [0.21, 0.21], 0.079);
    laid(trim, bright, [Z(-l + 0.12), Math.PI], [0.03, 0.03], [0.25, 0.25], 0.1, true, by(10, 6, 3));
    laid(trim, plastic(), [T(0.62), Math.PI], [0.25, 0.25], [0.262, 0.262], 0.1, true);
    if (!far) box(trim, chassis, 0.09, 0.09, 0.2, 0, s.sill - 0.02, -l + 0.115, { r: 0.01 });
  } else {
    laid(trim, dark(), [0, F(0.72)], [0.08, 0.1], [0.27, 0.22], 0.004);
    laid(trim, plastic(), [T(0.86), Math.PI], [0.02, 0.02], [0.17, 0.17], 0.005);
  }
  // Tail lamps: tall ones at the corners of a pickup and a van, wide ones on the others.
  if (truck || kind === "van") laid(trim, red(), [Z(-l + (truck ? 0.13 : 0.12)), T(truck ? 0.84 : 0.87)], [0.5, 0.5], [0.95, 0.95], 0.006);
  else laid(trim, red(), [Z(-l + 0.42), T(0.5)], [0.74, 0.66], [0.9, 0.9], 0.006);
  if (!far) {
    if (kind === "wagon" || kind === "sedan") laid(trim, red(), [T(0.5), Math.PI], [0.8, 0.8], [0.86, 0.86], 0.006);
    laid(trim, clear(), [T(0.8), T(kind === "van" || truck ? 0.76 : 0.6)], [0.7, 0.7], [0.76, 0.76], 0.009);
    for (const k of [1, -1]) if (!truck) box(trim, red(), 0.12, 0.03, 0.01, k * s.half * 0.66, on(T(0.66), 0.13)[1], on(T(0.66), 0.13)[2] - 0.004, { r: 0.004 });
  }
  const h = truck ? 0.15 : 0.6;
  const plate = on(Math.PI, h, truck ? 0.108 : 0.008);
  box(trim, white(), 0.305, 0.152, 0.008, 0, plate[1], plate[2], { r: 0.003 });
  if (near) box(trim, plastic(), 0.33, 0.175, 0.006, 0, plate[1], plate[2] + 0.004, { r: 0.003 });
  if (!truck && kind !== "van" && !far) for (const k of kind === "sedan" ? [1, -1] : [1]) cyl(trim, bright, 0.035, 0.14, k * 0.52, s.sill + 0.02, -l + 0.2, { axis: "z", seg: by(20, 8, 6) });

  /* ---------- Doors, handles, mirrors, wipers ---------- */

  if (near) {
    // Gaps round the doors: down the skin, and along the sill.
    const gap = (z: number, h0 = 0.05, h1 = 1) => laid(trim, dark(), [Z(z + 0.0035), Z(z - 0.0035)], [h0, h0], [h1, h1], 0.0012, false, 1);
    const rows = 14;
    for (const z of s.doors) {
      const arch = s.axles.map((a) => Math.abs(z - a)).find((d) => d < R + 0.03);
      const low = arch === undefined ? 0.05 : (r + Math.sqrt((R + 0.03) ** 2 - arch ** 2) - s.sill) / (beltAt(z) - s.sill);
      for (let i = 0; i < rows; i++) gap(z, lerp(low, 1, i / rows), lerp(low, 1, (i + 1) / rows));
    }
    laid(trim, dark(), [Z(Math.min(s.doors[0]!, s.axles[1] - R - 0.02)), Z(Math.max(s.doors.at(-1)!, s.axles[0] + R + 0.02))], [0.05, 0.05], [0.057, 0.057], 0.0012, false, 12);
    // The gap round the bonnet.
    const n = 16;
    skin(trim, dark(), n + 1, 2, (c, i) => {
      const z = lerp(noseEnd - 0.12, f.foot - f.sweep[0] * 0.8, c / n);
      const edge = on(Z(z), 1)[0];
      const x = edge * 0.87 - i * 0.007;
      return [x, topAt(z, x, edge) + 0.0015, z];
    });
  }
  if (!far) {
    for (const z of s.handles) {
      const p = on(Z(z), 0.84, 0.016);
      for (const k of [1, -1]) box(truck ? trim : coat, truck ? plastic() : COAT, 0.026, 0.026, 0.19, k * p[0], p[1], p[2], { r: 0.011, seg: by(2, 1, 1) });
    }
    if (kind === "van") {
      // The rail its side door slides on, on the kerb side, and the gap between the rear doors.
      const [p, q] = [on(Z(-0.5), 0.86, 0.004), on(Z(-2.1), 0.86, 0.004)];
      box(trim, dark(), 0.012, 0.03, 1.6, -(p[0] + q[0]) / 2, p[1], (p[2] + q[2]) / 2, { r: 0 });
      box(trim, dark(), 0.012, 1.85, 0.012, 0, 1.45, -l + 0.02, { r: 0 });
    }
    if (truck) for (const [h0, h1] of [[0.3, 0.31], [0.97, 0.985]] as const) laid(trim, dark(), [T(0.8), Math.PI], [h0, h0], [h1, h1], 0.002);
  }
  const mirror = bays[0]!.a[0];
  const big = truck || kind === "van" ? 1.45 : 1;
  for (const k of [1, -1]) {
    const at = node(trim, k * (s.half + 0.06 * big), mirror[1] + 0.1 * big, mirror[2] - 0.1);
    const shell = node(coat, k * (s.half + 0.06 * big), mirror[1] + 0.1 * big, mirror[2] - 0.1);
    box(shell, COAT, 0.21, 0.135 * big, 0.1, 0, 0, 0.02, { r: 0.045, seg: by(3, 1, 1) });
    box(at, black(), 0.19, 0.115 * big, 0.02, 0, 0, -0.035, { r: 0.008 });
    if (!far) box(at, bright, 0.165, 0.095 * big, 0.006, 0, 0, -0.046, { r: 0.002 });
    if (!far) box(at, black(), 0.13, 0.03, 0.05, -k * 0.12, -0.05 * big, 0.02, { r: 0.01 });
  }
  const screen = (x: number, h: number): P => {
    const e = ends(Math.abs(x), f, 1);
    const p = mix(e[0], e[1], h);
    return [Math.sign(x) * p[0], p[1], p[2] + 0.018 + 0.08 * h * (1 - h)];
  };
  if (near) {
    for (const [a, z] of [[0.62, -0.02], [-0.12, -0.72]] as const) {
      const line = [0, 0.33, 0.67, 1].map((k) => v3(...screen(lerp(a, z, k), 0.055 + 0.05 * k)));
      for (let i = 0; i < 3; i++) bar(trim, black(), line[i]!, line[i + 1]!, 0.008, 6);
    }
    if (kind !== "van") {
      const z = b.head + 0.28;
      const fin = skin(coat, COAT, 5, 4, (c, i) => [0.022 * Math.sin((c / 4) * Math.PI) * (1 - i / 3.4), s.roof - 0.012 + (i / 3) * 0.062, z + lerp(0.1, -0.06, c / 4) - (i / 3) * 0.07]);
      fin.userData.noShadow = true;
    }
  }
  if (kind === "wagon" && !far)
    for (const k of [1, -1]) {
      const [y, x] = [s.roof + 0.03, s.houseHead * 0.93];
      bar(trim, plastic(), v3(k * x, y, 0.02), v3(k * x, y, -1.62), 0.017, by(10, 5, 4));
      for (const z of [0.02, -0.8, -1.62]) box(trim, plastic(), 0.03, 0.07, 0.12, k * x, y - 0.035, z, { r: 0.01 });
    }

  /* ---------- The bed ---------- */

  if (s.bed) {
    const [z0, z1] = s.bed;
    const [w, low] = [s.half - 0.19, 0.76];
    const tall = beltAt(-2) - 0.004;
    // Walls look inward, so that their columns run the other way.
    skin(trim, plastic(), 2, 2, (c, i) => [w, i ? tall : low, c ? z1 : z0]);
    skin(trim, plastic(), 2, 2, (c, i) => [c ? w : 0, i ? tall : low, z0]);
    skin(trim, plastic(), 2, 2, (c, i) => [c ? 0 : w, i ? tall : low, z1]);
    skin(trim, plastic(), 2, 2, (c, i) => [i ? 0 : w, low, c ? z0 : z1]);
    if (!far) {
      const ribs = by(11, 5, 0);
      for (let i = 0; i < ribs; i++) box(trim, plastic(), 0.06, 0.02, z1 - z0 - 0.06, lerp(-w + 0.12, w - 0.12, i / (ribs - 1)), low + 0.008, (z0 + z1) / 2, { r: 0.006 });
      // The boxes over the wheels.
      for (const k of [1, -1]) box(trim, plastic(), 0.2, 0.24, 0.95, k * (w - 0.08), low + 0.1, s.axles[0], { r: 0.05 });
    }
  }

  /* ---------- Inside, where the glass lets one see it ---------- */

  if (near) {
    const seat = beltAt(0) - (truck || kind === "van" ? 0.3 : 0.38);
    box(trim, cloth(), (s.houseFoot - 0.05) * 2, 0.05, f.foot - b.foot - 0.4, 0, seat - 0.2, (f.foot + b.foot) / 2, { r: 0.01 });
    const dash = f.foot - f.sweep[0] - 0.28;
    box(trim, plastic(), (s.houseFoot - 0.06) * 2, 0.2, 0.5, 0, beltAt(dash) - 0.1, dash, { r: 0.07, seg: 3 });
    const driver = dash - 0.62;
    const chair = (x: number, z: number, w: number) => {
      box(trim, cloth(), w, 0.16, 0.5, x, seat, z, { r: 0.06, seg: 2 });
      box(trim, cloth(), w, 0.62, 0.15, x, seat + 0.33, z - 0.3, { r: 0.06, seg: 2, rx: -0.2 });
    };
    for (const k of [1, -1]) {
      chair(k * 0.37, driver, 0.5);
      box(trim, cloth(), 0.25, 0.17, 0.09, k * 0.37, seat + (kind === "sedan" ? 0.67 : 0.74), driver - 0.4, { r: 0.04, seg: 2 });
    }
    if (kind !== "van") {
      chair(0, driver - 0.86, 1.14);
      for (const k of [1, -1]) box(trim, cloth(), 0.24, 0.12, 0.08, k * 0.37, seat + (kind === "sedan" ? 0.6 : 0.7), driver - 1.2, { r: 0.04, seg: 2 });
    } else {
      box(trim, cloth(), (s.houseHead - 0.02) * 2, 1.75, 0.04, 0, 1.55, driver - 0.55, { r: 0 });
      box(trim, cloth(), (s.houseFoot - 0.04) * 2, 0.7, 0.04, 0, 1.05, driver - 0.55, { r: 0 });
    }
    box(trim, black(), 0.24, 0.065, 0.03, 0, s.roof - 0.16, f.head + 0.03, { r: 0.012 });
    const wheel = new THREE.Mesh(new THREE.TorusGeometry(0.185, 0.016, 8, 28), black());
    wheel.position.set(0.37, beltAt(dash) + 0.02, dash - 0.32);
    wheel.rotation.x = 0.42;
    trim.add(wheel);
    bar(trim, black(), v3(0.37, beltAt(dash) + 0.02, dash - 0.32), v3(0.37, beltAt(dash) - 0.1, dash - 0.05), 0.03, 8);
  }
  return [coat, trim];
}

/* ---------- Wheels ---------- */

/** One wheel round the x axis, its outer face toward +x. */
function wheel(kind: CarKind, sight: Sight): THREE.Group {
  const { r, w, rim } = SHAPES[kind].tyre;
  const d = DETAIL[sight];
  const g = new THREE.Group();
  const [near, far, seg] = [sight === "near", sight === "far", d.seg(sight === "street" ? 42 : 52)];
  const o = w / 2;
  const tread: [number, number][] = near
    ? [-0.62, -0.2, 0.2, 0.62].flatMap((x, i) => (i === 3 ? [[r, o * x]] : [[r, o * x], [r, o * (x + 0.16)], [r - 0.007, o * (x + 0.17)], [r - 0.007, o * (x + 0.23)], [r, o * (x + 0.24)]]) as [number, number][])
    : [[r, -o * 0.66], [r, o * 0.66]];
  const bead: [number, number][] = [[rim, 0.78], [rim + 0.012, 0.9], [lerp(rim, r, 0.45), 1], [r - 0.022, 0.9], [r - 0.005, 0.76]];
  const shoulder = near ? bead : far ? [bead[1]!, bead[3]!] : [bead[1]!, bead[2]!, bead[3]!];
  const wall = (k: number) => shoulder.map(([q, x]): [number, number] => [q, k * o * x]);
  turn(g, mats.rubber(), [...wall(-1), ...tread, ...wall(1).reverse()], 0, 0, 0, { axis: "x", seg });
  const steel = kind === "van";
  const metal = steel ? paint("#7f8486", { rough: 0.5, coat: 0.2 }) : kind === "sedan" ? bright : alu;
  // The barrel's inside, its lip, and the dark behind the spokes.
  const barrel: [number, number][] = [[rim + 0.012, o * 0.86], [rim - 0.004, o * 0.88], [rim - 0.016, o * 0.8], [rim - 0.03, o * 0.3], [rim - 0.032, -o * 0.5]];
  turn(g, metal, near ? barrel : [barrel[0]!, barrel[2]!, barrel[4]!], 0, 0, 0, { axis: "x", seg });
  turn(g, dark(), [[rim - 0.03, -o * 0.5], [0, -o * 0.5 + 0.001]], 0, 0, 0, { axis: "x", seg });
  if (!far) turn(g, mats.steel(), [[rim * 0.7, -o * 0.12], [rim * 0.7, o * 0.04], [0, o * 0.05]], 0, 0, 0, { axis: "x", seg: d.seg(40) });
  if (near) box(g, chassis, 0.09, 0.16, 0.09, -o * 0.02, 0, -rim * 0.62, { r: 0.02 });
  if (steel) {
    turn(g, metal, [[rim - 0.022, o * 0.4], [rim * 0.78, o * 0.36], [rim * 0.55, o * 0.62], [rim * 0.36, o * 0.62], [rim * 0.3, o * 0.86], [0, o * 0.9]], 0, 0, 0, { axis: "x", seg });
    if (!far) for (let i = 0; i < 8; i++) cyl(g, dark(), 0.022, 0.012, o * 0.46, Math.cos((i / 8) * TAU) * rim * 0.68, Math.sin((i / 8) * TAU) * rim * 0.68, { axis: "x", seg: d.seg(16) });
  } else {
    const n = kind === "pickup" ? 6 : kind === "wagon" || far ? 5 : 10;
    const wide = { pickup: 0.058, wagon: 0.03, sedan: far ? 0.045 : 0.024 }[kind as "pickup"];
    const [hub, reach] = [0.055, rim - 0.02];
    for (let i = 0; i < n; i++) {
      const arm = node(g, 0, 0, 0, { rx: (i / n) * TAU });
      // A crossover's spokes come in pairs.
      for (const k of kind === "wagon" ? [1, -1] : [0]) {
        const spoke = node(arm, o * 0.6, (hub + reach) / 2, k * 0.034, { rz: -0.09, rx: k * 0.11 });
        box(spoke, metal, 0.03, reach - hub + 0.02, wide, 0, 0, 0, { r: near ? 0.007 : 0, seg: 1 });
      }
    }
    turn(g, metal, near ? [[0.082, o * 0.4], [0.078, o * 0.62], [0.05, o * 0.68], [0.03, o * 0.69], [0, o * 0.7]] : [[0.08, o * 0.4], [0.07, o * 0.64], [0, o * 0.7]], 0, 0, 0, { axis: "x", seg: d.seg(32) });
    if (near) for (let i = 0; i < 5; i++) cyl(g, chassis, 0.0105, 0.02, o * 0.66, Math.cos((i / 5) * TAU) * 0.057, Math.sin((i / 5) * TAU) * 0.057, { axis: "x", seg: 6 });
  }
  return g;
}

/* ---------- Many cars ---------- */

const DUST = { mudTop: 0.75, mudBottom: -0.2, mud: 0.22, dust: 0.14, under: 0.3 };
let lacquer: THREE.MeshPhysicalMaterial | undefined;
export const PAINTS = ["#e9e9e6", "#1b1d1f", "#8b8f92", "#c4c7c8", "#5a1a1a", "#1f2f45", "#3d4a3f", "#b9b3a4", "#7a2420", "#2a4c70"];

export interface Parked {
  kind: CarKind;
  x: number;
  z: number;
  /** Turn about y: 0 faces +z. */
  yaw: number;
  color?: string;
}

export interface Cars {
  group: THREE.Group;
  /**
   * Puts car `i` somewhere. Its wheels roll the way it has come since, and steer by the bend it took. On a bridge the road
   * lies at `y`, and `climb` is the angle at which it rises ahead.
   */
  move(i: number, x: number, z: number, yaw: number, y?: number, climb?: number): void;
  /** Gives car `i` another color. */
  paint(i: number, color: string): void;
}
/** The cars of one kind, and the meshes that draw them. */
interface Lot {
  sieve: Sieve;
  /** The soft shades under them reach further, so they are in view longer. */
  under: Sieve;
  painted: Copies[];
  /** What goes where the body goes, and what a wheel turns. */
  bodies: Copies[];
  wheels: Copies[];
}
interface Slot {
  car: Parked;
  color: THREE.Color;
  /** Which one of its kind it is. */
  at: number;
  lot?: Lot;
  x: number;
  z: number;
  yaw: number;
  turned: number;
  steer: number;
}
const shapes = new Map<CarKind, THREE.BufferGeometry>();
/** A car as its shadow shows it: the coarsest body on wheels that point ahead. */
function* plainShape(kind: CarKind): Generator<void, THREE.BufferGeometry> {
  const made = shapes.get(kind);
  if (made) return made;
  const { axles, half, tyre } = SHAPES[kind];
  const all = new THREE.Group().add(...body(kind, "far"));
  yield;
  for (const side of [1, -1])
    for (const z of axles) {
      const w = wheel(kind, "far");
      w.position.set(side * (half - tyre.w / 2 - 0.022), tyre.r - 0.008, z);
      if (side < 0) w.rotation.y = Math.PI;
      all.add(w);
    }
  all.traverse((o) => void (o instanceof THREE.Mesh && (o.castShadow = !o.userData.noShadow)));
  const shape = yield* silhouette(all);
  shapes.set(kind, shape);
  return shape;
}
/** Round a point this high over the road a ball this large holds any car, and a larger one the shade under it too, m. */
export const [WAIST, REACH, SHADED] = [1, 3.6, 7.6];
/**
 * Many cars, in one draw call for each kind's paint, trim and wheels, and one for its glass where they stand near. The
 * graphics card is only given those in view. A plain body of each kind throws the shadows, unless the cars stand near.
 */
export const makeCars = (list: readonly Parked[], sight: Sight, shadows?: Shadows): Cars => atOnce(carsInSteps(list, sight, shadows));
/** The same in short steps. */
export function* carsInSteps(list: readonly Parked[], sight: Sight, shadows: Shadows = sight === "near" ? "own" : "plain"): Generator<void, Cars> {
  const group = new THREE.Group();
  lacquer ??= new THREE.MeshPhysicalMaterial({ name: "lacquer", roughness: 0.32, metalness: 0.15, clearcoat: 1, clearcoatRoughness: 0.05 });
  const random = rng(19);
  const slots: Slot[] = list.map((car) => ({ car, color: new THREE.Color(car.color ?? PAINTS[Math.floor(random() * PAINTS.length)]!), at: 0, x: NaN, z: 0, yaw: 0, turned: 0, steer: 0 }));
  for (const kind of ["sedan", "wagon", "pickup", "van"] as const) {
    const mine = slots.filter((s) => s.car.kind === kind);
    if (!mine.length) continue;
    const [coat, trim] = body(kind, sight);
    yield;
    const shell = yield* bakingFree(coat, DUST);
    for (const m of shell.children as THREE.Mesh[]) {
      m.material = lacquer;
      m.geometry.deleteAttribute("uv");
      m.geometry.deleteAttribute("wear");
    }
    const crowd = new THREE.Group();
    group.add(crowd);
    const sieve = new Sieve(crowd, mine.length);
    const take = (part: THREE.Group, each = 1) => {
      const first = crowd.children.length;
      copies(crowd, part, mine.length * each);
      return (crowd.children.slice(first) as THREE.InstancedMesh[]).map((m) => {
        if (shadows !== "own") m.castShadow = false;
        return sieve.take(m, each);
      });
    };
    const painted = take(shell);
    const rest = take(yield* welding(DETAIL[sight], trim, DUST));
    const wheels = take(yield* welding(DETAIL[sight], wheel(kind, sight), { mudTop: 5, mudBottom: -1, mud: 0.2, dust: 0.2 }), 4);
    const shade = shadesOf(shadeUnder(kind), mine.length);
    const shades = new THREE.Group().add(shade);
    group.add(shades);
    const under = new Sieve(shades, mine.length);
    const lot: Lot = { sieve, under, painted, bodies: [...painted, ...rest, under.take(shade)], wheels };
    if (shadows === "plain") {
      yield;
      lot.bodies.push(sieve.shade(yield* plainShape(kind)));
    }
    mine.forEach((s, i) => ([s.lot, s.at] = [lot, i]));
    yield;
  }

  const [at, hub] = [new THREE.Matrix4(), new THREE.Matrix4()];
  const turning = new THREE.Euler(0, 0, 0, "YXZ");
  const lean = new THREE.Euler(0, 0, 0, "YXZ");
  const move = (i: number, x: number, z: number, yaw: number, y = 0, climb = 0) => {
    const s = slots[i]!;
    const { sieve, under, bodies, wheels } = s.lot!;
    const { axles, half, tyre } = SHAPES[s.car.kind];
    const gone = (x - s.x) * Math.sin(yaw) + (z - s.z) * Math.cos(yaw);
    // A car that jumps has been taken back to the start of its road.
    if (Math.abs(gone) < 3) {
      s.turned = (s.turned + gone / tyre.r) % TAU;
      if (Math.abs(gone) > 1e-3) {
        const bend = Math.atan2(Math.sin(yaw - s.yaw), Math.cos(yaw - s.yaw)) / gone;
        s.steer = lerp(s.steer, Math.max(-0.6, Math.min(0.6, Math.atan(bend * (axles[1] - axles[0])))), 1 - Math.exp(-Math.abs(gone)));
      }
    }
    [s.x, s.z, s.yaw] = [x, z, yaw];
    at.makeRotationFromEuler(lean.set(-climb, yaw, 0)).setPosition(x, y, z);
    sieve.ball(s.at, x, y + WAIST, z, REACH);
    under.ball(s.at, x, y + WAIST, z, SHADED);
    for (const b of bodies) b.put(s.at, at);
    for (let k = 0; k < 4; k++) {
      const [left, front] = [k % 2 === 0, k > 1];
      turning.set(left ? s.turned : -s.turned, (left ? 0 : Math.PI) + (front ? s.steer : 0), 0);
      hub.makeRotationFromEuler(turning).setPosition((left ? 1 : -1) * (half - tyre.w / 2 - 0.022), tyre.r - 0.008, axles[front ? 1 : 0]);
      hub.premultiply(at);
      for (const w of wheels) w.put(s.at * 4 + k, hub);
    }
  };
  const paint = (s: Slot) => s.lot!.painted.forEach((p) => p.paint(s.at, s.color));
  slots.forEach((s, i) => {
    move(i, s.car.x, s.car.z, s.car.yaw);
    paint(s);
  });
  return {
    group,
    move,
    paint(i, color) {
      slots[i]!.color.set(color);
      paint(slots[i]!);
    },
  };
}

/** For src/studio.ts: one kind alone, or all four in a row. `street` and `far` show the plainer ones. */
export function exhibit(option: string) {
  const sight = (["near", "street", "far"] as const).find((s) => option.includes(s)) ?? "near";
  const all = ["sedan", "wagon", "pickup", "van"] as const;
  const kinds = all.filter((k) => option.includes(k));
  const colors = { sedan: "#1f2f45", wagon: "#8b8f92", pickup: "#7a2420", van: "#e9e9e6" };
  const shown = kinds.length ? kinds : all;
  return { object: makeCars(shown.map((kind, i) => ({ kind, x: (i - (shown.length - 1) / 2) * 3.4, z: 0, yaw: 0, color: colors[kind] })), sight).group };
}
