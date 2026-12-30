/**
 * What moves on the Smithfield Street Bridge: two mixers on their springs, and the three trusses under them, each its own
 * simulation. The wheels of the trucks press on the trusses with the loads that the trucks' simulation gives, so a bounce
 * of the truck shakes the bridge. The way they go is ours: up Carson Street, right onto the bridge, over it and away into
 * Smithfield Street, or the other way round. Places are in the bridge's own frame: x north along it, z upstream.
 */
import { AGITATING, load, MPH } from "../../machines/mixer";
import { RATE, SECONDS, type Lane, type Now } from "../../machines/crossing";
import type { Hero } from "../../models/bridge-hero";
import { arrays, bending } from "../../models/bridge-plane";
import { REACH, SPAN } from "../../models/bridge-smithfield";
import { MIXER } from "../../models/mixer-size";
import { away, axlesOf, DAMPING, type Axle, type TruckDrive } from "../physics";
import { riding, type Riding } from "./mixer-live";
import { clamp, mix, smooth } from "./stage";

/** Carson Street's middle, the corner a truck turns there, and where the houses of Smithfield Street hide it. */
const [CARSON, CORNER, GONE] = [-339.5, 12, 345];
/** Where the approach ends and the lanes of the street begin. */
const STREET = [264, 306] as const;
/**
 * How hard a loaded truck lets a bend push it aside, brakes for it and pulls away from it, m/s². Assumptions. The first is less
 * than half of what tips the truck of truck.rs with 10 yards aboard, and takes it round the corner at 3.8 m/s.
 */
const [ASIDE, BRAKE, PULL] = [1.2, 0.9, 0.7];
/** Where a truck may come and go when that place is out of the picture. */
const NEAR = SPAN + 70;
/** Steer axle to the middle of the tandem. */
const BASE = MIXER.steerZ - (MIXER.driveZ[0] + MIXER.driveZ[1]) / 2;
/** Stress that shows in full color, Pa: some 9 ksi. */
const FULL = 60e6;
/** ISO 8608: class B, a city street in fair shape. */
const STREETS = 64;
const EASE = 1.4;
/** Seconds of the crossing that lead up to a moment which is shown standing still, so that the panel has a curve to draw. */
const RUNUP = 4;

interface Place {
  x: number;
  z: number;
  /** The way it faces, radians from +z towards +x, and the turn of its path to the left, 1/m. */
  yaw: number;
  bend: number;
}
/** A path a truck follows, by the metres it has gone. */
interface Route {
  long: number;
  /** Writes down where it is after s metres. */
  at(s: number, into: Place): void;
  /** Metres gone where it first comes past x on its way along the bridge. */
  to(x: number): number;
  /** Fastest it may go there, m/s. */
  pace(s: number, wish: number): number;
}
const STEP = 0.5;
/** `turned` is how far along it a truck to the north has the corner behind it. */
function route(points: [x: number, z: number][], north: boolean, turned = 0): Route {
  // Spread evenly, with the bend taken over some metres, as a steering wheel does.
  const far = [0];
  for (let i = 1; i < points.length; i++) far.push(far[i - 1]! + Math.hypot(points[i]![0] - points[i - 1]![0], points[i]![1] - points[i - 1]![1]));
  const long = far.at(-1)!;
  const n = Math.floor(long / STEP);
  const even: [number, number][] = [];
  for (let i = 0, k = 1; i <= n; i++) {
    while (k < far.length - 1 && far[k]! < i * STEP) k++;
    const t = (i * STEP - far[k - 1]!) / (far[k]! - far[k - 1]! || 1);
    even.push([mix(points[k - 1]![0], points[k]![0], t), mix(points[k - 1]![1], points[k]![1], t)]);
  }
  const yaw = even.map((_, i) => {
    const [a, b] = [even[Math.max(0, i - 4)]!, even[Math.min(n, i + 4)]!];
    return Math.atan2(b[0] - a[0], b[1] - a[1]);
  });
  for (let i = 1; i <= n; i++) yaw[i]! -= 2 * Math.PI * Math.round((yaw[i]! - yaw[i - 1]!) / (2 * Math.PI));
  const bend = yaw.map((_, i) => (yaw[Math.min(n, i + 5)]! - yaw[Math.max(0, i - 5)]!) / (10 * STEP));
  // As fast as the bends allow, with room to brake before each and to pull away after it.
  const fast = bend.map((b) => Math.sqrt(ASIDE / Math.max(Math.abs(b), 1e-4)));
  for (let i = 1; i <= n; i++) fast[i] = Math.min(fast[i]!, Math.sqrt(fast[i - 1]! ** 2 + 2 * PULL * STEP));
  for (let i = n - 1; i >= 0; i--) fast[i] = Math.min(fast[i]!, Math.sqrt(fast[i + 1]! ** 2 + 2 * BRAKE * STEP));
  const between = (s: number) => {
    const u = clamp(s / STEP, 0, n - 0.001);
    return [Math.floor(u), u % 1] as const;
  };
  return {
    long,
    at(s, into) {
      const [i, t] = between(s);
      into.x = mix(even[i]![0], even[i + 1]![0], t);
      into.z = mix(even[i]![1], even[i + 1]![1], t);
      into.yaw = mix(yaw[i]!, yaw[i + 1]!, t);
      into.bend = mix(bend[i]!, bend[i + 1]!, t);
    },
    to(x) {
      const i = north ? even.findIndex((p, k) => k * STEP > turned && p[0] >= x) : even.findIndex((p) => p[0] <= x);
      return i < 0 ? long : i * STEP;
    },
    pace(s, wish) {
      const [i, t] = between(s);
      return Math.min(wish, mix(fast[i]!, fast[i + 1]!, t));
    },
  };
}
/** Round a corner to the right, from one angle to another about a middle. */
const arc = (x: number, z: number, from: number, to: number) =>
  Array.from({ length: 25 }, (_, i): [number, number] => {
    const a = mix(from, to, i / 24);
    return [x + CORNER * Math.cos(a), z + CORNER * Math.sin(a)];
  });
