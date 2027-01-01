/** Holds the cars on San Antonio's drives to what the Census Bureau counts in Bexar County. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import type { Counts } from "../../records";
import { carsOf, isHome, kindOf } from "./fleet-homes";
import { MIX } from "./fleet-others";

const counts = JSON.parse(readFileSync(new URL("../../../data/traffic.json", import.meta.url), "utf8")) as Counts;
const { cars, work, leave, away } = counts.homes;
const houses = Array.from({ length: 40_000 }, (_, i) => carsOf(counts, i % 79, Math.floor(i / 79) % 83, i));
const out = houses.flat();

test("as many cars stand on the drives as households own beyond the one in the garage", () => {
  const all = cars.reduce((sum, n) => sum + n, 0);
  cars.forEach((n, many) => {
    // None and one both leave the drive empty.
    if (many < 2) return;
    expect(houses.filter((h) => h.length === many - 1).length / houses.length, `households with ${many} cars`).toBeCloseTo(n / all, 1.7);
  });
  expect(houses.filter((h) => !h.length).length / houses.length).toBeCloseTo((cars[0]! + cars[1]!) / all, 1.7);
});

test("at every hour as many of them are at work as the survey has on the way or there", () => {
  const people = leave.reduce((sum, [, n]) => sum + n, 0);
  /** The share of the workers who have left by a minute of the day, each group spread evenly over its time. */
  const gone = (minute: number) =>
    leave.reduce((sum, [from, n], q) => {
      const till = leave[q + 1]?.[0] ?? 1440;
      return sum + n * Math.min(1, Math.max(0, (minute - from) / (till - from)));
    }, 0) / people;
  for (let hour = 0; hour < 24; hour++) {
    const minute = hour * 60 + 30;
    const back = minute - away;
    // Who left yesterday evening may still be away.
    const working = back >= 0 ? gone(minute) - gone(back) : gone(minute) + 1 - gone(back + 1440);
    const home = out.filter((c) => isHome(counts, c.leave, minute)).length / out.length;
    expect(Math.abs(home - (1 - work * working)), `at ${hour}:30 ${home.toFixed(3)} are at home`).toBeLessThan(0.015);
  }
});

test("a car is away for as long as its day takes, over midnight too", () => {
  expect([isHome(counts, undefined, 600), isHome(counts, 420, 419), isHome(counts, 420, 420), isHome(counts, 420, 420 + away - 1), isHome(counts, 420, 420 + away)]).toEqual([true, true, false, false, true]);
  expect([isHome(counts, 1380, 60), isHome(counts, 1380, 1380 + away - 1440)]).toEqual([false, true]);
});

test("each body has its share, and a house always has the same cars", () => {
  for (const [kind, share] of MIX) expect(out.filter((c) => kindOf(c.look) === kind).length / out.length).toBeCloseTo(share, 1.7);
  expect(carsOf(counts, 12, 34, 56)).toEqual(carsOf(counts, 12, 34, 56));
});
