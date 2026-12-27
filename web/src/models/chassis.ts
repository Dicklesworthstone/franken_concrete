/**
 * The truck under the pump and the mixer: a conventional chassis with a steer axle on leaf springs, a lifting axle on
 * trailing arms and a driven tandem on walking beams. The cab and hood come from cab.ts, the wheels from running.ts.
 *
 * The axles stand on the road and the frame rides above them, so each can move on its own.
 *
 * Metres. y is up, +z forward, +x to the driver's left.
 */
import * as THREE from "three";
import { bar, beam, box, cyl, mats, node, prism, tube, v3, type Lenses, type V3 } from "./kit";
import { CAB, CAB_IN, DRIVING, HOOD, bumper, cabParts, crown, fender, glazing, hoodRow, livery, noseParts, planPoint, plate, type Lettered } from "./cab";
import { makePerson } from "./person";
import { FULL, copies, weld, type Detail } from "./pump-parts";
import { WEAR, WHEEL, airSpring, alu, brakeChamber, bright, chassis, dualAxle, lightWheels, panel, polished, sides, steerWheel, turn } from "./running";

const TAU = Math.PI * 2;
const deg = Math.PI / 180;
const { axleY } = WHEEL;

export interface Layout {
  /** Back of the cab, and the axles from the front. The second one lifts. */
  cabZ: number;
  steerZ: number;
  pusherZ: number;
  driveZ: readonly [number, number];
  steerX: number;
  driveX: number;
  pusherLift: number;
  axleRatio: number;
  frameTop: number;
  frameX: number;
  frameEnd: number;
}

/** The cab, hood and bumper, in short steps. `parts` takes the painted parts and `panes` the glass. */
export function* cabinParts(parts: THREE.Object3D, panes: THREE.Object3D, body: THREE.Material, d: Detail, lens: Lenses, cabZ: number, says?: Lettered): Generator<void> {
  const dz = cabZ - CAB.back;
  const g = node(parts, 0, 0, dz);
  if (says && (d.fine || d.round)) {
    livery(g, says.unit);
    plate(g, says.plate, 0, 0.53, 5.65, 0);
  }
  if (d.fine) {
    const p = node(panes, 0, 0, dz);
    yield* cabParts(g, p, body, lens);
    yield;
    yield* noseParts(g, p, body, lens);
    return;
  }
  // The same outlines, a tenth of the points.
  const chrome = mats.chrome();
  const pane = d.round ? glazing : mats.glass();
  const windows = d.round ? node(panes, 0, 0, dz) : g;
  const coarse = (mat: THREE.Material, ks: number[], ys: number[], to: THREE.Object3D = g, out = 0) => panel(to, mat, ys.map((y) => ks.map((k) => planPoint(k, y, out))), 0.02, CAB_IN, 40);
  coarse(body, [-13, -10, -7, 0, 7, 10, 13], [1.3, 2.02]);
  coarse(pane, [-10, -8, -5, 0, 5, 8, 10], [2.02, 2.4, 2.74], windows);
  for (const s of sides) {
    const at = (ks: number[]) => (s > 0 ? ks : ks.map((k) => -k).reverse());
    coarse(body, at([13, 20, 22, 24, 28]), [1.08, 1.35, 2.02]);
    coarse(body, at([10, 13]), [2.02, 2.4, 2.78]);
    coarse(pane, at([13, 17]), [2.02, 2.4, 2.74], windows);
    coarse(body, at([17, 20, 22, 24, 28]), [2.02, 2.4, 2.78]);
    fender(g, body, s, 7);
    for (const [h, y] of [[0.4, 2.42], [0.17, 2.07]] as const) box(g, chrome, 0.2, h, 0.075, s * 1.36, y, 3.8, { r: 0 });
    for (const [x, y] of [[0.88, 2.64], [1, 2]] as const) box(g, chassis, 1.37 - x, 0.026, 0.026, s * (1.37 + x) / 2, y, 3.75, { r: 0 });
    box(g, chassis, 0.022, 0.72, 0.022, s * 1.36, 2.29, 3.78, { r: 0 });
    box(g, chrome, 0.4, 0.24, 0.1, s * 0.945, 0.9, 5.42, { r: 0 });
    box(g, lens.white, 0.26, 0.12, 0.02, s * 0.94, 0.9, 5.475, { r: 0 });
  }
  coarse(body, [-28, -24, -22, -20, -13, -10, -7, 0, 7, 10, 13, 20, 22, 24, 28], [2.74, 2.88, 2.955, 3.005, 3.03]);
  crown(g, body, 4);
  panel(g, body, [HOOD[0]!, HOOD[2]!, HOOD[4]!, HOOD[7]!].map((h) => hoodRow(h, 5)), 0.012, v3(0, 1.2, 4.7), 40);
  // The grille keeps the round shoulders of the hood behind it.
  const shell = (inset: number) => hoodRow([5.41, 0.655 - inset, 1.695 - inset, 0.76 + inset], 7).map((q): [number, number] => [q.x, q.y]);
  prism(g, chrome, shell(-0.004), 0.07, "xy", 5.435, { bevel: 0 });
  prism(g, chassis, shell(0.05), 0.01, "xy", 5.472, { bevel: 0 });
  for (let i = 0; i < 7; i++) {
    const y = 0.85 + i * 0.12;
    const over = Math.max(0, (y - 1.395) / 0.27);
    box(g, chrome, 2 * 0.6 * (1 - over ** 3.2) ** 0.31, 0.034, 0.03, 0, y, 5.486, { r: 0, rx: 0.5 });
  }
  bumper(g, chrome, 11);
  if (d.round) yield* insideOf(g, coarse);
}
/** What shows through the coarse cab's glass, all in the frame's own black: lining, dash, wheel, two seats and whoever drives. */
function* insideOf(g: THREE.Object3D, coarse: (mat: THREE.Material, ks: number[], ys: number[], to: THREE.Object3D, out: number) => unknown): Generator<void> {
  coarse(chassis, [-12, -7, 0, 7, 12], [1.32, 2], g, -0.05);
  for (const ks of [[18, 20, 22, 24, 28], [-28, -24, -22, -20, -18]]) coarse(chassis, ks, [1.32, 2.02, 2.76], g, -0.035);
  prism(g, chassis, [[3.78, 1.55], [3.52, 1.78], [3.55, 1.98], [3.86, 2.02]], 1.72, "zy", 0, { bevel: 0 });
  const wheel = node(g, 0.5, 1.9, 3.38, { rx: -0.95 });
  wheel.add(new THREE.Mesh(new THREE.TorusGeometry(0.225, 0.016, 4, 16), chassis));
  box(wheel, chassis, 0.44, 0.05, 0.02, 0, 0, -0.02, { r: 0 });
  yield;
  for (const s of sides) {
    const seat = node(g, s * 0.5, 1.32, 3);
    box(seat, chassis, 0.5, 0.42, 0.5, 0, 0.21, 0.05, { r: 0 });
    box(seat, chassis, 0.48, 0.66, 0.12, 0, 0.72, -0.2, { r: 0, rx: -0.13 });
    box(seat, chassis, 0.27, 0.19, 0.09, 0, 1.13, -0.25, { r: 0, rx: -0.13 });
    if (s > 0) makePerson(seat, { ...DRIVING, far: true });
  }
}

