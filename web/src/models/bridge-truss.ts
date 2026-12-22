/**
 * The steelwork of the Smithfield Street Bridge, drawn from its three truss lines: four-leaf top chords with their
 * lacing, eyebar bottom chords on turned pins, laced posts and struts, adjustable flat diagonals, wind rods, stiffened
 * hangers, floor beams, stringers, road, kerbs, sidewalks and railings. Everything is held by the nodes that hold it on
 * the bridge, so it moves as the solver says.
 */
import { along, axes, Fab, far, ishape, type Live, NOBODY, rect, type V, type XY } from "./bridge-mesh";
import { type Line, roadAt, SECTIONS, SMITHFIELD as S, SPAN, TIP } from "./bridge-smithfield";

export const COAT = {
  truss: "#4a5a69",
  bars: "#576979",
  floor: "#82523f",
  rail: "#404c57",
  portal: "#d3c6a4",
  iron: "#34373a",
  road: "#6a665f",
  walk: "#a39d91",
  white: "#d9d8d0",
  yellow: "#c99a2c",
} as const;

const Z: V = [0, 0, 1];
const X: V = [1, 0, 0];
const UP: V = [0, 1, 0];
const SEAM = { pitch: 0.15, edge: 0.055, rows: 2, least: 0.3 };

/** Which nodes hold what: closures the shop calls for every vertex. */
export function grips(lines: Line[], live: Live) {
  const node = (p: number, i: number): V => lines[p]!.plane.nodes[i]!;
  const base = live.nodes;
  const deck = lines[0]!.plane.deck.map((i) => node(0, i)[0]);
  const f = {
    node,
    /** Rides on one member. */
    member(fab: Fab, p: number, m: number) {
      const { i, j } = lines[p]!.plane.members[m]!;
      const [a, b] = [node(p, i), node(p, j)];
      const [dx, dy] = [b[0] - a[0], b[1] - a[1]];
      const l = dx * dx + dy * dy;
      fab.member = live.members[p]! + m;
      fab.hold = (x, y, _z, g) => {
        g.a = g.c = base[p]! + i;
        g.b = g.d = base[p]! + j;
        g.t = ((x - a[0]) * dx + (y - a[1]) * dy) / l;
        g.s = 0;
      };
    },
    /** Rides on one node. */
    at(fab: Fab, p: number, i: number) {
      fab.member = NOBODY;
      fab.hold = (_x, _y, _z, g) => {
        g.a = g.b = g.c = g.d = base[p]! + i;
        g.t = g.s = 0;
      };
    },
    /** Spans from a node of one truss line to a node of the next. */
    across(fab: Fab, p: number, i: number, q: number, j: number) {
      const [z0, z1] = [S.lines[p]!, S.lines[q]!];
      fab.member = NOBODY;
      fab.hold = (_x, _y, z, g) => {
        g.a = g.b = base[p]! + i;
        g.c = g.d = base[q]! + j;
        g.t = 0;
        g.s = (z - z0) / (z1 - z0);
      };
    },
    /** Lies on the floor, between the four hangers around it. */
    floor(fab: Fab) {
      fab.member = NOBODY;
      fab.hold = (x, _y, z, g) => {
        if (Math.abs(x) >= SPAN) {
          g.a = g.b = g.c = g.d = g.t = g.s = 0;
          return;
        }
        const k = Math.min(deck.length - 2, Math.max(0, Math.floor((x + SPAN) / S.panel)));
        const p = z < S.lines[1] ? 0 : 1;
        const [n0, n1] = [lines[0]!.plane.deck[k]!, lines[0]!.plane.deck[k + 1]!];
        g.a = base[p]! + n0;
        g.b = base[p]! + n1;
        g.c = base[p + 1]! + n0;
        g.d = base[p + 1]! + n1;
        g.t = (x - deck[k]!) / (deck[k + 1]! - deck[k]!);
        g.s = (z - S.lines[p]!) / (S.lines[p + 1]! - S.lines[p]!);
      };
    },
    /** Stands on masonry. */
    still(fab: Fab) {
      fab.member = NOBODY;
      fab.hold = null;
    },
  };
  return f;
}
export type Grips = ReturnType<typeof grips>;

const shift = (a: V, x: number, y: number, z: number): V => [a[0] + x, a[1] + y, a[2] + z];

/** An outline drawn for a part that looks toward +x, turned to look toward `way`. */
const facing = (o: XY[], way: number): XY[] => (way > 0 ? o : o.map(([x, y]): XY => [-x, y]).reverse());

