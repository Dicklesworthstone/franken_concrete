/**
 * Where each truck of the opening scene stands at a given minute. The roads are laid out here; every time comes from the
 * engine. A truck loads under the plant, drives to its job, backs up to it if that is how the job takes concrete, pours,
 * washes out and comes home. One that the engine holds goes to the lay-by with its drum full and never takes the road.
 *
 * A path is that of the middle of the driven tandem, which cannot slip sideways: the truck points along it, and the front
 * wheels stand at the angle its curve asks for. Metres; the plant's own frame, x to the left of a truck that leaves it.
 */
import type { Site, Trip } from "../scenarios/day";
import { PLACES } from "../models/jobsite";
import { MIXER } from "../models/mixer-size";
import { frontFor, LANE } from "../models/warehouse";

type XZ = readonly [x: number, z: number];
/** A corner of a path, and the radius it is taken at. */
type Way = readonly [x: number, z: number, radius?: number];

/** The tandem's middle, from the truck's origin along the truck, and from there to the steered axle. */
export const TANDEM = (MIXER.driveZ[0] + MIXER.driveZ[1]) / 2;
/** From the tandem's middle to the steered axle. */
export const BASE = MIXER.steerZ - TANDEM;

const clamp = (v: number, lo = 0, hi = 1) => Math.min(hi, Math.max(lo, v));

/* ---------- Paths ---------- */

const STEP = 0.5;
/** Points every half metre along straight lines and arcs, with the turn-in and turn-out of a real driver at each arc. */
class Leg {
  readonly long: number;
  private readonly at: XZ[] = [];
  constructor(ways: readonly Way[]) {
    const raw: [number, number][] = [];
    let from: XZ = [ways[0]![0], ways[0]![1]];
    const line = (to: XZ) => {
      const n = Math.max(1, Math.round(Math.hypot(to[0] - from[0], to[1] - from[1]) / STEP));
      for (let i = 0; i < n; i++) raw.push([from[0] + ((to[0] - from[0]) * i) / n, from[1] + ((to[1] - from[1]) * i) / n]);
      from = to;
    };
    for (let i = 1; i < ways.length; i++) {
      const [x, z, r] = ways[i]!;
      const next = ways[i + 1];
      if (!next || !r) {
        line([x, z]);
        continue;
      }
      const [ax, az] = unit(from, [x, z]);
      const [bx, bz] = unit([x, z], next);
      const side = Math.sign(ax * bz - az * bx);
      const angle = Math.acos(clamp(ax * bx + az * bz, -1, 1));
      const cut = r * Math.tan(angle / 2);
      line([x - ax * cut, z - az * cut]);
      const [cx, cz] = [from[0] - az * r * side, from[1] + ax * r * side];
      const n = Math.max(2, Math.round((r * angle) / STEP));
      const start = Math.atan2(from[1] - cz, from[0] - cx);
      for (let k = 0; k < n; k++) raw.push([cx + r * Math.cos(start + (side * angle * k) / n), cz + r * Math.sin(start + (side * angle * k) / n)]);
      from = [x + bx * cut, z + bz * cut];
    }
    raw.push([from[0], from[1]]);
    // An average over the 4 m on either side spreads each change of curvature, as winding the wheel does.
    const reach = Math.round(4 / STEP);
    const get = (i: number): XZ => {
      const n = raw.length - 1;
      if (i < 0) return [2 * raw[0]![0] - raw[Math.min(n, -i)]![0], 2 * raw[0]![1] - raw[Math.min(n, -i)]![1]];
      if (i > n) return [2 * raw[n]![0] - raw[Math.max(0, 2 * n - i)]![0], 2 * raw[n]![1] - raw[Math.max(0, 2 * n - i)]![1]];
      return raw[i]!;
    };
    const smooth = raw.map((_, i) => {
      let [x, z] = [0, 0];
      for (let k = -reach; k <= reach; k++) {
        const p = get(i + k);
        [x, z] = [x + p[0], z + p[1]];
      }
      return [x / (2 * reach + 1), z / (2 * reach + 1)] as XZ;
    });
    // Even steps again, so that a distance is a place in the list.
    let [run, want] = [0, 0];
    for (let i = 1; i < smooth.length; i++) {
      const [a, b] = [smooth[i - 1]!, smooth[i]!];
      const d = Math.hypot(b[0] - a[0], b[1] - a[1]);
      while (want <= run + d) {
        const k = d ? (want - run) / d : 0;
        this.at.push([a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]);
        want += STEP;
      }
      run += d;
    }
    this.at.push(smooth[smooth.length - 1]!);
    this.long = run;
  }
  point(s: number): XZ {
    const u = clamp(s / STEP, 0, this.at.length - 1);
    const i = Math.min(this.at.length - 2, Math.floor(u));
    const [a, b] = [this.at[i]!, this.at[i + 1]!];
    return [a[0] + (b[0] - a[0]) * (u - i), a[1] + (b[1] - a[1]) * (u - i)];
  }
  /** Which way it runs, from +z towards +x. */
  course(s: number): number {
    const [a, b] = [this.point(clamp(s - 0.6, 0, this.long - 1.2)), this.point(clamp(s + 0.6, 1.2, this.long))];
    return Math.atan2(b[0] - a[0], b[1] - a[1]);
  }
  /** Every point, for drawing the wear on the ground. */
  get points(): readonly XZ[] {
    return this.at;
  }
}
const unit = (a: XZ | Way, b: XZ | Way): XZ => {
  const [x, z] = [b[0] - a[0], b[1] - a[1]];
  const l = Math.hypot(x, z) || 1;
  return [x / l, z / l];
};
const around = (a: number) => a - 2 * Math.PI * Math.round(a / (2 * Math.PI));

