/**
 * Cut stone: piers laid course by course from rock-faced blocks with drafted margins, headers over stretchers, under
 * two projecting coping courses. Follows the masonry specification quoted in HAER PA-2: courses 24 in thick at the
 * foot to 16 in at the top, stones 4 to 7 ft long, a 1 in draft round every face.
 */
import { rng } from "./kit";
import type { Fab, V, XY } from "./bridge-mesh";

export interface Laid {
  /** Plan at the top, under the coping, as x and z, m. */
  plan: XY[];
  /** Plan centre. */
  x?: number;
  z?: number;
  bottom: number;
  top: number;
  /** Outward slope, m/m. */
  batter: number;
  colour: string;
  seed: number;
  /** Height of the lowest and highest course, m. */
  courses?: [number, number];
  /** Coping courses, each standing this far out, m. */
  coping?: number[];
  /** How far the rock face stands out of its margin, m. */
  rough?: number;
  /** Leaves out any side that faces this way, because it is buried. */
  buried?: XY;
}

/** Moves each side of a plan out by `d`. */
function spread(plan: XY[], d: number): XY[] {
  const n = plan.length;
  return plan.map((p, i) => {
    const [a, b] = [plan[(i + n - 1) % n]!, plan[(i + 1) % n]!];
    const out = (u: XY, v: XY): XY => {
      const l = Math.hypot(v[0] - u[0], v[1] - u[1]);
      return [-(v[1] - u[1]) / l, (v[0] - u[0]) / l];
    };
    const [m, k] = [out(a, p), out(p, b)];
    const s = d / (1 + m[0] * k[0] + m[1] * k[1]);
    return [p[0] + (m[0] + k[0]) * s, p[1] + (m[1] + k[1]) * s];
  });
}
/** The same plan, walked with the outside on the side `spread` takes it to be. */
const above = (plan: XY[]): XY[] => {
  let area = 0;
  plan.forEach((p, i) => {
    const q = plan[(i + 1) % plan.length]!;
    area += p[0] * q[1] - q[0] * p[1];
  });
  return area < 0 ? plan : [...plan].reverse();
};

