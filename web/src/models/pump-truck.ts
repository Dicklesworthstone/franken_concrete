/**
 * What the concrete pump's boom stands on: a conventional four-axle truck, the pedestal with its slewing ring, the four
 * outriggers, and the deck with its tanks. The truck's own frame, axles and cab come from chassis.ts.
 *
 * Metres. y is up, +z forward, +x to the driver's left. The slewing axis stands over the origin.
 */
import * as THREE from "three";
import { bar, beacon, beam, box, cyl, lamp, mats, node, paint, prism, rail, tube, v3, type Lenses, type V3 } from "./kit";
import { arch, cabinParts, engine, fuelTank, hangers, rails, runningParts, toolbox, treads } from "./chassis";
import { PRESSURE_20, outline, planetPhase, radii, type GearSpec } from "./gears";
import type { Paints } from "./pump-arms";
import { copies, pipe, ram, round, stripes, welding, wire, type Detail } from "./pump-parts";
import { WEAR, WHEEL, alu, bright, chassis, grating, panel, sides, tape, turn } from "./running";

const TAU = Math.PI * 2;
const deg = Math.PI / 180;
const { axleY } = WHEEL;

export const TRUCK = {
  /** Back of cab, bumper, and the axles from the front. The second one lifts. */
  cabZ: 1.1,
  bumperZ: 4.07,
  steerZ: 2.755,
  pusherZ: -2.55,
  driveZ: [-3.845, -5.115],
  steerX: 1.04,
  driveX: 0.914,
  steerMax: 40 * deg,
  pusherLift: 0.09,
  axleRatio: 4.3,
  deckY: 1.28,
  frameTop: 1.0,
  frameX: 0.432,
  frameEnd: -6.9,
  width: 2.5,
} as const;

export const OUTRIGGERS = {
  /** Jack centres stowed and spread, for the left side: spread 6.0 m in front and 8.1 m behind, 7.1 m apart. */
  front: { stowed: [1.15, 0.1], spread: [3.0, 1.95], reach: 2.616 },
  rear: { pivot: [1.08, -1.72], length: 4.55, swing: 40.7 * deg },
  /** Underside of the feet, stowed; top of the cribbing under them; travel of the jacks. */
  footY: 0.36,
  cribTop: 0.2,
  jackMax: 0.75,
} as const;

/** Slewing ring and pinion: straight involute teeth. The motor stands on the pedestal and the ring turns the turret. */
export const SLEW = { ring: 104, pinion: 14, module: 0.01, face: 0.075, pinionAt: 47 * deg, y: 2.785 } as const;
const RING: GearSpec = { teeth: SLEW.ring, module: SLEW.module, pressure: PRESSURE_20, backlash: 0.0004 };
const PINION: GearSpec = { teeth: SLEW.pinion, module: SLEW.module, pressure: PRESSURE_20, backlash: 0.0004 };

/* ---------- Truck ---------- */

/** The fixed parts under the deck. */
function frame(g: THREE.Object3D, d: Detail, body: THREE.Material) {
  const { frameX: fx, frameEnd } = TRUCK;
  rails(g, d, TRUCK, [[0.35, 0.92, 0.99], [-1.9, 0.83, 0.98], [-3.2, 0.74, 0.92], [-4.48, 0.74, 0.92]]);
  hangers(g, d, TRUCK);
  engine(g, d, TRUCK, body);

  // Split-shaft gearbox between the rails: the road shaft goes straight through it, or its upper shaft turns the pumps.
  box(g, paint("#5c6266"), 0.4, 0.62, 0.3, 0, 0.86, -0.62, { r: 0.03, seg: 2 });
  if (d.fine) {
    for (const [x, y] of [[0, 0.82], [0.1, 1.05], [-0.1, 1.05]] as const) for (const s of [1, -1]) turn(g, paint("#5c6266"), s > 0 ? [[0.095, 0], [0.095, 0.03], [0.06, 0.05], [0, 0.05]] : [[0, -0.05], [0.06, -0.05], [0.095, -0.03], [0.095, 0]], x, y, -0.62 + s * 0.15, { axis: "z", seg: 24 });
    for (let i = 0; i < 16; i++) cyl(g, bright, 0.008, 0.31, (i % 2 ? 1 : -1) * 0.185, 0.58 + Math.floor(i / 2) * 0.08, -0.62, { axis: "z", seg: 6 });
    // Main pump with its boost and boom pumps behind it in line, and its two big hoses.
    turn(g, chassis, [[0, -0.95], [0.05, -0.95], [0.055, -0.78], [0.075, -0.77], [0.075, -0.56], [0.115, -0.54], [0.14, -0.42], [0.14, -0.12], [0.1, -0.05], [0.1, 0]], 0, 1.05, -0.8, { axis: "z", seg: 28 });
    box(g, chassis, 0.2, 0.12, 0.2, 0, 1.17, -1.12, { r: 0.02 });
  }
  // The last cross-member lies under the pumping cylinders. Tow eyes stand below it.
  box(g, chassis, 2 * fx, 0.09, 0.1, 0, 0.675, frameEnd + 0.12, { r: 0 });
  for (const s of sides) prism(g, chassis, round(d, [[-6.62, 0.62, 0.05], [-6.7, 1.0, 0.03], [-6.45, 1.0, 0.03]]), 0.03, "zy", s * (fx + 0.02), { bevel: 0.004 });
  // Fuel on the left; toolboxes on the right.
  fuelTank(g, d, -1.72, -0.2);
  for (const [z0, z1] of [[-1.72, -1.0], [-0.95, -0.2]] as const) toolbox(g, d, -0.52, -1.19, 0.5, 1.08, z0, z1, -1);

  // Fenders over the tandem, and flaps behind.
  for (const s of sides) for (const [i, z] of TRUCK.driveZ.entries()) arch(g, d, s, z, 0.62, 18, i ? 176 : 162);
  for (const s of sides) {
    box(g, mats.hose(), 0.6, 0.6, 0.012, s * 0.92, 0.6, -5.82, { r: 0 });
    if (d.fine) box(g, mats.chrome(), 0.59, 0.07, 0.004, s * 0.92, 0.34, -5.828, { r: 0 });
  }
}

