/**
 * `mix wait`: how many days concrete needs for a strength when it is colder or warmer than in the laboratory. The mixes
 * are real ones, so the cylinders that were kept cold or hot stand beside what the engine says.
 */
import { kept, MIXES, mixOf } from "../scenarios/wait";
import { chart, clamp, figure, fmt, pct, reads, trace, type Span } from "./lib";

interface State {
  mix: string;
  /** °F: the concrete's own temperature. */
  temp: number;
  need: number;
}
interface When {
  days: number;
  /** It may have had it before: earlier than this the engine says nothing. */
  most: boolean;
}
interface Data {
  lab: number;
  expected: When | null;
  /** With room for 18% less than expected. */
  safe: When | null;
  older: When | null;
  curve: [day: number, expected: number, low: number][];
}

const args = (s: State) => ["mix", "wait", "--lab", mixOf(s.mix).lab.map(([d, psi]) => `${d}:${psi}`).join(","), "--need-psi", String(s.need), "--concrete-f", String(s.temp)];
const at = (w: any): When | null => w && { days: Number(w.days), most: w.at_most };
const days = (v: number) => (v < 1.05 ? `${fmt(v * 24)} hours` : `${fmt(v, v < 9.95 && v % 1 ? 1 : 0)} days`);
const until = (w: When) => `${w.most ? "at most " : ""}${days(w.days)}`;
const Y: Span = [0, 8000];

export default figure<State, Data>({
  state: { mix: MIXES[2]!.id, temp: 50, need: 3500 },
  needs: "mix wait",
  async run(ask, s) {
    const { told } = (await ask(args(s))).data;
    return {
      lab: Number(told.in_lab.days),
      expected: at(told.expected),
      safe: at(told.low_end),
      older: at(told.other_rules.datum_14f),
      curve: told.by_day.map((d: any) => [Number(d.day), Number(d.expected_psi), Number(d.low_end_psi)]),
    };
  },
  show: { temp: (v) => `${v} °F`, need: (v) => `${fmt(v)} psi` },
  say(s, d) {
    const lab = `The laboratory’s cylinders, kept at 73 °F, had it after ${days(d.lab)}.`;
    if (!d.safe) return `<b>At ${s.temp} °F the engine expects ${fmt(s.need)} psi after ${d.expected ? until(d.expected) : "more than the tests ran"}.</b> ${lab} So close to the mix’s full strength it leaves out the safe date, because hot concrete often ends up weaker.`;
    if (d.safe.most) return `<b>At ${s.temp} °F, ${fmt(s.need)} psi is there within ${days(d.safe.days)}.</b> ${lab} That already leaves room for a batch that comes out 18% weaker.`;
    return `<b>At ${s.temp} °F, wait ${days(d.safe.days)} for ${fmt(s.need)} psi.</b> ${lab} ${d.expected ? `Here it should be there ${d.expected.most ? "within" : "after"} ${days(d.expected.days)}, and the rest is room for a batch that comes out 18% weaker.` : ""}`;
  },
  view(s, d) {
    const mix = mixOf(s.mix);
    const last = d.safe?.days ?? d.expected?.days ?? 28;
    const x: Span = [0, [14, 28, 56, 112].find((end) => last < 0.96 * end) ?? 140];
    const seen = d.curve.filter(([day]) => day <= x[1]);
    // The last cylinders were broken a few hours after the 28 days.
    const labs = mix.lab.filter(([day]) => day <= x[1] + 0.3);
    const band = seen.length > 1 ? `<path class="room" d="${trace(seen.map(([day, e]) => [day, e]), x, Y)}${trace(seen.map(([day, , low]): [number, number] => [day, low]).reverse(), x, Y).replace("M", "L")}z"/>` : "";
    const test = kept(mix, s.temp);
    const dots = (points: [number, number][], cls: string) => points.filter(([day, psi]) => day <= x[1] + 0.3 && psi <= Y[1]).map(([day, psi]) => `<i class="${cls}" style="left:${pct(day, ...x)};top:${pct(psi, Y[1], Y[0])}"></i>`).join("");
    const flag = (w: When | null, cls: string) => (w && w.days <= x[1] ? `<b class="${cls}${w.days > 0.8 * x[1] ? " late" : ""}" style="left:${pct(w.days, ...x)};top:${pct(s.need, Y[1], Y[0])}"><span>${days(w.days)}</span></b>` : "");
    const step = x[1] / 7;
    return `${chart({
      cls: "wait",
      x,
      y: Y,
      xs: Array.from({ length: 8 }, (_, i): [number, string] => [i * step, i ? `${i * step}` : "0"]),
      ys: [[2000, "2,000"], [4000, "4,000"], [6000, "6,000"], [8000, "8,000"]],
      yl: "psi",
      xl: "days after the pour",
      drag: { y: "need" },
      marks: `${band}<path class="lab" d="${trace(labs, x, Y)}"/><path class="is" d="${trace(seen.map(([day, e]) => [day, e]), x, Y)}"/><path class="need" d="M0 ${1000 - ((clamp(s.need, ...Y) - Y[0]) / (Y[1] - Y[0])) * 1000}H1000"/>`,
      over: `${dots(labs, "in-lab")}${test ? dots(test.broken, "broken") : ""}${d.expected?.days === d.safe?.days ? "" : flag(d.expected, "first")}${flag(d.safe, "then")}`,
    })}<ul class="key wait-key" aria-hidden="true"><li><i class="in-lab"></i>Laboratory, 73 °F</li><li><i class="is"></i>Expected at ${s.temp} °F</li><li><i class="room"></i>Room for 18% less</li>${test ? `<li><i class="broken"></i>Cylinders kept at ${test.at}</li>` : ""}</ul>${reads([
      ["In the laboratory", days(d.lab), "at 73 °F"],
      ["Expected", d.expected ? until(d.expected) : "not told", `at ${s.temp} °F`],
      ["With room to spare", d.safe ? until(d.safe) : "not told", d.safe ? "enough even if it comes out 18% weaker" : `above 90% of this mix’s strength when it is ${s.temp} °F`, d.safe ? "go" : undefined],
      ["The older rule of thumb", d.older ? until(d.older) : "not told", "counts every degree over 14 °F"],
    ])}`;
  },
  shot: (s) => ({ args: args(s) }),
});
