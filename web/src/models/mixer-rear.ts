/**
 * The back of the mixer: the arched pedestal round the drum's tail with its two rollers, the hopper that takes the load,
 * the collector under the lip, the swinging chute with its fold-over and loose lengths, ladder and platform, water line,
 * controls, lamps and bumper.
 *
 * Shapes follow the drawings in the McNeilus Blue Book: rear pedestal (page 47), ladder (51), rollers (52), hopper
 * (13: 43 1/8 in wide, 25 1/2 in deep, pivots 34 3/4 in apart), main chute (1), collector (47, item 18).
 *
 * Everything is in the truck's frame: metres, y up, +z forward, +x to the driver's left.
 */
import * as THREE from "three";
import { bar, beam, box, cyl, mats, node, paint, prism, tube, v3, type Lenses, type V3 } from "./kit";
import { CHUTE, DRUM, MIXER } from "./mixer-size";
import { LIP } from "./mixer-drum";
import { TAU, copies, pipe, ram, slab, stepsOf, weld, type Detail } from "./pump-parts";
import { alu, bright, chassis, grating, panel, sides, tape, turn } from "./running";

const inch = 0.0254;
/** The arch stands square to the drum's axis this far from the head. */
const ARCH = { at: 4.72, inner: 0.7, outer: 0.83, t: 0.2 } as const;
const HOPPER = { hinge: [3.93, -4.42], wide: (43.125 * inch) / 2, deep: 25.5 * inch, pivots: (34.75 * inch) / 2, tip: (60 * Math.PI) / 180 } as const;
const POST = v3(0, CHUTE.post[0], CHUTE.post[1]);
/** Chute floor above its hinge, and the height of its rim over the floor at the head and the mouth. */
const FLOOR = 0.07;
const DEEP = [0.3, 0.24] as const;
/** The chute's head stands this far behind the post. */
const HEAD = 0.36;
const MOUTH = CHUTE.main - HEAD;
const EXT = CHUTE.extension;

export interface RearPose {
  /** Swing of the chute, positive to the driver's left. */
  swing: number;
  /** Slope of the main chute below level. */
  slope: number;
  /** The fold-over: 0 lies on the main chute, 1 carries on in line with it. */
  fold: number;
  /** Loose lengths hung on the end: 0, 1 or 2. The others stay in their racks. */
  extensions: number;
  /** Charge hopper: 0 down in the drum's mouth, 1 tipped up for washing. */
  hopper: number;
  /** Lower half of the ladder: 0 folded up, 1 down. */
  ladder: number;
}
export interface Rear {
  set(o: RearPose): void;
  /** Where the end of the chute is, in the truck's frame, and which way it points. */
  mouth(): { at: V3; along: V3 };
}