/* ---------- Pedestal and deck ---------- */

/** The welded tower: square where it stands on the frame, round under the slewing ring. */
function pedestal(g: THREE.Object3D, p: Paints, d: Detail) {
  const mat = p.frame;
  const top = TRUCK.frameTop;
  for (const s of sides) {
    // Subframe along the truck's rails, bolted down through shear plates.
    box(g, mat, 0.1, 0.17, 7.35, s * 0.4, top + 0.085, -3.0, { r: 0 });
    if (d.fine) for (let z = 0.45; z > -6.6; z -= 0.88) {
      box(g, mat, 0.012, 0.24, 0.2, s * (TRUCK.frameX + 0.024), top - 0.02, z, { r: 0 });
      for (const [dy, dz] of [[0.06, 0.06], [0.06, -0.06], [-0.09, 0.06], [-0.09, -0.06]] as const) cyl(g, bright, 0.013, 0.02, s * (TRUCK.frameX + 0.036), top + dy, z + dz, { axis: "x", seg: 6 });
    }
  }
  const rows: [y: number, ax: number, front: number, back: number, n: number][] = [
    [1.17, 0.66, 0.56, 0.98, 9], [1.95, 0.64, 0.56, 0.94, 8], [2.2, 0.6, 0.55, 0.72, 5], [2.42, 0.545, 0.53, 0.56, 3], [2.6, 0.515, 0.515, 0.515, 2], [2.66, 0.515, 0.515, 0.515, 2],
  ];
  const around = d.fine ? 48 : 16;
  panel(g, mat, rows.map(([y, ax, front, back, n]) => Array.from({ length: around + 1 }, (_, i) => {
    const t = (i / around) * TAU;
    const [c, s] = [Math.cos(t), Math.sin(t)];
    const z = Math.sign(s) * Math.abs(s) ** (2 / n);
    return v3(Math.sign(c) * Math.abs(c) ** (2 / n) * ax, y, z > 0 ? z * front : z * back);
  })), 0.02, v3(0, 1.9, -0.1), 30);
  // Top flange, and the fixed inner race of the slewing ring on it.
  turn(g, mat, [[0.16, 2.64], [0.57, 2.64], [0.575, 2.65], [0.575, 2.69], [0.565, 2.7], [0.16, 2.7]], 0, 0, 0, { seg: d.seg(64) });
  turn(g, mats.steel(), [[0.4, 2.7], [0.475, 2.7], [0.475, 2.85], [0.4, 2.85]], 0, 0, 0, { seg: d.seg(64) });
  if (d.fine) for (let i = 0; i < 30; i++) {
    const a = (i / 30) * TAU;
    cyl(g, bright, 0.016, 0.02, 0.545 * Math.cos(a), 2.63, 0.545 * Math.sin(a), { seg: 6 });
  }
  // Doors and hand holes.
  if (d.fine) for (const s of sides) {
    turn(g, mat, s > 0 ? [[0.12, 0], [0.12, 0.02], [0.105, 0.025], [0, 0.025]] : [[0, -0.025], [0.105, -0.025], [0.12, -0.02], [0.12, 0]], s * 0.645, 1.72, 0.3, { axis: "x", seg: 28 });
    for (let i = 0; i < 8; i++) cyl(g, bright, 0.008, 0.012, s * 0.668, 1.72 + 0.1 * Math.sin((i / 8) * TAU), 0.3 + 0.1 * Math.cos((i / 8) * TAU), { axis: "x", seg: 6 });
  }

  // Yokes that carry the rear legs: two thick plates, a web between them and the pin.
  const [px, pz] = OUTRIGGERS.rear.pivot;
  for (const s of sides) {
    for (const [y, t] of [[1.355, 0.035], [2.185, 0.035]] as const) prism(g, mat, round(d, [[s * px, pz, 0.15], [s * 0.5, -0.95, 0.06], [s * 0.4, -1.35, 0.06]]), t, "xz", y, { bevel: 0.004 });
    const wall = (a: V3, b: V3) => beam(g, mat, a, b, 0.022, 0.8);
    wall(v3(s * 0.45, 1.77, -1.32), v3(s * (px - 0.12), 1.77, pz + 0.24));
    wall(v3(s * 0.56, 1.77, -0.95), v3(s * (px - 0.02), 1.77, pz + 0.24));
    cyl(g, mats.steel(), 0.055, 0.96, s * px, 1.77, pz, { seg: d.seg(20) });
    turn(g, mat, [[0.1, 2.2], [0.1, 2.235], [0.085, 2.245], [0, 2.245]], s * px, 0, pz, { seg: d.seg(24) });
    // Lug for the leg's slewing cylinder.
    const c = SWING.base;
    for (const y of [SWING.y - 0.09, SWING.y + 0.09]) prism(g, mat, round(d, [[s * c[0], c[1], 0.055], [s * 0.38, c[1] + 0.05, 0.07], [s * 0.38, c[1] + 0.3, 0.05]]), 0.022, "xz", y, { bevel: 0.003 });
    cyl(g, mats.steel(), 0.025, 0.24, s * c[0], SWING.y, c[1], { seg: d.seg(14) });
    beam(g, mat, v3(s * 0.38, SWING.y, c[1] + 0.33), v3(s * 0.38, SWING.y, c[1] - 0.04), 0.03, 0.3);
  }
  // Housings of the front beams, one over the other so that they can cross.
  for (const s of sides) {
    const y = FRONT_Y(s);
    const [a, b] = [frontAt(s, -1.9, y), frontAt(s, -0.22, y)];
    const [w, h, t] = [0.3, 0.33, 0.012];
    const dir = b.clone().sub(a).normalize();
    const n = v3(dir.z, 0, -dir.x);
    for (const k of [1, -1]) {
      beam(g, mat, a.clone().addScaledVector(n, (k * (w - t)) / 2), b.clone().addScaledVector(n, (k * (w - t)) / 2), t, h);
      beam(g, mat, a.clone().setY(y + (k * (h - t)) / 2), b.clone().setY(y + (k * (h - t)) / 2), w, t);
    }
    // Collar round the mouth, and the foot of the extension cylinder that lies inside.
    const mouth = frontAt(s, -0.29, y);
    for (const k of [1, -1]) {
      beam(g, mat, mouth.clone().addScaledVector(n, k * 0.165), mouth.clone().addScaledVector(n, k * 0.165).addScaledVector(dir, 0.07), 0.03, 0.39);
      beam(g, mat, mouth.clone().setY(y + k * 0.18), mouth.clone().setY(y + k * 0.18).addScaledVector(dir, 0.07), 0.36, 0.03);
    }
    if (d.fine) {
      const back = a.clone().addScaledVector(dir, 0.02);
      beam(g, mat, back.clone().addScaledVector(n, -0.14), back.clone().addScaledVector(n, 0.14), 0.02, 0.08);
      bar(g, p.boom, back.clone().addScaledVector(dir, 0.01), back.clone().addScaledVector(dir, 0.3), 0.045, 16, undefined, false);
      box(g, chassis, 0.06, 0.06, 0.06, back.x, y + 0.07, back.z, { r: 0 });
    }
  }

  // Slewing motor: hydraulic motor on a planetary gearbox, on a bracket welded to the tower, its pinion up at the ring.
  const m = pinionAt();
  prism(g, mat, round(d, [[m.x, m.z, 0.15], [0.3, 0.12, 0.1], [0.1, 0.32, 0.1]]), 0.03, "xz", 2.685, { bevel: 0.004 });
  turn(g, paint("#5c6266"), [[0, 2.1], [0.06, 2.1], [0.065, 2.2], [0.085, 2.21], [0.085, 2.28], [0.11, 2.29], [0.115, 2.31], [0.115, 2.55], [0.135, 2.56], [0.135, 2.6], [0.12, 2.61], [0.12, 2.67], [0, 2.67]], m.x, 0, m.z, { seg: d.seg(28) });
  if (d.fine) {
    for (let i = 0; i < 12; i++) cyl(g, bright, 0.009, 0.02, m.x + 0.125 * Math.cos((i / 12) * TAU), 2.55, m.z + 0.125 * Math.sin((i / 12) * TAU), { seg: 6 });
    box(g, chassis, 0.09, 0.07, 0.11, m.x, 2.15, m.z + 0.05, { r: 0.008 });
  }
  cyl(g, mats.steel(), 0.03, 0.12, m.x, 2.73, m.z, { seg: d.seg(16) });
}
/** Where the pinion stands. */
const pinionAt = () => {
  const r = radii(RING).pitch + radii(PINION).pitch;
  return v3(r * Math.sin(SLEW.pinionAt), SLEW.y, r * Math.cos(SLEW.pinionAt));
};

