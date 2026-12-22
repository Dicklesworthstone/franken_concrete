/**
 * The pump itself: two oil-driven rams that push and draw by turns, the water box between, the hopper, and the S-tube
 * that swings from one delivery cylinder to the other so that the full one always feeds the line.
 *
 * The cell slopes down to the back. In its own frame z runs forward along the cylinders, y is square to them, and the
 * origin is where the cylinders open through the hopper's front plate, midway between them.
 */
import * as THREE from "three";
import { bar, beam, box, cyl, gravelNormal, grime, mats, node, paint, prism, rng, v3, type Lenses, type V3 } from "./kit";
import type { Paints } from "./pump-arms";
import { clamp, copies, pipe, ram, round, sweep, weld, window, wire, type Detail } from "./pump-parts";
import { alu, bright, chassis, panel, polished, tape, turn } from "./running";

const TAU = Math.PI * 2;

export const CELL = {
  /** Where the frame above stands on the truck, and its slope. */
  y: 0.8,
  z: -7.45,
  slope: 0.131,
  /** Concrete cylinders: bore, stroke and half the distance between them. */
  bore: 0.23,
  stroke: 2.1,
  half: 0.155,
  /** Oil cylinders: bore and rod. */
  driveBore: 0.14,
  driveRod: 0.08,
  /** Water box and oil cylinders along z. */
  waterBox: [2.56, 2.97],
  driveEnd: 5.32,
  /** Shaft of the S-tube above the cylinders, and the swing to either side that lines it up with one of them. */
  shaftY: 0.21,
  swing: Math.atan2(0.155, 0.21),
  /** S-tube: bore where it meets the cylinders and where it leaves, and its length. */
  tubeIn: 0.23,
  tubeOut: 0.18,
  tubeLength: 1.0,
  /** Lever on the shaft that the two plungers push. */
  lever: 0.25,
  /** Agitator shaft, across the hopper. */
  mixer: [0.42, -0.47],
  hopperLitres: 550,
  /** Most strokes in a minute, and most concrete pressure, bar. */
  strokesPerMinute: 31,
  pressure: 85,
} as const;

/** Masses of the moving parts, kg, from their sizes in steel. A ram is its rod, both pistons and the coupling. */
export const CELL_MASS = { ram: 168, sTube: 235, agitator: 48, guard: 26 } as const;

const { half: H, shaftY: Y, stroke: S } = CELL;
const WEAR = { mudTop: 4, mudBottom: 1, mud: 0.62, dust: 0.75 };
const CLEAN = { mudTop: 4, mudBottom: 1, mud: 0.12, dust: 0.3 };
/** Half-width of the hopper and how far back it reaches, at a height in the cell's frame. */
const [TROUGH, FLARE, LIP, FRONT] = [0.42, 0.56, 0.709, 0.98];
const wide = (y: number) => (y < Y ? Math.sqrt(Math.max(0, TROUGH ** 2 - (y - Y) ** 2)) : y < 0.26 ? TROUGH + ((y - Y) / 0.05) * 0.03 : y < FLARE ? 0.45 + ((y - 0.26) / 0.3) * 0.47 : 0.92);
const back = (y: number) => (y < 0.36 ? 0.95 : 0.95 + ((y - 0.36) / (LIP - 0.36)) * 0.4);
const SIDE: [number, number][] = [...Array.from({ length: 9 }, (_, i): [number, number] => [TROUGH * Math.sin((i / 8) * (Math.PI / 2)), Y - TROUGH * Math.cos((i / 8) * (Math.PI / 2))]), [0.45, 0.26], [wide(0.36), 0.36]];

export interface CellPose {
  /** Place of the left ram: 0 at the hopper, 1 drawn right back. The right one is always opposite. */
  stroke: number;
  /** Swing of the S-tube, radians, positive to the left cylinder. */
  sTube: number;
  agitator: number;
  /** Splash guard: 0 folded over the grate, 1 up. */
  guard: number;
  /** Concrete in the hopper, 0 to 1. */
  fill: number;
}
export interface Cell {
  group: THREE.Group;
  set(p: CellPose): void;
}

const hopperPaint = () => paint("#8b9092", { rough: 0.5, coat: 0.3 });

