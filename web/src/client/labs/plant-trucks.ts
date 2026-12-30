/**
 * The mixers of the plant: their way in from the road, round to the back of the line, under the chute and out again, and
 * all of them drawn as one. Every part of a single truck is an instanced mesh with a copy for each truck.
 *
 * Metres and seconds. The chute is over the origin and a truck under it faces +z.
 */
import * as THREE from "three";
import { culled, Watch } from "../../models/culled";
import { copiesOf, copyAt, gathering, shadowOnly, silhouette } from "../../models/gather";
import { type Mixer, MIXER, mixerParts, type MixerPose } from "../../models/mixer";
import { slowly } from "../../models/slowly";
import { breathe, mix } from "./stage";

/* ---------- The way round ---------- */

/** The public road's middle, half a lane, and the drive that comes in from it. */
export const ROAD = { z: 68, lane: 1.8, drive: 26, end: 420 } as const;
/** Where the origin of a truck stands to have its hopper under the chute, and the distance to the one behind. */
export const UNDER = 4.75;
const APART = 14;
/** The tandem, which follows the way while the front wheels steer. */
const REAR = (MIXER.driveZ[0] + MIXER.driveZ[1]) / 2;
const BASE = MIXER.steerZ - REAR;
const STEP = 0.5;
const CORNER = 13;
const { way, chute } = (() => {
  // Straight runs and corners from the road in the east, round behind the plant, and out to the road in the west.
  const lane = ROAD.z - ROAD.lane;
  const legs: [length: number, bend: number][] = [
    [ROAD.end - ROAD.drive - CORNER, 0],
    [(CORNER * Math.PI) / 2, -1 / CORNER],
    [lane - CORNER + 25, 0],
    [CORNER * Math.PI, 1 / CORNER],
    [25 + lane - CORNER, 0],
    [(CORNER * Math.PI) / 2, -1 / CORNER],
    [ROAD.end, 0],
  ];
  const rows: [x: number, z: number, heading: number, bend: number][] = [];
  let [x, z, heading, chute] = [ROAD.end as number, lane, -Math.PI / 2, 0];
  legs.forEach(([length, bend], i) => {
    const n = Math.round(length / STEP);
    const d = length / n;
    // The last leg but two starts 25 m behind the chute.
    if (i === 4) chute = (rows.length + (25 + UNDER + REAR) / d) * STEP;
    for (let k = 0; k < n; k++) {
      rows.push([x, z, heading, bend]);
      heading += (bend * d) / 2;
      x += Math.sin(heading) * d;
      z += Math.cos(heading) * d;
      heading += (bend * d) / 2;
    }
  });
  // The driver takes a few metres to wind the wheel on and off.
  const soft = rows.map((_, i) => {
    let sum = 0;
    for (let k = -6; k <= 6; k++) sum += rows[Math.min(rows.length - 1, Math.max(0, i + k))]![3];
    return sum / 13;
  });
  return { way: rows.map((r, i) => [r[0], r[1], r[2], soft[i]!] as const), chute };
})();
const LONG = (way.length - 1) * STEP;
/** The way, for the ground under it. */
export const ROUTE = way.filter((_, i) => i % 3 === 0);

/** Metres covered in some seconds from a standstill: 10 mph through the yard, then up to 30 on the road. */
const YARD_WAY = 84;
function pullOut(t: number): number {
  if (t <= 0) return 0;
  const [a, slow, fast] = [0.6, 4.5, 13];
  const t1 = slow / a;
  const d1 = (slow * t1) / 2;
  if (t < t1) return (a * t * t) / 2;
  const t2 = t1 + (YARD_WAY - d1) / slow;
  if (t < t2) return d1 + slow * (t - t1);
  const u = Math.min(t - t2, (fast - slow) / a);
  return YARD_WAY + slow * u + (a * u * u) / 2 + fast * Math.max(0, t - t2 - (fast - slow) / a);
}
/** The same from one place in the line to the next. */
function moveUp(t: number): number {
  const [a, v] = [0.45, 2.4];
  const [ramp, whole] = [v / a, APART / v + v / a];
  if (t <= 0) return 0;
  if (t >= whole) return APART;
  return t < ramp ? (a * t * t) / 2 : t > whole - ramp ? APART - (a * (whole - t) ** 2) / 2 : v * (t - ramp / 2);
}
/**
 * How far along its way each of the four trucks is, `t` seconds after the last water went into the first of them. In line:
 * 0 is under the chute, 1 and 2 wait behind it, and 3 is out on a job and comes back during the round.
 */
