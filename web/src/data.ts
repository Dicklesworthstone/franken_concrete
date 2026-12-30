/**
 * What the site says about the project, read from the project itself when the site is built: the registries, the
 * fixtures, the forecast catalog and the crates. A number that changes in the repository changes here on the next
 * build.
 */
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { ABOUT } from "./about";
import { run } from "./client/wasi";
import { sum as digest } from "./sums";

export const repoRoot = resolve(import.meta.dir, "../..");
const read = (path: string) => readFileSync(join(repoRoot, path), "utf8");
const registry = (name: string) => Bun.TOML.parse(read(`registries/${name}.toml`)) as Record<string, any>;
const walk = (dir: string): string[] =>
  readdirSync(join(repoRoot, dir))
    .sort()
    .flatMap((name) => {
      const path = `${dir}/${name}`;
      if (name === "target" || name.startsWith(".")) return [];
      return statSync(join(repoRoot, path)).isDirectory() ? walk(path) : [path];
    });

/* ---------- Commands ---------- */
export interface Verb {
  name: string;
  cluster: string;
  /** What it does for you, from `about.ts`. */
  about: string;
  examples: string[];
  mistakes: string[];
}
/** What the engine in the page can do, asked of it. The registry is ahead of it until `bun run wasm` compiles it again. */
const compiled = readFileSync(join(import.meta.dir, "../engine/dist/fconc.wasm"));
const said = await run(await WebAssembly.compile(compiled), ["capabilities"], new Map([["self/fconc.wasm", compiled]]));
/** The examples too: one that the registry has gained since may use an option that this engine takes for a mistake. */
const examples = new Map<string, string[]>(JSON.parse(said.stdout).data.verbs.map((v: { name: string; examples: string[] }) => [v.name, v.examples]));
export const knows = new Set(examples.keys());
const registered: { name: string }[] = registry("verbs").verb;
const later = registered.filter((v) => !knows.has(v.name)).map((v) => v.name);
if (later.length) console.warn(`Left off the site until the engine is compiled again (bun run wasm): ${later.join(", ")}`);

export const verbs: Verb[] = registered.filter((v) => knows.has(v.name)).map((v: any) => ({
  name: v.name,
  cluster: v.cluster,
  about: ABOUT[v.name]!,
  examples: examples.get(v.name)!,
  mistakes: v.mistakes,
}));

const mute = verbs.filter((v) => !v.about).map((v) => v.name);
if (mute.length) throw Error(`Commands without a line in about.ts: ${mute.join(", ")}`);

/* ---------- Refusals ---------- */
export interface Refusal {
  code: string;
  /** Its registry name in words. */
  name: string;
  meaning: string;
  /** What to do next, and whether that is a command the project hasn't built yet. */
  fix: string;
  planned: boolean;
}
const spelled: [RegExp, string][] = [
  [/\bhos\b/, "hours of service"],
  [/\bwcm\b/, "w/cm"],
  [/\bfcr\b/, "f′cr"],
  [/\bepd\b/, "EPD"],
  [/\bnaics\b/, "NAICS"],
  [/\bco2/, "CO2 "],
];
/** `LegalLoadExceeded` as words. */
export const words = (name: string) => {
  let s = name.replace(/([a-z])([A-Z])/g, "$1 $2").replace(/([A-Z])([A-Z][a-z])/g, "$1 $2").toLowerCase();
  for (const [from, to] of spelled) s = s.replace(from, to);
  return s[0]!.toUpperCase() + s.slice(1);
};
const built = (command: string) => {
  const said = command.split(" ").slice(1);
  return verbs.some((v) => v.name.split(" ").every((w, i) => said[i] === w));
};
/** A registry meaning without its notes to the authors: an older name, the rule or the list it comes from. */
const sentence = (meaning: string) =>
  meaning
    .replace(/\s*\((?:was [A-Z]\w+(?:; B\d+)?|B\d+, kept|INV-[\w-]+)\)/g, "")
    .trim()
    // A word of its own, and not the name of a program.
    .replace(/^(?!fconc)[a-z](?=[a-z-]*[ ,])/, (c) => c.toUpperCase());
export const refusals: Refusal[] = registry("refusals")
  .refusal.filter((r: any) => r.status === "active")
  .map((r: any) => ({
    code: r.code,
    name: words(r.name),
    meaning: sentence(String(r.meaning)),
    fix: r.fix_cmd ?? r.fix_hint ?? "",
    planned: !!r.fix_cmd && !built(r.fix_cmd),
  }));

