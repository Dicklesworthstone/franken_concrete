import type { Painted } from "./foliage";
import type { Lod, Species } from "./species";

/** A shape as plain numbers, which one thread can hand to another. */
export interface Shape {
  /** Each with how many numbers a corner takes. */
  attributes: Record<string, [Float32Array, number]>;
  index: Uint16Array | Uint32Array;
}
/** One tree in one level of detail. */
export interface Grown {
  wood: Shape;
  leaf: Shape;
}

/**
 * Where painted leaves and bark come from, and grown trees. The site sets these to helpers that work beside the scene.
 * Without them, or when one fails, `trees.ts` paints and grows for itself.
 */
export const painters: {
  paint?: (species: Species, fine: boolean) => Promise<Painted>;
  grow?: (species: Species, seed: number, lod: Lod, open: boolean) => Promise<Grown>;
} = {};
