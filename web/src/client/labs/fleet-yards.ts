/**
 * Where the yards of the seven plants are. The register that the engine counts from gives a plant's street address, which
 * lies up to a quarter of a mile from its yard. These were read off the aerial photographs of `media/air`: the middle of
 * the lot, which way its trucks leave it, and the way they take to the street that the engine's routes start on.
 */
export interface Yard {
  /** Metres east and north of the registered place. */
  x: number;
  y: number;
  /** The way it faces, degrees from south towards east. */
  turn: number;
  /** From the gate to the street. */
  out: [x: number, y: number][];
}
export const YARDS: Yard[] = [
  { x: 4, y: 254, turn: -30, out: [[-47, 191], [-78, 156], [-133, 121], [-184, 80], [-150, 45], [-112, 16], [-52, -2]] },
  { x: 156, y: -94, turn: 0, out: [[156, -138]] },
  { x: -31, y: 48, turn: -5, out: [[-33, 5]] },
  { x: 3, y: 0, turn: 160, out: [[18, 46], [48, 84]] },
  { x: 47, y: 62, turn: 6, out: [[51, 18]] },
  { x: -12, y: -203, turn: 194, out: [[-26, -160], [-54, -153], [-138, -177], [-210, -197], [-210, -53], [-110, -25], [-50, -13]] },
  { x: 109, y: -47, turn: -38.5, out: [[56, -18], [2, -8]] },
];
