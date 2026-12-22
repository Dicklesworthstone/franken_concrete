/**
 * The Smithfield Street Bridge's gateways and what stands on its piers: the cream steel portals of 1915 at each end
 * (three riveted columns, two basket-handle arches, a corbelled and embattled cornice, lantern turrets, corbel figures
 * and torch lamps), the arched bracing over the middle pier, the plate-girder approach spans, and the cast shoes that
 * the posts rock on. Heights are scaled from the elevation drawing and photographs; no drawing gives them.
 */
import { type Fab, ishape, rect, type V, type XY } from "./bridge-mesh";
import { roadAt, SMITHFIELD as S, SPAN, TIP } from "./bridge-smithfield";
import { COAT, EDGE, type Grips } from "./bridge-truss";

const X: V = [1, 0, 0];
const Z: V = [0, 0, 1];
const UP: V = [0, 1, 0];

/** Heights above the road at the pier, m. */
const SPRING = 4.9;
const CROWN = 7.35;
const BAND = 8.35;
const CORNICE = 9.05;
const COL = 0.5;

const arch = (t: number) => SPRING + (CROWN - SPRING) * (1 - Math.abs(t) ** 2.5) ** (1 / 2.5);

/** One gateway at pier `x`; `out` is the way traffic comes from. */
export function drawPortal(f: Fab, glass: Fab, g: Grips, x: number, out: 1 | -1) {
  g.still(f);
  g.still(glass);
  const y0 = roadAt(x);
  const cream = (shade = 0) => f.paint(COAT.portal, { rust: 0.24, shade, dust: 0.25 });
  const dark = () => f.paint("#a99a78", { rust: 0.3, shade: 0.1 });
  const rows = { pitch: 0.14, edge: 0.05, rows: 2, least: 0.12 };

  for (const z of S.lines) {
    // Column: a box with corner strips standing proud and a riveted belt at the arch springing.
    cream();
    f.rivets(null).block(x - COL - 0.14, x + COL + 0.14, y0, y0 + 0.95, z - COL - 0.14, z + COL + 0.14);
    dark();
    f.block(x - COL - 0.2, x + COL + 0.2, y0, y0 + 0.2, z - COL - 0.2, z + COL + 0.2);
    f.block(x - COL - 0.18, x + COL + 0.18, y0 + 0.95, y0 + 1.07, z - COL - 0.18, z + COL + 0.18);
    cream(0.06).rivets(null);
    f.block(x - COL, x + COL, y0 + 1.07, y0 + CORNICE, z - COL, z + COL);
    cream().rivets(rows);
    for (const [a, b] of [
      [-1, -1],
      [1, -1],
      [1, 1],
      [-1, 1],
    ] as const) {
      const [cx, cz] = [x + a * COL, z + b * COL];
      const [u, v] = [cx - a * 0.19, cz - b * 0.19];
      const e = 0.03;
      f.block(Math.min(cx + a * e, u), Math.max(cx + a * e, u), y0 + 1.07, y0 + CORNICE, Math.min(cz + b * e, v), Math.max(cz + b * e, v), { top: false });
    }
    // The riveted seam down the middle of each outer face.
    f.rivets({ pitch: 0.14, edge: 0.04, rows: 2, least: 0.1 });
    f.plate(rect(0.2, SPRING - 1.6), [x + out * (COL + 0.012), y0 + 1.07 + (SPRING - 1.6) / 2, z], [0, 0, out], UP, 0.018);
    f.rivets(null);
    figure(f, [x + out * (COL + 0.02), y0 + SPRING - 0.2, z], out);
    turret(f, x, y0 + CORNICE, z);
  }

  for (const p of [0, 1]) {
    const [z0, z1] = [S.lines[p]! + COL, S.lines[p + 1]! - COL];
    const [mid, half] = [(z0 + z1) / 2, (z1 - z0) / 2];
    const n = 22;
    const pts = Array.from({ length: n + 1 }, (_, k): XY => {
      const q = Math.cos(Math.PI * (1 - k / n));
      return [mid + q * half, y0 + arch(q)];
    });
    const top = y0 + CORNICE;
    for (const side of [-1, 1]) {
      const fx = x + side * 0.36;
      // Spandrel plate, then the angle that borders the arch.
      cream(0.03);
      for (let k = 1; k <= n; k++) {
        const [a, b] = [pts[k - 1]!, pts[k]!];
        const q: [V, V, V, V] = [
          [fx, a[1], a[0]],
          [fx, b[1], b[0]],
          [fx, top, b[0]],
          [fx, top, a[0]],
        ];
        if (side < 0) f.quad(...q, [-1, 0, 0]);
        else f.quad(q[1], q[0], q[3], q[2], X);
      }
      cream().rivets({ pitch: 0.13, edge: 0.06, rows: 1, least: 0.05 });
      for (let k = 1; k <= n; k++) {
        const [a, b] = [pts[k - 1]!, pts[k]!];
        const l = Math.hypot(b[0] - a[0], b[1] - a[1]);
        const [nz, ny] = [-(b[1] - a[1]) / l, (b[0] - a[0]) / l];
        const e = fx + side * 0.03;
        const w = 0.15;
        const q: [V, V, V, V] = [
          [e, a[1], a[0]],
          [e, a[1] + ny * w, a[0] + nz * w],
          [e, b[1] + ny * w, b[0] + nz * w],
          [e, b[1], b[0]],
        ];
        if (side > 0) f.quad(...q, X);
        else f.quad(q[1], q[0], q[3], q[2], [-1, 0, 0]);
      }
      f.rivets(null);
      // Trefoil corbel table under the cornice.
      const count = 11;
      const step = (z1 - z0) / count;
      for (let k = 0; k < count; k++) {
        const z = z0 + step * (k + 0.5);
        const e = fx + side * 0.09;
        dark();
        f.block(Math.min(fx, e + side * 0.06), Math.max(fx, e + side * 0.06), y0 + BAND, y0 + CORNICE, z - step * 0.5 - 0.035, z - step * 0.5 + 0.035, { bottom: true });
        const lobe = (cz: number, cy: number, r: number, from: number, to: number): XY[] => Array.from({ length: 4 }, (_, i) => {
          const q = from + ((to - from) * i) / 3;
          return [cz + Math.cos(q) * r, cy + Math.sin(q) * r];
        });
        const w = step * 0.5 - 0.03;
        const open: XY[] = [...lobe(-w * 0.52, 0.2, w * 0.48, Math.PI, Math.PI * 0.4), ...lobe(0, 0.34, w * 0.46, Math.PI * 0.85, Math.PI * 0.15), ...lobe(w * 0.52, 0.2, w * 0.48, Math.PI * 0.6, 0)];
        const h = CORNICE - BAND;
        cream();
        // The plate between the brackets, cut away below in three lobes.
        for (let i = 1; i < open.length; i++) {
          const [a, b] = [open[i - 1]!, open[i]!];
          const q: [V, V, V, V] = [
            [e, y0 + BAND + a[1], z + a[0]],
            [e, y0 + BAND + b[1], z + b[0]],
            [e, y0 + BAND + h, z + b[0]],
            [e, y0 + BAND + h, z + a[0]],
          ];
          if (b[0] - a[0] < 1e-4) continue;
          if (side < 0) f.quad(...q, [-1, 0, 0]);
          else f.quad(q[1], q[0], q[3], q[2], X);
          f.face(...((side < 0 ? [q[1], q[0], [fx, q[0][1], q[0][2]], [fx, q[1][1], q[1][2]]] : [q[0], q[1], [fx, q[1][1], q[1][2]], [fx, q[0][1], q[0][2]]]) as [V, V, V, V]));
        }
      }
    }
    // Soffit of the arch.
    cream(0.14).rivets({ pitch: 0.14, edge: 0.06, rows: 2, least: 0.3 });
    for (let k = 1; k <= n; k++) {
      const [a, b] = [pts[k - 1]!, pts[k]!];
      f.face([x - 0.4, b[1], b[0]], [x + 0.4, b[1], b[0]], [x + 0.4, a[1], a[0]], [x - 0.4, a[1], a[0]]);
    }
    f.rivets(null);
    // Cornice, battlements, and the city's shield over the crown.
    cream();
    f.block(x - 0.56, x + 0.56, y0 + CORNICE, y0 + CORNICE + 0.16, z0 - 0.02, z1 + 0.02, { bottom: true });
    f.block(x - 0.44, x + 0.44, y0 + CORNICE + 0.16, y0 + CORNICE + 0.4, z0, z1);
    const teeth = 9;
    for (let k = 0; k < teeth; k++) {
      const z = z0 + ((z1 - z0) * (k + 0.5)) / teeth;
      cream();
      f.block(x - 0.44, x + 0.44, y0 + CORNICE + 0.4, y0 + CORNICE + 0.8, z - 0.2, z + 0.2);
      dark();
      f.block(x - 0.5, x + 0.5, y0 + CORNICE + 0.8, y0 + CORNICE + 0.88, z - 0.25, z + 0.25, { bottom: true });
    }
    shield(f, [x + out * 0.47, y0 + BAND + 0.12, mid], out);
  }
  // Torch lamps on the outer columns, over the sidewalks.
  for (const side of [-1, 1]) torch(f, glass, [x, y0 + 4.35, side * (S.lines[2] + COL)], side);
}

