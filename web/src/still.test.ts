import { expect, spyOn, test } from "bun:test";
import * as THREE from "three";
import { slim, still } from "./models/still";

const rest = async () => {};
/** A ball with colours, dirt and gloss, as the welded machines have them. */
const ball = (shade = 0.02) => {
  const g = new THREE.SphereGeometry(1, 40, 30);
  const n = g.getAttribute("position").count;
  const some = (f: (i: number, k: number) => number) => new THREE.BufferAttribute(Float32Array.from({ length: n * 3 }, (_, i) => f(Math.floor(i / 3), i % 3)), 3);
  g.setAttribute("color", some((i, k) => (shade * (i + k)) % 1));
  g.setAttribute("wear", some((i) => i / n));
  return g;
};
const at = (g: THREE.BufferGeometry, name: string, i: number) => {
  const a = g.getAttribute(name);
  return [a.getX(i), a.getY(i), a.getZ(i)];
};

test("a packed shape has the numbers it had before", async () => {
  const [was, g] = [ball(), still(ball())];
  await slim(g, rest);
  for (const [name, off] of [["position", 0], ["normal", 1.6e-5], ["color", 7.7e-6], ["wear", 0.00197]] as const)
    for (let i = 0; i < g.getAttribute("position").count; i++) at(g, name, i).forEach((v, k) => expect(Math.abs(v - at(was, name, i)[k]!)).toBeLessThanOrEqual(off));
  expect(g.getAttribute("normal").array).toBeInstanceOf(Int16Array);
  // With four, three.js would take the last one for how much shows through.
  expect(g.getAttribute("color").itemSize).toBe(3);
});

test("shapes share what they have alike, and only that", async () => {
  const [a, b, c] = [still(ball()), still(ball()), still(ball(0.03))];
  await Promise.all([a, b, c].map((g) => slim(g, rest)));
  for (const name of ["position", "normal", "color", "wear"]) expect(b.getAttribute(name)).toBe(a.getAttribute(name));
  expect(b.index).toBe(a.index);
  expect(c.getAttribute("position")).toBe(a.getAttribute("position"));
  expect(c.getAttribute("color")).not.toBe(a.getAttribute("color"));
});

test("shapes that differ in a single number, wherever it is, stay apart, and each finds its own twin", async () => {
  const moved = (i: number) => {
    const g = still(ball());
    const p = g.getAttribute("position") as THREE.BufferAttribute;
    if (i >= 0) p.array[i] = p.array[i]! + 0.25;
    return g;
  };
  const places = [-1, 0, 1, 2, 3, 100, 1000, 1001, 1002, 3811, 3812];
  const shapes = [...places, ...places].map(moved);
  for (const g of shapes) await slim(g, rest);
  const had = shapes.map((g) => g.getAttribute("position"));
  expect(new Set(had).size).toBe(places.length);
  places.forEach((_, k) => expect(had[k + places.length]).toBe(had[k]!));
});

test("a shape that may still change is left alone, and one that may not says so", async () => {
  const [free, fixed] = [ball(), still(ball())];
  const was = free.getAttribute("normal");
  await slim(free, rest);
  expect(free.getAttribute("normal")).toBe(was);
  await slim(fixed, rest);
  const said = spyOn(console, "error").mockImplementation(() => {});
  free.getAttribute("position").needsUpdate = true;
  expect(said).toHaveBeenCalledTimes(0);
  for (const name of ["position", "color"]) fixed.getAttribute(name).needsUpdate = true;
  expect(said).toHaveBeenCalledTimes(2);
  said.mockRestore();
});

test("numbers beyond what fits stay as they came", async () => {
  const g = still(ball());
  (g.getAttribute("color") as THREE.BufferAttribute).setX(7, 1.4);
  await slim(g, rest);
  expect(g.getAttribute("color").getX(7)).toBeCloseTo(1.4, 6);
});
