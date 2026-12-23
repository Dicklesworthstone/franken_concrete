/**
 * The governing dimensions, tooth counts, ratios and masses of the kiln line. The drawing and the physics read these.
 *
 * The kiln is a 4.8 x 72 m, three-support, dry-process kiln for 5,000 t/d behind a calciner. Published for that size:
 * 3.5 % slope, 0.39 to 3.69 rpm, a 630 kW main motor and 853.3 t without hood and seals (maker's size table,
 * made-in-china.com listing 754843122). From the Holderbank Cement Seminar 2000, "Rotary Kilns" and "Refractory Linings"
 * (archive.org, HolderbankCementEngineeringBook): loose rings, seals, 4 to 6 mm running clearance and 10 to 15 mm at most,
 * lining zones and their lengths. Ring spans of six diameters, rollers 60° apart, clearance near 0.2 % and a ring that loses
 * one turn in about 500: "Design features of rotary kilns" (slideshare.net/mkpqpasha). Bricks: ISO 5417:1986, table 2.
 * No source gave plate thicknesses, ring and roller sizes or tooth counts for this size; those follow ordinary practice.
 *
 * Kiln frame: x runs down the kiln's axis from the feed end, y is up square to the axis, z is towards the viewer. Angles
 * round the axis are measured from +y towards +z, which is the way the kiln turns: the viewer's side goes down and the
 * bed climbs the far side.
 */
const TAU = Math.PI * 2;

export const KILN = {
  length: 72,
  /** Inside the steel. */
  bore: 4.8,
  /** Drop per metre of kiln. */
  slope: 0.035,
  /** Height of the axis above ground at the discharge. */
  outletY: 12,
  /** Where the feed end stands in the line's own frame. */
  feedX: -36,
  rpm: { min: 0.39, max: 3.69, barring: 0.12 },
  motorKW: 630,
  tonnesPerDay: 5000,

  /** Welded courses from the feed end: length and plate thickness. The bore stays flush. */
  courses: [
    [2.0, 0.03], [2.4, 0.025], [2.4, 0.025], [2.2, 0.04], [2.6, 0.075], [2.2, 0.04], [2.6, 0.025], [2.6, 0.025], [2.6, 0.025],
    [2.6, 0.025], [2.6, 0.025], [2.4, 0.025], [2.0, 0.028], [2.8, 0.045], [2.8, 0.045], [3.0, 0.08], [2.2, 0.045], [2.6, 0.028],
    [2.6, 0.028], [2.6, 0.028], [2.6, 0.028], [2.6, 0.028], [2.6, 0.028], [2.6, 0.028], [2.6, 0.028], [1.4, 0.028], [1.9, 0.045],
    [2.8, 0.08], [2.2, 0.045], [0.9, 0.035],
  ] as readonly (readonly [length: number, plate: number])[],

  /** Middle of each riding ring, from the feed end. */
  rings: [10.7, 38.5, 67.5],
  ring: { outer: 2.975, width: 0.8, pads: 24, padT: 0.04, plate: 0.08 },
  /** Cold gap on the diameter between pads and ring. */
  gap: 0.008,
  roller: { r: 0.95, width: 0.88, at: Math.PI / 6, journal: 0.29, bearingX: 0.86 },
  /** Hydraulic thrust roller under the downhill face of the middle ring. */
  thrust: { ring: 1, r: 0.46, on: 2.875, width: 0.17, stroke: 0.05 },

  gear: { x: 35.1, teeth: 172, module: 0.036, face: 0.55, plates: 12 },
  pinion: { teeth: 21, face: 0.6, at: (138 * Math.PI) / 180 },
  /** Teeth of the three reducer stages, wheel over pinion. */
  reducer: [[68, 20], [61, 19], [50, 18]] as const,

  brick: { height: 0.22, length: 0.198, joint: 0.002, shapes: { B222: [0.078, 0.065], B622: [0.074, 0.069] }, count: { B222: 47, B622: 154 } },
  /** Lining from the feed end: where each zone stops. */
  zones: [
    { to: 1.2, name: "castable" }, { to: 22, name: "fireclay" }, { to: 45, name: "spinel" }, { to: 67, name: "magnesia" },
    { to: 71.4, name: "high alumina" }, { to: 72, name: "nose castable" },
  ],

  burner: { tip: 71.3, r: 0.46, length: 13.2, steelR: 0.35 },
  /** Working length of the coal flame: 4.2 bores, within the 3 to 5 diameters of a coal-fired sintering zone. */
  flame: { length: 20, r: 1.15 },

  /** Share of the bore the bed fills, and the angle its surface keeps while it rolls. */
  fill: 0.09,
  repose: (36 * Math.PI) / 180,
} as const;

