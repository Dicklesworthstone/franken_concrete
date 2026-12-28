/**
 * The front-end loader that feeds the batch plant: a 19 t articulated wheel loader with a 3.1 m³ general-purpose bucket
 * on Z-bar linkage. One tilt cylinder pushes the top of a bellcrank, whose foot pulls the bucket through a short link.
 *
 * Sizes follow the published side view and table of a 950-class machine: wheelbase, hitch, axle height, roof, hood,
 * exhaust, hinge-pin heights, bucket width, 23.5R25 tyres, 38° of steering, operating mass.
 *   https://www.zeppelin.cz/fileadmin/helios_files/JPG/ToM/WLMD/950GC/950GC_AEXQ2457-02_Tech_Specs_2021.pdf
 * Pins that show in that side view were scaled off it. The two that the boom hides, at the foot of the bellcrank, were
 * solved for so that the bucket racks back 40° at the ground and 60° at full lift, dumps 52° there, and stays level
 * within about 6° in between. Pistons, frames and masses of parts are ordinary practice for the size.
 *
 * Metres, radians, kilograms. y is up and the machine faces +z, with its steering hitch over the origin; +x is its left.
 */
import * as THREE from "three";
import { bakingFree, lenses, node, prism, tyreGeometry, v3, type V3 } from "./kit";
import { bar, beam, box, coarselyInSteps, cyl, isCoarse, lamp, rail, sphere, turn } from "./plant-draw";
import { COAT, DEG, PLAIN, TAU, aim, bolt, gratingDeck, meet, pipe, rigging, weathered } from "./plant-kit";
import { makePerson } from "./person";
import type { Aggregate } from "./plant-size";
import { massMaterial, pour, tile, tint } from "./plant-stone";
import { atOnce } from "./slowly";
import { tape, turn as lathe } from "./running";
import { shadeUnder } from "./under";

type P2 = [z: number, y: number];

/** Pins of the boom and bucket linkage with the bucket flat on the ground, as (z, y) from the hitch. */
export const PINS = {
  /** Boom to frame, boom to bucket. */
  A: [0.9, 2.08],
  B: [3.1936, 0.33],
  /** Tilt cylinder to frame and to the bellcrank. */
  D: [0.973, 1.963],
  E: [2.942, 1.891],
  /** Bellcrank to boom, bellcrank to link, link to bucket. */
  P: [2.823, 1.481],
  F: [2.578, 0.606],
  C: [3.222, 0.699],
  /** Lift cylinders to frame and to boom. */
  G: [0.824, 1.416],
  H: [1.906, 1.231],
  /** Steering cylinders in plan, as (x, z): to the rear frame and to the front one. */
  S: [0.3, -0.56],
  T: [0.33, 0.5],
} as const satisfies Record<string, P2>;

const dist = (a: readonly [number, number], b: readonly [number, number]) => Math.hypot(a[0] - b[0], a[1] - b[1]);
export const LOADER = {
  wheelbase: 3.3,
  hitch: 1.65,
  /** Tyres: 23.5R25. `axle` is the height the axles run at, and so the radius the wheels roll on. */
  tyre: { od: 1.617, width: 0.597, rim: 0.635, axle: 0.75, track: 2.243 },
  width: 2.84,
  roof: 3.458,
  hood: 2.673,
  exhaust: 3.416,
  tail: -3.705,
  bucket: { width: 2.927, volume: 3.1 },
  /** Boom angle over level from pin A to pin B: bucket on the ground, at carry, and at full lift. */
  lift: { low: -37.34 * DEG, carry: -29.6 * DEG, high: 46.94 * DEG, long: dist(PINS.A, PINS.B) },
  /** Tilt cylinder between its pins: shortest at full dump, longest racked back. */
  tilt: { short: 1.873, level: dist(PINS.D, PINS.E), long: 2.089 },
  steer: 38 * DEG,
  /** How far the rear axle rocks each way. */
  rock: 13 * DEG,
  /** Fastest in first gear, m/s. */
  crowd: 2.03,
} as const;

/** Masses, kg, with inertias about their own middles, kg m². They add up to the operating mass. */
export const LOADER_MASS = {
  operating: 19069,
  rear: 10240,
  front: 2930,
  boom: 1420,
  bellcrank: 265,
  link: 62,
  bucket: 1520,
  /** One wheel with its tyre, and its inertia about its axle. */
  wheel: 658,
  wheelInertia: 214,
  /** A full bucket of damp stone. */
  payload: 4960,
} as const;

export interface LoaderPose {
  /** Where the hitch stands, and the heading of the rear frame about y from +z. */
  x: number;
  z: number;
  heading: number;
  /** Angle of the front frame to the rear one, to its left positive. */
  steer: number;
  /** Boom angle over level, from LOADER.lift.low to LOADER.lift.high. */
  lift: number;
  /** Length of the tilt cylinder between its pins, m. {@link tiltFor} gives it for a bucket angle. */
  tilt: number;
  /** How far each wheel has rolled, m: front left, front right, rear left, rear right. */
  wheels: [number, number, number, number];
  /** Rock of the rear axle about z. */
  rock: number;
  /** Load in the bucket, 0 to 1. */
  load: number;
  /** How freely stone runs over the lip, 0 to 1, how much has run, m, and how far it falls, m. */
  pour: number;
  poured: number;
}

const turned = (p: readonly [number, number], o: readonly [number, number], a: number): P2 => {
  const [x, y, c, s] = [p[0] - o[0], p[1] - o[1], Math.cos(a), Math.sin(a)];
  return [o[0] + c * x - s * y, o[1] + s * x + c * y];
};
const slope = (a: readonly [number, number], b: readonly [number, number]) => Math.atan2(b[1] - a[1], b[0] - a[0]);
const wrap = (a: number) => Math.atan2(Math.sin(a), Math.cos(a));
/** Where every pin of the linkage is for a boom angle and a tilt-cylinder length, and the angles that follow from it. */
export function linkage(lift: number, tilt: number) {
  const { A, D, G } = PINS;
  const raised = lift - LOADER.lift.low;
  const [B, P, H] = [turned(PINS.B, A, raised), turned(PINS.P, A, raised), turned(PINS.H, A, raised)];
  const E = meet([...D], tilt, P, dist(PINS.E, PINS.P), 1);
  const crank = wrap(slope(P, E) - slope(PINS.P, PINS.E));
  const F = turned([PINS.F[0] - PINS.P[0] + P[0], PINS.F[1] - PINS.P[1] + P[1]], P, crank);
  const C = meet(F, dist(PINS.F, PINS.C), B, dist(PINS.C, PINS.B), 1);
  /** `bucket` is its floor over level: racked back positive, dumped negative. */
  return { A, B, C, D, E, F, G, H, P, raised, crank, bucket: wrap(slope(B, C) - slope(PINS.B, PINS.C)) };
}
/** Tilt-cylinder length that holds the bucket's floor at an angle over level, as near as the cylinder's stroke allows. */
export function tiltFor(lift: number, bucket: number) {
  let [a, b]: [number, number] = [LOADER.tilt.short, LOADER.tilt.long];
  for (let i = 0; i < 26; i++) {
    const m = (a + b) / 2;
    if (linkage(lift, m).bucket < bucket) a = m;
    else b = m;
  }
  return (a + b) / 2;
}

/* ---------- Materials ---------- */

