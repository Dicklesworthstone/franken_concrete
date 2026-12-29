/**
 * What every live figure is made of. A figure keeps a small state, asks the engine a question built from it, and draws
 * the answer as HTML. The build runs the same three functions with the real engine, so the page already holds real
 * results before any script loads, and the browser only takes over when somebody changes something.
 */

export interface Reply {
  exit: number;
  data: any;
  refusal: any;
  /** Milliseconds the engine ran. */
  ms: number;
  /** The whole envelope, exactly as printed. */
  text: string;
}
export type Ask = ((args: string[], files?: Record<string, unknown>) => Promise<Reply>) & {
  /** More engines, each in a worker of its own, for a figure that asks many questions at once. */
  crew?: Ask[];
};

/** The command a visitor can run at home to get the same answer. */
export interface Shot {
  args: string[];
  files?: Record<string, unknown>;
}

export interface Figure<S extends object = any, D = any> {
  state: S;
  /** `tell` shows an answer that is still being worked out. */
  run(ask: Ask, state: S, tell?: (data: D) => void): Promise<D>;
  /** What the 3D stage needs to know, when the figure has one. It is written into the page, so it stays small. */
  scene?(state: S, data: D): unknown;
  /**
   * For a stage with a clock of its own: gets back, out of what the stage was given, the data that `view` draws. The
   * stage then says where its clock is, and the state, the sliders and the view follow without asking the engine.
   */
  follow?(scene: any): D;
  /** A command that it can't do without. An engine compiled before there was one leaves the figure off the page. */
  needs?: string;
  /** Its answers take the engine too long to wait for. They were worked out when the site was built, and the panel says so. */
  ahead?: true;
  /** Set when `run` wants `ask.crew`. */
  crew?: boolean;
  /** One sentence saying what happened. It is read out when it changes. */
  say(state: S, data: D): string;
  view(state: S, data: D): string;
  shot(state: S, data: D): Shot;
  /** How each slider's value reads. */
  show?: { [K in keyof S]?: (value: S[K], state: S) => string };
}
export const figure = <S extends object, D>(f: Figure<S, D>) => f;

/* ---------- Exact numbers ---------- */
export interface Frac {
  numerator: string;
  denominator: string;
}
export const num = (f: Frac | null | undefined) => (f ? Number(f.numerator) / Number(f.denominator) : NaN);
export const fmt = (v: number, digits = 0) =>
  v.toLocaleString("en-US", { minimumFractionDigits: digits, maximumFractionDigits: digits }).replace("-", "−");
export const usd = (v: number, digits = 0) => (v < 0 ? "−" : "") + "$" + fmt(Math.abs(v), digits);

/** The value in full: a decimal when it ends, a fraction when it doesn't. */
export function exact(f: Frac): string {
  let n = BigInt(f.numerator);
  const d = BigInt(f.denominator);
  const sign = n < 0n ? "−" : "";
  if (n < 0n) n = -n;
  let ten = 1n;
  for (let k = 0; k <= 12; k++, ten *= 10n) {
    if (ten % d) continue;
    const digits = (n * (ten / d)).toString().padStart(k + 1, "0");
    const whole = digits.slice(0, digits.length - k).replace(/\B(?=(\d{3})+(?!\d))/g, ",");
    return sign + whole + (k ? "." + digits.slice(digits.length - k) : "");
  }
  return `${sign}${n}/${d}`;
}

/* ---------- Drawing ---------- */
export const esc = (s: unknown) => String(s).replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;");
export const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
/** A position on a scale, as a CSS percentage. */
export const pct = (v: number, lo: number, hi: number) => `${(((v - lo) / (hi - lo)) * 100).toFixed(3)}%`;
export const code = (c: string) => `<code class="ref">${esc(c)}</code>`;

/* ---------- Answers worked out ahead of time ---------- */
/** Grids too slow to compute while somebody waits. The build runs the engine for every cell; a page fetches the file. */
export interface Tables {
  /** The morning at each outage and each batching delay, in minutes, with nothing else wrong. */
  mornings: { outages: number[]; slows: number[]; yards: number[][]; costs: number[][] };
  /** What two inputs come to, by transform and class: `evidence[via][a][b]`. */
  evidence: Record<string, Record<string, Record<string, string>>>;
  /** What an average tonne of cement travels at least, in km, when one district or port is closed. */
  losses: [name: string, km: number][];
  /** The engine's answers to `mill bill`, by how busy the mill is and what its silo holds: `bills["75 3"]`. */
  bills: Record<string, unknown>;
}
export const tables: { load: () => Promise<Tables> } = { load: () => Promise.reject(Error("no tables")) };

/** A position on a chart, in the thousandths its drawing uses. */
export const along = (v: number, [lo, hi]: Span) => +(((v - lo) / (hi - lo)) * 1000).toFixed(1);
export type Span = [lo: number, hi: number];
/**
 * A chart that fits any width without a script. `marks` is SVG on a 1000 by 1000 field, stretched to the plot; `over`
 * is HTML placed by percentage, so words and dots keep their shape. With `drag` the plot itself is a control.
 */
