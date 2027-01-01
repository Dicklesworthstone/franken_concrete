/** Holds the traffic of the San Antonio scene to the state's counts, and its cars to the right side of the road. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { bytes } from "../../records";
import { busy, CARS, courses, daily, flowInSteps } from "./fleet-flow";
import { lineOf, meets, unpack } from "./fleet-net";

const read = (name: string) => JSON.parse(readFileSync(join(import.meta.dir, "../../../data", name), "utf8"));
const finish = <T>(steps: Generator<void, T>): T => {
  let step = steps.next();
  while (!step.done) step = steps.next();
  return step.value;
};
const counts = read("traffic.json");
const net = finish(unpack(read("san-antonio.json")));
const joints = meets(net);
const flow = bytes(counts.flow);
const all = finish(courses(net, joints, flow));
/** Where a run along a street begins, or where it ends. */
const end = (q: number, last: boolean) => (q % 2 === (last ? 0 : 1) ? net.to[q >> 1]! : net.from[q >> 1]!);

test("the day's traffic is as much as the Transportation Institute has", () => {
  expect(flow.length).toBe(net.from.length);
  expect(counts.hours.reduce((a: number, b: number) => a + b)).toBeCloseTo(1, 4);
  // The busiest hour is the one from five to six in the afternoon.
  expect(busy(counts.hours, 17.5 * 3600)).toBe(1);
  expect(busy(counts.hours, 3 * 3600)).toBeLessThan(0.1);
  // Millions of vehicle kilometres on a weekday. It has 77 for Bexar County, which is most of the map.
  let total = 0;
  for (let i = 0; i < flow.length; i++) total += daily(flow[i]!) * net.long[i]! * 1e-9;
  expect(total).toBeGreaterThan(77);
  expect(total).toBeLessThan(77 * 1.25);

  const light = { value: 0 };
  const sky = { uWide: light, uBeam: light, uSky: light, uNight: light, uDim: light };
  const made = finish(flowInSteps(net, joints, counts, { X: (x) => x / 100, Z: (y) => -y / 100, at: () => 0, sky }));
  // The caption says how many cars that makes.
  expect(Math.round(made.cars / 10_000) * 10_000).toBe(100_000);
  const caption = readFileSync(join(import.meta.dir, "../../panels/fleet.ts"), "utf8");
  expect(caption).toContain(`each mark that moves on a road is ${CARS} cars`);
  expect(caption).toContain("100,000 cars at once");
  expect(made.marks).toBeGreaterThanOrEqual(made.cars / CARS);
});

test("each way of a street belongs to one course, and the courses run on for miles", () => {
  const taken = new Set<number>();
  let freeway = 0;
  for (const course of all)
    course.forEach((q, k) => {
      expect(taken.has(q)).toBe(false);
      taken.add(q);
      if (k) expect(end(course[k - 1]!, true)).toBe(end(q, false));
      // Nobody drives against the traffic.
      const only = flow[q >> 1]! >> 6;
      if (only) expect(only).toBe((q % 2) + 1);
      if (!net.kind[q >> 1]) freeway += net.long[q >> 1]!;
    });
  const long = all.filter((c) => c.reduce((n, q) => n + net.long[q >> 1]!, 0) > 8000).flat();
  expect(long.filter((q) => !net.kind[q >> 1]).reduce((n, q) => n + net.long[q >> 1]!, 0) / freeway).toBeGreaterThan(0.95);
});

test("the two sides of a freeway go opposite ways, each on the right", () => {
  const sides: [x: number, y: number, dx: number, dy: number, street: number][] = [];
  for (const q of all.flat()) {
    if (net.kind[q >> 1] || !(flow[q >> 1]! >> 6)) continue;
    const line = lineOf(net, q >> 1, end(q, false));
    for (let k = 1; k < line.length; k++) {
      const [[x, y], [u, v]] = [line[k - 1]!, line[k]!];
      const d = Math.hypot(u - x, v - y);
      const n = Math.round(d / 40);
      for (let j = 0; j < n; j++) sides.push([x + ((u - x) * (j + 0.5)) / n, y + ((v - y) * (j + 0.5)) / n, (u - x) / d, (v - y) / d, q >> 1]);
    }
  }
  let [right, asked] = [0, 0];
  for (let k = 0; k < sides.length; k += 11) {
    const [x, y, dx, dy, own] = sides[k]!;
    // The nearest oncoming side, if one lies beside this place. Downtown there are two decks, and the nearest road may be the other one.
    let [best, left] = [70, 0];
    for (const [u, v, ex, ey, street] of sides) {
      const d = Math.hypot(u - x, v - y);
      const aside = dx * (v - y) - dy * (u - x);
      if (street === own || d >= best || Math.abs(aside) < 6 || Math.abs((u - x) * dx + (v - y) * dy) > 24 || dx * ex + dy * ey > -0.94) continue;
      [best, left] = [d, aside];
    }
    if (best === 70) continue;
    asked++;
    if (left > 0) right++;
  }
  expect(asked).toBeGreaterThan(1500);
  expect(right / asked).toBeGreaterThan(0.99);
});
