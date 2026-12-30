import { expect, test } from "bun:test";
import * as THREE from "three";
import { makeCars, REACH, SHADED, WAIST, type CarKind, type Sight } from "./models/cars";
import { cull } from "./models/culled";

const SIZES: Record<CarKind, [long: number, wide: number, high: number]> = { sedan: [4.9, 1.84, 1.445], wagon: [4.7, 1.86, 1.67], pickup: [5.9, 2.0, 1.95], van: [6.0, 2.04, 2.53] };
const one = (kind: CarKind, sight: Sight) => makeCars([{ kind, x: 0, z: 0, yaw: 0 }], sight);
/** All meshes, and those that show something. The others only throw shadows. */
const every = (g: THREE.Group) => g.children.flatMap((c) => c.children) as THREE.InstancedMesh[];
const parts = (g: THREE.Group) => every(g).filter((m) => m.name !== "shadows");

test("a car has the size it says, from near and from afar, and every point of it a direction to face", () => {
  for (const sight of ["near", "street", "far"] as const)
    for (const [kind, [long, wide, high]] of Object.entries(SIZES) as [CarKind, [number, number, number]][]) {
      const { group } = one(kind, sight);
      const all = new THREE.Box3();
      // The shade on the ground reaches past the car.
      for (const m of parts(group)) if (m.count === 1 && m.name !== "shade under it") all.union(m.geometry.computeBoundingBox() ?? m.geometry.boundingBox!);
      const { min, max } = all;
      const name = `${sight} ${kind}`;
      expect(Math.abs(max.z - min.z - long), name).toBeLessThan(0.05);
      // Mirrors stand out at the sides, and near by an aerial on the roof.
      expect(max.x - min.x, name).toBeGreaterThan(wide);
      expect(max.x - min.x, name).toBeLessThan(wide + 0.55);
      expect(Math.abs(max.y - high), name).toBeLessThan(sight === "near" ? 0.09 : 0.06);
      for (const m of parts(group)) {
        const [p, n] = [m.geometry.getAttribute("position"), m.geometry.getAttribute("normal")];
        const v = new THREE.Vector3();
        let bad = 0;
        const used = new Set(m.geometry.index!.array);
        for (const i of used) if (!(Math.abs(v.fromBufferAttribute(n, i).length() - 1) < 1e-3) || !Number.isFinite(p.getX(i) + p.getY(i) + p.getZ(i))) bad++;
        expect(bad, `${name} ${m.name}`).toBe(0);
      }
    }
}, 60_000);

test("one ball holds each car on its wheels, and the larger one the shade under it", () => {
  const [m, p, middle] = [new THREE.Matrix4(), new THREE.Vector3(), new THREE.Vector3(0, WAIST, 0)];
  for (const kind of Object.keys(SIZES) as CarKind[]) {
    let [far, wide] = [0, 0];
    for (const o of every(one(kind, "near").group)) {
      const points = o.geometry.getAttribute("position");
      for (let k = 0; k < o.count; k++) {
        o.getMatrixAt(k, m);
        for (let i = 0; i < points.count; i++) {
          const d = p.fromBufferAttribute(points, i).applyMatrix4(m).distanceTo(middle);
          if (o.name === "shade under it") wide = Math.max(wide, d);
          else far = Math.max(far, d);
        }
      }
    }
    expect(far, kind).toBeLessThan(REACH);
    expect(far, kind).toBeGreaterThan(2.4);
    expect(wide, kind).toBeLessThan(SHADED);
  }
}, 60_000);

test("wheels stand on the ground, and roll by the way the car has gone", () => {
  const { group, move } = one("sedan", "far");
  const wheels = parts(group).find((m) => m.count === 4)!;
  const box = new THREE.Box3();
  const m = new THREE.Matrix4();
  wheels.geometry.computeBoundingBox();
  for (let k = 0; k < 4; k++) {
    wheels.getMatrixAt(k, m);
    box.copy(wheels.geometry.boundingBox!).applyMatrix4(m);
    // The tyre settles by less than a centimetre.
    expect(box.min.y).toBeGreaterThan(-0.012);
    expect(box.min.y).toBeLessThan(0.012);
  }
  // A quarter turn of a wheel of 0.335 m takes the car 0.526 m on, and brings a spoke that stood up to point ahead.
  const spoke = (k: number) => {
    wheels.getMatrixAt(k, m);
    return new THREE.Vector3(0, 1, 0).transformDirection(m);
  };
  for (let i = 1; i <= 10; i++) move(0, 0, ((Math.PI / 2) * 0.335 * i) / 10, 0);
  for (let k = 0; k < 4; k++) expect(spoke(k).z).toBeCloseTo(1, 5);
});

test("the front wheels steer by the bend the car drives", () => {
  const { group, move } = one("wagon", "far");
  const wheels = parts(group).find((m) => m.count === 4)!;
  // Round a circle of 10 m. The wheelbase of 2.70 m asks for 15.1 degrees.
  for (let i = 0; i <= 400; i++) {
    const a = i * 0.005;
    move(0, 10 * Math.cos(a) - 10, 10 * Math.sin(a), -a);
  }
  const m = new THREE.Matrix4();
  const across = (k: number) => {
    wheels.getMatrixAt(k, m);
    const x = new THREE.Vector3(1, 0, 0).transformDirection(m);
    return Math.atan2(-x.z, x.x);
  };
  expect(((across(2) - across(0)) * 180) / Math.PI).toBeCloseTo(-15.1, 1);
});

