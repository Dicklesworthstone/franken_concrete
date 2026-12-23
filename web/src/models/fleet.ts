/**
 * Several mixer trucks for the price of one: a single truck is built, and the others share its geometry. To move one of
 * them, the pose is worked out on the first and copied over, joint by joint. That takes a mixer whose parts keep their
 * shape, so one that was made with `cut` cannot be copied.
 */
import * as THREE from "three";
import { v3 } from "./kit";
import { mixerParts, TRAVEL, type MixerOptions, type MixerPose } from "./mixer";

export interface Fleet {
  trucks: THREE.Group[];
  /** Poses truck `i`. What is left out stands as it does on the road. */
  set(i: number, pose: Partial<MixerPose>): void;
  /** The end of truck `i`'s chute, and the way it points, in the truck's frame. */
  mouth(i: number): { at: THREE.Vector3; along: THREE.Vector3 };
}

export function* fleetInSteps(count: number, options: Omit<MixerOptions, "cut"> = {}): Generator<void, Fleet> {
  const model = yield* mixerParts(options);
  const joints = (g: THREE.Object3D) => {
    const all: THREE.Object3D[] = [];
    g.traverse((o) => void all.push(o));
    return all;
  };
  const nodes = joints(model.group);
  const copies = Array.from({ length: count }, () => {
    const group = model.group.clone(true);
    return { group, own: joints(group), mouth: { at: v3(), along: v3() } };
  });
  return {
    trucks: copies.map((c) => c.group),
    set(i, change) {
      const c = copies[i]!;
      model.set({ ...TRAVEL, ...change });
      nodes.forEach((from, k) => {
        if (!k) return;
        const to = c.own[k]!;
        to.visible = from.visible;
        if (from.matrixAutoUpdate) {
          to.position.copy(from.position);
          to.quaternion.copy(from.quaternion);
          to.scale.copy(from.scale);
        } else {
          to.matrix.copy(from.matrix);
          to.matrixWorldNeedsUpdate = true;
        }
        if (!(from instanceof THREE.InstancedMesh)) return;
        const [a, b] = [from.instanceMatrix, (to as THREE.InstancedMesh).instanceMatrix];
        b.array.set(a.array);
        b.needsUpdate = true;
        (to as THREE.InstancedMesh).count = from.count;
      });
      c.mouth.at.copy(model.where.mouth);
      c.mouth.along.copy(model.where.along);
    },
    mouth: (i) => copies[i]!.mouth,
  };
}
