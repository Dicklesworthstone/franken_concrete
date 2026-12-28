/** `mill hours`: two days of real power prices, the hours the plan grinds in, and what stays in the silo. */
import { args, HOLDS, input, KEEPS, next, plan, spoken, stands, START, type Data, type State } from "../scenarios/grind";
import { along, chart, figure, fmt, reads, trace, usd } from "./lib";

/** An hour of the two days in words, such as "April 22 at 2 PM". */
const clock = (hour: number) => (hour % 24 === 0 ? "midnight" : hour % 24 === 12 ? "noon" : `${hour % 12} ${hour % 24 < 12 ? "AM" : "PM"}`);
const said = (starts: string) => `${spoken(starts)} at ${clock(Number(starts.slice(11, 13)))}`;
const plural = (n: number, one: string) => `${n || "no"} ${one}${n === 1 ? "" : "s"}`;

export default figure<State, Data>({
  state: { day: "2026-04-21", drawn: 60, now: 3500, repair: false },
  needs: "mill hours",
  run: plan,
  show: { drawn: (v) => `${v} tons an hour`, now: (v) => `${fmt(v)} tons` },
  say(s, d) {
    if (d.empty) return `<b>The silo runs empty on ${said(d.empty)}.</b> The mill makes 130 tons an hour, and no choice of hours gets more out of it. Start with more in the silo or sell less.`;
    const best = `Running until the silo is full would cost ${usd(d.full.all)}.`;
    if (d.plan.power < 0) return `<b>The power for ${plural(d.plan.hours, "hour")} of grinding costs less than nothing.</b> The market pays ${usd(-d.plan.power)} for taking it, and ${plural(d.plan.starts, "start")} cost ${usd(d.plan.starts * START)}. ${best}`;
    if (d.saves < 1) return `<b>The mill has no hours to spare.</b> It grinds ${d.plan.hours} of the 48, and that costs ${usd(d.plan.all)} however you plan it.`;
    const dear = Math.max(...d.hours.filter((h) => !h.run).map((h) => h.price));
    return `<b>The plan saves ${usd(d.saves)} in two days.</b> It grinds ${plural(d.plan.hours, "hour")} for ${usd(d.plan.all)}${dear > 0 ? ` and stands still while power costs up to ${usd(dear)}` : ""}. ${best}`;
  },
  view(s, d) {
    const prices = d.hours.map((h) => h.price);
    const step = Math.max(...prices) > 100 ? 100 : 20;
    const y: [number, number] = [Math.min(0, Math.floor(Math.min(...prices) / step) * step), Math.ceil(Math.max(...prices) / step) * step];
    const x: [number, number] = [0, 48];
    const ys = Array.from({ length: (y[1] - y[0]) / step + 1 }, (_, i): [number, string] => [y[0] + i * step, usd(y[0] + i * step)]);
    const xs: [number, string][] = [0, 6, 12, 18, 24, 30, 36, 42].map((h) => [h, h % 24 === 0 ? spoken(h ? next(s.day) : s.day) : clock(h)]);
    const at = (v: number, span: [number, number]) => +(1000 - along(v, span)).toFixed(1);
    const bars = d.hours
      .map((h, i) => {
        const [left, right] = [along(i + 0.12, x), along(i + 0.88, x)];
        return `<path class="${h.run ? "grinds" : stands(s, i) ? "barred" : "rest"}${h.price < 0 ? " paid" : ""}" d="M${left} ${at(0, y)}V${at(h.price, y)}H${right}V${at(0, y)}Z"/>`;
      })
      .join("");
    const level: [number, number][] = [[0, s.now], ...d.hours.map((h, i): [number, number] => [i + 1, h.left])];
    const tons: [number, number] = [Math.min(0, Math.floor(Math.min(...d.hours.map((h) => h.left)) / 1000) * 1000), HOLDS];
    const below = level.some(([, v]) => v < KEEPS);
    return `<div class="grind" aria-hidden="true"><div class="keys"><p class="micro">Power in Southern California, 2026, dollars a MWh</p><ul><li class="grinds">The mill grinds</li><li class="rest">It stands</li>${s.repair ? '<li class="barred">Repairs</li>' : ""}</ul></div>
${chart({ x, y, xs, ys, cls: "price-of", marks: `${bars}<path class="zero" d="M0 ${at(0, y)}H1000"/>` })}
<p class="micro">Cement in the silo, tons</p>
${chart({ x, y: tons, xs: [], ys: [[0, "0"], [KEEPS, fmt(KEEPS)], [HOLDS, fmt(HOLDS)]], cls: "silo-of", marks: `<path class="fill" d="${trace(level, x, tons)}V${at(tons[0], tons)}H0Z"/><path class="keep" d="M0 ${at(KEEPS, tons)}H1000"/><path class="level" d="${trace(level, x, tons)}"/>` })}</div>
${reads([
  ["The plan", usd(d.plan.all), `${plural(d.plan.hours, "hour")} of power and ${plural(d.plan.starts, "start")}`, "go"],
  ["Run until the silo is full", usd(d.full.all), `${plural(d.full.hours, "hour")} and ${plural(d.full.starts, "start")}`],
  ["Saved in two days", usd(d.saves), "with what is left in the silo counted", d.saves >= 1 ? "go" : undefined],
  ["The silo at its lowest", `${fmt(d.plan.least)} tons`, below ? `under the ${fmt(KEEPS)} to keep back` : `${fmt(KEEPS)} are kept back`, below ? "hold" : undefined],
])}`;
  },
  shot: (s) => ({ args, files: { "mill.json": input(s) } }),
});
