/** A forest leaves out the trees that nobody sees, and only those. */
import { expect, test } from "bun:test";
import * as THREE from "three";
import { cull } from "./models/culled";
import { rng } from "./models/maths";
import { makeForest, type Placement } from "./models/trees";

test("a tree in view is drawn, and one whose shadow falls where shadows show throws it", () => {
  const r = rng(5);
  const placements: Placement[] = Array.from({ length: 400 }, (_, i) => ({ species: i % 3 ? "redoak" : "sycamore", x: (r() - 0.5) * 600, z: (r() - 0.5) * 600, height: 9 + r() * 9 }));
  const forest = makeForest(placements, { variants: 2, lod: "speck" });
  const scene = new THREE.Scene().add(forest.group);
  const camera = new THREE.PerspectiveCamera(35, 1.6, 1, 900);
  const sun = new THREE.DirectionalLight();
  scene.add(sun, sun.target);
  const box = sun.shadow.camera;
  [box.left, box.right, box.bottom, box.top, box.near, box.far] = [-60, 60, -60, 60, 1, 600];
  box.updateProjectionMatrix();
  const m = new THREE.Matrix4();
  const frustum = (c: THREE.Camera) => new THREE.Frustum().setFromProjectionMatrix(m.multiplyMatrices(c.projectionMatrix, c.matrixWorldInverse));
  const places = (count: (o: THREE.InstancedMesh) => number) => {
    const at = new Set<string>();
    for (const o of forest.group.children as THREE.InstancedMesh[])
      for (let i = 0; i < count(o); i++) {
        o.getMatrixAt(i, m);
        at.add(`${m.elements[12]!.toFixed(1)},${m.elements[14]!.toFixed(1)}`);
      }
    return at;
  };
  /** Copies that the shadow pass draws of a mesh: the renderer calls these two round it. */
  const dark = (o: THREE.InstancedMesh) => {
    const all = o.count;
    const none = undefined as never;
    o.onBeforeShadow(none, none, none, none, none, none, none);
    const some = o.count;
    o.onAfterShadow(none, none, none, none, none, none, none);
    expect(o.count).toBe(all);
    return some;
  };
  const [drawn, thrown]: [number[], number[]] = [[], []];
  for (let step = 0; step < 50; step++) {
    camera.position.set(120 * Math.sin(step * 0.13), 30, 120 * Math.cos(step * 0.13));
    camera.rotation.set(-0.15, step * 0.29, 0, "YXZ");
    camera.updateMatrixWorld();
    sun.target.position.set(140 * Math.cos(step * 0.2), 0, 90 * Math.sin(step * 0.2));
    sun.position.copy(sun.target.position).add(new THREE.Vector3(120, 160, 60));
    scene.updateMatrixWorld(true);
    cull(scene, camera, sun);
    const [eye, rays] = [frustum(camera), frustum(box)];
    const [seen, dim] = [places((o) => (o.visible ? o.count : 0)), places((o) => (o.visible ? dark(o) : 0))];
    for (const p of placements) {
      const own = new THREE.Sphere(new THREE.Vector3(p.x, p.height! / 2, p.z), p.height! * 0.5);
      const key = `${p.x.toFixed(1)},${p.z.toFixed(1)}`;
      if (eye.intersectsSphere(own)) expect(seen.has(key), `tree at ${key}, step ${step}`).toBe(true);
      if (rays.intersectsSphere(own)) expect(dim.has(key), `shadow of ${key}, step ${step}`).toBe(true);
    }
    drawn.push(seen.size);
    thrown.push(dim.size);
  }
  expect(Math.max(...drawn)).toBeLessThan(260);
  expect(Math.max(...thrown)).toBeLessThan(130);
  forest.dispose();
}, 60_000);

test("in a scene with a sun of its own, which nobody tells of, every tree in view throws its shadow", () => {
  const r = rng(7);
  const placements: Placement[] = Array.from({ length: 120 }, () => ({ species: "redoak", x: (r() - 0.5) * 400, z: (r() - 0.5) * 400, height: 9 + r() * 9 }));
  const forest = makeForest(placements, { variants: 1, lod: "speck" });
  const scene = new THREE.Scene().add(forest.group);
  const camera = new THREE.PerspectiveCamera(35, 1.6, 1, 900);
  const none = undefined as never;
  for (let step = 0; step < 12; step++) {
    camera.position.set(120 * Math.sin(step * 0.5), 30, 120 * Math.cos(step * 0.5));
    camera.rotation.set(-0.15, step * 0.5, 0, "YXZ");
    camera.updateMatrixWorld();
    scene.updateMatrixWorld(true);
    cull(scene, camera);
    let drawn = 0;
    for (const o of forest.group.children as THREE.InstancedMesh[]) {
      if (!o.visible) continue;
      const all = o.count;
      drawn += all;
      o.onBeforeShadow(none, none, none, none, none, none, none);
      expect(o.count, `step ${step}`).toBe(all);
      o.onAfterShadow(none, none, none, none, none, none, none);
      expect(o.count, `step ${step}`).toBe(all);
    }
    expect(drawn).toBeGreaterThan(0);
  }
  forest.dispose();
}, 60_000);
