/** An engine answer as a page a person can read: names in words, fractions as decimals, lists as tables. The JSON stays one press away. */

const esc = (s: string) => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll('"', "&quot;");
/** Fields that identify an answer to a program. They are all in the JSON. */
const SKIP =
  /digest|sha256|schema|scope$|^maturity$|limitation|^permission_|provenance|^evaluation$|^supplied|^source$|writes_performed|input_status|^rule$|fixture|_domain$|authenticated|convention|^normalization$|table_evidence|^evidence$|_ref$|custody|^mode$|^records?$|population|status_basis|^unimplemented$|degraded|_cluster|policy|^limits$|nominal|^water_model$|^basis$|^units$|coefficients|^assets$|^implicit_|^max_|_template$|^section$|^effect_state$|_calibration$|^posterior|^data_identifiability|semantics$|budget_limited|_inclusive$|_basis$|^density|^minimum_dry|^available_dry|^absorption|^minimized|^kind$|^absolute_volume|^usd_per_dry|^credit$|^last_evidence_us$|^(latitude|longitude|x|y|currency|page_file|ends|alternative|work)$|_prediction$|_assessment$|_execution_model$|_certificate$/;
/** What a reader came for goes above the rest. */
const FIRST = /^(told|run|swung|swapped|demand|results|summary|best|plan|money|batch|draws|verdict|members|totals|lanes|oracle|repair|execution)$/;
/** What an answer rests on, for whoever checks it, is folded away under the answer. */
const LAST = /^(sources|checks|tested|left_out|protocol|reports|at_odds|spread|aci|misses|setting|times_as_long|survey|costs|played_with|region|ground|assumed|rates|width|wander|made_with)$/;
/** Inside an answer of your own, what you gave it stands under what it says. */
const GIVEN = /^(lab|pour|mix|new|tested|own_pairs|costs)$/;
/** Names that say more to a person than the field's own, first those of an answer's own parts. */
const PARTS: Record<string, string> = { told: "Your answer", checks: "How it was checked", tested: "Tested on", at_odds: "Where the sources differ" };
const NAMED: Record<string, string> = { yd3: "Concrete", url: "Link", beside: "Compared with", really: "As counted", ytd: "Year to date", ytd_a_year_before: "Same months a year before", type_il_ytd: "Type IL, year to date", v: "Envelope version", issued_by_fc: "Issued by FrankenConcrete", interval_95_usd: "95% interval", usd: "Dollars", t: "Tonnes", c: "Temperature", kwh_per_t: "Power", gj_per_t: "Heat", datum_14f: "Datum 14 °F", kj_41_5: "41.5 kJ per mol", double_per_20f: "Doubling per 20 °F", clinker_pct_of_cement: "Clinker in the cement", largest_m_to_a_street: "Farthest from a street" };