export function* rearParts(body: THREE.Object3D, d: Detail, lens: Lenses, colour: { frame: string; hopper: string }, ends = true): Generator<void, Rear> {
  const mat = paint(colour.frame, { rough: 0.5, coat: 0.35 });
  const red = paint(colour.hopper, { rough: 0.45, coat: 0.4 });
  const wear = { mudTop: 1.9, mudBottom: 0.3, mud: 0.7, dust: 0.45 };
  const g = new THREE.Group();
  frame(g, d, mat);
  rollers(g, d, mat);
  collector(g, d, red);
  ladderAndWater(g, d, mat);
  if (ends) lamps(g, d, lens);
  if (d.fine) workLamps(g, lens);
  yield;
  body.add(weld(d, g, wear, undefined, "concrete"));
  yield;

  /* Hopper on its two pivots, lifted by an air cylinder. */
  const tip = node(body, 0, HOPPER.hinge[0], HOPPER.hinge[1]);
  const bowl = new THREE.Group();
  hopper(bowl, d, red, lens);
  tip.add(weld(d, bowl, { mudTop: 0.4, mudBottom: -1, mud: 0.75, dust: 0.4 }, undefined, "concrete"));
  yield;
  const lifter = ram(body, mats.dark(), d, { bore: 0.0635, rod: 0.022, closed: 0.66, open: 1.08, eye: 0.03, pin: 0.01, axis: v3(1, 0, 0) }, wear);
  const [lugLow, lugHigh] = [v3(-0.8, 3.2, -4.5), v3(-0.5, -0.17, -0.4)];

  /* Chute on its post. */
  const swing = node(body, POST.x, POST.y, POST.z);
  const yoke = new THREE.Group();
  cyl(yoke, mat, 0.13, 0.03, 0, -0.045, 0, { seg: d.seg(32) });
  for (const s of sides) prism(yoke, mat, [[-0.06, -0.03], [0.06, -0.03], [0.035, 0.035], [-0.035, 0.035]], 0.02, "zy", s * 0.1, { bevel: 0.002 });
  cyl(yoke, mats.steel(), 0.018, 0.26, 0, 0, 0, { axis: "x", seg: 14 });
  // The arm below that carries the foot of the lift cylinder.
  prism(yoke, mat, [[-0.02, -0.4], [0.14, -0.36], [0.14, -0.28], [0.06, -0.24], [0.05, -0.05], [-0.02, -0.05]], 0.05, "zy", 0, { bevel: 0.003 });
  cyl(yoke, mats.steel(), 0.014, 0.12, 0, -0.32, 0.1, { axis: "x", seg: 12 });
  swing.add(weld(d, yoke, wear, undefined, "concrete"));
  yield;
  const slope = node(swing);
  const main = new THREE.Group();
  mainChute(main, d, red);
  slope.add(weld(d, main, { mudTop: 0.5, mudBottom: -0.1, mud: 0.75, dust: 0.35 }, undefined, "concrete"));
  yield;
  const lift = ram(swing, mats.dark(), d, { bore: 0.075, rod: 0.044, closed: 0.5, open: 0.76, eye: 0.05, pin: 0.014, axis: v3(1, 0, 0) }, wear);
  const [foot, lug] = [v3(0, -0.32, 0.1), v3(0, 0, 0)];

  const rim = v3(0, FLOOR + DEEP[1] + 0.012, MOUTH);
  const fold = node(slope, rim.x, rim.y, rim.z);
  const over = new THREE.Group();
  looseChute(over, d, red, CHUTE.fold);
  fold.add(weld(d, over, { mudTop: 0.3, mudBottom: -0.4, mud: 0.7, dust: 0.3 }, undefined, "concrete"));
  yield;
  const spare = new THREE.Group();
  looseChute(spare, d, red, EXT);
  const spares = copies(body, weld(d, spare, { mudTop: 0.3, mudBottom: -0.4, mud: 0.7, dust: 0.3 }, undefined, "concrete"), 2);

  yield;
  /* Lower ladder. */
  const lower = node(body, LADDER.x, LADDER.hinge, 0);
  const rungs = new THREE.Group();
  ladder(rungs, d, 0, -0.72, 0);
  lower.add(weld(d, rungs, wear));

  const m = new THREE.Matrix4();
  const turnOf = new THREE.Matrix4();
  const chain = () => {
    for (const o of [swing, slope, fold]) o.updateMatrix();
    return new THREE.Matrix4().multiplyMatrices(swing.matrix, slope.matrix).multiply(fold.matrix);
  };
  let hung = 0;
  return {
    set(o) {
      swing.rotation.y = Math.PI - o.swing;
      slope.rotation.x = o.slope;
      fold.rotation.x = -(1 - o.fold) * Math.PI;
      lug.set(0, FLOOR - 0.12, 0.78).applyAxisAngle(v3(1, 0, 0), o.slope);
      lift.set(foot, lug);
      const end = chain();
      hung = o.extensions;
      sides.forEach((s, i) => {
        if (i < o.extensions) spares(i, m.copy(end).multiply(turnOf.makeTranslation(0, 0.012 * (i + 1), CHUTE.fold + i * EXT)));
        else spares(i, m.makeRotationZ((s * Math.PI) / 2).setPosition(s * RACK.x, RACK.y, RACK.z));
      });
      tip.rotation.x = o.hopper * HOPPER.tip;
      tip.updateMatrix();
      lifter.set(lugLow, lugHigh.clone().applyMatrix4(tip.matrix));
      lower.rotation.z = (1 - o.ladder) * Math.PI;
    },
    mouth() {
      const end = chain();
      const folded = fold.rotation.x < -0.5;
      const at = folded ? v3(0, FLOOR, MOUTH).applyMatrix4(new THREE.Matrix4().multiplyMatrices(swing.matrix, slope.matrix)) : v3(0, -DEEP[1], CHUTE.fold + hung * EXT).applyMatrix4(end);
      return { at, along: v3(0, 0, 1).transformDirection(new THREE.Matrix4().multiplyMatrices(swing.matrix, slope.matrix)) };
    },
  };
}

/* ---------- Pedestal ---------- */

/** A group in the drum's frame. */
const drumFrame = (g: THREE.Object3D) => node(g, 0, DRUM.head[0], DRUM.head[1], { rx: DRUM.tilt });
/** Height in the drum's frame, at `s` from the head, of a height on the truck. */
const across = (y: number, s: number) => (y - DRUM.head[0] - s * Math.sin(DRUM.tilt)) / Math.cos(DRUM.tilt);
const TOP = 1.15;
const BEAM = { y: [1.43, 1.6], z: [-3.38, -3.06] } as const;

