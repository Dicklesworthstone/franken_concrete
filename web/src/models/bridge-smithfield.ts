/**
 * The Smithfield Street Bridge over the Monongahela in numbers: its dimensions, and the three truss lines as nodes and
 * members that a frame solver can read. `bridge-hero.ts` draws it from these.
 *
 * Gustav Lindenthal, 1883: two lenticular (Pauli) spans of 360 ft. Thirteen panels of 27 ft 7 5/8 in a span, trusses
 * 50 ft deep on circular arcs, 25 ft 8 in apart, a floor cambered 18 in a span, the middle posts fixed and each end
 * post rocking on a 6 in pin, four-leaf top chords of 20 in plates and 4 x 4 in angles, forged eyebars up to
 * 1 13/16 in thick below: all from his own paper, in the record HAER PA-2. The third truss of 1891 stands where it was
 * moved in 1911. Where the record is silent (web bars, hangers, floor), sizes follow photographs and the practice of
 * the 1880s.
 */
import { bars, boxed, Frame, laced, section } from "./bridge-plane";

const FT = 0.3048;
const IN = 0.0254;

export const SMITHFIELD = {
  spans: 2,
  panels: 13,
  /** One panel, m: 27 ft 7 5/8 in. */
  panel: 27 * FT + 7.625 * IN,
  /** Between the chords at mid-span, m. */
  depth: 50 * FT,
  /** Truss lines across the river's flow, m. The old pair stands downstream, at -z. */
  lines: [-7.645, 0.178, 7.645] as const,
  /** River at normal pool is y = 0. The road stands this high at the piers, m, */
  road: 14.0,
  /** and this much higher in the middle of each span, m: 18 in. */
  camber: 18 * IN,
  /** Fall of the approach spans, m/m. */
  grade: 0.022,
  /** Length of the plate-girder span at each end, m, and of the abutment past it. */
  approach: 28,
  abutment: 4,
  /** Slab under the road, floor beams, m. */
  slab: 0.2,
  beam: 1.07,
  /** From the centre of a truss to the kerb line, and to the outer edge of the sidewalk beyond the outer trusses, m. */
  kerb: 0.6,
  walk: 3.2,
  /** Pier tops: 11 ft thick, 56 ft long, m. */
  pier: { thick: 11 * FT, long: 56 * FT, top: 11.7, batter: 1 / 24 },
  /** Centre of the pins under the posts, m. */
  shoe: 12.2,
  /** Dead weight on one truss, kg/m: 800 short tons to each span of two trusses. */
  dead: 3310,
  /** Steel, Pa. */
  modulus: 200e9,
  /** Working stress of the chords, Pa: 15 ksi. */
  stress: 103e6,
} as const;

const S = SMITHFIELD;
export const SPAN = S.panel * S.panels;
/** The road's far ends, m from the middle pier. */
export const REACH = SPAN + S.approach + S.abutment;

/** Height of the road's crown over the river, m, at x metres from the middle pier. */
export function roadAt(x: number): number {
  const a = Math.abs(x);
  if (a >= SPAN) return S.road - (a - SPAN) * S.grade;
  const t = (a / SPAN) * 2 - 1;
  return S.road + S.camber * (1 - t * t);
}

/** The bottom chord just clears the sidewalk in the middle of the span, so the lens hangs from there. */
export const TIP = S.road + S.camber + 0.3 + S.depth / 2;
const half = SPAN / 2;
const radius = (half * half + (S.depth / 2) ** 2) / S.depth;
/** Rise of the chord above the line through its ends, m. */
const arc = (k: number) => Math.sqrt(radius * radius - (k * S.panel - half) ** 2) - (radius - S.depth / 2);

/** Sections, from the record where it gives them. */
export const SECTIONS = {
  /** Four leaves, each a 20 x 1/2 in plate with four 4 x 4 x 1/2 in angles. */
  top: section("chord", 0.0645, 2.5e-3, 0.508, 0.79, 1.2),
  /** Eight steel eyebars, 6 x 1 1/2 in. */
  low: bars("eyebar", 8, 0.1524, 0.0381, 0.66),
  /** Four 3 1/2 in angles, laced on all faces. */
  post: laced("post", 0.3, 0.34, 0.0064),
  strut: laced("strut", 0.26, 0.26, 0.0038),
  /** Flat bars that tie the ends of the struts to the points of the lens. */
  tie: bars("eyebar", 2, 0.1524, 0.0254, 0.3),
  /** The single flat bar that works hardest in each end panel, and the adjustable ones elsewhere. */
  flat: bars("diagonal", 1, 0.2032, 0.0318, 0.032),
  rod: bars("diagonal", 1, 0.1016, 0.0254, 0.026),
  hanger: bars("hanger", 2, 0.1016, 0.019, 0.36),
  end: boxed("tower", 0.56, 0.6, 0.032),
  middle: boxed("tower", 0.66, 0.6, 0.038),
} as const;