export function chart(o: { x: Span; y: Span; xs: [number, string][]; ys: [number, string][]; marks: string; over?: string; drag?: { x?: string; y?: string }; cls?: string; xl?: string; yl?: string }) {
  const drag = o.drag ? ` data-drag="${esc(JSON.stringify({ x: o.drag.x && [o.drag.x, ...o.x], y: o.drag.y && [o.drag.y, ...o.y] }))}"` : "";
  return `<div class="chart ${o.cls ?? ""}" aria-hidden="true">${o.yl ? `<p class="yl">${o.yl}</p>` : ""}<div class="ys">${o.ys.map(([v, t]) => `<i style="top:${pct(v, o.y[1], o.y[0])}">${t}</i>`).join("")}</div>
<div class="plot"${drag}><svg viewBox="0 0 1000 1000" preserveAspectRatio="none"><g class="rules">${o.ys.map(([v]) => `<path d="M0 ${1000 - along(v, o.y)}H1000"/>`).join("")}${o.xs.map(([v]) => `<path d="M${along(v, o.x)} 0V1000"/>`).join("")}</g>${o.marks}</svg>${o.over ?? ""}</div>
<div class="xs">${o.xs.map(([v, t]) => `<i${v === o.x[1] ? ' class="end"' : ""} style="left:${pct(v, ...o.x)}">${t}</i>`).join("")}</div>${o.xl ? `<p class="xl">${o.xl}</p>` : ""}</div>`;
}
/** An SVG path through points given in the chart's own units. */
export const trace = (points: [x: number, y: number][], x: Span, y: Span) => points.map(([a, b], i) => `${i ? "L" : "M"}${along(a, x)} ${+(1000 - along(b, y)).toFixed(1)}`).join("");

/** A ring that fills toward a limit and turns red past it. */
export function ring(label: string, value: string, note: string, share: number, over = share > 1) {
  const c = 2 * Math.PI * 42;
  return `<div class="ring${over ? " over" : ""}"><svg viewBox="0 0 100 100" aria-hidden="true"><circle cx="50" cy="50" r="42"/><circle class="v" cx="50" cy="50" r="42" pathLength="${c.toFixed(1)}" stroke-dasharray="${(clamp(share, 0, 1) * c).toFixed(1)} ${c.toFixed(1)}"/></svg><p><b>${esc(value)}</b><small>${esc(note)}</small></p><span>${esc(label)}</span></div>`;
}

/** A row of figures under a drawing. */
export const reads = (items: [label: string, value: string, note?: string, tone?: "hold" | "go"][]) =>
  `<dl class="reads">${items
    .map(([label, value, note, tone]) => `<div${tone ? ` class="${tone}"` : ""}><dt>${esc(label)}</dt><dd>${esc(value)}${note ? `<small>${esc(note)}</small>` : ""}</dd></div>`)
    .join("")}</dl>`;

export interface Bar {
  from: number;
  to: number;
  kind: string;
  text?: string;
  title?: string;
}
export interface Row {
  label: string;
  sub?: string;
  bars: Bar[];
  note?: string;
  tone?: "hold" | "wait";
}
/** Rows of bars over one clock. Positions are percentages, so it fits any width without a script. */
export function gantt(rows: Row[], from: number, to: number, ticks: [at: number, text: string][]) {
  const at = (v: number) => pct(clamp(v, from, to), from, to);
  const wide = (a: number, b: number) => `${(((clamp(b, from, to) - clamp(a, from, to)) / (to - from)) * 100).toFixed(3)}%`;
  return `<div class="gantt" aria-hidden="true">
<div class="g-axis"><span></span><div>${ticks.map(([v, t]) => `<i style="left:${at(v)}">${esc(t)}</i>`).join("")}</div></div>
${rows
  .map(
    (r) => `<div class="g-row ${r.tone ?? ""}"><span class="g-name"><b>${esc(r.label)}</b>${r.sub ? `<small>${esc(r.sub)}</small>` : ""}</span><div class="g-lane">${ticks
      .map(([v]) => `<s style="left:${at(v)}"></s>`)
      .join("")}${r.bars
      .map((b) => `<u class="${b.kind}" style="left:${at(b.from)};width:${wide(b.from, b.to)}"${b.title ? ` title="${esc(b.title)}"` : ""}>${b.text ? `<b>${esc(b.text)}</b>` : ""}</u>`)
      .join("")}${r.note ? `<em>${esc(r.note)}</em>` : ""}</div></div>`,
  )
  .join("\n")}</div>`;
}

export const key = (items: [kind: string, text: string][]) =>
  `<ul class="key" aria-hidden="true">${items.map(([k, t]) => `<li><i class="${k}"></i>${esc(t)}</li>`).join("")}</ul>`;

/* ---------- Putting a new drawing in place of the old one ---------- */
/**
 * Changes `from` into `to`. Where the two have the same shape only the attributes and text that differ are touched, so
 * bars slide to their new places instead of jumping, and the keyboard focus stays where it was.
 */
export function patch(from: Element, to: Element) {
  for (const { name } of [...from.attributes]) if (!to.hasAttribute(name)) from.removeAttribute(name);
  for (const { name, value } of to.attributes) if (from.getAttribute(name) !== value) from.setAttribute(name, value);
  const a = [...from.childNodes];
  const b = [...to.childNodes];
  if (a.length !== b.length || a.some((n, i) => n.nodeName !== b[i]!.nodeName)) return from.replaceChildren(...b);
  a.forEach((n, i) => {
    if (n instanceof Element) patch(n, b[i] as Element);
    else if (n.nodeValue !== b[i]!.nodeValue) n.nodeValue = b[i]!.nodeValue;
  });
}
export function redraw(el: Element, html: string) {
  const next = el.cloneNode(false) as Element;
  next.innerHTML = html;
  patch(el, next);
}