function frame(g: THREE.Object3D, d: Detail, mat: THREE.Material) {
  // Two legs and the arch over them, bent from one box.
  const a = drumFrame(g);
  const foot = across(1.4, ARCH.at);
  const n = stepsOf(d, 28, 10);
  const ring = (r: number, back: boolean) => Array.from({ length: n + 1 }, (_, i): [number, number] => {
    const t = ((back ? n - i : i) / n) * Math.PI;
    return [r * Math.cos(t), r * Math.sin(t)];
  });
  slab(a, mat, [[ARCH.outer, foot], ...ring(ARCH.outer, false), [-ARCH.outer, foot], [-ARCH.inner, foot], ...ring(ARCH.inner, true), [ARCH.inner, foot]], ARCH.t, -ARCH.at, { bevel: 0.008 });
  if (d.fine) for (const z of [-ARCH.at - ARCH.t / 2, -ARCH.at + ARCH.t / 2]) // Edge flanges, welded on.
    slab(a, mat, [...ring(ARCH.outer + 0.018, false), ...ring(ARCH.outer - 0.004, true)], 0.012, z, { bevel: 0 });

  // The base across the frame, the wide feet, and the arms forward to the roller beam.
  box(g, mat, 1.72, 0.26, 0.36, 0, TOP + 0.13, -4.79, { r: 0.012 });
  const [b0, b1] = BEAM.z;
  for (const s of sides) {
    const x = s * (ARCH.inner + ARCH.outer) * 0.5;
    prism(g, mat, [[-4.96, 1.4], [b1, 1.4], [b1, BEAM.y[1]], [-4.2, 1.66], [-4.36, 1.95], [-4.46, 2.36], [-4.66, 2.36]], 0.13, "zy", x, { bevel: 0.006 });
    if (d.fine) {
      // Hand hole and lifting eye in the foot.
      for (const [y, z] of [[1.52, -4.1], [1.52, -3.65]] as const) turn(g, mats.black(), s > 0 ? [[0.045, 0], [0.045, 0.002], [0, 0.002]] : [[0, -0.002], [0.045, -0.002], [0.045, 0]], x + s * 0.066, y, z, { axis: "x", seg: 24 });
    }
    // Posts from the subframe.
    box(g, mat, 0.12, 0.3, 0.24, s * 0.4, 1.29, -3.22, { r: 0.006 });
    box(g, mat, 0.36, 0.06, 0.2, s * 0.6, 1.405, -3.22, { r: 0.006 });
  }
  box(g, mat, 1.66, BEAM.y[1] - BEAM.y[0], b1 - b0, 0, (BEAM.y[0] + BEAM.y[1]) / 2, (b0 + b1) / 2, { r: 0.01 });
  if (d.fine) for (const x of [-0.3, 0, 0.3]) cyl(g, mats.black(), 0.05, 0.002, x, BEAM.y[1], (b0 + b1) / 2, { seg: 24 });

  // Post of the chute: a bearing tube held by a frame of plates, braced down to the truck's own frame.
  cyl(g, mat, 0.095, 0.36, POST.x, 1.38, POST.z, { seg: d.seg(32) });
  cyl(g, mats.steel(), 0.11, 0.025, POST.x, 1.56, POST.z, { seg: d.seg(32) });
  for (const y of [1.24, 1.5]) prism(g, mat, [[-0.62, -4.9], [0.62, -4.9], [0.12, POST.z - 0.07], [-0.12, POST.z - 0.07]], 0.014, "xz", y, { bevel: 0.002 });
  for (const s of sides) {
    beam(g, mat, v3(s * 0.6, 1.37, -4.95), v3(s * 0.09, 1.37, POST.z - 0.02), 0.012, 0.25);
    bar(g, mat, v3(s * 0.38, 0.95, MIXER.frameEnd + 0.04), v3(s * 0.05, 1.21, POST.z), 0.022, d.seg(10));
  }
  // Arms that carry the hopper's pivots, and the two rests it lies on.
  const [hy, hz] = HOPPER.hinge;
  for (const s of sides) {
    const x = s * HOPPER.pivots;
    prism(g, mat, [[hz + 0.02, hy - 0.05], [hz - 0.045, hy - 0.02], [hz - 0.045, hy + 0.03], [hz + 0.02, hy + 0.05], [-4.12, 3.86], [-4.12, 3.74]], 0.022, "zy", x, { bevel: 0.002 });
    beam(g, mat, v3(s * 0.8, 3.24, -4.4), v3(s * 0.53, 3.7, -4.76), 0.05, 0.09);
    box(g, mats.hose(), 0.07, 0.03, 0.1, s * 0.515, 3.735, -4.76, { r: 0.005 });
  }
}

