import * as THREE from "three";

/**
 * Finds the box and the sphere round a geometry's points, in a small part of the time three.js takes. A mesh without
 * them has them worked out in the first frame that draws it, where the pause shows.
 */
export function bound(g: THREE.BufferGeometry) {
  const at = g.getAttribute("position").array;
  let [x0, y0, z0, x1, y1, z1] = [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity];
  for (let i = 0; i < at.length; i += 3) {
    const x = at[i]!;
    const y = at[i + 1]!;
    const z = at[i + 2]!;
    if (x < x0) x0 = x;
    if (y < y0) y0 = y;
    if (z < z0) z0 = z;
    if (x > x1) x1 = x;
    if (y > y1) y1 = y;
    if (z > z1) z1 = z;
  }
  const { min, max } = (g.boundingBox = new THREE.Box3());
  min.set(x0, y0, z0);
  max.set(x1, y1, z1);
  const { center } = (g.boundingSphere = new THREE.Sphere());
  g.boundingBox.getCenter(center);
  const { x: cx, y: cy, z: cz } = center;
  let far = 0;
  for (let i = 0; i < at.length; i += 3) {
    const x = at[i]! - cx;
    const y = at[i + 1]! - cy;
    const z = at[i + 2]! - cz;
    const d = x * x + y * y + z * z;
    if (d > far) far = d;
  }
  g.boundingSphere.radius = Math.sqrt(far);
}