export function makeCell(p: Paints, d: Detail, open: boolean): Cell {
  const group = new THREE.Group();
  group.position.set(0, CELL.y, CELL.z);
  group.rotation.x = -CELL.slope;
  group.updateMatrix();
  const frame = group.matrix.clone();
  // A cutaway is kept clean, so that steel and concrete can be told apart.
  const dress = (part: THREE.Object3D) => weld(d, part, open ? CLEAN : WEAR, frame, "concrete");
  const cut = paint("#c8202a", { rough: 0.5, coat: 0.3 });
  const wet = fresh();
  const fixed = new THREE.Group();
  cylinders(fixed, p, d, open, cut);
  hopper(fixed, p, d, open);
  outlet(fixed, p, d);
  group.add(dress(fixed));

  /* Rams. */
  const plug = new THREE.Group();
  turn(plug, mats.hose(), [[0, 0], [0.095, 0], [CELL.bore / 2, 0.012], [CELL.bore / 2, 0.07], [0.105, 0.075], [0.105, 0.085], [CELL.bore / 2 - 0.001, 0.09], [CELL.bore / 2 - 0.001, 0.15], [0.09, 0.16]], 0, 0, 0, { axis: "z", seg: d.seg(32) });
  turn(plug, mats.steel(), [[0.09, 0.16], [0.09, 0.19], [0.06, 0.2], [0.06, 0.26], [CELL.driveRod / 2, 0.262]], 0, 0, 0, { axis: "z", seg: d.seg(24) });
  cyl(plug, mats.chrome(), CELL.driveRod / 2, 2.68, 0, 0, 1.6, { axis: "z", seg: d.seg(20) });
  const rams = copies(group, dress(plug), 2);
  const m = new THREE.Matrix4();

  /* S-tube on its shaft, with the lever in front of the plate. */
  const s = new THREE.Group();
  const n = d.fine ? 18 : 6;
  const ease = (t: number) => t * t * (3 - 2 * t);
  const R0 = Math.hypot(H, Y);
  const path = Array.from({ length: n + 1 }, (_, i) => {
    const z = -0.045 - (i / n) * (CELL.tubeLength - 0.045);
    return v3(0, -R0 * (1 - ease(Math.min(1, Math.max(0, (-z - 0.1) / 0.76)))), z);
  });
  const inner = (t: number) => (CELL.tubeIn + (CELL.tubeOut - CELL.tubeIn) * t) / 2;
  const outer = (t: number) => inner(t) + 0.016;
  const steel = open ? paint("#c4841d", { rough: 0.45, coat: 0.4 }) : paint("#6d7072", { rough: 0.55, coat: 0.05, metal: 0.4 });
  if (open) {
    window(s, steel, cut, path, inner, outer, v3(0, 1, 0), 2.35, 2.35 + 4.3, 30);
    s.add(new THREE.Mesh(sweep(path, (t) => inner(t) - 0.002, 26), wet));
  } else s.add(new THREE.Mesh(sweep(path, outer, d.seg(26)), steel));
  turn(s, mats.steel(), [[0.115, -0.05], [0.15, -0.05], [0.15, -0.02], [0.146, -0.014], [0.115, -0.014]], 0, -R0, 0, { axis: "z", seg: d.seg(36) });
  turn(s, mats.steel(), [[0.09, -1.13], [0.112, -1.13], [0.112, -0.97], [0.09, -0.97]], 0, 0, 0, { axis: "z", seg: d.seg(30) });
  cyl(s, mats.steel(), 0.045, 0.83, 0, 0, -0.075, { axis: "z", seg: d.seg(22) });
  prism(s, steel, [[-0.07, 0.02], [-0.07, -R0 + 0.12], [-0.2, -R0 + 0.13], [-0.52, -0.06], [-0.52, 0.02]], 0.03, "zy", 0, { bevel: 0.004 });
  for (const k of [1, -1]) prism(s, steel, [[k * 0.02, 0.03], [k * 0.05, 0], [k * 0.1, -R0 + 0.06], [k * 0.02, -R0 + 0.1]], 0.025, "xy", -0.1, { bevel: 0.003 });
  // Lever, splined and clamped on the shaft.
  for (const z of [0.138, 0.272]) prism(s, p.frame, round(d, [[0, 0, 0.085], [0, CELL.lever, 0.045]]), 0.03, "xy", z, { bevel: 0.004 });
  cyl(s, p.frame, 0.08, 0.1, 0, 0, 0.205, { axis: "z", seg: d.seg(24) });
  cyl(s, mats.steel(), 0.026, 0.18, 0, CELL.lever, 0.205, { axis: "z", seg: d.seg(14) });
  if (d.fine) for (let i = 0; i < 6; i++) cyl(s, bright, 0.009, 0.012, 0.03 * Math.cos((i * TAU) / 6), 0.03 * Math.sin((i * TAU) / 6), 0.345, { axis: "z", seg: 6 });
  const tube = node(group, 0, Y, 0);
  tube.add(dress(s));
  const reach = [PLUNGER[0] - CELL.lever * Math.sin(CELL.swing), PLUNGER[0] + CELL.lever * Math.sin(CELL.swing)] as const;
  const plungers = ram(group, p.frame, d, { bore: 0.085, rod: 0.055, closed: reach[0] - 0.01, open: reach[1] + 0.01, eye: 0.04, pin: 0.026 }, WEAR, 2);

  /* Agitator. */
  const mix = new THREE.Group();
  cyl(mix, steel, 0.034, 1.5, 0, 0, 0, { axis: "x", seg: d.seg(18) });
  for (const k of [1, -1]) for (const e of [1, -1]) {
    const arm = node(mix, k * 0.35, 0, 0, { rx: (k > 0 ? 0 : Math.PI / 2) + (e > 0 ? 0 : Math.PI) });
    cyl(arm, steel, 0.055, 0.1, 0, 0, 0, { axis: "x", seg: d.seg(18) });
    bar(arm, steel, v3(0, 0.04, 0), v3(0, 0.2, 0), 0.018, d.seg(10));
    box(node(arm, 0, 0.205, 0, { ry: k * e * 0.45 }), steel, 0.095, 0.12, 0.014, 0, 0, 0, { r: 0 });
    if (d.fine) for (const y of [0.17, 0.225]) cyl(node(arm, 0, y, 0, { ry: k * e * 0.45 }), bright, 0.011, 0.034, 0, 0, 0, { axis: "z", seg: 6 });
  }
  const mixer = node(group, 0, CELL.mixer[0], CELL.mixer[1]);
  mixer.add(dress(mix));

  /* Splash guard: a ribbed steel flap with a rubber edge, hinged on the front rim. */
  const flap = new THREE.Group();
  box(flap, p.boom, 1.8, 0.005, 0.5, 0, 0, -0.27, { r: 0 });
  box(flap, mats.hose(), 1.8, 0.01, 0.2, 0, 0, -0.6, { r: 0 });
  box(flap, alu, 1.8, 0.012, 0.04, 0, 0.008, -0.51, { r: 0 });
  for (const x of [-0.88, -0.45, 0, 0.45, 0.88]) box(flap, p.boom, 0.025, 0.03, 0.5, x, 0.016, -0.27, { r: 0 });
  cyl(flap, mats.steel(), 0.012, 1.78, 0, 0, 0, { axis: "x", seg: d.seg(10) });
  if (d.fine) for (let i = 0; i < 12; i++) cyl(flap, bright, 0.008, 0.01, -0.83 + i * 0.151, 0.018, -0.51, { seg: 6 });
  const guard = node(group, 0, FRONT + 0.035, -0.03);
  guard.add(dress(flap));

  /* Concrete: a rough bed in the hopper and, when the cylinder is cut open, the charge in front of its ram. */
  const bed = heap(wet, d, open);
  group.add(bed.mesh);
  let charge: THREE.Mesh | undefined;
  if (open) {
    const g = new THREE.Group();
    cyl(g, wet, CELL.bore / 2 - 0.002, 1, H, 0, 0.5, { axis: "z", seg: 30 });
    charge = dress(g).children[0] as THREE.Mesh;
    group.add(charge);
  }
  const [a, b] = [v3(), v3()];

  return {
    group,
    set(o) {
      [o.stroke, 1 - o.stroke].forEach((k, i) => rams(i, m.makeTranslation(i ? -H : H, 0, 0.03 + k * S)));
      if (charge) charge.scale.z = 0.028 + o.stroke * S;
      tube.rotation.z = o.sTube;
      const [x, y] = [-CELL.lever * Math.sin(o.sTube), Y + CELL.lever * Math.cos(o.sTube)];
      for (const [i, k] of [1, -1].entries()) plungers.set(a.set(k * PLUNGER[0], PLUNGER[1], 0.205 + k * 0.03), b.set(x, y, 0.205 + k * 0.03), i);
      mixer.rotation.x = o.agitator;
      guard.rotation.x = -0.2 + o.guard * 1.4;
      bed.set(o.fill);
    },
  };
}
/** Feet of the plungers either side of the shaft, level with the middle of the lever end's arc. */
const PLUNGER = [0.66, Y + 0.23] as const;

