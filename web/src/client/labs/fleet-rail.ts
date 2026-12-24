/**
 * One drive as a truck really makes it, for when the camera rides along: in its lane, round the corners instead of over
 * them, slower in a bend, and with the time that it takes to get going and to stop. The route is `fleet-net.ts`'s, up to
 * where the street passes the site, and the whole drive lasts as long as the engine says.
 */
import { MIXER } from "../../models/mixer-size";
import type { meets, Net, Way } from "./fleet-net";

/** Metres between two places of a rail. */
const STEP = 2;
/** A track of gravel to a site that no street of the map comes near, after the kinds of `fleet-net.ts`. */
export const TRACK = 6;
/** Metres from the middle of the street to the middle of the lane: on a freeway, a main road, a ramp, other streets, and a track. */
const LANE = [1.83, 5.2, 0, 2.2, 2.2, 0, 0];
/** Metres a second on each. */
const FAST = [27, 18.5, 13, 11.5, 11.5, 5, 5];
/** What the load lets a driver do, m/s²: sideways, speeding up and braking. */
const [ACROSS, GO, STOP] = [1.5, 0.55, 1.0];
/** The tandem's middle and the front axle, metres ahead of the truck's own middle. */
const REAR = (MIXER.driveZ[0] + MIXER.driveZ[1]) / 2;
const BASE = MIXER.steerZ - REAR;
/** How far past the lot a driver goes to back into it, m. */
const PAST = 13;
/** A site farther from the street than this has a track of its own, m. */
const APART = 60;

type Spot = readonly [x: number, y: number];
/** The place on the line from a to b that is nearest to a third, and how far it is from there. */
const nearest = ([ax, ay]: Spot, [bx, by]: Spot, x: number, y: number): [Spot, number] => {
  const f = Math.min(1, Math.max(0, ((x - ax) * (bx - ax) + (y - ay) * (by - ay)) / ((bx - ax) ** 2 + (by - ay) ** 2 || 1)));
  const at: Spot = [ax + (bx - ax) * f, ay + (by - ay) * f];
  return [at, Math.hypot(at[0] - x, at[1] - y)];
};

/** Where a site's lot opens onto the street, or onto the track that leads to it. The engine's routes end at the crossing nearest to it. */
export interface Gate {
  /** Metres east and north, on the middle of the street, and a unit step from there into the lot. */
  x: number;
  y: number;
  dx: number;
  dy: number;
  /** Metres from there to the middle of the slab, if it lies where the engine has it. */
  gap: number;
  kind: number;
  /** The street from that crossing to there, and what is left of it behind there. */
  path: Spot[];
  rest: Spot[];
  /** Where a track leaves the street, if there is one. */
  track?: Spot;
}
export function gateOf(net: Net, { start, list }: ReturnType<typeof meets>, node: number, x: number, y: number): Gate {
  let [at, path, rest, kind, gap]: [Spot, Spot[], Spot[], number, number] = [[net.x[node]!, net.y[node]!], [[net.x[node]!, net.y[node]!]], [], 3, Infinity];
  for (let q = start[node]!; q < start[node + 1]!; q++) {
    const i = list[q]!;
    const what = net.kind[i]!;
    // Nobody turns in from a freeway or its ramp.
    if (what === 0 || what === 2) continue;
    const line: Spot[] = [[net.x[net.from[i]!]!, net.y[net.from[i]!]!]];
    for (let k = net.bend[i]!; k < net.bend[i + 1]!; k += 2) line.push([net.bends[k]!, net.bends[k + 1]!]);
    line.push([net.x[net.to[i]!]!, net.y[net.to[i]!]!]);
    if (net.from[i] !== node) line.reverse();
    for (let k = 1; k < line.length; k++) {
      const [spot, d] = nearest(line[k - 1]!, line[k]!, x, y);
      if (d < gap) [at, path, rest, kind, gap] = [spot, [...line.slice(0, k), spot], line.slice(k), what, d];
    }
  }
  gap = Math.hypot(x - at[0], y - at[1]);
  // From the middle of the street to the site, or where that is no way at all, square to the street.
  const [ex, ey] = rest[0] ? [rest[0][0] - at[0], rest[0][1] - at[1]] : [1, 0];
  const e = Math.hypot(ex, ey) || 1;
  const [dx, dy] = gap > 3 ? [(x - at[0]) / gap, (y - at[1]) / gap] : [-ey / e, ex / e];
  if (gap <= APART) return { x: at[0], y: at[1], dx, dy, gap, kind, path, rest };
  // The track goes to the site, and the lot lies beside it.
  const side = Math.round(x + y) & 1 ? 1 : -1;
  return { x, y, dx: -dy * side, dy: dx * side, gap: 0, kind: TRACK, path: [...path, [x, y]], rest: [[x + dx * 24, y + dy * 24]], track: at };
}

/** How far from its gate the middle of a slab of this length lies, m: with room for a truck before it, clear of the street. */
export const setBack = (gate: Gate, long: number) => Math.max(gate.gap, long / 2 + 24);

