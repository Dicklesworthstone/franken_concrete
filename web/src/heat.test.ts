/** Holds the measured footings that the heat figure starts from to the archive's tables of measured pours. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { MEASURED, MIX, mixOf } from "./scenarios/heat";

const read = (name: string) => readFileSync(join(import.meta.dir, "../../archive/twin", name), "utf8");
const rows = (name: string) => {
  const [head, ...lines] = read(name)
    .trim()
    .split("\n")
    .map((line) => [...line.matchAll(/("[^"]*"|[^,]*)(?:,|$)/g)].map((m) => m[1]!));
  return lines.map((cells) => Object.fromEntries(head!.map((k, i) => [k, cells[i]!])));
};
const pours = rows("pour/pours.csv");
const weather = rows("pour/weather.csv");
const curves: Record<string, { middle: string }> = JSON.parse(read("pour/curves.json"));

test("every measured footing says what the archive says of it", () => {
  for (const m of MEASURED) {
    const first = pours.find((p) => p.id === m.id)!;
    expect(first.shape).toBe("ground");
    expect({ on: first.placed_on, thick: Number(first.thick_ft), wide: Number(first.wide_ft), placed: Math.round(Number(first.placed_f)) }).toEqual({ on: m.on, thick: m.thick, wide: m.wide, placed: m.placed });
    expect(Math.round(Number(weather.find((w) => w.id === m.id)!.air_c) * 1.8 + 32)).toBe(m.air);
    // Footings of one size placed on one day under one pier are one entry with a curve for each.
    const same = pours.filter((p) => p.id!.startsWith(m.id.replace(/\d$/, "")) && p.placed_on === m.on && p.thick_ft === first.thick_ft && p.wide_ft === first.wide_ft);
    expect(same.map((p) => Number(p.peak_f))).toEqual(m.peaks);
    expect(same.map((p) => Number(p.peak_h))).toEqual(m.hours);
    expect(m.curves.length).toBe(same.length);
    same.forEach((p, i) => {
      const kept = m.curves[i]!.split(" ");
      expect(kept).toEqual(
        curves[p.id!]!.middle
          .split(" ")
          .filter((_, h) => h % 6 === 0)
          .slice(0, kept.length),
      );
      expect(kept.length).toBeGreaterThan(Number(p.peak_h) / 6);
    });
    expect({ cement: Number(first.cement), ash: Number(first.ash), slag: Number(first.slag), water: Number(first.water) }).toEqual({ ...mixOf(MIX.swapped), water: MIX.water });
  }
});

test("another share of slag and ash keeps the weight of the binder", () => {
  for (let share = 0; share <= 50; share++) {
    const { cement, ash, slag } = mixOf(share);
    expect(cement + ash + slag).toBe(MIX.binder);
    expect(Math.abs((100 * (ash + slag)) / MIX.binder - share)).toBeLessThan(0.3);
  }
});
