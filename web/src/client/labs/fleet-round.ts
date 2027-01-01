/**
 * The half mile round a plant of San Antonio, at true size and height: the ground, the neighbours' buildings, the raised
 * freeways and every tree, each where the laser survey of 2017 measured it, under the aerial photograph.
 *
 * Its group counts in metres from the middle of the yard, east to +x and north to −z.
 */
import * as THREE from "three";
import { YARD as STOCK } from "../../models/plant-yard";
import type { Card } from "../../models/tree-cards";
import { carsStanding, type Standing } from "../../models/cars-far";
import type { Placement, Species } from "../../models/trees";
import { cells, type Surroundings } from "../../records";
import { M, type Land } from "./fleet-land";
import { YARD } from "./fleet-marks";
import { back, numbers } from "./fleet-net";
import { MIX, shining } from "./fleet-others";
import { CONCRETE, faces, front, inset, LAMP, type P, ROAD } from "./fleet-walls";
import type { Yard } from "./fleet-yards";
import { clamp, mix, smooth } from "./stage";

/** How far inside its edge a roof has its colour from, m. */
const INSIDE = 3.5;
/** How high and how thick the wall round a large flat roof is, and the flashing round a small one, m. */
const [WALLED, FLASHED] = [[0.7, 0.35], [0.2, 0.2]] as const;
/** Half the side of the piece of ground, m, as `data/make.py` cuts it, and the squares that it is drawn in. */
const HALF = 800;
const SQUARES = 128;
/** How finely it is known where a road hides the ground, and how the lamps on it shine: 1.6 m. */
const CELLS = 1024;
/** The mark of a cooler on the roof before it, where a building has its kind (`data/tops.py`). */
const BOX = 8;
/** The lamps along a raised road, m: how far apart, how high, how far their arms reach, and how far their light does. */
const LAMPS = { every: 48, high: 12, arm: 2.4, reach: 42 };
type Point = readonly [number, number];

/** The trees of the page's picture book, in its order. */
export const KINDS: { species: Species; seed: number }[] = [
  { species: "plateauoak", seed: 1 },
  { species: "plateauoak", seed: 2 },
  { species: "cedarelm", seed: 1 },
  { species: "hackberry", seed: 1 },
  { species: "mesquite", seed: 1 },
  { species: "ashejuniper", seed: 1 },
  { species: "ashejuniper", seed: 2 },
  { species: "pecan", seed: 1 },
];
/**
 * How common each kind is round each plant, for small, middling and tall trees. The survey has the size of every tree and
 * not its species, so these follow the country: juniper and live oak on the limestone in the north, mesquite and
 * hackberry on the plain in the south, and shade trees in town.
 */
const HILLS = [[2, 1, 1, 0, 1, 5, 5, 0], [4, 4, 2, 0, 0, 3, 3, 0], [4, 4, 3, 1, 0, 0, 0, 1]];
const TOWN = [[2, 2, 1, 2, 3, 1, 1, 0], [4, 4, 3, 3, 1, 0, 0, 1], [3, 3, 2, 2, 0, 0, 0, 5]];
const PLAIN = [[1, 1, 0, 2, 9, 0, 0, 0], [2, 2, 1, 4, 5, 0, 0, 0], [2, 2, 1, 3, 0, 0, 0, 3]];
export const WOODS = [HILLS, TOWN, TOWN, TOWN, HILLS, PLAIN, PLAIN];

export interface Around {
  group: THREE.Group;
  /** The part that grows up out of the map with the trees on it. */
  readonly woods: Card[];
  /** The trees at the fence, which are near enough to be modelled leaf by leaf. */
  readonly near: Placement[];
  /** The cars that stand round it, which rise with its ground. */
  readonly cars?: THREE.Group;
  /** Where its ground lies under a raised road, and the light of that road's lamps, over the same square as its photograph. */
  readonly under: THREE.Texture;
  /** Height of its ground at a place of the map, in map units, or nothing outside of it. */
  at(X: number, Z: number): number | undefined;
  dispose(): void;
}

