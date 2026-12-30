import { expect, test } from "bun:test";
import { existsSync } from "node:fs";
import { join } from "node:path";
import record from "../../../data/san-antonio.json";
import type { Town } from "../../records";
import { corner, POINTS, under, WIDE } from "./fleet-middle";

const town = record as unknown as Town;
const folder = join(import.meta.dir, "../../../media/grounds");

test("a sheet of San Antonio's middle ground lies round its place and on whole points, and tiles cover all of it", () => {
  for (const side of [9216, 12_288])
    for (const [, , x, y] of [...town.plants, ...town.homes.filter((_, i) => i % 97 === 0)]) {
      const points = (side / WIDE) * POINTS;
      const at = corner(town, side, x, y);
      expect(Math.hypot(at[0] + side / 2 - x, at[1] - side / 2 - y)).toBeLessThan(WIDE / POINTS);
      let covered = 0;
      for (const { u, v } of under(town, side, at)) {
        const [a, b] = [u * points, v * points];
        expect(Math.abs(a - Math.round(a)) + Math.abs(b - Math.round(b))).toBeLessThan(1e-6);
        const along = (p: number) => Math.max(0, Math.min(points, p + POINTS) - Math.max(0, p));
        covered += along(Math.round(a)) * along(Math.round(b));
      }
      expect(covered).toBe(points * points);
    }
});

test("there is a tile under every plant and every site", () => {
  const name = (x: number, y: number) => `${Math.floor((x - town.x) / WIDE)}-${Math.floor((town.y + town.tall - y) / WIDE)}.webp`;
  const missing = [...town.plants, ...town.homes].map(([, , x, y]) => name(x, y)).filter((f) => !existsSync(join(folder, f)));
  expect(missing).toEqual([]);
});
