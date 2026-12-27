/**
 * `twin owners`: who controlled each US cement plant at the end of any year since 1994. A plant is a square in its state,
 * since many of the older ones have closed and stand on no map of today's.
 */
import { along, chart, esc, figure, fmt, pct, reads, trace, type Ask, type Span } from "./lib";

export interface State {
  year: number;
  who: string;
}
interface Company {
  name: string;
  /** Number, name and state of each plant. */
  at: [id: string, plant: string, state: string][];
}
interface Year {
  year: number;
  plants: number;
  owners: number;
  has: Map<string, number>;
}
export interface Data {
  day: string;
  plants: number;
  companies: Company[];
  years: Year[];
}
export const FIRST = 1994;
export const LAST = 2026;
const args = (year: number) => ["twin", "owners", ...(year === LAST ? [] : ["--as-of", `${year}-12-31`])];
const on = async (ask: Ask, year: number) => {
  const { day, plants, companies } = (await ask(args(year))).data.on;
  return { day: day as string, plants: Number(plants), companies: companies.map((c: any): Company => ({ name: c.company, at: c.at })) as Company[] };
};

/** The same for every state of the figure, so it is asked for once. */
let all: Promise<Year[]> | undefined;
const history = (ask: Ask) =>
  (all ??= (async () => {
    const years: Year[] = [];
    for (let year = FIRST; year <= LAST; year++) {
      const { plants, companies } = await on(ask, year);
      years.push({ year, plants, owners: companies.length, has: new Map(companies.map((c) => [c.name, c.at.length])) });
    }
    return years;
  })().catch((e) => ((all = undefined), Promise.reject(e))));

/** A company's name as people say it. */
export const short = (name: string) => {
  if (name === "(a person)") return "A private owner";
  if (name === name.toUpperCase() && name.length > 12) name = name.toLowerCase().replace(/\b\w/g, (c) => c.toUpperCase());
  let n = name;
  for (let was = ""; n !== was; ) [was, n] = [n, n.replace(/,?\s+(Ltd|S ?A|S p A|S A A|SAB de CV|Spa|AG|Ag|PLC|Plc|Inc\.?|LLC|Corp|Company|Holdings?|Ans|Cement Co)$/, "")];
  return n === "Ash Grove Cement" ? "Ash Grove" : n === "Titan Cement International" ? "Titan" : n;
};

/** The states as tiles, each about where it lies. */
export const TILES: [state: string, column: number, row: number][] = [
  ["AK", 0, 0], ["ME", 10, 0], ["VT", 9, 1], ["NH", 10, 1],
  ["WA", 0, 2], ["ID", 1, 2], ["MT", 2, 2], ["ND", 3, 2], ["MN", 4, 2], ["IL", 5, 2], ["WI", 6, 2], ["MI", 7, 2], ["NY", 8, 2], ["RI", 9, 2], ["MA", 10, 2],
  ["OR", 0, 3], ["NV", 1, 3], ["WY", 2, 3], ["SD", 3, 3], ["IA", 4, 3], ["IN", 5, 3], ["OH", 6, 3], ["PA", 7, 3], ["NJ", 8, 3], ["CT", 9, 3],
  ["CA", 0, 4], ["UT", 1, 4], ["CO", 2, 4], ["NE", 3, 4], ["MO", 4, 4], ["KY", 5, 4], ["WV", 6, 4], ["VA", 7, 4], ["MD", 8, 4], ["DE", 9, 4],
  ["AZ", 1, 5], ["NM", 2, 5], ["KS", 3, 5], ["AR", 4, 5], ["TN", 5, 5], ["NC", 6, 5], ["SC", 7, 5],
  ["OK", 3, 6], ["LA", 4, 6], ["MS", 5, 6], ["AL", 6, 6], ["GA", 7, 6],
  ["HI", 0, 7], ["TX", 3, 7], ["FL", 8, 7], ["PR", 10, 7],
];