/** The angle the axis lies at. */
export const TILT = Math.asin(KILN.slope);
/** Its length as the page counts it, whole feet. */
export const FEET = Math.round(KILN.length / 0.3048);
/** Radius to the outside of the pads under a ring. */
export const PAD_R = KILN.bore / 2 + KILN.ring.plate + KILN.ring.padT;
export const RING_BORE = PAD_R + KILN.gap / 2;
/** The shell hangs in its rings: it rests on their bores at the bottom and the whole gap opens at the top. */
export const RING_LIFT = KILN.gap / 2;
export const GEAR_R = (KILN.gear.teeth * KILN.gear.module) / 2;
export const PINION_R = (KILN.pinion.teeth * KILN.gear.module) / 2;
export const ROLLER_D = KILN.ring.outer + KILN.roller.r;

const [[a1, b1], [a2, b2], [a3, b3]] = KILN.reducer;
/** Turns of each part for one turn of the kiln. Outside gears and rollers turn against it. */
export const RATIO = {
  /** The shell rolls round inside the ring, so the ring falls behind. */
  ring: PAD_R / RING_BORE,
  roller: (-PAD_R / RING_BORE) * (KILN.ring.outer / KILN.roller.r),
  pinion: -KILN.gear.teeth / KILN.pinion.teeth,
  /** Three stages of outside gears turn the motor against the pinion. */
  motor: ((KILN.gear.teeth / KILN.pinion.teeth) * a1 * a2 * a3) / (b1 * b2 * b3),
  thrust: (PAD_R / RING_BORE) * (KILN.thrust.on / KILN.thrust.r),
} as const;
/** How far a ring slips back round the shell in one turn of the kiln, metres. */
export const CREEP = TAU * (RING_BORE - PAD_R);

/** The cutaway: the part of the kiln, in metres from the feed end, where the near side is sawn away, and between which angles. */
export const CUT = { from: 50.6, to: KILN.length, length: KILN.length - 50.6, a0: (-8 * Math.PI) / 180, a1: (132 * Math.PI) / 180 } as const;

const ease = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
/** Mean thickness of the clinker coating on the bricks, `x` metres from the feed end. */
export const coating = (x: number) => 0.2 * ease(43, 50, x) * (1 - ease(66.4, 69.6, x)) + 0.012;
/** Mean clear radius inside the lining and its coating. */
export const insideRadius = (x: number) => KILN.bore / 2 - KILN.brick.height - coating(x);
/** Plate thickness at `x`. */
export function plateAt(x: number): number {
  let from = 0;
  for (const [length, t] of KILN.courses) {
    from += length;
    if (x < from) return t;
  }
  return KILN.courses.at(-1)![1];
}
/** Height of the axis above ground, `x` metres from the feed end. */
export const axisY = (x: number) => KILN.outletY + (KILN.length - x) * KILN.slope;
/** Where a point on the axis stands along the line. */
export const lineX = (x: number) => KILN.feedX + x * Math.cos(TILT);

/** Half the angle the bed covers when it fills `fill` of the bore. */
export function bedHalfAngle(fill: number): number {
  let [lo, hi] = [0, Math.PI];
  for (let i = 0; i < 40; i++) {
    const m = (lo + hi) / 2;
    if ((2 * m - Math.sin(2 * m)) / TAU < fill) lo = m;
    else hi = m;
  }
  return (lo + hi) / 2;
}

const STEEL = 7850;
const hoop = (outer: number, inner: number, width: number, density = STEEL) => Math.PI * (outer ** 2 - inner ** 2) * width * density;
const R = KILN.bore / 2;
const lining = Array.from({ length: KILN.length }, (_, i) => {
  const x = i + 0.5;
  const density = x < 22 ? 2300 : x < 67 ? 2950 : 2750;
  return hoop(R, R - KILN.brick.height, 1, density) + hoop(R - KILN.brick.height, insideRadius(x), 1, 2600);
}).reduce((a, b) => a + b, 0);
/** Masses in kilograms, and moments of inertia about each part's own axis in kg m². */
export const KILN_MASS = {
  shell: KILN.courses.reduce((m, [length, t]) => m + hoop(R + t, R, length), 0),
  lining,
  ring: hoop(KILN.ring.outer, RING_BORE, KILN.ring.width),
  roller: hoop(KILN.roller.r, 0, KILN.roller.width) + 2 * hoop(KILN.roller.journal, 0, 0.75),
  girthGear: hoop(GEAR_R, 2.86, KILN.gear.face) * 0.93 + 4200,
  pinion: hoop(PINION_R, 0, KILN.pinion.face) + hoop(0.17, 0, 1.6),
  /** Bed at the design fill, 1,400 kg/m³ loose. */
  bed: Array.from({ length: KILN.length }, (_, i) => KILN.fill * Math.PI * insideRadius(i + 0.5) ** 2 * 1400).reduce((a, b) => a + b, 0),
  motor: 4600,
  reducer: 13500,
} as const;
const M = KILN_MASS;
export const KILN_INERTIA = {
  shell: M.shell * R ** 2,
  lining: M.lining * (R - 0.13) ** 2,
  ring: (M.ring * (KILN.ring.outer ** 2 + RING_BORE ** 2)) / 2,
  roller: (M.roller * KILN.roller.r ** 2) / 2,
  girthGear: M.girthGear * 2.98 ** 2,
  pinion: (M.pinion * PINION_R ** 2) / 2,
  motor: 42,
} as const;
