/** `evidence derive`: what a number may be called once it has been through some arithmetic or a model. */
import { figure, tables } from "./lib";

interface State {
  a: string;
  b: string;
  via: string;
}
export const CLASSES: Record<string, string> = {
  Measured: "Measured",
  Derived: "Derived",
  ModelledCalibrated: "Calibrated model",
  ModelledUncalibrated: "Uncalibrated model",
  Transferred: "Borrowed from elsewhere",
  Elicited: "Expert judgment",
  Assumed: "Assumed",
  Assertion: "Somebody said so",
};
export const VIA: Record<string, string> = {
  arithmetic: "Add or multiply them",
  "model-calibrated": "Feed a calibrated model",
  "model-uncalibrated": "Feed an uncalibrated model",
  copy: "Copy the number across",
  extraction: "Let software read it off a document",
};
const args = (s: State) => ["evidence", "derive", "--transform", s.via, "--inputs", `${s.a},${s.b}`];

export default figure<State, any>({
  state: { a: "Measured", b: "Assumed", via: "arithmetic" },
  run: async (ask, s) => {
    const [r, t] = await Promise.all([ask(args(s)), tables.load()]);
    return { ...r.data, grid: t.evidence[s.via] };
  },
  say: (_, d) => `The result is <b>${(CLASSES[d.output_class] ?? d.output_class).toLowerCase()}</b>, whatever the spreadsheet says.`,
  view(s, d) {
    const order = Object.keys(CLASSES);
    const head = (c: string, on: boolean) => `<span class="${on ? "on" : ""}">${CLASSES[c]}</span>`;
    const cell = (a: string, b: string) => {
      const out = d.grid[a][b];
      const mark = a === s.a && b === s.b ? " pick" : a === s.a || b === s.b ? " line" : "";
      return `<i class="k${order.indexOf(out)}${mark}" data-set='${JSON.stringify({ a, b })}' title="${CLASSES[a]} with ${CLASSES[b]!.toLowerCase()}: ${CLASSES[out]!.toLowerCase()}"></i>`;
    };
    return `<div class="matrix" aria-hidden="true"><div class="m-top"><span></span>${order.map((c) => head(c, c === s.b)).join("")}</div>${order
      .map((a) => `<div class="m-row">${head(a, a === s.a)}${order.map((b) => cell(a, b)).join("")}</div>`)
      .join("")}</div><ol class="grades" aria-hidden="true">${order.map((c, i) => `<li class="${c === d.output_class ? "out" : ""}"><i class="k${i}"></i>${CLASSES[c]}</li>`).join("")}</ol>`;
  },
  shot: (s) => ({ args: args(s) }),
});
