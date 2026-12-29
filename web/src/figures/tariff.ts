/** `mill bill`: a mill's year on a tariff that charges for the highest load, three ways to run it, and the crew's rule. */
import { args, input, working, year, type Data, type State, type Way } from "../scenarios/tariff";
import { esc, figure, fmt, pct, reads, usd } from "./lib";

const WAYS: Record<Way["way"], string> = { until_full: "Run until the silo is full", never_in_dearest: "Never run on-peak", best: "The cheapest rule" };
const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const SHADE: Record<string, string> = { "on-peak": "on", "mid-peak": "mid", "off-peak": "off" };
export const DAYS: Record<State["day"], string> = { first_day: "First", middle_day: "Middle", last_day: "Last" };

/** What the crew goes by, short enough for a block of the map: start below so many hours of sales, or never. Two ranges take two lines. */
export function spoken(ranges: [number, number][], holds: number) {
  if (!ranges.length) return "never";
  // It's told in whole hours, so a gap of minutes between two ranges is none.
  const apart: [number, number][] = [];
  for (const [a, b] of ranges) {
    const last = apart.at(-1);
    if (last && Math.round(a) <= Math.round(last[1])) last[1] = b;
    else apart.push([a, b]);
  }
  const [[from, to]] = apart as [[number, number]];
  if (apart.length === 1 && from === 0) return to >= 24 * holds - 2 ? "always" : to < 0.5 ? "empty" : `${fmt(Math.round(to))} h`;
  return apart.map(([a, b]) => `${Math.round(a)}–${Math.round(b)}`).join("\n");
}

/** The parts of a year's bill, in the order of the bar. */
export function parts(w: Way, d: Data): [cls: string, label: string, dollars: number][] {
  const charge = (period: string) => w.paid[period]! * d.periods[period]!.first;
  const [on, mid] = [charge("on-peak"), charge("mid-peak")];
  return [["power", "Power used", w.energy], ["on", "Highest load on-peak", on], ["mid", "Mid-peak", mid], ["off", "Off-peak and any hour", w.loads - on - mid], ["empty", "Starts and an empty silo", w.all - w.energy - w.loads]];
}

