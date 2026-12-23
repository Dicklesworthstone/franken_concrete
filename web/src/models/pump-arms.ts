/**
 * The turret and four-section boom of the concrete pump: welded box sections, the cylinder and two levers at each joint,
 * the 125 mm line with a swivel on every pin, hoses that follow the joints, and the rubber end hose.
 *
 * Everything here stands in the boom's own plane: x runs out from the slewing axis, y up, z to the left of the boom.
 * The numbers come from pump-boom.ts.
 */
import * as THREE from "three";
import { bar, box, cyl, mats, node, v3, type Lenses, type V3 } from "./kit";
import { BOOM, BOOM_CYLINDERS, FOOT, LINKAGES, SECTIONS, STROKES, boomShape, links, type BoomAngles, type Section, type XY } from "./pump-boom";
import { band, boss, clamp, hoses, leverOutline, pin, pipe, ram, round, slab, stripes, welding, type Detail, type HoseEnd, type Ram } from "./pump-parts";
import { bright, chassis, turn } from "./running";

const TAU = Math.PI * 2;
const { length: L, pivot, pipe: LINE, hose: HOSE } = BOOM;
const R = LINE.outside / 2;
const WEAR = { mudTop: -50, mudBottom: -60, mud: 0, dust: 0.45 };
/** Sideways place of the line on each section. It crosses from one side to the other through the first two pins. */
const LANE = [-0.61, 0.61, 0.95, 0.61] as const;
/** Where it crosses between the lanes of two sections, through the pins of joints 3 and 4. */
const CROSS = 0.78;
/** Where the end hose hangs, and the bend of the elbows. */
const HOSE_LANE = 0.1;
const BEND = 0.15;
/** Width of the lift cylinders' eyes. */
const EYE = 0.13;
/** Where along section 4 the hose hangs up for the road. */
const HOOK = 5.2;
/** Slope of section 4 on the road. */
const PARKED = boomShape(BOOM.stowed).slopes[3]!;

export interface Paints {
  boom: THREE.Material;
  frame: THREE.Material;
  pipe: THREE.Material;
  red: THREE.Material;
}

const at = (s: Section, x: number): [lo: number, hi: number] => {
  const b = s.box;
  let i = 0;
  while (i < b.length - 2 && b[i + 1]![0] < x) i++;
  const [p, q] = [b[i]!, b[i + 1]!];
  const t = Math.min(1, Math.max(0, (x - p[0]) / (q[0] - p[0])));
  return [p[1] + (q[1] - p[1]) * t, p[2] + (q[2] - p[2]) * t];
};
/** Stations of a box between two places on it. */
const stations = (s: Section, x0: number, x1: number) => [x0, ...s.box.map((b) => b[0]).filter((x) => x > x0 + 0.01 && x < x1 - 0.01), x1];

interface Cover {
  /** 1 on the upper edge, 0 on the lower. */
  edge: 0 | 1;
  from: number;
  to: number;
  /** Width left open down the middle, where a cylinder passes. */
  slot?: number;
}
/** The two webs from `x0` on, and their cover plates. */
function girder(g: THREE.Object3D, mat: THREE.Material, s: Section, x0: number, x1: number, covers: Cover[], holes: [number, number, number][] = []) {
  const xs = stations(s, x0, x1);
  const web: [number, number][] = [...xs.map((x): [number, number] => [x, at(s, x)[0]]), ...[...xs].reverse().map((x): [number, number] => [x, at(s, x)[1]])];
  const z = s.width / 2 - 0.018 - s.web / 2;
  const cuts = holes.map(([x, y, r]) => Array.from({ length: 20 }, (_, i): [number, number] => [x + r * Math.cos((i / 20) * TAU), y + r * Math.sin((i / 20) * TAU)]));
  for (const k of [1, -1]) slab(g, mat, web, s.web, k * z, { bevel: 0, holes: cuts });
  for (const c of covers) {
    const line = stations(s, c.from, c.to).map((x): XY => [x, at(s, x)[c.edge]]);
    const strip = band(line, c.edge ? s.cover : -s.cover);
    if (!c.slot) slab(g, mat, strip, s.width, 0, { bevel: 0.002 });
    else for (const k of [1, -1]) slab(g, mat, strip, (s.width - c.slot) / 2, k * (s.width + c.slot) / 4, { bevel: 0.002 });
  }
}
/** A pair of lap plates over both webs, tying pins to the box. */
function laps(g: THREE.Object3D, mat: THREE.Material, d: Detail, circles: [number, number, number][], z: number, t: number) {
  for (const k of [1, -1]) slab(g, mat, round(d, circles), t, k * z);
}

