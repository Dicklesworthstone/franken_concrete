/**
 * A cement kiln line. The dimensions and ratios are those of kiln-dims.ts and cooler-dims.ts. The temperatures belong to a
 * real kiln, line 3 of Mugher Cement in Ethiopia: gas and bed computed by our one-dimensional model from its published
 * audit, the shell as the audit measured it. They are read at the same share of the length.
 */
import { chart, fmt, trace } from "../figures/lib";
import { COOLER, COOLER_AREA, LAYER_SPEED } from "../models/cooler-dims";
import { CREEP, FEET, KILN, RATIO, TILT, bedHalfAngle, insideRadius } from "../models/kiln-dims";
import { TOWER } from "../models/preheater-dims";
import { records } from "../records";
import { facts, gauges, headline, machine } from "./lib";

export type View = "line" | "fire" | "nodules" | "drive" | "cooler";
export interface State {
  view: View;
  rpm: number;
  /** Percent of the bore that the bed fills. */
  fill: number;
  /** Where the reader points: feet up the kiln from its outlet. */
  at: number;
  /** The shell in a heat camera's colours. */
  scan: boolean;
}
/** What the stage reports. */
export interface Now {
  /** How far the bed leans, radians. */
  lean: number;
  nodules: number;
  /** Speed of the simulation against the clock. */
  pace: number;
}

/* ---------- The published kiln ---------- */
const record = await records.load("mugher");
const list = (text: string) => text.split(" ").map(Number);
const LONG = Number(record.inputs.find((i: { name: string }) => i.name === "length_m").value);
/** Metres from the outlet. */
const places = list(record.x_m);
const measured = (() => {
  const { from_m, to_m, measured_c } = record.shell_points;
  const [from, to, c] = [list(from_m), list(to_m), list(measured_c)];
  return c.map((celsius, i) => ({ from: from[i]! / LONG, to: to[i]! / LONG, celsius }));
})();
const along = (values: number[]) => (share: number) => {
  const x = share * LONG;
  const i = Math.max(1, places.findIndex((p) => p > x) < 0 ? places.length - 1 : places.findIndex((p) => p > x));
  const t = Math.min(1, Math.max(0, (x - places[i - 1]!) / (places[i]! - places[i - 1]!)));
  return values[i - 1]! + (values[i]! - values[i - 1]!) * t;
};
/** Temperatures in °C at a share of the length, 0 at the outlet and 1 at the feed end. */
export const gasC = along(list(record.gas_c));
export const bedC = along(list(record.bed_c));
/** As read on the plant's own shell, a mean of three readings a zone. The last stretch before the feed end was not read. */
export const shellC = (share: number) => measured.find((z) => share >= z.from && share < z.to)?.celsius;
const alite = along(list(record.reacted.alite));

/* ---------- What follows from the controls ---------- */
export const FOOT = 0.3048;
const TON = 907.18474;
const HP = 745.7;
const metres = Array.from({ length: KILN.length }, (_, i) => insideRadius(i + 0.5));
const bore = (2 * metres.reduce((a, r) => a + r, 0)) / KILN.length;
/** Square metres of the bore, on average. */
const AREA = (Math.PI * metres.reduce((a, r) => a + r * r, 0)) / KILN.length;
/** Loose, as KILN_MASS counts the bed, kg/m³. */
const LOOSE = 1400;
/** Minutes from the feed end to the outlet: Sullivan, Maier and Ralston, US Bureau of Mines Technical Paper 384 (1927). */
export const minutes = (rpm: number) => (1.77 * Math.sqrt((KILN.repose * 180) / Math.PI) * KILN.length) / (((TILT * 180) / Math.PI) * bore * rpm);
const bed = (fill: number) => (fill / 100) * AREA * KILN.length * LOOSE;
/** Tonnes of clinker a day. */
export const output = (s: Pick<State, "rpm" | "fill">) => ((bed(s.fill) / 1000 / minutes(s.rpm)) * 1440);
/** Watts to hold the bed up the rising side while it turns: its weight, times how far out its middle hangs. */
const lifting = (s: State, lean: number) => {
  const half = bedHalfAngle(s.fill / 100);
  const middle = (4 * (bore / 2) * Math.sin(half) ** 3) / (3 * (2 * half - Math.sin(2 * half)));
  return ((bed(s.fill) * 9.80665 * middle * Math.sin(lean) * s.rpm * Math.PI) / 30);
};
/** Share of its full pace at which the cooler's grate runs, to keep its layer as deep as it is. */
export const pace = (s: Pick<State, "rpm" | "fill">) => output(s) / KILN.tonnesPerDay;
/** Minutes that the clinker rides on the grate. */
const cooling = (s: State) => (COOLER.to - COOLER.inlet) / (LAYER_SPEED * pace(s)) / 60;

