/**
 * How high San Antonio's roads run. `media/rises.bin` has the height of every freeway, main road and ramp that leaves the
 * ground a square is drawn with, every ten metres, from the USGS's laser survey of 2017, and where it lies on a bridge.
 * From that the ground is graded up or down to the road, and bridges are built.
 */
import { back, type Net, numbers } from "./fleet-net";
import { HALF, WALK } from "./fleet-rail";
import type { faces, P } from "./fleet-walls";
import { clamp } from "./stage";

/** The heights of a road, m, at places that lie evenly along it, and which of them are on a bridge. */
export interface Profile {
  z: Float32Array;
  bridge: Uint8Array;
}
export type Rises = ReadonlyMap<number, Profile>;

/** Reads the file: how many roads further on, how many places, and at each how much higher it is, in tenths of a metre, and whether it's a bridge. */
export function readRises(bytes: Uint8Array): Rises {
  const read = numbers(bytes);
  const all = new Map<number, Profile>();
  let road = 0;
  for (;;) {
    const step = read.next();
    if (step.done) return all;
    road += step.value;
    const n = read.next().value!;
    const own: Profile = { z: new Float32Array(n), bridge: new Uint8Array(n) };
    let h = 0;
    for (let k = 0; k < n; k++) {
      const v = read.next().value!;
      own.bridge[k] = v & 1;
      own.z[k] = (h += back(v >> 1)) / 10;
    }
    all.set(road, own);
  }
}
/** The height of a road a share of its length along. */
export const levelAt = ({ z }: Profile, share: number) => {
  const q = clamp(share) * (z.length - 1);
  const k = Math.min(z.length - 2, Math.floor(q));
  return z[k]! + (z[k + 1]! - z[k]!) * (q - k);
};
/** Whether it lies on a bridge there. A bridge reaches to the first place on the ground at either end. */
export const bridgeAt = ({ bridge }: Profile, share: number) => {
  const k = Math.min(bridge.length - 2, Math.floor(clamp(share) * (bridge.length - 1)));
  return (bridge[k]! | bridge[k + 1]!) === 1;
};
/** The shares of its length at which it comes onto a bridge or off it. */
export function landings({ bridge }: Profile): number[] {
  const n = bridge.length - 1;
  const on = (k: number) => bridge[k]! | bridge[k + 1]!;
  return Array.from({ length: Math.max(0, n - 1) }, (_, k) => k + 1).filter((k) => on(k - 1) !== on(k)).map((k) => k / n);
}

/** The height of a street at a share of its length in the order of its points, m, or nothing where it lies on the ground as that was drawn. */
export function heightOn(rises: Rises, street: number, share: number): number | undefined {
  const z = rises.get(street)?.z;
  if (!z) return undefined;
  const at = clamp(share) * (z.length - 1);
  const k = Math.min(z.length - 2, Math.floor(at));
  const h = k < 0 ? z[0]! : z[k]! + (z[k + 1]! - z[k]!) * (at - k);
  return Number.isNaN(h) ? undefined : h;
}

/**
 * The height of the road at each of a drive's places, m, and NaN where it lies on the ground as that was drawn. `roads` are
 * the streets it takes, in its order, so a truck stays on its own road where another crosses over or under it.
 */
