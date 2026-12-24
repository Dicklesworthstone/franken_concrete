/**
 * A whole day of dispatch over San Antonio, as `fconc gym play --ground san-antonio` plays it: seven plants, 81 trucks,
 * and every load from the order to the wash. The log becomes one row a load, small enough to travel with the page, and
 * the books can be read at any second by the rules that the engine closes them with (`fconc-world`, `score.rs`).
 */

/** Seconds since midnight. A trip is a row of numbers in this order, with -1 for what never happened. */
export const FIELDS = ["truck", "order", "volume", "plant", "to", "sent", "loading", "loaded", "left", "arrived", "pouring", "refused", "poured", "washed", "back", "disposed"] as const;
export type Trip = Record<(typeof FIELDS)[number], number>;

export interface Fleet {
  seed: number;
  /** The plant where each truck starts, and when its shift does. */
  trucks: [plant: number, on: number][];
  /** Metres east and north, half cubic yards, when the crew is ready, when the plant hears of it, when it is called off or -1. */
  orders: [x: number, y: number, volume: number, start: number, called: number, cancelled: number][];
  /** When a plant could load nothing. */
  stops: [plant: number, from: number, to: number][];
  trips: number[][];
}
export const DISPATCHERS = { nearest: "Nearest truck", punctual: "Looks ahead" } as const;
export type Dispatcher = keyof typeof DISPATCHERS;

/** Reads the answer of `gym play`. */
export function read(d: any): Fleet {
  const rows = new Map<string, Trip>();
  for (const [at, what, truck, order, load, plant, volume] of d.log as (string | null)[][]) {
    if (load === null) continue;
    const name = `${order}/${load}`;
    if (what === "sent") {
      rows.set(name, { ...(Object.fromEntries(FIELDS.map((f) => [f, -1])) as Trip), truck: Number(truck), order: Number(order), volume: Number(volume), plant: Number(plant), to: Number(plant), sent: Number(at) });
      continue;
    }
    const trip = rows.get(name);
    if (!trip) throw Error(`Load ${name} was never sent`);
    if (what === "unsent") rows.delete(name);
    else if (what === "returning") trip.to = Number(plant);
    else if (what! in trip) trip[what as keyof Trip] = Number(at);
  }
  return {
    seed: Number(d.seed),
    trucks: d.trucks.map((t: any) => [Number(t.plant), Number(t.on_duty)]),
    orders: d.orders.map((o: any) => [o.x, o.y, o.volume, o.start, o.called, o.cancelled ?? -1].map(Number)),
    stops: d.stops.map((s: any) => [s.plant, s.start, s.end].map(Number)),
    trips: [...rows.values()].map((t) => FIELDS.map((f) => t[f])),
  };
}
const opened = new WeakMap<Fleet, Trip[]>();
export function tripsOf(day: Fleet): Trip[] {
  let all = opened.get(day);
  if (!all) opened.set(day, (all = day.trips.map((row) => Object.fromEntries(FIELDS.map((f, i) => [f, row[i]!])) as Trip)));
  return all;
}

/* ---------- The books ---------- */
/** Cents, and seconds. All of them are the engine's assumptions, which its answer prints as `rules`. */
export const RATES = { price: 18_500, material: 11_200, truck: 7_800, overtime: 3_900, crew: 60_000, joint: 250_000, dumping: 3_000, short: 10_000 } as const;
const [HOUR, SHIFT, GAP] = [3600, 36_000, 2700];

