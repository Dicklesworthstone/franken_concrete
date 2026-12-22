/** The page's line to the engine: `ask(["quality", "fcr", …])` runs the real `fconc` in a worker and returns its answer. */
import type { Ask, Reply } from "../figures/lib";

declare const ENGINE_WASM: string;
declare const ENGINE_WORKER: string;

interface Raw {
  id: number;
  exit: number;
  stdout: string;
  stderr: string;
  ms: number;
  error?: string;
}

/** One engine in a worker of its own. */
function hire() {
  let worker: Worker | undefined;
  let next = 0;
  const waiting = new Map<number, { done: (r: Raw) => void; fail: (e: Error) => void }>();
  return function send(message: { args?: string[]; files?: Record<string, string> }) {
    if (!worker) {
      worker = new Worker(ENGINE_WORKER, { type: "module", name: "fconc" });
      worker.onmessage = ({ data }: MessageEvent<Raw>) => {
        const w = waiting.get(data.id);
        waiting.delete(data.id);
        if (data.error) w?.fail(Error(data.error));
        else w?.done(data);
      };
      worker.onerror = (e) => {
        for (const w of waiting.values()) w.fail(Error(e.message || "the engine stopped"));
        waiting.clear();
        worker = undefined;
      };
    }
    const id = next++;
    return new Promise<Raw>((done, fail) => {
      waiting.set(id, { done, fail });
      worker!.postMessage({ id, url: new URL(ENGINE_WASM, location.href).href, ...message });
    });
  };
}
const asker =
  (send: ReturnType<typeof hire>): Ask =>
  async (args, files = {}): Promise<Reply> => {
    const text = Object.fromEntries(Object.entries(files).map(([k, v]) => [k, typeof v === "string" ? v : JSON.stringify(v)]));
    const r = await send({ args, files: text });
    let envelope: any = {};
    try {
      envelope = JSON.parse(r.stdout);
    } catch {
      throw Error(r.stderr || `fconc exited ${r.exit} without an answer`);
    }
    return { exit: r.exit, data: envelope.data, refusal: envelope.refusal, ms: r.ms, text: r.stdout };
  };

const first = hire();
export const ask = asker(first);

/** Downloads and compiles the engine ahead of its first question. */
let warmed: Promise<unknown> | undefined;
export const warm = () => (warmed ??= first({}).catch(() => (warmed = undefined)));

/** The same engine several times over, for questions that come by the hundred. */
let hands: Ask[] | undefined;
export const crew = () => (hands ??= [ask, ...Array.from({ length: Math.min(5, Math.max(1, (navigator.hardwareConcurrency || 4) - 2)) }, () => asker(hire()))]);
