/**
 * The cars round a truck that the camera rides with. They come along each street as often as the state counts them there at
 * that hour (`fleet-flow.ts`), and drive by the Intelligent Driver Model (Treiber, Hennecke and Helbing, Physical Review E 62,
 * 2000): each speeds up towards what it wants to do, and brakes for what is ahead by how near that is and how much slower.
 * What is ahead can be a car, a mixer, a red light or a crossing where others go first. The mixers' times are the engine's, so
 * they wait for nobody, and everybody makes way for them.
 */
import { bytes, type Counts } from "../../records";
import { busy, courses, daily, FAST } from "./fleet-flow";
import type { meets, Net } from "./fleet-net";
import { clamp } from "./stage";

/** Metres from the middle of the street to each lane on the right of it, from the left: a freeway, a main road, a ramp and any other street. */
const LANES = [[-5.49, -1.83, 1.83, 5.49], [1.87, 5.2], [0], [2.2]];
/** A street with fewer vehicles a day has a car to ten kilometres at most, and goes without. */
const LEAST = 150;
/** Metres of a square of the register of what lies where. */
const CELL = 400;
/** What a driver does: pulls away and brakes, m/s², keeps behind, s, and stands behind, m. */
const [GO, STOP, BEHIND, STAND] = [1.5, 2.2, 1.35, 2.3];
/** Half a car and half a mixer, m. */
const [CAR, MIXER] = [2.4, 4.6];
/** A light's whole round, and how much of it each road has green, s. */
const [ROUND, GREEN] = [56, 25];

/** A way through the city along streets that follow on from each other, with a place at each bend. */
export interface Course {
  id: number;
  /** Metres east and north, two to a place, and metres from its start. */
  at: Float32Array;
  gone: Float32Array;
  /** The street that leads from each place to the next, and how far along it that piece begins and ends, 0 to 1 in the order of its points. */
  street: Uint32Array;
  share: Float32Array;
  till: Float32Array;
  long: number;
  /** Cars to a metre on its busiest stretch in the busiest hour, and metres a second on most of it. */
  most: number;
  fast: number;
  /** Where others cross: metres from the start, the crossing, and whether there is a light or these wait. Worked out when somebody comes near. */
  stops?: { s: number; node: number; light: boolean }[];
}
export interface Streets {
  all: Course[];
  /** For each way of each street, twice its number and one more against the order of its points: the course it belongs to, or -1, and where on that. */
  course: Int32Array;
  from: Int32Array;
  /** The stretches of courses within so many metres of a place. */
  near(x: number, y: number, reach: number): Map<number, [from: number, to: number][]>;
  net: Net;
  joints: ReturnType<typeof meets>;
  flow: Uint8Array;
  hours: readonly number[];
  peak: number;
}