/** Over to the street's own lane. */
const shift = (z0: number, z1: number) => Array.from({ length: 25 }, (_, i): [number, number] => [mix(STREET[0], STREET[1], i / 24), mix(z0, z1, smooth(i / 24))]);
const TURN = (Math.PI / 2) * CORNER;
const LEAD = 48;
/** From Carson Street, up the bridge in a lane, and out of sight between the houses. */
const northbound = (z: number) => route([[CARSON, z + CORNER + LEAD], ...arc(CARSON + CORNER, z + CORNER, Math.PI, Math.PI * 1.5), ...shift(z, 1.7), [GONE, 1.7]], true, LEAD + TURN);
const southbound = (z: number) => route([[GONE, -3.7], ...shift(z, -3.7).reverse(), ...arc(CARSON + CORNER, z - CORNER, Math.PI / 2, Math.PI), [CARSON, z - CORNER - LEAD]], false);

export interface Runner {
  ride: Riding;
  north: boolean;
  /** Out where it can be seen. */
  on: boolean;
  /** Metres gone along its route. */
  s: number;
  route: Route;
  place: Place;
  /** Angle of its front wheels, radians to the left. */
  steer: number;
}
export interface Wish {
  yards: number;
  mph: number;
  lane: Lane;
  two: boolean;
}
export interface Crossing {
  /** Northbound and southbound. */
  trucks: readonly [Runner, Runner];
  /** For `hero.set`: how far the trucks have moved each node up, and the stress in each member from -1, pushed, to 1. */
  move: Float32Array[];
  load: Float32Array[];
  /** For the gauges. */
  now(): Now | undefined;
  wish(w: Wish): void;
  /** Puts the trucks where a scene opens well, or where they come past x once the trusses bear them. */
  open(x?: number): void;
  /** Has the other truck come up to the bridge now, for when nobody can see where it comes from. */
  call(t: Runner): void;
  step(seconds: number): void;
  run(on: boolean): void;
}

