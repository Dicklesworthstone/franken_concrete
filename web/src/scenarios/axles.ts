/**
 * A ready-mix truck built for a booster axle, weighed wheel by wheel. The forces and turning moments of the standing truck
 * give what each axle carries; the federal limits for every axle and every group of neighbouring axles go to the engine.
 *
 * - Limits: 23 U.S.C. 127 and the table in FHWA's "Bridge Formula Weights": 20,000 lb on an axle, 34,000 lb on neighbours up to
 *   96 in apart, 80,000 lb on all, and for every longer group 500 (LN / (N - 1) + 12N + 36), to the nearest 500 lb. The
 *   table rounds an exact half down: three axles over 21 ft may carry 51,500 lb and not 52,000.
 * - Scales: one Haenni WL 101 under each wheel or pair, from its operating manual: 10,000 kg, good to 25 kg up to 2,500 kg and to 50 kg
 *   above, 17 mm high.
 *
 * Pounds and feet, as the law has them, over a truck in metres and kilograms.
 */
import { armsAt, ARM_DOWN, BOOSTER, heldBelow, levelOf, MASS, MIXER, onAxis, pressing } from "../models/mixer-size";

const KG = 2.20462262;
const FT = 0.3048;
const NEWTON = 4.4482216;
const YARD3 = 0.764554858;
const DENSITY = MASS.load / (11 * YARD3);

export interface Setting {
  /** Cubic yards in the drum. */
  yards: number;
  /** Pounds that the air bags and the cylinders have the two lifting axles carry. Less than `TOUCH` and the axle is up. */
  pusher: number;
  booster: number;
}
/** What a lowered axle weighs by itself, about: it can't carry less. */
export const TOUCH = 2000;
/** At 20,000 lb on the pusher the error of its scales would always reach over the limit. */
export const MOST = { pusher: 19_500, booster: BOOSTER.rated } as const;

export type Name = "steer" | "pusher" | "drive" | "drive2" | "booster";
export interface Axle {
  name: Name;
  /** Place along the truck, m. */
  z: number;
  pounds: number;
}
const TANDEM = (MIXER.driveZ[0] + MIXER.driveZ[1]) / 2;
/** The empty truck of truck.rs with its body (3,200 kg) moved back: weight times place, kg m. */
const BODY = -8943 - 3200 * BOOSTER.back;
/** Middle of the load along the truck, by quarter yards. */
const middles: number[] = [];
const middle = (yards: number) => (middles[Math.round(yards * 4)] ??= yards ? onAxis(heldBelow(levelOf(yards * YARD3), 120).along)[1] - BOOSTER.back : 0);

/** The two drive axles by themselves, lb. */
const OWN = 2200 * KG;

/** What each axle on the road carries, from the front. Every wheel set down stands level. */
export function weigh({ yards, pusher, booster }: Setting): Axle[] {
  const [p, b] = [pusher < TOUCH ? 0 : pusher, booster < TOUCH ? 0 : booster];
  const { mass, hinge, axleZ, up } = BOOSTER;
  const [, back] = armsAt(b ? ARM_DOWN : up).axle;
  const load = yards * YARD3 * DENSITY;
  const parts: [kg: number, z: number][] = [[mass.axle, back], [mass.arms, (hinge[1] + back) / 2], [mass.frame, hinge[1] + 0.5], [load, middle(yards)]];
  const weight = (MASS.empty + parts.reduce((sum, [kg]) => sum + kg, 0)) * KG;
  const moment = (BODY + parts.reduce((sum, [kg, z]) => sum + kg * z, 0)) * KG;
  // What the steer axle and the tandem would carry with both lifting axles just off the ground, and what these two take from them.
  const base = MIXER.steerZ - TANDEM;
  const [front, off] = [(moment - weight * TANDEM) / base, (p * (MIXER.pusherZ - TANDEM) + b * (axleZ - TANDEM)) / base];
  // Pressed harder than the load behind the cab allows, they would lift the drive axles, which keep their own weight on the road.
  const share = Math.min(1, Math.max(0, (weight - front - OWN) / (p + b - off || 1)));
  const steer = front - off * share;
  // The walking beams share what is left between the two drive axles.
  const drive = (weight - steer - (p + b) * share) / 2;
  const all: Axle[] = [
    { name: "steer", z: MIXER.steerZ, pounds: steer },
    { name: "pusher", z: MIXER.pusherZ, pounds: p * share },
    { name: "drive", z: MIXER.driveZ[0], pounds: drive },
    { name: "drive2", z: MIXER.driveZ[1], pounds: drive },
    { name: "booster", z: axleZ, pounds: b * share },
  ];
  return all.filter((a) => a.pounds > 0).map((a) => ({ ...a, pounds: Math.round(a.pounds / 10) * 10 }));
}
/** What an axle's two scales may be off by together, lb. */
export const error = (pounds: number) => Math.round(2 * (pounds / 2 > 2500 * KG ? 50 : 25) * KG);
/** Oil pressure in the booster's cylinders, psi. */
export const psi = (booster: number) => (booster < TOUCH ? 0 : pressing(booster * NEWTON) / 6894.757);

