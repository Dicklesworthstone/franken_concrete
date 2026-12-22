/**
 * Runs `fconc` off the page's main thread. The binary reads its own bytes to stamp every answer with the digest of the
 * build that gave it, so the module is mounted beside the inputs.
 */
import { run } from "./wasi";

const scope = self as unknown as { onmessage: ((e: MessageEvent) => void) | null; postMessage(message: unknown): void };
let engine: Promise<{ bytes: Uint8Array; module: WebAssembly.Module }> | undefined;

async function load(url: string) {
  const response = await fetch(url);
  if (!response.ok) throw Error(`the engine did not download (${response.status})`);
  const bytes = new Uint8Array(await response.arrayBuffer());
  return { bytes, module: await WebAssembly.compile(bytes) };
}

const utf8 = new TextEncoder();
scope.onmessage = async ({ data: { id, url, args, files } }: MessageEvent<{ id: number; url: string; args?: string[]; files?: Record<string, string> }>) => {
  try {
    engine ??= load(url);
    engine.catch(() => (engine = undefined));
    const { bytes, module } = await engine;
    if (!args) return scope.postMessage({ id });
    const tree = new Map<string, Uint8Array>([["self/fconc.wasm", bytes]]);
    for (const [path, text] of Object.entries(files ?? {})) tree.set(path, utf8.encode(text));
    scope.postMessage({ id, ...(await run(module, args, tree)) });
  } catch (error) {
    scope.postMessage({ id, error: error instanceof Error ? error.message : String(error) });
  }
};
