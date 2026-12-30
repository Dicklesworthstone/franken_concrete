/**
 * The steel tower that carries the preheater: box columns, plate girders, floors cut out round whatever passes through
 * them, wind bracing, a stair tower with a flight to every half floor, the lift shaft and the bucket elevator for the meal.
 */
import * as THREE from "three";
import { mats, paint, v3, type V3 } from "./kit";
import { isCoarse, isFar } from "./kiln-fuse";
import { TOWER } from "./tower-dims";
import { bar, box, casing, concrete, cyl, flight, floor, forged, girder, handrail, hbeam, hoop, machine, motor, plain, slabAcross } from "./kiln-parts";

/** Something round that goes through floors: its middle and radius at a height, or nothing there. */
export type Passer = (y: number) => { x: number; z: number; r: number }[];
/** A duct or pipe along a line of points. */
export const along = (points: V3[], r: number): Passer => (y) =>
  points.slice(1).flatMap((b, i) => {
    const a = points[i]!;
    const steps = Math.max(1, Math.ceil(a.distanceTo(b) / 0.8));
    // The thickness of the floor and its beams counts too.
    return Array.from({ length: steps + 1 }, (_, k) => a.clone().lerp(b, k / steps))
      .filter((p) => p.y > y - 1.1 - r && p.y < y + 0.3 + r)
      .map((p) => ({ x: p.x, z: p.z, r: r + 0.12 }));
  });

/** Chequered plate, dusted with meal. */
const deck = plain(paint("#8f8b82", { rough: 0.8, coat: 0, metal: 0.2 }));

type Run = [number, number];
/** What is left of a line from `a` to `b` after the blocked runs are taken out. */
function clear(a: number, b: number, blocked: Run[], least: number): Run[] {
  const out: Run[] = [];
  let at = a;
  for (const [p, q] of [...blocked].sort((m, n) => m[0] - n[0])) {
    if (Math.min(p, b) - at > least) out.push([at, Math.min(p, b)]);
    at = Math.max(at, q);
    if (at >= b) return out;
  }
  if (b - at > least) out.push([at, b]);
  return out;
}

