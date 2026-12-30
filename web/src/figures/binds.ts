/**
 * `reg status`: which federal rules apply to a cement plant or a concrete producer from 2024 to 2027, by what was known on
 * a day that the reader drags. The engine names the next day on which each answer changes, so the strips are followed from
 * day to day and nothing is sampled.
 */
import { esc, figure, key, pct } from "./lib";

type Who = "cement" | "concrete";
export interface State {
  who: Who;
  /** Months since January 2025. What had come out by the 28th of that month is known. */
  known: number;
  /** EPA's proposal to end its greenhouse gas reports is taken for final. */
  ended: boolean;
  /** The rule that is told about: an instrument and one of its duties. */
  rule: string;
}
interface Source {
  quote: string;
  document: { citation: string; url: string };
}
interface Binding {
  paths: { conditions: { what: string; value: string; source: Source | null }[] }[];
  binds: "Yes" | "No" | "Indeterminate";
  needs: string[];
  enforcement: "Active" | "Paused";
  watch: { stage: string; says: string; source: Source }[];
  next: { day: string; binds: Binding["binds"] } | null;
}
interface Instrument {
  id: string;
  cite: string;
  /** The first day that the table tells of. */
  told_from: string;
  status: { stage: string | null; since: string | null; source: Source | null; modifiers: { kind: string; says: string; from: string; until: string | null; source: Source | null }[] };
  duties: { id: string; asks: string; who: string; binding: Binding }[];
}
interface Answer {
  valid: string;
  instruments: Instrument[];
}
export interface Data {
  /** On the day itself. */
  now: Answer;
  /** On every day on which an answer changes, and on the day itself. */
  days: Answer[];
}

const [FROM, TO] = ["2024-01-01", "2028-01-01"];
export const MONTHS = 24;
/** The table was last looked through on December 28, 2026, and the engine takes no later day. */
export const dayOf = (known: number) => `${2025 + Math.floor(known / 12)}-${String((known % 12) + 1).padStart(2, "0")}-28`;
export const ENDS = { document: "2025-17923", known: "2025-09-16", from: "2027-06-01" };

/** Each rule's name on its strip, and in a sentence. */
export const RULES: Record<Who, [rule: string, name: string, said: string][]> = {
  cement: [
    ["kiln-air-toxics/limits", "Stack limits for kilns", "EPA’s set of stack limits for kilns"],
    ["new-kiln-standards/new-kilns", "Stack limits for new kilns", "EPA’s set of stack limits for new kilns"],
    ["greenhouse-reports/report", "Yearly greenhouse gas report", "The yearly greenhouse gas report"],
    ["mine-silica-2024/new-limit", "Silica: 50 micrograms", "The silica limit of 50 micrograms"],
    ["mine-silica-2024/older-limit", "Silica: the older limit", "The older silica limit"],
    ["tires-as-fuel/collected-tires", "Collected tires are fuel", "The rule that collected tires are fuel"],
    ["tires-as-fuel/old-piles", "Old tire piles are waste", "The rule that tires from old piles are waste"],
    ["carbon-capture-credit/stored", "Tax credit for stored CO₂", "The tax credit for stored CO₂"],
    ["carbon-capture-credit/stored-with-oil", "Tax credit, storing with oil", "The tax credit for CO₂ that raises oil"],
  ],
  concrete: [
    ["workplace-silica/new-limit", "Silica: 50 micrograms", "OSHA’s silica limit of 50 micrograms"],
    ["workplace-silica/older-limit", "Silica: the older limit", "OSHA’s older silica limit"],
    ["concrete-standard/offshore", "ASTM C94 of 2007, offshore", "The 2007 edition of ASTM C94, offshore,"],
    ["concrete-standard/on-land", "ASTM C94 on land", "ASTM C94 on land"],
    ["concrete-declarations/declaration", "Rules for declarations", "The set of rules for environmental declarations"],
    ["made-in-america/cement-and-wet-concrete", "Buy America: wet concrete", "Buy America for cement and wet concrete"],
    ["made-in-america/precast", "Buy America: precast", "Buy America for precast concrete"],
    ["highway-products/made-here", "Roads: made in the US", "The rule that products for federal-aid roads are made in the US"],
    ["highway-products/parts", "Roads: 55% US parts", "The rule that 55% of their parts are from the US"],
  ],
};
const chosen = (s: State) => RULES[s.who].find(([rule]) => rule === s.rule) ?? RULES[s.who][s.who === "cement" ? 3 : 5]!;

