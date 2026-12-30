/**
 * The cement works round the kiln line, joined up the way such a plant works. Stone comes down a belt from the quarry to
 * its dome and on to the raw mill, which the preheater's hot gas dries and carries. Its cyclones drop the meal, the gas goes
 * through a bag filter to the stack, and an elevator lifts the meal into its silo. Clinker leaves the cooler for a silo of
 * its own, is ground in the finish mills, and waits in six silos over the load-out.
 *
 * Metres, y up. The kiln line's own frame: clinker moves to +x, the viewer stands on the +z side.
 */
import * as THREE from "three";
import { node, paint, v3, type V3 } from "./kit";
import { BELT, beltAt } from "./cooler-grate";
import { heaped, rubble } from "./haul-truck";
import { coarse, fromAfar, isCoarse, settle } from "./kiln-fuse";
import { litRooms } from "./lit-rooms";
import {
  bagFilter, bar, blower, blows, blueSheet, box, casing, chimney, concrete, cyl, dark, drum, duct, elevator, frame, gallery, girder, hall, hbeam, ladder, type Lit, machine, paleSheet, pier,
  placed, plain, rack, rail, roofing, silo, sock, stairs, turn, TAU, wallLamp, windowAt,
} from "./works-parts";

/** How high the ground lies at a place. */
type Height = (x: number, z: number) => number;

/** Where the gas leaves the preheater's fan, as `preheater.ts` draws it. */
const HOT = { x: -81.6, y: 12.03, z: 2.3, r: 1.35 } as const;
/** Where the cooler's spent air leaves its hood, as `cooler-hood.ts` draws it. */
const SPENT = { x: 63.4, y: 15.2, z: -12.8, r: 1.25 } as const;

/** Where the masts of the power line stand, on its way over the hill. */
export const MASTS: [x: number, z: number][] = [[-8, -132], [34, -262], [92, -430], [160, -620]];

const porcelain = plain(paint("#6b4a3a", { rough: 0.35, coat: 0.6 }));
const wire = plain(paint("#8d9294", { rough: 0.5, coat: 0, metal: 0.6 }));

/** Two posts and a beam under a duct at height `y`. */
function saddle(g: THREE.Object3D, x: number, y: number, z: number, r: number, across: V3) {
  for (const s of [-1, 1]) {
    const p = v3(x, 0, z).addScaledVector(across, s * (r + 0.35));
    hbeam(g, girder, p, p.clone().setY(y + 0.3), 0.34, 0.3, across);
    box(g, concrete, 1.1, 0.7, 1.1, p.x, 0.2, p.z);
  }
  const [a, b] = [-1, 1].map((s) => v3(x, y - r - 0.2, z).addScaledVector(across, s * (r + 0.35)));
  hbeam(g, girder, a!, b!, 0.36, 0.3);
}
/** An air slide: a closed box in which powder flows down on a cushion of air. */
function slide(g: THREE.Object3D, a: V3, b: V3, w = 0.7) {
  const d = b.clone().sub(a);
  const m = box(g, casing, d.length(), w * 1.1, w, (a.x + b.x) / 2, (a.y + b.y) / 2, (a.z + b.z) / 2);
  m.rotation.set(0, -Math.atan2(d.z, d.x), Math.atan2(d.y, Math.hypot(d.x, d.z)), "YZX");
}

/* ---------- Raw side ---------- */

