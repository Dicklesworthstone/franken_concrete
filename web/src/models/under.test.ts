import { describe, expect, test } from "bun:test";
import { SUBJECTS, under, type Named } from "../art/under";
import { MADE } from "./under-made";
import { letter, shareOf } from "./under";

test("a share survives being written as a letter", () => {
  for (const v of [0, 0.013, 0.25, 0.5, 0.77, 1]) expect(Math.abs(shareOf(letter(v)) - v)).toBeLessThan(0.0081);
});

describe("the ground under a machine", () => {
  for (const name of Object.keys(SUBJECTS) as Named[]) {
    test(`${name}: its picture fits the shape it has now (else: bun src/art/under.ts ${name})`, () => {
      const had = MADE[name];
      const { dot, ...now } = under(name);
      const { dots, ...rest } = had;
      expect(rest).toEqual(now);
      expect(dots.length).toBe(rest.across * rest.along);
      // Some dots from all over, with fewer rays than the picture was made with.
      let [off, most, n] = [0, 0, 0];
      for (let k = 7; k < dots.length; k += Math.ceil(dots.length / 211)) {
        const by = Math.abs(shareOf(dots[k]!) - dot(k % rest.across, Math.floor(k / rest.across), 256));
        [off, most, n] = [off + by, Math.max(most, by), n + 1];
      }
      expect(n).toBeGreaterThan(150);
      expect(off / n).toBeLessThan(0.012);
      expect(most).toBeLessThan(0.07);
    }, 120_000);
  }

  test("under a truck it is dark, beside it light, and past the edge nothing is taken", () => {
    const { x, z, step, across, dots } = MADE.mixer;
    const at = (px: number, pz: number) => shareOf(dots[Math.floor((pz - z) / step) * across + Math.floor((px - x) / step)]!);
    expect(at(0, -3.2)).toBeGreaterThan(0.9);
    expect(at(2.2, -3.2)).toBeGreaterThan(0.1);
    expect(at(2.2, -3.2)).toBeLessThan(0.45);
    expect(shareOf(dots[0]!)).toBe(0);
    expect(shareOf(dots.at(-1)!)).toBe(0);
  });
});
