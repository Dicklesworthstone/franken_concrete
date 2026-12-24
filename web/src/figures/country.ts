/**
 * `twin bounds` on two federal records. USGS prints how much clinker each district made in 2023. EPA prints how much
 * carbon dioxide each plant gave off. Making a tonne of clinker gives off at least so much gas, so each plant's gas caps
 * its clinker, the district total pins what is left, and the engine works out exactly how far each plant can move.
 * Beside that stands what other federal files hold on the chosen plant.
 */
import { points, records, type Country, type Plant } from "../records";
import { esc, figure, fmt, num, pct } from "./lib";

export interface State {
  /** The plant looked at, as "City, ST". */
  plant: string;
  look: "country" | "plant";
  /** Hundredths of a tonne of carbon dioxide that every tonne of clinker gives off, at the least. */
  gas: number;
  terminals: boolean;
  ash: boolean;
  yards: boolean;
}
interface Found {
  /** Tonnes of clinker, low and high, for each plant in the record's order. */
  bounds: [low: number, high: number][] | null;
  /** How many rows the proof of a contradiction adds together. */
  proof: number;
  digest: string;
}
/** What the federal files hold on one plant. */
interface Card {
  owner?: string;
  /** The day its kiln was given up, for a plant that has closed since. */
  closed?: string;
  fuels: string;
  /** Hours that each stack ran in 2023. */
  hours: number[];
  /** Tonnes of carbon dioxide by year. */
  gas: [year: number, tonnes: number][];
  weather?: { low: number; high: number; cold: number; hot: number; station: string; miles: number };
  terminal?: { name: string; miles: number };
  /** Places within `NEAR` miles that mix concrete. */
  yards: number;
}
export interface Data {
  c: Country;
  card: Card;
  found: (Found | undefined)[];
}