const MILL = { x: [-133, -124.3, -115.7, -107], z: [-19, -10, -1], floors: [9.5, 18, 27, 36, 44], cx: -115.7, cz: -10 } as const;
/** The raw mill in its open frame: rollers under a classifier, cyclones over them, and the bay with the feed bins clad. */
export function rawMill(g: THREE.Object3D, lit: Lit) {
  const { x: X, z: Z, floors, cx, cz } = MILL;
  const top = floors.at(-1)!;
  for (const x of X) for (const z of Z) if (!(x === cx && z === cz)) {
    hbeam(g, girder, v3(x, 0, z), v3(x, x < -110 && x > -130 ? 36 : top, z), 0.62, 0.6, v3(0, 0, 1));
    pier(g, 2, 1.8, 2, x, -0.6, z, { top: 9 });
  }
  floors.forEach((y, i) => {
    const under = i ? floors[i - 1]! : 0;
    for (const z of [Z[0], Z[2]]) hbeam(g, girder, v3(X[0], y, z), v3(X[3], y, z), 0.7, 0.34);
    for (const x of X) hbeam(g, girder, v3(x, y, Z[0]), v3(x, y, Z[2]), 0.6, 0.3);
    // Bracing where it is out of the way of the ducts.
    const [a, b] = i % 2 ? [X[1], X[2]] : [X[2], X[1]];
    bar(g, girder, v3(a, under, Z[2]), v3(b, y, Z[2]), 0.13, 6);
    bar(g, girder, v3(X[2], y, Z[2]), v3((X[2] + X[3]) / 2, under, Z[2]), 0.13, 6);
    bar(g, girder, v3(X[3], y, Z[2]), v3((X[2] + X[3]) / 2, under, Z[2]), 0.13, 6);
    for (const [p, q] of [[Z[0], Z[1]], [Z[2], Z[1]]] as const) bar(g, girder, v3(X[3], under, p), v3(X[3], y, q), 0.13, 6);
    // Walkways round the mill, with rails to the outside.
    box(g, frame, X[3] - X[1], 0.16, 3, (X[3] + X[1]) / 2, y + 0.38, Z[2] - 1.4);
    box(g, frame, X[3] - X[1], 0.16, 3, (X[3] + X[1]) / 2, y + 0.38, Z[0] + 1.4);
    box(g, frame, 3, 0.16, Z[2] - Z[0] - 6, X[3] - 1.4, y + 0.38, cz);
    rail(g, [v3(X[1], y + 0.45, Z[2] + 0.15), v3(X[3] + 0.15, y + 0.45, Z[2] + 0.15), v3(X[3] + 0.15, y + 0.45, Z[0])]);
    lit.lamps.push(v3(X[3] - 0.6, y + 3, Z[2] - 0.6), v3(X[2], y + 3, Z[2] - 0.8));
  });
  // The bay with feed bins and the lift.
  const bay = hall(g, lit, { x: (X[0] + X[1]) / 2, z: cz, w: X[1] - X[0] + 0.7, h: top + 2, d: Z[2] - Z[0] + 1.2, doors: [[-1.6, 3.4, 4], [2.8, 1.1, 2.2]], windows: [12.5, 21, 30, 39], louvres: 2.4, seed: 5 });
  sock(bay, -1, top + 2.4, 2, 0.5, 1.15);
  sock(bay, 1.6, top + 2.4, -4, 0, 1);

  // Mill on its block, with four rollers pressed down by hydraulics.
  pier(g, 11, 4.2, 11, cx, -0.6, cz, { top: 6 });
  turn(g, casing, [[3.5, 3.6], [3.5, 4.6], [4.1, 5.2], [4.1, 10.4], [3.5, 12.4], [3.5, 13.6], [4, 15.4], [4, 19.2], [2.3, 21.6], [1.7, 22.2]], cx, 0, cz, { seg: 40 });
  for (const y of [5.2, 10.4, 13.6, 19.2]) turn(g, frame, [[3.6, y - 0.14], [y === 13.6 ? 3.75 : 4.3, y - 0.14], [y === 13.6 ? 3.75 : 4.3, y + 0.14], [3.6, y + 0.14]], cx, 0, cz, { seg: 40 });
  for (let i = 0; i < 4; i++) {
    const p = node(g, cx, 0, cz, { ry: (i * TAU) / 4 + TAU / 8 });
    box(p, machine, 2.5, 2.7, 1.9, 0, 7.7, 4.5);
    cyl(p, machine, 0.42, 3.4, -0.8, 5.2, 5.1, { seg: 12 });
    cyl(p, machine, 0.42, 3.4, 0.8, 5.2, 5.1, { seg: 12 });
    box(p, girder, 3, 0.7, 1.4, 0, 9.4, 4.6);
  }
  box(g, machine, 5.6, 2.6, 2.6, cx + 6.2, 2.3, cz);
  box(g, machine, 1.8, 2, 2, cx, 23, cz);
  // Gas and meal go up to four cyclones, and gas alone on to the fan.
  const riser = v3(cx, 22.2, cz);
  duct(g, casing, [riser, v3(cx, 41.6, cz)], 1.7, { seg: 24, flange: isCoarse() ? 0 : 5 });
  turn(g, casing, [[1.7, 41], [1.9, 41.4], [1.9, 43.4], [0, 43.9]], cx, 0, cz, { seg: 24 });
  for (const sx of [-1, 1]) for (const sz of [-1, 1]) {
    const [x, z] = [cx + sx * 4.35, cz + sz * 4.4];
    turn(g, casing, [[0.42, 24.6], [0.42, 25.6], [2.35, 32], [2.35, 40.6], [1.15, 41.4], [1.15, 43]], x, 0, z, { seg: 28 });
    for (const y of [32, 36.4, 40.4]) turn(g, frame, [[2.35, y - 0.1], [2.56, y - 0.1], [2.56, y + 0.1], [2.35, y + 0.1]], x, 0, z, { seg: 28 });
    const inlet = box(g, casing, 3.6, 2.6, 1.5, cx + sx * 2.5, 38.9, cz + sz * 3.2);
    inlet.rotation.y = -sx * sz * 0.62;
    bar(g, casing, v3(x, 24.8, z), v3(cx - 3.5, 21.8, cz - 7.6), 0.32, 8);
  }
  for (const sz of [-1, 1]) duct(g, casing, [v3(cx - 4.35, 42.8, cz + sz * 4.4), v3(cx - 4.35, 45, cz + sz * 4.4), v3(cx + 7, 45, cz + sz * 4.4), v3(cx + 11.2, 45, cz)], 1.25, { seg: 20, bend: 1.5, steps: 3, flange: isCoarse() ? 0 : 5 });
  for (const sz of [-1, 1]) cyl(g, casing, 1.15, 2.4, cx + 4.35, 43.9, cz + sz * 4.4, { seg: 20 });
  for (const x of [-119, -111.5]) lit.lamps.push(v3(x, 47.4, -5));
}