/** A laced member: four angles, lacing on all four faces, batten plates at the ends. `up` is the way its depth runs. */
function lacedBar(f: Fab, a: V, b: V, up: V, deep: number, wide: number, leg: number, o: { pitch: number; sides?: boolean; tops?: boolean; crossed?: "sides" | "tops" | "both" }) {
  const { u, s, d } = axes(a, b, up);
  f.rivets(null).corners(a, b, up, deep, wide, leg);
  const face = (out: V, away: number, half: number, twice: boolean) =>
    f.lace(shift(a, out[0] * away, out[1] * away, out[2] * away), shift(b, out[0] * away, out[1] * away, out[2] * away), out, half - leg * 0.5, o.pitch, { w: 0.055, t: 0.009, twice });
  const neg = (v: V): V => [-v[0], -v[1], -v[2]];
  if (o.sides !== false) for (const out of [s, neg(s)]) face(out, wide / 2, deep / 2, o.crossed === "sides" || o.crossed === "both");
  if (o.tops !== false) for (const out of [u, neg(u)]) face(out, deep / 2, wide / 2, o.crossed === "tops" || o.crossed === "both");
  // Batten plates.
  const l = far(a, b);
  const long = Math.min(0.42, l * 0.2);
  const seam = { pitch: 0.1, edge: 0.035, rows: 2, least: 0.1 };
  for (const at of [long / 2, l - long / 2]) {
    const c = along(a, b, at / l);
    const on = (v: V, h: number): V => [c[0] + v[0] * h, c[1] + v[1] * h, c[2] + v[2] * h];
    for (const k of [-1, 1]) {
      if (o.sides !== false) f.batten(on(s, k * (wide / 2 + 0.014)), k > 0 ? d : neg(d), u, long, deep, seam);
      if (o.tops !== false) f.batten(on(u, k * (deep / 2 + 0.014)), k > 0 ? s : neg(s), d, wide, long, seam);
    }
  }
  f.rivets(null);
}

/** The domed cap on the end of a pin. */
const CAP = (r: number): [number, number][] => [
  [r * 1.5, 0],
  [r * 1.5, r * 0.34],
  [r * 1.02, r * 0.5],
  [r * 0.92, r * 1.0],
  [0, r * 1.36],
];

/** A rod with a turnbuckle or sleeve nut a fifth of the way along. */
function windRod(f: Fab, a: V, b: V, r: number, at = 0.2) {
  f.rod(a, b, r, 4);
  const [c, d] = [along(a, b, at), along(a, b, at + 0.34 / far(a, b))];
  f.rod(c, d, r * 2.1, 5);
}

