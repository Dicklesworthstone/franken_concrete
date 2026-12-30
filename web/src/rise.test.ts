/** How high San Antonio's roads run: the file of surveyed heights, the ground graded to them, and the trucks on them. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { gateway, meets, type Net, shortest, unpack, way } from "./client/labs/fleet-net";
import { gatesOf, HALF, rail } from "./client/labs/fleet-rail";
import { climbs, grade, type Piece, readRises } from "./client/labs/fleet-rise";
import { YARDS } from "./client/labs/fleet-yards";

const run = <T>(g: Generator<void, T>): T => {
  for (;;) {
    const v = g.next();
    if (v.done) return v.value;
  }
};
const root = join(import.meta.dir, "..");
const town = JSON.parse(readFileSync(join(root, "data/san-antonio.json"), "utf8"));
const net: Net = run(unpack(town));
const rises = readRises(new Uint8Array(readFileSync(join(root, "media/rises.bin"))));

const piece = (own: Partial<Piece>): Piece => ({ road: 0, x: 0, y: 0, dx: 1, dy: 0, long: 100, za: 0, zb: 0, half: 8.6, bridge: false, known: true, ...own });
const flat = () => 0;

test("the file has a height for each place of roads that exist, and no step that a truck couldn’t climb", () => {
  expect(rises.size).toBeGreaterThan(1000);
  let [steep, places] = [0, 0];
  for (const [road, { z }] of rises) {
    expect(net.kind[road], `road ${road}`).toBeLessThan(4);
    const apart = net.long[road]! / (z.length - 1);
    for (let k = 1; k < z.length; k++) {
      places++;
      if (apart > 5 && Math.abs(z[k]! - z[k - 1]!) / apart > 0.12) steep++;
    }
  }
  // Short streets on hillsides are steeper than any freeway.
  expect(steep / places).toBeLessThan(0.02);
});

test("ground is filled up to a raised road, falls off at one in two and a half, and stays as it was farther out", () => {
  const g = grade([piece({ za: 5, zb: 5 })], flat, 50);
  expect(g.foot(50, 0, 0)).toBeCloseTo(5, 6);
  expect(g.foot(50, 12, 0)).toBeCloseTo(5, 6);
  const [a, b] = [g.foot(50, 16, 0), g.foot(50, 18, 0)];
  expect(a - b).toBeCloseTo(0.8, 6);
  expect(g.foot(50, 45, 0)).toBe(0);
});

test("a road that lies lower gets a cutting", () => {
  const g = grade([piece({ za: -4, zb: -4 })], flat, 50);
  expect(g.foot(50, 3, 0)).toBeCloseTo(-4, 6);
  expect(g.foot(50, 45, 0)).toBe(0);
});

test("under a bridge the street below keeps its own height, and the bridge is over it", () => {
  const over = piece({ za: 6, zb: 6, bridge: true });
  const street = piece({ road: 1, x: 50, y: -60, dx: 0, dy: 1, long: 120, za: 0.2, zb: 0.2, half: HALF[3]! });
  const g = grade([over, street], () => 3, 50);
  expect(g.foot(50, 0, 3)).toBeCloseTo(0.2, 6);
  expect(g.deck(50, 0, 6)).toBeCloseTo(6, 6);
  expect(g.deck(50, 30, 6)).toBeUndefined();
  // Beside the street the ground comes no nearer to the bridge than its girders.
  expect(g.foot(80, 0, 9)).toBeLessThan(6 - 1.4);
});

test("a truck stays on its own road where another crosses, and its road has no steps", () => {
  const joints = meets(net);
  let [onBridges, checked] = [0, 0];
  town.plants.slice(0, 3).forEach((plant: any, p: number) => {
    const [, , px, py] = plant;
    const { starts } = gateway(net, YARDS[p]!.out.map(([a, b]) => [px + a, py + b] as const));
    const tree = run(shortest(net, joints, starts));
    for (const home of town.homes.filter((_: unknown, i: number) => i % 97 === p)) {
      const w = way(net, tree, starts, home);
      const [gate] = gatesOf(net, joints, [home]);
      const there = rail(w, gate!, false);
      const z = climbs(there.at, w.roads, net, rises);
      for (let i = 1; i < z.length; i++) {
        if (Number.isNaN(z[i]!) || Number.isNaN(z[i - 1]!)) continue;
        checked++;
        const apart = Math.hypot(there.at[i * 2]! - there.at[i * 2 - 2]!, there.at[i * 2 + 1]! - there.at[i * 2 - 1]!);
        expect(Math.abs(z[i]! - z[i - 1]!), `${plant} to ${home}, step ${i}`).toBeLessThan(0.35 + apart * 0.15);
      }
      onBridges += w.roads.filter((s) => rises.get(s)?.bridge.some(Boolean)).length;
    }
  });
  expect(checked).toBeGreaterThan(10_000);
  expect(onBridges).toBeGreaterThan(50);
}, 120_000);
