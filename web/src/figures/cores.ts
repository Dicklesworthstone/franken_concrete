/**
 * `quality investigate`: one low break, followed to the end of its case. The engine says after each finding which steps
 * have to follow and which fall away, and refuses to close the case while one of them is open.
 */
import { code, figure, fmt, num, pct, reads, type Ask } from "./lib";

export interface State {
  /** What the engineer's calculation says of the spot: it needs the strength ordered, or has some to spare. */
  calc: "short" | "spare";
  /** Strengths of the first core and of each of the other two, in psi. */
  first: number;
  others: number;
  /** Somebody would rather not drill. */
  skip: boolean;
  /** The repair that weak cores call for is done. */
  mended: boolean;
}
type Step = "ValidityReview" | "StructuralCalc" | "Cores" | "Remediation" | "Closure";
export interface Data {
  /** How each step stands before anybody tries to close the case. */
  steps: Record<Step, "done" | "open" | "off">;
  closed: boolean;
  refusal: string | null;
  cores: { mean: number; least: number; meanOk: boolean; leastOk: boolean } | null;
}
/** The order, the two cylinders of the test, and ACI 318's two rules for three cores. */
export const ORDER = 4000;
export const BREAKS = [3350, 3410];
export const [AVERAGE, LEAST] = [0.85 * ORDER, 0.75 * ORDER];
const TEST = BREAKS.reduce((a, b) => a + b) / BREAKS.length;

const scope = { protocol: "low-breaks", version: "1", graph: "individual-deficiency-v1", test: "test-1", element: "deck-bay-3" };
const signed = (branch: Step, evidence: string[], rationale: string) => ({ id: `${branch}-record`, scope, branch, evidence, rationale });
const psi = (s: State) => [s.first, s.others, s.others];
const holds = (s: State) => psi(s).reduce((a, b) => a + b) >= 3 * AVERAGE && Math.min(...psi(s)) >= LEAST;

export function input(s: State, close: boolean) {
  const { element } = scope;
  const drilled = s.calc === "short" && !s.skip;
  const reports = psi(s).map((_, i) => `core-report-${i + 1}`);
  return {
    schema: "FMT-QUALITY-INVESTIGATION-1",
    protocol: { label: scope.protocol, version: scope.version, graph: scope.graph, specified_psi: String(ORDER), age_days: "28", specimen: "6x12" },
    test: { label: scope.test, element, age_days: "28", specimens: BREAKS.map((v, i) => ({ label: `cylinder-${i + 1}`, strength_psi: String(v) })) },
    events: [
      { action: "validity", finding: "LowStrengthConfirmed", determination: signed("ValidityReview", ["lab-review"], "The laboratory's review finds nothing wrong with the test.") },
      {
        action: "structural",
        finding: s.calc === "short" ? "SignificantlyReduced" : "AdequacyNotSignificantlyReduced",
        evidence: { element, claim: "calculation" },
        determination: signed("StructuralCalc", ["calculation"], "The engineer's finding for this bay."),
      },
      drilled && {
        action: "cores",
        cores: psi(s).map((v, i) => ({ specimen: `core-${i + 1}`, strength_psi: String(v), evidence: reports[i] })),
        disposition: holds(s) ? "NoFurtherAction" : "RemediationRequired",
        determination: signed("Cores", reports, "The engineer's decision on the three cores."),
      },
      drilled && !holds(s) && s.mended && { action: "remediation", evidence: { element, claim: "repair-report" }, determination: signed("Remediation", ["repair-report"], "The repair is done.") },
      close && { action: "close", determination: signed("Closure", ["closing-record"], "Every required step is on record.") },
    ].filter(Boolean),
  };
}
const args = ["quality", "investigate", "--input", "case.json"];

async function follow(ask: Ask, s: State): Promise<Data> {
  const { data } = await ask(args, { "case.json": input(s, false) });
  // The attempt to close comes last, so that the panel shows how it went.
  const end = await ask(args, { "case.json": input(s, true) });
  const c = data.core_assessment;
  return {
    steps: Object.fromEntries(data.branches.map((b: any) => [b.branch, b.applicability === "Inapplicable" ? "off" : b.state === "Resolved" ? "done" : "open"])) as Data["steps"],
    closed: end.data?.status === "Closed",
    refusal: end.refusal?.code ?? null,
    cores: c && { mean: num(c.mean), least: num(c.minimum), meanOk: c.mean_meets_threshold, leastOk: c.minimum_meets_threshold },
  };
}

