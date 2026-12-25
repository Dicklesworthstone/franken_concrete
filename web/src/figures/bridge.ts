/**
 * `load limits` on a mixer built for a booster axle: five axles on wheel scales, and every axle and every group of
 * neighbours judged under the federal limits. How hard the two lifting axles press decides which one gives out first.
 */
import { groups, input, limitOf, MOST, most, psi, TOUCH, weigh, type Axle, type Setting } from "../scenarios/axles";
import { along, chart, code, figure, fmt, num, pct, type Span } from "./lib";

export interface State extends Setting {
  look: "truck" | "booster";
}
export interface Check {
  /** The first and the last axle it is about, counted from the front. */
  from: number;
  to: number;
  feet: number;
  limit: number;
  /** What the scales say at least and at most, lb. */
  low: number;
  high: number;
  verdict: "Compliant" | "NonCompliant" | "Indeterminate";
}
export interface Data {
  ok: boolean;
  verdict: Check["verdict"];
  refusal: string | null;
  axles: Axle[];
  /** The tightest first. */
  checks: Check[];
}
export type Scene = State & Pick<Data, "ok" | "axles"> & { tight: Check; psi: number };

const NAMES = { steer: "The steer axle", pusher: "The pusher axle", drive: "The first drive axle", drive2: "The second drive axle", booster: "The booster axle" } as const;
const COUNT = ["", "one", "two", "three", "four", "five"];
export const nameOf = (c: Pick<Check, "from" | "to">, axles: Axle[]) =>
  c.from === c.to
    ? NAMES[axles[c.from]!.name]
    : c.to - c.from + 1 === axles.length
      ? `All ${COUNT[axles.length]} axles`
      : axles[c.from]!.name === "drive" && axles[c.to]!.name === "drive2"
        ? "The two drive axles"
        : `Axles ${c.from + 1} to ${c.to + 1}`;

/* ---------- What each setting allows ---------- */
const UP = TOUCH - 500;
const X: Span = [UP, MOST.pusher];
const Y: Span = [UP, MOST.booster];
const STEP = 500;
const LEVELS = [3, 4, 5, 6, 7, 8, 9] as const;
/** The most concrete each setting of the two lifting axles allows, once for the whole map. */
const field = (() => {
  let rows: number[][] | undefined;
  return () => (rows ??= Array.from({ length: (Y[1] - Y[0]) / STEP + 1 }, (_, j) => Array.from({ length: (X[1] - X[0]) / STEP + 1 }, (_, i) => most({ pusher: X[0] + i * STEP, booster: Y[0] + j * STEP }))));
})();
/** The part of the map that allows `yards` or more, as one path of level strips. */
function region(yards: number): string {
  const [w, h] = [(1000 * STEP) / (X[1] - X[0]), (1000 * STEP) / (Y[1] - Y[0])];
  let d = "";
  field().forEach((row, j) => {
    const [top, low] = [Math.max(0, 1000 - (j + 0.5) * h), Math.min(1000, 1000 - (j - 0.5) * h)];
    for (let i = 0; i < row.length; i++) {
      if (row[i]! < yards) continue;
      const start = i;
      while (i + 1 < row.length && row[i + 1]! >= yards) i++;
      d += `M${Math.max(0, (start - 0.5) * w).toFixed(0)} ${top.toFixed(0)}H${Math.min(1000, (i + 0.5) * w).toFixed(0)}V${low.toFixed(0)}H${Math.max(0, (start - 0.5) * w).toFixed(0)}Z`;
    }
  });
  return d;
}
let bands: string | undefined;
function map(s: State, ok: boolean) {
  bands ??= LEVELS.map((y) => `<path class="y${y}" d="${region(y)}"/>`).join("");
  const at = (v: number, span: Span) => pct(Math.max(v, UP), ...span);
  return chart({
    cls: "allows",
    x: X,
    y: Y,
    xs: [[UP, "up"], [5000, "5k"], [10_000, "10k"], [15_000, "15k"]],
    ys: [[UP, "up"], [5000, "5k"], [10_000, "10k"], [13_000, "13k"]],
    yl: "pounds on the booster",
    xl: "pounds on the pusher",
    drag: { x: "pusher", y: "booster" },
    marks: `${bands}<path class="mine" d="${region(s.yards)}"/>`,
    over: `<i class="dot${ok ? "" : " over"}" style="left:${at(s.pusher, X)};bottom:${at(s.booster, Y)}"></i>`,
  });
}