/** One span of one truss. */
export function drawTruss(f: Fab, g: Grips, lines: Line[], p: number, q: number) {
  const line = lines[p]!;
  const n = S.panels;
  const at = (i: number) => g.node(p, i);
  const [T, B, M, F] = [line.top[q]!, line.low[q]!, line.mid[q]!, line.floor[q]!];
  const truss = { rust: 0.34, dust: 0.35 };

  for (let k = 0; k < n; k++) {
    // Top chord: four leaves with their flanges, laced over and under.
    g.member(f, p, line.is.top[q]![k]!);
    const [a, b] = [at(T[k]!), at(T[k + 1]!)];
    f.paint(COAT.truss, truss).rivets(SEAM);
    for (const x of [-0.3, 0.3]) f.bar(ishape(0.508, 0.19, 0.03, 0.02, x), a, b);
    f.rivets(null).paint(COAT.truss, { rust: 0.3, shade: 0.12 });
    for (const x of [-0.105, 0.105]) f.bar(ishape(0.508, 0.18, 0.026, 0.02, x), a, b, UP, { skip: [1, 5, 7, 11] });
    const { u } = axes(a, b);
    for (const side of [1, -1]) {
      const h = 0.255 * side;
      f.lace(shift(a, u[0] * h, u[1] * h, 0), shift(b, u[0] * h, u[1] * h, 0), [u[0] * side, u[1] * side, 0], 0.3, 0.8, { w: 0.08, t: 0.012, twice: side < 0 });
    }

    // Bottom chord: eight eyebars, each panel's set between the next one's.
    g.member(f, p, line.is.low[q]![k]!);
    f.paint(COAT.bars, { rust: 0.5, dust: 0.4 });
    const [c, d] = [at(B[k]!), at(B[k + 1]!)];
    for (let i = 0; i < 8; i++) {
      const x = (i - 3.75 + (k % 2 ? 0.5 : 0)) * 0.086;
      f.eyebar(shift(c, 0, 0, x), shift(d, 0, 0, x), 0.1524, 0.0381, 0.178, i === 0 || i === 7 ? 10 : 5);
    }

    // The strut at half height, or the pair of flat bars that ties it to the point of the lens.
    g.member(f, p, line.is.strut[q]![k]!);
    const [e, h] = [at(M[k]!), at(M[k + 1]!)];
    if (k === 0 || k === n - 1)
      for (const x of [-0.13, 0.13]) f.paint(COAT.bars, truss).eyebar(shift(e, 0, 0, x), shift(h, 0, 0, x), 0.1524, 0.0254, 0.16, 12);
    else {
      f.paint(COAT.truss, truss);
      lacedBar(f, shift(e, 0.16, 0, 0), shift(h, -0.16, 0, 0), UP, 0.26, 0.26, 0.064, { pitch: 0.5, crossed: "sides", tops: false });
    }
  }

  for (let k = 1; k < n; k++) {
    const [t, m, b, floor] = [at(T[k]!), at(M[k]!), at(B[k]!), at(F[k]!)];
    // Post: four angles laced on every face, on pin plates.
    f.paint(COAT.truss, { rust: 0.4, dust: 0.3 });
    for (const [half, from, to] of [
      [0, shift(m, 0, 0.02, 0), shift(t, 0, -0.29, 0)],
      [1, shift(b, 0, 0.22, 0), shift(m, 0, -0.02, 0)],
    ] as const) {
      g.member(f, p, line.is.post[q]![k]![half]!);
      if (far(from, to) > 0.7) lacedBar(f, from, to, X, 0.3, 0.34, 0.089, { pitch: 0.5, crossed: "tops" });
      f.rivets({ pitch: 0.1, edge: 0.04, rows: 2, least: 0.1 });
      const [end, way] = half ? [b, 1] : [t, -1];
      for (const x of [-0.055, 0.055]) f.plate(rect(0.24, 0.62), shift(end, 0, way * 0.2, x), X, UP, 0.02);
    }
    // Pins, with their caps.
    g.at(f, p, T[k]!);
    f.paint(COAT.truss, truss).rivets({ pitch: 0.12, edge: 0.05, rows: 4, least: 0.2 });
    const slope = axes(at(T[k - 1]!), at(T[k + 1]!));
    for (const x of [-0.327, 0.327]) f.plate(rect(1.15, 0.4), shift(t, 0, 0, x), slope.d, slope.u, 0.02);
    for (const y of [-0.27, 0.27]) f.plate(rect(0.78, 0.72), shift(t, slope.u[0] * y, slope.u[1] * y, 0), slope.s, slope.d, 0.016);
    f.rivets(null).paint(COAT.bars, { rust: 0.45, dust: 0.3 });
    for (const side of [-1, 1]) f.turned(CAP(0.07), shift(t, 0, 0, side * 0.337), [0, 0, side], 6);
    g.at(f, p, B[k]!);
    f.rod(shift(b, 0, 0, -0.42), shift(b, 0, 0, 0.42), 0.075, 10);
    for (const side of [-1, 1]) f.turned(CAP(0.095), shift(b, 0, 0, side * 0.39), [0, 0, side], 8);

    // Hangers: two flats with bars between them, from the pin down to the floor beam.
    g.member(f, p, line.is.hanger[q]![k]!);
    f.paint(COAT.truss, { rust: 0.45 });
    const low = shift(floor, 0, -0.25, 0);
    for (const x of [-0.2, 0.2]) f.beam(shift(low, 0, 0, x), shift(b, 0, 0.06, x), 0.019, 0.1016, X);
    if (b[1] - floor[1] > 1.1) f.lace(shift(floor, 0, 0.35, 0), shift(b, 0, -0.28, 0), X, 0.2, 0.5, { w: 0.05, t: 0.012 });

    // Diagonals: flat bars, let out into a sleeve and a pair of threaded rods near the lower pin.
    if (k < n - 1)
      for (const [which, from, to, side] of [
        ["up", B[k]!, T[k + 1]!, -0.09],
        ["down", B[k + 1]!, T[k]!, 0.09],
      ] as const) {
        const m0 = line.is[which][q]![k]!;
        g.member(f, p, m0);
        const heavy = line.plane.members[m0]!.deep > 0.15;
        const [lo, hi] = [shift(at(from), 0, 0, side), shift(at(to), 0, 0, side)];
        f.paint(COAT.bars, { rust: 0.38, dust: 0.2 });
        if (heavy) f.eyebar(lo, hi, SECTIONS.flat.deep, SECTIONS.flat.wide, 0.2, 12);
        else {
          const l = far(lo, hi);
          const nut = along(lo, hi, 2.1 / l);
          f.beam(nut, along(lo, hi, 1 - 0.1 / l), SECTIONS.rod.wide, SECTIONS.rod.deep);
          f.turned(
            [
              [0.045, -0.2],
              [0.062, -0.14],
              [0.062, 0.12],
              [0.03, 0.26],
            ],
            nut,
            [(hi[0] - lo[0]) / l, (hi[1] - lo[1]) / l, 0],
            7,
          );
          for (const w of [-0.055, 0.055]) f.rod(shift(lo, 0, 0, w), shift(nut, 0, 0, w * 0.4), 0.019, 5);
        }
      }
  }

  // The cast head at the middle of the bridge and the ends, where the lens comes to a point on its post.
  const tip = at(q ? T[n]! : T[0]!);
  const inward = q ? -1 : 1;
  g.at(f, p, q ? T[n]! : T[0]!);
  f.paint(COAT.truss, truss).rivets({ pitch: 0.13, edge: 0.055, rows: 6, least: 0.3 });
  for (const x of [-0.44, 0.44])
    f.plate(
      facing(
        [
          [-0.42, -0.75],
          [0.62, -0.75],
          [0.95, 0.2],
          [0.75, 0.62],
          [-0.42, 0.45],
        ],
        inward,
      ),
      shift(tip, 0, 0, x),
      X,
      UP,
      0.026,
    );
  f.rivets(null);
  if (q === 0) {
    // The middle post's head holds both spans.
    const mid = at(T[n]!);
    g.at(f, p, T[n]!);
    f.paint(COAT.truss, truss);
    const ring: [number, number][] = [
      [-0.95, 0.2],
      [-0.62, -0.75],
      [0.62, -0.75],
      [0.95, 0.2],
      [0.75, 0.62],
      [-0.75, 0.62],
    ];
    for (const x of [-0.44, 0.44]) f.plate(ring, shift(mid, 0, 0, x), X, UP, 0.026);
    f.paint(COAT.bars, truss);
    for (const side of [-1, 1]) f.turned(CAP(0.11), shift(mid, 0, 0, side * 0.455), [0, 0, side], 14);
  }
}

