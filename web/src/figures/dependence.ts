/** `mix match-risk`: two plants with the same scatter, one of which drifts for days at a time. */
import base from "../../../fixtures/quality/matched_risk_dependence.json";
import { figure, fmt, num, reads, ring, type Frac } from "./lib";

interface State {
  target: string;
}
const input = (s: State) => ({ ...structuredClone(base), target_probability: s.target }) as any;
const share = (f: Frac) => `${fmt(num(f) * 100, 1)}%`;

/** Three tests in a row, as the supplied law allows them: each on its own, or all moving together. */
function runs(paths: any[]) {
  const shown = [...paths].sort((a, b) => num(b.probability) - num(a.probability)).slice(0, 7);
  return `<div class="paths">${shown
    .map(
      (p) =>
        `<span class="path">${p.offsets_psi.map((o: string) => `<i class="${Number(o) < 0 ? "low" : Number(o) > 0 ? "high" : ""}"></i>`).join("")}<small>${fmt(num(p.probability) * 100, 1)}%</small></span>`,
    )
    .join("")}</div>`;
}

export default figure<State, any>({
  state: { target: "0.99" },
  run: (ask, s) => ask(["mix", "match-risk", "--input", "risk.json"], { "risk.json": input(s) }).then((r) => r.data),
  say(s, d) {
    const gap = num(d.candidate.required_mean_psi) - num(d.reference.required_mean_psi);
    const goal = `${fmt(Number(s.target) * 100, 1).replace(".0", "")}%`;
    return gap > 0
      ? `<b>The drifting plant needs ${fmt(gap)} psi more</b> to pass three tests in a row ${goal} of the time.`
      : `<b>At ${goal}, both plants need the same average.</b> The ACI floor is the higher bar.`;
  },
  view(_, d) {
    const side = (title: string, text: string, x: any, law: any) => {
      const pass = x.probabilities_at_documented_floor.all_criteria;
      return `<section><header><div><h3>${title}</h3><p>${text}</p></div>${ring("pass at the ACI target", share(pass), "", num(pass), num(pass) < 0.99)}</header>${runs(law.paths)}${reads([
        ["ACI target", `${fmt(num(x.documented_floor.required_average_psi))} psi`, "the same for both"],
        ["Average it needs", `${fmt(num(x.required_mean_psi))} psi`, x.binding[0] === "DocumentedFloor" ? "set by the ACI floor" : "set by the odds"],
      ])}</section>`;
    };
    return `<div class="pair">${side("Every batch is its own roll", "A low test says nothing about the next.", d.reference, d.reference.supplied_joint_law)}${side(
      "One drift moves all three",
      "Wet sand shifts every batch until somebody notices.",
      d.candidate,
      d.candidate.supplied_joint_law,
    )}</div>`;
  },
  shot: (s) => ({ args: ["mix", "match-risk", "--input", "risk.json"], files: { "risk.json": input(s) } }),
});