/** From the preheater's fan through mill, cyclones and fan to the bag filter, and through a second fan into the stack. */
export function gasPath(g: THREE.Object3D, lit: Lit) {
  const seg = 24;
  const flange = isCoarse() ? 0 : 5;
  const z = v3(0, 0, 1);
  const x = v3(1, 0, 0);
  // Hot gas to the mill's foot, with the damper that sends it past the mill when that stands still.
  duct(g, casing, [v3(HOT.x, HOT.y, HOT.z), v3(MILL.cx, HOT.y, HOT.z), v3(MILL.cx, 7.6, HOT.z), v3(MILL.cx, 7.6, MILL.cz + 3.4)], HOT.r, { seg, flange });
  for (const at of [-93, -104]) saddle(g, at, HOT.y, HOT.z, HOT.r, z);
  // Down from the cyclones to the mill's fan.
  const fan = { x: -86, y: 4.6, z: -10, r: 2 } as const;
  duct(g, casing, [v3(MILL.cx + 10.6, 45, MILL.cz), v3(-104.2, 45, MILL.cz), v3(-104.2, fan.y, MILL.cz), v3(fan.x - 1, fan.y, fan.z)], 1.8, { seg: 28, bend: 3, flange: isCoarse() ? 0 : 5.5 });
  for (const y of [18.6, 27.6, 36.6]) hbeam(g, girder, v3(-107, y, MILL.cz + 2.2), v3(-102, y, MILL.cz + 2.2), 0.36, 0.3);
  saddle(g, -95, fan.y, fan.z, 1.8, z);
  blower(g, fan.x, fan.y, fan.z, fan.r);
  // Filter: gas in at its lower box from the east, out of the upper one to the west.
  const f = { x: -104, z: 26 } as const;
  bagFilter(g, lit, { ...f, bays: 6, rows: 2, base: 8, tall: 9 });
  const out = blows(fan.x, fan.y, fan.z, fan.r);
  duct(g, casing, [out, v3(out.x, 19.6, out.z), v3(out.x, 19.6, f.z), v3(out.x, 9.9, f.z), v3(f.x + 13.4, 9.9, f.z)], 1.7, { seg: 28, bend: 2.8, flange: isCoarse() ? 0 : 5.5 });
  for (const at of [-4, 12]) saddle(g, out.x, 19.6, at, 1.7, x);
  duct(g, casing, [v3(out.x, HOT.y, HOT.z), v3(out.x, 18.6, HOT.z)], 1.2, { seg, flange: 0 });
  box(g, machine, 2.9, 0.7, 2.9, out.x, 15.6, HOT.z);
  box(g, machine, 0.9, 0.9, 0.9, out.x + 1.9, 15.6, HOT.z);
  const last = { x: -127.6, y: 4.4, z: 26, r: 2 } as const;
  duct(g, casing, [v3(f.x - 13.4, 14.6, f.z), v3(-122.4, 14.6, f.z), v3(-122.4, last.y, f.z), v3(last.x + 0.9, last.y, last.z)], 1.7, { seg: 28, bend: 2.4, flange: isCoarse() ? 0 : 5 });
  blower(g, last.x, last.y, last.z, last.r, Math.PI);
  const up = blows(last.x, last.y, last.z, last.r, Math.PI);
  duct(g, casing, [up, v3(up.x, 14.4, up.z), v3(-139.4, 14.4, up.z)], 1.7, { seg: 28, bend: 2.6, flange: isCoarse() ? 0 : 5 });
  chimney(g, lit, -142, up.z, 96, 3.7, 2.2);
}

/** The crusher's house on the quarry's floor, which way it is turned, and how far from its middle a truck's rear axle stops to tip. */
export const CRUSHER = { x: -268, z: -344, ry: 0.45, stop: 28.5 } as const;
/**
 * Beside the crusher's house: a hopper at the height of the ground, which is never emptied, so that rock falls on rock, an
 * apron feeder that carries it up into the house, and a hammer on a boom for blocks that are too big.
 */
function hopper(house: THREE.Object3D) {
  const g = node(house, 0, 0, 0, { ry: CRUSHER.ry });
  const [wall, near, far] = [6.5, 19.5, 26.5];
  // Low enough in front for the lip of a raised body, 0.97 m up, and a stop for the wheels.
  box(g, concrete, 0.6, 1.75, 9.4, far + 0.3, -0.125, 0);
  for (const s of [-1, 1]) {
    box(g, concrete, far - near + 0.6, 4, 0.6, (near + far) / 2, 1, s * 4.4);
    // The feeder's sides, its legs, and the rail along its walkway.
    const [a, b] = [v3(near + 1, 0.9, s * 1.6), v3(wall, 6.2, s * 1.6)];
    const d = b.clone().sub(a);
    const m = box(g, machine, d.length(), 1.7, 0.16, (a.x + b.x) / 2, (a.y + b.y) / 2, a.z);
    m.rotation.z = Math.atan2(d.y, d.x);
    for (const t of [0.35, 0.72]) hbeam(g, girder, v3(a.x + d.x * t, -0.3, a.z), v3(a.x + d.x * t, a.y + d.y * t, a.z), 0.34, 0.3);
    box(g, concrete, 0.6, 4, 3, near, 1, s * 3.1);
  }
  const up = Math.atan2(5.3, -(near + 1 - wall));
  const pan = box(g, dark, 15, 0.5, 3.1, (near + 1 + wall) / 2, 3, 0);
  pan.rotation.z = up;
  heaped(g, rubble, 14.4, 2.9, 0.3, (near + 1 + wall) / 2, 3.35, 0).rotation.z = up - Math.PI;
  heaped(g, rubble, far - near, 8.2, 0.9, (near + far) / 2, 0.15, 0);
  box(g, dark, 0.3, 3.4, 3.8, wall + 0.05, 7, 0);
  box(g, girder, 1.6, 0.3, 4.6, wall + 0.6, 8.9, 0);
  // The hammer.
  const post = v3((near + far) / 2 - 1.2, 0, -6.2);
  cyl(g, concrete, 0.9, 3.2, post.x, 1.2, post.z, { seg: 14 });
  cyl(g, machine, 0.55, 1.3, post.x, 3.4, post.z, { seg: 12 });
  const [elbow, wrist] = [v3(post.x - 1.4, 7.6, -3.4), v3(post.x + 0.4, 5.4, -0.4)];
  hbeam(g, machine, v3(post.x, 3.8, post.z), elbow, 0.5, 0.42);
  hbeam(g, machine, elbow, wrist, 0.42, 0.34);
  bar(g, dark, wrist, v3(wrist.x + 0.1, 2.2, wrist.z + 0.2), 0.24, 8);
}