/** Struts and rods between two neighbouring truss lines, in one span. */
export function drawWind(f: Fab, g: Grips, lines: Line[], p: number, q: number) {
  const [a, b] = [lines[p]!, lines[p + 1]!];
  const n = S.panels;
  const wear = { rust: 0.35, dust: 0.35 };
  for (let k = 1; k < n; k++) {
    const row = (which: "top" | "mid" | "low") => [a[which][q]![k]!, b[which][q]![k]!] as const;
    const [m0, m1] = row("mid");
    g.across(f, p, m0, p + 1, m1);
    f.paint(COAT.truss, wear);
    lacedBar(f, shift(g.node(p, m0), 0, 0, 0.17), shift(g.node(p + 1, m1), 0, 0, -0.17), UP, 0.36, 0.26, 0.07, { pitch: 0.5, crossed: "sides", tops: false });
    const [t0, t1] = row("top");
    if (k > 1 && k < n - 1) {
      g.across(f, p, t0, p + 1, t1);
      lacedBar(f, shift(g.node(p, t0), 0, -0.08, 0.4), shift(g.node(p + 1, t1), 0, -0.08, -0.4), UP, 0.4, 0.26, 0.07, { pitch: 0.5, crossed: "sides", tops: false });
      // Sway rods between the two struts.
      for (const [i, j] of [
        [t0, m1],
        [m0, t1],
      ] as const) {
        g.across(f, p, i, p + 1, j);
        windRod(f, shift(g.node(p, i), 0, 0, 0.3), shift(g.node(p + 1, j), 0, 0, -0.3), 0.014, i === m0 ? 0.2 : 0.76);
      }
    }
    // Crossed rods in the plane of the top chord and at half height.
    if (k < n - 1)
      for (const which of ["top", "mid"] as const) {
        const [i0, i1, j0, j1] = [a[which][q]![k]!, a[which][q]![k + 1]!, b[which][q]![k]!, b[which][q]![k + 1]!];
        const y = which === "top" ? 0.12 : 0.2;
        for (const [i, j, h] of [
          [i0, j1, 0],
          [i1, j0, 0.045],
        ] as const) {
          g.across(f, p, i, p + 1, j);
          windRod(f, shift(g.node(p, i), 0, y + h, 0.36), shift(g.node(p + 1, j), 0, y + h, -0.36), 0.0145);
        }
      }
  }
}

const EDGE = S.lines[2] + S.walk;
/** Where the floor's cross lines are: a beam at every panel point. */
const beams = (from: number, to: number) => {
  const out: number[] = [];
  for (let k = -S.panels; k <= S.panels; k++) {
    const x = k * S.panel;
    if (x >= from - 0.01 && x <= to + 0.01) out.push(x);
  }
  return out;
};