/** `usd_per_mwh` and its like: money, heat or weight for one of something. */
const RATE = /(?:^|(?<!_per)_)(usd|dollars|gj|mj|kj|kg|gal|kwh|lb|mmbtu|t_co2)_per_(t|yd3|yard|mwh|lb|mol|hour|truck_hour|dry_kg|short_ton)$/;
/** With nothing before it, such a name is the label: "Per yd³". */
const BARE = /^(usd|dollars)_per_/;
const SIGN: Record<string, string> = { gj: "GJ", mj: "MJ", kj: "kJ", kwh: "kWh", mwh: "MWh", yd3: "yd³", mmbtu: "million Btu", t_co2: "t CO₂", truck_hour: "truck hour", dry_kg: "dry kg", short_ton: "short ton" };
/** What a field's last letters say it is measured in, and what to multiply by for a unit that people use. */
const UNITS: [RegExp, string, number?][] = [
  [/(?<!ten)_(usd|dollars)$|^(usd|dollars|usd_a_year)$|(^|_)(cost|cash|revenue|fee)$|^(own_year|paid_hour|crew_hour)$|(?<!homes_)\bmargin$/, "$"],
  [/_kg$/, "kg"],
  [/_lb$/, "lb"],
  [/(^|_)yd3$/, "yd³"],
  [/(^|_)psi$/, "psi"],
  [/_m3$/, "m³"],
  [/degree_hours$/, "°C·h"],
  [/_(hours|h)$/, "h"],
  [/_kw$/, "kW"],
  [/_tm(_with_all)?$/, "t·km", 1e-3],
  [/_minutes$|^(limit|truck|site)_min$/, "min"],
  [/(?<!class)_c$|^c$/, "°C"],
  [/_f$/, "°F"],
  [/_ft$/, "ft"],
  [/_in$/, "in"],
  [/(^|_)km$/, "km"],
  [/(^|_)miles$/, "miles"],
  [/_m_s$/, "m/s"],
  [/_m$|_m_to_a_street$/, "m"],
  [/_um$/, "mm", 1e-3],
  [/_ug$/, "kg", 1e-9],
  [/_tons$/, "tons"],
  [/_t$|tonnes$/, "t"],
  [/(^|_)(percent|pct)(_(if|of)_\w+)?$/, "%"],
];
const PRETTY: Record<string, string> = { "kg/kg": "", ratio: "", "t_CO2/t_clinker": "t CO₂ per t", mol: "mol", tonne: "t" };
/** Numbers that only name a thing. They have no thousands. */
const NAME = /(^|_)(ids?|zip|county|fips|facility|code|row|seeds?|version)$/;
const YEAR = /(^|_)(years?|editions?|from|to|of|since|through|left_out|fitted_on|judged_on)$/;
const SPELLED: Record<string, string> = { co2: "CO₂", o2: "O₂", cao: "CaO", mgo: "MgO", sio2: "SiO₂", al2o3: "Al₂O₃", fe2o3: "Fe₂O₃", so3: "SO₃", caco3: "CaCO₃", fc: "f′c", psi: "psi", yd3: "yd³", wcm: "w/cm", "w/cm": "w/cm", mwh: "MWh", kwh: "kWh", gj: "GJ", mj: "MJ", kj: "kJ", ch4: "CH₄", n2o: "N₂O", psi2: "psi²", centre: "center", metres: "meters", "95": "95%" };
const MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const SMALL = new Set(["and", "of", "the", "to", "at", "if", "per", "a", "in"]);

const unitOf = (key: string): [sign: string, times: number] => {
  const rate = key.match(RATE);
  if (rate && BARE.test(key)) return ["$", 1];
  if (rate) return [`${/usd|dollars/.test(rate[1]!) ? "$" : (SIGN[rate[1]!] ?? rate[1])} per ${SIGN[rate[2]!] ?? rate[2]}`, 1];
  if (/(^|_)per_/.test(key)) return ["", 1];
  const found = UNITS.find(([re]) => re.test(key));
  return [found?.[1] ?? "", found?.[2] ?? 1];
};
/** A name that is spelled in a way of its own. A plain word among them still opens a label with a capital. */
const proper = (w: string, i: number) => {
  const s = SPELLED[w.toLowerCase()];
  return s && !i && /^(center|meters)$/.test(s) ? s[0]!.toUpperCase() + s.slice(1) : s;
};
const words = (key: string) =>
  NAMED[key] ??
  (BARE.test(key) ? "per_" + key.replace(BARE, "") : key.replace("_w_cm", " w/cm").replace("_tm_", "_").replace("degree_hours", "degree hours").replace(RATE, "").replace(/_(us|usd|dollars|kg|lb|yd3|psi|m3|t|tm|kw|tons|tonnes|percent|pct|hours|min|minutes|km|miles|ft|um|ug|m_s)$/, "").replace(/([a-z]{3,})_(s|h|c|f|m|in)$/, (all, w, u) => (all === "class_c" ? all : w)) || (/usd|dollars/.test(key) ? "Dollars" : key))
    .replace(/([a-z])([A-Z])/g, "$1 $2")
    .split(/[_\s-]+/)
    .map((w, i) => proper(w, i) ?? (/^(id|scm|w|cm|lsf|sm|am|usd|loi|epa|eia|aci|astm|msha|usgs|us|utc|osha|pv)$/i.test(w) ? w.toUpperCase() : i && !SMALL.has(w) ? w.toLowerCase() : i ? w : w[0]?.toUpperCase() + w.slice(1)))
    .join(" ");
