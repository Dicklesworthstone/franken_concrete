/**
 * FrankenSim's heat solver on the bridge column's cross-section (`physics/column`), in a thread of its own. It solves the
 * pour's five days from the start with what the reader changed, and hands out the fields as it gets to them. A newer
 * question ends the one it is working on.
 */
import { SOLVED } from "../scenarios/column";
import { bring, sure } from "./sure";

export interface Question {
  /** The solver's script and its compiled module, and the column's case file. */
  open: { script: string; wasm: string; pour: string };
  id: number;
  /** °F: the concrete when it was placed, and how much warmer the air was than that week's. */
  placed: number;
  warmer: number;
  /** Hours at which to hand out the fields, the last of them the end. */
  hours: number[];
  /** Points to follow hour by hour, m in from the narrow and from the wide face. */
  points: [x: number, z: number][];
}
/** What was solved since the last part: the fields at one hour, and the points in every hour up to it, the first of them one hour after the pour. */
export interface Part {
  id: number;
  hour: number;
  /** The solution's lines, m in from the faces to the middle. */
  x: number[];
  z: number[];
  /** Tenths of °F and tenths of an hour of equivalent age at every crossing of the lines, x after x. */
  f: Float32Array;
  age: Float32Array;
  /** Tenths of °F at each point, one list after the other. */
  points: number[][];
}

interface RawColumn {
  hour(): void;
  hours(): number;
  fahrenheit(): Float32Array;
  ages(): Float32Array;
  lines(axis: number): Float64Array;
  free(): void;
}
interface Glue {
  default(input: { module_or_path: string }): Promise<unknown>;
  Column: new (pour: string, inputs: string, width: number, depth: number, placed: number, warmer: number, cells: number) => RawColumn;
}

const here = self as unknown as { onmessage: ((e: MessageEvent<Question>) => void) | null; postMessage(v: Part | { id: number; error: string }, give?: Transferable[]): void };

/** A value between the lines, as the solver's own `read` has it. */
function between(x: Float64Array, z: Float64Array, field: Float32Array, [u, v]: [number, number]): number {
  const find = (lines: Float64Array, at: number) => {
    let i = 0;
    while (i < lines.length - 2 && lines[i + 1]! <= at) i++;
    return [i, Math.min(1, Math.max(0, (at - lines[i]!) / (lines[i + 1]! - lines[i]!)))] as const;
  };
  const [[i, s], [j, t]] = [find(x, u), find(z, v)];
  const along = (k: number) => field[k * z.length + j]! * (1 - t) + field[k * z.length + j + 1]! * t;
  return along(i) * (1 - s) + along(i + 1) * s;
}

let ready: Promise<{ glue: Glue; pour: string }> | undefined;
let newest = 0;

/** The solver and its case. One that could not be brought is asked for again with the next question. */
const open = ({ script, wasm, pour }: Question["open"]) =>
  (ready ??= (async () => {
    const glue = (await sure(() => import(script))) as Glue;
    const [text] = await Promise.all([bring(pour, (r) => r.text()), sure(() => glue.default({ module_or_path: wasm }))]);
    return { glue, pour: text };
  })().catch((error) => {
    ready = undefined;
    throw error;
  }));

async function solve(q: Question) {
  const { glue, pour } = await open(q.open);
  if (q.id !== newest) return;
  const column = new glue.Column(pour, SOLVED.inputs, SOLVED.width, SOLVED.depth, q.placed, q.warmer, SOLVED.cells);
  try {
    const [x, z] = [column.lines(0), column.lines(1)];
    let points: number[][] = q.points.map(() => []);
    const follow = (field: Float32Array) => q.points.forEach((at, i) => points[i]!.push(between(x, z, field, at) * 10));
    for (const hour of q.hours) {
      while (column.hours() < hour) {
        column.hour();
        follow(column.fahrenheit());
      }
      const [f, age] = [column.fahrenheit().map((v) => v * 10), column.ages().map((v) => v * 10)];
      here.postMessage({ id: q.id, hour, x: [...x], z: [...z], f, age, points }, [f.buffer as ArrayBuffer, age.buffer as ArrayBuffer]);
      points = q.points.map(() => []);
      // Lets a newer question in.
      await new Promise((go) => setTimeout(go));
      if (q.id !== newest) return;
    }
  } finally {
    column.free();
  }
}

here.onmessage = async ({ data }) => {
  newest = data.id;
  try {
    await solve(data);
  } catch (error) {
    here.postMessage({ id: data.id, error: String(error) });
  }
};
