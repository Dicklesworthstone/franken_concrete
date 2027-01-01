/** Holds the files of the ride's squares to what `fleet-ride.ts` reads out of them, whichever way a truck goes. */
import { expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const folder = join(import.meta.dir, "../media/streets");
const names = readdirSync(folder).filter((n) => n.endsWith(".bin"));

/** Numbers of seven bits to a byte, the lowest first. */
function numbers(b: Uint8Array, from = 0, many = Infinity): [found: number[], end: number] {
  const found: number[] = [];
  let p = from;
  for (let n = 0, power = 1; p < b.length && found.length < many; ) {
    const c = b[p++]!;
    n += (c & 127) * power;
    power *= 128;
    if (c < 128) {
      found.push(n);
      [n, power] = [0, 1];
    }
  }
  return [found, p];
}

test("every square along the ways has its five parts, and they fill the file", () => {
  expect(names.length).toBe(2209);
  let [paved, bare, buildings] = [0, 0, 0];
  for (const name of names) {
    const b = new Uint8Array(readFileSync(join(folder, name)));
    const [sizes, start] = numbers(b, 0, 5);
    expect(sizes.reduce((sum, n) => sum + n, start), name).toBe(b.length);
    let at = start;
    const [photo, ground, houses, trees, hard] = sizes.map((n) => b.subarray(at, (at += n))) as [Uint8Array, Uint8Array, Uint8Array, Uint8Array, Uint8Array];
    expect(new TextDecoder().decode(photo.subarray(8, 12)), name).toBe("WEBP");
    // A height every fifty metres, six numbers to a building, and two to a tree.
    expect(numbers(ground)[0].length, name).toBe(21 * 21);
    const built = numbers(houses)[0];
    expect(built.length % 6, name).toBe(0);
    buildings += built.length / 6;
    expect(numbers(trees)[0].length % 2, name).toBe(0);
    // Row by row how many places are bare, how many are paved, and so on: never more than the square has.
    const runs = numbers(hard)[0];
    const all = runs.reduce((sum, n) => sum + n, 0);
    expect(all, name).toBeLessThanOrEqual(250 * 250);
    const own = runs.filter((_, i) => i % 2).reduce((sum, n) => sum + n, 0);
    paved += own;
    bare += 250 * 250 - own;
  }
  expect(buildings).toBe(391_497);
  // Car parks and yards are a tenth of the ground along the trucks' ways.
  expect(paved / (paved + bare)).toBeGreaterThan(0.08);
  expect(paved / (paved + bare)).toBeLessThan(0.13);
});