/** The deck: treadplate walkways, handrails, tanks, cooler, control cabinet, steps. */
function deck(g: THREE.Object3D, p: Paints, d: Detail, lens: Lenses, open: boolean) {
  const y = TRUCK.deckY;
  const steel = mats.steel();
  const [z0, z1] = [-7.42, -1.95];
  const mid = (z0 + z1) / 2;
  const walks = open ? [-1] : sides;
  for (const s of walks) {
    // The plate is cut away at the back for the line and the plungers, and at the edge for the jack of the folded leg.
    const { pivot, length } = OUTRIGGERS.rear;
    const jack = pivot[1] - length;
    const sheets = [[0.38, 0.74, -6.3, z1], [0.74, 0.9, -7.1, z1], [0.9, 1.22, jack + 0.2, z1], [0.9, 1.22, z0, jack - 0.2]] as const;
    for (const [xa, xb, za, zb] of sheets) {
      box(g, alu, xb - xa, 0.012, zb - za, (s * (xa + xb)) / 2, y - 0.006, (za + zb) / 2, { r: 0 });
      if (d.fine) treads(g, s * xa, s * xb, y, za, zb);
    }
    box(g, alu, 0.012, 0.07, z1 - z0, s * 1.225, y - 0.035, mid, { r: 0 });
    for (let z = z1 - 0.2; z > z0; z -= 0.95) {
      const xa = z < -6.3 ? 0.76 : 0.42;
      box(g, p.frame, 1.22 - xa, 0.09, 0.05, (s * (1.22 + xa)) / 2, y - 0.06, z, { r: 0 });
    }
    // Reflective marking and side lamps along the edge.
    if (d.fine) for (let z = z1 - 0.3; z > z0 + 0.3; z -= 0.92) tape(g, v3(s * 1.2325, y - 0.035, z - 0.45 * s), v3(s * 1.2325, y - 0.035, z), v3(s, 0, 0));
    for (const z of [z1 - 0.12, mid, z0 + 0.12]) box(g, z === z0 + 0.12 ? lens.red : lens.amber, 0.018, 0.035, 0.1, s * 1.238, y - 0.035, z, { r: 0 });
  }
  // Handrail along the inside of each leg, so that it guards the deck when the leg has swung out.
  for (const s of walks) {
    const x = s * 0.9;
    if (d.fine) rail(g, mats.galv(), [v3(x, y, -4.55), v3(x, y, -7.36)], { h: 1.067, r: 0.017, posts: 1.4, toe: alu });
    else {
      for (const h of [0.55, 1.067]) wire(g, mats.galv(), [v3(x, y + h, -4.55), v3(x, y + h, -7.36)], 0.02);
      for (const z of [-4.55, -5.95, -7.36]) wire(g, mats.galv(), [v3(x, y, z), v3(x, y + 1.067, z)], 0.02);
    }
    // Steps down at the back corner with a looped rail either side.
    const at = (h: number, z: number) => v3(s * 1.1, h, z);
    for (const [h, z] of [[0.96, -7.58], [0.64, -7.76], [0.33, -7.94]] as const) {
      if (d.fine) grating(g, mats.galv(), 0.32, 0.2, s * 1.1, h, z);
      else box(g, mats.galv(), 0.32, 0.03, 0.2, s * 1.1, h, z, { r: 0 });
    }
    for (const k of [-0.17, 0.17]) beam(g, mats.galv(), at(y - 0.03, -7.42).add(v3(k, 0, 0)), at(0.3, -7.97).add(v3(k, 0, 0)), 0.012, 0.09);
    const xo = s * 1.275;
    const loop = [v3(xo, 0.62, -7.86), v3(xo, 1.5, -7.84), v3(xo, 2.12, -7.66), v3(xo, 2.2, -7.56), v3(xo, 2.12, -7.46), v3(xo, 1.3, -7.44)];
    if (d.fine) tube(g, mats.galv(), loop, 0.017, { seg: 44, radial: 10 });
    else wire(g, mats.galv(), loop, 0.02);
  }

  // Oil tank on the right behind the yoke, with its filters, gauge and breather.
  const tank = paint("#d8dad7", { rough: 0.42 });
  // It stands clear of the leg's slewing cylinder.
  const oil = node(g, 0, 0, -0.68);
  box(oil, tank, 0.54, 0.62, 1.22, -0.62, y + 0.33, -2.72, { r: 0.05, seg: 3 });
  if (d.fine) {
    for (const z of [-2.4, -2.75]) {
      cyl(oil, chassis, 0.085, 0.1, -0.62, y + 0.68, z, { seg: 24 });
      cyl(oil, chassis, 0.095, 0.02, -0.62, y + 0.735, z, { seg: 24 });
      for (let i = 0; i < 4; i++) cyl(oil, bright, 0.008, 0.014, -0.62 + 0.075 * Math.cos(i * 1.57 + 0.4), y + 0.75, z + 0.075 * Math.sin(i * 1.57 + 0.4), { seg: 6 });
    }
    cyl(oil, mats.chrome(), 0.045, 0.06, -0.5, y + 0.67, -3.18, { seg: 20 });
    box(oil, chassis, 0.02, 0.3, 0.05, -0.34, y + 0.35, -3.15, { r: 0 });
    box(oil, mats.glass(), 0.01, 0.24, 0.025, -0.329, y + 0.35, -3.15, { r: 0 });
    pipe(oil, mats.hose(), d, [v3(-0.36, y + 0.14, -2.3), v3(-0.3, y + 0.14, -2.3), v3(-0.3, 1.1, -2.05), v3(-0.1, 1.04, -1.1)], 0.042, 0.06, 14);
  }
  // Cooler on the left: a finned core in a frame with a hydraulic fan, louvred to the side.
  const core = v3(0.62, y + 0.32, -3.12);
  box(g, chassis, 0.2, 0.62, 0.74, core.x, core.y, core.z, { r: 0.01 });
  if (d.fine) {
    for (let i = 0; i < 20; i++) box(g, alu, 0.012, 0.018, 0.66, core.x + 0.105, core.y - 0.28 + i * 0.0295, core.z, { r: 0, rz: 0.5 });
    turn(g, chassis, [[0.27, -0.06], [0.29, 0], [0.27, 0.0]], core.x - 0.1, core.y, core.z, { axis: "x", seg: 36 });
    for (let i = 0; i < 7; i++) box(g, mats.black(), 0.02, 0.24, 0.09, core.x - 0.13, core.y + 0.14 * Math.cos((i * TAU) / 7), core.z + 0.14 * Math.sin((i * TAU) / 7), { rx: (i * TAU) / 7, ry: 0.4, r: 0.004 });
    for (const k of [-0.2, 0, 0.2]) bar(g, chassis, v3(core.x - 0.17, core.y - 0.27, core.z + k), v3(core.x - 0.17, core.y + 0.27, core.z + k), 0.005, 5);
    cyl(g, chassis, 0.05, 0.12, core.x - 0.2, core.y, core.z, { axis: "x", seg: 18 });
  }
  // Control cabinet, main valve block with its accumulator.
  const cabinet = node(g, 0, 0, -0.45);
  box(cabinet, tank, 0.34, 0.6, 0.46, 0.63, y + 0.31, -3.3, { r: 0.02, seg: 2 });
  if (d.fine) {
    box(cabinet, chassis, 0.3, 0.2, 0.01, 0.63, y + 0.46, -3.535, { r: 0 });
    box(cabinet, mats.glass(), 0.13, 0.08, 0.006, 0.57, y + 0.5, -3.542, { r: 0 });
    for (let i = 0; i < 4; i++) cyl(cabinet, [p.red, mats.yellow(), paint("#2d7a3c"), chassis][i]!, 0.014, 0.02, 0.68 + (i % 2) * 0.045, y + 0.43 + Math.floor(i / 2) * 0.05, -3.546, { axis: "z", seg: 14 });
    turn(cabinet, mats.black(), [[0, 0], [0.09, 0.03], [0.105, 0.1], [0.105, 0.62], [0.08, 0.7], [0.03, 0.73], [0, 0.73]], 0.55, y + 0.02, -3.82, { seg: 26 });
  } else cyl(cabinet, mats.black(), 0.1, 0.7, 0.55, y + 0.37, -3.82, { seg: 7 });
  const valves = node(g, 0, 0, -0.6);
  box(valves, chassis, 0.26, 0.22, 0.38, -0.6, y + 0.13, -3.66, { r: 0.01 });
  if (d.fine) {
    for (let i = 0; i < 4; i++) box(valves, steel, 0.2, 0.1, 0.07, -0.6, y + 0.29, -3.81 + i * 0.1, { r: 0 });
    for (let i = 0; i < 5; i++) pipe(valves, mats.hose(), d, [v3(-0.48, y + 0.1 + (i % 2) * 0.07, -3.82 + i * 0.08), v3(-0.3, y + 0.05, -3.8 + i * 0.05), v3(-0.33, 1.2, -3.3 + i * 0.04), v3(-0.33, 1.2, -2.0)], 0.016, 0.09, 7);
  }
  // Wash water: a moulded tank across the frame over the delivery cylinders, ribbed, with a pump on the right.
  const poly = paint("#17181a", { rough: 0.62, coat: 0.1 });
  if (!open) box(g, poly, 1.32, 0.56, 0.78, 0.21, y + 0.36, -5.72, { r: 0.07, seg: 3 });
  if (d.fine && !open) {
    for (const x of [-0.3, 0, 0.35, 0.7]) box(g, poly, 0.07, 0.575, 0.8, x, y + 0.36, -5.72, { r: 0.03, seg: 2 });
    cyl(g, poly, 0.11, 0.05, 0.52, y + 0.665, -5.6, { seg: 28 });
    cyl(g, p.red, 0.095, 0.03, 0.52, y + 0.7, -5.6, { seg: 28 });
    for (const z of [-5.45, -5.98]) box(g, mats.galv(), 1.36, 0.02, 0.04, 0.21, y + 0.655, z, { r: 0 });
    turn(g, paint("#2f5f86"), [[0, -0.13], [0.06, -0.12], [0.07, -0.02], [0.07, 0.14], [0.05, 0.16], [0, 0.16]], 0.62, y + 0.1, -6.32, { axis: "x", seg: 24 });
    // Wash gun, hose coiled on a hook of the rail.
    for (let i = 0; i < 4; i++) {
      const c = new THREE.Mesh(new THREE.TorusGeometry(0.17 + (i % 2) * 0.012, 0.012, 7, 32), paint("#b3201a", { rough: 0.6 }));
      c.position.set(-0.895 + i * 0.02, y + 0.62, -5.2);
      c.rotation.y = Math.PI / 2;
      g.add(c);
    }
  }
  // Rest for the folded boom, with a rubber pad each side.
  for (const s of sides) beam(g, p.frame, v3(s * 0.4, 1.15, -4.55), v3(s * 0.25, 2.04, -4.55), 0.07, 0.07);
  beam(g, p.frame, v3(-0.32, 2.05, -4.55), v3(0.32, 2.05, -4.55), 0.09, 0.05);
  box(g, mats.hose(), 0.42, 0.03, 0.09, 0, 2.09, -4.55, { r: 0 });
  // Work lamps on the tower, and a beacon on each side.
  for (const s of sides) {
    lamp(g, chassis, lens.white, s * 0.5, 2.5, -0.62, { w: 0.16, h: 0.1, d: 0.07, yaw: Math.PI - s * 0.3, pitch: 0.4 });
    bar(g, steel, v3(s * 0.84, 2.2, 0.62), v3(s * 0.84, 2.62, 0.62), 0.016, 8);
    bar(g, steel, v3(s * 0.5, 2.2, 0.45), v3(s * 0.84, 2.2, 0.62), 0.016, 8);
    beacon(g, chassis, lens.amber, s * 0.84, 2.62, 0.62, 0.8);
  }
}

