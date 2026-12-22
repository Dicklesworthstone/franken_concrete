/**
 * Where each truck stands in the model at a given minute. The roads are drawn here; the times all come from the engine.
 * A truck loads under the hopper, drives to its job, discharges, and comes home. One the engine holds goes to the
 * lay-by with its drum full and never takes the road.
 */
import { CatmullRomCurve3, Vector3 } from "three";
import type { Site, Trip } from "../scenarios/day";

export type P = [x: number, z: number];
export interface Place {
  x: number;
  z: number;
  /** Rotation about the vertical, with zero facing along x. */
  heading: number;
  drum: "empty" | "live" | "held";
  /** Drum turns per minute, negative while it discharges. */
  spin: number;
  note: string;
}

export const HOPPER: P = [-25, -5];
export const BAYS: P[] = [
  [-35, 12],
  [-29, 12],
  [-23, 12],
  [-17, 12],
];
const OUT: Record<Site, P[]> = {
  tower: [[-15, -5], [-7, -4], [1, -5.6], [9, -6], [19.5, -6]],
  slab: [[-15, -5], [-7, -3.2], [2, -1.2], [16, -0.8], [30, -1], [40, -0.8], [45, 2], [42, 5.8], [36, 6.6]],
  footing: [[-15, -5], [-9, -3.4], [-3.5, -0.5], [-1.8, 6], [-1.8, 14]],
};
const BACK: Record<Site, P[]> = {
  tower: [[30, -6], [36, -5], [38, -1.6], [34.5, 1.8], [26, 2.6], [8, 2.8], [-4, 2.8], [-12, 3.2]],
  slab: [[28, 6.8], [20, 6.8], [10, 6.4], [0, 6.2], [-8, 5], [-14, 3.4]],
  footing: [[-2.4, 19.5], [-6, 21.5], [-9.6, 18.5], [-10, 11], [-11, 5.5], [-15, 3.6]],
};
/** Lay-by spaces, filled in the order loads are held. */
const PADS: P[] = [[-1, -9.5], [-13, -9.5], [-1, -14]];

export interface Route {
  curve: CatmullRomCurve3;
  /** Length in metres. The two stops below are fractions of it. */
  long: number;
  hopper: number;
  stop: number;
  /** The last leg, driven in reverse so the truck ends nose out. */
  dock: CatmullRomCurve3;
}
function line(points: P[]) {
  const curve = new CatmullRomCurve3(points.map(([x, z]) => new Vector3(x, 0, z)), false, "centripetal");
  curve.arcLengthDivisions = 600;
  return curve;
}
function route(bay: P, out: P[], back: P[]): Route {
  const lead: P[] = [bay, [bay[0] - 0.4, 5.4], [Math.min(bay[0] - 5, -30), 0.2], [-39.5, -0.4], [-41.5, -3], [-37, -5], HOPPER];
  const past: P = [bay[0] - 5.5, 3.6];
  const points = [...lead, ...out, ...back, past];
  const curve = line(points);
  const lengths = curve.getLengths(600);
  const at = (i: number) => lengths[Math.round((i / (points.length - 1)) * 600)]! / lengths[600]!;
  return { curve, long: curve.getLength(), hopper: at(lead.length - 1), stop: at(lead.length + out.length - 1), dock: line([past, [bay[0] - 1.2, 5.8], bay]) };
}
const memo = new Map<string, Route>();
const cached = (key: string, make: () => Route) => memo.get(key) ?? (memo.set(key, make()), memo.get(key)!);
export const toSite = (truck: number, site: Site) => cached(`${truck} ${site}`, () => route(BAYS[truck]!, OUT[site], BACK[site]));
export const toPad = (truck: number, pad: number) =>
  cached(`${truck} pad ${pad}`, () => {
    const [x, z] = PADS[Math.min(pad, PADS.length - 1)]!;
    return route(BAYS[truck]!, [[-19, -5.6], [x - 5, z + 0.5], [x, z]], [[x + 6, z + 1.2], [x + 8.5, -2], [x + 4, 3.6], [Math.min(x, -8), 3.8], [-14, 3.2]]);
  });

const clamp = (v: number, lo = 0, hi = 1) => Math.min(hi, Math.max(lo, v));
/** Pulls away from one stop and eases into the next. */
const ease = (x: number) => {
  const t = clamp(x);
  return 0.35 * t + 0.65 * t * t * (3 - 2 * t);
};
const why: Record<string, string> = { "FCONC-REF-103": "held: too heavy", "FCONC-REF-104": "held: permit", "FCONC-REF-105": "driver out of hours" };