const F = (c: number) => (c * 9) / 5 + 32;
const deg = (c: number | undefined) => (c === undefined ? undefined : `${fmt(Math.round(F(c)))} °F`);
const tons = (t: number) => (t * 1000) / TON;
const HOT = 3600;

/** Gas, bed and shell along the kiln, the feed end on the left as in the scene. */
function profile(at: number) {
  const x: [number, number] = [FEET, 0];
  const y: [number, number] = [0, HOT];
  const line = (of: (share: number) => number) => trace(Array.from({ length: 61 }, (_, i): [number, number] => [(FEET * i) / 60, F(of(i / 60))]), x, y);
  const shell = measured.map((z) => trace([[z.from * FEET, F(z.celsius)], [z.to * FEET, F(z.celsius)]], x, y)).join("");
  return `${chart({
    x,
    y,
    xs: [[200, "200 ft"], [100, "100"], [0, "0"]],
    ys: [[0, "0"], [1000, "1,000"], [2000, "2,000"], [3000, "3,000"]],
    marks: `<path class="gas" d="${line(gasC)}"/><path class="bed" d="${line(bedC)}"/><path class="shell" d="${shell}"/>`,
    over: `<s style="left:${(((FEET - at) / FEET) * 100).toFixed(2)}%"></s>`,
    cls: "burn",
  })}<ul class="lines" aria-hidden="true"><li class="gas">Gas</li><li class="bed">Bed</li><li class="shell">Shell, °F</li></ul>`;
}

const speed = (v: number, unit: string, digits = 0) => `${fmt(v, digits)} ${unit}`;

