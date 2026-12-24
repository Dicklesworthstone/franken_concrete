/** Lines on the cement map, as ribbons that lie on the ground: tracks and rivers, for whatever runs along them. */
import type { Ground } from "./country-land";

export type Flat = [x: number, z: number];

/** A line of the record, x0, y0 and then steps in kilometres, as points of the map. */
export function onMap(ground: Ground, steps: number[], from = 0): Flat[] {
  const out: Flat[] = [];
  for (let i = from, x = 0, y = 0; i < steps.length; i += 2) out.push([ground.X((x += steps[i]!)), ground.Z((y += steps[i + 1]!))]);
  return out;
}

/** The same line with a point at least every `most` units, so that it follows the hills. */
export function fine(points: Flat[], most: number): Flat[] {
  const out = [points[0]!];
  for (let i = 1; i < points.length; i++) {
    const [a, b] = [points[i - 1]!, points[i]!];
    const n = Math.max(1, Math.ceil(Math.hypot(b[0] - a[0], b[1] - a[1]) / most));
    for (let j = 1; j <= n; j++) out.push([a[0] + ((b[0] - a[0]) * j) / n, a[1] + ((b[1] - a[1]) * j) / n]);
  }
  return out;
}

export interface Strips {
  /** Where each corner lies, the way across the ribbon there with its side (−1 or 1), and the corners of the triangles. */
  at: number[];
  aside: number[];
  index: number[];
  /** The line that each corner belongs to, and how much of that line lies before it, 0 to 1. */
  owner: number[];
  along: number[];
}

/** A ribbon along every line. The shader gives it its width. */
export function* strips(ground: Ground, lines: Flat[][]): Generator<void, Strips> {
  // Where just two lines meet, both take the direction across the joint, so that a wide ribbon runs on without a notch.
  const joints = new Map<string, Flat[]>();
  const joint = ([x, z]: Flat) => `${x.toFixed(4)} ${z.toFixed(4)}`;
  for (const own of lines)
    for (const [end, next] of [[own[0]!, own[1]!], [own.at(-1)!, own.at(-2)!]]) joints.set(joint(end!), [...(joints.get(joint(end!)) ?? []), next!]);
  const across = (own: Flat[], first: boolean) => {
    const met = joints.get(joint(first ? own[0]! : own.at(-1)!))!;
    const mine = first ? own[1]! : own.at(-2)!;
    return met.length === 2 ? met.find((p) => p !== mine) : undefined;
  };
  const unit = (a: Flat, b: Flat) => {
    const d = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
    return [(b[0] - a[0]) / d, (b[1] - a[1]) / d] as const;
  };
  const out: Strips = { at: [], aside: [], index: [], owner: [], along: [] };
  for (const [i, own] of lines.entries()) {
    const points = fine(own, 0.8);
    const gone = [0];
    for (let k = 1; k < points.length; k++) gone.push(gone[k - 1]! + Math.hypot(points[k]![0] - points[k - 1]![0], points[k]![1] - points[k - 1]![1]));
    points.forEach(([x, z], k) => {
      const [a, b] = [points[k - 1] ?? across(own, true), points[k + 1] ?? across(own, false)];
      const come = a ? unit(a, [x, z]) : unit([x, z], b!);
      const go = b ? unit([x, z], b) : come;
      // Wider at a bend, so that the ribbon keeps its width on both sides of it, but never more than half as wide again.
      const [sx, sz] = [come[0] + go[0], come[1] + go[1]];
      const s = Math.hypot(sx, sz) || 1;
      const bend = Math.min(1.5, 2 / s);
      const [nx, nz] = [(-sz / s) * bend, (sx / s) * bend];
      const v = out.at.length / 3;
      const y = ground.at(x, z) + 0.2;
      for (const side of [-1, 1]) {
        out.at.push(x, y, z);
        out.aside.push(nx, nz, side);
        out.owner.push(i);
        out.along.push(gone[k]! / (gone.at(-1) || 1));
      }
      if (k) out.index.push(v - 2, v - 1, v, v, v - 1, v + 1);
    });
    if (i % 200 === 199) yield;
  }
  return out;
}