/** Minutes a truck takes from its bay to the hopper, and to move up one length. */
const APPROACH = 1.5;
const MOVE_UP = 0.7;
/** One truck and a gap, in metres. */
export const LENGTH = 12;

const when = (trip: Trip) => {
  const a = trip.actual;
  const loaded = a.batch! + (trip.planned.depart! - trip.planned.batch!);
  return { clear: a.depart ?? loaded, held: a.depart == null };
};
/** How many truck lengths of queue are still ahead, easing down as each one ahead moves off. */
const queue = (leaving: number[], t: number) => leaving.reduce((n, at) => n + 1 - clamp((t - at) / MOVE_UP), 0);

export function place(trips: Trip[], truck: number, t: number): Place {
  const bay = BAYS[truck]!;
  const here: Place = { x: bay[0], z: bay[1], heading: Math.PI / 2, drum: "empty", spin: 0, note: "" };
  const on = (r: Route, u: number) => {
    const p = r.curve.getPointAt(clamp(u));
    const d = r.curve.getTangentAt(clamp(u));
    Object.assign(here, { x: p.x, z: p.z, heading: Math.atan2(-d.z, d.x) });
  };
  /** Drives home over [from, to], spending the last fifth of it backing into the bay. */
  const home = (r: Route, from: number, to: number, start: number) => {
    const x = (t - from) / Math.max(0.01, to - from);
    if (x < 0.8) return on(r, start + (1 - start) * ease(x / 0.8));
    const u = ease((x - 0.8) / 0.2);
    const p = r.dock.getPointAt(u);
    const d = r.dock.getTangentAt(u);
    Object.assign(here, { x: p.x, z: p.z, heading: Math.atan2(d.z, -d.x) });
  };
  const batched = trips.filter((x) => x.actual.batch != null);
  const held = batched.filter((x) => x.actual.depart == null).sort((a, b) => a.actual.batch! - b.actual.batch!);

  for (const trip of trips.filter((x) => x.truck === `T${truck + 1}`)) {
    const a = trip.actual;
    here.note = "";
    if (a.batch == null) {
      // Refused before batching: the truck never leaves its bay, and no concrete is made for it.
      if (trip.code && t >= trip.planned.batch!) here.note = why[trip.code] ?? "";
      continue;
    }
    if (t < a.batch - APPROACH) break;
    const { clear, held: stays } = when(trip);
    const r = stays ? toPad(truck, held.indexOf(trip)) : toSite(truck, trip.pour);
    const one = LENGTH / r.long;
    // Moves off smartly, so the next truck can pull in, then takes the rest of the time over the rest of the road.
    const go = (from: number, to: number, ua: number, ub: number) => {
      const first = Math.min(one, ub - ua);
      return ua + first * clamp((t - from) / MOVE_UP) + (ub - ua - first) * ease((t - from) / Math.max(MOVE_UP, to - from));
    };
    here.spin = 0;
    here.drum = "empty";
    if (t < clear) {
      const ahead = batched.filter((x) => x.actual.batch! < a.batch!).map((x) => when(x).clear);
      on(r, Math.max(0, Math.min(r.hopper * ease((t - a.batch + APPROACH) / APPROACH), r.hopper - one * queue(ahead, t))));
      if (t >= a.batch) [here.drum, here.spin] = ["live", 1];
    } else if (stays) {
      const back = a.back_at_plant ?? Infinity;
      if (t < Math.max(back, clear + 2)) on(r, go(clear, clear + 2, r.hopper, r.stop));
      else home(r, Math.max(back, clear + 2), Math.max(back, clear + 2) + 5, r.stop);
      [here.drum, here.spin, here.note] = ["held", 0.4, why[trip.code ?? ""] ?? "held: too old"];
    } else if (t < a.finish!) {
      const ahead = batched.filter((x) => x.pour === trip.pour && x.actual.finish != null && x.actual.discharge! < a.discharge!).map((x) => x.actual.finish!);
      on(r, Math.min(go(a.depart!, a.arrive_site!, r.hopper, r.stop), r.stop - one * queue(ahead, t)));
      [here.drum, here.spin] = ["live", t < a.discharge! ? 0.5 : -1.4];
    } else if (t < a.washout_done!) {
      // Pulls forward to wash out, which frees the chute for the truck behind.
      on(r, r.stop + one * clamp((t - a.finish!) / MOVE_UP));
      here.spin = 0.6;
    } else home(r, a.washout_done!, a.back_at_plant!, r.stop + one);
  }
  return here;
}
