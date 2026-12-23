import { expect, test } from "bun:test";
import { resolve } from "node:path";
import { between, bytes, type City } from "../../records";
import type { XY } from "./city-ground";
import { parts, shared, type Part } from "./city-parts";

const city: City = await Bun.file(resolve(import.meta.dir, "../../../data/pittsburgh.json")).json();
const ground = between(city.near);
const land = (x: number, y: number) => ground(x / city.wide, y / city.tall) * city.near.step;
function finish<T>(job: Generator<void, T>): T {
  for (;;) {
    const r = job.next();
    if (r.done) return r.value;
  }
}
const built = finish(parts(city.towers, land));

interface Wall {
  a: XY;
  b: XY;
  of: number;
}
/** Pairs of walls of two owners that face the same way in one plane and overlap. */
function doubled(walls: Wall[]) {
  const squares = new Map<string, Wall[]>();
  for (const w of walls)
    for (let x = Math.floor((Math.min(w.a[0], w.b[0]) - 1) / 40); x <= (Math.max(w.a[0], w.b[0]) + 1) / 40; x++)
      for (let y = Math.floor((Math.min(w.a[1], w.b[1]) - 1) / 40); y <= (Math.max(w.a[1], w.b[1]) + 1) / 40; y++) {
        const k = `${x},${y}`;
        squares.set(k, [...(squares.get(k) ?? []), w]);
      }
  const found = new Set<string>();
  for (const some of squares.values())
    for (const [i, v] of some.entries())
      for (const w of some.slice(i + 1)) {
        const s = v.of !== w.of && shared(v.a, v.b, w.a, w.b);
        if (s && s[1] - s[0] > 0.3) found.add([v.of, w.of].sort((a, b) => a - b).join());
      }
  return [...found];
}
const towers = built.flatMap((p, of) => p.walls.map(({ a, b }): Wall => ({ a, b, of })));

/** The boxes of the houses, as `city-ground.ts` reads them. */
const houses = (() => {
  const raw = bytes(city.houses);
  const count = raw.length / 6;
  const across = Math.ceil(city.wide / city.tile);
  const out: Wall[] = [];
  let i = 0;
  bytes(city.counts).forEach((many, t) => {
    for (let k = 0; k < many; k++, i++) {
      const at = (row: number) => raw[row * count + i]!;
      const [x, y, w, d, turn] = [(t % across) * city.tile + at(0) / 2, Math.floor(t / across) * city.tile + at(1) / 2, at(2) / 4, at(3) / 4, (at(4) / 256) * Math.PI];
      const [c, s] = [Math.cos(turn), Math.sin(turn)];
      const ring = [[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([u, v]): XY => [x + (c * u! * w - s * v! * d) / 2, y + (s * u! * w + c * v! * d) / 2]);
      ring.forEach((a, e) => out.push({ a, b: ring[(e + 1) % 4]!, of: 1e6 + i }));
    }
  });
  return out;
})();

test("no two walls of the larger buildings lie in one plane", () => {
  const before = built.flatMap((p, of) => p.ring.map((a, e): Wall => ({ a, b: p.ring[(e + 1) % p.ring.length]!, of })).filter(({ a, b }) => Math.hypot(b[0] - a[0], b[1] - a[1]) > 0.1));
  expect(doubled(before).length).toBeGreaterThan(1000);
  expect(doubled(towers)).toEqual([]);
});

test("nor do the houses', among themselves or with those", () => {
  expect(doubled([...houses, ...towers])).toEqual([]);
});

test("a wall is only left out where a taller one stands in its plane", () => {
  const roof = (p: Part) => p.building.base + p.high;
  const long = (p: Part) => p.walls.reduce((sum, { a, b }) => sum + Math.hypot(b[0] - a[0], b[1] - a[1]), 0);
  const round = (p: Part) => p.ring.reduce((sum, a, e) => sum + Math.hypot(p.ring[(e + 1) % p.ring.length]![0] - a[0], p.ring[(e + 1) % p.ring.length]![1] - a[1]), 0);
  // The highest part of every building that touches no other keeps all of its walls.
  const tallest = new Map<Part["building"], Part>();
  for (const p of built) if (!tallest.has(p.building) || roof(p) > roof(tallest.get(p.building)!)) tallest.set(p.building, p);
  const whole = [...tallest.values()].filter((p) => Math.abs(long(p) - round(p)) < 0.2);
  expect(whole.length / tallest.size).toBeGreaterThan(0.97);
});
