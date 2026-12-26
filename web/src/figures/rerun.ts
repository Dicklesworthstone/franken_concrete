/**
 * `twin run`: two years of the country's cement, month by month, worked out from what each area wants. A run from the
 * past stands beside what USGS counted, and one with a change beside the same run without it.
 */
import { clear, districts, mills, states, tall, wide } from "../districts";
import { originName, stateName } from "../names";
import { chart, esc, figure, fmt, pct, reads, trace, type Ask, type Span } from "./lib";

interface State {
  /** The year whose January it starts in, or nothing for the two years after the last month on record. */
  start: string;
  /** Percent that is wanted more or less, from the first month on. */
  change: number;
  /** The only area that wants it, or nothing for all of them. */
  area: string;
  /** The month on the map, from 0 to 23. */
  at: number;
}
interface Data {
  run: any;
  /** The same without the change. */
  plain: any;
  /** How far all judged runs were off on a year's shipments of US kilns, in percent. */
  off: string;
  runs: number;
}
type Row = "kilns" | "imports" | "clinker";

const args = (s: State) => ["twin", "run", ...(s.start ? ["--start", s.start] : []), ...(s.change ? ["--percent", String(s.change), ...(s.area ? ["--area", s.area] : [])] : [])];

const plains = new Map<string, Promise<any>>();
function without(ask: Ask, s: State) {
  let run = plains.get(s.start);
  if (!run) {
    run = ask(args({ ...s, change: 0 })).then((r) => r.data);
    plains.set(s.start, run);
    run.catch(() => plains.delete(s.start));
  }
  return run;
}

/** An area as people call it. */
export const areaName = (name: string) => {
  const [state, part] = name.split(", ") as [string, string?];
  if (!part) return state;
  if (part === "metropolitan") return "New York City and around";
  if (part === "metropolitan Chicago") return "Chicago and around";
  if (part === "excluding Chicago") return "Illinois outside Chicago";
  return `${part[0]!.toUpperCase()}${part.slice(1)} ${state}`;
};
const month = (m: string, style: "long" | "short" = "long") => `${new Date(`${m}-15T00:00:00Z`).toLocaleString("en-US", { month: style, timeZone: "UTC" })} ${style === "long" ? m.slice(0, 4) : `’${m.slice(2, 4)}`}`;
const million = (tons: number | string, digits = 1) => fmt(Number(tons) / 1e6, digits);
/** A district's month: 640 kt, 1.2 Mt. */
const short = (tons: number) => (tons >= 999_500 ? `${million(tons)} Mt` : `${fmt(tons / 1000)} kt`);
const off = (now: number, was: number) => (100 * (now - was)) / was;
const signed = (v: number, digits = 1) => `${v > 0 ? "+" : ""}${fmt(v, digits)}%`;
const less = (percent: string | number) => `${fmt(Math.abs(Number(percent)), 1)}% ${Number(percent) < 0 ? "less" : "more"}`;
const inWords = (name: string) => originName(name).replace(/^(North|South)ern/, (t) => t.toLowerCase());
const sold = (run: any, at: number) => (run.districts as any[]).map((d) => Number(d.sold[at]));

const X: Span = [0, 23];
const STRIPS: [row: Row, name: string, top: number, step: number][] = [
  ["kilns", "US kilns ship", 11, 5],
  ["imports", "Imports", 4, 2],
  ["clinker", "Kilns make clinker", 9, 5],
];

/** The district that is furthest from the run without the change in the last month. */
function most(d: Data) {
  const [now, was] = [sold(d.run, 23), sold(d.plain, 23)];
  return districts.map(([name], n) => ({ name, percent: off(now[n]!, was[n]!) })).reduce((a, b) => (Math.abs(b.percent) > Math.abs(a.percent) ? b : a));
}

function map(s: State, d: Data) {
  const [now, was] = [sold(d.run, s.at), sold(d.plain, s.at)];
  // How busy a district is: this month against the best one it has without the change.
  const best = (d.plain.districts as any[]).map((o) => Math.max(...o.sold.map(Number)));
  const land = states.map(([, n, path]) => `<path d="${path}"${n < 0 ? ' class="none"' : ""} style="--t:${n < 0 ? 0 : (8 + 74 * Math.min(1.1, now[n]! / best[n]!) ** 2.2).toFixed(0)}%"/>`).join("");
  const [area] = s.change ? s.area.split(", ") : [""];
  const chosen = area ? states.filter(([code]) => stateName(code) === area).map(([, , path]) => path) : [];
  const labels = districts
    .map(([, x, y], n) => ({ x, y, size: s.change ? Math.abs(off(now[n]!, was[n]!)) : now[n]!, text: s.change ? signed(off(now[n]!, was[n]!), 0) : short(now[n]!) }))
    .filter((l) => !s.change || l.size >= 0.5)
    .toSorted((a, b) => b.size - a.size);
  const named = clear(labels, 1 / 0.42);
  // On a phone the map is a third as wide as its units, and only what is clear there stays.
  const always = new Set(clear(named, 1 / 0.27));
  return `<div class="country" aria-hidden="true"><p class="now"><b>${month(d.run.months[s.at])}</b><span>${s.change ? "Shipments, against the same month without the change" : "What each district ships in the month"}</span></p><div class="land"><svg viewBox="0 0 ${wide} ${tall}"><g class="states">${land}</g><path class="chosen" d="${chosen.join("")}"/><path class="mills" d="${mills}"/></svg>${named
    .map((l) => `<b${always.has(l) ? "" : ' class="roomy"'} style="left:${pct(l.x, 0, wide)};top:${pct(l.y, 0, tall)}">${l.text}</b>`)
    .join("")}</div></div>`;
}

