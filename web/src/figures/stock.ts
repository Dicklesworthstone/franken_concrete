/** `twin stock`: a district's cement in stock at each month's end, and what would be left of it if kilns had stopped. */
import { originName } from "../names";
import { clamp, esc, figure, fmt, pct, reads, type Ask } from "./lib";

interface State {
  district: string;
  kilns: number;
  /** The first month of the stop, 1 to 12, and how many months it lasts. */
  from: number;
  months: number;
}
interface District {
  year: number;
  /** How many kilns it has. */
  of: number;
  /** Days of the year's mean shipments, at the end of the December before and of each month. */
  days: number[];
  least: [days: number, year: string, month: string];
  first: string;
}
interface Data extends District {
  /** The stop as it was asked for, fitted to the district and the year. */
  kilns: number;
  months: number;
  after: number[] | null;
  /** Tonnes of cement that the kilns did not make. */
  lost: number;
  empty: string | null;
}

export const MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

const known = new Map<string, Promise<District>>();
function about(ask: Ask, name: string) {
  let found = known.get(name);
  if (!found) {
    found = ask(["twin", "stock", "--district", name]).then(({ data }) => {
      const last = data.years.at(-1);
      const [days, year, month] = data.districts[0].least;
      return { year: Number(last.year), of: Number(last.kilns), days: last.days.map(Number), least: [Number(days), year, month], first: data.years[0].year };
    });
    found.catch(() => known.delete(name));
    known.set(name, found);
  }
  return found;
}
/** The stop that fits: no more kilns than there are, and none beyond the year. */
const fitted = (s: State, of: number) => ({ kilns: Math.min(s.kilns, of), months: Math.min(s.months, 13 - s.from) });
const args = (s: State, d: District) => {
  const { kilns, months } = fitted(s, d.of);
  return ["twin", "stock", "--district", s.district, ...(kilns ? ["--kilns", String(kilns), "--from", `${d.year}-${String(s.from).padStart(2, "0")}`, "--months", String(months)] : [])];
};
/** The month at whose end the least is left, from the stop on. */
const lowest = (s: State, d: Data) => {
  const days = d.after ?? d.days;
  const start = d.after ? s.from : 1;
  return days.reduce((best, v, k) => (k >= start && v < days[best]! ? k : best), start);
};
const inDays = (v: number) => `${fmt(Math.max(0, Math.round(v)))} ${Math.round(v) === 1 ? "day" : "days"}`;

export default figure<State, Data>({
  state: { district: "California", kilns: 1, from: 4, months: 3 },
  needs: "twin stock",
  async run(ask, s) {
    const d = await about(ask, s.district);
    const fit = fitted(s, d.of);
    if (!fit.kilns) return { ...d, ...fit, after: null, lost: 0, empty: null };
    const { stopped } = (await ask(args(s, d))).data;
    return { ...d, ...fit, after: stopped.days.map(Number), lost: Number(stopped.cement_lost), empty: stopped.empty };
  },
  show: { kilns: (v) => (v ? String(v) : "none"), from: (v) => MONTHS[v - 1]!, months: (v, s) => (Math.min(v, 13 - s.from) === 1 ? "1 month" : `${Math.min(v, 13 - s.from)} months`) },
  say(s, d) {
    const k = lowest(s, d);
    const before = `At no month’s end since ${d.first} was it lower than ${inDays(d.least[0])}, in ${d.least[2]} ${d.least[1]}.`;
    if (!d.after) return `<b>In ${d.year} the cement stock in ${originName(s.district)} got as low as ${inDays(d.days[k]!)}, at the end of ${MONTHS[k - 1]}.</b> ${before}`;
    const which = d.kilns === d.of ? `all ${d.of} kilns` : `${d.kilns} of the ${d.of} kilns`;
    const span = d.months === 1 ? `in ${MONTHS[s.from - 1]}` : `from ${MONTHS[s.from - 1]} to ${MONTHS[s.from + d.months - 2]}`;
    const end = d.empty ? `the cement runs out by the end of ${d.empty}` : `the stock gets as low as ${inDays(d.after[k]!)}, at the end of ${MONTHS[k - 1]}`;
    return `<b>Stop ${which} in ${originName(s.district)} ${span}, and ${end}.</b> ${before}`;
  },
  view(s, d) {
    const now = d.after ?? d.days;
    const top = Math.ceil((Math.max(...d.days, d.least[0]) * 1.08) / 5) * 5;
    const level = (v: number) => pct(clamp(v, 0, top), 0, top);
    const k = lowest(s, d);
    const out = (month: number) => d.kilns > 0 && month >= s.from && month < s.from + d.months;
    const silos = now
      .map((v, i) => {
        const [low, dry] = [Math.round(10 * v) < Math.round(10 * d.least[0]), v <= 0];
        const kilns = i ? Array.from({ length: d.of }, (_, n) => `<i${out(i) && n < d.kilns ? ' class="out"' : ""}></i>`).join("") : "";
        return `<div${i ? ` data-set="${esc(JSON.stringify({ from: i }))}"` : ""} class="${low ? "low" : ""}${dry ? " dry" : ""}"><span class="tank"><span class="full" style="height:${level(v)}"></span>${d.after && i >= s.from ? `<span class="was" style="bottom:${level(d.days[i]!)}"></span>` : ""}${i % 12 ? "" : `<span class="counted" style="bottom:${level(d.days[i]!)}"></span>`}</span><b>${dry ? "0" : fmt(v)}</b><small>${(MONTHS[(i + 11) % 12] ?? "").slice(0, 3)}</small><span class="lit">${kilns}</span></div>`;
      })
      .join("");
    return `<div class="silos" aria-hidden="true"><p class="yl">days of cement in stock at each month’s end, ${esc(originName(s.district))}, ${d.year}</p><div class="row">${silos}<p class="least" style="--at:${(clamp(d.least[0], 0, top) / top).toFixed(4)}"><span>${fmt(d.least[0])} days, the fewest since ${d.first}</span></p></div><ul class="key"><li><i class="full"></i>In stock</li>${d.after ? '<li><i class="was"></i>Without the stop</li>' : ""}<li><i class="counted"></i>Counted by USGS</li><li><i class="fire"></i>A kiln at work</li>${d.after ? '<li><i class="out"></i>Stopped</li>' : ""}</ul></div>${reads([
      ["Lowest stock", inDays(now[k]!), d.empty ? `by the end of ${d.empty}` : `at the end of ${MONTHS[k - 1]}`, Math.round(10 * now[k]!) < Math.round(10 * d.least[0]) ? "hold" : undefined],
      ["Cement not made", d.lost ? `${fmt(Math.round(d.lost / 1000) * 1000)} t` : "none", d.lost ? `in ${d.months === 1 ? "one month" : `${d.months} months`}` : "every kiln at work"],
      ["At the year’s end", inDays(now[12]!), d.after ? `${inDays(d.days[12]!)} without the stop` : `${inDays(d.days[0]!)} a year before`],
      [`Fewest since ${d.first}`, inDays(d.least[0]), `${d.least[2]} ${d.least[1]}`],
    ])}`;
  },
  shot: (s, d) => ({ args: args(s, d) }),
});
