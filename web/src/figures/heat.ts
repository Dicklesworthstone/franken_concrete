/**
 * `twin pour`: how hot the middle of a thick bridge footing gets as its cement hardens, and how cool the concrete has to
 * be placed to keep it under the limit. It starts from footings over the Missouri that had thermometers cast into them,
 * so what the engine works out stands beside what was read.
 */
import { LIMIT, MEASURED, MIX, mixOf, RAMP, readings, type Measured } from "../scenarios/heat";
import { along, chart, clamp, figure, fmt, pct, reads, trace, type Span } from "./lib";

export interface State {
  look: "cut" | "site";
  /** The measured footing that the sliders were last set to. */
  from: string;
  /** Feet. */
  thick: number;
  wide: number;
  /** Share of the binder that is slag and fly ash, percent. */
  share: number;
  /** °F: the concrete as it is placed, and the air. */
  placed: number;
  air: number;
  blanket: boolean;
  /** Hours since the pour. The stage's clock moves it. */
  hour: number;
  play: boolean;
}
export interface Data {
  /** °F and hours. `cooler` is the warmest the concrete can be placed with all of `likely` under the limit, or null when even concrete at 32 °F would not do. */
  peak: number;
  hour: number;
  likely: [low: number, high: number];
  quick: number;
  cooler: number | null;
  /** The hottest place in the footing, every six hours, °F. */
  curve: number[];
  /** The cross-section from its side to its middle and from the top down, every six hours, in tenths of °F. */
  across: number;
  cells: number[][];
  /** For every pour that was measured: what the engine says less what was read, °F, with the pour's name. */
  misses: [id: string, off: number][];
}
/** What the stage is given: the answer, and the sizes it is for. */
export type Scene = State & Data;

const STEP = 6;
const args = (s: State) => {
  const mix = mixOf(s.share);
  const of = (name: string, v: number | string) => [`--${name}`, String(v)];
  return [
    "twin", "pour", ...of("shape", "ground"), ...of("thick-ft", s.thick), ...of("wide-ft", s.wide), ...of("forms", "wood"), ...of("cement", mix.cement),
    ...(mix.ash ? [...of("ash", mix.ash), ...of("ash-class", "F"), ...of("slag", mix.slag)] : []),
    ...of("water", MIX.water), ...of("placed-f", s.placed), ...of("air-f", s.air), ...(s.blanket ? ["--blanket"] : []), "--section",
  ];
};
/** The footing that was measured under just these conditions, if there is one. */
export const measured = (s: State): Measured | undefined =>
  s.share === MIX.swapped && s.blanket ? MEASURED.find((m) => (["thick", "wide", "placed", "air"] as const).every((k) => m[k] === s[k])) : undefined;
/** The sliders as a measured footing had them. */
export const like = (m: Measured) => ({ from: m.id, thick: m.thick, wide: m.wide, share: MIX.swapped, placed: m.placed, air: m.air, blanket: true });
export const nameOf = (m: Measured) => `${m.road}, pier ${m.pier}`;
const day = (iso: string) => new Date(`${iso}T00:00:00Z`).toLocaleString("en-US", { day: "numeric", month: "long", year: "numeric", timeZone: "UTC" });
const f = (v: number, digits = 0) => `${fmt(v, digits)} °F`;

let all: Promise<Data["misses"]> | undefined;

/** How far off the engine is on every pour that was measured, as marks on one scale. */
function record(d: Data, mine?: Measured) {
  const span: Span = [-25, 25];
  const near = d.misses.filter(([, off]) => Math.abs(off) <= 10).length;
  return `<div class="misses"><p><b>${near} of ${d.misses.length}</b> measured pours within 10 °F</p><div aria-hidden="true">${d.misses
    .map(([id, off]) => `<i${mine && id === mine.id ? ' class="me"' : ""} style="left:${pct(clamp(off, ...span), ...span)}"></i>`)
    .join("")}</div><p class="ends" aria-hidden="true"><span>25° too cool</span><span>as read</span><span>25° too hot</span></p></div>`;
}

