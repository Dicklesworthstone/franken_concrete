/**
 * A dispatch day of one's own for `gym day`: the made-up one of `fixtures/gym/day.json`, with as many trucks as the reader
 * picks, its largest late pour at another hour, and the two troubles of `day_stop.json`.
 */
import calm from "../../../fixtures/gym/day.json";
import upset from "../../../fixtures/gym/day_stop.json";

export type By = "punctual" | "nearest";
export interface Day {
  trucks: number;
  /** Minutes since midnight at which the mat is to begin. */
  start: number;
  /** The south plant stands still from ten to half past eleven. */
  stop: boolean;
  /** At ten somebody calls for 30 yards at one. */
  call: boolean;
}
export const MAT = "mat, pier 4";
/** What a reader may ask for. */
export const [FEWEST, MOST] = [9, 18];

const called = upset.orders.find((o) => "called" in o)!;
export const DOWN = upset.stops[0]!;

export const clock = (m: number) => `${String(Math.floor(m / 60)).padStart(2, "0")}:${String(m % 60).padStart(2, "0")}`;
export const minute = (at: string) => Number(at.slice(0, 2)) * 60 + Number(at.slice(3));

/** So many trucks over the same shifts by largest remainder, the first on a tie, as `--fleets yes` shares them. */
function shared(counts: number[], total: number) {
  const every = counts.reduce((a, b) => a + b);
  const out = counts.map((n) => Math.floor((n * total) / every));
  const left = total - out.reduce((a, b) => a + b);
  for (const [i] of counts.map((n, i) => [i, (n * total) % every] as const).toSorted((a, b) => b[1] - a[1] || a[0] - b[0]).slice(0, left)) out[i]!++;
  return out;
}

export function input(d: Day) {
  const counts = shared(calm.trucks.map((t) => Number(t.count)), d.trucks);
  const orders = calm.orders.map((o) => (o.id === MAT ? { ...o, start: clock(d.start) } : o));
  return {
    ...calm,
    trucks: calm.trucks.map((t, i) => ({ ...t, count: String(counts[i]) })).filter((t) => t.count !== "0"),
    orders: d.call ? [...orders, called] : orders,
    ...(d.stop ? { stops: upset.stops } : {}),
  };
}

/** Not above these minutes on half of the days, and on nine in ten. */
type Ranks = [half: number, nine: number];
export interface Order {
  id: string;
  yards: number;
  start: number;
  late: Ranks;
  waits: Ranks;
  /** Minutes since midnight when its last load is poured. */
  ends: Ranks;
  /** Days with a pause longer than the order allows; null for an order that names no limit. */
  paused: number | null;
  refused: number;
  short: number;
}
/** One load on the day with average times. A phase that never came is null. */
export interface Load {
  order: string;
  load: number;
  yards: number;
  plant: string;
  truck: string;
  loads: number;
  leaves: number | null;
  arrives: number | null;
  pours: number | null;
  poured: number | null;
  back: number | null;
  /** When its loading began on eight days of ten. */
  from: number | null;
  to: number | null;
}
export interface Played {
  days: number;
  yards: number;
  loads: number;
  /** Hours that all crews together wait on a day. */
  wait: number;
  /** Days on which any pour paused too long, any load was refused, or any order wasn't filled. */
  paused: number;
  refused: number;
  short: number;
  /** Trucks out at once, and minutes since midnight when the last came home, on nine days in ten. No truck may have gone out. */
  out: number;
  home: number | null;
  orders: Order[];
  timetable: Load[];
}

const time = (v: string | null) => (v === null ? null : minute(v));
type Told = string | null;
const ranks = (r: { half_of_days: Told; nine_in_ten_days: Told }, value: (v: string) => number = Number): Ranks => {
  const [half, nine] = [r.half_of_days, r.nine_in_ten_days].map((v) => (v === null ? Infinity : value(v)));
  return [half!, nine!];
};

export function read(data: any): Played {
  const day = data.day;
  return {
    days: Number(data.days),
    yards: Number(day.yd3),
    loads: Number(day.loads),
    wait: Number(day.crews_wait_hours_a_day),
    paused: Number(day.days_gap_too_long),
    refused: Number(day.days_load_refused),
    short: Number(day.days_not_all_poured),
    out: Number(day.most_trucks_out),
    home: time(day.last_truck_home),
    orders: data.orders.map((o: any) => ({
      id: o.id,
      yards: Number(o.yd3),
      start: minute(o.start),
      late: ranks(o.first_pour_late_minutes),
      waits: ranks(o.crew_waits_minutes),
      // Null when some of its concrete was never poured.
      ends: o.ends ? ranks(o.ends, minute) : [Infinity, Infinity],
      paused: o.days_gap_too_long === null ? null : Number(o.days_gap_too_long),
      refused: Number(o.days_load_refused),
      short: Number(o.days_not_all_poured),
    })),
    timetable: data.timetable.map((l: any) => ({
      order: l.order,
      load: Number(l.load),
      yards: Number(l.yd3),
      plant: l.plant,
      truck: l.truck,
      loads: minute(l.loads),
      leaves: time(l.leaves),
      arrives: time(l.arrives),
      pours: time(l.pours),
      poured: time(l.poured),
      back: time(l.back),
      from: time(l.loads_from),
      to: time(l.loads_to),
    })),
  };
}
/** Hours that crews wait a day with fewer and more trucks, from `--fleets yes`. */
export const fleets = (data: any): [trucks: number, hours: number][] => data.fleets.map((f: any) => [Number(f.trucks), Number(f.crews_wait_hours_a_day)]);
