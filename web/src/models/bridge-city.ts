/**
 * Draws the bridges of the map: each on a straight line of its own, x along it, y up in the map's metres and z to the
 * right, from the same planes of nodes and members that a solver reads. `bridge.ts` bends them onto their real lines.
 * The common ramps and overpasses are drawn from their inventory entry alone, in a few hundred triangles.
 */
import { axes, type Fab, type Grip, type V, type XY } from "./bridge-mesh";
import type { Frame, Member } from "./bridge-plane";
import { roadAt, SMITHFIELD, SPAN, trussLine } from "./bridge-smithfield";
import { type Built, buildSpan, floorLoad, lengthOf, type Rise } from "./bridge-spans";
import type { Named, Span, Structure } from "./bridge-types";

/** Where a bridge stands, along its own line. */
export interface Site {
  /** Length of the line, m, and the places where it bends. */
  long: number;
  bends: number[];
  road: Rise;
  /** The land at a place along and across. */
  ground(x: number, z: number): number;
  /** The river's surface, and the stretch of the line that is over it. */
  pool: number;
  wet: [from: number, to: number];
}

const STONE = "#9b9280";
const SANDSTONE = "#8d6a4e";
const CONCRETE = "#aaa69b";
const ASPHALT = "#4d4e50";
const WALK = "#a5a196";
const LINE = "#d8b13a";
const BRONZE = "#4f8a72";

// ───────────────────────────── shapes ─────────────────────────────

/** A straight member as a square bar, or a three-sided one. It can be thickened to stay visible from far off. */
export function stick(f: Fab, a: V, b: V, deep: number, wide: number, sides: 3 | 4 = 4) {
  const { u, s } = axes(a, b);
  const [w, h] = [wide / 2, deep / 2];
  const ring: XY[] =
    sides === 4
      ? [
          [-w, -h],
          [w, -h],
          [w, h],
          [-w, h],
        ]
      : [
          [-w, -h],
          [w, -h],
          [0, h],
        ];
  const way = (x: number, y: number): V => [s[0] * x + u[0] * y, s[1] * x + u[1] * y, s[2] * x + u[2] * y];
  ring.forEach((p, k) => {
    const q = ring[(k + 1) % sides]!;
    const l = Math.hypot(q[0] - p[0], q[1] - p[1]);
    const n = way((q[1] - p[1]) / l, (p[0] - q[0]) / l);
    const put = (o: V, c: XY) => {
      const far = Math.hypot(c[0], c[1]);
      const d = way(c[0], c[1]);
      f.slender = [d[0] / far, d[1] / far, d[2] / far, far];
      return f.put(o[0] + d[0], o[1] + d[1], o[2] + d[2], n[0], n[1], n[2]);
    };
    const [i, j, m, o] = [put(a, q), put(a, p), put(b, p), put(b, q)];
    f.tri(i, j, m);
    f.tri(i, m, o);
  });
  f.slender = null;
}

/** Flat strips along the bridge between pairs of points given across and up from the road, at each station. */
function strips(f: Fab, xs: number[], road: Rise, edges: [XY, XY][]) {
  for (let k = 1; k < xs.length; k++) {
    const [a, b] = [xs[k - 1]!, xs[k]!];
    const [ya, yb] = [road(a), road(b)];
    for (const [p, q] of edges) f.face([a, ya + q[1], q[0]], [a, ya + p[1], p[0]], [b, yb + p[1], p[0]], [b, yb + q[1], q[0]]);
  }
}

/** A prism on a plan, drawn in by `lean` at the top. `plan` runs counter-clockwise, across by along. */
function shaft(f: Fab, plan: XY[], x: number, z: number, y0: number, y1: number, lean = 1, top = true) {
  const at = (p: XY, k: number, y: number): V => [x + p[1] * k, y, z + p[0] * k];
  plan.forEach((p, i) => {
    const q = plan[(i + 1) % plan.length]!;
    f.face(at(p, 1, y0), at(q, 1, y0), at(q, lean, y1), at(p, lean, y1));
  });
  if (top)
    f.polygon(
      plan.map((p) => at(p, lean, y1)),
      [0, 1, 0],
    );
}
/** A river pier's plan: a long block with a point at each end. */
const boat = (thick: number, long: number): XY[] => {
  const [a, b, tip] = [thick / 2, long / 2 - thick * 0.45, long / 2 + thick * 0.15];
  return [
    [tip, 0],
    [b, a],
    [-b, a],
    [-tip, 0],
    [-b, -a],
    [b, -a],
  ];
};
const slab = (thick: number, long: number): XY[] => [
  [long / 2, -thick / 2],
  [long / 2, thick / 2],
  [-long / 2, thick / 2],
  [-long / 2, -thick / 2],
];
const tower = (f: Fab, x: number, z: number, y0: number, y1: number, thick: number, wide: number) => {
  shaft(f, slab(thick, wide), x, z, y0, y1 - 0.5, 0.94, false);
  shaft(f, slab(thick * 1.06, wide * 1.06), x, z, y1 - 0.5, y1);
};

