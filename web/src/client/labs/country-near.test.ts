import { expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

// The build puts the tiles' names in for `NEAR`. Only the scene itself asks for them.
const { corner, under } = await import("./country-near");
const c = JSON.parse(readFileSync(join(import.meta.dir, "../../../data/country.json"), "utf8"));
const plants: [city: string, state: string, x: number, y: number][] = c.plants;
const folder = join(import.meta.dir, "../../../media/near");
const [SIDE, WIDE, POINT] = [960, 240, 240 / 512];

test("every plant stands well inside its sheet, which lies on whole points of the tiles", () => {
  for (const [city, , x, y] of plants) {
    const [west, north] = corner(c, x, y);
    expect(Math.abs(x - west - 480), city).toBeLessThan(POINT);
    expect(Math.abs(y - (north - SIDE) - 270), city).toBeLessThan(POINT);
    for (const v of [(west - c.west) / POINT, (c.north - north) / POINT]) expect(Math.abs(v - Math.round(v)), city).toBeLessThan(1e-6);
  }
});

test("its tiles cover the whole sheet without a gap, and none lies beside it", () => {
  const share = (from: number) => Math.min(1, from + WIDE / SIDE) - Math.max(0, from);
  for (const [city, , x, y] of plants) {
    const tiles = under(c, corner(c, x, y));
    let covered = 0;
    for (const { u, v } of tiles) {
      expect(share(u) > 0 && share(v) > 0, city).toBe(true);
      covered += share(u) * share(v);
    }
    expect(covered, city).toBeCloseTo(1, 9);
    expect(new Set(tiles.map((t) => t.name)).size, city).toBe(tiles.length);
  }
});

test("the ground under each plant is there, and no tile is left that no sheet shows", () => {
  const have = new Set(readdirSync(folder).filter((f) => f.endsWith(".webp")).map((f) => f.slice(0, -5)));
  const asked = new Set(plants.flatMap(([, , x, y]) => under(c, corner(c, x, y)).map((t) => t.name)));
  for (const [city, , x, y] of plants) expect(have.has(`${Math.floor((x - c.west) / WIDE)}-${Math.floor((c.north - y) / WIDE)}`), city).toBe(true);
  expect([...have].filter((name) => !asked.has(name))).toEqual([]);
});
