/** Holds the numbers written into the page's sentences to what the engine answers, and the opening's trucks to the road. */
import { expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { LENGTH, place } from "./client/routes";
import { run } from "./client/wasi";
import early, { printed } from "./figures/early";
import ownday from "./figures/ownday";
import { input as dayOf } from "./scenarios/ownday";
import aim,{ FC, PRICES, ruleAim, STRONGER, YARDS } from "./figures/aim";
import bridge from "./figures/bridge";
import salt, { AGES, erfc, LEVELS, OTHERS, way } from "./figures/salt";
import { CARDS } from "./cards";
import { staysOf } from "./client/labs/fleet-day";
import { deal, lotsOf, nearest, sitesOf, supply, type Table } from "./client/labs/haul-plan";
import { network } from "./client/labs/haul-ways";
import { asCompiled, knows, textAsCompiled } from "./data";
import bridges from "./figures/bridges";
import calcine from "./figures/calcine";
import country from "./figures/country";
import bids, { ITEMS, quarters } from "./figures/bids";
import drying, { PLACES } from "./figures/drying";
import { districts } from "./districts";
import closings, { CITIES } from "./figures/closings";
import docks, { busy, DOCKS } from "./figures/docks";
import { mills, onMap } from "./districts";
import fuel, { FUELS } from "./figures/fuel";
import owners, { BANDS, FIRST, LAST, short } from "./figures/owners";
import { TILES } from "./tiles";
import price from "./figures/price";
import stock from "./figures/stock";
import rerun from "./figures/rerun";
import cubic from "./figures/cubic";
import dependence from "./figures/dependence";
import fleet from "./figures/fleet";
import haul from "./figures/haul";
import { tables, type Ask } from "./figures/lib";
import rawmix, { saturation } from "./figures/rawmix";
import grind from "./figures/grind";
import * as mill from "./scenarios/grind";
import tariff, { parts, spoken as rule } from "./figures/tariff";
import * as bill from "./scenarios/tariff";
import overhaul from "./figures/overhaul";
import { begins, REGIONS, spoken } from "./scenarios/overhaul";
import lasting, { first } from "./figures/lasting";
import * as ahead from "./scenarios/lasting";
import repair from "./figures/repair";
import replan, { END, longest } from "./figures/replan";
import rescue from "./figures/rescue";
import bare, { POUNDS, takes } from "./figures/bare";
import cores, { BREAKS, ORDER } from "./figures/cores";
import hose, { LOAD } from "./figures/hose";
import season from "./figures/season";
import silo, { PRICE } from "./figures/silo";
import * as cement from "./scenarios/silo";
import slagfeed, { brought, limestone, MIXES as FEEDS } from "./figures/slagfeed";
import shock from "./figures/shock";
import trucks from "./figures/trucks";
import swap from "./figures/swap";
import billed from "./figures/bills";
import joules from "./figures/joules";
import setting, { clock } from "./figures/setting";
import wait from "./figures/wait";
import stops from "./figures/stops";
import dollar from "./figures/dollar";
import leftover from "./figures/leftover";
import binds, { RULES, dayOf as asKnownOn } from "./figures/binds";
import co2, { BEFORE } from "./figures/co2";
import { args as co2Args, files as co2Files } from "./scenarios/co2";
import { site, stateName } from "./names";
import { points, records, skies } from "./records";
import { allowed, groups, limitOf, most, weigh } from "./scenarios/axles";
import { calm, play, type Day } from "./scenarios/day";
import { TESTED } from "./scenarios/swap";
import { fahrenheit, MORTARS } from "./scenarios/setting";
import { ALL, bills, FIXES, flip, trips } from "./scenarios/bills";
import { MIXES } from "./scenarios/wait";
import { books, DISPATCHERS, read, wanted, type Dispatcher } from "./scenarios/fleet";

const archived = ["plants", "terminals", "ash", "weather"];
records.load = async (name) => (name as string) === "haul" ? asCompiled("archive/twin/haul.json", "twin haul") : JSON.parse(readFileSync(join(import.meta.dir, archived.includes(name) ? "../../archive/twin" : "../data", `${name}.json`), "utf8"));

const wasm = readFileSync(resolve(import.meta.dir, "../engine/dist/fconc.wasm"));
const module = await WebAssembly.compile(wasm);
test("no two figures begin their styles with the same class", () => {
  // Several figures stand on one page, and `.co2` once meant the fuel's drawing and the plant's.
  const dir = join(import.meta.dir, "styles");
  const by = new Map<string, Set<string>>();
  for (const file of readdirSync(dir).filter((f) => /^5-(?!story)/.test(f))) {
    const css = readFileSync(join(dir, file), "utf8").replace(/\/\*[\s\S]*?\*\//g, "");
    for (const [, list] of css.matchAll(/(?:^|[{}])\s*([^{}@]+)\{/g))
      for (const one of list!.split(/,(?![^(]*\))/)) {
        const name = one.trim().match(/^(?::is\()?[.#]([\w-]+)/)?.[1];
        if (name) by.set(name, (by.get(name) ?? new Set()).add(file));
      }
  }
  expect(by.size).toBeGreaterThan(40);
  expect([...by].filter(([, files]) => files.size > 1).map(([name, files]) => `${name}: ${[...files].join(", ")}`)).toEqual([]);
});

test("names from the federal files read as people write them", () => {
  for (const [name, state, said] of [
    ["LAFARGE NORTH AMERICA, INC. - BISMARK TERMINAL", "ND", "Lafarge North America, Bismarck Terminal, ND"],
    ["HOLCIM (US) INC-HOLCIM (US) INC - KANSAS CITY TERMINAL", "MO", "Holcim, Kansas City Terminal, MO"],
    ["HOLCIM (US) INC-ST  LOUIS TERMINAL", "MO", "Holcim, St. Louis Terminal, MO"],
    ["ROANOKE CEMENT COMPANY LLC-NORFOLK TERMINAL", "VA", "Roanoke Cement Company, Norfolk Terminal, VA"],
    ["MEDUSA CEMENT CO., CHATTANOOGA DOCK", "TN", "Medusa Cement Company, Chattanooga Dock, TN"],
    ["HM SOUTHEAST CEMENT  LLC - (DORAVILLE TERMINAL)", "GA", "HM Southeast Cement, Doraville Terminal, GA"],
    ["HOLCIM (US) INC. D/B/A LAFARGE ZILWAUKEE TERMINAL", "MI", "Lafarge Zilwaukee Terminal, MI"],
    ["OZINGA MATERIALS & LOGISTICS - CHICAGO, IL - NORTH BRANCH", "IL", "Ozinga Materials & Logistics, Chicago, North Branch, IL"],
    ["LAFARGE NORTH AMERICA, INC. - VANCOUVER, WA TERMINAL 6", "WA", "Lafarge North America, Vancouver, Terminal 6, WA"],
    ["Union Bridge MD", "MD", "Union Bridge, MD"],
    ["AMRIZE STE GENEVIEVE PLANT", "MO", "Amrize Ste. Genevieve Plant, MO"],
  ] as const)
    expect(site(name, state)).toBe(said);
});

const ask: Ask = async (args, files = {}) => {
  const tree = new Map<string, Uint8Array>([["self/fconc.wasm", wasm]]);
  for (const [k, v] of Object.entries(files)) tree.set(k, new TextEncoder().encode(typeof v === "string" ? v : JSON.stringify(v)));
  const r = await run(module, args, tree);
  const e = JSON.parse(r.stdout);
  return { exit: r.exit, data: e.data, refusal: e.refusal, ms: r.ms, text: r.stdout };
};
const home = readFileSync(join(import.meta.dir, "home.ts"), "utf8");
/** The sentence has to be on the page for its number to be worth checking. */
const says = (text: string) => expect(home, `the page no longer says “${text}”`).toContain(text);

const mornings: [string, Partial<Day>, yards: number, cost: number][] = [
  ["calm", {}, 45, 0],
  ["the plant down for an hour", { outage: 60 }, 29, 2520],
  ["the bridge posted", { posted: true }, 30, 2220],
  ["the permit lapsing", { permit: true }, 29, 2280],
  ["the driver near 14 hours", { driver: true }, 31, 1800],
];
const played = new Map(await Promise.all(mornings.map(async ([name, change]) => [name, await play(ask, { ...calm, ...change })] as const)));

test("each broken morning places the yards and costs the money it should", () => {
  for (const [name, , yards, cost] of mornings) {
    const p = played.get(name)!;
    expect([p.delivered, Math.round(p.cost)], name).toEqual([yards, cost]);
  }
});

test("posting the bridge holds Truck 2 with the footing, and the deck’s third load with it", () => {
  says("Post the bridge and Truck 2 never leaves with the footing.");
  const lost = played.get("the bridge posted")!.trips.filter((t) => t.status !== "Delivered");
  expect(lost.map((t) => [t.truck, t.pour])).toEqual([
    ["T2", "footing"],
    ["T2", "tower"],
  ]);
});

test("a driver short on hours costs a trip and no concrete", () => {
  says("so a driver short on hours costs a trip and no concrete");
  expect(played.get("the driver near 14 hours")!.held).toBe(0);
});

test("eight more minutes a batch saves the morning the outage would have cost", async () => {
  says("with 8 more minutes a batch, the plant stops between two batches and no truck is caught full");
  const p = await play(ask, { ...calm, outage: 60, slow: 8 });
  expect([p.delivered, p.held]).toEqual([45, 0]);
});

test("the bridge formula rounds as the federal table does, also where it falls on an exact half", () => {
  // From the table in FHWA's "Bridge Formula Weights": axles, feet between the first and the last, pounds.
  for (const [n, feet, pounds] of [
    [3, 21, 51_500], [3, 23, 53_000], [3, 25, 54_500], [3, 27, 56_000], [3, 29, 57_500], [3, 31, 59_000],
    [5, 18, 59_000], [5, 22, 61_500], [5, 26, 64_000], [5, 30, 66_500], [5, 38, 71_500],
  ] as const)
    expect(allowed(n, feet), `${n} axles over ${feet} ft`).toBe(pounds);
});

test("the map of what the lifting axles allow is what the engine lets through, a quarter yard at a time", async () => {
  const settings = [[1500, 1500], [8000, 1500], [19_500, 1500], [1500, 6000], [14_000, 6000], [8000, 13_000], [14_000, 13_000], [16_000, 13_000], [17_000, 12_500], [19_500, 13_000]] as const;
  await Promise.all(settings.map(async ([pusher, booster]) => {
    const edge = most({ pusher, booster });
    for (const yards of [edge, edge + 0.25]) {
      const s = { ...bridge.state, yards, pusher, booster };
      const d = await bridge.run(ask, s);
      expect([d.ok, d.checks.length], `${yards} cu yd with ${pusher} and ${booster} lb`).toEqual([yards === edge, groups(weigh(s)).length + 1]);
      // The engine's limits are the ones the map is worked out with.
      for (const g of groups(weigh(s))) expect(d.checks.find((c) => c.from === g.from && c.to === g.to && c.limit !== 80_000)?.limit, g.id).toBe(limitOf(g));
    }
  }));
});

test("the booster takes the truck from 4 cubic yards to 9, 35 feet behind the front wheels", async () => {
  says("This mixer swings a fifth axle down 35 feet behind its front wheels, and what it may carry goes from 4 cubic yards to 9.");
  const { pusher, booster } = bridge.state;
  expect([most({ pusher, booster }), most({ pusher, booster: 0 })]).toEqual([9, 4]);
  const d = await bridge.run(ask, bridge.state);
  expect([d.ok, d.checks.length, Math.floor(d.checks.find((c) => c.to - c.from === 4 && c.feet)!.feet)]).toEqual([true, 16, 35]);
});

test("the hose stops at the order’s limit, and the drum knows of the sand what the ticket doesn’t", async () => {
  says("If the sand came in one point wetter than anybody wrote down, the drum is nearly 16 gallons ahead before the hose opens.");
  const { yards, cement, sand, batched, most } = LOAD;
  // By hand: a pull is 5 gallons of 8.33 lb, and a point is a hundredth of the sand's dry weight.
  const room = ((most - batched) * cement) / 8.33;
  for (const points of [0, 1, 2])
    for (const out of ["0", "0.25", "1"])
      await Promise.all(
        [5, 15, 20, 25, 40].flatMap((asked) =>
          [false, true].map(async (probe) => {
            const s = { ask: asked, sand: points, out, probe };
            const d = await hose.run(ask, s);
            const name = JSON.stringify(s);
            const left = 1 - Number(out) / yards;
            const pulls = out === "1" ? 0 : Math.min(asked, 5 * Math.floor((room * left) / 5)) / 5;
            expect(d.pulls.map((p) => p === null), name).toEqual(d.pulls.map((_, i) => i < pulls));
            const water = (pulls * 5 * 8.33) / (cement * left);
            expect(d.ticket, name).toBeCloseTo(batched + water, 4);
            expect(d.drum, name).toBeCloseTo(batched + water + (probe ? 0 : (points * sand) / 100 / cement), 4);
            expect(d.room, name).toBeCloseTo(room * left, 2);
            expect(d.extra, name).toBeCloseTo(probe ? 0 : (points * sand * left) / 100 / 8.33, 2);
            expect(hose.say(s, d) + hose.view(s, d), name).not.toMatch(/NaN|undefined|null|Infinity|-\d/);
          }),
        ),
      );
  const d = await hose.run(ask, hose.state);
  expect([d.ticket.toFixed(3), d.drum.toFixed(3), d.extra.toFixed(1), d.room.toFixed(1)]).toEqual(["0.442", "0.465", "15.6", "20.3"]);
}, 400_000);

test("the short pour: the trucks bring what their pounds fill, and an eighth of an inch takes one more yard", async () => {
  says("where it sits an eighth of an inch too low, this slab takes one more yard.");
  // CIP 8's own example: 32,220 lb at 151 lb a cubic foot come to 7.9 yards of the 8.
  expect([POUNDS, takes(4), takes(4.125) - takes(4)]).toEqual([32_220, 32, 1]);
  await Promise.all(
    [147, 149, 149.5, 151, 153].flatMap((pcf) =>
      [0, 0.125, 0.5].map(async (low) => {
        const s = { pcf, low };
        const d = await bare.run(ask, s);
        const name = JSON.stringify(s);
        const yards = 32_220 / (pcf * 27);
        expect(d.trucks.length, name).toBe(4);
        for (const came of [...d.trucks, d.relative * 8]) expect(came, name).toBeCloseTo(yards, 6);
        const short = (108 * 24 * (4 + low)) / 12 / 27 - 4 * yards;
        const words = bare.say(s, d);
        const feet = 108 - (4 * yards * 27 * 12) / (4 + low) / 24;
        if (feet > 0.2) expect(words, name).toContain(`The last ${feet.toFixed(1)} feet stay bare.`);
        else expect(words, name).toContain(short < -0.05 ? `The slab is full, with ${(-short).toFixed(1)} yards to spare.` : "The slab is full.");
        expect(words + bare.view(s, d), name).not.toMatch(/NaN|undefined|null|Infinity|:-\d/);
      }),
    ),
  );
}, 400_000);

test("a plant that stops: loads that are out stay as they are, and the new plan sends no truck to two places", async () => {
  says("Six loads are out or poured already, and those stay as they are. The engine plans the other five again");
  const start = await replan.run(ask, replan.state);
  expect([start.out.length, start.before.length, start.calls.length, start.yards]).toEqual([6, 11, 4, 107]);
  const meet = (a: number[], b: number[]) => a[0]! < b[1]! && b[0]! < a[1]!;
  await Promise.all(
    [0, 20, 60, 80, 110].flatMap((at) =>
      [15, 60, 90].map(async (long) => {
        const s = { ...replan.state, at, long };
        const d = await replan.run(ask, s);
        const name = JSON.stringify(s);
        // Every load of every pour has a truck, and nobody is in two places.
        expect([d.held, d.yards, d.after.length], name).toEqual([[], 107, 11]);
        d.after.forEach((a, i) => {
          for (const b of d.after.slice(i + 1)) {
            expect(a.truck === b.truck && meet([a.batch, a.back], [b.batch, b.back]), `${name}: truck ${a.truck}`).toBe(false);
            expect(a.plant === b.plant && meet([a.batch, a.leaves], [b.batch, b.leaves]), `${name}: ${a.plant} plant`).toBe(false);
            expect(a.pour === b.pour && meet([a.there, a.done], [b.there, b.done]), `${name}: ${a.pour}`).toBe(false);
          }
          expect(a.plant === "north" && meet([a.batch, a.leaves], d.down), `${name}: a batch while the plant is down`).toBe(false);
        });
        expect(longest(d.after, "deck"), name).toBeLessThanOrEqual(s.gap);
        // Whoever was sent before the news goes on as planned, and the list names all that changes and nothing else.
        const sent = d.before.filter((t) => t.batch <= at);
        expect(d.out.length, name).toBe(sent.length);
        for (const t of sent) expect(d.after, name).toContainEqual(t);
        const changed = d.before.filter((t) => !d.after.some((a) => Bun.deepEquals(a, t)));
        expect(d.calls.map((c) => `${c.was.pour} ${c.was.load}`).sort(), name).toEqual(changed.map((t) => `${t.pour} ${t.load}`).sort());
        const words = replan.say(s, d);
        expect(words, name).toContain(changed.length ? "to call about, and all 107 yards still get poured." : "Nobody to call.");
        // The drawing has room for the last truck's way back.
        expect(Math.max(...d.after.map((t) => t.back)), name).toBeLessThanOrEqual(END);
        expect(words + replan.view(s, d), name).not.toMatch(/NaN|undefined|null|Infinity|:-\d/);
      }),
    ),
  );
}, 400_000);

test("a month at the silo: the engine finds exactly what went wrong, and rounding is told apart from it", async () => {
  says("The engine adds up each ticket and each day to the pound. Then it takes out what is only rounding, and what is left is really gone.");
  // Halves go to the even ton.
  expect([cement.posted(3000), cement.posted(5000), cement.posted(4999), cement.posted(5001)]).toEqual([4000, 4000, 4000, 6000]);
  for (const cause of ["none", "scale", "short", "gauge"] as const)
    for (const tons of [0.5, 2.5, 5])
      for (const round of [true, false]) {
        const s = { cause, tons, round };
        const name = JSON.stringify(s);
        const weeks = cement.month(s);
        expect(weeks.flatMap((w) => w.tickets).length, name).toBe(cement.CAME);
        // Loads of 10 cubic yards at 564 lb a yard, each day's batches a few hundred pounds off that.
        const batched = weeks.flatMap((w) => w.batched).reduce((a, b) => a + b, 0);
        expect(Math.abs(batched / (cement.CARRIED * 10 * 564) - 1), name).toBeLessThan(0.001);
        for (const w of weeks) expect(w.closing, name).toBeGreaterThan(0);
        const d = await silo.run(ask, s);
        const wrong = { none: [0, 0, 0, 0], scale: [tons, tons, tons, tons], short: [0, 0, tons, 0], gauge: [0, -tons, tons, 0] }[cause];
        d.weeks.forEach((w, i) => {
          expect(w.missing, `${name}, week ${i + 1}`).toBeCloseTo(wrong[i]!, 9);
          expect(w.off, name).toBeCloseTo(w.rounding + w.missing, 9);
          expect(w.rounding, name).toBeCloseTo(round ? weeks[i]!.batched.reduce((n, v) => n + v - cement.posted(v), 0) / cement.TON : 0, 9);
          // It never names a cause from a count alone.
          expect(w.cause, name).toBe("Indeterminate");
        });
        const [words, view] = [silo.say(s, d), silo.view(s, d)];
        expect(words + view, name).not.toMatch(/NaN|undefined|null|Infinity|-0\.0/);
        expect(view.split(">Adds up<").length - 1, name).toBe(wrong.filter((v) => !v).length);
        if (cause === "scale") expect(words, name).toContain(`$${(4 * tons * PRICE).toLocaleString("en-US")}.`);
      }
}, 400_000);

test("slag in the kiln's feed: the patent's three mixes balance, and the CO2 is what EPA's equation gives", async () => {
  says("Trade 95 kg of limestone for 100 kg of slag, and a tonne of nearly the same clinker sends 37 kg less up the stack. A kiln that makes a million tonnes a year saves 37,200 tonnes.");
  expect(limestone(0) - limestone(100)).toBeCloseTo(95, 0);
  // The slurry of Tables III to V: percent of SiO2 and MgO. The slag has 13.93 and 6.99.
  const slurry = { 0: [14.01, 0.48, 21.78], 50: [14.11, 0.47, 21.78], 100: [14.13, 0.46, 21.47] } as const;
  for (const kg of [0, 50, 100] as const) {
    const m = FEEDS[kg];
    const [silica, magnesia, inClinker] = slurry[kg];
    // As much feed as brings the silica that the slag doesn't. Then lime and magnesia have to come out right too.
    const feed = (inClinker - 0.001 * kg * 13.93) / silica;
    expect(feed * m.lime + brought(kg).cao, `lime with ${kg} kg`).toBeCloseTo(m.cao, 1);
    expect(feed * magnesia + brought(kg).mgo, `magnesia with ${kg} kg`).toBeCloseTo(m.mgo, 1);
    for (const year of [0.5, 1, 2.5]) {
      const s = { slag: `${kg}` as const, year };
      const d = await slagfeed.run(ask, s);
      const co2 = 10 * (0.785 * (m.cao - brought(kg).cao) + 1.092 * (m.mgo - brought(kg).mgo));
      expect(d.co2, `CO2 with ${kg} kg`).toBeCloseTo(co2, 6);
      // 178 kJ split a mole of calcite, and some 100 one of magnesite.
      expect(Math.abs(d.heat / ((m.cao - brought(kg).cao) * 0.0178 / 0.560774 + ((m.mgo - brought(kg).mgo) * 0.01) / 0.403044) - 1), `heat with ${kg} kg`).toBeLessThan(0.01);
      const [words, view] = [slagfeed.say(s, d), slagfeed.view(s, d)];
      expect(words + view, `${kg} kg`).not.toMatch(/NaN|undefined|null|Infinity|-\d/);
      // The squares hold as many kilograms as the lists beside them say.
      const held = (kind: string) => 10 * view.split(`<i class="${kind}"></i>`).length - 20 + [...view.matchAll(new RegExp(`<u class="${kind}" style="width:([\\d.]+)%"`, "g"))].reduce((n, m) => n + Number(m[1]) / 10, 0);
      expect(held("gas"), `${kg} kg`).toBeCloseTo(d.co2, 0);
      expect(held("spared"), `${kg} kg`).toBeCloseTo(d.plain.co2 - d.co2, 0);
      expect(held("stone") + held("slag") + held("rest"), `${kg} kg`).toBeCloseTo(1000, 0);
    }
  }
  const d = await slagfeed.run(ask, slagfeed.state);
  expect(slagfeed.view(slagfeed.state, d)).toContain("37,200 t less");
}, 400_000);

test("a low break: the engine closes the case exactly when no required step is left", async () => {
  says("One test broke 620 psi under the 4,000 on the order.");
  expect(ORDER - (BREAKS[0]! + BREAKS[1]!) / 2).toBe(620);
  const calcs = ["short", "spare"] as const;
  // Both sides of both rules, and right on them: an average of 3,400 and a weakest core of 3,000.
  const drilled: [first: number, others: number][] = [[3000, 3600], [2950, 3700], [3000, 3550], [3400, 3400], [4400, 2900], [4400, 3000], [2400, 2400]];
  await Promise.all(
    calcs.flatMap((calc) =>
      drilled.flatMap(([first, others]) =>
        [[false, false], [false, true], [true, false], [true, true]].map(async ([skip, mended]) => {
          const s = { calc, first, others, skip: skip!, mended: mended! };
          const d = await cores.run(ask, s);
          const name = JSON.stringify(s);
          const [mean, least] = [(first + 2 * others) / 3, Math.min(first, others)];
          const sound = first + 2 * others >= 10_200 && least >= 3000;
          const taken = calc === "short" && !skip;
          expect(d.closed, name).toBe(calc === "spare" || (taken && (sound || !!mended)));
          expect(d.refusal, name).toBe(d.closed ? null : "FCONC-REF-116");
          expect(d.steps, name).toMatchObject({
            ValidityReview: "done",
            StructuralCalc: "done",
            Cores: calc === "spare" ? "off" : taken ? "done" : "open",
            Remediation: !taken || sound ? "off" : mended ? "done" : "open",
            Closure: "open",
          });
          if (taken) {
            expect(d.cores!.mean, name).toBeCloseTo(mean, 6);
            expect([d.cores!.least, d.cores!.meanOk, d.cores!.leastOk], name).toEqual([least, first + 2 * others >= 10_200, least >= 3000]);
          } else expect(d.cores, name).toBeNull();
          const words = cores.say(s, d);
          expect(/^<b>Closed/.test(words), name).toBe(d.closed);
          expect(words + cores.view(s, d), name).not.toMatch(/NaN|undefined|null|Infinity/);
        }),
      ),
    ),
  );
}, 400_000);

test("the raw mix chart’s lines pass through what the engine says of the blend", async () => {
  for (const low of [70, 80, 86]) {
    const r: any = await rawmix.run(ask, { ...rawmix.state, low });
    const part = r.data.draws.find((x: any) => x.lot === "limestone")!.dry_tonnes;
    const lime = Number(part.numerator) / Number(part.denominator);
    r.data.members.forEach((m: any, i: number) => {
      const lsf = Number(m.moduli.lsf.value.numerator) / Number(m.moduli.lsf.value.denominator);
      expect(saturation(i, lime)).toBeCloseTo(lsf, 6);
      // Drawn as a straight line between its two ends.
      expect(saturation(i, 0) + ((saturation(i, 100) - saturation(i, 0)) * lime) / 100).toBeCloseTo(lsf, 1);
    });
  }
});

test("the repair pass places the 7-yard footing beside the 16-yard deck", async () => {
  says("the 16-yard deck takes the early slot and the 7-yard footing is turned away");
  const d: any = await repair.run(ask, repair.state);
  expect([Number(d.served_yd3), Number(d.repair.served_yd3), Number(d.oracle.served_yd3)]).toEqual([16, 23, 23]);
});

test("about 44% of limestone leaves as gas", async () => {
  says("The gas is about 44% of the weight");
  const d: any = await calcine.run(ask, { ...calcine.state, kg: 100, extent: 100 });
  expect(Number(d.co2.gross.numerator) / Number(d.co2.gross.denominator)).toBeCloseTo(44, 0);
});

test("the late report joins two cases on day 17", async () => {
  says("On day 17 the report arrives and joins them.");
  const said = async (day: number) => season.say({ ...season.state, day }, await season.run(ask, { ...season.state, day }));
  expect(await said(16)).toContain("Two open cases");
  expect(await said(17)).toContain("One case, all seven tests");
});

test("the drifting plant never needs less than the steady one", async () => {
  says("the drifting plant fails far more often at the same target");
  const said = dependence.say(dependence.state, await dependence.run(ask, dependence.state));
  expect(said).toContain("The drifting plant needs");
});

/* ---------- The numbers in the headlines and on the share cards, from the public records ---------- */
const card = (name: keyof typeof CARDS, text: string) => expect([...CARDS[name].head, ...CARDS[name].facts].join(" ").replaceAll("*", ""), `the ${name} card no longer says “${text}”`).toContain(text);
/** What a figure says as it stands on the page. */
const opens = async (f: { state: any; run: any; say: any }) => String(f.say(f.state, await f.run(ask, f.state))).replace(/<[^>]+>/g, "");

test("51 of 204 Pittsburgh bridges turn away ten yards", async () => {
  says("One truck. 204 bridges. *One call*.");
  card("load", "51 say no.");
  card("load", "204 bridges.");
  expect(await opens(bridges)).toContain("51 of 204 bridges are rated below this truck");
});

test("the cheapest Missouri yard costs $54.76, and the checker accepts its proof", async () => {
  card("strength", "$54.76 of materials");
  card("strength", "Gap to the minimum: 0");
  const d: any = await cubic.run(ask, cubic.state);
  expect(cubic.say(cubic.state, d)).toContain("$54.76 is the least it can cost.");
  expect(d.verified_optimal).toBe(true);
});

test("96 mornings turn a $2,220 loss into $24, with every yard placed", async () => {
  card("dispatch", "It played 96");
  card("dispatch", "As booked: −$2,220");
  card("dispatch", "Best plan: −$24");
  card("dispatch", "All 45 yards placed");
  const d: any = await rescue.run(ask, rescue.state);
  expect(d.tried).toHaveLength(96);
  expect([Math.round(d.before.cost), Math.round(d.tried[d.best].cost), d.tried[d.best].delivered]).toEqual([2220, 24, 45]);
  // Nothing it tried does better, and doing nothing is the morning as booked.
  expect(Math.min(...d.tried.map((t: any) => t.cost ?? Infinity))).toBe(d.tried[d.best].cost);
}, 400_000);

test("two federal tables bound 90 plants, and Florida’s clash", async () => {
  const d: any = await country.run(ask, country.state);
  expect(d.c.plants).toHaveLength(90);
  expect(country.say(country.state, d)).toContain("Bloomsdale, MO made 3.57 to 3.95 million tonnes.");
  expect(d.found.flatMap((f: any, i: number) => (f.bounds ? [] : [d.c.districts[i][0]]))).toEqual(["Florida"]);
});

test("the ready-mix yards on the map are the ones in the archive, and the card counts those near the plant", async () => {
  const table = JSON.parse(readFileSync(join(import.meta.dir, "../../archive/twin/readymix.json"), "utf8"));
  const [state, lat, lon] = ["state", "latitude", "longitude"].map((k) => table.columns.indexOf(k)) as [number, number, number];
  const there: [number, number][] = table.places.filter((p: any) => p[lat] && !["AK", "HI", "PR"].includes(p[state])).map((p: any) => [Number(p[lon]), Number(p[lat])]);
  const yards = await records.load("yards");
  expect(yards.places).toBe(there.length);
  // Half a step may have been rounded either way.
  const left = new Map<string, number>();
  for (const [x, y] of points(yards.at)) left.set(`${x} ${y}`, (left.get(`${x} ${y}`) ?? 0) + 1);
  const either = (v: number) => [...new Set([Math.round(v * 100 - 1e-6), Math.round(v * 100 + 1e-6)])];
  const spots = there.map(([lon, lat]) => either(lon).flatMap((x) => either(lat).map((y) => `${x} ${y}`))).sort((a, b) => a.length - b.length);
  const missed = spots.filter((all) => {
    const spot = all.find((k) => left.get(k));
    if (spot) left.set(spot, left.get(spot)! - 1);
    return !spot;
  });
  expect(missed).toEqual([]);
  const plants: any = await records.load("plants");
  const { card }: any = await country.run(ask, country.state);
  const p = plants.plants.find((p: any) => p.msha_id === "2300284");
  const home = p.stands ?? p;
  const rad = (v: number) => (v * Math.PI) / 180;
  const miles = ([x, y]: [number, number]) => {
    const [a, b] = [rad(Number(home.latitude)), rad(y)];
    return 3958.8 * Math.acos(Math.min(1, Math.sin(a) * Math.sin(b) + Math.cos(a) * Math.cos(b) * Math.cos(rad(x - Number(home.longitude)))));
  };
  // The map keeps a hundredth of a degree, so a yard on the edge may fall on the other side of it.
  expect(Math.abs(card.yards - there.filter((at) => miles(at) < 60).length)).toBeLessThanOrEqual(3);
});

test.skipIf(!knows.has("twin haul"))("the haul scene ships what the engine says, with everything open and with a district closed", async () => {
  says("all 68 million tonnes from 94 plants and 34 ports to 3,108 counties");
  card("market", "94 plants, 34 ports");
  card("market", "3,108 counties");
  // The ranking of closures is worked out when the site is built, and plays no part in the plan.
  tables.load = async () => ({ losses: [] }) as any;
  const table: Table = await records.load("haul");
  const count = (kind: string) => table.origins.filter((o) => o.kind === kind);
  expect([count("plants").flatMap((o) => o.sites).length, count("port").length, table.places.length]).toEqual([94, 34, 3108]);
  const walk = nearest(table, sitesOf(table));
  let step = walk.next();
  while (!step.done) step = walk.next();
  const near = step.value;
  const takes = table.places.map((p) => Number(p[2]));
  const all = takes.reduce((a, b) => a + b, 0);
  expect(Math.round(all / 1e6)).toBe(68);
  const lots = lotsOf(takes);
  for (const without of ["all", "California", "Florida"]) {
    const state = { ...haul.state, without };
    const d: any = await haul.run(ask, state);
    const now = Object.fromEntries(d.now.origins.map((o: any) => [o.name, o]));
    const open = table.origins.map((o) => (o.name === without ? undefined : now[o.name]));
    const legs = supply(near, open.map((o) => o?.value), open.map((o) => o?.tonnes), takes);
    const sent = new Float64Array(table.origins.length);
    let km = 0;
    legs.forEach((leg, j) => {
      let got = 0;
      for (const [i, t] of leg) ((sent[i]! += t), (got += t), (km += t * near.km[i * near.counties + j]!));
      expect(got).toBeCloseTo(takes[j]!, 3);
    });
    open.forEach((o, i) => expect(Math.abs(sent[i]! - (o?.tonnes ?? 0)), `${table.origins[i]!.name} without ${without}`).toBeLessThan(1));
    // The engine prints the values and the mean to a tenth of a kilometre.
    expect(Math.abs(km / all - d.now.mean), `the mean haul without ${without}`).toBeLessThan(0.11);
    // Drawn in lots, no origin is out by more than two of them.
    const drawn = new Float64Array(table.origins.length);
    deal(legs, lots).forEach((i, l) => (drawn[i]! += lots.tons[l]!));
    open.forEach((o, i) => expect(Math.abs(drawn[i]! - (o?.tonnes ?? 0))).toBeLessThan(50_000));
  }
});

test("every load between two regions has a way over the tracks, unbroken from city to city", async () => {
  const bills = JSON.parse(readFileSync(join(import.meta.dir, "../../archive/twin/rail.json"), "utf8"));
  const tracks = await records.load("rails");
  // The last point of a line, and its first.
  const end = (line: number[]) => [0, 1].map((o) => line.reduce((sum, v, i) => (i % 2 === o ? sum + v : sum), 0));
  const apart = (a: number[], b: number[]) => Math.hypot(a[0]! - b[0]!, a[1]! - b[1]!);
  const long = (line: number[]) => line.reduce((sum, _, i) => (i > 1 && i % 2 === 0 ? sum + Math.hypot(line[i]!, line[i + 1]!) : sum), 0);
  const ways = bills.moves.filter((m: any) => m.from !== m.to);
  expect(ways.length).toBeGreaterThan(150);
  let near = 0;
  for (const m of ways) {
    const name = `${m.from}>${m.to}`;
    const route = tracks.routes[name]!;
    expect(route, `the way from ${m.from_name} to ${m.to_name}`).toBeDefined();
    let [here, km] = [undefined as number[] | undefined, 0];
    for (const n of route) {
      const line = tracks.used[Math.abs(n) - 1]!;
      const ends = [line.slice(0, 2), end(line)];
      const [from, to] = n > 0 ? ends : ends.reverse();
      expect(apart(from!, here ?? tracks.cities[m.from]!), `${name} before line ${n}`).toBeLessThan(here ? 0.2 : 60);
      here = to;
      km += long(line);
    }
    expect(apart(here!, tracks.cities[m.to]!), `the end of ${name}`).toBeLessThan(60);
    if (Math.abs(km / (Number(m.miles) * 1.609344) - 1) <= 1 / 6) near++;
  }
  // `Tracks` in records.ts says 62 % are within a sixth of the miles that were billed.
  expect(Math.round((100 * near) / ways.length)).toBe(62);
});

test("the rivers and tracks that are drawn are as long as the engine counts them", async () => {
  const table = JSON.parse(readFileSync(join(import.meta.dir, "../../archive/twin/route.json"), "utf8"));
  const ways = await records.load("ways");
  const starts = table.origins.length;
  expect(ways.ids).toEqual([...table.origins, ...table.terminals].map((p: any) => p.id));
  const [rivers, tracks] = [network(ways.rivers), network(ways.tracks)];
  let [barges, trains] = [0, 0];
  const same = (km: number, told: number, name: string) => expect(Math.abs(km - told), name).toBeLessThan(1.1);
  for (const [i, j, km, inland] of table.water) {
    // A ship's way over a lake or the sea is not drawn, and a port's own dock may be the terminal.
    if (!inland || ways.rivers.stand[starts + j]!.includes(ways.rivers.stand[i]![0]!)) continue;
    same(rivers.km(i, starts + j), km, `by barge from ${table.origins[i].name} to ${table.terminals[j].name}`);
    barges++;
  }
  table.rail.forEach((row: (number | null)[], i: number) =>
    row.forEach((km, j) => {
      if (km === null) return;
      same(tracks.km(i, starts + j), km, `by train from ${table.origins[i].name} to ${table.terminals[j].name}`);
      trains++;
    }),
  );
  expect([barges > 800, trains > 29_000]).toEqual([true, true]);
  // Thirty thousand ways take three seconds on a calm machine.
}, 400_000);

test.skipIf(!knows.has("twin route"))("the cost view colours every county and draws every way that the engine names", async () => {
  tables.load = async () => ({ losses: [] }) as any;
  const [table, ways]: [Table, any] = [await records.load("haul"), await records.load("ways")];
  const [rivers, tracks] = [network(ways.rivers), network(ways.tracks)];
  const all = table.places.reduce((sum, p) => sum + Number(p[2]), 0);
  const usual = { ...haul.state, look: "cost" as const };
  for (const change of [{}, { year: "2022" }, { from: "2300284" }, { to: "47157" }, { from: "2300284", to: "47157" }]) {
    const state = { ...usual, ...change };
    const d: any = await haul.run(ask, state);
    const { cost }: any = haul.scene!(state, d);
    // The colours lie at the middles of the haul's counties, so both tables must have them in one order.
    const map: any[] = (await ask(["twin", "route"])).data.map as any;
    expect(map.map(([code]) => code)).toEqual(cost.codes);
    expect(cost.codes.length).toBe(table.places.length);
    expect(d.freight.tonnes).toBe(all);
    if (state.from === "any") expect(cost.dollars.every((v: number | null) => v !== null)).toBe(true);
    for (const [by, from, to] of [...cost.legs, ...cost.ways.map((w: any) => w.slice(1))]) {
      const km = (by === "barge" ? rivers : tracks).km(ways.ids.indexOf(from), ways.ids.indexOf(to));
      expect(Number.isFinite(km), `${by} from ${from} to ${to}`).toBe(true);
    }
    for (const id of cost.trucks) expect(ways.ids).toContain(id);
    // The mean that is told is the mean of what is drawn.
    if (d.freight.nation && state.to === "all") {
      const mean = cost.dollars.reduce((sum: number, v: number, j: number) => sum + v * Number(table.places[j]![2]), 0) / all;
      expect(Math.abs(mean - d.freight.nation.mean)).toBeLessThan(0.02);
    }
  }
}, 60_000);

test("the map of districts has the engine's districts in its order, each with its own states", () => {
  const read = (path: string) => JSON.parse(readFileSync(join(import.meta.dir, path), "utf8"));
  const [table, map] = [read("../../archive/twin/shock.json"), read("../data/regions.json")];
  const named = table.origins.filter((o: any) => o.kilns).map((o: any) => o.name);
  expect(map.districts.map(([name]: [string]) => name)).toEqual(named);
  named.forEach((name: string, n: number) => {
    const shapes = map.states.filter((s: any) => s[1] === n).map(([code]: [string]) => stateName(code)).sort();
    expect(shapes, name).toEqual(name.startsWith("Texas") ? ["Texas"] : name.split(/, | and /).sort());
  });
  const drawn = new Set(map.states.map(([code]: [string]) => code));
  for (const { state } of table.areas) expect([drawn.has(state), Array.isArray(map.people[state])], state).toEqual([true, true]);
});

test.skipIf(!knows.has("twin shock"))("a change in a state is shared out to the last tonne, and a stopped kiln is told for every district", async () => {
  const table = JSON.parse(readFileSync(join(import.meta.dir, "../../archive/twin/shock.json"), "utf8"));
  const tonnes = (d: any) => d.answer.origins.reduce((sum: number, o: any) => sum + Number(o.change), 0);
  for (const state of new Set<string>(table.areas.map((a: any) => a.state))) {
    const s = { ...shock.state, state };
    const d: any = await shock.run(ask, s);
    expect(tonnes(d), state).toBe(Number(d.answer.demand.change));
    expect(shock.say(s, d)).toStartWith(`<b>${stateName(state)} takes 10% less: `);
    expect(shock.view(s, d)).not.toMatch(/NaN|undefined|null/);
  }
  for (const { name, kilns } of table.origins.filter((o: any) => o.kilns))
    for (const stop of ["one", "all"] as const) {
      const s = { ...shock.state, view: "kiln" as const, district: name, stop };
      const d: any = await shock.run(ask, s);
      const { loss } = d.answer;
      expect(Number(loss.kilns), name).toBe(stop === "one" ? 1 : Number(kilns));
      expect(loss.by_month.length).toBe(s.months + 5);
      expect(Number(loss.low) < Number(loss.shipped_less) && Number(loss.shipped_less) < Number(loss.high), name).toBe(true);
      expect(`${shock.say(s, d)}${shock.view(s, d)}`).not.toMatch(/NaN|undefined|null/);
    }
}, 400_000);

test.skipIf(!knows.has("gym fleet"))("every area has a best fleet, at the ends of the sliders too", async () => {
  const table = JSON.parse(readFileSync(join(import.meta.dir, "../../archive/twin/fleet.json"), "utf8"));
  const tried = async (change: Partial<typeof trucks.state>) => {
    const s = { ...trucks.state, ...change };
    const d: any = await trucks.run(ask, s);
    const name = JSON.stringify(change);
    const drawn = `${trucks.say(s, d)}${trucks.view(s, d)}`;
    expect(drawn, name).not.toMatch(/NaN|undefined|null/);
    expect(d.told, name).not.toBeNull();
    // Nobody buys a truck that never goes out, and looking ahead takes no more of them than sending the nearest.
    expect(Math.max(...d.told.months.map((m: string[]) => Number(m[3]))), name).toBe(Number(d.told.trucks));
    if (d.nearest) expect(d.nearest, name).toBeGreaterThanOrEqual(Number(d.told.trucks));
    return drawn;
  };
  for (const [area] of table.seasons as [string][]) for (const [yards, hour] of [[600, 100], [1200, 50]] as const) await tried({ area, yards, hour });
  for (const area of ["Minnesota", "Florida"]) for (const own of [20_000, 80_000]) for (const hour of [50, 100]) await tried({ area, own, hour });
  expect(await tried({ area: "Illinois, excluding Chicago" })).toContain("trucks earn the most in Illinois outside Chicago.");
  expect(await tried({ area: "New York, metropolitan" })).toContain("trucks earn the most in metropolitan New York.");
}, 400_000);

test("the mixes that ash goes into are those of the reports", () => {
  const rows = readFileSync(join(import.meta.dir, "../../archive/twin/mix/us_reports.csv"), "utf8").split("\n").map((line) => line.split(","));
  const row = (report: string, mix: string) => {
    const [, , , , mass, cement, slag, ash, , ratio, , unit, strength] = rows.find((r) => r[0] === report && r[3] === mix)!;
    expect(slag).toBe("0");
    const [pound, psi] = [mass === "kg" ? 2.204623 / 1.307951 : 1, unit === "MPa" ? 145.0377 : 1];
    return { cement: Number(cement) * pound, all: (Number(cement) + Number(ash)) * pound, ratio: Number(ratio), psi: Number(strength) * psi };
  };
  for (const [id, report, plain, ashed] of [["louisiana", "louisiana-2012", "100TI", "80TI-20F"], ["wisconsin", "wisconsin-2015", "B13", "B21"]] as const) {
    const m = TESTED.find((t) => t.id === id)!;
    const [a, b] = [row(report, plain), row(report, ashed)];
    expect(Math.abs(m.cement - a.cement), id).toBeLessThan(0.5);
    expect(Math.abs(m.water - a.cement * a.ratio), id).toBeLessThan(0.5);
    expect(Math.abs(m.psi - a.psi), id).toBeLessThan(5);
    expect(Math.abs(m.broken!.psi - b.psi), id).toBeLessThan(5);
    expect(Math.abs(m.broken!.ash - 100 * (1 - b.cement / b.all)), id).toBeLessThan(0.2);
    // The laboratory changed nothing else: the same pounds in all and the same water.
    expect(Math.abs(b.all / a.all - 1), id).toBeLessThan(0.005);
    expect(b.ratio, id).toBe(a.ratio);
  }
});

test.skipIf(!knows.has("mix change"))("ash brings the strength down and the cement with it, for every mix on the sliders", async () => {
  says("At 28 days a pound of Class F fly ash does the work of about a third of a pound of cement");
  expect(Math.abs(Number((await ask(["mix", "change"])).data.rule.ash_percent) - 33)).toBeLessThan(5);
  for (const { id, psi } of TESTED)
    for (const water of [-30, 0, 20])
      for (const need of [4000, 5000, 6000]) {
        let before = Infinity;
        for (const ash of [12, 20, 30]) {
          const s = { mix: id, ash, water, need };
          const d: any = await swap.run(ask, s);
          const name = `${id}, ${ash}% ash, ${water} lb, ${need} psi`;
          expect(`${swap.say(s, d)}${swap.view(s, d)}`, name).not.toMatch(/NaN|undefined|null/);
          expect(d.expected, name).toBeLessThan(before);
          before = d.expected;
          if (!water) expect(d.expected, name).toBeLessThan(psi);
          // Where neither answer is the leanest mix that was tested, ash saves cement and never binder.
          if (d.alone && d.both && !d.alone.most && !d.both.most) {
            expect(d.both.cement, name).toBeLessThan(d.alone.cement);
            expect(d.both.all, name).toBeGreaterThan(d.alone.all);
          }
        }
      }
  // The two laboratories that cast the mix with ash broke cylinders inside of the range.
  for (const { id, broken } of TESTED)
    if (broken) {
      const { range } = (await swap.run(ask, { mix: id, ash: broken.ash, water: 0, need: 5000 })) as any;
      expect(broken.psi, id).toBeGreaterThan(range[0]);
      expect(broken.psi, id).toBeLessThan(range[1]);
    }
}, 400_000);

test.skipIf(!knows.has("kiln line"))("the heat of a kiln line adds up, and a taller tower always takes less of it", async () => {
  const at = (more: Partial<typeof joules.state>) => joules.run(ask, { stages: "5", fuel: "coal", leak: 0, oxygen: 0, hotter: 0, ...more });
  const built = (await at({})).built;
  const part = (100 * Number(built.heat_out_mj.clinker_making)) / Number(built.heat_in_mj.fuel);
  says(`About ${Math.round(part)}% of this plant’s fuel turns meal into clinker`);
  // The European reference document's 60, against what the engine works out.
  says(`arrives at ${-Number((await at({ stages: "6" })).now!.more_than_the_line_mj)}.`);
  for (const fuel of ["coal", "gas"] as const)
    for (const [leak, oxygen, hotter] of [[0, 0, 0], [200, -1, -50], [200, 3, 100], [0, 3, -50], [75, 0.5, 25]] as const) {
      let before = Infinity;
      for (const stages of ["3", "4", "5", "6"]) {
        const s = { stages, fuel, leak, oxygen, hotter };
        const d = await joules.run(ask, s);
        const name = JSON.stringify(s);
        expect(`${joules.say(s, d)}${joules.view(s, d)}`, name).not.toMatch(/NaN|undefined|null/);
        // A gas flame that leaves so much oxygen takes more air than the plant's cooler blows.
        expect(!d.now, name).toBe(fuel === "gas" && oxygen === 3);
        if (!d.now) continue;
        const [into, out] = [d.now.heat_in_mj, d.now.heat_out_mj].map((side) => Object.values(side).reduce((a, v) => a + Number(v), 0));
        expect(Math.abs(into! - out!), name).toBeLessThan(1);
        expect(d.now.stages_c.length, name).toBe(Number(stages));
        expect(Number(d.now.fuel_gj_per_t), name).toBeLessThan(before);
        before = Number(d.now.fuel_gj_per_t);
      }
    }
}, 400_000);

test("the mortars of the setting figure are the ones in the archive, and the clock reads right", async () => {
  const rows = (await Bun.file(new URL("../../archive/twin/setting/tests.csv", import.meta.url)).text()).split("\n").map((l) => l.split(","));
  for (const m of MORTARS) {
    const told = rows.filter((r) => r[0] === "NRMCA-2008" && r[1] === m.id).map((r) => [Number(r[3]), Number(r[4]), Number(r[5])]);
    expect(told, m.id).toEqual([m.lab, ...m.tests]);
  }
  expect([0, 12, 13.1, 21.3, 24, 28.1].map(clock)).toEqual(["midnight", "noon", "1 pm", "9:15 pm", "midnight", "4 am"]);
});

test.skipIf(!knows.has("mix setting"))("colder concrete sets later, and the mortars lie in the range that is told", async () => {
  says("A mix that sets in five hours in the laboratory takes eight at 50 °F");
  for (const m of MORTARS) {
    let before = Infinity;
    for (const temp of [41, 50, 73, 95, 121]) {
      const s = { mix: m.id, temp, hour: 13 };
      const d = await setting.run(ask, s);
      expect(d.expected[0], `${m.id} ${temp}`).toBeLessThan(before);
      before = d.expected[0];
      expect(`${setting.say(s, d)}${setting.view(s, d)}`, `${m.id} ${temp}`).not.toMatch(/NaN|undefined|null/);
    }
    for (const [initial, final, celsius] of m.tests) {
      const temp = Math.min(121, Math.round(fahrenheit(celsius)));
      const d = await setting.run(ask, { mix: m.id, temp, hour: 13 });
      expect(initial, `${m.id} ${temp}`).toBeGreaterThan(d.earliest[0]);
      expect(final, `${m.id} ${temp}`).toBeLessThan(d.latest[1]);
    }
  }
}, 400_000);

test("companies go by the names that people use, and no two by the same", () => {
  const table = JSON.parse(readFileSync(new URL("../../archive/twin/owners.json", import.meta.url), "utf8"));
  for (const [name, said] of [["Cemex S A", "Cemex"], ["Holcim Ltd", "Holcim"], ["CRH PLC", "CRH"], ["Quikrete Holdings Inc.", "Quikrete"], ["GCC SAB de CV", "GCC"], ["Ash Grove Cement Company", "Ash Grove"], ["Taiheiyo Cement Corp", "Taiheiyo Cement"]] as const) expect(short(name)).toBe(said);
  // No place for a plant may be missing from the map.
  for (const p of table.plants) expect(TILES.some(([state]) => state === p.state), p.state).toBe(true);
  expect(new Set(TILES.map(([, x, y]) => `${x} ${y}`)).size).toBe(TILES.length);
});

test.skipIf(!knows.has("twin owners"))("the owners' bands make up every plant of the country, and the moves are in the file", async () => {
  const d = await owners.run(ask, { year: LAST, who: "" });
  for (const y of d.years) expect([...y.part.values()].reduce((a, b) => a + b, 0), `${y.year}`).toBeCloseTo(y.plants, 9);
  for (const { names } of BANDS) for (const n of names) expect(d.years.some((y) => y.has.has(n)), n).toBe(true);
  // One color for two names, because all plants of the one went on under the other.
  const [holcim, amrize] = BANDS[0]!.names.map((n) => d.years.filter((y) => y.has.has(n)));
  expect(amrize![0]!.year).toBe(holcim!.at(-1)!.year + 1);
  expect(amrize![0]!.has.get("Amrize Ltd")).toBe(holcim!.at(-1)!.has.get("Holcim Ltd"));
  const move = (from: string, to: string) => d.moves.find((m) => short(m.from) === from && short(m.to) === to);
  expect(move("Ash Grove", "CRH")).toMatchObject({ plants: 8, first: 2018, last: 2018 });
  expect(move("Southdown", "Cemex")).toMatchObject({ plants: 12, first: 2000, last: 2002 });
  expect(d.moves.length).toBe(6);
  for (const m of d.moves) expect(d.years[m.last - FIRST]!.has.get(m.to)!, m.to).toBeGreaterThanOrEqual(m.plants - 2);
}, 400_000);

test.skipIf(!knows.has("twin owners"))("every plant of a year is on the map once, and every company in the list finds its own", async () => {
  for (let year = FIRST; year <= LAST; year++) {
    const { years, ...d } = await owners.run(ask, { year, who: "" });
    if (year === FIRST) says(`the country had ${d.plants} cement plants, and ${d.companies.length} owners`);
    const names = d.companies.map((c) => short(c.name)).filter((n) => n !== "A private owner");
    expect(new Set(names).size, String(year)).toBe(names.length);
    for (const who of [d.companies[0]!.name, d.companies.at(-1)!.name, "CRH PLC"]) {
      const s = { year, who };
      const html = `${owners.say(s, { ...d, years })}${owners.view(s, { ...d, years })}`;
      const at = d.companies.filter((c) => c.name === who).reduce((n, c) => n + c.at.length, 0);
      expect(html, `${year} ${who}`).not.toMatch(/NaN|undefined|null/);
      expect([...html.matchAll(/<i( class="his")? title=/g)].length, `${year} ${who}`).toBe(d.plants);
      expect([...html.matchAll(/<i class="his" title=/g)].length, `${year} ${who}`).toBe(at);
    }
  }
}, 400_000);

test("every dock in the list takes nothing but cement, and the map puts places where the data step does", () => {
  const read = (name: string) => JSON.parse(readFileSync(new URL(`../../archive/twin/${name}.json`, import.meta.url), "utf8"));
  const table = read("docks").docks;
  for (const [id, name] of DOCKS) {
    const dock = table.find((d: any) => d.id === id);
    expect(dock.takes, name).toBe("cement");
    expect(Number(dock.cement_ships), name).toBeGreaterThanOrEqual(5);
  }
  const stands = new Map(read("plants").plants.map((p: any) => [p.msha_id, p.stands]));
  const placed = read("haul").origins.filter((o: any) => o.kind === "plants").flatMap((o: any) =>
    o.sites.map((site: any) => {
      const { latitude, longitude } = stands.get(site.id) as any;
      const [x, y] = onMap(Number(latitude), Number(longitude))!;
      return `M${Math.round(x)} ${Math.round(y)}h0`;
    }));
  expect(placed.join("")).toBe(mills);
  // San Juan and Honolulu lie beyond its edges.
  expect([onMap(18.45, -66.1), onMap(21.3, -157.9)]).toEqual([undefined, undefined]);
});

test("two ships at a dock at once keep it busy once, and what lies outside the year doesn't count", () => {
  const call = (from: number, hours: number) => ({ from, hours, waited: 0 });
  expect(busy([call(10, 10), call(15, 10)])).toBe(15);
  expect(busy([call(-5, 10), call(8755, 10)])).toBe(10);
  expect(busy([call(0, 100), call(20, 10), call(90, 20)])).toBe(110);
});

test.skipIf(!knows.has("twin docks"))("a dock's year holds every stay, and its figures are the engine's", async () => {
  for (const [dock, name] of DOCKS) {
    const s = { dock };
    const d = await docks.run(ask, s);
    const html = `${docks.say(s, d)}${docks.view(s, d)}`;
    expect(html, name).not.toMatch(/NaN|undefined|null|Infinity/);
    // The bars of all months together are as long as the stays, in days.
    const months = [...html.matchAll(/style="--days:(\d+)">(.*?)<\/div>/g)];
    expect(months.length).toBe(12);
    const drawn = (kind: string) => months.reduce((sum, [, days, bars]) => sum + [...bars!.matchAll(new RegExp(`class="${kind}[^"]*" style="left:[\\d.]+%;width:([\\d.]+)%`, "g"))].reduce((a, [, w]) => a + (Number(w) / 100) * Number(days), 0), 0);
    expect(drawn("ship"), name).toBeCloseTo(busy(d.dock.calls) / 24, 1);
    expect(d.spots.some((p) => p.id === dock), name).toBe(true);
  }
  const seattle = await docks.run(ask, docks.state);
  expect(docks.say(docks.state, seattle)).toContain("for 59% of 2023");
  const { data } = await ask(["twin", "docks"]);
  expect(data.docks.reduce((n: number, k: any) => n + Number(k.cement_ships), 0)).toBeGreaterThanOrEqual(Number(data.ships.cement_ships));
}, 400_000);

test("the shade in the cut follows the error function", () => {
  for (const [z, share] of [[0, 1], [0.5, 0.4795], [1, 0.1573], [1.5, 0.0339]] as const) expect(erfc(z)).toBeCloseTo(share, 3);
});

test.skipIf(!knows.has("mix salt"))("salt goes deeper with the years and with more water, and never past what was measured", async () => {
  const table = JSON.parse(readFileSync(new URL("../../archive/twin/salt.json", import.meta.url), "utf8"));
  says(`stood in the sea for up to ${Math.floor(Math.max(...table.mixes.filter((m: any) => m.region === "Sweden").map((m: any) => Number(m.oldest_years))))} years`);
  for (const other of Object.keys(OTHERS))
    for (const level of LEVELS)
      for (const cover of [1, 1.5, 2]) {
        let before = -1;
        for (const water of [38, 42, 46, 50]) {
          const s = { water, other, cover, level, years: "10" };
          const name = JSON.stringify(s);
          const d = await salt.run(ask, s);
          expect(d.ratio[0], name).toBeLessThan(d.ratio[1]);
          expect(d.ratio[1], name).toBeLessThan(1);
          const at = d.mine.ages[0]!.in[1] ?? 2.1;
          expect(at, name).toBeGreaterThanOrEqual(before);
          before = at;
          for (const m of [d.mine, d.other])
            for (const which of [0, 1, 2] as const) {
              const points = way(m, which);
              for (const [i, [year, depth]] of points.entries()) {
                expect(depth, name).toBeLessThanOrEqual(2);
                if (i) expect(year > points[i - 1]![0] && depth >= points[i - 1]![1], name).toBe(true);
              }
            }
          for (const years of AGES) expect(`${salt.say({ ...s, years }, d)}${salt.view({ ...s, years }, d)}`, name).not.toMatch(/NaN|undefined|null|Infinity/);
        }
      }
}, 400_000);

test("the figure's rule is the one of ACI 301 after 30 tests", () => {
  // Whichever is more: fc + 1.34 s, or fc + 2.33 s - 500.
  for (let sd = 500; sd <= 900; sd += 50) expect(ruleAim(sd)).toBe(Math.ceil(Math.max(FC + 1.34 * sd, FC + 2.33 * sd - 500) - 1e-6));
});

test.skipIf(!knows.has("quality target"))("a higher aim leaves fewer low tests, and no aim is cheaper than the cheapest", async () => {
  const table = JSON.parse(readFileSync(new URL("../../archive/twin/strength.json", import.meta.url), "utf8"));
  says(`by *${Number(table.sources.tests).toLocaleString("en-US")} real tests*`);
  const kept = table.rule_kept.find((r: any) => r.record_tests === "30" && r.job_tests === "30");
  expect(Math.round(Number(kept.low_averages.seen_percent))).toBe(7);
  for (let sd = 500; sd <= 900; sd += 100)
    for (const price of PRICES) {
      let before = Infinity;
      for (let over = 0; over <= 1400; over += 200) {
        const s = { sd, over, price };
        const name = JSON.stringify(s);
        const d = await aim.run(ask, s);
        expect(d.rule.aim, name).toBe(ruleAim(sd));
        expect(d.yours.averages, name).toBeLessThan(before);
        before = d.yours.averages;
        const mine = (over / 100) * STRONGER + (Number(price) * d.yours.tests) / 100 / YARDS;
        // The shares come with two decimals, which is up to half a hundredth of a percent of the price.
        expect(d.best.stronger + d.best.low, name).toBeLessThanOrEqual(mine + Number(price) / 2e6 + 0.02);
        expect(`${aim.say(s, d)}${aim.view(s, d)}`, name).not.toMatch(/NaN|undefined|null/);
      }
    }
}, 400_000);

test("the mill's prices are California's, hour by hour", () => {
  const table = JSON.parse(readFileSync(new URL("../../archive/twin/power.json", import.meta.url), "utf8"));
  const south = new Map(table.days.filter((d: string[]) => d[0] === "south").map((d: string[]) => [d[1], d[2]]));
  for (const [day, two] of Object.entries(mill.PRICES)) expect(two, day).toEqual([south.get(day), south.get(mill.next(day))] as string[]);
  const year = table.by_year.find((y: any) => y.area === "south" && y.year === "2026");
  expect(Math.round(100 / Number(year.below_zero_percent))).toBeWithin(9, 11);
});

test.skipIf(!knows.has("mill hours"))("the mill grinds in the cheapest hours, and its silo adds up", async () => {
  says("as it did in about one hour in ten in the south in 2026");
  for (const day of Object.keys(mill.PRICES) as mill.Day[])
    for (const drawn of [30, 60, 100, 130])
      for (const now of [2000, 3500, 5500])
        for (const repair of [false, true]) {
          const s = { day, drawn, now, repair };
          const name = JSON.stringify(s);
          const d = await grind.run(ask, s);
          let left = now;
          let power = 0;
          d.hours.forEach((h, i) => {
            left += (h.run ? mill.RATE : 0) - drawn;
            power += h.run ? (mill.cents(s)[i]! * mill.POWER) / 100_000 : 0;
            expect(h.left, `${name}, hour ${i}`).toBe(left);
            expect(h.left, `${name}, hour ${i}`).toBeLessThanOrEqual(mill.HOLDS);
            if (mill.stands(s, i)) expect(h.run, `${name}, hour ${i}`).toBe(false);
          });
          expect(d.plan.power, name).toBeCloseTo(power, 1);
          expect(d.plan.all, name).toBeCloseTo(power + d.plan.starts * mill.START, 1);
          expect(d.hours.filter((h) => h.run).length, name).toBe(d.plan.hours);
          const [words, view] = [grind.say(s, d), grind.view(s, d)];
          expect(words + view, name).not.toMatch(/NaN|undefined|null|Infinity|−\$0\b/);
          expect(words, name).toMatch(d.empty ? /^<b>The silo runs empty/ : d.plan.power < 0 ? /costs less than nothing/ : d.saves < 1 ? /no hours to spare/ : /^<b>The plan saves \$/);
        }
}, 120_000);

test("the tariff's map has the hours of the engine's own example, and the crew's rule is told as it is", () => {
  expect(bill.input({ busy: "75", holds: "3" })).toEqual(JSON.parse(readFileSync(new URL("../../fixtures/mill/bill.json", import.meta.url), "utf8")));
  expect(bill.working(1).map((b) => `${b.period} ${b.from}-${b.to}`)).toEqual(["off-peak 0-8", "mid-peak 8-17", "on-peak 17-21", "off-peak 21-24"]);
  expect(bill.working(7).map((b) => `${b.period} ${b.from}-${b.to}`)).toEqual(["off-peak 0-8", "mid-peak 8-12", "on-peak 12-18", "mid-peak 18-23", "off-peak 23-24"]);
  expect([rule([], 3), rule([[0, 35.3]], 3), rule([[0, 71.7]], 3), rule([[0, 0.3]], 3), rule([[0, 16.9], [17.9, 19.6]], 1)]).toEqual(["never", "35 h", "always", "empty", "0–17\n18–20"]);
  // A gap that whole hours don't show is left out, and one that they do show stays.
  expect(rule([[0, 53.6], [53.8, 54], [54.6, 56.8]], 3)).toBe("0–54\n55–57");
});

test.skipIf(!knows.has("mill bill"))("a mill's year on a tariff: the parts of the bill add up, and a charge is the tariff's own", async () => {
  says("adds $50,460 to that month’s bill");
  const all = await bill.bills(ask);
  tables.load = async () => ({ bills: all }) as any;
  for (const busy of ["60", "75", "90"] as const)
    for (const holds of ["1", "3"] as const) {
      const d = await tariff.run(ask, { ...tariff.state, busy, holds });
      const [full, never, best] = d.ways as [bill.Way, bill.Way, bill.Way];
      const about = `${busy}, ${holds}`;
      expect(d.periods["on-peak"]!.first, about).toBe(Math.round(8.41 * bill.POWER));
      expect(never.hours["on-peak"], about).toBe(0);
      expect(best.all, about).toBeLessThanOrEqual(Math.min(full.all, never.all));
      for (const w of d.ways) {
        const bar = parts(w, d);
        expect(bar.reduce((sum, [, , dollars]) => sum + dollars, 0), about).toBeCloseTo(w.all, 6);
        for (const [cls, , dollars] of bar) expect(dollars, `${about}, ${w.way}, ${cls}`).toBeGreaterThanOrEqual(0);
        // The charge for any hour is in every way's bill, all twelve months of it.
        expect(bar[3]![2], `${about}, ${w.way}`).toBeCloseTo((5.18 * 12 + 2.11 * w.paid["off-peak"]!) * bill.POWER, -3);
        // The engine rounds each of the three to a dollar.
        expect(Math.abs(w.saves - (full.all - w.all)), about).toBeLessThanOrEqual(1);
        for (const day of ["first_day", "middle_day", "last_day"] as const) {
          const s = { busy, holds, way: w.way, day };
          expect(tariff.say(s, d) + tariff.view(s, d), JSON.stringify(s)).not.toMatch(/NaN|undefined|null|Infinity|−\$0\b|\$−/);
        }
      }
    }
}, 600_000);

test.skipIf(!knows.has("kiln stock"))("a plant's stock: the first setting is the engine's example, and the field of plays adds up", async () => {
  const example = JSON.parse(readFileSync(new URL("../../fixtures/kiln_stock/in_the_overhaul.json", import.meta.url), "utf8"));
  expect(ahead.input(lasting.state)).toEqual(example);
  says("One ship of clinker *prevents 583 of 909 shortages*.");
  const [plant, region] = [await lasting.run(ask, lasting.state), await lasting.run(ask, { ...lasting.state, who: "region" })];
  expect([plant.bare.plays, plant.plan.plays, region.bare.plays, region.plan.plays]).toEqual([909, 326, 946, 206]);
  expect([ahead.until(plant.weeks), plant.weeks[2], plant.weeks[3]]).toEqual([2, 326, 900]);
  expect(lasting.say(lasting.state, plant)).toContain("Unloaded on July 5, the same ship leaves it at 900.");
  for (const late of ["0", "1", "2", "3"] as const)
    for (const [ship, week] of [
      [0, 2],
      [10, 2],
      [30, 0],
      [30, 6],
      [60, 0],
      [60, 12],
    ] as const) {
      const s = { ship, week, late, who: week % 4 ? ("plant" as const) : ("region" as const) };
      const name = JSON.stringify(s);
      const d = await lasting.run(ask, s);
      // More clinker never makes it worse, and every play is in one group.
      expect(d.plan.plays, name).toBeLessThanOrEqual(d.bare.plays);
      expect(d.plan.short, name).toBeLessThanOrEqual(d.bare.short);
      // The ship that is offered for a day does what the one that is bought for that day does.
      expect(d.weeks.length, name).toBe(ship ? ahead.LAST + 1 : 0);
      if (ship) expect(d.weeks[week], name).toBe(d.plan.plays);
      for (const p of [d.plan, d.bare]) {
        const groups = first(p);
        expect(groups.reduce((sum, [, , plays]) => sum + plays, 0), name).toBe(1000);
        expect(groups.at(-1)![2], name).toBe(1000 - p.plays);
        expect(Math.min(...groups.map(([, , plays]) => plays)), name).toBeGreaterThanOrEqual(0);
      }
      const [words, view] = [lasting.say(s, d), lasting.view(s, d)];
      expect(words + view, name).not.toMatch(/NaN|undefined|null|Infinity/);
      expect(view.split('class="thousand"').length - 1, name).toBe(ship ? 2 : 1);
      expect(words, name).toContain(d.bare.plays.toLocaleString("en-US"));
    }
}, 600_000);

test.skipIf(!knows.has("kiln year"))("a kiln's overhaul: the best week is the least of the wheel, and the words tell what is drawn", async () => {
  const table = JSON.parse(readFileSync(new URL("../../archive/twin/kiln_year.json", import.meta.url), "utf8"));
  const season = (r: any) => Math.max(...r.share_ppm.map(Number)) / Math.min(...r.share_ppm.map(Number));
  expect(REGIONS).toEqual([...table.regions].sort((a: any, b: any) => season(b) - season(a)).map((r: any) => r.name));
  expect([begins(0), begins(4), begins(14), begins(51)]).toEqual(["01-01", "01-29", "04-09", "12-24"]);
  const first = await overhaul.run(ask, overhaul.state);
  expect(overhaul.say(overhaul.state, first)).toContain("From April 9 the stock comes 78,042 tons short, and from January 8 only 29,174.");
  expect([first.yours, first.best].map((v) => [spoken(v.starts), Math.round(v.short / 1000)])).toEqual([["April 9", 78], ["January 8", 29]]);
  for (const [like, days, store, week] of [
    ["Michigan", 28, 60, 14],
    ["Michigan", 28, 60, 1],
    ["Michigan", 28, 120, 14],
    ["Michigan", 42, 30, 26],
    ["Michigan", 14, 150, 1],
    ["Florida", 28, 60, 14],
    ["Florida", 42, 30, 26],
    ["Iowa, Nebraska, South Dakota", 42, 30, 26],
    ["Missouri", 28, 60, 14],
  ] as const) {
    const s = { like, days, store, week };
    const name = JSON.stringify(s);
    const d = await overhaul.run(ask, s);
    expect(d.weeks.length, name).toBe(52);
    expect(d.best.short, name).toBe(Math.min(...d.weeks.map((w) => w.short)));
    expect(d.yours, name).toMatchObject(d.weeks[week]!);
    expect(d.without, name).toBeLessThanOrEqual(d.best.short);
    // A larger store never makes it worse here.
    expect(d.twice, name).toBeLessThanOrEqual(d.yours.short);
    // One plant's sales miss by more than a region's, so more is short, and the better week still helps.
    expect(d.alone.yours, name).toBeGreaterThan(d.yours.short);
    expect(d.alone.best, name).toBeLessThanOrEqual(d.alone.yours);
    const [words, view] = [overhaul.say(s, d), overhaul.view(s, d)];
    expect(words + view, name).not.toMatch(/NaN|undefined|null|Infinity/);
    expect(view.split("data-set=").length - 1, name).toBe(52);
    expect(words, name).toMatch(d.near.length === 52 ? /^<b>Any week/ : d.near.includes(begins(week)) ? /is a good week to begin/ : /^<b>Begin on /);
  }
}, 120_000);

test("the column's hourly curves and the solution on its cut are at the same hour", async () => {
  const rec = await records.load("column");
  const { hourly } = await import("./scenarios/column");
  const middle = rec.probes.find((p) => p.name === "C")!;
  rec.hours.forEach((hour, k) => expect(Math.abs(hourly(middle.told, hour) - rec.f[k]!.at(-1)!), `${hour} h`).toBeLessThanOrEqual(1));
  // Between two hours it lies between them, and before the first it is the concrete as it was poured.
  expect(hourly(middle.told, 6.5)).toBeCloseTo((middle.told[5]! + middle.told[6]!) / 2, 9);
  expect(hourly(middle.told, 0)).toBe(710);
});

test("what the page says of the bridge column is in its records", async () => {
  const [rec, spread] = await Promise.all([records.load("column"), records.load("interchange")]);
  const { default: column } = await import("./machines/column");
  const { uprights } = await import("./models/bridge-column");
  const plain = (html: string) => html.replace(/<[^>]*>/g, " ").replace(/\s+/g, " ").trim();
  const at = (name: string, corner: string) => rec.probes.find((p) => p.name === name && p.corner === corner)!;
  const [middle, corner] = [at("C", "centre"), at("D1", "south")];
  const hottest = middle.seen.indexOf(Math.max(...middle.seen));
  const told = (k: number) => Math.round(k / 10);

  says("almost 12 feet wide with 21 thermometers inside");
  expect(rec.probes.length).toBe(21);
  // Its half width in the record, from the face to the middle.
  expect(rec.x.at(-1)! * 2 * 3.28084).toBeWithin(11.8, 11.87);
  expect(plain(column.say(column.state))).toStartWith(`The middle reached ${told(middle.seen[hottest]!)} °F while a corner stood at ${told(corner.seen[hottest]!)}.`);
  const panel = readFileSync(new URL("./panels/column.ts", import.meta.url), "utf8");
  expect(panel).toContain(`At the hottest they read ${told(middle.seen[hottest]!)} °F in the middle, where FrankenSim has ${told(Math.max(...middle.told))}.`);
  expect(panel).toContain(`on ${rec.tetrahedra.toLocaleString("en-US")} tetrahedra, a step every ${rec.step_min} minutes`);
  // The state's program is the yardstick: FrankenSim keeps closer to it than two degrees.
  const off = Math.sqrt(rec.works.reduce((sum, v, i) => sum + ((v - middle.told[i]!) / 10) ** 2, 0) / rec.works.length);
  expect(plain(column.say(column.state))).toContain(`within ${off.toFixed(1)} °F (rms) of ConcreteWorks`);
  expect(off).toBeLessThan(2);

  const today = plain(column.view({ ...column.state, view: "today" }));
  const bridges = spread.bands.filter((b) => !b.road);
  expect(today).toContain(`${bridges.length} bridges at one crossing`);
  expect(bridges.filter((b) => !b.stood).length).toBe(4);
  expect(today).toContain(`Its upright bars ${uprights().length}`);
  // The new ramp and the highway in the cut, each where it passes the column.
  const passes = (name: string) => {
    const { line } = spread.bands.find((b) => b.name === name)!;
    let k = 0;
    for (let i = 5; i < line.length; i += 5) if (Math.hypot(line[i]!, line[i + 1]!) < Math.hypot(line[k]!, line[k + 1]!)) k = i;
    const [x, z, y, , fall] = line.slice(k, k + 5) as [number, number, number, number, number];
    const [dx, dz] = [line[k + 5]! - x, line[k + 6]! - z];
    return (y + ((x * dz - z * dx) / Math.hypot(dx, dz)) * (fall / 1000)) / 100;
  };
  expect(today).toContain(`Road above Highway 71 ${Math.round((passes("71-west-to-35-south") - passes("71-west")) * 3.28084)} ft`);

  // A ramp's columns stand clear of every deck that passes below it, and out of the highway's lanes.
  // The joints lie on their decks, and the interstate's slanted ones where the survey has the ends of its bridge.
  for (const [name, cuts] of Object.entries(spread.joints)) {
    const b = spread.bands.find((v) => v.name === name)!;
    let long = 0;
    for (let i = 5; i < b.line.length; i += 5) long += Math.hypot(b.line[i]! - b.line[i - 5]!, b.line[i + 1]! - b.line[i - 4]!) / 100;
    const at = cuts.filter((_, i) => i % 2 === 0).map((v) => v / 10);
    expect(at, name).toEqual([...at].sort((p, q) => p - q));
    expect(at[0]!, name).toBeGreaterThan(0);
    expect(at.at(-1)!, name).toBeLessThan(long);
    if (!name.startsWith("ih35")) continue;
    const slanted = at.filter((_, i) => cuts[i * 2 + 1]! > 10);
    expect(Math.abs(slanted.at(-1)! - (b.bridge![1] - b.at![0]!)), name).toBeLessThan(6);
  }
  for (const [name, spots] of Object.entries(spread.columns))
    for (let c = 0; c < spots.length; c += 2) {
      const [x, z] = [spots[c]! / 10, spots[c + 1]! / 10];
      const over = (b: (typeof spread.bands)[number]) => {
        let best = { far: Infinity, y: 0, half: 0 };
        for (let i = 0; i + 9 < b.line.length; i += 5) {
          const [ax, az, ay, half, , bx, bz] = b.line.slice(i, i + 7).map((v) => v / 100) as [number, number, number, number, number, number, number];
          const t = Math.max(0, Math.min(1, ((x - ax) * (bx - ax) + (z - az) * (bz - az)) / ((bx - ax) ** 2 + (bz - az) ** 2)));
          const far = Math.hypot(ax + (bx - ax) * t - x, az + (bz - az) * t - z);
          if (far < best.far) best = { far, y: ay, half };
        }
        return best;
      };
      const own = over(spread.bands.find((b) => b.name === name)!);
      for (const b of spread.bands) {
        const it = over(b);
        // Those in the median take up to 2.6 m of the left shoulder.
        if (b.name !== name && it.y < own.y - 1) expect(it.far, `${name}'s column at ${x}, ${z} stands in ${b.name}`).toBeGreaterThan(it.half + (b.road ? -2.6 : 0.95));
      }
    }

  // The clock runs through both faces of every view without a hole in the record.
  for (const tint of ["heat", "strength"] as const)
    for (const view of ["cut", "whole", "today"] as const)
      for (let hour = 0; hour <= rec.hours.at(-1)!; hour += 3) {
        const s = { ...column.state, tint, view, hour };
        expect(column.view(s) + column.say(s), `${view} by ${tint} at ${hour} h`).not.toMatch(/NaN|undefined|null|Infinity/);
      }
});

test.skipIf(!knows.has("quality early"))("a stronger early break promises more, and the panel says what the table does", async () => {
  const table = JSON.parse(readFileSync(new URL("../../archive/twin/early.json", import.meta.url), "utf8"));
  const count = (v: string) => Number(v).toLocaleString("en-US");
  const panel = readFileSync(new URL("./panels/early.ts", import.meta.url), "utf8");
  expect(panel).toContain(`Learned from ${count(table.sources.pairs)} early breaks of ${count(table.sources.samples)} samples`);
  const seventh = (breaks: string) => table.checks.rivals.find((r: any) => r.age_days === "7" && r.breaks === breaks);
  expect(panel).toContain(`off by ${seventh("all").rule.usual_miss_psi} psi from day 7, and ACI 209’s printed curve by ${seventh("all").aci_209.usual_miss_psi}`);
  says("the usual rule told the strongest quarter over 1,100 psi too much");
  expect(Number(seventh("strongest quarter").aci_209.on_average_psi)).toBeGreaterThan(1100);
  const gains = table.by_strength.map((r: any) => Number(r.gain_psi));
  expect(Math.max(...gains) / Math.min(...gains)).toBeLessThan(1.15);
  const [january, july] = [table.by_month[0].factor, table.by_month[6].factor].map(Number);
  expect(january! / july!).toBeGreaterThan(1.45);
  expect(january! / july!).toBeLessThan(1.6);
  for (const age of ["3", "7", "14"])
    for (const fc of ["3000", "4000", "5000"])
      for (let month = 1; month <= 12; month++) {
        let before: { expected: number; below: number } = { expected: 0, below: 101 };
        for (let psi = 2400; psi <= 6000; psi += 400) {
          const s = { age, psi, month, fc };
          const name = JSON.stringify(s);
          const d = await early.run(ask, s);
          expect(d.expected, name).toBe(psi + d.gain);
          expect(d.expected, name).toBeGreaterThan(before.expected);
          expect(d.below, name).toBeLessThanOrEqual(before.below);
          expect(d.least < d.expected && d.expected < d.most, name).toBe(true);
          expect(d.misses[0], name).toBeLessThan(d.misses[1]);
          // The printed curve is worked out here too, for its line.
          expect(Math.abs((psi * printed(28)) / printed(Number(age)) - d.printed), name).toBeLessThan(0.02 * d.printed);
          expect(`${early.say(s, d)}${early.view(s, d)}`, name).not.toMatch(/NaN|undefined|null|Infinity/);
          before = d;
        }
      }
}, 400_000);

test.skipIf(!knows.has("gym day"))("a day of one’s own is the example’s, no truck is in two places, and both ways of counting trucks agree", async () => {
  const example = (name: string) => JSON.parse(readFileSync(new URL(`../../fixtures/gym/${name}.json`, import.meta.url), "utf8"));
  const calm = { trucks: 15, start: 660, stop: false, call: false };
  const all = { ...calm, stop: true, call: true };
  expect(dayOf(calm)).toEqual(example("day"));
  expect(dayOf(all)).toEqual(example("day_stop"));
  const panel = readFileSync(new URL("./panels/ownday.ts", import.meta.url), "utf8");
  const { plants, orders, stops } = example("day_stop");
  const yards = example("day").orders.reduce((n: number, o: any) => n + Number(o.yd3), 0);
  expect(plants.length).toBe(2);
  expect(panel).toContain(`two plants, ${orders.length - 1} orders and ${yards} yards`);
  expect(panel).toContain(`South plant down ${stops[0].from} to ${stops[0].to}`);
  expect(orders.at(-1)).toMatchObject({ called: "10:00", yd3: "30" });
  expect(ownday.shot({ ...ownday.state }, undefined as any).args).toContain("100");
  for (const day of [calm, all])
    for (const trucks of [9, 15, 18])
      for (const by of ["punctual", "nearest"] as const) {
        const s = { ...ownday.state, ...day, trucks, by };
        const name = JSON.stringify(s);
        const d = await ownday.run(ask, s);
        const p = d.played[by];
        expect(p.days, name).toBe(100);
        // The slider shares the trucks over the shifts as the engine's own `--fleets yes` does.
        expect(d.curves![by].find(([n]) => n === trucks)![1], name).toBe(p.wait);
        for (const mine of Map.groupBy(p.timetable, (l) => l.truck).values())
          for (const [i, l] of mine.toSorted((a, b) => a.loads - b.loads).entries()) if (i) expect(l.loads, `${name} ${l.truck}`).toBeGreaterThanOrEqual(mine[i - 1]!.back!);
        for (const sheet of ["orders", "trucks"] as const) expect(`${ownday.say(s, d)}${ownday.view({ ...s, sheet }, d)}`, name).not.toMatch(/NaN|undefined|null|Infinity/);
      }
}, 90_000);

test("the bills that are put right add up line by line", () => {
  expect(trips.map((t) => t.yards)).toEqual([8, 9, 7.5, 6]);
  for (const l of bills(ALL).invoices.flatMap((i) => i.lines)) expect(Number(l.quantity) * Number(l.usd_each), `${l.ticket_id} ${l.charge}`).toBeCloseTo(Number(l.usd), 6);
  let all = "";
  for (const f of FIXES) all = flip(all, f.id);
  expect(all).toBe(ALL);
});

test.skipIf(!knows.has("recon run"))("each entry of the bills that is put right leaves the list, and no other does", async () => {
  says("$914 nobody billed");
  for (let k = 0; k < 2 ** FIXES.length; k++) {
    const left = FIXES.filter((_, i) => !(k & (1 << i)));
    const s = { fixed: FIXES.filter((f) => !left.includes(f)).map((f) => f.id).join(" ") };
    const d = await billed.run(ask, s);
    expect(d.items.map((i) => `${i.ticket} ${i.charge}`).sort(), s.fixed).toEqual(left.map((f) => `${f.ticket} ${f.charge}`).sort());
    expect(`${billed.say(s, d)}${billed.view(s, d)}`, s.fixed).not.toMatch(/NaN|undefined|null/);
    if (!k) expect([d.missing, d.over, d.ask]).toEqual([914, 60.5, 25]);
  }
}, 400_000);

test("a plant's CO2 reads as the recorded answer does, and its parts make up the whole", async () => {
  const kept = JSON.parse(readFileSync(join(import.meta.dir, "../../fixtures/kiln_carbon/answers.json"), "utf8"))["average_dry_kiln.json"];
  const filed = JSON.parse(readFileSync(join(import.meta.dir, "../../fixtures/kiln_carbon/average_dry_kiln.json"), "utf8"));
  // With the sliders where they start, the engine gets the file itself.
  expect(co2Files(co2.state)).toEqual({ "plant.json": filed });
  const d = await co2.run(async () => ({ data: kept }) as any, co2.state);
  expect(co2.say(co2.state, d)).toStartWith("<b>777 kg of CO₂ for a tonne of cement.</b> More than half of the plants that measured their stacks in 2019 gave off less.");
  says("and gets 777 kg for a tonne of cement");
  expect(BEFORE).toBe(Math.round(d.cement));
  const { stone, solid, gas, rest } = d.parts;
  expect(Math.abs(stone + solid + gas + rest - d.cement)).toBeLessThan(1);
});

test.skipIf(!knows.has("reg status"))("the rules on the calendar turn on the days when the engine's answers do, and each reads well", async () => {
  says("The engine follows twelve rules, laws and standards of this trade");
  const first = await binds.run(ask, binds.state);
  expect(first.now.instruments).toHaveLength(12);
  expect(binds.say(binds.state, first)).toBe("<b>Buy America for cement and wet concrete does not apply on December 28, 2026.</b> It says: “wet concrete should not be considered a manufactured product if not dried or set prior to reaching the work site.”");
  const cement = { ...binds.state, who: "cement" as const };
  expect(binds.say(cement, await binds.run(ask, cement))).toBe("<b>The silica limit of 50 micrograms does not apply on December 28, 2026.</b> A court of appeals has stayed the days by which mines must comply.");
  const stands = (a: (typeof first)["now"]) => a.instruments.map((i) => `${a.valid < i.told_from} ${i.duties.map((d) => d.binding.binds)}`).join("; ");
  for (const known of [2, 23]) {
    const { days } = await binds.run(ask, { ...binds.state, known });
    expect(days.length).toBeGreaterThan(5);
    // Nothing changes between two days that are drawn: the last day before each still stands as the one it follows.
    for (const [i, day] of days.slice(1).entries()) {
      const eve = new Date(Date.parse(day.valid) - 86_400_000).toISOString().slice(0, 10);
      const a = (await ask(["reg", "status", "--valid", eve, "--record", asKnownOn(known)])).data;
      expect(stands(a), `${eve}, as known on ${asKnownOn(known)}`).toBe(stands(days[i]!));
    }
  }
  for (const who of ["cement", "concrete"] as const)
    for (const known of [0, 3, 8, 14, 23])
      for (const ended of who === "cement" && known > 8 ? [false, true] : [false])
        for (const [rule] of RULES[who]) {
          const s = { who, known, ended, rule };
          const d = await binds.run(ask, s);
          expect(`${binds.say(s, d)}${binds.view(s, d)}`, JSON.stringify(s)).not.toMatch(/NaN|undefined|null|Invalid/);
        }
}, 120_000);

test.skipIf(!knows.has("kiln carbon"))("less heat, more gas and less clinker each bring a plant's CO2 down, and the parts always make up the whole", async () => {
  for (const [key, values] of [["gas", [0, 50, 100]], ["heat", [6, 3.65, 2.75]], ["clinker", [95, 91, 60]]] as const) {
    let before = Infinity;
    for (const value of values) {
      const s = { ...co2.state, [key]: value };
      const d = await co2.run(ask, s);
      expect(d.cement, `${key} ${value}`).toBeLessThan(before);
      before = d.cement;
      const { stone, solid, gas, rest } = d.parts;
      expect(Math.abs(stone + solid + gas + rest - d.cement), `${key} ${value}`).toBeLessThan(1);
      expect(`${co2.say(s, d)}${co2.view(s, d)}`, `${key} ${value}`).not.toMatch(/NaN|undefined|null/);
    }
  }
  expect((await ask(co2Args, co2Files(co2.state))).exit).toBe(0);
}, 120_000);

test("what the loads left over and where the money goes read as the recorded answers do", async () => {
  const plan = JSON.parse(readFileSync(join(import.meta.dir, "../../fixtures/recon/margin_answers.json"), "utf8")).plan;
  const [charged, dear] = await Promise.all([plan.billed, plan.agreed].map((data) => leftover.run(async () => ({ data }) as any, leftover.state)));
  expect(leftover.say(leftover.state, charged!)).toStartWith("<b>The small load is the best by the yard and the worst by the hour.</b> It leaves $67 a yard, and $124 for an hour of its truck.");
  expect(leftover.say(leftover.state, dear!)).toStartWith("<b>The small load earns its truck now.</b> It leaves $138 for an hour of it, and the far load $135");
  says("it holds a truck for two hours");
  expect(Math.round(charged!.loads[2]!.minutes)).toBe(129);
  says("Ready-mix plants took in $112 for every yard in 2022, and materials took half of it.");
  const d = JSON.parse(readFileSync(join(import.meta.dir, "../../fixtures/twin/cost_answers.json"), "utf8"))[0].data;
  const { sales_usd, yards, costs } = d.concrete;
  expect(Math.round(sales_usd / yards)).toBe(112);
  // Every part is a part of the same whole, but for the repairs, which are in the other expenses.
  const parts = costs.filter((c: any) => c.cost !== "repairs_in_other_expenses");
  expect(Math.abs(parts.reduce((sum: number, c: any) => sum + Number(c.usd_per_yard), 0) - sales_usd / yards)).toBeLessThan(0.05);
  expect(Math.round(costs.find((c: any) => c.cost === "materials").share)).toBe(51);
  for (const what of ["concrete", "cement"] as const)
    for (const on of ["wage", "power", "materials", "pay"] as const)
      for (const [state] of TILES) {
        const html = `${dollar.say({ what, on, state }, d)}${dollar.view({ what, on, state }, d)}`;
        expect(html, `${what} ${on} ${state}`).not.toMatch(/NaN|undefined|null/);
      }
}, 60_000);

test.skipIf(!knows.has("recon margin"))("a dearer charge or a quicker site leaves more of the small load, and nothing else moves", async () => {
  let before = -Infinity;
  for (const [short, stays] of [[0, 120], [0, 75], [25, 75], [40, 75], [60, 75]] as const) {
    const s = { ...leftover.state, short, stays };
    const d = await leftover.run(ask, s);
    const [full, far, small] = d.loads as [any, any, any];
    expect([full.left, far.left], `${short} ${stays}`).toEqual([491.8, 323.8]);
    expect(small.hour, `${short} ${stays}`).toBeGreaterThan(before);
    before = small.hour;
    for (const by of ["hour", "yard"] as const) expect(`${leftover.say(s, d)}${leftover.view({ ...s, by }, d)}`).not.toMatch(/NaN|undefined|null/);
  }
}, 120_000);

test.skipIf(!knows.has("mix wait"))("colder concrete waits longer, for every mix and strength on the sliders", async () => {
  says("At 50 °F concrete needs more than twice the days");
  for (const { id } of MIXES)
    for (const need of [2000, 3500, 4500]) {
      let before = Infinity;
      for (const temp of [41, 50, 73, 90, 106]) {
        const s = { mix: id, temp, need };
        const d: any = await wait.run(ask, s);
        const name = `${id}, ${temp} °F, ${need} psi`;
        expect(`${wait.say(s, d)}${wait.view(s, d)}`, name).not.toMatch(/NaN|undefined|null/);
        expect(d.expected.days, name).toBeLessThanOrEqual(before);
        before = d.expected.days;
        if (d.safe) {
          expect(d.safe.days, name).toBeGreaterThanOrEqual(d.expected.days);
          // Both answers lie on the axis, whatever its length, and are one mark where they are one day.
          expect(wait.view(s, d), name).toMatch(d.safe.days === d.expected.days ? /<b class="then/ : /<b class="first[^]*<b class="then/);
        }
        if (temp === 50 && !d.expected.most) expect(d.expected.days / d.lab, name).toBeGreaterThan(2);
      }
    }
}, 400_000);

test.skipIf(!knows.has("twin stock"))("a stop reads well in every district and month, and the copy has what California's does", async () => {
  const d: any = await stock.run(ask, stock.state);
  expect([d.of, d.first, Math.round(Math.min(...d.after)), d.after.indexOf(Math.min(...d.after))]).toEqual([8, "2005", 9, 10]);
  expect([Math.round(d.days[0]), Math.min(...d.after) < d.least[0], d.year - Number(d.first) + 1]).toEqual([34, true, 19]);
  says("Take one of its eight kilns out from April to June, and nine days are left by the end of October, fewer than at any month’s end in nineteen years.");
  for (const [district] of districts)
    for (const kilns of [0, 1, 6])
      for (const from of [1, 6, 12]) {
        const s = { district, kilns, from, months: 7 };
        const d: any = await stock.run(ask, s);
        expect(`${stock.say(s, d)}${stock.view(s, d)}`, `${district} ${kilns} ${from}`).not.toMatch(/NaN|undefined|null|Infinity|−0(\.0)?(?![.\d])/);
      }
}, 400_000);

test.skipIf(!knows.has("twin price"))("the price reads well in every district and year, and the copy has the ends of 2023", async () => {
  const d: any = await price.run(ask, price.state);
  expect(price.say(price.state, d)).toContain("In 2023 a tonne of cement sold for $111 at the mill in Kansas and $187 in Colorado and Wyoming.");
  says("It sold for $111 at the mill in Kansas in 2023, and for $187 next door in Colorado and Wyoming.");
  expect(d.years.length).toBe(21);
  for (const [district] of districts)
    for (const year of d.years) {
      const s = { district, year };
      expect(`${price.say(s, d)}${price.view(s, d)}`, `${district} ${year}`).not.toMatch(/NaN|undefined|null|Infinity|−0(\.0)?(?![.\d])/);
    }
}, 400_000);

test.skipIf(!knows.has("twin energy"))("a swap of fuels reads well for every pair, and the shares in the copy are the engine's", async () => {
  const start = fuel.state;
  const { years }: any = await fuel.run(ask, start);
  const share = (year: number, key: string) => {
    const v = years.find((y: any) => y.year === year).shares[FUELS.findIndex(([k]) => k === key)];
    return `${v.toFixed(v < 9.95 ? 1 : 0)}%`;
  };
  says(`In 2003 coal gave US cement kilns ${share(2003, "coal")} of their heat, and gas ${share(2003, "gas")}. By 2023 coal was down to ${share(2023, "coal")} and gas up to ${share(2023, "gas")}.`);
  for (const [old] of FUELS)
    for (const [next] of FUELS)
      for (const [year, part] of [[2003, 5], [2011, 0], [2023, 100]] as const) {
        const s = { year, old, new: next, part };
        const d: any = await fuel.run(ask, s);
        expect(`${fuel.say(s, d)}${fuel.view(s, d)}`, `${year} ${old} ${next} ${part}`).not.toMatch(/NaN|undefined|null|Infinity|−0(\.0)?(?![.\d])/);
      }
}, 400_000);

test.skipIf(!knows.has("twin run"))("a rerun reads well from every start, and imports fall faster than what US kilns ship", async () => {
  const { data } = await ask(["twin", "run"]);
  for (const start of ["", ...data.starts] as string[]) {
    for (const change of [-40, -20, -5, 0, 5, 15]) {
      const s = { ...rerun.state, start, change };
      const d: any = await rerun.run(ask, s);
      expect(`${rerun.say(s, d)}${rerun.view(s, d)}`, `${start} ${change}`).not.toMatch(/NaN|undefined|null|Infinity/);
      if (change < 0) for (const year of d.run.years) expect(Number(year.imports.change_percent), `${start} ${change}`).toBeLessThan(Number(year.kilns.change_percent));
      if (!change && !d.run.years[0].kilns.really) continue;
      if (!change) expect(rerun.say(s, d)).toMatch(/USGS counted \d+\.\d\.<\/b>/);
    }
  }
}, 400_000);

test.skipIf(!knows.has("twin closings"))("the ash that is drawn as gone is what the engine leaves out, near every city", async () => {
  for (const [near, city] of CITIES)
    for (const [km, late] of [[300, 0], [1000, 2]] as const)
      for (const plans of ["filed", "announced"] as const) {
        const d: any = await closings.run(ask, { ...closings.state, near, km, late });
        for (const year of [2025, 2030]) {
          const s = { near, km, late, plans, year };
          const name = JSON.stringify([city, s]);
          expect(`${closings.say(s, d)}${closings.view(s, d)}`, name).not.toMatch(/NaN|undefined|null|Infinity/);
          // The engine rounds a plant's share to whole percent, so each may be off by half of one.
          const drawn = d.plants.reduce((sum: number, p: any) => sum + p.tons * (1 - p.stops.filter(([last, , why]: any[]) => last <= year && (plans === "announced" || why !== "announced")).reduce((a: number, [, percent]: any[]) => a + percent, 0) / 100), 0);
          expect(Math.abs(drawn - d.left.find((y: any) => y.year === year)[plans]), name).toBeLessThanOrEqual(0.01 * d.tons + 100);
        }
      }
}, 400_000);

test.skipIf(!knows.has("twin weather"))("each city's hours pass the engine's check, and the hours drawn over the limit are the ones it counts", async () => {
  skies.load = async (station) => textAsCompiled(`archive/twin/weather/${station}.txt`, "twin weather");
  for (const [k, [place, city]] of PLACES.entries()) {
    // A month each, so that every month is read, and February with a day that it doesn't have.
    const s = { ...drying.state, place, month: (k % 12) + 1, day: 31 };
    const d: any = await drying.run(ask, s);
    expect(d.days.length, city).toBe(new Date(Date.UTC(2023, s.month, 0)).getUTCDate());
    expect(d.day, city).toBe(d.days.length);
    for (const [i, day] of d.days.entries()) {
      const drawn = day.hours.filter((h: any) => h.lost !== null && h.lost > 0.2).length;
      // The hours come rounded to a thousandth, so one that is over by less looks level.
      const level = day.hours.filter((h: any) => h.lost === 0.2).length;
      expect(day.over - drawn >= 0 && day.over - drawn <= level, `${city}, day ${i + 1}: ${day.over} counted and ${drawn} drawn`).toBe(true);
      expect(`${drying.say({ ...s, day: i + 1 }, { ...d, day: i + 1 })}${drying.view({ ...s, day: i + 1 }, { ...d, day: i + 1 })}`, `${city}, day ${i + 1}`).not.toMatch(/NaN|undefined|Infinity|null/);
    }
  }
}, 400_000);

test.skipIf(!knows.has("twin bids"))("the bids near a size are the engine's own, their middle follows its rule, and every item can be read", async () => {
  const { data } = await ask(["twin", "bids"]);
  says(`${Number(data.bids).toLocaleString("en-US")} winning bids`);
  const known = new Map(data.items.map((i: any) => [i.code, Number(i.bids)]));
  for (const [code] of ITEMS) {
    expect(known.has(code), code).toBe(true);
    const s = { ...bids.state, item: code };
    const d: any = await bids.run(ask, s);
    expect(d.years.reduce((sum: number, y: any) => sum + y.bids, 0), code).toBe(known.get(code)!);
    // The same rule on the single bids gives the engine's own prices of each year.
    for (const y of d.years.filter((y: any) => y.year >= Number(d.since))) {
      const own = d.recent.filter((b: any) => b.date.startsWith(`${y.year}-`)).map((b: any) => b.price);
      expect([own.length, ...quarters(own)], `${code} in ${y.year}`).toEqual([y.bids, y.low, y.median, y.high]);
    }
    for (let size = 0; size <= 45; size++) expect(`${bids.say({ ...s, size }, d)}${bids.view({ ...s, size }, d)}`, `${code} at ${size}`).not.toMatch(/NaN|undefined|Infinity|null/);
  }
}, 400_000);

test.skipIf(!knows.has("twin stops"))("the ribbons hold every hour on record of both kilns, and count the stops that the engine counts", async () => {
  says("119,181 of them");
  let [hours, long, asLong] = [0, 0, 0];
  for (const { name, ...told } of (await ask(["twin", "stops"])).data.kilns) {
    const s = { ...stops.state, kiln: name, hours: 48 };
    const d: any = await stops.run(ask, s);
    const parts = d.years.flatMap((y: any) => y.parts);
    const total = (key: string) => parts.reduce((sum: number, p: any) => sum + p[key], 0);
    expect([total("hours"), total("ran")], name).toEqual([Number(told.hours), Number(told.ran)]);
    for (const p of parts) expect(p.hours - p.stops.reduce((sum: number, [, h]: number[]) => sum + h!, 0), name).toBe(p.ran);
    hours += total("hours");
    // A stop over New Year is in two ribbons, and the engine doesn't count one that the record cuts off.
    const spans: { from: number; to: number; stops: number[][] }[] = [];
    for (const y of d.years)
      for (const p of y.parts) {
        const from = Date.UTC(Number(y.year), 0, 1) / 3_600_000 + p.at;
        if (spans.at(-1)?.to !== from) spans.push({ from, to: from, stops: [] });
        const span = spans.at(-1)!;
        span.to = from + p.hours;
        for (const [at, h] of p.stops) {
          const last = span.stops.at(-1);
          if (last && last[0]! + last[1]! === from + at) last[1]! += h;
          else span.stops.push([from + at, h]);
        }
      }
    const known = spans.flatMap((span) => span.stops.filter(([at, h]) => at! > span.from && at! + h! < span.to)).map(([, h]) => h!);
    expect([known.length, Math.max(...known)], name).toEqual([Number(told.stops), Number(told.longest)]);
    long += known.filter((h) => h >= 48).length;
    asLong = Number(d.answer.stop.as_long);
    for (const y of d.years) {
      const at = { ...s, year: y.year };
      expect(`${stops.say(at, { ...d, year: y })}${stops.view(at, { ...d, year: y })}`).not.toMatch(/NaN|undefined|null/);
    }
    // A year that this kiln has no record of gives the nearest that it has.
    expect(((await stops.run(ask, { ...s, year: "1990" })) as any).year).toBe(d.years[0]);
  }
  expect(hours).toBe(119_181);
  expect(long).toBe(asLong);
}, 400_000);

test.skipIf(!knows.has("twin rail"))("the rail view shows every tonne that the waybills name, year by year", async () => {
  tables.load = async () => ({ losses: [] }) as any;
  const tracks = await records.load("rails");
  for (const [year, named] of [["2021", 9.0], ["2022", 7.39], ["2023", 7.75], ["2024", 7.28]] as const) {
    const state = { ...haul.state, look: "rail" as const, year };
    const d: any = await haul.run(ask, state);
    const { rail }: any = haul.scene!(state, d);
    expect(rail.moves.reduce((sum: number, [, kt]: [string, number]) => sum + kt, 0) / 1000).toBeCloseTo(named, 1);
    for (const [way] of rail.moves) expect(new Set(way.split(">")).size === 1 || way in tracks.routes, way).toBe(true);
    for (const [code] of rail.most) expect(tracks.cities[code], code).toBeDefined();
    expect(haul.say(state, d)).toContain(` in ${year}.`);
  }
});

test.skipIf(!knows.has("gym play"))("the day in San Antonio keeps the engine’s books, and no truck is in two places or two trucks in one", async () => {
  says("Seven plants, 81 trucks and every street in the county.");
  const earned = {} as Record<Dispatcher, number>;
  for (const by of Object.keys(DISPATCHERS) as Dispatcher[]) {
    const answer = await ask(["gym", "play", "--seed", String(fleet.state.day), "--dispatcher", by, "--ground", "san-antonio"]);
    const data: any = answer.data;
    const day = read(data);
    expect([data.plants.length, day.trucks.length]).toEqual([7, 81]);
    // The figure adds the day up from the log by itself, so that its clock can stop at any minute.
    const { lines, total } = books(day);
    expect(Object.fromEntries(Object.entries({ ...lines, total }).map(([k, v]) => [k, String(v)]))).toEqual(data.money);
    earned[by] = total / 100;
    // "1,000 of 1,900 yd³ placed" gets to the whole when no crew is left short, and never past it.
    for (let at = 0; at <= 24 * 3600; at += 600) expect(books(day, at).placed).toBeLessThanOrEqual(wanted(day));
    if (!lines.short) expect(books(day).placed).toBe(wanted(day));

    const all = staysOf(day);
    all.forEach((stays, truck) => {
      expect([stays[0]!.from, stays.at(-1)!.to], `truck ${truck + 1}`).toEqual([0, Infinity]);
      stays.forEach((s, i) => i && expect(s.from, `truck ${truck + 1}: from ${stays[i - 1]!.phase} to ${s.phase}`).toBe(stays[i - 1]!.to));
    });
    // Trucks that stand in one yard, queue or line at a time each have a place of their own, and one at a time is under a chute.
    const places = new Map<string, [from: number, to: number][]>();
    for (const s of all.flat()) {
      if (s.phase === "out" || s.phase === "home") continue;
      const kind = s.phase === "dump" ? "yard" : s.phase;
      const name = ["wait", "wash", "pour"].includes(kind) ? `${kind} at site ${s.order + 1}, place ${s.slot}` : `${kind} of plant ${s.plant + 1}, place ${s.slot}`;
      places.set(name, [...(places.get(name) ?? []), [s.from, s.to]]);
    }
    for (const [name, taken] of places) {
      taken.sort((a, b) => a[0] - b[0]);
      taken.forEach(([from], i) => i && expect(from, name).toBeGreaterThanOrEqual(taken[i - 1]![1]));
    }
  }
  expect(earned.punctual).toBeGreaterThan(earned.nearest);
  expect(await opens(fleet)).toContain(`Looking ahead earns $${Math.round(earned.punctual - earned.nearest).toLocaleString("en-US")} more on this day.`);
}, 400_000);

test("trucks in the opening keep to its roads, never jump, and don’t share a parking spot", () => {
  const step = 0.1;
  for (const [name, p] of played) {
    const at = (t: number) => [0, 1, 2, 3].map((i) => place(p.trips, i, t));
    let now = at(0);
    for (let k = 1; k <= 130 / step; k++) {
      const [t, next] = [k * step, at(k * step)];
      const gone = now.map((a, i) => Math.hypot(a.x - next[i]!.x, a.z - next[i]!.z));
      next.forEach((a, i) => {
        // From the end of the tower’s street to the turning place behind the warehouse.
        expect(a.x > -100 && a.x < 140 && a.z > -58 && a.z < 77 && Number.isFinite(a.heading), `${name}: truck ${i + 1} at ${t}`).toBe(true);
        // The morning is played faster than the model’s short roads are long, so this is a glide and no jump.
        expect(gone[i]! < 45 * step, `${name}: truck ${i + 1} jumps ${gone[i]} m at ${t}`).toBe(true);
      });
      // Trucks may cross for a moment; two standing in one place is a bug.
      for (let i = 0; i < 4; i++)
        for (let j = i + 1; j < 4; j++) if (gone[i]! < 0.01 && gone[j]! < 0.01) expect(Math.hypot(next[i]!.x - next[j]!.x, next[i]!.z - next[j]!.z) > LENGTH / 4, `${name}: trucks ${i + 1} and ${j + 1} at ${t}`).toBe(true);
      now = next;
    }
  }
});