/** Stations where a strip must have a corner to stay within `off` metres of the road, and at every bend. */
export function stations(from: number, to: number, site: Site, off: number, also: number[] = []): number[] {
  const n = Math.max(2, Math.ceil((to - from) / 4));
  const xs = Array.from({ length: n + 1 }, (_, k) => from + ((to - from) * k) / n);
  const ys = xs.map(site.road);
  const keep = new Set<number>([from, to]);
  for (const b of [...site.bends, ...also]) if (b > from + 0.5 && b < to - 0.5) keep.add(b);
  const cut = (i: number, j: number) => {
    let [worst, at] = [off, -1];
    for (let k = i + 1; k < j; k++) {
      const t = (k - i) / (j - i);
      const e = Math.abs(ys[k]! - (ys[i]! * (1 - t) + ys[j]! * t));
      if (e > worst) [worst, at] = [e, k];
    }
    if (at < 0) return;
    keep.add(xs[at]!);
    cut(i, at);
    cut(at, j);
  };
  cut(0, n);
  return [...keep].sort((a, b) => a - b);
}

/** How much is spent on a pier: all of it, without the undersides of its cap, or a plain wall. */
type Cost = "all" | "less" | "wall";
/** Triangles in one. */
const bentCost = (wide: number, cost: Cost) => (cost === "wall" ? 8 : wide < 15 ? (cost === "all" ? 20 : 16) : (cost === "all" ? 10 : 8) + 8 * columns(wide));
const columns = (wide: number) => Math.max(2, Math.min(4, Math.round(wide / 9)));

/** A concrete bent: one column with a flared head, or a row of columns under a cap. */
function bent(f: Fab, x: number, y0: number, y1: number, wide: number, cost: Cost) {
  if (y1 - y0 < 1.2) return;
  if (cost === "wall") return shaft(f, slab(0.9, wide * 0.72), x, 0, y0, y1, 1, false);
  const spare = cost === "less";
  const head = Math.min(1.5, (y1 - y0) * 0.4);
  const half = wide / 2 - 0.7;
  const [a, t] = [Math.min(1.2, half * 0.35), 0.8];
  if (wide < 15) {
    // Hammerhead: the cap's two faces and its sloping undersides, on one column.
    for (const s of [-1, 1] as const) {
      const p: V[] = [
        [x + t * s, y1 - head, -a * s],
        [x + t * s, y1 - head, a * s],
        [x + t * s, y1 - head * 0.45, half * s],
        [x + t * s, y1, half * s],
        [x + t * s, y1, -half * s],
        [x + t * s, y1 - head * 0.45, -half * s],
      ];
      f.polygon(p.reverse(), [s, 0, 0]);
      if (!spare) f.face([x - t, y1 - head, a * s], [x + t, y1 - head, a * s], [x + t, y1 - head * 0.45, half * s], [x - t, y1 - head * 0.45, half * s]);
    }
    shaft(f, slab(t * 1.7, a * 2), x, 0, y0, y1 - head, 1, false);
  } else {
    const n = columns(wide);
    f.block(x - t, x + t, y1 - 1.2, y1, -half, half, { bottom: !spare, top: false });
    for (let k = 0; k < n; k++) shaft(f, slab(1.2, 1.2), x, -half + 1 + ((2 * half - 2) * k) / (n - 1), y0, y1 - 1.2, 1, false);
  }
}

// ───────────────────────────── ramps, viaducts and overpasses ─────────────────────────────

/** Paints that steel bridges here wear. */
const PAINTS = ["#6f8577", "#7f8c93", "#8d8a78", "#5f7d8c", "#a08a62", "#73574a", "#8b9aa0"] as const;
const DEEP: Partial<Record<Structure["style"], (span: number) => number>> = {
  girders: (s) => Math.max(1, s / 26),
  plate: (s) => Math.max(1.1, s / 15),
  box: (s) => Math.max(1.2, s / 24),
  beams: (s) => Math.max(0.9, s / 19),
  planks: (s) => Math.max(0.6, s / 27),
};
/** Depth of the structure under the road of a common bridge, m. */
export const deepOf = (s: Structure) => 0.3 + (DEEP[s.style]?.(s.span) ?? 0.5);

