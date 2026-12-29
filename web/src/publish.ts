/**
 * Publishes `out/` to franken-concrete.com without a moment in which a page misses one of its scripts.
 *
 *   bun src/publish.ts          publish what `bun run build` made
 *   bun src/publish.ts --dry    only say what would go up
 *   OUT_DIR=<folder> bun src/publish.ts   a build that was made and tested somewhere else
 *
 * Two things go wrong with a plain `wrangler deploy`. Cloudflare drops every file that a new version doesn't have, and a
 * page fetches most of its scripts while its reader scrolls, so a page that was open loses each figure its reader had not
 * reached yet. And its servers don't switch at the same instant, so a new page can ask one that is still on the old
 * version for a script it has never heard of.
 *
 * So the scripts of the last seven days stay online, and a release has two steps: first the pages of the last release
 * with the new scripts beside them, then, once those answer everywhere, the new pages. The files' names carry a hash of
 * what is in them, so versions never get in each other's way.
 */
import { cpSync, existsSync, mkdirSync, readdirSync, renameSync, rmSync, statSync, utimesSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { inside, kept as built, unsound } from "./sums";

const SITE = "https://franken-concrete.com/";
const DAYS = 7;
/** The folders whose files are named by what is in them. Such a file may lie in a folder that has the name instead, as a map's tiles do. */
const HASHED = ["a", "engine"];
/** How many times in a row every new file has to answer, and for how long to ask at most, seconds. */
const ROUNDS = 4;
const PATIENCE = 180;

const root = resolve(import.meta.dir, "..");
const out = resolve(root, process.env.OUT_DIR ?? "out");
// Not in git. `files` is what earlier releases put online, dated by the last release that had it, `pages` everything
// else of the last release, `step` the first step's site and `whole` the second's. The build itself is only read, so a
// second try after a break still knows which files are its own.
const shipped = join(root, ".shipped");
const [store, pages, step, whole] = ["files", "pages", "step", "whole"].map((d) => join(shipped, d)) as [string, string, string, string];

if (!existsSync(join(out, "index.html"))) throw Error("Nothing is built. Run `bun run build` first.");
const sums = built(out);
/** Stops before anything goes up that isn't what the build wrote. With `more`, files of earlier releases may stand beside it. */
const sound = (folder: string, more = false) => {
  const wrong = unsound(folder, sums, more);
  if (wrong.length) throw Error(`${wrong.length} files in ${folder} are not as they were built:\n  ${wrong.join("\n  ")}`);
};
sound(out);
const files = (folder: string) => HASHED.flatMap((d) => (existsSync(join(folder, d)) ? inside(join(folder, d)).map((f) => `${d}/${f}`) : []));
const own = files(out);
const known = new Set(files(store));
for (const f of own) if (known.has(f) && statSync(join(store, f)).size !== statSync(join(out, f)).size) throw Error(`${f} changed and kept its name.`);

const now = Date.now();
const mine = new Set(own);
const kept: string[] = [];
for (const f of known) {
  if (mine.has(f)) continue;
  if (now - statSync(join(store, f)).mtimeMs > DAYS * 86_400_000) rmSync(join(store, f));
  else kept.push(f);
}
const fresh = own.filter((f) => !known.has(f));
console.log(`${own.length} scripts and pictures belong to this version, ${fresh.length} of them new. ${kept.length} stay for pages opened in the last ${DAYS} days.`);
if (process.argv.includes("--dry")) process.exit();

const deploy = (folder: string) => {
  const { exitCode } = Bun.spawnSync(["wrangler", "deploy", "--assets", folder], { cwd: root, stdio: ["ignore", "inherit", "inherit"] });
  if (exitCode) process.exit(exitCode);
};
rmSync(whole, { recursive: true, force: true });
cpSync(out, whole, { recursive: true });
for (const f of kept) cpSync(join(store, f), join(whole, f));
sound(whole, true);

if (fresh.length && existsSync(pages)) {
  rmSync(step, { recursive: true, force: true });
  cpSync(pages, step, { recursive: true });
  for (const d of HASHED) cpSync(join(whole, d), join(step, d), { recursive: true });
  deploy(step);
  for (let round = 0; round < ROUNDS; ) {
    const missing = (await Promise.all(fresh.map((f) => fetch(SITE + f, { method: "HEAD" }).then((r) => !r.ok, () => true)))).filter(Boolean).length;
    round = missing ? 0 : round + 1;
    if (missing && Date.now() - now > PATIENCE * 1000) throw Error(`${missing} new files still don't answer. The old pages stay up. Run this again.`);
    await Bun.sleep(2500);
  }
  rmSync(step, { recursive: true, force: true });
  console.log("Every new script answers. Now the pages.");
}
// Noted before the pages go up. If this is cut off right after, the next release still knows which scripts are in use.
for (const f of own) {
  const to = join(store, f);
  mkdirSync(dirname(to), { recursive: true });
  cpSync(join(out, f), to);
  utimesSync(to, new Date(now), new Date(now));
}
const next = join(shipped, "next");
rmSync(next, { recursive: true, force: true });
mkdirSync(next, { recursive: true });
for (const f of readdirSync(out)) if (!HASHED.includes(f)) cpSync(join(out, f), join(next, f), { recursive: true });
deploy(whole);
rmSync(pages, { recursive: true, force: true });
renameSync(next, pages);
rmSync(whole, { recursive: true, force: true });