const MILE = 1609.344;
const NEAR = 60;
/** Metres between two places over a round earth. */
const between = (a: { latitude: string; longitude: string }, b: { latitude: string; longitude: string }) => {
  const [p, q, turn] = [a.latitude, b.latitude, Number(b.longitude) - Number(a.longitude)].map((v) => (Number(v) * Math.PI) / 180) as [number, number, number];
  return 12_742_000 * Math.asin(Math.sqrt(Math.sin((q - p) / 2) ** 2 + Math.cos(p) * Math.cos(q) * Math.sin(turn / 2) ** 2));
};
const SHORT: Record<string, string> = { Ap: "airport", Rgnl: "Regional", Muni: "Municipal", Intl: "International", Dwtn: "Downtown", Co: "County", Llc: "LLC", Lp: "LP", Usa: "USA", Us: "US", Gcc: "GCC", Afb: "AFB" };
/** The federal files write names in capitals. */
export const calm = (name: string) =>
  name
    .toLowerCase()
    .replace(/(^|[\s\-(/.,])([a-z])/g, (_, before, letter) => before + letter.toUpperCase())
    .replace(/\b[A-Z][a-z]+\b/g, (word) => SHORT[word] ?? word);

async function look(id: string): Promise<Card> {
  const [twin, sky, depots, mixers] = await Promise.all([records.load("plants"), records.load("weather"), records.load("terminals"), records.load("yards")]);
  const open = twin.plants.find((p: any) => p.msha_id === id);
  const p = open ?? twin.kilns_closed.find((k: any) => k.msha_id === id);
  const stacks: any[] = p.stacks_2023 ?? [];
  const near = sky.plants.find((w: any) => w.msha_id === id);
  const station = near && sky.stations.find((w: any) => w.station === near.station);
  const months = (key: string): number[] => station.months.map((m: any) => Number(m[key]));
  const F = (c: number) => (c * 9) / 5 + 32;
  const sum = (list: number[]) => list.reduce((a, b) => a + b, 0);
  const listed = open ? depots.terminals.filter((t: any) => t.latitude && t.status === "reported").map((t: any) => ({ name: calm(t.name), miles: between(p, t) / MILE })) : [];
  return {
    owner: open?.controller,
    closed: p.abandoned_on,
    fuels: [...new Set(stacks.flatMap((k) => k.fuels ?? []))].join("; "),
    // Two stacks of one kiln report the same hours.
    hours: [...new Map(stacks.map((k) => [`${k.units} ${k.hours}`, Number(k.hours)])).values()],
    gas: p.co2_by_year_t.map(([year, tonnes]: [string, string]) => [Number(year), Number(tonnes)]),
    weather: station && {
      low: F(Math.min(...months("low_c"))),
      high: F(Math.max(...months("high_c"))),
      cold: sum(months("cold_h")),
      hot: sum(months("hot_h")),
      station: calm(station.name),
      miles: Number(near.metres) / MILE,
    },
    terminal: listed.sort((a: any, b: any) => a.miles - b.miles)[0],
    yards: points(mixers.at).filter(([x, y]) => between(p, { longitude: String(x / 100), latitude: String(y / 100) }) < NEAR * MILE).length,
  };
}

export const called = (p: Plant) => `${p[0]}, ${p[1]}`;
const chosen = (c: Country, s: State) => c.plants.findIndex((p) => called(p) === s.plant);
const inside = (c: Country, d: number) => c.plants.filter((p) => p[5] === d);
const input = (c: Country, d: number, gas: number) => {
  const plants = inside(c, d);
  const ids = plants.map(called);
  const [name, , , clinker] = c.districts[d]!;
  return {
    schema: "fconc.twin.bounds.v1",
    basis: { quantity: "PeriodOutput", product: "Clinker", unit: "MetricTonne", period_start_us: "1672531200000000", period_end_us: "1704067200000000", population: name },
    assets: plants.map((p, i) => ({ id: ids[i], upper: String(Math.floor((p[4] * 100) / gas)) })),
    disclosures: [{ id: "usgs-district-total", coefficients: plants.map(() => "1"), value: String(clinker * 1000), noise_variance: "0", provenance_cluster: "5".repeat(64), scope_evidence: "USGS Minerals Yearbook 2023, table 5" }],
    functionals: plants.map((_, i) => ({ id: ids[i], coefficients: plants.map((_, j) => (i === j ? "1" : "0")) })),
    max_pivots_per_endpoint: "256",
  };
};
const mt = (v: number) => (v / 1e6).toFixed(2);
/** The last answers, so that another plant or layer at the same gas asks about its own district only. */
let kept: { gas: number; found: Data["found"] } = { gas: NaN, found: [] };

export default figure<State, Data>({
  state: { plant: "Bloomsdale, MO", look: "country", gas: 75, terminals: false, ash: false, yards: false },
  crew: true,
  async run(ask, s) {
    const c = await records.load("country");
    const [, , , , , mine, id] = c.plants[chosen(c, s)]!;
    const card = look(id);
    const found: Data["found"] = kept.gas === s.gas ? [...kept.found] : c.districts.map(() => undefined);
    const solve = async (to: typeof ask, d: number) => {
      const { data } = await to(["twin", "bounds", "--input", "district.json"], { "district.json": input(c, d, s.gas) });
      const first = data.results[0];
      found[d] = { bounds: first.interval ? data.results.map((r: any) => [num(r.interval.lower), num(r.interval.upper)]) : null, proof: first.certificate?.row_multipliers?.length ?? 0, digest: data.input_digest ?? "" };
    };
    // The rest of the country is shared out between the engines. The chosen district comes last, so its time is the one shown.
    const rest = c.districts.map((_, d) => d).filter((d) => d !== mine && !found[d]);
    const crew = ask.crew ?? [ask];
    await Promise.all(
      crew.map(async (to) => {
        for (let d; (d = rest.shift()) !== undefined; ) await solve(to, d);
      }),
    );
    await solve(ask, mine);
    kept = { gas: s.gas, found };
    return { c, card: await card, found };
  },
  show: { gas: (v) => `${(v / 100).toFixed(2)} t` },
  say(s, { c, found }) {
    const me = c.plants[chosen(c, s)]!;
    const [name, , plants, clinker] = c.districts[me[5]]!;
    const f = found[me[5]]!;
    const gas = (s.gas / 100).toFixed(2);
    const here = inside(c, me[5]);
    if (!f.bounds)
      return `<b>${esc(name)}: at ${gas} t of gas a tonne, the two records can’t both be right.</b> USGS counted ${fmt(clinker / 1000, 2)} million tonnes${plants === here.length ? "" : ` from ${plants} plants, and EPA lists ${here.length}`}. The engine proves the clash by adding up ${f.proof} rows.`;
    const [low, high] = f.bounds[here.indexOf(me)]!;
    return low === high
      ? `<b>${esc(s.plant)} made exactly ${mt(low)} million tonnes.</b> The records leave no other answer, as long as each tonne gave off at least ${gas} t of CO₂.`
      : `<b>${esc(s.plant)} made ${mt(low)} to ${mt(high)} million tonnes.</b> ${low > 0 ? `Neither federal table prints that. The two together allow nothing else, as long as each tonne gave off at least ${gas} t of CO₂.` : "Raise the gas per tonne and watch it close in."}`;
  },
  view(s, { c, card, found }) {
    const me = c.plants[chosen(c, s)]!;
    const here = inside(c, me[5]);
    const { bounds } = found[me[5]]!;
    const [name, , plants] = c.districts[me[5]]!;
    const top = Math.max(...here.map((p) => (p[4] * 100) / 51));
    const cap = (p: Plant) => (p[4] * 100) / s.gas;
    const range = (p: Plant) => bounds?.[here.indexOf(p)] ?? [0, cap(p)];
    const reads = ([low, high]: [number, number]) => (mt(low) === mt(high) ? mt(low) : `${mt(low)}–${mt(high)}`);
    // The chosen plant, then the largest others of its district.
    const rows = [me, ...here.filter((p) => p !== me)].slice(0, 5);
    const most = Math.max(...card.gas.map(([, t]) => t));
    const [[from], [to, latest]] = [card.gas[0]!, card.gas.at(-1)!];
    const line = (label: string, value: string, note = "") => `<div><dt>${label}</dt><dd>${value}${note ? `<small>${note}</small>` : ""}</dd></div>`;
    const w = card.weather;
    return `<div class="tally"><b class="${bounds ? "go" : "no"}">${bounds ? reads(range(me)) : "✕"}</b><span>${bounds ? "million tonnes of clinker in 2023, worked out by the engine" : plants === here.length ? "The two records can’t both be right at this much gas" : `USGS counts ${plants} plants, EPA lists ${here.length}`}</span></div>
<ul class="spans ranges">${rows
      .map((p) => {
        const [low, high] = range(p);
        return `<li><button type="button" data-set="${esc(JSON.stringify({ plant: called(p) }))}"${p === me ? ' aria-current="true"' : ""}>${esc(called(p))}</button><em>${bounds ? reads([low, high]) : `≤ ${mt(cap(p))}`}</em><div aria-hidden="true"><s style="width:${pct(cap(p), 0, top)}"></s><i class="${bounds ? "" : "no"}" style="left:${pct(low, 0, top)};width:max(3px,${pct(high - low, 0, top)})"></i></div></li>`;
      })
      .join("")}${here.length > 5 ? `<li class="none">and ${here.length - 5} more in ${esc(name)}</li>` : ""}</ul>
<div class="years"><p>CO₂ reported each year<b>${mt(latest)} Mt in ${to}</b></p><div aria-hidden="true">${Array.from({ length: to - from + 1 }, (_, i) => {
      const t = card.gas.find(([year]) => year === from + i)?.[1];
      return t === undefined ? "<s></s>" : `<i style="--f:${(t / most).toFixed(3)}"></i>`;
    }).join("")}</div><p aria-hidden="true"><span>${from}</span><span>${to}</span></p></div>
<dl class="record">${card.owner ? line("Owner", esc(card.owner)) : ""}${card.closed ? line("Closed", esc(card.closed)) : ""}${card.fuels ? line("Burns", esc(card.fuels)) : ""}${card.hours.length ? line("Stacks ran", `${card.hours.slice(0, 3).map((h) => `${fmt(h)} h`).join(", ")}${card.hours.length > 3 ? ` and ${card.hours.length - 3} more` : ""}`) : ""}${card.terminal ? line("Listed terminal", `${fmt(card.terminal.miles)} mi away`, esc(card.terminal.name)) : ""}${line("Ready-mix yards", `${fmt(card.yards)} within ${NEAR} mi`, "with a permit in force or a report at EPA")}${w ? line("2023 weather", `${fmt(w.low)} to ${fmt(w.high)} °F`, `${fmt(w.cold)} h at 40 °F or colder, ${fmt(w.hot)} h above 90. Measured at ${esc(w.station)}, ${fmt(w.miles)} mi from the plant.`) : ""}</dl>`;
  },
  shot: (s, { c }) => ({ args: ["twin", "bounds", "--input", "district.json"], files: { "district.json": input(c, c.plants[chosen(c, s)]![5], s.gas) } }),
  scene: (s, { c, found }) => ({
    plant: chosen(c, s),
    look: s.look,
    terminals: s.terminals,
    ash: s.ash,
    yards: s.yards,
    // Thousands of tonnes, in the record's order.
    plants: c.plants.map((p) => {
      const b = found[p[5]]?.bounds?.[inside(c, p[5]).indexOf(p)];
      return b ? b.map((v) => Math.round(v / 1000)) : [0, Math.round((p[4] * 100) / s.gas / 1000)];
    }),
    clash: found.flatMap((f, d) => (f && !f.bounds ? [d] : [])),
  }),
});
