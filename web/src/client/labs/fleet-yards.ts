/**
 * Where the yards of the seven plants are. The register that the engine counts from gives a plant's street address, which
 * lies up to a quarter of a mile from its yard. These were read off the aerial photographs of `media/air`: the middle of
 * the lot, which way its trucks leave it, and the drive that they take to the nearest street.
 */
export interface Yard {
  /** Metres east and north of the registered place. */
  x: number;
  y: number;
  /** The way it faces, degrees from south towards east. */
  turn: number;
  /** The drive, from the gate to the edge of the street. */
  out: [x: number, y: number][];
}
export const YARDS: Yard[] = [
  { x: 4, y: 254, turn: -30, out: [[-47, 191], [-78, 156], [-133, 121], [-184, 80]] },
  { x: 156, y: -94, turn: 0, out: [[156, -138]] },
  { x: -31, y: 48, turn: -5, out: [[-33, 5]] },
  { x: 10, y: -10, turn: 60, out: [[42, -31], [58, -43], [92, -46], [124, -54]] },
  { x: 47, y: 62, turn: 6, out: [[51, 18], [60, 6], [80, 3], [150, 10], [172, 0], [180, -25], [187, -50], [190, -70]] },
  { x: -12, y: -203, turn: 194, out: [[-21, -166], [-58, -173], [-80, -171], [-92, -165]] },
  { x: 109, y: -47, turn: -38.5, out: [[56, -18], [30, -10], [12, -2]] },
];