/** Straps that hold the line to a section, each a foot on the web, an arm and a saddle. */
function saddles(g: THREE.Object3D, mat: THREE.Material, d: Detail, s: Section, lane: number, xs: number[]) {
  const side = Math.sign(lane);
  const web = side * (s.width / 2 - 0.016);
  for (const x of xs) {
    const [lo, hi] = at(s, x);
    // The foot stands where there is web to weld it to, as near the line as it can.
    const y = Math.min(hi - 0.05, Math.max(lo + 0.05, 0));
    box(g, mat, 0.09, 0.09, 0.01, x, y, web + side * 0.005, { r: 0 });
    bar(g, mat, v3(x, y, web), v3(x, y * 0.4, lane - side * R * 0.9), 0.017, d.seg(8));
    if (d.fine) bar(g, mat, v3(x + 0.12, y, web), v3(x, y * 0.4, lane - side * (R + 0.03)), 0.012, 6);
    turn(g, mat, [[R + 0.001, -0.025], [R + 0.011, -0.025], [R + 0.011, 0.025], [R + 0.001, 0.025]], x, 0, lane, { axis: "x", seg: d.seg(20) });
    if (d.fine) for (const k of [1, -1]) {
      box(g, mat, 0.03, 0.035, 0.03, x, k * (R + 0.018), lane, { r: 0 });
      cyl(g, bright, 0.006, 0.05, x, k * (R + 0.018), lane, { axis: "z", seg: 6 });
    }
  }
}
/** The line on a section, pin to pin: elbows onto both pins, clamps where its lengths join, warning bands at the ends. */
function line(g: THREE.Object3D, p: Paints, d: Detail, length: number, lane: number, near: number, far: number, joins: number[]) {
  const [a, b] = [Math.sign(near - lane), Math.sign(far - lane)];
  pipe(g, p.pipe, d, [v3(0, 0, near), v3(0, 0, lane), v3(length, 0, lane), v3(length, 0, far)], R, BEND, 24);
  for (const x of [0.17, ...joins, length - 0.17]) clamp(g, p.boom, d, v3(x, 0, lane), v3(1, 0, 0), LINE.clamp, 0.5);
  // Collars where the elbow turns on the pin.
  for (const [x, z, s] of [[0, near, a], [length, far, b]] as const)
    turn(g, p.pipe, [[R, -0.03], [LINE.clamp * 0.86, -0.028], [LINE.clamp * 0.86, 0.004], [R, 0.006]], x, 0, z - s * 0.012, { axis: "z", seg: d.seg(24), rx: s < 0 ? Math.PI : 0 });
  if (d.fine) for (const x of [0.32, length - 0.55]) stripes(g, p.red, v3(x, 0, lane), v3(x + 0.24, 0, lane), R + 0.003, 2);
}
/** Hydraulic tubes along a web, with their clips. `side` is the web they lie on, `y` the height of the row. */
function tubes(g: THREE.Object3D, d: Detail, s: Section, side: number, n: number, points: XY[]) {
  const z = side * (s.width / 2 + 0.004);
  if (!d.fine) {
    for (let i = 0; i + 1 < points.length; i++) bar(g, mats.steel(), v3(...points[i]!, z), v3(...points[i + 1]!, z), 0.02 * Math.sqrt(n), 4);
    return;
  }
  for (let k = 0; k < n; k++) {
    const path = points.map(([x, y]) => v3(x, y - k * 0.032, z));
    pipe(g, mats.steel(), d, path, 0.011, 0.12, 7);
    for (const e of [path[0]!, path.at(-1)!]) cyl(g, bright, 0.016, 0.035, e.x, e.y, z, { axis: "x", seg: 6 });
  }
  for (let i = 0; i + 1 < points.length; i++) {
    const [a, b] = [points[i]!, points[i + 1]!];
    const m = Math.floor((b[0] - a[0]) / 1.1);
    for (let k = 0; k <= m; k++) {
      const t = (k + 0.5) / (m + 1);
      box(g, chassis, 0.035, n * 0.032 + 0.02, 0.034, a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t - ((n - 1) * 0.032) / 2, z, { r: 0 });
    }
  }
}
/** Flat bars across a web that stop it buckling, on both sides of the box. */
function ribs(g: THREE.Object3D, mat: THREE.Material, s: Section, xs: number[]) {
  for (const x of xs) {
    const [lo, hi] = at(s, x);
    for (const k of [1, -1]) box(g, mat, 0.008, hi - lo - 0.01, 0.016, x, (hi + lo) / 2, k * (s.width / 2 - 0.01), { r: 0 });
  }
}

/** Hub radius, half-width between the cheeks that hold it, and radius of the cheeks, for joints 2 to 4. */
const HUBS = [
  { hub: 0.13, half: 0.208, cheek: 0.2 },
  { hub: 0.1, half: 0.168, cheek: 0.165 },
  { hub: 0.08, half: 0.13, cheek: 0.14 },
] as const;