export function climbs(at: Float32Array, roads: readonly number[], net: Net, rises: Rises): Float32Array {
  const out = new Float32Array(at.length / 2).fill(NaN);
  if (!roads.some((s) => rises.has(s))) return out;
  /** The middle of the roads every ten metres or so: where, and how high. */
  const [xs, ys, zs]: [number[], number[], number[]] = [[], [], []];
  for (const [i, s] of roads.entries()) {
    const line: [number, number][] = [[net.x[net.from[s]!]!, net.y[net.from[s]!]!]];
    for (let k = net.bend[s]!; k < net.bend[s + 1]!; k += 2) line.push([net.bends[k]!, net.bends[k + 1]!]);
    line.push([net.x[net.to[s]!]!, net.y[net.to[s]!]!]);
    const gone = [0];
    for (let k = 1; k < line.length; k++) gone.push(gone[k - 1]! + Math.hypot(line[k]![0] - line[k - 1]![0], line[k]![1] - line[k - 1]![1]));
    const long = gone.at(-1)!;
    const own = rises.get(s);
    const n = own ? own.z.length - 1 : Math.max(1, Math.ceil(long / 25));
    const [px, py, pz]: [number[], number[], number[]] = [[], [], []];
    for (let q = 0, k = 1; q <= n; q++) {
      while (k < line.length - 1 && gone[k]! < (long * q) / n) k++;
      const f = clamp(((long * q) / n - gone[k - 1]!) / (gone[k]! - gone[k - 1]! || 1));
      px.push(line[k - 1]![0] + (line[k]![0] - line[k - 1]![0]) * f);
      py.push(line[k - 1]![1] + (line[k]![1] - line[k - 1]![1]) * f);
      pz.push(own ? own.z[q]! : NaN);
    }
    // The way it is driven: from the end that it shares with the street before, or away from the one after.
    const [a, b] = [net.from[s]!, net.to[s]!];
    const [before, after] = [roads[i - 1], roads[i + 1]];
    const touches = (r: number | undefined, node: number) => r !== undefined && (net.from[r] === node || net.to[r] === node);
    if (touches(before, b) && !touches(before, a) || (before === undefined && touches(after, a) && !touches(after, b))) for (const p of [px, py, pz]) p.reverse();
    xs.push(...px);
    ys.push(...py);
    zs.push(...pz);
  }
  let j = -1;
  for (let i = 0; i < out.length; i++) {
    const [x, y] = [at[i * 2]!, at[i * 2 + 1]!];
    let [best, near, z] = [-1, 18, NaN];
    // Only a little way on from the last place, except where it comes onto its roads.
    for (let k = Math.max(0, j - 2); k < Math.min(xs.length - 1, j < 0 ? 90 : j + 14); k++) {
      const [ex, ey] = [xs[k + 1]! - xs[k]!, ys[k + 1]! - ys[k]!];
      const f = clamp(((x - xs[k]!) * ex + (y - ys[k]!) * ey) / (ex * ex + ey * ey || 1));
      const d = Math.hypot(xs[k]! + ex * f - x, ys[k]! + ey * f - y);
      if (d < near) [best, near, z] = [k, d, zs[k]! + (zs[k + 1]! - zs[k]!) * f];
    }
    if (best < 0) continue;
    j = best;
    out[i] = z;
  }
  return level(out);
}
/** A step higher than this from one place to the next is no road's, m. A road at another height that is taken for less than so many places isn't really on the way. */
const [STEP, SHORT] = [0.35, 300];
/**
 * The road table joins streets that cross on the map, also where one of them passes high over the other. A truck that is
 * sent up or down there for a moment, to the far side of its freeway for one, holds its level. Any other step is spread
 * over the road before and after it.
 */
function level(z: Float32Array): Float32Array {
  const steps = [0];
  for (let i = 1; i < z.length; i++) if (Math.abs(z[i]! - z[i - 1]!) > STEP) steps.push(i);
  if (steps.length < 2) return z;
  steps.push(z.length);
  for (let k = 1; k + 2 < steps.length; k++) {
    const a = steps[k]!;
    const from = z[a - 1]!;
    // As far on as it is back on about its own level.
    for (let m = steps.length - 2; m > k; m--) {
      const b = steps[m]!;
      const to = z[b]!;
      if (b - a > SHORT || Math.abs(to - from) > 2 + 0.1 * (b - a)) continue;
      for (let i = a; i < b; i++) z[i] = from + ((to - from) * (i - a + 1)) / (b - a + 1);
      k = m;
    }
  }
  // The mean of the lowest line over it and the highest line under it that climb no more than one in ten: the road itself where it does.
  const most = 0.2;
  const [over, under] = [z.slice(), z.slice()];
  for (let i = 1; i < z.length; i++) {
    if (over[i - 1]! - most > over[i]!) over[i] = over[i - 1]! - most;
    if (under[i - 1]! + most < under[i]!) under[i] = under[i - 1]! + most;
  }
  for (let i = z.length - 2; i >= 0; i--) {
    if (over[i + 1]! - most > over[i]!) over[i] = over[i + 1]! - most;
    if (under[i + 1]! + most < under[i]!) under[i] = under[i + 1]! + most;
  }
  return over.map((v, i) => (v + under[i]!) / 2);
}

/** A straight piece of a road, with its height at both ends. */
export interface Piece {
  road: number;
  x: number;
  y: number;
  dx: number;
  dy: number;
  long: number;
  za: number;
  zb: number;
  half: number;
  bridge: boolean;
  /** Whether its height was surveyed. Otherwise it lies on the drawn ground. */
  known: boolean;
}

/** Banks and cuttings run out at one in two and a half. The ground stays level this far beyond the walk, which is more than its own step. */
const [SLOPE, VERGE] = [0.4, 3];
/** From the road down to what may lie under a bridge: its slab and its girders. */
const [SLAB, GIRDER] = [0.28, 1.45];

/**
 * The ground of a square, graded to its roads: wherever a road lies higher or lower than the ground was drawn, a bank or a
 * cutting runs out from it, and under a bridge the ground stays clear. `cell` is the side of the ground's own cells, m.
 */