test("a plain body throws the shadow: as long, as wide and as high as the car that is seen, and on its wheels", () => {
  for (const [kind, [long, wide, high]] of Object.entries(SIZES) as [CarKind, [number, number, number]][]) {
    const [shape, ...more] = every(one(kind, "street").group).filter((m) => m.castShadow);
    expect(more.length).toBe(0);
    shape!.geometry.computeBoundingBox();
    const { min, max } = shape!.geometry.boundingBox!;
    expect(Math.abs(max.z - min.z - long), kind).toBeLessThan(0.05);
    expect(max.x - min.x, kind).toBeGreaterThan(wide);
    expect(max.x - min.x, kind).toBeLessThan(wide + 0.55);
    expect(Math.abs(max.y - high), kind).toBeLessThan(0.06);
    expect(Math.abs(min.y), kind).toBeLessThan(0.012);
  }
  // Near by each part throws its own.
  const near = every(one("van", "near").group);
  expect(near.filter((m) => m.castShadow).every((m) => m.name === "shadows")).toBe(true);
  expect(near.filter((m) => m.castShadow).length).toBeGreaterThan(2);
  expect(every(makeCars([{ kind: "van", x: 0, z: 0, yaw: 0 }], "far", "none").group).some((m) => m.castShadow)).toBe(false);
}, 60_000);

test("a car in view is drawn, and one whose shadow falls where shadows show throws it, each where it stands and in its own paint", () => {
  const kinds: CarKind[] = ["sedan", "van", "pickup", "wagon"];
  const list = Array.from({ length: 80 }, (_, i) => ({ kind: kinds[i % 4]!, x: -200 + i * 5, z: (i % 5) * 9 - 18, yaw: i, color: `#${(i + 1).toString(16).padStart(2, "0")}4060` }));
  const { group, move, paint } = makeCars(list, "far");
  const scene = new THREE.Scene().add(group);
  group.position.set(3, 0, -7);
  const camera = new THREE.PerspectiveCamera(40, 1.6, 0.5, 500);
  const sun = new THREE.DirectionalLight();
  scene.add(sun, sun.target);
  const box = sun.shadow.camera;
  [box.left, box.right, box.bottom, box.top, box.near, box.far] = [-15, 15, -15, 15, 1, 120];
  box.updateProjectionMatrix();
  const [m, color, p] = [new THREE.Matrix4(), new THREE.Color(), new THREE.Vector3()];
  const frustum = (c: THREE.Camera) => new THREE.Frustum().setFromProjectionMatrix(m.multiplyMatrices(c.projectionMatrix, c.matrixWorldInverse));
  const [seen, thrown]: [number[], number[]] = [[], []];
  for (let step = 0; step < 60; step++) {
    // The camera turns round among them, and the lit square wanders the other way.
    const a = step * 0.37;
    camera.position.set(-150 + step * 5, 6, 20 * Math.sin(a));
    camera.rotation.set(-0.1, a, 0, "YXZ");
    camera.updateMatrixWorld();
    sun.target.position.set(150 - step * 5, 0, 0);
    sun.position.copy(sun.target.position).add(new THREE.Vector3(30, 50, 20));
    for (let i = 0; i < list.length; i += 7) move(i, list[i]!.x + step * 0.8, list[i]!.z, list[i]!.yaw);
    // One changes its paint, whether or not it is in view.
    if (step === 20) paint(11, (list[11]!.color = "#ff0000"));
    scene.updateMatrixWorld(true);
    cull(scene, camera, sun);
    const [eye, rays] = [frustum(camera), frustum(box)];
    /** By paint: where the car is drawn. */
    const drawn = new Map<string, THREE.Vector3>();
    const [shadows, wheels]: [THREE.Vector3[], THREE.Vector3[]] = [[], []];
    for (const o of every(group)) {
      expect(o.visible).toBe(o.count > 0);
      const own = o.name === "shadows" ? shadows : o.instanceMatrix.count === 80 ? wheels : undefined;
      for (let i = 0; i < o.count; i++) {
        o.getMatrixAt(i, m);
        const at = new THREE.Vector3().setFromMatrixPosition(m);
        own?.push(at);
        if (!o.instanceColor) continue;
        o.getColorAt(i, color);
        drawn.set(`#${color.getHexString()}`, at);
      }
    }
    for (const [i, car] of list.entries()) {
      const x = car.x + (i % 7 ? 0 : step * 0.8);
      const ball = new THREE.Sphere(p.set(x + 3, 1, car.z - 7), 3);
      const at = drawn.get(car.color);
      if (eye.intersectsSphere(ball)) expect(at, `${car.color} at step ${step}`).toBeDefined();
      if (at) expect(Math.hypot(at.x - x, at.z - car.z)).toBeLessThan(1e-3);
      if (rays.intersectsSphere(ball)) expect(shadows.some((s) => Math.hypot(s.x - x, s.z - car.z) < 1e-3), `shadow of ${i} at step ${step}`).toBe(true);
    }
    // Each car that is drawn has its wheels under it, and no wheel is left behind.
    const sets = group.children[0]!.children.filter((o) => (o as THREE.InstancedMesh).instanceMatrix.count === 80).length;
    expect(wheels.length).toBe(drawn.size * 4 * sets);
    for (const w of wheels) expect([...drawn.values()].some((c) => c.distanceTo(w) < 2.6)).toBe(true);
    seen.push(drawn.size);
    thrown.push(shadows.length);
  }
  expect(Math.min(...seen)).toBeLessThan(20);
  expect(Math.max(...seen)).toBeLessThan(75);
  expect(Math.max(...thrown)).toBeLessThan(30);
}, 60_000);