function map(s: State, d: Data) {
  const by = new Map<string, Map<string, { plant: string; who: string[] }>>();
  for (const c of d.companies)
    for (const [id, plant, state] of c.at) {
      const here = by.get(state) ?? by.set(state, new Map()).get(state)!;
      const p = here.get(id);
      if (p) p.who.push(c.name);
      else here.set(id, { plant, who: [c.name] });
    }
  return `<div class="tilemap">${TILES.map(([state, x, y]) => {
    const here = [...(by.get(state)?.values() ?? [])].sort((a, b) => Number(b.who.includes(s.who)) - Number(a.who.includes(s.who)));
    return `<div${here.length ? "" : ' class="none"'} style="grid-area:${y + 1}/${x + 1}"><b>${state}</b>${here.length ? `<span>${here.map((p) => `<i${p.who.includes(s.who) ? ' class="his"' : ""} title="${esc(`${p.plant}: ${p.who.map(short).join(" and ")}`)}"></i>`).join("")}</span>` : ""}</div>`;
  }).join("")}</div>`;
}

const SHOWN = 8;
function ranks(s: State, d: Data) {
  const most = d.companies[0]!.at.length;
  const top = d.companies.slice(0, SHOWN);
  const his = d.companies.find((c) => c.name === s.who);
  if (!top.includes(his!)) top.splice(his ? SHOWN - 1 : SHOWN, 1, his ?? { name: s.who, at: [] });
  return `<ol class="ranked">${top
    .map((c) => `<li><button type="button" data-set='${esc(JSON.stringify({ who: c.name }))}' aria-pressed="${c.name === s.who}"><span>${esc(short(c.name))}</span><i><u style="width:${pct(c.at.length, 0, most)}"></u></i><b>${c.at.length}</b></button></li>`)
    .join("")}</ol>`;
}

const X: Span = [FIRST, LAST];
const Y: Span = [0, 125];
const when = (d: Data, year: number) => (year === LAST ? `On ${new Date(`${d.day}T12:00:00Z`).toLocaleDateString("en-US", { month: "long", day: "numeric", year: "numeric", timeZone: "UTC" })}` : `At the end of ${year}`);

export default figure<State, Data>({
  state: { year: LAST, who: "CRH PLC" },
  needs: "twin owners",
  async run(ask, s) {
    const years = await history(ask);
    return { ...(await on(ask, s.year)), years };
  },
  show: { year: (v) => (v === LAST ? "today" : `end of ${v}`) },
  say(s, d) {
    const his = d.companies.find((c) => c.name === s.who);
    const states = new Set(his?.at.map((p) => p[2])).size;
    const name = short(s.who);
    return `<b>${when(d, s.year)}, ${d.companies.length} owners had the country’s ${d.plants} cement plants.</b> ${his ? `${name} had ${his.at.length} of them, in ${states === 1 ? "one state" : `${states} states`}.` : `${name} had none.`}`;
  },
  view(s, d) {
    const five = new Set(d.companies.slice(0, 5).flatMap((c) => c.at.map((p) => p[0]))).size;
    const [start, peak] = [d.years[0]!, d.years.reduce((a, b) => ((b.has.get(s.who) ?? 0) > (a.has.get(s.who) ?? 0) ? b : a))];
    const share = (y: Year) => y.has.get(s.who) ?? 0;
    const area = (of: (y: Year) => number) => `${trace(d.years.map((y): [number, number] => [y.year, of(y)]), X, Y)}L1000 1000L0 1000z`;
    return `<div class="who-owns">${map(s, d)}<div><p>The largest that year. Pick one to find its plants.</p>${ranks(s, d)}</div></div>${chart({
      cls: "held",
      x: X,
      y: Y,
      xs: [1994, 2000, 2005, 2010, 2015, 2020, 2026].map((v): [number, string] => [v, String(v)]),
      ys: [0, 25, 50, 75, 100, 125].map((v): [number, string] => [v, String(v)]),
      yl: `cement plants in the country, and ${esc(short(s.who))}’s part of them`,
      drag: { x: "year" },
      marks: `<path class="every" d="${area((y) => y.plants)}"/><path class="his" d="${area(share)}"/><path class="now" d="M${along(s.year, X)} 0V1000"/>`,
    })}${reads([
      ["Owners", String(d.companies.length), `${start.owners} at the end of ${FIRST}`],
      ["Cement plants", String(d.plants), `${start.plants} at the end of ${FIRST}`],
      ["With the five largest", `${fmt((100 * five) / d.plants)}%`, `${five} of ${d.plants} plants`],
      [`Most that ${short(s.who)} had`, `${share(peak)} ${share(peak) === 1 ? "plant" : "plants"}`, `at the end of ${peak.year}`.replace(`the end of ${LAST}`, "the end of the record")],
    ])}`;
  },
  shot: (s) => ({ args: args(s.year) }),
});
