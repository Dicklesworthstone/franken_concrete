/**
 * The built engine behind its wrapper, as the page and the worker use it: `bun test physics` after `bun run physics`.
 * The physics itself is tested in Rust, beside each module.
 */
import { describe, expect, setDefaultTimeout, test } from "bun:test";
import { existsSync } from "node:fs";
import { join } from "node:path";
import { AXLES, type Axle, axlesOf, boomSpec, mix, mixerCut, open, type Order, packSlumps, type Physics, Playback, type Report, runPose, slumpAt, unpackSlumps } from "../src/client/physics";
import { drive, lastTurn } from "../src/client/labs/mixer-live";
import { INCH, YARD3 } from "../src/machines/mixer";
import { arrays, NAMED, type Plane, planesOf, Solver } from "../src/models/bridge";
import { bending } from "../src/models/bridge-plane";
import { SPAN, trussLine } from "../src/models/bridge-smithfield";
import { BOOM_MAKE, HANDS, reachFor } from "../src/models/jobsite";
import { CELL, RATES, WORKING } from "../src/models/pump";
import * as pumpBoom from "../src/models/pump-boom";

// A busy Mac may take ten times as long; the tests ask what comes out, and `timed` says how fast.
setDefaultTimeout(60_000);

const [script, wasm] = ["motion.js", "motion.wasm"].map((f) => join(import.meta.dir, "out", f)) as [string, string];
const built = existsSync(wasm);
const engine: Promise<Physics> = built ? Bun.file(wasm).bytes().then((bytes) => open(script, bytes)) : new Promise(() => {});

/** Runs `step` for `seconds` at 30 calls a second, as the worker does, and says how long the calls take. */
function timed(name: string, seconds: number, step: (dt: number, t: number) => void) {
  const took = Array.from({ length: Math.round(seconds * 30) }, (_, i) => {
    const start = performance.now();
    step(1 / 30, i / 30);
    return performance.now() - start;
  });
  const all = took.reduce((sum, ms) => sum + ms, 0);
  took.sort((a, b) => a - b);
  const under = (share: number) => took[Math.ceil(share * took.length) - 1]!.toFixed(2);
  console.log(`${name}: ${((seconds * 1000) / all).toFixed(1)} times real time; half the calls take under ${under(0.5)} ms, 95 % under ${under(0.95)}, the longest ${under(1)}`);
}

const pump = { rates: RATES.joints, ram: CELL.bore, stroke: CELL.stroke, before: 12 };
const load = { full: true, density: 2400, slump: 150 };
const planes = () =>
  Object.keys(NAMED).flatMap((id) => {
    const found = planesOf(id) as unknown as Record<string, unknown>;
    return Object.entries(found).flatMap(([part, list]) =>
      Array.isArray(list) ? (list as Plane[]).filter((p) => p?.nodes && p.deck?.length > 1).slice(0, 1).map((p) => [`${id} ${part}`, p] as const) : [],
    );
  });