const box = (u: number, v: number, x0: number, x1: number, z0: number, z1: number) => Math.hypot(Math.max(x0 - u, 0, u - x1), Math.max(z0 - v, 0, v - z1));
/** How far a place lies from the gravel under the stone, metres in the plant's own frame. */
export const fromStone = (u: number, v: number) => {
  const { at, apron } = STOCK;
  const [s, c] = [Math.sin(at.ry), Math.cos(at.ry)];
  return box((u - at.x) * c - (v - at.z) * s, (u - at.x) * s + (v - at.z) * c, apron.x0, apron.x1, apron.z0, apron.z1);
};
/** How far a place lies from the yard, its concrete and its stone, both in metres from the chute. */
export const fence = (turn: number) => {
  const [s, c] = [Math.sin(turn), Math.cos(turn)];
  return (x: number, z: number) => {
    const [u, v] = [x * c - z * s, x * s + z * c];
    return Math.min(box(u, v, YARD.west, YARD.east, YARD.south, YARD.north), fromStone(u, v));
  };
};

/**
 * `place` is the middle of the yard on the map, and `middle` that of the photograph. `out` is the way from the gate in
 * metres from the middle of the photograph: no tree stands on it.
 */
export function* makeRound(rec: Surroundings, plant: number, yard: Yard, place: { x: number; y: number; z: number; turn: number }, land: Land, light: boolean): Generator<void, Around> {
  const off = fence(place.turn);
  /** From metres east and north of the photograph's middle to the group's own. */
  const [ox, oy] = [yard.x, yard.y];
  const { cols, rows } = rec.high;
  const high = Float32Array.from(cells(rec.high), (v) => v / 10);
  const measured = (x: number, z: number) => {
    const [a, b] = [clamp(((x + ox + HALF) / (2 * HALF)) * cols - 0.5, 0, cols - 1.001), clamp(((z - oy + HALF) / (2 * HALF)) * rows - 0.5, 0, rows - 1.001)];
    const [i, j] = [Math.floor(a), Math.floor(b)];
    const k = j * cols + i;
    return (high[k]! * (1 - a + i) + high[k + 1]! * (a - i)) * (1 - b + j) + (high[k + cols]! * (1 - a + i) + high[k + cols + 1]! * (a - i)) * (b - j);
  };
  let level = 0;
  let n = 0;
  for (let x = -60; x <= 60; x += 10) for (let z = -60; z <= 60; z += 10) if (off(x, z) === 0) [level, n] = [level + measured(x, z), n + 1];
  level /= n;

  /* ---------- The ground ---------- */
  const side = SQUARES + 1;
  const step = (2 * HALF) / SQUARES;
  const [own, far] = [new Float32Array(side * side), new Float32Array(side * side)];
  const pos = new Float32Array(side * side * 3);
  for (let j = 0; j < side; j++) {
    for (let i = 0; i < side; i++) {
      const [x, z] = [i * step - HALF - ox, j * step - HALF + oy];
      const q = j * side + i;
      const map = (land.at(place.x + x * M, place.z + z * M) - place.y) / M;
      // Level under the yard, as measured round it, and at the rim up to the map, whose hills stand higher than they are.
      const near = (measured(x, z) - level) * smooth(clamp((off(x, z) - 14) / 34));
      const rim = smooth(clamp((Math.max(Math.abs(x + ox), Math.abs(z - oy)) - 600) / 185));
      own[q] = mix(near, map, rim);
      far[q] = map;
      pos.set([x, own[q]!, z], q * 3);
    }
    if (j % 24 === 0) yield;
  }
  const between = (grid: Float32Array, x: number, z: number) => {
    const [a, b] = [clamp((x + ox + HALF) / step, 0, SQUARES - 0.001), clamp((z - oy + HALF) / step, 0, SQUARES - 0.001)];
    const [i, j] = [Math.floor(a), Math.floor(b)];
    const [f, g, k] = [a - i, b - j, j * side + i];
    // The squares are split from their south-west to their north-east corner.
    return f + g < 1 ? grid[k]! * (1 - f - g) + grid[k + 1]! * f + grid[k + side]! * g : grid[k + side + 1]! * (f + g - 1) + grid[k + 1]! * (1 - g) + grid[k + side]! * (1 - f);
  };
  const foot = (x: number, z: number) => between(own, x, z);
  const index = new Uint32Array(SQUARES * SQUARES * 6);
  for (let j = 0, q = 0; j < SQUARES; j++) for (let i = 0; i < SQUARES; i++, q += 6) {
    const k = j * side + i;
    index.set([k, k + side, k + 1, k + 1, k + side, k + side + 1], q);
  }
  const floor = new THREE.BufferGeometry();
  floor.setAttribute("position", new THREE.BufferAttribute(pos, 3));
  floor.setAttribute("aFar", new THREE.BufferAttribute(far, 1));
  floor.setAttribute("aWall", new THREE.BufferAttribute(new Float32Array(side * side * 4), 4));
  floor.setIndex(new THREE.BufferAttribute(index, 1));
  floor.computeVertexNormals();
  yield;

  /* ---------- Buildings ---------- */
  const built = faces();
  let read = numbers(rec.buildings);
  const next = () => {
    const v = read.next();
    return v.done ? NaN : v.value;
  };
  let [qx, qy] = [0, 0];
  /** The next place, in quarters of a metre from the south-west corner, as metres in the group. */
  const spot = (): [number, number] => {
    qx += back(next());
    qy += back(next());
    return [qx / 4 - HALF - ox, HALF + oy - qy / 4];
  };
  /** What goes round a roof that ends level with its walls: so high over each corner, and so thick. Returns the corners inside it. */
  const edged = (ring: readonly (readonly [number, number])[], tops: readonly number[], [up, thick]: readonly [number, number]) => {
    const within = inset(ring, thick);
    ring.forEach((q, i) => {
      const j = (i + 1) % ring.length;
      const [r, u, v] = [ring[j]!, within[i]!, within[j]!];
      const [a, b] = [tops[i]!, tops[j]!];
      built.lid([[q[0], a + up, q[1]], [r[0], b + up, r[1]], [v[0], b + up, v[1]], [u[0], a + up, u[1]]], CONCRETE);
      built.face([[v[0], b, v[1]], [u[0], a, u[1]], [u[0], a + up, u[1]], [v[0], b + up, v[1]]], [0, 1, 2, 3].map(() => [0, 0, 0, CONCRETE] as const));
    });
    return within;
  };
  // The height of the last flat roof, for what stands on it. None if the plant's own yard is there.
  let roof = NaN;
  for (let count = 0; ; count++) {
    const mark = next();
    if (Number.isNaN(mark)) break;
    // What it is used for is in the same number as the form of its roof.
    const [kind, use] = [mark % 16, mark >> 4];
    if (kind === BOX) {
      const where = spot();
      const [w, d, turn, high] = [next() / 4, next() / 4, (next() / 256) * Math.PI, next() / 10];
      if (!Number.isNaN(roof)) built.cooler(where, w, d, turn, roof, high, 0.02 + 0.96 * ((count * 0.61803399) % 1));
      continue;
    }
    roof = NaN;
    if (count % 60 === 59) yield;
    // What tells one building from the next, from 0.02 to 0.98.
    const id = 0.02 + 0.96 * ((count * 0.61803399) % 1);
    if (kind) {
      const [cx, cz] = spot();
      const [w, d] = [next() / 4, next() / 4];
      const turn = (next() / 256) * Math.PI;
      const [eave, rise] = [next() / 10, next() / 10];
      if (off(cx, cz) < Math.max(w, d) / 2 + 4) continue;
      const base = foot(cx, cz);
      const [c, s] = [Math.cos(turn), Math.sin(turn)];
      const p = (u: number, v: number): [number, number] => [cx + u * c - v * s, cz - u * s - v * c];
      const [a, b] = [w / 2, d / 2];
      // Against the clock seen from above: from the south-west of its own frame.
      const corner = [p(-a, -b), p(a, -b), p(a, b), p(-a, b)] as const;
      const low = base + eave;
      const top = low + rise;
      const tops = kind === 4 ? [low, top, top, low] : kind === 5 ? [top, low, low, top] : kind === 6 ? [low, low, top, top] : kind === 7 ? [top, top, low, low] : [low, low, low, low];
      const what = front(use, w * d, eave) + id;
      const at = (i: number) => [corner[i]![0], tops[i]!, corner[i]![1]] as const;
      for (let i = 0; i < 4; i++) {
        const j = (i + 1) % 4;
        // The ends under a gable run up to its ridge.
        const end = (kind === 1 && i % 2 === 1) || (kind === 2 && i % 2 === 0);
        const rim = kind >= 4 ? FLASHED[0] : 0;
        built.wall(corner[i]!, corner[j]!, base, 1.5, tops[i]! + rim, tops[j]! + rim, what, end ? top : undefined);
      }
      if (kind >= 4) edged(corner, tops, FLASHED);
      // The colours of its corners, and of a place on its ridge.
      const clean = inset(corner, INSIDE);
      const [ca, cb] = [Math.max(0, a - INSIDE), Math.max(0, b - INSIDE)];
      if (kind >= 4) built.roof([at(0), at(1), at(2), at(3)], clean, turn / Math.PI);
      else {
        const long = kind === 1 || (kind === 3 && w >= d);
        const run = kind === 3 ? Math.abs(w - d) / 2 : long ? a : b;
        const ends = long ? [p(-run, 0), p(run, 0)] : [p(0, -run), p(0, run)];
        const [r0, r1] = ends.map(([x, z]) => [x, top, z] as const) as [readonly [number, number, number], readonly [number, number, number]];
        const [s0, s1] = (long ? [p(-Math.min(run, ca), 0), p(Math.min(run, ca), 0)] : [p(0, -Math.min(run, cb)), p(0, Math.min(run, cb))]) as [[number, number], [number, number]];
        // Two slopes along the ridge, and over the ends of a hipped one two more.
        const [f, g, h, k] = long ? [0, 1, 2, 3] : [1, 2, 3, 0];
        const along = (turn / Math.PI + (long ? 0 : 0.5)) % 1;
        built.roof([at(f!), at(g!), r1, r0], [clean[f!]!, clean[g!]!, s1, s0], along);
        built.roof([at(h!), at(k!), r0, r1], [clean[h!]!, clean[k!]!, s0, s1], along);
        if (kind === 3) {
          built.roof([at(g!), at(h!), r1], [clean[g!]!, clean[h!]!, s1], (along + 0.5) % 1);
          built.roof([at(k!), at(f!), r0], [clean[k!]!, clean[f!]!, s0], (along + 0.5) % 1);
        }
      }
      continue;
    }
    const many = next();
    const tall = next() / 10;
    let ring = Array.from({ length: many }, spot);
    if (many < 3 || ring.some(([x, z]) => off(x, z) < 4)) continue;
    // Against the clock from above, with south at +z.
    const turned = ring.reduce((sum, [x, z], i) => sum + x * ring[(i + 1) % many]![1] - ring[(i + 1) % many]![0] * z, 0);
    if (turned > 0) ring = ring.reverse();
    const [mx, mz] = [ring.reduce((v, q) => v + q[0], 0) / many, ring.reduce((v, q) => v + q[1], 0) / many];
    const base = foot(mx, mz);
    const top = base + tall;
    roof = top;
    const area = Math.abs(turned) / 2;
    const what = front(use, area, tall) + id;
    const rim = area > 420 ? WALLED : FLASHED;
    ring.forEach((q, i) => built.wall(q, ring[(i + 1) % many]!, base, 1.5, top + rim[0], top + rim[0], what));
    const lid = edged(ring, ring.map(() => top), rim);
    const clean = inset(ring, INSIDE);
    // Its sheets lie along its longest side.
    const sides = ring.map((q, i) => [ring[(i + 1) % many]![0] - q[0], q[1] - ring[(i + 1) % many]![1]] as const);
    const [dx, dy] = sides.reduce((m, q) => (Math.hypot(...q) > Math.hypot(...m) ? q : m));
    const turn = (Math.atan2(dy, dx) / Math.PI + 2) % 1;
    const flat = lid.map(([x, z]) => new THREE.Vector2(x, z));
    for (const t of THREE.ShapeUtils.triangulateShape(flat, []) as [number, number, number][]) built.roof(t.map((q) => [lid[q]![0], top, lid[q]![1]] as const), t.map((q) => clean[q]!), turn);
  }
  yield;

  /* ---------- Raised freeways and bridges ---------- */
  read = numbers(rec.decks);
  let q = [0, 0, 0];
  /**
   * Two numbers to a cell. The first says where the ground lies under a road that is high enough to see below: the
   * photograph shows the road there. The second is the light of the road's lamps. A plant without such a road has one cell.
   */
  const cellsOf = rec.decks ? CELLS : 1;
  const under = new Uint8Array(cellsOf * cellsOf * 2);
  const lamps: { x: number; z: number; ix: number; iz: number }[] = [];
  /** A beam round `c`: half its length along (ux, uz), half its height and half its width. */
  const beam = (c: P, ux: number, uz: number, [l, h, w]: readonly [number, number, number], shines: number) => {
    const at = (i: number, j: number, k: number) => [c[0] + ux * i * l - uz * k * w, c[1] + j * h, c[2] + uz * i * l + ux * k * w] as const;
    const four = [0, 1, 2, 3].map(() => [shines, 0, 0, LAMP] as const);
    for (const s of [-1, 1]) {
      const turn = (a: number, b: number) => (s > 0 ? ([a, b] as const) : ([b, a] as const));
      const round = [turn(-1, -1), turn(1, -1), turn(1, 1), turn(-1, 1)];
      built.face(round.map(([a, b]) => at(a, b, s)), four);
      built.face(round.map(([a, b]) => at(s, a, b)), four);
      built.face(round.map(([a, b]) => at(b, s, a)), four);
    }
  };
  const hide = (t: readonly (readonly [number, number, number])[]) => {
    const [a, b, c] = t.map(([x, , z]) => [((x + ox + HALF) / (2 * HALF)) * CELLS - 0.5, ((z - oy + HALF) / (2 * HALF)) * CELLS - 0.5] as const) as [Point, Point, Point];
    const whole = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    if (Math.abs(whole) < 1e-9) return;
    const span = (k: 0 | 1) => [Math.max(0, Math.ceil(Math.min(a[k], b[k], c[k]))), Math.min(CELLS - 1, Math.floor(Math.max(a[k], b[k], c[k])))] as const;
    const [[x0, x1], [y0, y1]] = [span(0), span(1)];
    for (let y = y0; y <= y1; y++)
      for (let x = x0; x <= x1; x++) {
        const v = ((x - a[0]) * (c[1] - a[1]) - (y - a[1]) * (c[0] - a[0])) / whole;
        const w = ((b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])) / whole;
        if (v >= 0 && w >= 0 && v + w <= 1) under[(y * CELLS + x) * 2] = 255;
      }
  };
  for (;;) {
    const rings = next();
    if (Number.isNaN(rings)) break;
    const all = Array.from({ length: rings }, () =>
      Array.from({ length: next() }, () => {
        q = q.map((v) => v + back(next()));
        return [q[0]! / 4 - HALF - ox, q[2]! / 10 - level, HALF + oy - q[1]! / 4] as const;
      }),
    );
    const flat = all.map((ring) => ring.map(([x, , z]) => new THREE.Vector2(x, z)));
    const list = all.flat();
    for (const t of THREE.ShapeUtils.triangulateShape(flat[0]!, flat.slice(1)) as [number, number, number][]) {
      built.lid(t.map((i) => list[i]!), ROAD);
      built.lid(t.map((i) => [list[i]![0], list[i]![1] - 1.5, list[i]![2]] as const), CONCRETE, false);
      if (t.some((i) => list[i]![1] - foot(list[i]![0], list[i]![2]) > 3)) hide(t.map((i) => list[i]!));
    }
    all.forEach((ring, which) => {
      const area = THREE.ShapeUtils.area(flat[which]!);
      // So that the road lies on the left all the way round.
      const line = area > 0 === (which === 0) ? [...ring].reverse() : ring;
      line.forEach((a, i) => {
        const b = line[(i + 1) % line.length]!;
        const [dx, dz] = [b[0] - a[0], b[2] - a[2]];
        const long = Math.hypot(dx, dz) || 1;
        // Towards the road, one metre.
        const [ix, iz] = [dz / long, -dx / long];
        const up = 0.85;
        built.face([[a[0], a[1] - 1.5, a[2]], [b[0], b[1] - 1.5, b[2]], [b[0], b[1] + up, b[2]], [a[0], a[1] + up, a[2]]], [0, 1, 2, 3].map((k) => [k === 1 || k === 2 ? long : 0, k > 1 ? 2.3 : 0, 0, -1] as const));
        const inner = (p: readonly [number, number, number], y: number) => [p[0] + ix * 0.4, p[1] + y, p[2] + iz * 0.4] as const;
        built.face([inner(b, 0), inner(a, 0), inner(a, up), inner(b, up)], [0, 1, 2, 3].map(() => [0, 0, 0, -1] as const));
        built.face([[a[0], a[1] + up, a[2]], [b[0], b[1] + up, b[2]], inner(b, up), inner(a, up)], [0, 1, 2, 3].map(() => [0, 0, 0, -1] as const));
        // Columns a little way in from the edge. How far apart they stand is ours.
        const [x, z] = [a[0] + ix * 2.6, a[2] + iz * 2.6];
        const ground = foot(x, z);
        if (long < 12 || a[1] - ground < 4) return;
        const ends = [[-0.6, -0.6], [0.6, -0.6], [0.6, 0.6], [-0.6, 0.6]].map(([u, v]) => [x + (u! * dx - v! * dz) / long, z + (u! * dz + v! * dx) / long] as const);
        for (let k = 0; k < 4; k++) built.wall(ends[(k + 1) % 4]!, ends[k]!, ground, 1, a[1] - 1.5, a[1] - 1.5, CONCRETE);
      });
    });
    // Lamps stand along the two long sides. Where they stand is ours, and how far apart is what such a road needs.
    const inside = (x: number, z: number) => {
      let odd = false;
      for (const ring of flat)
        ring.forEach((a, i) => {
          const b = ring[(i + 1) % ring.length]!;
          if (a.y > z !== b.y > z && x < a.x + ((z - a.y) / (b.y - a.y)) * (b.x - a.x)) odd = !odd;
        });
      return odd;
    };
    const edge = THREE.ShapeUtils.area(flat[0]!) > 0 ? [...all[0]!].reverse() : all[0]!;
    let to = LAMPS.every / 2;
    edge.forEach((a, i) => {
      const b = edge[(i + 1) % edge.length]!;
      const long = Math.hypot(b[0] - a[0], b[2] - a[2]);
      const [ux, uz] = [(b[0] - a[0]) / long, (b[2] - a[2]) / long];
      const [ix, iz] = [uz, -ux];
      for (; to < long; to += LAMPS.every) {
        const [x, y, z] = [a[0] + ux * to, mix(a[1], b[1], to / long), a[2] + uz * to];
        // Not across the road where it ends, nor where the piece of ground does.
        if (Math.max(Math.abs(x + ox), Math.abs(z - oy)) > HALF - 15 || ![-24, 24].some((s) => inside(x + ux * s + ix * 4, z + uz * s + iz * 4))) continue;
        const [px, pz] = [x + ix * 0.2, z + iz * 0.2];
        beam([px, y + LAMPS.high / 2, pz], ix, iz, [0.13, LAMPS.high / 2, 0.13], 0);
        beam([px + (ix * LAMPS.arm) / 2, y + LAMPS.high, pz + (iz * LAMPS.arm) / 2], ix, iz, [LAMPS.arm / 2, 0.07, 0.07], 0);
        const head = { x: px + ix * (LAMPS.arm + 0.4), z: pz + iz * (LAMPS.arm + 0.4), ix, iz };
        beam([head.x, y + LAMPS.high - 0.02, head.z], ix, iz, [0.45, 0.1, 0.2], 1);
        lamps.push(head);
      }
      to -= long;
    });
    yield;
  }
  /*
   * What a lamp gives the road falls off with its height and distance, by the cube of the cosine. It is built to throw more
   * to the sides than down, and little behind itself. Halfway to the next one a third of the light is left.
   */
  for (const { x, z, ix, iz } of lamps) {
    const size = (2 * HALF) / CELLS;
    const [u, v] = [(x + ox + HALF) / size - 0.5, (z - oy + HALF) / size - 0.5];
    const r = LAMPS.reach / size;
    for (let j = Math.max(0, Math.ceil(v - r)); j <= Math.min(CELLS - 1, v + r); j++)
      for (let i = Math.max(0, Math.ceil(u - r)); i <= Math.min(CELLS - 1, u + r); i++) {
        const [dx, dz] = [(i - u) * size, (j - v) * size];
        const d = Math.hypot(dx, dz);
        const cos = LAMPS.high / Math.hypot(LAMPS.high, d);
        const light = cos ** 3 * (1 + 1.2 * (1 - cos * cos)) * smooth(clamp((LAMPS.reach - d) / 8)) * mix(0.3, 1, smooth(clamp((dx * ix + dz * iz + 9) / 7)));
        const k = (j * CELLS + i) * 2 + 1;
        under[k] = Math.min(255, under[k]! + light * 190);
      }
  }

  /* ---------- Trees ---------- */
  const woods: Card[] = [];
  const near: (Placement & { off: number })[] = [];
  read = numbers(rec.trees);
  [qx, qy] = [0, 0];
  const way = yard.out.map(([x, y]) => [x - ox, oy - y] as const);
  const onWay = (x: number, z: number, room: number) =>
    yard.bare?.some(([bx, by, r]) => Math.hypot(x + ox - bx, oy - z - by) < r + room - 3.5) ||
    way.some(([bx, bz], i) => {
      const [ax, az] = i ? way[i - 1]! : ([0, 0] as const);
      const t = clamp(((x - ax) * (bx - ax) + (z - az) * (bz - az)) / ((bx - ax) ** 2 + (bz - az) ** 2 || 1));
      return Math.hypot(x - ax - (bx - ax) * t, z - az - (bz - az) * t) < room;
    });
  for (let count = 0; ; count++) {
    const a = next();
    if (Number.isNaN(a)) break;
    qx += back(a);
    qy += back(next());
    const [height, crown] = [next() / 4, next() / 8];
    const [x, z] = [qx / 2 - HALF - ox, HALF + oy - qy / 2];
    const out = off(x, z);
    if (out < crown + 1.5 || onWay(x, z, crown + 3.5)) continue;
    if (light && crown < 1.7 && out > 160) continue;
    const yaw = count * 2.399963;
    const pick = (count * 0.7548777) % 1;
    const odds = WOODS[plant]![height < 5 ? 0 : height < 10.5 ? 1 : 2]!;
    let left = pick * odds.reduce((v, w) => v + w, 0);
    const kind = Math.max(0, odds.findIndex((w) => (left -= w) < 0));
    // A crown is a little wider than the circle that has its area.
    const card = { kind, x, y: foot(x, z), z, height, crown: Math.max(crown * 1.12, height * 0.16), yaw };
    if (!light && out < 45) near.push({ species: KINDS[kind]!.species, x, y: card.y, z, height, crown: card.crown, yaw, off: out });
    else woods.push(card);
    if (count % 2000 === 1999) yield;
  }
  /* The brush between them, which no survey counts. */
  read = numbers(rec.bushes ?? "");
  [qx, qy] = [0, 0];
  const low = WOODS[plant]![0]!;
  const whole = low.reduce((v, w) => v + w, 0);
  for (let count = 0; ; count++) {
    const a = next();
    if (Number.isNaN(a)) break;
    qx += back(a);
    qy += back(next());
    const crown = next() / 8;
    const [x, z] = [qx / 2 - HALF - ox, HALF + oy - qy / 2];
    const out = off(x, z);
    if (out < crown + 1.5 || onWay(x, z, crown + 3) || (light && out > 200)) continue;
    let left = ((count * 0.7548777) % 1) * whole;
    const kind = Math.max(0, low.findIndex((w) => (left -= w) < 0));
    woods.push({ kind, x, y: foot(x, z), z, height: Math.min(2.5, crown * (1.05 + 0.4 * ((count * 0.5698403) % 1))), crown: crown * 1.12, yaw: count * 2.399963 });
    if (count % 2000 === 1999) yield;
  }
  /* ---------- Parked cars ---------- */
  read = numbers(rec.cars ?? "");
  [qx, qy] = [0, 0];
  const standing: Standing[] = [];
  for (let count = 0; ; count++) {
    const a = next();
    if (Number.isNaN(a)) break;
    const [x, z] = ((qx += back(a)), (qy += back(next())), [qx / 4 - HALF - ox, HALF + oy - qy / 4]);
    const [turn, paint] = [(next() / 128) * Math.PI, next()];
    if (off(x, z) < 4 || onWay(x, z, 4)) continue;
    // A point of 0.6 m tells neither the body of a car nor which end is its front.
    const [which, way_] = [(count * 0.7548777) % 1, (count * 0.5698403) % 1];
    let left = which;
    const kind = MIX.find(([, share]) => (left -= share) < 0)?.[0] ?? "sedan";
    const color = new THREE.Color().setRGB((paint >> 8) / 15.5, ((paint >> 4) & 15) / 15.5, (paint & 15) / 15.5, THREE.SRGBColorSpace);
    standing.push({ kind, x, y: foot(x, z), z, yaw: turn + Math.PI / 2 + (way_ < 0.5 ? Math.PI : 0), color });
  }
  const cars = standing.length ? carsStanding(standing) : undefined;
  if (cars) shining(cars, land.sky.uSky!, land.sky.uDim!);
  near.sort((a, b) => a.off - b.off);
  for (const t of near.splice(60)) woods.push({ kind: KINDS.findIndex((k) => k.species === t.species), x: t.x, y: t.y!, z: t.z, height: t.height!, crown: t.crown!, yaw: t.yaw! });

  const group = new THREE.Group();
  group.scale.setScalar(M);
  group.position.set(place.x, place.y, place.z);
  const blocks = built.done();
  const [ground, stones] = [new THREE.Mesh(floor, land.round), new THREE.Mesh(blocks, land.round)];
  ground.receiveShadow = stones.receiveShadow = stones.castShadow = true;
  ground.frustumCulled = stones.frustumCulled = false;
  group.add(ground, stones);
  if (cars) group.add(cars);
  const shaded = new THREE.DataTexture(under, cellsOf, cellsOf, THREE.RGFormat);
  shaded.magFilter = shaded.minFilter = THREE.LinearFilter;
  shaded.needsUpdate = true;
  return {
    group,
    woods,
    near,
    cars,
    under: shaded,
    at(X, Z) {
      const [x, z] = [(X - place.x) / M, (Z - place.z) / M];
      if (Math.max(Math.abs(x + ox), Math.abs(z - oy)) >= HALF) return;
      return place.y + mix(between(far, x, z), between(own, x, z), land.shown) * M;
    },
    dispose() {
      floor.dispose();
      blocks.dispose();
      shaded.dispose();
      cars?.traverse((o) => o instanceof THREE.InstancedMesh && (o.geometry.dispose(), o.dispose()));
    },
  };
}
