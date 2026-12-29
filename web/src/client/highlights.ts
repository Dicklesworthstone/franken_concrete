/** An engine answer as a page a person can read: names in words, fractions as decimals, lists as tables. The JSON stays one press away. */

const esc = (s: string) => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll('"', "&quot;");
/** Fields that identify an answer to a program. They are all in the JSON. */
const SKIP =
  /digest|sha256|schema|scope$|^maturity$|limitation|^permission_|provenance|^evaluation$|^supplied|^source$|writes_performed|input_status|^rule$|fixture|_domain$|authenticated|convention|^normalization$|table_evidence|^evidence$|_ref$|custody|^mode$|^records?$|population|status_basis|^unimplemented$|degraded|_cluster|policy|^limits$|nominal|^water_model$|^basis$|^units$|coefficients|^assets$|^implicit_|^max_|_template$|^section$|^effect_state$|_calibration$|^posterior|^data_identifiability|semantics$|budget_limited|_inclusive$|_basis$|^density|^minimum_dry|^available_dry|^absorption|^minimized|^kind$|^absolute_volume|^usd_per_dry/;
/** What a reader came for goes above the rest. */
const FIRST = /^(results|batch|draws|verdict|members|totals|lanes|oracle|repair|execution)$/;
const UNITS: [RegExp, string][] = [
  [/_usd(_per_yd3)?$|^cost$|cash$|margin|revenue|invoice|_fee/, "$"],
  [/_kg$/, "kg"],
  [/_lb$/, "lb"],
  [/_yd3$/, "yd³"],
  [/_psi$/, "psi"],
  [/_m3$/, "m³"],
  [/_hours$/, "h"],
  [/_c$/, "°C"],
  [/_t$|tonnes$/, "t"],
];
const PRETTY: Record<string, string> = { "kg/kg": "", ratio: "", "t_CO2/t_clinker": "t CO₂ per t", mol: "mol", tonne: "t" };
const SMALL = new Set(["and", "of", "the", "to", "at", "if", "per"]);
const words = (key: string) =>
  key
    .replace(/_us$/, "")
    .replace(/_(usd|kg|lb|yd3|psi|m3|t)$/, "")
    .replace(/([a-z])([A-Z])/g, "$1 $2")
    .split(/[_\s-]+/)
    .map((w, i) => (/^(id|co2|scm|w|cm|lsf|sm|am|usd|loi)$/i.test(w) ? w.toUpperCase().replace("CO2", "CO₂") : i && !SMALL.has(w) ? w.toLowerCase() : i ? w : w[0]?.toUpperCase() + w.slice(1)))
    .join(" ");
const said = (v: string) => (/^[A-Z][a-z]+([A-Z][a-z0-9]+)+$/.test(v) ? v.replace(/([a-z0-9])([A-Z])/g, (_, a, b) => `${a} ${b.toLowerCase()}`) : v);
const digits = (v: number) => {
  const a = Math.abs(v);
  return v.toLocaleString("en-US", { maximumFractionDigits: a >= 1000 ? 0 : a >= 100 ? 1 : a >= 1 ? 2 : 4 }).replace("-", "−");
};
const clock = (us: number) => {
  const min = us / 60e6;
  const a = Math.abs(min);
  if (a >= 2880) return `${digits(min / 1440)} days`;
  if (a >= 120) return `${digits(min / 60)} h`;
  return a >= 1 || !us ? `${digits(min)} min` : `${digits(us / 1e6)} s`;
};

type Obj = Record<string, unknown>;
const isObj = (v: unknown): v is Obj => !!v && typeof v === "object" && !Array.isArray(v);
const isFrac = (v: unknown): v is { numerator: string; denominator: string; unit?: string } => isObj(v) && [v.numerator, v.denominator].every((n) => /^-?\d+$/.test(String(n)));
const long = (v: string) => v.length > 90 || /^[0-9a-f]{40,}$/.test(v) || /^[\w-]+:0{6,}/.test(v);

/** One value in words, or nothing when it says nothing to a person. */
function scalar(key: string, v: unknown): string | undefined {
  if (v === null || v === undefined || SKIP.test(key)) return;
  if (typeof v === "boolean") return `<i class="${v ? "yes" : "nope"}">${v ? "yes" : "no"}</i>`;
  let n: number | undefined;
  let unit = "";
  if (isFrac(v)) {
    n = Number(v.numerator) / Number(v.denominator);
    unit = v.unit ? (PRETTY[v.unit] ?? v.unit) : "";
  } else if (typeof v === "number") n = v;
  else if (typeof v === "string") {
    if (/^-?\d+(\.\d+)?$/.test(v)) n = Number(v);
    else if (long(v)) return;
    else if (/^FCONC-REF-\d+$/.test(v)) return `<code class="ref">${v}</code>`;
    else return esc(said(v));
  } else return;
  if (/_us$/.test(key)) return clock(n);
  if (/year|version|month|^code$|editions?$/.test(key)) return String(n);
  unit ||= UNITS.find(([re]) => re.test(key))?.[1] ?? "";
  return unit === "$" ? `${n < 0 ? "−" : ""}$${Math.abs(n).toLocaleString("en-US", { minimumFractionDigits: 2, maximumFractionDigits: 2 })}` : `${digits(n)}${unit ? ` <small>${esc(unit)}</small>` : ""}`;
}

