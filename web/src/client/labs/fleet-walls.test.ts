/** Checks how roofs are moved in from their edge, and which way their faces look. */
import { expect, test } from "bun:test";
import { faces, inset } from "./fleet-walls";

// Against the clock from above, with south at +z.
const HALL = [[0, 0], [40, 0], [40, -25], [0, -25]] as const;
const area = (ring: readonly (readonly [number, number])[]) => ring.reduce((sum, [x, z], i) => sum + (ring[(i + 1) % ring.length]![0] * z - x * ring[(i + 1) % ring.length]![1]) / 2, 0);

test("a ring moves in by as much on every side", () => {
  expect(inset(HALL, 3.5).map((q) => q.map((v) => Math.round(v * 1e6) / 1e6))).toEqual([[3.5, -3.5], [36.5, -3.5], [36.5, -21.5], [3.5, -21.5]]);
});

test("a narrow or an angular building doesn't turn inside out", () => {
  const shed = [[0, 0], [30, 0], [30, -4], [0, -4]] as const;
  const angle = [[0, 0], [40, 0], [40, -12], [12, -12], [12, -40], [0, -40]] as const;
  for (const ring of [shed, angle]) {
    const inner = inset(ring, 3.5);
    expect(area(inner)).toBeGreaterThan(0);
    expect(area(inner)).toBeLessThan(area(ring));
    // Each corner stays in the building's own box.
    for (const [x, z] of inner) expect(x > 0 && x < 40 && z < 0 && z > -40).toBe(true);
  }
});

test("a roof looks up whichever way its corners run, and each corner keeps its own colour", () => {
  for (const turned of [false, true]) {
    const built = faces();
    const p = HALL.map(([x, z]) => [x, 9, z] as const);
    const from = inset(HALL, 3.5);
    built.roof(turned ? [...p].reverse() : p, turned ? [...from].reverse() : from, 0.25);
    const g = built.done();
    const [at, up, wall] = ["position", "normal", "aWall"].map((name) => g.getAttribute(name)!);
    for (let i = 0; i < at!.count; i++) {
      expect(up!.getY(i)).toBeCloseTo(1, 6);
      // Towards the middle on both axes.
      expect(Math.sign(wall!.getX(i))).toBe(at!.getX(i) < 20 ? 1 : -1);
      expect(Math.sign(wall!.getY(i))).toBe(at!.getZ(i) < -12.5 ? 1 : -1);
      expect([wall!.getZ(i), wall!.getW(i)]).toEqual([1.25, 0]);
    }
  }
});
