import { expect, test } from "bun:test";
import * as THREE from "three";
import { makeCars, type CarKind, type Sight } from "./models/cars";

const SIZES: Record<CarKind, [long: number, wide: number, high: number]> = { sedan: [4.9, 1.84, 1.445], wagon: [4.7, 1.86, 1.67], pickup: [5.9, 2.0, 1.95], van: [6.0, 2.04, 2.53] };
const one = (kind: CarKind, sight: Sight) => makeCars([{ kind, x: 0, z: 0, yaw: 0 }], sight);
const parts = (g: THREE.Group) => g.children as THREE.InstancedMesh[];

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
