/** `load limits` on the bridge formula: the same weight passes or fails on how far apart the axles stand. */
import base from "../../../fixtures/load_limits/bridge_4_axle.json";
import { along, chart, clamp, code, figure, fmt, num, pct, reads, type Span } from "./lib";

interface State {
  axles: number;
  spacing: number;
  yards: number;
}
export const input = (s: State) => {
  const d = structuredClone(base) as any;
  d.context.axle_count = String(s.axles);
  d.context.vehicle = `sim/truck-${s.axles}`;
  d.gross.batches[0].value = String(4000 * s.yards);
  d.constraints[0].limit.spacing_ft.value = String(s.spacing);
  return d;
};
const LO = 40_000;
const HI = 84_000;

/** A mixer truck seen from the side, to scale: one foot is ten units. */
function truck({ axles, spacing, yards }: State, ok: boolean) {
  const L = spacing * 10;
  const x0 = 40;
  const end = x0 + L;
  const y = 176;
  // The drum stays the same truck's drum; the frame stretches to the last axle.
  const rear = Math.max(end, 330);
  const wheels = [x0, ...Array.from({ length: axles - 2 }, (_, i) => clamp(end - 48 * (axles - 2 - i), x0 + 46, end)), end];
  const fill = clamp((yards - 3) / 9, 0, 1);
  const wheel = (x: number) => `<g class="wheel" style="transform:translate(${x}px,${y}px)"><circle r="20"/><circle class="hub" r="8"/></g>`;
  return `<svg class="truck ${ok ? "" : "over"}" viewBox="0 0 580 236" aria-hidden="true">
<line class="ground" x1="0" y1="196.5" x2="580" y2="196.5"/>
<path class="frame" d="M52 152H${rear + 24}v12H52z"/>
<path class="cab" d="M12 158V96q0-8 7-12l13-26q3-6 10-6h44v106z"/><path class="glass" d="M30 86l12-24h24v24z"/>
<path class="hopper" d="M306 60l34-22v26l-22 14z"/><path class="chute" d="M316 78l34 48-9 6-32-48z"/>
<path class="drum" d="M100 124l22-54q6-14 22-18l72-14q14-2 28 4l70 30q10 5 6 18l-12 38q-3 12-16 14l-164 2q-20 0-28-20z"/>
<path class="load" style="opacity:${(0.25 + 0.75 * fill).toFixed(2)}" d="M103 130l6-16 206-12-9 28q-3 12-16 14l-164 2q-16 0-23-16z"/>
<path class="rib" d="M150 50l-24 92M192 42l-16 102M236 38l-8 106M276 54l-2 90"/>
${wheels.map(wheel).join("")}
<g class="dim"><path d="M${x0} 214V228M${end} 214V228M${x0} 221H${end}"/></g></svg>`;
}

/** The formula as the engine applies it here: worked out in full, then rounded once to the nearest 500 lb. */
export const allowed = (axles: number, feet: number) => Math.floor((feet * axles) / (axles - 1) + 12 * axles + 36 + 0.5) * 500;
const X: Span = [18, 50];
const Y: Span = [36_000, 88_000];
/** One stair for each number of axles, and the truck as a dot under or over its own. */
function curves(s: State, weight: number, ok: boolean) {
  const at = (v: number) => +(1000 - along(v, Y)).toFixed(1);
  const stair = (n: number) => {
    let d = `M0 ${at(allowed(n, X[0]))}`;
    for (let x = X[0] + 0.25; x <= X[1]; x += 0.25) d += `H${along(x, X)}V${at(allowed(n, x))}`;
    return d;
  };
  const w = clamp(weight, ...Y);
  return chart({
    x: X,
    y: Y,
    xs: [20, 30, 40, 50].map((v) => [v, `${v} ft`]),
    ys: [40, 50, 60, 70, 80].map((v) => [v * 1000, `${v}k`]),
    cls: "curves",
    yl: "pounds the formula allows",
    xl: "first axle to last",
    drag: { x: "spacing" },
    marks: `<path class="room" d="${stair(s.axles)}V1000H0Z"/>${[3, 4, 5].map((n) => `<path class="stair${n === s.axles ? " on" : ""}" d="${stair(n)}"/>`).join("")}<path class="gap" d="M${along(s.spacing, X)} ${at(allowed(s.axles, s.spacing))}V${at(w)}"/>`,
    over: `${[3, 4, 5].map((n) => `<b class="name n${n}${n === s.axles ? " on" : ""}" style="top:${pct(allowed(n, 50), Y[1], Y[0])}">${n} axles</b>`).join("")}<i class="dot${ok ? "" : " over"}" style="left:${pct(s.spacing, ...X)};top:${pct(w, Y[1], Y[0])}"></i>`,
  });
}

export default figure<State, any>({
  state: { axles: 4, spacing: 25, yards: 7 },
  run: (ask, s) => ask(["load", "limits", "--input", "truck.json"], { "truck.json": input(s) }).then((r) => r.data),
  show: { spacing: (v) => `${v} ft`, yards: (v) => `${v} yd³` },
  say(_, d) {
    const limit = fmt(num(d.constraints[0].limit.upper));
    const [lo, hi] = [fmt(num(d.gross_lb.lower)), fmt(num(d.gross_lb.upper))];
    if (d.admissible) return `<b>Clear to load.</b> At most ${hi} lb on the axles, ${limit} allowed.`;
    return d.verdict === "Indeterminate"
      ? `<b>Too close to call, so it’s held.</b> The scale reads ${lo} to ${hi} lb against a limit of ${limit}.`
      : `<b>Held.</b> The scale reads at least ${lo} lb. This truck may carry ${limit}.`;
  },
  view(s, d) {
    const c = d.constraints[0];
    const limit = num(c.limit.upper);
    const [lo, hi] = [num(d.gross_lb.lower), num(d.gross_lb.upper)];
    return `<div class="weigh"><div><div class="bridge">${truck(s, d.admissible)}<p class="dim-label" style="left:${pct(40 + s.spacing * 5, 0, 580)}">${s.spacing} ft</p></div>
<div class="scale" aria-hidden="true"><div class="track"><i class="load ${d.admissible ? "" : "over"}" style="width:${pct(clamp((lo + hi) / 2, LO, HI), LO, HI)}"></i><i class="cap" style="left:${pct(clamp(limit, LO, HI), LO, HI)}"><b>limit ${fmt(limit)}</b></i></div>
<div class="ends"><span>${fmt(LO)} lb</span><span>${fmt(HI)} lb</span></div></div></div>${curves(s, (lo + hi) / 2, d.admissible)}</div>${reads([
      ["On the scale", `${fmt((lo + hi) / 2)}\u00a0lb`, `± ${fmt((hi - lo) / 2)} of measurement error`, d.admissible ? undefined : "hold"],
      ["Formula before rounding", `${fmt(num(c.bridge.raw_lb.upper), 1)}\u00a0lb`, `500 × (LN ÷ (N − 1) + 12N + 36)`],
      ["Allowed", `${fmt(limit)}\u00a0lb`, "to the nearest 500"],
    ])}${d.admissible ? "" : `<p class="because">${code(d.admission_refusal)} ${d.verdict === "Indeterminate" ? "The error band crosses the limit. An unclear weight is treated as a failed one." : "The lowest weight the scale could mean is already over the limit."}</p>`}`;
  },
  shot: (s) => ({ args: ["load", "limits", "--input", "truck.json"], files: { "truck.json": input(s) } }),
});