/** `seen` tells whether a truck at a place would show in the picture. None comes or goes where it would. */
export function crossing(hero: Hero, seen: (x: number, z: number) => boolean): Crossing {
  const { planes, roadway } = hero;
  // The one-way roadway's two lanes, and the northbound side of the two-way one.
  const lanes: Record<Lane, number> = { right: roadway.lanes[3]!, left: roadway.lanes[2]!, old: roadway.lanes[1]! };
  const back = southbound(roadway.lanes[0]!);
  let want: Wish = { yards: 10, mph: 25, lane: "right", two: false };
  const start = (route: Route, north: boolean): Runner => ({ ride: riding(), north, on: false, s: 0, route, place: { x: 0, z: 0, yaw: 0, bend: 0 }, steer: 0 });
  const trucks = [start(northbound(lanes.right), true), start(back, false)] as const;
  const orders: TruckDrive[] = trucks.map(() => ({ speed: 0, steer: 0, braking: 0.4, load: 0, loadX: 0, lift: 0 }));
  /** `far` is how many metres the truck has come since its last order. It brakes by them, since frames may come late. */
  const order = (i: number, seconds = Infinity, far = Infinity) => {
    const t = trucks[i]!;
    const o = orders[i]!;
    t.route.at(t.s, t.place);
    t.steer = Math.atan(BASE * t.place.bend);
    // A driver who is asked for another speed gets there as a loaded truck does.
    const goal = t.route.pace(t.s, want.mph * MPH);
    o.speed = t.on ? clamp(goal, Math.sqrt(Math.max(0, o.speed ** 2 - 6 * BRAKE * far)), o.speed + PULL * seconds) : goal;
    o.steer = t.steer;
    o.load = load(want.yards);
    // Drivers lift the third axle when there is little to carry.
    o.lift = want.yards > 3 ? 0 : 1;
    return o;
  };
  trucks.forEach((t, i) => t.ride.onto({ roughness: STREETS, seed: 11 + i }, order(i)));

  const sims = planes.map((p) => away("bridge", { plane: arrays(p), damping: DAMPING.steel }, { axles: [] }));
  const move = planes.map((p) => new Float32Array(p.nodes.length));
  const loads = planes.map((p) => new Float32Array(p.members.length));
  /** The deck's nodes on either side of the middle of each span. */
  const mids = [-1, 1].map((side) => {
    const deck = planes[0]!.deck;
    const k = deck.findIndex((i) => planes[0]!.nodes[i]![0] > (side * SPAN) / 2);
    return [deck[k - 1]!, deck[k]!] as const;
  });
  let [sag, weight, owed, told, live]: [number, number, number, number, boolean] = [0, 0, 0, 0, false];
  /** Seconds since an opening. The trucks then come to bear within EASE, or the bridge would ring as if they had been dropped on it. */
  let since = 0;
  const worst = { member: -1, plane: 0, stress: 0, live: 0 };
  let hertz = 0;
  const past: number[] = [];

  /** Seconds from here to there along a route. */
  const takes = (t: Runner, from: number, to: number) => {
    let sum = 0;
    for (let s = from; s < to; s += 6) sum += Math.min(6, to - s) / t.route.pace(s, want.mph * MPH);
    return sum;
  };
  /** Where a truck setting out now is to meet the other one: over the river, or just off the trusses. */
  const meeting = (t: Runner) => (t.north ? -1 : 1) * (want.two ? SPAN / 2 : SPAN + 16);
  const near = (t: Runner) => (t.north ? -NEAR : NEAR);
  const send = () => {
    for (let i = 0; i < 2; i++) {
      const t = trucks[i]!;
      const other = trucks[1 - i]!;
      if (t.on) {
        // It has crossed, and is at the end of its way or out of the picture.
        if (t.s < t.route.long - 1 && ((t.north ? t.place.x : -t.place.x) < NEAR || seen(t.place.x, t.place.z))) continue;
        t.on = false;
        t.s = t.route.to(near(t));
        t.route.at(t.s, t.place);
      }
      const from = seen(t.place.x, t.place.z) ? 0 : t.s;
      const x = meeting(t);
      const its = other.route.to(x);
      if (!other.on ? i > 0 : other.s < its && takes(other, other.s, its) > takes(t, from, t.route.to(x))) continue;
      t.s = from;
      // It sets out at the speed for this place, not at the one it had where it was last.
      order(i);
      t.on = true;
    }
  };

  /** Tells every truss where the wheels are and how hard they press, as often as the trucks report. Between, it rolls them on. */
  const press = () => {
    weight = 0;
    const axles = planes.map((): Axle[] => []);
    const bear = smooth(clamp(since / EASE));
    for (const t of trucks) {
      const g = t.ride.now;
      if (!t.on || !g || Math.abs(t.place.x) > REACH) continue;
      hero.share(t.place.z).forEach((share, p) => {
        if (!share) return;
        const own = axlesOf(g, t.place.x, t.north ? 1 : -1, share * bear).filter((a) => a.load > 0);
        axles[p]!.push(...own);
        for (const a of own) if (Math.abs(a.x) <= SPAN) weight += a.load;
      });
    }
    sims.forEach((sim, p) => sim?.steer({ axles: axles[p]! }));
  };
  const most = { member: -1, plane: 0, stress: 0, live: 0 };
  const answer = () => {
    most.stress = 0;
    let deep = -Infinity;
    for (let p = 0; p < sims.length; p++) {
      const a = sims[p]?.read();
      if (!a) return;
      const { members } = planes[p]!;
      const up = move[p]!;
      for (let i = 0; i < up.length; i++) up[i] = a.moves[3 * i + 1]!;
      for (let e = 0; e < members.length; e++) {
        const { area } = members[e]!;
        const own = a.forces[3 * e]! / area;
        const stress = a.settled.forces[3 * e]! / area + own;
        loads[p]![e] = clamp(stress / FULL, -1, 1);
        if (worst.member === e && worst.plane === p) {
          worst.stress = stress;
          worst.live = own;
        }
        if (Math.abs(stress) <= Math.abs(most.stress)) continue;
        most.member = e;
        most.plane = p;
        most.stress = stress;
        most.live = own;
      }
      for (const [i, j] of mids) deep = Math.max(deep, -(up[i]! + up[j]!) / 2);
      hertz ||= bending(planes[p]!, a.settled.moves, a.hertz);
    }
    live = true;
    sag = deep;
    // It changes its mind only for a clear winner, or two like members would trade places in every picture.
    if (Math.abs(most.stress) > Math.abs(worst.stress) * 1.004) Object.assign(worst, most);
  };

  return {
    trucks,
    move,
    load: loads,
    now: () => (since > EASE && worst.member >= 0 ? { sag, past: [...past], worst: { ...worst }, hertz, weight } : undefined),
    wish(w) {
      if (w.lane !== want.lane) trucks[0].route = northbound(lanes[w.lane]);
      want = { ...w };
    },
    open(x) {
      const [a, b] = trucks;
      since = 0;
      past.length = 0;
      // Both trucks have as far to go to that moment, so neither may set out from beyond the bridge's end.
      const ahead = x === undefined ? want.mph * MPH * 6 : Math.min(want.mph * MPH * (EASE * 1.5 + RUNUP), x + SPAN + 8);
      const meet = x ?? SPAN / 2;
      const put = (t: Runner, from: number) => {
        [t.on, t.s] = [true, t.route.to(from)];
        order(trucks.indexOf(t));
      };
      if (!sims[0]) return put(a, SPAN / 2);
      put(a, want.two || x !== undefined ? Math.max(-SPAN - 8, meet - ahead) : -SPAN - 8);
      if (want.two) return put(b, Math.min(SPAN + 60, meet + ahead));
      b.on = false;
      b.s = b.route.to(near(b));
    },
    call(t) {
      const s = t.route.to(t.north ? -SPAN - 45 : SPAN + 45);
      if (t.on && t.s > s && !gone(t)) return;
      t.on = false;
      t.s = s;
      order(trucks.indexOf(t));
      t.on = true;
    },
    step(seconds) {
      if (live) since += seconds;
      const due = (told += seconds) > 1 / 32;
      for (let i = 0; i < 2; i++) {
        const t = trucks[i]!;
        const before: number = t.ride.went;
        t.ride.step(seconds);
        const far = t.ride.went - before;
        if (t.on) t.s = Math.min(t.route.long, t.s + far);
        const o = order(i, seconds, far);
        if (due) t.ride.steer(o);
      }
      if (sims[0]) send();
      if (due) {
        told = 0;
        press();
      }
      answer();
      if (since < EASE * 1.5) return;
      owed += seconds;
      for (; owed > 1 / RATE; owed -= 1 / RATE) {
        past.push(sag);
        if (past.length > RATE * SECONDS) past.shift();
      }
    },
    run(on) {
      for (const t of trucks) t.ride.run(on);
      for (const sim of sims) sim?.run(on);
    },
  };
}
/** It has left the trusses, or is not on its way. */
export const gone = (t: Runner) => !t.on || (t.north ? t.place.x : -t.place.x) > SPAN + 14;
/** Turns of a drum that keeps its load stirred, radians a second. */
export const STIR = (AGITATING * Math.PI) / 30;