/** Everything in front of the hopper: concrete cylinders, tie rods, water box and oil cylinders. */
function cylinders(g: THREE.Group, p: Paints, d: Detail, open: boolean, cut: THREE.Material) {
  const steel = mats.steel();
  const [w0, w1] = CELL.waterBox;
  const r = CELL.bore / 2;
  for (const s of [1, -1]) {
    const x = s * H;
    if (open && s > 0) window(g, p.pipe, cut, [v3(x, 0, 0.02), v3(x, 0, w0)], () => r, () => r + 0.011, v3(0, 1, 0), 0.26, 4.45, 36);
    else cyl(g, p.pipe, r + 0.011, w0 - 0.02, x, 0, (w0 + 0.02) / 2, { axis: "z", seg: d.seg(36), open: true });
    for (const z of [0.06, w0 - 0.03]) {
      if (open && s > 0) window(g, p.pipe, cut, [v3(x, 0, z - 0.022), v3(x, 0, z + 0.022)], () => r + 0.01, () => r + 0.026, v3(0, 1, 0), 0.26, 4.45, 36);
      else turn(g, p.pipe, [[r + 0.01, -0.022], [r + 0.026, -0.022], [r + 0.026, 0.022], [r + 0.01, 0.022]], x, 0, z, { axis: "z", seg: d.seg(36) });
    }
    // Oil cylinder: barrel between two square heads.
    const b = CELL.driveBore / 2 + 0.013;
    cyl(g, p.pipe, b, CELL.driveEnd - w1, x, 0, (CELL.driveEnd + w1) / 2, { axis: "z", seg: d.seg(30) });
    for (const z of [w1 + 0.04, CELL.driveEnd - 0.04]) box(g, chassis, 0.2, 0.2, 0.08, x, 0, z, { r: 0.008 });
    if (!d.fine) continue;
    for (const z of [w1 + 0.085, CELL.driveEnd + 0.004]) for (const [e, f] of [[1, 1], [1, -1], [-1, 1], [-1, -1]] as const) cyl(g, bright, 0.014, 0.02, x + e * 0.075, f * 0.075, z, { axis: "z", seg: 6 });
    // Ports, and the hoses that run on to the main pump.
    cyl(g, bright, 0.028, 0.05, x, 0.12, w1 + 0.04, { seg: 10 });
    cyl(g, bright, 0.032, 0.05, x, -0.02, CELL.driveEnd + 0.02, { axis: "z", seg: 10 });
    pipe(g, mats.hose(), d, [v3(x, -0.02, CELL.driveEnd + 0.03), v3(x, -0.02, CELL.driveEnd + 0.17), v3(x * 0.6, -0.4, CELL.driveEnd + 0.4), v3(x * 0.4, -0.62, CELL.driveEnd + 1.0)], 0.026, 0.1, 10);
  }
  if (d.fine) {
    // The crossover at the back ends makes one ram draw as the other pushes.
    pipe(g, steel, d, [v3(H, 0.14, w1 + 0.04), v3(H, 0.19, w1 + 0.04), v3(-H, 0.19, w1 + 0.04), v3(-H, 0.14, w1 + 0.04)], 0.018, 0.035, 10);
    for (const x of [-0.3, 0.3]) for (const y of [-0.14, 0.14]) {
      bar(g, steel, v3(x, y, -0.0), v3(x, y, w0 + 0.03), 0.015, 8);
      for (const z of [0.055, w0 - 0.03]) cyl(g, bright, 0.026, 0.024, x, y, z, { axis: "z", seg: 6 });
    }
  }
  // Water box: open on top under a hinged lid, with a drain below.
  const mid = (w0 + w1) / 2;
  for (const z of [w0 + 0.01, w1 - 0.01]) box(g, p.frame, 0.6, 0.38, 0.02, 0, 0.01, z, { r: 0 });
  for (const s of [1, -1]) box(g, p.frame, 0.012, 0.36, w1 - w0, s * 0.285, 0.01, mid, { r: 0 });
  box(g, p.frame, 0.57, 0.012, w1 - w0, 0, -0.17, mid, { r: 0 });
  box(g, polished, 0.56, 0.008, w1 - w0 - 0.05, 0, 0.206, mid, { r: 0 });
  box(g, chassis, 0.12, 0.02, 0.03, 0, 0.222, mid, { r: 0 });
  cyl(g, chassis, 0.045, 0.06, 0, -0.2, mid, { seg: d.seg(16) });
}

