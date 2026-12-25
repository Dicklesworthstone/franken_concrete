/**
 * `twin route`: what a tonne of cement costs to bring from a plant or port to a county, by truck all the way, or by barge or
 * train to a terminal and on by truck. It is a view of the haul's figure (`figures/haul.ts`), which asks and draws with it.
 */
import type { Carrier, Costs } from "./client/labs/haul-cost";
import { type Ask, esc, fmt, usd } from "./figures/lib";
import { port, site, stateName } from "./names";

export interface Asked {
  /** A plant's or port's id, or `any`: whichever is the cheapest for each county. */
  from: string;
  /** The five digits of a county, or `all`. */
  to: string;
  /** What a county is called that was pressed on the map. Few of the 3,108 are in the list. */
  called: string;
  /** The year whose rates are used. */
  year: string;
  /** Trucks at so many percent of that year's rate, and dollars a tonne that a terminal charges. */
  truck: number;
  fee: number;
}
type By = Carrier | "truck";
interface Place {
  id: string;
  /** With its state. */
  name: string;
  port: boolean;
}
interface Way {
  by: By;
  dollars: number;
  /** Where the truck takes over, and how far it is there. */
  stop?: { id: string; name: string };
  km: number;
  truckKm: number;
  /** What the terminal could charge before the truck is as cheap. */
  spare?: number;
}
export interface Freight {
  /** For every county in the table's order: its code, dollars, carrier, place and terminal. */
  map: Map<string, [dollars: number, by: By, place: string, stop: string | null]>;
  codes: string[];
  /** Tonnes that all counties use, and those that a tonne reaches for up to so many dollars. */
  tonnes: number;
  within: [dollars: number, tonnes: number][];
  /** With no place chosen: the mean, how much would come by which carrier, and who is the cheapest for most. */
  nation?: { mean: number; by: Record<By, number>; first: (Place & { tonnes: number })[] };
  /** With one chosen: the counties that nobody reaches for less, and the terminals that its cheapest ways go through. */
  only?: Place & { first: { counties: number; tonnes: number }; stops: { name: string; by: By; tonnes: number }[] };
  /** With a county chosen: its name, and its ways, the cheapest first. */
  county?: { code: string; name: string; tonnes: number; ways: (Way & { place: Place })[] };
}

const place = (o: any): Place => ({ id: o.id, name: (o.kind === "port" ? port : site)(o.name, o.state), port: o.kind === "port" });
const way = (w: any): Way => ({
  by: w.way,
  dollars: Number(w.dollars_per_t),
  ...(w.terminal ? { stop: { id: w.terminal.id, name: site(w.terminal.name, w.terminal.state) } } : {}),
  km: Number(w.km ?? 0),
  truckKm: Number(w.truck_km),
  ...(w.terminal_may_cost == null ? {} : { spare: Number(w.terminal_may_cost) }),
});
const bands = (list: any[]): [number, number][] => list.map((b) => [Number(b.dollars_per_t), Number(b.tons)]);

/** The answers so far. The engine reads its whole table for each, and people go back and forth. */
const had = new Map<string, any>();
const asked = async (ask: Ask, args: string[]) => {
  const key = args.join(" ");
  let data = had.get(key);
  if (!data) {
    data = (await ask(args)).data;
    if (had.size > 30) had.delete(had.keys().next().value!);
    had.set(key, data);
  }
  return data;
};
/** The percentages of a year's rates, once the engine has said them. */
const years = new Map<string, Record<By, number>>();

/** The command behind a view. */
export const freightArgs = (s: Asked) => {
  const of = years.get(s.year) ?? { truck: 100, rail: 100, barge: 100 };
  const rates = { truck: Math.round((of.truck * s.truck) / 100), rail: of.rail, barge: of.barge };
  return [
    ...["twin", "route"],
    ...(s.from === "any" ? [] : ["--from", s.from]),
    ...(s.to === "all" ? [] : ["--to", s.to]),
    ...(s.fee ? ["--terminal", String(s.fee)] : []),
    ...Object.entries(rates).flatMap(([by, percent]) => (percent === 100 ? [] : [`--${by}`, String(percent)])),
  ];
};