/** Floor beams, stringers and bracing under the road of one span. */
export function drawFloor(f: Fab, g: Grips, q: number) {
  g.floor(f);
  const [x0, x1] = [(q - 1) * SPAN, q * SPAN];
  const red = { rust: 0.5, shade: 0.08, dust: 0.1 };
  const at = beams(x0, x1).filter((x) => q === 0 || x > 0.01);
  for (const x of at) {
    const y = roadAt(x) - S.slab - S.beam / 2;
    const z = S.lines[2] + 0.5;
    f.paint(COAT.floor, red).rivets({ pitch: 0.16, edge: 0.06, rows: 2, least: 0.5 });
    // In three lengths, so that it can bend over the middle truss.
    const cuts = [-z, S.lines[1], z];
    for (let k = 1; k < cuts.length; k++) f.bar(ishape(S.beam, 0.32, 0.016, 0.028), [x, y, cuts[k - 1]!], [x, y, cuts[k]!]);
    f.rivets(null);
    for (let k = -5; k <= 5; k++) for (const side of [-1, 1]) f.beam([x + side * 0.055, y - S.beam / 2 + 0.03, k * 1.5], [x + side * 0.055, y + S.beam / 2 - 0.03, k * 1.5], 0.012, 0.09, X);
    // Brackets that carry the sidewalks.
    for (const side of [-1, 1]) {
      const top = y + S.beam / 2;
      f.rivets({ pitch: 0.16, edge: 0.05, rows: 2, least: 0.2 });
      f.plate(
        [
          [0, 0],
          [0, -S.beam],
          [EDGE - z - 0.05, -0.4],
          [EDGE - z - 0.05, 0],
        ],
        [x, top, side * z],
        [0, 0, side],
        UP,
        0.014,
        false,
      );
      f.rivets(null);
      f.beam([x, top - S.beam + 0.012, side * z], [x, top - 0.4, side * (EDGE - 0.05)], 0.26, 0.022);
      f.beam([x, top - 0.012, side * z], [x, top - 0.012, side * (EDGE - 0.05)], 0.26, 0.022);
    }
  }
  // Stringers, flush with the tops of the beams, and the channels along the outer edges.
  const rows: number[] = [];
  for (const p of [0, 1]) {
    const [a, b] = [S.lines[p]! + 0.75, S.lines[p + 1]! - 0.75];
    for (let k = 0; k < 5; k++) rows.push(a + ((b - a) * k) / 4);
  }
  const all = beams(x0, x1);
  for (let k = 1; k < all.length; k++) {
    const [a, b] = [all[k - 1]!, all[k]!];
    const y = (x: number) => roadAt(x) - S.slab;
    f.paint(COAT.floor, { ...red, shade: 0.14 });
    for (const z of rows) f.bar(ishape(0.53, 0.2, 0.012, 0.018), [a + 0.1, y(a) - 0.27, z], [b - 0.1, y(b) - 0.27, z], UP, { skip: [1, 5, 7, 11] });
    for (const side of [-1, 1]) {
      f.bar(ishape(0.36, 0.16, 0.01, 0.014), [a, y(a) - 0.18, side * (S.lines[2] + 1.6)], [b, y(b) - 0.18, side * (S.lines[2] + 1.6)], UP, { skip: [1, 5, 7, 11] });
      f.paint(COAT.floor, { rust: 0.3 }).rivets({ pitch: 0.3, edge: 0.06, rows: 2, least: 0.4 });
      f.bar(ishape(0.62, 0.12, 0.012, 0.018), [a, y(a) - 0.2, side * EDGE], [b, y(b) - 0.2, side * EDGE]);
      f.rivets(null);
    }
    // Wind bracing under the floor, and the service pipes on the downstream side.
    for (const p of [0, 1]) {
      const [z0, z1] = [S.lines[p]!, S.lines[p + 1]!];
      const low = (x: number) => roadAt(x) - S.slab - S.beam + 0.12;
      f.paint(COAT.floor, { ...red, shade: 0.2 });
      f.beam([a, low(a), z0], [b, low(b), z1], 0.1, 0.012);
      f.beam([a, low(a) + 0.015, z1], [b, low(b) + 0.015, z0], 0.1, 0.012);
    }
    f.paint("#77736b", { rust: 0.4 });
    for (const [z, h, r] of [
      [-EDGE + 0.75, -0.62, 0.1],
      [-EDGE + 1.1, -0.66, 0.06],
    ] as const)
      f.rod([a, y(a) + h, z], [b, y(b) + h, z], r, 8);
  }
}

/** The stations a strip of road is laid through. */
const stations = (from: number, to: number) => {
  const xs = [from];
  for (let k = -S.panels * 2; k <= S.panels * 2; k++) {
    const x = (k * S.panel) / 2;
    if (x > from + 0.01 && x < to - 0.01) xs.push(x);
  }
  xs.push(to);
  return xs;
};
/** Half a finger joint. */
const JOINT = 0.16;

