/**
 * The size of the ready-mix truck: a rear-discharge mixer of 11 cubic yards on a conventional truck with a steer axle, a
 * lifting axle and a tandem. The model and the physics both read these numbers.
 *
 * Published:
 * - Drum: 497 cu ft inside for an 11 cu yd rating (trailer-bodybuilders.com, McNeilus at Las Vegas); 42 in opening
 *   (heavyequipmentguide.ca, McNeilus Standard Mixer); 3/16 in shell, 1/4 in spun head, two rows of 3/8 in wear rod on the
 *   fins (McNeilus Blue Book parts catalogue, pages 5 and 6).
 * - Proportions of the drum's four cones and its short belly: US patent 6,149,291, figure 4. Fins: two helices half a turn
 *   apart, pitched 18 to 20 degrees at the front and 12 to 14 at the back (the same patent, on the usual double helix).
 * - Main chute 63 1/2 in long, 32 in wide at the top and 20 in at the mouth (Blue Book, chutes, part 440.82295).
 * - Drum drive: 62,000 N·m at the drum, tilted up to 20 degrees (ZF Ecomix II CML 10, agg-net.com).
 * - Turning: typically clockwise seen from behind while it mixes (pavementinteractive.org, rigid pavement truck types).
 *   Patent EP 2 783 745 B1 describes a drum that mixes the other way round.
 * - Weight: 73,280 lb on four axles (75 Pa.C.S. 4941); a 10.5 cu yd mixer weighs about 27,000 lb empty
 *   (constructionequipment.com, Terex Advance FDC300).
 * The drum's length and tilt follow from these: it must hold 497 cu ft in that shape, and 11 cu yd below its lip.
 *
 * Metres, kilograms, radians. y is up, +z forward, +x to the driver's left. The origin is on the road, 1.1 m behind the cab.
 */
const deg = Math.PI / 180;
const inch = 0.0254;

export const MIXER = {
  cabZ: 1.1,
  steerZ: 2.755,
  /** The lifting axle, and the driven tandem behind it. */
  pusherZ: -1.18,
  driveZ: [-2.48, -3.75],
  steerX: 1.04,
  driveX: 0.914,
  steerMax: 38 * deg,
  pusherLift: 0.11,
  axleRatio: 4.3,
  frameTop: 1.0,
  frameX: 0.432,
  frameEnd: -4.98,
  width: 2.5,
} as const;

const length = 4.97;
const belly = 1.19;
export const DRUM = {
  /** Middle of the head's flange, and the lean of the axis: up towards the back. */
  head: [1.88, 0.2],
  tilt: 15.5 * deg,
  length,
  /** Inside of the shell: distance from the head and radius. Head, front cone, belly, big cone, tail cone. */
  profile: [
    [0, 0.312],
    [0.088 * length, 0.806 * belly],
    [0.284 * length, belly],
    [0.388 * length, 0.968 * belly],
    [0.702 * length, 0.758 * belly],
    [length, 21.65 * inch],
  ],
  shell: 0.0048,
  /** The machined track that runs on the rear rollers: its place, its outside radius and its width. */
  ring: { at: 3.28, r: 1.0, w: 0.1 },
  roller: { r: 0.127, w: 3.875 * inch, at: 32 * deg },
  fins: { n: 2, pitch: [19 * deg, 13 * deg], depth: [0.4, 0.27], lean: 0.3, rod: 0.0095 },
  /** Which way the drum turns to mix, seen from behind the truck: 1 is clockwise. */
  mix: 1,
} as const;

/** The planetary drive, from the oil motor out: teeth of the sun, planets and ring, and how many planets. */
export const DRIVE = {
  stages: [
    [17, 28, 73, 3],
    [20, 32, 84, 4],
    [20, 32, 84, 4],
  ],
  modules: [0.0035, 0.0045, 0.006],
  faces: [0.03, 0.045, 0.07],
} as const;

export const CHUTE = {
  /** The post the main chute swings on, and the height of its hinge. */
  post: [1.62, -5.06],
  main: 63.5 * inch,
  /** The part that folds over the main chute, and one loose length. */
  fold: 1.0,
  extension: 48 * inch,
  wide: [32 * inch, 20 * inch],
  /** Slope of the main chute below level: carried and at its steepest. */
  slope: [2 * deg, 32 * deg],
  swing: 100 * deg,
} as const;

export const MASS = {
  /** Everything but the concrete. */
  empty: 13_300,
  drum: 2_050,
  /** 11 cu yd at 2,350 kg/m³. */
  load: 19_760,
} as const;

/**
 * The same truck built for a booster axle: the whole body stands further back, and behind it an axle on two arms swings
 * down on the road. Two cylinders press on horns above the hinges, so that the axle carries what the driver sets.
 *
 * Published:
 * - A swing-down steerable booster of 13,000 lb, which makes the truck's legal bridge about 15 ft longer
 *   (constructionequipment.com, test of a Kenworth T880 with a McNeilus Bridgemaster, June 2016).
 * - 427 in from the steer axle to the booster for the law's 36 ft, and the mud flaps 25 in behind the booster
 *   (constructionequipment.com, Spec'ing a Mixer, September 2010).
 * - Two arms hinged low on the frame at the back, cylinders between frame and arms, and the axle up behind the drum when it
 *   is not needed (US patents 6,938,716 and 7,175,189).
 * How far the body stands back, the lever of the cylinders and the weights are ours.
 */