export function makeTower(passers: Passer[]): THREE.Group {
  const g = new THREE.Group();
  const light = isCoarse();
  const { x: X, z: Z, floors } = TOWER;
  const [x0, x1, z0, z1] = [X[0], X[2], Z[0], Z[2]];
  const columns: [number, number][] = [[X[0], Z[0]], [X[1], Z[0]], [X[2], Z[0]], [X[0], Z[1]], [X[2], Z[1]], [X[0], Z[2]], [X[1], Z[2]], [X[2], Z[2]]];
  const first = floors[0];
  for (const [x, z] of columns) {
    // Concrete up to the kiln inlet floor, welded box columns above, getting lighter.
    box(g, concrete, 1.9, first - 1.2, 1.9, x, (first - 1.2) / 2, z, { r: 0.04 });
    box(g, concrete, 4.4, 0.9, 4.4, x, 0.1, z, { r: 0.04 });
    let from: number = first;
    floors.slice(1).forEach((y, i) => {
      const w = 1.15 - i * 0.07;
      box(g, girder, w, y - from, w, x, (y + from) / 2, z, { r: 0.015 });
      if (!light) for (const up of [0.3, 1.5]) box(g, girder, w + 0.24, 0.09, w + 0.24, x, from + up, z, { r: 0 });
      from = y;
    });
  }

  for (const [level, y] of floors.entries()) {
    const holes = passers.flatMap((p) => p(y));
    const cell = light ? 2 : isFar() ? 0.7 : 0.35;
    const lip = 1.0;
    const [a, b] = [x0 - lip, x1 + lip];
    const rows = Math.round((z1 - z0 + 2 * lip) / cell);
    const pitch = (z1 - z0 + 2 * lip) / rows;
    /** Blocked runs along x between two z. */
    const across = (p: number, q: number): Run[] =>
      holes.flatMap(({ x, z, r }) => {
        const d = Math.max(0, z < p ? p - z : z > q ? z - q : 0);
        const k = r + 0.12;
        if (d >= k) return [];
        const half = Math.sqrt(k * k - d * d);
        // Openings are framed square on the plate grid.
        return [[Math.floor((x - half - a) / cell) * cell + a, Math.ceil((x + half - a) / cell) * cell + a] as Run];
      });
    // Rows with the same openings are one plate.
    let open: { key: string; runs: Run[]; from: number } | undefined;
    const lay = (to: number) => {
      if (!open) return;
      for (const [p, q] of open.runs) box(g, level ? deck : concrete, q - p, level ? 0.14 : 0.35, to - open.from, (p + q) / 2, y - (level ? 0.07 : 0.175), (open.from + to) / 2, { r: 0, wear: { dust: 1.6 } });
    };
    for (let i = 0; i < rows; i++) {
      const p = z0 - lip + i * pitch;
      const runs = clear(a, b, across(p, p + pitch), 0.5);
      const key = runs.map((r) => r.map((v) => v.toFixed(2)).join(":")).join();
      if (open?.key === key) continue;
      lay(p);
      open = { key, runs, from: p };
    }
    lay(z1 + lip);

    // Girders on the column lines and joists between, stopped at the openings.
    const under = y - (level ? 0.14 : 0.35);
    for (const z of [z0, z1]) {
      if (level) hbeam(g, girder, v3(x0, under - 0.65, z), v3(x1, under - 0.65, z), 1.3, 0.45);
      else box(g, concrete, x1 - x0, 1.2, 0.8, (x0 + x1) / 2, under - 0.6, z, { r: 0.03 });
    }
    for (const x of [x0, x1]) {
      if (level) hbeam(g, girder, v3(x, under - 0.65, z0), v3(x, under - 0.65, z1), 1.3, 0.45);
      else if (x === x0) box(g, concrete, 0.8, 1.2, z1 - z0, x, under - 0.6, (z0 + z1) / 2, { r: 0.03 });
      else {
        // On the kiln's side the beam between the far columns drops under the inlet chamber and carries it.
        box(g, concrete, 0.8, 1.2, z1 - Z[1], x, under - 0.6, (Z[1] + z1) / 2, { r: 0.03 });
        box(g, concrete, 0.9, 1.3, Z[1] - z0, x, TOWER.chamber.bottom - 0.05, (z0 + Z[1]) / 2, { r: 0.03 });
      }
    }
    if (light) continue;
    for (let z = z0 + 2.6; z < z1 - 1; z += 2.6) for (const [p, q] of clear(x0, x1, across(z - 0.15, z + 0.15), 1.5)) hbeam(g, girder, v3(p, under - 0.28, z), v3(q, under - 0.28, z), 0.55, 0.24);
    const e = 0.06;
    // The rail opens at the stairs, on the near side at the uphill end.
    const near = [v3(STAIR.x1 + 0.1, y, z1 + lip - e), v3(b - e, y, z1 + lip - e)];
    const round = [v3(b - e, y, z0 - lip + e), v3(a + e, y, z0 - lip + e), v3(a + e, y, z1 + lip - e), v3(STAIR.x0 - 0.1, y, z1 + lip - e)];
    if (level) handrail(g, [...near, ...round], { seg: 4 });
    else {
      // On the lowest floor it also stops on both sides of the kiln.
      const side = 3.65;
      handrail(g, [...near, v3(b - e, y, side)], { seg: 4 });
      handrail(g, [v3(b - e, y, -side), ...round], { seg: 4 });
    }
  }

  // Bracing in the outer planes, meeting under the middle of the floor above.
  const brace = (a: V3, b: V3) => (light ? bar(g, girder, a, b, 0.16, 4) : hbeam(g, girder, a, b, 0.36, 0.3, v3(0, 0, 1)));
  for (let i = 1; i < floors.length; i++) {
    const [lo, hi] = [floors[i - 1]! + 0.5, floors[i]! - 1.4];
    for (const [p, q] of [[X[0], X[1]], [X[1], X[2]]] as const) {
      const m = (p + q) / 2;
      // The tertiary air duct comes in through the lowest bay on the far side.
      if (!(i === 1 && q === X[2])) for (const s of [p, q]) brace(v3(s, lo, z0), v3(m, hi, z0));
      if (p === X[0]) for (const s of [p, q]) brace(v3(s, lo, z1), v3(m, hi, z1));
    }
    for (const x of [x0, x1]) for (const s of [Z[1], Z[2]]) brace(v3(x, lo, s), v3(x, hi, (Z[1] + Z[2]) / 2));
  }
  stairs(g);
  elevator(g);
  for (const p of towerLamps()) {
    const post = p.z + Math.sign(p.z) * 0.18;
    bar(g, mats.galv(), v3(p.x, p.y - 2.67, post), v3(p.x, p.y + 0.03, post), 0.03, light ? 3 : 5);
    box(g, mats.white(), 0.7, 0.09, 0.16, p.x, p.y + 0.05, p.z, { r: 0 });
  }
  if (light) return g;
  // Risers for water, compressed air and coal beside a column, with a cable ladder.
  const high = floors.at(-1)! - 1;
  const cx = X[1] + 0.95;
  for (const [i, r] of [0.11, 0.08, 0.057, 0.16].entries()) cyl(g, i === 3 ? mats.dark() : mats.galv(), r, high, cx + i * 0.42, high / 2, z1 + 0.35, { seg: 10 });
  for (const s of [-0.3, 0.3]) box(g, mats.galv(), 0.03, high, 0.1, X[1] - 1.15 + s, high / 2, z1 + 0.35, { r: 0 });
  for (let y = 0.6; y < high; y += 1.2) box(g, mats.galv(), 0.6, 0.03, 0.03, X[1] - 1.15, y, z1 + 0.35, { r: 0 });
  for (const s of [-0.18, -0.06, 0.07, 0.19]) cyl(g, mats.black(), 0.045, high, X[1] - 1.15 + s, high / 2, z1 + 0.4, { seg: 5 });
  return g;
}