/** Road, paint lines, kerbs, sidewalks. `x0` to `x1` is one span or one approach. */
export function drawPaving(f: Fab, g: Grips, x0: number, x1: number) {
  g.floor(f);
  f.rivets(null);
  const xs = stations(x0, x1);
  const n: V = UP;
  // The crown falls 1.5 per cent to each kerb.
  const strip = (z0: number, z1: number, mid: number, from = x0, to = x1, lift = 0) => {
    const y = (x: number, z: number) => roadAt(x) - Math.abs(z - mid) * 0.015 + lift;
    const at = from === x0 && to === x1 ? xs : stations(from, to);
    for (let k = 1; k < at.length; k++) {
      const [a, b] = [at[k - 1]!, at[k]!];
      f.quad([a, y(a, z1), z1], [b, y(b, z1), z1], [b, y(b, z0), z0], [a, y(a, z0), z0], n);
    }
  };
  const road = () => f.paint(COAT.road, { mud: 0.22, dust: 0.3 });
  for (const p of [0, 1]) {
    const [a, b] = [S.lines[p]! + S.kerb, S.lines[p + 1]! - S.kerb];
    const mid = (a + b) / 2;
    const line = (c: string) => f.paint(c, { rust: 0.6, dust: 0.2 });
    const edge = 0.32;
    road();
    strip(a, a + edge, mid);
    strip(b - edge, b, mid);
    line(COAT.white);
    strip(a + edge, a + edge + 0.12, mid);
    strip(b - edge - 0.12, b - edge, mid);
    road();
    if (p === 0) {
      // Two-way, with a double yellow line.
      strip(a + edge + 0.12, mid - 0.18, mid);
      strip(mid + 0.18, b - edge - 0.12, mid);
      strip(mid - 0.07, mid + 0.07, mid);
      line(COAT.yellow);
      strip(mid - 0.18, mid - 0.07, mid);
      strip(mid + 0.07, mid + 0.18, mid);
    } else {
      // One-way, its two lanes divided by ten-foot dashes thirty feet apart.
      strip(a + edge + 0.12, mid - 0.06, mid);
      strip(mid + 0.06, b - edge - 0.12, mid);
      for (let x = x0; x < x1 - 0.01; x += 12.19) {
        line(COAT.white);
        strip(mid - 0.06, mid + 0.06, mid, x, Math.min(x1, x + 3.05));
        road();
        if (x + 3.05 < x1) strip(mid - 0.06, mid + 0.06, mid, x + 3.05, Math.min(x1, x + 12.19));
      }
    }
    // The underside of the slab.
    f.paint("#8d887e", { shade: 0.35 });
    for (let k = 1; k < xs.length; k++) {
      const [u, v] = [xs[k - 1]!, xs[k]!];
      f.quad([u, roadAt(u) - S.slab, a], [v, roadAt(v) - S.slab, a], [v, roadAt(v) - S.slab, b], [u, roadAt(u) - S.slab, b], [0, -1, 0]);
    }
  }
  // Sidewalks, 15 cm up, with scored joints every panel quarter.
  for (const side of [-1, 1]) {
    const [a, b] = [side * (S.lines[2] + S.kerb), side * EDGE];
    const [z0, z1] = [Math.min(a, b), Math.max(a, b)];
    const slab = S.panel / 4;
    const count = Math.max(1, Math.round((x1 - x0) / slab));
    for (let k = 0; k < count; k++) {
      const [u, v] = [x0 + ((x1 - x0) * k) / count, x0 + ((x1 - x0) * (k + 1)) / count];
      const y = (x: number) => roadAt(x) + 0.15;
      f.paint(COAT.walk, { mud: 0.12, dust: 0.25 }).tone(0.95 + ((k * 7) % 5) * 0.022);
      f.quad([u + 0.012, y(u), z1], [v - 0.012, y(v), z1], [v - 0.012, y(v), z0], [u + 0.012, y(u), z0], n);
      f.paint("#55514a");
      f.quad([v - 0.04, y(v) - 0.012, z1], [v + 0.04, y(v) - 0.012, z1], [v + 0.04, y(v) - 0.012, z0], [v - 0.04, y(v) - 0.012, z0], n);
    }
    f.paint("#8d887e", { shade: 0.3 });
    for (let k = 1; k < xs.length; k++) {
      const [u, v] = [xs[k - 1]!, xs[k]!];
      f.quad([u, roadAt(u) - 0.05, z0], [v, roadAt(v) - 0.05, z0], [v, roadAt(v) - 0.05, z1], [u, roadAt(u) - 0.05, z1], [0, -1, 0]);
      for (const z of [z0, z1])
        f.face([u, roadAt(u) - 0.05, z], [v, roadAt(v) - 0.05, z], [v, roadAt(v) + 0.15, z], [u, roadAt(u) + 0.15, z]);
    }
  }
}

