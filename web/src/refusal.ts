/** One refusal as a list row, drawn the same way by the build and by the search box. */
import { esc } from "./figures/lib";

export type RefusalRow = [code: string, name: string, meaning: string, fix: string, planned: number];

/** Registry prose as a sentence, with what it quotes in backticks set as code. */
const prose = (s: string) => esc(s.replace(/[^.!?:]$/, "$&.")).replace(/`([^`]+)`/g, "<code>$1</code>");

/** The six on show first, said the way a dispatcher would. The registry writes for the engine's own developers. */
const PLAIN: Record<string, string> = {
  "FCONC-REF-101": "The concrete would pass its time limit before the truck could discharge.",
  "FCONC-REF-103": "The weight is over the road’s limit, or too close to call within the scale’s error.",
  "FCONC-REF-104": "The permit has expired, names another vehicle, or misses part of the route.",
  "FCONC-REF-105": "The driver would break a federal hours limit, or the log leaves out something needed to tell.",
  "FCONC-REF-107": "Water went in outside what the order allows: too much, too late, or without a say-so.",
  "FCONC-REF-131": "The target strength is below what the scatter in the tests calls for.",
};

/** What broke, and what to do next when that is something you can do today. */
const told = ([code, , registry, fix, planned]: RefusalRow) => ({
  rule: prose(PLAIN[code] ?? registry),
  next: fix && !planned ? `Next: ${fix.startsWith("fconc ") ? `<code>${esc(fix)}</code>` : prose(fix)}` : "",
});
/** The terminal's answer to `refusal explain`, which gives the engine's number and name the registry's words. */
export const refusalCard = (row: RefusalRow, exit: number) => {
  const { rule, next } = told(row);
  return `<div class="refused"><code class="ref">${esc(row[0])}</code><b>${esc(row[1])}</b>${rule ? `<p>${rule}</p>` : ""}${next ? `<p class="next">${next}</p>` : ""}</div><dl><div><dt>Exit</dt><dd>${exit}</dd></div></dl>`;
};

const parts = (row: RefusalRow) => {
  const { rule, next } = told(row);
  return [`<code class="ref">${esc(row[0])}</code><b>${esc(row[1])}</b>`, rule && `<span>${rule}</span>`, next && `<span class="fix">${next}</span>`] as const;
};
export const refusalRow = (row: RefusalRow) => `<li>${parts(row).join("")}</li>`;
/** The short form: its rule, or the next step where the registry has no more than a name for the rule. */
export const refusalNote = (row: RefusalRow) => {
  const [head, rule, next] = parts(row);
  return head + (rule || next);
};
