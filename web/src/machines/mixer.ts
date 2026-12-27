/**
 * An 11-yard concrete mixer. The drum's torque, oil pressure and lean, and the truck on its springs, come from the physics.
 * What this file works out itself is arithmetic on them: power, gear speeds from the teeth, and the weights at rest.
 */
import { fmt } from "../figures/lib";
import { DRIVE, MASS, MIXER } from "../models/mixer-size";
import { facts, gauges, headline, machine, type Gauge } from "./lib";

export type View = "work" | "drum" | "gears" | "road";
export interface State {
  view: View;
  yards: number;
  /** Inches. */
  slump: number;
  /** Drum speed the driver asks for. */
  rpm: number;
  /** Gearbox and drum drawn this many times slower than they turn. */
  slow: boolean;
  mph: number;
  surface: Surface;
  /** Inches. */
  bump: number;
  /** Flips with every bump the reader sends. */
  thrown: boolean;
  /** The third axle, down on the road. */
  third: boolean;
}
/** What the stage reports. */
export interface Now {
  /** N·m, Pa and rad/s at the drum. */
  torque: number;
  pressure: number;
  speed: number;
  /** Turns since this load was put in. */
  turns: number;
  /** How fast it goes at this moment. A loaded truck takes its time to get to the speed asked for. */
  mph: number;
  /** Load on the road of the steer axle, the third axle and the tandem, N: this moment, and the mean of some seconds. */
  axles: Axles;
  usual: Axles;
  /** The hardest the tandem has pressed in the last few seconds, N. */
  peak: number;
}
type Axles = [steer: number, third: number, tandem: number];

/* ---------- Roads ---------- */
export type Surface = "highway" | "county" | "gravel";
/** ISO 8608: the middle of classes A, B to C and D, in 1e-6 m³ at 0.1 cycles a metre. */
export const ROUGH: Record<Surface, number> = { highway: 16, county: 128, gravel: 1024 };
/** The drum turns slowly on the way: 2 to 4 rpm, says ACI. */
export const AGITATING = 3;
export const SLOWER = 20;

/* ---------- Units ---------- */
const LB = 4.4482216;
const KG_LB = 2.20462262;
export const YARD3 = 0.764554858;
export const INCH = 0.0254;
export const MPH = 0.44704;
const HP = 745.7;
const FT = 0.3048;
const PSI = 6894.757;
const LBFT = 1.3558179;
export const DENSITY = 2350;
/** What the gearbox is built for, N·m, and where the pump's relief valves open, Pa. */
const RATED = 62_000;
const RELIEF = 42e6;

/* ---------- Weights at rest ---------- */
export const load = (yards: number) => yards * YARD3 * DENSITY;
const TANDEM = (MIXER.driveZ[0] + MIXER.driveZ[1]) / 2;
/** The empty truck's weight times where it lies, from the three blocks and the axles of truck.rs, and the middle of a load. */
const EMPTY = { moment: -8943, loadZ: -1.52, third: 6000 };
/** The third axle's air bags hold it at 6,000 kg, and the others share the rest. In newtons. */
export function standing(yards: number, third: boolean): Axles {
  const w = MASS.empty + load(yards);
  const held = third ? EMPTY.third : 0;
  const steer = (EMPTY.moment + load(yards) * EMPTY.loadZ - w * TANDEM - held * (MIXER.pusherZ - TANDEM)) / (MIXER.steerZ - TANDEM);
  return [steer, held, w - held - steer].map((kg) => kg * 9.80665) as Axles;
}
/** Federal limits on the Interstates, 23 U.S.C. 127, in pounds. The formula's for all four axles, 21 ft from first to last. */
const SPAN = Math.round((MIXER.steerZ - MIXER.driveZ[1]) / FT);
const formula = (feet: number, axles: number) => Math.round(((500 * ((feet * axles) / (axles - 1) + 12 * axles + 36)) / 500)) * 500;
const LIMIT = { axle: 20_000, tandem: 34_000, all: (third: boolean) => formula(SPAN, third ? 4 : 3) };

/* ---------- The gearbox ---------- */
/** Speed of the motor, then of each stage's carrier, for one turn of the drum. */
export const SPEEDS = DRIVE.stages.reduceRight<number[]>((all, [sun, , ring]) => [all[0]! * (1 + ring / sun), ...all], [1]);

export const pounds = (n: number) => `${fmt(Math.round(n / LB / 100) * 100)} lb`;
const inches = (v: number) => `${v} in`;
const share = (list: string[]) => (list.length > 1 ? `${list.slice(0, -1).join(", ")} and ${list.at(-1)}` : list[0]);