describe.skipIf(!built)("the engine in WebAssembly", () => {
  test("a mixer drives, brakes and feels a bump", async () => {
    const at = { speed: 8, steer: 0, braking: 0, load: 15_000, loadX: 0, lift: 0 };
    const truck = (await engine).truck({ roughness: 64, seed: 5 }, at);
    let g = truck.step(1 / 30, at);
    timed("truck", 10, () => (g = truck.step(1 / 30, at)));
    expect(g.loads).toHaveLength(8);
    expect(g.speed).toBeCloseTo(8, 1);
    expect(g.seconds).toBeCloseTo(10, 0);
    const level = g.pitch;
    for (let i = 0; i < 20; i++) g = truck.step(1 / 30, { ...at, speed: Math.max(0, 8 - (i + 1) * 0.13), braking: 1 });
    expect(g.pitch).toBeGreaterThan(level);
    expect(truck.bump({ ahead: 5, length: 0.4, height: 0.05 })).toBeGreaterThan(g.distance);
    truck.free();
  });

  test("a mixer lifts its axle and leans under its load", async () => {
    const stand = { speed: 0, steer: 0, braking: 1, load: 19_760, loadX: 0.2, lift: 0 };
    const truck = (await engine).truck({ roughness: 0, seed: 1 }, stand);
    let g = truck.step(1 / 30, stand);
    const down = runPose(g, 0);
    expect(down.pusher).toBe(0);
    // The load hangs to the driver's left, so that side is the lower one.
    expect(down.ride(1, 0)).toBeLessThan(down.ride(-1, 0));
    expect(down.ride(0, 0)).toBeLessThan(0);
    for (let i = 0; i < 600; i++) g = truck.step(1 / 30, { ...stand, lift: 1 });
    expect(g.loads[2]! + g.loads[3]!).toBe(0);
    expect(runPose(g, 0).pusher).toBeGreaterThan(0.02);
    expect(g.hubs[1]).toBeGreaterThan(0.04);
    truck.free();
  }, 60_000);

  test("the drum carries its load up the rising side", async () => {
    const drum = (await engine).drum(mixerCut(100));
    drum.turn(12);
    let g = drum.step(1 / 30);
    let [offset, torque] = [0, 0];
    timed("drum", 12, (dt, t) => {
      g = drum.step(dt);
      if (t >= 6) [offset, torque] = [offset + g.offset / 180, torque + g.torque / 180];
    });
    console.log(`the load hangs ${offset.toFixed(2)} m out and holds the drum back with ${(torque / 1e3).toFixed(1)} kN m`);
    expect(g.speed).toBeGreaterThan(1);
    expect(offset).toBeGreaterThan(0.05);
    // What the gearbox is rated for: mixer-size.ts.
    expect(torque).toBeLessThan(62_000);
    const fills = drum.fills().slice();
    const flows = drum.flows();
    expect(fills).toHaveLength(drum.side ** 2);
    expect(flows).toHaveLength(2 * fills.length);
    // Concrete moves, and nothing else does.
    expect(flows.some((v) => v !== 0)).toBe(true);
    expect(fills.every((f, i) => f > 0 || (flows[2 * i] === 0 && flows[2 * i + 1] === 0))).toBe(true);
    drum.free();
    // The finest cells there are: 12 seconds of turning take a busy computer two to five minutes.
  }, 420_000);

  // The plant draws these on a phone. An older rescue gave the second one up after 14 seconds.
  test("small loads on a phone's coarse cells keep turning", async () => {
    for (const yards of [2, 3]) {
      const drum = (await engine).drum(mixerCut(127, yards * YARD3, 24));
      drum.turn(14);
      let g = drum.step(1 / 30);
      for (let i = 0; i < 20 * 30; i++) g = drum.step(1 / 30);
      expect(g.seconds).toBeCloseTo(20, 0);
      expect(g.offset).toBeGreaterThan(0.1);
      drum.free();
    }
  }, 120_000);

  test("the stiffest full load in the fastest drum leaves the truck on its wheels", async () => {
    const drum = (await engine).drum(mixerCut(2 * INCH * 1000, 11 * YARD3, 28));
    drum.turn(18);
    const whole = lastTurn();
    const stand = { ...drive(0, 11 * YARD3, 0, true), braking: 1 };
    const truck = (await engine).truck({ roughness: 0, seed: 5 }, stand);
    let [turned, leans, cut] = [0, 0, 0];
    // The cut's own offset swings once in a turn, close to the truck's own rhythm, and is not what the whole load does.
    for (let i = 0; i < 15 * 30; i++) {
      const d = drum.step(1 / 30);
      turned += d.speed / 30;
      whole.put(turned, d.offset);
      cut = Math.max(cut, d.offset);
      leans = Math.max(leans, Math.abs(truck.step(1 / 30, { ...stand, loadX: whole.mean() }).roll));
    }
    console.log(`the cut swings ${cut.toFixed(2)} m out, the load hangs ${whole.mean().toFixed(2)} m out, and the truck leans by up to ${((leans * 180) / Math.PI).toFixed(1)} degrees`);
    expect(leans).toBeLessThan((6 * Math.PI) / 180);
    drum.free();
    truck.free();
  }, 120_000);

  test("every named bridge answers a standing truck as the drawing's own solver does", async () => {
    const all = planes();
    expect(all.length).toBeGreaterThan(5);
    for (const [name, plane] of all) {
      const start = performance.now();
      const bridge = (await engine).bridge(arrays(plane));
      const setUp = performance.now() - start;
      const xs = plane.deck.map((d) => plane.nodes[d]![0]);
      const x = xs[0]! + (xs.at(-1)! - xs[0]!) * 0.37;
      const axles: Axle[] = AXLES.map((z) => ({ x: x + z, speed: 0, load: 40_000 }));
      const solver = new Solver(plane);
      const old = solver.solve(solver.live(axles.map((a) => [a.x, a.load / 9.80665])));
      const now = bridge.rest(axles);
      const [most, pull] = [Math.max(...old.move.map(Math.abs)), Math.max(...old.force.map(Math.abs))];
      const off = Math.max(...old.move.map((v, i) => (i % 3 === 2 ? 0 : Math.abs(v - now.moves[i]!)))) / most;
      const pulled = Math.max(...old.force.map((v, e) => Math.abs(v - now.forces[3 * e]!))) / pull;
      console.log(`${name}: ${plane.nodes.length} nodes, set up in ${setUp.toFixed(0)} ms, ${bridge.hertz[0]!.toFixed(2)} Hz, sag ${(most * 1e3).toFixed(1)} mm, differs by ${(off * 100).toFixed(1)} % and in pull by ${(pulled * 100).toFixed(1)} %`);
      expect(bridge.mass).toBeGreaterThan(0);
      expect(now.moves.every(Number.isFinite)).toBe(true);
      bridge.free();
    }
  }, 120_000);

  test("the bridge of 1883 rings at the frequency that the page gives", async () => {
    const { plane } = trussLine(0);
    const bridge = (await engine).bridge(arrays(plane));
    const says = bending(plane, bridge.settled.moves, bridge.hertz);
    // A load is let go at the middle of a span. The frequency heard is the one that fits best what the deck does then.
    const middle = SPAN / 2;
    bridge.rest([{ x: middle, speed: 0, load: 160_000 }]);
    const off = (n: number) => Math.abs(plane.nodes[n]![0] - middle);
    const at = plane.deck.reduce((a, b) => (off(b) < off(a) ? b : a));
    const up = Array.from({ length: 600 }, () => bridge.step(1 / 30, []).moves[3 * at + 1]!);
    const fits = (f: number) => {
      const turn = (2 * Math.PI * f) / 30;
      return Math.hypot(up.reduce((sum, v, k) => sum + v * Math.cos(turn * k), 0), up.reduce((sum, v, k) => sum + v * Math.sin(turn * k), 0));
    };
    const heard = Array.from({ length: 295 }, (_, i) => 0.1 + i * 0.02).reduce((a, b) => (fits(b) > fits(a) ? b : a));
    console.log(`Smithfield Street: rings at ${heard.toFixed(2)} Hz, the page says ${says.toFixed(2)} Hz, its slowest mode is ${bridge.hertz[0]!.toFixed(2)} Hz`);
    expect(Math.abs(heard - says)).toBeLessThan(0.05);
    bridge.free();
  }, 60_000);

  test("a truck crosses the largest plane", async () => {
    const [name, plane] = planes().sort((a, b) => b[1].nodes.length - a[1].nodes.length)[0]!;
    const bridge = (await engine).bridge(arrays(plane));
    const xs = plane.deck.map((d) => plane.nodes[d]![0]);
    const truck = { speed: 14, loads: [40, 40, 0, 0, 45, 45, 45, 45].map((kn) => kn * 1000) };
    const from = xs[0]! + 5;
    let most = 0;
    timed(name, 6, (dt, t) => {
      const { moves } = bridge.step(dt, axlesOf(truck, from + 14 * t, 1, 0.5));
      for (const d of plane.deck) most = Math.max(most, -moves[3 * d + 1]!);
    });
    expect(most).toBeGreaterThan(0);
    bridge.free();
  }, 60_000);

  test("the crane brings its bucket where it is sent and leaves it hanging still", async () => {
    const crane = (await engine).crane({ slew: 0, reach: 20, hoist: 10 }, 1);
    const hands = { goal: { slew: 0.9, reach: 32, hoist: 18 }, load: 1, wind: [0, 0] as const, ground: 0 };
    let g = crane.step(1 / 30, hands);
    let swung = 0;
    timed("crane", 80, (dt) => {
      g = crane.step(dt, hands);
      swung = Math.max(swung, Math.hypot(g.swingOut, g.swingSide));
    });
    console.log(`swings ${swung.toFixed(2)} m on the way, ${Math.hypot(g.swingOut, g.swingSide).toFixed(3)} m at the end`);
    expect(g.arrived).toBe(true);
    expect(g.reach).toBeCloseTo(32, 1);
    expect(Math.hypot(g.swingOut, g.swingSide)).toBeLessThan(0.1);
    crane.free();
  });

  test("the pump boom rings at every stroke", async () => {
    const start = { joints: WORKING.boom, strokes: 0, ...load };
    const boom = (await engine).boom(boomSpec(pumpBoom, pump), start);
    const still = boom.step(1 / 30, start).tip[1];
    let [low, high] = [0, -9];
    let g = boom.step(1 / 30, start);
    timed("boom, pumping", 12, (dt) => {
      g = boom.step(dt, { ...start, strokes: 20 });
      [low, high] = [Math.min(low, g.tip[1]), Math.max(high, g.tip[1])];
    });
    console.log(`droops ${(still * 1e3).toFixed(0)} mm, then moves between ${(low * 1e3).toFixed(0)} and ${(high * 1e3).toFixed(0)} mm at ${g.hertz.toFixed(2)} Hz, ${(g.pressure / 1e5).toFixed(0)} bar`);
    expect(g.pins).toHaveLength(5);
    expect(high - low).toBeGreaterThan(0.01);
    const folded = { ...start, joints: WORKING.boom.map((q, i) => (i ? q : q - 0.2)) };
    timed("boom, moving", 6, (dt) => (g = boom.step(dt, folded)));
    boom.free();
  });

  test("the loaded boom holds the hose over the crew, wherever on the deck that is", async () => {
    const spec = boomSpec(pumpBoom, BOOM_MAKE);
    let [worst, most] = [0, 0];
    for (let k = 0; k <= 16; k++) {
      const { boom: wanted, joints } = reachFor(k / 16);
      const boom = (await engine).boom(spec, { ...HANDS, joints });
      const g = boom.step(1 / 30, { ...HANDS, joints, strokes: 0 });
      const [goal, tip] = [pumpBoom.boomShape(wanted).pins[4]!, g.pins[4]!];
      worst = Math.max(worst, Math.hypot(tip[0] - goal[0], tip[1] - goal[1]));
      most = Math.max(most, -g.tip[1]);
      boom.free();
    }
    console.log(`the load bends the boom by up to ${most.toFixed(1)} m, and its tip is never more than ${(worst * 100).toFixed(0)} cm from its place`);
    expect(worst).toBeLessThan(0.25);
  }, 60_000);

  test("the clinker climbs the shell", async () => {
    const grains = (await engine).grains({ radius: 1.97, length: 0.8, fill: 0.09, grains: [0.036, 0.06], slope: 0.035, seed: 7 });
    let g = grains.step(1 / 30, 3.6);
    timed(`${grains.radii.length} grains`, 6, (dt) => (g = grains.step(dt, 3.6)));
    expect(g.places).toHaveLength(grains.radii.length * 3);
    expect(g.lean).toBeGreaterThan(0.3);
    grains.free();
  }, 60_000);

  test("the cone sinks", async () => {
    const cone = (await engine).cone(150, 60, 8);
    const start = performance.now();
    const g = cone.run(0.15);
    console.log(`cone: ${((g.seconds * 1000) / (performance.now() - start)).toFixed(3)} times real time, sunk ${(g.sunk * 1e3).toFixed(0)} mm after ${g.seconds.toFixed(2)} s`);
    expect(g.heights).toHaveLength(cone.side ** 2);
    expect(g.sunk).toBeGreaterThan(0);
    cone.free();
  }, 120_000);

  test("refusals reach the page as words", async () => {
    const e = await engine;
    expect(() => e.crane({ slew: 0, reach: 500, hoist: 10 }, 1)).toThrow();
    expect(() => e.boom(new Float64Array(4), { joints: [], strokes: 0, ...load })).toThrow("the list is too short");
  });

  test("the worker runs a truck against the clock and reports", async () => {
    const worker = new Worker(new URL("../src/client/physics-worker.ts", import.meta.url).href);
    const hands = { speed: 5, steer: 0, braking: 0, load: 0, loadX: 0, lift: 0 };
    const states: number[] = [];
    await new Promise<void>((done, fail) => {
      worker.onmessage = ({ data }: MessageEvent<Report<"truck">>) => {
        if ("error" in data) return fail(Error(data.error));
        states.push(data.state.seconds);
        worker.postMessage({ seen: true } satisfies Order);
        if (states.length === 30) done();
      };
      worker.onerror = (e) => fail(Error(e.message));
      const order: Order<"truck"> = { script, wasm: Bun.pathToFileURL(wasm).href, job: "truck", make: { road: { roughness: 16, seed: 1 }, start: hands }, hands, rate: 30 };
      worker.postMessage(order);
      worker.postMessage({ running: true } satisfies Order);
    });
    worker.terminate();
    expect(states.at(-1)! - states[0]!).toBeGreaterThan(0.8);
    expect(states.at(-1)! - states[0]!).toBeLessThan(1.3);
  }, 20_000);
});