/** An object's values as columns, one level down. */
const flat = (o: Obj) => Object.fromEntries(Object.entries(o).flatMap(([k, v]) => (isObj(v) && !isFrac(v) ? Object.entries(v).map(([q, x]) => [q in o ? `${k}_${q}` : q, x]) : [[k, v]])));

/** A part's name, at the level its place in the answer gives it. */
const heading = (key: string, depth: number, count?: number) => `<h${depth + 2}>${words(key)}${count === undefined ? "" : `<span>${count}</span>`}</h${depth + 2}>`;

function table(key: string, list: Obj[], depth: number) {
  const rows = list.slice(0, 8).map(flat);
  const cells = rows.map((r) => Object.fromEntries(Object.entries(r).flatMap(([k, v]) => ((s) => (s === undefined ? [] : [[k, s]]))(scalar(k, v)))) as Record<string, string>);
  const columns = [...new Set(cells.flatMap(Object.keys))].filter((c) => cells.filter((r) => r[c]).length * 2 >= cells.length).slice(0, 6);
  if (!columns.length) return "";
  return `<section>${heading(key, depth, list.length)}<div class="sheet" tabindex="0" role="region" aria-label="${words(key)}"><table><thead><tr>${columns.map((c) => `<th scope="col">${words(c)}</th>`).join("")}</tr></thead><tbody>${cells
    .map((r) => `<tr>${columns.map((c) => `<td>${r[c] ?? "–"}</td>`).join("")}</tr>`)
    .join("")}</tbody></table></div>${list.length > 8 ? `<p>and ${list.length - 8} more in the JSON</p>` : ""}</section>`;
}

function part(o: Obj, depth: number): string {
  const facts: string[] = [];
  const blocks: string[] = [];
  const rank = ([k]: [string, unknown]) => (FIRST.test(k) ? 0 : 1);
  for (const [k, v] of Object.entries(o).sort((a, b) => rank(a) - rank(b))) {
    if (SKIP.test(k)) continue;
    const s = scalar(k, v);
    if (s !== undefined) facts.push(`<div><dt>${words(k)}</dt><dd>${s}</dd></div>`);
    else if (Array.isArray(v) && v.length) {
      if (v.every(isObj)) blocks.push(table(k, v, depth));
      else if (v.every((x) => typeof x === "string"))
        blocks.push(
          `<section>${heading(k, depth, v.length)}<ul>${v
            .slice(0, 12)
            .map((x) => `<li>${String(x).startsWith("fconc ") ? `<code>${esc(String(x))}</code>` : esc(said(String(x)))}</li>`)
            .join("")}</ul></section>`,
        );
    } else if (isObj(v) && !isFrac(v) && depth < 3) {
      const inner = part(v, depth + 1);
      if (inner) blocks.push(`<section>${heading(k, depth)}${inner}</section>`);
    }
  }
  return `${facts.length ? `<dl>${facts.join("")}</dl>` : ""}${blocks.join("")}`;
}

/** A command that the engine can't run gets one sentence that says why, with the next thing to try. */
export const mistaken = (error: string, next?: string) =>
  `<div class="refused"><p>${esc(error)}</p>${next ? `<p class="next">Next: <code>${esc(next)}</code></p>` : ""}</div>`;
export const highlights = (answer: unknown) =>
  isObj(answer) && typeof answer.error === "string" ? mistaken(answer.error) : (isObj(answer) ? part(answer, 0) : "") || "<p>This answer reads best as JSON.</p>";
/** What a refusal says, set large: the engine's no is an answer too. */
export const refused = (r: Obj) =>
  `<div class="refused"><code class="ref">${esc(String(r.code))}</code><b>${esc(said(String(r.name)))}</b><p>${esc(String(r.what ?? ""))}</p>${r.fix_cmd || r.fix_hint ? `<p class="next">Next: ${r.fix_cmd ? `<code>${esc(String(r.fix_cmd))}</code>` : esc(String(r.fix_hint))}</p>` : ""}</div>`;