export default figure<State, Data>({
  state: { busy: "75", holds: "3", way: "best", day: "first_day" },
  needs: "mill bill",
  ahead: true,
  run: (_, s) => year(s),
  say(s, d) {
    const w = d.ways.find((v) => v.way === s.way)!;
    const [full, , best] = d.ways as [Way, Way, Way];
    if (w === full) return `<b>A mill that runs until its silo is full costs ${usd(w.all)} a year.</b> ${usd(w.loads)} of that is for the highest load of each month. The cheapest rule saves ${usd(best.saves)}.`;
    if (w === best) return `<b>The cheapest rule saves ${usd(w.saves)} a year on one mill.</b> The year costs ${usd(w.all)}. Running until the silo is full costs ${usd(full.all)}.`;
    if (w.saves < 0) return `<b>Here it costs ${usd(-w.saves)} more never to run on-peak.</b> The silo is empty for ${fmt(Math.round(w.lacking))} hours of the year. The cheapest rule still saves ${usd(best.saves)}.`;
    return `<b>Never running on-peak saves ${usd(w.saves)} a year.</b> That is ${fmt(Math.round((100 * w.saves) / best.saves))}% of what the cheapest rule saves, and any crew can remember it.`;
  },
  view(s, d) {
    const most = Math.max(...d.ways.map((w) => w.all));
    const w = d.ways.find((v) => v.way === s.way)!;
    const rows = d.ways
      .map((v) => {
        const bar = parts(v, d).map(([cls, label, dollars]) => (dollars > 0 ? `<i class="${cls}" style="width:${pct(dollars, 0, most)}" title="${esc(`${label}: ${usd(dollars)}`)}"></i>` : "")).join("");
        const against = v.way === "until_full" ? "" : v.saves < 0 ? `<small class="dearer">${usd(-v.saves)} more</small>` : `<small>${usd(v.saves)} less</small>`;
        return `<li><button type="button" data-set='${JSON.stringify({ way: v.way })}' aria-pressed="${v.way === s.way}"><span>${WAYS[v.way]}</span>${against}<b>${usd(v.all)}</b><em>${bar}</em></button></li>`;
      })
      .join("");
    const rule = (month: number, period: string) =>
      period === "off-peak" ? "" : s.way === "best" ? spoken(d.rule.get(`${month} ${period}`)![s.day], Number(s.holds)) : s.way === "never_in_dearest" && period === "on-peak" ? "never" : "always";
    const months = MONTHS.map((name, m) => {
      const told = new Set<string>();
      const blocks = working(m + 1).map(({ period, from, to }) => {
        // In summer mid-peak comes twice a day. The rule is worked out for the first hour of it.
        const text = told.has(period) ? "" : rule(m + 1, period);
        told.add(period);
        return `<i class="${SHADE[period]}${text === "never" ? " shut" : text.includes("\n") ? " stacked" : ""}" style="left:${pct(from, 0, 24)};width:${pct(to - from, 0, 24)}">${text}</i>`;
      });
      return `<li><span>${name}</span><div>${blocks.join("")}</div></li>`;
    }).join("");
    const clock = [["12 AM", 0], ["6 AM", 6], ["noon", 12], ["6 PM", 18]] as const;
    const on = d.periods["on-peak"]!;
    const first = Object.entries(d.periods)
      .map(([name, p]) => `<li><span>${name}</span><em><i class="${SHADE[name]}" style="width:${pct(p.first, 0, on.first)}"></i></em><b>${usd(p.first)}</b></li>`)
      .join("");
    const today = `On the ${DAYS[s.day].toLowerCase()} working day of a month`;
    return `<div class="tariff"><div class="costs"><p class="micro">What the mill’s year costs</p><ol>${rows}</ol><ul class="key" aria-hidden="true">${parts(w, d).map(([cls, label]) => `<li><i class="${cls}"></i>${label}</li>`).join("")}</ul><p class="micro">What the first hour of each adds to a month’s bill</p><ul class="first">${first}</ul></div>
<div class="crew" aria-hidden="true"><p class="micro">When a mill that stands should start</p><p>${s.way === "best" ? `${today}, as each period begins and its charge isn’t paid yet: if the silo holds less than this many hours of sales.${months.includes(" stacked") ? " Where two ranges stand, it has to be in one of them." : ""}` : s.way === "never_in_dearest" ? "On every working day: whenever the silo has room, and never on-peak." : "On every working day: whenever the silo has room."}</p>
<div class="hourline"><span></span><div>${clock.map(([text, hour]) => `<i style="left:${pct(hour, 0, 24)}">${text}</i>`).join("")}</div></div><ol>${months}</ol></div></div>
${reads([
  [w.saves < 0 ? "Lost in a year" : "Saved in a year", usd(Math.abs(w.saves)), w.way === "until_full" ? "the others are held against this way" : `${fmt((100 * Math.abs(w.saves)) / d.ways[0]!.all, 1)}% ${w.saves < 0 ? "on top of" : "off"} the first way`, w.saves > 0 ? "go" : w.saves < 0 ? "hold" : undefined],
  ["For the highest loads", usd(w.loads), `${fmt(Math.round((100 * w.loads) / w.all))}% of the year’s cost`],
  ["Hours on-peak", w.hours["on-peak"]! < 0.05 ? "0" : w.hours["on-peak"]! < 1 ? "under 1" : fmt(Math.round(w.hours["on-peak"]!)), `of ${fmt(on.hours)} in the year`],
  ["Starts of the mill", fmt(w.starts), w.lacking >= 0.5 ? `the silo is empty for ${fmt(Math.round(w.lacking))} ${Math.round(w.lacking) === 1 ? "hour" : "hours"} a year` : "and the silo is almost never empty"],
])}`;
  },
  shot: (s) => ({ args, files: { "bill.json": input(s) } }),
});
