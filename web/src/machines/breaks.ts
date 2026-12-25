/**
 * The test lab: a slump test, and cylinders broken in a press. The load, the stress and the shortening are formula work,
 * done here and in the stage. Whether the tests are accepted, and the average a plant has to aim for, is `fconc`'s answer.
 */
import { fmt } from "../figures/lib";
import { facts, gauges, headline, machine } from "./lib";

export type View = "press" | "slump" | "curing" | "room";
export interface State {
  view: View;
  /** Inches. */
  slump: number;
  /** Specified strength, average strength, and how far one test usually lies from the average, psi. */
  fc: number;
  mean: number;
  scatter: number;
  /** Flips when the reader asks for the next set, or for the cone to be lifted again. */
  again: boolean;
}
/** One strength test: the average of three cylinders, and what the engine says of it. */
export interface Test {
  /** Its running number. */
  id: number;
  psi: number;
  /** Not too far under the specified strength by itself, and in the average of three that ends with it. */
  single?: boolean;
  average?: boolean;
}
/** What the stage reports. */
export interface Now {
  /** On the cylinder in the press: which of three, its stress, psi, and whether it has broken. */
  cylinder: number;
  psi: number;
  broken: boolean;
  /** Its strength, psi, which its stiffness comes from. */
  strength: number;
  /** What this test's cylinders have broken at so far. */
  breaks: number[];
  /** The last ten tests. */
  tests: Test[];
  /** The average strength ACI 318 asks for with this scatter. */
  target?: number;
  /** Slump as it stands, inches, and what to say beside a recorded run. */
  slump: number;
  recorded?: string;
}

/* ---------- Numbers of the tests ---------- */
/** A 4 by 8 in cylinder: its length, in, and the area the load presses on, square inches. */
export const HIGH = 8;
export const AREA = Math.PI * 4;
/** ASTM C39 raises the stress by 35 psi a second. The page's clock runs this many times as fast. */
export const RATE = 35;
export const FASTER = 15;
/** Scatter between cylinders of one test. NRMCA's CIP 35 gives 2 to 3 percent. */
export const WITHIN = 0.025;
/** ACI 318: stiffness from strength, psi. */
export const stiffness = (strength: number) => 57_000 * Math.sqrt(strength);
/** ACI 318: the lowest one test may be. */
export const floor = (fc: number) => (fc > 5000 ? 0.9 * fc : fc - 500);

const psi = (v: number) => `${fmt(v)} psi`;
/** Lowest and highest strength in the chart of tests. */
const chart = (fc: number, v: number) => Math.min(1, Math.max(0, (v - fc * 0.6) / fc));

/** The chart of the last tests. Its empty frame stands from the start, so that the page below stays where it is. */
function tests(s: State, now: Pick<Now, "tests"> = { tests: [] }): string {
  const line = (name: string, v: number, text: string) => `<s class="${name}" style="--f:${chart(s.fc, v).toFixed(3)}"><i>${text}</i></s>`;
  const dots = now.tests.map((t) => `<li${t.single === false || t.average === false ? ' class="no"' : ""} style="--f:${chart(s.fc, t.psi).toFixed(3)}"></li>`).join("");
  const low = now.tests.filter((t) => t.single === false).length;
  const trend = now.tests.filter((t) => t.average === false).length;
  const known = now.tests.length > 0 && now.tests.every((t) => t.single !== undefined);
  // The engine's own names for the two findings.
  const found = [low ? `${low} individual test deficienc${low > 1 ? "ies" : "y"}` : "", trend ? `${trend} strength trend nonconformance${trend > 1 ? "s" : ""}` : ""].filter(Boolean).join(", ");
  return `<div class="tests"><p>Last ten tests</p><ol aria-hidden="true">${line("spec", s.fc, fmt(s.fc))}${line("low", floor(s.fc), fmt(floor(s.fc)))}${dots}</ol><p class="${found ? "no" : "yes"}">${known ? found || "Both ACI 318 rules met" : "–"}</p></div>`;
}

export default machine<State, Now>({
  live: "Live engine",
  state: { view: "press", slump: 4, fc: 4000, mean: 4700, scatter: 500, again: false },
  show: { fc: psi, mean: psi, scatter: psi },
  say(s) {
    if (s.view === "slump")
      return s.slump <= 4
        ? `<b>A 4-inch slump holds its shape.</b> The cone comes off, the concrete settles, and the ruler reads how far.`
        : s.slump <= 6
          ? `<b>A 6-inch slump settles to half its height.</b> The same cone, filled in three layers with 25 strokes each.`
          : `<b>An 8-inch slump runs out across the plate.</b> Past nine inches this test stops telling mixes apart.`;
    if (s.view === "curing") return `<b>Twenty-eight days at 73 °F.</b> In limewater or on moist shelves, every cylinder gets the same start, so a low break is about the concrete.`;
    if (s.view === "room") return `<b>Two tests decide whether a load is accepted.</b> Slump when the truck pulls in, strength when the cylinders are 28 days old.`;
    const over = s.mean - s.fc;
    return over <= 0
      ? `<b>This mix averages no more than its specified strength.</b> About half of its tests will land under the line.`
      : `<b>${fmt(over)} psi of margin over ${fmt(s.fc)}.</b> Tests scatter by ${fmt(s.scatter)} psi, and ACI 318 judges each one and every average of three.`;
  },
  view(s, now) {
    // C143 has the slump read to the nearest quarter inch.
    const read = now && Math.round(now.slump * 4) / 4;
    if (s.view === "slump")
      return `${headline(read === undefined ? undefined : fmt(read, 2), "inches of slump")}${gauges([{ name: "Height left of 12 in", value: read === undefined ? undefined : `${fmt(12 - read, 2)} in`, at: now && 1 - now.slump / 12 }])}${facts([["Mould", "8 in, 4 in, 12 in high"], ["Lifted off in", "3 to 7 s"], ["Read to", "¼ in"]])}${now?.recorded ? `<p class="record">${now.recorded}</p>` : ""}`;
    if (s.view === "curing") return `${headline("73 °F", "in the tank, day and night")}${facts([["Age at the test", "28 days"], ["Cylinder", "4 by 8 in"], ["Cylinders a test", "3"]])}`;
    const short = now && (now.psi / stiffness(now.strength)) * HIGH;
    return `${headline(now && fmt(Math.round(now.psi / 10) * 10), now?.broken ? "psi when it broke" : "psi on the cylinder", now?.broken && now.psi < s.fc ? "no" : "")}${gauges([
      { name: "Load", value: now && `${fmt(Math.round((now.psi * AREA) / 10) * 10)} lb`, at: now && now.psi / (s.fc * 1.6) },
      { name: "Of the specified strength", value: now && `${fmt((now.psi / s.fc) * 100)}%`, at: now && now.psi / (s.fc * 1.6), marks: [1 / 1.6] },
      { name: "Height lost", value: short === undefined ? undefined : `${fmt(short, 4)} in`, at: short && short / 0.016 },
    ])}${facts([["This test", now && (now.breaks.map((v) => fmt(v)).join(" · ") || "–")], ["Average to aim for", now?.target ? `${fmt(now.target)} psi` : undefined]])}${tests(s, now)}`;
  },
});
