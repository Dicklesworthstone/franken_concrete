/**
 * `mix setting`: when concrete sets that is colder or warmer than in the laboratory, on the clock of the day it is placed.
 * The mortars are real ones, so the needles that went into them cold and hot stand beside what the engine says.
 */
import { fahrenheit, mortar, MORTARS } from "../scenarios/setting";
import { chart, figure, fmt, pct, reads, trace, type Span } from "./lib";

export interface State {
  mix: string;
  /** °F: the concrete's own temperature. */
  temp: number;
  /** The hour of the day at which it is mixed. */
  hour: number;
}
type Sets = [initial: number, final: number];
export interface Data {
  expected: Sets;
  earliest: Sets;
  latest: Sets;
  /** Hours from the one set to the other. */
  between: [shortest: number, expected: number, longest: number];
  /** Twice as long for each 20 °F colder. */
  thumb: Sets;
  curve: [f: number, initial: number, final: number][];
}
const args = (s: State) => {
  const [initial, final, celsius] = mortar(s.mix).lab;
  return ["mix", "setting", "--lab", `${initial}:${final}`, "--lab-f", String(Math.round(fahrenheit(celsius))), "--concrete-f", String(s.temp)];
};
const sets = (o: any): Sets => [Number(o.initial_hours), Number(o.final_hours)];
/** The time on the clock, to the quarter of an hour. */
export function clock(hour: number) {
  const q = Math.round(hour * 4) / 4;
  const h = Math.floor(q) % 24;
  const m = (q % 1) * 60;
  return h === 12 && !m ? "noon" : h === 0 && !m ? "midnight" : `${h % 12 || 12}${m ? `:${String(m).padStart(2, "0")}` : ""} ${h < 12 ? "am" : "pm"}`;
}
const long = (v: number) => `${fmt(v, 1)} h`;
const DUSK = 20;
const DAWN = 6;

/** The day from the mixing on, with its nights, and on it each of the ways to tell when the concrete sets. */
function day(s: State, d: Data) {
  const lab = mortar(s.mix).lab;
  const end = [12, 18, 24, 30, 36].find((h) => d.latest[1] < h * 0.98) ?? 48;
  const x = (h: number) => pct(Math.min(h, end), 0, end);
  const nights: string[] = [];
  for (let from = DUSK - 24; from < s.hour + end; from += 24) {
    const [a, b] = [Math.max(from - s.hour, 0), Math.min(from + 24 - DUSK + DAWN - s.hour, end)];
    if (b > a) nights.push(`<i class="night" style="left:${x(a)};width:${pct(b - a, 0, end)}"></i>`);
  }
  // On a phone every second hour is left out.
  const step = end > 24 ? 6 : 3;
  const ticks = [];
  for (let h = Math.ceil(s.hour / step) * step; h <= s.hour + 0.95 * end; h += step) ticks.push(`<span${(h / step) % 2 || h - s.hour > 0.8 * end ? ' class="odd"' : ""} style="left:${x(h - s.hour)}">${clock(h)}</span>`);
  const row = (name: string, [a, b]: Sets, cls: string, room?: Sets) =>
    `<li class="${cls}"><b>${name}</b><div>${room ? `<s style="left:${x(room[0])};width:${pct(Math.min(room[1], end) - room[0], 0, end)}"></s>` : ""}<i style="left:${x(a)};width:${pct(Math.min(b, end) - Math.min(a, end), 0, end)}"></i></div></li>`;
  return `<div class="setday" aria-hidden="true"><div class="sky">${nights.join("")}${ticks.join("")}</div><ol>${row(`Your concrete, ${s.temp}\u202f°F`, d.expected, "mine", [d.earliest[0], d.latest[1]])}${row("In the laboratory", [lab[0], lab[1]], "tested")}${s.temp < 73 ? row("By the rule of thumb", d.thumb, "thumb") : ""}</ol></div>`;
}