/** A corbel carved as a half figure holding a wheel, under a small battlement. `out` is the way it looks along x. */
function figure(f: Fab, o: V, out: number) {
  const p = (x: number, y: number, z: number): V => [o[0] + x * out, o[1] + y, o[2] + z];
  f.paint("#c4b68f", { rust: 0.12, shade: 0.08 });
  f.block(Math.min(o[0], o[0] + out * 0.32), Math.max(o[0], o[0] + out * 0.32), o[1] + 0.42, o[1] + 0.52, o[2] - 0.4, o[2] + 0.4, { bottom: true });
  for (const z of [-0.33, -0.11, 0.11, 0.33]) f.block(Math.min(o[0], o[0] + out * 0.32), Math.max(o[0], o[0] + out * 0.32), o[1] + 0.52, o[1] + 0.62, o[2] + z - 0.06, o[2] + z + 0.06);
  const ball = (c: V, r: number, stretch = 1, seg = 8) =>
    f.turned(
      Array.from({ length: 6 }, (_, k): XY => {
        const q = (k / 5) * Math.PI;
        return [Math.sin(q) * r, -Math.cos(q) * r * stretch];
      }),
      c,
      UP,
      seg,
    );
  ball(p(0.2, 0.24, 0), 0.105, 1.25);
  ball(p(0.1, 0.3, 0), 0.13, 0.9, 8);
  ball(p(0.1, -0.02, 0), 0.2, 0.85);
  for (const z of [-1, 1]) {
    ball(p(0.1, 0.05, z * 0.22), 0.1, 1, 8);
    f.rod(p(0.12, 0.04, z * 0.25), p(0.2, -0.17, z * 0.24), 0.062, 7);
    f.rod(p(0.2, -0.17, z * 0.24), p(0.27, -0.13, z * 0.08), 0.052, 7);
  }
  // The wheel.
  f.turned(
    [
      [0, 0],
      [0.13, 0],
      [0.15, 0.02],
      [0.15, 0.05],
      [0, 0.05],
    ],
    p(0.24, -0.1, 0),
    [out, 0, 0],
    14,
  );
  for (let k = 0; k < 10; k++) {
    const q = (k / 10) * Math.PI * 2;
    f.beam(p(0.265, -0.1 + Math.sin(q) * 0.13, Math.cos(q) * 0.13), p(0.265, -0.1 + Math.sin(q) * 0.18, Math.cos(q) * 0.18), 0.045, 0.04, X, true);
  }
  // Leaves gather to a drop below.
  f.turned(
    [
      [0, -0.62],
      [0.04, -0.6],
      [0.07, -0.54],
      [0.06, -0.5],
      [0.2, -0.36],
      [0.27, -0.26],
      [0.2, -0.22],
    ],
    p(0.06, 0, 0),
    UP,
    10,
  );
}

