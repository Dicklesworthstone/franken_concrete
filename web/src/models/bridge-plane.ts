/**
 * How a bridge is described: nodes and members in metres and kilograms, once, for the drawing and for the solver alike.
 * One plane is one truss, arch, cable or girder line. x runs along the bridge and y up; z is where the plane stands
 * across it. Section sizes are ordinary practice for the period and span except where a file gives its source.
 */

export type Point = [x: number, y: number, z: number];
export type Kind = "chord" | "eyebar" | "post" | "diagonal" | "hanger" | "strut" | "rib" | "tie" | "girder" | "tower" | "cable";

export interface Section {
  kind: Kind;
  /** m2. */
  area: number;
  /** Second moment of area for bending in the plane, m4. */
  inertia: number;
  /** kg/m, with rivets, lacing and splices. */
  mass: number;
  /** Outside depth in the plane and width across it, m. */
  deep: number;
  wide: number;
}
export interface Member extends Section {
  i: number;
  j: number;
}
/** What a node is held against: along, up, and turning. */
export interface Support {
  node: number;
  x: boolean;
  y: boolean;
  turn: boolean;
}
export interface Plane {
  nodes: Point[];
  members: Member[];
  supports: Support[];
  /** The nodes that carry the roadway, in order along it. */
  deck: number[];
  /** Dead weight hung at each node besides the members' own, kg. */
  hung: number[];
  /** Young's modulus, Pa. */
  modulus: number;
}

/**
 * The frequency at which a plane bends up and down, Hz, out of all those the solver found. The slowest are something else:
 * a floor beam sways lengthwise on its hangers like a pendulum, and hardly any truck sets that going. Lord Rayleigh's
 * estimate from the sag under its own weight lands beside the right one. `moves` has three numbers a node, the second up.
 */
export function bending(p: Plane, moves: ArrayLike<number>, hertz: ArrayLike<number>): number {
  const mass = p.hung.slice();
  for (const m of p.members) {
    const [a, b] = [p.nodes[m.i]!, p.nodes[m.j]!];
    const half = (m.mass * Math.hypot(b[0] - a[0], b[1] - a[1])) / 2;
    mass[m.i]! += half;
    mass[m.j]! += half;
  }
  let [first, second] = [0, 0];
  mass.forEach((m, i) => {
    const sinks = -moves[3 * i + 1]!;
    first += m * sinks;
    second += m * sinks * sinks;
  });
  const near = Math.sqrt((9.80665 * first) / second) / (2 * Math.PI);
  return Array.from(hertz).reduce((a, b) => (Math.abs(b - near) < Math.abs(a - near) ? b : a));
}

/** kg/m3. */
export const STEEL = 7850;

// ───────────────────────────── sections ─────────────────────────────

export const section = (kind: Kind, area: number, inertia: number, deep: number, wide: number, extra = 1.15): Section => ({
  kind,
  area,
  inertia,
  mass: area * STEEL * extra,
  deep,
  wide,
});
/** A closed box of plates `t` thick. */
export const boxed = (kind: Kind, deep: number, wide: number, t: number) =>
  section(kind, 2 * t * (deep + wide - 2 * t), (wide * deep ** 3 - (wide - 2 * t) * (deep - 2 * t) ** 3) / 12, deep, wide);
/** Four corner angles, `area` in all, joined by lacing bars. */
export const laced = (kind: Kind, deep: number, wide: number, area: number) => section(kind, area, area * (deep * 0.42) ** 2, deep, wide, 1.35);
/** `n` flat bars side by side, each `deep` by `t`. */
export const bars = (kind: Kind, n: number, deep: number, t: number, wide = n * t * 2) => section(kind, n * deep * t, (n * t * deep ** 3) / 12, deep, wide, 1.12);
/** A round rod or wire rope. */
export const round = (kind: Kind, d: number, n = 1) => section(kind, (n * Math.PI * d * d) / 4, (n * Math.PI * d ** 4) / 64, d, d * n, 1.05);
/** An I girder. */
export const plated = (kind: Kind, deep: number, wide: number, web: number, flange: number) =>
  section(kind, 2 * wide * flange + (deep - 2 * flange) * web, 2 * wide * flange * ((deep - flange) / 2) ** 2 + (web * (deep - 2 * flange) ** 3) / 12, deep, wide);

/**
 * A bar hung on pins. A rigid-jointed solver has no hinges, so it is given a hundredth of a metre's radius of gyration:
 * enough to stand, too little to draw any bending worth the name.
 */
export const pinned = (s: Section): Section => ({ ...s, inertia: s.area * 1e-4 });

// ───────────────────────────── building one ─────────────────────────────

export class Frame implements Plane {
  nodes: Point[] = [];
  members: Member[] = [];
  supports: Support[] = [];
  deck: number[] = [];
  hung: number[] = [];

  constructor(
    readonly z = 0,
    public modulus = 200e9,
  ) {}

  node(x: number, y: number): number {
    this.hung.push(0);
    return this.nodes.push([x, y, this.z]) - 1;
  }
  join(i: number, j: number, s: Section): number {
    return this.members.push({ ...s, i, j }) - 1;
  }
  /** Members through a list of nodes, one after another. */
  chain(nodes: number[], s: Section | ((k: number) => Section)) {
    for (let k = 1; k < nodes.length; k++) this.join(nodes[k - 1]!, nodes[k]!, typeof s === "function" ? s(k - 1) : s);
  }
  rest(node: number, x: boolean, y: boolean, turn = false) {
    this.supports.push({ node, x, y, turn });
  }
  /** Hangs `perMetre` kg/m of floor from the deck nodes, each taking half of the panel on either side. */
  floor(perMetre: number) {
    for (let k = 1; k < this.deck.length; k++) {
      const [a, b] = [this.deck[k - 1]!, this.deck[k]!];
      const half = (Math.abs(this.nodes[b]![0] - this.nodes[a]![0]) * perMetre) / 2;
      this.hung[a] = this.hung[a]! + half;
      this.hung[b] = this.hung[b]! + half;
    }
  }
}

// ───────────────────────────── plain arrays for a solver ─────────────────────────────

export interface PlaneArrays {
  /** x, y of each node, m. */
  nodes: Float64Array;
  /** First and second node of each member. */
  ends: Uint32Array;
  /** Area (m2), second moment (m4) and mass (kg/m) of each member. */
  sections: Float64Array;
  /** Node, then 1 or 0 for held along, held up, held from turning. */
  supports: Uint32Array;
  deck: Uint32Array;
  /** Dead weight at each node besides the members' own, kg. */
  hung: Float64Array;
  modulus: number;
}
export function arrays(p: Plane): PlaneArrays {
  return {
    nodes: Float64Array.from(p.nodes.flatMap(([x, y]) => [x, y])),
    ends: Uint32Array.from(p.members.flatMap((m) => [m.i, m.j])),
    sections: Float64Array.from(p.members.flatMap((m) => [m.area, m.inertia, m.mass])),
    supports: Uint32Array.from(p.supports.flatMap((s) => [s.node, +s.x, +s.y, +s.turn])),
    deck: Uint32Array.from(p.deck),
    hung: Float64Array.from(p.hung),
    modulus: p.modulus,
  };
}