/** One way along one street: its places, how far each is from the start, and where each piece begins and ends, as a share in the order of the street's points. */
function pieces(net: Net, q: number) {
  const i = q >> 1;
  const p = [net.x[net.from[i]!]!, net.y[net.from[i]!]!, ...net.bends.subarray(net.bend[i]!, net.bend[i + 1]!), net.x[net.to[i]!]!, net.y[net.to[i]!]!];
  const n = p.length / 2;
  const along = [0];
  for (let k = 1; k < n; k++) along.push(along[k - 1]! + Math.hypot(p[k * 2]! - p[k * 2 - 2]!, p[k * 2 + 1]! - p[k * 2 - 1]!));
  const end = along[n - 1]! || 1;
  const order = Array.from({ length: n }, (_, j) => (q & 1 ? n - 1 - j : j));
  const shares = order.map((k) => along[k]! / end);
  return { at: order.flatMap((k) => [p[k * 2]!, p[k * 2 + 1]!]), gone: order.map((k) => (q & 1 ? along[n - 1]! - along[k]! : along[k]!)), share: shares.slice(0, -1), till: shares.slice(1) };
}
/** Every course in the city, and which squares of it each one crosses. */
export function* streetsOf(net: Net, joints: ReturnType<typeof meets>, counts: Counts): Generator<void, Streets> {
  const flow = bytes(counts.flow);
  const peak = Math.max(...counts.hours);
  const cells = new Map<string, number[]>();
  const all: Course[] = [];
  const [course, from] = [new Int32Array(net.from.length * 2).fill(-1), new Int32Array(net.from.length * 2)];
  let due = 0;
  let places = 0;
  for (const runs of yield* courses(net, joints, flow, LEAST)) {
    const [at, gone, street, share, till]: [number[], number[], number[], number[], number[]] = [[], [], [], [], []];
    let [long, most, time] = [0, 0, 0];
    for (const q of runs) {
      const i = q >> 1;
      [course[q], from[q]] = [all.length, Math.max(0, gone.length - 1)];
      const own = pieces(net, q);
      // The last place of a street is the first of the next one.
      const first = at.length ? 1 : 0;
      for (let j = first; j < own.gone.length; j++) {
        at.push(own.at[j * 2]!, own.at[j * 2 + 1]!);
        gone.push(long + own.gone[j]!);
      }
      for (let j = 0; j < own.share.length; j++) {
        street.push(i);
        share.push(own.share[j]!);
        till.push(own.till[j]!);
      }
      const end = own.gone.at(-1)!;
      const fast = FAST[net.kind[i]!]!;
      most = Math.max(most, (daily(flow[i]!) * (flow[i]! >> 6 ? 1 : 0.5) * peak) / (3600 * fast));
      long += end;
      time += end / fast;
    }
    const id = all.length;
    all.push({ id, at: Float32Array.from(at), gone: Float32Array.from(gone), street: Uint32Array.from(street), share: Float32Array.from(share), till: Float32Array.from(till), long, most, fast: long / time });
    for (let k = 1; k < gone.length; k++) {
      const [ax, ay, bx, by] = [at[k * 2 - 2]!, at[k * 2 - 1]!, at[k * 2]!, at[k * 2 + 1]!];
      for (let i = Math.floor(Math.min(ax, bx) / CELL); i <= Math.floor(Math.max(ax, bx) / CELL); i++)
        for (let j = Math.floor(Math.min(ay, by) / CELL); j <= Math.floor(Math.max(ay, by) / CELL); j++) {
          const name = `${i},${j}`;
          const own = cells.get(name);
          if (own) own.push(id, k);
          else cells.set(name, [id, k]);
        }
    }
    if ((places += gone.length) > due) {
      yield;
      due = places + 5000;
    }
  }
  return {
    all,
    course,
    from,
    net,
    joints,
    flow,
    hours: counts.hours,
    peak,
    near(x, y, reach) {
      const out = new Map<number, [number, number][]>();
      const seen = new Set<number>();
      for (let i = Math.floor((x - reach) / CELL); i <= Math.floor((x + reach) / CELL); i++)
        for (let j = Math.floor((y - reach) / CELL); j <= Math.floor((y + reach) / CELL); j++) {
          const own = cells.get(`${i},${j}`) ?? [];
          for (let q = 0; q < own.length; q += 2) {
            const [id, k] = [own[q]!, own[q + 1]!];
            const name = id * 65536 + k;
            if (seen.has(name)) continue;
            seen.add(name);
            const c = all[id]!;
            // Where the line from one place to the next goes into the circle and out of it.
            const [px, py] = [c.at[k * 2 - 2]! - x, c.at[k * 2 - 1]! - y];
            const long = c.gone[k]! - c.gone[k - 1]! || 1;
            const [dx, dy] = [(c.at[k * 2]! - x - px) / long, (c.at[k * 2 + 1]! - y - py) / long];
            const b = px * dx + py * dy;
            const d = b * b - (px * px + py * py - reach * reach);
            if (d <= 0) continue;
            const [from, to] = [Math.max(0, -b - Math.sqrt(d)), Math.min(long, -b + Math.sqrt(d))];
            if (to <= from) continue;
            const list = out.get(id);
            if (list) list.push([c.gone[k - 1]! + from, c.gone[k - 1]! + to]);
            else out.set(id, [[c.gone[k - 1]! + from, c.gone[k - 1]! + to]]);
          }
        }
      for (const list of out.values()) {
        list.sort((a, b) => a[0] - b[0]);
        for (let k = 1; k < list.length; )
          if (list[k]![0] - list[k - 1]![1] < 1) {
            list[k - 1]![1] = Math.max(list[k - 1]![1], list[k]![1]);
            list.splice(k, 1);
          } else k++;
      }
      return out;
    },
  };
}

/** A number from 0 to 1 that is always the same for the same car. */
export const chance = (a: number, b: number, c: number) => {
  let h = Math.imul(a + 1, 0x9e3779b1) ^ Math.imul(b + 7, 0x85ebca6b) ^ Math.imul(c + 13, 0xc2b2ae35);
  h = Math.imul(h ^ (h >>> 15), 0x2c1b3c6d);
  h = Math.imul(h ^ (h >>> 12), 0x297a2d39);
  return ((h ^ (h >>> 15)) >>> 0) / 4294967296;
};

