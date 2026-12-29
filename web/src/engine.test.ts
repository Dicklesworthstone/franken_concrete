/**
 * Runs the browser engine the way the page does, over the repository's own fixtures: every example command that this
 * engine documents, which are all that the site shows, then the worked results the README and the site state in words.
 */
import { expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { highlights } from "./client/highlights";
import { run } from "./client/wasi";
import { fixtures, outside, verbs } from "./data";

const dist = resolve(import.meta.dir, "../engine/dist");
const wasm = readFileSync(join(dist, "fconc.wasm"));
const module = await WebAssembly.compile(wasm);
const files = new Map<string, Uint8Array>([["self/fconc.wasm", wasm]]);
for (const [path, text] of Object.entries(fixtures)) files.set(path, new TextEncoder().encode(text));

async function fconc(line: string, extra: Record<string, unknown> = {}) {
  const all = new Map(files);
  for (const [path, value] of Object.entries(extra)) all.set(path, new TextEncoder().encode(typeof value === "string" ? value : JSON.stringify(value)));
  const args = [...line.matchAll(/'([^']*)'|(\S+)/g)].map((m) => m[1] ?? m[2]!);
  const r = await run(module, args, all);
  return { ...r, json: JSON.parse(r.stdout) };
}

const examples = verbs.flatMap((v) => v.examples.map((e) => [v.name, e] as const));

test("every verb has an example, and every example file exists", () => {
  expect(verbs.length).toBeGreaterThanOrEqual(46);
  for (const v of verbs) expect(v.examples.length, v.name).toBeGreaterThan(0);
  for (const [, e] of examples) for (const [, path] of e.matchAll(/--(?:input|recipe|file|loads|billing|artifact) (\S+)/g)) if (path!.startsWith("fixtures/")) expect(existsSync(resolve(import.meta.dir, "../..", path!)), e).toBe(true);
});

test.each([...new Set(verbs.map((v) => v.cluster))])("every documented example of %s runs in the browser build", async (group) => {
  const bad: string[] = [];
  for (const line of verbs.filter((v) => v.cluster === group).flatMap((v) => v.examples)) {
    if (outside(line)) continue;
    const r = await fconc(line.replace(/^fconc\s*/, ""));
    // 0 is an answer, 3 a refusal, 4 a degraded answer. 2 is a usage error, 5 a failed read, 8 a failed check.
    if (![0, 3, 4].includes(r.exit)) bad.push(`${line} -> ${r.exit} ${r.stdout.slice(0, 300)}`);
    // The terminal shows the answer in words first, so there have to be some.
    if (!r.json.data) continue;
    const words = highlights(r.json.data).replace(/<[^>]+>/g, " ").replace(/\s+/g, " ").trim();
    if (words.length < 40 || /undefined|NaN|\[object|reads best as JSON/.test(words)) bad.push(`${line} reads “${words.slice(0, 200)}”`);
  }
  expect(bad).toEqual([]);
}, 180_000);

test("each reply names the module that produced it", async () => {
  const r = await fconc("triage");
  expect(JSON.stringify(r.json.anchor)).toMatch(/"build":"[0-9a-f]{64}"/);
});

test("a reply that gets the digest of the build handed to it is the same to the byte", async () => {
  const first = await fconc("triage");
  const later = await fconc("triage", { "self/blake3": first.json.anchor.build });
  expect(later.stdout).toBe(first.stdout);
});

// An engine from before this went into engine/build.ts hashes itself each time.
test.skipIf(!wasm.includes("/self/blake3"))("it hashes itself only when no digest is handed to it", async () => {
  const { build } = (await fconc("triage")).json.anchor;
  const files = new Map([["self/blake3", new TextEncoder().encode(build)]]);
  const alone = await run(module, ["triage"], files);
  expect(alone.exit).toBe(0);
  expect(JSON.parse(alone.stdout).anchor.build).toBe(build);
});

test("required average strength: 4,000 psi, s = 600, 30 tests is exactly 4,898", async () => {
  const r = await fconc("quality fcr --fc-psi 4000 --sd-psi 600 --tests 30");
  expect(r.exit).toBe(0);
  expect(r.stdout).toContain('"4898"');
  const low = await fconc("quality fcr --fc-psi 4000 --sd-psi 600 --tests 30 --target-psi 4897.99");
  expect(low.exit).toBe(3);
  expect(low.stdout).toContain("FCONC-REF-131");
});