/** The streets of a drive to a site: up to its gate and a little past it, or from there. */
function streets(w: Way, gate: Gate, home: boolean): { line: Spot[]; kinds: number[] } {
  const line: Spot[] = [];
  const kinds: number[] = [];
  // The way's last step goes from the crossing to the site across country.
  const n = w.x.length - 1;
  for (let i = 0; i < n; i++) {
    line.push([w.x[i]!, w.y[i]!]);
    kinds.push(w.kind[i]!);
  }
  let { rest } = gate;
  /** Where it leaves the engine's streets. */
  const [gx, gy] = gate.track ?? [gate.x, gate.y];
  // Often the way has passed the gate already when it comes to the crossing.
  let [cut, reach] = [-1, 0];
  for (let i = n - 1; i > 0 && reach < 3000; i--) {
    const [a, b] = [line[i - 1]!, line[i]!];
    if (nearest(a, b, gx, gy)[1] < 0.6) cut = i;
    reach += Math.hypot(b[0] - a[0], b[1] - a[1]);
  }
  if (cut > 0) {
    if (!gate.track) rest = line.slice(cut);
    line.length = kinds.length = cut;
  }
  const more: Spot[] = cut > 0 ? (gate.track ? [[gx, gy], [gate.x, gate.y]] : [[gx, gy]]) : gate.path.slice(1);
  more.forEach((p, i) => {
    line.push(p);
    kinds.push(gate.track && i < more.length - 1 ? 3 : gate.kind);
  });
  if (home) return { line: line.reverse(), kinds: [3, ...kinds.slice(1).reverse()] };
  let left = PAST;
  for (const [x, y] of rest) {
    const [ax, ay] = line.at(-1)!;
    const d = Math.hypot(x - ax, y - ay);
    const f = d > left ? left / d : 1;
    line.push([ax + (x - ax) * f, ay + (y - ay) * f]);
    kinds.push(gate.kind);
    if ((left -= d) <= 0) break;
  }
  return { line, kinds };
}

export interface Rail {
  /** Metres east and north, two to a step. */
  at: Float32Array;
  /** The share of the drive's time that has gone by there, and the speed, m/s, if the drive took as long as it should. */
  t: Float32Array;
  v: Float32Array;
  /** Metres. */
  long: number;
}

/** A line of places, each the mean of those up to `reach` steps to either side. Its ends stay where they are. */
function soften(line: Float32Array, reach: number): Float32Array {
  const n = line.length / 2;
  const out = new Float32Array(line.length);
  for (let i = 0; i < n; i++) {
    const r = Math.min(reach, i, n - 1 - i);
    let x = 0;
    let y = 0;
    for (let k = (i - r) * 2; k <= (i + r) * 2; k += 2) {
      x += line[k]!;
      y += line[k + 1]!;
    }
    out[i * 2] = x / (2 * r + 1);
    out[i * 2 + 1] = y / (2 * r + 1);
  }
  return out;
}

export function rail(w: Way, gate: Gate, home: boolean): Rail {
  /* The way in even steps, with the kind of street at each. */
  const { line: bends, kinds } = streets(w, gate, home);
  const gone = [0];
  for (let i = 1; i < bends.length; i++) gone.push(gone[i - 1]! + Math.hypot(bends[i]![0] - bends[i - 1]![0], bends[i]![1] - bends[i - 1]![1]));
  const end = gone.at(-1)!;
  const n = Math.max(9, Math.ceil(end / STEP) + 1);
  let line: Float32Array = new Float32Array(n * 2);
  const kind = new Uint8Array(n);
  for (let i = 0, k = 1; i < n; i++) {
    const s = Math.min(end, i * STEP);
    while (k < gone.length - 1 && gone[k]! < s) k++;
    const f = Math.min(1, (s - gone[k - 1]!) / (gone[k]! - gone[k - 1]! || 1));
    line[i * 2] = bends[k - 1]![0] + (bends[k]![0] - bends[k - 1]![0]) * f;
    line[i * 2 + 1] = bends[k - 1]![1] + (bends[k]![1] - bends[k - 1]![1]) * f;
    kind[i] = kinds[k]!;
  }
  /* Out into the lane, which changes over sixty metres from one street to the next. */
  line = soften(line, 3);
  const aside = new Float32Array(n * 2);
  for (let i = 0; i < n; i++) aside[i * 2] = LANE[kind[i]!]!;
  const lane = soften(aside, 15);
  const own = new Float32Array(n * 2);
  for (let i = 0; i < n; i++) {
    const [a, b] = [Math.max(0, i - 2) * 2, Math.min(n - 1, i + 2) * 2];
    const [dx, dy] = [line[b]! - line[a]!, line[b + 1]! - line[a + 1]!];
    const d = Math.hypot(dx, dy) || 1;
    own[i * 2] = line[i * 2]! + (dy / d) * lane[i * 2]!;
    own[i * 2 + 1] = line[i * 2 + 1]! - (dx / d) * lane[i * 2]!;
  }
  const at = soften(soften(own, 4), 3);

  /* How fast: by the street, by the bend, and by what the truck can do from there and to there. */
  const v = new Float32Array(n);
  const apart = new Float32Array(n);
  for (let i = 0; i < n; i++) {
    const [a, b] = [Math.max(0, i - 3) * 2, Math.min(n - 1, i + 3) * 2];
    const c = i * 2;
    const turn = Math.atan2(at[b + 1]! - at[c + 1]!, at[b]! - at[c]!) - Math.atan2(at[c + 1]! - at[a + 1]!, at[c]! - at[a]!);
    const bend = a === c || b === c ? 0 : Math.abs(Math.atan2(Math.sin(turn), Math.cos(turn))) / (3 * STEP);
    v[i] = Math.min(FAST[kind[i]!]!, Math.sqrt(ACROSS / Math.max(bend, 1e-4)));
    apart[i] = i ? Math.hypot(at[c]! - at[c - 2]!, at[c + 1]! - at[c - 1]!) : 0;
  }
  v[0] = v[n - 1] = 0;
  for (let i = 1; i < n; i++) v[i] = Math.min(v[i]!, Math.sqrt(v[i - 1]! ** 2 + 2 * GO * apart[i]!));
  for (let i = n - 2; i >= 0; i--) v[i] = Math.min(v[i]!, Math.sqrt(v[i + 1]! ** 2 + 2 * STOP * apart[i + 1]!));
  const t = new Float32Array(n);
  let time = 0;
  for (let i = 1; i < n; i++) t[i] = time += (2 * apart[i]!) / Math.max(0.3, v[i]! + v[i - 1]!);
  for (let i = 1; i < n; i++) t[i] = t[i]! / time;
  return { at, t, v, long: (n - 1) * STEP };
}

