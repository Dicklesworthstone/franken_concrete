/** `mix check`: take the engine's own answer, change one number in it, and hand it back. */
import problem from "../../../fixtures/mix/absolute_volume.json";
import { code, exact, figure, fmt, num, usd, type Reply } from "./lib";

type Edit = "none" | "cost" | "cement" | "water" | "proof";
interface State {
  edit: Edit;
}
const EDITS: Record<Edit, (d: any) => void> = {
  none: () => {},
  cost: (d) => (d.minimum_cost_usd = { numerator: "11057", denominator: "250" }),
  cement: (d) => (d.batch.draws[0].dry_kg = { numerator: "149", denominator: "1" }),
  water: (d) => (d.batch.metered_water_kg = { numerator: "124", denominator: "1" }),
  proof: (d) => (d.certificate.row_multipliers[0].multiplier = { numerator: "25", denominator: "1" }),
};
const WHY: Record<Edit, string> = {
  none: "",
  cost: "The price no longer matches the materials on the ticket.",
  cement: "One kilogram short, the batch no longer fills a cubic meter or reaches the minimum cement content.",
  water: "Ten extra liters push the water ratio past the specified maximum.",
  proof: "The batch is untouched, but the proof that nothing is cheaper no longer adds up.",
};
interface Data {
  answer: any;
  envelope: any;
  check: Reply;
}

export default figure<State, Data>({
  state: { edit: "cost" },
  async run(ask, s) {
    const solved = await ask(["mix", "solve", "--input", "mix.json"], { "mix.json": problem });
    const envelope = JSON.parse(solved.text);
    EDITS[s.edit](envelope.data);
    const check = await ask(["mix", "check", "--input", "mix.json", "--recipe", "answer.json"], { "mix.json": problem, "answer.json": envelope });
    return { answer: envelope.data, envelope, check };
  },
  say: (s, d) => (d.check.refusal ? `<b>Rejected.</b> ${WHY[s.edit]}` : "<b>Verified.</b> The batch meets every limit, and the proof shows that nothing cheaper does."),
  view(s, d) {
    const { batch, certificate } = d.answer;
    const line = (name: string, value: string, note: string, hit: boolean) => `<tr${hit ? ' class="hit"' : ""}><th>${name}</th><td>${value}</td><td>${note}</td></tr>`;
    const kg = (id: string) => `${exact(batch.draws.find((x: any) => x.material === id).dry_kg)} kg`;
    const bad = !!d.check.refusal;
    return `<div class="ticket ${bad ? "bad" : "good"}"><table><caption>One cubic meter, as solved${s.edit === "none" ? "" : ", with one number changed"}</caption><tbody>
${line("Cement", kg("cement"), "$0.12 a kilogram", s.edit === "cement")}
${line("Fly ash or slag", kg("scm"), "$0.06 a kilogram", false)}
${line("Stone", `${kg("stone")}`, "$0.01 a kilogram", false)}
${line("Metered water", `${exact(batch.metered_water_kg)} kg`, "the wet stone brings the rest", s.edit === "water")}
${line("Cost", usd(num(d.answer.minimum_cost_usd), 3), "claimed as the minimum", s.edit === "cost")}
${line("Proof weight on volume", fmt(num(certificate.row_multipliers[0].multiplier), 1), "one of four", s.edit === "proof")}
</tbody></table><p class="stamp">${bad ? "Rejected" : "Verified"}</p></div>${bad ? `<p class="because">${code(d.check.refusal.code)} ${WHY[s.edit]}</p>` : `<p class="because ok">The checker recomputes the volume, the water, the cost and the proof from the original problem. It never asks the solver.</p>`}`;
  },
  shot: (_, d) => ({ args: ["mix", "check", "--input", "mix.json", "--recipe", "answer.json"], files: { "answer.json": d.envelope } }),
});