function strip(s: State, d: Data, [row, name, top, step]: (typeof STRIPS)[number], last: boolean) {
  const y: Span = [0, top];
  const line = (run: any) => (run[row] as string[]).map((v, i): [number, number] => [i, Number(v) / 1e6]);
  const now = line(d.run);
  const counted = s.change ? [] : ((d.run.really?.[row] ?? []) as (string | null)[]).flatMap((v, i): [number, number][] => (v === null ? [] : [[i, Number(v) / 1e6]]));
  const here = now[s.at]!;
  const way = `<path class="at" d="M${((1000 * s.at) / 23).toFixed(1)} 0V1000"/>`;
  return `<div class="course"><p><span>${name}</span><b>${million(d.run[row][s.at], 2)} Mt</b></p>${chart({
    x: X,
    y,
    xs: [0, 6, 12, 18].map((i) => [i, last ? month(d.run.months[i], "short") : ""]),
    ys: [[0, "0"], [step, String(step)]],
    drag: { x: "at" },
    marks: `<path class="under" d="${trace(now, X, y)}L1000 1000L0 1000z"/>${s.change ? `<path class="plain" d="${trace(line(d.plain), X, y)}"/>` : ""}<path class="is" d="${trace(now, X, y)}"/>${way}`,
    over: `${counted.map(([i, v]) => `<i class="counted" style="left:${pct(i, ...X)};top:${pct(v, top, 0)}"></i>`).join("")}<i class="here" style="left:${pct(here[0], ...X)};top:${pct(here[1], top, 0)}"></i>`,
  })}</div>`;
}

export default figure<State, Data>({
  state: { start: "2008", change: 0, area: "", at: 14 },
  needs: "twin run",
  async run(ask, s) {
    const plain = await without(ask, s);
    const { run, checks } = s.change ? (await ask(args(s))).data : plain;
    return { run, plain: plain.run, off: checks.off.kilns.this[0][0], runs: checks.runs.length };
  },
  show: { change: (v) => (v ? `${Math.abs(v)}% ${v < 0 ? "less" : "more"}` : "as it was"), at: (v) => `${v + 1} of 24` },
  say(s, d) {
    const [one, two] = d.run.years;
    if (s.change) {
      const who = s.area ? areaName(s.area) : "the whole country";
      const top = most(d);
      const full = (d.run.too_full as string[]).map(inWords);
      return `<b>If ${who} wants ${Math.abs(s.change)}% ${s.change < 0 ? "less" : "more"}, US kilns ship ${less(one.kilns.change_percent)} in the first year.</b> Imports ${s.change < 0 ? "fall" : "grow"} by ${fmt(Math.abs(Number(one.imports.change_percent)), 1)}%, and by ${fmt(Math.abs(Number(two.imports.change_percent)), 1)}% in the second. ${full.length ? `In ${full.length > 2 ? `${full.length} districts` : full.join(" and ")} the kilns would have to make more than they can.` : `By ${month(d.run.months[23])} ${inWords(top.name)} ${/ and /.test(originName(top.name)) ? "feel" : "feels"} it most, at ${less(top.percent)}.`}`;
    }
    const counted = one.kilns.really;
    if (!counted) return `<b>If every area takes what it took a year before, US kilns ship ${million(one.kilns.tons)} million tonnes in twelve months.</b> Drag the demand, and see who feels it.`;
    return `<b>Told only what 55 areas wanted from ${month(d.run.months[0])} on, the run has US kilns ship ${million(one.kilns.tons)} million tonnes that year. USGS counted ${million(counted)}.</b> The year before, it was ${million(one.kilns.beside)}.`;
  },
  view(s, d) {
    const [one, two] = d.run.years;
    const top = s.change ? most(d) : null;
    const tile = (name: string, row: Row): [string, string, string] =>
      s.change
        ? [name, signed(Number(one[row].change_percent)), `in the first year, then ${signed(Number(two[row].change_percent))}`]
        : [name, `${million(one[row].tons)} Mt`, one[row].really ? `in the first year; USGS counted ${million(one[row].really)}` : `in the first year, then ${million(two[row].tons)}`];
    return `<div class="rerun">${map(s, d)}<div class="courses" aria-hidden="true">${STRIPS.map((o, i) => strip(s, d, o, i === STRIPS.length - 1)).join("")}<ul class="key"><li><i class="is"></i>The run, million tonnes a month</li>${s.change ? '<li><i class="plain"></i>Without the change</li>' : d.run.really && one.kilns.really ? '<li><i class="counted"></i>Counted by USGS</li>' : ""}</ul></div></div>${reads([
      tile("US kilns ship", "kilns"),
      tile("Imports", "imports"),
      tile("Kilns make clinker", "clinker"),
      top ? ["Feels it most", signed(top.percent), `${esc(originName(top.name))}, by ${month(d.run.months[23])}`] : [`All ${d.runs} years that were rerun`, `${d.off}% off`, "on what US kilns ship in the first year", "go"],
    ])}`;
  },
  shot: (s) => ({ args: args(s) }),
});