export default figure<State, Data>({
  state: { mix: MORTARS[0]!.id, temp: 50, hour: 13 },
  needs: "mix setting",
  async run(ask, s) {
    const d = (await ask(args(s))).data.told;
    return {
      expected: sets(d.expected),
      earliest: sets(d.earliest),
      latest: sets(d.latest),
      between: [Number(d.between_hours.shortest), Number(d.between_hours.expected), Number(d.between_hours.longest)],
      thumb: sets(d.other_rules.double_per_20f),
      curve: d.by_temperature.map((r: any) => [Number(r.concrete_f), ...sets(r)]),
    };
  },
  show: { temp: (v) => `${v} °F`, hour: (v) => clock(v) },
  say(s, d) {
    const [initial, final] = d.expected;
    const day = (h: number) => (Math.round(h * 4) / 4 >= 48 ? " two days later" : Math.round(h * 4) / 4 >= 24 ? " the next day" : "");
  const [starts, ends] = [day(s.hour + initial), day(s.hour + final)];
    return `<b>Mixed at ${clock(s.hour)} and ${s.temp} °F, this mix starts to set at about ${clock(s.hour + initial)}${starts} and is hard at about ${clock(s.hour + final)}${ends === starts ? "" : ends}.</b> Mixes differ, so have the crew ready from ${clock(s.hour + d.earliest[0])}.`;
  },
  view(s, d) {
    const m = mortar(s.mix);
    const x: Span = [41, 121];
    const y: Span = [0, [16, 20, 24].find((h) => d.curve[0]![2] < h) ?? 32];
    const measured = m.tests.concat([m.lab]).map(([a, b, c]): [number, number, number] => [fahrenheit(c), a, b]);
    const dots = measured.filter(([f]) => f <= x[1] + 0.5).flatMap(([f, a, b]) => [["first", a], ["last", b]].map(([cls, h]) => `<i class="${cls}" style="left:${pct(f, ...x)};top:${pct(h as number, y[1], y[0])}"></i>`));
    const [firsts, lasts] = [1, 2].map((k) => d.curve.map((r): [number, number] => [r[0], r[k]!]));
    const ticks = y[1] / 4;
    return `${day(s, d)}<div class="setmore">${chart({
      cls: "sets",
      x,
      y,
      xs: [50, 60, 70, 80, 90, 100, 110, 120].map((f): [number, string] => [f, `${f}`]),
      ys: [1, 2, 3, 4].map((k): [number, string] => [k * ticks, `${k * ticks} h`]),
      yl: "hours after mixing",
      xl: "the concrete’s temperature, °F",
      drag: { x: "temp" },
      marks: `<path class="between" d="${trace(lasts!, x, y)}${trace([...firsts!].reverse(), x, y).replace("M", "L")}z"/><path class="a" d="${trace(firsts!, x, y)}"/><path class="b" d="${trace(lasts!, x, y)}"/>`,
      over: `${dots.join("")}<b style="left:${pct(s.temp, ...x)}"></b>`,
    })}${reads([
      ["Initial set", long(d.expected[0]), `${long(d.earliest[0])} to ${long(d.latest[0])}`],
      ["Final set", long(d.expected[1]), `${long(d.earliest[1])} to ${long(d.latest[1])}`],
      ["From one to the other", long(d.between[1]), `${long(d.between[0])} to ${long(d.between[2])}`],
      ["In the laboratory", `${fmt(m.lab[0], 1)} and ${fmt(m.lab[1], 1)} h`, `at ${fmt(fahrenheit(m.lab[2]))} °F`],
    ])}</div><ul class="key set-key" aria-hidden="true"><li><i class="between"></i>Initial to final set, by the engine</li><li><i class="first"></i>Initial set, measured</li><li><i class="last"></i>Final set, measured</li></ul>`;
  },
  shot: (s) => ({ args: args(s) }),
});