const said = (v: string) => (/^[a-z]+(_[a-z]+|_\d+_days)+$/.test(v) ? v.replaceAll("_", " ") : /^[A-Z][a-z]+([A-Z][a-z0-9]+)+$/.test(v) ? v.replace(/([a-z0-9])([A-Z])/g, (_, a, b) => `${a} ${b.toLowerCase()}`) : v).replace(/\byd3\b/g, "yd³");
const digits = (v: number) => {
  const a = Math.abs(v);
  return v.toLocaleString("en-US", { maximumFractionDigits: a >= 1000 ? 0 : a >= 100 ? 1 : a >= 1 ? 2 : 4 }).replace("-", "−");
};
/** Whole dollars stay whole. */
const dollars = (v: number) => `${v < 0 ? "−" : ""}$${Math.abs(v).toLocaleString("en-US", { minimumFractionDigits: Number.isInteger(v) ? 0 : 2, maximumFractionDigits: 2 })}`;
const lasts = (us: number) => {
  const min = us / 60e6;
  const a = Math.abs(min);
  if (a >= 2880) return `${digits(min / 1440)} days`;
  if (a >= 120) return `${digits(min / 60)} h`;
  return a >= 1 || !us ? `${digits(min)} min` : `${digits(us / 1e6)} s`;
};
/** A day, and the time on it when it isn't midnight. */
const moment = (at: Date, timed = at.getTime() % 86400e3 !== 0) =>
  at.toLocaleDateString("en-US", { month: "short", day: "numeric", year: "numeric", timeZone: "UTC" }) + (timed ? `, ${at.toISOString().slice(11, 16)} UTC` : "");
/** Microseconds since 1970 when there are enough of them for a day after 1973, otherwise a span of time. */
const clock = (us: number) => (us > 1e14 && us < 4.1e15 ? moment(new Date(us / 1000)) : lasts(us));

type Obj = Record<string, unknown>;
const isObj = (v: unknown): v is Obj => !!v && typeof v === "object" && !Array.isArray(v);
const isFrac = (v: unknown): v is { numerator: string; denominator: string; unit?: string } => isObj(v) && [v.numerator, v.denominator].every((n) => /^-?\d+$/.test(String(n)));
/** Money comes twice, in the ledger's smallest part and in dollars. */
const isMoney = (v: unknown): v is { major: unknown } => isObj(v) && isFrac(v.quanta) && isFrac(v.major);
/** What was measured or allowed, with its lowest and its highest. */
const isBand = (v: unknown): v is { lower: unknown; upper: unknown } => isObj(v) && Object.keys(v).join() === "lower,upper" && [v.lower, v.upper].every((x) => isFrac(x) || isNumber(x));
const isNumber = (v: unknown): v is string | number => typeof v === "number" || (typeof v === "string" && /^[+-]?\d+(\.\d+)?$/.test(v) && !/^\d{64}$/.test(v));
const long = (v: string) => v.length > 90 || /^[0-9a-f]{40,}$/.test(v) || /^[\w-]+:0{6,}/.test(v);

/** One value in words, or nothing when it says nothing to a person. */
function scalar(key: string, v: unknown): string | undefined {
  if (v === null || v === undefined || SKIP.test(key)) return;
  if (typeof v === "boolean") return `<i class="${v ? "yes" : "nope"}">${v ? "yes" : "no"}</i>`;
  if (isBand(v)) return between(key, v.lower, v.upper, "to");
  let n: number;
  let unit = "";
  if (isFrac(v)) {
    n = Number(v.numerator) / Number(v.denominator);
    unit = v.unit ? (PRETTY[v.unit] ?? said(v.unit)) : "";
  } else if (isNumber(v)) n = Number(v);
  else if (typeof v === "string") {
    const date = v.match(/^(\d{4})-(\d\d)(-(\d\d)(T\d\d:\d\d(:\d\d)?(\.\d+)?Z)?)?$/);
    if (date && Number(date[2]) <= 12) return date[3] ? moment(new Date(v)) : new Date(v).toLocaleDateString("en-US", { month: "short", year: "numeric", timeZone: "UTC" });
    const day = v.match(/^(0[1-9]|1[0-2])-([0-3]\d)$/);
    if (day) return `${MONTHS[Number(day[1]) - 1]!.slice(0, 3)} ${Number(day[2])}`;
    if (/^https:\/\/\S+$/.test(v)) return `<a href="${esc(v)}" target="_blank" rel="noopener">${esc(siteOf(new URL(v).host))}</a>`;
    if (long(v)) return;
    if (/^FCONC-REF-\d+$/.test(v)) return `<code class="ref">${v}</code>`;
    return esc(said(v.replace(/[0-9a-f]{40,}[:/]/g, "")));
  } else return;
  if (/_us$/.test(key)) return n < 0 && /until/.test(key) ? undefined : clock(n);
  if (/[a-z]{3,}_s$/.test(key)) return lasts(n * 1e6);
  if (NAME.test(key)) return esc(String(v));
  if (/(^|_)month$/.test(key) && MONTHS[n - 1]) return MONTHS[n - 1];
  const [sign, times] = unit ? [unit, 1] : unitOf(key);
  if (!sign && Number.isInteger(n) && n >= 1900 && n < 2100 && YEAR.test(key)) return String(n);
  if (sign === "%") return `${digits(n)}%`;
  if (sign.startsWith("$")) return `${dollars(n)}${sign.length > 1 ? ` <small>${esc(sign.slice(2))}</small>` : ""}`;
  return `${digits(n * times)}${sign ? ` <small>${esc(sign)}</small>` : ""}`;
}

