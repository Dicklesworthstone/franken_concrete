/**
 * The country round a yard: ground that rises to low hills, woods with a ragged edge and young growth in front of it, and
 * fields between them out to the horizon. Nobody comes near its trees, so they are the coarse ones. Which species grow
 * together is up to the scene; where they stand is made up.
 */
import * as THREE from "three";
import { clamp01, Noise3, rng, smoothstep } from "../../models/maths";
import { AMONG, APART, DISTANT, woodInSteps } from "../../models/scenery";
import { slowly } from "../../models/slowly";
import { SPECIES } from "../../models/species";
import { makeForest, prepareTrees, type ForestOptions, type Placement, type Species } from "../../models/trees";
import { breathe } from "./stage";

/** Trees for a wood's edge, for what stands behind it, and for bushes. */
export const distant = (light: boolean): Record<"edge" | "deep" | "brush", ForestOptions> => ({
  // On the side of the light a tree at the edge keeps its low limbs.
  edge: { ...DISTANT, ...APART, variants: light ? 1 : 2, shadows: false },
  deep: { ...DISTANT, ...AMONG, lod: "speck", variants: 1, shadows: false },
  brush: { ...DISTANT, ...APART, lod: "speck", variants: 1, shadows: false },
});

/** Which species stand where. */
export type Kinds = Record<"edge" | "deep" | "brush", Species[]>;
const woods = (light: boolean, afar = false): ReturnType<typeof distant> => {
  const usual = distant(light);
  if (!afar) return usual;
  const variants = light ? 1 : 2;
  return { edge: { ...usual.deep, variants }, deep: { ...usual.deep, lod: "mote", variants }, brush: { ...usual.brush, lod: "mote" } };
};
/**
 * Has the trees for a country painted and grown. `grow` waits for that too, but a scene that asks for it first of all has
 * the helpers do it while it builds the rest.
 */
export function orderWoods(light: boolean, kinds: Kinds, afar?: boolean) {
  const { edge, deep, brush } = woods(light, afar);
  return Promise.all([prepareTrees(kinds.edge, edge), prepareTrees(kinds.deep, deep), prepareTrees(kinds.brush, brush)]);
}

export interface Hinterland {
  /** Height of the ground at a place, m. */
  height(x: number, z: number): number;
  /** How deep in the woods a place is, m. Below zero, how far from them. */
  inWoods(x: number, z: number): number;
  /** The same as a share, for the ground under the trees. */
  litter(x: number, z: number): number;
  /** Plants the woods, some at a time. */
  grow(light: boolean, kinds: Kinds): Promise<THREE.Group>;
}

export interface HinterlandOptions {
  seed: number;
  /** Height of the level ground in the middle, m, and how far out it stays level. */
  level: number;
  flat: number;
  /** How far a place lies outside all that has to stay open, such as the yard and a view of it, m. */
  off(x: number, z: number): number;
  /** A road through it, if there is one. The hills keep off it, and so do the woods. */
  way?: readonly (readonly [number, number])[];
  /** Ground of its own, in place of these low hills. */
  height?(x: number, z: number): number;
  /** Where the wood closes in spite of the fields, m deep. */
  closed?(x: number, z: number): number;
  /** How far a place lies outside strips that are kept clear by hand, m. */
  keep?(x: number, z: number): number;
  /** Nobody gets within 300 m of the trees, so they are coarser ones, and more hills can have them. */
  afar?: boolean;
  /** Where a phone's reader stands: x, y and z. Its trees beyond 800 m go where they show from there. */
  eye?: readonly [number, number, number];
}

/** The tops of the hills as seen from `eye`, over 150 degrees round the way to the middle. */
function skyline(height: (x: number, z: number) => number, [ex, ey, ez]: readonly [number, number, number]) {
  const [ways, turn, ahead] = [80, 2.6, Math.atan2(-ez, -ex)];
  const tops = Array.from({ length: ways }, (_, i) => {
    const a = ahead + (i / (ways - 1) - 0.5) * turn;
    let [away, steep] = [0, -Infinity];
    for (let d = 500; d < 2100; d += 40) {
      const s = (height(ex + Math.cos(a) * d, ez + Math.sin(a) * d) - ey) / d;
      if (s > steep) [away, steep] = [d, s];
    }
    return { a, away, steep };
  });
  return {
    /** Places along it, `apart` metres from one to the next, in rows on this side of the top and beyond it. */
    *along(apart: number, rows: readonly number[], seed: number): Generator<[x: number, z: number]> {
      const r = rng(seed);
      for (const row of rows)
        for (let a = tops[0]!.a; a < tops[ways - 1]!.a; ) {
          const { away } = tops[Math.round(((a - tops[0]!.a) / turn) * (ways - 1))]!;
          const d = away + row + (r() - 0.5) * 16;
          yield [ex + Math.cos(a) * d, ez + Math.sin(a) * d];
          a += (apart * (0.6 + 0.8 * r())) / away;
        }
    },
    /** Whether the hill in front covers what stands at a place and reaches up to `top`. */
    hides(x: number, z: number, top: number): boolean {
      const [dx, dz] = [x - ex, z - ez];
      const off = Math.atan2(dz, dx) - tops[0]!.a;
      const way = tops[Math.round((((off % 6.28319) + 6.28319) % 6.28319) / turn * (ways - 1))];
      const d = Math.hypot(dx, dz);
      return !!way && d > way.away + 60 && (top - ey) / d < way.steep;
    },
  };
}

