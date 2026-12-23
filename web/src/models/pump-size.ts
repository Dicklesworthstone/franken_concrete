/**
 * The .16H pump cell of pump.ts, and what it is rated for. Metres and kilograms. No three.js in here, so that the panel's
 * arithmetic and a physics engine's tables can be written from it. The sources are named in pump.ts.
 */
export const CELL = {
  /** Where the frame above stands on the truck, and its slope. */
  y: 0.8,
  z: -7.45,
  slope: 0.131,
  /** Concrete cylinders: bore, stroke and half the distance between them. */
  bore: 0.23,
  stroke: 2.1,
  half: 0.155,
  /** Oil cylinders: bore and rod. */
  driveBore: 0.14,
  driveRod: 0.08,
  /** Water box and oil cylinders along z. */
  waterBox: [2.56, 2.97],
  driveEnd: 5.32,
  /** Shaft of the S-tube above the cylinders, and the swing to either side that lines it up with one of them. */
  shaftY: 0.21,
  swing: Math.atan2(0.155, 0.21),
  /** S-tube: bore where it meets the cylinders and where it leaves, and its length. */
  tubeIn: 0.23,
  tubeOut: 0.18,
  tubeLength: 1.0,
  /** Lever on the shaft that the two plungers push. */
  lever: 0.25,
  /** Agitator shaft, across the hopper. */
  mixer: [0.42, -0.47],
  hopperLitres: 550,
  /** Most strokes in a minute, and most concrete pressure, bar. */
  strokesPerMinute: 31,
  pressure: 85,
} as const;

/** Masses of the moving parts, kg, from their sizes in steel. A ram is its rod, both pistons and the coupling. */
export const CELL_MASS = { ram: 168, sTube: 235, agitator: 48, guard: 26 } as const;
/** One stroke of one ram, m³: strokes a minute times this is the pump's output. */
export const STROKE = (Math.PI / 4) * CELL.bore ** 2 * CELL.stroke;