/** Legs driven one after the other, forwards or backwards. Distances run on through all of them. */
export class Route {
  readonly long: number;
  private readonly legs: { leg: Leg; back: boolean; from: number }[] = [];
  constructor(...parts: { ways: readonly Way[]; back?: boolean }[]) {
    let from = 0;
    for (const p of parts) {
      const leg = new Leg(p.ways);
      this.legs.push({ leg, back: !!p.back, from });
      from += leg.long;
    }
    this.long = from;
  }
  /** Where a leg starts. */
  starts(i: number): number {
    return this.legs[i]?.from ?? this.long;
  }
  at(s: number): Pose {
    const d = clamp(s, 0, this.long);
    const part = this.legs.findLast((l) => d >= l.from && (d > l.from || l === this.legs[0])) ?? this.legs[0]!;
    const { leg, back } = part;
    const u = d - part.from;
    const [x, z] = leg.point(u);
    const heading = around(leg.course(u) + (back ? Math.PI : 0));
    const [a, b] = [clamp(u - 1, 0, leg.long - 2), clamp(u + 1, 2, leg.long)];
    const bend = (around(leg.course(b) - leg.course(a)) / (b - a)) * (back ? -1 : 1);
    return { x: x - Math.sin(heading) * TANDEM, z: z - Math.cos(heading) * TANDEM, heading, steer: Math.atan(BASE * bend), back };
  }
  get points(): XZ[] {
    return this.legs.flatMap((l) => l.leg.points);
  }
}
/** Where a truck's origin stands, which way it points from +z towards +x, its front wheels, and whether it is in reverse. */
export interface Pose {
  x: number;
  z: number;
  heading: number;
  steer: number;
  back: boolean;
}

/* ---------- The lay of the land ---------- */

/** Middle of the public road, which runs along x, and of its two lanes: trucks keep right. */
export const ROAD = { z: 46, east: 47.8, west: 44.2, wide: 8.4 } as const;
/** The gate trucks come home by, and the four lanes they park in, nose to the loop behind the plant. */
export const GATE = 28;
export const BAYS = [22, 26, 30, 34] as const;
const BAY_Z = -2;
/** The tandem under the plant, with the truck's hopper at the origin of the plant. */
const HOPPER: XZ = [0, 4.75 + TANDEM];
const LOOP = -24;
/** Lay-by beside the road, filled from its far end. */
const PADS = [-42, -29, -16] as const;
const PAD_Z = 31;