/* ---------- The checks ---------- */
const TONE = { Compliant: "", NonCompliant: "over", Indeterminate: "close" } as const;
/** A check as a row: its axles among all of them, and how much of its limit is used. */
function row(c: Check, axles: Axle[]) {
  const [first, last] = [axles[0]!.z, axles.at(-1)!.z];
  const x = (z: number) => pct(first - z, 0, first - last);
  return `<li class="${TONE[c.verdict]}"><p><b>${nameOf(c, axles)}</b><span>${fmt(c.high)} of ${fmt(c.limit)} lb</span></p>
<div class="feet"><s style="left:${x(axles[c.from]!.z)};right:${pct(axles[c.to]!.z - last, 0, first - last)}"></s>${axles.map((a, i) => `<i${i >= c.from && i <= c.to ? ' class="in"' : ""} style="left:${x(a.z)}"></i>`).join("")}</div>
<div class="used"><i style="width:${pct(Math.min(c.high, 1.25 * c.limit), 0, 1.25 * c.limit)}"></i></div></li>`;
}

export default figure<State, Data>({
  state: { look: "truck", yards: 9, pusher: 17_000, booster: 12_500 },
  async run(ask, s) {
    const { data } = await ask(["load", "limits", "--input", "truck.json"], { "truck.json": input(s) });
    const axles = weigh(s);
    const spans = new Map(groups(axles).map((g) => [g.id, g]));
    const checks: Check[] = data.constraints.map((c: any) => {
      const { from, to, feet } = spans.get(c.id) ?? { from: 0, to: axles.length - 1, feet: 0 };
      const seen = c.observed ?? data.gross_lb;
      return { from, to, feet, limit: num(c.limit.upper), low: num(seen.lower), high: num(seen.upper), verdict: c.verdict };
    });
    const worst = { NonCompliant: 2, Indeterminate: 1, Compliant: 0 };
    checks.sort((a, b) => worst[b.verdict] - worst[a.verdict] || b.high / b.limit - a.high / a.limit);
    return { ok: data.admissible, verdict: data.verdict, refusal: data.admission_refusal, axles, checks };
  },
  say(s, d) {
    const c = d.checks[0]!;
    const who = nameOf(c, d.axles);
    const fails = d.checks.filter((k) => k.verdict === "NonCompliant").length;
    if (d.ok) return `<b>Clear to load.</b> All ${d.checks.length} checks pass. The tightest: ${who.toLowerCase()}, with at most ${fmt(c.high)} lb where ${fmt(c.limit)} are allowed.`;
    if (!fails) return `<b>Too close to call, so it’s held.</b> ${who}: the scales read ${fmt(c.low)} to ${fmt(c.high)} lb against a limit of ${fmt(c.limit)}.`;
    const best = most(s);
    return `<b>Held.</b> ${fails} of ${d.checks.length} checks fail. ${who}: at least ${fmt(c.low)} lb where ${fmt(c.limit)} are allowed. Set this way the truck may carry ${best} cubic yards.`;
  },
  view(s, d) {
    const [now, without] = [most(s), most({ ...s, booster: 0 })];
    const up = s.booster < TOUCH;
    return `<div class="tally"><b class="${d.ok ? "go" : "no"}">${fmt(now, 2).replace(/\.?0+$/, "")}<small>yd³</small></b><span>${up ? "the most it may carry with the booster up" : `the most it may carry like this, against ${without} with the booster up`}</span></div>
${map(s, d.ok)}
<p class="levels" aria-hidden="true"><span>3 yd³</span>${LEVELS.map((y) => `<i class="y${y}"></i>`).join("")}<span>9 yd³</span></p>
<ol class="checks">${d.checks.slice(0, 4).map((c) => row(c, d.axles)).join("")}</ol>${d.refusal ? `<p class="because">${code(d.refusal)} ${d.verdict === "Indeterminate" ? "An unclear weight is treated as a failed one." : "The load is held until every check passes."}</p>` : ""}`;
  },
  shot: (s) => ({ args: ["load", "limits", "--input", "truck.json"], files: { "truck.json": input(s) } }),
  scene: (s, d): Scene => ({ ...s, ok: d.ok, axles: d.axles, tight: d.checks[0]!, psi: Math.round(psi(s.booster) / 10) * 10 }),
  show: {
    yards: (v) => `${v} yd³`,
    pusher: (v) => (v < TOUCH ? "Up" : `${fmt(v)} lb`),
    booster: (v) => (v < TOUCH ? "Up" : `${fmt(v)} lb`),
  },
});
