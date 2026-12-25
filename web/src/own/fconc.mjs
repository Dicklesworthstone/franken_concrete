#!/usr/bin/env node
// Runs fconc, the FrankenConcrete engine, on your own machine: node fconc.mjs quality fcr --fc-psi 4000 --sd-psi 600 --tests 30
// The first run fetches the engine that franken-concrete.com runs in its pages, 3 MB, and keeps it beside this file.
// After that nothing goes over the network. Needs Node 20 or newer.
// Licence: https://github.com/Dicklesworthstone/franken_concrete/blob/main/LICENSE
import { createHash } from "node:crypto";
import { readFile, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const FROM = "https://franken-concrete.com/fconc.wasm";
const SHA256 = "__SHA256__";
const here = dirname(fileURLToPath(import.meta.url));
const kept = join(here, "fconc.wasm");
const right = (bytes) => bytes && createHash("sha256").update(bytes).digest("hex") === SHA256;
const stop = (why) => {
  console.error(`fconc.mjs: ${why}`);
  process.exit(70);
};

let engine = await readFile(kept).catch(() => undefined);
if (!right(engine)) {
  const reply = await fetch(FROM).catch((e) => stop(`cannot reach ${FROM}: ${e.cause?.message ?? e.message}`));
  if (!reply.ok) stop(`${FROM} answered ${reply.status}`);
  engine = Buffer.from(await reply.arrayBuffer());
  if (!right(engine)) stop(`the engine at ${FROM} is newer than this script. Get both again: curl -O https://franken-concrete.com/fconc.mjs`);
  await writeFile(kept, engine).catch(() => stop(`cannot write ${kept}`));
}

// Node calls its WASI support experimental on every start.
process.removeAllListeners("warning");
const { WASI } = await import("node:wasi");
// The engine puts a digest of its own file into every answer, and looks for that file at /self.
const wasi = new WASI({ version: "preview1", args: ["fconc", ...process.argv.slice(2)], preopens: { ".": process.cwd(), "/self": here } });
const { instance } = await WebAssembly.instantiate(engine, wasi.getImportObject());
process.exitCode = wasi.start(instance);
