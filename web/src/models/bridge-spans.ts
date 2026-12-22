/**
 * The families of span in Pittsburgh as planes of nodes and members: girders, trusses over and under the road, tied and
 * trussed arches, arches under the road, chains and cables. x is the distance along the bridge and y the height in the
 * map's metres. Each comes with its supports and the weight of its floor, ready for a frame solver.
 */
import { bars, boxed, Frame, laced, pinned, plated, round, type Section } from "./bridge-plane";
import type { Span } from "./bridge-types";

/** Height of the road at a place along the bridge. */
export type Rise = (x: number) => number;
/** From the road down to the middle of the floor. */
const FLOOR = 0.9;
const sum = (v: number[]) => v.reduce((a, b) => a + b, 0);

/** Both lenses of Smithfield Street: 26 panels of 27 ft 7 5/8 in. */
const LENSES = 219.004;
export const lengthOf = (s: Span): number => (s.as === "lens" ? LENSES : s.as === "sling" ? s.main + 2 * s.side : Array.isArray(s.long) ? sum(s.long) : s.long);

/** Weight of floor on each plane, kg/m, for a deck `wide` metres across on `planes` planes. */
export const floorLoad = (wide: number, planes: number) => (wide * 560) / planes;

export interface Built {
  frame: Frame;
  /** Where piers stand, and how high the masonry comes: x, y. */
  seats: [x: number, y: number][];
  /** Nodes joined to the same node of the next plane by struts, in order along the bridge. */
  braces: number[];
}