export function grade(pieces: readonly Piece[], raw: (x: number, y: number) => number, cell: number) {
  const key = (q: number, r: number) => (r + 4) * 256 + q + 4;
  const cells = new Map<number, Piece[]>();
  const over = (p: Piece, reach: number, each: (k: number) => void) => {
    const [bx, by] = [p.x + p.dx * p.long, p.y + p.dy * p.long];
    for (let r = Math.floor((Math.min(p.y, by) - reach) / cell); r <= Math.floor((Math.max(p.y, by) + reach) / cell); r++)
      for (let q = Math.floor((Math.min(p.x, bx) - reach) / cell); q <= Math.floor((Math.max(p.x, bx) + reach) / cell); q++) each(key(q, r));
  };
  let most = 0;
  for (const p of pieces) {
    if (!p.known) continue;
    const off = Math.max(Math.abs(p.za - raw(p.x, p.y)), Math.abs(p.zb - raw(p.x + p.dx * p.long, p.y + p.dy * p.long)));
    if (off < 0.12 && !p.bridge) continue;
    const reach = p.half + WALK + VERGE + off / SLOPE + 3;
    most = Math.max(most, reach);
    over(p, reach, (k) => cells.has(k) || cells.set(k, []));
  }
  if (cells.size) for (const p of pieces) over(p, most, (k) => cells.get(k)?.push(p));
  const at = (x: number, y: number) => cells.get(key(Math.floor(x / cell), Math.floor(y / cell)));
  return {
    /** Whether a cell of the ground isn't as it was drawn. */
    moved: (q: number, r: number) => cells.has(key(q, r)),
    near: at,
    /** The height of the ground where it was `h`. */
    foot(x: number, y: number, h: number) {
      const list = at(x, y);
      if (!list) return h;
      let [low, high, toLow, toHigh] = [-1e9, 1e9, 1, 1];
      for (const p of list) {
        const [ex, ey] = [x - p.x, y - p.y];
        const s = ex * p.dx + ey * p.dy;
        const aside = Math.abs(ey * p.dx - ex * p.dy);
        const z = p.za + (p.zb - p.za) * clamp(s / p.long);
        const past = Math.max(0, -s, s - p.long);
        if (p.bridge) {
          if (past > 0) continue;
          const room = Math.max(0, aside - p.half - 0.6);
          if (z - GIRDER - 0.5 + room * 1.2 < high) [high, toHigh] = [z - GIRDER - 0.5 + room * 1.2, room];
          continue;
        }
        const room = Math.hypot(Math.max(0, aside - p.half - WALK - VERGE), past);
        // How far it is from the pavement itself counts where two banks have no room.
        const edge = Math.hypot(Math.max(0, aside - p.half - 0.3), past);
        if (z - room * SLOPE > low) [low, toLow] = [z - room * SLOPE, edge];
        if (z + room * SLOPE < high) [high, toHigh] = [z + room * SLOPE, edge];
      }
      if (low <= high) return Math.min(Math.max(h, low), high);
      // Too near each other for a bank, so the ground goes straight from one to the other.
      return toLow + toHigh > 0 ? (low * toHigh + high * toLow) / (toLow + toHigh) : high;
    },
    /** The height of the bridge's road over a place that is nearest to `z`, if there is one there. */
    deck(x: number, y: number, z: number) {
      let best: number | undefined;
      for (const p of at(x, y) ?? []) {
        if (!p.bridge) continue;
        const [ex, ey] = [x - p.x, y - p.y];
        const s = ex * p.dx + ey * p.dy;
        if (s < -0.3 || s > p.long + 0.3 || Math.abs(ey * p.dx - ex * p.dy) > p.half + 0.6) continue;
        const h = p.za + (p.zb - p.za) * clamp(s / p.long);
        if (best === undefined || Math.abs(h - z) < Math.abs(best - z)) best = h;
      }
      return best;
    },
    /** Whether a place lies on another road at about this height, `room` metres in from its edge. */
    joined(x: number, y: number, z: number, road: number, room: number) {
      return (at(x, y) ?? []).some((p) => {
        if (p.road === road) return false;
        const [ex, ey] = [x - p.x, y - p.y];
        const s = ex * p.dx + ey * p.dy;
        return s > 0 && s < p.long && Math.abs(ey * p.dx - ex * p.dy) < p.half - room && Math.abs(p.za + ((p.zb - p.za) * s) / p.long - z) < 1.6;
      });
    },
    /** Whether a place lies on a road whose height was surveyed, or within `room` of it. */
    taken: (x: number, y: number, room: number) =>
      (at(x, y) ?? []).some((p) => {
        const [ex, ey] = [x - p.x, y - p.y];
        const s = ex * p.dx + ey * p.dy;
        return p.known && s > -1 && s < p.long + 1 && Math.abs(ey * p.dx - ex * p.dy) < p.half + room;
      }),
  };
}
export type Graded = ReturnType<typeof grade>;

/** A place along a bridge: where it is, which way the road runs, its height, and how far along it is, m. */
export interface Station {
  x: number;
  y: number;
  dx: number;
  dy: number;
  z: number;
  s: number;
}