/** The far end of a section: cheeks round the pin, the rocker's pin and the cylinder's. */
function farEnd(g: THREE.Object3D, p: Paints, d: Detail, n: 0 | 1 | 2) {
  const s = SECTIONS[n]!;
  const [h, k] = [HUBS[n]!, LINKAGES[n]!];
  const [x, cheek] = [L[n]!, s.width / 2 - 0.018 + 0.006];
  const back = x - [1.5, 1.25, 1.1][n]!;
  const [lo, hi] = at(s, back);
  const [rx, ry] = [x + k.rocker[0], k.rocker[1]];
  laps(g, p.boom, d, [[x, 0, h.cheek], [rx, ry, 0.1 - n * 0.012], [back, lo + 0.03, 0.02], [back, hi - 0.03, 0.02]], cheek, 0.012);
  const out = cheek + 0.006;
  for (const e of [1, -1]) {
    boss(g, p.boom, d, x, 0, e * out, e, n === 0 ? R + 0.012 : 0, h.hub * 1.02, 0.022);
    boss(g, p.boom, d, rx, ry, e * out, e, 0, 0.066, 0.014);
    // Doubler where the cylinder pushes on the webs.
    slab(g, p.boom, round(d, [[x + k.base[0], k.base[1], 0.1 - n * 0.013], [x + k.base[0] - 0.24, k.base[1], 0.05]]), 0.01, e * (s.width / 2 - 0.012));
    boss(g, p.boom, d, x + k.base[0], k.base[1], e * (s.width / 2 - 0.007), e, 0, 0.062, 0.014);
  }
  pin(g, d, rx, ry, 0.032, out + 0.014);
  pin(g, d, x + k.base[0], k.base[1], 0.036, s.width / 2 + 0.007);
  if (n) pin(g, d, x, 0, h.hub * 0.5, out + 0.024);
  // Spacer tubes keep the rocker in the middle.
  for (const e of [1, -1]) cyl(g, p.boom, 0.05, cheek - 0.09, rx, ry, e * (0.09 + (cheek - 0.09) / 2), { axis: "z", seg: d.seg(16) });
}
/** The near end of a section: hub on the pin and the guide lever's pin between the webs. */
function nearEnd(g: THREE.Object3D, p: Paints, d: Detail, n: 1 | 2 | 3) {
  const s = SECTIONS[n]!;
  const [h, k] = [HUBS[n - 1]!, LINKAGES[n - 1]!];
  const z = s.width / 2 - 0.018;
  const xe = s.box[0]![0] + [0, 0.75, 0.62, 0.55][n]!;
  const [lo, hi] = at(s, xe);
  const [gx, gy] = k.guide;
  const first = s.box[0]!;
  const far = Math.abs(first[1]) > Math.abs(first[2]) ? first[1] + 0.03 : first[2] - 0.03;
  laps(g, p.boom, d, [[0, 0, h.hub * 1.35], [gx, gy, 0.075], [first[0], far, 0.03], [xe, lo + 0.03, 0.02], [xe, hi - 0.03, 0.02]], z, 0.012);
  for (const e of [1, -1]) {
    turn(g, p.boom, e > 0 ? [[h.hub, 0.05], [h.hub, h.half], [R + 0.01, h.half]] : [[R + 0.01, -h.half], [h.hub, -h.half], [h.hub, -0.05]], 0, 0, 0, { axis: "z", seg: d.seg(32) });
    boss(g, p.boom, d, gx, gy, e * (z + 0.006), e, 0, 0.056, 0.008);
  }
  cyl(g, p.boom, h.hub, 0.1, 0, 0, 0, { axis: "z", seg: d.seg(32), open: true });
  cyl(g, mats.steel(), 0.03, 2 * z + 0.02, gx, gy, 0, { axis: "z", seg: d.seg(16) });
  for (const e of [1, -1]) cyl(g, p.boom, 0.046, z - 0.07, gx, gy, e * (0.07 + (z - 0.07) / 2), { axis: "z", seg: d.seg(16) });
}

