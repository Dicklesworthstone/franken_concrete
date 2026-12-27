/**
 * A morning at two plants, as the inputs `fconc dispatch plan` and `fconc dispatch replan` take: six trucks, three pours,
 * 107 cubic yards. The north plant goes down for a while; trips that have started stay as they are, and the engine plans
 * the rest again.
 */
import type { Ask } from "../figures/lib";

export interface State {
  /** When the north plant goes down, in minutes after the day opens. */
  at: number;
  /** How long it is down, in minutes. */
  long: number;
  /** How long the deck may wait between one truck and the next, in minutes. */
  gap: number;
}
export type Site = "deck" | "footing" | "slab";
export type Plant = "north" | "south";

const MIN = 60_000_000;
const us = (minutes: number) => String(Math.round(minutes * MIN));
const minutes = (micros: string) => Number(micros) / MIN;

/** The day opens at seven. */
export const clock = (m: number) => `${Math.floor(7 + m / 60)}:${String(Math.round(m % 60)).padStart(2, "0")}`;
/** Minutes a batch takes. */
export const BATCH = 6;
/** The start times a load may have: every ten minutes, up to an hour and a half after the first it could have. */
export const [STEP, REACH] = [10, 90];

export const PLANTS: Record<Plant, { name: string; trucks: string[]; drive: Record<Site, number> }> = {
  north: { name: "North plant", trucks: ["N1", "N2", "N3"], drive: { deck: 18, footing: 12, slab: 22 } },
  south: { name: "South plant", trucks: ["S1", "S2", "S3"], drive: { deck: 26, footing: 30, slab: 16 } },
};
export const SITES: Record<Site, { name: string; loads: number; yards: number; from: number; every: number; unload: number }> = {
  deck: { name: "Deck", loads: 5, yards: 10, from: 0, every: 25, unload: 20 },
  footing: { name: "Footing", loads: 3, yards: 9, from: 10, every: 40, unload: 15 },
  slab: { name: "Slab", loads: 3, yards: 10, from: 5, every: 45, unload: 20 },
};
export const ORDERED = Object.values(SITES).reduce((n, s) => n + s.loads * s.yards, 0);

/** Every way to send one load: from either plant, in any of its trucks, at any of the start times. */
function ways(site: Site, i: number) {
  const s = SITES[site];
  const first = s.from + i * s.every;
  const list = [];
  for (let at = first; at <= first + REACH; at += STEP)
    for (const [plant, p] of Object.entries(PLANTS))
      for (const truck of p.trucks) {
        const there = at + BATCH + p.drive[site];
        const done = there + s.unload;
        list.push({ id: `${truck}-${at}`, plant, truck, batch_us: us(at), depart_us: us(at + BATCH), discharge_us: us(there), finish_us: us(done), return_us: us(done + p.drive[site]) });
      }
  return list;
}

export function morning(gap: number, now = 0, commitments: object[] = []) {
  const one = (kind: string) => (id: string) => ({ id, kind, slots: "1" });
  return {
    schema: "fconc.dispatch.plan.v1",
    as_of_us: us(now),
    resources: [
      ...Object.keys(PLANTS).map(one("plant")),
      ...Object.keys(SITES).map((s) => one("pump")(`pump-${s}`)),
      ...Object.values(PLANTS).flatMap((p) => p.trucks.map(one("truck"))),
    ],
    commitments,
    pours: (Object.entries(SITES) as [Site, (typeof SITES)[Site]][]).map(([id, s]) => ({
      id,
      pump: `pump-${id}`,
      opens_us: "0",
      closes_us: us(400),
      max_gap_us: id === "deck" ? us(gap) : null,
      loads: Array.from({ length: s.loads }, (_, i) => ({ id: `${id}-${i + 1}`, volume_yd3: String(s.yards), alternatives: ways(id, i) })),
    })),
  };
}

export interface Trip {
  pour: Site;
  /** Which of the pour's loads it is, from 1. */
  load: number;
  way: string;
  plant: Plant;
  truck: string;
  batch: number;
  leaves: number;
  there: number;
  done: number;
  back: number;
}
function trip(pour: Site, t: any): Trip {
  const [batch, leaves, there, done, back] = ["batch", "depart", "discharge", "finish", "return"].map((k) => minutes(t[`${k}_us`]));
  return { pour, load: Number(t.load.split("-")[1]), way: t.alternative, plant: t.plant, truck: t.truck, batch: batch!, leaves: leaves!, there: there!, done: done!, back: back! };
}
const trips = (pours: any[]): Trip[] => pours.flatMap((p) => (p.trips ?? []).map((t: any) => trip(p.pour, t)));

export interface Data {
  before: Trip[];
  /** Trips on the way or over when the news comes. */
  out: Trip[];
  after: Trip[];
  /** What the news changes. A trip with no new one is called off for now. */
  calls: { was: Trip; now: Trip | null }[];
  /** Pours the engine found no way to finish. */
  held: Site[];
  yards: number;
  /** The plant is down from here to there: it finishes the batch it is at. */
  down: [from: number, to: number];
}
/** When the plant stops: at once, or after the batch it is at. */
export function outage(before: Trip[], s: State): [number, number] {
  const from = Math.max(s.at, ...before.filter((t) => t.plant === "north" && t.batch <= s.at && t.leaves > s.at).map((t) => t.leaves));
  return [from, from + s.long];
}

export const args = ["dispatch", "replan", "--input", "replan.json"];
export function input(s: State, before: Trip[]) {
  const [from, to] = outage(before, s);
  const scenario = morning(s.gap, s.at, [{ resource: "north", start_us: us(from), end_us: us(to), slots: "1" }]);
  // Of the plan that the day began with, only the trips it chose matter.
  const initial = morning(s.gap);
  for (const p of initial.pours) for (const l of p.loads) l.alternatives = l.alternatives.filter((a) => before.some((t) => `${t.pour}-${t.load}` === l.id && t.way === a.id));
  return {
    schema: "fconc.dispatch.replan.v1",
    initial,
    selection: (Object.keys(SITES) as Site[]).map((pour) => ({ pour, trips: before.filter((t) => t.pour === pour).map((t) => ({ load: `${pour}-${t.load}`, alternative: t.way })) })),
    revisions: [{ id: "north-plant-down", freeze_until_us: us(s.at), frozen: [], scenario }],
  };
}

export async function replan(ask: Ask, s: State): Promise<Data> {
  const plan = (await ask(["dispatch", "plan", "--input", "plan.json"], { "plan.json": morning(s.gap) })).data;
  const before = trips(plan.repair?.pours ?? plan.pours);
  const r = await ask(args, { "replan.json": input(s, before) });
  const news = r.data.revisions[0];
  return {
    before,
    out: news.frozen.map((f: any) => trip(f.pour, f.trip)),
    after: trips(news.pours),
    calls: news.changes.map((c: any) => ({ was: trip(c.pour, c.previous), now: c.replacement && trip(c.pour, c.replacement) })),
    held: news.pours.filter((p: any) => p.status === "Held").map((p: any) => p.pour),
    yards: Number(news.complete_pour_yd3),
    down: outage(before, s),
  };
}