function shield(f: Fab, o: V, out: number) {
  const ring: XY[] = [
    [0, -0.58],
    [0.28, -0.4],
    [0.42, -0.08],
    [0.42, 0.36],
    [-0.42, 0.36],
    [-0.42, -0.08],
    [-0.28, -0.4],
  ];
  const at = (x: number): V => [o[0] + out * x, o[1], o[2]];
  const side: V = [0, 0, -out];
  f.rivets(null).paint("#e0d3ae", { rust: 0.1 }).plate(ring, at(0.02), side, UP, 0.12);
  f.paint("#2d4a86").plate(
    ring.map(([x, y]) => [x * 0.84, y * 0.84 + 0.01]),
    at(0.09),
    side,
    UP,
    0.02,
  );
  f.paint("#d6b45a", { dust: 0.1 });
  for (const [z, y] of [
    [-0.2, 0.16],
    [0.2, 0.16],
    [0, -0.24],
  ] as const) f.turned([[0.085, 0], [0.085, 0.02], [0, 0.03]], [o[0] + out * 0.1, o[1] + y, o[2] + z], [out, 0, 0], 10);
  // Chequers across the middle.
  for (let k = 0; k < 6; k++) f.paint(k % 2 ? "#e9e6da" : "#23262b").plate(rect(0.105, 0.1, -0.265 + k * 0.106, 0), at(0.105), side, UP, 0.01, false);
  // A three-towered castle for a crest.
  f.paint("#d3c08d", { rust: 0.1 });
  for (const [z, h, w] of [
    [-0.24, 0.3, 0.15],
    [0, 0.46, 0.2],
    [0.24, 0.3, 0.15],
  ] as const) {
    const [x0, x1] = [Math.min(o[0], o[0] + out * 0.12), Math.max(o[0], o[0] + out * 0.12)];
    f.block(x0, x1, o[1] + 0.36, o[1] + 0.36 + h, o[2] + z - w / 2, o[2] + z + w / 2);
    f.block(x0 - 0.02, x1 + 0.02, o[1] + 0.36 + h, o[1] + 0.4 + h, o[2] + z - w / 2 - 0.03, o[2] + z + w / 2 + 0.03, { bottom: true });
  }
}

