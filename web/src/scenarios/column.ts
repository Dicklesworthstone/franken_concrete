/**
 * Column 9 of the ramp from SH 71 to IH 35 in Austin, Texas, in the five days after it was cast on December 20, 2010:
 * FrankenSim's solution of its cross-section and what the thermometers in it read. `data/column.json` holds both, and
 * `records.ts` says where they come from. Metres, hours after the concrete was placed, °F and psi.
 */
import { LIMIT, RAMP } from "./heat";

export { LIMIT, RAMP };
export const FOOT = 0.3048;
export const INCH = 0.0254;
/** Half its sides: 11 ft 10 in along the ramp's crossing and 7 ft 6 in along the ramp. */
export const HALF = { x: 71 * INCH, z: 45 * INCH } as const;
/** The recess down the middle of its wide faces. The solved section is the plain rectangle round it. */
export const INSET = { half: 18 * INCH, deep: 3 * INCH } as const;
/** Heights over its footing: the ground there, where the second pour starts, the thermometers, and the second pour's top. */
export const HIGH = { ground: 2.1, lift: 50 * FOOT, cut: 75 * FOOT, top: 100 * FOOT } as const;

/** °F: the concrete as it came from the truck. */
export const PLACED = 71;

export interface Probe {
  name: string;
  /** Which of the two wide faces it is measured from. */
  corner: "centre" | "south" | "north";
  /** Inches from the narrow face and from the wide one. */
  at: [x: number, z: number];
  /** Tenths of °F every hour, from one hour after the pour: what it read, and what FrankenSim has there. */
  seen: number[];
  told: number[];
}
export interface ColumnRecord {
  frankensim: string;
  tetrahedra: number;
  /** Minutes to a step. */
  step_min: number;
  placed: string;
  /** Hours after which the forms came off. */
  stripped_h: number;
  /** The solution's lines, m in from the narrow and from the wide face, each to the middle. */
  x: number[];
  z: number[];
  /** When the fields below were kept. */
  hours: number[];
  /** Tenths of °F and tenths of an hour of equivalent age at every crossing of those lines, x after x. */
  f: number[][];
  age: number[][];
  /** Tenths of °F every hour, from one hour after the pour like all that follows by the hour. */
  air: number[];
  /** Mean sunlight in each hour, W/m². */
  sun: number[];
  /** The middle by ConcreteWorks, the program of the University of Texas, for the first 72 hours. */
  works: number[];
  /** Hours cured at 73 °F and the strength of the cylinders broken then. */
  cylinders: [hours: number, psi: number][];
  probes: Probe[];
}

/** What a reader may change of the pour, °F: the concrete as it was placed, and how much warmer than it was the air is. */
export interface Change {
  placed: number;
  warmer: number;
}
/** What the record was solved with: which of the report's sets of numbers for the mix, and the cells across half its depth. */
export const SOLVED = { inputs: "LOD1", cells: 16, width: 142, depth: 90 } as const;
export const CHANGES = { placed: [40, 95], warmer: [-10, 40] } as const;
export const isChanged = (c: Change) => c.placed !== PLACED || c.warmer !== 0;
/** A pour that FrankenSim has solved in the page, as far as it has got: tenths of °F and of an hour, as in the record. */
export interface Poured extends Change {
  /** When the lines below were kept, and the last one there will be. */
  hours: number[];
  end: number;
  /** From the middle of the wide face to the column's, at each of those hours. */
  f: number[][];
  age: number[][];
  /** The middle and the corner every hour, from the pour itself, when both are as warm as the concrete that was placed. */
  center: number[];
  corner: number[];
}

/** Strength at an equivalent age, between the breaks of the job's cylinders: straight over the logarithm of the age. */
export function strength(cylinders: ColumnRecord["cylinders"], hours: number): number {
  if (hours <= 0) return 0;
  const at = Math.log(hours);
  let i = 1;
  while (i < cylinders.length - 1 && cylinders[i]![0] < hours) i++;
  const [[a, p], [b, q]] = [cylinders[i - 1]!, cylinders[i]!];
  return Math.max(0, p + ((q - p) * (at - Math.log(a))) / (Math.log(b) - Math.log(a)));
}
/** The colors of strengths, psi: one hue, darker for the weak. */
export const STRONG: [psi: number, color: string][] = [[0, "#103d30"], [1000, "#185a47"], [2000, "#22745c"], [3000, "#339073"], [4000, "#55ad8e"], [5000, "#86caaf"], [6000, "#c3e9d8"]];

/** Slopes for a curve through points that never overshoots between them: Fritsch and Carlson. */
function slopes(at: ArrayLike<number>, v: ArrayLike<number>, flatEnd: boolean): Float64Array {
  const n = v.length;
  const d = new Float64Array(n);
  const step = (i: number) => (v[i + 1]! - v[i]!) / (at[i + 1]! - at[i]!);
  for (let i = 1; i < n - 1; i++) {
    const [a, b] = [step(i - 1), step(i)];
    if (a * b > 0) {
      const [p, q] = [at[i]! - at[i - 1]!, at[i + 1]! - at[i]!];
      d[i] = (3 * (p + q)) / ((2 * q + p) / a + (q + 2 * p) / b);
    }
  }
  d[0] = step(0);
  d[n - 1] = flatEnd ? 0 : step(n - 2);
  return d;
}
/** Reads values on uneven lines at other places. `flatEnd`: the last line is the middle of a symmetrical section. */
export function resample(at: ArrayLike<number>, v: ArrayLike<number>, to: ArrayLike<number>, flatEnd = true): Float64Array {
  const d = slopes(at, v, flatEnd);
  const out = new Float64Array(to.length);
  let k = 0;
  for (let i = 0; i < to.length; i++) {
    while (k < at.length - 2 && to[i]! > at[k + 1]!) k++;
    const h = at[k + 1]! - at[k]!;
    const t = Math.min(1, Math.max(0, (to[i]! - at[k]!) / h));
    const [t2, t3] = [t * t, t * t * t];
    out[i] = (2 * t3 - 3 * t2 + 1) * v[k]! + (t3 - 2 * t2 + t) * h * d[k]! + (3 * t2 - 2 * t3) * v[k + 1]! + (t3 - t2) * h * d[k + 1]!;
  }
  return out;
}
/** The hour that the first value of the record's hourly lists belongs to. */
export const FIRST = 1;
/** Between two of an hourly list's values, or the last one for an hour past its end. */
export const hourly = (list: readonly number[], hour: number, first = FIRST) => {
  const at = Math.max(0, hour - first);
  const k = Math.min(list.length - 1, Math.floor(at));
  return list[k]! + ((list[k + 1] ?? list[k]!) - list[k]!) * Math.min(1, at - k);
};