/* ---------- Drawing ---------- */
const TOP = 5000;
const up = (v: number) => pct(v, 0, TOP);
function column(name: string, v: number | null, limit: number, ok: boolean, kind = "") {
  return `<li class="${kind} ${v === null ? "none" : ok ? "ok" : "weak"}"><div>${v === null ? "" : `<b style="bottom:${up(v)}">${fmt(v)}</b><i style="height:${up(v)}"></i>`}<s style="bottom:${up(limit)}"></s></div><span>${name}<small>at least ${fmt(limit)}</small></span></li>`;
}

export default figure<State, Data>({
  state: { calc: "short", first: 2900, others: 3700, skip: false, mended: false },
  needs: "quality investigate",
  run: follow,
  show: { first: (v) => `${fmt(v)} psi`, others: (v) => `${fmt(v)} psi each` },
  say(s, d) {
    const low = `${fmt(ORDER - TEST)} psi`;
    if (s.calc === "spare") return `<b>Closed without a core.</b> The test is ${low} low, but this spot has strength to spare, so the engine drops the cores from the case.`;
    if (!d.cores) return `<b>The engine won’t close the case.</b> This spot needs the strength it was ordered with, so three cores have to be drilled first.`;
    const { mean, least, meanOk, leastOk } = d.cores;
    if (meanOk && leastOk) return `<b>Closed.</b> The three cores average ${fmt(mean)} psi and the weakest has ${fmt(least)}, so both rules hold and nothing has to be repaired.`;
    const why = meanOk
      ? `The cores average ${fmt(mean)} psi, which is enough, but the weakest has ${fmt(least)} and needs ${fmt(LEAST)}.`
      : leastOk
        ? `No core is under ${fmt(LEAST)} psi, but together they average ${fmt(mean)} and need ${fmt(AVERAGE)}.`
        : `The cores average ${fmt(mean)} psi and the weakest has ${fmt(least)}. Both are too low.`;
    return d.closed ? `<b>Closed, now that the repair is done.</b> ${why}` : `<b>The case stays open until the repair is done.</b> ${why}`;
  },
  view(s, d) {
    const { steps, cores: c } = d;
    const sound = !!c && c.meanOk && c.leastOk;
    const node = (name: string, state: string, note: string) => `<li class="${state}"><b>${name}</b><span>${note}</span></li>`;
    const path = [
      node("Low test", "low", `${fmt(TEST)} psi of ${fmt(ORDER)}`),
      node("Lab review", steps.ValidityReview, "The test was sound"),
      node("Calculation", steps.StructuralCalc, s.calc === "short" ? "This spot needs it" : "Strength to spare"),
      node("Three cores", steps.Cores, { done: sound ? "Both rules hold" : "Too weak", open: "Still to drill", off: "Not needed" }[steps.Cores]),
      node("Repair", steps.Remediation, { done: "Done", open: "Still to do", off: steps.Cores === "open" ? "Up to the cores" : "Not needed" }[steps.Remediation]),
      node("Case", d.closed ? "shut" : "stuck", d.closed ? "Closed" : "Stays open"),
    ];
    const bars = psi(s).map((v, i) => column(`Core ${i + 1}`, c && v, LEAST, v >= LEAST));
    const left = steps.Cores === "open" ? "Drill three cores" : steps.Remediation === "open" ? "Repair the spot" : "Nothing";
    return `<div class="casefile" aria-hidden="true"><ol class="casepath">${path.join("")}</ol><p class="yl">strength of the cores, in psi</p><ul class="threecores">${bars.join("")}${column("Average", c && c.mean, AVERAGE, !!c?.meanOk, "mean")}</ul></div>${
      d.refusal ? `<p class="because">${code(d.refusal)} Closing now would skip a required step: ${steps.Cores === "open" ? "the three cores" : "the repair"}.</p>` : ""
    }${reads([
      ["The low test", `${fmt(TEST)} psi`, `${fmt(ORDER - TEST)} under the order, the rule allows 500`, "hold"],
      ["Average of the cores", c ? `${fmt(c.mean)} psi` : "Not drilled", `at least ${fmt(AVERAGE)}, 85% of the order`, c ? (c.meanOk ? "go" : "hold") : undefined],
      ["Weakest core", c ? `${fmt(c.least)} psi` : "Not drilled", `at least ${fmt(LEAST)}, 75% of the order`, c ? (c.leastOk ? "go" : "hold") : undefined],
      ["Still to do", left, left === "Nothing" ? "the case is closed" : "before the case can close", left === "Nothing" ? "go" : "hold"],
    ])}`;
  },
  shot: (s) => ({ args, files: { "case.json": input(s, true) } }),
});
