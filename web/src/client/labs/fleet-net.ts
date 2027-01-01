/**
 * San Antonio's streets, and the ways that the trucks of `gym play --ground san-antonio` take over them. The engine knows
 * how many metres of road lie between each plant and each site. They were measured along these same streets
 * (`tools/twin/ground_table.py`), so the shortest way found here is the one it counted, and `fleet.test.ts` holds each to
 * the engine's length. The engine counts from the place that a plant is registered at, and a truck is drawn from its gate, so
 * the two can take other streets for the first part of a drive. How long the drive takes is always the engine's.
 */
import { bytes, type Town } from "../../records";

/** Freeway, main road, ramp, any other street, and the step from a freeway to the street that its ramp ends on. */
export type Kind = 0 | 1 | 2 | 3 | 4;
/** Miles an hour, to share out a drive's time over its roads. The time itself is the engine's. */
const SPEED = [62, 42, 35, 27, 27, 12, 12];
/** A track of gravel to a site that no street of the map comes near, or from a plant to its street, after the kinds above. */
export const TRACK = 6;
export type Spot = readonly [x: number, y: number];
/** The place on the line from a to b that is nearest to a third, and how far it is from there. */
export const nearest = ([ax, ay]: Spot, [bx, by]: Spot, x: number, y: number): [Spot, number] => {
  const f = Math.min(1, Math.max(0, ((x - ax) * (bx - ax) + (y - ay) * (by - ay)) / ((bx - ax) ** 2 + (by - ay) ** 2 || 1)));
  const at: Spot = [ax + (bx - ax) * f, ay + (by - ay) * f];
  return [at, Math.hypot(at[0] - x, at[1] - y)];
};
/** A street from one of its ends to the other. */
export function lineOf(net: Net, i: number, node: number): Spot[] {
  const line: Spot[] = [[net.x[net.from[i]!]!, net.y[net.from[i]!]!]];
  for (let k = net.bend[i]!; k < net.bend[i + 1]!; k += 2) line.push([net.bends[k]!, net.bends[k + 1]!]);
  line.push([net.x[net.to[i]!]!, net.y[net.to[i]!]!]);
  return net.from[i] === node ? line : line.reverse();
}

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
export const back = (n: number) => (n & 1 ? -(n + 1) / 2 : n / 2);