/** Two crowned steel rollers under the drum's track, each on a tapered-roller shaft between two ears. */
function rollers(g: THREE.Object3D, d: Detail, mat: THREE.Material) {
  const a = drumFrame(g);
  const { r, w, at } = DRUM.roller;
  const away = DRUM.ring.r + r;
  const z = -DRUM.ring.at;
  for (const s of sides) {
    const n = node(a, s * away * Math.sin(at), -away * Math.cos(at), z, { rz: s * at });
    const base = -r - 0.05;
    for (const k of [1, -1]) {
      prism(n, paint("#5c6266"), [[-0.12, base], [0.12, base], [0.048, 0.03], [0.03, 0.052], [-0.03, 0.052], [-0.048, 0.03]], 0.024, "xy", k * (w / 2 + 0.024), { bevel: 0.004 });
      if (d.fine) {
        cyl(n, mats.steel(), 0.042, 0.014, 0, 0, k * (w / 2 + 0.042), { axis: "z", seg: 24 });
        cyl(n, bright, 0.006, 0.02, 0, 0, k * (w / 2 + 0.056), { axis: "z", seg: 6 });
      }
    }
    cyl(n, mats.steel(), 0.03, w + 0.1, 0, 0, 0, { axis: "z", seg: d.seg(20) });
    box(n, paint("#5c6266"), 0.3, 0.022, w + 0.13, 0, base - 0.011, 0, { r: 0.003 });
    if (d.fine) for (const [x, k] of [[0.13, 1], [0.13, -1], [-0.13, 1], [-0.13, -1]] as const) cyl(n, bright, 0.011, 0.03, x, base + 0.012, k * 0.055, { seg: 6 });
    // Wedge that brings the bracket down to the level beam.
    const [c, q] = [Math.cos(at), Math.sin(at)];
    const pad = (x: number): [number, number] => [s * (away * q + (-base + 0.02) * q + x * c), -away * c - (-base + 0.02) * c + x * q];
    const low = across(BEAM.y[1], DRUM.ring.at) - 0.05;
    const [p0, p1] = [pad(-0.15), pad(0.15)];
    slab(a, mat, s > 0 ? [[p0[0], low], [p1[0], low], p1, p0] : [[p1[0], low], [p0[0], low], p0, p1], 0.2, z, { bevel: 0.002 });
  }
}
/** Turning rollers, for the caller to spin. */
export function makeRollers(body: THREE.Object3D, d: Detail): (turn: number) => void {
  const { r, w, at } = DRUM.roller;
  const away = DRUM.ring.r + r;
  const g = new THREE.Group();
  turn(g, mats.steel(), [[0.034, -w / 2], [0.07, -w / 2], [0.074, -w / 2 + 0.008], [r - 0.012, -w / 2 + 0.008], [r - 0.004, -w / 2], [r, -w / 2 + 0.005], [r, w / 2 - 0.005], [r - 0.004, w / 2], [r - 0.012, w / 2 - 0.008], [0.074, w / 2 - 0.008], [0.07, w / 2], [0.034, w / 2]], 0, 0, 0, { axis: "z", seg: d.seg(48) });
  // Lifting holes in the web show that it turns.
  if (d.fine) for (let i = 0; i < 4; i++) for (const k of [1, -1]) cyl(g, mats.black(), 0.012, 0.002, 0.092 * Math.cos((i * TAU) / 4), 0.092 * Math.sin((i * TAU) / 4), k * (w / 2 - 0.007), { axis: "z", seg: 14 });
  const n = drumFrame(body);
  const put = copies(n, weld(d, g, { mudTop: 0, mudBottom: -1, mud: 0.2, dust: 0.1 }), 2);
  const m = new THREE.Matrix4();
  return (t) => sides.forEach((s, i) => put(i, m.makeRotationZ((-t * DRUM.ring.r) / r).setPosition(s * away * Math.sin(at), -away * Math.cos(at), -DRUM.ring.at)));
}

/* ---------- Where concrete goes in and comes out ---------- */

/** The bowl in the frame of its pivots: rim, throat, and the spout that reaches into the drum between the fins. */
function hopper(g: THREE.Object3D, d: Detail, mat: THREE.Material, lens: Lenses) {
  const { wide, deep, pivots } = HOPPER;
  // Half-width, the ends of each row's curve, and how far the curve sinks and runs back in the middle.
  const rows: [x: number, y: number, z: number, dy: number, dz: number][] = [
    [wide, 0, 0, 0, -deep], [0.515, -0.14, -0.01, -0.02, -0.56], [0.41, -0.3, -0.06, -0.09, -0.4], [0.3, -0.46, 0, -0.18, -0.3],
    [0.268, -0.56, 0.14, -0.22, -0.19], [0.25, -0.7, 0.36, -0.23, -0.12], [0.222, -0.84, 0.56, -0.21, -0.12],
  ];
  const n = stepsOf(d, 28, 8);
  const at = (row: (typeof rows)[number], u: number) => v3(row[0] * Math.cos(u), row[1] + row[3] * Math.sin(u), row[2] + row[4] * Math.sin(u));
  const fine: (typeof rows)[number][] = [];
  const curve = new THREE.CatmullRomCurve3(rows.map((r) => v3(r[0], r[1], r[2])), false, "centripetal");
  const swell = new THREE.CatmullRomCurve3(rows.map((r) => v3(r[3], r[4], 0)), false, "centripetal");
  const steps = stepsOf(d, 18, 6);
  for (let i = 0; i <= steps; i++) {
    const [p, q] = [curve.getPoint(i / steps), swell.getPoint(i / steps)];
    fine.push([p.x, p.y, p.z, q.x, q.y]);
  }
  panel(g, mat, fine.map((row) => Array.from({ length: n + 1 }, (_, i) => at(row, (i / n) * Math.PI))), 0.005, v3(0, 0.1, -0.2), 40);
  // Flat front between the pivots, and a rolled rim.
  prism(g, mat, [[-wide, 0], [-0.515, -0.13], [0.515, -0.13], [wide, 0]], 0.005, "xy", 0, { bevel: 0 });
  pipe(g, mat, d, [...Array.from({ length: n + 1 }, (_, i) => at(rows[0]!, (i / n) * Math.PI))], 0.014, 0, 10);
  cyl(g, mat, 0.014, 2 * wide, 0, 0, 0, { axis: "x", seg: d.seg(10) });
  for (const s of sides) {
    prism(g, mat, [[-0.03, -0.06], [0.03, -0.03], [0.03, 0.03], [-0.03, 0.03]], 0.014, "zy", s * (pivots - 0.024), { bevel: 0.002 });
    cyl(g, bright, 0.012, 0.07, s * pivots, 0, 0, { axis: "x", seg: 12 });
  }
  if (!d.fine) return;
  // Lug for the cylinder, stiffeners down the bowl, and the bar with three red lamps across the back.
  prism(g, mat, [[-0.44, -0.2], [-0.36, -0.2], [-0.35, -0.08], [-0.45, -0.08]], 0.016, "zy", -0.475, { bevel: 0.002 });
  for (const u of [0.28, 0.5, 0.72]) pipe(g, mat, d, fine.slice(1, 9).map((row) => at(row, u * Math.PI).add(v3(0, -0.006, -0.004))), 0.008, 0, 6);
  box(g, mat, 0.5, 0.09, 0.02, 0, -0.07, -deep - 0.008, { r: 0.004 });
  for (const x of [-0.16, 0, 0.16]) {
    cyl(g, mats.black(), 0.038, 0.012, x, -0.07, -deep - 0.02, { axis: "z", seg: 22 });
    cyl(g, lens.red, 0.031, 0.012, x, -0.07, -deep - 0.026, { axis: "z", seg: 22 });
  }
}