/** What the table allows `n` axles over `feet`. */
export const allowed = (n: number, feet: number) => {
  const raw = (feet * n) / (n - 1) + 12 * n + 36;
  return 500 * (raw % 1 > 0.5 ? Math.ceil(raw) : Math.floor(raw));
};
export interface Group {
  id: string;
  /** Places in the list of axles, both included. */
  from: number;
  to: number;
  feet: number;
}
/** Every axle, and every group of neighbours. Each axle is taped once, to 0.01 ft from the first: the engine finds spans that contradict each other. */
export function groups(axles: Axle[]): Group[] {
  const out: Group[] = [];
  const taped = axles.map((a) => Math.round(((axles[0]!.z - a.z) / FT) * 100));
  for (let n = 1; n <= axles.length; n++)
    for (let from = 0; from + n <= axles.length; from++) {
      const to = from + n - 1;
      out.push({ id: n === 1 ? `axle-${from + 1}` : `axles-${from + 1}-to-${to + 1}`, from, to, feet: (taped[to]! - taped[from]!) / 100 });
    }
  return out;
}
/** Neighbours no more than 96 in apart count as a tandem, whatever the formula says. */
const close = (g: Group) => g.feet <= 8;
export const limitOf = (g: Group) => (g.from === g.to ? 20_000 : close(g) ? 34_000 : allowed(g.to - g.from + 1, Math.ceil(g.feet - 0.5)));

/** The truck on its scales, as `load limits` reads it. */
export function input(s: Setting) {
  const axles = weigh(s);
  const concrete = Math.round(s.yards * YARD3 * DENSITY * KG);
  const all = axles.reduce((sum, a) => sum + a.pounds, 0);
  const pin = (id: string, edition: string) => ({ id, edition, source: id, precedence: [id] });
  const law = pin("23-usc-127", "1975-01-04");
  const seen = (value: number, uncertainty: number, evidence: string) => ({ value: String(value), uncertainty: String(uncertainty), evidence });
  const constraints = groups(axles).map((g) => {
    const mine = axles.slice(g.from, g.to + 1);
    const bridge = g.from !== g.to && !close(g);
    return {
      id: g.id,
      kind: bridge ? "Bridge" : "Axle",
      scope: { kind: "AxleGroup", first: String(g.from + 1), last: String(g.to + 1) },
      rule: law,
      limit: bridge
        ? { kind: "Bridge", spacing_ft: seen(g.feet, 0, "tape"), rounding: { tie: "HalfDown", table_edition: "fhwa-bridge-formula-weights" }, spacing_convention: { kind: "WholeFeetNearest", tie: "HalfDown" } }
        : { kind: "Fixed", value: String(limitOf(g)) },
      observation: seen(mine.reduce((sum, a) => sum + a.pounds, 0), mine.reduce((sum, a) => sum + error(a.pounds), 0), "wheel-scales"),
      permit: null,
    };
  });
  return {
    schema: "fconc.load.limits.v1",
    units: { mass: "lb", spacing: "ft", volume: "yd3" },
    context: { vehicle: "sim/bridge-mixer", route_segments: ["interstate"], at_us: "0", axle_count: String(axles.length), route_rule: law },
    gross: {
      tare: seen(all - concrete, 200, "empty-truck-ticket"),
      batches: [seen(concrete, 100, "batch-scale")],
      retained: seen(0, 0, "drum-washed"),
      fuel_water: seen(0, 0, "in-the-empty-weight"),
    },
    required_constraints: [...constraints.map((c) => c.id), "all-axles"],
    constraints: [...constraints, { id: "all-axles", kind: "Gross", scope: { kind: "Gross" }, rule: law, limit: { kind: "Fixed", value: "80000" }, observation: null, permit: null }],
  };
}

/** Quarter yards the drum holds. */
const FULL = 44;
/** The most that a setting may carry with every scale reading as high as it may, in cubic yards: the balance alone, without the engine. */
export function most(s: Omit<Setting, "yards">): number {
  const fits = (quarters: number) => {
    const axles = weigh({ ...s, yards: quarters / 4 });
    return groups(axles).every((g) => axles.slice(g.from, g.to + 1).reduce((sum, a) => sum + a.pounds + error(a.pounds), 0) <= limitOf(g));
  };
  let [lo, hi] = [0, FULL + 1];
  while (hi - lo > 1) {
    const mid = (lo + hi) >> 1;
    if (fits(mid)) lo = mid;
    else hi = mid;
  }
  return lo / 4;
}
