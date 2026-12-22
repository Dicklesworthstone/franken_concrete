/** The page's building blocks: titles, sections, and the panel around every live figure. */
import { wrapped } from "./client/command";
import type { Figure, Shot } from "./figures/lib";

export const escape = (s: string) => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;");
/** A heading with one phrase in color: `Break the *day*.` */
export const title = (s: string) => escape(s).replace(/\*(.+?)\*/g, "<em>$1</em>");
/** Inline copy: `code`, **bold** and [links](url). */
export const copy = (s: string) =>
  escape(s)
    .replace(/`(.+?)`/g, "<code>$1</code>")
    .replace(/\*\*(.+?)\*\*/g, "<strong>$1</strong>")
    .replace(/\[(.+?)\]\((.+?)\)/g, (_, text, to) => `<a href="${to}">${text}</a>`);
export const plain = (s: string) => s.replace(/\*|`/g, "").replace(/\[(.+?)\]\(.+?\)/g, "$1");

const ICONS = {
  right: '<path d="M5 12h14M13 6l6 6-6 6"/>',
  down: '<path d="M12 5v14M6 13l6 6 6-6"/>',
  out: '<path d="M8 6h10v10M18 6 6 18"/>',
  menu: '<path d="M4 8h16M4 16h16"/>',
  play: '<path d="M8 5.500v13l10.500-6.500z"/>',
  pause: '<path d="M9 5v14M15 5v14"/>',
  search: '<circle cx="11" cy="11" r="6"/><path d="m20 20-4.500-4.500"/>',
};
export const icon = (name: keyof typeof ICONS) =>
  `<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${ICONS[name]}</svg>`;

/* ---------- Controls ---------- */
export const range = (key: string, label: string, min: number, max: number, step: number, value: number, shown: string) =>
  `<label class="range"><span>${escape(label)}<output data-for="${key}">${escape(shown)}</output></span><input type="range" data-key="${key}" min="${min}" max="${max}" step="${step}" value="${value}" aria-valuetext="${escape(shown)}" style="--p:${((value - min) / (max - min)) * 100}%"></label>`;
export const choose = (key: string, label: string, options: [value: string, text: string][], on: string) =>
  `<div class="choose" role="group" aria-label="${escape(label)}">${options.map(([v, text]) => `<button type="button" data-key="${key}" data-value="${v}" aria-pressed="${v === on}">${escape(text)}</button>`).join("")}</div>`;
export const toggle = (key: string, label: string, on: boolean) => `<button type="button" class="toggle" data-key="${key}" aria-pressed="${on}"><i></i>${escape(label)}</button>`;
export const select = (key: string, label: string, options: Record<string, string> | string[], on: string | number) =>
  `<label class="select"><span>${escape(label)}</span><select data-key="${key}">${Object.entries(options)
    .map(([v, text]) => `<option value="${v}"${v === String(on) ? " selected" : ""}>${escape(text)}</option>`)
    .join("")}</select></label>`;

/* ---------- Figures ---------- */
/** What a figure showed when the build ran the engine for it. */
export interface Still {
  spec: Figure;
  say: string;
  view: string;
  shot: Shot;
  exit: number;
  scene?: unknown;
  /** What the engine answered. */
  data: any;
}
export const stills = new Map<string, Still>();

/** The text a slider starts with. */
export const shown = (name: string, key: string) => {
  const { spec } = stills.get(name)!;
  return spec.show?.[key]?.(spec.state[key], spec.state) ?? String(spec.state[key]);
};
/** A slider bound to a figure's state. */
export const slide = (name: string, key: string, label: string, min: number, max: number, step: number) =>
  range(key, label, min, max, step, stills.get(name)!.spec.state[key], shown(name, key));

/** A list bound to a figure's state. */
export const pickOne = (name: string, key: string, label: string, options: Record<string, string> | string[]) => select(key, label, options, stills.get(name)!.spec.state[key]);

/** A live panel. Its controls stand beside the drawing, or across the top when the drawing needs the width. */
export function figure(o: { name: string; todo: string; controls: string; note?: string; across?: boolean }) {
  const s = stills.get(o.name);
  if (!s) throw Error(`No figure called ${o.name}`);
  return `<figure class="fig reveal${o.across ? " across" : ""}" id="fig-${o.name}" data-fig="${o.name}">
<header><p class="todo">${escape(o.todo)}</p><span class="chip on">Live engine</span></header>
<div class="deck"><div class="side"><div class="controls">${o.controls}</div><p class="say" data-say aria-live="polite">${s.say}</p></div>
<div class="view" data-view>${s.view}</div></div>
${footer(s, o.note)}</figure>`;
}
/** What goes into a page as data for its scripts. */
export const embedded = (data: unknown) => JSON.stringify(data).replaceAll("<", "\\u003c");
const footer = (s: Still, note?: string) => {
  const file = Object.keys(s.shot.files ?? {})[0];
  return `<footer><div class="run"><code data-line tabindex="0">${wrapped(s.shot.args)}</code><span class="exit" data-exit="${s.exit}">exit ${s.exit}</span><button type="button" data-do="copy">Copy</button>${file ? `<button type="button" data-do="save">Get ${escape(file)}</button>` : ""}</div>${note ? `<figcaption>${copy(note)}</figcaption>` : ""}</footer>`;
};
/** A live figure that is a whole place: a 3D stage the width of the page, with the controls and the answer laid over it. */
export function lab(o: { name: string; todo: string; controls: string; source: string; alt: string }) {
  const s = stills.get(o.name);
  if (!s) throw Error(`No figure called ${o.name}`);
  return `<figure class="fig lab reveal" id="fig-${o.name}" data-fig="${o.name}">
<div class="stage3" data-stage3><picture><source media="(max-width: 960px)" srcset="/media/lab/${o.name}-narrow.webp"><img src="/media/lab/${o.name}.webp" width="1600" height="900" alt="${escape(o.alt)}" loading="lazy" decoding="async"></picture><canvas aria-hidden="true"></canvas><div class="pins" data-pins aria-hidden="true"></div><p class="nudge" aria-hidden="true">Drag to look around</p></div>
<div class="desk"><header><p class="todo">${escape(o.todo)}</p><span class="chip on">Live engine</span></header><p class="say" data-say aria-live="polite">${s.say}</p><div class="controls">${o.controls}</div></div>
<div class="view" data-view>${s.view}</div>
${footer(s, o.source)}<script type="application/json" data-scene>${embedded(s.scene ?? null)}</script></figure>`;
}
/** A panel in the same frame that doesn't run the engine. */
export const panel = (o: { todo: string; chip: string; body: string; foot?: string; cls?: string }) =>
  `<div class="panel reveal ${o.cls ?? ""}"><header><p class="todo">${escape(o.todo)}</p><span class="chip">${escape(o.chip)}</span></header>${o.body}${o.foot ? `<footer>${o.foot}</footer>` : ""}</div>`;

/* ---------- Chapters and sections ---------- */
export interface Chapter {
  id: string;
  number: string;
  label: string;
  title: string;
  lede: string;
  jumps: [id: string, text: string][];
  sections: string;
}
export const chapter = (c: Chapter) => `<div class="chapter" data-chapter="${c.id}">
<section class="opener" id="${c.id}" aria-labelledby="${c.id}-title"><img class="art" src="/media/art/${c.id}.webp" width="1600" height="1000" alt="" loading="lazy" decoding="async"><i class="cast" aria-hidden="true">${c.number}</i><div class="wrap"><p class="kick"><i class="joint"></i>${escape(c.label)}</p><h2 id="${c.id}-title">${title(c.title)}</h2><p class="lede">${copy(c.lede)}</p><div class="jumps">${c.jumps.map(([id, text]) => `<a href="#${id}">${escape(text)}</a>`).join("")}</div></div></section>
${c.sections}</div>`;

export function section(o: { id: string; verb: string; title: string; text: string; body: string; to?: string; lead?: boolean }) {
  return `<section class="sec${o.lead ? " lead" : ""}" id="${o.id}" aria-labelledby="${o.id}-title"><div class="wrap"><div class="head"><p class="micro tint">${escape(o.verb)}</p><h3 id="${o.id}-title">${title(o.title)}</h3><p>${copy(o.text)}</p>${
    o.to ? `<a class="more" href="${o.to}">Run it yourself${icon("right")}</a>` : ""
  }</div>${o.body}</div></section>`;
}