/** Stone's dome with the belt over it, and the meal silo with its lift. */
export function stores(g: THREE.Object3D, lit: Lit, height: Height) {
  // Dome of steel tubes and sheet on a ring wall.
  const [x, z, r] = [-190, -96, 30];
  drum(g, x, z, r, -0.5, 5, { top: 4, seg: 64 });
  const curve = Array.from({ length: 9 }, (_, i): [number, number] => [r * Math.cos((i / 8) * 1.46), 5 + 18.5 * Math.sin((i / 8) * (Math.PI / 2))]);
  turn(g, paleSheet, [...curve, [0, 23.6]], x, 0, z, { seg: 48 });
  const at = (i: number, a: number) => v3(x + (curve[i]![0] + 0.12) * Math.cos(a), curve[i]![1] + 0.05, z + (curve[i]![0] + 0.12) * Math.sin(a));
  const n = isCoarse() ? 12 : 24;
  for (let i = 0; i < 8; i++) for (let k = 0; k < n; k++) {
    const [a, b] = [((k + (i % 2) / 2) * TAU) / n, ((k + 0.5 + (i % 2) / 2) * TAU) / n];
    bar(g, roofing, at(i, a), at(i + 1, b), 0.14, 3);
    bar(g, roofing, at(i, a), at(i + 1, b - TAU / n), 0.14, 3);
    if (!isCoarse()) bar(g, roofing, at(i, a), at(i, a + TAU / n), 0.14, 3);
  }
  hall(g, lit, { x, z: z + 1, w: 9, h: 28.5, d: 8, windows: [], mat: blueSheet });
  hall(g, lit, { x: x + 21, z: z + 23, w: 8, h: 7.5, d: 10, ry: 0.75, doors: [[0, 4.6, 5]], mat: blueSheet });
  // The belt starts at the foot of the crusher's house.
  const { x: cx, z: cz, ry } = CRUSHER;
  const floor = height(cx, cz);
  const crusher = node(g, cx, floor, cz);
  hall(crusher, lit, { x: 0, z: 0, w: 13, h: 17, d: 12, ry, doors: [[-3, 4.2, 4.6]], windows: [9.5], louvres: 1.6, seed: 21 });
  hopper(crusher);
  gallery(g, lit, v3(cx + 5, floor + 5.5, cz + 7), v3(x, 27, z - 3), { legs: 6, height });
  gallery(g, lit, v3(-172, 5.5, -76), v3(-129, 31, -19), { w: 2.8, legs: 3, height });

  silo(g, lit, { x: -92, z: -46, r: 10, h: 62, ribs: 4, ry: 0.6, sock: [0.3, 0.2], climb: true, door: true });
  elevator(g, -104.6, -46, 67, Math.PI / 2);
  slide(g, v3(-103.4, 65, -46), v3(-94, 63.2, -46));
  slide(g, v3(MILL.cx - 3.5, 21, MILL.cz - 7.8), v3(-104.6, 5, -44.6));
  slide(g, v3(-84, 7, -40.4), v3(-64.6, 3.4, -9));
  for (const k of [0.25, 0.75]) {
    const p = v3(-84, 7, -40.4).lerp(v3(-64.6, 3.4, -9), k);
    hbeam(g, girder, v3(p.x, 0, p.z), v3(p.x, p.y, p.z), 0.24, 0.24);
  }
}

/* ---------- Clinker, cement and coal ---------- */

