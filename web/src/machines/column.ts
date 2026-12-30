/**
 * A bridge column in Austin, cut open in the five days after it was cast: FrankenSim's solution of its cross-section on the
 * cut, beside what the thermometers in it read. `data/column.json` holds both.
 */
import { chart, clamp, fmt, pct, trace, type Span } from "../figures/lib";
import { records } from "../records";
import { type Change, type ColumnRecord, FIRST, hourly, INCH, isChanged, PLACED, type Poured, RAMP, resample, strength, STRONG } from "../scenarios/column";
import { LIMIT } from "../scenarios/heat";
import { facts, headline, machine } from "./lib";

export type View = "cut" | "whole" | "today";
export interface State extends Change {
  view: View;
  tint: "heat" | "strength";
  /** Hours since the pour. The stage's clock moves it. */
  hour: number;
  play: boolean;
}

/** What the stage reports: the pour on its cut, if it isn't the one of 2010. */
export interface Now {
  poured?: Poured;
}

const rec: ColumnRecord = await records.load("column");
const probe = (name: string, corner: string) => rec.probes.find((p) => p.name === name && p.corner === corner)!;
const [CENTER, CORNER] = [probe("C", "centre"), probe("D1", "south")];
/** The thermometers from the south face straight in to the middle. */
const INWARD = [...rec.probes.filter((p) => p.name.startsWith("F") && p.corner === "south"), CENTER].sort((a, b) => a.at[1] - b.at[1]);
const f = (tenths: number) => tenths / 10;
const deg = (v: number) => `${fmt(Math.round(v))} °F`;

