/** What the page tells the wind engine of its trees, against trees that were measured. */
import { expect, test } from "bun:test";
import { inTheOpen, SPECIES } from "./models/species";
import { measuredHertz, type Species, swayMode, treePhysics } from "./models/trees";

const conifers = (Object.keys(SPECIES) as Species[]).filter((s) => SPECIES[s].conifer && s !== "pondcypress");
const pine = (s: Species) => /pine|loblolly/.test(s);

test("conifers from 7 to 32 m sway at the pace that standing trees were measured at", () => {
  const off: number[] = [];
  let worst = ["", 0] as [string, number];
  for (const s of conifers) {
    const own = SPECIES[s];
    for (const tall of [0.5, 0.7, 0.85, 1, 1.2, 1.4])
      for (const slim of [0.8, 1, 1.2, 1.4]) {
        const [height, dbh] = [own.height * tall, (own.dbh * tall) / slim];
        if (height < 7 || height > 32 || dbh < 0.08) continue;
        const by = swayMode(treePhysics(s, { height, dbh })).hertz / measuredHertz(height, dbh, pine(s)) - 1;
        off.push(by);
        if (Math.abs(by) > Math.abs(worst[1])) worst = [`${s}, ${height.toFixed(0)} m by ${dbh.toFixed(2)} m`, by];
      }
  }
  const mean = Math.sqrt(off.reduce((sum, v) => sum + v * v, 0) / off.length);
  const lean = off.reduce((sum, v) => sum + v, 0) / off.length;
  console.log(`${off.length} trees: off by ${(100 * mean).toFixed(1)} %, ${(100 * lean).toFixed(1)} % to one side, at most ${(100 * worst[1]).toFixed(0)} % (${worst[0]})`);
  expect(off.length).toBeGreaterThan(200);
  expect(mean).toBeLessThan(0.11);
  expect(Math.abs(lean)).toBeLessThan(0.03);
});

test("a stouter tree has the wider crown, and one that grew in the open a deeper one", () => {
  const [thin, stout] = [0.22, 0.44].map((dbh) => treePhysics("loblolly", { height: 20, dbh })) as [ReturnType<typeof treePhysics>, ReturnType<typeof treePhysics>];
  expect(stout.crownArea / thin.crownArea).toBeCloseTo(2, 6);
  expect(stout.crownBase).toBe(thin.crownBase);
  const own = SPECIES.whiteoak;
  const size = { height: own.height, dbh: inTheOpen(own).dbh };
  const [among, alone] = [treePhysics("whiteoak", size), treePhysics("whiteoak", { ...size, open: true })];
  expect(alone.crownBase).toBeLessThan(among.crownBase);
  expect(alone.crownArea).toBeGreaterThan(among.crownArea);
});
