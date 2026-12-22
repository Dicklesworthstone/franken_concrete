/**
 * Dimensions of the preheater: one string of five cyclone stages with a twin top stage, and an in-line calciner over the
 * kiln riser, for the 5,000 t/d kiln of kiln-dims.ts.
 *
 * From the Holderbank Cement Seminar 2000, "Suspension Preheater" and "Precalcining Systems" (archive.org,
 * HolderbankCementEngineeringBook): twin top cyclones, dip tubes about half the cyclone's diameter and reaching half to two
 * thirds of the inlet's height, segmented castings for them in the hot stages, meal pipes no flatter than about 55°, splash
 * boxes in the riser just above the cyclone below, none at the kiln inlet. No source gave the sizes of a tower for this
 * kiln. They are worked out here from the gas: 1.35 Nm³ per kg of clinker leaving the calciner, 18 m/s in ducts and inlets,
 * 5 to 6 m/s up through a cyclone. One string is at the top of what is usual for this output.
 *
 * Line frame: x = 0 half way along the kiln, ground at y = 0, the kiln's feed end at x = -36, the viewer on the +z side.
 */
import { v3, type V3 } from "./kit";

export interface Stage {
  name: string;
  /** Middle of the roof. */
  at: V3;
  /** Radius of the cylinder, its height, the cone's height and the radius of the meal outlet. */
  r: number;
  cylinder: number;
  cone: number;
  apex: number;
  /** Gas inlet, width and height. */
  w: number;
  h: number;
  /** Radius of the gas outlet and of its dip tube. */
  outlet: number;
  /** Which way the gas runs as it comes in, and which side of the axis it passes. */
  heading: V3;
  side: V3;
  /** Gas leaving, °C. */
  celsius: number;
}
const [X, Z] = [v3(1, 0, 0), v3(0, 0, 1)];
const neg = (v: V3) => v.clone().negate();
const big = { cylinder: 7.1, cone: 8.7, apex: 0.62, w: 3, h: 5.9 };
/** Plan positions the stages take in turn. */
const [NEAR_KILN, BEHIND, OUT] = [-43, -53, 8.9] as const;
export const STAGES: Stage[] = [
  { name: "C5", at: v3(NEAR_KILN, 45.5, OUT), r: 4.6, ...big, outlet: 2.45, heading: Z, side: neg(X), celsius: 880 },
  { name: "C4", at: v3(BEHIND, 59.4, OUT), r: 4.6, ...big, outlet: 2.4, heading: neg(X), side: neg(Z), celsius: 790 },
  { name: "C3", at: v3(NEAR_KILN, 73, OUT), r: 4.45, ...big, outlet: 2.25, heading: X, side: neg(Z), celsius: 660 },
  { name: "C2", at: v3(BEHIND, 86, OUT), r: 4.3, ...big, outlet: 2.1, heading: neg(X), side: neg(Z), celsius: 520 },
  { name: "C1 a", at: v3(NEAR_KILN, 98.7, 1.6), r: 3.3, cylinder: 6, cone: 7.8, apex: 0.45, w: 2.1, h: 4.4, outlet: 1.42, heading: X, side: neg(Z), celsius: 330 },
  { name: "C1 b", at: v3(NEAR_KILN, 98.7, 11.2), r: 3.3, cylinder: 6, cone: 7.8, apex: 0.45, w: 2.1, h: 4.4, outlet: 1.42, heading: X, side: Z, celsius: 330 },
];
export const TOWER = {
  /** Column lines. The middle line has no inner column: the ducts pass there. */
  x: [-60.2, -48.7, -36.7],
  z: [-5.2, 4.3, 15.6],
  floors: [13, 26.5, 41.2, 55, 68.7, 81.8, 92.9],
  calciner: { x: -40.4, z: 0, r: 3.5, bottom: 22.2, top: 49.6 },
  chamber: { x: -39.2, half: 2.15, bottom: 10.6, top: 18.6 },
  /** Tertiary air duct: radius, and its line down the far side of the kiln. */
  tertiary: { r: 1.3, z: -7.6 },
  downcomer: { x: -65, z: 4.4, r: 1.95 },
  fan: { x: -73.5, y: 3.6, z: 4.4, r: 1.75, rpm: 740, kW: 2500 },
} as const;
/** Meal flaps in the order of `FLAPS`: one below each cyclone. Share of a turn they can open. */
export const FLAPS = ["C5", "C4", "C3", "C2", "C1 a", "C1 b"] as const;
export const FLAP_OPEN = 0.9;
/** One flap with its shaft, lever and weight, kg. */
export const FLAP_MASS = { plate: 62, lever: 24, weight: 78 } as const;
/** Radius of a cyclone's body at a height, 0 above and below it. */
export function radiusAt(s: Stage, y: number): number {
  const down = s.at.y - y;
  if (down < 0 || down > s.cylinder + s.cone) return 0;
  if (down < s.h + 1.1) return s.r + 0.75 * s.w;
  return down < s.cylinder ? s.r : s.r + ((s.apex - s.r) * (down - s.cylinder)) / s.cone;
}
/** The widest it gets between two heights. */
export const radiusAtAll = (s: Stage, from: number, to: number) => Math.max(radiusAt(s, from), radiusAt(s, (from + to) / 2), radiusAt(s, to));
