/**
 * Builds the site's engine: the `fconc` command line, compiled to WebAssembly (WASI preview 1).
 *
 *   bun engine/build.ts [--commit <commit>] [--force]            all of it, from the last commit unless told otherwise
 *   bun engine/build.ts --sources <new folder> [--commit …]      only the folder that cargo builds in
 *   bun engine/build.ts --from <folder>                          only the module, once cargo has run in that folder
 *
 * The sources come out of one commit, so `dist/engine.json` names exactly what was built and an edit that somebody has
 * not finished never reaches the page. They go into a folder of their own, because rch sends a crate's folder whole but
 * of the repository around it only the Cargo files, and the engine reads tables from `archive/` as it compiles.
 *
 * `fconc` hashes its own executable so that every reply names the build that produced it, and std cannot find the
 * running executable on this target. The page therefore mounts the module's own bytes at /self/fconc.wasm and the copy
 * reads them from there. Thirteen megabytes take it some 30 ms, on a phone several times as long, so the page hands the
 * digest of the first reply back to it at /self/blake3 for the ones after it. The build stops unless the place that is
 * changed occurs exactly once, so any other change to the CLI passes through untouched.
 */
import { cpSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, normalize, relative, resolve } from "node:path";

const here = import.meta.dir;
const repo = resolve(here, "../..");
const dist = join(here, "dist");
const record = join(dist, "engine.json");
const module = join(dist, "fconc.wasm");
const triple = "wasm32-wasip1";
const option = (name: string) => {
  const at = process.argv.indexOf(name);
  return at < 0 ? undefined : (process.argv[at + 1] ?? "");
};

const FIND = "std::env::current_exe().and_then(std::fs::read) {\n        Ok(bytes) => hash_bytes(&bytes).to_hex(),\n";
const USE =
  'std::fs::read_to_string("/self/blake3").or_else(|_| std::fs::read("/self/fconc.wasm").map(|bytes| hash_bytes(&bytes).to_hex())) {\n        Ok(digest) => digest,\n';