/** One of the kept fields at an hour, along the line from the wide face's middle to the column's. */
const across = (fields: number[][], start: number, hour: number, hours = rec.hours): number[] => {
  const n = rec.z.length;
  const line = (k: number) => (k < 0 ? Array.from({ length: n }, () => start) : fields[k]!.slice(-n).map(f));
  if (!hours.length) return line(-1);
  let k = -1;
  while (k < hours.length - 2 && hours[k + 1]! <= hour) k++;
  const [a, b] = [k < 0 ? 0 : hours[k]!, hours[k + 1]!];
  const [p, q] = [line(k), line(k + 1)];
  const t = clamp((hour - a) / (b - a), 0, 1);
  return p.map((v, i) => v + (q[i]! - v) * t);
};
/** Strength in psi in the middle and four inches in from the wide face. */
export const strong = (hour: number, poured?: Poured): [middle: number, skin: number] => {
  const ages = across(poured?.age ?? rec.age, 0, hour, poured?.hours);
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

/** A chart's lines and dots by the hour. */
const DAYS: Span = [0, 126];
const DEGREES: Span = [25, 185];
const hours = (list: number[], first = FIRST) => trace(list.map((v, i) => [i + first, f(v)] as [number, number]).filter(([h]) => h <= DAYS[1]), DAYS, DEGREES);

/** The days: the middle as FrankenSim, the state's program and the thermometer have it, and the corner. */
function days(hour: number, poured?: Poured) {
  const [x, y] = [DAYS, DEGREES];
  const dots = (list: number[], cls: string) =>
    list.map((v, i) => ((i + FIRST) % 6 || i + FIRST > x[1] ? "" : `<i class="probe ${cls}" style="left:${pct(i + FIRST, ...x)};top:${pct(f(v), y[1], y[0])}"></i>`)).join("");
  return `${chart({
    cls: "cured",
    x,
    y,
    xs: [[0, "poured"], [24, "day 1"], [48, "2"], [72, "3"], [96, "4"], [120, "5"]],
    ys: [[50, "50°"], [100, "100°"], [150, "150°"]],
    marks: poured
      ? `<path class="air" d="${hours(rec.air.map((v) => v + poured.warmer * 10))}"/><path class="skin" d="${hours(poured.corner, 0)}"/><path class="was" d="${hours(CENTER.told)}"/><path class="heart" d="${hours(poured.center, 0)}"/>`
      : `<path class="air" d="${hours(rec.air)}"/><path class="skin" d="${hours(CORNER.told)}"/><path class="works" d="${hours(rec.works)}"/><path class="heart" d="${hours(CENTER.told)}"/>`,
    over: `${strip(RAMP, y)}${poured ? `<u style="top:${pct(LIMIT, y[1], y[0])}"></u>` : dots(CENTER.seen, "heart") + dots(CORNER.seen, "skin")}<s style="left:${pct(clamp(hour, ...x), ...x)}"></s>`,
  })}<ul class="lines" aria-hidden="true"><li class="heart">Middle</li><li class="skin">Corner</li>${poured ? `<li class="was">Middle in 2010</li><li class="air">Air</li>` : `<li class="works">ConcreteWorks, middle</li><li class="air">Air</li><li class="thermo">Thermometers</li>`}</ul>`;
}
/** From the wide face in to the middle at one hour: degrees with the thermometers on them, or psi. */
function inward(hour: number, psi = false, poured?: Poured) {
  const x: Span = [0, 45];
  const y: Span = psi ? [0, 6500] : DEGREES;
  const told = psi ? across(poured?.age ?? rec.age, 0, hour, poured?.hours).map((v) => strength(rec.cylinders, v)) : across(poured?.f ?? rec.f, poured?.placed ?? PLACED, hour, poured?.hours);
  const read = psi || poured ? [] : INWARD.map((p) => `<i class="probe heart" style="left:${pct(p.at[1], ...x)};top:${pct(f(hourly(p.seen, hour)), y[1], y[0])}"></i>`);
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

/** How hot the middle got, once the solver is past that. */
const top = (p?: Poured) => {
  if (!p || p.hours.at(-1) !== p.end) return;
  const most = Math.round(f(Math.max(...p.center)));
  return most > LIMIT ? `<b class="no">${deg(most)}</b>` : deg(most);
};
const widest = (p?: Poured) => (p && p.hours.at(-1) === p.end ? `${Math.round(f(Math.max(...p.center.map((v, i) => v - p.corner[i]!))))}°` : undefined);
const BACK = `<button type="button" class="back" data-set='${JSON.stringify({ placed: PLACED, warmer: 0 })}'>Back to the pour of 2010</button>`;

export default machine<State, Now>({
  state: { view: "cut", tint: "heat", hour: PEAK, play: true, placed: PLACED, warmer: 0 },
  show: {
    hour: (v) => `${Math.floor(v)} h`,
    placed: (v) => `${v} °F`,
    warmer: (v) => (v ? `${Math.abs(v)} °F ${v > 0 ? "warmer" : "colder"}` : "as it was"),
  },
  live: "By FrankenSim",
  say(s) {
    if (s.view === "today") return `<b>The column has carried its ramp since 2012.</b> This is the interchange as a survey plane measured it in 2017, with the four ramps that were built among the old ones.`;
    if (s.view === "whole") return `<b>A hundred feet of concrete, cast in lifts.</b> It rises between the two halves of Interstate 35. The thermometers sit 75 feet up, in the second lift, clear of the shade of the northbound lanes.`;
    if (isChanged(s)) {
      const air = s.warmer ? `, in air ${Math.abs(s.warmer)} degrees ${s.warmer > 0 ? "warmer" : "colder"} than that week’s` : "";
      return `<b>The same column, with concrete placed at ${s.placed} °F${air}.</b> FrankenSim solves its first five days again in your browser, from the same mix, sun and wind.`;
    }
    if (s.tint === "strength") return `<b>The warm middle gets strong first.</b> Heat speeds the cement up, so the inside of the column runs ahead of its skin. The colors are the lab’s cylinders at the age that each spot’s own heat has given it.`;
    return `<b>The middle reached ${deg(f(HOTTEST))} while a corner stood at ${fmt(Math.round(f(CORNER.seen[TOP]!)))}.</b> FrankenSim solves the whole cross-section. In the middle it stays within ${fmt(BESIDE, 1)} °F (rms) of ConcreteWorks, the program written for Texas’s own mass concrete.`;
  },
  view(s, now) {
    const poured = now?.poured;
    // The totals of the pour before it don't belong to the one that was just chosen.
    const known = poured?.placed === s.placed && poured.warmer === s.warmer ? poured : undefined;
    const [seen, told] = [f(hourly(CENTER.seen, s.hour)), f(poured ? hourly(poured.center, s.hour, 0) : hourly(CENTER.told, s.hour))];
    if (s.view === "today")
      return `${headline("13", "bridges at one crossing,<br>each measured from the air")}${facts([["Road above Highway 71", "112 ft"], ["This column", "100 ft"], ["Its upright bars", "84"], ["Cast", "Dec 2010"]])}`;
    if (s.tint === "strength" && s.view === "cut") {
      const [middle, skin] = strong(s.hour, poured);
      return `${headline(fmt(Math.round(middle / 10) * 10), "psi in the<br>middle by now")}${facts([["4 in from the face", `${fmt(Math.round(skin / 10) * 10)} psi`], ["Lab, 28 days", `${fmt(rec.cylinders.at(-1)![1])} psi`], ["Clock", day(s.hour)], ["Forms", s.hour < rec.stripped_h ? "on" : "off"]])}${inward(s.hour, true, poured)}${poured ? BACK : ""}`;
    }
    if (poured) return `${headline(fmt(Math.round(told)), "°F in the middle,<br>solved in your browser")}${facts([["Hottest it gets", top(known)], ["Texas allows", deg(LIMIT)], ["The pour of 2010", deg(f(Math.max(...CENTER.told)))], ["Widest gap to a corner", widest(known)]])}${days(s.hour, poured)}${inward(s.hour, false, poured)}${BACK}`;
    return `${headline(fmt(Math.round(told)), "°F in the middle,<br>worked out by FrankenSim")}${facts([["Thermometer there", deg(seen)], ["Clock", day(s.hour)], ["Widest gap to a corner", `${gap("told")}°, read ${gap("seen")}°`], ["Air", deg(f(hourly(rec.air, s.hour)))]])}${days(s.hour)}${inward(s.hour)}`;
  },
});