/** The lantern on top of a column: a gabled base, an open cage, a spire, and a spiked ball. */
function turret(f: Fab, x: number, y: number, z: number) {
  const cream = (shade = 0) => f.paint(COAT.portal, { rust: 0.2, shade, dust: 0.2 }).rivets(null);
  cream();
  f.block(x - 0.68, x + 0.68, y, y + 0.18, z - 0.68, z + 0.68, { bottom: true });
  f.block(x - 0.54, x + 0.54, y + 0.18, y + 1.0, z - 0.54, z + 0.54);
  // A pointed gable on each face, over a small lancet.
  for (const [n, s] of [
    [X, [0, 0, -1]],
    [[-1, 0, 0], Z],
    [Z, X],
    [[0, 0, -1], [-1, 0, 0]],
  ] as [V, V][]) {
    const at = (d: number): V => [x + n[0] * d, y + 0.18, z + n[2] * d];
    f.plate(
      [
        [-0.46, 0],
        [0.46, 0],
        [0.46, 0.8],
        [0, 1.34],
        [-0.46, 0.8],
      ],
      at(0.56),
      s,
      UP,
      0.07,
    );
    f.paint("#4a463d", { shade: 0.3 }).plate(
      [
        [-0.13, 0.16],
        [0.13, 0.16],
        [0.13, 0.62],
        [0, 0.86],
        [-0.13, 0.62],
      ],
      at(0.6),
      s,
      UP,
      0.012,
      false,
    );
    cream();
  }
  for (const [a, b] of [
    [-1, -1],
    [1, -1],
    [1, 1],
    [-1, 1],
  ] as const) {
    // Pinnacles at the corners and the legs of the cage.
    f.turned([[0.09, 0], [0.09, 0.32], [0.12, 0.34], [0.12, 0.38], [0, 0.72]], [x + a * 0.52, y + 1.0, z + b * 0.52], UP, 6);
    f.rod([x + a * 0.34, y + 0.98, z + b * 0.34], [x + a * 0.22, y + 2.35, z + b * 0.22], 0.045, 6);
    f.rod([x + a * 0.22, y + 2.35, z + b * 0.22], [x + a * 0.04, y + 3.35, z + b * 0.04], 0.034, 6);
  }
  for (const [h, r] of [
    [1.62, 0.44],
    [2.35, 0.38],
  ] as const) f.turned([[r - 0.07, 0], [r, 0], [r, 0], [r, 0.07], [r, 0.07], [r - 0.07, 0.07]], [x, y + h, z], UP, 8);
  f.rod([x, y + 1.0, z], [x, y + 3.95, z], 0.035, 7);
  f.turned([[0, 0], [0.15, 0.02], [0.15, 0.08], [0.06, 0.16], [0.045, 0.34], [0.02, 0.62], [0, 0.66]], [x, y + 3.3, z], UP, 8);
  // The ball and its spikes.
  const c: V = [x, y + 3.98, z];
  f.turned(
    Array.from({ length: 6 }, (_, k): XY => [Math.sin((k / 5) * Math.PI) * 0.13, -Math.cos((k / 5) * Math.PI) * 0.13]),
    c,
    UP,
    8,
  );
  for (let k = 0; k < 8; k++) {
    const q = (k / 8) * Math.PI * 2;
    f.rod([c[0] + Math.cos(q) * 0.1, c[1], c[2] + Math.sin(q) * 0.1], [c[0] + Math.cos(q) * 0.27, c[1], c[2] + Math.sin(q) * 0.27], 0.028, 4, { r2: 0.002 });
  }
  f.rod([c[0], c[1] + 0.1, c[2]], [c[0], c[1] + 0.42, c[2]], 0.03, 5, { r2: 0.004 });
}