/* ---------- Fixtures ---------- */
/** An example that needs a journal on a real disk, an authority's signed answers, the whole repository or the socket of a program on the same machine. A browser tab has none of them. */
export const outside = (example: string) => /--store|--sealer-socket|--tokens|--repo/.test(example);
/** The records of the archive that the other examples read, such as a year of an airport's weather. */
const recorded = verbs.flatMap((v) => v.examples.filter((e) => !outside(e)).flatMap((e) => e.split(" ").filter((w) => w.startsWith("archive/"))));
/** The repository's worked scenarios and those records, by the path the documented commands use. Scratch files are left out. */
export const fixtures: Record<string, string> = Object.fromEntries(
  [...walk("fixtures").filter((p) => p.endsWith(".json") && !p.includes("/zz_tmp")), ...new Set(recorded)].map((p) => [p, read(p)]),
);

/* ---------- The public forecast archive ---------- */
export interface Lane {
  id: string;
  role: string;
  subject: string;
  registrations: number;
  witnessed: number;
  /** What is being forecast, and the moment after which no forecast of it counts. */
  period: string;
  cutoff: string;
  /** Forecasts by method. Each series is also forecast by a simple baseline that the method has to beat. */
  baseline: number;
  method: number;
}
export const lanes: Lane[] = JSON.parse(read("archive/forecasts/lanes.json")).lanes.map((l: any) => {
  const targets = l.versions.flatMap((v: any) => v.targets.map((t: any) => ({ ...t, plain: v.protocol.includes("null0") })));
  const sum = (key: string, of: any[] = targets) => of.reduce((n: number, t: any) => n + Number(t[key]), 0);
  // The month to look out for is the first one whose answer is still to come.
  const closed = new Set(l.settlements.filter((s: any) => s.open_pairs === "0").map((s: any) => s.target_period));
  const next = targets.filter((t: any) => !closed.has(t.target_period)).sort((a: any, b: any) => a.information_cutoff.localeCompare(b.information_cutoff))[0] ?? targets.at(-1);
  return {
    id: l.lane,
    role: l.role,
    subject: l.subject,
    registrations: sum("registrations"),
    witnessed: sum("witnessed_before_cutoff"),
    period: next?.target_period ?? "",
    cutoff: next?.information_cutoff ?? "",
    baseline: sum("registrations", targets.filter((t: any) => t.plain)),
    method: sum("registrations", targets.filter((t: any) => !t.plain)),
  };
});
export const registrations = lanes.reduce((n, l) => n + l.registrations, 0);
export const witnessed = lanes.reduce((n, l) => n + l.witnessed, 0);

/* ---------- The code ---------- */
const rust = ["crates", "xtask"].flatMap(walk).filter((p) => p.endsWith(".rs"));
const sources = rust.map(read);
export const code = {
  files: rust.length,
  lines: sources.reduce((n, s) => n + s.split("\n").length - 1, 0),
  tests: sources.reduce((n, s) => n + (s.match(/^\s*#\[test\]/gm)?.length ?? 0), 0),
  crates: new Set(rust.filter((p) => p.startsWith("crates/")).map((p) => p.split("/")[1])).size,
};

/* ---------- The engine this page runs ---------- */
export const engineDir = resolve(import.meta.dir, "../engine/dist");
export interface Engine {
  commit: string;
  date: string;
  toolchain: string;
  bytes: number;
  gzip: number;
  sha256: string;
}
export const engine: Engine = JSON.parse(readFileSync(join(engineDir, "engine.json"), "utf8"));
/** Where the build keeps a module packed for its way to a browser (`pack` in `build.ts`). */
export const packedAs = (module: Uint8Array) => join(engineDir, "packed", `${digest(module).slice(0, 10)}.br`);
/** Megabytes that a browser fetches for the engine. A build that doesn't pack it leaves that to the server's gzip. */
export const fetched = () => {
  const kept = packedAs(readFileSync(join(engineDir, "fconc.wasm")));
  return ((existsSync(kept) ? statSync(kept).size : engine.gzip) / 1e6).toFixed(1);
};
/**
 * A table that the engine has inside it too, as it was at the engine's commit. The archive may have been corrected since,
 * and a scene that works something out from the table and the engine's answer needs both to speak of the same one.
 * An engine that doesn't know the table's `command` has none inside it.
 */
export const asCompiled = (path: string, command: string) => JSON.parse(textAsCompiled(path, command));
export const textAsCompiled = (path: string, command: string): string => {
  if (!knows.has(command)) return read(path);
  const had = Bun.spawnSync(["git", "show", `${engine.commit}:${path}`], { cwd: repoRoot });
  if (!had.success) throw Error(`git can't read ${path} at the engine's commit: ${had.stderr}`);
  return had.stdout.toString();
};
export const inRepo = (path: string) => relative(repoRoot, path);