/** A channel rail along z from `z0` to `z1`, open side in. */
export function channel(g: THREE.Object3D, mat: THREE.Material, s: number, x: number, top: number, h: number, w: number, z0: number, z1: number, t = 0.009) {
  const mid = (z0 + z1) / 2;
  box(g, mat, t, h, z1 - z0, s * (x - t / 2), top - h / 2, mid, { r: 0 });
  for (const y of [top - t / 2, top - h + t / 2]) box(g, mat, w, t, z1 - z0, s * (x - w / 2), y, mid, { r: 0 });
}
/** Side rails from the bumper back, their bolts, and shallow cross-members where shafts pass under: place, bottom and top. */
export function rails(g: THREE.Object3D, d: Detail, at: Layout, across: readonly (readonly [z: number, y0: number, y1: number])[]) {
  const { frameX: fx, frameTop: top, frameEnd } = at;
  for (const s of sides) {
    channel(g, chassis, s, fx, top, 0.27, 0.089, frameEnd, 3.73);
    if (d.fine) for (let z = frameEnd + 0.15; z < 1.1; z += 0.3) for (const y of [top - 0.2, top - 0.07]) cyl(g, mats.steel(), 0.012, 0.014, s * (fx + 0.006), y, z, { axis: "x", seg: 6 });
  }
  for (const [z, y0, y1] of across) {
    box(g, chassis, 2 * fx - 0.02, y1 - y0, 0.01, 0, (y0 + y1) / 2, z, { r: 0 });
    if (d.fine) for (const y of [y0, y1]) box(g, chassis, 2 * fx - 0.02, 0.01, 0.07, 0, y, z + 0.03, { r: 0 });
  }
}
/** What the frame has for its axles: spring hangers and shock absorbers, air springs, and the saddles of the tandem. */
export function hangers(g: THREE.Object3D, d: Detail, at: Layout) {
  const { steerZ: zs, pusherZ: zp } = at;
  const zt = (at.driveZ[0] + at.driveZ[1]) / 2;
  for (const s of sides) {
    const x = s * 0.415;
    if (d.fine) {
      prism(g, chassis, [[zs + 0.86, 0.98], [zs + 0.62, 0.98], [zs + 0.68, 0.7], [zs + 0.8, 0.7]], 0.1, "zy", x, { bevel: 0.006 });
      prism(g, chassis, [[zs - 0.62, 0.98], [zs - 0.9, 0.98], [zs - 0.82, 0.84], [zs - 0.72, 0.84]], 0.1, "zy", x, { bevel: 0.006 });
      bar(g, mats.black(), v3(s * 0.52, 0.74, zs + 0.16), v3(s * 0.5, 0.98, zs + 0.2), 0.032, 14);
      airSpring(g, s * 0.42, 0.53, 0.73, zp - 0.22, 0.11);
    }
    prism(g, chassis, [[zp + 0.72, 0.76], [zp + 0.5, 0.76], [zp + 0.55, 0.5], [zp + 0.67, 0.5]], 0.09, "zy", s * 0.42, { bevel: 0.006 });
    prism(g, chassis, [[zt - 0.24, 0.75], [zt + 0.24, 0.75], [zt + 0.12, 0.46], [zt - 0.12, 0.46]], 0.13, "zy", s * 0.44, { bevel: 0.01 });
    if (!d.fine) continue;
    for (const k of [-0.16, 0.16]) box(g, mats.hose(), 0.15, 0.1, 0.13, s * 0.44, 0.7, zt + k, { r: 0.02, seg: 2 });
    cyl(g, mats.steel(), 0.055, 0.2, s * 0.44, 0.46, zt, { axis: "x", seg: 20 });
  }
}
/** Engine, gearbox and radiator under the hood, the steps under the doors, air tanks, exhaust and air cleaner behind the cab. */
export function engine(g: THREE.Object3D, d: Detail, at: Layout, body: THREE.Material) {
  const zs = at.steerZ;
  const chrome = mats.chrome();
  box(g, chassis, 0.5, 0.62, 1.2, 0, 1.22, zs + 0.1, { r: 0.05 });
  box(g, chassis, 0.4, 0.22, 1.1, 0, 0.82, zs + 0.1, { r: 0.06 });
  box(g, mats.black(), 1.05, 0.95, 0.12, 0, 1.24, 3.63, { r: 0.02 });
  turn(g, mats.steel(), [[0, -0.86], [0.07, -0.85], [0.075, -0.72], [0.16, -0.66], [0.17, -0.2], [0.27, -0.02], [0.27, 0.04]], 0, 0.9, zs - 0.56, { axis: "z", seg: d.seg(32) });
  for (const s of sides) {
    const [sa, sb] = [1.36, 2.03];
    box(g, s > 0 ? mats.black() : polished, 0.4, 0.58, sb - sa, s * 0.82, 0.74, (sa + sb) / 2, { r: 0.02 });
    for (const [h, reach] of [[0.44, 1.17], [0.79, 1.13]] as const) {
      box(g, alu, 0.2, 0.03, sb - sa, s * (reach - 0.09), h, (sa + sb) / 2, { r: 0 });
      if (d.fine) for (let i = 0; i < 9; i++) box(g, chrome, 0.17, 0.008, 0.016, s * (reach - 0.09), h + 0.017, sa + 0.07 + i * 0.066, { r: 0 });
    }
    if (d.fine) for (const z of [sa, sb]) prism(g, alu, [[s * 0.98, 0.42], [s * 1.17, 0.42], [s * 1.17, 0.5], [s * 1.13, 0.83], [s * 0.98, 0.83]], 0.012, "xy", z, { bevel: 0 });
    box(g, body, 0.03, 0.12, 0.72, s * 0.99, 1.04, 1.7, { r: 0.008 });
  }
  if (d.fine) for (const z of [1.25, 0.95]) turn(g, mats.black(), [[0, -0.33], [0.09, -0.31], [0.12, -0.27], [0.12, 0.27], [0.09, 0.31], [0, 0.33]], 0, 0.6, z, { axis: "x", seg: 24 });

  const ex = v3(-0.9, 0, 0.88);
  tube(g, chrome, [v3(-0.8, 0.72, 1.3), v3(-0.88, 0.76, 1.0), v3(ex.x, 0.92, ex.z), v3(ex.x, 1.3, ex.z)], 0.055, { seg: d.seg(26), radial: d.seg(18) });
  turn(g, chrome, [[0.056, 1.2], [0.11, 1.27], [0.115, 1.31], [0.115, 2.3], [0.11, 2.34], [0.056, 2.4], [0.056, 2.86]], ex.x, 0, ex.z, { seg: d.seg(32) });
  tube(g, chrome, [v3(ex.x, 2.82, ex.z), v3(ex.x, 2.95, ex.z), v3(ex.x - 0.02, 3.03, ex.z + 0.01), v3(ex.x - 0.1, 3.09, ex.z + 0.02)], 0.057, { seg: d.seg(18), radial: d.seg(20) });
  if (d.fine) {
    tube(g, mats.black(), [v3(ex.x - 0.085, 3.081, ex.z + 0.018), v3(ex.x - 0.103, 3.094, ex.z + 0.02)], 0.05, { seg: 2, radial: 18 });
    for (let i = 0; i < 9; i++) for (let k = 0; k < 9; k++) {
      const t = (k * TAU) / 9 + (i % 2 ? 0.35 : 0);
      box(g, mats.black(), 0.004, 0.055, 0.02, ex.x + Math.cos(t) * 0.1145, 1.42 + i * 0.1, ex.z + Math.sin(t) * 0.1145, { r: 0, ry: -t });
    }
    for (const yy of [1.5, 2.2]) beam(g, chrome, v3(ex.x, yy, ex.z + 0.1), v3(ex.x, yy, 1.12), 0.05, 0.03);
  }
  turn(g, mats.black(), [[0, 1.42], [0.13, 1.44], [0.15, 1.48], [0.15, 1.95], [0.16, 1.96], [0.16, 2.0], [0.15, 2.01], [0.15, 2.12], [0.1, 2.18], [0.09, 2.36], [0.17, 2.4], [0.18, 2.5], [0.1, 2.56], [0, 2.57]], 0.88, 0, 0.88, { seg: d.seg(32) });
  tube(g, mats.black(), [v3(0.88, 1.6, 0.95), v3(0.84, 1.62, 1.1), v3(0.8, 1.6, 1.3)], 0.07, { seg: 10, radial: d.seg(16) });
}
/** A round polished tank on the left of the frame, from `a` forward to `b`, strapped to two brackets. */
export function fuelTank(g: THREE.Object3D, d: Detail, a: number, b: number) {
  const strap = mats.chrome();
  const [x, y, r] = [0.86, 0.72, 0.3];
  turn(g, polished, [[0, a], [r - 0.09, a + 0.006], [r - 0.02, a + 0.03], [r, a + 0.08], [r, b - 0.08], [r - 0.02, b - 0.03], [r - 0.09, b - 0.006], [0, b]], x, y, 0, { axis: "z", seg: d.seg(44), wear: { mud: 0.35, dust: 0.4 } });
  for (const z of [a + 0.28, b - 0.28]) {
    if (d.fine) turn(g, strap, [[r, z - 0.026], [r + 0.006, z - 0.024], [r + 0.006, z + 0.024], [r, z + 0.026]], x, y, 0, { axis: "z", seg: 44 });
    prism(g, chassis, [[0.44, 0.98], [0.44, 0.44], [0.58, 0.41], [0.55, 0.72], [0.62, 0.94]], 0.06, "xy", z, { bevel: 0.004 });
  }
  cyl(g, strap, 0.05, 0.05, x + 0.1, y + r - 0.005, b - 0.35, { seg: d.seg(24), rz: -0.35 });
}
/** A moulded fender over a wheel, from angle `a0` round to `a1`, in degrees from the front. */
export function arch(g: THREE.Object3D, d: Detail, s: number, z: number, inner: number, a0: number, a1: number) {
  const n = d.fine ? 14 : 5;
  const rows = [inner, inner + 0.03, 1.17, 1.2].map((px, k) => Array.from({ length: n + 1 }, (_, i) => {
    const t = (a0 + ((a1 - a0) * i) / n) * deg;
    const rr = k % 3 ? 0.62 : 0.595;
    return v3(s * px, axleY + Math.sin(t) * rr, z + Math.cos(t) * rr);
  }));
  panel(g, mats.hose(), rows, 0.006, v3(s * 0.95, axleY, z), 40);
}
/** An aluminium toolbox with a hinged door, a paddle latch and a rubbed treadplate front facing `s`. */
export function toolbox(g: THREE.Object3D, d: Detail, x0: number, x1: number, y0: number, y1: number, z0: number, z1: number, s: number) {
  box(g, alu, Math.abs(x1 - x0), y1 - y0, z1 - z0, (x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2, { r: 0.012 });
  if (!d.fine) return;
  const out = s > 0 ? Math.max(x0, x1) : Math.min(x0, x1);
  box(g, alu, 0.014, y1 - y0 - 0.05, z1 - z0 - 0.05, out + s * 0.006, (y0 + y1) / 2, (z0 + z1) / 2, { r: 0 });
  const [w, h] = [z1 - z0 - 0.12, y1 - y0 - 0.12];
  const [cols, rowsN] = [Math.round(w / 0.055), Math.round(h / 0.055)];
  for (let i = 0; i < cols; i++) for (let k = 0; k < rowsN; k++) box(g, alu, 0.003, 0.005, 0.026, out + s * 0.014, y0 + 0.06 + ((k + 0.5) * h) / rowsN, z0 + 0.06 + ((i + 0.5) * w) / cols, { r: 0, rx: (i + k) % 2 ? 0.8 : -0.8 });
  box(g, chassis, 0.012, 0.09, 0.09, out + s * 0.016, y1 - 0.12, (z0 + z1) / 2, { r: 0 });
  box(g, bright, 0.012, 0.03, 0.06, out + s * 0.022, y1 - 0.12, (z0 + z1) / 2, { r: 0 });
  cyl(g, bright, 0.008, z1 - z0 - 0.06, out + s * 0.01, y0 + 0.022, (z0 + z1) / 2, { axis: "z", seg: 8 });
}
/** The raised lugs of a treadplate, in alternating directions. */
export function treads(g: THREE.Object3D, x0: number, x1: number, y: number, z0: number, z1: number) {
  const pitch = 0.105;
  const [w, l] = [Math.abs(x1 - x0), z1 - z0];
  const [nx, nz] = [Math.floor(w / pitch), Math.floor(l / pitch)];
  const pos: number[] = [];
  for (let i = 0; i < nx; i++) for (let k = 0; k < nz; k++) {
    const [cx, cz] = [Math.min(x0, x1) + (i + 0.5) * (w / nx), z0 + (k + 0.5) * (l / nz)];
    const a = (i + k) % 2 ? 0.785 : -0.785;
    const [u, v] = [[Math.cos(a) * 0.03, Math.sin(a) * 0.03], [-Math.sin(a) * 0.006, Math.cos(a) * 0.006]] as const;
    const c = (p: number, q: number, h: number) => [cx + u[0]! * p + v[0]! * q, y + h, cz + u[1]! * p + v[1]! * q];
    // A flat lozenge: a ridge between two points.
    const [A, B, C, D, E] = [c(-1, 0, 0), c(0, -1, 0), c(1, 0, 0), c(0, 1, 0), c(0, 0, 0.004)];
    for (const [s, t] of [[A, B], [B, C], [C, D], [D, A]] as const) pos.push(...t!, ...s!, ...E!);
  }
  const geo = new THREE.BufferGeometry();
  geo.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  geo.computeVertexNormals();
  g.add(new THREE.Mesh(geo, bright));
}

/* ---------- Running gear ---------- */

export interface RunPose {
  /** Mean steer angle, radians, positive to the left. */
  steer: number;
  /** Metres rolled forward. */
  distance: number;
  /** Turns of the first shaft beyond what the wheels ask of it, radians: it drives something else as well. */
  pto: number;
  /** Lifting axle: 0 on the road, 1 up. */
  pusher: number;
  /** How far the frame stands above its place at rest, over a point of the road. */
  ride: (x: number, z: number) => number;
  /** How far each axle stands above its place at rest, from the front. */
  hubs: readonly [number, number, number, number];
}
export interface Shaft {
  from: V3;
  to: V3;
  axle: readonly [number?, number?];
}
/** Where the trailing arms of the lifting axle hang from the frame, and their length. */
const HINGE_Y = 0.51;
const ARM = 0.61;
/** Height of the spring's seat on the steer axle, and how far its ends stand above it. */
const SEAT = 0.53;
const ARCH = 0.185;

/**
 * Wheels, axles, springs and shafts. `body` moves with the frame and `ground` stays on the road. Each shaft runs from a
 * point to a point; `axle` says which drive axle its ends sit on, if any. Built in short steps.
 */
export function* runningParts(body: THREE.Group, ground: THREE.Group, d: Detail, at: Layout, shafts: Shaft[]): Generator<void, (o: RunPose) => void> {
  const singles = copies(ground, weld(d, d.fine ? steerWheel(d === FULL ? 32 : 20) : lightWheels(), WEAR), 4);
  yield;
  const pair = d.fine ? dualAxle(at.driveX, true, d === FULL ? 24 : 15) : lightWheels(at.driveX);
  yield;
  if (d.fine) unseenGone(pair, at.driveX);
  yield;
  const duals = copies(ground, weld(d, pair, WEAR), 2);
  yield;
  const spot = new THREE.Object3D();
  /** Puts a wheel at a place, steered by `swing` and rolled by `roll`. The right ones face the other way. */
  const wheel = (put: (i: number, m: THREE.Matrix4) => void, i: number, x: number, y: number, z: number, swing: number, roll: number) => {
    spot.position.set(x, y, z);
    spot.rotation.set((x < 0 ? -1 : 1) * roll, swing + (x < 0 ? Math.PI : 0), 0, "YXZ");
    spot.updateMatrix();
    put(i, spot.matrix);
  };

  // Steer axle: a dropped I-beam, clamped to its springs by U-bolts.
  const front = new THREE.Group();
  ground.add(front);
  {
    const g = new THREE.Group();
    const drop: [number, number][] = [[-0.9, 0.57], [-0.8, 0.56], [-0.62, 0.46], [-0.5, 0.435], [0.5, 0.435], [0.62, 0.46], [0.8, 0.56], [0.9, 0.57]];
    for (const [t, w, dy] of [[0.024, 0.1, 0.045], [0.07, 0.022, 0], [0.024, 0.1, -0.045]] as const)
      prism(g, chassis, [...drop.map(([x, y]): [number, number] => [x, y + dy + t / 2]), ...[...drop].reverse().map(([x, y]): [number, number] => [x, y + dy - t / 2])], w, "xy", at.steerZ, { bevel: 0 });
    if (d.fine) for (const s of sides) {
      const x = s * 0.415;
      box(g, chassis, 0.11, 0.06, 0.16, x, 0.58, at.steerZ, { r: 0.01 });
      for (const dz of [-0.055, 0.055]) for (const dx of [-0.052, 0.052]) cyl(g, mats.steel(), 0.009, 0.24, x + dx, 0.5, at.steerZ + dz, { seg: 8 });
      // The rod of the shock absorber, which slides into its tube on the frame.
      bar(g, mats.chrome(), v3(s * 0.54, 0.48, at.steerZ + 0.1), v3(s * 0.515, 0.86, at.steerZ + 0.175), 0.012, 8);
    }
    front.add(weld(d, g, WEAR));
  }
  const leaf = new THREE.Group();
  for (let i = 0; i < (d.fine ? 2 : 1); i++) {
    const len = 0.74 - i * 0.05;
    const line = Array.from({ length: 13 }, (_, k): [number, number] => [(-1 + k / 6) * len, 0.545 - SEAT - i * 0.026 + 0.17 * (-1 + k / 6) ** 2]);
    prism(leaf, chassis, [...line.map(([z, y]): [number, number] => [z, y + 0.009]), ...[...line].reverse().map(([z, y]): [number, number] => [z, y - 0.009])], 0.089, "zy", 0, { bevel: 0 });
  }
  const leaves = copies(ground, weld(d, leaf, WEAR), 2);

  yield;
  // Lifting axle: a dropped beam on trailing arms that swing on their hangers.
  const zp = at.pusherZ;
  const lift = node(body, 0, HINGE_Y, zp + ARM);
  {
    const g = new THREE.Group();
    g.position.set(0, -HINGE_Y, -zp - ARM);
    const line: [number, number][] = [[-0.9, axleY], [-0.72, axleY - 0.02], [-0.56, 0.33], [0.56, 0.33], [0.72, axleY - 0.02], [0.9, axleY]];
    prism(g, chassis, [...line.map(([x, y]): [number, number] => [x, y + 0.055]), ...[...line].reverse().map(([x, y]): [number, number] => [x, y - 0.055])], 0.11, "xy", zp, { bevel: 0.008 });
    for (const s of sides) {
      prism(g, chassis, [[zp + ARM, 0.54], [zp + 0.1, 0.42], [zp - 0.3, 0.42], [zp - 0.3, 0.37], [zp + 0.1, 0.35], [zp + ARM, 0.48]], 0.07, "zy", s * 0.42, { bevel: 0.004 });
      arch(g, d, s, zp, 0.88, 24, 156);
      bar(g, chassis, v3(s * 0.6, 0.45, zp), v3(s * 0.9, axleY + 0.6, zp), 0.016, d.seg(8));
      if (!d.fine) continue;
      // Foot of the air spring, which slides up inside the bellows on the frame.
      cyl(g, mats.hose(), 0.07, 0.14, s * 0.42, 0.49, zp - 0.22, { seg: 20 });
      brakeChamber(g, s * 0.62, axleY + 0.02, zp - 0.2);
    }
    const holder = new THREE.Group();
    holder.add(g);
    lift.add(weld(d, holder, WEAR, new THREE.Matrix4().makeTranslation(0, HINGE_Y, zp + ARM)));
  }

  yield;
  // Drive axles in their housings.
  const housing = new THREE.Group();
  {
    turn(housing, chassis, [[0.075, -0.78], [0.075, -0.3], [0.1, -0.24], [0.2, -0.1], [0.215, 0], [0.2, 0.1], [0.1, 0.24], [0.075, 0.3], [0.075, 0.78]], 0, axleY, 0, { axis: "x", seg: d.seg(32) });
    turn(housing, chassis, [[0, -0.23], [0.1, -0.225], [0.17, -0.15], [0.18, 0]], 0, axleY, 0, { axis: "z", seg: d.seg(32) });
    turn(housing, mats.steel(), [[0.18, 0], [0.18, 0.1], [0.15, 0.14], [0.1, 0.2], [0.085, 0.33], [0, 0.34]], 0, axleY + 0.045, 0, { axis: "z", seg: d.seg(32) });
    for (const s of sides) {
      if (d.fine) {
        brakeChamber(housing, s * 0.3, axleY + 0.17, -0.18);
        bar(housing, mats.steel(), v3(s * 0.28, axleY + 0.05, -0.12), v3(s * 0.62, axleY + 0.05, -0.12), 0.018, 10);
      }
      prism(housing, chassis, [[-0.07, 0.3], [0.07, 0.3], [0.09, axleY], [-0.09, axleY]], 0.14, "zy", s * 0.44, { bevel: 0.006 });
    }
  }
  const housings = copies(ground, weld(d, housing, WEAR), 2);
  yield;
  // Walking beams: each axle's bump is halved at the saddle.
  const [za, zb] = at.driveZ;
  const zt = (za + zb) / 2;
  const beams = new THREE.Group();
  ground.add(beams);
  {
    const g = new THREE.Group();
    const [a, b] = [za - zt, zb - zt];
    for (const s of sides) prism(g, chassis, [[a + 0.1, 0.36], [a - 0.25, 0.44], [0, 0.52], [b + 0.25, 0.44], [b - 0.1, 0.36], [b - 0.1, 0.27], [b + 0.3, 0.32], [0, 0.38], [a - 0.3, 0.32], [a + 0.1, 0.27]], 0.09, "zy", s * 0.44, { bevel: 0.008 });
    beams.add(weld(d, g, WEAR));
    beams.position.z = zt;
  }
  const lines = driveline(body, d, shafts.map(({ from, to }) => [from, to]));

  let lifted = 0;
  const m = new THREE.Matrix4();
  const drops = shafts.map(() => [0, 0] as [number, number]);
  return (o: RunPose) => {
    const roll = o.distance / WHEEL.r;
    const [left, right] = ackermann(o.steer, at.steerZ - zt);
    const [h0, h1, h2, h3] = o.hubs;
    front.position.y = h0;
    // The lifting axle follows the road when it is down and hangs from the frame when it is up.
    const frame = o.ride(0, zp);
    const rise = THREE.MathUtils.lerp(h1 - frame, at.pusherLift, o.pusher);
    lift.rotation.x = Math.asin(rise / ARM);
    // A lifted wheel stands still.
    if (o.pusher < 0.02) lifted = roll;
    sides.forEach((s, i) => {
      wheel(singles, i, s * at.steerX, axleY + h0, at.steerZ, i ? right : left, roll);
      wheel(singles, i + 2, s, axleY + frame + rise, zp, 0, lifted);
      wheel(duals, i, 0, axleY + [h2, h3][i]!, at.driveZ[i]!, 0, roll);
      housings(i, m.makeTranslation(0, [h2, h3][i]!, at.driveZ[i]!));
      // The spring bends as the frame comes down on the axle.
      const gap = o.ride(s * 0.415, at.steerZ) - h0;
      leaves(i, m.makeScale(1, Math.max(0.2, (ARCH + gap) / ARCH), 1).setPosition(s * 0.415, SEAT + h0, at.steerZ));
    });
    beams.position.y = (h2 + h3) / 2;
    beams.rotation.x = -Math.atan((h2 - h3) / (za - zb));
    const shaft = roll * at.axleRatio;
    shafts.forEach(({ axle }, i) => axle.forEach((k, end) => (drops[i]![end] = k === undefined ? 0 : [h2, h3][k]! - o.ride(0, at.driveZ[k]!))));
    lines(shafts.map((_, i) => -shaft - (i ? 0 : o.pto)), drops);
  };
}
/** Steer angles of the left and right wheels whose axes meet on the line of the tandem's middle, `base` metres behind. */
function ackermann(steer: number, base: number): [number, number] {
  const half = 0.9;
  const k = Math.tan(steer) / base;
  return [Math.atan((base * k) / (1 - half * k)), Math.atan((base * k) / (1 + half * k))];
}
/** Shafts with a cross joint at each end, between yokes that turn about the truck's own axis. The result turns each one and raises its ends. */
function driveline(parent: THREE.Object3D, d: Detail, spans: [V3, V3][]) {
  const steel = mats.steel();
  const fork = (g: THREE.Object3D, z: number, dir: number, quarter: boolean) => {
    const y = node(g, 0, 0, z, { rz: quarter ? Math.PI / 2 : 0 });
    for (const s of sides) box(y, steel, 0.024, 0.06, 0.085, s * 0.052, 0, dir * 0.03, { r: 0 });
    cyl(y, steel, 0.062, 0.03, 0, 0, dir * 0.075, { axis: "z", seg: d.seg(18) });
  };
  const end = new THREE.Group();
  fork(end, 0, 1, true);
  const ends = copies(parent, weld(d, end, WEAR), spans.length * 2);
  const lines = spans.map(([a, b]) => {
    const len = a.distanceTo(b);
    const g = new THREE.Group();
    cyl(g, steel, 0.05, len - 0.24, 0, 0, -len / 2, { axis: "z", seg: d.seg(20) });
    cyl(g, steel, 0.057, 0.12, 0, 0, -0.22, { axis: "z", seg: d.seg(20) });
    for (const [z, dir] of [[0, -1], [-len, 1]] as const) {
      fork(g, z, dir, false);
      if (d.fine) for (const axis of ["x", "y"] as const) cyl(g, steel, 0.014, 0.115, 0, 0, z, { axis, seg: 10 });
    }
    const line = new THREE.Group();
    parent.add(line);
    const spin = weld(d, g, WEAR);
    line.add(spin);
    return { line, spin };
  });
  const m = new THREE.Matrix4();
  const back = new THREE.Matrix4().makeRotationY(Math.PI);
  const [a, b, axis, ahead] = [v3(), v3(), v3(), v3(0, 0, -1)];
  return (turns: number[], raised: [number, number][]) => lines.forEach(({ line, spin }, i) => {
    const t = turns[i]!;
    a.copy(spans[i]![0]).y += raised[i]![0];
    b.copy(spans[i]![1]).y += raised[i]![1];
    line.position.copy(a);
    line.quaternion.setFromUnitVectors(ahead, axis.subVectors(b, a).normalize());
    const cos = Math.abs(axis.z);
    ends(2 * i, m.makeRotationZ(t).setPosition(a));
    ends(2 * i + 1, m.makeRotationZ(t).multiply(back).setPosition(b));
    // A cross joint at an angle runs its far side a little ahead and behind twice a turn.
    const n = Math.round(t / Math.PI);
    spin.rotation.z = Math.atan(Math.tan(t - n * Math.PI) * cos) + n * Math.PI;
  });
}
/** Drops what lies between a pair of duals, below the shoulders of their tyres, where no light gets in. */
function unseenGone(duals: THREE.Group, driveX: number) {
  duals.traverse((m) => {
    if (!(m instanceof THREE.Mesh)) return;
    const g = m.geometry as THREE.BufferGeometry;
    const [at, all] = [g.getAttribute("position").array, g.getIndex()!.array];
    const far = new Float32Array(at.length / 3);
    for (let i = 0; i < far.length; i++) far[i] = Math.sqrt(at[3 * i + 1]! ** 2 + at[3 * i + 2]! ** 2);
    const keep = new Uint32Array(all.length);
    let n = 0;
    for (let i = 0; i < all.length; i += 3) {
      const [p, q, s] = [all[i]!, all[i + 1]!, all[i + 2]!];
      const a = (Math.abs(at[3 * p]!) + Math.abs(at[3 * q]!) + Math.abs(at[3 * s]!)) / 3 - driveX;
      const r = (far[p]! + far[q]! + far[s]!) / 3;
      if (Math.abs(a) < WHEEL.offset && r < 0.47 && (r > 0.29 || a < -0.012)) continue;
      keep[n++] = p;
      keep[n++] = q;
      keep[n++] = s;
    }
    g.setIndex(new THREE.BufferAttribute(keep.slice(0, n), 1));
  });
  // The dark of the inner wheel, seen through the hand holes.
  for (const s of sides) cyl(duals, mats.black(), 0.25, 0.004, s * (driveX - 0.03), 0, 0, { axis: "x", seg: 20 });
}