export function drawPlain(f: Fab, s: Structure, site: Site, id: string, budget: number) {
  const { long, road } = site;
  const w = s.wide / 2;
  const deep = deepOf(s);
  const steel = s.style === "girders" || s.style === "plate" || s.style === "box";
  const paint = steel ? PAINTS[(Number(id) || 0) % PAINTS.length]! : "#b3aea2";
  const lying = s.style === "culvert" || s.style === "slab";
  const spans = lying ? 1 : Math.max(1, s.main + s.approach);
  // Approach spans are the shorter ones, shared between the two ends.
  const lesser = s.approach ? Math.max(6, (long - s.main * Math.min(s.span, (long / spans) * 1.6)) / s.approach) : 0;
  const greater = (long - lesser * s.approach) / Math.max(1, s.main);
  const piers: number[] = [];
  let at = 0;
  for (let k = 0; k < spans - 1; k++) {
    const before = Math.ceil(s.approach / 2);
    at += k < before || k >= before + s.main ? lesser : greater;
    piers.push(at);
  }
  // Half-through girders stand up beside the road; other steel hangs under it.
  const wall = s.style === "plate" ? 1.15 : 0.85;
  const inset = s.style === "plate" ? 0 : Math.min(1.3, w * 0.25);
  const each = 16;
  // Spend first on the line of the road, then on the piers.
  let off = 0.15;
  let xs = stations(0, long, site, off);
  const spent = () => (xs.length - 1) * each + 24;
  while (spent() > budget * 0.55 && off < 4) xs = stations(0, long, site, (off *= 1.6));
  // A tight budget rounds each bend with one corner in place of three.
  if (spent() > budget * 0.55) xs = stations(0, long, { ...site, bends: site.bends.filter((_, i) => i % 3 === 1) }, off);
  const cost = (["all", "less", "wall"] as const).find((c) => piers.length * bentCost(s.wide - inset, c) + spent() <= budget) ?? "wall";
  while (piers.length * bentCost(s.wide - inset, cost) + spent() > budget && off < 12) xs = stations(0, long, { ...site, bends: site.bends.filter((_, i) => i % 3 === 1) }, (off *= 1.6));
  f.paint(ASPHALT);
  strips(f, xs, road, [
    [
      [w - 0.35, 0],
      [-w + 0.35, 0],
    ],
  ]);
  f.paint(s.style === "plate" ? paint : CONCRETE);
  strips(f, xs, road, [
    [
      [w, -0.35],
      [w, wall],
    ],
    [
      [-w, wall],
      [-w, -0.35],
    ],
    [
      [w - 0.3, wall],
      [w - 0.35, 0],
    ],
    [
      [-w + 0.35, 0],
      [-w + 0.3, wall],
    ],
  ]);
  f.paint(paint);
  strips(f, xs, road, [
    [
      [w - inset, -deep],
      [w - inset, -0.35],
    ],
    [
      [-w + inset, -0.35],
      [-w + inset, -deep],
    ],
    [
      [-w + inset, -deep],
      [w - inset, -deep],
    ],
  ]);

  f.paint(CONCRETE);
  for (const x of piers) bent(f, x, site.ground(x, 0) - 1, road(x) - deep, s.wide - inset, cost);
  // Abutments, down into the bank.
  for (const [x, d] of [
    [0, 1],
    [long, -1],
  ] as const) {
    const y0 = site.ground(x, 0) - 2;
    const y1 = road(x) - 0.3;
    if (y1 - y0 > 0.5) f.block(Math.min(x, x + d * 1.4), Math.max(x, x + d * 1.4), y0, y1, -w + 0.2, w - 0.2, { top: false });
  }
}

/** A short filled arch: its ring, and the walls above it up to the road. */
export function drawArch(f: Fab, s: Structure, site: Site) {
  const { long, road } = site;
  const span = Math.min(s.span, long * 0.9);
  const rise = Math.min(span * 0.3, Math.max(2.5, s.clear || span * 0.28));
  const [a, w, n] = [(long - span) / 2, s.wide / 2, 12];
  const crown = road(long / 2) - 1.0;
  const soffit = (x: number) => crown - rise * ((2 * (x - a)) / span - 1) ** 2;
  const xs = Array.from({ length: n + 1 }, (_, k) => a + (span * k) / n);
  f.paint("#b0a898");
  for (let k = 1; k <= n; k++) {
    const [p, q] = [xs[k - 1]!, xs[k]!];
    for (const z of [w, -w] as const) {
      const wall: [V, V, V, V] = [
        [p, soffit(p), z],
        [q, soffit(q), z],
        [q, road(q), z],
        [p, road(p), z],
      ];
      if (z > 0) f.face(...wall);
      else f.face(wall[1], wall[0], wall[3], wall[2]);
    }
    f.face([p, soffit(p), -w], [q, soffit(q), -w], [q, soffit(q), w], [p, soffit(p), w]);
  }
  for (const [x0, x1] of [
    [0, a],
    [a + span, long],
  ] as const) {
    const mid = (x0 + x1) / 2;
    f.block(x0, x1, Math.min(site.ground(mid, 0) - 2, crown - rise), Math.min(road(x0), road(x1)), -w, w, { top: false });
  }
  const all = stations(0, long, site, 0.2);
  strips(f, all, road, [
    [
      [w, 0],
      [w, 1],
    ],
    [
      [-w, 1],
      [-w, 0],
    ],
    [
      [w - 0.4, 1],
      [w - 0.4, 0],
    ],
    [
      [-w + 0.4, 0],
      [-w + 0.4, 1],
    ],
    [
      [w, 1],
      [w - 0.4, 1],
    ],
    [
      [-w + 0.4, 1],
      [-w, 1],
    ],
  ]);
  f.paint(ASPHALT);
  strips(f, all, road, [
    [
      [w - 0.4, 0],
      [-w + 0.4, 0],
    ],
  ]);
}