/** Wings that catch what falls from the lip and bring it to a round outlet with a rubber boot over the chute's head. */
function collector(g: THREE.Object3D, d: Detail, mat: THREE.Material) {
  const n = stepsOf(d, 48, 16);
  const out = { y: 2.03, r: 0.19 };
  const steps = stepsOf(d, 9, 4);
  const p = (u: number, k: number) => {
    const [c, s] = [Math.cos(u), Math.sin(u)];
    const sq = (v: number, e: number) => Math.sign(v) * Math.abs(v) ** e;
    // Low in front, under the lip; high at the sides; cut down behind, so that the pour can be watched.
    const high = s > 0 ? 2.98 - 0.52 * s ** 2 : 2.98 - 0.72 * Math.abs(s) ** 1.6;
    const top = v3(0.68 * sq(c, 0.75), high, -4.97 + 0.4 * sq(s, 0.75));
    const low = v3(out.r * c, out.y, POST.z + out.r * s);
    const across = k ** 0.85;
    return v3(THREE.MathUtils.lerp(top.x, low.x, across), THREE.MathUtils.lerp(top.y, low.y, k), THREE.MathUtils.lerp(top.z, low.z, across));
  };
  panel(g, mat, Array.from({ length: steps + 1 }, (_, i) => Array.from({ length: n + 1 }, (_, j) => p((j / n) * TAU, i / steps))), 0.005, v3(0, 2.7, -4.97), 40);
  pipe(g, mat, d, Array.from({ length: n + 1 }, (_, j) => p((j / n) * TAU, 0)), 0.011, 0, 8);
  turn(g, mat, [[out.r - 0.004, out.y - 0.05], [out.r + 0.005, out.y - 0.05], [out.r + 0.005, out.y + 0.01], [out.r - 0.004, out.y + 0.01]], 0, 0, POST.z, { seg: d.seg(40) });
  turn(g, mats.hose(), [[out.r + 0.004, 1.86], [out.r + 0.012, 1.86], [out.r + 0.014, out.y - 0.004], [out.r + 0.006, out.y - 0.004]], 0, 0, POST.z, { seg: d.seg(40) });
  if (d.fine) turn(g, bright, [[out.r + 0.015, 1.985], [out.r + 0.018, 1.985], [out.r + 0.018, 2.0], [out.r + 0.015, 2.0]], 0, 0, POST.z, { seg: 40 });
  // Ears bolted to the legs, and struts from the base.
  for (const s of sides) {
    beam(g, mat, v3(s * 0.665, 2.7, -4.86), v3(s * 0.74, 2.7, -4.52), 0.012, 0.16);
    bar(g, mat, v3(s * 0.5, 1.4, -4.85), p(s > 0 ? 0 : Math.PI, 0.72).add(v3(s * 0.014, 0, 0)), 0.018, d.seg(10));
    if (d.fine) for (const y of [2.65, 2.75]) cyl(g, bright, 0.01, 0.02, s * 0.733, y, -4.6, { axis: "x", seg: 6 });
  }
}

interface Section {
  z: number;
  w: number;
  h: number;
  /** Floor height. */
  y: number;
}
/** A round-bottomed trough: the outside in paint, the inside scoured to steel, a bar along each rim. */
function trough(g: THREE.Object3D, d: Detail, mat: THREE.Material, rows: Section[]) {
  const n = stepsOf(d, 18, 6);
  const line = (inset: number) => rows.map(({ z, w, h, y }) => Array.from({ length: n + 1 }, (_, i) => {
    const v = ((-1 + (2 * i) / n) * Math.PI) / 2;
    return v3((w - inset) * Math.sin(v), y + inset + (h - inset) * (1 - Math.cos(v)), z);
  }));
  const over = v3(0, 9, (rows[0]!.z + rows.at(-1)!.z) / 2);
  panel(g, mat, line(0), 0.004, over, 40);
  if (d.fine) panel(g, SCOURED, line(0.0052), 0.001, over, 40);
  for (const s of sides) pipe(g, mat, d, rows.map(({ z, w, h, y }) => v3(s * (w + 0.002), y + h, z)), 0.012, 0, 8);
}
const SCOURED = paint("#8d8a82", { rough: 0.42, metal: 0.55, coat: 0, mud: "#9d998f", dust: "#b0aba0" });