/** The hopper: a round trough under a flare, its plates, ribs and rim, the grate and the mixer's motor. */
function hopper(g: THREE.Group, p: Paints, d: Detail, open: boolean) {
  const mat = hopperPaint();
  const steel = mats.steel();
  const ring = (x: number, y: number, r: number) => Array.from({ length: d.seg(28) }, (_, i, all = d.seg(28)): [number, number] => [x + r * Math.cos((i / all) * TAU), y + r * Math.sin((i / all) * TAU)]);
  const mirror = (line: [number, number][]) => [...line, ...[...line].reverse().filter(([x]) => x > 1e-6).map(([x, y]): [number, number] => [-x, y])];
  // Front plate, with a hardened face round the two openings.
  prism(g, mat, mirror([...SIDE, [0.92, FLARE], [0.92, FRONT]]), 0.034, "xy", 0.017, { bevel: 0, holes: [ring(H, 0, 0.116), ring(-H, 0, 0.116), ring(0, Y, 0.047)] });
  prism(g, steel, round(d, [[H, 0, 0.165], [-H, 0, 0.165]]), 0.012, "xy", -0.006, { bevel: 0, holes: [ring(H, 0, 0.115), ring(-H, 0, 0.115)] });
  turn(g, mat, [[0.047, 0.034], [0.095, 0.034], [0.095, 0.1], [0.08, 0.115], [0.047, 0.115]], 0, Y, 0, { axis: "z", seg: d.seg(26) });
  // Mountings of the plungers.
  for (const s of [1, -1]) {
    for (const z of [0.16, 0.25].map((q) => q + s * 0.03)) prism(g, mat, round(d, [[s * PLUNGER[0], PLUNGER[1], 0.05], [s * 0.78, 0.55, 0.03], [s * 0.78, 0.36, 0.03]]), 0.02, "xy", z, { bevel: 0 });
    box(g, mat, 0.02, 0.3, 0.24, s * 0.8, 0.47, 0.145, { r: 0 });
    cyl(g, steel, 0.026, 0.13, s * PLUNGER[0], PLUNGER[1], 0.205 + s * 0.03, { axis: "z", seg: d.seg(12) });
  }

  // Shell. The cutaway leaves off the left side, sawn along the middle at the back.
  const t = 0.008;
  const half = (s: number) => SIDE.map(([x, y]) => [s * x, y] as const);
  const trough = open ? [...half(-1).reverse(), [0.11, Y - Math.sqrt(TROUGH ** 2 - 0.0121)] as const] : [...half(-1).reverse(), ...half(1).slice(1)];
  panel(g, mat, trough.map(([x, y]) => [v3(x, y, -0.95), v3(x, y, 0)]), t, v3(0, 0.3, -0.5), 30);
  for (const s of open ? [-1] : [1, -1]) {
    const flare = [[wide(0.36), 0.36], [0.92, FLARE]].map(([x, y]) => [v3(s * x!, y!, -back(y!)), v3(s * x!, y!, 0)]);
    panel(g, mat, flare, t, v3(0, 1, -0.5), 30);
    panel(g, mat, [[v3(s * 0.92, FLARE, -back(FLARE)), v3(s * 0.92, FLARE, 0)], [v3(s * 0.92, LIP, -back(LIP)), v3(s * 0.92, FRONT, 0)]], t, v3(0, 0.6, -0.5), 30);
    // Ribs under the flare.
    for (const z of [-0.12, -0.8]) prism(g, mat, [[0.42, Y - 0.02], [0.45, 0.25], [0.92, 0.55], [0.92, 0.49], [0.56, 0.262]].map(([x, y]): [number, number] => [s * x!, y!]), 0.01, "xy", z, { bevel: 0 });
  }
  const x1 = open ? 0.125 : wide(0.36);
  const low = SIDE.filter(([x]) => x < x1).concat([[x1, 0.36]]);
  const rear = open ? [...low, ...[...SIDE].reverse().filter(([x]) => x > 1e-6).map(([x, y]): [number, number] => [-x, y])] : mirror([...SIDE]);
  prism(g, mat, rear, 0.014, "xy", -0.957, { bevel: 0, holes: [ring(0, Y, 0.113)] });
  const rows: [number, number][] = [[wide(0.36), 0.36], [0.92, FLARE], [0.92, LIP]];
  panel(g, mat, rows.map(([x, y]) => [v3(-x, y, -back(y)), v3(open ? 0 : x, y, -back(y))]), t, v3(0, 0.7, -0.5), 30);
  turn(g, mat, [[0.113, -1.03], [0.16, -1.03], [0.165, -1.02], [0.165, -0.97], [0.15, -0.965], [0.15, -0.95]], 0, Y, 0, { axis: "z", seg: d.seg(30) });
  if (d.fine) for (let i = 0; i < 8; i++) cyl(g, bright, 0.011, 0.016, 0.142 * Math.cos((i + 0.5) * TAU / 8), Y + 0.142 * Math.sin((i + 0.5) * TAU / 8), -1.036, { axis: "z", seg: 6 });
  // Rolled rim, and a rubber lip where the mixer's chute hangs over.
  const rim = open ? [v3(0, LIP, -back(LIP)), v3(-0.92, LIP, -back(LIP)), v3(-0.92, FRONT, 0), v3(0.92, FRONT, 0)] : [v3(0.92, FRONT, 0), v3(0.92, LIP, -back(LIP)), v3(-0.92, LIP, -back(LIP)), v3(-0.92, FRONT, 0), v3(0.92, FRONT, 0)];
  for (let i = 0; i + 1 < rim.length; i++) bar(g, mat, rim[i]!, rim[i + 1]!, 0.02, d.seg(12));
  box(g, mats.hose(), open ? 0.9 : 1.8, 0.16, 0.012, open ? -0.45 : 0, LIP - 0.07, -back(LIP) - 0.026, { r: 0 });

  // Cleanout door in the bottom of the trough, on a hinge bar with a clamped handle.
  const shut = Array.from({ length: 7 }, (_, i) => -Math.PI / 2 - 0.42 + (i / 6) * 0.84);
  panel(g, mat, shut.map((a) => [v3(0.436 * Math.cos(a), Y + 0.436 * Math.sin(a), -0.72), v3(0.436 * Math.cos(a), Y + 0.436 * Math.sin(a), -0.3)]), 0.012, v3(0, Y, -0.5), 40);
  bar(g, steel, v3(-0.2, Y - 0.415, -0.78), v3(-0.2, Y - 0.415, -0.24), 0.014, d.seg(10));
  if (d.fine) {
    for (const z of [-0.62, -0.4]) box(node(g, 0.19, Y - 0.415, z, { rz: 0.45 }), steel, 0.08, 0.02, 0.05, 0, 0, 0, { r: 0 });
    bar(g, steel, v3(0.2, Y - 0.42, -0.62), v3(0.33, Y - 0.4, -0.4), 0.011, 8);
  }

  // Grate of flat bars on edge, hinged at the front, with a vibrator on it.
  const top = (z: number) => 0.745 + 0.045 * z;
  for (let i = 0; i < 17; i += d.fine ? 1 : 2) {
    const x = -0.84 + i * 0.105;
    if (!d.fine) wire(g, mats.grate(), [v3(x, top(-0.04), -0.04), v3(x, top(-1.24), -1.24)], 0.02);
    else if (!open || x < 0) beam(g, mats.grate(), v3(x, top(-0.04), -0.04), v3(x, top(-1.24), -1.24), 0.01, 0.045);
  }
  for (const z of [-0.05, -0.44, -0.84, -1.235]) bar(g, mats.grate(), v3(-0.89, top(z) - 0.012, z), v3(open ? 0 : 0.89, top(z) - 0.012, z), 0.011, d.seg(8));
  if (d.fine) {
    turn(g, chassis, [[0, -0.14], [0.045, -0.135], [0.055, -0.1], [0.055, 0.1], [0.045, 0.135], [0, 0.14]], -0.42, top(-0.3) + 0.08, -0.3, { axis: "x", seg: 20 });
    box(g, chassis, 0.16, 0.03, 0.12, -0.42, top(-0.3) + 0.03, -0.3, { r: 0 });
  }

  // Mixer motor on the right, bolted to a sleeve through the flare; a plain bearing on the left.
  for (const s of open ? [-1] : [1, -1]) {
    const line: [number, number][] = [[0.036, 0.6], [0.095, 0.6], [0.1, 0.61], [0.1, 0.84], [0.115, 0.845], [0.115, 0.865], [0.036, 0.87]];
    turn(g, mat, s > 0 ? line : line.map(([r, h]): [number, number] => [r, -h]).reverse(), 0, CELL.mixer[0], CELL.mixer[1], { axis: "x", seg: d.seg(26) });
  }
  turn(g, chassis, [[0, -1.07], [0.05, -1.065], [0.068, -1.05], [0.068, -0.96], [0.082, -0.955], [0.082, -0.865], [0, -0.86]], 0, CELL.mixer[0], CELL.mixer[1], { axis: "x", seg: d.seg(26) });
  if (d.fine) {
    box(g, chassis, 0.06, 0.05, 0.1, -1.0, CELL.mixer[0] - 0.07, CELL.mixer[1], { r: 0 });
    for (const z of [-0.03, 0.03]) pipe(g, mats.hose(), d, [v3(-1.0, CELL.mixer[0] - 0.09, CELL.mixer[1] + z), v3(-1.0, 0.24, CELL.mixer[1] + z), v3(-0.8, 0.2, -0.1 + z), v3(-0.72, 0.3, 0.2 + z)], 0.013, 0.06, 7);
    // Controls at the hopper, with a stop button.
    box(g, alu, 0.05, 0.24, 0.2, -0.955, 0.7, -0.75, { r: 0.006 });
    for (const [y, z, m] of [[0.76, -0.7, p.red], [0.76, -0.79, chassis], [0.68, -0.7, chassis], [0.68, -0.79, mats.yellow()]] as const) cyl(g, m, 0.017, 0.025, -0.985, y, z, { axis: "x", seg: 14 });
  }

  // Arms back to the truck's subframe.
  for (const s of [1, -1]) {
    beam(g, mat, v3(s * 0.4, 0.2, 0.02), v3(s * 0.4, 0.17, 0.82), 0.1, 0.16);
    if (d.fine) prism(g, mat, [[0.03, 0.29], [0.03, 0.44], [0.2, 0.28]], 0.012, "zy", s * 0.4, { bevel: 0 });
  }
}

