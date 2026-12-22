/** For the studio only: a shape with the size, axles and weight of a loaded mixer truck, to put on a bridge. */
import * as THREE from "three";
import { bake, box, cyl, lathe, mats, node } from "./kit";

export function standIn() {
  const group = new THREE.Group();
  const [frame, white, rubber] = [mats.dark(), mats.white(), mats.rubber()];
  /** Metres from the middle of the truck, and kilograms: 32 t on a steer axle, a lift axle and a tandem. */
  const axles: [number, number][] = [
    [5.0, 8200],
    [-0.6, 5800],
    [-2.9, 9000],
    [-4.3, 9000],
  ];
  box(group, frame, 10.8, 0.32, 0.9, -0.2, 0.95, 0);
  box(group, white, 2.1, 1.9, 2.4, 3.9, 2.1, 0);
  box(group, white, 1.3, 1.1, 2.0, 5.5, 1.5, 0);
  for (const [x] of axles) for (const z of [-1.02, 1.02]) cyl(group, rubber, 0.52, 0.36, x, 0.52, z, { axis: "z", seg: 24 });
  const drum = node(group, -1.1, 2.55, 0);
  drum.rotation.z = Math.PI / 2 - 0.2;
  lathe(
    drum,
    white,
    [
      [0.5, -3.1],
      [1.15, -2.1],
      [1.2, 0.2],
      [0.55, 3.0],
      [0.62, 3.1],
    ],
    0,
    0,
    0,
    { seg: 28 },
  );
  const baked = bake(group, { mudTop: 1.6 });
  const out = new THREE.Group();
  out.add(baked);
  out.traverse((o) => (o.castShadow = o.receiveShadow = true));
  return {
    group: out,
    axles,
    /** Drives toward +x at `x` along and `z` across a road of the given height. */
    place(x: number, z: number, height: (x: number) => number) {
      const [a, b] = [height(x - 4), height(x + 4)];
      out.position.set(x, height(x), z);
      out.rotation.z = Math.atan2(b - a, 8);
    },
  };
}
