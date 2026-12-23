/**
 * What each truck of a played day is doing at any second, out of the rows of its log, and where it stands while it
 * isn't driving. Times and loads are the engine's. Which bay of the yard a truck parks in is not in the log: here it is
 * the first that is free.
 */
import { tripsOf, type Fleet, type Trip } from "../../scenarios/fleet";

/**
 * In the yard; waiting for the chute; under it; at the rack, where the driver rinses the truck and checks the slump; on
 * the way out; at the site, waiting, pouring and washing; on the way back; and emptying concrete that nobody took.
 */
export type Phase = "yard" | "line" | "chute" | "rack" | "out" | "wait" | "pour" | "wash" | "home" | "dump";
export interface Stay {
  phase: Phase;
  /** Seconds since midnight. */
  from: number;
  to: number;
  /** The plant it stands at, leaves or goes to. */
  plant: number;
  /** -1 in the yard. */
  order: number;
  /** Half cubic yards in the drum at the start and at the end. */
  load: [from: number, to: number];
  /** Which place it stands in, among those of its kind there. */
  slot: number;
  trip?: Trip;
}
/** What begins with each event of the log. */
const AFTER = { sent: "line", loading: "chute", loaded: "rack", left: "out", arrived: "wait", refused: "home", pouring: "pour", poured: "wash", washed: "home", back: "dump", disposed: "yard" } as const;
type Event = keyof typeof AFTER;
const EVENTS = Object.keys(AFTER) as Event[];
/** Trucks that would stand on one another share their slots. */
const PLACE: Partial<Record<Phase, string>> = { yard: "yard", dump: "yard", line: "line", rack: "rack", wait: "queue", wash: "wash" };

/** The day of every truck, without gaps, from midnight to midnight. */
export function staysOf(day: Fleet): Stay[][] {
  const trips = day.trucks.map((): Trip[] => []);
  for (const t of tripsOf(day)) trips[t.truck]!.push(t);
  const all = trips.map((own, truck) => {
    const stays: Stay[] = [];
    let [plant, since] = [day.trucks[truck]![0], 0];
    for (const trip of own.sort((a, b) => a.sent - b.sent)) {
      stays.push({ phase: "yard", from: since, to: trip.sent, plant, order: -1, load: [0, 0], slot: 0 });
      const known = EVENTS.filter((e) => trip[e] >= 0).sort((a, b) => trip[a] - trip[b] || EVENTS.indexOf(a) - EVENTS.indexOf(b));
      let load = 0;
      known.forEach((event, i) => {
        const next = known[i + 1];
        // Home for good: the yard until it is sent again.
        if (!next) return void (since = trip[event]);
        const phase = AFTER[event];
        const start = load;
        if (phase === "chute") load = trip.volume;
        if (phase === "pour" || phase === "dump") load = 0;
        stays.push({ phase, from: trip[event], to: trip[next], plant: phase === "home" || phase === "dump" ? trip.to : trip.plant, order: trip.order, load: [start, load], slot: 0, trip });
      });
      plant = trip.to;
    }
    stays.push({ phase: "yard", from: since, to: Infinity, plant, order: -1, load: [0, 0], slot: 0 });
    return stays.filter((s) => s.to > s.from);
  });

  /* ---------- A place to stand ---------- */
  const lots = new Map<string, Stay[]>();
  for (const s of all.flat()) {
    const kind = PLACE[s.phase];
    if (!kind) continue;
    const name = `${kind} ${kind === "queue" || kind === "wash" ? s.order : s.plant}`;
    lots.get(name)?.push(s) ?? lots.set(name, [s]);
  }
  for (const lot of lots.values()) {
    const free: number[] = [];
    for (const s of lot.sort((a, b) => a.from - b.from)) {
      let i = free.findIndex((until) => until <= s.from);
      if (i < 0) i = free.length;
      free[i] = s.to;
      s.slot = i;
    }
  }
  return all;
}
/** The stay that a second falls in. */
export function stayAt(stays: Stay[], second: number): number {
  let [a, b] = [0, stays.length - 1];
  while (a < b) {
    const m = (a + b + 1) >> 1;
    if (stays[m]!.from <= second) a = m;
    else b = m - 1;
  }
  return a;
}

/** What a site looks like at a second. */
export interface Site {
  /** Half cubic yards in place, and how many were ordered. */
  poured: number;
  ordered: number;
  /** Whether the plant has heard of it, and whether it was called off. */
  known: boolean;
  off: boolean;
  pouring: boolean;
  /** Seconds that the crew has now stood without concrete, 0 while it has some or before it is ready. */
  idle: number;
}
/** The pours of each order, by the clock. */
export function poursOf(day: Fleet): Trip[][] {
  const by = day.orders.map((): Trip[] => []);
  for (const t of tripsOf(day)) if (t.pouring >= 0) by[t.order]!.push(t);
  for (const list of by) list.sort((a, b) => a.pouring - b.pouring);
  return by;
}
export function siteAt(day: Fleet, pours: Trip[][], i: number, second: number): Site {
  const [, , ordered, start, called, cancelled] = day.orders[i]!;
  let [poured, pouring, free] = [0, false, start];
  for (const t of pours[i]!) {
    if (t.pouring > second) break;
    const share = t.poured > t.pouring ? Math.min(1, (second - t.pouring) / (t.poured - t.pouring)) : 1;
    poured += t.volume * share;
    pouring = share < 1;
    free = Math.max(free, t.poured);
  }
  const off = cancelled >= 0 && second >= cancelled;
  const waits = !pouring && !off && second > start && poured < ordered && pours[i]!.some((t) => t.pouring > second);
  return { poured, ordered, known: second >= called, off, pouring, idle: waits ? second - free : 0 };
}