// ───────────────────────────── the ones with a face of their own ─────────────────────────────

/** One structure of a named bridge: its planes from left to right, and where they stand. */
export interface Part {
  span: Span;
  from: number;
  to: number;
  built: Built[];
  /** Number of its first plane among all the planes of the bridge. */
  first: number;
}

export function assemble(n: Named, site: Site): Part[] {
  const total = n.spans.reduce((sum, s) => sum + lengthOf(s), 0);
  let x = n.mid === undefined ? (site.long - total) / 2 : n.mid - n.into!;
  let first = 0;
  // Where the line runs on past the spans, plain girders carry the road to its end.
  const more = (gap: number): Span[] => {
    const k = Math.ceil(gap / 28);
    return gap > 4 ? [{ as: "girders", long: Array.from({ length: k }, () => gap / k), deep: Math.max(0.9, gap / k / 18) }] : [];
  };
  const before = more(x);
  const spans = [...before, ...n.spans, ...more(site.long - x - total)];
  if (before.length) x = 0;
  return spans.map((span) => {
    const from = x;
    x += lengthOf(span);
    const built = n.planes.map((z) => (span.as === "lens" ? lens(from, site.road, z) : buildSpan(span, from, site.road, z, floorLoad(n.wide, n.planes.length))));
    const part = { span, from, to: x, built, first };
    first += built.length;
    return part;
  });
}

/** Smithfield Street's own truss line, moved to its place. The floor follows the road. */
function lens(from: number, road: Rise, z: number): Built {
  const line = trussLine(z);
  const f = line.plane;
  const mid = from + SPAN;
  const floor = new Set(line.floor.flat());
  const high = road(mid) - SMITHFIELD.road;
  f.nodes.forEach((p, i) => {
    const drop = floor.has(i) ? road(p[0] + mid) - roadAt(p[0]) : high;
    p[0] += mid;
    p[1] += drop;
  });
  return { frame: f, seats: line.feet.map((i) => [f.nodes[i]![0], f.nodes[i]![1] - 0.5]), braces: line.top.flatMap((t) => t.slice(1, -1)) };
}

/** Ties drawn vertices to the nodes and members of a solver's planes. */
export interface Hooks {
  node(plane: number, node: number): number;
  member(plane: number, member: number): number;
}

export function drawNamed(f: Fab, n: Named, site: Site, parts: Part[], hooks: Hooks | null, off = 0.1) {
  const { road } = site;
  const free = () => {
    f.hold = null;
    f.member = 65535;
  };
  const start = Math.min(parts[0]!.from, 0);
  const end = Math.max(parts.at(-1)!.to, site.long);

  // ── members ──
  for (const part of parts) {
    if (n.decked !== undefined) break;
    part.built.forEach((b, p) => {
      const frame = b.frame;
      if (part.span.as === "girders") {
        f.paint(n.colour);
        girder(f, frame, road, part.first + p, hooks);
        return;
      }
      frame.members.forEach((m, e) => {
        f.paint(n.colour).tone(m.kind === "hanger" ? 0.92 : 1);
        hook(f, hooks, part.first + p, frame, m, e);
        stick(f, frame.nodes[m.i]!, frame.nodes[m.j]!, m.deep, m.wide, m.kind === "chord" || m.kind === "rib" || m.kind === "tie" || m.kind === "girder" || m.kind === "tower" ? 4 : 3);
      });
      free();
    });
    braces(f, n, part, hooks);
    free();
  }

  // ── road ──
  const down = n.decked ?? 0;
  const [x0, x1] = down ? [Math.max(start, spanOf(parts).from - 40), Math.min(end, spanOf(parts).to + 40)] : [start, end];
  const low: Rise = (x) => road(x) - down;
  const xs = stations(x0, x1, site, off, hooks ? parts.flatMap((p) => p.built[0]!.frame.deck.map((d) => p.built[0]!.frame.nodes[d]![0])) : []);
  deck(f, n, xs, low, parts, hooks);
  free();

  piers(f, n, site, parts, down, [x0, x1]);
  if (!down) extras(f, n, site, parts);
}

