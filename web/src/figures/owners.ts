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
  /** The same with a plant of two owners as half a plant for each, so that all of them make up the country. */
  part: Map<string, number>;
}
/** Plants that one company had at the end of a year and another at the end of the next. */
interface Move {
  from: string;
  to: string;
  plants: number;
  first: number;
  last: number;
}
export interface Data {
  day: string;
  plants: number;
  companies: Company[];
  years: Year[];
  moves: Move[];
}
export const FIRST = 1994;
export const LAST = 2026;
const args = (year: number) => ["twin", "owners", ...(year === LAST ? [] : ["--as-of", `${year}-12-31`])];
const on = async (ask: Ask, year: number) => {
  const { day, plants, companies } = (await ask(args(year))).data.on;
  return { day: day as string, plants: Number(plants), companies: companies.map((c: any): Company => ({ name: c.company, at: c.at })) as Company[] };
};

/** How many of the largest moves the figure tells. */
const MOVES = 6;
/** The same for every state of the figure, so it is asked for once. */
let all: Promise<{ years: Year[]; moves: Move[] }> | undefined;
const history = (ask: Ask) =>
  (all ??= (async () => {
    const years: Year[] = [];
    const moves = new Map<string, Move>();
    let before = new Map<string, string[]>();
    for (let year = FIRST; year <= LAST; year++) {
      const { plants, companies } = await on(ask, year);
      const who = new Map<string, string[]>();
      for (const c of companies) for (const [id] of c.at) who.set(id, [...(who.get(id) ?? []), c.name]);
      const part = new Map<string, number>();
      for (const names of who.values()) for (const n of names) part.set(n, (part.get(n) ?? 0) + 1 / names.length);
      years.push({ year, plants, owners: companies.length, has: new Map(companies.map((c) => [c.name, c.at.length])), part });
      for (const [id, now] of who) {
        const was = before.get(id) ?? now;
        for (const from of was.filter((n) => !now.includes(n)))
          for (const to of now.filter((n) => !was.includes(n))) {
            const m = moves.get(`${from}|${to}`) ?? { from, to, plants: 0, first: year, last: year };
            moves.set(`${from}|${to}`, { ...m, plants: m.plants + 1, last: year });
          }
      }
      before = who;
    }
    return { years, moves: [...moves.values()].sort((a, b) => b.plants - a.plants || a.first - b.first).slice(0, MOVES).sort((a, b) => a.first - b.first) };
  })().catch((e) => ((all = undefined), Promise.reject(e))));

/** A company's name as people say it. */
export const short = (name: string) => {
  if (name === "(a person)") return "A private owner";
  if (name === name.toUpperCase() && name.length > 12) name = name.toLowerCase().replace(/\b\w/g, (c) => c.toUpperCase());
  let n = name;
  for (let was = ""; n !== was; ) [was, n] = [n, n.replace(/,?\s+(Ltd|S ?A|S p A|S A A|SAB de CV|Spa|AG|Ag|PLC|Plc|Inc\.?|LLC|Corp|Company|Holdings?|Ans|Cement Co)$/, "")];
  return n === "Ash Grove Cement" ? "Ash Grove" : n === "Titan Cement International" ? "Titan" : n;
};

/**
 * The companies with a color of their own, from the bottom of the chart up. Each stands next to the one that took its plants
 * over. The colors keep this order, because neighbors in it are told apart with any kind of color vision.
 */