export async function freight(ask: Ask, s: Asked): Promise<Freight> {
  const usual = await asked(ask, ["twin", "route"]);
  for (const y of usual.rates.years) years.set(y.year, { truck: Number(y.truck), rail: Number(y.rail), barge: Number(y.barge) });
  const d = await asked(ask, freightArgs({ ...s, to: "all" }));
  const base: Freight = {
    map: new Map(d.map.map(([code, dollars, by, from, stop]: any[]) => [code, [Number(dollars), by, from, stop]])),
    codes: usual.map.map((row: any[]) => row[0]),
    tonnes: Number(usual.nation.tons),
    within: bands((d.nation ?? d).within),
  };
  if (d.nation)
    base.nation = {
      mean: Number(d.nation.dollars_per_t),
      by: Object.fromEntries(d.nation.ways.map((w: any) => [w.way, Number(w.tons)])) as Record<By, number>,
      first: d.places.map((p: any) => ({ ...place(p), tonnes: Number(p.cheapest_for.tons) })).sort((a: any, b: any) => b.tonnes - a.tonnes),
    };
  else
    base.only = {
      ...place(d.from),
      first: { counties: Number(d.cheapest_for.counties), tonnes: Number(d.cheapest_for.tons) },
      stops: d.terminals.map((t: any) => ({ name: site(t.name, t.state), by: t.way, tonnes: Number(t.tons) })),
    };
  if (s.to !== "all") {
    const c = await asked(ask, freightArgs(s));
    const list: any[] = c.ways ?? c.places;
    base.county = {
      code: s.to,
      name: `${c.to.name}, ${stateName(c.to.state)}`,
      tonnes: Number(c.to.tons),
      // A way over a lake or the sea has a length, and nobody publishes what it costs.
      ways: list.filter((w) => w.dollars_per_t !== null).map((w) => ({ ...way(w), place: place(c.from ?? w) })),
    };
  }
  return base;
}

/* ---------- In words ---------- */
const NOUN: Record<By, string> = { truck: "truck", barge: "barge", rail: "train" };
const money = (v: number) => usd(v, 2);
/** In the middle of a sentence. */
const the = (p: Place) => (p.port ? `the ${p.name}` : p.name);
/** With a space that keeps the unit on its line. */
const km = (v: number) => `${fmt(v)}\u00a0km`;
const mt = (tonnes: number) => fmt(tonnes / 1e6, tonnes < 9.95e5 ? 2 : 1);
const near = (f: Freight, dollars = 20) => f.within.find(([d]) => d === dollars)![1];
const course = (w: Way) => (w.stop ? `${km(w.km)} by ${NOUN[w.by]} to ${w.stop.name}, then ${km(w.truckKm)} by truck` : `${km(w.truckKm)} by truck`);