/** Years or months without a gap are told by the first and the last. */
const run = (list: unknown[]) => {
  const at = list.map((x) => (/^(19|20)\d\d(-\d\d)?$/.test(String(x)) ? (([y, m]) => (m ? y! * 12 + m : y!))(String(x).split("-").map(Number)) : NaN));
  return at.length > 2 && at.every((n, i) => !i || n === at[i - 1]! + 1);
};

/** Two years or months that stand for all between them. */
const isSpan = (key: string, v: unknown): v is string[] => Array.isArray(v) && v.length === 2 && /^(months|years|fitted_on|judged_on)$/.test(key) && v.every((x) => /^(19|20)\d\d(-\d\d)?$/.test(String(x)));
const ends = (key: string, v: string[]) => `${scalar(key, v[0])} to ${scalar(key, v[1])}`;

/* ---------- A series as a line ---------- */
/** What lists of one length run over, handed down from where the answer names its months or years. */
type Axis = Map<number, string[]>;
type Series = (string | number | null)[];
const isSeries = (v: unknown): v is Series => Array.isArray(v) && v.length >= 12 && v.every((x) => x === null || isNumber(x)) && v.filter(isNumber).length > 5 && !run(v);
function axisOf(o: Obj, above: Axis): Axis {
  const axis = new Map(above);
  for (const [k, v] of Object.entries(o))
    if (Array.isArray(v) && v.length >= 12 && (run(v) || (/^(months|years|ends)$/.test(k) && !v.some((x) => typeof x !== "string" || isNumber(x))))) axis.set(v.length, v.map((x) => scalar("from", x) ?? ""));
  return axis;
}
const over = (key: string, list: Series, axis: Axis) => axis.get(list.length) ?? (list.length === 12 && /month/.test(key) ? MONTHS : undefined);
const plain = (html = "") => html.replace(/<[^>]+>/g, "");
const highest = (list: Series) => list.reduce<number>((top, x, i) => (x !== null && (list[top] === null || Number(x) > Number(list[top])) ? i : top), 0);
function curve(key: string, list: Series, axis: Axis) {
  const known = list.filter((x) => x !== null).map(Number);
  const [least, most] = [Math.min(...known), Math.max(...known)];
  // It stands on zero unless that would press it flat.
  const zero = least >= 0 && least < most * 0.8;
  const low = zero ? 0 : least - (most - least) * 0.15;
  const at = (x: string | number, i: number) => `${((i / (list.length - 1)) * 240).toFixed(1)} ${(53 - ((Number(x) - low) / (most - low || 1)) * 50).toFixed(1)}`;
  let line = "";
  list.forEach((x, i) => (line += x === null ? "" : `${i && list[i - 1] !== null ? "L" : "M"}${at(x, i)}`));
  const when = over(key, list, axis);
  const top = highest(list);
  const told = `${plain(scalar(key, known[0]))} at first, ${plain(scalar(key, known.at(-1)))} at last, at most ${plain(scalar(key, list[top]))}${when ? `, ${when[0]} to ${when.at(-1)}` : ""}`;
  return `<svg viewBox="0 0 240 56" preserveAspectRatio="none" role="img" aria-label="${esc(told)}">${zero && !list.includes(null) ? `<path class="under" d="${line}L240 53L0 53Z"/>` : ""}<path d="${line}"/></svg>`;
}
/** Its name, its highest point and both ends. A pointer on it reads out the point below: see the terminal's script. */
function spark(key: string, list: Series, axis: Axis) {
  const when = over(key, list, axis);
  const is = list.map((x, i) => `${when ? `${when[i]}: ` : ""}${x === null ? "–" : plain(scalar(key, x))}`);
  const end = (i: number) => `<span>${when ? `${when[i]}<br>` : ""}${list[i] === null ? "–" : scalar(key, list[i])}</span>`;
  return `<figure class="spark" data-is="${esc(is.join("|"))}"><figcaption>${words(key)}<small>highest ${is[highest(list)]}</small></figcaption><div>${curve(key, list, axis)}<i></i></div><p>${end(0)}${end(list.length - 1)}</p></figure>`;
}