/** Middle of the footing's pit. Its open side faces +x, so the model is turned half round. */
export const FOOTING_AT = { x: -11.75, z: 71.8, yaw: Math.PI } as const;
/**
 * The warehouse: where the strip that is being poured starts and its middle, and the lane beside it. The strip runs from
 * the road towards -z, and the truck creeps along with its chute over the front of the concrete.
 */
export const FLOOR = { strip: 113.75, from: 24, lane: 113.75 - LANE } as const;
/** Metres of strip that a cubic yard fills. */
export const PER_YARD = frontFor(0.764555);
/** The chute's post stands this far behind the truck's origin. */
const POST = 5.06;

/** Where the jobsite's model stands. Its street runs along x, and trucks back up to the pump along that street, towards -x. */
export const TOWER_AT = { x: -112, z: -50 } as const;
/** The road up to it. */
const SPUR = -79;

const home = (bay: number): Way[] => [[GATE, 20, 20], [BAYS[bay]!, 6, 20], [BAYS[bay]!, BAY_Z]];

const memo = new Map<string, unknown>();
const once = <T>(key: string, make: () => T): T => (memo.has(key) ? memo.get(key) : (memo.set(key, make()), memo.get(key))) as T;

/** One truck and a gap, in metres. */
export const LENGTH = 13;

/** From its bay round behind the plant and down under it. */
const toHopper = (bay: number) => once(`load ${bay}`, () => new Route({ ways: [[BAYS[bay]!, BAY_Z], [BAYS[bay]!, LOOP, 10.9], [0, LOOP, 10.9], HOPPER] }));

interface Errand {
  out: Route;
  back: Route;
  /** Where on `out` a truck waits while another is pouring. */
  wait: number;
  /** How far down `back` it washes out, clear of the next truck's way in. */
  wash: number;
}
/** To a job and home again. `along` is how far the strip of the warehouse floor has got. */
function way(site: Site, bay: number, along = 0): Errand {
  return once(`${site} ${bay} ${along.toFixed(2)}`, () => {
    if (site === "footing") {
      const stop: XZ = [FOOTING_AT.x + 9.75, FOOTING_AT.z + 2.2];
      const out = new Route({ ways: [HOPPER, [0, 34, 40], [6, 52, 40], [6, stop[1], 9.5], [17, stop[1]]] }, { ways: [[17, stop[1]], stop], back: true });
      return { out, wait: out.starts(1) - 34, wash: LENGTH, back: new Route({ ways: [stop, [GATE, stop[1], 11], ...home(bay)] }) };
    }
    if (site === "slab") {
      const z = FLOOR.from - along - POST - TANDEM;
      const [lane, turn, out] = [FLOOR.lane, FLOOR.lane + 18, new Route({ ways: [HOPPER, [0, ROAD.east, 13], [FLOOR.lane, ROAD.east, 13], [FLOOR.lane, z]] })];
      return { out, wait: out.long - 14, wash: LENGTH, back: new Route({ ways: [[lane, z], [lane, -30, 8.9], [turn, -30, 8.9], [turn, ROAD.west, 13], [GATE, ROAD.west, 11], ...home(bay)] }) };
    }
    const street = TOWER_AT.z + PLACES.truck.z;
    const stop: XZ = [TOWER_AT.x + PLACES.truck.x + TANDEM, street];
    // It drives past the end of the street, stops, and backs round the corner and up to the pump.
    const past: XZ = [SPUR, street - 17];
    const out = new Route({ ways: [HOPPER, [0, ROAD.west, 13], [SPUR, ROAD.west, 13], past] }, { ways: [past, [SPUR, street, 9.5], stop], back: true });
    return { out, wait: out.starts(1) - 34, wash: 52, back: new Route({ ways: [stop, [SPUR - 3.6, street, 9.5], [SPUR - 3.6, ROAD.east, 13], [GATE, ROAD.east, 13], ...home(bay)] }) };
  });
}
const toPad = (pad: number, bay: number) =>
  once(`pad ${pad} ${bay}`, () => {
    const x = PADS[Math.min(pad, PADS.length - 1)]!;
    return {
      out: new Route({ ways: [HOPPER, [0, PAD_Z, 10], [x, PAD_Z]] }),
      back: new Route({ ways: [[x, PAD_Z], [-66, PAD_Z, 8.2], [-66, ROAD.east, 8.2], [GATE, ROAD.east, 13], ...home(bay)] }),
    };
  });
