import { expect, test } from "bun:test";
import { load, MPH } from "../../machines/mixer";
import { MASS } from "../../models/mixer-size";
import { gaining } from "./mixer-live";

const FULL = MASS.empty + load(10);
const STEP = 1 / 30;
/** Speeds, m/s, one a step, of a driver who makes for `wish` for some seconds. */
const drive = (from: number, wish: number, mass: number, seconds: number) => {
  const speeds = [from];
  for (let i = 0; i < seconds * 30; i++) speeds.push(gaining(speeds.at(-1)!, wish, mass, STEP));
  return speeds;
};
const until = (speeds: number[], speed: number) => speeds.findIndex((v) => v >= speed - 1e-6) * STEP;

test("a full mixer gains speed no faster than its engine can pull it", () => {
  const speeds = drive(0, 65 * MPH, FULL, 240);
  const power = 0.8 * 425 * 745.7;
  for (let i = 1; i < speeds.length; i++) {
    const [v, gained] = [speeds[i - 1]!, (speeds[i]! - speeds[i - 1]!) / STEP];
    expect(gained).toBeLessThanOrEqual(1.2);
    if (gained > 0.021) expect(FULL * gained * v).toBeLessThan(power);
  }
  // It does get to the end of the slider, but not within a minute, and an empty one is quicker.
  expect(speeds.at(-1)).toBeCloseTo(65 * MPH, 6);
  expect(until(speeds, 65 * MPH)).toBeGreaterThan(60);
  expect(until(drive(0, 65 * MPH, MASS.empty, 240), 65 * MPH)).toBeLessThan(until(speeds, 65 * MPH));
});

test("it stops at the speed asked for, from above and from below", () => {
  expect(drive(0, 5 * MPH, FULL, 30).at(-1)).toBe(5 * MPH);
  const slower = drive(65 * MPH, 25 * MPH, FULL, 30);
  expect(slower.at(-1)).toBe(25 * MPH);
  expect(Math.max(...slower.slice(1).map((v, i) => (slower[i]! - v) / STEP))).toBeLessThanOrEqual(1.5 + 1e-9);
});