export function placeOf(role: number, t: number): number {
  if (role === 0) return chute + pullOut(t - 6);
  if (role === 1) return chute - APART + moveUp(t - 12);
  if (role === 2) return chute - 2 * APART + moveUp(t - 15);
  return chute - 2 * APART - pullOut(58 - t);
}

/* ---------- Drawn together ---------- */

export interface Spot {
  x: number;
  z: number;
  /** Turn about y: 0 faces +z. */
  yaw: number;
}
export interface Trucks {
  group: THREE.Group;
  /** Poses the trucks on the way one after another, then `shown` draws them. Off either end of it a truck is left out. */
  drive(along: number, pose: Partial<MixerPose>): void;
  shown(): void;
}
interface Part {
  from: THREE.Mesh;
  to: THREE.InstancedMesh;
  /** Copies in use in this frame, where each is, and which truck it belongs to. */
  used: number;
  all: Float32Array;
  whose: Uint8Array;
}
/** A ball round this point of a truck, and this large, holds it in any pose, with the shade under it, m. */
export const [MIDDLE, REACH] = [new THREE.Vector3(0, 2, -2.4), 10.5];
/** Copies of one truck, each in a pose of its own. */
export interface Convoy {
  group: THREE.Group;
  /** Poses one more truck of this frame, of `count` at most. */
  put(place: THREE.Matrix4, pose: Partial<MixerPose>): void;
  /** Draws those that were put since the last time. */
  shown(): void;
}
export function convoy(model: Mixer, count: number): Convoy {
  const group = new THREE.Group();
  const [one, own] = [new THREE.Matrix4(), new THREE.Matrix4()];
  const parts: Part[] = [];
  model.group.traverse((o) => {
    if (!(o instanceof THREE.Mesh)) return;
    const to = new THREE.InstancedMesh(o.geometry, o.material, (o instanceof THREE.InstancedMesh ? o.instanceMatrix.count : 1) * count);
    to.receiveShadow = true;
    // Their bounds would have to follow every move.
    to.frustumCulled = false;
    to.instanceMatrix.setUsage(THREE.DynamicDrawUsage);
    group.add(to);
    parts.push({ from: o, to, used: 0, all: new Float32Array(to.count * 16), whose: new Uint8Array(to.count) });
  });
  const spots = Array.from({ length: count }, () => new THREE.Vector3());
  const watch = new Watch();
  /** How many trucks there are in this frame, and which of them the meshes hold, a bit for each. */
  let [trucks, held] = [0, -1];
  // Only those in view go to the graphics card, unless they throw their own shadows.
  culled.set(group, (eyes) => {
    if (parts[0]?.to.castShadow) return;
    watch.aim(group, eyes);
    let want = 0;
    for (let i = 0; i < trucks; i++) if (watch.seen(spots[i]!, REACH)) want |= 1 << i;
    if (want === held) return;
    held = want;
    for (const { to, all, whose, used } of parts) {
      let n = 0;
      for (let k = 0; k < used; k++) if (want & (1 << whose[k]!)) to.instanceMatrix.array.set(all.subarray(k * 16, k * 16 + 16), n++ * 16);
      to.count = n;
      to.visible = n > 0;
      to.instanceMatrix.needsUpdate = true;
    }
  });
  /** Whether the next truck is the first of a new frame. */
  let fresh = true;
  const begin = () => {
    if (!fresh) return;
    trucks = 0;
    for (const p of parts) p.used = 0;
  };
  const seen = (o: THREE.Object3D | null): boolean => !o || (o.visible && seen(o.parent));
  return {
    group,
    put(place, pose) {
      begin();
      fresh = false;
      spots[trucks]!.copy(MIDDLE).applyMatrix4(place);
      model.set(pose);
      model.group.updateMatrixWorld(true);
      for (const p of parts) {
        if (!seen(p.from)) continue;
        one.multiplyMatrices(place, p.from.matrixWorld);
        for (let k = 0, n = copiesOf(p.from); k < n; k++) {
          p.whose[p.used] = trucks;
          copyAt(p.from, k, own).premultiply(one).toArray(p.all, p.used++ * 16);
        }
      }
      trucks++;
    },
    shown() {
      begin();
      fresh = true;
      held = -1;
      // Until the stage says who looks, all of them are there.
      for (const { to, all, used } of parts) {
        to.instanceMatrix.array.set(all.subarray(0, used * 16));
        to.count = used;
        to.visible = true;
        to.instanceMatrix.needsUpdate = true;
      }
    },
  };
}
/**
 * `count` trucks for the way, and some that stand elsewhere all day. A coarse truck, as one shape, throws the shadows for
 * all of them, which costs a tenth of what their own parts would.
 */
