/**
 * `mix salt`: how deep the sea's chloride gets into two mixes over twenty years, and which of them keeps it from the
 * steel for longer. Nothing deeper than two inches was measured, so nothing deeper is told or drawn.
 */
import { along, chart, figure, fmt, pct, reads, trace, type Ask, type Span } from "./lib";

export interface State {
  /** Hundredths of a pound of water for a pound of cement in your mix, which has cement alone. */
  water: number;
  other: string;
  /** Inches of concrete over the steel. */
  cover: number;
  /** Percent of chloride by weight of the cement, silica fume, ash and slag. */
  level: string;
  years: string;
}
type Range = [low: number | null, expected: number | null, high: number | null];
interface Told {
  /** Inches at each of the ages; null is more than two. */
  ages: { years: number; in: Range }[];
  /** The years until the level is at the steel, and until it is two inches deep; null is not in twenty. */
  steel: Range;
  two: Range;
}
export interface Data {
  mine: Told;
  other: Told;
  ratio: [low: number, expected: number, high: number];
}
export const LB = 700;
/** What stands beside your mix: the same 700 lb, all with 259 lb of water, a ratio of 0.37. */
export const OTHERS: Record<string, { name: string; short: string; lb: [option: string, pounds: number][] }> = {
  slag: { name: "60% slag", short: "the slag mix", lb: [["cement", 280], ["slag", 420]] },
  ash: { name: "30% fly ash", short: "the ash mix", lb: [["cement", 490], ["ash", 210]] },
  silica: { name: "7% silica fume", short: "the silica fume mix", lb: [["cement", 651], ["silica", 49]] },
  both: { name: "20% ash, 5% silica fume", short: "the blended mix", lb: [["cement", 525], ["ash", 140], ["silica", 35]] },
  dry: { name: "Cement, less water", short: "the drier mix", lb: [["cement", 700]] },
};
export const LEVELS = ["0.4", "0.7", "1"];
export const AGES = ["2", "5", "10", "15", "20"];
const pounds = (s: State) => Math.round((LB * s.water) / 100);
const args = (s: State, cover = s.cover) => {
  const o = OTHERS[s.other]!;
  return [
    ...["mix", "salt", "--exposure", "sea", "--cement", String(LB), "--water", String(pounds(s)), "--level", s.level, "--cover-in", String(cover)],
    ...o.lb.filter(([k, lb]) => k !== "cement" || lb !== LB).flatMap(([k, lb]) => [`--new-${k}`, String(lb)]),
    ...(o.lb.some(([k]) => k === "ash") ? ["--ash-class", "F"] : []),
    ...["--new-water", "259"],
  ];
};

const known = (v: string | null) => (v == null ? null : Number(v));
/** Low and high are how deep; the level gets to the steel soonest when it is deep. */
const until = (r: any): Range => [r.latest, r.expected, r.soonest].map((v) => (v ? Number(v.years) : null)) as Range;
const told = (m: any, deep: any): Told => ({
  ages: m.by_age.map((a: any) => ({ years: Number(a.years), in: [known(a.low_in), known(a.expected_in), known(a.high_in)] })),
  steel: until(m.reaches_cover),
  two: until(deep.reaches_cover),
});
const ask2 = async (ask: Ask, s: State) => {
  const at = (await ask(args(s))).data.told;
  return [at, s.cover === 2 ? at : (await ask(args(s, 2))).data.told];
};

/* ---------- Drawing ---------- */
const X: Span = [2, 20];
/** The face of the concrete is at the top. */
const Y: Span = [2, 0];
const inches = (v: number | null) => (v == null ? "more than 2 in" : `${fmt(v, 1)} in`);

