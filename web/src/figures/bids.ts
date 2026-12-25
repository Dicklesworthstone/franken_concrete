/** `twin bids`: what California's highway agency paid for concrete in place, for a job of your size. */
import { along, chart, clamp, esc, figure, fmt, pct, reads, trace, usd, type Span } from "./lib";

interface State {
  /** The agency's code for what is built. */
  item: string;
  /** How much concrete, in tenths of a decade: 20 is 100 cubic yards. */
  size: number;
}
interface Bid {
  date: string;
  place: string;
  contract: string;
  yards: number;
  price: number;
}
interface Year {
  year: number;
  bids: number;
  low: number;
  median: number;
  high: number;
}
interface Data {
  name: string;
  since: string;
  years: Year[];
  recent: Bid[];
}

/** The items with enough recent bids to compare sizes, in the order of the list, and how each reads in a sentence. */
export const ITEMS: [code: string, name: string, phrase: string][] = [
  ["510053", "Bridge", "Bridge concrete"],
  ["510051", "Bridge footing", "Bridge footing concrete"],
  ["510054", "Bridge, with polymer fibers", "Bridge concrete with polymer fibers"],
  ["510087", "Approach slab, type R", "Approach slab concrete"],
  ["510072", "Barrier slab", "Barrier slab concrete"],
  ["510060", "Retaining wall", "Retaining wall concrete"],
  ["510090", "Box culvert", "Box culvert concrete"],
  ["510092", "Headwall", "Headwall concrete"],
  ["510094", "Drainage inlet", "Drainage inlet concrete"],
  ["401050", "Jointed plain pavement", "Concrete for jointed plain pavement"],
  ["401055", "Pavement, rapid strength", "Rapid strength concrete for pavement"],
  ["280000", "Lean concrete base", "Lean concrete base"],
  ["731504", "Curb and gutter", "Curb and gutter concrete"],
  ["731521", "Sidewalk", "Sidewalk concrete"],
  ["731623", "Curb ramp", "Curb ramp concrete"],
  ["721420", "Ditch lining", "Ditch lining concrete"],
  ["721810", "Slope paving", "Slope paving concrete"],
];
/** Caltrans's twelve districts, by their head office, and the twelfth by its county. */
const DISTRICTS = ["Eureka", "Redding", "Marysville", "Oakland", "San Luis Obispo", "Fresno", "Los Angeles", "San Bernardino", "Bishop", "Stockton", "San Diego", "Orange County"];

const X: Span = [0, 50];
const Y: Span = [1.7, 4.5];
const YEARS: Span = [1993, 2026];
const PRICES: [number, string][] = [100, 300, 1000, 3000, 10_000, 30_000].map((v) => [Math.log10(v), usd(v)]);

export const yards = (size: number) => Number((10 ** (size / 10)).toPrecision(2));
const some = (v: number) => fmt(v, v < 10 && v % 1 ? 1 : 0);
const wide = (yd: number) => clamp(10 * Math.log10(yd), ...X);
const high = (price: number) => clamp(Math.log10(price), ...Y);
const day = (date: string) => new Date(`${date}T00:00:00Z`).toLocaleString("en-US", { month: "short", day: "numeric", year: "numeric", timeZone: "UTC" });

/** The prices a quarter, half and three quarters of the way up the sorted list, by the rule of the engine's table. */
export function quarters(prices: number[]) {
  const sorted = prices.toSorted((a, b) => a - b);
  return [1, 2, 3].map((q) => sorted[Math.floor((sorted.length * q + 3) / 4) - 1]!) as [number, number, number];
}
/** The recent bids for half to twice as much concrete. */
const like = (s: State, d: Data) => d.recent.filter((b) => b.yards >= yards(s.size) / 2 && b.yards <= yards(s.size) * 2);
const ENOUGH = 5;

const dots = (bids: Bid[]) => bids.map((b) => `M${along(wide(b.yards), X)} ${+(1000 - along(high(b.price), Y)).toFixed(1)}h0`).join("");

function sizes(s: State, d: Data, near: Bid[]) {
  const [from, to] = [yards(s.size) / 2, yards(s.size) * 2].map((v) => along(wide(v), X)) as [number, number];
  const at = (price: number) => +(1000 - along(high(price), Y)).toFixed(1);
  const mid = near.length >= ENOUGH ? quarters(near.map((b) => b.price)) : null;
  return chart({
    x: X,
    y: Y,
    xs: [[0, "1"], [10, "10"], [20, "100"], [30, "1,000"], [40, "10,000"]],
    ys: PRICES,
    cls: "sizes",
    yl: `each winning bid since ${d.since}, in dollars a cubic yard`,
    xl: "cubic yards in the job",
    drag: { x: "size" },
    marks: `<path class="window" d="M${from} 0H${to}V1000H${from}Z"/><path class="far" d="${dots(d.recent.filter((b) => !near.includes(b)))}"/>${
      mid ? `<path class="half" d="M${from} ${at(mid[2])}H${to}V${at(mid[0])}H${from}Z"/>` : ""
    }<path class="near" d="${dots(near)}"/>${mid ? `<path class="mid" d="M${from} ${at(mid[1])}H${to}"/>` : ""}`,
    over: mid ? `<b class="price${s.size > 32 ? " flip" : ""}" style="left:${pct(wide(yards(s.size) * (s.size > 32 ? 0.5 : 2)), ...X)};top:${pct(high(mid[1]), Y[1], Y[0])}">${usd(mid[1])}</b>` : "",
  });
}