/** The tower at the end of the pan conveyor, the clinker silo, and the belts to it and from it. */
export function clinker(g: THREE.Object3D, lit: Lit, height: Height) {
  const end = beltAt(BELT.count * BELT.pitch, v3());
  const tower = hall(g, lit, { x: end.x + 4, z: 0, w: 9, h: 14.5, d: 8.4, doors: [[1.8, 3.2, 3.8], [-2.4, 1.1, 2.2]], windows: [8.4], louvres: 1.6, seed: 9 });
  sock(tower, -2, 14.9, -1, 0.3, 1);
  rail(tower, [v3(-4.7, 14.8, 4.4), v3(4.7, 14.8, 4.4), v3(4.7, 14.8, -4.4)]);
  gallery(g, lit, v3(end.x + 6, 12, -2), v3(146, 38.4, -38), { legs: 3, height });
  const [x, z, r, h] = [150, -40, 17, 27];
  drum(g, x, z, r, -0.5, h, { seg: 80 });
  for (let i = 0; i < 6; i++) {
    const a = ((i + 0.5) * TAU) / 6;
    pier(g, 2.2, h + 0.8, 1.3, x + (r + 0.1) * Math.sin(a), 0, z + (r + 0.1) * Math.cos(a), { ry: a });
  }
  turn(g, concrete, [[r, h], [r + 0.35, h], [r + 0.35, h + 0.6], [r - 0.2, h + 0.6]], x, 0, z, { seg: 80 });
  turn(g, roofing, [[r - 0.2, h + 0.5], [3.4, h + 9.2], [0, h + 9.4]], x, 0, z, { seg: 48 });
  if (!isCoarse()) for (let i = 0; i < 24; i++) {
    const a = (i * TAU) / 24;
    bar(g, frame, v3(x + (r - 0.3) * Math.cos(a), h + 0.7, z + (r - 0.3) * Math.sin(a)), v3(x + 3.4 * Math.cos(a), h + 9.3, z + 3.4 * Math.sin(a)), 0.1, 3);
  }
  const head = node(g, x, h + 8.6, z);
  hall(head, lit, { x: 0, z: 0, w: 9, h: 6.4, d: 7.4, windows: [4], seed: 3, mat: paleSheet });
  sock(head, 1.6, 6.8, -1, 0, 1);
  stairs(g, x + 4, z + r + 4, h + 1);
  bar(g, girder, v3(x + 4, h, z + r + 1), v3(x + 2, h + 8.4, z + 4), 0.2, 6);
  gallery(g, lit, v3(146, 3.2, -57), v3(124, 21, -105), { w: 2.8, legs: 2, height });
}
/** Finish mills with their separator tower, filter and chimney. */
export function finishMill(g: THREE.Object3D, lit: Lit) {
  const main = hall(g, lit, { x: 118, z: -118, w: 46, h: 24, d: 24, doors: [[-15, 5, 5.4], [6, 5, 5.4], [14, 1.2, 2.2]], windows: [10.5], louvres: 3, vents: 6, seed: 21 });
  rail(main, [v3(-23, 24.4, 12.1), v3(23, 24.4, 12.1), v3(23, 24.4, -12)]);
  const sep = hall(g, lit, { x: 84, z: -118, w: 18, h: 36, d: 20, mat: paleSheet, doors: [[-4, 3.4, 4]], windows: [8, 16, 24], louvres: 2.4, seed: 14 });
  sock(sep, -4, 36.4, 3, 0, 1.3);
  sock(sep, 3, 36.4, -2, 0, 1.1);
  bagFilter(g, lit, { x: 112, z: -96, bays: 4, base: 7.4, tall: 8 });
  duct(g, casing, [v3(103.4, 12.4, -96), v3(98.6, 12.4, -96), v3(98.6, 30, -96), v3(98.6, 30, -107), v3(92, 30, -110)], 1, { seg: 20, bend: 1.8, flange: isCoarse() ? 0 : 4 });
  turn(g, casing, [[0.95, 15], [0.95, 41], [0.8, 41], [0.8, 39]], 119, 0, -98.8, { seg: 20 });
  for (const y of [22, 32, 40.6]) turn(g, frame, [[0.95, y - 0.12], [1.15, y - 0.12], [1.15, y + 0.12], [0.95, y + 0.12]], 119, 0, -98.8, { seg: 20 });
  for (const s of [-1, 1]) bar(g, girder, v3(119, 31.6, -98.8), v3(119 + s * 5, 24.4, -106.4), 0.1, 5);
}
/** Tankers that stand and load: under which spout, on which lane, and the way they head along x. */
export const LOADING = [{ spout: 40, z: -100.2, to: 1 }, { spout: 63, z: -94.4, to: -1 }] as const;
/** Six cement silos under one gallery, the lift that fills them, and the lanes where tankers load. */
export function cement(g: THREE.Object3D, lit: Lit) {
  const [xs, zs, h] = [[26, 43, 60], [-112, -129], 46];
  for (const [i, x] of xs.entries()) for (const [k, z] of zs.entries()) silo(g, lit, { x, z: z!, r: 7.6, h, ry: k ? Math.PI : 0, sock: i === 1 ? undefined : [i ? 0.35 : -0.35, 0.62], climb: k === 0 && i === 0 });
  const top = node(g, 43, h + 0.4, -120.5);
  hall(top, lit, { x: 0, z: 0, w: 52, h: 5.4, d: 5.6, windows: [3.4], mat: blueSheet, seed: 31 });
  elevator(g, 70.8, -116, h + 9, Math.PI / 2);
  slide(g, v3(70.8, h + 6.6, -117), v3(66, h + 5, -120));
  slide(g, v3(76, 9, -112), v3(71, 4, -114));
  stairs(g, 70.8, -124, h + 1.4);

  // Load-out: scales under a roof, a spout for each lane, and the clerk's cabin.
  const [y, z0, z1] = [11.4, -103.2, -91.4];
  for (const x of [20, 31.5, 43, 54.5, 66]) for (const z of [z0, (z0 + z1) / 2, z1]) {
    hbeam(g, girder, v3(x, 0, z), v3(x, y, z), 0.4, 0.36, v3(0, 0, 1));
    if (x < 66) for (const up of [y, y - 5.2]) if (up === y || z === z0) hbeam(g, girder, v3(x, up, z), v3(x + 11.5, up, z), 0.42, 0.24);
  }
  for (const x of [20, 31.5, 43, 54.5, 66]) hbeam(g, girder, v3(x, y, z0), v3(x, y, z1), 0.42, 0.24);
  for (const x of [20, 54.5]) bar(g, girder, v3(x, 0, z1), v3(x + 11.5, y, z1), 0.09, 4);
  box(g, blueSheet, 48, 2, 0.16, 43, y + 0.6, z1 + 0.5);
  box(g, blueSheet, 0.16, 2, 13, 67, y + 0.6, (z0 + z1) / 2);
  box(g, roofing, 48.4, 0.3, 13.4, 43, y + 1.5, (z0 + z1) / 2);
  for (const [i, x] of xs.entries()) for (const [k, z] of [-100.2, -94.4].entries()) {
    const sx = x + (k ? 3 : -3);
    slide(g, v3(x, 14.2, -105.4), v3(sx, y + 1.9, z));
    cyl(g, casing, 0.55, 1.6, sx, y - 0.6, z, { seg: 12 });
    // The spout is let down where a tanker stands.
    const low = LOADING.some((t) => t.spout === sx && t.z === z) ? 3.4 : 5;
    turn(g, dark, [[0.2, low], [0.34, low + 0.4], [0.3, low + 1], [0.36, low + 1.6], [0.32, 7.4], [0.4, y - 1.2]], sx, 0, z, { seg: 10 });
    pier(g, 15, 0.42, 3.4, x, -0.1, z, { top: 9 });
    if (i !== 1 || k) lit.lamps.push(v3(sx + 2, y - 0.8, z));
  }
  const cabin = hall(g, lit, { x: 72.4, z: -88, w: 6, h: 5.6, d: 4.4, mat: paleSheet, doors: [[1.7, 1, 2.1]], seed: 2 });
  windowAt(cabin, lit, -1, 3.9, 2.2, 2.8, 1.1);
}
/** Coal mill with its vents and bin, and the filter that cleans the cooler's spent air. */
export function coal(g: THREE.Object3D, lit: Lit) {
  const mill = hall(g, lit, { x: 58, z: -40, w: 14, h: 27, d: 12, mat: paleSheet, doors: [[-3, 3.4, 4], [3.4, 1.1, 2.2]], windows: [9, 16.5], louvres: 2.2, seed: 17 });
  // Lids that give way before the walls do.
  for (let i = 0; i < 4; i++) box(mill, frame, 1.7, 0.3, 1.7, -4.8 + i * 3.2, 27.6, 3.4, { rx: 0.35 });
  sock(mill, 2.4, 27.4, -2.4, 0, 1.6);
  rail(mill, [v3(-7, 27.4, 6.1), v3(7, 27.4, 6.1), v3(7, 27.4, -6)]);
  const bin = node(g, 72.6, 0, -39);
  turn(bin, casing, [[0.5, 6.2], [3.3, 11.4], [3.3, 20], [2.7, 21.2], [0, 21.9]], 0, 0, 0, { seg: 32 });
  for (const y of [11.4, 15.6, 20]) turn(bin, frame, [[3.3, y - 0.12], [3.5, y - 0.12], [3.5, y + 0.12], [3.3, y + 0.12]], 0, 0, 0, { seg: 32 });
  for (const a of [-1, 1]) for (const b of [-1, 1]) hbeam(bin, girder, v3(a * 2.4, 0, b * 2.4), v3(a * 2.4, 12, b * 2.4), 0.34, 0.3);
  for (const a of [-1, 1]) bar(bin, girder, v3(a * 2.4, 0.4, 2.4), v3(-a * 2.4, 6.2, 2.4), 0.08, 4), bar(bin, girder, v3(2.4, 0.4, a * 2.4), v3(2.4, 6.2, -a * 2.4), 0.08, 4);
  box(bin, machine, 2, 1.6, 1.6, 0, 1.9, 0);
  rail(bin, Array.from({ length: 12 }, (_, i) => v3(2.7 * Math.cos((i * TAU) / 12), 21.2, 2.7 * Math.sin((i * TAU) / 12))), true);
  duct(g, casing, [v3(65, 23.4, -40), v3(72.6, 23.4, -40), v3(72.6, 21.4, -39)], 0.5, { seg: 14, bend: 0.8, flange: 0 });

  const f = { x: 84.4, z: -26 } as const;
  duct(g, casing, [v3(SPENT.x, SPENT.y, SPENT.z), v3(SPENT.x, SPENT.y, f.z), v3(f.x - 11, SPENT.y, f.z)], SPENT.r, { seg: 24, flange: isCoarse() ? 0 : 5 });
  saddle(g, SPENT.x, SPENT.y, -21, SPENT.r, v3(1, 0, 0));
  bagFilter(g, lit, { ...f, bays: 5, base: 7.4, tall: 9.6 });
  duct(g, casing, [v3(f.x + 10.8, 12.4, f.z), v3(98.8, 12.4, f.z), v3(98.8, 3.8, f.z), v3(102.2, 3.8, f.z)], 1.15, { seg: 22, bend: 1.8, flange: isCoarse() ? 0 : 4 });
  blower(g, 103, 3.8, f.z, 1.6);
  const o = blows(103, 3.8, f.z, 1.6);
  turn(g, casing, [[1.1, o.y - 0.3], [1.1, 38], [0.95, 38], [0.95, 36]], o.x, 0, o.z, { seg: 24 });
  for (const y of [12, 20, 28, 37.6]) turn(g, frame, [[1.1, y - 0.12], [1.34, y - 0.12], [1.34, y + 0.12], [1.1, y + 0.12]], o.x, 0, o.z, { seg: 24 });
  for (const a of [-1, 1]) for (const b of [-1, 1]) bar(g, girder, v3(o.x + a * 3, 0, o.z + b * 2.6), v3(o.x + a * 1.1, 20, o.z + b * 1.1), 0.12, 5);
}