export default figure<State, Data>({
  needs: "twin pour",
  state: { look: "cut", ...like(MEASURED[2]!), hour: 60.5, play: true },
  async run(ask, s) {
    all ??= ask(["twin", "pour"]).then(
      ({ data }) =>
        data.pours
          // Where the thermometer went out before the peak there is no number to hold the engine to.
          .filter((p: any) => !p.at_least)
          .map((p: any) => [p.id, Math.round((Number(p.command_f) - Number(p.measured_f)) * 10) / 10]),
      (error) => {
        all = undefined;
        throw error;
      },
    );
    const [{ data }, misses] = [await ask(args(s)), await all];
    const { told } = data;
    return {
      peak: Number(told.peak_f),
      hour: Number(told.peak_hour),
      likely: told.eight_of_ten_f.map(Number) as [number, number],
      quick: Number(told.quick_rule_f),
      cooler: told.place_at_most_f === null ? null : Number(told.place_at_most_f),
      curve: told.curve_f.map(Number),
      across: told.section.across_ft.length,
      cells: told.section.cells_f.map((rows: string[][]) => rows.flat().map((v) => Math.round(Number(v) * 10))),
      misses,
    };
  },
  say(s, d) {
    const m = measured(s);
    const over = d.peak - LIMIT;
    const most = d.likely[1];
    const cure = d.cooler === null ? "Cooler concrete alone won’t bring it all under." : `Placed at ${f(d.cooler)} or cooler, the whole range stays under.`;
    const verdict =
      over > 0
        ? `That is ${f(over)} over the ${f(LIMIT)} limit. ${cure}`
        : most > LIMIT
          ? `That is under the ${f(LIMIT)} limit, with a likely range that reaches ${f(most)}. ${cure}`
          : `Its whole likely range stays under the ${f(LIMIT)} limit, and would with concrete placed at up to ${f(d.cooler!)}.`;
    return `<b>The middle peaks at ${f(d.peak)}, ${d.hour} hours after the pour.</b> ${m ? `The thermometer in it read ${m.peaks.map((p) => fmt(p, 1)).join(" and ")} °F. ` : ""}${verdict}`;
  },
  view(s, d) {
    const m = measured(s);
    const end = (d.curve.length - 1) * STEP;
    const x: Span = [0, Math.max(72, Math.ceil(end / 24) * 24)];
    const y: Span = [0, 200];
    const here = clamp(s.hour, 0, end);
    const k = Math.min(d.curve.length - 2, Math.floor(here / STEP));
    const now = d.curve[k]! + (d.curve[k + 1]! - d.curve[k]!) * (here / STEP - k);
    const band = `<path class="likely" d="M${along(d.hour, x)} ${1000 - along(d.likely[0], y)}V${1000 - along(d.likely[1], y)}"/>`;
    const read = (m?.curves ?? []).flatMap((c) => readings(c).filter(([h]) => h <= x[1]).map(([h, v]) => `<i class="probe" style="left:${pct(h, ...x)};top:${pct(v, y[1], y[0])}"></i>`));
    const days = Array.from({ length: x[1] / 24 + 1 }, (_, i) => [i * 24, i ? `day ${i}` : "poured"] as [number, string]);
    return `<div class="tally"><b class="${d.peak > LIMIT ? "no" : "go"}">${fmt(d.peak, 1)}<small>°F</small></b><span>in the middle at its hottest, ${d.hour} hours after the pour</span></div>
${chart({
  cls: "warmth",
  x,
  y,
  xs: x[1] > 120 ? days.filter((_, i) => i % 2 === 0) : days,
  ys: [[50, "50°"], [100, "100°"], [150, "150°"], [200, "200°"]],
  marks: `<path class="limit" d="M0 ${1000 - along(LIMIT, y)}H1000"/><path class="air" d="M0 ${1000 - along(s.air, y)}H1000"/>${band}<path class="is" d="${trace(d.curve.map((v, i) => [i * STEP, v]), x, y)}"/>`,
  over: `<i class="ramp" style="background:linear-gradient(to top,${RAMP.map(([v, color]) => `${color} ${pct(v, ...y)}`).join()})"></i>${read.join("")}<b class="top" style="top:${pct(LIMIT, y[1], y[0])}">limit</b><b class="low" style="top:${pct(s.air, y[1], y[0])}">air</b><i class="now" style="left:${pct(here, ...x)}"></i><i class="spot" style="left:${pct(here, ...x)};top:${pct(now, y[1], y[0])}"></i>`,
})}
${reads([
  ["Eight pours in ten", `${fmt(d.likely[0])} to ${fmt(d.likely[1])} °F`],
  m ? ["The thermometer", `${m.peaks.map((p) => fmt(p, 1)).join(", ")} °F`, `placed ${day(m.on)}`, "go"] : ["Place it at", d.cooler === null ? "no such number" : `${f(d.cooler)} at most`, `keeps that range under ${LIMIT} °F`],
  ["The trade’s quick rule", f(d.quick), "from thickness and cement alone"],
])}
${record(d, m)}`;
  },
  shot: (s) => ({ args: args(s) }),
  scene: (s, d) => ({ ...s, ...d }),
  follow: ({ peak, hour, likely, quick, cooler, curve, across, cells, misses }: Scene) => ({ peak, hour, likely, quick, cooler, curve, across, cells, misses }),
  show: {
    thick: (v) => `${fmt(v, 2).replace(/\.?0+$/, "")} ft`,
    share: (v) => `${v}%`,
    placed: (v) => f(v),
    air: (v) => f(v),
    hour: (v) => `Hour ${Math.floor(v)}`,
  },
});