/** The way of the level from two years on, down to two inches or for twenty years. */
export const way = (m: Told, which: 0 | 1 | 2): [number, number][] => {
  const points = m.ages.filter((a) => a.in[which] != null).map((a): [number, number] => [a.years, a.in[which]!]);
  const end = m.two[which];
  return end != null && end > (points.at(-1)?.[0] ?? 0) ? [...points, [Math.max(2, end), 2]] : points.length ? points : [[2, 2]];
};
const band = (m: Told, cls: string) => {
  const [low, high] = [way(m, 0), way(m, 2)];
  // Past the month in which the deep side is at two inches, the range goes on down out of the chart.
  const under: [number, number][] = high.at(-1)![1] === 2 ? [...high, [Math.max(low.at(-1)![0], high.at(-1)![0]), 2]] : high;
  return `<path class="${cls} range" d="${trace(low, X, Y)}${trace([...under].reverse(), X, Y).replace("M", "L")}z"/>`;
};
const line = (m: Told, cls: string) => `<path class="${cls} way" d="${trace(way(m, 1), X, Y)}"/>`;

/** The share of the surface's chloride left at `z`, by Abramowitz and Stegun 7.1.26. */
export const erfc = (z: number) => {
  const t = 1 / (1 + 0.47047 * z);
  return t * (0.3480242 + t * (-0.0958798 + t * 0.7478556)) * Math.exp(-z * z);
};
/** Percent of chloride at the face of a concrete in the sea, in the engine's rule. */
const FACE = 3.52;

const ROCK = ["#a49d90", "#6d6b68", "#938778", "#5c5f63", "#b3a996"];
/** The stones in a cut, in hundredths of an inch. The same cut stands for both mixes, and the salt goes through the paste. */
const STONES = (() => {
  let seed = 7;
  const next = () => (seed = (seed * 48271) % 2147483647) / 2147483647;
  const all: [x: number, y: number, r: number][] = [];
  for (let i = 0; i < 1400 && all.length < 88; i++) {
    const r = i < 160 ? 13 + 15 * next() : i < 500 ? 6 + 6 * next() : 2.4 + 3 * next();
    const [x, y] = [r + 1.5 + next() * (258 - r), next() * 100];
    if (all.every(([a, b, q]) => Math.hypot(a - x, b - y) > q + r + 1.4)) all.push([x, y, r]);
  }
  return all
    .map(([x, y, r], i) => {
      const n = r > 6 ? 9 : 6;
      const corners = Array.from({ length: n }, (_, k) => {
        const [turn, far] = [((k + 0.55 * next()) / n) * 2 * Math.PI, r * (0.82 + 0.18 * next())];
        return `${(x + far * Math.cos(turn)).toFixed(1)} ${(y + far * Math.sin(turn)).toFixed(1)}`;
      });
      return `<path fill="${ROCK[i % ROCK.length]}" d="M${corners.join("L")}z"/>`;
    })
    .join("");
})();
/** A No. 5 bar, 5/8 of an inch thick. */
const BAR = 31;

function cut(name: string, m: Told, s: State, cls: string) {
  const at = m.ages.find((a) => String(a.years) === s.years)!;
  const [low, mid, high] = at.in;
  // Where the level is past two inches, the shade before them still follows the rule: depths grow with the years to the 0.34.
  const front = mid ?? 2 * (at.years / m.two[1]!) ** 0.34;
  let z = 0;
  while (erfc(z) > Number(s.level) / FACE) z += 0.002;
  const stops = Array.from({ length: 11 }, (_, i) => {
    const depth = i / 5;
    return `<stop offset="${(depth / 2.3).toFixed(3)}" stop-opacity="${(0.92 * erfc((z * depth) / front) ** 0.7).toFixed(3)}"/>`;
  }).join("");
  const steel = s.cover * 100;
  const there = mid == null || mid >= s.cover;
  const x = (v: number) => pct(v * 100, -14, 260);
  return `<figure class="${cls}"><p><span>${name}</span><b>${inches(mid)}</b></p><div><svg viewBox="-14 0 274 100"><defs><linearGradient id="salt-${cls}">${stops}<stop offset="1" stop-opacity="0"/></linearGradient></defs><rect class="paste" width="260" height="100"/><rect width="230" height="100" fill="url(#salt-${cls})"/>${cls === "mine" ? `<g id="salt-stones">${STONES}</g>` : '<use href="#salt-stones"/>'}<rect class="water" x="-14" width="14" height="100"/><path class="face" d="M0 0V100"/><circle class="steel${there ? " there" : ""}" cx="${steel + BAR}" cy="50" r="${BAR}"/><circle class="ribs" cx="${steel + BAR}" cy="50" r="${BAR - 4}"/></svg>${mid == null ? "" : `<i class="front" style="left:${x(mid)}"></i>`}<i class="from-to${high == null ? " on" : ""}" style="left:${x(low ?? 2)};right:${pct(260 - (high ?? 2.3) * 100, 0, 274)}"></i></div></figure>`;
}

