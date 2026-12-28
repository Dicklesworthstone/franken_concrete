/**
 * A bridge column in Austin, cut open in the five days after it was cast: FrankenSim's solution of its cross-section on the
 * cut, beside what the thermometers in it read. `data/column.json` holds both.
 */
import { chart, clamp, fmt, pct, trace, type Span } from "../figures/lib";
import { records } from "../records";
import { type ColumnRecord, FIRST, hourly, INCH, PLACED, RAMP, resample, strength, STRONG } from "../scenarios/column";
import { facts, headline, machine } from "./lib";

export type View = "cut" | "whole" | "today";
export interface State {
  view: View;
  tint: "heat" | "strength";
  /** Hours since the pour. The stage's clock moves it. */
  hour: number;
  play: boolean;
}

const rec: ColumnRecord = await records.load("column");
const probe = (name: string, corner: string) => rec.probes.find((p) => p.name === name && p.corner === corner)!;
const [CENTER, CORNER] = [probe("C", "centre"), probe("D1", "south")];
/** The thermometers from the south face straight in to the middle. */
const INWARD = [...rec.probes.filter((p) => p.name.startsWith("F") && p.corner === "south"), CENTER].sort((a, b) => a.at[1] - b.at[1]);
const f = (tenths: number) => tenths / 10;
const deg = (v: number) => `${fmt(Math.round(v))} °F`;

/** One of the kept fields at an hour, along the line from the wide face's middle to the column's. */
const across = (fields: number[][], start: number, hour: number): number[] => {
  const n = rec.z.length;
  const line = (k: number) => (k < 0 ? Array.from({ length: n }, () => start) : fields[k]!.slice(-n).map(f));
  let k = -1;
  while (k < rec.hours.length - 2 && rec.hours[k + 1]! <= hour) k++;
  const [a, b] = [k < 0 ? 0 : rec.hours[k]!, rec.hours[k + 1]!];
  const [p, q] = [line(k), line(k + 1)];
  const t = clamp((hour - a) / (b - a), 0, 1);
  return p.map((v, i) => v + (q[i]! - v) * t);
};
/** Strength in psi in the middle and four inches in from the wide face. */
export const strong = (hour: number): [middle: number, skin: number] => {
  const ages = across(rec.age, 0, hour);
  const [skin] = resample(rec.z, ages, [4 * INCH]);
  return [strength(rec.cylinders, ages.at(-1)!), strength(rec.cylinders, skin!)];
};
const HOTTEST = Math.max(...CENTER.seen);
/** Its place in the hourly lists, and the hour after the pour. */
const TOP = CENTER.seen.indexOf(HOTTEST);
const PEAK = TOP + FIRST;
/** The most that the middle was ever warmer than the corner, as read and as worked out, °F. */
const gap = (which: "seen" | "told") => Math.round(f(Math.max(...CENTER[which].map((v, i) => v - CORNER[which][i]!))));
/** How far FrankenSim and the state's program are from each other in the middle, °F, root mean square. */
const BESIDE = Math.sqrt(rec.works.reduce((sum, v, i) => sum + f(v - CENTER.told[i]!) ** 2, 0) / rec.works.length);

const day = (hour: number) => {
  const at = new Date(Date.UTC(2010, 11, 20, 12, 30) + hour * 3_600_000);
  const h = at.getUTCHours();
  return `${at.toLocaleString("en-US", { month: "short", day: "numeric", timeZone: "UTC" })}, ${h % 12 || 12} ${h < 12 ? "a.m." : "p.m."}`;
};

/** The colors of the cut along a chart's upright scale. */
const strip = (ramp: [at: number, color: string][], y: Span) =>
  `<i class="ramp" style="background:linear-gradient(to top,${ramp.map(([v, color]) => `${color} ${pct(v, ...y)}`).join()})"></i>`;

