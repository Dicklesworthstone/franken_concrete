/**
 * `quality early`: what a break after a few days says about the 28-day test of the same sample, by what thousands of real
 * samples still gained, beside the printed curve that takes the gain for a percentage.
 */
import { chart, figure, fmt, pct, reads, trace, type Span } from "./lib";

export interface State {
  /** Days: how old the cylinders were. */
  age: string;
  /** psi that they broke at. */
  psi: number;
  /** The month in which the sample was made, from 1. */
  month: number;
  /** psi specified at 28 days. */
  fc: string;
}
interface Tenth {
  from: number;
  to: number;
  /** psi still to come, and that as a percent of the early break. */
  gain: number;
  percent: number;
}
export interface Data {
  expected: number;
  least: number;
  most: number;
  gain: number;
  /** Percent of such samples that end below the specified strength, and more than 500 psi below it. */
  below: number;
  low: number;
  /** The early break that would leave 5 in 100 below; null when none does. */
  enough: number | null;
  /** What ACI 209's curve makes of the break. */
  printed: number;
  /** So few samples broke this weak that their number has to be told; null for any other break. */
  weak: number | null;
  /** psi by which this rule and ACI 209's curve usually missed at this age, on contracts they had not seen. */
  misses: [ours: number, theirs: number];
  /** 7-day breaks from the weakest tenth to the strongest. */
  strengths: Tenth[];
}
/** The ages that the checks put together. */
const CHECKED: Record<string, string> = { "3": "3 to 6", "7": "7", "14": "14" };
export const MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
/** ACI 209's share of the 28-day strength after `t` days, for moist-cured cement of type I. */
export const printed = (t: number) => t / (4 + 0.85 * t);

const args = (s: State) => ["quality", "early", "--age-days", s.age, "--psi", String(s.psi), "--made-month", String(s.month), "--fc-psi", s.fc];
const psi = (v: number) => `${fmt(v)} psi`;
/** To the nearest ten, which is as much as a sentence needs. */
const about = (v: number) => fmt(Math.round(v / 10) * 10);