export default figure<State, Data>({
  state: { water: 42, other: "slag", cover: 1.5, level: "0.4", years: "10" },
  needs: "mix salt",
  async run(ask, s) {
    const [at, deep] = await ask2(ask, s);
    const r = at.new_over_old;
    return { mine: told(at.mix, deep.mix), other: told(at.new, deep.new), ratio: [Number(r.low), Number(r.expected), Number(r.high)] };
  },
  show: { water: (v) => `${(v / 100).toFixed(2)} of the cement`, cover: (v) => `${v} in` },
  say(s, { mine, other, ratio }) {
    const [a, b] = [mine, other].map((m) => m.ages.find((x) => String(x.years) === s.years)!.in[1]);
    const o = OTHERS[s.other]!;
    const deep = a == null && b == null ? `both are salty more than 2 inches in` : `the salt is ${b == null ? "more than 2 inches" : `${fmt(b, 1)} inches`} into ${o.short} and ${a == null ? "more than 2 inches" : `${fmt(a, 1)}`} into yours`;
    return `<b>After ${s.years} years in the sea ${deep}.</b> It gets about ${fmt(100 * ratio[1])}% as deep, somewhere from ${fmt(100 * ratio[0])} to ${fmt(100 * ratio[2])}%.`;
  },
  view(s, d) {
    const { mine, other, ratio } = d;
    const o = OTHERS[s.other]!;
    const from = (v: number) => (v <= 2 ? "under 2" : fmt(v, 1));
    const steel = ([low, mid, high]: Range) => [mid == null ? "Not in 20 years" : `${mid <= 2 ? "Within" : "About"} ${fmt(mid, mid % 1 ? 1 : 0)} years`, high == null ? "at the earliest after more than 20" : low == null ? `${from(high)} at the earliest` : `from ${from(high)} to ${from(low)}`] as const;
    const [a, b] = [steel(mine.steel), steel(other.steel)];
    return `<div class="tide" aria-hidden="true">${cut(`Your mix, cement alone, water ${(s.water / 100).toFixed(2)}`, mine, s, "mine")}${cut(`${o.name}, water 0.37`, other, s, "other")}</div>${chart({
      cls: "inward",
      x: X,
      y: Y,
      xs: AGES.map((v): [number, string] => [Number(v), v === "20" ? "20 years" : v]),
      ys: [0, 0.5, 1, 1.5, 2].map((v): [number, string] => [v, `${v} in`]),
      yl: "how deep the salt is, with its range",
      marks: `${band(mine, "mine")}${band(other, "other")}<path class="steel" d="M0 ${1000 - along(s.cover, Y)}H1000"/>${line(mine, "mine")}${line(other, "other")}<path class="now" d="M${along(Number(s.years), X)} 0V1000"/>`,
      over: `<b class="steel" style="top:${pct(s.cover, Y[1], Y[0])}">steel</b>`,
    })}<ul class="key inward-key" aria-hidden="true"><li><i class="mine"></i>Your mix</li><li><i class="other"></i>${o.name}</li></ul>${reads([
      ["As deep as in yours", `${fmt(100 * ratio[1])}%`, `from ${fmt(100 * ratio[0])} to ${fmt(100 * ratio[2])}%`, ratio[2] < 1 ? "go" : undefined],
      ["At the steel in yours", ...a],
      [`At the steel in ${o.short}`, ...b],
    ])}`;
  },
  shot: (s) => ({ args: args(s) }),
});