/** Where the lamps of every floor are: on posts at the rails, on the near side and the far one. */
export const towerLamps = (): V3[] => {
  const { x: X, z: Z, floors } = TOWER;
  const row = (first: number, y: number, z: number) => [first, X[1] + 5.5, X[2] - 1.2].map((x) => v3(x, y + 2.67, z));
  // On the near side the rail opens at the stairs, and the first one stands beside them.
  return floors.flatMap((y) => [...row(STAIR.x1 + 0.8, y, Z[2] + 0.72), ...row(X[0] + 3.5, y, Z[0] - 0.72)]);
};

/** The stair tower, on the near side at the uphill end. */
export const STAIR = { x0: -59.6, x1: -54.2, z0: 16.75, z1: 18.85 } as const;
function stairs(g: THREE.Object3D) {
  const { floors } = TOWER;
  const { x0, x1, z0, z1 } = STAIR;
  const top = floors.at(-1)!;
  const light = isCoarse();
  for (const x of [x0, x1]) for (const z of [z0, z1]) box(g, girder, 0.26, top + 3.4, 0.26, x, (top + 3.4) / 2, z, { r: 0 });
  const [a, b] = [x0 + 1.05, x1 - 1.05];
  const lanes = [z0 + 0.55, z1 - 0.55];
  let from = 0;
  for (const y of floors) {
    // An even number of flights, so that each floor is reached on the same side.
    const n = 2 * Math.max(1, Math.round((y - from) / 6));
    for (let i = 0; i < n; i++) {
      const [p, q] = [from + ((y - from) * i) / n, from + ((y - from) * (i + 1)) / n];
      const up = i % 2 === 0;
      const z = lanes[i % 2]!;
      flight(g, v3(up ? b : a, p, z), v3(up ? a : b, q, z), 0.92, { seg: 4 });
      const x = up ? (x0 + a) / 2 : (x1 + b) / 2;
      floor(g, 1.1, z1 - z0, x, q, (z0 + z1) / 2, 0.05);
      if (light) continue;
      const end = up ? x0 + 0.05 : x1 - 0.05;
      handrail(g, [v3(x, q, z1 - 0.04), v3(end, q, z1 - 0.04), v3(end, q, z0 + 0.04)], { seg: 4 });
      for (const k of [z0, z1]) hbeam(g, girder, v3(x0, q - 0.16, k), v3(x1, q - 0.16, k), 0.2, 0.12);
      for (const k of [x0, x1]) hbeam(g, girder, v3(k, q - 0.16, z0), v3(k, q - 0.16, z1), 0.2, 0.12);
    }
    // A step across to the floor.
    floor(g, 1.0, 0.5, x1 - 0.5, y, z0 - 0.1, 0.05);
    from = y;
  }
  floor(g, x1 - x0 + 0.5, z1 - z0 + 0.5, (x0 + x1) / 2, top + 3.4, (z0 + z1) / 2, 0.08, deck);
}