const enamel = weathered(new THREE.MeshPhysicalMaterial({ color: "#d9980f", roughness: 0.46, clearcoat: 0.3, clearcoatRoughness: 0.35 }), { rust: 0.45, runs: 0.25, mud: "#8d8371", dust: "#bdb4a2", scale: 0.4 });
const black = weathered(new THREE.MeshPhysicalMaterial({ color: "#1e1f20", roughness: 0.6, clearcoat: 0.12 }), { rust: 0.15, runs: 0.2, mud: "#8d8371", dust: "#a9a293", scale: 0.4 });
const tread = weathered(new THREE.MeshStandardMaterial({ color: "#1b1b1b", roughness: 0.9 }), { rust: 0, runs: 0, mud: "#8f8676", dust: "#a49b8a", mudAmount: 1.1, scale: 0.7 });
tread.userData.rolls = true;
const pane = new THREE.MeshPhysicalMaterial({ color: "#1c3230", roughness: 0.03, transparent: true, opacity: 0.24, envMapIntensity: 1.7, side: THREE.DoubleSide, depthWrite: false });

/* ---------- Shapes ---------- */

/** The outline of a forged lever: the tight line round circles given as (z, y, r). */
function round(circles: readonly (readonly [z: number, y: number, r: number])[]): P2[] {
  const n = isCoarse() ? 6 : 16;
  const pts = circles.flatMap(([z, y, r]) => Array.from({ length: n }, (_, i): P2 => [z + r * Math.cos((i / n) * TAU), y + r * Math.sin((i / n) * TAU)]));
  pts.sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  const half = (list: P2[]) => {
    const out: P2[] = [];
    for (const p of list) {
      while (out.length > 1 && (out.at(-1)![0] - out.at(-2)![0]) * (p[1] - out.at(-2)![1]) - (out.at(-1)![1] - out.at(-2)![1]) * (p[0] - out.at(-2)![0]) <= 1e-9) out.pop();
      out.push(p);
    }
    return out.slice(0, -1);
  };
  return [...half(pts), ...half(pts.reverse())];
}
/** Plate of thickness `t` across x at `x`, from an outline in (z, y). */
const slabOf = (g: THREE.Object3D, mat: THREE.Material, line: P2[], t: number, x: number, bevel = Math.min(0.012, t * 0.3)) => prism(g, mat, line, t, "zy", x, { bevel: isCoarse() ? 0 : bevel });
const about = (o: readonly [number, number], line: readonly (readonly [number, number])[]): P2[] => line.map(([z, y]) => [z - o[0], y - o[1]]);
/** A pin across x with a keeper plate and a grease fitting at each end. */
function pin(g: THREE.Object3D, [z, y]: readonly [number, number], r: number, half: number) {
  cyl(g, COAT.steel, r, 2 * half, 0, y, z, { axis: "x", seg: 18 });
  if (isCoarse()) return;
  for (const s of [1, -1]) {
    box(g, COAT.steel, 0.012, r * 0.9, r * 2.6, s * (half - 0.012), y + r * 0.75, z, { r: 0.003 });
    for (const d of [1, -1]) bolt(g, v3(s * (half - 0.006), y + r * 0.75, z + d * r * 0.95), v3(s, 0, 0), 0.009);
  }
}
/** Curved sheet round an axle: a mudguard from angle `a` to `b`, `x0` to `x1` across, with a rolled rubber edge. */
function mudguard(g: THREE.Object3D, z: number, y: number, r: number, a: number, b: number, x0: number, x1: number) {
  const n = isCoarse() ? 5 : 26;
  const line: P2[] = [];
  for (let i = 0; i <= n; i++) line.push([z + r * Math.cos(a + ((b - a) * i) / n), y + r * Math.sin(a + ((b - a) * i) / n)]);
  for (let i = n; i >= 0; i--) line.push([z + (r - 0.02) * Math.cos(a + ((b - a) * i) / n), y + (r - 0.02) * Math.sin(a + ((b - a) * i) / n)]);
  slabOf(g, enamel, line, Math.abs(x1 - x0), (x0 + x1) / 2, 0.004);
  if (isCoarse()) return;
  const s = Math.sign(x1);
  const lip = Array.from({ length: n + 1 }, (_, i) => v3(s * Math.max(Math.abs(x0), Math.abs(x1)), y + r * Math.sin(a + ((b - a) * i) / n), z + r * Math.cos(a + ((b - a) * i) / n)));
  pipe(g, COAT.rubber, lip, 0.022, { seg: 8 });
}
/** A cylinder: its barrel aims from one pin, its rod from the other. Both lie along +y from their own pin. */
function ram(root: THREE.Object3D, moving: THREE.Object3D[], o: { barrel: number; rod: number; bore: number; stem: number; eye: number; wide: number }) {
  const [tubeEnd, rodEnd] = [node(root), node(root)];
  moving.push(tubeEnd, rodEnd);
  cyl(tubeEnd, enamel, o.eye, o.wide, 0, 0, 0, { axis: "x", seg: 20 });
  turn(tubeEnd, black, [[0.001, o.eye * 0.6], [o.bore * 0.9, o.eye * 0.75], [o.bore, o.eye * 1.1], [o.bore, o.barrel - 0.11], [o.bore + 0.012, o.barrel - 0.11], [o.bore + 0.012, o.barrel - 0.015], [o.bore * 0.86, o.barrel], [o.stem, o.barrel]], 0, 0, 0, { seg: 24 });
  if (!isCoarse()) {
    // Hard line from the port at the blind end to the one at the gland.
    pipe(tubeEnd, COAT.steel, [v3(0, o.eye + 0.06, -o.bore), v3(0, o.eye + 0.06, -o.bore - 0.045), v3(0, o.barrel - 0.16, -o.bore - 0.045), v3(0, o.barrel - 0.16, -o.bore)], 0.012, { seg: 8, bend: 0.03 });
    for (let i = 0; i < 6; i++) bolt(tubeEnd, v3(Math.cos((i / 6) * TAU) * o.bore * 0.82, o.barrel, Math.sin((i / 6) * TAU) * o.bore * 0.82), v3(0, 1, 0), 0.009);
  }
  cyl(rodEnd, enamel, o.eye, o.wide, 0, 0, 0, { axis: "x", seg: 20 });
  cyl(rodEnd, PLAIN.chrome, o.stem, o.rod - o.eye * 0.6, 0, (o.rod + o.eye * 0.6) / 2, 0, { seg: 18 });
  cyl(rodEnd, COAT.steel, o.stem * 1.35, o.eye * 0.7, 0, o.eye * 1.15, 0, { seg: 16 });
  return (a: V3, b: V3) => {
    aim(tubeEnd, a, b);
    aim(rodEnd, b, a);
  };
}

/* ---------- The bucket ---------- */

