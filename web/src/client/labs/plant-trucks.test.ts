import { expect, test } from "bun:test";
import * as THREE from "three";
import { cull } from "../../models/culled";
import { copiesOf, copyAt } from "../../models/gather";
import { mixerParts } from "../../models/mixer";
import { atOnce } from "../../models/slowly";
import { convoy, MIDDLE, REACH } from "./plant-trucks";

const mixer = atOnce(mixerParts({ detail: "light" }));
const meshes = (g: THREE.Object3D) => g.children as THREE.InstancedMesh[];
const at = (x: number, z: number, yaw: number) => new THREE.Matrix4().makeRotationY(yaw).setPosition(x, 0, z);
const middle = (place: THREE.Matrix4) => MIDDLE.clone().applyMatrix4(place);

test("that ball holds the truck, with its chute out to either side and its axle up", () => {
  const [p, m] = [new THREE.Vector3(), new THREE.Matrix4()];
  let far = 0;
  for (const pusher of [0, 1])
    for (const [slope, swing] of [[0, 0], [0.37, 0.9], [0.37, -0.9], [0, 0.4]] as const) {
      mixer.set({ pusher, slope, swing, fold: swing ? 1 : 0, extensions: swing ? 1 : 0, steer: 0.5 });
      mixer.group.updateMatrixWorld(true);
      mixer.group.traverseVisible((o) => {
        if (!(o instanceof THREE.Mesh)) return;
        const points = o.geometry.getAttribute("position");
        for (let k = 0; k < copiesOf(o); k++) {
          copyAt(o, k, m).premultiply(o.matrixWorld);
          for (let i = 0; i < points.count; i++) far = Math.max(far, p.fromBufferAttribute(points, i).applyMatrix4(m).distanceTo(MIDDLE));
        }
      });
    }
  expect(far).toBeLessThan(REACH);
  expect(far).toBeGreaterThan(6);
}, 30_000);

test("trucks in view are drawn where they stand, and the others not at all", () => {
  const many = convoy(mixer, 4);
  const scene = new THREE.Scene().add(many.group);
  const camera = new THREE.PerspectiveCamera(30, 1.6, 0.5, 500);
  /** Where each mesh of the model has its copies when a truck stands at `place`. */
  const parts: THREE.Mesh[] = [];
  mixer.group.traverse((o) => void (o instanceof THREE.Mesh && parts.push(o)));
  const seen = new Set<number>();
  for (let step = 0; step < 40; step++) {
    const places = [0, 1, 2, 3].map((i) => at(i * 22 - 33 + step * 0.4, i % 2 ? 6 : -6, i + step * 0.05));
    // Now and then the camera moves on while the trucks stand still.
    if (step % 3 !== 2) {
      for (const p of places) many.put(p, { distance: step });
      many.shown();
    }
    const told = step % 3 === 2 ? step - 1 : step;
    const stand = [0, 1, 2, 3].map((i) => at(i * 22 - 33 + told * 0.4, i % 2 ? 6 : -6, i + told * 0.05));
    camera.position.set(0, 5, 30);
    camera.rotation.set(0, step * 0.21, 0);
    scene.updateMatrixWorld(true);
    camera.updateMatrixWorld();
    cull(scene, camera);
    const eye = new THREE.Frustum().setFromProjectionMatrix(new THREE.Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse));
    const want = stand.filter((p) => eye.intersectsSphere(new THREE.Sphere(middle(p), REACH)));
    seen.add(want.length);
    const body = parts.findIndex((o) => !(o instanceof THREE.InstancedMesh) && o.visible);
    const drawn = meshes(many.group)[body]!;
    expect(drawn.count).toBe(want.length);
    expect(drawn.visible).toBe(want.length > 0);
    const m = new THREE.Matrix4();
    want.forEach((p, i) => {
      drawn.getMatrixAt(i, m);
      const should = p.clone().multiply(parts[body]!.matrixWorld);
      m.elements.forEach((e, k) => expect(e).toBeCloseTo(should.elements[k]!, 3));
    });
  }
  expect(seen.size).toBeGreaterThan(2);
  // Where they throw shadows of their own, one out of view may still be missed.
  for (const m of meshes(many.group)) m.castShadow = true;
  for (let i = 0; i < 4; i++) many.put(at(i * 22, 0, 0), {});
  many.shown();
  camera.rotation.set(0, Math.PI, 0);
  camera.updateMatrixWorld();
  cull(scene, camera);
  expect(meshes(many.group).some((m) => m.count >= 4)).toBe(true);
}, 30_000);
