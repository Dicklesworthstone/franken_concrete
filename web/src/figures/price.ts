/** `twin price`: what a tonne of cement sold for at the mill, by district and year, and how full the kilns were. */
import { clear, districts, mills, states, tall, wide } from "../districts";
import { originName } from "../names";
import { chart, esc, figure, fmt, pct, reads, trace, usd, type Ask, type Span } from "./lib";

interface State {
  district: string;
  year: number;
}
interface Data {
  years: number[];
  /** Dollars of the year for a tonne: the nation's mean, and each district's in the map's order. */
  nation: number[];
  prices: number[][];
  /** Percent of what the kilns could have made, where USGS printed it. */
  use: (number | null)[][];
}

const args = (s: State) => ["twin", "price", "--district", s.district];

let known: Promise<Data> | undefined;
const table = (ask: Ask) =>
  (known ??= Promise.all(districts.map(async ([district]) => (await ask(args({ district, year: 0 }))).data)).then(
    (all) => {
      const years = (all[0].nation as any[]).map((n) => Number(n.year));
      const row = (data: any, year: number) => (data.rows as any[]).find((r) => Number(r.year) === year);
      return {
        years,
        nation: (all[0].nation as any[]).map((n) => Number(n.price)),
        prices: all.map((data) => years.map((y) => Number(row(data, y).price))),
        use: all.map((data) => years.map((y) => (row(data, y).use === null ? null : Number(row(data, y).use)))),
      };
    },
    (error) => {
      known = undefined;
      throw error;
    },
  ));

const signed = (v: number) => {
  const whole = Math.round(v) || 0;
  return `${whole > 0 ? "+" : ""}${fmt(whole)}%`;
};
/** Two districts share a verb, one has it to itself. */
const several = (name: string) => / and /.test(originName(name));

function map(s: State, d: Data, k: number) {
  const now = d.prices.map((p) => p[k]!);
  const [low, high] = [Math.min(...now), Math.max(...now)];
  const own = districts.findIndex(([name]) => name === s.district);
  const land = states
    .map(([, n, path]) => {
      const press = n < 0 ? "" : ` data-set="${esc(JSON.stringify({ district: districts[n]![0] }))}"`;
      return `<path d="${path}"${n < 0 ? ' class="none"' : ""} style="--t:${n < 0 ? 0 : (10 + (76 * (now[n]! - low)) / (high - low)).toFixed(0)}%"${press}/>`;
    })
    .join("");
  const chosen = states.filter(([, n]) => n === own).map(([, , path]) => path);
  // The chosen one always has its label, and then those that are furthest from the mean.
  const labels = districts
    .map(([, x, y], n) => ({ x, y, n, far: n === own ? Infinity : Math.abs(now[n]! - d.nation[k]!), text: usd(now[n]!) }))
    .toSorted((a, b) => b.far - a.far);
  const named = clear(labels, 1 / 0.42);
  const always = new Set(clear(named, 1 / 0.27));
  return `<div class="land" aria-hidden="true"><svg viewBox="0 0 ${wide} ${tall}"><g class="states">${land}</g><path class="chosen" d="${chosen.join("")}"/><path class="mills" d="${mills}"/></svg>${named
    .map((l) => `<b class="${l.n === own ? "own" : ""}${always.has(l) ? "" : " roomy"}" style="left:${pct(l.x, 0, wide)};top:${pct(l.y, 0, tall)}">${l.text}</b>`)
    .join("")}</div>`;
}

export default figure<State, Data>({
  state: { district: "Kansas", year: 2023 },
  needs: "twin price",
  run: table,
  say(s, d) {
    const k = d.years.indexOf(s.year);
    const now = districts.map(([name], n) => ({ name, price: d.prices[n]![k]! })).toSorted((a, b) => a.price - b.price);
    const [least, most] = [now[0]!, now.at(-1)!];
    const own = now.find((o) => o.name === s.district)!;
    const off = Math.round((100 * (own.price - d.nation[k]!)) / d.nation[k]!);
    const inYear = `In ${s.year} a tonne of cement sold for ${usd(least.price)} at the mill in ${originName(least.name)} and ${usd(most.price)} in ${originName(most.name)}.`;
    const mean = `The country’s mean was ${usd(d.nation[k]!)}`;
    return `<b>${inYear}</b> ${mean}${own === least || own === most ? "." : `, and ${originName(own.name)} ${several(own.name) ? "were" : "was"} ${off ? `${Math.abs(off)}% ${off < 0 ? "under" : "over"} it` : "right on it"}, at ${usd(own.price)}.`}`;
  },
  view(s, d) {
    const k = d.years.indexOf(s.year);
    const own = districts.findIndex(([name]) => name === s.district);
    const [x, y]: [Span, Span] = [[d.years[0]!, d.years.at(-1)!], [40, 200]];
    const line = (p: number[]) => trace(p.map((v, i): [number, number] => [d.years[i]!, v]), x, y);
    const [price, mean, use] = [d.prices[own]![k]!, d.nation[k]!, d.use[own]![k]!];
    return `<div class="perton">${map(s, d, k)}<div>${chart({
      cls: "prices",
      x,
      y,
      xs: d.years.filter((v) => (v - x[0]) % 5 === 0).map((v) => [v, String(v)]),
      ys: [[50, "$50"], [100, "$100"], [150, "$150"], [200, "$200"]],
      yl: "dollars of the year for a tonne at the mill",
      drag: { x: "year" },
      marks: `<path class="rest" d="${d.prices.filter((_, n) => n !== own).map(line).join("")}"/><path class="mean" d="${line(d.nation)}"/><path class="is" d="${line(d.prices[own]!)}"/><path class="at" d="M${(((s.year - x[0]) / (x[1] - x[0])) * 1000).toFixed(1)} 0V1000"/>`,
      over: `<i class="here" style="left:${pct(s.year, ...x)};top:${pct(price, y[1], y[0])}"></i>`,
    })}<ul class="key" aria-hidden="true"><li><i class="is"></i>${esc(originName(s.district))}</li><li><i class="mean"></i>The country</li><li><i class="rest"></i>The other districts</li></ul></div></div>${reads([
      [`At the mill, ${s.year}`, usd(price), `a tonne in ${originName(s.district)}`],
      ["Against the country", signed((100 * (price - mean)) / mean), `whose mean was ${usd(mean)}`],
      ["Its kilns ran at", use === null ? "not printed" : `${fmt(use)}%`, use === null ? "USGS gives it from 2004 on" : "of what they could have made"],
      ["Since 2003", signed((100 * (price - d.prices[own]![0]!)) / d.prices[own]![0]!), `from ${usd(d.prices[own]![0]!)}`],
    ])}`;
  },
  shot: (s) => ({ args: args(s) }),
});