export const BANDS: { label: string; color: string; names: string[] }[] = [
  { label: "Holcim, now Amrize", color: "#338ced", names: ["Holcim Ltd", "Amrize Ltd"] },
  { label: "Lafarge", color: "#e76624", names: ["Lafarge S A"] },
  { label: "Cemex", color: "#00a888", names: ["Cemex S A"] },
  { label: "Southdown", color: "#d28e05", names: ["Southdown Inc"] },
  { label: "CRH", color: "#e24d8b", names: ["CRH PLC"] },
  { label: "Ash Grove", color: "#0aac23", names: ["Ash Grove Cement Company"] },
  { label: "Heidelberg", color: "#9887ef", names: ["Heidelberg Materials AG"] },
  { label: "Italcementi", color: "#eb6263", names: ["Italcementi Spa"] },
];
const PLAIN = "#dfe5ec";
const colorOf = (name: string) => BANDS.find((b) => b.names.includes(name))?.color;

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
  return `<div class="tilemap" style="--o:${colorOf(s.who) ?? PLAIN}">${TILES.map(([state, x, y]) => {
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
    .map((c) => `<li><button type="button" data-set='${esc(JSON.stringify({ who: c.name }))}' aria-pressed="${c.name === s.who}" style="--o:${colorOf(c.name) ?? (c.name === s.who ? PLAIN : "#7b8592")}"><span>${esc(short(c.name))}</span><i><u style="width:${pct(c.at.length, 0, most)}"></u></i><b>${c.at.length}</b></button></li>`)
    .join("")}</ol>`;
}

const X: Span = [FIRST, LAST];
const Y: Span = [0, 120];
/** Everybody's plants through the years, one band on the other, and the names on the bands. */
function bands(s: State, d: Data) {
  const own = colorOf(s.who) ? [] : [{ label: short(s.who), color: PLAIN, names: [s.who] }];
  let low = d.years.map(() => 0);
  const field = (from: number[], to: number[], years = d.years) => {
    const line = (v: number[]) => years.map((y): [number, number] => [y.year, v[y.year - FIRST]!]);
    return `${trace(line(to), X, Y)}${trace(line(from).reverse(), X, Y).replace("M", "L")}z`;
  };
  /** The name stands where the band leaves the most room over about as many years as it is long, and has none where that is too little. */
  const named = (label: string, from: number[], to: number[], cls = "") => {
    let best = { year: 0, floor: 0, roof: 0 };
    const half = Math.max(3, Math.round(label.length / 4));
    for (let year = FIRST + half; year <= LAST - half; year++) {
      const under = (v: number[]) => v.slice(year - half - FIRST, year + half + 1 - FIRST);
      const [floor, roof] = [Math.max(...under(from)), Math.min(...under(to))];
      if (roof - floor > best.roof - best.floor) best = { year, floor, roof };
    }
    if (best.roof - best.floor < 3) return "";
    const side = `${(label.length * 0.31).toFixed(1)}em`;
    return `<b${cls} style="left:clamp(${side},${pct(best.year, ...X)},100% - ${side});top:${pct((best.floor + best.roof) / 2, Y[1], Y[0])}">${esc(label)}</b>`;
  };
  let [marks, over, mine] = ["", "", ""];
  for (const b of [...BANDS, ...own]) {
    const high = low.map((v, i) => v + b.names.reduce((sum, n) => sum + (d.years[i]!.part.get(n) ?? 0), 0));
    const path = field(low, high);
    marks += `<path class="firm" style="fill:${b.color}" d="${path}"/>`;
    if (b.names.includes(s.who)) {
      const has = d.years.filter((y) => [y.year - 1, y.year, y.year + 1].some((v) => (high[v - FIRST] ?? 0) > (low[v - FIRST] ?? 0)));
      mine = has.length ? `<path class="mine" d="${field(low, high, has)}"/>` : "";
    }
    over += named(b.label, low, high);
    low = high;
  }
  const whole = d.years.map((y) => y.plants);
  return { marks: `<path class="firm rest" d="${field(low, whole)}"/>${marks}${mine}`, over: over + named("everybody else", low, whole, ' class="rest"') };
}
const moved = (s: State, d: Data) =>
  `<div class="passed"><p>The largest moves from one owner to another</p><div>${d.moves
    .map((m) => `<button type="button" data-set='${esc(JSON.stringify({ year: m.last, who: m.to }))}' aria-pressed="${s.year === m.last && s.who === m.to}"><span>${m.first === m.last ? m.last : `${m.first} to ${m.last}`}</span><b>${esc(short(m.from))} to ${esc(short(m.to))}</b><i>${m.plants} plants</i></button>`)
    .join("")}</div></div>`;
const when = (d: Data, year: number) => (year === LAST ? `On ${new Date(`${d.day}T12:00:00Z`).toLocaleDateString("en-US", { month: "long", day: "numeric", year: "numeric", timeZone: "UTC" })}` : `At the end of ${year}`);

export default figure<State, Data>({
  state: { year: LAST, who: "CRH PLC" },
  needs: "twin owners",
  async run(ask, s) {
    const past = await history(ask);
    return { ...(await on(ask, s.year)), ...past };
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
    const { marks, over } = bands(s, d);
    return `${chart({
      cls: "held",
      x: X,
      y: Y,
      xs: [1994, 2000, 2005, 2010, 2015, 2020, 2026].map((v): [number, string] => [v, String(v)]),
      ys: [0, 30, 60, 90, 120].map((v): [number, string] => [v, String(v)]),
      yl: "cement plants in the country, by owner",
      drag: { x: "year" },
      marks: `${marks}<path class="now" d="M${along(s.year, X)} 0V1000"/>`,
      over,
    })}${moved(s, d)}<div class="who-owns">${map(s, d)}<div><p>The largest that year. Pick one to find its plants.</p>${ranks(s, d)}</div></div>${reads([
      ["Owners", String(d.companies.length), `${start.owners} at the end of ${FIRST}`],
      ["Cement plants", String(d.plants), `${start.plants} at the end of ${FIRST}`],
      ["With the five largest", `${fmt((100 * five) / d.plants)}%`, `${five} of ${d.plants} plants`],
      [`Most that ${short(s.who)} had`, `${share(peak)} ${share(peak) === 1 ? "plant" : "plants"}`, `at the end of ${peak.year}`.replace(`the end of ${LAST}`, "the end of the record")],
    ])}`;
  },
  shot: (s) => ({ args: args(s.year) }),
});
