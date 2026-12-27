import { expect, test } from "bun:test";
import { atOnce } from "./slowly";
import { fresnel, SHADE, throughInSteps } from "./sun-through";
import { VESSEL } from "./vessel";

const GRID = [336, 156] as const;
const SUN = (22 * Math.PI) / 180;
const R = VESSEL.r + VESSEL.wall;
const along = (i: number) => SHADE.from + ((i + 0.5) / GRID[0]) * SHADE.long;
const across = (j: number) => ((j + 0.5) / GRID[1] - 0.5) * SHADE.wide;
const middle = (light: Float32Array, i: number) => (light[(GRID[1] / 2) * GRID[0] + i]! + light[(GRID[1] / 2 - 1) * GRID[0] + i]!) / 2;

test("what a surface sends back is Fresnel's share", () => {
  expect(fresnel(1, 1, 1.333)).toBeCloseTo((0.333 / 2.333) ** 2, 6);
  // At Brewster's angle only half the light, the part across the plane, is sent back at all.
  const brewster = Math.cos(Math.atan(1.333));
  expect(fresnel(brewster, 1, 1.333)).toBeCloseTo(((1 - 1.333 ** 2) / (1 + 1.333 ** 2)) ** 2 / 2, 6);
  expect(fresnel(Math.cos((49 * Math.PI) / 180), 1.333, 1)).toBe(1);
});

test("a cylinder of water gathers the sun as the laws of refraction say", () => {
  const light = atOnce(throughInSteps(0.53, SUN, GRID));
  // In plan, slanting rays bend as if the index were Bravais' and not the water's own. The middle ones meet at the focus.
  const n = Math.sqrt(1.333 ** 2 - Math.sin(SUN) ** 2) / Math.cos(SUN);
  const focus = (n * R) / (2 * (n - 1));
  const cos = Math.cos(SUN);
  const kept = (1 - fresnel(cos, 1, 1.49)) * (1 - fresnel(Math.sqrt(1 - (1 - cos * cos) / 1.333 ** 2), 1.333, 1));
  // Behind it no others cross the middle, so a beam's width gives its light: (2 - n) / n of it is left at the far wall.
  for (const a of [0.65, 0.7, 0.8, 0.9, 1]) {
    const wide = (((2 - n) / n) * (a - focus)) / (focus - R);
    const seen = middle(light, Math.round(((a - SHADE.from) / SHADE.long) * GRID[0] - 0.5));
    expect(Math.abs(seen / (kept / wide) - 1)).toBeLessThan(0.06);
  }
});

test("no light is made, and open ground is left alone", () => {
  for (const level of [0.05, 0.17, 0.53, 0.8]) {
    const light = atOnce(throughInSteps(level, SUN, GRID));
    let [taken, given, shaded] = [0, 0, 0];
    light.forEach((k, at) => {
      expect(k).toBeGreaterThan(-1e-5);
      if (k < 1) taken += 1 - k;
      else given += k - 1;
      const [a, b] = [along(at % GRID[0]), across(Math.floor(at / GRID[0]))];
      if (a > R && Math.abs(b) < R && (a - Math.sqrt(R * R - b * b)) * Math.tan(SUN) < VESSEL.h + VESSEL.base) shaded++;
    });
    expect(given).toBeLessThan(taken);
    expect(taken).toBeLessThan(shaded * 1.02);
  }
  // The clear wall above the water takes little: two passes at 8 % and a bit.
  const empty = atOnce(throughInSteps(0.03, SUN, GRID));
  const far = Math.round(((1.2 - SHADE.from) / SHADE.long) * GRID[0]);
  expect(middle(empty, far)).toBeGreaterThan(0.8);
  expect(middle(empty, far)).toBeLessThan(0.88);
});
