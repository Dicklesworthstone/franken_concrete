import { expect, test } from "bun:test";
import * as THREE from "three";
import { STRIDE, makeStanding, walking } from "./standing";

/** The lowest point of a body, in metres over the ground. */
function lowest(body: THREE.Object3D): number {
  let low = Infinity;
  const at = new THREE.Vector3();
  body.updateMatrixWorld(true);
  body.traverse((o) => {
    if (!(o instanceof THREE.Mesh)) return;
    const points = o.geometry.getAttribute("position") as THREE.BufferAttribute;
    for (let i = 0; i < points.count; i++) low = Math.min(low, at.fromBufferAttribute(points, i).applyMatrix4(o.matrixWorld).y);
  });
  return low;
}

test("whoever walks keeps a sole on the ground, and no toe goes into it", () => {
  const steps = 24;
  for (const who of [0, 2] as const) {
    const walker = makeStanding({ who, pose: "walk", street: who === 2 });
    for (let i = 0; i < steps; i++) {
      walker.set(walking((i / steps) * STRIDE));
      const low = lowest(walker.group);
      expect(low).toBeGreaterThan(-0.006);
      expect(low).toBeLessThan(0.012);
    }
  }
});
