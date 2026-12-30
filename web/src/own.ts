/** What people and agents take away with them: the engine to run at home, and the page that tells an agent how. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { BOARD, tryIt } from "./boards";
import { run } from "./client/wasi";
import { engine, engineDir, fixtures, refusals, verbs } from "./data";
import { origin, repo } from "./layout";
import { needsDisk, opening } from "./terminal";

const wasm = readFileSync(join(engineDir, "fconc.wasm"));
const sha256 = new Bun.CryptoHasher("sha256").update(wasm).digest("hex");
const megabytes = (wasm.length / 1e6).toFixed(0);

/** The script that fetches the engine once and runs it in Node. It takes only the engine that this build was made with. */
export function launcher(): string {
  const text = readFileSync(join(import.meta.dir, "own/fconc.mjs"), "utf8");
  if (text.split("__SHA256__").length !== 2) throw Error("own/fconc.mjs has no single place for the digest");
  return text.replace("__SHA256__", sha256);
}

/** The first lines somebody types at home. They need no file. */
const TRY = "quality fcr --fc-psi 4000 --sd-psi 600 --tests 30";
export const LINES = [`curl -O ${origin}/fconc.mjs`, `node fconc.mjs ${TRY}`];
/** What the second line prints, cut to what somebody asked for. */
const said = await run(await WebAssembly.compile(wasm), TRY.split(" "), new Map([["self/fconc.wasm", wasm]]));
const { required_strength: need, margin } = JSON.parse(said.stdout).data;
export const ANSWER = { exit: said.exit, need: `${need.numerator} ${need.unit}`, margin: `${margin.numerator} ${margin.unit}` };
if (said.exit || need.denominator !== "1" || margin.denominator !== "1") throw Error(`The first line for home answers with exit ${said.exit}`);

/** The input files that a command's examples name, as they were when the engine was compiled. */
const inputs = (examples: string[]) => [...new Set(examples.join(" ").match(/fixtures\/[\w./-]+\.json/g) ?? [])].filter((path) => path in fixtures);
const raw = (path: string) => `${repo.replace("https://github.com", "https://raw.githubusercontent.com")}/${engine.commit}/${path}`;

/** https://llmstxt.org: the site for an agent, in one plain file. */
export function llms() {
  const line = (name: string) => {
    const v = verbs.find((v) => v.name === name)!;
    const files = inputs(v.examples).slice(0, 2);
    return [
      `- **${v.name}**: ${v.about}`,
      `  - Example: \`${opening(v)}\`${needsDisk(v) ? "" : ` ([run it in a browser](${origin}${tryIt(v.name)}))`}`,
      ...(files.length ? [`  - Input to copy: ${files.map((f) => `[${f.split("/").at(-1)}](${raw(f)})`).join(", ")}`] : []),
    ].join("\n");
  };
  return `# FrankenConcrete

> \`fconc\` is a command-line engine for cement and concrete. It plans and replays a ready-mix day, checks a truck and its driver against axle, bridge and hours limits, finds the cheapest mix or kiln feed and proves it, judges strength tests, and works out what US federal tables imply about cement plants. Every command prints one JSON object.

## Run it on your own machine

\`\`\`sh
${LINES.join("\n")}
\`\`\`

This needs Node 20 or newer. The first run fetches a ${megabytes} MB WebAssembly engine, checks its SHA-256 and keeps it beside the script; after that nothing goes over the network. It reads the folder it is started in, so \`--input truck.json\` is a file there. In the examples below, \`fconc\` stands for \`node fconc.mjs\`; save the input a command names, and pass its name.

With Wasmtime instead of Node:

\`\`\`sh
curl -O ${origin}/fconc.wasm
wasmtime --dir . --dir .::/self fconc.wasm ${TRY}
\`\`\`

From source, with Rust ${engine.toolchain}: \`git clone ${repo}\`, then \`cargo build --locked -p fconc-cli\`.

## How to read an answer

- Every answer has the same fields. \`status\` and \`exit\` say how it went, \`data\` holds the result, \`refusal\` names the rule when the answer is no, and \`next_actions\` lists commands to run next.
- Exact numbers are strings, so that no JSON parser rounds them.
- There are ${refusals.length} refusals, each with a number. \`fconc refusal explain FCONC-REF-131\` gives the rule behind one and the way out.
- \`fconc robot-docs guide\` prints the full guide with exact units, and \`fconc capabilities\` lists every command with its arguments, examples and common mistakes.

## Commands

${BOARD
  .map(([name, about, names]) => [`### ${name}: ${about}`, "", ...names.filter((n) => verbs.some((v) => v.name === n)).map(line)].join("\n"))
  .join("\n\n")}

## Pages

- [Home](${origin}/): what it does, with live figures drawn by the same engine
- [Terminal](${origin}/terminal/): every command in the browser, with the examples loaded
- [Source](${repo})
- [License](${repo}/blob/main/LICENSE)

This file describes commit ${engine.commit}, of ${engine.date}, the one that the site and the engine above were built from.
`;
}
