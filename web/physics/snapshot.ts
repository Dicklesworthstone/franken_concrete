/**
 * Copies this crate, and the FrankenSim and asupersync packages it is built from, into a new folder that builds on its own.
 *
 *   bun physics/snapshot.ts <new folder> [FrankenSim commit] [asupersync commit]
 *
 * Two reasons to build from such a folder:
 *  - rch sends a build machine the packages a crate depends on, but of the repository around them only the Cargo files.
 *    FrankenSim's fs-matdb and fs-material read tables from `data/matdb` as they compile. Those would then be whatever an
 *    earlier build left on that machine, or missing. rch sends a crate's own folder whole, so here they travel with it.
 *  - The browser module and its tests are two jobs, hours apart, and FrankenSim changes in between. Both have to be built
 *    from the same files for the tests to say anything about the module.
 *
 * The packages come out of git, by default from the last commit, so `sources.json` can name exactly what was built.
 */
import { createHash } from "node:crypto";
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";

const crate = import.meta.dir;
const projects = resolve(crate, "../../..");
const [folder, simCommit = "HEAD", supCommit = "HEAD"] = process.argv.slice(2);
if (!folder) throw Error("usage: bun physics/snapshot.ts <new folder> [FrankenSim commit] [asupersync commit]");
const to = resolve(folder);
const vendor = join(to, "vendor");
if (existsSync(to)) throw Error(`${to} is already there`);

type Manifest = Record<string, any>;
const toml = (text: string) => Bun.TOML.parse(text) as Manifest;
const sha = (bytes: Buffer | string) => createHash("sha256").update(bytes).digest("hex");
const git = (repo: string, ...args: string[]) => {
  const p = Bun.spawnSync(["git", "-C", join(projects, repo), ...args], { stderr: "inherit" });
  if (p.exitCode !== 0) throw Error(`git ${args[0]} in ${repo} exited ${p.exitCode}`);
  return p.stdout;
};
/** Takes files out of a commit, in parts: a command line has a limit. */
const extract = (repo: string, commit: string, files: string[]) => {
  mkdirSync(join(vendor, repo), { recursive: true });
  for (let i = 0; i < files.length; i += 1000) {
    const tar = git(repo, "archive", "--format=tar", commit, "--", ...files.slice(i, i + 1000).map((f) => `:(literal)${f}`));
    const p = Bun.spawnSync(["tar", "-x", "-C", join(vendor, repo)], { stdin: tar, stderr: "inherit" });
    if (p.exitCode !== 0) throw Error(`tar exited ${p.exitCode}`);
  }
};

/** The packages in Cargo.lock that come from a folder, not from crates.io. */
const needed = new Set(
  (toml(readFileSync(join(crate, "Cargo.lock"), "utf8")).package as Manifest[]).filter((p) => !p.source && p.name !== "fconc-motion").map((p) => p.name as string),
);
/** Folders of a package that no compiler reads, apart from files that an `include!` names. Those are fetched further down. */
const IDLE = /^(\.[^/]*|artifacts|docs|fuzz|scripts|skills|proofs)\//;
/** Tests, benches and examples: cargo wants the files its manifest names, but not what they read. */
const TARGETS = /^(tests|benches|examples)\//;

const sources: Record<string, unknown> = {};
const commits = new Map<string, { commit: string; files: string[] }>();
// The build script of fs-la puts `constellation.lock` into the fingerprint of its kernels and stops without it.
for (const [repo, asked, whole] of [["frankensim", simCommit, ["data/matdb/", "constellation.lock"]], ["asupersync", supCommit, []]] as [string, string, string[]][]) {
  const commit = git(repo, "rev-parse", "--verify", `${asked}^{commit}`).toString().trim();
  const files = git(repo, "ls-tree", "-r", "--name-only", commit).toString().trim().split("\n");
  const roots = new Set<string>();
  for (const f of files) {
    if (!/^([^/]+\/){0,2}Cargo\.toml$/.test(f)) continue;
    const name = toml(git(repo, "show", `${commit}:${f}`).toString()).package?.name;
    if (needed.delete(name)) roots.add(f.slice(0, -"Cargo.toml".length));
  }
  const others = [...roots].filter(Boolean);
  const take = files.filter((f) => {
    if (["Cargo.toml", "Cargo.lock", "rust-toolchain.toml"].includes(f) || f.startsWith(".cargo/") || whole.some((w) => f.startsWith(w))) return true;
    const root = others.find((r) => f.startsWith(r)) ?? (roots.has("") ? "" : undefined);
    if (root === undefined) return false;
    const inside = f.slice(root.length);
    return !IDLE.test(inside) && (!TARGETS.test(inside) || inside.endsWith(".rs"));
  });
  extract(repo, commit, take);
  commits.set(repo, { commit, files });
  sources[repo] = { commit, date: git(repo, "show", "-s", "--format=%cI", commit).toString().trim(), packages: roots.size };
  console.log(`${repo} ${commit.slice(0, 10)}: ${roots.size} packages, ${take.length} files`);
}
if (needed.size) throw Error(`not found in either repository: ${[...needed].join(", ")}`);

// The trees' bending modes. Until FrankenSim commits this file, it is taken from the working copy.
const column = "crates/fs-modal/src/standing_column.rs";
const copy = join(vendor, "frankensim", column);
if (!existsSync(copy)) {
  const text = readFileSync(join(projects, "frankensim", column));
  writeFileSync(copy, text);
  const lib = join(dirname(copy), "lib.rs");
  writeFileSync(lib, `${readFileSync(lib, "utf8")}\n/// Bending modes of a tapered column standing under its own weight.\npub mod standing_column;\n`);
  sources.uncommitted = { [column]: sha(text) };
  console.log(`${column} is not in that commit: taken from the working copy`);
}