/** The shell of the bucket from its cutting edge round its heel to the spill guard, as (z, y) from its hinge pin. */
const SHELL: P2[] = [[1.3, -0.3], [0.46, -0.3], [0.33, -0.278], [0.23, -0.2], [0.17, -0.08], [0.15, 0.1], [0.155, 0.4], [0.19, 0.62], [0.3, 0.8], [0.5, 0.94], [0.9, 1.06]];
const LIP: P2 = [1.393, -0.33];
function bucketParts(g: THREE.Object3D) {
  const wide = LOADER.bucket.width;
  const inner = wide - 0.06;
  // Outer skin, and the inside that stone has rubbed bright.
  const back = (t: number): P2[] =>
    SHELL.map(([z, y], i) => {
      const [a, b] = [SHELL[Math.max(0, i - 1)]!, SHELL[Math.min(SHELL.length - 1, i + 1)]!];
      const l = dist(a, b);
      return [z + ((b[1] - a[1]) / l) * t, y - ((b[0] - a[0]) / l) * t];
    });
  slabOf(g, enamel, [...SHELL, ...back(-0.024).reverse()], inner, 0, 0);
  slabOf(g, COAT.worn, [...back(0.004), ...SHELL.map(([z, y]): P2 => [z, y]).reverse()], inner - 0.02, 0, 0);
  const side: P2[] = [[1.22, -0.32], [1.15, -0.12], [1.04, 0.29], [0.87, 0.68], [0.72, 0.92], [0.5, 0.95], [0.29, 0.82], [0.17, 0.63], [0.13, 0.4], [0.126, 0.1], [0.147, -0.09], [0.212, -0.215], [0.32, -0.3], [0.46, -0.324]];
  for (const s of [1, -1]) {
    slabOf(g, enamel, side, 0.026, s * (wide / 2 - 0.02));
    slabOf(g, COAT.worn, side.map(([z, y]): P2 => [0.6 + (z - 0.6) * 0.97, 0.3 + (y - 0.3) * 0.97]), 0.004, s * (wide / 2 - 0.036), 0);
    // Doubled front edge, and a corner guard at the heel.
    const x = s * (wide / 2 - 0.018);
    slabOf(g, enamel, [[1.15, -0.12], [1.045, 0.29], [0.875, 0.685], [0.725, 0.925], [0.61, 0.86], [0.76, 0.63], [0.93, 0.25], [1.03, -0.12]], 0.05, x);
    slabOf(g, COAT.steel, [[0.2, -0.24], [0.34, -0.33], [0.62, -0.336], [0.62, -0.23], [0.4, -0.2]], 0.014, s * (wide / 2 + 0.002));
    slabOf(g, COAT.steel, [[1.36, -0.34], [1.27, -0.05], [1.12, -0.05], [1.02, -0.34]], 0.024, s * (wide / 2 - 0.002));
    for (const [z, y] of [[1.2, -0.12], [1.13, -0.25], [1.26, -0.25]] as const) bolt(g, v3(s * (wide / 2 + 0.01), y, z), v3(s, 0, 0), 0.017);
  }
  // Base edge and the reversible edges bolted under it.
  slabOf(g, COAT.steel, [[1.34, -0.3], [1.3, -0.294], [1.05, -0.294], [1.05, -0.324], [1.36, -0.324]], wide - 0.05, 0, 0);
  for (let i = 0; i < 4; i++) {
    const w = wide / 4;
    const x = (i - 1.5) * w;
    slabOf(g, COAT.steel, [LIP, [1.35, -0.304], [1.34, -0.324], [1.12, -0.324], [1.12, -0.33]], w - 0.008, x, 0);
    for (let k = 0; k < 4; k++) bolt(g, v3(x + (k - 1.5) * w * 0.25, -0.293, 1.24), v3(0, 1, 0), 0.02);
  }
  // Wear strips under the floor, stiffener behind the spill guard, and a channel along the back.
  for (const x of [-1.05, -0.35, 0.35, 1.05]) box(g, COAT.steel, 0.2, 0.012, 0.56, x, -0.33 + 0.006, 0.78, { r: 0.004 });
  beam(g, enamel, v3(-inner / 2, 0.885, 0.36), v3(inner / 2, 0.885, 0.36), 0.09, 0.09, v3(0, 1, 0), 0.01);
  beam(g, enamel, v3(-inner / 2, 0.13, 0.09), v3(inner / 2, 0.13, 0.09), 0.09, 0.2, v3(0, 1, 0), 0.012);
  // Hinge plates either side of each boom arm, and the pair the link is pinned to.
  const c: P2 = [PINS.C[0] - PINS.B[0], PINS.C[1] - PINS.B[1]];
  for (const s of [1, -1]) {
    for (const e of [1, -1]) {
      const x = s * 0.555 + e * 0.09;
      slabOf(g, enamel, [...round([[0, 0, 0.1]]).filter(([z]) => z < 0.02), [0.06, -0.12], [0.2, -0.24], [0.175, 0.0], [0.155, 0.36], [0.08, 0.3]].sort((p, q) => slope([0.08, 0], p as P2) - slope([0.08, 0], q as P2)) as P2[], 0.04, x);
    }
    pin(node(g, s * 0.555), [0, 0], 0.045, 0.14);
    slabOf(g, enamel, round([[c[0], c[1], 0.085], [0.13, c[1] + 0.17, 0.03], [0.13, c[1] - 0.17, 0.03]]), 0.036, s * 0.1);
  }
  pin(g, c, 0.04, 0.14);
  tape(g, v3(-1.3, 0.99, 0.665), v3(-1.0, 0.99, 0.665), v3(0, 0.28, -0.96).normalize());
  tape(g, v3(1.0, 0.99, 0.665), v3(1.3, 0.99, 0.665), v3(0, 0.28, -0.96).normalize());
}
/** What the bucket holds. It lies about level when the bucket is racked back, and slides out over the lip. */
function heaped(parent: THREE.Object3D, kind: Aggregate) {
  const [nx, ns] = isCoarse() ? [6, 4] : [26, 12];
  const count = (nx + 1) * (ns + 1);
  const g = new THREE.BufferGeometry();
  const [pos, uv, col] = [new Float32Array(count * 3), new Float32Array(count * 2), new Float32Array(count * 3)];
  const index: number[] = [];
  for (let j = 0; j < ns; j++)
    for (let i = 0; i < nx; i++) {
      const a = j * (nx + 1) + i;
      index.push(a, a + 1, a + nx + 1, a + 1, a + nx + 2, a + nx + 1);
    }
  g.setAttribute("position", new THREE.BufferAttribute(pos, 3));
  g.setAttribute("uv", new THREE.BufferAttribute(uv, 2));
  g.setAttribute("color", new THREE.BufferAttribute(col, 3));
  g.setIndex(index);
  const m = new THREE.Mesh(g, massMaterial());
  m.castShadow = m.receiveShadow = true;
  m.frustumCulled = false;
  parent.add(m);
  const [from, to]: [P2, P2] = [[1.33, -0.285], [0.42, 0.82]];
  const long = dist(from, to);
  const [nz, ny] = [(to[1] - from[1]) / long, (from[0] - to[0]) / long];
  const half = LOADER.bucket.width / 2 - 0.045;
  const c = new THREE.Color();
  let last = -1;
  return (load: number) => {
    if (Math.abs(load - last) < 0.002) return;
    last = load;
    m.visible = load > 0.02;
    if (!m.visible) return;
    for (let j = 0; j <= ns; j++)
      for (let i = 0; i <= nx; i++) {
        const [s, u] = [j / ns, (i / nx) * 2 - 1];
        const crown = 0.34 * Math.sin(Math.PI * s) ** 0.8 * (1 - Math.abs(u) ** 2.2);
        const bed = -0.78 * Math.min(1, 2 * Math.min(s, 1 - s));
        const lump = 0.05 * Math.sin(u * 9 + s * 5) * Math.sin(s * 7 - u * 4) * Math.sin(Math.PI * s);
        const h = bed + (crown - bed + lump) * load ** 0.8;
        const [x, y, z] = [u * half, from[1] + (to[1] - from[1]) * s + ny * h, from[0] + (to[0] - from[0]) * s + nz * h];
        const k = j * (nx + 1) + i;
        pos.set([x, y, z], k * 3);
        uv.set([x / tile(kind), (s * long) / tile(kind)], k * 2);
        tint(kind, x * 2, y * 2, z * 2, 0.25, c);
        col.set([c.r, c.g, c.b], k * 3);
      }
    for (const n of ["position", "uv", "color"]) g.getAttribute(n).needsUpdate = true;
    g.computeVertexNormals();
  };
}

/* ---------- Frames ---------- */

