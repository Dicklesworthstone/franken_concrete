/**
 * The governing dimensions of the batch plant, and the weights and volumes that a physics engine needs with them. See
 * plant.ts for what the plant is and where the numbers come from.
 *
 * Metres, kilograms, seconds, radians. y is up, the truck lane runs along z and the truck faces +z, so its driver sits
 * towards +x. The concrete enters the truck over the origin. Nothing here needs three.js, so the page can read it too.
 */

const deg = Math.PI / 180;

/**
 * The four aggregates. Sizes follow ASTM C33. Angles of repose and bulk densities: Engineering ToolBox tables (crushed
 * stone, gravel, damp sand), rounded to what a washed, drained stockpile stands at.
 */
export const AGGREGATE = {
  /** No. 57 crushed limestone, 25 mm down. */
  stone: { size: 0.021, repose: 37 * deg, density: 1520, shades: ["#a9a69d", "#bab7ae", "#97948c", "#c6c3ba"] },
  /** No. 8 pea gravel, 10 mm down. */
  gravel: { size: 0.0105, repose: 32 * deg, density: 1600, shades: ["#a08a6e", "#8b7761", "#b8a48a", "#94897b"] },
  /** Washed concrete sand, damp. */
  sand: { size: 0.0022, repose: 35 * deg, density: 1600, shades: ["#b89b6c", "#c2a677", "#a98c60", "#b3966a"] },
  /** No. 67 trap rock, 19 mm down. */
  trap: { size: 0.0165, repose: 38 * deg, density: 1600, shades: ["#5d6163", "#6d7071", "#4e5254", "#787873"] },
} as const;
export type Aggregate = keyof typeof AGGREGATE;

/** The troughed belts. plant-belt.ts says where the numbers come from. */
export const BELT = {
  width: 0.762,
  thick: 0.011,
  /** Lagged pulleys, and the smaller ones the belt bends round. */
  pulley: 0.2032,
  bend: 0.1524,
  roll: 0.0635,
  rollLength: 0.2826,
  returnLength: 0.838,
  trough: 35 * deg,
  surcharge: 20 * deg,
  /** Half of the flat part, over the centre roll. */
  flat: 0.1465,
  /** Clear edge each side, 0.055 b + 0.9 in. */
  edge: 0.055 * 0.762 + 0.0229,
  idlerEvery: 1.22,
  returnEvery: 3.05,
  /** Belt line to the top of the stringers. */
  stand: 0.219,
} as const;
/** The two gear pairs in the reducer, tooth counts and modules, and the ratio they make. */
export const REDUCER = { first: [19, 79], second: [21, 76], m1: 0.0025, m2: 0.004, face1: 0.036, face2: 0.062, ratio: (79 / 19) * (76 / 21) } as const;

/** Area of a full load on the belt, square metres. */
export const FULL_SECTION = (() => {
  const wing = BELT.width / 2 - BELT.flat - BELT.edge;
  const half = BELT.flat + wing * Math.cos(BELT.trough);
  const s = BELT.surcharge;
  const R = half / Math.sin(s);
  return (BELT.flat + half) * wing * Math.sin(BELT.trough) + R * R * (s - Math.sin(s) * Math.cos(s));
})();

export const PLANT = {
  /** Opening kept clear for a truck under the discharge while the dust sleeve is up. */
  clear: { width: 4.0, height: 4.1 },
  /** Load tower: half-spacing of its columns, its two decks, and how high its columns go. */
  tower: { x: 2.35, z: 1.95, deck: 4.46, scaleDeck: 8.46, column: 0.254 },
  /** The boot the stone and cement fall into: rim, half-sizes there, outlet. */
  boot: { rim: 5.72, hx: 0.86, hz: 0.74, outlet: 4.3, r: 0.27 },
  /** The dust ring at the foot of the sleeve: lowest and highest heights of its lower edge. */
  sleeve: { low: 3.4, high: 4.21, r: 0.62 },
  /** Charging belt from under the aggregate scale to the boot. */
  chargeBelt: { tail: [-16.55, 1.05], head: [-1.15, 6.35], loadAt: 1.05, speed: 2.29 },
  /** Overhead bin: middle, half-sizes, and its levels from the gates' pins up. Four compartments, two by two. */
  bin: { x: -15.2, hx: 3.2, hz: 2.05, gate: 5.24, pin: 5.04, knee: 7.9, top: 10.1, gateX: 0.78, gateZ: 0.46 },
  /** Aggregate scale: a hopper on four load cells. */
  scale: { hx: 1.8, hz: 1.2, top: 4.55, knee: 3.85, outlet: 2.42, ox: 0.4, oz: 0.24, pin: 2.56 },
  /** Belt that lifts sand and stone from the ground hopper. It comes in from behind at `yaw` to the plant's own line. */
  feedBelt: { yaw: 27 * deg, tail: [-35.153, 0.42], head: [-1.05, 12.75], loadAt: 0.7, speed: 1.9, weight: 21.6 },
  /** Turnhead: its inlet, the ring it turns on, and where its spout lets go. */
  turnhead: { rim: 12.2, ring: 11.45, spoutR: 1.12, spoutY: 10.25 },
  silo: { r: 1.83, outlet: 4.05, knee: 6.96, top: 13.7, neck: 0.15 },
  silos: [{ x: -5.6, z: -5.0 }, { x: -5.6, z: -9.4 }],
  /** Screw conveyors from the silos to the cement scale: tube, flight, shaft and pitch. */
  screw: { tube: 0.1365, flight: 0.114, shaft: 0.0365, pitch: 0.152, inlet: 3.4, hanger: 3.05 },
  /** Cement scale: bowl over the boot, hung on three load cells. */
  cement: { x: 0.5, r: 1.0, outlet: 7.36, knee: 8.62, top: 9.62, neck: 0.15 },
  /** Pit under the truck lane: half-sizes and depth. The ground needs a hole this big round the origin. */
  pit: { x: 1.5, z: 1.8, deep: 0.95 },
  /** Concrete slab: its corners. Beyond z = 12 only the lane goes on. */
  slab: { x0: -19, x1: 15.5, z0: -12.5, z1: 21 },
  office: { x: 10.5, z: -7.5, w: 6.1, d: 3.05 },
  collector: { x: 4.5, z: -5.2 },
  water: { x: -6.6, z: 4.7, r: 1.3, h: 3.3 },
  admix: { x: -10.4, z: 8.3, w: 4.6, d: 2.0 },
  air: { x: -4.3, z: 8.4 },
  /** Truck wash-down rack beside the lane: middle, platform length and height. */
  wash: { x: 2.85, z: 16.0, long: 3.4, deck: 2.55, wide: 1.0 },
  gate: {
    /** Clamshell jaws: radius, half-spacing of their pins, half the opening, and full swing. */
    r: 0.36,
    pin: 0.12,
    half: 0.24,
    open: 46 * deg,
    /** Levers on the jaws: the crossed link's, and the air cylinder's. */
    link: 0.13,
    lever: 0.27,
    /** Where the cylinder is pinned to the frame, from the middle of the gate at the height of the jaws' pins. */
    anchor: [0.86, 0.27],
  },
} as const;