export default figure<State, Data>({
  state: { age: "7", psi: 3400, month: 6, fc: "4000" },
  needs: "quality early",
  async run(ask, s) {
    const d = (await ask(args(s))).data;
    const t = d.told;
    const enough = t.early_break_needed.find((r: any) => r.below_specified_percent === "5").psi;
    const checked = d.checks.rivals.find((r: any) => r.age_days === CHECKED[s.age] && r.breaks === "all");
    return {
      expected: Number(t.expected_psi),
      least: Number(t.eight_of_ten_psi.from),
      most: Number(t.eight_of_ten_psi.to),
      gain: Number(t.gain_psi),
      below: Number(t.below_specified_percent),
      low: Number(t.more_than_500_below_percent),
      enough: enough === null ? null : Number(enough),
      printed: Number(t.aci_209_psi),
      weak: t.weak_breaks ? Number(t.weak_breaks.samples) : null,
      misses: [Number(checked.rule.usual_miss_psi), Number(checked.aci_209.usual_miss_psi)],
      strengths: d.by_strength.map((r: any) => ({ from: Number(r.from_psi), to: Number(r.to_psi), gain: Number(r.gain_psi), percent: Number(r.gain_percent) })),
    };
  },
  show: { psi: (v) => psi(v), month: (v) => MONTHS[v - 1]! },
  say(s, d) {
    const share = d.below < 1 ? "Fewer than 1 in 100 end" : `About ${Math.round(d.below)} in 100 end`;
    const off = d.printed - d.expected;
    const rule = s.age === "7" ? "The usual 70% rule" : "The printed curve of ACI 209";
    const beside = Math.abs(off) < 75 ? `${rule} says nearly the same here.` : `${rule} would say ${about(d.printed)}, ${about(Math.abs(off))} psi ${off > 0 ? "more" : "less"}.`;
    return `<b>Expect about ${about(d.expected)} psi on day 28. Eight samples in ten end between ${about(d.least)} and ${about(d.most)}.</b> ${share} below the ${fmt(Number(s.fc))} specified. ${beside}`;
  },
  view(s, d) {
    const [age, fc] = [Number(s.age), Number(s.fc)];
    // Days on a scale of their logarithms, on which the rule is a straight line.
    const on = Math.log;
    const x: Span = [on(age / 1.25), on(28 * 1.15)];
    const y: Span = [1000 * Math.floor(Math.min(s.psi, fc) / 1000 - 0.4), 1000 * Math.ceil(Math.max(d.most, d.printed, fc) / 1000 + 0.1)];
    // Closer together at the break, where the fan opens fastest.
    const steps = Array.from({ length: 25 }, (_, i) => age * (28 / age) ** ((i / 24) ** 2));
    // A sample strays from the line as the root of the logarithm of time.
    const spread = (t: number) => Math.sqrt(on(t / age) / on(28 / age));
    const line = (t: number) => s.psi + (d.gain * on(t / age)) / on(28 / age);
    const upper = steps.map((t): [number, number] => [on(t), line(t) + (d.most - d.expected) * spread(t)]);
    const lower = steps.map((t): [number, number] => [on(t), line(t) + (d.least - d.expected) * spread(t)]);
    const curve = steps.map((t): [number, number] => [on(t), (s.psi * printed(t)) / printed(age)]);
    const days = [3, 7, 14, 28].filter((t) => t >= age);
    const at = (v: number) => pct(v, y[1], y[0]);
    const apart = y[1] - y[0] > 5000 ? 2000 : 1000;
    const ys = Array.from({ length: Math.floor((y[1] - y[0]) / apart) + 1 }, (_, i): [number, string] => [y[0] + i * apart, fmt(y[0] + i * apart)]);
    // What dividing by the printed share would have added to the middle of each group.
    const adds = d.strengths.map((r) => ((100 * r.gain) / r.percent) * (1 / printed(7) - 1));
    const top = Math.max(...adds, ...d.strengths.map((r) => r.gain)) * 1.05;
    const [last, more] = [pct(on(28), ...x), d.printed > d.expected];
    // Under its line where the break stands on it, above it otherwise.
    const under = s.psi > fc - 0.1 * (y[1] - y[0]);
    return `${chart({
      cls: "ripen",
      x,
      y,
      xs: days.map((t): [number, string] => [on(t), `day ${t}`]),
      ys,
      yl: "psi",
      marks: `<path class="fan" d="${trace(upper, x, y)}${trace([...lower].reverse(), x, y).replace("M", "L")}z"/><path class="asked" d="${trace([[x[0], fc], [x[1], fc]], x, y)}"/><path class="printed" d="${trace(curve, x, y)}"/><path class="rule" d="${trace(steps.map((t) => [on(t), line(t)]), x, y)}"/>`,
      over: `<i class="early" style="left:${pct(on(age), ...x)};top:${at(s.psi)}"></i><i class="late" style="left:${last};top:${at(d.expected)}"></i><b class="fc ${under ? "under" : "over"}" style="top:${at(fc)}">specified</b><b class="aci ${more ? "over" : "under"}" style="left:${last};top:${at(d.printed)}">${s.age === "7" ? "70% rule" : "ACI 209"} ${about(d.printed)}</b><b class="end ${more ? "under" : "over"}" style="left:${last};top:${at(d.expected)}">about ${about(d.expected)}</b>`,
    })}<div class="gains"><p>What 7-day breaks still gained by day 28, psi</p><ol aria-hidden="true">${d.strengths
      .map((r, i) => {
        const here = s.age === "7" && s.psi >= r.from && s.psi < (d.strengths[i + 1]?.from ?? Infinity);
        return `<li${here ? ' class="here"' : ""}><div><i style="height:${((100 * r.gain) / top).toFixed(1)}%"><b>${fmt(r.gain)}</b></i><s style="bottom:${((100 * adds[i]!) / top).toFixed(1)}%"></s></div><span>${(r.from / 1000).toFixed(1)}–${(r.to / 1000).toFixed(1)}k</span></li>`;
      })
      .join("")}</ol><ul class="key"><li><i></i>Really gained, by the strength on day 7</li><li><s></s>What dividing by 0.7 adds</li></ul></div>${reads([
      ["Below specified", d.below < 1 ? "under 1%" : `${fmt(d.below, d.below < 10 ? 1 : 0)}%`, d.low < 0.05 ? "almost none by over 500 psi" : `${fmt(d.low, 1)}% by over 500 psi`, d.below > 10 ? "hold" : "go"],
      ["Still to come", psi(d.gain), `${fmt((100 * d.gain) / s.psi)}% of the early break`],
      [`Enough on day ${s.age}`, d.enough === null ? "none seen" : psi(d.enough), "leaves 5 in 100 below", d.enough !== null && s.psi >= d.enough ? "go" : undefined],
      d.weak === null ? ["Usual miss", psi(d.misses[0]), `${fmt(d.misses[1])} for ${s.age === "7" ? "the 70% rule" : "ACI 209"}, on new contracts`] : ["Seen this weak", `${d.weak} samples`, "of 2,486, so take the chance as rough"],
    ])}`;
  },
  shot: (s) => ({ args: args(s) }),
});
