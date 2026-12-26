/** `twin energy`: what US cement kilns burned from 2003 to 2023, and the CO₂ of a year if one fuel had given way to another. */
import { chart, clamp, figure, fmt, pct, reads, trace, type Ask, type Span } from "./lib";

type Fuel = "coal" | "petcoke" | "tires" | "solid" | "liquid" | "oil" | "gas";
interface State {
  year: number;
  old: Fuel;
  new: Fuel;
  /** Percent of the old fuel's heat that comes from the new one. */
  part: number;
}
type Ends = [low: number, high: number];
interface Year {
  year: number;
  /** Percent of the year's heat, from the bottom of the chart to the top. */
  shares: number[];
  /** Tonnes. */
  clinker: number;
  stone: number;
  fuel: Ends;
  /** Tonnes of CO₂ for a tonne of clinker, as the plants reported it to EPA. */
  epa: number | null;
}
interface Data {
  years: Year[];
  swapped: any;
}

/** From the bottom of the chart to the top, each with its name and how it reads in a sentence. */
export const FUELS: [key: Fuel, name: string, inWords: string][] = [
  ["coal", "Coal", "coal"],
  ["petcoke", "Petroleum coke", "petroleum coke"],
  ["tires", "Old tires", "old tires"],
  ["solid", "Solid waste", "solid waste"],
  ["liquid", "Liquid waste", "liquid waste"],
  ["oil", "Fuel oil", "fuel oil"],
  ["gas", "Natural gas", "natural gas"],
];
const wordsOf = (key: Fuel) => FUELS.find(([k]) => k === key)![2];
const swaps = (s: State) => s.part > 0 && s.old !== s.new;
const args = (s: State) => ["twin", "energy", "--year", String(s.year), ...(swaps(s) ? ["--replace", s.old, "--with", s.new, "--percent", String(s.part)] : [])];
const ends = (v: string[]): Ends => [Number(v[0]), Number(v[1])];

let known: Promise<Year[]> | undefined;
const table = (ask: Ask) =>
  (known ??= ask(["twin", "energy"]).then(
    ({ data }) => {
      const heat = Object.fromEntries((data.fuels as any[]).map((f) => [f.name, (Number(f.gj[0]) + Number(f.gj[1])) / 2]));
      return (data.carbon as any[]).map((c) => {
        const burned = (data.kilns as any[]).find((k) => k.year === c.year && k.kilns === "all");
        const each = FUELS.map(([key]) => Number(burned[key]) * heat[key]!);
        const all = each.reduce((a, b) => a + b, 0);
        return { year: Number(c.year), shares: each.map((v) => (100 * v) / all), clinker: Number(c.clinker), stone: Number(c.stone), fuel: ends(c.fuel), epa: c.epa ? Number(c.epa.per_t) : null };
      });
    },
    (error) => {
      known = undefined;
      throw error;
    },
  ));

/** Tonnes as people say them. */
const tonnes = (t: number) => (t >= 999_500 ? `${fmt(t / 1e6, t < 9.95e6 ? 1 : 0)} million tonnes` : t >= 9950 ? `${fmt(Math.round(t / 1000) * 1000)} tonnes` : `${fmt(t)} tonnes`);
const share = (v: number) => `${fmt(v, v > 0.04 && v < 9.95 ? 1 : 0)}%`;
/** A change that may be known only between two ends: less, more, or either. */
function change([low, high]: Ends) {
  if (high <= 0) return { text: tonnes(-high) === tonnes(-low) ? `${tonnes(-low)} less CO₂` : `${tonnes(-high)} to ${tonnes(-low)} less CO₂`, less: true };
  if (low >= 0) return { text: tonnes(low) === tonnes(high) ? `${tonnes(high)} more CO₂` : `${tonnes(low)} to ${tonnes(high)} more CO₂`, less: false };
  return { text: `anything from ${tonnes(-low)} less CO₂ to ${tonnes(high)} more`, less: null };
}
/** An amount of a fuel in the unit it is sold by. */
const amount = (key: Fuel, [low, high]: Ends) => {
  const [per, unit, digits] = key === "gas" ? [1e6, "billion m³", 2] : key === "oil" || key === "liquid" ? [1000, "million liters", 0] : [1e6, "Mt", 2];
  const [a, b] = [fmt(low / per, digits), fmt(high / per, digits)];
  return `${a === b ? a : `${a} to ${b}`} ${unit}`;
};
const between = ([low, high]: Ends) => (fmt(low) === fmt(high) ? fmt(low) : `${fmt(low)} to ${fmt(high)}`);

const FULL = 1000;
/** What a tonne of clinker gives off: the stone's part, and the fuel's as far as it is known. */
function bar(name: string, stone: number, [low, high]: Ends, epa: number | null) {
  const wide = (kg: number) => pct(clamp(kg, 0, FULL), 0, FULL);
  return `<div class="gives"><p>${name}</p><div><i class="stone" style="width:${wide(stone)}"><b>${fmt(stone)}</b></i><i class="fire" style="width:${wide(low)}"><b>${between([low, high])}</b></i><i class="may" style="width:${wide(high - low)}"></i>${epa === null ? "" : `<u style="left:${wide(1000 * epa)}"></u>`}</div></div>`;
}

