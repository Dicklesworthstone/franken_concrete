/**
 * The governing dimensions, masses and gearing of the tower crane, read by the model and by the physics engine.
 *
 * Metres, kilograms, seconds and radians. See crane.ts for where each group comes from.
 */
import type { DrumSpec } from "./crane-steel";

const [FEET, SECTIONS, SECTION, SHORT, HEADMAST] = [0.32, 5, 5, 3.33, 2] as const;
/** Top of the mast, where the ring support is pinned on. */
const TOP = FEET + SHORT + SECTIONS * SECTION + HEADMAST;
/** Middle of the jib's lower chords, measured from the top of the mast. */
const CHORD = 2.27;

export const CRANE = {
  /** Outside of the mast's corner angles, square. */
  mastSide: 1.62,
  feet: FEET,
  shortSection: SHORT,
  section: SECTION,
  sections: SECTIONS,
  headMast: HEADMAST,
  mastTop: TOP,
  chordY: CHORD,
  /** Height of the lower chords over the foundation. */
  jibY: TOP + CHORD,
  /** Along the jib from the slewing axis: its foot pins, the end of its last section, and its nose. */
  jibFoot: 0.72,
  jibEnd: 50.72,
  jibNose: 51.45,
  /** Outside width over the lower chords, and the size of one. */
  jibWidth: 1.05,
  chordSize: 0.11,
  /** Slewing axis to the tail. */
  tail: 16.61,
  /** Reach of the hook. The trolley's frame stops short of the cab. */
  reachMin: 3.62,
  reachMax: 50,
  /** The hook's saddle below the trolley's sheaves: highest, and on the ground. */
  hoistMin: 2.48,
  hoistMax: TOP + CHORD - 0.42 - 0.25,
  /** The saddle of the hook below the block's sheaves, and the load's eye below the saddle. */
  hookDrop: 0.93,
} as const;

/** The jib's sections as they are pinned together: length, and height between chords at each end. */
export const JIB: readonly { length: number; h0: number; h1: number; panels: number; pattern: "N" | "W"; mass: number }[] = [
  { length: 10, h0: 2.21, h1: 2.21, panels: 3, pattern: "N", mass: 1750 },
  { length: 5, h0: 2.21, h1: 2.21, panels: 2, pattern: "N", mass: 735 },
  { length: 10, h0: 2.21, h1: 2.21, panels: 3, pattern: "N", mass: 1125 },
  { length: 5, h0: 2.21, h1: 1.79, panels: 2, pattern: "N", mass: 450 },
  { length: 5, h0: 1.79, h1: 1.79, panels: 2, pattern: "W", mass: 400 },
  { length: 5, h0: 1.79, h1: 1.79, panels: 2, pattern: "W", mass: 345 },
  { length: 5, h0: 1.79, h1: 1.06, panels: 2, pattern: "W", mass: 295 },
  { length: 5, h0: 1.06, h1: 1.06, panels: 2, pattern: "W", mass: 230 },
];

/** The hoist: two falls, a grooved drum, and the wheels the rope runs over in order. `at` is (along the jib, over the chords). */
export const REEVE = {
  falls: 2,
  rope: 0.012,
  /** Rope mass per metre, and the length on this crane. */
  linear: 0.59,
  length: 185,
  drum: { r: 0.186, rope: 0.012, pitch: 0.0127, turns: 42 } satisfies DrumSpec,
  drumAt: [1.35, 0.62],
  /** Pitch radius of every sheave. */
  sheave: 0.16,
  /** The load-measuring sheave at the end of the first section, and the one that leads the rope out under the jib. */
  limiter: [10.15, 1.5],
  foot: [2.02, 0.09],
  /** The trolley's two sheaves: half their spacing, depth below the chords, and how far their planes stand from the middle. */
  trolleyHalf: 0.33,
  trolleyDrop: 0.42,
  trolleySide: 0.032,
  /** Half the spacing of the block's sheaves. */
  blockHalf: 0.19,
  /** The rope's end on the jib nose. */
  becket: [51.05, -0.12],
  gear: 24.96,
} as const;

/** The trolley's rope loop: both ends on one drum, one paying out while the other winds in. */
export const TROLLEY = {
  rope: 0.008,
  drum: { r: 0.124, rope: 0.008, pitch: 0.0088, turns: 72 } satisfies DrumSpec,
  drumAt: [9.35, 0.31],
  sheave: 0.12,
  tip: [50.95, 0.02],
  foot: [2.35, 0.02],
  /** Which side of the walkway it runs, and where it is made fast on the trolley's frame. */
  side: 0.3,
  lug: 0.66,
  /** Running rollers on the chords: radius, and half the wheelbase. */
  roller: 0.06,
  wheelbase: 1.24,
  gear: 28,
} as const;

/** The slewing ring's outside teeth are held by the mast; a pinion on each of two reducers walks round them. */
export const SLEW = {
  ring: { teeth: 138, module: 0.01, pressure: (20 * Math.PI) / 180, backlash: 0.0004 },
  pinion: { teeth: 14, module: 0.01, pressure: (20 * Math.PI) / 180, backlash: 0.0004 },
  face: 0.071,
  ringBore: 1.155,
  /** Three planetary stages alike: sun, planets and ring. */
  stage: { sun: 15, planet: 27, ring: 69, planets: 3 },
  stages: 3,
  /** Where the reducers stand, from the jib's direction towards +x. */
  at: [-1.0, -2.3],
  /** Turns of a motor for one turn of the crane. */
  ratio: (1 + 69 / 15) ** 3 * (138 / 14),
  max: 0.0838,
} as const;

/** Kilograms, from the data sheet unless marked. */
export const CRANE_MASS = {
  jib: 7685,
  counterJib: 4720,
  head: 5395,
  ballast: 12700,
  trolley: 235,
  /** Hook block and hook, two falls. */
  hook: 130,
  /** Rated loads: at the tip on two falls, and the most two falls may lift. */
  tipLoad: 2450,
  maxLoad: 3000,
  /** A one cubic metre bucket, empty, chosen between two on sale at 200 and 335 kg, and the fresh concrete it holds. */
  bucket: 270,
  concrete: 2400,
  /** Sixty 20 mm bars, 6 m long, and their chains. Computed from the bars. */
  rebar: 890,
  chains: 22,
} as const;

/** The loads: height from the hook's saddle to their lowest point. */
export const LOAD = {
  bucket: { diameter: 1.4, height: 2.35, volume: 1, gateMax: 1.0 },
  rebar: { length: 6, bars: 60, bar: 0.02, drop: 2.2 },
} as const;
