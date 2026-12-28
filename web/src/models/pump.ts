/**
 * A truck-mounted concrete pump with a four-section boom, 38 to 39 m class, on a North American conventional truck with
 * one steering axle, a lifting axle and a drive tandem.
 *
 * It follows the published sheet of the Putzmeister America 39Z-Meter (CT 4800 US): 38.3 m up, 33.6 m out, sections of
 * 9.70, 8.10, 8.20 and 8.30 m that open 90, 180, 245 and 230 degrees, 365 degrees of slew, 9.0 m to unfold, 125 mm line,
 * outriggers spread 6.0 m in front and 8.1 m behind, 210 kN on a jack, 3.90 m high and 2.50 m wide on the road; and its
 * .16H cell: two 230 mm cylinders of 2,100 mm stroke driven by 140 mm oil cylinders, 160 m³ an hour at 31 strokes a
 * minute, 85 bar on the concrete, hopper lip at 1.32 m.
 *   https://ucarecdn.com/8599b51b-52ad-4bb8-a417-8d89bcd24a7f/CCIndustrialPumpSpecs39ZMeter.pdf
 * That sheet shows a three-axle cab-over. The four-axle conventional truck under this one is a configuration published
 * for the same class of boom:
 *   https://www.conconow.com/services/concrete-pumping/pumps-belts/concos-schwing-38sx-pump-specifications/
 * and its cab is the one in cab.ts. The layout of the rear deck follows
 *   https://assets-cdn.liebherr.com/versions/a4d36a3d-0eee-4b66-8194-5ac30fdc993c/original
 * Plate thicknesses, the pins of the levers and cylinders, the slewing gears, the S-tube and all masses but the total are
 * not published. They are estimates by ordinary practice, checked against the loads they carry.
 *
 * Metres, kilograms, seconds, radians. y is up, +z the front of the truck, +x its left. The slewing axis stands over the
 * origin and the ground is y = 0. The boom folds back over the truck; `slew` turns it from there, positive to its left.
 */
import * as THREE from "three";
import { lenses, paint, v3, type V3 } from "./kit";
import { makeBoom, type Paints } from "./pump-arms";
import { BOOM, boomShape, toSlopes, within, type BoomAngles } from "./pump-boom";
import { makeCell, rearLamps } from "./pump-kit";
import { FULL, LIGHT } from "./pump-parts";
import { CELL } from "./pump-size";
import { OUTRIGGERS, makeTruck } from "./pump-truck";
import { atOnce } from "./slowly";
import { HOSE, makeStanding } from "./standing";
import { shadeUnder } from "./under";

export { BOOM, BOOM_CYLINDERS, BOOM_MASS, FOOT, LIFT_MASS, LINE_MASS, LINKAGES, SECTIONS, STROKES, TURRET_MASS, boomShape, cylinderArm, cylinderLength, jointAngle, jointRate, links, raised, toSlopes, within } from "./pump-boom";
export type { BoomAngles } from "./pump-boom";
export { CELL, CELL_MASS, STROKE } from "./pump-size";
export { OUTRIGGERS, SLEW, TRUCK } from "./pump-truck";

const deg = Math.PI / 180;
const TAU = Math.PI * 2;

/** Masses in travel order, kg. The published three-axle unit weighs 25,581; the lifting axle and longer frame add to it. */
export const MASS = {
  total: 26500,
  /** Truck, pedestal, deck, pump and tanks, without boom, lift cylinders, turret or outriggers. */
  base: 16510,
  /** Each front beam with its jack, and each rear leg with its jack. */
  frontBeam: 390,
  rearLeg: 840,
} as const;

/** Rates the hydraulics allow at full flow: slewing, each boom joint, jacks, front beams and rear legs, per second. */
export const RATES = {
  slew: (365 * deg) / 70,
  joints: [(92 * deg) / 60, (180 * deg) / 50, (245 * deg) / 60, (230 * deg) / 45],
  jack: 0.06,
  front: 0.22,
  rear: 5 * deg,
} as const;