/** The ground every truck wears down off the public road, as lines to draw. */
export const worn = (): { yard: readonly XZ[][]; sites: readonly XZ[][] } => ({
  yard: [0, 1, 2, 3].map((i) => toHopper(i).points).concat([0, 1, 2].map((i) => toPad(i, 0).out.points), [0, 1, 2, 3].map((i) => toPad(0, i).back.points)),
  sites: (["tower", "footing", "slab"] as const).flatMap((s) => [way(s, 0).out.points, way(s, 0).back.points]),
});

/* ---------- Who is where ---------- */

export interface Place extends Pose {
  /** What the truck is about, for the camera and the labels. */
  doing: "parked" | "queue" | "loading" | "driving" | "waiting" | "pouring" | "washing" | "home" | "held";
  /** Concrete aboard, cubic yards, and turns of the drum a minute, negative while it discharges. */
  yards: number;
  rpm: number;
  note: string;
  /** Share of the way driven, and minutes since the load was batched. */
  trip?: Trip;
}
/** Minutes a truck needs from its bay to the plant, to move up one length, and to back in once the truck before it is off. */
const APPROACH = 7;
const MOVE_UP = 1.8;
const BACK_IN = 2.5;
/** Minutes after its last concrete that a truck is out of the next one's way. */
const OFF = 1.5;
/** Drum speeds: mixing while it loads, turning over on the road, and pouring. */
const RPM = { load: 14, road: 3, hold: 2, pour: -7, wash: 10 };

/** Distance gone, 0 to 1, by a driver who speeds up over the first quarter of the time and slows down over the last. */
const drive = (x: number) => {
  const [t, r] = [clamp(x), 0.25];
  const v = 1 / (1 - r);
  return t < r ? (v * t * t) / (2 * r) : t > 1 - r ? 1 - (v * (1 - t) ** 2) / (2 * r) : v * (t - r / 2);
};
const why: Record<string, string> = { "FCONC-REF-103": "held: too heavy", "FCONC-REF-104": "held: permit", "FCONC-REF-105": "driver out of hours" };

/** When a truck leaves the plant, and whether the engine keeps it there. */
const release = (trip: Trip) => {
  const a = trip.actual;
  return { clear: a.depart ?? a.batch! + (trip.planned.depart! - trip.planned.batch!), held: a.depart == null };
};
const last = (times: number[]) => Math.max(-Infinity, ...times);
/** How many truck lengths of queue are still ahead, easing down as each one moves off. */
const queue = (leaving: number[], t: number) => leaving.reduce((n, at) => n + 1 - drive((t - at) / MOVE_UP), 0);