export function hinterland({ seed, level, flat, off, way = [], height: own, closed, keep, afar, eye }: HinterlandOptions): Hinterland {
  const noise = new Noise3(seed);
  const height = own ?? ((x: number, z: number) => {
    const far = Math.hypot(x, z);
    return level + (far < flat ? 0 : smoothstep(flat, flat + 850, far) * smoothstep(24, 210, awayFrom(way, x, z)) * (34 + 46 * noise.fbm(x / 480, 2, z / 480, 4)));
  });
  const inWoods = (x: number, z: number) => {
    const wave = 15 * noise.fbm(x / 46, 7, z / 46, 3);
    const field = Math.max(170 * (0.08 - noise.fbm(x / 200 + 3, 5, z / 200, 2)), closed?.(x, z) ?? -Infinity);
    return Math.min(Math.min(off(x, z), field) + wave, awayFrom(way, x, z) - 13 + wave * 0.4, (keep?.(x, z) ?? Infinity) + wave * 0.2);
  };
  return {
    height,
    inWoods,
    litter: (x, z) => clamp01(inWoods(x, z) / 9 + 0.4),
    async grow(light, kinds) {
      const group = new THREE.Group();
      const { edge, deep, brush } = woods(light, afar);
      await orderWoods(light, kinds, afar);
      // Their low limbs hide what stands behind them, so a row or two of the finer trees is enough.
      const [rim, near] = [9, afar ? 480 : 340];
      const plant = async (trees: Placement[], options: ForestOptions) => {
        if (!trees.length) return;
        // The near ones first, and the depth of the wood after its edge: what they cover isn't painted then.
        const stand = makeForest(trees.sort((a, b) => Math.hypot(a.x, a.z) - Math.hypot(b.x, b.z)), options).group;
        if (options === deep) stand.traverse((o) => void (o.renderOrder = 1));
        group.add(stand);
        await breathe();
      };
      await plant(await slowly(woodInSteps({ apart: light ? 10.5 : 8, reach: near, mix: kinds.edge, seed: seed + 1, height, size: [0.62, 1], where: (x, z) => { const d = inWoods(x, z); return d > 1 && d < rim; }, inside: inWoods })), edge);
      const behind = (x: number, z: number) => inWoods(x, z) >= (Math.hypot(x, z) < near ? rim : 3);
      if (afar) {
        // Beyond 800 m fewer and wider ones do. On a phone they stand closer where the sky is behind them.
        const line = light && eye ? skyline(height, eye) : undefined;
        await plant(await slowly(woodInSteps({ apart: light ? 21 : 13.5, reach: 800, mix: kinds.deep, seed: seed + 2, height, size: [0.85, 1.12], where: behind, inside: inWoods })), deep);
        const beyond = await slowly(woodInSteps({ apart: light ? 34 : 22, reach: light ? 1300 : 1700, mix: kinds.deep, seed: seed + 4, height, size: [1, 1.2], where: (x, z) => Math.hypot(x, z) > 800 && behind(x, z) && !line?.hides(x, z, height(x, z) + 26) }));
        if (line) {
          const r = rng(seed + 5);
          for (const [x, z] of line.along(15, [-14, 6], seed + 6)) {
            const species = kinds.deep[Math.floor(r() * kinds.deep.length)]!;
            if (Math.hypot(x, z) > 780 && behind(x, z)) beyond.push({ species, x, z, y: height(x, z), height: SPECIES[species].height * (0.86 + 0.3 * r()), yaw: r() * 6.28 });
          }
        }
        await plant(beyond.map((q) => ({ ...q, crown: q.height! * 0.42 })), deep);
      } else await plant(await slowly(woodInSteps({ apart: light ? 21 : 15.5, reach: light ? 620 : 820, mix: kinds.deep, seed: seed + 2, height, size: [0.85, 1.12], where: behind, inside: inWoods })), deep);
      // Bushes in clumps: many stems from the ground, which a sapling sunk to its lowest limbs looks like.
      const low = await slowly(woodInSteps({ apart: light ? 6 : 3.8, reach: afar ? 420 : 260, mix: kinds.brush, seed: seed + 3, height, size: [0.09, 0.34], where: (x, z) => Math.abs(inWoods(x, z) - 1) < 4.4 + 9 * noise.fbm(x / 21, 11, z / 21, 2) }));
      await plant(low.map((t) => ({ ...t, y: t.y! - t.height! * 0.2, crown: t.height! * 0.45 })), brush);
      return group;
    },
  };
}

/** How far a place lies from a line of points, m. */
export function awayFrom(line: readonly (readonly [number, number])[], x: number, z: number): number {
  let least = Infinity;
  for (let i = 1; i < line.length; i++) {
    const [[ax, az], [bx, bz]] = [line[i - 1]!, line[i]!];
    const [dx, dz] = [bx - ax, bz - az];
    const t = clamp01(((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz || 1));
    least = Math.min(least, Math.hypot(x - ax - t * dx, z - az - t * dz));
  }
  return least;
}