/* ---------- Outriggers ---------- */

const FRONT_Y = (s: number) => (s > 0 ? 1.4 : 1.76);
const [fx0, fz0] = OUTRIGGERS.front.stowed;
/** A point on the middle line of a front beam, `e` metres beyond the stowed jack. */
const frontAt = (s: number, e: number, y: number) => v3(s * (fx0 + e * Math.SQRT1_2), y, fz0 + e * Math.SQRT1_2);
const LEG_X = OUTRIGGERS.rear.pivot[0];
/** Slewing cylinder of a rear leg: its pin on the pedestal, and its lug on the leg from the pivot, stowed. For the left side. */
const SWING = { base: [0.5, -1.86], lug: [-0.19, -0.78], y: 1.8 } as const;

/** The fixed tube of a jack, hanging from `top` down to a gland at 0.8 m, bolted under the end of a leg. */
function jackTube(g: THREE.Object3D, p: Paints, d: Detail, top: number) {
  turn(g, p.pipe, [[0, top], [0.112, top], [0.112, 0.9], [0.122, 0.89], [0.122, 0.8], [0.112, 0.785], [0.09, 0.785]].reverse() as [number, number][], 0, 0, 0, { seg: d.seg(32) });
  if (!d.fine) return;
  turn(g, mats.black(), [[0.113, 0.955], [0.121, 0.96], [0.121, 0.985], [0.113, 0.99]], 0, 0, 0, { seg: 32 });
  stripes(g, p.red, v3(0, 1.02, 0), v3(0, 1.28, 0), 0.115, 3);
  bar(g, p.pipe, v3(0.125, 0.85, 0), v3(0.125, top - 0.1, 0), 0.01, 8);
}
/** The moving leg of a jack with its foot; its origin is the underside of the foot. */
function* jackFoot(p: Paints, d: Detail): Generator<void, THREE.Group> {
  const g = new THREE.Group();
  turn(g, p.pipe, [[0, 0], [0.19, 0], [0.21, 0.008], [0.21, 0.022], [0.12, 0.03], [0.095, 0.06], [0.09, 0.065]], 0, 0, 0, { seg: d.seg(36) });
  cyl(g, p.pipe, 0.088, 1.15, 0, 0.62, 0, { seg: d.seg(30) });
  turn(g, p.red, [[0.0885, 0.07], [0.0895, 0.07], [0.0895, 0.2], [0.0885, 0.2]], 0, 0, 0, { seg: d.seg(30) });
  turn(g, mats.steel(), [[0.0885, 0.21], [0.09, 0.212], [0.09, 0.225], [0.0885, 0.227]], 0, 0, 0, { seg: d.seg(30) });
  return yield* welding(d, g, WEAR);
}
/** Timbers and a pad for one foot, their top at the height the feet come down to. */
function* cribbing(d: Detail): Generator<void, THREE.Group> {
  const g = new THREE.Group();
  const wood = paint("#a98455", { rough: 0.95, coat: 0, variation: 1 });
  const pad = paint("#202123", { rough: 0.8, coat: 0 });
  if (!d.fine) box(g, wood, 0.95, 0.15, 1.0, 0, 0.075, 0, { r: 0 });
  else for (let i = 0; i < 6; i++) box(g, wood, 0.143, 0.15, 1.0, -0.4 + i * 0.16, 0.075, (i % 3) * 0.02 - 0.02, { r: 0.008 });
  box(g, pad, 0.76, 0.05, 0.76, 0, 0.175, 0, { r: 0.012 });
  if (d.fine) for (const s of sides) tube(g, mats.hose(), [v3(s * 0.38, 0.18, -0.1), v3(s * 0.45, 0.17, -0.06), v3(s * 0.45, 0.17, 0.06), v3(s * 0.38, 0.18, 0.1)], 0.009, { seg: 14, radial: 6 });
  return yield* welding(d, g, { mudTop: 0.2, mudBottom: 0, mud: 0.7, dust: 0.8 });
}

