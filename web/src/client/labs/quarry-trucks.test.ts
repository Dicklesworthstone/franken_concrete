import { expect, test } from "bun:test";
import * as THREE from "three";
import { linkageOf, reachOf } from "../../models/excavator";
import { HAULER } from "../../models/haul-truck";
import { atOnce } from "../../models/slowly";
import { hill } from "./kiln-works";
import { quarryInSteps } from "./quarry";
import { haulage } from "./quarry-trucks";

const h = haulage(hill);
const frames = h.group.children[0] as THREE.InstancedMesh;
const m = new THREE.Matrix4();
/** Where the middle of truck `i` is: halfway between its axles. */
const middle = (i: number) => {
  frames.getMatrixAt(i, m);
  return new THREE.Vector3(0, 1.5, HAULER.wheelbase / 2).applyMatrix4(m);
};

test("each stretch of the round begins where the last one ended", () => {
  h.legs.forEach((l, i) => {
    const before = h.legs.at(i - 1)!.at.at(-1)!;
    expect(before.distanceTo(l.at[0]!)).toBeLessThan(0.1);
  });
});

test("the road is a road: 14 % at the steepest, and on the rock that is drawn", () => {
  const rock = atOnce(quarryInSteps(hill, false, h.muck));
  rock.updateMatrixWorld();
  const ray = new THREE.Raycaster();
  for (const { at } of h.legs) {
    let rises = 0;
    for (let i = 5; i < at.length; i++) {
      const [a, b] = [at[i - 5]!, at[i]!];
      rises = Math.max(rises, Math.abs(b.y - a.y) / Math.hypot(b.x - a.x, b.z - a.z));
    }
    expect(rises).toBeLessThan(0.14);
    for (let i = 0; i < at.length; i += 24) {
      ray.set(at[i]!.clone().setY(300), new THREE.Vector3(0, -1, 0));
      const hit = ray.intersectObject(rock)[0];
      if (hit) expect(Math.abs(at[i]!.y - hit.point.y)).toBeLessThan(0.6);
    }
  }
});

test("trucks meet, wait and follow without touching, and never jump", () => {
  const last = [0, 1, 2].map(() => new THREE.Vector3());
  let nearest = Infinity;
  for (let t = 0; t < h.round; t += 0.5) {
    h.drive(t);
    const now = [0, 1, 2].map(middle);
    now.forEach((p, i) => {
      // 7.5 m/s at the most, and a little more in the middle of a truck that turns.
      if (t) expect(p.distanceTo(last[i]!)).toBeLessThan(5);
      last[i]!.copy(p);
      for (let j = 0; j < i; j++) nearest = Math.min(nearest, p.distanceTo(now[j]!));
    });
  }
  // They pass side by side, 8.2 m from middle to middle, and are 6.7 m wide.
  expect(nearest).toBeGreaterThan(7.4);
});

test("the excavator's cylinders stay within what a rod can do, and its pins stay joined", () => {
  const strokes = Array.from({ length: 200 }, (_, i) => linkageOf(i / 10));
  for (const key of ["lift", "crowd", "curl"] as const) {
    const all = strokes.map((s) => s[key]);
    // A rod no longer than its barrel: the longest is less than twice the shortest.
    expect(Math.max(...all) / Math.min(...all)).toBeLessThan(1.95);
  }
  for (const s of strokes) expect(s.open).toBeLessThan(1e-6);
  expect(reachOf(13.6)).toBeGreaterThan(8);
});