const args = (s: State, valid = dayOf(s.known)) => {
  const record = dayOf(s.known);
  return ["reg", "status", "--valid", valid, "--record", record, ...(s.ended && s.who === "cement" && record >= ENDS.known ? ["--if-final", ENDS.document, "--from", ENDS.from] : [])];
};
const long = (day: string) => new Date(`${day}T12:00Z`).toLocaleDateString("en-US", { month: "long", day: "numeric", year: "numeric", timeZone: "UTC" });
const at = (day: string) => pct(Date.parse(day), Date.parse(FROM), Date.parse(TO));
/** The engine spells its metres; the site has meters. */
const capital = (text: string) => (text.charAt(0).toUpperCase() + text.slice(1)).replaceAll("metre", "meter");

function find(a: Answer, rule: string) {
  const [id, duty] = rule.split("/");
  const instrument = a.instruments.find((i) => i.id === id)!;
  return { instrument, duty: instrument.duties.find((d) => d.id === duty)! };
}
/** The words that decide whether a duty binds: what a "no" fails on, or the last thing that a "yes" needs. */
function deciding({ binds, paths }: Binding) {
  const all = paths.flatMap((p) => p.conditions).filter((c) => c.value === binds && c.source);
  return (binds === "No" ? all[0] : all.at(-1))?.source ?? null;
}
type How = "yes" | "no" | "open" | "untold";
/** One rule's strip: how it stands from day to day, with equal neighbors in one piece. */
function strip(days: Answer[], rule: string) {
  const out: { from: string; to: string; how: How }[] = [];
  days.forEach((a, i) => {
    const { instrument, duty } = find(a, rule);
    const how: How = a.valid < instrument.told_from ? "untold" : duty.binding.binds === "Yes" ? "yes" : duty.binding.binds === "No" ? "no" : "open";
    const to = days[i + 1]?.valid ?? TO;
    if (out.at(-1)?.how === how) out.at(-1)!.to = to;
    else out.push({ from: a.valid, to, how });
  });
  return out;
}
const cited = (s: Source | null) => (s ? `<q>${esc(s.quote)}</q> <a href="${esc(s.document.url)}" rel="noopener">${esc(s.document.citation)}</a>` : "");

/** The last few answers, for whoever presses one rule after another. */
const kept = new Map<string, Data>();