/** A wheel about the x axis, its outer face towards `s`. */
function wheel(g: THREE.Object3D, s: number) {
  const { od, width, rim } = LOADER.tyre;
  const o = node(g, 0, 0, 0, { ry: s < 0 ? Math.PI : 0 });
  const R = rim / 2;
  if (isCoarse()) {
    // Tire and rim as closed shapes with the same number of sides, so that nothing gapes between them.
    const [T, W] = [od / 2, width / 2];
    lathe(o, tread, [[R, -0.24], [T - 0.22, -W], [T - 0.04, 0.05 - W], [T, 0.14 - W], [T, W - 0.14], [T - 0.04, W - 0.05], [T - 0.22, W], [R, 0.24]], 0, 0, 0, { axis: "x", seg: 20 });
    lathe(o, enamel, [[0.001, -0.2], [R + 0.03, -0.24], [R + 0.03, 0.252], [R - 0.012, 0.22], [R - 0.05, 0.1], [0.262, 0.05], [0.17, 0.09], [0.15, 0.185], [0.001, 0.2]], 0, 0, 0, { axis: "x", seg: 20 });
    return;
  }
  g.add(new THREE.Mesh(tyreGeometry({ od, width, rim, lugs: 24, depth: 0.036, pattern: "rock", segments: 60 }), tread));
  // Five-piece rim: flange, lock ring, gutter, then the disc bolted to the planetary hub.
  turn(o, enamel, [[R - 0.05, -0.24], [R + 0.05, -0.25], [R + 0.05, -0.235], [R - 0.012, -0.22], [R - 0.012, 0.2], [R + 0.05, 0.235], [R + 0.05, 0.252], [R + 0.02, 0.262], [R - 0.012, 0.262], [R - 0.02, 0.246], [R - 0.042, 0.246], [R - 0.05, 0.1], [0.262, 0.05], [0.235, 0.05]], 0, 0, 0, { axis: "x", seg: 48 });
  turn(o, enamel, [[0.24, 0.05], [0.24, 0.085], [0.17, 0.09], [0.165, 0.16], [0.15, 0.185], [0.06, 0.19], [0.055, 0.2], [0.001, 0.2]], 0, 0, 0, { axis: "x", seg: 36 });
  turn(o, enamel, [[0.12, -0.32], [0.2, -0.3], [0.235, -0.12], [0.235, 0.05]], 0, 0, 0, { axis: "x", seg: 24 });
  for (let i = 0; i < 20; i++) bolt(o, v3(0.087, Math.cos((i / 20) * TAU) * 0.207, Math.sin((i / 20) * TAU) * 0.207), v3(1, 0, 0), 0.016);
  for (let i = 0; i < 3; i++) bolt(o, v3(0.187, Math.cos((i / 3) * TAU) * 0.11, Math.sin((i / 3) * TAU) * 0.11), v3(1, 0, 0), 0.013);
  pipe(o, COAT.steel, [v3(0.12, R - 0.06, 0), v3(0.2, R - 0.075, 0), v3(0.275, R - 0.07, 0)], 0.008, { seg: 6 });
}
/** Axle housing across x with its differential. */
function axle(g: THREE.Object3D, nose: number) {
  const x = LOADER.tyre.track / 2 - 0.28;
  turn(g, black, [[0.12, -x], [0.15, -x + 0.04], [0.15, -0.46], [0.2, -0.36], [0.3, -0.2], [0.33, -0.05], [0.33, 0.05], [0.3, 0.2], [0.2, 0.36], [0.15, 0.46], [0.15, x - 0.04], [0.12, x]], 0, 0, 0, { axis: "x", seg: 28 });
  cyl(g, black, 0.14, 0.3, 0, 0, nose * 0.36, { axis: "z", seg: 20 });
  cyl(g, COAT.steel, 0.09, 0.06, 0, 0, nose * 0.53, { axis: "z", seg: 16 });
}