/** The bucket elevator for the raw meal and the lift beside it, behind the tower. */
export const ELEVATOR = { x: -63.0, z: 11.5, top: 99.4 } as const;
function elevator(g: THREE.Object3D) {
  const { x, z, top } = ELEVATOR;
  const light = isCoarse();
  const last = TOWER.floors.at(-1)!;
  box(g, concrete, 3.4, 0.6, 4.4, x, 0.2, z, { r: 0.03 });
  // Two casings: the full buckets go up one, the empty ones come down the other.
  for (const e of [-0.62, 0.62]) {
    box(g, casing, 1.3, top - 3, 0.7, x, (top + 0.5) / 2, z + e, { r: 0 });
    if (!light) for (let y = 4; y < top - 2; y += 3) box(g, casing, 1.42, 0.12, 0.82, x, y, z + e, { r: 0 });
  }
  slabAcross(g, casing, [[z - 1.1, top - 2.2], [z + 1.1, top - 2.2], [z + 1.35, top - 0.6], [z + 0.9, top + 0.7], [z - 0.9, top + 0.7], [z - 1.35, top - 0.6]], 1.7, x);
  box(g, casing, 1.6, 2.6, 2.4, x, 1.7, z, { r: 0.02 });
  if (!light) {
    motor(g, machine, x - 1.7, top - 0.7, z, 1.0, 0.28, 1, 16);
    hoop(g, forged, 0.05, 0.16, x - 1.15, x - 0.85, 16).position.set(0, top - 0.7, z);
    box(g, mats.dark(), 0.9, 0.7, 0.7, x - 1.05, top - 0.75, z, { r: 0.03 });
  }
  for (const y of TOWER.floors) for (const e of [-1.2, 1.2]) hbeam(g, girder, v3(TOWER.x[0], y - 0.4, z + e), v3(x + 0.6, y - 0.4, z + e), 0.24, 0.16);
  // Lift shaft, clad in sheet.
  const [lx, lz] = [x + 0.1, z + 4.0];
  box(g, casing, 2.3, last + 4.5, 2.4, lx, (last + 4.5) / 2, lz, { r: 0 });
  if (light) return;
  for (let y = 3; y < last + 4; y += 3) box(g, girder, 2.42, 0.16, 2.52, lx, y, lz, { r: 0 });
  for (const y of TOWER.floors) box(g, mats.dark(), 1.0, 2.1, 0.04, lx, y + 1.05, lz + 1.21, { r: 0 });
}
