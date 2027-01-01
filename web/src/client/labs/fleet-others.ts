/** The other cars round the truck that the camera rides along with. Who drives where is worked out in `fleet-cars.ts`, and here they are drawn. */
import * as THREE from "three";
import { type CarKind, carsInSteps, PAINTS, type Parked, sizeOf } from "../../models/cars";
import type { Counts } from "../../records";
import { type Car, type Mixer, streetsOf, traffic } from "./fleet-cars";
import { M } from "./fleet-land";
import type { meets, Net } from "./fleet-net";

/** What people drive in Texas, roughly: the share of each body. */
export const MIX: readonly (readonly [CarKind, number])[] = [["pickup", 0.3], ["wagon", 0.35], ["sedan", 0.27], ["van", 0.08]];
/** Where those wait that nobody drives: too far down to be seen, m. */
const AWAY = -4000;

export interface Others {
  readonly group: THREE.Group;
  /** Moves everybody on to `second` of the scene's clock, round a place in metres east and north. */
  step(second: number, x: number, y: number, mixers: readonly Mixer[]): void;
  /** Puts everybody where they are by now. `height` says how high a road lies at a place, in units of the map. */
  show(height: (x: number, y: number, street: number, share: number) => number): void;
  /** Where each one is, in units of the map, the turn about the vertical, how much the road climbs ahead, and how long and half as wide it is, m. */
  each(say: (x: number, y: number, z: number, turn: number, climb: number, long: number, half: number) => void): void;
}

/**
 * Lacquer and glass give back some of the sky over them: 4 % of it from straight above, and more the flatter one looks at
 * them (Schlick's formula for a layer with an index of refraction of 1.5). Without it a black car is a hole in the street.
 */
export function shining(group: THREE.Group, sky: THREE.IUniform, dim: THREE.IUniform) {
  const made = new Map<THREE.Material, THREE.Material>();
  group.traverse((o) => {
    if (!(o instanceof THREE.Mesh) || Array.isArray(o.material) || !["lacquer", "car glass"].includes(o.material.name)) return;
    const was = o.material as THREE.Material;
    let now = made.get(was);
    if (!now) {
      now = was.clone();
      now.onBeforeCompile = (shader) => {
        Object.assign(shader.uniforms, { uSky: sky, uDim: dim });
        shader.fragmentShader = shader.fragmentShader
          .replace("#include <common>", "#include <common>\nuniform vec3 uSky; uniform float uDim;")
          .replace("#include <lights_fragment_end>", `#include <lights_fragment_end>
  {
    float flat_ = pow(1.0 - clamp(dot(normal, geometryViewDir), 0.0, 1.0), 5.0);
    float high = dot(reflect(-geometryViewDir, normal), normalize((viewMatrix * vec4(0.0, 1.0, 0.0, 0.0)).xyz));
    // The sky is brighter low down than overhead, and under that stand houses and trees.
    totalEmissiveRadiance += uSky * uDim * (0.04 + 0.96 * flat_) * smoothstep(-0.05, 0.3, high) * mix(1.7, 0.8, clamp(high, 0.0, 1.0));
  }`);
      };
      now.customProgramCacheKey = () => `shining ${was.name}`;
      made.set(was, now);
    }
    o.material = now;
  });
}

export function* othersInSteps(net: Net, joints: ReturnType<typeof meets>, counts: Counts, sky: Record<"uSky" | "uDim", THREE.IUniform>, light: boolean): Generator<void, Others> {
  const [far, room] = light ? [240, 26] : [520, 90];
  const road = traffic(yield* streetsOf(net, joints, counts), far, room);
  // A few more of each kind than its share, because chance doesn't keep to shares.
  const list: Parked[] = MIX.flatMap(([kind, share]) => Array.from({ length: Math.ceil(share * room + 1.5 * Math.sqrt(share * room)) }, () => ({ kind, x: 0, z: 0, yaw: 0 })));
  const made = yield* carsInSteps(list, light ? "far" : "street", "plain");
  shining(made.group, sky.uSky, sky.uDim);
  made.group.name = "traffic";
  made.group.scale.setScalar(M);
  list.forEach((_, i) => made.move(i, 0, 0, 0, AWAY));
  const free = new Map(MIX.map(([kind]) => [kind, list.flatMap((p, i) => (p.kind === kind ? [i] : []))]));
  const held = new Map<Car, number>();
  const seen = new Set<Car>();
  /** The middle of their own small map, so that the graphics card works with short numbers. */
  let [ox, oy, last] = [NaN, NaN, NaN];

  /** A body of the kind that its driver likes, or of another one while those are all out. */
  const take = (car: Car) => {
    let [k, left] = [0, car.look];
    while (k < MIX.length - 1 && (left -= MIX[k]![1]) > 0) k++;
    for (let j = 0; j < MIX.length; j++) {
      const i = free.get(MIX[(k + j) % MIX.length]![0])!.pop();
      if (i === undefined) continue;
      made.paint(i, PAINTS[Math.floor(car.look * 997) % PAINTS.length]!);
      held.set(car, i);
      return i;
    }
    return undefined;
  };
  const places: [number, number, number, number, number, number, number][] = [];
  return {
    group: made.group,
    step(second, x, y, mixers) {
      const dt = clamp(second - last);
      last = second;
      road.step(dt, second, x, y, mixers);
      if (!(Math.hypot(x - ox, y - oy) < 300)) {
        [ox, oy] = [x, y];
        made.group.position.set(ox * M, 0, -oy * M);
        made.group.updateMatrixWorld(true);
      }
    },
    show(height) {
      seen.clear();
      for (const car of road.cars) seen.add(car);
      for (const [car, i] of held) {
        if (seen.has(car)) continue;
        held.delete(car);
        free.get(list[i]!.kind)!.push(i);
        made.move(i, 0, 0, 0, AWAY);
      }
      places.length = 0;
      for (const car of road.cars) {
        const i = held.get(car) ?? take(car);
        if (i === undefined) continue;
        const at = (d: number) => height(car.x + car.dx * d, car.y + car.dy * d, car.street, Math.min(1, Math.max(0, car.share + car.grade * d)));
        const [front, back] = [at(1.4), at(-1.4)];
        const turn = Math.atan2(car.dx, -car.dy);
        const up = (front + back) / 2;
        made.move(i, car.x - ox, oy - car.y, turn, up / M, Math.atan2((front - back) / M, 2.8));
        const { long, half } = sizeOf(list[i]!.kind);
        places.push([car.x * M, up, -car.y * M, turn, (at(16) - up) / (16 * M), long, half]);
      }
    },
    each(say) {
      for (const p of places) say(...p);
    },
  };
}
/** What goes by of the scene's clock in one picture, s. Nobody drives through a jump of it. */
const clamp = (dt: number) => (dt > 0 ? Math.min(dt, 0.6) : 0);