/** Where the concrete enters the truck: the middle of its charge hopper, 1.0 m behind its rearmost fixed axle. */
export const CHARGE = { x: 0, y: 3.7, z: 0 } as const;

/** What each compartment of the overhead bin holds, by the sign of its x and z from the middle of the bin. */
export const BINS: { kind: Aggregate; sx: 1 | -1; sz: 1 | -1 }[] = [
  { kind: "stone", sx: 1, sz: 1 },
  { kind: "sand", sx: -1, sz: 1 },
  { kind: "gravel", sx: 1, sz: -1 },
  { kind: "trap", sx: -1, sz: -1 },
];

const { silo, cement, scale, bin } = PLANT;
const taper = (a: number, b: number, h: number) => (h / 3) * (a + b + Math.sqrt(a * b));
/** Volumes, m³, water-level. */
export const VOLUME = {
  silo: Math.PI * silo.r ** 2 * (silo.top - silo.knee) + taper(Math.PI * silo.r ** 2, Math.PI * silo.neck ** 2, silo.knee - silo.outlet),
  cementScale: Math.PI * cement.r ** 2 * (cement.top - cement.knee) + taper(Math.PI * cement.r ** 2, Math.PI * cement.neck ** 2, cement.knee - cement.outlet),
  aggregateScale: 4 * scale.hx * scale.hz * (scale.top - scale.knee) + taper(4 * scale.hx * scale.hz, 4 * scale.ox * scale.oz, scale.knee - scale.outlet),
  bin: 4 * bin.hx * bin.hz * (bin.top - bin.knee) + taper(4 * bin.hx * bin.hz, 4 * (bin.gateX + 0.24) * (bin.gateZ + 0.24), bin.knee - bin.gate),
} as const;

/** Bulk densities, kg/m³: cement as it lies aired in a scale, and settled in a silo. */
export const DENSITY = { cementAired: 1040, cementSettled: 1500, ...Object.fromEntries(Object.entries(AGGREGATE).map(([k, v]) => [k, v.density])) } as Record<"cementAired" | "cementSettled" | Aggregate, number>;

/** One 12 yd³ load, kg: what the scales are filled to when their level reads 1. */
export const BATCH = { concrete: 9.17, aggregate: 16300, cement: 3250, water: 1450 } as const;

/** Masses of moving parts, kg, and inertias about their own axes, kg m². */
export const MASS = {
  /** One clamshell jaw, and its inertia about its pin. */
  jaw: 21,
  jawInertia: 1.9,
  sleeve: 46,
  turnhead: 410,
  turnheadInertia: 330,
  /** Rubber belt with its splice, per metre. */
  beltPerMetre: 8.6,
  roll: 4.1,
  rollInertia: 0.0125,
  headPulley: 96,
  headPulleyInertia: 2.4,
  screwPerMetre: 15.5,
  takeUp: 940,
} as const;

/** Drives: motor power in W, what turns and how fast. A pulley turns at the belt's speed over its radius. */
export const DRIVE = {
  chargeBelt: { power: 11190, motorRpm: 1755, reducer: REDUCER.ratio, sheaves: 0.09 / 0.0785, pulley: BELT.pulley },
  feedBelt: { power: 14920, motorRpm: 1755, reducer: REDUCER.ratio, sheaves: 0.09 / 0.0785, pulley: BELT.pulley },
  screw: { power: 11190, rpm: 230 },
  turnhead: { power: 750, ring: 72, pinion: 14, module: 0.0156 },
} as const;