export function buildSpan(s: Span, x0: number, road: Rise, z: number, load: number): Built {
  const f = new Frame(z);
  const seats: [number, number][] = [];
  const braces: number[] = [];
  const at = (from: number, long: number, n: number) => Array.from({ length: n + 1 }, (_, k) => from + (long * k) / n);

  switch (s.as) {
    case "girders": {
      let x = x0;
      const nodes: number[] = [];
      const deepAt = (t: number) => s.deep + (s.haunch ?? 0) * Math.max(0, 1 - Math.min(t, 1 - t) * 3.4) ** 1.4;
      s.long.forEach((long, k) => {
        const n = s.haunch ? 12 : 6;
        for (let i = k ? 1 : 0; i <= n; i++) {
          const [t, q] = [i / n, x + (long * i) / n];
          // No haunch at the two ends of the whole run.
          const end = (k === 0 && t < 0.5) || (k === s.long.length - 1 && t > 0.5);
          const d = end ? s.deep : deepAt(t);
          const node = f.node(q, road(q) - 0.25 - d / 2);
          nodes.push(node);
          if (i === 0 || i === n) {
            f.rest(node, k === 0 && i === 0, true);
            seats.push([q, road(q) - 0.25 - d]);
          }
        }
        x += long;
      });
      f.deck = nodes;
      const deep = (i: number) => 2 * (road(f.nodes[i]![0]) - 0.25 - f.nodes[i]![1]);
      f.chain(nodes, (k) => plated("girder", (deep(nodes[k]!) + deep(nodes[k + 1]!)) / 2, 0.5, 0.016, 0.045));
      break;
    }

    case "through": {
      const xs = at(x0, s.long, s.panels);
      const n = s.panels;
      const low = xs.map((x) => f.node(x, road(x) - FLOOR));
      // Level if the ends are as high as the middle; else an arc through both.
      const high = (k: number) => s.high - (s.high - s.end) * ((k - n / 2) / (n / 2 - 1)) ** 2;
      const top = xs.map((x, k) => (k === 0 || k === n ? -1 : f.node(x, road(x) + high(k))));
      const chord = boxed("chord", 0.5, 0.5, 0.022);
      const web = laced("diagonal", 0.36, 0.36, 0.016);
      f.chain(low, bars("chord", 4, 0.3, 0.035, 0.46));
      f.join(low[0]!, top[1]!, chord);
      f.join(top[n - 1]!, low[n]!, chord);
      f.chain(top.slice(1, n), chord);
      for (let k = 1; k < n; k++) f.join(top[k]!, low[k]!, laced("post", 0.34, 0.34, 0.012));
      for (let k = 1; k < n - 1; k++) {
        const down = () => f.join(top[k]!, low[k + 1]!, web);
        const up = () => f.join(low[k]!, top[k + 1]!, web);
        const off = k + 0.5 - n / 2;
        if (s.web === "warren") k % 2 ? up() : down();
        else {
          // Pratt: diagonals fall toward the middle, and cross where a passing load can turn them round.
          const both = off === 0 || (s.crossed === true && Math.abs(off) < n / 7);
          if (off < 0 || both) down();
          if (off > 0 || both) up();
        }
      }
      if (s.high > 6) braces.push(...top.slice(1, n));
      f.deck = low;
      f.rest(low[0]!, true, true);
      f.rest(low[n]!, false, true);
      for (const x of [x0, x0 + s.long]) seats.push([x, road(x) - FLOOR - 0.5]);
      break;
    }

    case "tied": {
      const xs = at(x0, s.long, s.panels);
      const n = s.panels;
      const every = s.every ?? 1;
      const tie = xs.map((x) => f.node(x, road(x) - (s.truss ? FLOOR : s.tie / 2)));
      const rise = (k: number) => 4 * s.rise * (k / n) * (1 - k / n);
      const ribs = [tie[0]!];
      for (let k = every; k < n; k += every) ribs.push(f.node(xs[k]!, road(xs[k]!) + rise(k)));
      ribs.push(tie[n]!);
      f.chain(ribs, boxed("rib", s.rib[0], s.rib[1], 0.05));
      for (let i = 1; i < ribs.length - 1; i++) {
        f.join(ribs[i]!, tie[i * every]!, round("hanger", 0.09, 4));
        if (rise(i * every) > 7) braces.push(ribs[i]!);
      }
      f.deck = tie;
      if (s.truss) {
        const low = xs.map((x) => f.node(x, road(x) - FLOOR - s.truss!));
        f.chain(tie, boxed("tie", 0.8, 0.8, 0.045));
        f.chain(low, boxed("tie", 0.7, 0.7, 0.03));
        const web = boxed("diagonal", 0.45, 0.4, 0.016);
        for (let k = 0; k <= n; k++) {
          f.join(tie[k]!, low[k]!, k % n ? laced("post", 0.35, 0.4, 0.014) : boxed("post", 1.4, 1.1, 0.04));
          if (k < n) k % 2 ? f.join(low[k]!, tie[k + 1]!, web) : f.join(tie[k]!, low[k + 1]!, web);
        }
        f.rest(low[0]!, true, true);
        f.rest(low[n]!, false, true);
        for (const x of [x0, x0 + s.long]) seats.push([x, road(x) - FLOOR - 0.5 - s.truss]);
      } else {
        f.chain(tie, plated("tie", s.tie, 0.9, 0.03, 0.07));
        f.rest(tie[0]!, true, true);
        f.rest(tie[n]!, false, true);
        for (const x of [x0, x0 + s.long]) seats.push([x, road(x) - s.tie]);
      }
      break;
    }

    case "ribbed": {
      const xs = at(x0, s.long, s.panels);
      const n = s.panels;
      const tie = xs.map((x) => f.node(x, road(x) - FLOOR));
      const curve = (k: number) => 4 * (k / n) * (1 - k / n);
      const slope = (k: number) => Math.atan((4 * (s.rise - s.end) * (1 - (2 * k) / n)) / s.long);
      const outer = (k: number) => s.end + (s.rise - s.end) * curve(k);
      // Ribs that stand on end posts keep both chords; ones that come to a point drop the lower one near the end.
      const inner = (k: number) => (s.end ? (s.rise - s.deep) * curve(k) : outer(k) - s.deep / Math.cos(slope(k)));
      const chord = boxed("rib", 0.75, 0.75, 0.03);
      const web = laced("diagonal", 0.4, 0.4, 0.016);
      const out = xs.map((x, k) => (k % n === 0 && !s.end ? tie[k]! : f.node(x, road(x) + outer(k))));
      const inn = xs.map((x, k) => (k % n === 0 ? tie[k]! : inner(k) < 1 ? -1 : f.node(x, road(x) + inner(k))));
      f.chain(out, chord);
      f.chain(
        inn.filter((i) => i >= 0),
        chord,
      );
      for (let k = 0; k <= n; k++) {
        const [o, i] = [out[k]!, inn[k]!];
        if (i >= 0 && o !== i) f.join(o, i, laced("post", 0.45, 0.45, 0.018));
        if (k % n) {
          f.join(i >= 0 ? i : o, tie[k]!, s.end ? laced("hanger", 0.3, 0.3, 0.01) : round("hanger", 0.075, 4));
          if (outer(k) > 9) braces.push(o);
        }
        if (k === n) break;
        // Web members run down toward the crown from either end.
        const [p, q] = k < n / 2 ? [o, inn[k + 1]!] : [i, out[k + 1]!];
        if (p >= 0 && q >= 0 && p !== tie[k] && q !== tie[k + 1]) f.join(p, q, web);
        else if (s.end) f.join(p, q, web);
      }
      f.chain(tie, bars("tie", 6, 0.4, 0.05, 0.6));
      f.deck = tie;
      f.rest(tie[0]!, true, true);
      f.rest(tie[n]!, false, true);
      for (const x of [x0, x0 + s.long]) seats.push([x, road(x) - FLOOR - 0.8]);
      break;
    }

    case "sling": {
      const [m, e] = s.panels;
      const wire = s.chain === "wire";
      const xs = [...at(x0, s.side, e), ...at(x0 + s.side, s.main, m).slice(1), ...at(x0 + s.side + s.main, s.side, e).slice(1)];
      const [ta, tb, last] = [e, e + m, xs.length - 1];
      const mid = x0 + s.side + s.main / 2;
      const girder = xs.map((x) => f.node(x, road(x) + 0.9 - s.deep / 2));
      const lowest = road(mid) + s.low;
      const top = lowest + s.sag;
      // One cable tension all along: the side spans hang on the same curvature as the main one.
      const c = (4 * s.sag) / (s.main * s.main);
      const chain = xs.map((x, k) => {
        // A chain ends on the girder it squeezes; wire cables go on to anchorages in the ground.
        if (k === 0 || k === last) return wire ? f.node(x, road(x) + 0.9) : girder[k]!;
        if (k >= ta && k <= tb) return f.node(x, lowest + c * (x - mid) ** 2);
        const u = (k < ta ? x - x0 : xs[last]! - x) / s.side;
        const end = road(k < ta ? x0 : xs[last]!) + (wire ? 0.9 : 0);
        return f.node(x, end + (top - end) * u - c * s.side * s.side * u * (1 - u));
      });
      f.chain(chain, pinned(wire ? round("cable", 0.36) : bars("cable", 9, 0.3556, 0.05, 0.72)));
      f.chain(girder, plated("girder", s.deep, 0.6, 0.03, 0.06));
      xs.forEach((_, k) => {
        if (k === 0 || k === last || k === ta || k === tb) return;
        const [p, q] = [chain[k]!, girder[k]!];
        if (f.nodes[p]![1] - f.nodes[q]![1] > 0.35) f.join(p, q, pinned(wire ? round("hanger", 0.05, 4) : bars("hanger", 2, 0.1, 0.03, 0.16)));
      });
      for (const k of [ta, tb]) {
        const y0 = road(xs[k]!) - s.deep - 1.2;
        const y1 = f.nodes[chain[k]!]![1];
        const base = f.node(xs[k]!, y0);
        const legs = 5;
        let from = base;
        for (let i = 1; i <= legs; i++) {
          const to = i === legs ? chain[k]! : f.node(xs[k]!, y0 + ((y1 - y0) * i) / legs);
          f.join(from, to, boxed("tower", 1.9 - i * 0.12, 1.15, 0.05));
          from = to;
        }
        f.rest(base, true, true, true);
        f.rest(girder[k]!, k === ta, true);
        seats.push([xs[k]!, y0]);
      }
      for (const k of [0, last]) {
        f.rest(girder[k]!, false, true);
        if (wire) f.rest(chain[k]!, true, true);
        seats.push([xs[k]!, road(xs[k]!) + 0.9 - s.deep]);
      }
      f.deck = girder;
      break;
    }

    case "under": {
      const xs = [x0];
      const depth = [s.at[0]!];
      const stands = new Set([0]);
      s.long.forEach((long, k) => {
        const [a, b, n] = [s.at[k]!, s.at[k + 1]!, s.panels[k]!];
        for (let i = 1; i <= n; i++) {
          const [p, q] = [Math.max(0, 1 - (i / n) * 2.25), Math.max(0, 1 - (1 - i / n) * 2.25)];
          xs.push(xs.at(-1)! + long / n);
          depth.push(s.deep + (a - s.deep) * p * p + (b - s.deep) * q * q);
        }
        stands.add(xs.length - 1);
      });
      const n = xs.length - 1;
      const top = xs.map((x) => f.node(x, road(x) - FLOOR));
      const low = xs.map((x, k) => f.node(x, road(x) - FLOOR - depth[k]!));
      f.chain(top, boxed("chord", 0.62, 0.62, 0.03));
      f.chain(low, boxed("chord", 0.66, 0.62, 0.036));
      const web = laced("diagonal", 0.42, 0.44, 0.03);
      for (let k = 0; k <= n; k++) {
        f.join(top[k]!, low[k]!, laced("post", 0.4, 0.44, stands.has(k) ? 0.05 : 0.02));
        if (k < n) k % 2 ? f.join(low[k]!, top[k + 1]!, web) : f.join(top[k]!, low[k + 1]!, web);
        if (stands.has(k)) {
          f.rest(low[k]!, k === 0, true);
          seats.push([xs[k]!, road(xs[k]!) - FLOOR - depth[k]! - 0.4]);
        }
        braces.push(low[k]!);
      }
      f.deck = top;
      break;
    }

    case "spandrel": {
      const xs = at(x0, s.long, s.panels);
      const n = s.panels;
      const deck = xs.map((x) => f.node(x, road(x) - FLOOR));
      const crown = road(x0 + s.long / 2) - s.gap;
      const [a, b] = [x0 + s.pier / 2, x0 + s.long - s.pier / 2];
      const rib = [f.node(a, crown - s.rise)];
      xs.forEach((x, k) => {
        if (x <= a + 0.5 || x >= b - 0.5) return;
        const t = ((x - a) / (b - a)) * 2 - 1;
        const r = f.node(x, crown - s.rise * t * t);
        rib.push(r);
        f.join(deck[k]!, r, pinned(boxed("post", 0.36, 0.4, 0.014)));
        braces.push(r);
      });
      rib.push(f.node(b, crown - s.rise));
      f.chain(rib, boxed("rib", 1.5, 0.8, 0.032));
      f.chain(deck, plated("girder", 1.0, 0.36, 0.014, 0.024));
      f.rest(rib[0]!, true, true);
      f.rest(rib.at(-1)!, true, true);
      f.rest(deck[0]!, false, true);
      f.rest(deck[n]!, false, true);
      f.deck = deck;
      for (const x of [x0, x0 + s.long]) seats.push([x, crown - s.rise]);
      break;
    }

    case "arch": {
      const n = 14;
      const crown = road(x0 + s.long / 2) - 0.9;
      const rib = at(x0, s.long, n).map((x, k) => f.node(x, crown - s.rise * ((2 * k) / n - 1) ** 2));
      const thick = Math.max(0.5, s.long / 40);
      // One metre's width of the barrel, in concrete.
      const stone: Section = { kind: "rib", area: thick, inertia: thick ** 3 / 12, mass: thick * 2400, deep: thick, wide: 1 };
      f.modulus = 26e9;
      f.chain(rib, stone);
      f.rest(rib[0]!, true, true, true);
      f.rest(rib[n]!, true, true, true);
      f.deck = rib;
      for (const x of [x0, x0 + s.long]) seats.push([x, crown - s.rise]);
      break;
    }

    case "lens":
      throw Error("The lenses are built in bridge-smithfield.ts");
  }
  f.floor(load);
  return { frame: f, seats, braces };
}
