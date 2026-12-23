/** Gives trees their bark, their leaves and their shapes from helpers beside this thread, one or two of them. */
import { painters } from "../models/painters";
import type { Asked } from "./grower";
import { page } from "./page";
import { unpack } from "./sheets";

interface Lane {
  worker: Worker;
  waiting: Map<number, { done(made: any): void; fail(why: Error): void }>;
}
const lanes: Lane[] = [];
let broken = !page.grower || typeof Worker === "undefined";
let count = 0;

function lane(i: number): Lane {
  if (lanes[i]) return lanes[i];
  const waiting: Lane["waiting"] = new Map();
  const worker = new Worker(page.grower!, { type: "module", name: "grower" });
  worker.onmessage = ({ data }: MessageEvent<{ id: number; made?: unknown; error?: string }>) => {
    const w = waiting.get(data.id);
    waiting.delete(data.id);
    data.error ? w?.fail(Error(data.error)) : w?.done(data.made);
  };
  // It never came up. What it was asked for is then made here, and so is everything after.
  worker.onerror = () => {
    broken = true;
    for (const w of waiting.values()) w.fail(Error("No helper"));
    waiting.clear();
  };
  return (lanes[i] = { worker, waiting });
}
/** What goes by the same key goes to the same helper, which keeps the tree's skeleton for its next level of detail. */
function ask<T>(key: string, what: Asked): Promise<T> {
  let n = 0;
  for (const c of key) n = (n * 31 + c.charCodeAt(0)) >>> 0;
  const { worker, waiting } = lane(n % ((navigator.hardwareConcurrency ?? 4) > 4 ? 2 : 1));
  return new Promise((done, fail) => {
    waiting.set(++count, { done, fail });
    worker.postMessage({ id: count, ...what });
  });
}
painters.paint = (species, fine) => (broken ? unpack(species, fine) : ask(species, { paint: [species, fine] }));
painters.grow = (species, seed, lod, open) => (broken ? Promise.reject() : ask(`${species}${seed}`, { grow: [species, seed, lod, open] }));