/** Steel parapets beside the trusses, lattice panels, and the outer railings. */
export function drawRails(f: Fab, g: Grips, x0: number, x1: number) {
  g.floor(f);
  const xs = stations(x0, x1);
  // One parapet: a stepped steel box, in lengths with a gap between them.
  const step = (z: number, side: number) => {
    const w = (v: number) => z + side * v;
    for (let k = 1; k < xs.length; k++) {
      const [a, b] = [xs[k - 1]! + 0.012, xs[k]! - 0.012];
      const line: [number, number][] = [
        [0, 0],
        [0, 0.28],
        [-0.035, 0.32],
        [-0.035, 0.7],
        [0, 0.74],
        [0, 0.86],
        [-0.24, 0.86],
        [-0.24, 0],
      ];
      f.paint(COAT.rail, { rust: 0.35, mud: 0.3, dust: 0.3 });
      for (let e = 0; e < line.length - 1; e++) {
        const [p, r] = [line[e]!, line[e + 1]!];
        const at = (x: number, q: [number, number]): V => [x, roadAt(x) + q[1], w(q[0])];
        const [p0, p1, p2, p3] = [at(a, p), at(b, p), at(b, r), at(a, r)];
        if (side > 0) f.face(p0, p1, p2, p3);
        else f.face(p1, p0, p3, p2);
      }
    }
  };
  for (const z of S.lines) {
    const inner = z === S.lines[1];
    if (inner || z < 0) step(z + S.kerb, 1);
    if (inner || z > 0) step(z - S.kerb, -1);
    // The slot the truss stands in is plated over.
    f.paint(COAT.rail, { rust: 0.5, dust: 0.7, mud: 0.3 });
    const [a, b] = [z - S.kerb + (inner || z > 0 ? 0.24 : 0), z + S.kerb - (inner || z < 0 ? 0.24 : 0)];
    for (let k = 1; k < xs.length; k++) {
      const [u, v] = [xs[k - 1]!, xs[k]!];
      f.quad([u, roadAt(u) - 0.02, b], [v, roadAt(v) - 0.02, b], [v, roadAt(v) - 0.02, a], [u, roadAt(u) - 0.02, a], UP);
      f.quad([u, roadAt(u) - 0.06, z - S.kerb], [v, roadAt(v) - 0.06, z - S.kerb], [v, roadAt(v) - 0.06, z + S.kerb], [u, roadAt(u) - 0.06, z + S.kerb], [0, -1, 0]);
    }
  }
  const y = (x: number) => roadAt(x) + 0.15;
  const per = S.panel / 4;
  const bays = Math.max(1, Math.round((x1 - x0) / per));
  for (const side of [-1, 1]) {
    // Lattice panels between the sidewalk and the truss.
    const z = side * (S.lines[2] + S.kerb - 0.03);
    f.paint(COAT.rail, { rust: 0.45, dust: 0.3 });
    for (let k = 0; k < bays; k += 2) {
      const [a, b] = [x0 + ((x1 - x0) * k) / bays, x0 + ((x1 - x0) * Math.min(bays, k + 2)) / bays];
      for (const h of [0.1, 0.92]) f.bar(rect(0.05, 0.06), [a, y(a) + h, z], [b, y(b) + h, z]);
      f.lace([a, y(a) + 0.51, z - 0.006], [b, y(b) + 0.51, z - 0.006], [0, 0, side], 0.4, 0.42, { w: 0.032, t: 0.006, twice: true });
      f.beam([a, y(a), z], [a, y(a) + 0.98, z], 0.06, 0.06, X, true);
    }
    // Outer railing: posts, three rails, square pickets.
    const o = side * (EDGE - 0.12);
    f.paint(COAT.rail, { rust: 0.3, dust: 0.3 });
    for (let k = 0; k <= bays; k++) {
      const x = x0 + ((x1 - x0) * k) / bays;
      f.beam([x, y(x), o], [x, y(x) + 1.12, o], 0.07, 0.07, X, true);
      if (k === bays) break;
      const b = x0 + ((x1 - x0) * (k + 1)) / bays;
      if (k % 2 === 0) {
        const e = x0 + ((x1 - x0) * Math.min(bays, k + 2)) / bays;
        for (const [w, h, up] of [
          [0.09, 0.05, 1.1],
          [0.04, 0.04, 0.96],
          [0.04, 0.04, 0.12],
        ] as const)
          f.bar(rect(w, h), [x, y(x) + up, o], [e, y(e) + up, o]);
      }
      const count = 13;
      for (let c = 1; c < count; c++) {
        const w = x + ((b - x) * c) / count;
        f.picket([w, y(w) + 0.13, o], [w, y(w) + 0.95, o], 0.021);
      }
    }
  }
}

