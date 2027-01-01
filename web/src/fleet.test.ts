/** Holds the drives and the building sites of the San Antonio scene to the engine's own table of the city's streets. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { daylight } from "./client/labs/fleet-land";
import { slabOf } from "./client/labs/fleet-marks";
import { gateway, lineOf, meets, nearest, registered, shortest, type Spot, type Tree, unpack, way } from "./client/labs/fleet-net";
import { gatesOf, HALF, parked, rail, ridden, setBack, standing } from "./client/labs/fleet-rail";
import { fence, fromStone } from "./client/labs/fleet-round";
import { YARDS } from "./client/labs/fleet-yards";
import { MIXER } from "./models/mixer-size";
import { bytes } from "./records";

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
const gates = town.plants.map(([, , x, y]: number[], p: number) => gateway(net, YARDS[p]!.out.map(([a, b]) => [x! + a, y! + b] as const)));
const flow = bytes(read("../data/traffic.json").flow);
/** As the scene draws them: with the traffic, out from each plant and home to it. */
const [trees, homeward] = [false, true].map((back) => gates.map(({ starts }: ReturnType<typeof gateway>) => finish(shortest(net, joints, starts, flow, back)))) as [Tree[], Tree[]];

test("the drawn way from every plant to every home is as long as the engine’s", () => {
  expect([town.plants.length, town.homes.length]).toEqual([table.plants.length, table.homes.length]);
  let most = 0;
  const starts = town.plants.map((plant: any) => registered(net, plant));
  const trees = starts.map((s: any) => finish(shortest(net, joints, s)));
  table.homes.forEach((home: any[], j: number) =>
    home[4].forEach((metres: number, p: number) => {
      const w = way(net, trees[p], starts[p], town.homes[j]);
      most = Math.max(most, Math.abs(w.long - metres));
    }),
  );
  expect(most).toBeLessThan(2);
});

test("no truck drives against the traffic, neither out nor home, and its way is hardly longer for it", () => {
  const longer: number[] = [];
  town.plants.forEach((_: unknown, p: number) => {
    const { starts } = gates[p] as ReturnType<typeof gateway>;
    const any = finish(shortest(net, joints, starts));
    for (const [tree, back] of [[trees[p]!, false], [homeward[p]!, true]] as const)
      for (const home of town.homes) {
        let at = home[0];
        for (let i = tree.by[at]!; i >= 0; i = tree.by[at]!) {
          const before = net.from[i] === at ? net.to[i]! : net.from[i]!;
          const only = flow[i]! >> 6;
          // 1 is the way that its line runs, and on the way home it is driven towards the plant.
          expect(!only || (only === 1) === ((net.from[i] === before) !== back), `plant ${p}, ${home}, ${back ? "home" : "out"}, street ${i}`).toBe(true);
          at = before;
        }
        longer.push(tree.far[home[0]]! / any.far[home[0]]!);
        // A few short ones have to go round by the next crossing of a divided road.
        expect(tree.far[home[0]]! - any.far[home[0]]!, `plant ${p} and ${home}`).toBeLessThan(3000);
      }
  });
  longer.sort((a, b) => a - b);
  expect(longer[longer.length >> 1]).toBeLessThan(1.01);
  expect(longer[Math.floor(longer.length * 0.98)]).toBeLessThan(1.06);
});

test("a truck leaves by its plant's own drive, and from there on it keeps to the pavement", () => {
  const length = (line: readonly Spot[]) => line.reduce((sum, p, k) => sum + (k ? Math.hypot(p[0] - line[k - 1]![0], p[1] - line[k - 1]![1]) : 0), 0);
  town.plants.forEach(([, , px, py]: number[], p: number) => {
    const { drive, starts } = gates[p] as ReturnType<typeof gateway>;
    // It opens onto the street where it ends, and not across a lawn from it.
    expect(Math.hypot(drive.at(-1)![0] - drive.at(-2)![0], drive.at(-1)![1] - drive.at(-2)![1]), `the end of drive ${p}`).toBeLessThan(18);
    const near: [Spot, Spot, number][] = [];
    for (let i = 0; i < net.from.length; i++) {
      if (Math.hypot(net.x[net.from[i]!]! - px!, net.y[net.from[i]!]! - py!) > 1200 + net.long[i]!) continue;
      const line = lineOf(net, i, net.from[i]!);
      for (let k = 1; k < line.length; k++) near.push([line[k - 1]!, line[k]!, HALF[net.kind[i]!]!]);
    }
    for (let k = p; k < town.homes.length; k += 23) {
      const w = way(net, trees[p]!, starts, town.homes[k]);
      const r = rail(w, gatesOf(net, joints, [town.homes[k]])[0]!, false);
      const o = parked();
      for (let s = length(drive) + 9; s < Math.min(500, r.long / 2); s += 4) {
        standing(r, s, o);
        const off = Math.min(...near.map(([a, b, half]) => nearest(a, b, o.x, o.y)[1] - half));
        expect(off, `plant ${p} to ${town.homes[k]}, ${s.toFixed(0)} m on`).toBeLessThan(0);
      }
    }
  });
}, 60_000);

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
    const [gate] = gatesOf(net, joints, [home]);
    for (const back of [false, true]) {
      const w = way(net, (back ? homeward : trees)[p]!, gates[p].starts, home);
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

test("the stone yard lies beside the plant where the model puts it, and no truck's way leads over it", () => {
  // Its corners, as three.js turns and moves them.
  for (const [u, v] of [[-43.8, -54.3], [-8.2, -36.2], [-25.8, -1.6], [-61.4, -19.7]] as const) expect(fromStone(u, v)).toBeLessThan(0.1);
  expect(fromStone(-34.8, -28)).toBe(0);
  expect(fromStone(-43.8, -64.3)).toBeGreaterThan(8);
  YARDS.forEach((yard, i) => {
    const turn = (yard.turn * Math.PI) / 180;
    const [s, c] = [Math.sin(turn), Math.cos(turn)];
    // From the chute to the gate and down the drive, and from the far corner of the parked trucks to the gate.
    const gates = yard.out.map(([x, y]) => [x - yard.x, yard.y - y] as const).map(([x, z]) => [x * c - z * s, x * s + z * c] as const);
    for (const from of [[0, 6], [24, -24]] as const) {
      const way = [from, ...gates];
      for (let k = 1; k < way.length; k++)
        for (let f = 0; f <= 1; f += 0.02) {
          const [u, v] = [0, 1].map((q) => way[k - 1]![q]! * (1 - f) + way[k]![q]! * f) as [number, number];
          expect(fromStone(u, v), `plant ${i}, ${u.toFixed(0)} ${v.toFixed(0)}`).toBeGreaterThan(3);
        }
    }
    expect(fence(turn)(0, 0)).toBe(0);
  });
});
