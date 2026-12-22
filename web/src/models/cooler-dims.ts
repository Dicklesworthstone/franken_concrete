/**
 * Dimensions of the clinker cooler and the kiln hood, for the 5,000 t/d kiln of kiln-dims.ts.
 *
 * From the Holderbank Cement Seminar 2000, "Clinker Coolers" (archive.org, HolderbankCementEngineeringBook): reciprocating
 * grate sloping 0 or 3°, an inclined inlet without moving rows, short air compartments at the inlet and longer ones behind,
 * fan pressures from 45 mbar at the first to 25 mbar at the last, hammer crusher at the discharge, hoppers with a drag chain
 * under the grate. A loading of 35 to 45 t/m² a day is usual for such grates, which gives the area. The sources gave no
 * plate size, stroke or casing for this output: those follow ordinary practice.
 *
 * Line frame: x = 0 half way along the kiln, ground at y = 0, the kiln's lip at x = 36, the viewer on the +z side.
 */
export const COOLER = {
  /** Fixed, steep inlet rows from `inlet` to `from`, then moving and fixed rows in turn up to `to`. */
  inlet: 35.7,
  from: 38.7,
  to: 68.1,
  width: 3.9,
  /** Top of the grate at the start of each part. */
  inletY: 7.0,
  fromY: 5.9,
  slope: 0.0524,
  row: { pitch: 0.3, plates: 13, length: 0.47, thick: 0.045, tilt: 0.1077 },
  /** Travel of the moving rows, and strokes a minute at full output. */
  stroke: 0.13,
  strokesPerMinute: 12,
  /** Rollers under the moving frame: from the kiln's end, pitch, number of pairs, distance from the middle, radius, depth of axle. */
  roller: { x: 41, pitch: 4.2, pairs: 7, z: 1.25, r: 0.14, below: 1.0 },
  /** Where the cylinder's rod pushes on the frame. */
  push: 55.3,
  /** Clinker lies this deep. */
  bed: 0.58,
  /** Length of each air compartment from the inlet, and the pressure of its fan, mbar. */
  compartments: [2.4, 2.6, 3.0, 3.6, 4.4, 5.0, 5.6, 5.8],
  mbar: [45, 45, 42, 38, 34, 30, 27, 25],
  roof: 8.9,
  /** Inside half-width above the grate, and thickness of wall and lining. */
  half: 2.05,
  wall: 0.32,
  crusher: { x: 69.4, y: 3.75, r: 0.6, rpm: 300, discs: 6 },
  hood: { x0: 35.32, x1: 41.0, half: 3.6, top: 15.9 },
  floor: { x0: 41.7, x1: 59.2, z0: -6.4, z1: 7.4, y: 9.45 },
} as const;
/** Height of the grate's surface at a place along the line. */
export const grateY = (x: number) => (x < COOLER.from ? COOLER.inletY - ((x - COOLER.inlet) * (COOLER.inletY - COOLER.fromY)) / (COOLER.from - COOLER.inlet) : COOLER.fromY - (x - COOLER.from) * COOLER.slope);
export const COOLER_AREA = COOLER.width * (COOLER.to - COOLER.inlet);
/** Speed of the clinker layer, m/s, for 5,000 t/d at 1,450 kg/m³. */
export const LAYER_SPEED = 5000 / 86.4 / (1450 * COOLER.width * COOLER.bed);
/** Kilograms: one row of plates with its beam, all that the cylinder moves, and the crusher's rotor. */
export const COOLER_MASS = { row: 390, movingFrame: 23500, rotor: 3900 } as const;
