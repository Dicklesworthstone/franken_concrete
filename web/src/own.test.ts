/** `fconc.mjs`, which people run on their own machine, gives the same answers as the engine in the page. */
import { afterAll, beforeAll, expect, test } from "bun:test";
import { copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { run } from "./client/wasi";
import { engine, engineDir, fixtures, outside, repoRoot, verbs } from "./data";
import { launcher } from "./own";

const wasm = join(engineDir, "fconc.wasm");
let folder: string;
beforeAll(() => {
  folder = mkdtempSync(join(tmpdir(), "fconc-own-"));
  copyFileSync(wasm, join(folder, "fconc.wasm"));
  writeFileSync(join(folder, "fconc.mjs"), launcher());
});
afterAll(() => rmSync(folder, { recursive: true, force: true }));

const words = (line: string) => [...line.matchAll(/'([^']*)'|"([^"]*)"|(\S+)/g)].map((m) => m[1] ?? m[2] ?? m[3]!).slice(1);
async function own(args: string[], cwd = repoRoot) {
  const p = Bun.spawn(["node", join(folder, "fconc.mjs"), ...args], { cwd, stdin: "ignore", stdout: "pipe", stderr: "pipe" });
  const [stdout, stderr] = await Promise.all([new Response(p.stdout).text(), new Response(p.stderr).text()]);
  return { exit: await p.exited, stdout, stderr };
}

/** What a page can run too: no journal or folder of the reader's own, and no file that the page doesn't carry. */
const both = (line: string) => !outside(line) && words(line).every((w) => !/^(fixtures|archive|\.)\//.test(w) || w in fixtures);
const shown = verbs.filter((v) => v.examples.some(both));

test("most commands have an example that this runs", () => {
  expect(shown.length).toBeGreaterThan(40);
});

test.each([...new Set(shown.map((v) => v.cluster))])(
  "every example of %s answers as it does in the page",
  async (group) => {
    const module = await WebAssembly.compile(readFileSync(wasm));
    const files = new Map<string, Uint8Array>([["self/fconc.wasm", readFileSync(wasm)]]);
    for (const [path, text] of Object.entries(fixtures)) files.set(path, new TextEncoder().encode(text));
    const lines = shown.filter((v) => v.cluster === group).flatMap((v) => v.examples.filter(both));
    const next = lines[Symbol.iterator]();
    await Promise.all(
      Array.from({ length: 6 }, async () => {
        for (const line of next) {
          const [there, here] = [await run(module, words(line), files), await own(words(line))];
          expect({ line, ...here }).toEqual({ line, exit: there.exit, stdout: there.stdout, stderr: there.stderr });
        }
      }),
    );
  },
  300_000,
);

test("it reads a file of the folder it is started in, and says so when there is none", async () => {
  const input = "fixtures/load_limits/bridge_4_axle.json";
  copyFileSync(join(repoRoot, input), join(folder, "truck.json"));
  const there = await own(["load", "limits", "--input", "truck.json"], folder);
  expect(there.exit).toBe(0);
  expect((await own(["load", "limits", "--input", "nothing.json"], folder)).exit).not.toBe(0);
}, 30_000);

test("it fetches the engine once, and refuses another one", async () => {
  let [asked, served] = [0, new Uint8Array(readFileSync(wasm))];
  // Without a host it listens everywhere, and then another program with the same port on 127.0.0.1 gets the requests.
  const server = Bun.serve({ port: 0, hostname: "127.0.0.1", fetch: () => (asked++, new Response(served)) });
  const fresh = mkdtempSync(join(tmpdir(), "fconc-own-"));
  writeFileSync(join(fresh, "fconc.mjs"), launcher().replace(/const FROM = .*/, `const FROM = "http://127.0.0.1:${server.port}/fconc.wasm";`));
  const start = async () => {
    const p = Bun.spawn(["node", join(fresh, "fconc.mjs"), "refusal", "explain", "101"], { cwd: fresh, stdin: "ignore", stdout: "pipe", stderr: "pipe" });
    const [stdout, stderr] = await Promise.all([new Response(p.stdout).text(), new Response(p.stderr).text()]);
    return { exit: await p.exited, stdout, stderr };
  };
  const first = await start();
  expect({ exit: first.exit, stderr: first.stderr }).toEqual({ exit: 0, stderr: "" });
  expect(JSON.parse(first.stdout).data.code).toBe("FCONC-REF-101");
  expect(await start()).toEqual(first);
  expect(asked).toBe(1);
  rmSync(join(fresh, "fconc.wasm"));
  served = served.slice(0, -1);
  const other = await start();
  expect(other.exit).toBe(70);
  expect(other.stderr).toContain("newer than this script");
  expect(existsSync(join(fresh, "fconc.wasm"))).toBe(false);
  await server.stop(true);
  rmSync(fresh, { recursive: true, force: true });
}, 120_000);

test("it refuses an engine that is not the one it was made for", async () => {
  // The address is taken away, so that it can only use what lies beside it.
  const other = mkdtempSync(join(tmpdir(), "fconc-own-"));
  writeFileSync(join(other, "fconc.mjs"), launcher().replace(/const FROM = .*/, 'const FROM = "http://127.0.0.1:9/fconc.wasm";'));
  writeFileSync(join(other, "fconc.wasm"), "not an engine");
  const p = Bun.spawn(["node", join(other, "fconc.mjs"), "capabilities"], { cwd: other, stdout: "pipe", stderr: "pipe" });
  expect(await new Response(p.stderr).text()).toContain("cannot reach");
  expect(await p.exited).toBe(70);
  expect(existsSync(join(other, "fconc.wasm"))).toBe(true);
  rmSync(other, { recursive: true, force: true });
}, 30_000);

test("the digest in it is the engine's own", () => {
  expect(launcher()).toContain(new Bun.CryptoHasher("sha256").update(readFileSync(wasm)).digest("hex"));
  expect(engine.commit).toHaveLength(40);
});