export default machine<State, Now>({
  state: { view: "work", yards: 10, slump: 4, rpm: 12, slow: true, mph: 35, surface: "county", bump: 2, thrown: false, third: true },
  show: {
    yards: (v) => `${v} cu yd`,
    slump: inches,
    rpm: (v) => `${v} rpm${v <= 6 ? ", agitating" : v >= 12 ? ", mixing" : ""}`,
    mph: (v) => `${v} mph`,
    bump: inches,
  },
  say(s) {
    if (s.view === "drum")
      return s.slump <= 3
        ? `<b>A ${s.slump}-inch slump climbs high.</b> The rising wall and the fins carry the stiff concrete up, and it breaks back over itself.`
        : s.slump >= 6
          ? `<b>${s.slump === 8 ? "An" : "A"} ${s.slump}-inch slump lies low.</b> The fins push through it, and it runs back almost as fast as they lift it.`
          : `<b>Every turn folds the load twice.</b> Two fins lift the concrete up one side, and it slides back down over what follows.`;
    if (s.view === "gears") return `<b>${fmt(SPEEDS[0]!)} turns of the motor for one of the drum.</b> Three sets of planets, one behind the other, trade speed for torque.`;
    if (s.view === "road") {
      const [steer, , tandem] = standing(s.yards, s.third).map((n) => n / LB) as Axles;
      const gross = (MASS.empty + load(s.yards)) * KG_LB;
      const over = [
        ...(steer > LIMIT.axle ? ["the steer axle"] : []),
        ...(tandem > LIMIT.tandem ? ["the tandem"] : []),
        ...(gross > LIMIT.all(s.third) ? ["the bridge formula"] : []),
      ];
      return over.length
        ? `<b>${s.yards} yards goes over on ${share(over)}.</b> Interstates hold to the federal limits; many states allow a mixer more on their own roads.`
        : `<b>${s.yards} yards rides inside every federal limit.</b> Send a bump under it and watch the axles.`;
    }
    return `<b>${s.yards} yards aboard, ${s.rpm >= 12 ? "mixing" : "turning"} at ${s.rpm} rpm.</b> The drum keeps turning from the plant to the pour, so ${fmt(Math.round((load(s.yards) * KG_LB) / 1000))},000 lb of concrete stays mixed on the way.`;
  },
  view(s, now) {
    const torque: Gauge = { name: "Drum torque", value: now && `${fmt(Math.round(now.torque / LBFT / 100) * 100)} lb·ft`, at: now && now.torque / RATED / 1.1, marks: [1 / 1.1] };
    const oil: Gauge = { name: "Oil pressure", value: now && `${fmt(Math.round(now.pressure / PSI / 10) * 10)} psi`, at: now && now.pressure / RELIEF / 1.1, marks: [1 / 1.1] };
    const hp = now && (now.torque * now.speed) / HP;
    const turns: Gauge = { name: "Turns, mixed at 70 to 100", value: now && fmt(now.turns), at: now && now.turns / 120, marks: [70 / 120, 100 / 120] };
    if (s.view === "gears") {
      const drum = now ? (now.speed * 30) / Math.PI : s.rpm;
      const turning = (name: string, k: number): Gauge => ({ name, value: `${fmt(drum * k, drum * k < 100 ? 1 : 0)} rpm`, at: Math.log10(Math.max(1, drum * k)) / 3.5 });
      return `${headline(fmt(drum * SPEEDS[0]!), "rpm at the oil motor")}${gauges([turning("First carrier", SPEEDS[1]!), turning("Second carrier", SPEEDS[2]!), turning("Drum", 1), torque, oil])}`;
    }
    if (s.view === "road") {
      const still = standing(s.yards, s.third);
      const [live, mean] = [now?.axles ?? still, now?.usual ?? still];
      const all = LIMIT.all(s.third);
      const bar = (name: string, n: number, usual: number, limit: number): Gauge => ({ name, value: pounds(usual), at: n / LB / limit / 1.6, marks: [1 / 1.6], bad: usual / LB > limit * 1.005 });
      const sum = (a: Axles) => a[0] + a[1] + a[2];
      return `${headline(fmt(Math.round(sum(mean) / LB / 100) * 100), `lb on ${s.third ? "four" : "three"} axles`)}${gauges([
        bar("Steer axle", live[0], mean[0], LIMIT.axle),
        ...(s.third ? [bar("Third axle", live[1], mean[1], LIMIT.axle)] : []),
        bar("Tandem", live[2], mean[2], LIMIT.tandem),
        bar(`All, over ${SPAN} ft`, sum(live), sum(mean), all),
      ])}${facts([["Speed now", now && `${fmt(now.mph)} mph`], ["Hardest on the tandem", now && pounds(now.peak)], ["Formula allows", `${fmt(all)} lb`]])}`;
    }
    const big = hp === undefined ? headline(fmt(load(s.yards) * KG_LB, 0), "lb of concrete aboard") : headline(fmt(hp), "hp to keep it turning");
    return `${big}${gauges(s.view === "drum" ? [torque, oil, turns] : [torque, turns])}${facts([["Concrete", `${fmt(Math.round((load(s.yards) * KG_LB) / 100) * 100)} lb`], ["Truck and load", `${fmt(Math.round(((MASS.empty + load(s.yards)) * KG_LB) / 100) * 100)} lb`]])}`;
  },
});