function history(d: Data) {
  const line = (key: "low" | "median" | "high") => d.years.map((y): [number, number] => [y.year, high(y[key])]);
  const last = d.years.at(-1)!;
  // The label stands clear of the years beneath it.
  const over = Math.max(...d.years.slice(-9).map((y) => y.high));
  return chart({
    x: YEARS,
    y: Y,
    xs: [[1993, "1993"], [2002, "2002"], [2010, "2010"], [2018, "2018"], [2026, "2026"]],
    ys: PRICES.filter((_, i) => i % 2 === 0),
    cls: "history",
    yl: "the middle price and the middle half, jobs of every size",
    marks: `<path class="half" d="${trace([...line("high"), ...line("low").reverse()], YEARS, Y)}Z"/><path class="mid" d="${trace(line("median"), YEARS, Y)}"/>`,
    over: `<b class="price flip" style="left:100%;top:${pct(high(over), Y[1], Y[0])}">${usd(last.median)}</b>`,
  });
}

const latest = (near: Bid[]) =>
  `<div class="latest"><p>${near.length ? "The latest of that size" : "None of that size yet"}</p><ol>${near
    .slice(-4)
    .reverse()
    .map((b) => `<li><span>${day(b.date)}<small>${esc(b.place)}, <span>contract ${esc(b.contract)}</span></small></span><span>${some(b.yards)} yd³</span><b>${usd(b.price)}</b></li>`)
    .join("")}</ol></div>`;

export default figure<State, Data>({
  state: { item: "510053", size: 20 },
  needs: "twin bids",
  async run(ask, s) {
    const { data } = await ask(["twin", "bids", "--item", s.item]);
    const [item] = data.items;
    return {
      name: ITEMS.find(([code]) => code === s.item)![2],
      since: data.recent_from,
      years: item.years.map((y: any) => ({ year: Number(y.year), bids: Number(y.bids), low: Number(y.low), median: Number(y.median), high: Number(y.high) })),
      recent: item.recent.map(([date, district, contract, yd3, price]: string[]) => ({ date, place: DISTRICTS[Number(district) - 1], contract, yards: Number(yd3), price: Number(price) })),
    };
  },
  show: { size: (v) => `${some(yards(v))} yd³` },
  say(s, d) {
    const [job, near] = [yards(s.size), like(s, d)];
    const span = `${some(job / 2)} to ${some(job * 2)} yd³`;
    if (near.length < ENOUGH) {
      const all = d.recent.map((b) => b.yards);
      const edge = job > Math.max(...all) ? `The largest was ${some(Math.max(...all))} yd³.` : job < Math.min(...all) ? `The smallest was ${some(Math.min(...all))} yd³.` : `Most were ${job > quarters(all)[1] ? "smaller" : "larger"}: half of all ${all.length} lay between ${some(quarters(all)[0])} and ${some(quarters(all)[2])} yd³.`;
      return `<b>${d.name}: ${near.length ? `${near.length} winning ${near.length === 1 ? "bid" : "bids"}` : "no winning bid"} for ${span} since ${d.since}.</b> ${edge}`;
    }
    const [low, middle, top] = quarters(near.map((b) => b.price));
    return `<b>${d.name} went for ${usd(middle)} a cubic yard, placed and finished, on jobs near ${some(job)} yd³.</b> That is the middle one of ${near.length} winning bids for ${span} since ${d.since}, and half of them lay between ${usd(low)} and ${usd(top)}.`;
  },
  view(s, d) {
    const [job, near] = [yards(s.size), like(s, d)];
    const mid = near.length >= ENOUGH ? quarters(near.map((b) => b.price)) : null;
    const [first, last] = [d.years[0]!, d.years.at(-1)!];
    return `<div class="bids">${sizes(s, d, near)}<div class="past">${history(d)}${latest(near)}</div></div>${reads([
      [`Jobs near ${some(job)} yd³`, mid ? usd(mid[1]) : "too few", `${near.length} of ${d.recent.length} bids since ${d.since}`],
      ["Half of them between", mid ? `${usd(mid[0])} to ${usd(mid[2])}` : "too few", "a cubic yard, in place"],
      [`${some(job)} yd³ at the middle price`, mid ? usd(job * mid[1]) : "too few", "concrete, forms, placing and finishing"],
      [`In ${first.year}`, usd(first.median), `the middle price then, ${usd(last.median)} in ${last.year}`],
    ])}`;
  },
  shot: (s) => ({ args: ["twin", "bids", "--item", s.item] }),
});