/** A stretch of a bridge between two places: its slab on girders, set in from the edge, and a barrier along each side that no other road joins. */
export function span(built: ReturnType<typeof faces>, a: Station, b: Station, half: number, joined: (x: number, y: number, z: number) => boolean) {
  const edge = half + 0.45;
  const at = (o: Station, u: number, up: number): P => [o.x - o.dy * u, o.z + up, -(o.y + o.dx * u)];
  const [mx, my, mz] = [(a.x + b.x) / 2, (a.y + b.y) / 2, (a.z + b.z) / 2];
  const wall = [1, -1].map((e) => (joined(mx - a.dy * e * edge, my + a.dx * e * edge, mz) ? 0 : 1)) as [number, number];
  // Seen along the road: over the top from left to right, down, and back under it.
  const right: [number, number][] = [[edge - 0.4, 0], [edge - 0.22, 0.82 * wall[1]], [edge, 0.82 * wall[1]], [edge, -SLAB], [edge - 1.05, -SLAB], [edge - 1.05, -GIRDER]];
  const left: [number, number][] = [[edge - 0.4, 0], [edge - 0.22, 0.82 * wall[0]], [edge, 0.82 * wall[0]], [edge, -SLAB], [edge - 1.05, -SLAB], [edge - 1.05, -GIRDER]];
  const ring = [...right.map(([u, h]) => [-u, h] as const), ...left.reverse().map(([u, h]) => [u, h] as const)];
  ring.forEach(([u, h], k) => {
    const [v, i] = ring[(k + 1) % ring.length]!;
    if (Math.abs(u - v) + Math.abs(h - i) < 1e-6) return;
    const [p, q] = [k * 1.7, k * 1.7 + Math.hypot(u - v, h - i)];
    built.face([at(a, u, h), at(a, v, i), at(b, v, i), at(b, u, h)], [[a.s, p, 0, -1], [a.s, q, 0, -1], [b.s, q, 0, -1], [b.s, p, 0, -1]]);
  });
}

/** The wall that carries an end of a bridge. `way` is 1 where the bridge begins and -1 where it ends. */
export function abutment(built: ReturnType<typeof faces>, o: Station, half: number, way: number, foot: (x: number, y: number) => number) {
  const edge = half + 0.45;
  const at = (u: number): [number, number] => [o.x - o.dy * u + o.dx * way * 0.05, -(o.y + o.dx * u + o.dy * way * 0.05)];
  const base = Math.min(...[-edge, 0, edge].map((u) => foot(o.x - o.dy * u + o.dx * way * 6, o.y + o.dx * u + o.dy * way * 6))) - 1;
  if (o.z - SLAB - base > 0.3) built.wall(at(-edge * way), at(edge * way), base, 0, o.z - SLAB, o.z - SLAB, -1);
}

/**
 * What stands under a bridge: a beam across it on round columns, clear of the roads below. How far apart they stand is
 * ours, since the survey looks down on them.
 */
export function pier(built: ReturnType<typeof faces>, o: Station, half: number, foot: (x: number, y: number) => number, blocked: (x: number, y: number) => boolean): boolean {
  const many = half > 8 ? 3 : half > 5 ? 2 : 1;
  const top = o.z - GIRDER;
  const beam = many > 1 ? half - 0.8 : 2.6;
  const columns = Array.from({ length: many }, (_, k) => (many > 1 ? ((k / (many - 1)) * 2 - 1) * (half - 2.4) : 0))
    .map((u): [number, number] => [o.x - o.dy * u, o.y + o.dx * u])
    .filter(([x, y]) => !blocked(x, y));
  const deep = 1.1;
  if (!columns.length || top - deep - Math.max(...columns.map(([x, y]) => foot(x, y))) < 1.4) return false;
  const at = (s: number, u: number): [number, number] => [o.x + o.dx * s - o.dy * u, -(o.y + o.dy * s + o.dx * u)];
  const box = [at(-0.6, -beam), at(0.6, -beam), at(0.6, beam), at(-0.6, beam)] as const;
  box.forEach((p, k) => built.wall(p, box[(k + 1) % 4]!, top - deep, 0, top, top, -1));
  built.lid(box.map(([x, z]): P => [x, top - deep, z]), -1, false);
  const [sides, r] = [10, many > 1 ? 0.5 : 0.85];
  for (const [x, y] of columns) {
    const ring = Array.from({ length: sides }, (_, k): [number, number] => [x + r * Math.cos((k / sides) * 2 * Math.PI), -(y + r * Math.sin((k / sides) * 2 * Math.PI))]);
    const base = foot(x, y);
    ring.forEach((p, k) => built.wall(p, ring[(k + 1) % sides]!, base, 0.8, top - deep, top - deep, -1));
  }
  return true;
}