export interface Books {
  /** Cents, by the engine's names. Costs are below zero. */
  lines: Record<"sales" | "materials" | "trucks" | "overtime" | "crew_waiting" | "cold_joints" | "dumping" | "short", number>;
  total: number;
  /** Half cubic yards in place. */
  placed: number;
  /** Seconds that crews have stood waiting, and pauses long enough for a cold joint. */
  waited: number;
  joints: number;
}
type Entry = [at: number, line: keyof Books["lines"], cents: number, placed: number, waited: number, joints: number];
const ledgers = new WeakMap<Fleet, Entry[]>();
/** Every entry of the day, by the clock. */
function ledger(day: Fleet): Entry[] {
  const known = ledgers.get(day);
  if (known) return known;
  const all: Entry[] = [];
  const free = new Map<number, number>();
  const poured = new Map<number, number>();
  for (const t of tripsOf(day).toSorted((a, b) => a.pouring - b.pouring)) {
    if (t.loading >= 0) all.push([t.loading, "materials", -Math.trunc((t.volume * RATES.material) / 2), 0, 0, 0]);
    if (t.pouring >= 0) {
      const since = free.get(t.order);
      const idle = t.pouring - (since ?? day.orders[t.order]![3]);
      all.push([t.pouring, "crew_waiting", -Math.trunc((idle * RATES.crew) / HOUR), 0, idle, 0]);
      if (since !== undefined && idle > GAP) all.push([t.pouring, "cold_joints", -RATES.joint, 0, 0, 1]);
      free.set(t.order, t.poured);
      poured.set(t.order, (poured.get(t.order) ?? 0) + t.volume);
      all.push([t.poured, "sales", Math.trunc((t.volume * RATES.price) / 2), t.volume, 0, 0]);
    }
    if (t.refused >= 0) all.push([t.refused, "dumping", -Math.trunc((t.volume * RATES.dumping) / 2), 0, 0, 0]);
    // A truck with refused concrete still has to be emptied.
    const home = t.refused >= 0 ? t.disposed : t.back;
    if (home >= 0) {
      all.push([home, "trucks", -Math.trunc(((home - t.loading) * RATES.truck) / HOUR), 0, 0, 0]);
      const late = home - Math.max(t.loading, day.trucks[t.truck]![1] + SHIFT);
      if (late > 0) all.push([home, "overtime", -Math.trunc((late * RATES.overtime) / HOUR), 0, 0, 0]);
    }
  }
  const end = Math.max(0, ...all.map(([at]) => at));
  day.orders.forEach(([, , volume, , , cancelled], i) => {
    const missing = volume - (poured.get(i) ?? 0);
    if (missing > 0 && cancelled < 0) all.push([end, "short", -Math.trunc((missing * RATES.short) / 2), 0, 0, 0]);
  });
  all.sort((a, b) => a[0] - b[0]);
  ledgers.set(day, all);
  return all;
}
/** The books as they stand at a time, or at the end of the day. */
export function books(day: Fleet, until = Infinity): Books {
  const out: Books = { lines: { sales: 0, materials: 0, trucks: 0, overtime: 0, crew_waiting: 0, cold_joints: 0, dumping: 0, short: 0 }, total: 0, placed: 0, waited: 0, joints: 0 };
  for (const [at, line, cents, placed, waited, joints] of ledger(day)) {
    if (at > until) break;
    out.lines[line] += cents;
    out.total += cents;
    out.placed += placed;
    out.waited += waited;
    out.joints += joints;
  }
  return out;
}
/** Half cubic yards that the day's crews want: all of each order, or what they had taken of it when they called it off. */
export function wanted(day: Fleet): number {
  const taken = day.orders.map(() => 0);
  for (const t of tripsOf(day)) if (t.pouring >= 0) taken[t.order]! += t.volume;
  return day.orders.reduce((n, [, , volume, , , cancelled], i) => n + (cancelled < 0 ? volume : taken[i]!), 0);
}
/** When the last truck is empty and home. */
export const ends = (day: Fleet) => ledger(day).at(-1)?.[0] ?? 0;

/* ---------- The clock on the wall ---------- */
export const clock = (minute: number) => {
  const m = Math.floor(minute + 1e-6);
  return `${String(Math.floor(m / 60)).padStart(2, "0")}:${String(m % 60).padStart(2, "0")}`;
};
/** The first and the last minute that the scene shows. */
export const [DAWN, DUSK] = [330, 1260];
