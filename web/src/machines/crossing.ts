/**
 * A loaded mixer over the Smithfield Street Bridge. The bridge and its three trusses are those of bridge-smithfield.ts, and
 * the truck is that of mixer-size.ts.
 */
import { chart, fmt, trace } from "../figures/lib";
import { trussLine } from "../models/bridge-smithfield";
import { facts, gauges, headline, machine } from "./lib";
import { INCH, load, pounds } from "./mixer";
import { MASS } from "../models/mixer-size";

export type View = "bridge" | "truck" | "truss" | "walk";
export type Lane = "right" | "left" | "old";
export interface State {
  view: View;
  /** Concrete in each truck, cubic yards. */
  yards: number;
  mph: number;
  /** Where the northbound truck drives: a lane of the one-way roadway, or its side of the two-way one. */
  lane: Lane;
  /** Two trucks meet on the bridge. */
  two: boolean;
  /** The steel in the colors of what the trucks add to its load. */
  colors: boolean;
  /** How much larger the bending is drawn. */
  scale: number;
}
/** What the stage reports. */
export interface Now {
  /** How far the middle of the harder-loaded span has gone down under the trucks, m. */
  sag: number;
  /** The same over the last seconds, `RATE` of them a second, oldest first. */
  past: number[];
  /** The hardest-worked member under everything it carries: which, its stress, and the trucks' part of that, Pa. */
  worst: { member: number; plane: number; stress: number; live: number };
  /** The frequency at which the trusses bend, Hz. */
  hertz: number;
  /** What the trucks press on the trusses with, N. */
  weight: number;
}
export const RATE = 5;
export const SECONDS = 30;
const KSI = 6894757;

/* ---------- What each member is called ---------- */
const line = trussLine(0);
const names = new Map<number, string>();
for (const q of [0, 1]) {
  const span = q ? "north" : "south";
  const { top, low, strut, up, down, post, hanger } = line.is;
  for (const [name, list] of [["Top chord", top], ["Eyebars", low], ["Strut", strut], ["Diagonal", up], ["Diagonal", down], ["Hanger", hanger]] as const) list[q]!.forEach((m, k) => names.set(m, `${name} ${k + 1}, ${span} span`));
  post[q]!.forEach((pair, k) => pair.forEach((m) => names.set(m, `Post ${k}, ${span} span`)));
}
line.is.leg.forEach((pair, k) => pair.forEach((m) => names.set(m, ["South end post", "Middle post", "North end post"][k]!)));
export const nameOf = (member: number) => names.get(member) ?? "Member";

/** What a truck with this much aboard weighs, N. */
export const weigh = (yards: number) => (MASS.empty + load(yards)) * 9.80665;

/** The trusses swing back a hair past level, which is not worth a minus. */
export const inches = (metres: number) => Math.max(0, metres / INCH).toFixed(2);

export default machine<State, Now>({
  state: { view: "bridge", yards: 10, mph: 25, lane: "right", two: false, colors: false, scale: 100 },
  show: {
    yards: (v) => `${v} cu yd`,
    mph: (v) => `${v} mph`,
    scale: (v) => (v === 1 ? "true size" : `${v} times`),
  },
  say(s) {
    if (s.view === "truss") return `<b>The top arc pushes, the bottom arc pulls.</b> They meet at the ends of each span, so the piers only have to hold the bridge up.`;
    if (s.view === "truck") return `<b>${pounds(weigh(s.yards))} on four axles.</b> The truck bounces on its springs, and the bridge feels every bounce.`;
    if (s.view === "walk") return `<b>Stand on the sidewalk and let it pass.</b> ${s.scale > 1 ? `The floor dips as the mixer goes by, drawn ${s.scale} times larger.` : "This is the floor’s dip at its true size."}`;
    return s.two
      ? `<b>Two loaded mixers meet over the Monongahela.</b> Two spans of 360 feet have carried this street since 1883.`
      : `<b>Built in 1883, and still carrying the street.</b> Two spans of 360 feet take a loaded mixer over the Monongahela.`;
  },
  view(s, now) {
    if (!now)
      return `${headline("720", "ft of truss, in two spans")}${chart({ x: [-SECONDS, 0], y: [0, 0.25], xs: [[-SECONDS, `${SECONDS} s ago`], [0, "now"]], ys: [[0, "0"], [0.25, "0.25 in"]], marks: "", cls: "pen" })}${gauges([{ name: "The hardest-worked bar", at: undefined }])}${facts([
        ["Mixer, loaded", pounds(weigh(s.yards))],
        ["Trusses", "50 ft deep"],
        ["Opened", "1883"],
      ])}`;
    const { sag, worst, past, hertz, weight } = now;
    const drops = past.map((v) => v / INCH);
    const high = Math.max(0.25, Math.ceil(Math.max(0, ...drops) * 5) / 5);
    const [x, y] = [[-SECONDS, 0], [high, 0]] as const;
    const curve = drops.map((v, i): [number, number] => [(i + 1 - drops.length) / RATE, v]);
    const stress = Math.abs(worst.stress) / KSI;
    // The frame stands from the start, or the page below it would jump as soon as there is a curve to draw.
    const marks = curve.length > 1 ? `<path class="sag" d="${trace(curve, [...x], [...y])}"/>` : "";
    return `${headline(inches(sag), "in of sag at midspan")}${
      chart({ x: [...x], y: [...y], xs: [[-SECONDS, `${SECONDS} s ago`], [0, "now"]], ys: [[0, "0"], [high, `${+high.toFixed(2)} in`]], marks, cls: "pen" })
    }${gauges([
      { name: nameOf(worst.member), value: `${fmt(stress, 1)} ksi`, at: stress / 20 },
    ])}${facts([
      ["The trucks’ part", `${fmt(Math.abs(worst.live) / KSI, 2)} ksi`],
      ["Trucks on the trusses", pounds(weight)],
      ["The trusses ring at", `${fmt(hertz, 1)} Hz`],
    ])}`;
  },
});