export function* numbers(from: string | Uint8Array): Generator<number, void> {
  const data = typeof from === "string" ? bytes(from) : from;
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

/** Where a drive may come onto the streets: at which crossing, and the way there with the kind of each piece. */
export interface Start {
  node: number;
  /** Metres to that crossing. */
  gap: number;
  line: Spot[];
  kinds: number[];
  /** The street that the last part of it lies on, or -1. */
  street: number;
}
/** As the engine has it: from the registered place across to one crossing. */
export const registered = (net: Net, [node, gap, x, y]: Door): Start[] => [{ node, gap, line: [[x, y], [net.x[node]!, net.y[node]!]], kinds: [3, 3], street: -1 }];
/** As it is: along the plant's own drive to the nearest street, and by that to the crossing at either end of it. */
export function gateway(net: Net, out: readonly Spot[]): { drive: Spot[]; starts: Start[] } {
  const [x, y] = out.at(-1)!;
  let [at, off, street, bend]: [Spot, number, number, number] = [[x, y], 60, -1, 0];
  for (let i = 0; i < net.from.length; i++) {
    const a = net.from[i]!;
    // Nobody turns in from a freeway or its ramp, and most streets are too far off to look at closely.
    if (net.kind[i] === 0 || net.kind[i] === 2 || Math.hypot(net.x[a]! - x, net.y[a]! - y) > net.long[i]! * 1.01 + off) continue;
    const line = lineOf(net, i, a);
    for (let k = 1; k < line.length; k++) {
      const [spot, d] = nearest(line[k - 1]!, line[k]!, x, y);
      if (d < off) [at, off, street, bend] = [spot, d, i, k];
    }
  }
  if (street < 0) throw Error("No street near a plant's drive");
  const drive = [...out, at];
  const line = lineOf(net, street, net.from[street]!);
  const start = (node: number, rest: Spot[]): Start => {
    const all = [...drive, ...rest];
    const gap = all.reduce((sum, [bx, by], k) => sum + (k ? Math.hypot(bx - all[k - 1]![0], by - all[k - 1]![1]) : 0), 0);
    return { node, gap, line: all, kinds: all.map((_, k) => (k < drive.length ? TRACK : net.kind[street]!)), street };
  };
  return { drive, starts: [start(net.to[street]!, line.slice(bend)), start(net.from[street]!, line.slice(0, bend).reverse())] };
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
/** What it costs to go against the traffic, in lengths of the street, and through a joint of a freeway the wrong way, m. */
const [AGAINST, THROUGH] = [25, 4000];
/**
 * With `flow`, the bytes of `traffic.json`, trucks keep to the way that each road is driven, `back` on the ways that lead to
 * the start. Against it is dear and not forbidden, so that a gap in the map leaves no place without a way. `far` is then that cost.
 */
export function* shortest(net: Net, { start, list }: ReturnType<typeof meets>, starts: readonly Pick<Start, "node" | "gap">[], flow?: Uint8Array, back = false): Generator<void, Tree> {
  const far = new Float64Array(net.x.length).fill(Infinity);
  const by = new Int32Array(net.x.length).fill(-1);
  // A heap of places by distance. A place may be in it several times, and only the nearest counts.
  const heap: [far: number, at: number][] = [];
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
  for (const { node, gap } of starts) {
    if (gap >= far[node]!) continue;
    far[node] = gap;
    heap.push([gap, node]);
    up(heap.length - 1);
  }
  for (let steps = 1; heap.length; steps++) {
    const [d, a] = heap[0]!;
    const last = heap.pop()!;
    if (heap.length) down(last);
    if (d > far[a]!) continue;
    for (let k = start[a]!; k < start[a + 1]!; k++) {
      const i = list[k]!;
      const on = net.from[i] === a;
      const b = on ? net.to[i]! : net.from[i]!;
      const only = flow ? flow[i]! >> 6 : 0;
      const wrong = only > 0 && (only === 1) !== (on !== back);
      const there = d + net.long[i]! * (wrong ? AGAINST : 1) + (wrong && net.kind[i] === 4 ? THROUGH : 0);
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
  /** The kind of street that leads to each bend, as in `Net.kind`. */
  kind: Uint8Array;
  /** The streets that it takes, in their order from the plant. */
  roads: readonly number[];
  /** Metres. */
  long: number;
}
type Door = [node: number, gap: number, x: number, y: number];
/** From a plant to a site: out by one of the ways it may start, along the streets, and across to the site. */
export function way(net: Net, tree: Tree, starts: readonly Start[], site: Door): Way {
  const streets: number[] = [];
  let long = site[1];
  let at = site[0];
  for (let i = tree.by[at]!; i >= 0; i = tree.by[at]!) {
    streets.push(i);
    long += net.long[i]!;
    at = net.to[i] === at ? net.from[i]! : net.to[i]!;
  }
  const start = starts.find((s) => s.node === at && s.gap === tree.far[at]);
  if (!start) throw Error("No street leads there");
  const [x, y, t, kind] = [[start.line[0]![0]], [start.line[0]![1]], [0], [start.kinds[0]!]];
  const step = ([px, py]: Spot, what: number) => {
    const d = Math.hypot(px - x.at(-1)!, py - y.at(-1)!);
    if (!d) return;
    x.push(px);
    y.push(py);
    t.push(t.at(-1)! + d / SPEED[what]!);
    kind.push(what);
  };
  start.line.forEach((p, k) => step(p, start.kinds[k]!));
  for (const i of streets.reverse()) {
    for (const p of lineOf(net, i, at)) step(p, net.kind[i]!);
    at = net.from[i] === at ? net.to[i]! : net.from[i]!;
  }
  step([site[2], site[3]], 3);
  const time = t.at(-1)! || 1;
  const roads = start.street < 0 ? streets : [start.street, ...streets];
  return { x: Float32Array.from(x), y: Float32Array.from(y), t: Float32Array.from(t, (v) => v / time), kind: Uint8Array.from(kind), roads, long: long + start.gap };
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
