import { expect, test } from "bun:test";
import * as THREE from "three";
import { eyeOf } from "./crossing-way";
import { clearest, overRoofs } from "./over-roofs";
import { type Look, straight } from "./stage";

const ROOM = 15;
const LASTS = 2600;
/** A made-up downtown between two banks: blocks 40 m wide and up to 240 m high, 60 m apart. Nothing stands farther out. */
const top = (p: THREE.Vector3) => {
  const [i, j] = [Math.round(p.x / 100), Math.round(p.z / 100)];
  if (Math.abs(i) > 6 || Math.abs(j) > 4 || Math.abs(p.x - i * 100) > 20 || Math.abs(p.z - j * 100) > 20) return 0;
  return 60 + 180 * Math.abs(Math.sin(i * 12.9898 + j * 78.233));
};
const seen = (x: number, z: number, turn: number): Look => ({ at: new THREE.Vector3(x, 8, z), distance: 150, turn, rise: 12 });
const banks = [-1300, -900, 900, 1300].flatMap((x) => [-700, -250, 150, 600].map((z, i) => seen(x, z, i * 90 + 20)));
const flights = banks.flatMap((from, i) => banks.flatMap((to, j) => (i === j ? [] : [{ from, to }])));
/** How far the lowest of so many places along a flight is over what stands there. */
const spare = (look: (k: number) => Look) => {
  let least = Infinity;
  for (let k = 0; k <= 1500; k++) {
    const eye = eyeOf(look(k / 1500));
    least = Math.min(least, eye.y - top(eye));
  }
  return least;
};

test("a flight over a town passes over its towers, where the plain one goes through some", () => {
  const over = overRoofs(top, ROOM, LASTS);
  let through = 0;
  for (const { from, to } of flights) {
    const plain = straight(from, to);
    if (spare((k) => plain.look(k, to)) < 0) through++;
    const way = over(from, to, plain);
    expect(spare((k) => way.look(k, to))).toBeGreaterThan(0);
  }
  expect(through).toBeGreaterThan(20);
});

test("it begins and ends where the plain one does, and never jolts", () => {
  const over = overRoofs(top, ROOM, LASTS);
  for (const { from, to } of flights) {
    const way = over(from, to, straight(from, to));
    for (const [k, end] of [[0, from], [1, to]] as const) {
      const look = way.look(k, to);
      expect(look.at.distanceTo(end.at)).toBeLessThan(1e-3);
      expect(look.distance).toBeCloseTo(end.distance, 3);
      expect(look.rise).toBeCloseTo(end.rise, 3);
      expect(Math.cos(THREE.MathUtils.degToRad(look.turn - end.turn))).toBeCloseTo(1, 6);
    }
    expect(way.least).toBeLessThanOrEqual(Math.max(LASTS, straight(from, to).least) * 1.7);
    // Sixty pictures a second, eased at both ends as the stage does it.
    const pictures = Math.round((Math.max(LASTS, way.least) / 1000) * 60);
    let [was, by] = [from.rise, 0];
    for (let i = 1; i <= pictures; i++) {
      const t = i / pictures;
      const { rise } = way.look(t * t * (3 - 2 * t), to);
      expect(Math.abs(rise - was)).toBeLessThan(2);
      expect(Math.abs(rise - was - by)).toBeLessThan(1);
      [was, by] = [rise, rise - was];
    }
  }
});

test("where nothing stands in the way it is the plain flight", () => {
  const [from, to] = [seen(-1300, -700, 0), seen(-1300, 600, 90)];
  const plain = straight(from, to);
  const way = overRoofs(() => -1000, ROOM, LASTS)(from, to, plain);
  expect(way.least).toBeCloseTo(Math.max(LASTS, plain.least), 1);
  for (const k of [0.1, 0.35, 0.5, 0.8]) expect(eyeOf(way.look(k, to)).distanceTo(eyeOf(plain.look(k, to)))).toBeLessThan(0.5);
});

test("of some views it takes one that no building hides", () => {
  const sunward = new THREE.Vector3(0, 0, -1);
  const views = [0, 90, 180, 270].map((turn) => seen(0, 0, turn));
  const wall = (p: THREE.Vector3) => (p.z > 60 && p.z < 90 ? 100 : 0);
  // The first two look from the south, through the wall, and from the east. The sun is in the north.
  expect(clearest(views, wall, sunward).turn).toBe(180);
  expect(clearest(views, () => 0, new THREE.Vector3(0, 0, 1)).turn).toBe(0);
});
