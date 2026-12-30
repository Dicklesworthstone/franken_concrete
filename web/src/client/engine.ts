/** The page's line to the engine: `ask(["quality", "fcr", …])` runs the real `fconc` in a worker and returns its answer. */
import type { Ask, Reply } from "../figures/lib";
import { hired } from "./sure";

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
  let worker: Promise<Worker> | undefined;
  let next = 0;
  const waiting = new Map<number, { done: (r: Raw) => void; fail: (e: Error) => void }>();
  return function send(message: { args?: string[]; files?: Record<string, string> }) {
    worker ??= hired(ENGINE_WORKER, "fconc").then((w) => {
      w.onmessage = ({ data }: MessageEvent<Raw>) => {
        const asked = waiting.get(data.id);
        waiting.delete(data.id);
        if (data.error) asked?.fail(Error(data.error));
        else asked?.done(data);
      };
      w.onerror = (e) => {
        for (const asked of waiting.values()) asked.fail(Error(e.message || "the engine stopped"));
        waiting.clear();
        worker = undefined;
      };
      return w;
    });
    const id = next++;
    return new Promise<Raw>((done, fail) => {
      waiting.set(id, { done, fail });
      void worker!.then((w) => w.postMessage({ id, url: new URL(ENGINE_WASM, location.href).href, ...message }));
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

/** Whether the connection is slow or counted. Then the engine only comes when it is asked for. */
const sparing = () => {
  const line = (navigator as { connection?: { saveData?: boolean; effectiveType?: string } }).connection;
  return !!line && (!!line.saveData || (line.effectiveType ?? "4g") !== "4g");
};
/** How long a figure stands in the middle of the screen before the engine comes, in ms. */
const STAY = 900;
const clocks = new Map<Element, ReturnType<typeof setTimeout>>();
let eyes: IntersectionObserver | undefined;
/** Who stays at a figure is about to try it. A mouse gives the engine a head start, and a finger touches it at once. */
export function warmBeside(figure: Element) {
  if (warmed || sparing()) return;
  eyes ??= new IntersectionObserver(
    (changes) => {
      for (const { target, isIntersecting } of changes) {
        clearTimeout(clocks.get(target));
        if (isIntersecting)
          clocks.set(target, setTimeout(() => {
            eyes!.disconnect();
            void warm();
          }, STAY));
      }
    },
    { rootMargin: "-25% 0px" },
  );
  eyes.observe(figure);
}

/** The same engine several times over, for questions that come by the hundred. */
let hands: Ask[] | undefined;
export const crew = () => (hands ??= [ask, ...Array.from({ length: Math.min(5, Math.max(1, (navigator.hardwareConcurrency || 4) - 2)) }, () => asker(hire()))]);