export interface Car {
  c: Course;
  name: string;
  /** Which one of its course it is, and a few numbers of its own, 0 to 1. */
  k: number;
  lane: number;
  look: number;
  /** Metres along its course, metres a second, and metres a second more each second. */
  s: number;
  v: number;
  gain: number;
  /** The place of the course it last passed. */
  on: number;
  /** How far it has moved over for a mixer, metres east and north, and how far it is about to. */
  px: number;
  py: number;
  tx: number;
  ty: number;
  /** Metres a second at which it does. */
  quick: number;
  /** How much of the usual speed its driver likes. */
  likes: number;
  /** Its middle, metres east and north, which way it faces, and where on which street it is. */
  x: number;
  y: number;
  dx: number;
  dy: number;
  street: number;
  share: number;
  /** How much of that street a metre ahead is, less than nothing against the order of its points. */
  grade: number;
}
/** A mixer on the road, in the same terms. */
export interface Mixer {
  x: number;
  y: number;
  dx: number;
  dy: number;
  v: number;
  /** Whether it is on a freeway or a ramp, which others only cross above or below. */
  apart: boolean;
  /** Where it goes: places every `LEG` metres, east and north, from `BACK` metres behind its middle on. */
  way: Float32Array;
}
/** How a mixer's way is told: metres from place to place, how far back it begins, and how many places. */
export const [LEG, BACK, PLACES] = [4, 8, 24];

const spot: [x: number, y: number, k: number] = [0, 0, 0];
/** A place so many metres along a course, off to the right by the car's lane. */
function beside(net: Net, c: Course, s: number, lane: number, from: number): typeof spot {
  let k = from;
  const last = c.gone.length - 1;
  while (k > 0 && c.gone[k]! > s) k--;
  while (k < last - 1 && c.gone[k + 1]! <= s) k++;
  const a = k * 2;
  const long = c.gone[k + 1]! - c.gone[k]! || 1;
  const [dx, dy] = [(c.at[a + 2]! - c.at[a]!) / long, (c.at[a + 3]! - c.at[a + 1]!) / long];
  const lanes = LANES[net.kind[c.street[k]!]!]!;
  const off = lanes[Math.min(lanes.length - 1, Math.floor(lane * lanes.length))]!;
  spot[0] = c.at[a]! + dx * (s - c.gone[k]!) + dy * off;
  spot[1] = c.at[a + 1]! + dy * (s - c.gone[k]!) - dx * off;
  spot[2] = k;
  return spot;
}
/** The same with its corners rounded: the mean of places a few metres apart. */
function rounded(net: Net, c: Course, s: number, lane: number, from: number): [number, number, number] {
  let [x, y, k] = [0, 0, from];
  for (const d of [-9, -4.5, 0, 4.5, 9]) {
    const p = beside(net, c, s + d, lane, from);
    x += p[0] / 5;
    y += p[1] / 5;
    if (!d) k = p[2];
  }
  return [x, y, k];
}
function stand(net: Net, car: Car) {
  const [bx, by, k] = rounded(net, car.c, car.s - 1.35, car.lane, car.on);
  const [fx, fy] = rounded(net, car.c, car.s + 1.35, car.lane, k);
  const d = Math.hypot(fx - bx, fy - by) || 1;
  [car.dx, car.dy] = [(fx - bx) / d, (fy - by) / d];
  [car.x, car.y] = [(bx + fx) / 2 + car.px, (by + fy) / 2 + car.py];
  const { gone, street, share, till } = car.c;
  let j = k;
  while (j < gone.length - 2 && gone[j + 1]! <= car.s) j++;
  car.on = j;
  car.street = street[j]!;
  car.grade = (till[j]! - share[j]!) / (gone[j + 1]! - gone[j]! || 1);
  car.share = share[j]! + (till[j]! - share[j]!) * clamp((car.s - gone[j]!) / (gone[j + 1]! - gone[j]! || 1));
}

/** Where a course is crossed, and by what. Freeways and ramps cross over. */
function stopsOf({ net, joints, flow }: Streets, c: Course) {
  const out: NonNullable<Course["stops"]> = [];
  let across = -99;
  const level = (i: number) => flow[i]! & 63;
  for (let k = 1; k < c.gone.length - 1; k++) {
    const [was, next] = [c.street[k - 1]!, c.street[k]!];
    if (was === next || net.kind[was]! % 2 === 0) continue;
    const node = [net.from[was]!, net.to[was]!].find((n) => n === net.from[next] || n === net.to[next]);
    if (node === undefined) continue;
    const mine = Math.max(level(was), level(next));
    let other = 0;
    for (let j = joints.start[node]!; j < joints.start[node + 1]!; j++) {
      const i = joints.list[j]!;
      if (i !== was && i !== next && net.kind[i]! % 2) other = Math.max(other, level(i));
    }
    if (!other) continue;
    // Two roads of some 5,000 vehicles a day and more have a light. Elsewhere the quieter one waits.
    const light = Math.min(mine, other) >= 34;
    if (!light && mine >= other) continue;
    // One junction may be several places a few metres apart. Who is over its line goes all the way across.
    const s = c.gone[k]!;
    if (s - across > 28) out.push({ s, node, light });
    across = s;
  }
  return out;
}