/** The days: the middle as FrankenSim, the state's program and the thermometer have it, and the corner. */
function days(hour: number) {
  const x: Span = [0, 126];
  const y: Span = [25, 165];
  const line = (list: number[]) => trace(list.map((v, i) => [i + FIRST, f(v)] as [number, number]).filter(([h]) => h <= x[1]), x, y);
  const dots = (list: number[], cls: string) =>
    list.map((v, i) => ((i + FIRST) % 6 || i + FIRST > x[1] ? "" : `<i class="probe ${cls}" style="left:${pct(i + FIRST, ...x)};top:${pct(f(v), y[1], y[0])}"></i>`)).join("");
  return `${chart({
    cls: "cured",
    x,
    y,
    xs: [[0, "poured"], [24, "day 1"], [48, "2"], [72, "3"], [96, "4"], [120, "5"]],
    ys: [[50, "50°"], [100, "100°"], [150, "150°"]],
    marks: `<path class="air" d="${line(rec.air)}"/><path class="skin" d="${line(CORNER.told)}"/><path class="works" d="${line(rec.works)}"/><path class="heart" d="${line(CENTER.told)}"/>`,
    over: `${strip(RAMP, y)}${dots(CENTER.seen, "heart")}${dots(CORNER.seen, "skin")}<s style="left:${pct(clamp(hour, ...x), ...x)}"></s>`,
  })}<ul class="lines" aria-hidden="true"><li class="heart">Middle</li><li class="skin">Corner</li><li class="works">ConcreteWorks, middle</li><li class="air">Air</li><li class="thermo">Thermometers</li></ul>`;
}
/** From the wide face in to the middle at one hour: degrees with the thermometers on them, or psi. */
function inward(hour: number, psi = false) {
  const x: Span = [0, 45];
  const y: Span = psi ? [0, 6500] : [25, 165];
  const told = psi ? across(rec.age, 0, hour).map((v) => strength(rec.cylinders, v)) : across(rec.f, PLACED, hour);
  const read = psi ? [] : INWARD.map((p) => `<i class="probe heart" style="left:${pct(p.at[1], ...x)};top:${pct(f(hourly(p.seen, hour)), y[1], y[0])}"></i>`);
  return `<p class="micro">From the face to the middle, now</p>${chart({
    cls: "cured inward",
    x,
    y,
    xs: [[0, "face"], [15, "15 in"], [30, "30 in"], [45, "middle"]],
    ys: psi ? [[2000, "2,000"], [4000, "4,000"], [6000, "6,000"]] : [[50, "50°"], [100, "100°"], [150, "150°"]],
    marks: `<path class="${psi ? "held" : "heart"}" d="${trace(told.map((v, i) => [rec.z[i]! / INCH, v] as [number, number]), x, y)}"/>`,
    over: `${strip(psi ? STRONG : RAMP, y)}${read.join("")}`,
  })}`;
}

export default machine<State, unknown>({
  state: { view: "cut", tint: "heat", hour: PEAK, play: true },
  show: { hour: (v) => `${Math.floor(v)} h` },
  live: "Solved by FrankenSim",
  say(s) {
    if (s.view === "today") return `<b>The column has carried its ramp since 2012.</b> This is the interchange as a survey plane measured it in 2017, with the four ramps that were built among the old ones.`;
    if (s.view === "whole") return `<b>A hundred feet of concrete, cast in lifts.</b> It rises between the two halves of Interstate 35. The thermometers sit 75 feet up, in the second lift, clear of the shade of the northbound lanes.`;
    if (s.tint === "strength") return `<b>The warm middle gets strong first.</b> Heat speeds the cement up, so the inside of the column runs ahead of its skin. The colors are the lab’s cylinders at the age that each spot’s own heat has given it.`;
    return `<b>The middle reached ${deg(f(HOTTEST))} while a corner stood at ${fmt(Math.round(f(CORNER.seen[TOP]!)))}.</b> FrankenSim solves the whole cross-section. In the middle it stays within ${fmt(BESIDE, 1)} °F (rms) of ConcreteWorks, the program written for Texas’s own mass concrete.`;
  },
  view(s) {
    const [seen, told] = [f(hourly(CENTER.seen, s.hour)), f(hourly(CENTER.told, s.hour))];
    if (s.view === "today")
      return `${headline("13", "bridges at one crossing,<br>each measured from the air")}${facts([["Road above Highway 71", "112 ft"], ["This column", "100 ft"], ["Its upright bars", "84"], ["Cast", "Dec 2010"]])}`;
    if (s.tint === "strength" && s.view === "cut") {
      const [middle, skin] = strong(s.hour);
      return `${headline(fmt(Math.round(middle / 10) * 10), "psi in the<br>middle by now")}${facts([["4 in from the face", `${fmt(Math.round(skin / 10) * 10)} psi`], ["Lab, 28 days", `${fmt(rec.cylinders.at(-1)![1])} psi`], ["Clock", day(s.hour)], ["Forms", s.hour < rec.stripped_h ? "on" : "off"]])}${inward(s.hour, true)}`;
    }
    return `${headline(fmt(Math.round(told)), "°F in the middle,<br>worked out by FrankenSim")}${facts([["Thermometer there", deg(seen)], ["Clock", day(s.hour)], ["Widest gap to a corner", `${gap("told")}°, read ${gap("seen")}°`], ["Air", deg(f(hourly(rec.air, s.hour)))]])}${days(s.hour)}${inward(s.hour)}`;
  },
});
