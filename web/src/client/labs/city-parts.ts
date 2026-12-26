/**
 * The larger buildings of the record. Each is one or more outlines with a height: a tower on a wider foot is a box of its
 * own that stands through the foot. Their walls often lie in one plane, and two walls there would fight over which is
 * seen. So of any that do, only the tallest is kept, from its roof down to the street.
 */
import { points } from "../../records";
import type { XY } from "./city-ground";

/** How far apart two walls must be to count as two, m. */
export const APART = 0.1;

export interface Building {
  /** The street it stands on, and the lowest its walls must reach, m above the map's floor. */
  base: number;
  low: number;
  /** Height of its highest part over the street, m. */
  high: number;
  /** The middle of its widest outline. */
  x: number;
  y: number;
}
export interface Part {
  /** Its outline, against the clock as seen from above. */
  ring: XY[];
  /** Height over the street, m. */
  high: number;
  building: Building;
  /** What is left of its walls, and how far round the outline each begins, m. */
  walls: { a: XY; b: XY; from: number }[];
}

export function within([x, y]: XY, v: readonly XY[]) {
  let hit = false;
  for (let i = 0, k = v.length - 1; i < v.length; k = i++) {
    const [[ax, ay], [bx, by]] = [v[k]!, v[i]!];
    if (ay > y !== by > y && x < ((bx - ax) * (y - ay)) / (by - ay) + ax) hit = !hit;
  }
  return hit;
}
/** What an outline goes round, m²; less than nothing where it goes with the clock. */
export const area = (v: readonly XY[]) => v.reduce((a, [x, y], i) => a + x * v[(i + 1) % v.length]![1] - v[(i + 1) % v.length]![0] * y, 0) / 2;

/** The stretch of the wall from `a` to `b`, in meters along it, where the one from `c` to `d` faces the same way in its plane. */
export function shared(a: XY, b: XY, c: XY, d: XY): [from: number, to: number] | undefined {
  const l = Math.hypot(b[0] - a[0], b[1] - a[1]);
  const [ux, uy] = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
  const along = (p: XY) => (p[0] - a[0]) * ux + (p[1] - a[1]) * uy;
  const off = (p: XY) => (p[1] - a[1]) * ux - (p[0] - a[0]) * uy;
  const [s0, s1, o0] = [along(c), along(d), off(c)];
  if (s1 - s0 < 0.1) return;
  let [from, to] = [Math.max(0, s0), Math.min(l, s1)];
  const lean = (off(d) - o0) / (s1 - s0);
  if (Math.abs(lean) < 1e-9) {
    if (Math.abs(o0) > APART) return;
  } else {
    const [u, v] = [s0 - (o0 + APART) / lean, s0 - (o0 - APART) / lean];
    from = Math.max(from, Math.min(u, v));
    to = Math.min(to, Math.max(u, v));
  }
  return to - from > 0.05 ? [from, to] : undefined;
}

export function* parts(towers: readonly number[][], land: (x: number, y: number) => number): Generator<void, Part[]> {
  const all: (Omit<Part, "building"> & { building?: Building; area: number; box: readonly [number, number, number, number] })[] = [];
  for (const [i, t] of towers.entries()) {
    const ring: XY[] = points(t, 1);
    if (area(ring) < 0) ring.reverse();
    const [xs, ys] = [ring.map((p) => p[0]), ring.map((p) => p[1])];
    const box = [Math.min(...xs) - APART, Math.min(...ys) - APART, Math.max(...xs) + APART, Math.max(...ys) + APART] as const;
    all.push({ ring, high: t[0]!, area: area(ring), box, walls: [] });
    if (i % 300 === 299) yield;
  }

  /* ---------- Which of them touch ---------- */
  const squares = new Map<string, number[]>();
  all.forEach(({ box }, i) => {
    for (let x = Math.floor(box[0] / 64); x <= box[2] / 64; x++)
      for (let y = Math.floor(box[1] / 64); y <= box[3] / 64; y++) {
        const some = squares.get(`${x},${y}`);
        if (some) some.push(i);
        else squares.set(`${x},${y}`, [i]);
      }
  });
  const near = all.map(() => new Set<number>());
  let n = 0;
  for (const some of squares.values()) {
    if (++n % 60 === 0) yield;
    for (const i of some)
      for (const k of some) {
        const [p, q] = [all[i]!.box, all[k]!.box];
        if (i !== k && p[0] < q[2] && q[0] < p[2] && p[1] < q[3] && q[1] < p[3]) near[i]!.add(k);
      }
  }

  /* ---------- Which are one building ---------- */
  const order = all.map((_, i) => i).sort((a, b) => all[b]!.area - all[a]!.area || a - b);
  for (const i of order) {
    const own = all[i]!;
    const [x, y] = [0, 1].map((k) => own.ring.reduce((sum, p) => sum + p[k]!, 0) / own.ring.length) as [number, number];
    // Drawn in a little, so that corners it shares with the wider one count as inside.
    const marks: XY[] = [[x, y], ...own.ring.map(([px, py]): XY => [px + (x - px) * 0.1, py + (y - py) * 0.1])];
    const wider = [...near[i]!].filter((k) => all[k]!.building && marks.filter((p) => within(p, all[k]!.ring)).length > marks.length / 2);
    const foot = wider.sort((a, b) => all[b]!.area - all[a]!.area)[0];
    const feet = own.ring.map(([px, py]) => land(px, py));
    if (foot === undefined) own.building = { base: feet.reduce((a, b) => a + b) / feet.length, low: Math.min(...feet) - 1, high: own.high, x, y };
    else {
      const b = (own.building = all[foot]!.building!);
      b.low = Math.min(b.low, ...feet.map((h) => h - 1));
      b.high = Math.max(b.high, own.high);
    }
    if (++n % 40 === 0) yield;
  }

  /* ---------- What is left of each wall ---------- */
  const top = (i: number) => all[i]!.building!.base + all[i]!.high;
  for (const [i, own] of all.entries()) {
    const over = [...near[i]!].filter((k) => top(k) > top(i) || (top(k) === top(i) && k < i));
    let from = 0;
    own.ring.forEach((a, e) => {
      const b = own.ring[(e + 1) % own.ring.length]!;
      const l = Math.hypot(b[0] - a[0], b[1] - a[1]);
      if (l < 0.1) return;
      const at = (s: number): XY => [a[0] + ((b[0] - a[0]) * s) / l, a[1] + ((b[1] - a[1]) * s) / l];
      const gone = over.flatMap((k) => all[k]!.ring.flatMap((c, f, ring) => [shared(a, b, c, ring[(f + 1) % ring.length]!) ?? []])).filter((s) => s.length) as [number, number][];
      let s = 0;
      for (const [u, v] of [...gone.sort((p, q) => p[0] - q[0]), [l, l] as const]) {
        if (u - s > 0.05) own.walls.push({ a: at(s), b: at(u), from: from + s });
        s = Math.max(s, v);
      }
      from += l;
    });
    if (i % 40 === 39) yield;
  }
  return all as Part[];
}
