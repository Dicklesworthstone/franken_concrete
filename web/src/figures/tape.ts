/** Two real forecasts of one real number, scored by `forecast score` at whatever outcome the reader drags in. */
import { records } from "../records";
import { chart, esc, figure, fmt, num, pct, trace, type Reply, type Span } from "./lib";

export interface State {
  place: string;
  /** The outcome: percent above or below the same month a year before. */
  change: number;
}
export const placeName = (name: string) => (name === "Total shipments" ? "The whole country" : name.replace(/^(.+), (.+)$/, (_, state, part) => `${part[0]!.toUpperCase()}${part.slice(1)} ${state}`));
interface Data {
  past: number[];
  /** Each forecast's three quantiles, as percent above or below a year before. */
  ours: number[];
  last: number[];
  score: [ours: number, last: number];
  sha: string;
  at: string;
  args: string[];
}
const LEVELS = ["0.1", "0.5", "0.9"];
const percent = (log: number) => (Math.exp(log) - 1) * 100;
const tonnes = (v: number) => (v >= 1e6 ? `${fmt(v / 1e6, 2)} Mt` : `${fmt(v / 1000)} kt`);
/** October 2025, and the October the forecast is about, counted in months from January 2025. */
const [YEAR_AGO, TARGET] = [9, 21];

export default figure<State, Data>({
  state: { place: "Total shipments", change: 7 },
  async run(ask, s) {
    const f = (await records.load("tape")).series[s.place]!;
    const outcome = Math.log(1 + s.change / 100).toFixed(9);
    const args = (values: (string | number)[]) => ["forecast", "score", "--rule", "quantile", "--quantiles", LEVELS.map((l, i) => `${l}:${values[i]}:1`).join(";"), "--outcome", outcome, "--unit", "log_change"];
    const [ours, last] = await Promise.all([ask(args(f.values)), ask(args(f.naive!))]);
    const score = (r: Reply) => num(r.data.score) * 100;
    return { past: f.past, ours: f.empirical.map(percent), last: f.naive!.map(percent), score: [score(ours), score(last)], sha: f.sha, at: f.at, args: args(f.values) };
  },
  show: { change: (v) => `${v > 0 ? "+" : v < 0 ? "−" : ""}${Math.abs(v)}% on last year` },
  say(s, d) {
    const [a, b] = d.score;
    const month = `If October comes in at ${tonnes(d.past[YEAR_AGO]! * (1 + s.change / 100))}`;
    return `<b>${Math.abs(a - b) < 0.005 ? "A dead heat." : a < b ? "The range wins." : "The last trend wins."}</b> ${month}, ours scores ${fmt(a, 2)} and repeating the last trend scores ${fmt(b, 2)}. Lower is better.`;
  },
  view(s, d) {
    const base = d.past[YEAR_AGO]!;
    const up = (v: number) => (v / base - 1) * 100;
    const all = [...d.past.map(up), ...d.ours, ...d.last, -25, 25];
    const [lo, hi] = [Math.min(...all), Math.max(...all)];
    const x: Span = [0, 22.6];
    const y: Span = [lo - (hi - lo) * 0.08, hi + (hi - lo) * 0.1];
    const step = [1e3, 2e3, 5e3, 1e4, 2e4, 5e4, 1e5, 2e5, 5e5, 1e6, 2e6, 5e6].find((n) => ((y[1] - y[0]) / 100) * base < n * 5.5)!;
    const ys: [number, string][] = [];
    for (let v = Math.ceil((base * (1 + y[0] / 100)) / step) * step; up(v) < y[1]; v += step) ys.push([up(v), v >= 1e6 ? `${+(v / 1e6).toFixed(1)} Mt` : `${fmt(v / 1000)} kt`]);
    const past = d.past.map((v, i): [number, number] => [i, up(v)]);
    const end = past.at(-1)!;
    const [q10, q50, q90] = d.ours as [number, number, number];
    const place = (at: number, v: number) => `left:${pct(at, ...x)};top:${pct(v, y[1], y[0])}`;
    const most = Math.max(...d.score, 0.01);
    const bar = (cls: string, name: string, v: number, best: boolean) =>
      `<li class="${cls}${best ? " best" : ""}"><b>${name}</b><em>${fmt(v, 2)}</em><div aria-hidden="true"><i style="width:${((v / most) * 100).toFixed(1)}%"></i></div></li>`;
    return `${chart({
      x,
      y,
      xs: [
        [0, "Jan 2025"],
        [6, "Jul"],
        [12, "Jan 2026"],
        [TARGET, "Oct"],
      ],
      ys,
      cls: "fan",
      yl: "cement shipped there in a month, metric tonnes",
      drag: { y: "change" },
      marks: `<path class="cone" d="${trace([end, [TARGET, q10], [TARGET, q90]], x, y)}Z"/><path class="mid" d="${trace([end, [TARGET, q50]], x, y)}"/><path class="past" d="${trace(past, x, y)}"/><path class="post" d="${trace([[TARGET, y[0]], [TARGET, y[1]]], x, y)}"/>`,
      over: `<i class="span" style="left:${pct(TARGET, ...x)};top:${pct(q90, y[1], y[0])};height:${(((q90 - q10) / (y[1] - y[0])) * 100).toFixed(2)}%"></i><i class="dot ago" style="${place(YEAR_AGO, 0)}"></i><b class="ago" style="${place(YEAR_AGO, 0)}">a year before</b><i class="dot last" style="${place(TARGET, d.last[1]!)}"></i><i class="dot said" style="${place(TARGET, s.change)}"></i><b class="said" style="${place(TARGET, s.change)}">${tonnes(base * (1 + s.change / 100))}</b>`,
    })}<ul class="duel">${bar("ours", "Our range, filed", d.score[0], d.score[0] <= d.score[1])}${bar("last", "The last trend, repeated", d.score[1], d.score[1] < d.score[0])}</ul>
<p class="seal"><span>Filed ${esc(new Date(d.at).toLocaleDateString("en-US", { month: "long", day: "numeric", year: "numeric", timeZone: "UTC" }))}</span><code>sha256 ${d.sha.slice(0, 24)}…</code></p>`;
  },
  shot: (_, d) => ({ args: d.args }),
});
