/** Holds the concretes that the waiting figure starts from to the archive's table of broken cylinders. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { COLD, HOT, MIXES } from "./scenarios/wait";

const rows = readFileSync(join(import.meta.dir, "../../archive/twin/ripe/tests.csv"), "utf8")
  .trim()
  .split("\n")
  .slice(1)
  .map((line) => line.split(","))
  .map(([document, mix, cured, days, psi, mean]) => ({ document, mix, cured, broken: [Number(days), Number(psi)], mean: Number(mean) }));

test("every cylinder of the six concretes is in the archive, and none is left out", () => {
  for (const m of MIXES) {
    const own = rows.filter((r) => r.document === "WADE" && r.mix === m.id);
    const kept = (how: string) => own.filter((r) => r.cured === how).map((r) => r.broken);
    expect({ lab: kept("lab"), cold: kept("colder"), hot: kept("hotter") } as unknown, m.name).toEqual({ lab: m.lab, cold: m.cold, hot: m.hot });
    expect(own.length).toBe(18);
    expect(own.filter((r) => r.cured === "lab").every((r) => r.mean === 73)).toBe(true);
    // The temperatures in the key are those of all six, rounded.
    const span = (how: string) => own.filter((r) => r.cured === how).map((r) => Math.round(r.mean));
    expect([Math.min(...span("colder")), Math.max(...span("colder"))]).toEqual([...COLD]);
    expect(Math.min(...span("hotter"))).toBe(HOT[0]);
    expect(Math.max(...span("hotter"))).toBeLessThanOrEqual(HOT[1]);
  }
});