function rearFrame(g: THREE.Object3D, fine: boolean) {
  const rails: P2[] = [[-3.45, 0.98], [-3.45, 1.3], [-0.52, 1.3], [-0.38, 1.5], [-0.14, 1.5], [-0.14, 1.24], [-0.26, 1.18], [-0.26, 0.82], [-0.14, 0.74], [-0.14, 0.52], [-0.5, 0.5], [-0.95, 0.68], [-1.35, 0.96], [-2.0, 0.96], [-2.4, 0.84]];
  for (const s of [1, -1]) slabOf(g, enamel, rails, 0.045, s * 0.4);
  // Hitch: two pairs of ears that the front frame's ears turn between.
  const ear = (y: number) => prism(g, enamel, round([[0, 0, 0.13], [-0.42, -0.14, 0.02], [0.42, -0.14, 0.02], [-0.42, -0.42, 0.02], [0.42, -0.42, 0.02]]), 0.05, "xz", y, { bevel: 0.006 });
  for (const y of [1.33, 1.47, 0.56, 0.7]) ear(y);
  for (const [y, h] of [[1.4, 0.28], [0.63, 0.28]] as const) cyl(g, COAT.steel, 0.055, h, 0, y, 0, { seg: 20 });
  box(g, enamel, 0.76, 0.5, 0.05, 0, 1.0, -0.86);
  // Counterweight, stepped under the grille.
  prism(g, enamel, [[-3.705, 0.98], [-3.705, 1.2], [-2.95, 1.2], [-2.95, 0.9], [-3.2, 0.74], [-3.5, 0.74]], 2.5, "zy", 0, { bevel: 0.03 });
  if (fine) {
    for (const s of [1, -1]) {
      tape(g, v3(s * 1.2, 1.09, -3.706), v3(s * 0.75, 1.09, -3.706), v3(0, 0, -1), false, 0.14);
      box(g, COAT.steel, 0.1, 0.14, 0.05, s * 0.32, 1.0, -3.72, { r: 0.01 });
    }
  }
  cyl(g, COAT.steel, 0.04, 0.3, 0, 1.02, -3.62, { seg: 14 });
}
function hood(g: THREE.Object3D, lens: ReturnType<typeof lenses>, fine: boolean) {
  const top: P2[] = [[-3.4, 1.2], [-3.4, 2.32], [-3.34, 2.4], [-2.9, 2.49], [-2.3, 2.55], [-1.7, 2.575], [-1.24, 2.58], [-1.24, 1.5], [-1.9, 1.5], [-2.3, 1.3], [-2.5, 1.2]];
  prism(g, enamel, top, 1.32, "zy", 0, { bevel: fine ? 0.045 : 0 });
  // Screen over the cooling pack at the back, with its hinged frame.
  prism(g, black, [[-3.56, 1.24], [-3.6, 1.32], [-3.52, 2.36], [-3.46, 2.42], [-3.39, 2.42], [-3.39, 1.24]], 1.34, "zy", 0, { bevel: fine ? 0.03 : 0 });
  if (fine) {
    for (let i = 0; i < 16; i++) box(g, COAT.dark, 1.14, 0.018, 0.03, 0, 1.36 + i * 0.062, -3.586 + i * 0.0048, { rx: 0.5, r: 0 });
    for (const x of [-0.58, 0, 0.58]) beam(g, black, v3(x, 1.32, -3.615), v3(x, 2.34, -3.535), 0.04, 0.03, v3(0, 0, 1));
    for (const s of [1, -1]) {
      // Side doors: louvres, latch, seams and a grab handle.
      const x = s * 0.662;
      box(g, COAT.dark, 0.012, 0.86, 0.52, x - s * 0.002, 1.86, -2.86, { r: 0 });
      for (let i = 0; i < 13; i++) box(g, black, 0.03, 0.02, 0.52, x + s * 0.008, 1.47 + i * 0.065, -2.86, { rz: s * 0.6, r: 0 });
      for (const z of [-3.14, -2.58, -1.98]) box(g, COAT.dark, 0.004, 1.0, 0.008, x + s * 0.001, 1.94, z, { r: 0 });
      for (const z of [-2.5, -2.06]) box(g, COAT.steel, 0.018, 0.05, 0.09, x + s * 0.006, 1.72, z, { r: 0.004 });
      pipe(g, black, [v3(x, 1.72, -3.24), v3(x + s * 0.06, 1.74, -3.24), v3(x + s * 0.06, 2.12, -3.24), v3(x, 2.14, -3.24)], 0.012, { seg: 8, bend: 0.03 });
      // Tail lamps.
      box(g, black, 0.2, 0.13, 0.06, s * 0.95, 1.32, -3.6, { r: 0.012 });
      box(g, lens.red, 0.1, 0.09, 0.012, s * 1.0, 1.32, -3.633, { r: 0 });
      box(g, lens.amber, 0.055, 0.09, 0.012, s * 0.9, 1.32, -3.633, { r: 0 });
      cyl(g, black, 0.02, 0.16, s * 0.95, 1.23, -3.58, { seg: 8 });
    }
  }
  // Exhaust stack, bent back at its top so that rain stays out, and the air cleaner's cap.
  prism(g, black, [[-2.4, 2.5], [-2.4, 2.63], [-2.33, 2.673], [-1.42, 2.673], [-1.32, 2.57]], 0.72, "zy", 0, { bevel: fine ? 0.015 : 0 });
  turn(g, black, [[0.1, 2.6], [0.1, 2.72], [0.075, 2.74]], -0.18, 0, -1.94, { seg: 20 });
  pipe(g, black, [v3(-0.18, 2.6, -1.94), v3(-0.18, LOADER.exhaust - 0.07, -1.94), v3(-0.18, LOADER.exhaust - 0.07, -2.2)], 0.07, { seg: 18, bend: 0.15, caps: false });
  turn(g, black, [[0.075, 2.6], [0.075, 2.8], [0.17, 2.82], [0.19, 2.86], [0.17, 2.9], [0.12, 2.93], [0.001, 2.94]], 0.2, 0, -1.62, { seg: 24 });
}
/** Platforms, steps, tanks and rails either side of the cab, and the rear mudguards. */
function sidesOf(g: THREE.Object3D, fine: boolean) {
  for (const s of [1, -1]) {
    slabOf(g, enamel, [[-1.42, 1.47], [-1.42, 1.7], [-0.04, 1.7], [-0.04, 1.5], [-0.6, 1.47]], 0.3, s * 0.87);
    // Fuel on one side, oil on the other, with the steps let into them.
    box(g, enamel, 0.46, 0.86, 0.3, s * 0.72, 1.03, -0.86, { r: 0.03 });
    mudguard(g, -LOADER.hitch, LOADER.tyre.axle, 0.95, 0.14 * Math.PI, 0.94 * Math.PI, s * 0.68, s * 1.43);
    if (!fine) continue;
    for (const z of [-0.7, -0.24]) {
      bar(g, black, v3(s * 1.09, 0.5, z), v3(s * 1.0, 1.62, z), 0.02, 8);
      pipe(g, black, [v3(s * 1.0, 1.66, z), v3(s * 1.0, 2.62, z), v3(s * 0.84, 2.74, z), v3(s * 0.8, 2.74, z)], 0.017, { seg: 8, bend: 0.08 });
    }
    for (let i = 0; i < 4; i++) box(g, COAT.galv, 0.2, 0.03, 0.44, s * (1.06 - i * 0.02), 0.52 + i * 0.3, -0.47, { r: 0.004 });
    const walk = node(g, s * 0.9, 1.72, -0.72);
    gratingDeck(walk, COAT.galv, 0.3, 1.3, v3());
    cyl(g, black, 0.05, 0.05, s * 0.86, 1.49, -0.86, { seg: 14 });
    rail(g, black, [v3(s * 0.7, 2.56, -2.1), v3(s * 0.7, 2.56, -1.3)], { h: 0.4, r: 0.014 });
  }
}
function* cabin(g: THREE.Object3D, glass: THREE.Object3D, lens: ReturnType<typeof lenses>, fine: boolean) {
  const [w, floor, sill, head] = [0.72, 1.74, 2.24, 3.3];
  // Side view of the cab: the front glass leans in towards the roof.
  const [rear, post, front, toe]: P2[] = [[-1.16, floor], [-1.1, head], [0.26, head], [0.54, floor]] as P2[] as [P2, P2, P2, P2];
  const mid: P2 = [0.5, sill - 0.2];
  slabOf(g, black, [[rear[0], floor - 0.1], [rear[0], floor + 0.02], [toe[0], floor + 0.02], [toe[0], floor - 0.1]], 2 * w, 0, 0.01);
  for (const s of [1, -1]) {
    const x = s * (w - 0.03);
    // Lower skin with the door's outline, then the posts.
    slabOf(g, black, [[rear[0], floor], [rear[0], sill], [-0.06, sill], [-0.06, mid[1]], [mid[0], mid[1]], [toe[0], floor]], 0.05, x, 0.008);
    for (const [a, b, d] of [[[rear[0] + 0.04, sill], [post[0] + 0.04, head], 0.1], [[-0.98, sill], [-0.92, head], 0.07], [[-0.06, sill - 0.1], [-0.03, head], 0.08], [[mid[0] - 0.03, mid[1]], [front[0] - 0.03, head], 0.07]] as [P2, P2, number][]) beam(g, black, v3(x, a[1], a[0]), v3(x, b[1], b[0]), 0.06, d, v3(0, 0, 1), 0.012);
    beam(g, black, v3(x, head - 0.03, post[0]), v3(x, head - 0.03, front[0]), 0.07, 0.09, v3(0, 1, 0), 0.012);
    const panes: P2[][] = [[[-0.93, sill], [-0.88, head - 0.06], [-0.07, head - 0.06], [-0.09, sill]], [[-1.08, sill], [-1.04, head - 0.06], [-0.97, head - 0.06], [-1.0, sill]], [[-0.02, mid[1]], [0.0, head - 0.06], [front[0] - 0.06, head - 0.06], [mid[0] - 0.06, mid[1]]]];
    for (const p of panes) slabOf(glass, pane, p, 0.008, x, 0);
    if (!fine) continue;
    // Door: seam, hinges, handle; then a mirror on an arm.
    box(g, COAT.dark, 0.004, 0.46, 0.012, s * (w - 0.004), 1.98, -0.05, { r: 0 });
    box(g, COAT.dark, 0.004, 0.46, 0.012, s * (w - 0.004), 1.98, -0.94, { r: 0 });
    for (const y of [2.0, 2.9]) cyl(g, COAT.steel, 0.018, 0.1, s * (w + 0.008), y, -0.03, { seg: 10 });
    box(g, COAT.steel, 0.03, 0.035, 0.15, s * (w + 0.012), 2.14, -0.84, { r: 0.008 });
    pipe(g, black, [v3(s * 0.68, 3.2, 0.24), v3(s * 0.98, 3.16, 0.4), v3(s * 1.0, 2.74, 0.42)], 0.013, { seg: 8, bend: 0.06 });
    box(g, black, 0.2, 0.36, 0.06, s * 1.02, 2.86, 0.42, { r: 0.02, ry: s * -0.25 });
    box(g, PLAIN.chrome, 0.17, 0.32, 0.004, s * 1.012, 2.86, 0.387, { r: 0, ry: s * -0.25 });
  }
  for (const [z, y] of [[post[0], head - 0.03], [front[0], head - 0.03], [rear[0] + 0.03, sill]] as const) beam(g, black, v3(-w, y, z), v3(w, y, z), 0.07, 0.07, v3(0, 1, 0), 0.01);
  beam(g, black, v3(-w, mid[1], mid[0]), v3(w, mid[1], mid[0]), 0.06, 0.05, v3(0, 1, 0), 0.01);
  box(g, black, 2 * w - 0.04, mid[1] - floor, 0.04, 0, (mid[1] + floor) / 2, 0.515, { rx: -0.05, r: 0.008 });
  box(g, black, 2 * w - 0.04, sill - floor, 0.04, 0, (sill + floor) / 2, rear[0] + 0.02, { r: 0.008 });
  const lean = Math.atan2(mid[0] - front[0], head - mid[1]);
  box(glass, pane, 2 * w - 0.12, Math.hypot(head - mid[1], mid[0] - front[0]) - 0.08, 0.008, 0, (head + mid[1]) / 2, (mid[0] + front[0]) / 2 + 0.01, { rx: -lean, r: 0 });
  box(glass, pane, 2 * w - 0.12, head - sill - 0.08, 0.008, 0, (head + sill) / 2, (rear[0] + post[0]) / 2 + 0.02, { rx: 0.05, r: 0 });
  // Roof with its overhang, lamps and beacon.
  slabOf(g, enamel, [[-1.26, 3.32], [-1.24, 3.4], [-1.1, 3.458], [0.2, 3.458], [0.36, 3.41], [0.38, 3.32]], 1.62, 0, 0.03);
  for (const s of [1, -1]) {
    lamp(g, black, lens.white, s * 0.56, 3.36, 0.47, { w: 0.2, h: 0.13, d: 0.1, pitch: 0.3 });
    lamp(g, black, lens.white, s * 0.56, 3.34, -1.34, { w: 0.18, h: 0.12, d: 0.1, yaw: Math.PI, pitch: 0.35 });
  }
  if (fine) {
    cyl(g, black, 0.07, 0.03, -0.5, 3.47, -1.0, { seg: 18 });
    turn(g, lens.amber, [[0.055, 3.48], [0.055, 3.58], [0.04, 3.61], [0.001, 3.615]], -0.5, 0, -1.0, { seg: 18 });
    bar(g, black, v3(0, 3.27, 0.31), v3(-0.36, 2.35, 0.51), 0.008, 6);
  }
  yield;
  // Seat, wheel, levers and the driver.
  box(g, PLAIN.ink, 0.5, 0.13, 0.5, 0, 2.18, -0.52, { r: 0.04 });
  box(g, PLAIN.ink, 0.48, 0.66, 0.12, 0, 2.54, -0.8, { r: 0.04, rx: -0.14 });
  box(g, PLAIN.ink, 0.34, 0.34, 0.34, 0, 1.94, -0.5, { r: 0.02 });
  for (const s of [1, -1]) box(g, PLAIN.ink, 0.1, 0.07, 0.42, s * 0.33, 2.42, -0.44, { r: 0.02 });
  bar(g, PLAIN.ink, v3(0, 1.78, 0.2), v3(0, 2.42, 0.02), 0.035, 12);
  const w0 = node(g, 0, 2.44, 0.01, { rx: 0.42 });
  const ring = new THREE.Mesh(new THREE.TorusGeometry(0.19, 0.014, fine ? 6 : 4, fine ? 28 : 14).rotateX(Math.PI / 2), PLAIN.ink);
  w0.add(ring);
  for (let i = 0; i < 3; i++) bar(w0, PLAIN.ink, v3(), v3(Math.sin((i * TAU) / 3) * 0.19, 0, Math.cos((i * TAU) / 3) * 0.19), 0.01, 6);
  for (let i = 0; i < 2; i++) bar(g, PLAIN.ink, v3(-0.33 + i * 0.05, 2.45, -0.3), v3(-0.33 + i * 0.05, 2.56, -0.29), 0.012, 8);
  yield;
  makePerson(node(g, 0, floor + 0.02, -0.55), { who: 5, far: true, cushion: 0.48, hands: [v3(0.16, 0.78, 0.44), v3(-0.33, 0.78, 0.26)], feet: [v3(0.13, 0.04, 0.68), v3(-0.13, 0.04, 0.68)] });
}