export function lay(f: Fab, o: Laid) {
  const r = rng(o.seed);
  const plan = above(o.plan);
  const [cx, cz] = [o.x ?? 0, o.z ?? 0];
  const [low, high] = o.courses ?? [0.61, 0.46];
  const coping = o.coping ?? [0.1, 0.2];
  const rough = o.rough ?? 0.045;
  const capHeight = 0.38;
  const top = o.top - coping.length * capHeight;
  const heights = [o.bottom];
  while (heights.at(-1)! < top - 0.2) {
    const y = heights.at(-1)!;
    heights.push(y + low + ((high - low) * (y - o.bottom)) / (top - o.bottom));
  }
  const k = (top - o.bottom) / (heights.at(-1)! - o.bottom);
  heights.forEach((y, i) => (heights[i] = o.bottom + (y - o.bottom) * k));
  const at = (p: XY, y: number): V => [cx + p[0], y, cz + p[1]];
  const wear = (c: string, shade = 0) => f.paint(c, { rust: 0.6, shade, dust: 0.35 });
  f.rivets(null);
  f.hold = null;

  for (let c = 1; c < heights.length; c++) {
    const [y0, y1] = [heights[c - 1]!, heights[c]!];
    const [p0, p1] = [spread(plan, (o.top - y0) * o.batter), spread(plan, (o.top - y1) * o.batter)];
    plan.forEach((_, i) => {
      const j = (i + 1) % plan.length;
      const [a0, b0, a1, b1] = [p0[i]!, p0[j]!, p1[i]!, p1[j]!];
      const long = Math.hypot(b0[0] - a0[0], b0[1] - a0[1]);
      // Headers and stretchers take turns, course by course, with a little of the quarry in their lengths.
      const mean = c % 2 ? 2.2 : 1.5;
      const cuts = [0];
      const count = Math.max(1, Math.round(long / mean));
      for (let s = 1; s < count; s++) cuts.push((s + (r() - 0.5) * 0.36) / count);
      cuts.push(1);
      const n: V = (() => {
        const l = long || 1;
        const [x, z] = [-(b0[1] - a0[1]) / l, (b0[0] - a0[0]) / l];
        const m = Math.hypot(1, o.batter);
        return [x / m, o.batter / m, z / m];
      })();
      if (o.buried && n[0] * o.buried[0] + n[2] * o.buried[1] > 0.9) return;
      const wall = (s: number, t: number, d: number): V => {
        const [a, b] = [
          [a0[0] + (b0[0] - a0[0]) * s, a0[1] + (b0[1] - a0[1]) * s],
          [a1[0] + (b1[0] - a1[0]) * s, a1[1] + (b1[1] - a1[1]) * s],
        ] as const;
        const p = at([a[0]! + (b[0]! - a[0]!) * t, a[1]! + (b[1]! - a[1]!) * t], y0 + (y1 - y0) * t);
        return [p[0] + n[0] * d, p[1] + n[1] * d, p[2] + n[2] * d];
      };
      for (let s = 1; s < cuts.length; s++) {
        const [u0, u1] = [cuts[s - 1]!, cuts[s]!];
        const w = (u1 - u0) * long;
        const [eu, ev] = [0.028 / long, 0.028 / (y1 - y0)];
        const tone = 0.84 + r() * 0.34;
        // The joint, then the drafted margin sloping out to the broken face.
        wear(o.colour, 0.42).tone(tone * 0.8);
        const outer = [wall(u0, 0, -0.012), wall(u1, 0, -0.012), wall(u1, 1, -0.012), wall(u0, 1, -0.012)] as const;
        const d = () => rough * (0.25 + r() * 0.75);
        const inner = [wall(u0 + eu, ev, d()), wall(u1 - eu, ev, d()), wall(u1 - eu, 1 - ev, d()), wall(u0 + eu, 1 - ev, d())] as const;
        for (let e = 0; e < 4; e++) f.face(outer[e]!, outer[(e + 1) % 4]!, inner[(e + 1) % 4]!, inner[e]!);
        wear(o.colour).tone(tone);
        const bulge = rough * (0.9 + r() * 0.9);
        const mid = wall(u0 + (u1 - u0) * (0.35 + r() * 0.3), 0.35 + r() * 0.3, bulge);
        // Shaded as one rounded face: the corners look outward, the middle straight ahead.
        const along: V = [(b0[0] - a0[0]) / long, 0, (b0[1] - a0[1]) / long];
        const lean = Math.min(0.32, (rough * 2.4) / Math.min(w, y1 - y0));
        const first = f.put(mid[0], mid[1], mid[2], n[0], n[1], n[2]);
        inner.forEach((p, e) => {
          const [su, sv] = [e === 0 || e === 3 ? -lean * 0.6 : lean * 0.6, e < 2 ? -lean : lean];
          const l = Math.hypot(1, su, sv);
          f.put(p[0], p[1], p[2], (n[0] + along[0] * su) / l, (n[1] + sv) / l, (n[2] + along[2] * su) / l);
        });
        for (let e = 0; e < 4; e++) f.tri(first, first + 1 + e, first + 1 + ((e + 1) % 4));
      }
    });
  }
  // Coping: dressed stone, with its own joints.
  let y = top;
  coping.forEach((d, c) => {
    const [ring, inset] = [spread(plan, d), spread(plan, d - 0.03)];
    const next = y + capHeight;
    // Mortar, just inside the face.
    const core = spread(plan, d - 0.04);
    wear("#6a6458", 0.4);
    core.forEach((a, i) => {
      const b = core[(i + 1) % core.length]!;
      f.face(at(a, y), at(b, y), at(b, next - 0.01), at(a, next - 0.01));
    });
    ring.forEach((a, i) => {
      const b = ring[(i + 1) % ring.length]!;
      const long = Math.hypot(b[0] - a[0], b[1] - a[1]);
      const count = Math.max(1, Math.round(long / 1.9));
      for (let s = 0; s < count; s++) {
        const gap = 0.006 / long;
        const cut = (from: XY, to: XY): [XY, XY] => {
          const p = (t: number): XY => [from[0] + (to[0] - from[0]) * t, from[1] + (to[1] - from[1]) * t];
          return [p(s / count + gap), p((s + 1) / count - gap)];
        };
        const [[u, v], [u1, v1]] = [cut(a, b), cut(inset[i]!, inset[(i + 1) % ring.length]!)];
        wear(o.colour).tone(1.02 + r() * 0.16);
        f.face(at(u, y + 0.006), at(v, y + 0.006), at(v, next - 0.03), at(u, next - 0.03));
        f.face(at(u, next - 0.03), at(v, next - 0.03), at(v1, next), at(u1, next));
      }
    });
    const under = c ? spread(plan, coping[c - 1]!) : plan;
    wear(o.colour, 0.3);
    ring.forEach((a, i) => {
      const j = (i + 1) % ring.length;
      f.face(at(a, y + 0.006), at(under[i]!, y + 0.006), at(under[j]!, y + 0.006), at(ring[j]!, y + 0.006));
    });
    y = next;
    if (c === coping.length - 1) {
      wear(o.colour).tone(1.05);
      f.polygon(
        inset.map((p) => at(p, y)),
        [0, 1, 0],
      );
    }
  });
}

/** A river pier: chamfered downstream, a pointed cutwater upstream (+z). */
export const riverPier = (thick: number, long: number): XY[] => {
  const [a, b] = [thick / 2, long / 2];
  return [
    [-a, -b + 0.95],
    [-a * 0.5, -b],
    [a * 0.5, -b],
    [a, -b + 0.95],
    [a, b - 0.2],
    [0, b + 1.55],
    [-a, b - 0.2],
  ];
};
export const plainPier = (thick: number, long: number): XY[] => [
  [-thick / 2, -long / 2],
  [thick / 2, -long / 2],
  [thick / 2, long / 2],
  [-thick / 2, long / 2],
];
