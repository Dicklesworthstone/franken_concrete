/**
 * The boom of the concrete pump as numbers: its pins, sections, cylinders and masses, and the closed linkages that join
 * them. No three.js in here, so that a physics engine or a worker can read the same tables.
 *
 * Published for a four-section 39 m boom (Putzmeister America CT 4800 US): sections of 9.70, 8.10, 8.20 and 8.30 m,
 * articulation of 90, 180, 245 and 230 degrees, 33.60 m of reach from the slewing axis (which puts the first pin 0.70 m
 * behind it), 125 mm line and a 3 m end hose. The pins of the cylinders and levers are not published. They were placed by
 * scale from photographs, then adjusted until each linkage closes over its whole published range.
 *
 * Metres, radians, kilograms. The boom moves in one upright plane: r runs out from the slewing axis and y up. Each
 * section has its own frame: x from its near pin to its far pin, y at a quarter turn counter-clockwise from x.
 */
export type XY = readonly [x: number, y: number];
export type Four<T> = readonly [T, T, T, T];
export type JointIndex = 0 | 1 | 2 | 3;

const deg = Math.PI / 180;

/** Joint angles. The first is the elevation of section 1; the others open from 0, folded flat, to 180°, in line. */
export type BoomAngles = Four<number>;

export const BOOM = {
  /** Pin of section 1 when the boom points along +r, on the machine's own wheels. */
  pivot: [-0.69, 3.65] as XY,
  length: [9.7, 8.1, 8.2, 8.3] as Four<number>,
  /** Folded on the truck. */
  stowed: [-2 * deg, 4.91 * deg, 6.55 * deg, 3.91 * deg] as BoomAngles,
  min: [-2 * deg, 4.9 * deg, 6.5 * deg, 3.9 * deg] as BoomAngles,
  max: [90 * deg, 185 * deg, 251 * deg, 234 * deg] as BoomAngles,
  /** Slewing: a full turn and a little more, from the parked position. */
  slewMax: 365 * deg,
  pipe: { bore: 0.125, outside: 0.133, clamp: 0.093 },
  hose: { length: 3, bore: 0.125, outside: 0.158 },
} as const;

/** Joint 1 is worked straight from the turret by a pair of cylinders, far enough apart for the folded boom to hang between them. */
export const FOOT = {
  /** Trunnion of the cylinder on the turret, as (r, y). */
  base: [0.38, 3.22] as XY,
  /** Rod pin in section 1's frame. */
  rod: [3.3, 0.12] as XY,
  /** Each cylinder's distance to the side of the boom's middle plane. */
  apart: 0.39,
} as const;

/**
 * Joints 2 to 4: the cylinder pushes the knee, where the rocker (pinned to the near section) and the guide lever (pinned
 * to the far section) meet. Pins on the near section are measured from the joint's own pin in the near section's frame,
 * the guide's pin in the far section's.
 */
export interface Linkage {
  /** Cylinder base and rocker pins on the near section. */
  base: XY;
  rocker: XY;
  /** Pin of the guide lever on the far section. */
  guide: XY;
  rockerLength: number;
  guideLength: number;
  /** Which way the far section turns as it opens: 1 is counter-clockwise. The boom folds like a Z, so they alternate. */
  sense: 1 | -1;
}
const polar = (r: number, a: number): XY => [r * Math.cos(a * deg), r * Math.sin(a * deg)];
const mirrored = ([x, y]: XY): XY => [x, -y];
export const LINKAGES: readonly [Linkage, Linkage, Linkage] = [
  { base: [-2.775, 0.2], rocker: [-0.219, 0.3], guide: polar(0.429, 46.2), rockerLength: 0.85, guideLength: 0.786, sense: 1 },
  { base: mirrored([-2.52, 0.195]), rocker: mirrored([-0.26, 0.26]), guide: mirrored(polar(0.315, 14.5)), rockerLength: 0.725, guideLength: 0.657, sense: -1 },
  { base: [-2.19, 0.19], rocker: [-0.196, 0.218], guide: polar(0.25, 25.8), rockerLength: 0.637, guideLength: 0.578, sense: 1 },
];

/** Bore and rod of each cylinder, and how many work the joint side by side. Not published: sized to hold the full boom level at 320 bar. */
export const BOOM_CYLINDERS: Four<{ bore: number; rod: number; count: number }> = [
  { bore: 0.17, rod: 0.115, count: 2 },
  { bore: 0.235, rod: 0.15, count: 1 },
  { bore: 0.178, rod: 0.12, count: 1 },
  { bore: 0.12, rod: 0.08, count: 1 },
];

