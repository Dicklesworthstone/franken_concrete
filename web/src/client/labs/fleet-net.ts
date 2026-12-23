/**
 * San Antonio's streets, and the ways that the trucks of `gym play --ground san-antonio` take over them. The engine knows
 * how many metres of road lie between each plant and each site. They were measured along these same streets
 * (`tools/twin/ground_table.py`), so the shortest way found here is the one it counted, and `copy.test.ts` holds each to
 * the engine's length.
 */
import { bytes, type Town } from "../../records";

/** Freeway, main road, ramp, any other street, and the step from a freeway to the street that its ramp ends on. */
export type Kind = 0 | 1 | 2 | 3 | 4;
/** Miles an hour, to share out a drive's time over its roads. The time itself is the engine's. */
const SPEED = [62, 42, 35, 27, 27];

export interface Net {
  /** Metres east and north of every end and crossing. */
  x: Float32Array;
  y: Float32Array;
  /** The streets between them: where each starts and ends, its kind, and its length in metres. */
  from: Uint32Array;
  to: Uint32Array;
  kind: Uint8Array;
  long: Float32Array;
  /** The bends of street `i` lie in `bends` from `bend[i]` to `bend[i + 1]`, two numbers each. */
  bend: Uint32Array;
  bends: Float32Array;
}
const back = (n: number) => (n & 1 ? -(n + 1) / 2 : n / 2);

function* numbers(text: string): Generator<number, void> {
  const data = bytes(text);
  for (let i = 0; i < data.length; ) {
    let [n, power] = [0, 1];
    for (;;) {
      const b = data[i++]!;
      n += (b & 127) * power;
      if (b < 128) break;
      power *= 128;
    }
    yield n;
  }
}

/** Unpacks what `data/make.py` packed. */
export function* unpack(town: Pick<Town, "nodes" | "links" | "fine">): Generator<void, Net> {
  const [xs, ys]: [number[], number[]] = [[], []];
  let [x, y] = [0, 0];
  const nodes = numbers(town.nodes);
  for (let a = nodes.next(); !a.done; a = nodes.next()) {
    xs.push((x += back(a.value)));
    ys.push((y += back(nodes.next().value as number)));
  }
  yield;
  const links = numbers(town.links);
  const next = () => links.next().value as number;
  const [from, to, kind, long]: [number[], number[], number[], number[]] = [[], [], [], []];
  const [bend, bends]: [number[], number[]] = [[0], []];
  let a = 0;
  for (let first = links.next(); !first.done; first = links.next()) {
    a += first.value;
    const b = a + back(next());
    const what = next();
    const more = back(next()) / 10;
    let [px, py, flat] = [xs[a]!, ys[a]!, 0];
    for (let k = Math.floor(what / 5); k > 0; k--) {
      const [qx, qy] = [px + back(next()), py + back(next())];
      flat += Math.hypot(qx - px, qy - py);
      bends.push(qx * town.fine, qy * town.fine);
      [px, py] = [qx, qy];
    }
    flat += Math.hypot(xs[b]! - px, ys[b]! - py);
    from.push(a);
    to.push(b);
    kind.push(what % 5);
    long.push(Math.max(0, flat * town.fine + more));
    bend.push(bends.length);
    if (from.length % 4000 === 0) yield;
  }
  return {
    x: Float32Array.from(xs, (v) => v * town.fine),
    y: Float32Array.from(ys, (v) => v * town.fine),
    from: Uint32Array.from(from),
    to: Uint32Array.from(to),
    kind: Uint8Array.from(kind),
    long: Float32Array.from(long),
    bend: Uint32Array.from(bend),
    bends: Float32Array.from(bends),
  };
}

