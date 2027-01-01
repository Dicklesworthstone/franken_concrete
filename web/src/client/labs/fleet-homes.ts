/**
 * The cars that stand on the drives along a truck's way. How many a household has, how many of them somebody drives to work
 * and when those leave is the Census Bureau's count for the county (`data/traffic.py`), so that a street is full in the early
 * morning and half empty at ten. Every house here has a garage for two, and we put one car of each household into it.
 */
import * as THREE from "three";
import { type CarKind, carsInSteps, PAINTS, type Parked, sizeOf } from "../../models/cars";
import { carsStanding, type Standing } from "../../models/cars-far";
import type { Counts } from "../../records";
import { chance } from "./fleet-cars";
import { MIX, shining } from "./fleet-others";

/** A car's place on a drive: metres east, up and south, its turn about the vertical (0 faces south), and how much the drive climbs ahead of it. */
export interface Home {
  x: number;
  y: number;
  z: number;
  yaw: number;
  climb: number;
  kind: CarKind;
  look: number;
  /** When somebody drives it to work, minutes after midnight, or never. */
  leave?: number;
  /** Whether it is there. That is settled when the truck comes near, so that none goes before one's eyes. */
  stands?: boolean;
}

/** The body that its owner likes. */
export function kindOf(look: number): CarKind {
  let [k, left] = [0, look];
  while (k < MIX.length - 1 && (left -= MIX[k]![1]) > 0) k++;
  return MIX[k]![0];
}
/** The cars of one household that have no room in its garage, each with the minute at which it leaves for work if it does. The three numbers say which house it is. */
export function carsOf({ homes }: Pick<Counts, "homes">, a: number, b: number, c: number): { look: number; leave?: number }[] {
  let left = chance(a, b, c) * homes.cars.reduce((sum, n) => sum + n, 0);
  let many = homes.cars.findIndex((n) => (left -= n) < 0);
  if (many < 0) many = homes.cars.length - 1;
  return Array.from({ length: Math.max(0, many - 1) }, (_, k) => {
    const own = (what: number) => chance(a * 31 + k, b, c * 7 + what);
    if (own(1) >= homes.work) return { look: own(0) };
    let who = own(2) * homes.leave.reduce((sum, [, n]) => sum + n, 0);
    const q = Math.max(0, homes.leave.findIndex(([, n]) => (who -= n) < 0));
    const [from, till] = [homes.leave[q]![0], homes.leave[q + 1]?.[0] ?? 1440];
    return { look: own(0), leave: from + own(3) * (till - from) };
  });
}
/** Whether a car stands at home at a minute of the day. Who leaves at night comes back the next day. */
export const isHome = ({ homes }: Pick<Counts, "homes">, leave: number | undefined, minute: number) => leave === undefined || (((minute - leave) % 1440) + 1440) % 1440 >= homes.away;

export interface Homes {
  readonly group: THREE.Group;
  /**
   * Puts out the cars round a truck at `x`, `z`, those near the camera in full and the others plainer. `all` are the places
   * on the ground that is up. With `anew` the clock has jumped, and it is settled again who is there.
   */
  show(all: Iterable<readonly Home[]>, minute: number, x: number, z: number, eye: THREE.Vector3, anew: boolean): void;
}

/** How far round the truck they are drawn, and how near the camera one is drawn in full and no longer, m. Further off lies haze. */
const [REACH, CLOSE, LOOSE] = [430, 85, 100];