/* ---------- Sections ---------- */

export interface Section {
  /** Lower and upper edge of the box along its length, in the section's frame. */
  box: readonly (readonly [x: number, lo: number, hi: number])[];
  /** Over the cover plates, and the thickness of web and cover plates. */
  width: number;
  web: number;
  cover: number;
}
export const SECTIONS: Four<Section> = [
  { box: [[0, -0.15, 0.22], [1.6, -0.152, 0.276], [2.7, -0.137, 0.312], [4.2, -0.134, 0.346], [5.7, -0.131, 0.379], [7.2, -0.129, 0.401], [7.5, 0.075, 0.404], [9.55, 0.07, 0.412]], width: 0.48, web: 0.007, cover: 0.01 },
  { box: [[0.55, 0.05, 0.48], [1.5, 0.064, 0.434], [2.5, -0.027, 0.383], [4.0, -0.163, 0.257], [5.5, -0.289, 0.121], [5.85, -0.32, 0.09], [6.15, -0.345, -0.055], [7.1, -0.34, -0.055], [7.65, -0.24, -0.06]], width: 0.39, web: 0.006, cover: 0.008 },
  { box: [[0.5, -0.3, -0.02], [1.1, -0.262, 0.06], [2.6, -0.236, 0.134], [4.1, -0.19, 0.17], [5.6, -0.125, 0.225], [6.25, -0.095, 0.255], [6.5, 0.075, 0.27], [7.8, 0.075, 0.33]], width: 0.31, web: 0.005, cover: 0.006 },
  { box: [[0.45, 0.02, 0.3], [2.6, 0.02, 0.285], [4.1, 0.015, 0.255], [5.6, 0, 0.21], [7.1, -0.025, 0.155], [8.0, -0.06, 0.08]], width: 0.24, web: 0.004, cover: 0.005 },
];

/* ---------- Masses ---------- */

export interface Body {
  /** Kilograms, with the pipe, cylinder and levers it carries and no concrete. */
  mass: number;
  /** Centre of mass in the section's frame. */
  centre: XY;
  /** Moment of inertia about the centre of mass, across the boom's plane, kg m². */
  inertia: number;
}
/** Estimated from the plate sizes above plus pins, cylinders, levers and 125 mm line; not published. */
export const BOOM_MASS: Four<Body> = [
  { mass: 2590, centre: [5.67, 0.09], inertia: 21800 },
  { mass: 1500, centre: [4.8, 0.05], inertia: 7970 },
  { mass: 985, centre: [4.75, 0.03], inertia: 5260 },
  { mass: 520, centre: [4.14, 0.07], inertia: 2080 },
];
/** Each of the two lift cylinders between turret and section 1, which no section's mass includes. */
export const LIFT_MASS = 370;
/** The turret above the slewing ring, about the slewing axis. */
export const TURRET_MASS = { mass: 1150, centre: [-0.1, 3.2] as XY } as const;
/** End hose, and fresh concrete in the line, per metre. */
export const LINE_MASS = { hosePerMetre: 14, concretePerMetre: 29.5 } as const;

/* ---------- Linkages, solved ---------- */

/** Where a circle about `a` meets one about `b`, to the left (side 1) or right (-1) of the line from a to b. */
export function meet([ax, ay]: XY, ra: number, [bx, by]: XY, rb: number, side: number): XY {
  const [dx, dy] = [bx - ax, by - ay];
  const d = Math.hypot(dx, dy);
  const t = (ra * ra - rb * rb + d * d) / (2 * d);
  const h = side * Math.sqrt(Math.max(0, ra * ra - t * t));
  return [ax + (dx * t - dy * h) / d, ay + (dy * t + dx * h) / d];
}
const turned = ([x, y]: XY, a: number): XY => [x * Math.cos(a) - y * Math.sin(a), x * Math.sin(a) + y * Math.cos(a)];
const wrap = (a: number, about: number) => a - 2 * Math.PI * Math.round((a - about) / (2 * Math.PI));