/** Objects as rows, with their parts' values as columns. A name that parts of a row share stands with its part's, and what they share stands side by side. */
function rowsOf(list: Obj[]): Obj[] {
  const partsOf = (o: Obj) => Object.entries(o).filter((e): e is [string, Obj] => isObj(e[1]) && !isFrac(e[1]) && !isBand(e[1]) && !isMoney(e[1]) && !SKIP.test(e[0]));
  const shared = new Set<string>();
  for (const o of list) {
    const seen = new Map(Object.entries(o).map(([k, v]) => [k, JSON.stringify(v)]));
    for (const [, v] of partsOf(o))
      for (const [q, x] of Object.entries(v)) {
        if (seen.has(q) && seen.get(q) !== JSON.stringify(x)) shared.add(q);
        seen.set(q, JSON.stringify(x));
      }
  }
  return list.map((o) => {
    const parts = new Map(partsOf(o));
    const cells = Object.entries(o).flatMap(([k, v]): [string, unknown, number][] => {
      if (isMoney(v)) return [[`${k}_usd`, v.major, 0]];
      const inner = parts.get(k);
      if (!inner) return isObj(v) && !isFrac(v) && !isBand(v) ? [] : [[k, v, 0]];
      let round = 0;
      return Object.entries(inner).map(([q, x]) => (shared.has(q) ? [`${k}_${q}`, x, round++] : [q, x, 0]));
    });
    return Object.fromEntries(cells.sort((a, b) => a[2] - b[2]));
  });
}

/** A part's name, at the level its place in the answer gives it. */
const heading = (key: string, depth: number, count?: number) => `<h${depth + 2}>${(depth ? undefined : PARTS[key]) ?? words(key)}${count === undefined ? "" : `<span>${count}</span>`}</h${depth + 2}>`;

/** A list: numbers, months and names stand side by side, sentences under each other. */
function names(key: string, depth: number, items: string[]) {
  if (!items.length) return "";
  const brief = items.every((x) => plain(x).length < 45) && plain(items.join("")).length < items.length * 24;
  const most = brief ? 60 : 12;
  return `<section>${heading(key, depth, items.length)}<ul${brief ? ' class="nums"' : ""}>${items.slice(0, most).map((x) => `<li>${x}</li>`).join("")}</ul>${items.length > most ? `<p>and ${items.length - most} more in the JSON</p>` : ""}</section>`;
}