const spanOf = (parts: Part[]) => parts.reduce((a, b) => (b.span.as !== "girders" && b.to - b.from > (a.span.as === "girders" ? 0 : a.to - a.from) ? b : a));

function hook(f: Fab, hooks: Hooks | null, plane: number, frame: Frame, m: Member, e: number) {
  if (!hooks) return;
  f.member = hooks.member(plane, e);
  const [a, b] = [frame.nodes[m.i]!, frame.nodes[m.j]!];
  const [i, j] = [hooks.node(plane, m.i), hooks.node(plane, m.j)];
  const [dx, dy] = [b[0] - a[0], b[1] - a[1]];
  const l = dx * dx + dy * dy;
  f.hold = (x, y, _z, g: Grip) => {
    g.a = g.c = i;
    g.b = g.d = j;
    g.t = ((x - a[0]) * dx + (y - a[1]) * dy) / l;
    g.s = 0;
  };
}

/** One line of girders: two faces and a bottom flange between the nodes, as deep as the plane says. */
function girder(f: Fab, frame: Frame, road: Rise, plane: number, hooks: Hooks | null) {
  const pts = frame.deck.map((d) => frame.nodes[d]!);
  const z = frame.z;
  const keep = pts.map((q, k) => {
    if (k === 0 || k === pts.length - 1 || hooks) return true;
    const [a, b] = [pts[k - 1]!, pts[k + 1]!];
    const t = (q[0] - a[0]) / (b[0] - a[0]);
    return Math.abs(q[1] - a[1] - (b[1] - a[1]) * t) > 0.03 || Math.abs(road(q[0]) - road(a[0]) - (road(b[0]) - road(a[0])) * t) > 0.03;
  });
  let last = 0;
  for (let k = 1; k < pts.length; k++) {
    if (!keep[k]) continue;
    const [a, b] = [pts[last]!, pts[k]!];
    const [ta, tb] = [road(a[0]) - 0.25, road(b[0]) - 0.25];
    const [la, lb] = [2 * a[1] - ta, 2 * b[1] - tb];
    if (hooks) hook(f, hooks, plane, frame, frame.members[k - 1]!, k - 1);
    f.face([a[0], la, z + 0.2], [b[0], lb, z + 0.2], [b[0], tb, z + 0.2], [a[0], ta, z + 0.2]);
    f.face([b[0], lb, z - 0.2], [a[0], la, z - 0.2], [a[0], ta, z - 0.2], [b[0], tb, z - 0.2]);
    f.face([a[0], la, z - 0.3], [b[0], lb, z - 0.3], [b[0], lb, z + 0.3], [a[0], la, z + 0.3]);
    last = k;
  }
  f.hold = null;
  f.member = 65535;
}

/** Struts from plane to plane, and the diagonals between them that keep an arch from falling sideways. */
function braces(f: Fab, n: Named, part: Part, hooks: Hooks | null) {
  const { span, built } = part;
  const arch = span.as === "ribbed" || span.as === "tied";
  const heavy = span.as === "tied" ? 1.15 : span.as === "ribbed" ? 0.6 : 0.36;
  f.paint(n.colour).tone(0.94);
  for (let p = 1; p < built.length; p++) {
    const [l, r] = [built[p - 1]!, built[p]!];
    const list = l.braces;
    const at = (b: Built, q: number): V => b.frame.nodes[q]!;
    const tie = (i: number, j: number, size: number) => {
      const [a, b] = [at(l, i), at(r, j)];
      if (hooks) {
        const [u, v] = [hooks.node(part.first + p - 1, i), hooks.node(part.first + p, j)];
        f.hold = (_x, _y, z, g) => {
          g.a = g.b = u;
          g.c = g.d = v;
          g.t = 0;
          g.s = (z - a[2]) / (b[2] - a[2]);
        };
      }
      stick(f, a, b, size, size * 0.8, 3);
    };
    // Over an arch the bays are wide: one strut to every twelve metres or more.
    const skip = arch && list.length > 1 && at(l, list[1]!)[0] - at(l, list[0]!)[0] < 12 ? 2 : 1;
    list.forEach((node, k) => {
      if (k % skip) return;
      tie(node, node, heavy);
      const next = list[k + skip];
      // Both diagonals of each bay over an arch, one elsewhere; none across the gap over a pier.
      if (next === undefined || at(l, next)[0] - at(l, node)[0] > 22) return;
      if (arch || (k % 2 === 0 && built.length < 4)) tie(node, next, heavy * 0.62);
      if (arch || (k % 2 === 1 && built.length < 4)) tie(next, node, heavy * 0.62);
    });
  }
}

