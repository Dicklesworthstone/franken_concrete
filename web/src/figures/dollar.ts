/**
 * `twin cost`: where the money of a yard of concrete or a ton of cement goes, in dollars for the country and in shares for
 * one state, beside a map of what the states pay.
 */
import { stateName } from "../names";
import { TILES } from "../tiles";
import { esc, figure, fmt, key, reads, usd } from "./lib";

type What = "concrete" | "cement";
type On = "wage" | "power" | "materials" | "pay";
export interface State {
  what: What;
  /** What the map shows. */
  on: On;
  state: string;
}
interface Cost {
  cost: string;
  share: string;
  usd_per_yard?: string;
  usd_per_t?: [string, string];
}
interface Industry {
  places: string;
  /** Everything the plants sold, and the yards among it. */
  sales_usd: string;
  yards?: string;
  price_usd_per_yard?: string;
  price_usd_per_t?: string;
  usd_per_hour: string;
  cents_per_kwh: string;
  costs: Cost[];
}
interface Row {
  state: string;
  industry: What;
  /** Null where Census withholds a number, because it would show one company's. */
  places: string | null;
  sales_usd: string | null;
  usd_per_hour: string | null;
  cents_per_kwh: string | null;
  shares: Record<string, string | null>;
}
export interface Data {
  concrete: Industry;
  cement: Industry;
  states: Row[];
}

const NAMES: Record<string, string> = {
  materials: "Materials",
  fuels: "Fuels",
  electricity: "Electricity",
  work_let_out: "Work done by others",
  goods_sold_on: "Goods resold as they are",
  pay: "Pay",
  benefits: "Benefits",
  other_expenses: "Repairs, services and the rest",
  rent: "Rent",
  depreciation: "Depreciation",
  left: "Left over",
};
const UNIT: Record<What, string> = { concrete: "yard of concrete", cement: "ton of cement" };
/** What the map can show: its title, where a row has it, and how a number is said, in full and on a tile. */
const MAPS: Record<On, [title: string, of: (r: Row) => string | null | undefined, full: (v: number) => string, tile: (v: number) => string]> = {
  wage: ["Dollars for an hour of work", (r) => r.usd_per_hour, (v) => usd(v, 2), (v) => fmt(v)],
  power: ["Cents for a kWh of power", (r) => r.cents_per_kwh, (v) => `${fmt(v, 2)}¢`, (v) => fmt(v, 1)],
  materials: ["Materials, percent of sales", (r) => r.shares.materials, (v) => `${fmt(v, 1)}%`, (v) => fmt(v)],
  pay: ["Pay, percent of sales", (r) => r.shares.pay, (v) => `${fmt(v, 1)}%`, (v) => fmt(v)],
};
const args = ["twin", "cost"];
const told = (v: string | null | undefined, how: (v: number) => string) => (v == null ? "withheld" : how(Number(v)));
const dollars = (c: Cost) => (c.usd_per_yard ? usd(Number(c.usd_per_yard), 2) : usd(Number(c.usd_per_t![0])) + (usd(Number(c.usd_per_t![0])) === usd(Number(c.usd_per_t![1])) ? "" : `–${fmt(Number(c.usd_per_t![1]))}`));

