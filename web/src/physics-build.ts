/**
 * Builds the physics behind the site's machines: `physics/`, compiled for the browser, given its JavaScript door by
 * wasm-bindgen and shrunk with wasm-opt, into `physics/out/motion.js` and `motion.wasm`.
 *
 * The slump test runs slower than the clock, so with `--slump` it is run here, by that same module, and kept in
 * `physics/out/slump.bin` for the page to play back. That takes ten minutes: each record has a thread of its own.
 *
 *   bun run physics                           # needs a FrankenSim checkout beside this repository
 *   bun src/physics-build.ts <file>           # from a module that cargo has already built
 *   bun src/physics-build.ts --column <file>  # the bridge column's solver, from the module that `physics/column` built
 */
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import { packSlumps, type SlumpRun } from "./client/physics";

const crate = resolve(import.meta.dir, "../physics");
const run = (cmd: string[], env: Record<string, string> = {}) => {
  const p = Bun.spawnSync(cmd, { cwd: crate, stdout: "inherit", stderr: "inherit", env: { ...process.env, ...env } });
  if (p.exitCode !== 0) throw Error(`${cmd[0]} exited ${p.exitCode}`);
};

const out = join(crate, "out");
/** Gives a module its JavaScript door and shrinks it: `<name>.js` and `<name>.wasm`. */
function pack(module: string, name: string) {
  mkdirSync(out, { recursive: true });
  run(["wasm-bindgen", module, "--target", "web", "--no-typescript", "--out-dir", out, "--out-name", name]);
  const [raw, wasm] = [join(out, `${name}_bg.wasm`), join(out, `${name}.wasm`)];
  const features = ["bulk-memory", "sign-ext", "nontrapping-float-to-int", "mutable-globals", "reference-types", "multivalue"];
  run(["wasm-opt", "-O3", ...features.map((f) => `--enable-${f}`), "--strip-debug", "--strip-producers", raw, "-o", wasm]);
  rmSync(raw);
  console.log(`${name}.wasm: ${(statSync(wasm).size / 1024).toFixed(0)} KB, ${(Bun.gzipSync(readFileSync(wasm)).length / 1024).toFixed(0)} KB gzipped`);
}

const given = process.argv.slice(2).find((a) => !a.startsWith("--"));
if (process.argv.includes("--column")) {
  if (!given) throw Error("Name the module that cargo built from physics/column");
  pack(resolve(given), "column");
  process.exit(0);
}
if (!given) run(["cargo", "build", "-j", "2", "--release", "--locked", "--target", "wasm32-unknown-unknown"], { RCH_REQUIRE_REMOTE: "1", CARGO_INCREMENTAL: "0" });
const module = given ? resolve(given) : join(crate, "target/wasm32-unknown-unknown/release/fconc_motion.wasm");
pack(module, "motion");
// What it was built from, where a snapshot made by physics/snapshot.ts says so.
const [sources, kept] = [resolve(module, "../../../../sources.json"), join(out, "sources.json")];
rmSync(kept, { force: true });
if (existsSync(sources)) copyFileSync(sources, kept);

if (!process.argv.includes("--slump")) process.exit(0);

/** The slumps to record, mm. */
const SLUMPS = [100, 150, 200];
const runs = await Promise.all(
  SLUMPS.map(
    (slump) =>
      new Promise<SlumpRun>((done, failed) => {
        const thread = new Worker(new URL("./physics-slump.ts", import.meta.url).href);
        thread.onerror = (e) => failed(Error(`The slump of ${slump} mm: ${e.message}`));
        thread.onmessage = (e: MessageEvent<{ run: SlumpRun; said: string } | { failed: string }>) => {
          thread.terminate();
          if ("failed" in e.data) return failed(Error(e.data.failed));
          console.log(e.data.said);
          done(e.data.run);
        };
        thread.postMessage({ slump, out });
      }),
  ),
);
const record = packSlumps(runs);
await Bun.write(join(out, "slump.bin"), record);
console.log(`slump.bin: ${(record.length / 1024).toFixed(0)} KB, ${(Bun.gzipSync(record).length / 1024).toFixed(0)} KB gzipped`);
