/** Long jobs, written as generators that yield between short steps. */

/**
 * Lets whatever else is waiting run first. On the page a timer does it. In a worker a message does, since browsers hold
 * every timer after the fifth in a row back for 4 ms, and a scene takes hundreds.
 */
export const breathe: () => Promise<void> = (() => {
  if (typeof document !== "undefined" || typeof OffscreenCanvas === "undefined" || typeof MessageChannel === "undefined") return () => new Promise<void>((go) => setTimeout(go, 0));
  const { port1, port2 } = new MessageChannel();
  const waiting: (() => void)[] = [];
  port1.onmessage = () => waiting.shift()?.();
  return () =>
    new Promise<void>((go) => {
      waiting.push(go);
      port2.postMessage(0);
    });
})();

/** Runs one a few milliseconds at a time, so the page never catches on it. */
export async function slowly<T>(job: Generator<void, T>): Promise<T> {
  for (;;) {
    const from = performance.now();
    while (performance.now() - from < 9) {
      const r = job.next();
      if (r.done) return r.value;
    }
    await breathe();
  }
}
/** Runs one to its end, for a caller that can't wait. */
export function atOnce<T>(job: Generator<void, T>): T {
  for (;;) {
    const r = job.next();
    if (r.done) return r.value;
  }
}