/** A lamp shaped like a torch, on a bracket. */
function torch(f: Fab, glass: Fab, o: V, side: number) {
  f.rivets(null).paint("#c4b68f", { rust: 0.3 });
  const c: V = [o[0], o[1], o[2] + side * 0.62];
  f.beam([o[0], o[1] + 0.02, o[2]], [c[0], c[1] + 0.02, c[2]], 0.12, 0.1, UP, true);
  f.beam([o[0], o[1] - 0.34, o[2]], [c[0], c[1] - 0.04, c[2] - side * 0.14], 0.05, 0.06);
  const band = (r: number, h0: number, h1: number, inner = r - 0.05) =>
    f.turned([[inner, h0], [r, h0], [r, h0], [r, h1], [r, h1], [inner, h1]], c, UP, 14);
  // The basket: a foot, two hoops and six bars around the stem that carries the light.
  f.turned([[0, -1.12], [0.035, -1.1], [0.045, -1.06], [0.02, -1.03], [0.1, -0.98], [0.2, -0.9]], c, UP, 12);
  band(0.24, -0.9, -0.74, 0.02);
  band(0.25, -0.03, 0.13, 0.02);
  band(0.33, 0.42, 0.46, 0.13);
  f.rod([c[0], c[1] - 0.76, c[2]], [c[0], c[1] - 0.02, c[2]], 0.035, 8);
  for (let k = 0; k < 6; k++) {
    const q = ((k + 0.5) / 6) * Math.PI * 2;
    const p = (r: number, h: number): V => [c[0] + Math.cos(q) * r, c[1] + h, c[2] + Math.sin(q) * r];
    f.rod(p(0.2, -0.76), p(0.215, -0.01), 0.016, 5);
    f.rod(p(0.2, 0.11), p(0.27, 0.26), 0.016, 5);
    f.rod(p(0.27, 0.26), p(0.31, 0.44), 0.016, 5);
  }
  f.turned([[0.12, 0.11], [0.12, 0.45], [0.16, 0.49], [0.16, 0.53]], c, UP, 14);
  // An acorn of opal glass, pinched where its cap sits.
  const acorn = Array.from({ length: 13 }, (_, k): XY => {
    const t = k / 12;
    return [0.13 + 0.1 * Math.sin(Math.min(1, t * 1.9) * Math.PI * 0.5) - 0.18 * Math.max(0, t - 0.42) ** 1.5 / 0.44, 0.52 + 0.62 * t];
  });
  glass.paint("#e8eef0").turned(acorn, c, UP, 18);
  f.turned([[0.075, 1.12], [0.075, 1.17], [0.02, 1.2], [0.03, 1.24], [0, 1.32]], c, UP, 10);
}