export interface Links {
  /** Cylinder pins, knee and guide pin, in the near section's frame, from the joint's pin. */
  base: XY;
  knee: XY;
  guide: XY;
  /** Pin to pin. */
  length: number;
  /** Metres of cylinder for a radian of joint: the arm the cylinder's force has about the joint. */
  arm: number;
}
/** The linkage of joint 2, 3 or 4 (`joint` 1, 2 or 3) opened to `q`. */
export function links(joint: 1 | 2 | 3, q: number): Links {
  const k = LINKAGES[joint - 1]!;
  const guide = turned(k.guide, k.sense * (q - Math.PI));
  const knee = meet(k.rocker, k.rockerLength, guide, k.guideLength, -k.sense);
  const length = Math.hypot(knee[0] - k.base[0], knee[1] - k.base[1]);
  // The knee's speed keeps both levers at their lengths while the guide pin turns about the joint.
  const [vx, vy] = [-k.sense * guide[1], k.sense * guide[0]];
  const [ax, ay] = [knee[0] - k.rocker[0], knee[1] - k.rocker[1]];
  const [bx, by] = [knee[0] - guide[0], knee[1] - guide[1]];
  const across = ax * by - ay * bx;
  const along = bx * vx + by * vy;
  const [kx, ky] = [(-ay * along) / across, (ax * along) / across];
  return { base: k.base, knee, guide, length, arm: ((knee[0] - k.base[0]) * kx + (knee[1] - k.base[1]) * ky) / length };
}

// The first joint is a triangle: pivot, cylinder base on the turret, rod pin on the section.
const foot = (() => {
  const [bx, by] = [FOOT.base[0] - BOOM.pivot[0], FOOT.base[1] - BOOM.pivot[1]];
  const [a, b] = [Math.hypot(bx, by), Math.hypot(...FOOT.rod)];
  return { a, b, lead: Math.atan2(FOOT.rod[1], FOOT.rod[0]) - Math.atan2(by, bx) };
})();

/** Pin-to-pin length of a joint's cylinder at joint angle `q`. */
export function cylinderLength(joint: JointIndex, q: number): number {
  if (joint) return links(joint, q).length;
  return Math.sqrt(foot.a ** 2 + foot.b ** 2 - 2 * foot.a * foot.b * Math.cos(q + foot.lead));
}
/** Its derivative, metres a radian. Joint torque is the cylinder's force times this. */
export function cylinderArm(joint: JointIndex, q: number): number {
  if (joint) return links(joint, q).arm;
  return (foot.a * foot.b * Math.sin(q + foot.lead)) / cylinderLength(0, q);
}
/** Joint angle for a pin-to-pin cylinder length: the inverse of {@link cylinderLength} between the joint's stops. */
export function jointAngle(joint: JointIndex, length: number): number {
  if (!joint) return Math.acos((foot.a ** 2 + foot.b ** 2 - length ** 2) / (2 * foot.a * foot.b)) - foot.lead;
  const k = LINKAGES[joint - 1]!;
  const knee = meet(k.base, length, k.rocker, k.rockerLength, -k.sense);
  const guide = meet([0, 0], Math.hypot(...k.guide), knee, k.guideLength, k.sense);
  const rel = Math.atan2(guide[1], guide[0]) - Math.atan2(k.guide[1], k.guide[0]);
  return wrap(Math.PI + k.sense * rel, (BOOM.min[joint] + BOOM.max[joint]) / 2);
}
/** Derivative of {@link jointAngle}, radians a metre. */
export const jointRate = (joint: JointIndex, length: number) => 1 / cylinderArm(joint, jointAngle(joint, length));
/** Shortest and longest pin-to-pin length of each cylinder. */
export const STROKES = ([0, 1, 2, 3] as const).map((j) => [cylinderLength(j, BOOM.min[j]), cylinderLength(j, BOOM.max[j])] as const) as unknown as Four<readonly [closed: number, open: number]>;

/* ---------- The whole chain ---------- */

export interface BoomShape {
  /** The four joint pins and the tip, as (r, y). */
  pins: XY[];
  /** Angle of each section above the horizontal. */
  slopes: number[];
}
export function boomShape(q: BoomAngles): BoomShape {
  const slopes = [q[0]];
  for (let i = 1; i < 4; i++) slopes.push(slopes[i - 1]! + LINKAGES[i - 1]!.sense * (q[i]! - Math.PI));
  const pins: XY[] = [BOOM.pivot];
  slopes.forEach((a, i) => {
    const [r, y] = pins[i]!;
    pins.push([r + BOOM.length[i]! * Math.cos(a), y + BOOM.length[i]! * Math.sin(a)]);
  });
  return { pins, slopes };
}
/** Joint angles that bring the sections to the given slopes, for posing. */
export function toSlopes(a: Four<number>): BoomAngles {
  const q = [a[0]];
  for (let i = 1; i < 4; i++) q.push(wrap(Math.PI + LINKAGES[i - 1]!.sense * (a[i]! - a[i - 1]!), (BOOM.min[i]! + BOOM.max[i]!) / 2));
  return q as unknown as BoomAngles;
}
/** Holds each joint between its stops. */
const held = (i: number, q: number) => Math.min(BOOM.max[i]!, Math.max(BOOM.min[i]!, q));
export const within = (q: BoomAngles): BoomAngles => q.map((v, i) => held(i, v)) as unknown as BoomAngles;

