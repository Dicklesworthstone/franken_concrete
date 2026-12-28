import { describe, expect, test } from "bun:test";
import { compare } from "../art/under";
import { shareOf } from "./under";
import { MADE } from "./under-works";

describe("the ground under the kiln's works", () => {
  for (const name of ["line", "buildings", "tanker"] as const) {
    test(`${name}: its picture fits the shape it has now (else: bun src/art/under.ts ${name})`, () => {
      const { had, now, off, most, n } = compare(name, MADE[name]);
      expect(had).toEqual(now);
      expect(n).toBeGreaterThan(150);
      expect(off).toBeLessThan(0.012);
      expect(most).toBeLessThan(0.07);
    }, 120_000);
  }

  test("it is dark under the cooler and light out in the yard", () => {
    const { x, z, step, across, dots } = MADE.line;
    const at = (px: number, pz: number) => shareOf(dots[Math.floor((pz - z) / step) * across + Math.floor((px - x) / step)]!);
    expect(at(55, 0)).toBeGreaterThan(0.6);
    expect(at(20, 14)).toBeLessThan(0.35);
    expect(shareOf(dots[0]!)).toBe(0);
  });
});