function deck(f: Fab, n: Named, xs: number[], road: Rise, parts: Part[], hooks: Hooks | null) {
  const w = n.wide / 2;
  const outer = Math.max(...n.planes.map(Math.abs));
  // Where the planes stand up through the deck the road lies between them, and the sidewalks outside.
  const through = parts.some((p) => ["through", "tied", "ribbed", "sling", "lens"].includes(p.span.as)) && n.decked === undefined;
  const kerb = through && outer < w - 0.8 ? outer - 0.55 : w - 1.9;
  const railway = n.wide < 10 && n.colour === "#2e3032";
  if (hooks) {
    const left = parts.flatMap((p) => p.built[0]!.frame.deck.map((d) => [p.built[0]!.frame.nodes[d]![0], hooks.node(p.first, d)] as const));
    const right = parts.flatMap((p) => p.built.at(-1)!.frame.deck.map((d) => hooks.node(p.first + p.built.length - 1, d)));
    const [z0, z1] = [n.planes[0]!, n.planes.at(-1)!];
    f.hold = (x, _y, z, g) => {
      let k = 0;
      while (k < left.length - 2 && left[k + 1]![0] < x - 1e-6) k++;
      const [a, b] = [left[k]!, left[k + 1]!];
      g.a = a[1];
      g.b = b[1];
      g.c = right[k]!;
      g.d = right[k + 1]!;
      g.t = Math.max(0, Math.min(1, b[0] > a[0] ? (x - a[0]) / (b[0] - a[0]) : 0));
      g.s = Math.max(0, Math.min(1, (z - z0) / (z1 - z0)));
    };
  }
  f.paint(railway ? "#5a5148" : ASPHALT);
  strips(f, xs, road, [
    [
      [kerb, 0],
      [-kerb, 0],
    ],
  ]);
  f.paint(railway ? "#8f8d8a" : LINE);
  const mark = railway ? [-3.0, -1.57, 1.57, 3.0] : [0];
  strips(
    f,
    xs,
    road,
    mark.map((z): [XY, XY] => [
      [z + 0.12, 0.05],
      [z - 0.12, 0.05],
    ]),
  );
  f.paint(railway ? "#5a5148" : WALK);
  strips(f, xs, road, [
    [
      [w, 0.2],
      [kerb, 0.2],
    ],
    [
      [-kerb, 0.2],
      [-w, 0.2],
    ],
    [
      [kerb, 0.2],
      [kerb, 0],
    ],
    [
      [-kerb, 0],
      [-kerb, 0.2],
    ],
  ]);
  f.paint(n.colour);
  strips(f, xs, road, [
    // Fascia, railing seen from both sides, and the floor from below.
    [
      [w, -0.7],
      [w, 0.2],
    ],
    [
      [-w, 0.2],
      [-w, -0.7],
    ],
    [
      [-w, -0.7],
      [w, -0.7],
    ],
  ]);
  if (railway) return;
  for (let k = 1; k < xs.length; k++)
    for (const z of [-w + 0.12, w - 0.12]) {
      stick(f, [xs[k - 1]!, road(xs[k - 1]!) + 1.25, z], [xs[k]!, road(xs[k]!) + 1.25, z], 0.12, 0.12, 3);
      stick(f, [xs[k - 1]!, road(xs[k - 1]!) + 0.7, z], [xs[k]!, road(xs[k]!) + 0.7, z], 0.1, 0.08, 3);
    }
}

function piers(f: Fab, n: Named, site: Site, parts: Part[], down: number, [x0, x1]: [number, number]) {
  const wet = (x: number) => x >= site.wet[0] && x <= site.wet[1];
  interface Seat {
    x: number;
    /** Lowest and highest bearing here, and on which side the high one is. */
    low: number;
    high: number;
    side: number;
    main: boolean;
  }
  const seats: Seat[] = [];
  for (const part of parts)
    for (const [x, y] of part.built[0]!.seats) {
      const main = part.span.as !== "girders" || part.span.haunch !== undefined;
      const same = seats.find((s) => Math.abs(s.x - x) < 1.5);
      if (!same) seats.push({ x, low: y, high: y, side: -1, main });
      else {
        if (y > same.high) [same.high, same.side] = [y, 1];
        same.low = Math.min(same.low, y);
        same.main ||= main;
      }
    }
  const across = n.planes.at(-1)! - n.planes[0]!;
  const mid = (n.planes[0]! + n.planes.at(-1)!) / 2;
  for (const s of seats) {
    if (down && (s.main || s.x < x0 || s.x > x1)) continue;
    const top = down ? site.road(s.x) - down - 1 : s.low;
    const y0 = wet(s.x) ? Math.min(site.pool, site.ground(s.x, 0)) - 3 : site.ground(s.x, 0) - 1.5;
    if (top - y0 < 0.6) continue;
    const thick = s.main ? Math.min(6, 2.2 + (top - y0) * 0.09) : 1.6;
    if (n.pier === "column" || (!s.main && !wet(s.x))) {
      f.paint(CONCRETE);
      bent(f, s.x, y0, top, Math.max(across + 3, n.pier === "column" ? n.wide * 0.8 : 0), "all");
    } else if (n.pier === "stone") {
      const long = across + 5;
      f.paint(n.has?.includes("gates") ? SANDSTONE : STONE);
      shaft(f, boat(thick * 1.12, long * 1.04), s.x, mid, y0, top - 0.7, 0.92, false);
      shaft(f, boat(thick * 1.1, long), s.x, mid, top - 0.7, top);
    } else {
      f.paint(CONCRETE);
      shaft(f, boat(thick * 1.05, across + 4), s.x, mid, y0, top, 0.95);
    }
    if (!down && s.high - s.low > 0.4) {
      const t = Math.min(thick * 0.4, 1.4);
      f.block(s.x + (s.side > 0 ? 0.1 : -t), s.x + (s.side > 0 ? t : -0.1), s.low, s.high, mid - across / 2 - 0.8, mid + across / 2 + 0.8);
    }
  }
  for (const [x, d] of [
    [x0, 1],
    [x1, -1],
  ] as const) {
    if (down) break;
    const [y0, y1] = [site.ground(x, 0) - 3, site.road(x) - 0.4];
    f.paint(n.pier === "stone" ? STONE : CONCRETE);
    if (y1 - y0 > 0.5) f.block(Math.min(x, x + d * 2), Math.max(x, x + d * 2), y0, y1, -n.wide / 2 + 0.3, n.wide / 2 - 0.3, { top: false });
  }
}