export async function makeTrucks(count: number, detail: "full" | "light", standing: Spot[]): Promise<Trucks> {
  const coarse = await slowly(mixerParts({ detail: "light" }));
  await breathe();
  const model = await slowly(mixerParts({ detail: detail === "light" ? "near" : "middle" }));
  const group = new THREE.Group();
  const many = (g: THREE.BufferGeometry, m: THREE.Material | THREE.Material[], n: number) => {
    const to = new THREE.InstancedMesh(g, m, n);
    to.receiveShadow = true;
    // Their bounds would have to follow every move.
    to.frustumCulled = false;
    group.add(to);
    return to;
  };
  const shades = many(await slowly(silhouette(coarse.group)), [], standing.length + count);
  shadowOnly(shades);
  shades.castShadow = true;
  shades.receiveShadow = false;
  await breathe();
  const [place, one, own] = [new THREE.Matrix4(), new THREE.Matrix4(), new THREE.Matrix4()];

  /* The ones on the way. */
  const moving = convoy(model, count);
  group.add(moving.group);

  /* The ones that stand still, each in the few meshes that are left when nothing on it moves. */
  coarse.set({ driver: false });
  await slowly(gathering(coarse.group, { moving: new Set(), bending: new Set() }));
  coarse.group.updateMatrixWorld(true);
  const spots = standing.map((s) => new THREE.Matrix4().makeRotationY(s.yaw).setPosition(s.x, 0, s.z));
  coarse.group.traverseVisible((o) => {
    if (!(o instanceof THREE.Mesh)) return;
    const each = copiesOf(o);
    const to = many(o.geometry, o.material, each * spots.length);
    spots.forEach((spot, i) => {
      one.multiplyMatrices(spot, o.matrixWorld);
      for (let k = 0; k < each; k++) to.setMatrixAt(i * each + k, copyAt(o, k, own).premultiply(one));
    });
  });
  spots.forEach((spot, i) => shades.setMatrixAt(i, spot));

  const rolled: Partial<MixerPose> = {};
  let out = 0;
  return {
    group,
    drive(along, pose) {
      if (along <= 0 || along >= LONG) return;
      const at = Math.min(way.length - 2, Math.floor(along / STEP));
      const [a, b, k] = [way[at]!, way[at + 1]!, along / STEP - at];
      const heading = mix(a[2], b[2], k);
      const [s, c] = [Math.sin(heading), Math.cos(heading)];
      place.makeRotationY(heading).setPosition(mix(a[0], b[0], k) - REAR * s, 0, mix(a[1], b[1], k) - REAR * c);
      rolled.steer = Math.atan(BASE * mix(a[3], b[3], k));
      rolled.distance = along;
      moving.put(place, Object.assign(rolled, pose));
      shades.setMatrixAt(spots.length + out++, place);
    },
    shown() {
      moving.shown();
      shades.count = spots.length + out;
      shades.instanceMatrix.needsUpdate = true;
      out = 0;
    },
  };
}
