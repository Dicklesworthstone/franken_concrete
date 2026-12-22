/** `market reserve`: hold the plant for a job you might not win, or sell the window today. */
import base from "../../../fixtures/market/reservation.json";
import { along, chart, figure, fmt, num, pct, reads, usd, type Span } from "./lib";

interface State {
  p: number;
  fee: number;
  firm: number;
}
const input = (s: State) => {
  const d = structuredClone(base) as any;
  d.terms.option_fee = String(s.fee);
  d.terms.firm_margin = String(s.firm);
  d.award_probabilities = [String(s.p / 100)];
  return d;
};
const Y: Span = [0, 7000];
const py = (v: number) => +(1000 - along(v, Y)).toFixed(1);
const top = (v: number) => pct(v, Y[1], Y[0]);

export default figure<State, any>({
  state: { p: 50, fee: 600, firm: 4000 },
  run: (ask, s) => ask(["market", "reserve", "--input", "window.json"], { "window.json": input(s) }).then((r) => r.data),
  show: { p: (v) => `${v}%`, fee: (v) => usd(v), firm: (v) => usd(v) },
  say(s, d) {
    const v = d.valuations[0];
    const e = num(v.expected_reserve_margin);
    if (v.choice === "Tie") return `<b>Either one.</b> Both are worth ${usd(e)}.`;
    return v.choice === "Firm"
      ? `<b>Take the firm job.</b> Holding the plant is worth ${usd(e)} on average, against ${usd(s.firm)} in hand.`
      : `<b>Hold the plant.</b> The bid is worth ${usd(e)} on average, against ${usd(s.firm)} in hand.`;
  },
  view(s, d) {
    const lose = num(d.expired.margin);
    const win = num(d.converted.margin_if_fulfilled);
    const e = num(d.valuations[0].expected_reserve_margin);
    const at = d.break_even.kind === "At" ? num(d.break_even.probability) : null;
    const f = d.break_even.probability;
    return `${chart({
      x: [0, 100],
      y: Y,
      xs: [0, 25, 50, 75, 100].map((v) => [v, `${v}%`]),
      ys: [0, 2000, 4000, 6000].map((v) => [v, usd(v)]),
      cls: "bid",
      yl: "what the plant time earns",
      xl: "chance the bid wins",
      drag: { x: "p" },
      marks: `${
        at == null ? "" : `<path class="loss" d="M${at * 1000} ${py(s.firm)}H0V${py(lose)}Z"/><path class="gain" d="M${at * 1000} ${py(s.firm)}H1000V${py(win)}Z"/><path class="even" d="M${at * 1000} 0V1000"/>`
      }<path class="firm" d="M0 ${py(s.firm)}H1000"/><path class="hold" d="M0 ${py(lose)}L1000 ${py(win)}"/>`,
      over: `<b class="name firm" style="top:${top(s.firm)}">take the firm job</b><b class="name hold" style="top:${top(win)}">hold for the bid</b>${
        at == null ? "" : `<b class="cross${at > 0.5 ? " flip" : ""}" style="left:${pct(at, 0, 1)}">worth the same at ${fmt(at * 100, 1)}%</b>`
      }<i class="dot" style="left:${s.p}%;top:${top(e)}"></i>`,
    })}${reads([
      ["If the bid wins", usd(win), "the fee comes off the invoice"],
      ["If it loses", usd(lose), `the ${usd(s.fee)} fee, plus ${usd(num(d.expired.salvage_margin))} of late sales`],
      ["Break-even chance", at == null ? "none" : `${f.numerator}/${f.denominator}`, at == null ? "one choice always wins" : "exact, never rounded"],
    ])}`;
  },
  shot: (s) => ({ args: ["market", "reserve", "--input", "window.json"], files: { "window.json": input(s) } }),
});