/** The dispatch search recurses, so the module gets an 8 MiB stack. */
const CONFIG = `[target.${triple}]\nrustflags = ["-C", "link-arg=-zstack-size=8388608"]\n`;
const SHRINK = ["-Os", "--enable-bulk-memory", "--enable-sign-ext", "--enable-nontrapping-float-to-int", "--enable-mutable-globals"];
/** Any file that a source file includes as it compiles, tests and all. */
const INCLUDE = /include(?:_str|_bytes)?!\(\s*"([^"\n]+)"\s*\)/g;
/** The same through a macro of the file's own, which puts one beginning before every path of a list. */
const LISTED = /macro_rules!\s*(\w+)\s*\{[^;]*?include(?:_str|_bytes)?!\(\s*concat!\(\s*"([^"\n]+)"\s*,\s*\$\w+\s*\)\s*\)/g;

const git = (...args: string[]) => {
  const p = Bun.spawnSync(["git", "-C", repo, ...args], { stderr: "inherit" });
  if (p.exitCode !== 0) throw Error(`git ${args[0]} exited ${p.exitCode}`);
  return p.stdout;
};
const walk = (dir: string): string[] =>
  readdirSync(dir, { recursive: true, withFileTypes: true })
    .filter((e) => e.isFile())
    .map((e) => join(e.parentPath, e.name))
    .sort();

interface Sources {
  commit: string;
  date: string;
  toolchain: string;
  target: string;
  /** A digest of everything the module is compiled from. */
  inputs: string;
}

/** The paths that a source file includes through macros of its own. */
function listed(from: string, source: string): string[] {
  const paths = [...source.matchAll(LISTED)].flatMap(([, name, start]) =>
    [...source.matchAll(new RegExp(`\\b${name}!\\s*[[({]([^\\])}]*)`, "g"))].flatMap(([, list]) => [...list!.matchAll(/"([^"\n]+)"/g)].map((m) => start! + m[1]!)),
  );
  if (!paths.length) throw Error(`${from} includes files through concat! in a way this script doesn't read`);
  return paths;
}

/** What the engine is compiled from at a commit: each file's path and git's name for its content. */
function taken(commit: string): Map<string, string> {
  const all = new Map(
    git("ls-tree", "-r", "-z", commit)
      .toString()
      .split("\0")
      .filter(Boolean)
      .map((line) => [line.slice(line.indexOf("\t") + 1), line.split(/[ \t]/)[2]!] as const),
  );
  type Manifest = { dependencies?: Record<string, { path?: string }> };
  const crates = Object.values((Bun.TOML.parse(readFileSync(join(here, "Cargo.toml"), "utf8")) as Manifest).dependencies ?? {})
    .map((d) => d.path ?? "")
    .filter((p) => p.startsWith("../../"))
    .map((p) => p.slice("../../".length));
  // A crate that the command line has come to need since must be named in engine/Cargo.toml as well.
  const cli = Bun.TOML.parse(git("show", `${commit}:crates/fconc-cli/Cargo.toml`).toString()) as Manifest;
  for (const name of Object.keys(cli.dependencies ?? {})) if (name !== "fconc-runtime" && !crates.includes(`crates/${name}`)) throw Error(`crates/fconc-cli needs ${name}, which engine/Cargo.toml does not name`);
  const take = new Set(["Cargo.toml", "LICENSE", "rust-toolchain.toml"]);
  for (const path of all.keys()) if (path.startsWith("crates/fconc-cli/src/") || crates.some((c) => path === `${c}/Cargo.toml` || path === `${c}/build.rs` || path.startsWith(`${c}/src/`))) take.add(path);
  const rust = [...take].filter((p) => p.endsWith(".rs"));
  for (const line of git("grep", "-z", "--full-name", "-E", "include(_str|_bytes)?!\\(", commit, "--", ...rust.map((f) => `:(literal)${f}`)).toString().split("\n")) {
    const [where, text] = line.split("\0");
    if (!where || !text) continue;
    const from = where.slice(commit.length + 1);
    if (/!\(\s*$/.test(text)) throw Error(`${from} has an include that goes on in the next line, which this script doesn't read`);
    const paths = [...text.matchAll(INCLUDE)].map((m) => m[1]!);
    if (/!\(\s*concat!/.test(text)) paths.push(...listed(from, git("show", `${commit}:${from}`).toString()));
    for (const path of paths) {
      const file = normalize(join(dirname(from), path));
      if (!all.has(file)) throw Error(`${from} includes ${file}, which commit ${commit.slice(0, 7)} does not have`);
      take.add(file);
    }
  }
  return new Map([...take].sort().map((p) => [p, all.get(p) ?? ""]));
}

function describe(asked: string): { sources: Sources; files: Map<string, string> } {
  const commit = git("rev-parse", "--verify", `${asked}^{commit}`).toString().trim();
  const files = taken(commit);
  const hash = new Bun.CryptoHasher("sha256");
  for (const [path, content] of files) hash.update(`${path}\0${content}\0`);
  for (const path of [join(here, "Cargo.toml"), join(here, "Cargo.lock"), ...walk(join(here, "runtime"))]) hash.update(`${relative(here, path)}\0`).update(readFileSync(path)).update("\0");
  hash.update(JSON.stringify([FIND, USE, CONFIG, SHRINK]));
  const toolchain = /^channel\s*=\s*"(.+)"/m.exec(git("show", `${commit}:rust-toolchain.toml`).toString())![1]!;
  return { sources: { commit, date: git("log", "-1", "--format=%cs", commit).toString().trim(), toolchain, target: triple, inputs: hash.digest("hex") }, files };
}

/** Lays out the folder: this crate on top, and what it needs of the repository in `repo/`, as it was at the commit. */
function layOut(folder: string, { sources, files }: ReturnType<typeof describe>) {
  const [inside, own] = [join(folder, "repo"), "repo/web/engine"];
  mkdirSync(inside, { recursive: true });
  const tar = git("archive", "--format=tar", sources.commit, "--", ...[...files.keys()].map((f) => `:(literal)${f}`));
  const p = Bun.spawnSync(["tar", "-x", "-C", inside], { stdin: tar, stderr: "inherit" });
  if (p.exitCode !== 0) throw Error(`tar exited ${p.exitCode}`);
  // The command line's own source lies as deep here as it did there, so the paths of its tables still lead to them.
  mkdirSync(join(folder, own), { recursive: true });
  renameSync(join(inside, "crates/fconc-cli/src"), join(folder, own, "gen"));
  cpSync(join(here, "runtime"), join(folder, own, "runtime"), { recursive: true });
  const app = join(folder, own, "gen/app.rs");
  const source = readFileSync(app, "utf8");
  const hits = source.split(FIND).length - 1;
  if (hits !== 1) throw Error(`app.rs has ${hits} occurrences of ${FIND}; the browser build expects exactly 1`);
  writeFileSync(app, source.replace(FIND, USE));

  const swap = (text: string, from: string, to: string) => {
    if (!text.includes(from)) throw Error(`engine/Cargo.toml has no ${from}`);
    return text.replaceAll(from, to);
  };
  let manifest = readFileSync(join(here, "Cargo.toml"), "utf8");
  for (const [from, to] of [['"../../', '"repo/'], ['"gen/', `"${own}/gen/`], ['path = "runtime"', `path = "${own}/runtime"`], ["\n[workspace]\n", '\n[workspace]\nexclude = ["repo"]\n']] as const) manifest = swap(manifest, from, to);
  writeFileSync(join(folder, "Cargo.toml"), manifest);
  cpSync(join(here, "Cargo.lock"), join(folder, "Cargo.lock"));
  writeFileSync(join(folder, "rust-toolchain.toml"), `[toolchain]\nchannel = "${sources.toolchain}"\nprofile = "minimal"\ntargets = ["${triple}"]\n`);
  mkdirSync(join(folder, ".cargo"));
  writeFileSync(join(folder, ".cargo/config.toml"), CONFIG);
  writeFileSync(join(folder, "sources.json"), `${JSON.stringify(sources, null, 2)}\n`);
  console.log(`engine: ${files.size} files of ${sources.commit.slice(0, 12)} in ${folder}`);
}

const sh = (cmd: string[], cwd: string, env: Record<string, string> = {}) => {
  const p = Bun.spawnSync(cmd, { cwd, env: { ...process.env, ...env }, stdout: "inherit", stderr: "inherit" });
  if (p.exitCode !== 0) throw Error(`${cmd.join(" ")} exited ${p.exitCode}`);
};

/** Shrinks what cargo built in `folder` and puts it in `dist/` with a note of where it came from. */
function bringHome(folder: string) {
  const sources = JSON.parse(readFileSync(join(folder, "sources.json"), "utf8")) as Sources;
  const built = join(folder, "target", triple, "release/fconc.wasm");
  mkdirSync(dist, { recursive: true });
  sh(["wasm-opt", ...SHRINK, built, "-o", module], folder);
  const bytes = readFileSync(module);
  const facts = { ...sources, bytes: bytes.length, gzip: Bun.gzipSync(bytes).length, sha256: new Bun.CryptoHasher("sha256").update(bytes).digest("hex") };
  writeFileSync(record, `${JSON.stringify(facts, null, 2)}\n`);
  console.log(`engine: ${(facts.bytes / 1e6).toFixed(2)} MB, ${(facts.gzip / 1e6).toFixed(2)} MB gzipped, from ${facts.commit.slice(0, 12)}`);
}

const from = option("--from");
if (from !== undefined) {
  bringHome(resolve(from));
  process.exit(0);
}
const wanted = describe(option("--commit") ?? "HEAD");
const apart = option("--sources");
if (apart !== undefined) {
  const folder = resolve(apart);
  if (!apart || existsSync(folder)) throw Error(apart ? `${folder} is already there` : "--sources needs the name of a new folder");
  layOut(folder, wanted);
  process.exit(0);
}
if (existsSync(record) && existsSync(module) && !process.argv.includes("--force")) {
  const last = JSON.parse(readFileSync(record, "utf8"));
  if (last.inputs === wanted.sources.inputs) {
    console.log(`engine: up to date (${last.sha256.slice(0, 12)}, from ${last.commit.slice(0, 12)}); --force rebuilds it`);
    process.exit(0);
  }
}
const folder = mkdtempSync(join(tmpdir(), "fconc-engine-"));
layOut(folder, wanted);
sh(["cargo", "build", "-j", "1", "--release", "--locked", "--target", triple], folder, { RCH_REQUIRE_REMOTE: "1", CARGO_INCREMENTAL: "0" });
bringHome(folder);
