/** `kiln year`: every week of the year as the start of a kiln's overhaul, and what the plant's stock can't give after it. */
import { args, begins, input, spoken, year, type Data, type State } from "../scenarios/overhaul";
import { chart, figure, fmt, reads, trace } from "./lib";

/** The wheel: where its bars begin, how long the longest is, and where the overhauls are drawn around it. */
const [HUB, LONG, RIM] = [58, 74, 141];
const angle = (day: number) => (day / 365) * 2 * Math.PI - Math.PI / 2;
const at = (radius: number, day: number) => `${(160 + radius * Math.cos(angle(day))).toFixed(1)} ${(160 + radius * Math.sin(angle(day))).toFixed(1)}`;
const arc = (radius: number, from: number, to: number) => `M${at(radius, from)}A${radius} ${radius} 0 ${to - from > 182 ? 1 : 0} 1 ${at(radius, to)}`;
/** The middles of the months, counted in days. */
const MIDS = [16, 45, 75, 105, 136, 166, 197, 228, 258, 289, 319, 350];
const INITIALS = [..."JFMAMJJASOND"];

export default figure<State, Data>({
  state: { like: "Michigan", week: 14, days: 28, store: 60 },
  needs: "kiln year",
  run: year,
  show: { week: (v) => spoken(begins(v)), days: (v) => `${v} days`, store: (v) => `${v},000 tons` },
  say(s, d) {
    const mine = spoken(d.yours.starts);
    const best = spoken(d.best.starts);
    if (d.near.length === d.weeks.length) return `<b>Any week will do.</b> With this store and these sales, an overhaul from ${mine} leaves ${fmt(d.yours.short)} tons a year short and the best week ${fmt(d.best.short)}.`;
    if (d.near.includes(d.yours.starts)) return `<b>${mine} is a good week to begin.</b> The stock comes ${fmt(d.yours.short)} tons a year short, and with no overhaul at all it would be ${fmt(d.without)}.`;
    return `<b>Begin on ${best}, and ${fmt(d.yours.short - d.best.short)} more tons a year are there when they’re needed.</b> From ${mine} the stock comes ${fmt(d.yours.short)} tons short, and from ${best} only ${fmt(d.best.short)}.`;
  },
  view(s, d) {
    const most = Math.max(...d.weeks.map((w) => w.short), d.yours.short, 1);
    const step = most > 100_000 ? 50_000 : most > 40_000 ? 25_000 : 10_000;
    const top = Math.ceil(most / step) * step;
    const reach = (tons: number) => HUB + (LONG * tons) / top;
    const bestAt = d.weeks.findIndex((w) => w.starts === d.best.starts);
    const bars = d.weeks
      .map((w, i) => {
        const kind = i === s.week ? "mine" : i === bestAt ? "best" : d.near.includes(w.starts) ? "near" : "";
        const red = Math.round((100 * (w.short - d.best.short)) / Math.max(1, most - d.best.short));
        return `<path class="${kind}" data-set='{"week":${i}}' style="--red:${red}%" d="M${at(HUB, i * 7 + 3.5)}L${at(Math.max(HUB + 2, reach(w.short)), i * 7 + 3.5)}"/>`;
      })
      .join("");
    const rings = Array.from({ length: top / step }, (_, i) => `<circle cx="160" cy="160" r="${reach((i + 1) * step).toFixed(1)}"/>`).join("");
    const months = INITIALS.map((m, i) => `<text x="${at(153, MIDS[i]!).split(" ")[0]}" y="${at(153, MIDS[i]!).split(" ")[1]}" dy="0.36em">${m}</text>`).join("");
    const days = Math.ceil(Math.max(...d.best.stock.map((m) => m.high), ...d.yours.stock.map((m) => m.high)) / 10) * 10;
    const [x, y]: [[number, number], [number, number]] = [[0, 11], [0, days]];
    const line = (v: Data["best"]) => trace(v.stock.map((m, i) => [i, m.mid]), x, y);
    const band = `${trace([...d.yours.stock.map((m, i): [number, number] => [i, m.high]), ...d.yours.stock.map((m, i): [number, number] => [i, m.low]).reverse()], x, y)}Z`;
    const mine = spoken(d.yours.starts);
    const same = d.yours.starts === d.best.starts;
    return `<div class="overhaul" aria-hidden="true"><div><p class="micro">Tons short a year, by the week it begins</p><svg viewBox="0 0 320 320"><g class="rings">${rings}</g><g class="weeks">${bars}</g><path class="stands best" d="${arc(RIM, bestAt * 7, bestAt * 7 + s.days)}"/><path class="stands mine" d="${arc(RIM - 5, s.week * 7, s.week * 7 + s.days)}"/><g class="months">${months}</g><text class="sum" x="160" y="158">${fmt(d.yours.short / 1000)},000</text><text class="of" x="160" y="177">tons from ${mine}</text></svg><p class="scale">Each ring is ${fmt(step)} tons</p></div>
<div><p class="micro">In stock at the end of each month, in days of sales</p>${chart({ x, y, xs: INITIALS.map((m, i) => [i, m]), ys: Array.from({ length: Math.floor(days / 20) + 1 }, (_, i) => [i * 20, String(i * 20)]), marks: `<path class="band" d="${band}"/>${same ? "" : `<path class="with best" d="${line(d.best)}"/>`}<path class="with mine" d="${line(d.yours)}"/>` })}<ul class="legend"><li class="mine">From ${mine}, with the range of eight years in ten</li>${same ? "" : `<li class="best">From ${spoken(d.best.starts)}, the best week</li>`}</ul></div></div>
${reads([
  [`From ${mine}`, `${fmt(d.yours.short)} tons`, `short a year${same ? ", the least of all weeks" : ""}. ${fmt(d.alone.yours)} if sales miss as one plant’s do`, d.near.includes(d.yours.starts) ? "go" : "hold"],
  ...(same ? [] : ([[`From ${spoken(d.best.starts)}`, `${fmt(d.best.short)} tons`, `the least of all weeks. ${fmt(d.alone.best)} if sales miss as one plant’s do`, "go"]] as Parameters<typeof reads>[0])),
  ["With no overhaul", `${fmt(d.without)} tons`, "short a year even then"],
  ["With twice the store", `${fmt(d.twice)} tons`, `short a year from ${mine}`],
])}`;
  },
  shot: (s) => ({ args, files: { "plant.json": input(s) } }),
});