/** The finger joints over the three main piers. */
export function drawJoints(f: Fab, g: Grips) {
  for (const x of [-SPAN, 0, SPAN]) {
    g.still(f);
    for (const p of [0, 1]) {
      const [a, b] = [S.lines[p]! + S.kerb, S.lines[p + 1]! - S.kerb];
      const mid = (a + b) / 2;
      const y = (z: number) => roadAt(x) - Math.abs(z - mid) * 0.015;
      f.paint("#1d1c1b");
      f.quad([x - JOINT, roadAt(x) - 0.09, b], [x + JOINT, roadAt(x) - 0.09, b], [x + JOINT, roadAt(x) - 0.09, a], [x - JOINT, roadAt(x) - 0.09, a], UP);
      f.paint("#6d6b67", { rust: 0.35, mud: 0.25 });
      const pitch = 0.12;
      const count = Math.floor((b - a) / pitch);
      for (const side of [-1, 1]) {
        f.quad(
          ...(side > 0
            ? ([[x + 0.1, y(a), b], [x + JOINT, y(a), b], [x + JOINT, y(a), a], [x + 0.1, y(a), a]] as [V, V, V, V])
            : ([[x - JOINT, y(a), b], [x - 0.1, y(a), b], [x - 0.1, y(a), a], [x - JOINT, y(a), a]] as [V, V, V, V])),
          UP,
        );
        for (let k = 0; k < count; k++) {
          const z = a + (k + (side > 0 ? 0.25 : 0.75)) * pitch;
          const [u, v] = side > 0 ? [x - 0.075, x + 0.1] : [x - 0.1, x + 0.075];
          f.quad([u, y(z), z + 0.026], [v, y(z), z + 0.026], [v, y(z), z - 0.026], [u, y(z), z - 0.026], UP);
          f.quad([u, y(z) - 0.07, z + 0.026], [v, y(z) - 0.07, z + 0.026], [v, y(z), z + 0.026], [u, y(z), z + 0.026], Z);
        }
      }
    }
  }
}
export { EDGE, JOINT, stations };
export const LIGHTS = [3, 6, 10] as const;

/** Lamps hung from the struts at half height, over both roads. Shades go in `f`, the globes in `glass`. */
export function drawLamps(f: Fab, glass: Fab, g: Grips, lines: Line[], q: number) {
  for (const p of [0, 1])
    for (const k of LIGHTS) {
      const [i, j] = [lines[p]!.mid[q]![k]!, lines[p + 1]!.mid[q]![k]!];
      const z = (S.lines[p]! + S.lines[p + 1]!) / 2;
      const o: V = [g.node(p, i)[0], TIP - 0.18, z];
      for (const x of [f, glass]) g.across(x, p, i, p + 1, j);
      f.paint(COAT.iron, { rust: 0.3 });
      f.rod(o, shift(o, 0, -0.8, 0), 0.025, 6);
      f.turned(
        [
          [0.04, 0],
          [0.07, 0.08],
          [0.1, 0.1],
          [0.1, 0.34],
          [0.1, 0.34],
          [0.24, 0.4],
          [0.3, 0.52],
          [0.3, 0.52],
          [0.27, 0.52],
        ],
        shift(o, 0, -0.8, 0),
        [0, -1, 0],
        12,
      );
      glass.paint("#f1ead8").turned(
        [
          [0.2, 0.44],
          [0.24, 0.6],
          [0.2, 0.76],
          [0.1, 0.86],
          [0, 0.89],
        ],
        shift(o, 0, -0.8, 0),
        [0, -1, 0],
        14,
      );
    }
}

/** One span of the bridge from far off: each member a plain bar of its true size. */
export function drawPlain(f: Fab, g: Grips, lines: Line[], q: number) {
  f.rivets(null);
  lines.forEach((line, p) => {
    line.plane.members.forEach((m, e) => {
      const [a, b] = [g.node(p, m.i), g.node(p, m.j)];
      const mid = (a[0] + b[0]) / 2;
      if (m.kind === "tower" ? q !== (mid < 1 ? 0 : 1) : mid < 0 !== (q === 0)) return;
      g.member(f, p, e);
      f.paint(m.kind === "eyebar" || m.kind === "diagonal" ? COAT.bars : COAT.truss, { rust: 0.3, dust: 0.3 });
      // Laced members let light through, so they are drawn narrower than they are.
      const k = m.kind === "post" || m.kind === "strut" ? 0.6 : 1;
      f.bar(rect(Math.max(0.05, m.wide * k), Math.max(0.05, m.deep * k)), a, b, Math.abs(b[0] - a[0]) < 0.1 ? X : UP);
    });
    if (p === 2) return;
    const next = lines[p + 1]!;
    for (let k = 1; k < S.panels; k++)
      for (const which of k > 1 && k < S.panels - 1 ? (["top", "mid"] as const) : (["mid"] as const)) {
        const [i, j] = [line[which][q]![k]!, next[which][q]![k]!];
        g.across(f, p, i, p + 1, j);
        f.paint(COAT.truss, { rust: 0.3 }).bar(rect(0.14, 0.24), g.node(p, i), g.node(p + 1, j));
      }
  });
}
