/**
 * Building goes on beside the pictures, also where they come slowly: on a weak graphics card or a busy computer. Time and the
 * drawing worker's list of tasks are made here, so the answers don't depend on how busy this computer is.
 */
import { afterAll, expect, test } from "bun:test";

let clock = 0;
/** A picture comes at every multiple of this, ms. */
let every = 50 / 3;
type Task = { at: number; n: number; run(): void };
let tasks: Task[] = [];
let count = 0;
const put = (at: number, run: () => void) => {
  tasks.push({ at, n: ++count, run });
  return count;
};
const real = { OffscreenCanvas: globalThis.OffscreenCanvas, requestAnimationFrame: globalThis.requestAnimationFrame, performance: globalThis.performance, setTimeout: globalThis.setTimeout, clearTimeout: globalThis.clearTimeout, MessageChannel: globalThis.MessageChannel };
Object.assign(globalThis, {
  OffscreenCanvas: class {},
  performance: { now: () => clock },
  setTimeout: (run: () => void, ms = 0) => put(clock + ms, run),
  clearTimeout: (n: number) => void (tasks = tasks.filter((t) => t.n !== n)),
  requestAnimationFrame: (draw: (now: number) => void) => put((Math.floor(clock / every + 1e-9) + 1) * every, () => draw(clock)),
  MessageChannel: class {
    port1: { onmessage?: () => void } = {};
    port2 = { postMessage: () => void put(clock, () => this.port1.onmessage?.()) };
  },
});
const { nextFrame, slowly } = await import("./models/slowly");
afterAll(() => void Object.assign(globalThis, real));

/** Steps of some milliseconds beside a scene that draws for `drawing`. How long they take, and how late the latest picture is. */
async function beside(pictures: number, drawing: number, steps: number, each: number) {
  // The clock never goes back: what is tested remembers when the last picture came.
  const from = (clock = Math.ceil(clock / pictures + 1) * pictures);
  [every, tasks] = [pictures, []];
  let [going, late, seen] = [true, 0, 0];
  const draw = () => {
    if (!going) return;
    // It was due at the beat before this moment.
    if (seen++) late = Math.max(late, clock - Math.floor(clock / every + 1e-9) * every);
    clock += drawing;
    nextFrame(draw);
  };
  nextFrame(draw);
  const job = slowly(
    (function* () {
      for (let i = 0; i < steps; i++) {
        clock += each;
        yield;
      }
    })(),
  ).then(() => (going = false));
  while (going) {
    for (let i = 0; i < 20; i++) await Promise.resolve();
    if (!going) break;
    tasks.sort((a, b) => a.at - b.at || a.n - b.n);
    const next = tasks.shift()!;
    clock = Math.max(clock, next.at);
    next.run();
  }
  await job;
  return { took: clock - from, late };
}

test("short steps get their share while pictures come slowly", async () => {
  // Three seconds of work, as a large scene has. With one step for every wait of 40 ms it took 12.6.
  const { took } = await beside(150, 5, 1500, 2);
  expect(took).toBeLessThan(6000);
});
test("they get it too while pictures come 25 times a second", async () => {
  const { took } = await beside(40, 3, 1500, 2);
  expect(took).toBeLessThan(8500);
});
test("pictures that come in time still go first", async () => {
  const { took, late } = await beside(50 / 3, 3, 1500, 2);
  // No step but the one under way can hold a picture up.
  expect(late).toBeLessThanOrEqual(2);
  expect(took).toBeLessThan(6000);
});
