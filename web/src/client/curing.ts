/** Asks FrankenSim, in a worker of its own, how the bridge column would have cured if its pour had been another one. */
import type { Change } from "../scenarios/column";
import type { Part, Question } from "./curing-worker";
import { page } from "./page";
import { hired } from "./sure";

/** Gets each part as it comes, and nothing at all if the solver can't go on. */
type Heard = (part?: Part) => void;
export interface Curing {
  /** Solves it from the start, until something else is asked. */
  ask(change: Change, heard: Heard): void;
  /** Whatever comes of the last question is no longer wanted. */
  hush(): void;
  free(): void;
}

/** Nothing on a page that was built without the solver. The worker starts with the first question. */
export function curing(hours: number[], points: [x: number, z: number][]): Curing | undefined {
  if (!page.curing) return;
  const [script, wasm, thread, pour] = page.curing.map((path) => new URL(path, location.href).href) as [string, string, string, string];
  let worker: Promise<Worker> | undefined;
  let [id, heard]: [number, Heard | undefined] = [0, undefined];
  const stopped = (why: string) => {
    // The smoke test looks for these words.
    console.warn("The column stopped.", why);
    heard?.();
  };
  const start = () =>
    hired(thread, "fconc-column").then((w) => {
      w.onmessage = ({ data }: MessageEvent<Part | { id: number; error: string }>) => {
        if (data.id !== id) return;
        if ("error" in data) stopped(data.error);
        else heard?.(data);
      };
      w.onerror = (e) => stopped(e.message);
      return w;
    });
  return {
    ask(change, next) {
      heard = next;
      const question: Question = { open: { script, wasm, pour }, id: ++id, ...change, hours, points };
      (worker ??= start()).then(
        (w) => w.postMessage(question),
        (error) => {
          // The next question tries again.
          worker = undefined;
          if (question.id === id) stopped(String(error));
        },
      );
    },
    hush: () => void ([id, heard] = [id + 1, undefined]),
    free: () => void worker?.then((w) => w.terminate(), () => {}),
  };
}