/** The shortest way from one place to every other: how far each is, and the street that leads to it. */
export interface Tree {
  far: Float64Array;
  by: Int32Array;
}
/** For each place, the streets that meet there. */
export function meets(net: Net): { start: Uint32Array; list: Uint32Array } {
  const start = new Uint32Array(net.x.length + 1);
  for (const end of [net.from, net.to]) for (const a of end) start[a + 1]!++;
  for (let i = 1; i < start.length; i++) start[i]! += start[i - 1]!;
  const fill = start.slice();
  const list = new Uint32Array(net.from.length * 2);
  for (let i = 0; i < net.from.length; i++) {
    list[fill[net.from[i]!]!++] = i;
    list[fill[net.to[i]!]!++] = i;
  }
  return { start, list };
}
export function* shortest(net: Net, { start, list }: ReturnType<typeof meets>, root: number): Generator<void, Tree> {
  const far = new Float64Array(net.x.length).fill(Infinity);
  const by = new Int32Array(net.x.length).fill(-1);
  // A heap of places by distance. A place may be in it several times, and only the nearest counts.
  const heap: [far: number, at: number][] = [[0, root]];
  far[root] = 0;
  const up = (i: number) => {
    const it = heap[i]!;
    while (i > 0) {
      const p = (i - 1) >> 1;
      if (heap[p]![0] <= it[0]) break;
      heap[i] = heap[p]!;
      i = p;
    }
    heap[i] = it;
  };
  const down = (it: [number, number]) => {
    let i = 0;
    for (;;) {
      let c = 2 * i + 1;
      if (c >= heap.length) break;
      if (c + 1 < heap.length && heap[c + 1]![0] < heap[c]![0]) c++;
      if (heap[c]![0] >= it[0]) break;
      heap[i] = heap[c]!;
      i = c;
    }
    heap[i] = it;
  };
  for (let steps = 1; heap.length; steps++) {
    const [d, a] = heap[0]!;
    const last = heap.pop()!;
    if (heap.length) down(last);
    if (d > far[a]!) continue;
    for (let k = start[a]!; k < start[a + 1]!; k++) {
      const i = list[k]!;
      const b = net.from[i] === a ? net.to[i]! : net.from[i]!;
      const there = d + net.long[i]!;
      if (there >= far[b]!) continue;
      far[b] = there;
      by[b] = i;
      heap.push([there, b]);
      up(heap.length - 1);
    }
    if (steps % 6000 === 0) yield;
  }
  return { far, by };
}

/** A way over the ground: metres east and north of each bend, and the share of the drive's time that has gone by there. */
export interface Way {
  x: Float32Array;
  y: Float32Array;
  t: Float32Array;
  /** Metres. */
  long: number;
}
type Door = [node: number, gap: number, x: number, y: number];
/** From a plant to a site: across to the nearest street, along the streets, and in at the gate. */
export function way(net: Net, tree: Tree, plant: Door, site: Door): Way {
  const streets: [i: number, forward: boolean][] = [];
  for (let at = site[0]; at !== plant[0]; ) {
    const i = tree.by[at]!;
    if (i < 0) throw Error("No street leads there");
    const forward = net.to[i] === at;
    streets.push([i, forward]);
    at = forward ? net.from[i]! : net.to[i]!;
  }
  const [x, y, t] = [[plant[2]], [plant[3]], [0]];
  const step = (px: number, py: number, time: number) => {
    if (px === x.at(-1) && py === y.at(-1)) return void (t[t.length - 1] = time);
    x.push(px);
    y.push(py);
    t.push(time);
  };
  let time = plant[1] / SPEED[3]!;
  step(net.x[plant[0]]!, net.y[plant[0]]!, time);
  for (const [i, forward] of streets.reverse()) {
    const line: [number, number][] = [];
    for (let k = net.bend[i]!; k < net.bend[i + 1]!; k += 2) line.push([net.bends[k]!, net.bends[k + 1]!]);
    if (!forward) line.reverse();
    const end = forward ? net.to[i]! : net.from[i]!;
    line.push([net.x[end]!, net.y[end]!]);
    const took = net.long[i]! / SPEED[net.kind[i]!]!;
    const gone: number[] = [];
    let [px, py, flat] = [x.at(-1)!, y.at(-1)!, 0];
    for (const [qx, qy] of line) {
      gone.push((flat += Math.hypot(qx - px, qy - py)));
      [px, py] = [qx, qy];
    }
    line.forEach(([qx, qy], k) => step(qx, qy, time + took * (flat ? gone[k]! / flat : 1)));
    time += took;
  }
  time += site[1] / SPEED[3]!;
  step(site[2], site[3], time);
  return { x: Float32Array.from(x), y: Float32Array.from(y), t: Float32Array.from(t, (v) => v / time), long: plant[1] + tree.far[site[0]]! + site[1] };
}

/** Where a drive has got to after a share of its time, and which way it heads, as metres and a unit step. */
export function along(w: Way, share: number, out: { x: number; y: number; dx: number; dy: number }) {
  const n = w.t.length;
  let [a, b] = [0, n - 1];
  while (b - a > 1) {
    const m = (a + b) >> 1;
    if (w.t[m]! <= share) a = m;
    else b = m;
  }
  const k = Math.min(1, Math.max(0, (share - w.t[a]!) / (w.t[b]! - w.t[a]! || 1)));
  const [dx, dy] = [w.x[b]! - w.x[a]!, w.y[b]! - w.y[a]!];
  const d = Math.hypot(dx, dy) || 1;
  out.x = w.x[a]! + dx * k;
  out.y = w.y[a]! + dy * k;
  out.dx = dx / d;
  out.dy = dy / d;
  return out;
}