/** The numbers of a course that ends in a dead end, and of one that leads off the map. */
const [ENDS, LEAVES] = [1e9, 2e9];
/** The course that goes on from the end of another: round the corner into one of the streets there, sooner into a busy one. It begins `cut` metres along the old one. */
function onward({ net, joints, flow, all, course, from }: Streets, c: Course, look: number): [Course, cut: number] {
  const n = c.street.length;
  const own = c.street[n - 1]!;
  const [x, y] = [c.at[n * 2]!, c.at[n * 2 + 1]!];
  const near = (a: number) => Math.hypot(net.x[a]! - x, net.y[a]! - y);
  const node = near(net.from[own]!) < near(net.to[own]!) ? net.from[own]! : net.to[own]!;
  const ways: [q: number, many: number][] = [];
  for (let j = joints.start[node]!; j < joints.start[node + 1]!; j++) {
    const i = joints.list[j]!;
    const q = 2 * i + (net.from[i] === node ? 0 : 1);
    // Not against the traffic, and from a freeway only onto another or a ramp.
    if (i === own || net.kind[i] === 4 || flow[i]! >> 6 === (q & 1 ? 1 : 2) || (net.kind[own] === 0 && net.kind[i]! % 2) || (net.kind[own]! % 2 && net.kind[i] === 0)) continue;
    ways.push([q, daily(flow[i]!) || 60]);
  }
  let left = look * ways.reduce((sum, [, many]) => sum + many, 0);
  const q = ways.find(([, many]) => (left -= many) <= 0)?.[0];
  // The last hundred metres of this one, and the first thousand of the next.
  let a = n;
  while (a > 0 && c.gone[n]! - c.gone[a]! < 100) a--;
  const at = [...c.at.subarray(a * 2, n * 2 + 2)];
  const gone = [...c.gone.subarray(a, n + 1)].map((s) => s - c.gone[a]!);
  const [street, share, till] = [[...c.street.subarray(a, n)], [...c.share.subarray(a, n)], [...c.till.subarray(a, n)]];
  const start = gone.at(-1)!;
  if (q !== undefined) {
    const d = course[q]! < 0 ? pieces(net, q) : all[course[q]!]!;
    const b = course[q]! < 0 ? 0 : from[q]!;
    for (let k = b; k < d.gone.length - 1 && d.gone[k]! - d.gone[b]! < 1000; k++) {
      at.push(d.at[k * 2 + 2]!, d.at[k * 2 + 3]!);
      gone.push(start + d.gone[k + 1]! - d.gone[b]!);
      street.push("street" in d ? d.street[k]! : q >> 1);
      share.push(d.share[k]!);
      till.push(d.till[k]!);
    }
  }
  const made: Course = { ...c, at: Float32Array.from(at), gone: Float32Array.from(gone), street: Uint32Array.from(street), share: Float32Array.from(share), till: Float32Array.from(till), long: gone.at(-1)! };
  delete made.stops;
  if (q === undefined) made.id = net.kind[own]! % 2 ? ENDS : LEAVES;
  return [made, c.gone[a]!];
}

const met = { u: 0, off: 0, same: 0, dx: 0, dy: 0, bend: 0 };
/**
 * The place on a mixer's way that is nearest to a spot within 12 m: how many metres on from the mixer's middle, how far to the
 * right of it the spot is, how much the two go the same way, which way the mixer goes there, and how far it turns round there.
 */