function mainChute(g: THREE.Object3D, d: Detail, mat: THREE.Material) {
  const [w0, w1] = CHUTE.wide.map((w) => w / 2) as [number, number];
  const rows: Section[] = [];
  // The head is rounded like a spoon.
  for (const a of d.fine ? [88, 80, 70, 58, 44, 30, 15] : [85, 50]) {
    const [s, k] = [Math.sin((a * Math.PI) / 180), Math.cos((a * Math.PI) / 180)];
    const y = DEEP[0] * 0.92 * (1 - k ** 0.6);
    rows.push({ z: -HEAD * s, w: w0 * k ** 0.8, h: DEEP[0] - y, y: FLOOR + y });
  }
  for (let i = 0; i <= 8; i++) {
    const t = i / 8;
    rows.push({ z: MOUTH * t, w: w0 + (w1 - w0) * t ** 0.85, h: DEEP[0] + (DEEP[1] - DEEP[0]) * t, y: FLOOR });
  }
  trough(g, d, mat, rows);
  // Saddle over the hinge, the lug of the lift cylinder, and two stiffening ribs.
  prism(g, mat, [[-0.13, -0.02], [0.13, -0.02], [0.2, FLOOR + 0.03], [-0.2, FLOOR + 0.03]], 0.014, "zy", 0.075, { bevel: 0.002 });
  prism(g, mat, [[-0.13, -0.02], [0.13, -0.02], [0.2, FLOOR + 0.03], [-0.2, FLOOR + 0.03]], 0.014, "zy", -0.075, { bevel: 0.002 });
  for (const s of sides) prism(g, mat, [[0.72, -0.08], [0.82, -0.08], [0.92, FLOOR + 0.02], [0.64, FLOOR + 0.02]], 0.012, "zy", s * 0.036, { bevel: 0.002 });
  cyl(g, mats.steel(), 0.014, 0.11, 0, FLOOR - 0.12, 0.78, { axis: "x", seg: 12 });
  if (!d.fine) return;
  for (const at of [0.32, 1.1]) {
    const t = at / MOUTH;
    rib(g, d, mat, at, w0 + (w1 - w0) * t ** 0.85, DEEP[0] + (DEEP[1] - DEEP[0]) * t, FLOOR);
  }
  // Hinge ears of the fold-over, its catch, and the chain that holds it down.
  for (const s of sides) {
    prism(g, mat, [[MOUTH - 0.09, FLOOR + 0.15], [MOUTH + 0.01, FLOOR + 0.15], [MOUTH + 0.03, FLOOR + 0.235], [MOUTH + 0.015, FLOOR + 0.28], [MOUTH - 0.03, FLOOR + 0.275]], 0.012, "zy", s * (w1 + 0.012), { bevel: 0.002 });
    cyl(g, bright, 0.013, 0.05, s * (w1 + 0.025), FLOOR + DEEP[1] + 0.012, MOUTH, { axis: "x", seg: 12 });
  }
  for (let i = 0; i < 9; i++) {
    const link = new THREE.Mesh(new THREE.TorusGeometry(0.011, 0.003, 5, 10).scale(1, 1.5, 1), bright);
    link.position.set(w0 * 0.9, FLOOR + 0.2 - i * 0.026, 0.42);
    link.rotation.y = i % 2 ? Math.PI / 2 : 0;
    g.add(link);
  }
  // Handles to swing it by.
  for (const s of sides) pipe(g, mat, d, [v3(s * (w1 + 0.01), FLOOR + 0.2, MOUTH - 0.32), v3(s * (w1 + 0.075), FLOOR + 0.2, MOUTH - 0.32), v3(s * (w1 + 0.07), FLOOR + 0.2, MOUTH - 0.14), v3(s * (w1 + 0.01), FLOOR + 0.2, MOUTH - 0.14)], 0.008, 0.03, 8);
}
function rib(g: THREE.Object3D, d: Detail, mat: THREE.Material, z: number, w: number, h: number, y: number) {
  const line = Array.from({ length: 19 }, (_, i) => {
    const v = ((-1 + (2 * i) / 18) * Math.PI) / 2;
    return v3((w + 0.008) * Math.sin(v), y - 0.008 + (h + 0.008) * (1 - Math.cos(v)), z);
  });
  pipe(g, mat, d, line, 0.01, 0, 6);
}
/** A length that hangs by its rim, which is the origin: the trough lies below and runs along +z. */
function looseChute(g: THREE.Object3D, d: Detail, mat: THREE.Material, length: number) {
  const w = CHUTE.wide[1] / 2 + 0.008;
  const h = DEEP[1] + 0.006;
  trough(g, d, mat, [0, 0.33, 0.67, 1].map((t) => ({ z: -0.05 + (length + 0.05) * t, w: w - 0.024 * t, h: h - 0.014 * t, y: -h })));
  if (!d.fine) return;
  for (const t of [0.08, 0.92]) rib(g, d, mat, length * t, w - 0.024 * t, h - 0.014 * t, -h);
  for (const s of sides) {
    // Hook that drops over the pin of the chute before it, and the pin for the next one.
    prism(g, mat, [[-0.05, -0.08], [0.06, -0.08], [0.06, 0.02], [0.03, 0.034], [-0.03, 0.034], [-0.05, 0.01]], 0.01, "zy", s * (w + 0.012), { bevel: 0.002 });
    cyl(g, bright, 0.012, 0.045, s * (w - 0.004), 0.004, length - 0.01, { axis: "x", seg: 12 });
    pipe(g, mat, d, [v3(s * (w - 0.01), -0.05, length * 0.4), v3(s * (w + 0.045), -0.05, length * 0.4), v3(s * (w + 0.045), -0.05, length * 0.56), v3(s * (w - 0.012), -0.05, length * 0.56)], 0.007, 0.025, 6);
  }
}

/* ---------- Ladder, water, controls, lamps ---------- */

