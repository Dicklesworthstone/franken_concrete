/** Gives trees their bark, their leaves and their shapes from helpers beside this thread, one or two of them. */
import { painters } from "../models/painters";
import type { Asked } from "./grower";
import { page } from "./page";
import { unpack } from "./sheets";
import { hired } from "./sure";

interface Lane {
  worker: Promise<Worker>;
  waiting: Map<number, { done(made: any): void; fail(why: Error): void; work: number }>;
  /** The trees whose skeletons it has. */
  known: Set<string>;
  /** Ends it, unless it is asked for something before. */
  rest?: ReturnType<typeof setTimeout>;
}
/** A helper keeps the memory of all that it ever made. A scene asks for its trees in one go, and the next one gets a new helper. */
const REST = 5000;
const lanes: Lane[] = [];
let broken = !page.grower || typeof Worker === "undefined";
let count = 0;

function hire(): Lane {
  const waiting: Lane["waiting"] = new Map();
  const worker = hired(page.grower!, "grower").then((it) => {
    it.onmessage = ({ data }: MessageEvent<{ id: number; made?: unknown; error?: string }>) => {
      const w = waiting.get(data.id);
      waiting.delete(data.id);
      data.error ? w?.fail(Error(data.error)) : w?.done(data.made);
      if (waiting.size) return;
      clearTimeout(own.rest);
      own.rest = setTimeout(() => {
        it.terminate();
        lanes.splice(lanes.indexOf(own), 1);
      }, REST);
    };
    // It never came up. What it was asked for is then made here, and so is everything after.
    it.onerror = () => {
      broken = true;
      for (const w of waiting.values()) w.fail(Error("No helper"));
      waiting.clear();
    };
    return it;
  });
  const own: Lane = { worker, waiting, known: new Set() };
  lanes.push(own);
  return own;
}
const left = (l: Lane) => [...l.waiting.values()].reduce((sum, w) => sum + w.work, 0);
/** The helper for a tree is the one that has its skeleton. A new one goes to whoever has the least left to do. */
function helper(tree?: string): Lane {
  const has = tree && lanes.find((l) => l.known.has(tree));
  if (has) return has;
  const least = lanes.toSorted((a, b) => left(a) - left(b))[0];
  return least && (!least.waiting.size || lanes.length >= ((navigator.hardwareConcurrency ?? 4) > 4 ? 2 : 1)) ? least : hire();
}
function ask<T>(what: Asked, tree?: string): Promise<T> {
  const { worker, waiting, known, rest } = helper(tree);
  clearTimeout(rest);
  // A skeleton takes 20 to 40 ms, and each level of detail made from it 3 to 8.
  const work = !tree ? 2 : known.has(tree) ? 1 : 5;
  if (tree) known.add(tree);
  return new Promise((done, fail) => {
    const id = ++count;
    waiting.set(id, { done, fail, work });
    void worker.then((it) => it.postMessage({ id, ...what }));
  });
}
painters.paint = (species, fine) => (broken ? unpack(species, fine) : ask({ paint: [species, fine] }));
painters.grow = (species, seed, lod, open) => (broken ? Promise.reject() : ask({ grow: [species, seed, lod, open] }, `${species} ${seed} ${open}`));