function extras(f: Fab, n: Named, site: Site, parts: Part[]) {
  const { road } = site;
  const w = n.wide / 2;
  for (const part of parts) {
    const s = part.span;
    if (s.as === "sling") {
      // The tower's two legs become a gateway: a deep strut under the saddles, curved knees, and one below the floor.
      for (const x of [part.from + s.side, part.to - s.side]) {
        const [l, r] = [n.planes[0]!, n.planes.at(-1)!];
        const top = road((part.from + part.to) / 2) + s.low + s.sag;
        f.paint(n.colour);
        const [mid, half] = [(l + r) / 2, (r - l) / 2 - 0.4];
        // Three Sisters: a tall round arch, and a pierced wall over it up to a low gable. Tenth Street: a shallow one.
        const [spring, rise] = s.chain === "eyebar" ? [top - 9.6, 5.8] : [top - 4.6, 3];
        const n1 = 10;
        const rim = Array.from({ length: n1 + 1 }, (_, k): V => {
          const t = (k / n1) * Math.PI;
          return [x, spring + Math.sin(t) * rise, mid - Math.cos(t) * half];
        });
        for (let k = 1; k <= n1; k++) stick(f, rim[k - 1]!, rim[k]!, s.chain === "eyebar" ? 0.8 : 0.55, 0.9);
        if (s.chain === "eyebar") {
          const crest = top + 0.35;
          stick(f, [x, top - 0.75, l], [x, crest - 0.6, mid], 1.3, 1.0);
          stick(f, [x, crest - 0.6, mid], [x, top - 0.75, r], 1.3, 1.0);
          for (const k of [2, 3, 5, 7, 8]) stick(f, rim[k]!, [x, top - 1, rim[k]![2]], 0.75, 0.8);
        } else stick(f, [x, top - 0.9, l], [x, top - 0.9, r], 1.5, 1.0);
        stick(f, [x, road(x) - 1.6, l], [x, road(x) - 1.6, r], 1.4, 0.9);
        if (s.chain === "wire") {
          for (const [a, b] of [
            [top - 4.2, top - 9.5],
            [top - 9.5, top - 4.2],
          ] as const)
            stick(f, [x, a, l], [x, b, r], 0.6, 0.5);
          stick(f, [x, top - 9.8, l], [x, top - 9.8, r], 0.9, 0.8);
        }
        for (const z of [l, r]) {
          // The saddle, under a low cap.
          f.block(x - 1.0, x + 1.0, top - 0.5, top + 0.3, z - 0.72, z + 0.72);
          shaft(f, slab(1.9, 1.36), x, z, top + 0.3, top + 0.65, 0.55);
        }
      }
    }
    if (!n.has) continue;
    if (n.has.includes("pylons") && (s.as === "sling" || s.as === "ribbed"))
      for (const x of [part.from, part.to])
        for (const z of [-1, 1]) {
          f.paint(STONE);
          const west = s.as === "ribbed";
          tower(f, x + (west ? (x === part.from ? -2.4 : 2.4) : 0), z * (w + (west ? 0.6 : 1.1)), Math.max(site.ground(x, 0) - 2, site.pool - 2), road(x) + (west ? 8.2 : 4.4), west ? 4.4 : 3, west ? 3.6 : 2.4);
        }
    if (n.has.includes("gates") && s.as === "spandrel")
      for (const x of [part.from, part.to])
        for (const z of [-1, 1]) {
          f.paint(SANDSTONE);
          tower(f, x, z * (w + 0.5), part.built[0]!.seats[0]![1] - 1, road(x) + 2, 4.6, 3.2);
        }
  }
  if (n.has?.includes("spheres")) {
    const arches = parts.filter((p) => p.span.as === "ribbed");
    for (const [x, out] of [
      [arches[0]!.from - 3.4, -1],
      [arches.at(-1)!.to + 3.4, 1],
    ] as const)
      for (const z of [-w - 1.2, w + 1.2]) pylon(f, x, z, out, Math.max(site.ground(x, 0) - 2, site.pool - 2), road(x));
  }
  if (n.has?.includes("portals")) {
    const p = parts.find((q) => q.span.as === "lens")!;
    f.paint("#d3c6a4");
    for (const x of [p.from, p.to]) {
      const y = road(x);
      for (const z of n.planes) {
        f.block(x - 0.6, x + 0.6, y, y + 9.8, z - 0.6, z + 0.6, { top: false });
        f.turned([[0.72, 0], [0.5, 1.4], [0.14, 3.4], [0, 4.3]], [x, y + 9.8, z], [0, 1, 0], 6);
      }
      for (let k = 1; k < n.planes.length; k++) {
        const [a, b] = [n.planes[k - 1]!, n.planes[k]!];
        // The basket arch under the wall, in straight pieces.
        const rim = Array.from({ length: 7 }, (_, i): XY => [a + 0.6 + ((b - a - 1.2) * i) / 6, y + 5.6 + Math.sin((i / 6) * Math.PI) ** 0.6 * 1.7]);
        for (let i = 1; i < rim.length; i++) {
          const [p0, p1] = [rim[i - 1]!, rim[i]!];
          f.face([x - 0.4, p1[1], p1[0]], [x - 0.4, p0[1], p0[0]], [x + 0.4, p0[1], p0[0]], [x + 0.4, p1[1], p1[0]]);
          for (const d of [-0.4, 0.4]) {
            const q: [V, V, V, V] = [
              [x + d, p0[1], p0[0]],
              [x + d, p1[1], p1[0]],
              [x + d, y + 9.6, p1[0]],
              [x + d, y + 9.6, p0[0]],
            ];
            if (d < 0) f.face(...q);
            else f.face(q[1], q[0], q[3], q[2]);
          }
        }
        f.face([x + 0.4, y + 9.6, a], [x + 0.4, y + 9.6, b], [x - 0.4, y + 9.6, b], [x - 0.4, y + 9.6, a]);
      }
    }
  }
}