// Files from elsewhere that a package includes as it compiles. The private keys are for asupersync's own tests, and rch does not send them.
const INCLUDE = /^[^/\n]*include(?:_str|_bytes)?!\(\s*(concat!\(\s*env!\("CARGO_MANIFEST_DIR"\)\s*,\s*)?"([^"\n]+)"/gm;
const absent = () => {
  const found = new Set<string>();
  for (const e of readdirSync(vendor, { recursive: true, withFileTypes: true })) {
    if (!e.isFile() || !e.name.endsWith(".rs") || /\/(tests|benches|examples)(\/|$)/.test(e.parentPath)) continue;
    for (const [, inPackage, path] of readFileSync(join(e.parentPath, e.name), "utf8").matchAll(INCLUDE)) {
      let base = e.parentPath;
      if (inPackage) while (!existsSync(join(base, "Cargo.toml"))) base = dirname(base);
      if (!path.endsWith(".key") && !existsSync(join(base, path))) found.add(relative(vendor, join(base, path)));
    }
  }
  return [...found];
};
const more = absent();
for (const [repo, { commit, files }] of commits) extract(repo, commit, files.filter((f) => more.includes(`${repo}/${f}`)));
const lost = absent();
console.log(`${more.length - lost.length} more files that the code includes`);
if (lost.length) throw Error(`the code includes files that these commits do not have:\n  ${lost.join("\n  ")}`);

// The packages also name some that are not here: for their own tests, or for features that nobody turns on. Cargo passes
// those over. rch follows every path in every manifest and refuses the job over one that leads nowhere, so they go.
const manifests = () => readdirSync(vendor, { recursive: true, withFileTypes: true }).filter((e) => e.isFile() && e.name === "Cargo.toml").map((e) => join(e.parentPath, e.name));
/** The dependencies in a manifest whose folder is missing, each with the table it is in. */
const astray = (file: string, m: Manifest) =>
  [m, ...(Object.values(m.target ?? {}) as Manifest[])]
    .flatMap((t) => [t.dependencies, t["dev-dependencies"], t["build-dependencies"]] as (Manifest | undefined)[])
    .flatMap((t) => Object.entries(t ?? {}).filter(([, d]) => d.path && !existsSync(join(dirname(file), d.path, "Cargo.toml"))).map(([name]) => ({ t: t!, name })));
let dropped = 0;
for (const file of manifests()) {
  const before = readFileSync(file, "utf8");
  const should = toml(before);
  const names = astray(file, should).map(({ t, name }) => (delete t[name], name));
  if (!names.length) continue;
  /** Whether an entry of a feature turns on one of them. */
  const idle = (entry: string) => names.some((n) => entry === n || entry === `dep:${n}` || entry.startsWith(`${n}/`) || entry.startsWith(`${n}?/`));
  for (const [feature, list] of Object.entries((should.features ?? {}) as Record<string, string[]>)) should.features[feature] = list.filter((e) => !idle(e));
  let table = "";
  const text = before
    .split("\n")
    .filter((line) => {
      table = /^\[+[^\]]+\]+/.exec(line)?.[0] ?? table;
      return !(table.endsWith("dependencies]") && names.includes(/^([\w-]+)\s*=/.exec(line)?.[1] ?? ""));
    })
    .map((line) => {
      table = /^\[+[^\]]+\]+/.exec(line)?.[0] ?? table;
      return table === "[features]" && !line.trimStart().startsWith("#") ? line.replace(/"([^"]+)"(\s*,)?/g, (all, entry: string) => (idle(entry) ? "" : all)) : line;
    })
    .join("\n");
  // The new text has to say what the old one said without those entries, and nothing else.
  if (!Bun.deepEquals(toml(text), should)) throw Error(`${file}: could not take out ${names.join(", ")} and leave the rest as it was`);
  writeFileSync(file, text);
  dropped += names.length;
}
const nowhere = manifests().filter((f) => astray(f, toml(readFileSync(f, "utf8"))).length);
if (nowhere.length) throw Error(`paths that lead nowhere in ${nowhere.join(", ")}`);
console.log(`${dropped} dependencies left out that this build has no use for`);

// This crate, with its paths pointing inside the folder. Cargo takes every package it depends on there for a member of
// its workspace, unless told that they belong to workspaces of their own.
const manifest = readFileSync(join(crate, "Cargo.toml"), "utf8");
if (manifest.split("\n[workspace]\n").length !== 2) throw Error("Cargo.toml should have one bare [workspace]");
writeFileSync(join(to, "Cargo.toml"), manifest.replaceAll('path = "../../../', 'path = "vendor/').replace("\n[workspace]\n", '\n[workspace]\nexclude = ["vendor"]\n'));
// `.cargo/config.toml` holds the name under which fs-la files a build from outside the workspace of FrankenSim.
const config = ".cargo/config.toml";
for (const f of ["Cargo.lock", "rust-toolchain.toml", config, "src"]) cpSync(join(crate, f), join(to, f), { recursive: true });
const own = readdirSync(join(crate, "src"), { recursive: true, withFileTypes: true }).filter((e) => e.isFile()).map((e) => join(e.parentPath, e.name)).sort();
sources["fconc-motion"] = Object.fromEntries([join(crate, "Cargo.toml"), join(crate, "Cargo.lock"), join(crate, config), ...own].map((f) => [relative(crate, f), sha(readFileSync(f))]));
writeFileSync(join(to, "sources.json"), `${JSON.stringify(sources, null, 2)}\n`);
console.log(`ready: ${to}`);