/** The table shows eight rows and has the others ready, up to this many. */
const ROWS = 500;
/** What a list is there to decide: how often it says what is told above it. */
const DECIDED = /^(verdict|status|outcome|result|binds|satisfied|usable|in_tolerance)$/;
function table(key: string, list: Obj[], depth: number, axis: Axis) {
  const every = rowsOf(list);
  const rows = every.slice(0, 8);
  const cellsOf = (r: Obj): Record<string, string> => Object.fromEntries(Object.entries(r).flatMap(([k, v]) => ((s) => (s === undefined ? [] : [[k, s]]))(isSeries(v) && !SKIP.test(k) ? curve(k, v, axis) : isSpan(k, v) ? ends(k, v) : scalar(k, v))));
  const cells = rows.map(cellsOf);
  const all = [...new Set(cells.flatMap(Object.keys))].filter((c) => cells.filter((r) => r[c]).length * 2 >= cells.length);
  // Six columns, and a line is one of them if there is any.
  const line = all.find((c) => cells.some((r) => r[c]?.startsWith("<svg")));
  const columns = line && all.indexOf(line) > 5 ? [...all.slice(0, 5), line] : all.slice(0, 6);
  const span = line && rows.map((r) => r[line]).find(isSeries);
  const along = span && over(line, span, axis);
  const name = (c: string) => (c === line && along ? `${/^(months|years)$/.test(c) ? "" : `${words(c)}, `}${along[0]} to ${along.at(-1)}` : words(c));
  if (!columns.length) return "";
  if (all.length === 1 && !line) return names(key, depth, every.flatMap((r) => scalar(all[0]!, r[all[0]!]) ?? []));
  const shown = [...cells, ...every.slice(8, ROWS).map(cellsOf)];
  const decided = list.length > 8 && columns.find((c) => DECIDED.test(c));
  const tally = new Map<string, number>();
  if (decided) for (const r of every) ((s) => tally.set(s, (tally.get(s) ?? 0) + 1))(plain(scalar(decided, r[decided]) ?? "not told"));
  const count = decided && tally.size < 6 ? `<p class="decided">${words(decided)}: ${[...tally].map(([s, n]) => `<b>${digits(n)}</b> ${s}`).join(", ")}</p>` : "";
  // Amounts stand under each other by their last digit.
  const side = new Map(columns.map((c) => [c, !NAME.test(c) && cells.every((r) => !r[c] || /^[−$\d][\d,.]*(%| ?<small>.*)?$/.test(r[c])) ? ' class="n"' : ""]));
  return `<section>${key === "rows" ? "" : heading(key, depth, list.length)}${count}<div class="sheet" tabindex="0" role="region" aria-label="${words(key)}"><table><thead><tr>${columns.map((c) => `<th scope="col"${side.get(c)}>${name(c)}</th>`).join("")}</tr></thead><tbody>${shown
    .map((r, i) => `<tr${i > 7 ? " hidden" : ""}>${columns.map((c) => `<td${side.get(c)}>${r[c] ?? "–"}</td>`).join("")}</tr>`)
    .join("")}</tbody></table></div>${shown.length > 8 ? `<button type="button" class="every">Show all ${digits(shown.length)}</button>` : ""}${list.length > shown.length ? `<p>and ${digits(list.length - shown.length)} more in the JSON</p>` : ""}</section>`;
}

/** Two values with their unit once, or one if they are the same. */
function between(key: string, a: unknown, b: unknown, word: string) {
  const [low, high] = [scalar(key, a), scalar(key, b)];
  if (low === undefined || high === undefined || low === high) return high ?? low;
  const unit = / <small>.*$/;
  return `${low.match(unit)?.[0] === high.match(unit)?.[0] ? low.replace(unit, "") : low} ${word} ${high}`;
}
const span = (key: string, a: unknown, b: unknown, word = "to") => `<div><dt>${words(key)}</dt><dd>${between(key, a, b, word)}</dd></div>`;