export default machine<State, Now>({
  state: { view: "line", rpm: 3.6, fill: 6, at: 26, scan: false },
  show: { rpm: (v) => `${v.toFixed(1)} rpm`, fill: (v) => `${v}% full`, at: (v) => `${v} ft from the outlet` },
  say(s) {
    const made = fmt(Math.round(tons(output(s)) / 10) * 10);
    if (s.view === "line") return `<b>${made} tons of clinker a day.</b> Raw meal drops through the tower, burns in the kiln and cools on the grate. Grind the clinker with gypsum and it is cement.`;
    if (s.view === "nodules") return `<b>Every nodule gets its turn under the flame.</b> The shell carries the bed up the far side, and the nodules tumble back down its face.`;
    if (s.view === "drive") return `<b>One motor turns the whole kiln.</b> A 21-tooth pinion drives the 172-tooth girth gear, and three steel tyres carry the weight on rollers.`;
    if (s.view === "cooler") return `<b>From ${deg(bedC(0))} to warm in ${cooling(s) < 100 ? `${fmt(cooling(s))} minutes` : `${fmt(cooling(s) / 60, 1)} hours`}.</b> Every second row of the grate pushes the clinker on, and fans blow air up through it. That air goes back into the kiln hot.`;
    const share = s.at / FEET;
    const done = alite(share);
    const [here, there] =
      share < 0.04
        ? ["At the outlet", "The clinker is done and drops into the cooler."]
        : done > 0.5
          ? ["In the burning zone", "This is where alite forms, the mineral that gives concrete its early strength."]
          : done > 0.02
            ? ["Coming into the fire", "Lime and belite start to join into alite, and the powder balls up into nodules."]
            : ["On the way down", "The meal is still a powder. It lost most of its CO₂ in the tower, and now it heats up."];
    return `<b>${here}, the bed is at ${deg(bedC(share))}.</b> ${there}`;
  },
  view(s, now) {
    const lean = now?.lean ?? KILN.repose;
    const made = tons(output(s));
    const rated = tons(KILN.tonnesPerDay);
    const time = `${fmt(minutes(s.rpm))} min`;
    const hp = lifting(s, lean) / HP;
    const motor = (KILN.motorKW * 1000) / HP;
    const share = s.at / FEET;
    const leans = `${fmt((lean * 180) / Math.PI)}°`;
    if (s.view === "fire") {
      const shell = shellC(share);
      return `${headline(fmt(Math.round(F(bedC(share)))), `°F in the bed,<br>${s.at} ft from the outlet`)}${profile(s.at)}${gauges([
        { name: "Flame and gas", value: deg(gasC(share)), at: F(gasC(share)) / HOT },
        { name: "Steel shell, measured", value: shell === undefined ? "not read here" : deg(shell), at: shell === undefined ? undefined : F(shell) / HOT },
        { name: "Alite formed", value: `${fmt(alite(share) * 100)}%`, at: alite(share) },
      ])}`;
    }
    if (s.view === "nodules")
      return `${now ? headline(fmt(now.nodules), "nodules in a slice of the bed,<br>each one worked out live") : headline(leans, "is how steep the bed lies<br>as it rolls")}${gauges([
        ...(now ? [{ name: "The bed leans", value: leans, at: lean / (Math.PI / 3), marks: [KILN.repose / (Math.PI / 3)] }] : []),
        ...(now && now.pace < 0.9 ? [{ name: "Slow motion", value: `${now.pace.toFixed(1)}×`, at: now.pace }] : []),
      ])}${facts([["In the kiln", time], ["Bed", `${fmt(tons(bed(s.fill) / 1000))} tons`]])}`;
    if (s.view === "drive")
      return `${headline(fmt(hp), `hp to lift the bed<br>at ${s.rpm.toFixed(1)} rpm`)}${gauges([
        { name: "Main motor", value: `${fmt(motor)} hp`, at: hp / motor },
        { name: "Motor", value: speed(s.rpm * RATIO.motor, "rpm") },
        { name: "Pinion", value: speed(-s.rpm * RATIO.pinion, "rpm", 1) },
        { name: "Rollers", value: speed(-s.rpm * RATIO.roller, "rpm", 1) },
        { name: "Tyre slips on the shell", value: `${(CREEP / 0.0254).toFixed(1)} in a turn` },
      ])}`;
    if (s.view === "cooler") {
      const layer = LAYER_SPEED * pace(s);
      return `${headline((COOLER.strokesPerMinute * pace(s)).toFixed(1), "strokes a minute,<br>5 inches each")}${gauges([
        { name: "Clinker moves", value: `${fmt((layer * 60) / FOOT, 1)} ft/min` },
        { name: "On the grate for", value: cooling(s) < 100 ? `${fmt(cooling(s))} min` : `${fmt(cooling(s) / 60, 1)} h` },
        { name: "Layer", value: `${fmt(COOLER.bed / 0.0254)} in deep` },
        { name: "Grate", value: `${fmt(COOLER_AREA / FOOT ** 2)} sq ft` },
        { name: "First fan blows at", value: `${fmt(COOLER.mbar[0] * 0.401463)} in of water` },
      ])}`;
    }
    return `${headline(fmt(Math.round(made / 10) * 10), "tons of clinker a day")}${gauges([
      { name: "Of what it is built for", value: `${fmt((made / rated) * 100)}%`, at: made / rated / 1.5, marks: [1 / 1.5], bad: made > rated * 1.1 },
      { name: "Time in the kiln", value: time, at: minutes(s.rpm) / 60 },
      { name: "Power to lift the bed", value: `${fmt(hp)} hp`, at: hp / motor },
    ])}${facts([["Kiln", `${fmt(KILN.bore / FOOT)} × ${FEET} ft`], ["Tower", `${fmt(TOWER.floors.at(-1)! / FOOT)} ft`]])}`;
  },
});