/** Arched plate bracing and the lattice girder over the middle pier, between the posts. */
export function drawMiddle(f: Fab, g: Grips, nodes: number[]) {
  const y0 = roadAt(0);
  const wear = { rust: 0.35, dust: 0.3 };
  for (const p of [0, 1]) {
    g.across(f, p, nodes[p]!, p + 1, nodes[p + 1]!);
    const [z0, z1] = [S.lines[p]! + 0.3, S.lines[p + 1]! - 0.3];
    const [mid, half] = [(z0 + z1) / 2, (z1 - z0) / 2];
    const [low, high] = [y0 + 5.3, TIP - 0.55];
    const n = 20;
    const line = (t: number) => low + (high - 0.55 - low) * (1 - Math.abs(t) ** 2.3) ** (1 / 2.3);
    f.paint(COAT.truss, wear);
    for (let k = 1; k <= n; k++) {
      const [q0, q1] = [Math.cos(Math.PI * (1 - (k - 1) / n)), Math.cos(Math.PI * (1 - k / n))];
      const [a, b] = [mid + q0 * half, mid + q1 * half];
      const [ya, yb] = [line(q0), line(q1)];
      f.rivets(null);
      f.quad([-0.007, ya, a], [-0.007, yb, b], [-0.007, high, b], [-0.007, high, a], [-1, 0, 0]);
      f.quad([0.007, yb, b], [0.007, ya, a], [0.007, high, a], [0.007, high, b], X);
      // The flange that borders the arch.
      f.rivets({ pitch: 0.14, edge: 0.04, rows: 2, least: 0.15 });
      f.bar(rect(0.26, 0.02), [0, ya, a], [0, yb, b]);
    }
    f.rivets({ pitch: 0.14, edge: 0.05, rows: 1, least: 0.1 });
    for (const side of [-1, 1]) f.bar(ishape(0.16, 0.26, 0.02, 0.02), [side * 0.001, high, z0], [side * 0.001, high, z1]);
    // Lattice girder above.
    for (const h of [high + 0.24, high + 1.85]) f.bar(ishape(0.2, 0.3, 0.02, 0.02), [0, h, z0], [0, h, z1]);
    f.rivets(null);
    const panels = 5;
    for (let k = 0; k < panels; k++) {
      const [a, b] = [z0 + ((z1 - z0) * k) / panels, z0 + ((z1 - z0) * (k + 1)) / panels];
      f.beam([-0.03, high + 0.3, a], [-0.03, high + 1.78, b], 0.012, 0.1, X);
      f.beam([0.03, high + 1.78, a], [0.03, high + 0.3, b], 0.012, 0.1, X);
      if (k) f.beam([0, high + 0.3, a], [0, high + 1.78, a], 0.1, 0.1, X);
    }
  }
}

/** The posts themselves, their castings, and the pins the end posts rock on. */
export function drawPosts(f: Fab, g: Grips, p: number, legs: [number, number][], members: { deep: number; wide: number }[], feet: number[], at: (i: number) => V, ends: V[]) {
  [-SPAN, 0, SPAN].forEach((x, k) => {
    const [under, over] = legs[k]!;
    const { deep, wide } = members[under]!;
    const foot = at(feet[k]!);
    const step = ends[k]!;
    f.paint(COAT.truss, { rust: 0.4, dust: 0.2 }).rivets({ pitch: 0.15, edge: 0.06, rows: 4, least: 0.3 });
    g.member(f, p, under);
    f.bar(rect(wide, deep), [x, foot[1] + 0.12, foot[2]], step, X);
    g.member(f, p, over);
    f.bar(rect(wide, deep), step, [x, TIP - 0.45, foot[2]], X);
    for (const y of [step[1] + 0.9, TIP - 0.55]) f.bar(rect(wide + 0.14, deep + 0.14), [x, y - 0.07, foot[2]], [x, y + 0.07, foot[2]], X, { ends: true });
    g.still(f);
    f.rivets(null).paint(COAT.iron, { rust: 0.6, dust: 0.4 });
    const y = foot[1];
    const z = foot[2];
    f.block(x - 0.85, x + 0.85, S.pier.top, S.pier.top + 0.09, z - 0.75, z + 0.75);
    if (x === 0) {
      // Square on a ribbed pedestal.
      f.block(x - 0.5, x + 0.5, S.pier.top + 0.42, y + 0.13, z - 0.48, z + 0.48);
      for (const q of [-0.36, 0, 0.36]) {
        const rib: XY[] = [
          [-0.76, 0],
          [0.76, 0],
          [0.5, 0.36],
          [-0.5, 0.36],
        ];
        f.plate(rib, [x, S.pier.top + 0.09, z + q], X, UP, 0.06);
        f.plate(rib, [x + q, S.pier.top + 0.09, z], [0, 0, -1], UP, 0.06);
      }
    } else {
      // A six-inch pin in cheeks above and below.
      for (const q of [-0.3, -0.1, 0.1, 0.3]) {
        f.plate([[-0.62, 0], [0.62, 0], [0.17, 0.42], [0.1, 0.52], [-0.1, 0.52], [-0.17, 0.42]], [x, S.pier.top + 0.09, z + q], X, UP, 0.05);
        f.plate([[-0.09, -0.13], [0.09, -0.13], [0.26, 0.14], [-0.26, 0.14]], [x, y, z + q + 0.06], X, UP, 0.05);
      }
      f.paint("#8c8a84", { rust: 0.5 }).rod([x, y, z - 0.42], [x, y, z + 0.42], 0.0762, 14, { ends: true });
      f.paint(COAT.iron, { rust: 0.6 });
      for (const q of [-1, 1]) f.turned([[0.12, 0], [0.12, 0.05], [0.12, 0.05], [0, 0.05]], [x, y, z + q * 0.42], [0, 0, q], 6);
    }
  });
}