function* sectionA(p: Paints, d: Detail, lens: Lenses): Generator<void, THREE.Group> {
  const g = new THREE.Group();
  const s = SECTIONS[0];
  girder(g, p.boom, s, 0.3, 9.55, [
    { edge: 1, from: -0.02, to: 9.58 },
    { edge: 0, from: 0.55, to: 7.2 },
    { edge: 0, from: 7.2, to: 9.2, slot: 0.32 },
  ], d.fine ? [[1.95, 0.08, 0.07]] : []);
  // Root: lap plates round the pivot with a hollow pin for the line.
  const z = s.width / 2 - 0.018 + 0.004;
  laps(g, p.boom, d, [[0, 0, 0.17], [-0.08, 0.17, 0.05], [1.15, -0.12, 0.02], [1.35, 0.23, 0.03]], z, 0.014);
  cyl(g, p.boom, 0.13, 0.47, 0, 0, 0, { axis: "z", seg: d.seg(32), open: true });
  // One pin right through carries both lift cylinders outside the webs.
  const [fx, fy] = FOOT.rod;
  for (const k of [1, -1]) {
    slab(g, p.boom, round(d, [[fx, fy, 0.155], [fx - 0.5, fy + 0.02, 0.07], [fx + 0.55, fy, 0.08]]), 0.016, k * (z + 0.004));
    boss(g, p.boom, d, fx, fy, k * (z + 0.012), k, 0, 0.1, FOOT.apart - EYE / 2 - z - 0.014);
  }
  pin(g, d, fx, fy, 0.055, FOOT.apart + EYE / 2 + 0.01);
  farEnd(g, p, d, 0);
  ribs(g, p.boom, s, d.fine ? [2.35, 4.6, 5.9] : []);
  // Lap plate where the deep box steps up over the next cylinder.
  laps(g, p.boom, d, [[6.0, 0.3, 0.05], [6.0, -0.06, 0.05], [7.1, -0.07, 0.04], [7.75, 0.2, 0.08], [7.75, 0.32, 0.05]], z, 0.01);
  line(g, p, d, L[0], LANE[0], 0.3, 0.27, [3.2, 6.3]);
  saddles(g, p.boom, d, s, LANE[0], [0.75, 3.95, 5.4, 6.9, 8.9]);
  // The hoses from the turret end in a block on the top plate, which feeds the tubes over the edge.
  const [edge, tubeZ] = [at(s, 0.75)[1], s.width / 2 + 0.004];
  box(g, chassis, 0.12, 0.07, 0.28, 0.78, edge + 0.045, 0.02, { r: 0 });
  if (d.fine) {
    for (let i = 0; i < 4; i++) cyl(g, bright, 0.021, 0.04, 0.705, edge + 0.045, (i - 1.5) * 0.05, { axis: "x", seg: 6 });
    for (let k = 0; k < 6; k++) pipe(g, mats.steel(), d, [v3(0.74 + k * 0.016, edge + 0.05, 0.14), v3(0.74 + k * 0.016, edge + 0.05, tubeZ), v3(0.74 + k * 0.016, 0.215 - k * 0.032, tubeZ), v3(0.88, 0.215 - k * 0.032, tubeZ)], 0.0105, 0.02, 6);
  }
  tubes(g, d, s, 1, 6, [[0.88, 0.219], [2.7, 0.27], [7.2, 0.355], [9.05, 0.365]]);
  if (d.fine) {
    // Lifting eyes, and the marker lamps on the far end.
    for (const x of [3.9, 6.4]) slab(g, p.boom, round(d, [[x - 0.09, at(s, x)[1] + 0.012, 0.012], [x + 0.09, at(s, x)[1] + 0.012, 0.012], [x, at(s, x)[1] + 0.07, 0.035]]), 0.02, 0);
    box(g, chassis, 0.03, 0.07, 0.42, 9.64, 0.4, 0, { r: 0 });
    for (const k of [-0.13, 0, 0.13]) cyl(g, lens.red, 0.028, 0.02, 9.665, 0.4, k, { axis: "x", seg: 16 });
  }
  return yield* welding(d, g, WEAR);
}
function* sectionB(p: Paints, d: Detail): Generator<void, THREE.Group> {
  const g = new THREE.Group();
  const s = SECTIONS[1];
  girder(g, p.boom, s, 1.0, 7.65, [
    { edge: 1, from: 0.8, to: 5.85 },
    { edge: 1, from: 5.85, to: 7.55, slot: 0.26 },
    { edge: 0, from: 1.2, to: 7.68 },
  ]);
  nearEnd(g, p, d, 1);
  farEnd(g, p, d, 1);
  ribs(g, p.boom, s, d.fine ? [2.1, 3.3, 4.6] : []);
  laps(g, p.boom, d, [[4.9, -0.18, 0.05], [4.9, 0.12, 0.05], [5.8, 0.03, 0.04], [6.4, -0.12, 0.05], [6.4, -0.29, 0.04]], s.width / 2 - 0.014, 0.009);
  line(g, p, d, L[1], LANE[1], 0.33, CROSS - 0.02, [2.9, 5.5]);
  saddles(g, p.boom, d, s, LANE[1], [0.95, 2.4, 4.2, 6.0, 7.3]);
  tubes(g, d, s, 1, 4, [[0.75, 0.35], [1.6, 0.35], [4.2, 0.1], [7.2, -0.11]]);
  return yield* welding(d, g, WEAR);
}
function* sectionC(p: Paints, d: Detail): Generator<void, THREE.Group> {
  const g = new THREE.Group();
  const s = SECTIONS[2];
  girder(g, p.boom, s, 0.9, 7.8, [
    { edge: 0, from: 0.7, to: 6.25 },
    { edge: 0, from: 6.25, to: 7.65, slot: 0.17 },
    { edge: 1, from: 1.2, to: 7.83 },
  ]);
  nearEnd(g, p, d, 2);
  farEnd(g, p, d, 2);
  ribs(g, p.boom, s, d.fine ? [2.0, 3.4, 4.9] : []);
  laps(g, p.boom, d, [[5.4, 0.19, 0.04], [5.4, -0.08, 0.04], [6.2, -0.06, 0.03], [6.75, 0.12, 0.04], [6.75, 0.23, 0.03]], s.width / 2 - 0.014, 0.008);
  line(g, p, d, L[2], LANE[2], CROSS + 0.02, CROSS + 0.02, [2.9, 5.6]);
  saddles(g, p.boom, d, s, LANE[2], [0.9, 2.6, 4.4, 6.1, 7.5]);
  tubes(g, d, s, 1, 2, [[0.7, -0.17], [1.6, -0.1], [4.6, 0.02], [7.35, 0.17]]);
  return yield* welding(d, g, WEAR);
}
function* sectionD(p: Paints, d: Detail): Generator<void, THREE.Group> {
  const g = new THREE.Group();
  const s = SECTIONS[3];
  girder(g, p.boom, s, 0.85, 8.0, [
    { edge: 1, from: 0.65, to: 8.0 },
    { edge: 0, from: 1.05, to: 8.0 },
  ]);
  nearEnd(g, p, d, 3);
  ribs(g, p.boom, s, d.fine ? [1.8, 3.2, 5.0] : []);
  box(g, p.boom, 0.012, 0.16, 0.25, 8.0, 0.01, 0, { r: 0 });
  line(g, p, d, L[3], LANE[3], CROSS - 0.02, 0.32, [2.9, 5.7]);
  saddles(g, p.boom, d, s, LANE[3], [0.8, 2.4, 4.2, 6.0, 7.75]);
  tubes(g, d, s, 1, 1, [[0.75, 0.13], [7.6, 0.03]]);
  if (d.fine) {
    // Hook for the end hose, a work lamp's bracket and the tip's receiver.
    bar(g, p.boom, v3(HOOK, -0.05, 0.1), v3(HOOK, -0.118, 0.245), 0.012, 8);
    bar(g, p.boom, v3(HOOK, -0.118, 0.245), v3(HOOK, 0.0, 0.355), 0.012, 8);
    box(g, chassis, 0.14, 0.05, 0.1, 7.55, -0.075, 0, { r: 0.01 });
  }
  return yield* welding(d, g, WEAR);
}

