/** `mix compare`: what steadier test results are worth in cement. */
import base from "../../../fixtures/quality/matched_comparison.json";
import { clamp, exact, figure, fmt, num, pct, reads, usd } from "./lib";

interface State {
  now: number;
  then: number;
  volume: number;
}
const input = (s: State) => {
  const d = structuredClone(base) as any;
  d.reference.mix = "today";
  d.candidate.mix = "steadier";
  d.reference.dispersion.standard_deviation_psi = String(s.now);
  d.candidate.dispersion.standard_deviation_psi = String(s.then);
  return d;
};
const LO = 2600;
const HI = 6800;
const FC = 4000;
const H = 200;

/** A bell with its peak at the required average, drawn from LO to HI. */
function bell(mean: number, sd: number, cls: string) {
  const y = (x: number) => H - Math.exp(-(((x - mean) / sd) ** 2) / 2) * (330 / sd) * 0.92 * H;
  const xs = Array.from({ length: 121 }, (_, i) => LO + ((HI - LO) * i) / 120);
  const X = (x: number) => ((x - LO) / (HI - LO)) * 1000;
  const line = xs.map((x, i) => `${i ? "L" : "M"}${X(x).toFixed(1)} ${y(x).toFixed(1)}`).join("");
  const tail = xs.filter((x) => x <= FC);
  return `<path class="fill ${cls}" d="${line}V${H}H0Z"/><path class="tail ${cls}" d="M0 ${H}${tail.map((x) => `L${X(x).toFixed(1)} ${y(x).toFixed(1)}`).join("")}L${X(FC).toFixed(1)} ${y(FC).toFixed(1)}V${H}Z"/><path class="bell ${cls}" d="${line}"/>`;
}

/** Where thirty evenly likely results fall on a bell, in standard deviations, good to 0.0005. */
const THIRTY = Array.from({ length: 30 }, (_, i) => {
  const p = (i + 0.5) / 30;
  const t = Math.sqrt(-2 * Math.log(Math.min(p, 1 - p)));
  const z = t - (2.515517 + 0.802853 * t + 0.010328 * t * t) / (1 + 1.432788 * t + 0.189269 * t * t + 0.001308 * t ** 3);
  return p < 0.5 ? -z : z;
});
/** Thirty cylinders on the strength scale. Some low ones are expected; the ACI target allows for them. */
function rug(mean: number, sd: number, cls: string, name: string) {
  const at = THIRTY.map((z) => mean + z * sd);
  const low = at.filter((v) => v < FC).length;
  return `<div class="rug ${cls}"><span>${name}</span><div>${at.map((v) => `<i class="${v < FC ? "low" : ""}" style="left:${pct(clamp(v, LO, HI), LO, HI)}"></i>`).join("")}</div><b>${low} of 30 under</b></div>`;
}

export default figure<State, any>({
  state: { now: 512, then: 412, volume: 200 },
  run: (ask, s) => ask(["mix", "compare", "--input", "compare.json"], { "compare.json": input(s) }).then((r) => r.data),
  show: { now: (v) => `${v} psi`, then: (v) => `${v} psi`, volume: (v) => `${fmt(v)},000 yd³` },
  say(_, d) {
    const lb = num(d.cement_equivalent.reduction_lb_per_yd3);
    if (!lb) return "<b>No difference.</b> The same scatter needs the same cement.";
    return lb > 0 ? `<b>${fmt(lb, 1)} lb less cement in every yard,</b> for the same specified strength.` : `<b>${fmt(-lb, 1)} lb more cement in every yard.</b> The second mix scatters more.`;
  },
  view(s, d) {
    const [a, b] = [num(d.reference.required_average_psi), num(d.candidate.required_average_psi)];
    const c = d.cement_equivalent;
    const mark = (x: number, cls: string, text: string) => `<p class="at ${cls}" style="left:${pct(x, LO, HI)}"><b>${fmt(x)}</b>${text}</p>`;
    const perYard = num(c.reduction_usd_per_yd3);
    return `<div class="bells" aria-hidden="true"><svg viewBox="0 0 1000 ${H}" preserveAspectRatio="none">${bell(a, s.now, "now")}${bell(b, s.then, "then")}</svg>
<i class="spec" style="left:${pct(FC, LO, HI)}"></i><p class="at spec" style="left:${pct(FC, LO, HI)}"><b>4,000</b>specified</p>${mark(a, "now", "today’s target")}${mark(b, "then", "steadier target")}</div>
<div class="rugs" aria-hidden="true">${rug(a, s.now, "now", "30 tests today")}${rug(b, s.then, "then", "30 steadier tests")}</div>${reads([
      ["Target falls by", `${exact(d.required_average_reduction_psi)} psi`, "average strength the mix has to reach"],
      ["Cement", `${exact(c.reduction_lb_per_yd3)}\u00a0lb/yd³`, "at 8 psi per pound", num(c.reduction_lb_per_yd3) > 0 ? "go" : undefined],
      ["Material cost", `${usd(perYard, 2)}/yd³`, "at $0.077 a pound"],
      ["Over a year", usd(perYard * s.volume * 1000), `× ${fmt(s.volume * 1000)} yd³, multiplied by this page`],
    ])}`;
  },
  shot: (s) => ({ args: ["mix", "compare", "--input", "compare.json"], files: { "compare.json": input(s) } }),
});