export interface Ridden {
  /** The truck's own middle, metres east and north, and the way it faces. */
  x: number;
  y: number;
  dx: number;
  dy: number;
  /** Metres driven, and by its own clock the speed, m/s, and how much of that it gains and pulls sideways, m/s². */
  gone: number;
  v: number;
  gain: number;
  pull: number;
  /** Turn of the front wheels, to the left. */
  steer: number;
}
export const parked = (): Ridden => ({ x: 0, y: 0, dx: 0, dy: 1, gone: 0, v: 0, gain: 0, pull: 0, steer: 0 });

const place = (r: Rail, s: number, out: [number, number]) => {
  const n = r.t.length;
  const q = Math.min(n - 1.001, Math.max(0, s / STEP));
  const [i, f] = [Math.floor(q), q % 1];
  const k = i * 2;
  // Beyond its ends the way goes straight on.
  const over = s < 0 ? s / STEP : s / STEP > n - 1 ? s / STEP - (n - 1) : 0;
  const [dx, dy] = [r.at[k + 2]! - r.at[k]!, r.at[k + 3]! - r.at[k + 1]!];
  out[0] = r.at[k]! + dx * (f + over);
  out[1] = r.at[k + 1]! + dy * (f + over);
};
const [front, back, ahead]: [[number, number], [number, number], [number, number]] = [[0, 0], [0, 0], [0, 0]];

/** The truck so many metres along. Its axles are on the way, and its body lies between them. */
export function standing(r: Rail, s: number, out: Ridden): Ridden {
  place(r, s + MIXER.steerZ, front);
  place(r, s + REAR, back);
  const [dx, dy] = [front[0] - back[0], front[1] - back[1]];
  const d = Math.hypot(dx, dy) || 1;
  [out.dx, out.dy] = [dx / d, dy / d];
  out.x = back[0] - out.dx * REAR;
  out.y = back[1] - out.dy * REAR;
  out.gone = s;
  // The front wheels point along the way, and the body doesn't yet.
  place(r, s + MIXER.steerZ + 1.5, ahead);
  const turn = Math.atan2(ahead[1] - front[1], ahead[0] - front[0]) - Math.atan2(out.dy, out.dx);
  out.steer = Math.max(-MIXER.steerMax, Math.min(MIXER.steerMax, Math.atan2(Math.sin(turn), Math.cos(turn))));
  out.v = out.gain = out.pull = 0;
  return out;
}

/** The truck after a share of the drive's time. */
export function ridden(r: Rail, share: number, out: Ridden): Ridden {
  let [a, b] = [0, r.t.length - 1];
  while (b - a > 1) {
    const m = (a + b) >> 1;
    if (r.t[m]! <= share) a = m;
    else b = m;
  }
  const [va, vb] = [r.v[a]!, r.v[b]!];
  const f = Math.min(1, Math.max(0, (share - r.t[a]!) / Math.max(1e-9, r.t[b]! - r.t[a]!)));
  // Evenly faster or slower from one place to the next.
  standing(r, (a + (va + vb > 1e-6 ? (va * f + ((vb - va) * f * f) / 2) / ((va + vb) / 2) : f)) * STEP, out);
  out.v = va + (vb - va) * f;
  out.gain = (vb * vb - va * va) / (2 * STEP);
  out.pull = (out.v ** 2 * Math.tan(out.steer)) / BASE;
  return out;
}
