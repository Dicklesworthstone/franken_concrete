/**
 * The middle of Pittsburgh at true scale, for any scene that stands in it: hills, rivers, streets, buildings and trees
 * from the public record that `records.ts` names. Meters throughout: x east, y up from the rivers' pool, z south, from an
 * origin that the scene chooses.
 *
 *   const pgh = await city(await records.load("pittsburgh"), { light: r.detail === "light", origin: [3571, 2085] });
 *   r.scene.add(pgh.group);
 *   openAir(r);
 *   r.always(pgh.flow);
 */
import * as THREE from "three";
import { POOL } from "../../models/bridge";
import { slowly } from "../../models/slowly";
import { type City, points } from "../../records";
import { houses, towers } from "./city-blocks";
import { away, ground, survey, type Survey, type XY } from "./city-ground";
import { within } from "./city-parts";
import { trees, type View } from "./city-trees";
import { MIRRORED } from "./city-water";
import type { Room } from "./stage";

export interface Pittsburgh {
  /** Holds the map's own meters: x east, y up from the map's floor, z south. Add to it what is given in them. */
  group: THREE.Group;
  survey: Survey;
  /** A place on the map as the scene has it, some meters above the ground. */
  at(x: number, y: number, up?: number): THREE.Vector3;
  /** Height of whatever stands at a place, m above the map's floor: to keep a camera out of walls. */
  roof(x: number, y: number): number;
  /**
   * Makes the ground and the trees round a place fine enough to stand near, `half` meters to each side. What it returns
   * lets the trees go again, for when nobody looks there any more. Given the view of it, in the map's meters, whole woods
   * are grown, and nothing in its way.
   */
  close(x: number, y: number, half: number, view?: View): Promise<() => void>;
  /** Takes away the trees in the way of a view. What it returns puts them back. */
  open(view: View): () => void;
  /** Share of the windows with a light on. */
  lamps: { value: number };
  /** Moves the rivers on by some seconds. */
  flow(seconds: number): void;
}

interface Options {
  light: boolean;
  /** Where the scene's zero lies on the map. */
  origin: XY;
  /** The camera goes to places all over the map, and `close` is given the view of each. */
  visits?: boolean;
}
export async function city(record: City, o: Options): Promise<Pittsburgh> {
  const s = await slowly(survey(record));
  const land = await slowly(ground(s, o.light));
  const lamps = { value: 0.1 };
  const built = [...(await slowly(towers(s, lamps, o.light))), ...(await slowly(houses(s, lamps, o.light)))];
  const wood = await slowly(trees(s, o.light));
  await wood.ready(!!o.visits);
  const roof = await slowly(roofs(s));
  const group = new THREE.Group();
  const [ox, oy] = o.origin;
  group.position.set(-ox, -POOL, oy);
  group.add(...land.parts, ...built, ...wood.parts);
  return {
    group,
    survey: s,
    at: (x, y, up = 0) => new THREE.Vector3(x - ox, s.land(x, y) - POOL + up, oy - y),
    roof,
    async close(x, y, half, view) {
      // The trees first, which show from farther away.
      const back = await slowly(wood.near(x, y, half, view));
      await slowly(land.close(x, y, half));
      return back;
    },
    open: wood.open,
    lamps,
    flow: land.flow,
  };
}

/** The tops of buildings and trees over a grid of 8 m, or the ground between them, m above the map's floor. */
function* roofs(s: Survey): Generator<void, (x: number, y: number) => number> {
  const [size, cols, rows] = [8, Math.ceil(s.city.wide / 8), Math.ceil(s.city.tall / 8)];
  const top = new Float32Array(cols * rows);
  const put = (c: number, r: number, y: number) => {
    if (c >= 0 && r >= 0 && c < cols && r < rows) top[r * cols + c] = Math.max(top[r * cols + c]!, y);
  };
  for (const h of s.houses) put(Math.floor(h.x / size), Math.floor(h.y / size), s.land(h.x, h.y) + h.high);
  let n = 0;
  for (const t of s.city.towers) {
    if (++n % 60 === 0) yield;
    const v = points(t, 1);
    const [xs, ys] = [v.map((p) => p[0]), v.map((p) => p[1])];
    const y0 = s.land(xs[0]!, ys[0]!) + t[0]!;
    for (let r = Math.floor(Math.min(...ys) / size); r <= Math.max(...ys) / size; r++)
      for (let c = Math.floor(Math.min(...xs) / size); c <= Math.max(...xs) / size; c++) {
        const [x, y] = [(c + 0.5) * size, (r + 0.5) * size];
        if (v.some(([ax, ay], i) => Math.hypot(ax - x, ay - y) < size || away([x, y], [ax, ay], v[(i + 1) % v.length]!) < size) || within([x, y], v)) put(c, r, y0);
      }
  }
  return (x: number, y: number) => {
    const [c, r] = [Math.floor(x / size), Math.floor(y / size)];
    const own = c >= 0 && r >= 0 && c < cols && r < rows ? top[r * cols + c]! : 0;
    return Math.max(own, s.land(x, y) + (s.cover(x, y) > 0.5 ? 14 : 0));
  };
}

/** Shows something of a scene's own in the rivers, as the land and the larger buildings are on a computer. */
export const mirrored = (o: THREE.Object3D) => o.traverse((c) => c.layers.enable(MIRRORED));

/** Sees to the horizon however near the camera is to its subject, under a sky that reaches as far. */
export function openAir(r: Room, far = 45_000) {
  if (r.air) {
    r.air.sky.scale.setScalar(far);
    mirrored(r.air.sky);
    mirrored(r.air.sun);
  }
  r.scene.onBeforeRender = (_, __, camera) => {
    if (camera !== r.camera) return;
    r.camera.far = far;
    r.camera.updateProjectionMatrix();
  };
}