export default figure<State, Data>({
  state: { year: 2023, old: "coal", new: "gas", part: 50 },
  needs: "twin energy",
  async run(ask, s) {
    const years = await table(ask);
    return { years, swapped: swaps(s) ? (await ask(args(s))).data.swapped : null };
  },
  show: { part: (v) => `${v}%` },
  say(s, d) {
    const now = d.years.find((y) => y.year === s.year)!;
    const at = (key: Fuel, y = now) => share(y.shares[FUELS.findIndex(([k]) => k === key)]!);
    if (!d.swapped) return `<b>In ${s.year}, coal gave US cement kilns ${at("coal")} of their heat, and gas ${at("gas")}.</b> ${s.old === s.new ? "Pick two different fuels" : "Move the slider"}, and see what a swap would have changed.`;
    const { text } = change(ends(d.swapped.co2_change));
    const [low, high] = [Math.round((100 * now.stone) / (now.stone + now.fuel[1])), Math.round((100 * now.stone) / (now.stone + now.fuel[0]))];
    return `<b>Let ${wordsOf(s.new)} give ${s.part === 100 ? "all" : `${s.part}%`} of the heat that ${wordsOf(s.old)} gave in ${s.year}, and US cement gives off ${text}.</b> Whatever burns, ${low === high ? low : `${low} to ${high}`}% of it all comes out of the stone.`;
  },
  view(s, d) {
    const [first, last] = [d.years[0]!, d.years.at(-1)!];
    const [x, y]: [Span, Span] = [[first.year, last.year], [0, 100]];
    const now = d.years.find((o) => o.year === s.year)!;
    const under = (o: Year, n: number) => o.shares.slice(0, n).reduce((a, b) => a + b, 0);
    const bands = FUELS.map(([key], n) => {
      const top = d.years.map((o): [number, number] => [o.year, under(o, n + 1)]);
      const low = d.years.map((o): [number, number] => [o.year, under(o, n)]).reverse();
      return `<path class="${key}" d="${trace(top, x, y)}${trace(low, x, y).replace("M", "L")}z"/>`;
    }).join("");
    const per = (t: number) => (1000 * t) / now.clinker;
    const stone = Math.round(per(now.stone));
    const fuel: Ends = [Math.round(per(now.fuel[0])), Math.round(per(now.fuel[1]))];
    const by = d.swapped ? ends(d.swapped.co2_change) : ([0, 0] as Ends);
    const after: Ends = [Math.round(per(now.fuel[0] + by[0])), Math.round(per(now.fuel[1] + by[1]))];
    // The stack of the year once the fuels have changed places.
    const moved = d.swapped ? (now.shares[FUELS.findIndex(([k]) => k === s.old)]! * s.part) / 100 : 0;
    const then = FUELS.map(([key], n) => now.shares[n]! + (key === s.new ? moved : 0) - (key === s.old ? moved : 0));
    const of = d.swapped ? ends(d.swapped.of_all_percent) : null;
    const less = d.swapped ? change(by).less : null;
    const size = ([a, b]: Ends) => (fmt(Math.abs(a), 1) === fmt(Math.abs(b), 1) ? fmt(Math.abs(a), 1) : less === null ? `${fmt(a, 1)} to ${b > 0 ? "+" : ""}${fmt(b, 1)}` : [Math.abs(a), Math.abs(b)].toSorted((m, n) => m - n).map((v) => fmt(v, 1)).join(" to "));
    return `<div class="burns"><div>${chart({
      cls: "fuels",
      x,
      y,
      xs: d.years.filter((o) => (o.year - first.year) % 5 === 0).map((o) => [o.year, String(o.year)]),
      ys: [[0, "0%"], [50, "50%"], [100, "100%"]],
      yl: "share of the heat in US cement kilns",
      drag: { x: "year" },
      marks: `${bands}<path class="at" d="M${(((s.year - x[0]) / (x[1] - x[0])) * 1000).toFixed(1)} 0V1000"/>`,
    })}<ul class="stack" aria-hidden="true">${FUELS.map(([key, name], n) => `<li><i class="${key}"></i>${name}<b>${share(now.shares[n]!)}${moved && (key === s.old || key === s.new) ? ` <em>→ ${share(then[n]!)}</em>` : ""}</b></li>`).toReversed().join("")}</ul></div>
<div class="co2" aria-hidden="true"><p class="yl">kg of CO₂ from a tonne of clinker, ${s.year}</p>${bar("As it was", stone, fuel, now.epa)}${bar("With the swap", stone, after, null)}<ul class="key"><li><i class="stone"></i>From the stone</li><li><i class="fire"></i>From the fuel</li><li><i class="may"></i>Depends on the wastes and oil</li>${now.epa === null ? "" : '<li><i class="told"></i>What plants reported to EPA</li>'}</ul></div></div>${reads([
      [less === false ? "More CO₂" : less ? "Less CO₂" : "Change in CO₂", of ? `${size(of)}%` : "0%", "of all that US cement gave off that year", less ? "go" : undefined],
      ["Out of the fire", d.swapped ? amount(s.old, [Number(d.swapped.less), Number(d.swapped.less)]) : "nothing", `of ${wordsOf(s.old)}`],
      ["In its place", d.swapped ? amount(s.new, ends(d.swapped.more)) : "nothing", `of ${wordsOf(s.new)}`],
      ["The stone gives", `${fmt(stone)} kg`, "for every tonne of clinker"],
    ])}`;
  },
  shot: (s) => ({ args: args(s) }),
});