function* frontStages(s: number, p: Paints, d: Detail): Generator<void, [THREE.Group, THREE.Group]> {
  // Both are drawn about the stowed jack, their length along local -z.
  const stage = (w: number, h: number, len: number, from: number) => {
    const g = new THREE.Group();
    const t = 0.012;
    for (const k of [1, -1]) {
      box(g, p.pipe, t, h, len, (k * (w - t)) / 2, 0, from - len / 2, { r: 0 });
      box(g, p.pipe, w, t, len, 0, (k * (h - t)) / 2, from - len / 2, { r: 0 });
    }
    return g;
  };
  const one = stage(0.24, 0.265, 1.67, -0.15);
  for (const k of [1, -1]) {
    box(one, p.pipe, 0.025, 0.31, 0.05, k * 0.125, 0, -0.18, { r: 0 });
    box(one, p.pipe, 0.27, 0.025, 0.05, 0, k * 0.143, -0.18, { r: 0 });
  }
  const two = stage(0.185, 0.2, 1.7, -0.04);
  const y = FRONT_Y(s);
  // The head: a square casting over the jack.
  box(two, p.pipe, 0.24, 0.3, 0.25, 0, 0, 0, { r: 0.02, seg: 2 });
  if (d.fine) for (let i = 0; i < 4; i++) cyl(two, bright, 0.014, 0.02, (i % 2 ? 1 : -1) * 0.09, 0.156, (i < 2 ? 1 : -1) * 0.09, { seg: 6 });
  const j = node(two, 0, -y, 0);
  jackTube(j, p, d, y - 0.12);
  if (d.fine) lampOn(two, s);
  return [yield* welding(d, one, WEAR), yield* welding(d, two, WEAR)];
}
/** A reflector and a warning lamp on the end of a leg. */
function lampOn(g: THREE.Object3D, s: number) {
  box(g, paint("#d8861c", { rough: 0.25 }), 0.05, 0.05, 0.012, 0, 0.05, 0.128, { r: 0 });
  box(g, paint("#b3201a", { rough: 0.25 }), 0.012, 0.05, 0.05, s * 0.124, 0.05, 0, { r: 0 });
}

