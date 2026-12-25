import { expect, test } from "bun:test";
import * as THREE from "three";
import { lands } from "./models/tree-shade";

/** Toward the sun, for a height in degrees and a sun that stands in the west. */
const west = (rise: number) => new THREE.Vector3(-Math.cos((rise * Math.PI) / 180), Math.sin((rise * Math.PI) / 180), 0);

test("a tip 20 m up throws its shadow as far as the height of the sun says", () => {
  for (const rise of [15, 34, 60]) {
    const [x, z] = lands(5, 20, 7, west(rise), () => 0)!;
    expect(x - 5).toBeCloseTo(20 / Math.tan((rise * Math.PI) / 180), 6);
    expect(z).toBeCloseTo(7, 9);
  }
});

test("the shadow is shorter uphill and longer downhill", () => {
  const rise = 34;
  const slope = 0.2;
  const tan = Math.tan((rise * Math.PI) / 180);
  // On a plane that climbs by `s` a metre the ray and the ground meet after h / (tan + s).
  const up = lands(0, 20, 0, west(rise), (x) => slope * x)!;
  const down = lands(0, 20, 0, west(rise), (x) => -slope * x)!;
  expect(up[0]).toBeCloseTo(20 / (tan + slope), 6);
  expect(down[0]).toBeCloseTo(20 / (tan - slope), 6);
});

test("a ray that never meets the ground leaves no shadow, and what lies under the ground has its own place", () => {
  expect(lands(0, 20, 0, west(5), (x) => -0.2 * x)).toBeUndefined();
  expect(lands(3, -1, 4, west(34), () => 0)).toEqual([3, 4]);
});