export const BOOSTER = {
  back: 1.0,
  axleZ: MIXER.steerZ - 427 * inch,
  axleX: 1.0,
  /** Height of the axle with its tyres on the road. */
  axleY: 0.514,
  armX: 0.55,
  /** Height and place of the hinge. */
  hinge: [0.78, -6.02],
  /** How steeply the arms stand when the axle is up. */
  up: 72 * deg,
  /** The horn above the hinge: its length, and its lean behind the vertical while the arm lies level. */
  horn: { r: 0.3, lean: 32.3 * deg },
  /** Where the cylinders push off from the frame. */
  foot: [0.96, -5.209],
  bore: 5 * inch,
  rod: 2.5 * inch,
  flaps: 25 * inch,
  /** Pounds the axle is built for. */
  rated: 13_000,
  /** Kilograms: axle with wheels, hubs and lamps, the arms, and what stays on the frame with the longer frame itself. */
  mass: { axle: 560, arms: 225, frame: 260 },
} as const;
const [HINGE_Y, HINGE_Z] = BOOSTER.hinge;
/** From the hinge to the axle, and the angle of the arms with the axle on the road. */
export const ARM = Math.hypot(HINGE_Z - BOOSTER.axleZ, BOOSTER.axleY - HINGE_Y);
export const ARM_DOWN = Math.asin((BOOSTER.axleY - HINGE_Y) / ARM);
/** Everything that hangs on the angle of the arms above level: the axle, the horn, the cylinder's length and its lever about the hinge. */
export function armsAt(angle: number) {
  const { horn, foot } = BOOSTER;
  const at = [HINGE_Y + horn.r * Math.cos(horn.lean - angle), HINGE_Z - horn.r * Math.sin(horn.lean - angle)] as const;
  const [dy, dz] = [at[0] - foot[0], at[1] - foot[1]];
  const length = Math.hypot(dy, dz);
  return {
    axle: [HINGE_Y + ARM * Math.sin(angle), HINGE_Z - ARM * Math.cos(angle)] as [y: number, z: number],
    horn: at,
    length,
    lever: Math.abs((foot[0] - HINGE_Y) * dz - (foot[1] - HINGE_Z) * dy) / length,
  };
}
/** Oil pressure in the two cylinders, Pa, that has the booster carry `newtons` with its tyres on the road. */
export function pressing(newtons: number): number {
  const { mass, bore } = BOOSTER;
  const { axle, lever } = armsAt(ARM_DOWN);
  const reach = HINGE_Z - axle[1];
  const turning = (newtons - (mass.axle + mass.arms / 2) * 9.80665) * reach;
  return Math.max(0, turning) / lever / ((2 * Math.PI * bore ** 2) / 4);
}

/** A point `s` along the drum's axis from the head, as height and place along the truck. */
export const onAxis = (s: number): [y: number, z: number] => [DRUM.head[0] + s * Math.sin(DRUM.tilt), DRUM.head[1] - s * Math.cos(DRUM.tilt)];
/** Inside radius of the shell at `s` from the head. */
export function radiusAt(s: number): number {
  const p = DRUM.profile;
  const i = Math.max(1, p.findIndex(([at]) => at >= s));
  const [[a, r], [b, q]] = [p[i - 1]!, p[i]!];
  return r + ((q - r) * Math.min(1, Math.max(0, (s - a) / (b - a))));
}
/** Slope of a fin at `s`, measured from the square of the axis. */
export const pitchAt = (s: number) => DRUM.fins.pitch[0] + ((DRUM.fins.pitch[1] - DRUM.fins.pitch[0]) * s) / DRUM.length;
export const depthAt = (s: number) => DRUM.fins.depth[0] + (DRUM.fins.depth[1] - DRUM.fins.depth[0]) * Math.max(0, Math.min(1, (s / DRUM.length - 0.4) / 0.6));
/** Inside volume of the bare shell, m³. */
export const VOLUME = DRUM.profile.slice(1).reduce((v, [b, q], i) => {
  const [a, r] = DRUM.profile[i]!;
  return v + ((Math.PI * (b - a)) / 3) * (r * r + r * q + q * q);
}, 0);

/** What the drum holds up to `level`, a height above the road: volume and the middle of it along the axis and across. */
export function heldBelow(level: number, steps = 240) {
  const [sin, cos] = [Math.sin(DRUM.tilt), Math.cos(DRUM.tilt)];
  const ds = DRUM.length / steps;
  let [volume, along, across] = [0, 0, 0];
  for (let i = 0; i < steps; i++) {
    const s = (i + 0.5) * ds;
    const r = radiusAt(s);
    const h = Math.min(r, (level - DRUM.head[0] - s * sin) / cos);
    if (h <= -r) continue;
    const half = Math.sqrt(r * r - h * h);
    const area = r * r * Math.acos(-h / r) + h * half;
    volume += area * ds;
    along += area * s * ds;
    across -= ((2 / 3) * half ** 3) * ds;
  }
  return { volume, along: along / volume, across: across / volume };
}
/** Height the concrete would level out at in a drum that stands still, for a volume in m³. */
export function levelOf(volume: number): number {
  let [lo, hi] = [0.6, 3.9];
  for (let i = 0; i < 40; i++) {
    const mid = (lo + hi) / 2;
    if (heldBelow(mid, 120).volume < volume) lo = mid;
    else hi = mid;
  }
  return (lo + hi) / 2;
}