function beside_(m: Mixer, x: number, y: number, dx: number, dy: number): typeof met | undefined {
  const w = m.way;
  let best = 144;
  let found = false;
  let at = 0;
  for (let k = 0; k + 3 < w.length; k += 2) {
    const [ex, ey] = [w[k + 2]! - w[k]!, w[k + 3]! - w[k + 1]!];
    const long = Math.hypot(ex, ey) || 1;
    const [ux, uy] = [ex / long, ey / long];
    const [rx, ry] = [x - w[k]!, y - w[k + 1]!];
    const along = rx * ux + ry * uy;
    const t = clamp(along, 0, long);
    const d = (rx - ux * t) ** 2 + (ry - uy * t) ** 2;
    if (d >= best) continue;
    best = d;
    at = k;
    // Past either end of it nothing is beside it.
    found = !(k === 0 && along < 0) && !(k + 5 > w.length && along > long);
    Object.assign(met, { u: (k / 2) * LEG - BACK + t, off: rx * uy - ry * ux, same: dx * ux + dy * uy, dx: ux, dy: uy });
  }
  if (!found) return undefined;
  const [a, b] = [Math.max(0, at - 4), Math.min(w.length - 4, at + 4)];
  const [ax, ay, bx, by] = [w[a + 2]! - w[a]!, w[a + 3]! - w[a + 1]!, w[b + 2]! - w[b]!, w[b + 3]! - w[b + 1]!];
  met.bend = Math.abs(Math.atan2(ax * by - ay * bx, ax * bx + ay * by));
  return met;
}
/** How far along its way a mixer's middle comes before it crosses a car's, and how far the car has to go until there, m. */
function crossing(m: Mixer, car: Car): [its: number, mine: number] | undefined {
  const w = m.way;
  for (let k = 0; k + 3 < w.length; k += 2) {
    const [ex, ey] = [w[k + 2]! - w[k]!, w[k + 3]! - w[k + 1]!];
    const long = Math.hypot(ex, ey) || 1;
    const cross = (car.dx * ey - car.dy * ex) / long;
    if (Math.abs(cross) < 0.25) continue;
    const [rx, ry] = [w[k]! - car.x, w[k + 1]! - car.y];
    const t = (rx * car.dy - ry * car.dx) / cross;
    const mine = (rx * ey - ry * ex) / long / cross;
    if (t >= 0 && t <= long && mine > 0) return [(k / 2) * LEG - BACK + t, mine];
  }
  return undefined;
}
/** Whether one car has the other right in front of it. */
function faces(a: Car, b: Car) {
  const [rx, ry] = [b.x - a.x, b.y - a.y];
  return rx * a.dx + ry * a.dy > 0 && Math.abs(rx * a.dy - ry * a.dx) < 2;
}