/** The turret: two cheeks on the turned base plate, with the riser of the line through the slewing axis. */
function* turret(p: Paints, d: Detail): Generator<void, THREE.Group> {
  const g = new THREE.Group();
  const [px, py] = pivot;
  const [tx, ty] = FOOT.base;
  const cheek = 0.262;
  const hole = (x: number, y: number, r: number) => Array.from({ length: 24 }, (_, i): [number, number] => [x + r * Math.cos((i / 24) * TAU), y + r * Math.sin((i / 24) * TAU)]);
  for (const k of [1, -1]) {
    const shape = round(d, [[px, py, 0.24], [-0.44, 2.92, 0.025], [0.46, 2.92, 0.025], [tx, ty, 0.17]]);
    slab(g, p.boom, shape, 0.022, k * cheek, { bevel: 0.004, holes: d.fine ? [hole(-0.36, 3.24, 0.085), ...(k > 0 ? [hole(0, 3.1, 0.105)] : [])] : [] });
    boss(g, p.boom, d, px, py, k * (cheek + 0.011), k, R + 0.012, 0.15, 0.02);
    boss(g, p.boom, d, tx, ty, k * (cheek + 0.011), k, 0, 0.1, FOOT.apart - EYE / 2 - cheek - 0.013);
    // Gussets down to the base plate.
    if (d.fine) for (const x of [-0.3, 0.02, 0.3]) slab(node(g, x, 0, 0, { ry: Math.PI / 2 }), p.boom, [[-k * 0.273, 2.9], [-k * 0.42, 2.9], [-k * 0.273, 3.05]], 0.014, 0);
  }
  // The lift cylinders stand on the ends of one pin, in a tube between the cheeks.
  pin(g, d, tx, ty, 0.055, FOOT.apart + EYE / 2 + 0.01);
  cyl(g, p.boom, 0.1, 2 * cheek, tx, ty, 0, { axis: "z", seg: d.seg(24) });
  slab(g, p.boom, band([[-0.46, 2.9], [-0.53, 3.1], [-0.72, 3.38]], 0.016), 0.51, 0);
  slab(g, p.boom, band([[0.47, 2.9], [0.49, 3.05]], -0.016), 0.51, 0);
  turn(g, p.boom, [[0.12, 2.862], [0.56, 2.862], [0.56, 2.896], [0.545, 2.9], [0.12, 2.9]], 0, 0, 0, { seg: d.seg(64) });
  if (d.fine) for (let i = 0; i < 28; i++) {
    const a = ((i + 0.5) / 28) * TAU;
    const [x, z] = [0.518 * Math.cos(a), 0.518 * Math.sin(a)];
    if (Math.abs(Math.abs(z) - cheek) < 0.035) continue;
    cyl(g, bright, 0.017, 0.018, x, 2.909, z, { seg: 6 });
  }
  // The riser turns on a swivel under the turret, leaves through the left cheek and climbs to the first pin.
  pipe(g, p.pipe, d, [v3(0, 2.72, 0), v3(0, 3.1, 0), v3(0, 3.1, 0.5), v3(px, py, 0.5), v3(px, py, 0.36)], R, BEND, 24);
  clamp(g, p.boom, d, v3(px, py, 0.33), v3(0, 0, 1), LINE.clamp, 0.4);
  const up = v3(px, py - 3.1, 0).normalize();
  clamp(g, p.boom, d, v3(0, 3.1, 0.5).addScaledVector(up, 0.2), up, LINE.clamp, 0.4);
  clamp(g, p.boom, d, v3(px, py, 0.5).addScaledVector(up, -0.2), up, LINE.clamp, 0.4);
  // Bulkhead where the boom's hoses leave.
  box(g, chassis, 0.05, 0.09, 0.26, -0.515, 2.99, 0, { r: 0 });
  if (d.fine) for (let i = 0; i < 4; i++) cyl(g, bright, 0.021, 0.04, -0.55, 2.99, (i - 1.5) * 0.05, { axis: "x", seg: 6 });
  // Boom valve block on the right cheek, with a lever for each section.
  if (d.fine) {
    box(g, chassis, 0.42, 0.13, 0.1, 0.0, 3.2, -0.33, { r: 0.008 });
    for (let i = 0; i < 5; i++) {
      box(g, mats.steel(), 0.06, 0.16, 0.085, -0.16 + i * 0.08, 3.24, -0.335, { r: 0 });
      bar(g, bright, v3(-0.16 + i * 0.08, 3.32, -0.35), v3(-0.16 + i * 0.08, 3.42, -0.38), 0.006, 6);
      cyl(g, mats.hose(), 0.011, 0.035, -0.16 + i * 0.08, 3.43, -0.383, { seg: 8 });
    }
  }
  return yield* welding(d, g, WEAR);
}

/** The levers of one joint: a pair of rockers outside a pair of guides, with the cylinder's eye between them. */
function* levers(parent: THREE.Object3D, p: Paints, d: Detail, n: 0 | 1 | 2) {
  const k = LINKAGES[n]!;
  const size = [1, 0.82, 0.66][n]!;
  const [eye, waist] = [0.078 * size, 0.062 * size];
  const zs = [0.062, 0.093].map((z) => z * size);
  const t = 0.022 * size + 0.002;
  const plates = function* (length: number, bow: number, z: number, wide: boolean) {
    const g = new THREE.Group();
    for (const s of [1, -1]) {
      slab(g, p.boom, leverOutline(length, bow, eye, waist), t, s * z, { bevel: 0.003 });
      if (d.fine) for (const x of [0, length]) boss(g, p.boom, d, x, 0, s * (z + t / 2), s, 0.028 * size, eye * 0.72, 0.004);
    }
    // The knee pin rides in the rocker; a tie plate joins each pair.
    if (wide) pin(g, d, length, 0, 0.03 * size, z + t / 2 + 0.012);
    const mid = 4 * bow * 0.25;
    box(g, p.boom, 0.07 * size, 0.012, 2 * z, length / 2, mid + waist * 0.4, 0, { r: 0 });
    return yield* welding(d, g, WEAR);
  };
  // Both levers bow away from the hub they swing round.
  const rocker = yield* plates(k.rockerLength, -k.sense * [0.15, 0.105, 0.085][n]!, zs[1]!, true);
  const guide = yield* plates(k.guideLength, -k.sense * [0.05, 0.075, 0.06][n]!, zs[0]!, false);
  parent.add(rocker, guide);
  const x = L[n]!;
  rocker.position.set(x + k.rocker[0], k.rocker[1], 0);
  return (knee: XY, far: XY) => {
    rocker.rotation.z = Math.atan2(knee[1] - k.rocker[1], knee[0] - k.rocker[0]);
    guide.position.set(x + knee[0], knee[1], 0);
    guide.rotation.z = Math.atan2(far[1] - knee[1], far[0] - knee[0]);
  };
}

/* ---------- End hose ---------- */

