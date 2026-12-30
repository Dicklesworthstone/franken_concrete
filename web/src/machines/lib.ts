/**
 * A machine on the page: a 3D stage whose motion comes from the physics engine, with its controls and gauges laid over
 * it. The stage itself is the file of the same name in `client/labs/`. A figure, by contrast, asks the `fconc` engine.
 */
export interface Machine<S extends object = any, N = any> {
  state: S;
  /** How each control's value reads. */
  show?: { [K in keyof S]?: (value: S[K], state: S) => string };
  /** One or two sentences on what is going on. Read out when they change, so they change with the controls, not the gauges. */
  say(state: S): string;
  /** The gauges. `now` is what the stage last reported, and nothing until the physics runs. */
  view(state: S, now?: N): string;
  /** What the panel says it runs on once its stage reports: `LIVE` unless something else answers. */
  live?: string;
}
export const machine = <S extends object, N>(m: Machine<S, N>) => m;
/** What a machine's panel says it runs on. */
export const LIVE = "Live physics";

const text = (v: string | undefined) => v ?? "–";
/** The one number to look at. One that the physics has yet to tell is a quiet dash, where the number's own color would make a bar of it. */
export const headline = (value: string | undefined, says: string, cls = "") => `<div class="tally ${cls}"><b${value === undefined ? ' class="yet"' : ""}>${text(value)}</b><span>${says}</span></div>`;
export interface Gauge {
  name: string;
  /** What it reads now, with its unit. */
  value?: string;
  /** Where it stands between its ends, 0 to 1, and marks on the way. One that is named but not known yet has an empty bar, which keeps its place. */
  at?: number;
  marks?: number[];
  /** Past its limit. */
  bad?: boolean;
}
/** A row of bars, each with a name and a reading. */
export const gauges = (list: Gauge[]) =>
  `<ul class="gauges">${list
    .map((g) => `<li${g.bad ? ' class="no"' : ""}><b>${g.name}</b><em>${text(g.value)}</em>${!("at" in g) ? "" : `<div aria-hidden="true"><i style="--f:${Math.min(1, Math.max(0, g.at ?? 0)).toFixed(3)}"></i>${(g.marks ?? []).map((m) => `<s style="--f:${m.toFixed(3)}"></s>`).join("")}</div>`}</li>`)
    .join("")}</ul>`;
/** Pairs of a name and a number, for what does not need a bar. */
export const facts = (list: [name: string, value: string | undefined][]) => `<dl class="pair">${list.map(([name, value]) => `<div><dt>${name}</dt><dd>${text(value)}</dd></div>`).join("")}</dl>`;