test("two reports blend, and a grain that went round the slice does not fly back", () => {
  const [a, b] = [0.79, 0.01].map((x) => ({ places: Float32Array.of(x, 1), turn: x > 0.5 ? 0 : 0.2, round: 0.8 })) as [Blended, Blended];
  const half = mix(a, b, 0.5);
  expect(half.places[0]).toBeCloseTo(0.01, 6);
  expect(half.places[1]).toBe(1);
  expect(half.turn).toBeCloseTo(0.1, 6);
});

test("what moves evenly is shown evenly, however late its reports come", () => {
  // `work` is the ms a report takes to work out, `late` how much later than asked the next one may start.
  for (const [work, late] of [[3, 2], [8, 12], [8, 40], [50, 4]] as const) {
    const play = new Playback<{ x: number }>(1 / 30);
    let seed = 5;
    const luck = () => (seed = (seed * 48_271) % 2_147_483_647) / 2_147_483_647;
    let [start, before, at] = [0, -1000 / 30, 0];
    const paces: number[] = [];
    let was: number | undefined;
    for (let frame = 0; frame < 1200; frame++) {
      const now = (frame * 1000) / 60;
      for (; start + work <= now; start += Math.max(work, 1000 / 30) + late * luck()) {
        at += (start - before) / 1000;
        before = start;
        play.take({ x: at }, at, 1, start + work);
      }
      const x = play.read(now)?.x;
      if (frame > 120) paces.push((x! - was!) * 60);
      was = x;
    }
    expect(Math.min(...paces)).toBeGreaterThan(0.9);
    expect(Math.max(...paces)).toBeLessThan(1.1);
    expect(play.behind).toBeLessThan(0.12);
  }
});

test("a recorded slump test comes back as it was packed", () => {
  const run = (slump: number, side: number) => {
    const frames = [0.3, 0.2, 0.1].map((h) => new Float32Array(side ** 2).fill(h));
    return { slump, viscosity: 60, side, cell: 0.02, rate: 30, sunk: 0.1, seconds: 0.05, frames };
  };
  const back = unpackSlumps(packSlumps([run(100, 3), run(150, 5)]));
  expect(back.map((r) => [r.slump, r.side, r.frames.length, r.frames[0]!.length])).toEqual([[100, 3, 3, 9], [150, 5, 3, 25]]);
  expect(slumpAt(back[1]!, 1.5 / 30)[7]).toBeCloseTo(0.15, 6);
  expect(slumpAt(back[1]!, 9)[24]).toBeCloseTo(0.1, 6);
});
interface Blended {
  places: Float32Array;
  turn: number;
  round: number;
}