/** A rear leg about its pivot: a deep box that tapers to the head over the jack. It lies along local -z. */
function* rearLeg(s: number, p: Paints, d: Detail): Generator<void, THREE.Group> {
  const g = new THREE.Group();
  const len = OUTRIGGERS.rear.length;
  const [w, t] = [0.23, 0.01];
  const y0 = 1.41;
  const upper: [number, number][] = [[-0.16, 2.15], [-1.5, 2.13], [-3.0, 1.99], [-4.0, 1.82], [-len + 0.14, 1.78]];
  const outline: [number, number][] = [[-0.16, y0], ...upper, [-len + 0.14, y0 + 0.03]];
  const hole = (z: number, y: number, r: number) => Array.from({ length: 24 }, (_, i): [number, number] => [z + r * 1.7 * Math.cos((i / 24) * TAU), y + r * Math.sin((i / 24) * TAU)]);
  for (const k of [1, -1]) prism(g, p.frame, outline, t, "zy", (k * (w - 0.05)) / 2, { bevel: 0, holes: d.fine ? [hole(-3.2, 1.68, 0.09)] : [] });
  prism(g, p.frame, [...upper, ...[...upper].reverse().map(([z, y]): [number, number] => [z, y + 0.014])], w, "zy", 0, { bevel: 0 });
  prism(g, p.frame, [[-0.16, y0], [-len + 0.14, y0 + 0.03], [-len + 0.14, y0 + 0.044], [-0.16, y0 + 0.014]], w, "zy", 0, { bevel: 0 });
  // Hinge: a heavy tube between the yoke plates and lap plates over the webs.
  turn(g, p.frame, [[0.057, 1.385], [0.112, 1.385], [0.112, 2.155], [0.057, 2.155]], 0, 0, 0, { seg: d.seg(30) });
  for (const k of [1, -1]) prism(g, p.frame, [[-0.02, y0 + 0.02], [-0.02, 2.13], [-0.75, 2.1], [-1.05, 1.9], [-1.05, 1.62], [-0.75, y0 + 0.03]], 0.012, "zy", k * (w / 2 - 0.016), { bevel: 0.002 });
  if (d.fine) for (const z of [-1.55, -2.2, -2.75, -3.75]) for (const k of [1, -1]) {
    const h = z > -2 ? 0.66 : z > -3 ? 0.56 : 0.38;
    box(g, p.frame, 0.02, h, 0.01, k * (w / 2 - 0.012), y0 + 0.02 + h / 2, z, { r: 0 });
  }
  // Lug for the slewing cylinder.
  const [lx, lz] = [s * SWING.lug[0], SWING.lug[1]];
  for (const y of [SWING.y - 0.075, SWING.y + 0.075]) prism(g, p.frame, round(d, [[lx, lz, 0.05], [s * -0.09, lz + 0.13, 0.03], [s * -0.09, lz - 0.13, 0.03]]), 0.02, "xz", y, { bevel: 0.003 });
  cyl(g, mats.steel(), 0.024, 0.2, lx, SWING.y, lz, { seg: d.seg(14) });
  // Head and jack.
  const head = node(g, 0, 0, -len);
  box(head, p.pipe, 0.27, 0.36, 0.3, 0, 1.62, 0, { r: 0.02, seg: 2 });
  box(head, p.pipe, 0.29, 0.05, 0.32, 0, 1.435, 0, { r: 0.01 });
  jackTube(head, p, d, 1.44);
  if (d.fine) {
    lampOn(node(head, 0, 1.62, 0, { ry: Math.PI }), -s);
    // Spare timbers carried on brackets on the outside.
    for (const z of [-1.75, -2.55]) {
      const b = box(g, mats.galv(), 0.02, 0.2, 0.05, s * 0.118, 1.62, z, { r: 0 });
      b.userData.wear = { dust: 0.5 };
    }
  }
  return yield* welding(d, g, WEAR);
}