export function sayFreight(s: Asked, f: Freight): string {
  const { county, nation, only } = f;
  if (county) {
    const [best, next] = county.ways;
    if (!best) return `<b>No way was measured from ${esc(only ? the(only) : "any plant or port")} to ${esc(county.name)}.</b> Roads are measured up to 600 km from a plant or port and up to 240 km from a terminal.`;
    if (only) {
      const others = county.ways.slice(1).map((w) => `by ${NOUN[w.by]}${w.by === "truck" ? " all the way" : ""} for ${money(w.dollars)}`);
      return `<b>From ${esc(the(only))} to ${esc(county.name)}, a tonne costs ${money(best.dollars)} by ${NOUN[best.by]}.</b> That’s ${esc(course(best))}.${others.length ? ` It could also come ${others.join(", or ")}.` : ""}`;
    }
    return `<b>A tonne reaches ${esc(county.name)}, for ${money(best.dollars)} at the least.</b> It comes from ${esc(the(best.place))}: ${esc(course(best))}.${next ? ` The next best is ${esc(the(next.place))}, for ${money(next.dollars)}.` : ""}`;
  }
  if (only)
    return `<b>From ${esc(the(only))}, $20 a tonne reaches ${mt(near(f))} million tonnes of the country’s demand.</b> ${only.first.counties ? `For ${fmt(only.first.counties)} ${only.first.counties === 1 ? "county" : "counties"} nobody can bring it for less.` : "Some other plant or port can reach each county for less."} Press a county for its ways.`;
  const share = (by: By) => fmt((nation!.by[by] / f.tonnes) * 100);
  return `<b>Bringing an average tonne of cement to its county costs at least ${money(nation!.mean)}.</b> That is at the public rates of ${s.year}${s.truck === 100 ? "" : `, with trucks at ${s.truck}%`}. If every county took its cheapest way, trucks alone would bring ${share("truck")}% and barges ${share("barge")}%. Press a plant, a port or a county.`;
}

/* ---------- Beside the map ---------- */
/** Up to $10, 20, 30, 40, 50 and beyond, in the colours of the map. */
const reach = (f: Freight, title: string, share: string) => {
  const steps = [...f.within.map(([, t]) => t), f.tonnes];
  return `<div class="reach"><p>${title}<b>${share}</b></p><div aria-hidden="true"><div>${steps.map((t, i) => `<i style="--w:${(((t - (steps[i - 1] ?? 0)) / f.tonnes) * 100).toFixed(2)}%"></i>`).join("")}</div></div><p class="ticks" aria-hidden="true">${["$10", "20", "30", "40", "50", "more"].map((t, i) => `<span class="far${i}">${t}</span>`).join("")}</p></div>`;
};
const button = (set: object, text: string) => `<button type="button" data-set="${esc(JSON.stringify(set))}">${esc(text)}</button>`;
const row = (name: string, value: string, share: number, cls = "") => `<li>${name}<em>${value}</em><div aria-hidden="true"><i${cls ? ` class="${cls}"` : ""} style="width:${(share * 100).toFixed(1)}%"></i></div></li>`;
const list = (title: string, note: string, rows: string[]) => `<div class="ranking"><p>${title}<span>${note}</span></p><ul class="spans ranges">${rows.join("")}</ul></div>`;
const back = (set: object, text: string) => `<button type="button" class="reopen" data-set="${esc(JSON.stringify(set))}">${text}</button>`;