export interface PumpPose {
  /** Elevation of section 1, then the angle each joint has opened from folded flat (0) to in line (180°). */
  boom: BoomAngles;
  slew: number;
  /** Metres each front beam stands out, 0 to OUTRIGGERS.front.reach, left then right. */
  front: readonly [number, number];
  /** Swing of each rear leg, 0 to OUTRIGGERS.rear.swing. */
  rear: readonly [number, number];
  /** Travel of the jacks, metres: front left, front right, rear left, rear right. The truck rises when all four bear. */
  jacks: readonly [number, number, number, number];
  /** Left ram: 0 at the hopper, 1 drawn back. The right one is always opposite. */
  stroke: number;
  /** Swing of the S-tube, ±CELL.swing. Positive joins the left cylinder to the line. */
  sTube: number;
  agitator: number;
  /** Splash guard: 0 folded on the grate, 1 up. */
  guard: number;
  /** Concrete in the hopper, 0 to 1. */
  fill: number;
  /** Mean steer angle, positive to the left. */
  steer: number;
  /** Metres rolled forward. The group itself is not moved. */
  distance: number;
  /** Turn of the shaft from the gearbox to the split box while it drives the pumps. */
  pto: number;
  /** Lifting axle: 0 down, 1 up. */
  pusher: number;
  /** Someone in the driver's seat. The boom is worked from outside, with a radio remote. */
  driver: boolean;
  /** The end hose on its hook under section 4, as it travels. */
  hooked: boolean;
  /** Lean of the hanging hose: out along the boom, and to its left. */
  swing: readonly [out: number, left: number];
  /** Where the hose passes through someone's hands, in the group's frame, at most 2.7 m from the last elbow. The rest hangs below. */
  held: V3 | null;
  lights: boolean;
}
const STOWED: PumpPose = {
  boom: BOOM.stowed, slew: 0, front: [0, 0], rear: [0, 0], jacks: [0, 0, 0, 0], stroke: 0.5, sTube: CELL.swing, agitator: 0,
  guard: 0, fill: 0, steer: 0, distance: 0, pto: 0, pusher: 0, driver: true, hooked: true, swing: [0, 0], held: null, lights: false,
};
const { front, rear } = OUTRIGGERS;
/** Set up and pumping: legs spread, wheels just off the ground, boom arched over to the left. */
export const WORKING: PumpPose = {
  ...STOWED, boom: toSlopes([76 * deg, 14 * deg, -22 * deg, -78 * deg]), slew: 118 * deg, front: [front.reach, front.reach], rear: [rear.swing, rear.swing],
  jacks: [0.26, 0.26, 0.26, 0.26], guard: 1, fill: 0.62, pusher: 1, driver: false, hooked: false,
};

export interface PumpOptions {
  detail?: "full" | "light";
  /** Leaves off one side of the hopper and saws open a delivery cylinder and the S-tube. */
  open?: boolean;
  cab?: string;
  boom?: string;
  frame?: string;
  /** Starting pose. */
  pose?: Partial<PumpPose>;
}
export interface Pump {
  group: THREE.Group;
  set(pose: Partial<PumpPose>): void;
  /** Where things are after the last `set`, in the group's frame. */
  where: {
    /** Pins of the boom, nearest first, and its tip. */
    pins: V3[];
    /** Middle line of the end hose, from the tip down. The last point is where the concrete leaves. */
    hose: V3[];
    /** Middle of each jack, on the ground. */
    feet: V3[];
    /** How far the truck stands off its springs. */
    rise: number;
  };
}

export const makePump = (options?: PumpOptions): Pump => atOnce(pumpInSteps(options));
/** The same in short steps, for `slowly`. */
export function* pumpInSteps(options: PumpOptions = {}): Generator<void, Pump> {
  const d = options.detail === "light" ? LIGHT : FULL;
  const p: Paints & { cab: THREE.Material } = {
    cab: paint(options.cab ?? "#eceae4", { rough: 0.35, coat: 1, mudAmount: 1.75 }),
    boom: paint(options.boom ?? "#b8281c", { rough: 0.4, coat: 0.7 }),
    frame: paint(options.frame ?? "#3c4146", { rough: 0.5, coat: 0.35 }),
    pipe: paint("#e6e6e0", { rough: 0.4 }),
    red: paint("#b3201a"),
  };
  const lens = lenses();
  const group = new THREE.Group();
  const open = options.open ?? false;
  const truck = yield* makeTruck(p, d, lens, rearLamps(d, lens, open), open);
  yield;
  const cell = yield* makeCell(p, d, open);
  yield;
  const boom = yield* makeBoom(p, d, lens);
  truck.body.add(cell.group, boom.plane);
  group.add(truck.ground, truck.body);
  truck.ground.add(shadeUnder("pump"));
  const pose: PumpPose = { ...STOWED };
  const where: Pump["where"] = { pins: [], hose: [], feet: [], rise: 0 };
  const inverse = new THREE.Matrix4();

  const set = (change: Partial<PumpPose>) => {
    Object.assign(pose, change);
    lens.set(pose.lights);
    const { rise, feet } = truck.set(pose);
    cell.set(pose);
    // The boom's own x points backwards over the truck when it is stowed.
    boom.plane.rotation.y = Math.PI / 2 + pose.slew;
    boom.plane.updateMatrix();
    const place = new THREE.Matrix4().makeTranslation(0, rise, 0).multiply(boom.plane.matrix);
    const to = pose.held?.clone().applyMatrix4(inverse.copy(place).invert());
    const line = boom.set(within(pose.boom), { hooked: pose.hooked, swing: pose.swing, to, floor: -rise });
    where.pins = boomShape(within(pose.boom)).pins.map(([r, y]) => v3(r, y, 0).applyMatrix4(place));
    where.hose = line.map((q) => q.clone().applyMatrix4(place));
    where.feet = feet;
    where.rise = rise;
  };
  yield;
  set(options.pose ?? {});
  return { group, set, where };
}