/** Sixteenth Street's gate piers: cut stone under a bronze armillary sphere between two winged sea horses. */
function pylon(f: Fab, x: number, z: number, out: number, y0: number, road: number) {
  f.paint(STONE);
  tower(f, x, z, y0, road + 1.4, 4.6, 4.2);
  tower(f, x, z, road + 1.4, road + 10.4, 3.4, 3.1);
  shaft(f, slab(2.4, 2.2), x, z, road + 10.4, road + 11.4, 0.7);
  f.paint(BRONZE);
  const [c, r]: [V, number] = [[x, road + 13.4, z], 1.55];
  for (const [u, v] of [
    [[1, 0, 0], [0, 1, 0]],
    [[0, 0, 1], [0, 1, 0]],
    [[1, 0.42, 0], [0, 0, 1]],
  ] as [V, V][]) {
    const l = Math.hypot(...u);
    const at = (k: number): V => {
      const [p, q] = [(Math.cos((k / 8) * Math.PI * 2) * r) / l, Math.sin((k / 8) * Math.PI * 2) * r];
      return [c[0] + u[0] * p + v[0] * q, c[1] + u[1] * p + v[1] * q, c[2] + u[2] * p + v[2] * q];
    };
    for (let k = 0; k < 8; k++) stick(f, at(k), at(k + 1), 0.16, 0.16, 3);
  }
  stick(f, [x - 0.8, road + 11.8, z], [x + 0.8, road + 15.2, z], 0.12, 0.12, 3);
  // Rearing horse, neck and spread wing, at each side of the pylon's foot.
  for (const s of [-1, 1]) {
    const o = z + s * 0.95;
    const y = road + 10.5;
    stick(f, [x + out * 0.6, y, o], [x + out * 1.7, y + 1.5, o], 0.55, 0.5);
    stick(f, [x + out * 1.7, y + 1.5, o], [x + out * 2.1, y + 2.4, o], 0.4, 0.34);
    stick(f, [x + out * 1.1, y + 0.9, o], [x + out * 0.1, y + 2.5, o + s * 0.6], 0.9, 0.12);
  }
}
