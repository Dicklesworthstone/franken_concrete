/**
 * The film of the morning. The engine reports what happened and when; this picks which part of it to watch, and how fast
 * the clock runs meanwhile. A truck that the engine holds comes before everything else. While a truck is in the picture the
 * clock slows down until it drives no faster than a real one would.
 */
import { OUTAGE_AT, sites, type Site, type Trip } from "../scenarios/day";
import { BASE, place, type Place } from "./routes";

export interface Shot {
  /** Minutes of the morning. */
  from: number;
  to: number;
  kind: "plant" | "road" | "site" | "held" | "all";
  truck?: number;
  site?: Site;
}
interface Event extends Shot {
  weight: number;
}

/** Shortest and longest time on one subject, in minutes of the morning. */
const [LEAST, MOST] = [5, 11];

function events(trips: Trip[], outage: number): Event[] {
  const out: Event[] = [];
  const seen = new Set<Site>();
  if (outage) out.push({ from: OUTAGE_AT, to: OUTAGE_AT + Math.min(outage, 8), kind: "plant", weight: 8 });
  for (const trip of [...trips].sort((a, b) => (a.actual.batch ?? a.planned.batch!) - (b.actual.batch ?? b.planned.batch!))) {
    const a = trip.actual;
    const truck = Number(trip.truck.slice(1)) - 1;
    if (a.batch == null) {
      if (trip.code) out.push({ from: trip.planned.batch!, to: trip.planned.batch! + 7, kind: "held", truck, weight: 9 });
      continue;
    }
    const ready = a.depart ?? a.batch + (trip.planned.depart! - trip.planned.batch!);
    out.push({ from: Math.max(0, a.batch - 1), to: ready + 0.5, kind: "plant", truck, weight: a.batch < 1 ? 7 : 3 });
    if (a.depart == null) {
      out.push({ from: ready - 1, to: ready + 9, kind: "held", truck, weight: 10 });
      continue;
    }
    out.push({ from: ready, to: ready + 7, kind: "road", truck, weight: 4 });
    if (a.discharge != null && a.finish != null) out.push({ from: a.arrive_site! - 5, to: a.finish + 1, kind: "site", site: trip.pour, truck, weight: seen.has(trip.pour) ? 5 : 6 });
    seen.add(trip.pour);
  }
  return out;
}

const same = (a: Shot, b: Shot) => a.kind === b.kind && a.site === b.site && (a.kind === "plant" || a.truck === b.truck);

/** What to watch from the first minute to the last. */
export function direct(trips: Trip[], outage: number, end: number): Shot[] {
  const all = events(trips, outage);
  const shots: Shot[] = [];
  const latest = Math.max(0, ...trips.map((t) => t.actual.finish ?? 0));
  for (let t = 0; t < end; ) {
    const rate = (e: Event) => {
      const ago = shots.findLastIndex((s) => same(s, e) || (s.kind === e.kind && s.site === e.site));
      return e.weight - (ago < 0 ? 0 : Math.max(0, 5 - (shots.length - ago))) - Math.max(0, e.from - t) * 0.4;
    };
    const next = all.filter((e) => e.from <= t + 2.5 && e.to >= t + LEAST * 0.6).sort((a, b) => rate(b) - rate(a))[0];
    if (!next || t > latest) {
      const until = t > latest ? end : Math.min(end, ...all.filter((e) => e.from > t + 1).map((e) => e.from));
      const was = shots.at(-1);
      if (was?.kind === "all") was.to = until;
      else shots.push({ from: t, to: until, kind: "all" });
      t = until;
      continue;
    }
    // Something held cuts in as soon as it happens.
    const alarm = all.filter((e) => e.weight >= 8 && e.from > t + 2 && !same(e, next)).map((e) => e.from);
    const to = Math.min(end, Math.max(t + LEAST, Math.min(next.to, t + MOST)), ...alarm);
    shots.push({ from: t, to, kind: next.kind, truck: next.truck, site: next.site });
    t = to;
  }
  return shots;
}
export const shotAt = (shots: Shot[], minute: number) => shots.findLast((s) => minute >= s.from) ?? shots[0]!;

/* ---------- The clock ---------- */

/** Seconds of film for a minute in which nobody drives, and the least that any shot gets. */
const IDLE = 0.5;
const GLANCE = 6;
/** Metres a second: on the road, in the yard, and creeping beside a pour. On a bend it is what 1.8 m/s² sideways allows. */
const FASTEST: Record<Place["doing"], number> = { driving: 14, home: 14, held: 9, queue: 8, loading: 5, waiting: 8, washing: 8, pouring: 1.2, parked: 8 };
const REVERSE = 3.4;
/** How much faster a truck may go while the camera looks elsewhere. */
const AWAY = 4;
const TICK = 0.05;

/** Seconds of film for a minute of the morning, for every 0.05 min up to `end`. */
export function pace(trips: Trip[], shots: Shot[], end: number): Float32Array {
  const n = Math.ceil(end / TICK) + 1;
  const raw = new Float32Array(n);
  for (const s of shots) raw.fill(Math.max(IDLE, GLANCE / (s.to - s.from)), Math.round(s.from / TICK), Math.min(n, Math.round(s.to / TICK) + 1));
  for (let truck = 0; truck < 4; truck++) {
    let was = place(trips, truck, 0);
    for (let i = 1; i < n; i++) {
      const now = place(trips, truck, i * TICK);
      const shot = shotAt(shots, i * TICK);
      const watched = shot.truck === truck || (shot.kind === "plant" && (now.doing === "queue" || now.doing === "loading"));
      const gone = Math.hypot(now.x - was.x, now.z - was.z);
      const bend = Math.abs(Math.tan(now.steer)) / BASE;
      const most = Math.min(now.back ? REVERSE : FASTEST[now.doing], Math.sqrt(1.8 / Math.max(bend, 1e-3)));
      raw[i] = Math.max(raw[i]!, gone / TICK / (watched ? most : most * AWAY));
      was = now;
    }
  }
  // The clock eases into each change half a minute ahead of it.
  const reach = Math.round(0.5 / TICK);
  const top = raw.map((_, i) => Math.max(...raw.subarray(Math.max(0, i - reach), i + reach + 1)));
  return top.map((_, i) => {
    const near = top.subarray(Math.max(0, i - reach), i + reach + 1);
    return near.reduce((a, b) => a + b, 0) / near.length;
  });
}
export const paceAt = (table: Float32Array, minute: number) => table[Math.min(table.length - 1, Math.max(0, Math.round(minute / TICK)))] ?? IDLE;

/** Where the camera should start when something has just been broken: a little before the first thing that went differently. */
export function firstTrouble(before: Trip[], after: Trip[]): number {
  const key = (t: Trip) => `${t.pour}${t.load}${t.truck}`;
  const was = new Map(before.map((t) => [key(t), t]));
  const times = after.flatMap((t) => {
    const b = was.get(key(t));
    const at = t.actual.batch ?? t.planned.batch!;
    return b && b.code === t.code && b.actual.depart === t.actual.depart && b.actual.finish === t.actual.finish ? [] : [at];
  });
  return times.length ? Math.max(0, Math.min(...times) - 1) : 0;
}
export const siteName = (s: Site) => sites[s].name;