/**
 * Rams and S-tube after `turns` of the pump, a turn being one stroke of each cylinder. The S-tube snaps across in the
 * first tenth of a stroke, while both rams stand still, and the full cylinder then pushes.
 */
export function pumping(turns: number): Pick<PumpPose, "stroke" | "sTube" | "agitator"> {
  const half = (((turns % 1) + 1) % 1) * 2;
  const left = half < 1;
  const t = half % 1;
  const ease = (x: number) => x * x * (3 - 2 * x);
  const across = ease(Math.min(1, t / 0.1));
  // Ram speed is steady but for a short rise and fall at either end.
  const u = Math.max(0, (t - 0.1) / 0.9);
  const k = 0.08;
  const push = u < k ? (u * u) / (2 * k) : u > 1 - k ? 1 - k - ((1 - u) * (1 - u)) / (2 * k) : u - k / 2;
  const travel = push / (1 - k);
  const swing = CELL.swing * (left ? 2 * across - 1 : 1 - 2 * across);
  return { stroke: left ? 1 - travel : travel, sTube: swing, agitator: turns * TAU * 1.6 };
}

/* ---------- For the studio ---------- */

const mix = (a: number, b: number, t: number) => a + (b - a) * Math.min(1, Math.max(0, t));
const smooth = (t: number) => {
  const x = Math.min(1, Math.max(0, t));
  return x * x * (3 - 2 * x);
};
/** Setting up, one movement after another: legs out, jacks down, section 1 up, then the rest unfold. */
function unfolding(t: number): Partial<PumpPose> {
  const step = (from: number, long: number) => smooth((t - from) / long);
  const [out, down] = [step(0, 10), 0.26 * step(10, 6)];
  const q = WORKING.boom;
  return {
    front: [out * front.reach, out * front.reach], rear: [out * rear.swing, out * rear.swing], jacks: [down, down, down, down], pusher: step(8, 3), driver: false,
    boom: [mix(BOOM.stowed[0], q[0], step(17, 22)), mix(BOOM.stowed[1], q[1], step(36, 22)), mix(BOOM.stowed[2], q[2], step(50, 22)), mix(BOOM.stowed[3], q[3], step(62, 20))],
    slew: WORKING.slew * step(48, 30), hooked: t < 60, guard: step(12, 3),
  };
}
/** Whoever works the boom from a radio remote, and whoever guides the hose. */
function crew(pump: Pump, detail: "full" | "light") {
  const end = pump.where.hose.at(-1)!;
  const hand = makeStanding({ pose: "hose", vest: "#f2561d", helmet: "#e8b21d", rubberBoots: true, detail });
  hand.group.position.set(end.x - HOSE[0], 0, end.z - HOSE[2]);
  const operator = makeStanding({ pose: "remote", tool: "remote", detail });
  operator.group.position.set(end.x + 3.2, 0, end.z - 1.6);
  operator.group.rotation.y = -0.9;
  pump.group.add(hand.group, operator.group);
  pump.set({ held: v3(...HOSE).add(hand.group.position) });
}
/** `option` holds any of: stowed, unfold, drive, straight, flat, crew, open, light, night. */
export function exhibit(option: string) {
  const has = (word: string) => option.includes(word);
  const pump = makePump({ detail: has("light") ? "light" : "full", open: has("open"), pose: has("stowed") || has("drive") || has("unfold") ? STOWED : WORKING });
  if (has("night")) pump.set({ lights: true });
  if (has("straight")) pump.set({ boom: toSlopes([89 * deg, 89 * deg, 89 * deg, 89 * deg]) });
  if (has("flat")) pump.set({ boom: toSlopes([0, 0, 0, 0]) });
  if (has("crew")) crew(pump, has("light") ? "light" : "full");
  const still = has("stowed") || has("straight") || has("flat") || has("crew");
  return {
    object: pump.group,
    reach: has("stowed") || has("drive") || has("open") ? 9 : 26,
    at(t: number) {
      if (has("unfold")) return pump.set(unfolding(t));
      if (has("drive")) return pump.set({ distance: 3 * t, steer: 0.45 * Math.sin(t * 0.5) });
      const run = pumping((t * 16) / 60 / 2);
      if (still) return has("stowed") ? undefined : pump.set(run);
      const q = WORKING.boom;
      const sway = Math.sin(t * 0.1);
      pump.set({ ...run, pto: t * 60, slew: WORKING.slew + 6 * deg * Math.sin(t * 0.13), boom: [q[0], q[1] + 4 * deg * sway, q[2] + 5 * deg * sway, q[3] - 6 * deg * sway], swing: [0.03 * Math.sin(t * 1.6), 0.02 * Math.sin(t * 1.3)] });
    },
  };
}