export function viewFreight(_: Asked, f: Freight): string {
  const { county, nation, only } = f;
  if (county) {
    const [best] = county.ways;
    const most = Math.max(...county.ways.slice(0, 5).map((w) => w.dollars));
    const all = back({ to: "all" }, "See the whole country");
    if (!best) return `<div class="tally"><b class="no">None</b><span>of the ways measured leads there. ${all}</span></div>`;
    const tally = `<div class="tally"><b class="go">${money(best.dollars)}</b><span>is the least that a tonne costs ${only ? `from there to ${esc(county.name)}` : `to bring to ${esc(county.name)}`}. ${all}</span></div>`;
    if (!only)
      return `${tally}${list(
        "The cheapest to bring it",
        "a tonne",
        county.ways.slice(0, 5).map((w) => row(button({ from: w.place.id }, w.place.name), `${money(w.dollars)}<small> by ${NOUN[w.by]}</small>`, w.dollars / most, w.by)),
      )}`;
    const spare = county.ways.find((w) => w.spare !== undefined && w.spare > 0);
    return `${tally}${list(
      `From ${esc(the(only))}`,
      "a tonne",
      county.ways.map((w) => row(`<span>By ${NOUN[w.by]} <small>${w.stop ? `${km(w.km)}, then ${km(w.truckKm)} by truck` : `${km(w.truckKm)}, all the way`}</small></span>`, money(w.dollars), w.dollars / most, w.by)),
    )}${spare ? `<div class="record"><p>What ${esc(spare.stop!.name)} could charge before the truck is as cheap</p><dl><div><dt>A tonne</dt><dd><b>${money(spare.spare!)}</b></dd></div></dl></div>` : ""}<div class="record"><dl><div><dt>${back({ from: "any" }, "Compare every plant and port")}</dt><dd></dd></div></dl></div>`;
  }
  const portion = (t: number) => `${fmt((t / f.tonnes) * 100)}%`;
  if (only) {
    const top = only.stops.slice(0, 5);
    return `<div class="tally"><b class="go">${mt(near(f))}<small>Mt</small></b><span>of cement a year is used where ${only.port ? "this port" : "this plant"} can bring a tonne for $20 or less. ${back({ from: "any" }, "See all")}</span></div>
${reach(f, "Of the country’s cement", portion(near(f)))}
${top.length ? list("Terminals that reach the most", "million tonnes", top.map((t) => row(`<span>${esc(t.name)} <small>by ${NOUN[t.by]}</small></span>`, mt(t.tonnes), t.tonnes / top[0]!.tonnes, t.by))) : ""}`;
  }
  const carried = (["truck", "barge", "rail"] as const).map((by) => [by, nation!.by[by]] as const);
  const first = nation!.first.slice(0, 4);
  return `<div class="tally"><b class="go">${money(nation!.mean)}</b><span>is the least an average tonne costs to bring to its county</span></div>
${reach(f, "Costs $20 or less", portion(near(f)))}
${list("How it would come", "million tonnes", carried.map(([by, t]) => row(`<span>${by === "truck" ? "Truck all the way" : by === "barge" ? "Barge, then truck" : "Train, then truck"}</span>`, mt(t), t / f.tonnes, by)))}
${list("Cheapest for the most cement", "million tonnes", first.map((p) => row(button({ from: p.id }, p.name), mt(p.tonnes), p.tonnes / first[0]!.tonnes)))}`;
}

/* ---------- For the stage ---------- */
export interface FreightScene extends Costs {
  codes: string[];
  /** What the labels say: a plant or port with its state, a county, and the best way's terminal. */
  names: { from?: [string, string]; county?: [string, string]; stop?: [id: string, name: string, said: string]; first?: [id: string, name: string, tonnes: string][] };
}
export function sceneFreight(f: Freight): FreightScene {
  const { county, only, nation } = f;
  const ways = county?.ways.slice(0, only ? 3 : 5) ?? [];
  const best = ways[0];
  const index = new Map(f.codes.map((code, i) => [code, i]));
  return {
    codes: f.codes,
    dollars: f.codes.map((code) => f.map.get(code)?.[0] ?? null),
    ways: county ? [] : [...f.map].flatMap(([code, [, by, from, stop]]) => (by === "truck" || !stop ? [] : [[index.get(code)!, by, from, stop] as Costs["ways"][number]])),
    legs: ways.flatMap((w) => (w.by === "truck" || !w.stop ? [] : [[w.by, w.place.id, w.stop.id] as Costs["legs"][number]])),
    trucks: [...new Set(ways.map((w) => w.stop?.id ?? w.place.id))],
    ...(only ? { from: only.id } : {}),
    ...(county ? { county: index.get(county.code)! } : {}),
    names: {
      ...(only ? { from: [only.name, county ? "" : `${mt(near(f))} Mt for $20 or less`] } : best && county ? { from: [best.place.name, "the cheapest"] } : {}),
      ...(county && best ? { county: [county.name, `${money(best.dollars)} a tonne`] } : county ? { county: [county.name, "no way measured"] } : {}),
      ...(best?.stop ? { stop: [best.stop.id, best.stop.name, `${km(best.km)} by ${NOUN[best.by]}`] } : {}),
      ...(nation && !county ? { first: nation.first.slice(0, 4).map((p) => [p.id, p.name, `cheapest for ${mt(p.tonnes)} Mt`] as [string, string, string]) } : {}),
    },
  };
}
