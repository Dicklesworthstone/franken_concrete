/** Records one slump test with the built physics module, on a thread of its own. `physics-build.ts --slump` starts one for each. */
import { join } from "node:path";
import { open, type SlumpRun } from "./client/physics";

declare const self: Worker;

/**
 * Plastic viscosity, Pa·s. Concretes without superplasticizer take 1.51 s on average to sink by their first 100 mm
 * (NISTIR 6094, 1998, page 42), and its equation 20, 0.025 times density times that time, makes it 89 at 2,350 kg/m3.
 */
const VISCOSITY = 89;
/** How many cells the cone is high, and pictures a second. */
const [CELLS, RATE] = [12, 30];
/** A record that ends further than this from its slump, mm, is not kept. The test in `physics/src/slump.rs` allows as much. */
const APART = 30;

async function record(slump: number, out: string) {
  const engine = await open(join(out, "motion.js"), await Bun.file(join(out, "motion.wasm")).bytes());
  const start = performance.now();
  const cone = engine.cone(slump, VISCOSITY, CELLS);
  const frames = [cone.run(0).heights.slice()];
  let now = cone.run(0);
  while (!now.still) {
    if (frames.length > 6 * RATE) throw Error(`The cone of ${slump} mm slump did not come to rest in 6 s`);
    now = cone.run(frames.length / RATE);
    frames.push(now.heights.slice());
  }
  const [sunk, seconds] = [now.sunk, now.seconds];
  if (Math.abs(sunk * 1000 - slump) > APART) throw Error(`The cone sank ${(sunk * 1000).toFixed(0)} mm where its yield stress says ${slump}`);
  const run: SlumpRun = { slump, viscosity: VISCOSITY, side: cone.side, cell: cone.cell, rate: RATE, sunk, seconds, frames };
  const said = `slump ${slump} mm: sank ${(sunk * 1000).toFixed(0)} mm and came to rest after ${seconds.toFixed(2)} s, in ${((performance.now() - start) / 1000).toFixed(0)} s`;
  return { run, said };
}
self.onmessage = (e: MessageEvent<{ slump: number; out: string }>) =>
  void record(e.data.slump, e.data.out).then(
    (made) => self.postMessage(made),
    (error) => self.postMessage({ failed: String(error) }),
  );