/* ---------- Assembly ---------- */

export interface TruckPose {
  /** Mean steer angle, radians, positive to the left. */
  steer: number;
  /** Metres rolled forward. */
  distance: number;
  /** Turns of the road shaft's front half while it drives the pumps, radians. */
  pto: number;
  /** Lifting axle: 0 on the road, 1 up. */
  pusher: number;
  /** Someone in the driver's seat. */
  driver: boolean;
  /** Boom slew, radians, positive to the left of a boom that points backwards. */
  slew: number;
  /** Metres the front beams stand out and radians the rear legs are swung, left then right. */
  front: readonly [number, number];
  rear: readonly [number, number];
  /** Travel of the jacks, metres: front left, front right, rear left, rear right. */
  jacks: readonly [number, number, number, number];
}
export interface Truck {
  /** Everything that rises on the jacks. */
  body: THREE.Group;
  /** Wheels and cribbing, which stay with the ground. */
  ground: THREE.Group;
  set(pose: TruckPose): { rise: number; feet: V3[] };
}

/** `extra` is drawn with the truck's own fixed parts. `open` leaves the left walkway and what stands on it off. */
export function* makeTruck(p: Paints & { cab: THREE.Material }, d: Detail, lens: Lenses, extra: THREE.Object3D, open: boolean): Generator<void, Truck> {
  const [body, ground] = [new THREE.Group(), new THREE.Group()];
  const [parts, panes] = [new THREE.Group(), new THREE.Group()];
  yield* cabinParts(parts, panes, p.cab, d, lens, TRUCK.cabZ, { plate: "391 FRC" });
  yield;
  frame(parts, d, p.cab);
  yield;
  pedestal(parts, p, d);
  yield;
  deck(parts, p, d, lens, open);
  yield;
  parts.add(extra);
  // Whoever drives is colored by the point and comes and goes, so stays a mesh of their own.
  parts.updateMatrixWorld(true);
  const driver = parts.getObjectByName("person");
  if (driver) body.attach(driver);
  body.add(yield* welding(d, parts, WEAR));
  if (d.fine) body.add(yield* welding(d, panes, WEAR));
  body.traverse((o) => {
    if (o instanceof THREE.Mesh && (o.material as THREE.Material).transparent) o.castShadow = false;
  });

  yield;
  /* Slewing gears. */
  const gear = function* (g: GearSpec, bore: number) {
    // Three points to a flank are plenty for teeth this size.
    const shape = new THREE.Shape(outline(g, 3));
    shape.holes.push(new THREE.Path().absarc(0, 0, bore, 0, TAU, true));
    const geo = new THREE.ExtrudeGeometry(shape, { depth: SLEW.face, bevelEnabled: false, curveSegments: 48 });
    const m = new THREE.Mesh(geo.translate(0, 0, -SLEW.face / 2).rotateX(-Math.PI / 2), mats.steel());
    const g2 = new THREE.Group();
    g2.add(m);
    return yield* welding(d, g2, { mudTop: -9, mudBottom: -10, mud: 0, dust: 0.15 });
  };
  const plain = function* (r: number, bore: number) {
    const g = new THREE.Group();
    turn(g, mats.steel(), [[bore, -0.037], [r, -0.037], [r, 0.037], [bore, 0.037]], 0, 0, 0, { seg: d.seg(48) });
    return yield* welding(d, g, WEAR);
  };
  const ringNode = d.fine ? yield* gear(RING, 0.478) : yield* plain(radii(RING).pitch, 0.478);
  const pinionNode = d.fine ? yield* gear(PINION, 0.03) : yield* plain(radii(PINION).pitch, 0.03);
  ringNode.position.y = SLEW.y;
  pinionNode.position.copy(pinionAt());
  body.add(ringNode, pinionNode);

  yield;
  /* Running gear: gearbox to split box, split box to the front drive axle, and on to the rear one. */
  const [za, zb] = TRUCK.driveZ;
  const roll = yield* runningParts(body, ground, d, TRUCK, [
    { from: v3(0, 0.88, 1.28), to: v3(0, 0.82, -0.38), axle: [] },
    { from: v3(0, 0.82, -0.88), to: v3(0, axleY + 0.045, za + 0.44), axle: [undefined, 0] },
    { from: v3(0, axleY + 0.02, za - 0.32), to: v3(0, axleY + 0.045, zb + 0.42), axle: [0, 1] },
  ]);

  yield;
  /* Outriggers. */
  const feet = copies(body, yield* jackFoot(p, d), 4);
  const cribs = copies(ground, yield* cribbing(d), 4);
  const beams: [THREE.Group, THREE.Group][] = [];
  for (const s of sides) {
    const both = yield* frontStages(s, p, d);
    for (const g of both) {
      g.rotation.y = (s * Math.PI) / 4;
      body.add(g);
    }
    beams.push(both);
  }
  const swingShut = legLug(0);
  const swingOpen = legLug(OUTRIGGERS.rear.swing);
  const reach = ([x, z]: readonly [number, number]) => Math.hypot(x - SWING.base[0], z - SWING.base[1]);
  const legs: THREE.Group[] = [];
  for (const s of sides) {
    const leg = yield* rearLeg(s, p, d);
    leg.position.set(s * LEG_X, 0, OUTRIGGERS.rear.pivot[1]);
    body.add(leg);
    legs.push(leg);
  }
  const slewing = ram(body, p.boom, d, { bore: 0.1, rod: 0.06, closed: reach(swingShut), open: reach(swingOpen), eye: 0.1, pin: 0.026, axis: v3(0, 1, 0) }, WEAR, 2);
  const m = new THREE.Matrix4();
  const [a, b] = [v3(), v3()];

  return {
    body,
    ground,
    set(o) {
      const O = OUTRIGGERS;
      const contact = O.footY - O.cribTop;
      const rise = Math.max(0, Math.min(...o.jacks.map((j) => Math.min(j, O.jackMax) - contact)));
      body.position.y = rise;
      if (driver) driver.visible = o.driver;
      // The axles are chained up to the frame, so the wheels leave the ground with it.
      roll({ ...o, ride: () => rise, hubs: [rise, rise, rise, rise] });

      // Ring and pinion: 104 teeth on 14.
      ringNode.rotation.y = o.slew;
      pinionNode.rotation.y = planetPhase(SLEW.ring, SLEW.pinion, SLEW.pinionAt - Math.PI / 2, o.slew);

      const spots: V3[] = [];
      sides.forEach((s, i) => {
        const e = o.front[i]!;
        const y = FRONT_Y(s);
        beams[i]![0].position.copy(frontAt(s, e / 2, y));
        beams[i]![1].position.copy(frontAt(s, e, y));
        spots[i] = frontAt(s, e, 0);
        const t = o.rear[i]!;
        // The leg lies along local -z, so its end swings out against the sense of the turn.
        legs[i]!.rotation.y = -s * t;
        spots[i + 2] = v3(s * (LEG_X + Math.sin(t) * O.rear.length), 0, O.rear.pivot[1] - Math.cos(t) * O.rear.length);
        const [lx, lz] = legLug(t);
        slewing.set(a.set(s * SWING.base[0], SWING.y, SWING.base[1]), b.set(s * lx, SWING.y, lz), i);
      });
      spots.forEach((q, i) => {
        const j = Math.min(o.jacks[i]!, contact + rise);
        feet(i, m.makeTranslation(q.x, O.footY - j, q.z));
        // Timbers are laid only under legs that are coming down.
        const laid = o.jacks[i]! > 0.01 ? 1 : 0;
        cribs(i, m.makeRotationY(i < 2 ? 0 : i === 2 ? 0.2 : -0.2).scale(a.setScalar(laid)).setPosition(q.x, laid - 1, q.z));
      });
      return { rise, feet: spots };
    },
  };
}
/** The slewing cylinder's lug on the left leg, swung out by `t`. */
function legLug(t: number): [number, number] {
  const [x, z] = SWING.lug;
  const [c, s] = [Math.cos(t), Math.sin(t)];
  // Swinging out carries -z towards +x.
  return [LEG_X + x * c - z * s, OUTRIGGERS.rear.pivot[1] + x * s + z * c];
}