export default figure<State, Data>({
  state: { who: "concrete", known: MONTHS - 1, ended: false, rule: "made-in-america/cement-and-wet-concrete" },
  needs: "reg status",
  crew: true,
  async run(ask, s) {
    const question = args(s).join(" ");
    const had = kept.get(question);
    if (had) return had;
    const to = ask.crew ?? [ask];
    const got = new Map<string, Answer>();
    // Each answer names the next days on which something in it changes, and those are asked for next.
    for (let wanted = [dayOf(s.known), FROM]; wanted.length && got.size < 40; ) {
      const answers = await Promise.all(wanted.map(async (valid, i): Promise<Answer> => (await to[i % to.length]!(args(s, valid))).data));
      for (const a of answers) got.set(a.valid, a);
      const named = answers.flatMap((a) => a.instruments.flatMap((i) => [i.told_from, ...i.duties.map((d) => d.binding.next?.day ?? "")]));
      wanted = [...new Set(named)].filter((day) => day > FROM && day < TO && !got.has(day));
    }
    const data = { now: got.get(dayOf(s.known))!, days: [...got.values()].toSorted((a, b) => (a.valid < b.valid ? -1 : 1)) };
    kept.set(question, data);
    if (kept.size > 4) kept.delete(kept.keys().next().value!);
    return data;
  },
  show: { known: (v) => long(dayOf(v)) },
  say(s, d) {
    const [rule, , said] = chosen(s);
    const { instrument, duty } = find(d.now, rule);
    const { binds, next, needs, watch, enforcement } = duty.binding;
    const past = s.known < MONTHS - 1;
    const when = `on ${long(dayOf(s.known))}`;
    const then = next && next.day < TO ? long(next.day) : undefined;
    const head =
      binds === "Yes"
        ? `${said} ${past ? "applied" : "applies"} ${when}${then ? `, and ${past ? "was" : "is"} due to end on ${then}` : ""}.`
        : binds === "No"
          ? instrument.status.stage === "Voluntary"
            ? `${said} ${past ? "bound" : "binds"} ${esc(duty.who)}.`
            : `${said} ${past ? "did" : "does"} not apply ${when}${then ? `, and ${past ? "was" : "is"} due to from ${then}` : ""}.`
          : `${said} ${past ? "depended" : "depends"} on ${needs[0] ? esc(needs[0]) : "what the contract names"}.`;
    const modifiers = instrument.status.modifiers.filter((m) => m.kind !== "PendingAction" && (!m.until || m.until > dayOf(s.known)));
    // A court's word is the reason for what the agency says after it.
    const moved = modifiers.find((m) => m.kind === "JudicialStay") ?? modifiers.at(-1);
    const words = binds === "No" && instrument.status.stage !== "Voluntary" && deciding(duty.binding);
    const more = binds !== "Yes" && moved ? `${esc(capital(moved.says))}.` : words ? `It says: “${esc(words.quote.replace(/\.$/, ""))}.”` : watch[0] ? `${watch[0].stage === "Planned" ? "Planned" : "Proposed"}: ${esc(watch[0].says)}.` : enforcement === "Paused" ? "The agency does not enforce it for now." : "";
    return `<b>${head}</b> ${more}`;
  },
  view(s, d) {
    const [rule] = chosen(s);
    const day = dayOf(s.known);
    const { instrument, duty } = find(d.now, rule);
    const strips = RULES[s.who].map(([id]) => strip(d.days, id));
    const lanes = RULES[s.who].map(([id, name], i) => {
      const { binding } = find(d.now, id).duty;
      const spans = strips[i]!.filter((p) => p.how !== "no").map((p) => `<u class="${p.how}" style="left:${at(p.from)};right:calc(100% - ${at(p.to)})"></u>`);
      return `<li><button type="button" data-set="${esc(JSON.stringify({ rule: id }))}" aria-pressed="${id === rule}"><span>${name}</span><i>${spans.join("")}<s style="left:${at(day)}"></s></i><em>${binding.binds === "Yes" ? "applies" : binding.binds === "No" ? "doesn’t" : "depends"}</em></button></li>`;
    });
    const all = [
      ...instrument.status.modifiers.filter((m) => m.kind !== "PendingAction").map((m) => [m.kind === "JudicialStay" ? "Stayed" : "Changed", m.says, m.source] as const),
      ...duty.binding.watch.map((w) => [w.stage, w.says, w.source] as const),
    ];
    // Three of them have room. A court's stay is always one, since the sentence above is about it.
    const stay = all.filter(([what]) => what === "Stayed").slice(-1);
    const notes = [...stay, ...all.filter((n) => !stay.includes(n)).slice(stay.length - 3)];
    const words = deciding(duty.binding);
    // Not the same words twice.
    const said = words && ![instrument.status.source, ...notes.map((n) => n[2])].some((s) => s?.quote === words.quote) ? words : null;
    return `<div class="bound"><div class="calendar" role="group" aria-label="Rules, 2024 to 2027"><p aria-hidden="true"><span>Rule</span><i>${[2024, 2025, 2026, 2027].map((y) => `<b style="left:${at(`${y}-01-01`)}">${y}</b>`).join("")}</i><span>That day</span></p><ol>${lanes.join("")}</ol>${key([["yes", "Applies"], ["open", "Depends"], ...(strips.flat().some((p) => p.how === "untold") ? [["untold", "Before the engine’s record"] as [string, string]] : []), ["line", "The day you chose"]])}</div>
<div class="rule-card"><p class="micro">${esc(instrument.cite)}</p><h3>${esc(capital(duty.asks))}</h3><p>For ${esc(duty.who)}</p><dl>${[["Since", instrument.status.since && instrument.status.stage ? `${instrument.status.stage.toLowerCase()} since ${long(instrument.status.since)}` : "not told yet", instrument.status.source] as const, ...(said ? [["In its words", "", said] as const] : []), ...notes].slice(0, 4)
      .map(([what, says, source]) => `<div><dt>${esc(what)}</dt><dd>${says ? `${esc(capital(says))}${source ? `<small>${cited(source)}</small>` : ""}` : cited(source)}</dd></div>`)
      .join("")}</dl></div></div>`;
  },
  shot: (s) => ({ args: args(s) }),
});