function part(o: Obj, depth: number, above: Axis = new Map()): string {
  const axis = axisOf(o, above);
  const facts: string[] = [];
  const sparks: string[] = [];
  const blocks: string[] = [];
  const rank = ([k]: [string, unknown]) => (k === "totals" ? -1 : FIRST.test(k) ? 0 : depth === 1 && GIVEN.test(k) ? 2 : 1);
  for (const [k, v] of Object.entries(o).sort((a, b) => rank(a) - rank(b))) {
    // Which rows of a workbook a number was read from is for whoever checks it.
    if (SKIP.test(k) || (k === "rows" && isObj(v))) continue;
    if (isMoney(v)) {
      facts.push(`<div><dt>${words(k)}</dt><dd>${scalar(`${k}_usd`, v.major)}</dd></div>`);
      continue;
    }
    const s = scalar(k, v);
    if (s !== undefined) facts.push(`<div><dt>${words(k)}</dt><dd>${s}</dd></div>`);
    else if (Array.isArray(v) && v.length) {
      if (v.every(isObj)) blocks.push(table(k, v, depth, axis));
      else if (isSeries(v)) sparks.push(spark(k, v, axis));
      else if (isSpan(k, v)) facts.push(`<div><dt>${words(k)}</dt><dd>${ends(k, v)}</dd></div>`);
      else if (v.length === 2 && v.every(isNumber)) facts.push(span(k, v[0], v[1], /interval|seeds|range|of_ten|nearly/.test(k) ? "to" : "and"));
      else if (v.length === 1 && isNumber(v[0])) facts.push(`<div><dt>${words(k)}</dt><dd>${scalar(k, v[0])}</dd></div>`);
      else if (k === "command") blocks.push(`<section>${heading(k, depth)}<p><code>fconc ${esc(v.join(" "))}</code></p></section>`);
      else if (run(v)) facts.push(`<div><dt>${words(k)}</dt><dd>${scalar("from", v[0])} to ${scalar("from", v.at(-1))}</dd></div>`);
      else if (v.every((x) => typeof x === "string"))
        blocks.push(names(k, depth, v.filter((x) => !/^[0-9a-f]{40,}$/.test(x)).map((x) => (x.startsWith("fconc ") ? `<code>${esc(x)}</code>` : isNumber(x) || /^\d{4}-\d\d/.test(x) ? scalar(k, x)! : esc(k === "fields" ? x : said(x))))));
    } else if (isObj(v) && Object.keys(v).join() === "from,to" && isNumber(v.from) && isNumber(v.to)) facts.push(span(k, v.from, v.to));
    else if (isObj(v) && !isFrac(v) && depth < 3) {
      const inner = part(v, depth + 1, axis);
      if (inner) blocks.push(`<section>${heading(k, depth)}${inner}</section>`);
    }
  }
  return `${facts.length ? `<dl>${facts.join("")}</dl>` : ""}${sparks.length ? `<div class="sparks">${sparks.join("")}</div>` : ""}${blocks.join("")}`;
}

/** The gym counts in cents, half cubic yards and seconds since midnight, and says so in its rules. */
function spelled(o: Obj): Obj {
  // The weights of its loads are thousandths of a pound.
  if (Array.isArray(o.loads) && Array.isArray(o.loads[0]?.weighed))
    return { ...o, loads: (o.loads as Obj[]).map(({ volume, water_left, water_added, ...l }) => ({ ...l, volume_yd3: Number(volume) / 2, water_left_lb: Number(water_left) / 1000, water_added_lb: Number(water_added) / 1000 })) };
  if (!isObj(o.rules) || !/cents/.test(String(o.rules.units))) return o;
  const dollar = /^(ceiling|bad_luck|mean_(ceiling|first|second|difference|bad_luck)|deviation|interval_95|cold_joint)$/;
  const each = (k: string, v: unknown, money: boolean): [string, unknown][] => {
    if (Array.isArray(v) && !v.every(isNumber)) return [[k, v.map((x) => (isObj(x) ? into(x, false) : x))]];
    if (isObj(v)) return [[k, into(v, k === "money")]];
    const by = (times: number) => (Array.isArray(v) ? v.map((x) => Number(x) * times) : Number(v) * times);
    if (!isNumber(v) && !Array.isArray(v)) return [[k, v]];
    if (money || dollar.test(k)) return [[k === "interval_95" ? "interval_95_usd" : `${k}_usd`, by(0.01)]];
    if (/^(price|material|dumping|short)_yd3$|^(truck|overtime|crew)_hour$/.test(k)) return [[k.replace("_", "_usd_per_"), by(0.01)]];
    if (/^(volume|truck_holds|water_kept_back_yd3)$/.test(k)) return [[k.replace(/(_yd3)?$/, "_yd3"), by(0.5)]];
    if (/^(opens|closes|on_duty|called|ready|start|end)$/.test(k)) return [[k, `${Math.floor(Number(v) / 3600)}:${String(Math.floor((Number(v) % 3600) / 60)).padStart(2, "0")}`]];
    return [[k, v]];
  };
  const into = (x: Obj, money: boolean): Obj => Object.fromEntries(Object.entries(x).flatMap(([k, v]) => each(k, v, money)));
  const lines = Array.isArray(o.lines) ? { lines: (o.lines as string[][]).map(([what, a, b]) => ({ what: words(what!), [`${o.first}_usd`]: Number(a) / 100, [`${o.second}_usd`]: Number(b) / 100 })) } : {};
  return { ...into(o, false), ...lines };
}