/* ---------- People and power ---------- */

/** The control building: four floors of offices and the room the kiln is run from. */
export function control(g: THREE.Object3D, lit: Lit) {
  const [w, h, d] = [26, 15.4, 12];
  const p = node(g, 12, 0, -42);
  box(p, paleSheet, w, h - 0.6, d, 0, 0.6 + (h - 0.6) / 2, 0);
  pier(p, w + 0.3, 1.1, d + 0.3, 0, -0.4, 0, { top: 9 });
  box(p, concrete, w + 0.6, 1, d + 0.6, 0, h + 0.2, 0);
  box(p, roofing, w - 0.4, 0.2, d - 0.4, 0, h + 0.8, 0);
  for (let i = 1; i < 4; i++) box(p, concrete, w + 0.2, 0.35, d + 0.2, 0, i * 3.7 + 0.5, 0);
  const on = [0b1011011, 0b0110101, 0b1111111, 0b1001110];
  for (let f = 0; f < 4; f++) {
    for (let i = 0; i < 7; i++) if (f || i !== 3) windowAt(p, lit, -10.4 + i * 3.45, 2.6 + f * 3.7, d / 2, 2.5, 1.6, !!((on[f]! >> i) & 1));
    for (let i = 0; i < 3; i++) windowAt(p, lit, w / 2, 2.6 + f * 3.7, 3.6 - i * 3.6, 2.4, 1.6, f === 2 || (f + i) % 3 === 0, Math.PI / 2);
  }
  // Door under a canopy, and what cools the building.
  box(p, dark, 2.6, 2.7, 0.2, 0, 1.6, d / 2 + 0.05);
  box(p, concrete, 5, 0.25, 2.6, 0, 3.4, d / 2 + 1.3);
  for (const s of [-1, 1]) cyl(p, frame, 0.09, 3.4, s * 2.2, 1.7, d / 2 + 2.4, { seg: 8 });
  wallLamp(p, lit, 0, 3.2, d / 2 + 0.4, 3.2);
  for (const [x, z, s] of [[-8, -1, 1], [-2, 1.5, 0.8], [6, -1.5, 1.1]] as const) {
    box(p, casing, 3.4 * s, 1.6 * s, 2.2 * s, x, h + 0.9 + 0.8 * s, z);
    for (const k of [-0.8, 0.8]) cyl(p, dark, 0.6 * s, 0.2, x + k * s, h + 1 + 1.6 * s, z, { seg: 14 });
  }
  ladder(p, 11, 0.6, h + 0.6, d / 2);
  for (let k = 0; k < 3; k++) bar(p, wire, v3(9 + k * 0.9, h + 0.8, -3), v3(9 + k * 0.9, h + 7 - k, -3), 0.05, 4);
}
/** A lattice mast of a 138 kV line, and where its six wires hang. */
function mast(g: THREE.Object3D, x: number, y: number, z: number, ry: number, h = 31): V3[] {
  const p = node(g, x, y, z, { ry });
  const half = (t: number) => (t < 0.62 ? 2.7 - (t / 0.62) * 1.9 : 0.8);
  const n = 9;
  const at = (i: number, a: number, b: number) => v3(a * half(i / n), (i * h) / n, b * half(i / n));
  for (let i = 0; i < n; i++) for (const [a, b, c, d] of [[-1, -1, 1, -1], [1, -1, 1, 1], [1, 1, -1, 1], [-1, 1, -1, -1]] as const) {
    bar(p, wire, at(i, a, b), at(i + 1, a, b), 0.09, 4);
    bar(p, wire, at(i, a, b), at(i + 1, c, d), 0.05, 3);
    bar(p, wire, at(i, c, d), at(i + 1, a, b), 0.05, 3);
    bar(p, wire, at(i + 1, a, b), at(i + 1, c, d), 0.05, 3);
  }
  const wires: V3[] = [];
  for (const [k, up] of [0.68, 0.82, 0.96].entries()) for (const s of [-1, 1]) {
    const tip = v3(s * (4.6 - (k === 1 ? 0 : 0.7)), up * h, 0);
    for (const b of [-0.8, 0.8]) bar(p, wire, v3(s * 0.8, up * h, b), tip, 0.06, 3), bar(p, wire, v3(s * 0.8, up * h + 1.5, b), tip, 0.05, 3);
    cyl(p, porcelain, 0.14, 1.5, tip.x, tip.y - 0.75, 0, { seg: 8 });
    wires.push(placed(p, v3(tip.x, tip.y - 1.5, 0)));
  }
  return wires;
}
/** The works' own substation, and the line that feeds it over the hill. */
export function power(g: THREE.Object3D, lit: Lit, height: Height) {
  const [x, z] = [-20, -62.5];
  pier(g, 30, 0.5, 20, x, -0.3, z, { top: 9 });
  // Transformers: tank, cooling fins, bushings and the tank for oil.
  for (const s of [-1, 1]) {
    const p = node(g, x + s * 7, 0.2, z + 3);
    box(p, machine, 5.4, 3.4, 2.8, 0, 2.3, 0);
    for (const e of [-1, 1]) for (let i = 0; i < 9; i++) box(p, machine, 0.1, 2.6, 1, -2 + i * 0.5, 2.2, e * 2);
    cyl(p, machine, 0.55, 3.6, 0, 4.9, -0.8, { axis: "x", seg: 14 });
    for (let k = 0; k < 3; k++) turn(p, porcelain, [[0.2, 4], [0.24, 4.2], [0.14, 4.4], [0.24, 4.7], [0.14, 4.9], [0.22, 5.2], [0.12, 5.5], [0.05, 5.9]], -1.6 + k * 1.6, 0, 0.6, { seg: 8 });
    pier(p, 7, 0.6, 5, 0, -0.4, 0, { top: 8 });
  }
  const gate = (gz: number, h: number) => {
    for (const k of [-1, 0, 1]) for (const b of [-0.6, 0.6]) bar(g, wire, v3(x + k * 12 + b, 0, gz), v3(x + k * 12, h, gz), 0.12, 4);
    for (const up of [0, 0.9]) bar(g, wire, v3(x - 12, h - up, gz), v3(x + 12, h - up, gz), 0.09, 4);
    if (!isCoarse()) for (let i = 0; i < 16; i++) bar(g, wire, v3(x - 12 + i * 1.5, h - (i % 2) * 0.9, gz), v3(x - 10.5 + i * 1.5, h - ((i + 1) % 2) * 0.9, gz), 0.05, 3);
    return [-9, -6, -3, 3, 6, 9].map((k) => v3(x + k, h - 1.6, gz));
  };
  const near = gate(z - 1.4, 9);
  const far = gate(z - 8.4, 12.5);
  near.forEach((p, i) => {
    cyl(g, porcelain, 0.12, 1.2, p.x, p.y + 0.4, p.z, { seg: 8 });
    bar(g, wire, p, far[i]!, 0.035, 3);
    bar(g, wire, p, v3(x + (i < 3 ? -8.6 + i * 1.6 : 5.4 + (i - 3) * 1.6), 6.1, z + 3.6), 0.035, 3);
  });
  if (!isCoarse()) hall(g, lit, { x: x + 21, z: z + 4, w: 9, h: 4.6, d: 7, mat: paleSheet, doors: [[-2, 1.2, 2.2]], seed: 6 });
  let from = far;
  for (const [mx, mz] of MASTS) {
    const wires = mast(g, mx, height(mx, mz) - 0.4, mz, -0.32);
    from.forEach((a, i) => {
      const b = wires[[0, 2, 4, 1, 3, 5][i]!]!;
      const sag = a.distanceTo(b) * 0.028;
      let last = a;
      const n = isCoarse() ? 5 : 10;
      for (let k = 1; k <= n; k++) {
        const p = a.clone().lerp(b, k / n);
        p.y -= 4 * sag * (k / n) * (1 - k / n);
        bar(g, wire, last, p, 0.045, 3);
        last = p;
      }
    });
    from = [0, 2, 4, 1, 3, 5].map((i) => wires[i]!);
  }
  // Fence.
  if (!isCoarse()) {
    const corners = [v3(x - 16, 0, z + 11), v3(x + 16, 0, z + 11), v3(x + 16, 0, z - 11), v3(x - 16, 0, z - 11), v3(x - 16, 0, z + 11)];
    for (let i = 0; i < 4; i++) {
      const [a, b] = [corners[i]!, corners[i + 1]!];
      for (let k = 0; k < 8; k++) bar(g, wire, a.clone().lerp(b, k / 8), a.clone().lerp(b, k / 8).setY(2.4), 0.05, 4);
      for (const y of [0.2, 1.3, 2.4]) bar(g, wire, a.clone().setY(y), b.clone().setY(y), 0.03, 3);
    }
  }
}
/** Pipes and cables across the yard, from the mills to the coal. */
export const pipes = (g: THREE.Object3D, lit: Lit) => rack(g, lit, [v3(-96, 0, -30), v3(50, 0, -30)]);

