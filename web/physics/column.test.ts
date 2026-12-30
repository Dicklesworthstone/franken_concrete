/**
 * The bridge column's solver as the page's worker calls it: `bun test physics` after `bun src/physics-build.ts --column <file>`.
 * The solver itself is tested in Rust, in `column/` and in `workers/fsim`.
 */
import { expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { CHANGES, type ColumnRecord, PLACED, SOLVED } from "../src/scenarios/column";

const [script, wasm] = ["column.js", "column.wasm"].map((name) => join(import.meta.dir, "out", name)) as [string, string];
const built = existsSync(wasm);
const pour = readFileSync(join(import.meta.dir, "../../workers/fsim/cases/austin-column-9.json"), "utf8");
const rec: ColumnRecord = JSON.parse(readFileSync(join(import.meta.dir, "../data/column.json"), "utf8"));

async function solver() {
  const glue = await import(script);
  await glue.default({ module_or_path: readFileSync(wasm) });
  return (placed: number, warmer: number) => new glue.Column(pour, SOLVED.inputs, SOLVED.width, SOLVED.depth, placed, warmer, SOLVED.cells);
}
/** Its fields at the hours that the record has, and how long the whole took. */
function solve(column: any) {
  const from = performance.now();
  const fields = rec.hours.map((hour) => {
    while (column.hours() < hour) column.hour();
    return { f: column.fahrenheit() as Float32Array, age: column.ages() as Float32Array };
  });
  const lines = [0, 1].map((axis) => [...(column.lines(axis) as Float64Array)]);
  column.free();
  return { fields, lines, took: performance.now() - from };
}

test.skipIf(!built)("unchanged, the browser's solver gives the record's solution", async () => {
  const { fields, lines, took } = solve((await solver())(PLACED, 0));
  console.log(`Five days of the column took ${(took / 1000).toFixed(2)} s.`);
  for (const [axis, kept] of [rec.x, rec.z].entries()) {
    expect(lines[axis]!.length).toBe(kept.length);
    kept.forEach((v, i) => expect(Math.abs(lines[axis]![i]! - v)).toBeLessThan(1e-4));
  }
  // The record keeps tenths of a degree and of an hour, rounded from hundredths of a degree Celsius.
  let [warm, old] = [0, 0];
  fields.forEach(({ f, age }, k) => {
    expect(f.length).toBe(rec.f[k]!.length);
    f.forEach((v, i) => (warm = Math.max(warm, Math.abs(v - rec.f[k]![i]! / 10))));
    age.forEach((v, i) => (old = Math.max(old, Math.abs(v - rec.age[k]![i]! / 10))));
  });
  expect(warm).toBeLessThan(0.07);
  expect(old).toBeLessThan(0.07);
}, 120_000);

test.skipIf(!built)("a cooler pour stays cooler, and every setting of the sliders is solved", async () => {
  const pourAt = await solver();
  const top = (placed: number, warmer: number) => Math.max(...solve(pourAt(placed, warmer)).fields.map(({ f }) => f.at(-1)!));
  const was = top(PLACED, 0);
  expect(top(50, 0)).toBeLessThan(was - 10);
  // Past the 160 °F that Texas allows.
  expect(top(CHANGES.placed[1], 0)).toBeGreaterThan(160);
  for (const placed of CHANGES.placed) for (const warmer of CHANGES.warmer) expect(top(placed, warmer), `${placed} °F, air ${warmer}`).toBeWithin(CHANGES.placed[0], 185);
}, 300_000);