export function place(trips: Trip[], truck: number, t: number): Place {
  const bay = truck;
  const parked = toHopper(bay).at(0);
  let here: Place = { ...parked, doing: "parked", yards: 0, rpm: 0, note: "" };
  const batched = trips.filter((x) => x.actual.batch != null);
  const held = batched.filter((x) => release(x).held).sort((a, b) => a.actual.batch! - b.actual.batch!);
  const mine = trips.filter((x) => x.truck === `T${truck + 1}`);

  for (const [i, trip] of mine.entries()) {
    const a = trip.actual;
    if (a.batch == null) {
      // Refused before batching: the truck never leaves its bay, and no concrete is made for it.
      if (trip.code && t >= trip.planned.batch!) here = { ...here, note: why[trip.code] ?? "", doing: "held", trip };
      continue;
    }
    const before = i ? (mine[i - 1]!.actual.back_at_plant ?? -Infinity) : -Infinity;
    const start = Math.max(a.batch - APPROACH, Math.min(before, a.batch - 2));
    if (t < start) break;
    const { clear, held: stays } = release(trip);
    here.note = "";
    here.trip = trip;
    const go = (r: Route, s: number, more: Partial<Place>) => Object.assign(here, { yards: trip.yards, rpm: RPM.road }, r.at(s), more);
    /** Home over [from, to], pulling forward to wash out first if there is anything to wash. */
    const next = mine[i + 1]?.actual.batch ?? Infinity;

    if (t < clear) {
      const r = toHopper(bay);
      const ahead = batched.filter((x) => x.actual.batch! < a.batch!).map((x) => release(x).clear);
      // The first stone drops once the truck stands under the hopper.
      const under = Math.max(a.batch, last(ahead) + MOVE_UP);
      const loading = t >= under;
      go(r, Math.max(0, Math.min(r.long * drive((t - start) / (a.batch - start)), r.long - LENGTH * queue(ahead, t))), {
        doing: loading ? "loading" : "queue",
        yards: loading ? trip.yards * clamp((t - under) / (clear - under) / 0.9) : 0,
        rpm: loading ? RPM.load : 0,
      });
    } else if (stays) {
      const { out, back } = toPad(held.indexOf(trip), bay);
      const leaves = Math.max(a.back_at_plant ?? Infinity, clear + 4);
      const note = why[trip.code ?? ""] ?? "held: too old";
      if (t < leaves) go(out, out.long * drive((t - clear) / 4), { doing: "held", rpm: RPM.hold, note });
      else go(back, back.long * drive((t - leaves) / Math.max(4, Math.min(12, next - leaves - 1))), { doing: "home", rpm: RPM.hold, note });
    } else {
      // How much of the warehouse floor's strip was there before this load.
      const poured = trip.pour === "slab" ? trips.filter((x) => x.pour === "slab" && x.actual.finish != null && x.actual.discharge! < a.discharge!).reduce((n, x) => n + x.yards, 0) * PER_YARD : 0;
      const { out, back, wait, wash: off } = way(trip.pour, bay, poured);
      const ahead = batched.filter((x) => x.pour === trip.pour && x.actual.finish != null && x.actual.discharge! < a.discharge!).map((x) => x.actual.finish! + OFF);
      const mineNow = last(ahead);
      // The chute opens once the truck stands at the job. The engine's time to unload has room for that.
      const opens = Math.min(Math.max(a.discharge!, mineNow + BACK_IN), a.finish! - 2);
      const share = clamp((t - opens) / (a.finish! - opens));
      const creep = trip.pour === "slab" ? trip.yards * PER_YARD : 0;
      const wash = Math.min(back.long, creep + off);
      if (t < opens) {
        // The last stretch is taken slowly, backwards for most jobs.
        const x = clamp((t - clear) / (a.arrive_site! - clear));
        const [road, easy] = [out.starts(1), out.long - out.starts(1)];
        const free = easy ? (x < 0.72 ? road * drive(x / 0.72) : road + easy * drive((x - 0.72) / 0.28)) : out.long * drive(x);
        const most = !ahead.length ? out.long : t < mineNow ? wait - LENGTH * queue(ahead.filter((c) => c !== mineNow), t) : wait + (out.long - wait) * drive((t - mineNow) / (opens - mineNow));
        go(out, Math.min(free, most), { doing: free < most ? "driving" : "waiting" });
      } else if (t < a.finish!) go(back, creep * share, { doing: "pouring", yards: trip.yards * (1 - share), rpm: RPM.pour });
      else if (t < a.washout_done!) go(back, creep + (wash - creep) * drive((t - a.finish!) / 2.5), { doing: "washing", yards: 0, rpm: RPM.wash });
      else go(back, wash + (back.long - wash) * drive((t - a.washout_done!) / (a.back_at_plant! - a.washout_done!)), { doing: "home", yards: 0, rpm: 0 });
    }
  }
  if (here.doing === "home" && here.trip?.actual.back_at_plant != null && t > here.trip.actual.back_at_plant + 12) here = { ...here, doing: "parked", trip: undefined };
  return here;
}
