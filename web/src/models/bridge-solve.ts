/**
 * A plane frame solved by direct stiffness: three movements a node, axial force and bending in every member, and a
 * banded Cholesky factor. It proves that each plane in the bridge files stands up, and drives their photographs; the
 * site's own solver reads the same planes through `arrays`.
 *
 * Its job is to size the members, for a bridge at rest. Traffic, and all that moves, is `physics/src/bridge.rs`.
 */
import type { Plane } from "./bridge-plane";

/** m/s2. */
export const G = 9.80665;

export interface Answer {
  /** Along (m), up (m) and turn (rad) of each node. */
  move: Float64Array;
  /** Axial force in each member, N, tension positive. */
  force: Float64Array;
  /** The larger end moment in each member, N m. */
  moment: Float64Array;
}

export class Solver {
  private readonly order: Int32Array;
  private readonly band: number;
  private readonly factor: Float64Array;
  private readonly size: number;
  private readonly held: Uint8Array;
  private readonly geometry: { l: number; c: number; s: number }[];

  constructor(readonly plane: Plane) {
    const n = plane.nodes.length;
    // Numbered from one end of the bridge to the other, so that the matrix stays a narrow band.
    const along = [...plane.nodes.keys()].sort((a, b) => plane.nodes[a]![0] - plane.nodes[b]![0] || plane.nodes[a]![1] - plane.nodes[b]![1]);
    this.order = new Int32Array(n);
    along.forEach((node, k) => (this.order[node] = k));
    let reach = 0;
    for (const m of plane.members) reach = Math.max(reach, Math.abs(this.order[m.i]! - this.order[m.j]!));
    this.band = reach * 3 + 3;
    this.size = n * 3;
    this.held = new Uint8Array(this.size);
    for (const s of plane.supports) {
      const k = this.order[s.node]! * 3;
      if (s.x) this.held[k] = 1;
      if (s.y) this.held[k + 1] = 1;
      if (s.turn) this.held[k + 2] = 1;
    }
    this.geometry = plane.members.map((m) => {
      const [a, b] = [plane.nodes[m.i]!, plane.nodes[m.j]!];
      const l = Math.hypot(b[0] - a[0], b[1] - a[1]);
      return { l, c: (b[0] - a[0]) / l, s: (b[1] - a[1]) / l };
    });
    // Lower band, row by row: K[i][j] sits at i * band + (j - i + band - 1).
    const w = this.band;
    const K = new Float64Array(this.size * w);
    const add = (i: number, j: number, v: number) => {
      if (j <= i) K[i * w + j - i + w - 1] = K[i * w + j - i + w - 1]! + v;
    };
    plane.members.forEach((m, e) => {
      const { l, c, s } = this.geometry[e]!;
      const EA = (plane.modulus * m.area) / l;
      const EI = plane.modulus * m.inertia;
      const [p, q, r] = [(12 * EI) / l ** 3, (6 * EI) / l ** 2, (4 * EI) / l];
      const local = [
        [EA, 0, 0, -EA, 0, 0],
        [0, p, q, 0, -p, q],
        [0, q, r, 0, -q, r / 2],
        [-EA, 0, 0, EA, 0, 0],
        [0, -p, -q, 0, p, -q],
        [0, q, r / 2, 0, -q, r],
      ];
      const T = [
        [c, s, 0],
        [-s, c, 0],
        [0, 0, 1],
      ];
      const at = [this.order[m.i]! * 3, this.order[m.j]! * 3];
      for (let a = 0; a < 6; a++)
        for (let b = 0; b < 6; b++) {
          let v = 0;
          const [ba, bb] = [a < 3 ? 0 : 3, b < 3 ? 0 : 3];
          for (let i = 0; i < 3; i++) for (let j = 0; j < 3; j++) v += T[i]![a % 3]! * local[ba + i]![bb + j]! * T[j]![b % 3]!;
          add(at[a < 3 ? 0 : 1]! + (a % 3), at[b < 3 ? 0 : 1]! + (b % 3), v);
        }
    });
    for (let i = 0; i < this.size; i++)
      for (let j = Math.max(0, i - w + 1); j <= i; j++) if (this.held[i] || this.held[j]) K[i * w + j - i + w - 1] = i === j ? 1 : 0;
    // Cholesky, in place.
    for (let i = 0; i < this.size; i++) {
      const low = Math.max(0, i - w + 1);
      for (let j = low; j <= i; j++) {
        let v = K[i * w + j - i + w - 1]!;
        for (let k = Math.max(low, j - w + 1); k < j; k++) v -= K[i * w + k - i + w - 1]! * K[j * w + k - j + w - 1]!;
        if (i === j) {
          if (!(v > 0)) throw Error(`Not held up: node ${along[Math.floor(i / 3)]} can move freely`);
          K[i * w + w - 1] = Math.sqrt(v);
        } else K[i * w + j - i + w - 1] = v / K[j * w + w - 1]!;
      }
    }
    this.factor = K;
  }