/** One truss line: its plane, and which node and member is which, by span and panel. */
export interface Line {
  plane: Frame;
  /** Nodes 0 to 13 of each span; 0 and 13 are its points. */
  top: number[][];
  low: number[][];
  mid: number[][];
  /** Floor beams 0 to 13 of each span. */
  floor: number[][];
  /** Members, by span and panel or panel point. */
  is: Record<"top" | "low" | "strut" | "up" | "down", number[][]> & {
    /** Upper and lower half of each post. */
    post: [number, number][][];
    hanger: number[][];
    /** Under and over the floor, at the three piers. */
    leg: [number, number][];
  };
  feet: number[];
}

export function trussLine(z: number): Line {
  const f = new Frame(z, S.modulus);
  const line: Line = {
    plane: f,
    top: [],
    low: [],
    mid: [],
    floor: [],
    is: { top: [], low: [], strut: [], up: [], down: [], post: [], hanger: [], leg: [] },
    feet: [],
  };
  const n = S.panels;
  const c = SECTIONS;
  const floorAt = (x: number) => roadAt(x) - S.slab - 0.1;
  const heads: number[] = [];
  const steps: number[] = [];
  for (const x of [-SPAN, 0, SPAN]) {
    const foot = f.node(x, S.shoe);
    const step = f.node(x, floorAt(x));
    const head = f.node(x, TIP);
    const s = x ? c.end : c.middle;
    line.is.leg.push([f.join(foot, step, s), f.join(step, head, s)]);
    // The middle post stands square on its casting; the end posts rock.
    f.rest(foot, true, true, x === 0);
    line.feet.push(foot);
    steps.push(step);
    heads.push(head);
  }
  for (let q = 0; q < S.spans; q++) {
    const x0 = (q - 1) * SPAN;
    const [head, tail] = [heads[q]!, heads[q + 1]!];
    const [top, low, mid, floor]: number[][] = [[head], [head], [head], [steps[q]!]];
    for (let k = 1; k < n; k++) {
      const x = x0 + k * S.panel;
      top!.push(f.node(x, TIP + arc(k)));
      mid!.push(f.node(x, TIP));
      low!.push(f.node(x, TIP - arc(k)));
      floor!.push(f.node(x, floorAt(x)));
    }
    top!.push(tail);
    low!.push(tail);
    mid!.push(tail);
    floor!.push(steps[q + 1]!);
    line.top.push(top!);
    line.low.push(low!);
    line.mid.push(mid!);
    line.floor.push(floor!);
    const run = (nodes: number[], s: (k: number) => (typeof c)[keyof typeof c]) => nodes.slice(1).map((b, k) => f.join(nodes[k]!, b, s(k)));
    line.is.top.push(run(top!, () => c.top));
    line.is.low.push(run(low!, () => c.low));
    line.is.strut.push(run(mid!, (k) => (k === 0 || k === n - 1 ? c.tie : c.strut)));
    line.is.post.push([]);
    line.is.hanger.push([]);
    line.is.up.push([]);
    line.is.down.push([]);
    for (let k = 1; k < n; k++) {
      line.is.post[q]![k] = [f.join(mid![k]!, top![k]!, c.post), f.join(low![k]!, mid![k]!, c.post)];
      line.is.hanger[q]![k] = f.join(floor![k]!, low![k]!, c.hanger);
      if (k === n - 1) break;
      const flat = k === 1 || k === n - 2;
      line.is.up[q]![k] = f.join(low![k]!, top![k + 1]!, flat && k > 1 ? c.flat : c.rod);
      line.is.down[q]![k] = f.join(top![k]!, low![k + 1]!, flat && k === 1 ? c.flat : c.rod);
    }
    for (let k = q ? 1 : 0; k <= n; k++) f.deck.push(floor![k]!);
  }
  // The floor, as what is left of a truss's share once its own members are counted.
  const own = f.members.reduce((sum, m) => {
    const [a, b] = [f.nodes[m.i]!, f.nodes[m.j]!];
    return sum + m.mass * Math.hypot(a[0] - b[0], a[1] - b[1]);
  }, 0);
  f.floor(S.dead - own / (2 * SPAN));
  return line;
}

/** How a wheel at z is shared between the three truss lines, by the floor beam as a simple lever. */
export function shareAt(z: number): [number, number, number] {
  const [a, b, c] = S.lines;
  const t = z <= b ? (z - a) / (b - a) : (z - b) / (c - b);
  return z <= b ? [1 - t, t, 0] : [0, 1 - t, t];
}