/** Three metres of rubber hose that hangs from the tip, bends no tighter than it can, and lies down on the ground. */
function endHose(parent: THREE.Object3D, d: Detail) {
  const n = d.fine ? 22 : 12;
  const radial = d.fine ? 16 : 6;
  const seg = HOSE.length / n;
  const r = HOSE.outside / 2;
  const count = (n + 3) * radial;
  const pos = new Float32Array(count * 3);
  const nrm = new Float32Array(count * 3);
  const idx: number[] = [];
  for (let i = 0; i < n + 2; i++) for (let k = 0; k < radial; k++) {
    const [a, b] = [i * radial + k, i * radial + ((k + 1) % radial)];
    idx.push(a, b, a + radial, b, b + radial, a + radial);
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.BufferAttribute(pos, 3));
  g.setAttribute("normal", new THREE.BufferAttribute(nrm, 3));
  g.setIndex(idx);
  const mesh = new THREE.Mesh(g, mats.hose());
  mesh.castShadow = mesh.receiveShadow = true;
  mesh.frustumCulled = false;
  parent.add(mesh);
  const p = Array.from({ length: n + 1 }, () => v3());
  const [t, u, w, e] = [v3(), v3(), v3(), v3()];
  // Length from each point to the next, and how near two points two steps apart can come: a bend of 0.55 m.
  const len = Array.from({ length: n }, () => seg);
  const chord = (i: number) => (len[i]! + len[i + 1]!) * Math.cos((len[i]! + len[i + 1]!) / 4 / 0.55);
  // Lying along its section it has little to bend it: a long span keeps it to 1.6 m.
  const long = Math.round(0.8 / seg);
  const reach = 3.2 * Math.sin((long * seg) / 3.2);
  const hold = (a: V3, b: V3, want: number, fixedA: boolean, fixedB: boolean) => {
    e.subVectors(b, a);
    const l = e.length() || 1e-9;
    e.multiplyScalar((l - want) / l);
    if (fixedA && fixedB) return;
    if (fixedA) b.sub(e);
    else if (fixedB) a.add(e);
    else {
      a.addScaledVector(e, 0.5);
      b.addScaledVector(e, -0.5);
    }
  };
  /**
   * Settles the hose from `top`, leaving it along `lead`, pulled by `down`. If `to` is given it passes through there, and
   * what is left of it hangs below. With `rest`, which keeps a point off whatever it lies on, its very end is at `to`.
   */
  return (top: V3, lead: V3, down: V3, floor: number, to?: V3, rest?: (point: V3) => void) => {
    // The point in the hands, and the length above it: as much as it takes to get there with a little slack.
    const grip = !to ? -1 : rest ? n : Math.round(n * 0.7);
    const above = !to || rest ? HOSE.length : Math.min(HOSE.length - 0.3, Math.max(0.7, top.distanceTo(to) * 1.003));
    for (let i = 0; i < n; i++) len[i] = !to || rest ? seg : i < grip ? above / grip : (HOSE.length - above) / (n - grip);
    p[0]!.copy(top);
    for (let i = 1, run = 0; i <= n; i++) {
      run += len[i - 1]!;
      if (!to) p[i]!.copy(top).addScaledVector(down, run);
      else if (i > grip) p[i]!.copy(to).addScaledVector(down, run - above);
      else p[i]!.copy(top).lerp(to, i / grip).addScaledVector(down, Math.sin((i / grip) * Math.PI) * (rest ? 0.4 : 0.1));
    }
    p[1]!.copy(top).addScaledVector(lead, len[0]!);
    if (to) p[grip]!.copy(to);
    const still = (i: number) => i < 2 || i === grip;
    const rounds = to || p[n]!.y < floor + r ? 200 : 70;
    for (let it = 0; it < rounds; it++) {
      // The last rounds only take up stretch.
      const pull = (to ? 0.004 : 0.012) * Math.max(0, 1 - it / (rounds - 25));
      for (let i = 2; i <= n; i++) if (!still(i)) p[i]!.addScaledVector(down, pull);
      for (let k = 0; k < (to ? 6 : 2); k++) {
        for (let i = 0; i < n; i++) hold(p[i]!, p[i + 1]!, len[i]!, still(i), still(i + 1));
        for (let i = 0; i + 2 <= n; i++) if (p[i]!.distanceTo(p[i + 2]!) < chord(i)) hold(p[i]!, p[i + 2]!, chord(i), still(i), still(i + 2));
        if (rest) for (let i = 1; i + long <= n; i++) if (p[i]!.distanceTo(p[i + long]!) < reach) hold(p[i]!, p[i + long]!, reach, i < 2, i + long === n);
      }
      if (rest) for (let i = 2; i < n; i++) rest(p[i]!);
      for (let i = 2; i <= n; i++) if (!still(i) && p[i]!.y < floor + r) {
        p[i]!.y = floor + r;
        // It runs out along the ground the way it was already leaning.
        if (!to) p[i]!.x += 0.004;
      }
    }
    // Slack settles in small ripples that rubber is too stiff to keep.
    if (to && !rest) for (let k = 0; k < 12; k++) for (let i = 2; i < n; i++) if (!still(i)) p[i]!.multiplyScalar(2).add(p[i - 1]!).add(p[i + 1]!).multiplyScalar(0.25);
    // Where nothing holds its end, it can be given its exact length.
    if (!rest) for (let i = Math.max(1, grip); i < n; i++) p[i + 1]!.sub(p[i]!).setLength(len[i]!).add(p[i]!);
    u.set(0, 0, 1);
    for (let j = 0; j < n + 3; j++) {
      const i = Math.min(n, j);
      t.subVectors(p[Math.min(n, i + 1)]!, p[Math.max(0, i - 1)]!).normalize();
      u.addScaledVector(t, -u.dot(t)).normalize();
      w.crossVectors(t, u);
      // The last two rings turn in over the open end.
      const rad = j > n ? (j === n + 1 ? HOSE.bore / 2 : HOSE.bore / 2 - 0.002) : r;
      const inn = j === n + 2 ? -0.12 : 0;
      for (let k = 0; k < radial; k++) {
        const a = (k / radial) * TAU;
        const [c, s] = [Math.cos(a), Math.sin(a)];
        const o = (j * radial + k) * 3;
        const sign = j > n ? -1 : 1;
        for (const [q, v] of [u.x * c + w.x * s, u.y * c + w.y * s, u.z * c + w.z * s].entries()) {
          nrm[o + q] = v * sign;
          pos[o + q] = [p[i]!.x, p[i]!.y, p[i]!.z][q]! + v * rad + [t.x, t.y, t.z][q]! * inn;
        }
      }
    }
    g.getAttribute("position").needsUpdate = true;
    g.getAttribute("normal").needsUpdate = true;
    return p;
  };
}
/** The last elbow, which swings on the tip's swivel, and the steel end of the hose. */
function* tipElbow(p: Paints, d: Detail): Generator<void, THREE.Group> {
  const g = new THREE.Group();
  pipe(g, p.pipe, d, [v3(0, 0, 0.26), v3(0, 0, HOSE_LANE), v3(0, -0.24, HOSE_LANE)], R, BEND, 24);
  clamp(g, p.boom, d, v3(0, 0, 0.29), v3(0, 0, 1), LINE.clamp, 0.4);
  clamp(g, p.boom, d, v3(0, -0.2, HOSE_LANE), v3(0, 1, 0), LINE.clamp, 0.4);
  turn(g, mats.steel(), [[HOSE.outside / 2 + 0.006, -0.42], [HOSE.outside / 2 + 0.008, -0.415], [HOSE.outside / 2 + 0.008, -0.26], [R, -0.235]], 0, 0, HOSE_LANE, { seg: d.seg(24) });
  if (d.fine) {
    for (const y of [-0.3, -0.37]) turn(g, chassis, [[HOSE.outside / 2 + 0.008, y - 0.01], [HOSE.outside / 2 + 0.013, y - 0.009], [HOSE.outside / 2 + 0.013, y + 0.009], [HOSE.outside / 2 + 0.008, y + 0.01]], 0, 0, HOSE_LANE, { seg: 24 });
    // Safety chain from the hose to the section.
    for (let i = 0; i < 9; i++) {
      const t = i / 8;
      const link = new THREE.Mesh(new THREE.TorusGeometry(0.013, 0.0035, 5, 10), bright);
      link.scale.set(1, 1.5, 1);
      link.position.set(0.1 * Math.sin(t * Math.PI) + 0.07, -0.3 + t * 0.26, HOSE_LANE - 0.04 + t * 0.12);
      link.rotation.y = i % 2 ? Math.PI / 2 : 0;
      g.add(link);
    }
  }
  return yield* welding(d, g, WEAR);
}