const LADDER = { x: 1.18, z: -4.57, half: 0.2, hinge: 1.22, top: 2.6 } as const;
/** Racks of the loose lengths: the place of the back end of each one's rim. */
const RACK = { x: 1.0, y: 1.44, z: -3.02 } as const;

/** Two stiles with rungs every 12 in, from `y0` down to `y1`, in the plane x = `x`. */
function ladder(g: THREE.Object3D, d: Detail, y0: number, y1: number, x: number) {
  for (const s of sides) box(g, alu, 0.03, Math.abs(y0 - y1), 0.05, x, (y0 + y1) / 2, LADDER.z + s * LADDER.half, { r: 0.004 });
  for (let y = Math.max(y0, y1) - 0.12; y > Math.min(y0, y1) + 0.02; y -= 0.3) {
    box(g, alu, 0.06, 0.025, 2 * LADDER.half, x, y, LADDER.z, { r: 0.003 });
    if (d.fine) for (let i = 0; i < 9; i++) box(g, bright, 0.05, 0.005, 0.008, x, y + 0.014, LADDER.z - LADDER.half + 0.045 + i * 0.039, { r: 0 });
  }
}
function ladderAndWater(g: THREE.Object3D, d: Detail, mat: THREE.Material) {
  const { x, z, half, hinge, top } = LADDER;
  ladder(g, d, top + 0.02, hinge - 0.02, x - 0.004);
  for (const y of [1.3, 2.3]) for (const s of sides) bar(g, mat, v3(x, y, z + s * half), v3(0.8, y, z + s * 0.06), 0.014, d.seg(8));
  // Platform beside the hopper, on two brackets from the leg, and its rail.
  if (d.fine) grating(g, alu, 0.36, 0.52, 1.02, top, z + 0.02);
  else box(g, alu, 0.36, 0.03, 0.52, 1.02, top, z + 0.02, { r: 0 });
  for (const k of [-0.24, 0.28]) beam(g, mat, v3(1.2, top - 0.02, z + k), v3(0.8, top - 0.02, z + k * 0.5 + 0.05), 0.03, 0.05);
  bar(g, mat, v3(1.18, top - 0.04, z), v3(0.8, top - 0.5, z - 0.02), 0.016, d.seg(8));
  const yellow = paint("#e3a514", { rough: 0.45 });
  const loop = (k: number) => [v3(1.2, top, z + k), v3(1.2, top + 1.0, z + k), v3(0.98, top + 1.0, z + k), v3(0.86, top + 0.86, z + k * 0.6)];
  for (const k of [0.27, -0.25]) pipe(g, yellow, d, loop(k), 0.019, 0.12, 10);
  bar(g, yellow, v3(1.2, top + 0.5, z + 0.27), v3(1.2, top + 0.5, z + 0.21), 0.015, d.seg(8));
  if (d.fine) {
    // Guard that keeps hands out of the drum's mouth from the platform.
    for (let i = 0; i < 6; i++) bar(g, yellow, v3(0.84, top + 0.2 + i * 0.09, z - 0.1), v3(0.82, top + 0.2 + i * 0.09, z + 0.2), 0.007, 6);
    for (const k of [-0.1, 0.05, 0.2]) bar(g, yellow, v3(0.83, top + 0.18, z + k), v3(0.83, top + 0.68, z + k), 0.007, 6);
  }

  // Water: a line from the tank along the subframe, up the right leg and over the arch into the drum's mouth.
  const blue = paint("#2d5f8d", { rough: 0.45 });
  pipe(g, blue, d, [v3(-0.62, 1.1, -0.45), v3(-0.62, 1.22, -0.6), v3(-0.56, 1.2, -0.95), v3(-0.56, 1.2, -2.9), v3(-0.92, 1.35, -3.3), v3(-0.92, 1.8, -4.3), v3(-0.9, 2.5, -4.47), v3(-0.88, 3.25, -4.3), v3(-0.62, 3.84, -4.14), v3(-0.22, 4.02, -4.16), v3(-0.14, 3.9, -4.5), v3(-0.12, 3.62, -4.5), v3(-0.1, 3.46, -4.2)], 0.0168, 0.09, 10);
  if (d.fine) {
    for (const [y, zz] of [[1.8, -4.3], [2.5, -4.47], [3.1, -4.34]] as const) box(g, chassis, 0.07, 0.03, 0.05, -0.87, y, zz, { r: 0 });
    // Ball valve with its lever, and forty feet of wash-down hose on a hook.
    box(g, bright, 0.05, 0.07, 0.05, -0.92, 1.62, -3.92, { r: 0.006 });
    box(g, paint("#b3201a"), 0.012, 0.014, 0.12, -0.955, 1.66, -3.87, { r: 0.002 });
    const hose = paint("#a3281d", { rough: 0.6, coat: 0.1 });
    for (let i = 0; i < 6; i++) {
      const r = 0.19 + 0.013 * Math.sin(i * 2.3);
      const loops = Array.from({ length: 25 }, (_, k) => {
        const t = (k / 24) * TAU;
        return v3(-0.865 - i * 0.019, 1.86 - 0.012 * i + r * 1.18 * Math.cos(t), -4.62 + r * Math.sin(t));
      });
      tube(g, hose, loops, 0.0105, { seg: 40, radial: 7, closed: true });
    }
    bar(g, mat, v3(-0.8, 2.06, -4.62), v3(-0.99, 2.06, -4.62), 0.016, 10);
    bar(g, mat, v3(-0.99, 2.06, -4.62), v3(-0.99, 2.13, -4.62), 0.016, 10);
    turn(g, bright, [[0, -0.11], [0.011, -0.1], [0.014, 0], [0.02, 0.02], [0.016, 0.05], [0, 0.055]], -0.99, 1.55, -4.75, { seg: 14 });
  }

  // Rear controls on the left leg: drum speed and direction, chute up and down, throttle, and the stop button.
  const at = v3(0.765, 1.92, -4.82);
  box(g, chassis, 0.17, 0.34, 0.11, at.x, at.y, at.z, { r: 0.012 });
  if (d.fine) {
    box(g, bright, 0.14, 0.3, 0.004, at.x, at.y, at.z - 0.056, { r: 0 });
    for (const [i, c] of (["#111111", "#111111", "#c9a01a"] as const).entries()) {
      const px = at.x - 0.045 + i * 0.045;
      box(g, chassis, 0.008, 0.07, 0.004, px, at.y + 0.07, at.z - 0.06, { r: 0 });
      bar(g, bright, v3(px, at.y + 0.07, at.z - 0.055), v3(px, at.y + 0.1, at.z - 0.115), 0.005, 8);
      cyl(g, paint(c), 0.013, 0.026, px, at.y + 0.108, at.z - 0.125, { seg: 14 });
    }
    turn(g, paint("#c0201a"), [[0, -0.045], [0.022, -0.042], [0.026, -0.032], [0.026, -0.02], [0.014, -0.018], [0.014, 0]], at.x, at.y - 0.07, at.z - 0.058, { axis: "z", seg: 22 });
    cyl(g, paint("#d9b21c"), 0.036, 0.004, at.x, at.y - 0.07, at.z - 0.06, { axis: "z", seg: 24 });
  }

  // Racks of the loose lengths: two posts a side, with a hook over the upper rim and a shelf under the lower.
  for (const s of sides) for (const zz of [RACK.z + 0.25, RACK.z + 1.0]) {
    bar(g, mat, v3(s * 0.44, 1.12, zz), v3(s * 0.96, 1.17, zz), 0.02, d.seg(8));
    bar(g, mat, v3(s * 0.96, 1.17, zz), v3(s * 0.96, 1.73, zz), 0.016, d.seg(8));
    bar(g, mat, v3(s * 0.96, 1.17, zz), v3(s * 1.2, 1.17, zz), 0.014, d.seg(8));
    bar(g, mat, v3(s * 0.96, 1.73, zz), v3(s * 1.03, 1.73, zz), 0.012, d.seg(8));
  }
}