function map(s: State, d: Data) {
  const [, of, full, short] = MAPS[s.on];
  const by = new Map(d.states.filter((r) => r.industry === s.what).map((r) => [r.state, r]));
  const values = [...by.values()].flatMap((r) => (of(r) == null ? [] : [Number(of(r))]));
  const [low, high] = [Math.min(...values), Math.max(...values)];
  const tiles = TILES.filter(([state]) => state !== "PR").map(([state, x, y]) => {
    const r = by.get(state);
    const place = `grid-area:${y + 1}/${x + 1}`;
    if (!r) return `<div class="none" style="${place}"><b>${state}</b></div>`;
    const v = of(r) == null ? undefined : Number(of(r));
    const t = v === undefined ? 0 : 12 + (74 * (v - low)) / (high - low);
    // Between the two, neither white nor dark numbers can be read well.
    const bright = t > 52;
    const tone = v === undefined ? "" : `;--t:${(bright ? Math.max(56, t) : t).toFixed(0)}%`;
    const label = `${stateName(state)}, ${v === undefined ? "withheld" : full(v)}`;
    return `<button type="button"${v === undefined ? ' class="untold"' : bright ? ' class="bright"' : ""} style="${place}${tone}" data-set="${esc(JSON.stringify({ state }))}" aria-pressed="${state === s.state}" aria-label="${esc(label)}"><b>${state}</b><span>${v === undefined ? "" : short(v)}</span></button>`;
  });
  return `<div class="tilemap">${tiles.join("")}</div>`;
}

export default figure<State, Data>({
  state: { what: "concrete", on: "wage", state: "TX" },
  needs: "twin cost",
  run: async (ask) => (await ask(args)).data,
  say(s, d) {
    const own = d[s.what];
    const of = (cost: string) => own.costs.find((c) => c.cost === cost)!;
    const share = (...costs: string[]) => `${fmt(costs.reduce((sum, c) => sum + Number(of(c).share), 0))}%`;
    // The costs are parts of everything the plants sold, which is a little more than the concrete alone.
    if (s.what === "concrete") return `<b>Plants took in ${usd(Number(own.sales_usd) / Number(own.yards), 2)} for each yard in 2022, and ${dollars(of("left"))} of it was left over.</b> Cement, stone, sand and the other materials took ${dollars(of("materials"))}, and pay ${dollars(of("pay"))}.`;
    return `<b>Of what cement plants sold in 2022, ${share("left")} was left over.</b> Fuels and electricity took ${share("fuels", "electricity")}, and materials ${share("materials")}. A ton sold for ${usd(Number(own.price_usd_per_t))}.`;
  },
  view(s, d) {
    const own = d[s.what];
    const mine = d.states.find((r) => r.state === s.state && r.industry === s.what);
    const name = stateName(s.state);
    const most = Math.max(...own.costs.map((c) => Number(c.share)), ...Object.values(mine?.shares ?? {}).map(Number));
    const at = (share: string) => `${((Number(share) / most) * 100).toFixed(1)}%`;
    const lines = own.costs
      .filter((c) => NAMES[c.cost])
      .toSorted((a, b) => Number(a.cost === "left") - Number(b.cost === "left") || Number(b.share) - Number(a.share))
      .map((c) => {
        const there = mine?.shares[c.cost];
        return `<li${c.cost === "left" ? ' class="over"' : ""}><span>${NAMES[c.cost]}</span><i><u style="width:${at(c.share)}"></u>${there == null ? "" : `<s style="left:${at(there)}"></s>`}</i><b>${dollars(c)}</b></li>`;
      });
    return `<div class="dollar"><div><p class="micro">Where the money of a ${UNIT[s.what]} goes</p><ol>${lines.join("")}</ol>${key(mine ? [["us", "The country"], ["own", `The share in ${name}`]] : [["us", "The country"]])}</div>
<div><p class="micro">${MAPS[s.on][0]}</p>${map(s, d)}</div></div>${reads([
      [`Establishments in ${name}`, mine ? told(mine.places, fmt) : "none", `of ${fmt(Number(own.places))} in the country`],
      ["They sold", mine ? told(mine.sales_usd, (v) => `$${fmt(v / 1e6)} million`) : "–", "in 2022, before delivery"],
      ["An hour of work", mine ? told(mine.usd_per_hour, MAPS.wage[2]) : "–", `${MAPS.wage[2](Number(own.usd_per_hour))} in the country`],
      ["A kWh of power", mine ? told(mine.cents_per_kwh, MAPS.power[2]) : "–", `${MAPS.power[2](Number(own.cents_per_kwh))} in the country`],
    ])}`;
  },
  shot: () => ({ args }),
});
