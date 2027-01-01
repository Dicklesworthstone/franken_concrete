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
  /** Bare ground beyond the concrete that its trucks cross, in circles, as far as the photographs show it. */
  bare?: [x: number, y: number, r: number][];
  /** A line that its concrete ends at, where a freeway passes its corner: which way is out, and how far from the chute, m, in the plant's own frame. */
  cut?: [x: number, z: number, far: number];
  /** Metres of the drive over which a truck comes from its place, and those over which it goes back to one. */
  turns: [out: number, home: number];
}
export const YARDS: Yard[] = [
  { x: 4, y: 254, turn: -30, out: [[-17, 217], [-47, 191], [-78, 156], [-133, 121], [-184, 80]], bare: [[-20, 211, 17]], turns: [42, 16] },
  { x: 156, y: -94, turn: 0, out: [[156, -138]], turns: [50, 56] },
  { x: -31, y: 48, turn: -5, out: [[-33, 5]], cut: [0.2165, -0.9763, 42.2], turns: [50, 56] },
  { x: 10, y: -10, turn: 60, out: [[42, -31], [58, -43], [92, -46], [124, -54]], bare: [[47, -32, 13]], turns: [36, 24] },
  { x: 47, y: 62, turn: 6, out: [[51, 23], [58, 9], [80, 3], [150, 10], [172, 0], [180, -25], [187, -50], [190, -70]], bare: [[45, 17, 13], [62, 13, 15]], turns: [46, 8] },
  { x: -12, y: -203, turn: 194, out: [[-21, -166], [-58, -173], [-80, -171], [-92, -165]], turns: [50, 48] },
  { x: 109, y: -47, turn: -38.5, out: [[65, -54], [51, -37], [30, -12], [12, -2]], bare: [[80, -77, 14], [62, -62, 20], [47, -34, 13]], turns: [46, 32] },
];
