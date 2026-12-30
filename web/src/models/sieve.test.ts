import { expect, test } from "bun:test";
import * as THREE from "three";
import { cull } from "./culled";
import { Sieve, sifted } from "./sieve";

const box = () => new THREE.BoxGeometry(1, 1, 1);
/** Ten boxes in a row along x, ten metres apart, each with a copy half a metre to either side. */
function row(casts: boolean) {
  const group = new THREE.Group();
  const mesh = new THREE.InstancedMesh(box(), new THREE.MeshBasicMaterial({ side: THREE.DoubleSide }), 20);
  mesh.castShadow = casts;
  group.add(mesh);
  const sieve = new Sieve(group, 10);
  const copies = sieve.take(mesh, 2);
  const m = new THREE.Matrix4();
  const at = (i: number, z = 0) => {
    sieve.ball(i, i * 10, 0, z, 2);
    for (const k of [0, 1]) copies.put(i * 2 + k, m.makeTranslation(i * 10 + k - 0.5, 0, z));
  };
  for (let i = 0; i < 10; i++) at(i);
  const scene = new THREE.Scene().add(group);
  const camera = new THREE.PerspectiveCamera(20, 1, 0.1, 100);
  const look = (x: number, sun?: THREE.DirectionalLight) => {
    camera.position.set(x, 0, 30);
    scene.updateMatrixWorld(true);
    camera.updateMatrixWorld();
    cull(scene, camera, sun);
  };
  const places = (o: THREE.InstancedMesh) => Array.from({ length: o.visible ? o.count : 0 }, (_, i) => (o.getMatrixAt(i, m), m.elements[12]!));
  return { group, mesh, copies, at, look, places, dark: group.children.find((c) => c.name === "shadows") as THREE.InstancedMesh | undefined };
}

test("all copies are there until somebody looks, and then those in view, each thing with all that belongs to it", () => {
  const { mesh, look, places } = row(false);
  expect(places(mesh).length).toBe(20);
  look(0);
  expect(places(mesh)).toEqual([-0.5, 0.5]);
  look(50);
  expect(places(mesh)).toEqual([49.5, 50.5]);
  look(500);
  expect(places(mesh)).toEqual([]);
  look(90);
  expect(places(mesh)).toEqual([89.5, 90.5]);
});

test("what is moved or painted out of view is where and what it should be when it comes back", () => {
  const { mesh, copies, at, look, places } = row(false);
  look(0);
  at(7, 5);
  for (const k of [14, 15]) copies.paint(k, new THREE.Color("#ff0000"));
  expect(places(mesh)).toEqual([-0.5, 0.5]);
  look(70);
  expect(places(mesh)).toEqual([69.5, 70.5]);
  const [m, color] = [new THREE.Matrix4(), new THREE.Color()];
  mesh.getMatrixAt(1, m);
  mesh.getColorAt(1, color);
  expect([m.elements[14]!, color.getHexString()]).toEqual([5, "ff0000"]);
  look(30);
  mesh.getColorAt(0, color);
  expect(color.getHexString()).toBe("ffffff");
});

test("shadows are thrown by another mesh, open to both sides like the first, for what the sun reaches", () => {
  const { mesh, dark, look, places } = row(true);
  expect(mesh.castShadow).toBe(false);
  expect(dark!.castShadow).toBe(true);
  expect((dark!.material as THREE.Material).side).toBe(THREE.DoubleSide);
  const sun = new THREE.DirectionalLight();
  sun.position.set(80, 40, 0);
  sun.target.position.set(80, 0, 0);
  sun.updateMatrixWorld();
  sun.target.updateMatrixWorld();
  const c = sun.shadow.camera;
  [c.left, c.right, c.bottom, c.top, c.near, c.far] = [-4, 4, -4, 4, 1, 100];
  c.updateProjectionMatrix();
  look(0, sun);
  expect(places(mesh)).toEqual([-0.5, 0.5]);
  expect(places(dark!)).toEqual([79.5, 80.5]);
  // The renderer draws nothing of it in the picture itself, and leaves the shape as it was.
  const none = undefined as never;
  const range = { ...dark!.geometry.drawRange };
  dark!.onBeforeRender(none, none, none, dark!.geometry, none, none);
  expect(dark!.geometry.drawRange.count).toBe(-1);
  dark!.onAfterRender(none, none, none, dark!.geometry, none, none);
  expect(dark!.geometry.drawRange).toEqual(range);
});

test("a mesh of things that stand still finds out by itself how large they are and where", () => {
  const shape = new THREE.BoxGeometry(1, 6, 1).translate(0, 3, 0);
  const mesh = new THREE.InstancedMesh(shape, new THREE.MeshBasicMaterial(), 6);
  const m = new THREE.Matrix4();
  for (let i = 0; i < 6; i++) mesh.setMatrixAt(i, m.makeScale(1, i === 3 ? 3 : 1, 1).setPosition(i * 20, 0, 0));
  const scene = new THREE.Scene().add(sifted(mesh));
  const camera = new THREE.PerspectiveCamera(10, 1, 0.1, 100);
  const at = (x: number, y: number) => {
    camera.position.set(x, y, 30);
    scene.updateMatrixWorld(true);
    camera.updateMatrixWorld();
    cull(scene, camera);
    return Array.from({ length: mesh.visible ? mesh.count : 0 }, (_, i) => (mesh.getMatrixAt(i, m), m.elements[12]!));
  };
  expect(at(20, 3)).toEqual([20]);
  // Fifteen metres up only the tall one reaches into the picture.
  expect(at(60, 16)).toEqual([60]);
  expect(at(80, 16)).toEqual([]);
});