/** A lamp on a pole at the roadside, its arm over the road towards `ry`. Returns where the lamp hangs. */
export function pole(g: THREE.Object3D, x: number, y: number, z: number, ry = 0, h = 10): V3 {
  const p = node(g, x, y, z, { ry });
  turn(p, wire, [[0.16, 0], [0.13, 0.4], [0.07, h]], 0, 0, 0, { seg: 8 });
  bar(p, wire, v3(0, h - 0.1, 0), v3(0, h + 0.25, 2.1), 0.05, 4);
  box(p, dark, 0.34, 0.14, 0.8, 0, h + 0.2, 2.3);
  box(p, concrete, 0.7, 0.7, 0.7, 0, 0.1, 0);
  return v3(0, h + 0.08, 2.3).applyAxisAngle(v3(0, 1, 0), ry).add(v3(x, y, z));
}

/** A lamp on a pipe that is clamped to a deck's railing, three metres over the floor and leaning in over it towards `ry`. Returns where its light is. */
export function deckLamp(g: THREE.Object3D, x: number, y: number, z: number, ry = 0): V3 {
  const p = node(g, x, y, z, { ry });
  bar(p, wire, v3(0, 0.1, 0), v3(0, 2.7, 0), 0.032, 6);
  bar(p, wire, v3(0, 2.68, 0), v3(0, 3.06, 0.5), 0.03, 6);
  for (const h of [0.5, 1.05]) box(p, dark, 0.13, 0.08, 0.13, 0, h, 0, { r: 0 });
  const head = node(p, 0, 3.05, 0.6, { rx: -0.44 });
  turn(head, dark, [[0, 0.3], [0.1, 0.29], [0.14, 0.14], [0.15, 0.02], [0.24, -0.06], [0.22, -0.07]], 0, 0, 0, { seg: 10 });
  return v3(0, 2.98, 0.56).applyAxisAngle(v3(0, 1, 0), ry).add(v3(x, y, z));
}

/** Everything round the line, a department at a time. */
export const DEPARTMENTS: ((g: THREE.Object3D, lit: Lit, height: Height) => void)[] = [rawMill, gasPath, stores, clinker, finishMill, cement, coal, control, power, pipes];
export const WEAR = { mudTop: 2, mudBottom: 0, mud: 0.4, dust: 0.9 };

/** `bun src/studio.ts works out.png … --option rawMill`: one department, or all of them. */
export function exhibit(option: string) {
  const g = new THREE.Group();
  const lit: Lit = { lamps: [], beacons: [], walls: [], windows: [] };
  const [name, detail] = option.split(":");
  const flat = () => 0;
  coarse(detail === "light", () => fromAfar(() => DEPARTMENTS.filter((d) => !name || name === "all" || d.name === name).forEach((d) => d(g, lit, flat))));
  const object = settle(g, WEAR);
  if (lit.windows.length) object.add(litRooms(lit.windows, "#ffb95c", 1.15));
  return { object, reach: 170 };
}