function frontFrame(g: THREE.Object3D, lens: ReturnType<typeof lenses>, fine: boolean) {
  const { A, D, G } = PINS;
  // Loader tower: a pair of plates either side of each arm, joined by a box behind the axle.
  const outer: P2[] = [[0.72, 0.62], [0.68, 1.2], [0.73, 2.14], [0.8, 2.23], [1.02, 2.23], [1.1, 2.12], [1.22, 1.72], [1.42, 1.3], [1.95, 1.06], [2.06, 0.9], [2.0, 0.84], [1.3, 0.84], [1.1, 0.6]];
  for (const s of [1, -1]) {
    slabOf(g, enamel, outer, 0.035, s * 0.665);
    slabOf(g, enamel, outer, 0.035, s * 0.445);
    box(g, enamel, 0.19, 0.6, 0.035, s * 0.555, 0.95, 0.72, { r: 0 });
    box(g, enamel, 0.24, 0.1, 0.5, s * 0.555, 0.9, LOADER.hitch, { r: 0.012 });
    for (const [p, r] of [[A, 0.055], [G, 0.045]] as const) pin(node(g, s * 0.555), p, r, 0.155);
    if (fine) for (const z of [1.42, 1.56, 1.74, 1.88]) bolt(g, v3(s * 0.62, 0.95, z), v3(0, 1, 0), 0.02);
  }
  box(g, enamel, 0.86, 0.72, 0.05, 0, 1.0, 0.72);
  box(g, enamel, 0.86, 0.05, 0.6, 0, 1.36, 1.0);
  box(g, enamel, 0.86, 0.3, 0.05, 0, 1.5, 1.27);
  // Ears of the hitch, one between each pair on the rear frame.
  for (const y of [1.4, 0.63]) prism(g, enamel, round([[0, 0, 0.13], [-0.4, 0.5, 0.03], [0.4, 0.5, 0.03], [-0.4, 0.74, 0.02], [0.4, 0.74, 0.02]]), 0.08, "xz", y, { bevel: 0.006 });
  // Cross tube that carries the tilt cylinder.
  cyl(g, enamel, 0.09, 0.88, 0, D[1] - 0.05, D[0] - 0.17, { axis: "x", seg: 24 });
  for (const s of [1, -1]) slabOf(g, enamel, round([[D[0], D[1], 0.075], [D[0] - 0.17, D[1] - 0.05, 0.1]]), 0.04, s * 0.1);
  pin(g, D, 0.042, 0.145);
  axle(node(g, 0, LOADER.tyre.axle, LOADER.hitch), -1);
  for (const s of [1, -1]) {
    mudguard(g, LOADER.hitch, LOADER.tyre.axle, 0.91, 0.5 * Math.PI, 1.03 * Math.PI, s * 0.8, s * 1.42);
    beam(g, enamel, v3(s * 0.67, 1.5, 0.98), v3(s * 0.86, 1.52, 1.14), 0.05, 0.08);
    // Headlamps on posts beside the tower.
    bar(g, black, v3(s * 0.68, 1.75, 1.02), v3(s * 0.92, 1.8, 1.02), 0.022, 10);
    bar(g, black, v3(s * 0.92, 1.76, 1.02), v3(s * 0.92, 2.1, 1.02), 0.022, 10);
    lamp(g, black, lens.white, s * 0.92, 2.2, 1.09, { w: 0.24, h: 0.17, d: 0.13 });
    if (fine) box(g, lens.amber, 0.07, 0.1, 0.05, s * 1.07, 2.2, 1.05, { r: 0.01 });
  }
}
/** The two lift arms, the tube that joins them, and the ears the bellcrank turns between. Drawn from pin A. */
function arms(g: THREE.Object3D, fine: boolean) {
  const { A, B, P, H } = PINS;
  const line: P2[] = [[0.76, 2.1], [0.79, 2.19], [0.9, 2.235], [1.2, 2.2], [1.5, 2.11], [1.9, 1.99], [2.24, 1.81], [2.48, 1.6], [2.69, 1.32], [2.88, 1.0], [3.07, 0.7], [3.22, 0.5], [3.31, 0.38], [3.32, 0.28], [3.24, 0.21], [3.12, 0.22], [2.98, 0.36], [2.77, 0.58], [2.54, 0.88], [2.36, 1.14], [2.15, 1.35], [1.89, 1.53], [1.53, 1.7], [1.18, 1.83], [0.95, 1.92], [0.8, 1.97]];
  const at = about(A, line);
  for (const s of [1, -1]) {
    slabOf(g, enamel, at, 0.09, s * 0.555, 0.012);
    for (const [q, r, w] of [[A, 0.115, 0.145], [B, 0.1, 0.13]] as const) cyl(g, enamel, r, w, s * 0.555, q[1] - A[1], q[0] - A[0], { axis: "x", seg: 24 });
    // Fork under the arm for the lift cylinder's rod.
    for (const e of [1, -1]) slabOf(g, enamel, about(A, round([[H[0], H[1], 0.085], [H[0] + 0.14, H[1] + 0.36, 0.07], [H[0] - 0.12, H[1] + 0.4, 0.05]])), 0.03, s * 0.555 + e * 0.062);
    pin(node(g, s * 0.555), [H[0] - A[0], H[1] - A[1]], 0.038, 0.1);
    for (const e of [1, -1]) slabOf(g, enamel, about(A, round([[P[0], P[1], 0.13], [2.36, 1.36, 0.17]])), 0.04, s * 0.2 + e * 0.0001);
  }
  cyl(g, enamel, 0.15, 1.04, 0, 1.36 - A[1], 2.36 - A[0], { axis: "x", seg: 28 });
  pin(g, [P[0] - A[0], P[1] - A[1]], 0.06, 0.245);
  if (!fine) return;
  // Grease lines to the front pins.
  for (const s of [1, -1]) pipe(g, COAT.steel, about(A, [[1.0, 2.1], [1.5, 1.93], [1.95, 1.8], [2.3, 1.55], [2.6, 1.2], [2.9, 0.78], [3.1, 0.5]]).map(([z, y]) => v3(s * 0.503, y, z)), 0.006, { seg: 6 });
}