/** Lamps and reflecting tape on the back of the hopper, in the truck's frame, to be drawn with the truck's own. */
export function rearLamps(d: Detail, lens: Lenses, open: boolean): THREE.Group {
  const g = new THREE.Group();
  g.position.set(0, CELL.y, CELL.z);
  g.rotation.x = -CELL.slope;
  if (d.fine) for (let i = 0; i < (open ? 2 : 4); i++) tape(g, v3(-0.86 + i * 0.45, LIP - 0.03, -back(LIP) - 0.034), v3(-0.5 + i * 0.45, LIP - 0.03, -back(LIP) - 0.034), v3(0, 0, -1));
  // The lamps hang under the flare, clear of the chute.
  for (const s of open ? [-1] : [1, -1]) {
    const x = s * 0.86;
    bar(g, chassis, v3(x, 0.3, -0.92), v3(x, 0.52, -0.9), 0.014, d.seg(8));
    box(g, chassis, 0.3, 0.13, 0.05, x, 0.26, -0.95, { r: d.fine ? 0.008 : 0 });
    for (const [k, l] of [[-0.09, lens.red], [0.0, lens.amber], [0.09, lens.white]] as const) cyl(g, l, 0.04, 0.012, x + s * k, 0.26, -0.98, { axis: "z", seg: d.seg(20) });
  }
  return g;
}