export function* homesInSteps(counts: Counts, sky: Record<"uSky" | "uDim", THREE.IUniform>, light: boolean): Generator<void, Homes> {
  const [fine, plain] = light ? [6, 70] : [30, 320];
  const room = (many: number) => MIX.flatMap(([kind, share]) => Array.from({ length: Math.ceil(share * many + 1.5 * Math.sqrt(share * many)) }, () => kind));
  /* In full. */
  const list: Parked[] = room(fine).map((kind) => ({ kind, x: 0, z: 0, yaw: 0 }));
  const near = yield* carsInSteps(list, light ? "far" : "street", "plain");
  const AWAY = -4000;
  list.forEach((_, i) => near.move(i, 0, 0, 0, AWAY));
  const free = new Map(MIX.map(([kind]) => [kind, list.flatMap((p, i) => (p.kind === kind ? [i] : []))]));
  const held = new Map<Home, number>();
  yield;
  /* The others, in two meshes for each kind: its lacquer and the rest. */
  const far = carsStanding(room(plain).map((kind): Standing => ({ kind, x: 0, y: AWAY, z: 0, yaw: 0, color: new THREE.Color("#fff") })));
  const lots = new Map(MIX.map(([kind]) => [kind, (far.children as THREE.InstancedMesh[]).filter((m) => m.name === `standing ${kind}`)]));
  const most = new Map([...lots].map(([kind, [m]]) => [kind, m!.count]));
  for (const m of far.children as THREE.InstancedMesh[]) m.frustumCulled = false;
  const group = new THREE.Group().add(near.group, far);
  group.name = "cars at home";
  shining(group, sky.uSky, sky.uDim);

  const [at, turn, place, one] = [new THREE.Matrix4(), new THREE.Euler(0, 0, 0, "YXZ"), new THREE.Quaternion(), new THREE.Vector3(1, 1, 1)];
  const [spot, color] = [new THREE.Vector3(), new THREE.Color()];
  const paint = (h: Home) => PAINTS[Math.floor(h.look * 997) % PAINTS.length]!;
  /** The middle of their own small map, so that the graphics card works with short numbers. */
  let [ox, oz] = [NaN, NaN];
  const round: [far: number, home: Home][] = [];
  return {
    group,
    show(all, minute, x, z, eye, anew) {
      if (!(Math.hypot(x - ox, z - oz) < 300)) {
        [ox, oz] = [x, z];
        group.position.set(ox, 0, oz);
        group.updateMatrixWorld(true);
        // Those that are out keep their bodies, which are somewhere else on the new map.
        for (const [h, i] of held) near.move(i, h.x - ox, h.z - oz, h.yaw, h.y, h.climb);
      }
      round.length = 0;
      for (const some of all)
        for (const h of some) {
          const d = Math.hypot(h.x - x, h.z - z);
          if (d > REACH) {
            if (d > REACH + 60) h.stands = undefined;
            continue;
          }
          if (anew) h.stands = undefined;
          if ((h.stands ??= isHome(counts, h.leave, minute))) round.push([Math.hypot(h.x - eye.x, h.y - eye.y, h.z - eye.z), h]);
        }
      round.sort((a, b) => a[0] - b[0]);
      /* Who is near enough to be drawn in full. */
      const close = new Set(round.slice(0, fine).flatMap(([d, h]) => (d < (held.has(h) ? LOOSE : CLOSE) ? [h] : [])));
      for (const [h, i] of held) {
        if (close.has(h)) continue;
        held.delete(h);
        free.get(h.kind)!.push(i);
        near.move(i, 0, 0, 0, AWAY);
      }
      for (const h of close) {
        if (held.has(h)) continue;
        const i = free.get(h.kind)!.pop();
        if (i === undefined) continue;
        held.set(h, i);
        near.paint(i, paint(h));
        near.move(i, h.x - ox, h.z - oz, h.yaw, h.y, h.climb);
      }
      /* Everybody else. */
      const many = new Map(MIX.map(([kind]) => [kind, 0]));
      for (const [, h] of round) {
        const k = many.get(h.kind)!;
        if (held.has(h) || k >= most.get(h.kind)!) continue;
        many.set(h.kind, k + 1);
        at.compose(spot.set(h.x - ox, h.y, h.z - oz), place.setFromEuler(turn.set(-h.climb, h.yaw, 0)), one);
        lots.get(h.kind)!.forEach((m, which) => {
          m.setMatrixAt(k, at);
          if (!which) m.setColorAt(k, color.set(paint(h)));
        });
      }
      for (const [kind, meshes] of lots)
        for (const m of meshes) {
          m.count = many.get(kind)!;
          m.instanceMatrix.needsUpdate = true;
          if (m.instanceColor) m.instanceColor.needsUpdate = true;
        }
    },
  };
}

/** How long a car of this kind is, m, for who looks whether it fits. */
export const longOf = (kind: CarKind) => sizeOf(kind).long;