/** Hoses that bend as the machine moves: each runs from `a` along `u` to `b`, arriving along `w`. One draw call. */
function hoses(parent: THREE.Object3D, count: number, r: number) {
  const [n, m] = [14, 7];
  const g = new THREE.BufferGeometry();
  const total = count * (n + 1) * m;
  const [pos, nrm] = [new Float32Array(total * 3), new Float32Array(total * 3)];
  const index: number[] = [];
  for (let c = 0; c < count; c++)
    for (let i = 0; i < n; i++)
      for (let k = 0; k < m; k++) {
        const o = c * (n + 1) * m;
        const [p, q] = [o + i * m + k, o + i * m + ((k + 1) % m)];
        index.push(p, p + m, q, q, p + m, q + m);
      }
  g.setAttribute("position", new THREE.BufferAttribute(pos, 3));
  g.setAttribute("normal", new THREE.BufferAttribute(nrm, 3));
  g.setIndex(index);
  const mesh = new THREE.Mesh(g, PLAIN.hose);
  mesh.castShadow = true;
  mesh.frustumCulled = false;
  parent.add(mesh);
  const [d, e, f, p, q] = [v3(), v3(), v3(), v3(), v3()];
  return (list: [a: V3, u: V3, b: V3, w: V3][]) => {
    list.forEach(([a, u, b, w], c) => {
      const curve = new THREE.CubicBezierCurve3(a, u.clone().add(a), w.clone().add(b), b);
      for (let i = 0; i <= n; i++) {
        curve.getPoint(i / n, p);
        curve.getTangent(i / n, d);
        e.set(1, 0, 0).cross(d).normalize();
        f.crossVectors(d, e);
        for (let k = 0; k < m; k++) {
          const t = (k / m) * TAU;
          q.copy(e).multiplyScalar(Math.cos(t)).addScaledVector(f, Math.sin(t));
          const at = (c * (n + 1) * m + i * m + k) * 3;
          nrm.set([q.x, q.y, q.z], at);
          pos.set([p.x + q.x * r, p.y + q.y * r, p.z + q.z * r], at);
        }
      }
    });
    g.getAttribute("position").needsUpdate = g.getAttribute("normal").needsUpdate = true;
  };
}

/* ---------- The machine ---------- */