/** The bend behind the hopper that swings aside for cleaning, and the line that climbs over the deck to the pedestal. */
function outlet(g: THREE.Group, p: Paints, d: Detail) {
  const x = -0.62;
  const r = 0.0665;
  turn(g, p.pipe, [[0.09, -1.14], [0.108, -1.14], [0.104, -1.17], [r, -1.24]].reverse() as [number, number][], 0, Y, 0, { axis: "z", seg: d.seg(28) });
  // Points after the bend, first in this frame, then on the truck.
  const inverse = new THREE.Matrix4().compose(v3(0, CELL.y, CELL.z), new THREE.Quaternion().setFromAxisAngle(v3(1, 0, 0), -CELL.slope), v3(1, 1, 1)).invert();
  const on = (px: number, py: number, pz: number) => v3(px, py, pz).applyMatrix4(inverse);
  const path: V3[] = [v3(0, Y, -1.2), v3(0, Y - 0.02, -1.38), v3(x, 0.17, -1.38), v3(x, 0.17, 0.36), on(-0.66, 2.16, -5.95), on(-0.66, 2.16, -1.95), on(-0.33, 2.07, -1.5), on(-0.33, 2.07, -0.6)];
  pipe(g, p.pipe, d, path, r, 0.15, 22);
  clamp(g, p.boom, d, v3(0, Y, -1.135), v3(0, 0, 1), 0.128, 0.3);
  const lerp = (i: number, t: number) => [path[i]!.clone().lerp(path[i + 1]!, t), path[i + 1]!.clone().sub(path[i]!)] as const;
  for (const [i, t] of [[1, 0.62], [2, 0.16], [2, 0.84], [3, 0.2], [3, 0.82], [4, 0.06], [4, 0.5], [4, 0.94]] as const) clamp(g, p.boom, d, ...lerp(i, t), 0.093, 0.6);
  // Hinge of the bend.
  if (d.fine) {
    for (const y of [Y + 0.05, Y - 0.05]) box(g, p.frame, 0.12, 0.02, 0.05, 0.16, y, -1.05, { r: 0 });
    cyl(g, mats.steel(), 0.014, 0.18, 0.2, Y, -1.06, { seg: 10 });
    box(g, p.pipe, 0.12, 0.05, 0.02, 0.15, Y, -1.15, { r: 0, ry: 0.5 });
  }
}

