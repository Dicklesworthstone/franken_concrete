/**
 * Runs `fconc` off the page's main thread. The binary stamps every answer with the digest of the build that gave it, so
 * the module's bytes are mounted beside the inputs. It hashes them for its first answer and gets the digest back for the rest.
 */
import { bring } from "./sure";
import { run } from "./wasi";

const scope = self as unknown as { onmessage: ((e: MessageEvent) => void) | null; postMessage(message: unknown): void };
let engine: Promise<{ bytes: Uint8Array; module: WebAssembly.Module }> | undefined;
/** The digest of the build, from this worker's first answer. */
let build: Uint8Array | undefined;

/** Before anybody has asked it anything, the pictures and scenes that the reader sees go first. */
async function load(url: string, asked: boolean) {
  const bytes = await bring(url, async (r) => new Uint8Array(await r.arrayBuffer()), { priority: asked ? "auto" : "low" });
  return { bytes, module: await WebAssembly.compile(bytes) };
}

const utf8 = new TextEncoder();
scope.onmessage = async ({ data: { id, url, args, files } }: MessageEvent<{ id: number; url: string; args?: string[]; files?: Record<string, string> }>) => {
  try {
    engine ??= load(url, !!args);
    engine.catch(() => (engine = undefined));
    const { bytes, module } = await engine;
    if (!args) return scope.postMessage({ id });
    const tree = new Map<string, Uint8Array>([["self/fconc.wasm", bytes]]);
    for (const [path, text] of Object.entries(files ?? {})) tree.set(path, utf8.encode(text));
    if (build) tree.set("self/blake3", build);
    const answer = await run(module, args, tree);
    const digest = /"build":"([0-9a-f]{64})"/.exec(answer.stdout.slice(0, 2000))?.[1];
    if (digest) build ??= utf8.encode(digest);
    scope.postMessage({ id, ...answer });
  } catch (error) {
    scope.postMessage({ id, error: error instanceof Error ? error.message : String(error) });
  }
};