  /** The bridge's own weight, N up at each node (so negative). */
  dead(): Float64Array {
    const { members, hung } = this.plane;
    const f = Float64Array.from(hung, (kg) => -kg * G);
    members.forEach((m, e) => {
      const half = (m.mass * this.geometry[e]!.l * G) / 2;
      f[m.i] = f[m.i]! - half;
      f[m.j] = f[m.j]! - half;
    });
    return f;
  }

  /** Point loads on the roadway as [x, kg], shared between the deck nodes on either side of each. */
  live(loads: [x: number, kg: number][]): Float64Array {
    const { nodes, deck } = this.plane;
    const f = new Float64Array(nodes.length);
    for (const [x, kg] of loads)
      for (let k = 1; k < deck.length; k++) {
        const [a, b] = [deck[k - 1]!, deck[k]!];
        const [x0, x1] = [nodes[a]![0], nodes[b]![0]];
        if (x < x0 || x > x1 || x1 === x0) continue;
        const t = (x - x0) / (x1 - x0);
        f[a] = f[a]! - kg * G * (1 - t);
        f[b] = f[b]! - kg * G * t;
        break;
      }
    return f;
  }

  /** `up` is the upward force at each node, N. */
  solve(up: Float64Array): Answer {
    const { band: w, factor: L, size, order, held, plane } = this;
    const x = new Float64Array(size);
    up.forEach((f, node) => {
      const k = order[node]! * 3 + 1;
      x[k] = held[k] ? 0 : f;
    });
    for (let i = 0; i < size; i++) {
      let v = x[i]!;
      for (let k = Math.max(0, i - w + 1); k < i; k++) v -= L[i * w + k - i + w - 1]! * x[k]!;
      x[i] = v / L[i * w + w - 1]!;
    }
    for (let i = size - 1; i >= 0; i--) {
      const v = (x[i] = x[i]! / L[i * w + w - 1]!);
      for (let k = Math.max(0, i - w + 1); k < i; k++) x[k] = x[k]! - L[i * w + k - i + w - 1]! * v;
    }
    const move = new Float64Array(size);
    for (let node = 0; node < order.length; node++) for (let k = 0; k < 3; k++) move[node * 3 + k] = x[order[node]! * 3 + k]!;
    const force = new Float64Array(plane.members.length);
    const moment = new Float64Array(plane.members.length);
    plane.members.forEach((m, e) => {
      const { l, c, s } = this.geometry[e]!;
      const [a, b] = [m.i * 3, m.j * 3];
      const [dx, dy] = [move[b]! - move[a]!, move[b + 1]! - move[a + 1]!];
      force[e] = ((plane.modulus * m.area) / l) * (dx * c + dy * s);
      const sway = (dy * c - dx * s) / l;
      const EI = (2 * plane.modulus * m.inertia) / l;
      const [ta, tb] = [move[a + 2]!, move[b + 2]!];
      moment[e] = Math.max(Math.abs(EI * (2 * ta + tb - 3 * sway)), Math.abs(EI * (ta + 2 * tb - 3 * sway)));
    });
    return { move, force, moment };
  }
}

/** What a girder's flanges are allowed in bending, Pa. */
const FLANGE = 150e6;

/**
 * Gives every member the area its load asks for: dead weight and `live` kg/m over the whole deck and over each half of
 * it, at `stress` Pa. Girders get the flanges their bending asks for. The bridge offices sized them the same way.
 */
export function sized<P extends Plane>(plane: P, live: number, stress = 95e6): P {
  const deck = plane.deck.map((d) => plane.nodes[d]![0]);
  const [x0, x1] = [deck[0]!, deck.at(-1)!];
  const mid = (x0 + x1) / 2;
  const cases = [
    [x0, x1],
    [x0, mid],
    [mid, x1],
  ].map(([a, b]) => {
    const n = 60;
    return Array.from({ length: n }, (_, k): [number, number] => [a! + ((b! - a!) * (k + 0.5)) / n, (live * (b! - a!)) / n]);
  });
  for (let round = 0; round < 3; round++) {
    const s = new Solver(plane);
    const dead = s.dead();
    const worst = new Float64Array(plane.members.length);
    const turned = new Float64Array(plane.members.length);
    for (const c of cases) {
      const f = s.live(c).map((v, i) => v + dead[i]!);
      const a = s.solve(f);
      a.force.forEach((v, e) => (worst[e] = Math.max(worst[e]!, Math.abs(v))));
      a.moment.forEach((v, e) => (turned[e] = Math.max(turned[e]!, v)));
    }
    plane.members.forEach((m, e) => {
      if (m.kind === "tower") return;
      if (m.kind === "girder" || m.kind === "tie") {
        const need = (turned[e]! * m.deep) / 2 / (FLANGE - Math.min(FLANGE / 2, worst[e]! / m.area));
        const more = Math.max(0, need - m.inertia);
        const area = Math.max(m.area, worst[e]! / stress) + (4 * more) / m.deep ** 2;
        m.mass *= area / m.area;
        [m.area, m.inertia] = [area, m.inertia + more];
        return;
      }
      const least = m.deep * m.wide * 0.012;
      const area = Math.max(least, worst[e]! / stress);
      m.inertia *= area / m.area;
      m.mass *= area / m.area;
      m.area = area;
    });
  }
  return plane;
}