/* ---------- Assembly ---------- */

export interface HoseHold {
  /** On its hook under section 4, as it travels. */
  hooked?: boolean;
  /** Lean of the hanging hose, radians: outward along the boom, and to its left. */
  swing?: readonly [out: number, left: number];
  /** Where it passes through someone's hands, in the boom's plane frame. */
  to?: V3;
  /** Height of the ground in this frame. */
  floor: number;
}
export interface Boom {
  /** Turns about y with the slewing ring; its x points along the boom. */
  plane: THREE.Group;
  /** The four sections, nearest first. */
  sections: THREE.Group[];
  /** Returns the middle line of the end hose, in the plane's frame. */
  set(q: BoomAngles, hose: HoseHold): readonly V3[];
}
export function* makeBoom(p: Paints, d: Detail, lens: Lenses): Generator<void, Boom> {
  const plane = new THREE.Group();
  plane.add(yield* turret(p, d));
  const sections = [yield* sectionA(p, d, lens), yield* sectionB(p, d), yield* sectionC(p, d), yield* sectionD(p, d)].map((mesh) => {
    const g = new THREE.Group();
    g.add(mesh);
    return g;
  });
  sections.forEach((g, i) => {
    (i ? sections[i - 1]! : plane).add(g);
    g.position.set(i ? L[i - 1]! : pivot[0], i ? 0 : pivot[1], 0);
  });
  const rams: Ram[] = [];
  for (const [i, c] of BOOM_CYLINDERS.entries()) {
    yield;
    const [closed, open] = STROKES[i]!;
    const small = [1, 1, 0.82, 0.66][i]!;
    rams.push(ram(i ? sections[i - 1]! : plane, p.boom, d, { ...c, closed, open, eye: i ? 0.088 * small : EYE, pin: i ? 0.031 * small : 0.055, axis: v3(0, 0, i < 2 ? -1 : 1) }, WEAR, c.count));
  }
  yield;
  const arms: ((knee: XY, far: XY) => void)[] = [];
  for (const n of [0, 1, 2] as const) arms.push(yield* levers(sections[n]!, p, d, n));
  yield;
  const elbow = yield* tipElbow(p, d);
  plane.add(elbow);
  const tail = endHose(plane, d);
  yield;

  // Hoses over the first pin and round joints 2 to 4: how many, and where each bundle leaves and joins the tubes.
  const bundles = [
    { n: 4, r: 0.016, length: 2.05, a: [-0.535, 2.99], da: [-1, 0.3], b: [0.7, at(SECTIONS[0], 0.75)[1] + 0.045], db: [1, 0.03], aside: 0 },
    { n: 4, r: 0.0125, length: 1.95, a: [L[0] - 0.62, 0.33], da: [1, 0], b: [0.72, 0.3], db: [1, 0], aside: 0.09 },
    { n: 2, r: 0.0125, length: 1.75, a: [L[1] - 0.87, -0.13], da: [1, 0], b: [0.67, -0.185], db: [1, 0.05], aside: 0.09 },
    { n: 1, r: 0.01, length: 1.5, a: [L[2] - 0.82, 0.155], da: [1, 0], b: [0.72, 0.13], db: [1, 0], aside: 0.08 },
  ].map((b) => (d.fine ? b : { ...b, n: 1, r: b.r * Math.sqrt(b.n) }));
  const runs = hoses(plane, mats.hose(), d, bundles.flatMap((b) => Array.from({ length: b.n }, (_, i) => ({ r: b.r, length: b.length + i * 0.05 }))));
  const end = (s: THREE.Object3D | null, x: number, y: number, z: number, dx: number, dy: number): HoseEnd => {
    const e = { at: v3(x, y, z), along: v3(dx, dy, 0).normalize() };
    if (s) {
      e.at.applyMatrix4(s.matrixWorld).applyMatrix4(home);
      e.along.transformDirection(s.matrixWorld).transformDirection(home);
    }
    return e;
  };
  const home = new THREE.Matrix4();
  const [a, b, bulge, hub] = [v3(), v3(), v3(), v3()];
  const down = v3();

  return {
    plane,
    sections,
    set(q, hose) {
      const shape = boomShape(q);
      sections[0]!.rotation.z = q[0];
      a.set(...(FOOT.base as [number, number]), FOOT.apart);
      const [c, s] = [Math.cos(q[0]), Math.sin(q[0])];
      b.set(pivot[0] + FOOT.rod[0] * c - FOOT.rod[1] * s, pivot[1] + FOOT.rod[0] * s + FOOT.rod[1] * c, FOOT.apart);
      rams[0]!.set(a, b);
      rams[0]!.set(a.setZ(-FOOT.apart), b.setZ(-FOOT.apart), 1);
      for (const n of [1, 2, 3] as const) {
        sections[n]!.rotation.z = LINKAGES[n - 1]!.sense * (q[n] - Math.PI);
        const k = links(n, q[n]);
        const x = L[n - 1]!;
        rams[n]!.set(a.set(x + k.base[0], k.base[1], 0), b.set(x + k.knee[0], k.knee[1], 0));
        arms[n - 1]!(k.knee, k.guide);
      }
      plane.updateMatrixWorld(true);
      home.copy(plane.matrixWorld).invert();
      let n = 0;
      bundles.forEach((k, j) => {
        for (let i = 0; i < k.n; i++) {
          // The ends lie on the webs of their own sections.
          const [z, far] = j ? [SECTIONS[j - 1]!.width / 2 + 0.004, SECTIONS[j]!.width / 2 + 0.004] : [(i - 1.5) * 0.05, (i - 1.5) * 0.05];
          const drop = j ? i * 0.032 : 0;
          const from = end(j ? sections[j - 1]! : null, k.a[0]!, k.a[1]! - drop, z, k.da[0]!, k.da[1]!);
          const to = end(sections[j]!, k.b[0]!, k.b[1]! - drop, far, k.db[0]!, k.db[1]!);
          // The slack stands off outwards from the pin.
          hub.set(shape.pins[j]![0], shape.pins[j]![1], z);
          bulge.addVectors(from.at, to.at).multiplyScalar(0.5).sub(hub);
          bulge.set(from.along.x - to.along.x + bulge.x * 1.2, from.along.y - to.along.y + bulge.y * 1.2, 0);
          if (bulge.lengthSq() < 1e-6) bulge.set(0, 1, 0);
          // Those at the turret go round the front of the first pin.
          if (!j) bulge.set(Math.cos(2.4 + 0.47 * q[0]), Math.sin(2.4 + 0.47 * q[0]), 0);
          runs.lay(n++, from, to, bulge.normalize(), k.aside);
        }
      });
      // The tip's swivel lets the elbow hang the way the hose pulls.
      const tip = v3(shape.pins[4]![0], shape.pins[4]![1], 0);
      const [out, left] = hose.swing ?? [0, 0];
      down.set(Math.sin(out), -Math.cos(out) * Math.cos(left), Math.sin(left)).normalize();
      let to = hose.to;
      if (hose.hooked) to = v3(HOOK, -0.02, 0.245).applyMatrix4(sections[3]!.matrixWorld).applyMatrix4(home);
      let lean = to ? Math.atan2(to.x - tip.x, Math.max(0.4, tip.y - to.y)) : out;
      let rest: ((point: V3) => void) | undefined;
      if (hose.hooked) {
        // The elbow turns with the section, which the hose lies along even when the boom has tipped it over.
        const slope = shape.slopes[3]!;
        lean = 0.92 + slope - PARKED;
        const [near, c, s] = [shape.pins[3]!, Math.cos(slope), Math.sin(slope)];
        rest = (q) => {
          const x = (q.x - near[0]) * c + (q.y - near[1]) * s;
          const y = (q.y - near[1]) * c - (q.x - near[0]) * s;
          // Off the box the shorter way: up from its plate, or out past the wider section behind it, towards the hook.
          const room = HOSE.outside / 2 + 0.005;
          const short = at(SECTIONS[3], x)[1] + room - y;
          const side = SECTIONS[2].width / 2 + room - q.z;
          if (short <= 0 || side <= 0) return;
          if (side < short) q.z += side;
          else q.set(q.x - s * short, q.y + c * short, q.z);
        };
      }
      elbow.position.copy(tip);
      elbow.rotation.z = lean;
      const lead = v3(Math.sin(lean), -Math.cos(lean), 0);
      const top = tip.clone().addScaledVector(lead, 0.27).setZ(HOSE_LANE);
      return tail(top, lead, down, hose.floor, to, rest);
    },
  };
}