/** Two agencies keep their files in rented storage. */
const siteOf = (host: string) => (host.startsWith("d9-wret.") ? "usgs.gov" : host.startsWith("noaa-") ? "noaa.gov" : host.replace(/^www\d*\./, ""));
/** Whose data it is and where that was read, under the answer. */
function from(o: Obj): string {
  const listed = isObj(o.sources) ? Object.values(o.sources) : o.credit && Array.isArray(o.sources) ? o.sources : [o.source];
  const links = new Map<string, string>();
  for (const s of listed)
    if (isObj(s) && /^https:\/\/[^\s"<>]+$/.test(String(s.url))) {
      const { host, pathname } = new URL(String(s.url));
      const name = String(s.title ?? s.file ?? decodeURIComponent(pathname.match(/[^/]+\.[a-z]{3,4}$/)?.[0] ?? ""));
      links.set(String(s.url), name ? `${esc(name)} <small>${esc(siteOf(host))}</small>` : esc(siteOf(host)));
    }
  const credits = [o.credit].flat().filter((c) => typeof c === "string");
  if (!credits.length && !links.size) return "";
  const at = Number(o.last_evidence_us);
  return `<footer class="from"><h2>Whose data this is</h2>${credits.map((c) => `<p>${esc(c)}</p>`).join("")}${links.size ? `<ul>${[...links].map(([url, name]) => `<li><a href="${esc(url)}" target="_blank" rel="noopener">${name}</a></li>`).join("")}</ul>` : ""}${at > 1e14 ? `<p>Read up to ${moment(new Date(at / 1000), false)}.</p>` : ""}</footer>`;
}
/** Sources that `from` lists needn't stand among the answer's parts too. */
const answered = (o: Obj) => {
  const s = o.sources;
  const told = isObj(s) ? Object.values(s).some((x) => isObj(x)) : !!o.credit && Array.isArray(s);
  return told ? { ...o, sources: null } : o;
};

/** A command that the engine can't run gets one sentence that says why, with the next thing to try. */
export const mistaken = (error: string, next?: string) =>
  `<div class="refused"><p>${esc(error)}</p>${next ? `<p class="next">Next: <code>${esc(next)}</code></p>` : ""}</div>`;
export const highlights = (answer: unknown) => {
  const named = new Map<string, number>();
  if (!isObj(answer)) return "<p>This answer reads best as JSON.</p>";
  if (typeof answer.error === "string") return mistaken(answer.error);
  const told = answered(spelled(answer));
  const all = Object.entries(told);
  const axis = axisOf(told, new Map());
  // Asked something of your own, it shows that answer, and the tables behind it are a press away.
  const under = ([k, v]: [string, unknown]) => (isObj(answer.told) ? k !== "told" : typeof v === "object" && !isFrac(v) && (LAST.test(k) || (k === "rules" && isObj(v))));
  const main = part(Object.fromEntries(all.filter((e) => !under(e))), 0, axis);
  const rest = part(Object.fromEntries(all.filter(under)), 0, axis);
  if (!main && !rest) return "<p>This answer reads best as JSON.</p>";
  const html = main && rest ? `${main}<details class="rest-of"><summary>What this rests on</summary>${rest}</details>` : main || rest;
  // Tables of one name in two parts are told apart by a number, for those who go from region to region.
  const apart = html.replace(/(role="region" aria-label=")([^"]*)/g, (_, start, name) => (named.set(name, (named.get(name) ?? 0) + 1), start + name + (named.get(name)! > 1 ? ", " + named.get(name) : "")));
  return apart + from(answer);
};
/** What a refusal says, set large: the engine's no is an answer too. */
export const refused = (r: Obj) =>
  `<div class="refused"><code class="ref">${esc(String(r.code))}</code><b>${esc(said(String(r.name)))}</b><p>${esc(String(r.what ?? ""))}</p>${r.fix_cmd || r.fix_hint ? `<p class="next">Next: ${r.fix_cmd ? `<code>${esc(String(r.fix_cmd))}</code>` : esc(String(r.fix_hint)).replace(/`([^`]+)`/g, "<code>$1</code>")}</p>` : ""}</div>`;