/* ---------- Under its load ---------- */

/** Young's modulus of the plates, and the stiffness of oil under pressure in a locked cylinder. The second is an assumption, as for the drum's drive, Pa. */
const [STEEL, OIL] = [2e11, 1.4e9];
/** Oil left behind the piston of a closed cylinder, as a length of its bore, m. An assumption. */
const DEAD = 0.05;
const GRAVITY = 9.80665;
/** The oil under the piston is a spring, and the cylinder's arm about the joint makes it a torsion spring, N m a radian. */
export function stiffness(joint: JointIndex, q: number): number {
  const c = BOOM_CYLINDERS[joint];
  const column = Math.max(0, cylinderLength(joint, q) - STROKES[joint][0]) + DEAD;
  return (OIL * ((c.count * Math.PI * c.bore ** 2) / 4) * cylinderArm(joint, q) ** 2) / column;
}
/** Second moment of area of a section's box, m4. */
function second(s: Section, x: number): number {
  const k = Math.max(1, s.box.findIndex((p) => p[0] >= x));
  const [a, b] = [s.box[k - 1]!, s.box[k]!];
  const t = Math.min(1, Math.max(0, (x - a[0]) / (b[0] - a[0])));
  const deep = a[2] - a[1] + (b[2] - b[1] - a[2] + a[1]) * t;
  return 2 * s.width * s.cover * ((deep - s.cover) / 2) ** 2 + (s.web * (deep - 2 * s.cover) ** 3) / 6;
}
/**
 * Joint angles with which the loaded boom hangs in the given slopes. Its weight presses the oil in the cylinders together
 * and bends the sections, so whoever steers it sets the joints that much higher, by eye. `concrete` is in the line, kg/m.
 */
export function raised(slopes: Four<number>, concrete: number): BoomAngles {
  const { pins } = boomShape(toSlopes(slopes));
  const tip = pins[4]!;
  /** What hangs beyond each pin, as mass and place. */
  const loads = slopes.map((a, i): [number, number][] => [
    [BOOM_MASS[i]!.mass, pins[i]![0] + BOOM_MASS[i]!.centre[0] * Math.cos(a) - BOOM_MASS[i]!.centre[1] * Math.sin(a)],
    [concrete * BOOM.length[i]!, (pins[i]![0] + pins[i + 1]![0]) / 2],
  ]);
  const hose: [number, number] = [BOOM.hose.length * (LINE_MASS.hosePerMetre + concrete), tip[0]];
  const about = (r: number, from: number) => [...loads.slice(from).flat(), hose].reduce((sum, [m, at]) => sum + m * GRAVITY * (at - r), 0);
  /** How far each section bends down, seen from pin to pin, and at its far end, radians. */
  const bends = slopes.map((a, i) => {
    const [long, steps] = [BOOM.length[i]!, 40];
    let [chord, end] = [0, 0];
    for (let k = 0; k < steps; k++) {
      const x = ((k + 0.5) * long) / steps;
      const own = ((BOOM_MASS[i]!.mass / long + concrete) * GRAVITY * Math.cos(a) * (long - x) ** 2) / 2;
      const bent = (((own + about(pins[i]![0] + x * Math.cos(a), i + 1)) / (STEEL * second(SECTIONS[i]!, x))) * long) / steps;
      end += bent;
      chord += bent * (1 - x / long);
    }
    return { chord, end };
  });
  let q = within(toSlopes(slopes));
  // The oil is softer the further a cylinder is out, so the correction is looked for a few times over.
  for (let n = 0; n < 6; n++) {
    let [down, base] = [0, 0];
    q = slopes.map((a, i) => {
      down += about(pins[i]![0], i) / stiffness(i as JointIndex, q[i]!);
      const set = a + down + bends[i]!.chord;
      down += bends[i]!.end;
      // A joint at its stop leaves the rest to the next one.
      const sense = i ? LINKAGES[i - 1]!.sense : 1;
      const angle = held(i, i ? wrap(Math.PI + sense * (set - base), (BOOM.min[i]! + BOOM.max[i]!) / 2) : set);
      base = i ? base + sense * (angle - Math.PI) : angle;
      return angle;
    }) as unknown as BoomAngles;
  }
  return q;
}
