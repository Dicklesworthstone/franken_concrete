/** Holds the drives and the building sites of the San Antonio scene to the engine's own table of the city's streets. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { daylight } from "./client/labs/fleet-land";
import { slabOf } from "./client/labs/fleet-marks";
import { fromGate, meets, shortest, unpack, way } from "./client/labs/fleet-net";
import { gatesOf, HALF, parked, rail, ridden, setBack } from "./client/labs/fleet-rail";
import { YARDS } from "./client/labs/fleet-yards";
import { MIXER } from "./models/mixer-size";

const read = (path: string) => JSON.parse(readFileSync(join(import.meta.dir, path), "utf8"));
const finish = <T>(steps: Generator<void, T>): T => {
  let step = steps.next();
  while (!step.done) step = steps.next();
  return step.value;
};
const town = read("../data/san-antonio.json");
/** The table that `gym play --ground san-antonio` is compiled with. */
const table = read("../../archive/twin/ground.json");
const net = finish(unpack(town));
const joints = meets(net);
const trees = town.plants.map(([root]: number[]) => finish(shortest(net, joints, root!)));

test("the drawn way from every plant to every home is as long as the engine’s", () => {
  expect([town.plants.length, town.homes.length]).toEqual([table.plants.length, table.homes.length]);
  let most = 0;
  table.homes.forEach((home: any[], j: number) =>
    home[4].forEach((metres: number, p: number) => {
      const w = way(net, trees[p], town.plants[p], town.homes[j]);
      most = Math.max(most, Math.abs(w.long - metres));
    }),
  );
  expect(most).toBeLessThan(2);
});

test("up to four orders for one neighbourhood get lots of their own, clear of the street and of each other", () => {
  const [wide, long] = slabOf(180);
  for (const home of town.homes) {
    const gates = gatesOf(net, joints, [home, home, home, home]);
    const at = gates.map((g) => {
      const back = setBack(g, long);
      expect(back - long / 2, `the lot of ${home}`).toBeGreaterThan(HALF[g.kind]! + 15);
      expect(Math.hypot(g.dx, g.dy)).toBeCloseTo(1, 6);
      return [g.x + g.dx * back, g.y + g.dy * back] as const;
    });
    at.forEach((a, i) => at.slice(0, i).forEach((b, j) => expect(Math.hypot(a[0] - b[0], a[1] - b[1]), `lots ${j + 1} and ${i + 1} of ${home}`).toBeGreaterThan(Math.hypot(wide, long))));
  }
});

test("the scene has the daylight that is measured outdoors under a clear sky", () => {
  const lux = (elevation: number) => daylight(elevation).reduce((a, b) => a + b, 0) * 1000;
  // About 3.4 lux at the end of civil twilight, some hundreds at sunrise, and over 100,000 with the sun overhead.
  expect(lux(-6)).toBeGreaterThan(2);
  expect(lux(-6)).toBeLessThan(6);
  expect(lux(0)).toBeGreaterThan(300);
  expect(lux(0)).toBeLessThan(1000);
  expect(lux(90)).toBeGreaterThan(100_000);
  expect(lux(90)).toBeLessThan(130_000);
  // It never gets darker as the sun climbs, and near the horizon the sky outshines the sun on level ground.
  for (let e = -8; e < 90; e += 0.25) expect(lux(e + 0.25), `at ${e} degrees`).toBeGreaterThan(lux(e));
  expect(daylight(3)[0]).toBeLessThan(daylight(3)[1] / 5);
  expect(daylight(40)[0]).toBeGreaterThan(daylight(40)[1] * 3);
});

test("a drive never jumps, never asks for more than the front wheels turn, and starts and ends standing still", () => {
  for (let k = 0; k < town.homes.length; k += 7) {
    const p = k % town.plants.length;
    const home = town.homes[k];
    const [, , px, py] = town.plants[p];
    const w = fromGate(way(net, trees[p], town.plants[p], home), YARDS[p]!.out.map(([a, b]) => [px + a, py + b]));
    const [gate] = gatesOf(net, joints, [home]);
    for (const back of [false, true]) {
      const r = rail(w, gate!, back);
      const name = `plant ${p} and ${home}${back ? ", on the way back" : ""}`;
      let step = 0;
      for (let i = 1; i < r.t.length; i++) {
        step = Math.max(step, Math.hypot(r.at[i * 2]! - r.at[i * 2 - 2]!, r.at[i * 2 + 1]! - r.at[i * 2 - 1]!));
        if (r.t[i]! < r.t[i - 1]!) throw Error(`${name}: time runs back`);
      }
      expect(step, name).toBeLessThan(3);
      const o = parked();
      let steer = 0;
      for (let s = 0; s <= 1; s += 0.002) steer = Math.max(steer, Math.abs(ridden(r, s, o).steer));
      expect(steer, name).toBeLessThanOrEqual(MIXER.steerMax);
      expect([ridden(r, 0, o).v, ridden(r, 1, o).v], name).toEqual([0, 0]);
      expect(Math.abs(r.long - w.long), name).toBeLessThan(700);
    }
  }
}, 60_000);
