/**
 * `quality target`: how high above the specified strength a mix should aim, by what 30 tests after a record of the same
 * mix really did, and at which aim stronger concrete and low tests cost least together.
 */
import { chart, figure, fmt, pct, reads, trace, usd, type Span } from "./lib";

export interface State {
  /** psi: the standard deviation of the mix's record. */
  sd: number;
  /** psi that the plant aims above the usual rule. */
  over: number;
  /** Dollars: what one low test costs. */
  price: string;
}
interface Row {
  aim: number;
  /** Percent of single tests more than 500 psi under the specified strength, and of averages of three under it. */
  tests: number;
  averages: number;
  /** Of 100 jobs of 30 tests, those with a low average. */
  jobs: number;
}
export interface Data {
  rule: Row;
  yours: Row;
  /** The rule's aim and every 200 psi above it. */
  more: Row[];
  best: { aim: number; most: boolean; stronger: number; low: number; atRule: number };
}
export const FC = 3000;
/** Dollars for a cubic yard that is 100 psi stronger, and the cubic yards for each test. */
export const STRONGER = 0.97;
export const YARDS = 100;
export const PRICES = ["2000", "5000", "10000", "25000", "50000"];
/** The usual rule's least average after 30 tests, as in ACI 301. */
export const ruleAim = (sd: number) => Math.max(Math.ceil((100 * (FC - 500) + 233 * sd) / 100), Math.ceil((100 * FC + 134 * sd) / 100));

const args = (s: State) => ["quality", "target", "--fc-psi", String(FC), "--sd-psi", String(s.sd), "--tests", "30", "--mean-psi", String(ruleAim(s.sd) + s.over), "--low-test-usd", s.price, "--usd-per-100-psi", String(STRONGER), "--yd3-per-test", String(YARDS)];
const row = (r: any): Row => ({ aim: Number(r.aim_psi), tests: Number(r.low_tests_percent), averages: Number(r.low_averages_percent), jobs: Number(r.jobs_of_30.with_low_averages_percent) });
const psi = (v: number) => `${fmt(v)} psi`;

/** A hundred jobs, the ones with a low average first. */
const hundred = (name: string, r: Row, cls: string) =>
  `<figure class="${cls}"><p><b>${r.jobs} of 100</b>${name}, ${psi(r.aim)}</p><div>${Array.from({ length: 100 }, (_, i) => `<i${i < r.jobs ? ' class="low"' : ""}></i>`).join("")}</div></figure>`;

export default figure<State, Data>({
  state: { sd: 600, over: 400, price: "10000" },
  needs: "quality target",
  async run(ask, s) {
    const d = (await ask(args(s))).data.told;
    const b = d.least_cost.by_price[0];
    return {
      rule: row(d.rule),
      yours: row(d.yours),
      more: d.by_aim.map(row),
      best: { aim: Number(b.aim_psi), most: b.at_most, stronger: Number(b.stronger_usd_per_yd3), low: Number(b.low_usd_per_yd3), atRule: Number(b.low_usd_per_yd3_at_rule) },
    };
  },
  show: { sd: (v) => psi(v), over: (v) => (v ? `${fmt(v)} psi over the rule` : "the rule’s own") },
  say(s, { rule, yours, best }) {
    const jobs = s.over
      ? `<b>Aim at ${psi(yours.aim)}, and ${yours.jobs} of 100 jobs see a low average of three.</b> At the rule’s ${psi(rule.aim)} it’s ${rule.jobs}.`
      : `<b>At the rule’s ${psi(rule.aim)}, ${rule.jobs} of 100 jobs see a low average of three.</b>`;
    return `${jobs} When a low test costs ${usd(Number(s.price))}, ${best.aim === rule.aim ? "the rule’s aim is the cheapest one" : `${psi(best.aim)} is the cheapest aim`}.`;
  },
  view(s, { rule, yours, more, best }) {
    const cost = (r: Row) => [((r.aim - rule.aim) / 100) * STRONGER, (Number(s.price) * r.tests) / 100 / YARDS] as const;
    const x: Span = [rule.aim, more.at(-1)!.aim];
    const totals = more.map((r) => cost(r)[0] + cost(r)[1]);
    const top = Math.max(...totals);
    const step = [0.5, 1, 2, 3, 5, 10].find((v) => top < 4 * v) ?? 20;
    const y: Span = [0, 4 * step];
    const [stronger, all] = [more.map((r): [number, number] => [r.aim, cost(r)[0]]), more.map((r, i): [number, number] => [r.aim, totals[i]!])];
    const flat: [number, number][] = [[x[1], 0], [x[0], 0]];
    const mine = cost(yours);
    const saved = best.atRule - best.stronger - best.low;
    return `<div class="hundreds" aria-hidden="true">${hundred("jobs at the rule’s aim", rule, "")}${hundred("jobs at yours", yours, "ours")}</div>${chart({
      cls: "aims",
      x,
      y,
      xs: more.filter((_, i) => i % 2 === 0).map((r): [number, string] => [r.aim, fmt(r.aim)]),
      ys: [1, 2, 3, 4].map((k): [number, string] => [k * step, usd(k * step, step % 1 ? 2 : 0)]),
      yl: "dollars a cubic yard",
      xl: "average to aim at, psi",
      marks: `<path class="risk" d="${trace(all, x, y)}${trace([...stronger].reverse(), x, y).replace("M", "L")}z"/><path class="cement" d="${trace(stronger, x, y)}${trace(flat, x, y).replace("M", "L")}z"/><path class="total" d="${trace(all, x, y)}"/>`,
      over: `<b class="mine" style="left:${pct(Math.min(yours.aim, x[1]), ...x)};top:${pct(mine[0] + mine[1], y[1], y[0])}"></b>${best.aim <= x[1] ? `<b class="best${best.aim > x[0] + 0.7 * (x[1] - x[0]) ? " late" : ""}" style="left:${pct(best.aim, ...x)}"><span>cheapest, ${fmt(best.aim)}</span></b>` : ""}`,
    })}<ul class="key aim-key" aria-hidden="true"><li><i class="cement"></i>Stronger concrete</li><li><i class="risk"></i>Low tests</li><li><i class="mine"></i>Your aim</li></ul>${reads([
      ["Low averages of three", `${fmt(yours.averages, 1)}%`, `${fmt(rule.averages, 1)}% at the rule’s aim`, s.over ? "go" : undefined],
      ["Low single tests", `${fmt(yours.tests, 1)}%`, `${fmt(rule.tests, 1)}% at the rule’s aim`, s.over ? "go" : undefined],
      ["Cheapest aim", psi(best.aim), `${psi(best.aim - FC)} over the ${fmt(FC)} specified`],
      ["What it saves", `${usd(saved, 2)} a yard`, "against the rule’s aim", saved > 0.005 ? "go" : undefined],
    ])}`;
  },
  shot: (s) => ({ args: args(s) }),
});