export interface Traffic {
  readonly cars: readonly Car[];
  /** How far round the mixer they are now, m: as far as there is room for all. */
  readonly reach: number;
  /**
   * Moves everything on by `dt` seconds of the scene's clock, which then says `second`, round a mixer at a place. `all` are
   * the mixers on the road there. Where the clock has jumped, everybody is where they would be at that time.
   */
  step(dt: number, second: number, x: number, y: number, all: readonly Mixer[]): void;
}
/** Everybody within `far` metres or, where that is more than `room` cars, everybody within less. */
export function traffic(streets: Streets, far: number, room: number): Traffic {
  const { net, hours, peak, flow } = streets;
  const cars: Car[] = [];
  const alive = new Set<string>();
  /** Those that were here and have gone, until the time has passed at which they would have been. */
  const spent = new Set<string>();
  let [last, cx, cy, reach, since] = [NaN, NaN, NaN, far, 0];

  /** How many cars the counts have within so many metres. */
  const expected = (x: number, y: number, second: number, within: number) => {
    let n = 0;
    for (const [id, stretches] of streets.near(x, y, within)) {
      const c = streets.all[id]!;
      for (const [from, to] of stretches) {
        let j = 0;
        for (let a = 0, b = c.gone.length - 1; b - a > 1; ) {
          const m = (a + b) >> 1;
          if (c.gone[m]! <= from) a = j = m;
          else b = m;
        }
        for (; j < c.gone.length - 1 && c.gone[j]! < to; j++) {
          const i = c.street[j]!;
          n += (Math.max(0, Math.min(to, c.gone[j + 1]!) - Math.max(from, c.gone[j]!)) * daily(flow[i]!) * (flow[i]! >> 6 ? 1 : 0.5)) / FAST[net.kind[i]!]!;
        }
      }
    }
    return (n * peak * busy(hours, second)) / 3600;
  };
  /** As far as there is room for everybody. */
  const fit = (x: number, y: number, second: number) => {
    let r = far;
    for (let k = 0; k < 4; k++) {
      const n = expected(x, y, second, r);
      if (n <= room * 0.86) break;
      r = Math.max(110, r * Math.sqrt((room * 0.8) / n));
    }
    return r;
  };

  /** Where the k-th car of a course would be with nobody in its way. */
  const due = (c: Course, k: number, second: number) => (k + 0.8 * chance(c.id, k, 1)) / c.most + c.fast * second;
  const there = (c: Course, k: number, s: number, second: number) => {
    let j = 0;
    for (let a = 0, b = c.gone.length - 1; b - a > 1; ) {
      const m = (a + b) >> 1;
      if (c.gone[m]! <= s) a = j = m;
      else b = m;
    }
    const i = c.street[j]!;
    const here = (daily(flow[i]!) * (flow[i]! >> 6 ? 1 : 0.5) * peak * busy(hours, second)) / (3600 * FAST[net.kind[i]!]!);
    return chance(c.id, k, 2) < here / c.most ? j : -1;
  };
  const free = (car: Car, all: readonly Mixer[]) =>
    cars.every((o) => {
      const [rx, ry] = [o.x - car.x, o.y - car.y];
      return Math.hypot(rx, ry) > 9 + car.v || Math.abs(rx * car.dy - ry * car.dx) > 2 || o.dx * car.dx + o.dy * car.dy < 0.5;
    }) &&
    all.every((m) => Math.hypot(m.x - car.x, m.y - car.y) > 16);
  const laneOf = (car: Car) => {
    const n = LANES[net.kind[car.street]!]!.length;
    return Math.min(n - 1, Math.floor(car.lane * n));
  };

  /** Lets in who comes within reach. On a new start that is everybody, and after that whoever crosses the edge. */
  const enter = (second: number, x: number, y: number, all: readonly Mixer[], anew: boolean) => {
    const came: [number, Car, string][] = [];
    for (const [id, stretches] of streets.near(x, y, reach)) {
      const c = streets.all[id]!;
      for (const [from, to] of stretches) {
        const first = Math.ceil((from - c.fast * second) * c.most - 0.8);
        for (let k = first; due(c, k, second) < to || k / c.most + c.fast * second < to; k++) {
          const s = due(c, k, second);
          if (s < from || s > to || s < 12 || s > c.long - 12) continue;
          const name = `${id} ${k}`;
          if (alive.has(name) || spent.has(name)) continue;
          if (!anew && (s - from > 45 || from < 1) && (to - s > 45 || to > c.long - 1)) continue;
          const on = there(c, k, s, second);
          if (on < 0) continue;
          const car: Car = { c, name, k, lane: chance(id, k, 3), look: chance(id, k, 4), s, v: FAST[net.kind[c.street[on]!]!]!, gain: 0, on, px: 0, py: 0, tx: 0, ty: 0, quick: 1, likes: 0.88 + 0.24 * chance(id, k, 5), x: 0, y: 0, dx: 0, dy: 1, street: 0, share: 0, grade: 0 };
          stand(net, car);
          came.push([Math.hypot(car.x - x, car.y - y), car, name]);
        }
      }
    }
    came.sort((a, b) => a[0] - b[0]);
    for (const [, car, name] of came) {
      if (cars.length >= room) break;
      if (!free(car, all)) continue;
      alive.add(name);
      cars.push(car);
    }
  };

  /** Whether the road that a car is on has green there. A mixer that comes near has it, as an ambulance has. */
  const green = (car: Car, node: number, second: number, all: readonly Mixer[]) => {
    const [nx, ny] = [net.x[node]!, net.y[node]!];
    for (const m of all) {
      const on = m.apart ? undefined : beside_(m, nx, ny, car.dx, car.dy);
      if (!on || on.u < -14 || on.u > Math.max(60, 11 * m.v)) continue;
      const k = Math.round((on.u + BACK) / LEG);
      const [a, b] = [Math.max(0, k - 4), Math.min(PLACES - 2, k + 3)].map((i) => [m.way[i * 2 + 2]! - m.way[i * 2]!, m.way[i * 2 + 3]! - m.way[i * 2 + 1]!]) as [[number, number], [number, number]];
      const turns = (a[0] * b[0] + a[1] * b[1]) / (Math.hypot(...a) * Math.hypot(...b) || 1) < 0.85;
      return turns ? (a[0] * car.dx + a[1] * car.dy) / (Math.hypot(...a) || 1) > 0.7 : Math.abs(on.same) > 0.7;
    }
    const east = Math.abs(car.dx) > Math.abs(car.dy);
    const at = (((second / ROUND + chance(node, 0, 6)) % 1) + 1) % 1;
    return east ? at < GREEN / ROUND : at > 0.5 && at < 0.5 + GREEN / ROUND;
  };

  const move = (dt: number, second: number, all: readonly Mixer[]) => {
    for (const car of cars) {
      const { c } = car;
      const kind = net.kind[car.street]!;
      let wish = FAST[kind]! * car.likes;
      // Slower in a bend.
      const { at, gone } = c;
      for (let k = car.on + 1; k < gone.length - 1 && gone[k]! < car.s + 30; k++) {
        const [ax, ay, bx, by] = [at[k * 2]! - at[k * 2 - 2]!, at[k * 2 + 1]! - at[k * 2 - 1]!, at[k * 2 + 2]! - at[k * 2]!, at[k * 2 + 3]! - at[k * 2 + 1]!];
        const turn = Math.abs(Math.atan2(ax * by - ay * bx, ax * bx + ay * by));
        if (turn > 0.12) wish = Math.min(wish, Math.sqrt(2.2 / (turn / 20)));
      }
      let pull = GO;
      let push = 0;
      /* A mixer keeps to the engine's minute and waits for nobody, so everybody makes way for it. */
      let [chased, waits] = [false, false];
      [car.tx, car.ty, car.quick] = [0, 0, 0.9];
      for (const m of all) {
        if (m.apart !== (kind % 2 === 0) || Math.abs(m.x - car.x) > 130 || Math.abs(m.y - car.y) > 130) continue;
        const on = beside_(m, car.x - car.px, car.y - car.py, car.dx, car.dy);
        if (!on || on.u < -MIXER - CAR - 1.5 || (m.apart && on.same < 0.5)) continue;
        const { u, off, same, bend } = on;
        // Half of both widths and some air, where a car that stands across is as wide as it is long.
        // In a bend its nine metres reach past its way on either side.
        const wide = 1.25 + 0.55 + Math.min(1.5, 1.8 * bend) + 0.9 * Math.abs(same) + CAR * Math.sqrt(Math.max(0, 1 - same * same));
        if (Math.abs(off) > wide) continue;
        const along = same > 0.7;
        if (u < (along ? 25 : 12) + (along ? 5 : 7) * m.v) chased = true;
        if (along) {
          // Drives on ahead of it, and where the mixer would catch up moves over to the curb and waits there.
          wish = Math.max(wish, m.v + Math.max(0, 34 - u) * 0.35);
          if (u > 12 + 3 * Math.max(0, m.v - car.v) || m.v < car.v - 0.5) continue;
          waits = Math.hypot(car.px, car.py) > 1;
        } else if (u > MIXER + CAR + 2.2 * m.v) continue;
        const to = (off > (along ? -0.8 : 0) ? wide : -wide) - off;
        [car.tx, car.ty, car.quick] = [on.dy * to, -on.dx * to, u > 12 ? 2.5 : 6];
      }
      if (chased) pull = 2.6;
      /** What stands or drives so many metres ahead. With a mixer coming people close up. */
      const ahead = (gap: number, v: number) => {
        const want = (chased ? 0.8 : STAND) + Math.max(0, car.v * (chased ? 0.4 : BEHIND) + (car.v * (car.v - v)) / (2 * Math.sqrt(GO * STOP)));
        push = Math.max(push, (want / Math.max(0.4, gap)) ** 2);
      };
      const lane = laneOf(car);
      if (waits) ahead(0.5 + 1.3 * car.v, 0);
      for (const o of cars)
        if (o === car) continue;
        else if (o.c === c) {
          if (o.s > car.s && o.s - car.s < 130 && laneOf(o) === lane) ahead(o.s - car.s - 2 * CAR, o.v);
        } else if (net.kind[o.street]! % 2 === kind % 2) {
          // From another street into this one.
          const [rx, ry] = [o.x - car.x, o.y - car.y];
          const along = rx * car.dx + ry * car.dy;
          const same = o.dx * car.dx + o.dy * car.dy;
          const first = along > 0 || (along === 0 && o.name < car.name);
          if (first && along < 60 && Math.abs(rx * car.dy - ry * car.dx) < (same > 0.5 ? 1.7 : 1.3) && (same > -0.3 || along < 9) && !(same < 0.5 && (chased || (faces(o, car) && o.name > car.name)))) ahead(along - 2 * CAR, Math.max(0, o.v * same));
          // Across its way, as on a turn to the left.
          const cross = car.dx * o.dy - car.dy * o.dx;
          if (chased || kind % 2 === 0 || Math.abs(cross) < 0.3 || Math.hypot(rx, ry) > 30) continue;
          const [mine, its] = [(rx * o.dy - ry * o.dx) / cross, (rx * car.dy - ry * car.dx) / cross];
          if (mine < 3 || mine > 26 || its < -4.5 || its > 26 || o.v < 0.5) continue;
          const [when, its_] = [mine / Math.max(car.v, 2), Math.max(0, its) / Math.max(o.v, 2)];
          if (Math.abs(when - its_) < 1.8 && (when > its_ + 0.2 || (when > its_ - 0.2 && o.name < car.name))) ahead(mine - 2 - CAR, 0);
        }
      for (const m of all) {
        const [rx, ry] = [m.x - car.x, m.y - car.y];
        if (Math.hypot(rx, ry) > 130) continue;
        const along = rx * car.dx + ry * car.dy;
        const same = m.dx * car.dx + m.dy * car.dy;
        // One that is changing over into this lane counts from now on.
        const now = rx * car.dy - ry * car.dx;
        const soon = now + (m.dx * car.dy - m.dy * car.dx) * m.v * 1.6;
        const side = same > 0.7 ? Math.min(Math.abs(now), now * soon < 0 ? 0 : Math.abs(soon)) : Math.abs(now);
        if (side < 2.5 && along > 0 && same > 0.5) ahead(along - MIXER - CAR, Math.max(0, m.v * same));
        if (m.apart || kind % 2 === 0) continue;
        // Whose ways cross: where, and who is there first.
        const at_ = crossing(m, car);
        if (at_ && at_[0] > -MIXER - 2 && at_[1] > 3.6 && at_[1] < 70 && at_[0] / Math.max(m.v, 1) < at_[1] / Math.max(car.v, 2) + 3) ahead(Math.max(0.3, at_[1] - 4 - CAR), 0);
      }
      if (c.id === ENDS) ahead(c.long - 9 - car.s, 0);
      c.stops ??= stopsOf(streets, c);
      for (const { s, node, light } of c.stops) {
        const to = s - 10.5 - CAR - car.s;
        // Who is over the line goes on, and so does who can't stop any more.
        if (to < -1 || to > 90 || (car.v * car.v) / 9 > to + 1.5) continue;
        const [nx, ny] = [net.x[node]!, net.y[node]!];
        if (light) {
          const full = () => !all.some((m) => Math.hypot(nx - m.x, ny - m.y) < 110) && cars.some((o) => o.c !== c && Math.hypot(nx - o.x, ny - o.y) < 9 && Math.abs(o.dx * car.dx + o.dy * car.dy) < 0.7);
          if (!green(car, node, second, all) || full()) ahead(Math.max(0.4, to), 0);
          continue;
        }
        if (chased) continue;
        const taken = cars.some((o) => {
          if (o.c === c) return false;
          const d = (nx - o.x) * o.dx + (ny - o.y) * o.dy;
          return d > -7 && d < 9 + 4 * o.v && Math.abs((nx - o.x) * o.dy - (ny - o.y) * o.dx) < 9 && Math.abs(o.dx * car.dx + o.dy * car.dy) < 0.8 && (o.v > 1.5 || d < 8);
        });
        if (taken) ahead(Math.max(0.4, to), 0);
        else if (to < 30) wish = Math.min(wish, 6);
      }
      car.gain = Math.max(-7.5, pull * (1 - (car.v / Math.max(wish, 1)) ** 4 - push));
    }
    for (let i = cars.length - 1; i >= 0; i--) {
      const car = cars[i]!;
      const was = car.v;
      car.v = Math.max(0, was + car.gain * dt);
      car.s += ((was + car.v) / 2) * dt;
      if (car.c.id < ENDS && car.s > car.c.long - 60) {
        const [next, cut] = onward(streets, car.c, chance(car.k, Math.round(car.c.long), 7));
        car.c = next;
        car.s -= cut;
        car.on = 0;
      }
      const [ex, ey] = [car.tx - car.px, car.ty - car.py];
      const part = Math.min(1, (car.quick * dt) / (Math.hypot(ex, ey) || 1));
      [car.px, car.py] = [car.px + ex * part, car.py + ey * part];
      stand(net, car);
      if (Math.hypot(car.x - cx, car.y - cy) < reach + 70 && (car.c.id !== LEAVES || car.s < car.c.long - 10)) continue;
      alive.delete(car.name);
      spent.add(car.name);
      cars.splice(i, 1);
    }
  };

  return {
    cars,
    get reach() {
      return reach;
    },
    step(dt, second, x, y, all) {
      const anew = !(Math.abs(second - last - dt) < 2 && Math.hypot(x - cx, y - cy) < 120);
      [last, cx, cy] = [second, x, y];
      if (anew) {
        cars.length = 0;
        alive.clear();
        spent.clear();
      }
      if (anew || (since += dt) > 4) {
        since = 0;
        const r = fit(x, y, second);
        // It closes in and opens up by small steps, so that nobody comes or goes in the middle of the picture.
        reach = anew ? r : clamp(r, reach - 25, reach + 25);
      }
      enter(second, x, y, all, anew);
      if (spent.size > 400) spent.clear();
      const n = Math.max(1, Math.ceil(dt / 0.12));
      if (dt > 0 && !anew) for (let k = 0; k < n; k++) move(dt / n, second - dt + ((k + 1) * dt) / n, all);
    },
  };
}
