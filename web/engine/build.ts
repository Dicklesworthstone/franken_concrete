/**
 * Builds the site's engine: the `fconc` command line, compiled to WebAssembly (WASI preview 1).
 *
 *   bun engine/build.ts [--force]
 *
 * The source is crates/fconc-cli/src, copied to gen/ with one substitution. `fconc` hashes its own executable so
 * that every reply names the build that produced it, and std cannot find the running executable on this target.
 * The page therefore mounts the module's own bytes at /self/fconc.wasm and the copy reads them from there. The
 * build stops unless that expression occurs exactly once, so any other change to the CLI passes through untouched.
 *
 * A build takes a few minutes, so it is skipped when nothing the module is compiled from has changed.
 */
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, relative, resolve } from "node:path";

const here = import.meta.dir;
const repo = resolve(here, "../..");
const gen = join(here, "gen");
const dist = join(here, "dist");
const target = join(here, "target");
const record = join(dist, "engine.json");
const module = join(dist, "fconc.wasm");
const triple = "wasm32-wasip1";

const FIND = "std::env::current_exe().and_then(std::fs::read)";
const USE = 'std::fs::read("/self/fconc.wasm")';

/** A digest of everything the module is compiled from. */
function inputs() {
  const hash = new Bun.CryptoHasher("sha256");
  const add = (path: string) => {
    if (statSync(path).isDirectory()) {
      for (const name of readdirSync(path).sort()) if (name !== "target" && !name.startsWith(".")) add(join(path, name));
    } else {
      hash.update(`${relative(repo, path)}\0`).update(readFileSync(path)).update("\0");
    }
  };
  for (const crate of ["fconc-cli", "fconc-core", "fconc-ledger", "fconc-wire", "fconc-world"]) add(join(repo, "crates", crate));
  for (const path of ["archive/forecasts/lanes.json", "archive/twin/plants.json", "archive/twin/terminals.json", "archive/twin/ash.json", "registries/verbs.toml", "registries/refusals.toml", "rust-toolchain.toml"]) add(join(repo, path));
  for (const path of ["Cargo.toml", "build.ts", "runtime"]) add(join(here, path));
  return hash.digest("hex");
}
const digest = inputs();
if (existsSync(record) && existsSync(module) && !process.argv.includes("--force")) {
  const last = JSON.parse(readFileSync(record, "utf8"));
  if (last.inputs === digest) {
    console.log(`engine: up to date (${last.sha256.slice(0, 12)}, from ${last.commit.slice(0, 12)}); --force rebuilds it`);
    process.exit(0);
  }
}

rmSync(gen, { recursive: true, force: true });
cpSync(join(repo, "crates/fconc-cli/src"), gen, { recursive: true });
const app = join(gen, "app.rs");
const source = readFileSync(app, "utf8");
const hits = source.split(FIND).length - 1;
if (hits !== 1) throw Error(`app.rs has ${hits} occurrences of ${FIND}; the browser build expects exactly 1`);
writeFileSync(app, source.replace(FIND, USE));

const toolchain = /^channel\s*=\s*"(.+)"/m.exec(readFileSync(join(repo, "rust-toolchain.toml"), "utf8"))![1]!;
async function sh(cmd: string[], cwd: string, env: Record<string, string> = {}) {
  const code = await Bun.spawn(cmd, { cwd, env: { ...process.env, ...env }, stdout: "inherit", stderr: "inherit" }).exited;
  if (code !== 0) throw Error(`${cmd.join(" ")} exited ${code}`);
}
const installed = Bun.spawnSync(["rustup", "target", "list", "--installed", "--toolchain", toolchain]).stdout.toString();
if (!installed.split("\n").includes(triple)) await sh(["rustup", "target", "add", triple, "--toolchain", toolchain], here);

// The dispatch search recurses, so the module gets an 8 MiB stack. The wasm target is installed on this machine and
// not on the rch workers; from a directory outside its project roots, rch runs the build on its local lane.
const build = ["cargo", "build", "--manifest-path", join(here, "Cargo.toml"), "--target-dir", target, "--release", "--target", triple, "-j", "4"];
await sh(Bun.which("rch") ? ["rch", "exec", "--", ...build] : build, tmpdir(), {
  RUSTUP_TOOLCHAIN: toolchain,
  CARGO_TARGET_WASM32_WASIP1_RUSTFLAGS: "-C link-arg=-zstack-size=8388608",
});

mkdirSync(dist, { recursive: true });
const built = join(target, triple, "release/fconc.wasm");
if (Bun.which("wasm-opt")) {
  await sh(
    ["wasm-opt", "-Os", "--enable-bulk-memory", "--enable-sign-ext", "--enable-nontrapping-float-to-int", "--enable-mutable-globals", built, "-o", module],
    here,
  );
} else {
  cpSync(built, module);
}
const git = (...args: string[]) => Bun.spawnSync(["git", "-C", repo, ...args]).stdout.toString().trim();
const bytes = readFileSync(module);
const facts = {
  commit: git("rev-parse", "HEAD"),
  date: git("log", "-1", "--format=%cs"),
  toolchain,
  target: triple,
  bytes: bytes.length,
  gzip: Bun.gzipSync(bytes).length,
  inputs: digest,
  sha256: new Bun.CryptoHasher("sha256").update(bytes).digest("hex"),
};
writeFileSync(record, `${JSON.stringify(facts, null, 2)}\n`);
console.log(`engine: ${(facts.bytes / 1e6).toFixed(2)} MB, ${(facts.gzip / 1e6).toFixed(2)} MB gzipped, from ${facts.commit.slice(0, 12)}`);