/** The plate-girder span at each end: eight girders with stiffeners and cross frames. */
export function drawApproach(f: Fab, g: Grips, side: 1 | -1) {
  g.still(f);
  const [a, b] = [side * (SPAN + 0.25), side * (SPAN + S.approach - 0.2)];
  const deep = 1.42;
  const y = (x: number) => roadAt(x) - S.slab - deep / 2;
  const rows = [-EDGE + 0.12, -7.6, -5.2, -2.4, 0.2, 2.8, 5.4, 7.7, EDGE - 0.12];
  const red = { rust: 0.45, dust: 0.15 };
  const count = 20;
  for (const z of rows) {
    f.paint(COAT.floor, red).rivets({ pitch: 0.13, edge: 0.07, rows: 2, least: 0.6 });
    f.bar(ishape(deep, 0.36, 0.014, 0.03), [a, y(a), z], [b, y(b), z], UP, { ends: true });
    f.rivets(null);
    const outer = Math.abs(z) > EDGE - 1;
    for (let k = 0; k <= count; k += outer ? 1 : 2) {
      const x = a + ((b - a) * k) / count;
      for (const e of [-1, 1]) f.beam([x, y(x) - deep / 2 + 0.03, z + e * 0.06], [x, y(x) + deep / 2 - 0.03, z + e * 0.06], 0.1, 0.09, X);
    }
    // Rockers at the abutment, plates on the cross girder at the pier.
    f.paint(COAT.iron, { rust: 0.6 });
    const [near, last] = [a + side * 0.4, b - side * 0.4];
    f.block(near - 0.2, near + 0.2, SEAT, y(near) - deep / 2, z - 0.2, z + 0.2);
    f.block(last - 0.2, last + 0.2, y(last) - deep / 2 - 0.05, y(last) - deep / 2, z - 0.2, z + 0.2, { bottom: true });
    f.rod([last, ABUTMENT + 0.07, z - 0.18], [last, ABUTMENT + 0.07, z + 0.18], 0.075, 10, { ends: true });
  }
  // The girder across the pier, which reaches out under the sidewalks.
  const x0 = a + side * 0.4;
  f.paint(COAT.floor, red).rivets({ pitch: 0.13, edge: 0.05, rows: 2, least: 0.3 });
  for (const e of [-0.17, 0.17]) {
    const [low, high] = [S.pier.top + 0.06, SEAT];
    f.plate(
      [
        [-EDGE + 0.1, high - 0.26],
        [-7.4, low],
        [7.4, low],
        [EDGE - 0.1, high - 0.26],
        [EDGE - 0.1, high],
        [-EDGE + 0.1, high],
      ],
      [x0 + e, 0, 0],
      Z,
      UP,
      0.02,
    );
  }
  f.rivets(null).block(x0 - 0.26, x0 + 0.26, SEAT - 0.03, SEAT, -EDGE + 0.08, EDGE - 0.08, { bottom: true });
  for (let z = -7.2; z < 7.5; z += 1.2) f.beam([x0 + side * 0.19, S.pier.top + 0.06, z], [x0 + side * 0.19, SEAT - 0.03, z], 0.09, 0.012, X);
  f.paint(COAT.floor, { ...red, shade: 0.15 });
  for (let k = 0; k <= 4; k++) {
    const x = a + ((b - a) * k) / 4;
    for (let i = 1; i < rows.length; i++) {
      const [z0, z1] = [rows[i - 1]!, rows[i]!];
      f.beam([x, y(x) - 0.55, z0], [x, y(x) + 0.5, z1], 0.09, 0.012, UP);
      f.beam([x + 0.02, y(x) + 0.5, z0], [x + 0.02, y(x) - 0.55, z1], 0.09, 0.012, UP);
      f.beam([x, y(x) - 0.58, z0], [x, y(x) - 0.58, z1], 0.09, 0.09, UP);
    }
  }
}
/** The seat of the approach girders at the pier and on the abutment, m. */
const SEAT = roadAt(SPAN + 0.65) - S.slab - 1.42 - 0.05;
export const ABUTMENT = roadAt(SPAN + S.approach) - S.slab - 1.42 - 0.2;