/** End of the frame: cross-member with its lamps, plate, bumper bar and tape. */
function lamps(g: THREE.Object3D, d: Detail, lens: Lenses) {
  const z = MIXER.frameEnd;
  box(g, chassis, 2 * MIXER.frameX, 0.25, 0.016, 0, 0.87, z, { r: 0 });
  box(g, chassis, 1.94, 0.15, 0.03, 0, 0.92, z - 0.02, { r: 0.004 });
  for (const s of sides) {
    for (const [x, l] of [[0.6, lens.red], [0.73, lens.red], [0.86, lens.white]] as const) {
      cyl(g, mats.black(), 0.057, 0.012, s * x, 0.92, z - 0.038, { axis: "z", seg: d.seg(26) });
      cyl(g, l, 0.05, 0.014, s * x, 0.92, z - 0.044, { axis: "z", seg: d.seg(26) });
    }
    bar(g, chassis, v3(s * 0.4, 0.78, z + 0.05), v3(s * 0.62, 0.56, z), 0.028, d.seg(8));
    if (d.fine) prism(g, chassis, [[z + 0.02, 0.8], [z - 0.05, 0.74], [z - 0.05, 0.66], [z + 0.02, 0.6]], 0.025, "zy", s * 0.3, { bevel: 0.003 });
  }
  box(g, chassis, 2.2, 0.1, 0.09, 0, 0.53, z, { r: 0.008 });
  if (!d.fine) return;
  tape(g, v3(1.08, 0.53, z - 0.046), v3(-1.08, 0.53, z - 0.046), v3(0, 0, -1));
  for (const s of sides) tape(g, v3(s * 0.75 + 0.2, 1.34, -4.971), v3(s * 0.75 - 0.2 + (s > 0 ? 0.14 : 0), 1.34, -4.971), v3(0, 0, -1), true);
  box(g, bright, 0.305, 0.152, 0.003, -0.24, 0.9, z - 0.037, { r: 0 });
  box(g, paint("#e8e6dc"), 0.285, 0.132, 0.003, -0.24, 0.9, z - 0.039, { r: 0 });
}
/** A work lamp on each side of the arch lights the pour. */
function workLamps(g: THREE.Object3D, lens: Lenses) {
  for (const s of sides) {
    box(g, mats.black(), 0.1, 0.08, 0.05, s * 0.6, 3.52, -4.66, { r: 0.01, rx: -0.6 });
    box(g, lens.white, 0.08, 0.06, 0.012, s * 0.6, 3.503, -4.686, { r: 0, rx: -0.6 });
  }
}
/** Where concrete leaves the drum. */
export { LIP };
