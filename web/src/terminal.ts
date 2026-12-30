/** The terminal page: a console, and every command with the project's worked examples already on its disk. */
import { labels, paint } from "./client/console";
import { highlights } from "./client/highlights";
import { outside, verbs, type Verb } from "./data";
import { escape, title } from "./parts";

const GROUPS: [name: string, chapter: string, clusters: string[]][] = [
  ["Dispatch", "dispatch", ["dispatch", "gym"]],
  ["Loads and drivers", "load", ["load", "driver", "batch", "yield"]],
  ["Strength and mixes", "strength", ["quality", "mix", "maturity"]],
  ["Kiln and mill", "kiln", ["rawmix", "kiln", "mill"]],
  ["Market and forecasts", "market", ["market", "twin", "forecast"]],
  ["Records and money", "proof", ["ledger", "econ", "recon", "evidence", "sources", "mirror", "claim", "reg", "envelope", "time"]],
  ["Finding your way", "dispatch", ["root", "refusal", "units"]],
];
/** Commands that need your own disk or a program of yours on the other end. */
export const needsDisk = (v: Verb) => outside(v.examples[0]!) || v.name === "gym env";

/** Figures on the front page whose real records the terminal has on its disk, and the command that reads them. */
export const REAL: [label: string, figure: string, command: string][] = [
  ["A cubic yard at Missouri prices", "cubic", "mix solve --input yard.json"],
  ["204 bridges in Pittsburgh", "bridges", "load limits --input pittsburgh.json"],
  ["Missouri’s five cement plants", "country", "twin bounds --input district.json"],
  ["The morning it saved", "rescue", "dispatch economics --input day.json"],
];
export const FIRST = REAL[0]![2];

/** Asked nothing, these list what they know or judge by, so they open with a question. */
const ASKED = new Set(["twin pour", "gym fleet", "mix change", "mix wait", "mix salt", "mix setting", "quality target", "quality early", "twin run", "twin shock", "twin stock", "twin swing"]);
/** The example that a command opens with. */
export const opening = (v: Verb) => v.examples[ASKED.has(v.name) ? 1 : 0]!;

const bare = (example: string) => example.replace(/^fconc ?/, "");

/** `answer` is what the engine says to `FIRST`, so the page is whole before any script runs. */
export function terminal(answer: unknown) {
  const first = verbs.find((v) => FIRST.startsWith(`${v.name} `))!;
  const examples = first.examples.filter((e) => !outside(e)).map(bare);
  const names = labels(examples, first.name);
  const others = examples.map((e, i) => `<button type="button" aria-pressed="${e === FIRST}">${escape(names[i]!)}</button>`);
  const covered = new Set(GROUPS.flatMap(([, , c]) => c));
  const left = verbs.filter((v) => !covered.has(v.cluster));
  if (left.length) throw Error(`Commands without a group: ${left.map((v) => v.name).join(", ")}`);
  const item = (v: Verb) =>
    needsDisk(v)
      ? `<li><span class="own" title="${escape(v.about)}">${v.name}</span></li>`
      : `<li><button type="button" data-run="${escape(bare(opening(v)))}" data-verb="${v.name}" data-about="${escape(v.about)}" data-more="${escape(JSON.stringify([...new Set([opening(v), ...v.examples])].filter((e) => !outside(e)).map(bare)))}">${v.name}</button></li>`;
  return `<section class="term-page"><div class="wrap"><div class="head"><h1>${title("Run the commands *in this tab*.")}</h1><p class="lede">The real engine, compiled for the browser, with real records already on its disk. Nothing you type or open is uploaded.</p></div>
<div class="real" role="group" aria-label="Real records"><p class="micro tint">Real records</p>${REAL.map(([name, , command]) => `<button type="button" data-run="${escape(command)}">${escape(name)}</button>`).join("")}</div>
<div class="bench"><div class="term"><form data-term><label for="command">fconc</label><input id="command" value="${escape(FIRST)}" autocomplete="off" autocapitalize="off" spellcheck="false" aria-describedby="about"><button class="btn paint" type="submit">Run</button></form>
<div class="about"><p id="about" data-about-line>${escape(first.about)}</p><div class="variants" data-more-list>${others.length > 1 ? others.join("") : ""}</div></div>
<div class="answered"><p class="status-line" data-status role="status">Ready.</p><div class="choose" role="group" aria-label="How to show it"><button type="button" data-part="read" aria-pressed="true">Readable</button><button type="button" data-part="json" aria-pressed="false">JSON</button></div></div>
<div class="read" data-read tabindex="0" role="region" aria-label="Answer">${highlights(answer)}</div><pre data-out tabindex="0" aria-label="Output" hidden><code>${paint(answer)}</code></pre>
<p class="hint"><span class="keys"><kbd>↵</kbd> run</span><span class="keys"><kbd>↑</kbd> earlier commands</span><button type="button" data-open>Add a file of your own</button><input type="file" accept=".json,application/json" hidden data-file></p></div>
<nav class="verbs" aria-label="Commands"><h2>Pick a command</h2><div class="shelf">${GROUPS.map(
    ([name, chapter, clusters]) =>
      `<section data-chapter="${chapter}"><h3><i class="joint"></i>${name}</h3><ul>${verbs
        .filter((v) => clusters.includes(v.cluster))
        .map(item)
        .join("")}</ul></section>`,
  ).join("")}</div><p class="off-note">The dashed ones run on your own machine, with your journal or your own dispatcher.</p></nav></div></div></section>`;
}
