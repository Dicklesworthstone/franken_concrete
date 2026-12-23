/**
 * Builds the physics behind the site's machines: `physics/`, compiled for the browser, given its JavaScript door by
 * wasm-bindgen and shrunk with wasm-opt, into `physics/out/motion.js` and `motion.wasm`.
 *
 * The slump test runs slower than the clock, so with `--slump` it is run here, by that same module, and kept in
 * `physics/out/slump.bin` for the page to play back. That takes minutes.
 *
 *   bun run physics                  # needs a FrankenSim checkout beside this repository
 *   bun src/physics-build.ts <file>  # from a module that cargo has already built
 */
import { copyFileSync, existsSync, mkdirSync, rmSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import { open, packSlumps, type SlumpRun } from "./client/physics";

const crate = resolve(import.meta.dir, "../physics");
const run = (cmd: string[], env: Record<string, string> = {}) => {
  const p = Bun.spawnSync(cmd, { cwd: crate, stdout: "inherit", stderr: "inherit", env: { ...process.env, ...env } });
  if (p.exitCode !== 0) throw Error(`${cmd[0]} exited ${p.exitCode}`);
};

const given = process.argv.slice(2).find((a) => !a.startsWith("--"));
if (!given) run(["cargo", "build", "-j", "2", "--release", "--locked", "--target", "wasm32-unknown-unknown"], { RCH_REQUIRE_REMOTE: "1", CARGO_INCREMENTAL: "0" });
const module = given ? resolve(given) : join(crate, "target/wasm32-unknown-unknown/release/fconc_motion.wasm");
const out = join(crate, "out");
mkdirSync(out, { recursive: true });
run(["wasm-bindgen", module, "--target", "web", "--no-typescript", "--out-dir", out, "--out-name", "motion"]);
const [raw, wasm] = [join(out, "motion_bg.wasm"), join(out, "motion.wasm")];
const features = ["bulk-memory", "sign-ext", "nontrapping-float-to-int", "mutable-globals", "reference-types", "multivalue"];
run(["wasm-opt", "-O3", ...features.map((f) => `--enable-${f}`), "--strip-debug", "--strip-producers", raw, "-o", wasm]);
rmSync(raw);
// What it was built from, where a snapshot made by physics/snapshot.ts says so.
const [sources, kept] = [resolve(module, "../../../../sources.json"), join(out, "sources.json")];
rmSync(kept, { force: true });
if (existsSync(sources)) copyFileSync(sources, kept);
console.log(`motion.wasm: ${(statSync(wasm).size / 1024).toFixed(0)} KB, ${(Bun.gzipSync(await Bun.file(wasm).bytes()).length / 1024).toFixed(0)} KB gzipped`);

if (!process.argv.includes("--slump")) process.exit(0);

/** The slumps to record, mm. */
const SLUMPS = [100, 150, 200];
/**
 * Plastic viscosity, Pa·s. Concretes without superplasticizer take 1.51 s on average to sink by their first 100 mm
 * (NISTIR 6094, 1998, page 42), and its equation 20, 0.025 times density times that time, makes it 89 at 2,350 kg/m3.
 */
const VISCOSITY = 89;
/** How many cells the cone is high, and pictures a second. */
const [CELLS, RATE] = [12, 30];
/** A record that ends further than this from its slump, mm, is not kept. The test in `physics/src/slump.rs` allows as much. */
const APART = 30;

const engine = await open(join(out, "motion.js"), await Bun.file(wasm).bytes());
const runs: SlumpRun[] = [];
for (const slump of SLUMPS) {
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
  console.log(`slump ${slump} mm: sank ${(sunk * 1000).toFixed(0)} mm and came to rest after ${seconds.toFixed(2)} s, in ${((performance.now() - start) / 1000).toFixed(0)} s`);
  if (Math.abs(sunk * 1000 - slump) > APART) throw Error(`The cone sank ${(sunk * 1000).toFixed(0)} mm where its yield stress says ${slump}`);
  runs.push({ slump, viscosity: VISCOSITY, side: cone.side, cell: cone.cell, rate: RATE, sunk, seconds, frames });
  cone.free();
}
const record = packSlumps(runs);
await Bun.write(join(out, "slump.bin"), record);
console.log(`slump.bin: ${(record.length / 1024).toFixed(0)} KB, ${(Bun.gzipSync(record).length / 1024).toFixed(0)} KB gzipped`);