export const STANDING: LoaderPose = { x: 0, z: 0, heading: 0, steer: 0, lift: LOADER.lift.carry, tilt: LOADER.tilt.long, wheels: [0, 0, 0, 0], rock: 0, load: 0, pour: 0, poured: 0 };
export interface LoaderOptions {
  detail?: "full" | "light";
  /** What it carries. */
  kind?: Aggregate;
  /** How far stone falls from the lip when it dumps, m. */
  drop?: number;
}
/** Builds the loader. `group` holds it, and `set` moves its joints. */
export const makeLoader = (o?: LoaderOptions) => atOnce(loaderInSteps(o));
/** The same in short steps, for `slowly`. */
export const loaderInSteps = (o: LoaderOptions = {}) => coarselyInSteps(o.detail === "light", assemble(o));
function* assemble(o: LoaderOptions) {
  const fine = o.detail !== "light";
  const group = new THREE.Group();
  group.name = "loader";
  const moving: THREE.Object3D[] = [];
  const part = (parent: THREE.Object3D, x = 0, y = 0, z = 0) => {
    const n = node(parent, x, y, z);
    moving.push(n);
    return n;
  };
  const { A, P } = PINS;
  const { axle: high, track } = LOADER.tyre;
  const lens = lenses();
  const rear = part(group);
  const front = part(rear);
  const glass = node(rear);
  rearFrame(rear, fine);
  yield;
  hood(rear, lens, fine);
  yield;
  sidesOf(rear, fine);
  yield;
  yield* cabin(rear, glass, lens, fine);
  yield;
  frontFrame(front, lens, fine);
  yield;
  const swing = part(rear, 0, high, -LOADER.hitch);
  axle(swing, 1);
  yield;
  const wheels = [part(front, track / 2, high, LOADER.hitch), part(front, -track / 2, high, LOADER.hitch), part(swing, track / 2), part(swing, -track / 2)];
  for (const [i, w] of wheels.entries()) {
    wheel(w, i % 2 ? -1 : 1);
    yield;
  }
  // Drive shaft: a length in each frame, with its joint at the hitch.
  for (const [g, a, b] of [[rear, -1.12, -0.07], [front, 0.07, 1.1]] as const) {
    cyl(g, COAT.steel, 0.045, b - a, 0, 0.87, (a + b) / 2, { axis: "z", seg: 16 });
    for (const z of [a, b]) cyl(g, COAT.steel, 0.075, 0.05, 0, 0.87, z, { axis: "z", seg: 16 });
  }
  sphere(rear, COAT.steel, 0.06, 0, 0.87, 0, { seg: 14 });

  const boom = part(front, 0, A[1], A[0]);
  arms(boom, fine);
  yield;
  const bucket = part(front);
  bucketParts(bucket);
  yield;
  // Bellcrank: two cheeks on a boss, spread to take the cylinder's eye and the link between them.
  const crank = part(front);
  const { E, F } = PINS;
  for (const s of [1, -1]) slabOf(crank, enamel, about(P, round([[E[0], E[1], 0.085], [P[0], P[1], 0.165], [F[0], F[1], 0.085]])), 0.045, s * 0.085);
  cyl(crank, enamel, 0.125, 0.3, 0, 0, 0, { axis: "x", seg: 24 });
  for (const q of [E, F]) pin(crank, [q[0] - P[0], q[1] - P[1]], 0.038, 0.13);
  const link = part(front);
  const long = dist(PINS.F, PINS.C);
  for (const y of [0, long]) cyl(link, enamel, 0.08, 0.11, 0, y, 0, { axis: "x", seg: 20 });
  box(link, enamel, 0.09, long - 0.08, 0.11, 0, long / 2, 0, { r: 0.012 });
  const tiltRam = ram(front, moving, { barrel: 1.24, rod: 1.02, bore: 0.092, stem: 0.048, eye: 0.075, wide: 0.13 });
  const liftRams = [1, -1].map(() => ram(front, moving, { barrel: 0.98, rod: 0.96, bore: 0.078, stem: 0.043, eye: 0.065, wide: 0.09 }));
  const steerRams = [1, -1].map(() => ram(rear, moving, { barrel: 0.63, rod: 0.62, bore: 0.05, stem: 0.027, eye: 0.042, wide: 0.06 }));

  const wear = { mudTop: 1.4, mudBottom: 0.1, mud: 0.5, dust: 0.75 };
  // Dirt on a wheel goes round with it, so it cannot lie by height.
  for (const w of wheels) w.traverse((m) => (m.userData.wear = (m as THREE.Mesh).material === tread ? { mud: 0.6, dust: 0.85 } : { mud: 0.36, dust: 0.6 }));
  yield;
  const panes = yield* bakingFree(glass);
  rear.remove(glass);
  yield* rigging(group, moving, wear, !fine);
  rear.add(panes, shadeUnder("loader"));
  yield;
  const load = heaped(bucket, o.kind ?? "stone");
  const lip = node(group);
  const drop = o.drop ?? 1;
  const stream = pour(lip, o.kind ?? "stone", v3(), [1.38, 0.17], 0.9, drop, fine ? 90 : 10, true);
  const lines = fine ? hoses(front, 8, 0.016) : undefined;

  const pose: LoaderPose = { ...STANDING };
  const at = ([z, y]: readonly [number, number], x = 0) => v3(x, y, z);
  const apply = () => {
    const k = linkage(pose.lift, pose.tilt);
    rear.position.set(pose.x, 0, pose.z);
    rear.rotation.y = pose.heading;
    front.rotation.y = pose.steer;
    swing.rotation.z = pose.rock;
    wheels.forEach((w, i) => (w.rotation.x = ((pose.wheels[i] ?? 0) / high) % TAU));
    boom.rotation.x = -k.raised;
    crank.position.copy(at(k.P));
    crank.rotation.x = -k.crank;
    bucket.position.copy(at(k.B));
    bucket.rotation.x = -k.bucket;
    aim(link, at(k.F), at(k.C));
    tiltRam(at(k.D), at(k.E));
    liftRams.forEach((r, i) => r(at(k.G, i ? -0.555 : 0.555), at(k.H, i ? -0.555 : 0.555)));
    const [S, T] = [PINS.S, PINS.T];
    const toRear = (p: V3) => p.applyAxisAngle(v3(0, 1, 0), pose.steer);
    steerRams.forEach((r, i) => {
      const s = i ? -1 : 1;
      r(v3(s * S[0], 1.02, S[1]), toRear(v3(s * T[0], 1.02, T[1])));
    });
    load(pose.load);
    // The lip, in the frame the loader stands in.
    const turn = pose.heading + pose.steer;
    const edge = turned([k.B[0] + LIP[0], k.B[1] + LIP[1]], k.B, k.bucket);
    lip.position.set(pose.x + Math.sin(turn) * edge[0], edge[1], pose.z + Math.cos(turn) * edge[0]);
    lip.rotation.y = turn;
    stream(pose.pour, pose.poured);
    if (!lines) return;
    const back = (p: V3) => p.applyAxisAngle(v3(0, 1, 0), -pose.steer);
    const list = [-0.24, -0.16, 0.16, 0.24].map((x, i): [V3, V3, V3, V3] => [back(v3(x, 1.12 + (i % 2) * 0.09, -0.62)), back(v3(x * 0.4, 0.08, 0.55)), v3(x, 1.16 + (i % 2) * 0.09, 0.7), v3(x * 0.3, 0.05, -0.5)]);
    // Two to the tilt cylinder's ports, and one to the foot of each lift cylinder.
    const d = v3().subVectors(at(k.E), at(k.D)).normalize();
    const above = v3(0, d.z, -d.y);
    const port = (u: number, x: number) => at(k.D, x).addScaledVector(d, u).addScaledVector(above, 0.1);
    list.push([v3(-0.2, 1.42, 0.9), v3(0, 0.6, -0.1), port(0.16, -0.05), above.clone().multiplyScalar(0.25)], [v3(-0.3, 1.42, 0.95), v3(0, 0.75, 0.1), port(0.98, -0.05), above.clone().multiplyScalar(0.32).addScaledVector(d, -0.3)]);
    for (const s of [1, -1]) list.push([v3(s * 0.38, 1.4, 0.8), v3(0, 0.25, 0), v3(s * 0.47, 1.5, 1.0), v3(0, 0.12, -0.12)]);
    lines(list);
  };
  apply();
  return {
    group,
    pose,
    /** Moves the loader's joints. What is left out stays where it was. */
    set(next: Partial<LoaderPose>) {
      Object.assign(pose, next);
      apply();
    },
    lights: (on: boolean) => lens.set(on, 5),
  };
}
export type Loader = ReturnType<typeof makeLoader>;

/** The loader working its joints on the spot: rack back, lift, dump, lower, with the steering going from side to side. */
export function exhibit(option: string) {
  const loader = makeLoader({ detail: option.includes("light") ? "light" : "full", drop: 1.2 });
  loader.lights(option.includes("lamps"));
  const { lift } = LOADER;
  const ease = (t: number, a: number, b: number) => {
    const u = Math.min(1, Math.max(0, (t - a) / (b - a)));
    return u * u * (3 - 2 * u);
  };
  return {
    object: loader.group,
    at(t: number) {
      const s = t % 24;
      const up = lift.low + (lift.high - lift.low) * (ease(s, 3, 10) - ease(s, 15, 22));
      const lean = 40 * DEG * ease(s, 1, 3) - 92 * DEG * ease(s, 11, 13) + 52 * DEG * ease(s, 14, 16);
      const out = ease(s, 11.6, 13.6);
      loader.set({ lift: up, tilt: tiltFor(up, lean), steer: LOADER.steer * Math.sin((t * TAU) / 24), wheels: [t * 0.4, t * 0.4, t * 0.4, t * 0.4], load: s < 14.5 ? 1 - out : 0, pour: s > 11.6 && s < 14 ? Math.min(1, (s - 11.6) * 2, (14 - s) * 1.4) : 0, poured: Math.max(0, s - 11.6) });
    },
    reach: 8,
  };
}
