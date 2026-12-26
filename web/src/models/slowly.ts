/** Long jobs, written as generators that yield between short steps. */

/** How many pictures the scenes have asked for that haven't come yet, and when the last one began and was done. */
let [asked, began, drawn] = [0, 0, 0];
/** Whether no scene draws, so that a job has nobody to be considerate of. */
export const quiet = () => asked === 0;
/** The jobs that let such a picture go first. */
let held = 0;
let timer: ReturnType<typeof setTimeout> | undefined;
/** How long they do before they borrow some time, how much, and the pause until they borrow again: a picture that is ready comes in it. */
const [PATIENCE, LOAN, PAUSE] = [24, 10, 4];
/** Until when they have the time, and whether they have waited in vain since the last picture. */
let [lent, vain] = [0, false];
let free = () => {};
/** `requestAnimationFrame`, but long jobs know of it and make room for the picture. */
export function nextFrame(draw: (now: number) => void): number {
  asked++;
  return requestAnimationFrame((now) => {
    asked--;
    vain = false;
    began = performance.now();
    draw(now);
    drawn = performance.now();
    free();
  });
}
/**
 * Whether a picture is waiting that should come now. A screen shows one every 16.7 ms, so a job may work until 12 ms
 * after the last one began. Where drawing itself takes that long the job still gets 8 ms, or it would never end. On a weak
 * graphics card or a busy computer pictures come ten times a second and not sixty. A job that has waited for one in vain
 * borrows 10 ms, for with a single short step for each wait a scene took twenty seconds to open.
 */
export const due = () => asked > 0 && performance.now() > Math.max(began + 12, drawn + 8, lent);

/**
 * Lets whatever else is waiting run first. On the page a timer does it. In a worker a message does, since browsers hold
 * every timer after the fifth in a row back for 4 ms, and a scene takes hundreds. A few jobs at once would keep the
 * worker's list of messages full, and pictures come after those, so a job stops until a picture that is due is drawn.
 */
export const breathe: () => Promise<void> = (() => {
  if (typeof document !== "undefined" || typeof OffscreenCanvas === "undefined" || typeof MessageChannel === "undefined") return () => new Promise<void>((go) => setTimeout(go, 0));
  const { port1, port2 } = new MessageChannel();
  const waiting: (() => void)[] = [];
  port1.onmessage = () => waiting.shift()?.();
  free = () => {
    clearTimeout(timer);
    for (; held; held--) port2.postMessage(0);
  };
  const borrow = () => {
    lent = performance.now() + LOAN;
    vain = true;
    free();
  };
  return () =>
    new Promise<void>((go) => {
      waiting.push(go);
      if (!due()) return port2.postMessage(0);
      // In a hidden window no picture comes.
      if (!held++) timer = setTimeout(borrow, vain ? PAUSE : PATIENCE);
    });
})();

/** Runs one a few milliseconds at a time, so the page never catches on it. Whoever starts it may be drawing, so the first step waits too. */
export async function slowly<T>(job: Generator<void, T>): Promise<T> {
  for (;;) {
    await breathe();
    const from = performance.now();
    do {
      const r = job.next();
      if (r.done) return r.value;
    } while (performance.now() - from < 9 && !due());
  }
}
/** Runs one to its end, for a caller that can't wait. */
export function atOnce<T>(job: Generator<void, T>): T {
  for (;;) {
    const r = job.next();
    if (r.done) return r.value;
  }
}