/** Fresh concrete: a wet grey paste with its stones showing through. */
let mortar: THREE.MeshPhysicalMaterial | undefined;
function fresh(): THREE.MeshPhysicalMaterial {
  if (mortar) return mortar;
  const normalMap = gravelNormal().clone();
  normalMap.repeat.set(3.2, 3.2);
  normalMap.needsUpdate = true;
  mortar = grime(new THREE.MeshPhysicalMaterial({ color: "#a09c92", roughness: 0.55, clearcoat: 0.3, clearcoatRoughness: 0.35, normalMap }), { variation: 1, scale: 0.9 });
  return mortar;
}

/** The top of the concrete in the hopper, lumpy and drawn down over the S-tube. In the cutaway it ends in a sawn face. */
function heap(mat: THREE.Material, d: Detail, open: boolean) {
  const [nx, nz] = d.fine ? [30, 18] : [8, 5];
  const count = (nx + 1) * (nz + 1);
  const pos = new Float32Array((count + (open ? 2 * (nz + 1) : 0)) * 3);
  const r = rng(41);
  const lump = Array.from({ length: count }, () => (r() - 0.5) * 0.022 + (r() > 0.93 ? 0.016 : 0));
  const idx: number[] = [];
  for (let k = 0; k < nz; k++) for (let i = 0; i < nx; i++) {
    const e = k * (nx + 1) + i;
    idx.push(e, e + 1, e + nx + 2, e, e + nx + 2, e + nx + 1);
  }
  if (open) for (let k = 0; k < nz; k++) {
    const e = count + k * 2;
    idx.push(e, e + 1, e + 3, e, e + 3, e + 2);
  }
  const geo = new THREE.BufferGeometry();
  geo.setAttribute("position", new THREE.BufferAttribute(pos, 3));
  geo.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(pos.length), 3));
  const uv = new Float32Array((pos.length / 3) * 2);
  geo.setAttribute("uv", new THREE.BufferAttribute(uv, 2));
  geo.setIndex(idx);
  const mesh = new THREE.Mesh(geo, mat);
  mesh.receiveShadow = true;
  let was = -1;
  return {
    mesh,
    set(fill: number) {
      mesh.visible = fill > 0.01;
      if (fill === was) return;
      was = fill;
      const level = -0.1 + 0.74 * fill;
      for (let k = 0; k <= nz; k++) for (let i = 0; i <= nx; i++) {
        const [u, v] = [i / nx, k / nz];
        const e = k * (nx + 1) + i;
        const y0 = level + lump[e]! + 0.03 * Math.cos(u * 7 + v * 4) - 0.06 * Math.exp(-(((u - 0.5) * 5) ** 2)) + 0.03 * v;
        const y = Math.min(y0, 0.68);
        const w = wide(y) - 0.006;
        pos.set([-w + u * (open ? w : 2 * w), y, -0.015 - v * (back(y) - 0.03)], e * 3);
        uv.set([pos[e * 3]!, pos[e * 3 + 2]!], e * 2);
        if (open && i === nx) {
          const f = count + k * 2;
          pos.set([0, y, pos[e * 3 + 2]!], f * 3);
          pos.set([0, Y - TROUGH + 0.005, Math.max(-0.945, pos[e * 3 + 2]!)], (f + 1) * 3);
          uv.set([y, pos[e * 3 + 2]!, Y - TROUGH, pos[e * 3 + 2]!], f * 2);
        }
      }
      geo.getAttribute("position").needsUpdate = true;
      geo.computeVertexNormals();
      geo.computeBoundingSphere();
    },
  };
}
