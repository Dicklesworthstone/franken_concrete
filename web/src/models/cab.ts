/**
 * The front half of a conventional day-cab truck: cab with its driver, hood, fenders, bumper, lamps and mirrors, and the
 * rods and shafts that link moving parts. No maker's name or badge.
 *
 * It keeps the published size of a 116 in day cab (Freightliner body builder's book: 2,970 mm bumper to back of cab,
 * 1,315 mm ahead of the steer axle, 3,030 mm to the roof), on 34 in frame rails.
 *
 * Metres. y is up, +z forward, +x to the driver's left. The steer axle stands at z = CAB.steerZ.
 */
import * as THREE from "three";
import { toCreasedNormals } from "three/examples/jsm/utils/BufferGeometryUtils.js";
import { bakeFree, bar, beam, box, cyl, lamp, mats, node, prism, sphere, tube, v3, type Lenses, type V3 } from "./kit";
import { makePerson, type Seated } from "./person";
import { badge, words } from "./lettering";
import { WEAR, WHEEL, chassis, panel, polished, sides, tape, turn, alu, bright } from "./running";

const TAU = Math.PI * 2;
const deg = Math.PI / 180;

export const CAB = {
  steerZ: 4.325,
  /** Bumper face and back of cab. */
  front: 5.64,
  back: 2.67,
  height: 3.03,
  steerX: 1.04,
  frameX: 0.432,
  frameTop: 1.0,
} as const;
const { steerZ: STEER_Z, frameX, frameTop } = CAB;
const { axleY } = WHEEL;

export const glazing = new THREE.MeshPhysicalMaterial({
  color: "#1d2a2a", metalness: 0, roughness: 0.03, transparent: true, opacity: 0.3, envMapIntensity: 3, side: THREE.DoubleSide, depthWrite: false,
});
const lampCover = new THREE.MeshPhysicalMaterial({
  color: "#ffffff", metalness: 0, roughness: 0.04, transparent: true, opacity: 0.13, envMapIntensity: 3, depthWrite: false,
});
const trim = new THREE.MeshStandardMaterial({ color: "#3a3b3d", roughness: 0.85 });
const dial = new THREE.MeshStandardMaterial({ color: "#0b1013", emissive: "#7fd0e0", emissiveIntensity: 0.35, roughness: 0.25 });

const SIGN = {
  ink: new THREE.MeshStandardMaterial({ color: "#1c2733", roughness: 0.4 }),
  white: new THREE.MeshStandardMaterial({ color: "#eceae3", roughness: 0.4 }),
  yellow: new THREE.MeshStandardMaterial({ color: "#f0ae14", roughness: 0.4 }),
  plate: new THREE.MeshStandardMaterial({ color: "#e9ebe8", roughness: 0.5 }),
  plateInk: new THREE.MeshStandardMaterial({ color: "#1c2f55", roughness: 0.5 }),
};

/* ---------- Cab ---------- */

// Half the plan of the cab, from the middle of the windshield round to the middle of the back wall, at any height.
const PLAN: [y: number, w: number, zf: number, sweep: number, rf: number, zb: number, rb: number][] = [
  [1.08, 1.0, 4.0, 0.2, 0.14, 2.69, 0.07],
  [1.35, 1.03, 4.01, 0.2, 0.14, 2.67, 0.08],
  [1.75, 1.04, 4.01, 0.2, 0.15, 2.67, 0.08],
  [2.02, 1.03, 4.0, 0.2, 0.15, 2.67, 0.09],
  [2.4, 0.985, 3.83, 0.2, 0.16, 2.685, 0.1],
  [2.78, 0.93, 3.64, 0.19, 0.17, 2.71, 0.12],
  [2.88, 0.895, 3.56, 0.18, 0.19, 2.735, 0.14],
  [2.955, 0.82, 3.44, 0.16, 0.21, 2.79, 0.17],
  [3.005, 0.66, 3.28, 0.12, 0.22, 2.88, 0.18],
  [3.03, 0.36, 3.12, 0.05, 0.14, 2.98, 0.06],
];
const SIDE = [0.045, 0.06, 0.3, 0.5, 0.7, 0.715, 0.86, 1];
/** Columns of the plan: windshield 0 to 10, A-pillar to 13, door 14 to 17, rear corner 20 to 24, back wall to 28. */
export function planPoint(k: number, y: number, out = 0): V3 {
  let i = 0;
  while (i < PLAN.length - 2 && PLAN[i + 1]![0] < y) i++;
  const [a, b] = [PLAN[i]!, PLAN[i + 1]!];
  const t = Math.min(1, Math.max(0, (y - a[0]) / (b[0] - a[0])));
  const [w, zf, sweep, rf, zb, rb] = [1, 2, 3, 4, 5, 6].map((c) => a[c]! + (b[c]! - a[c]!) * t) as [number, number, number, number, number, number];
  const n = Math.abs(k);
  const edge = w - rf;
  const start = zf - sweep * (edge / w) ** 2 - rf;
  let [x, z, nx, nz] = [0, 0, 0, 1];
  if (n <= 7) {
    x = (n / 7) * edge;
    z = zf - sweep * (x / w) ** 2;
  } else if (n <= 12) {
    const th = ((12 - n + 0) / 5) * (Math.PI / 2);
    x = edge + rf * Math.cos(th);
    z = start + rf * Math.sin(th);
    [nx, nz] = [Math.cos(th), Math.sin(th)];
  } else if (n <= 20) {
    x = w;
    z = start + (zb + rb - start) * SIDE[n - 13]!;
    [nx, nz] = [1, 0];
  } else if (n <= 24) {
    const th = ((n - 20) / 4) * (Math.PI / 2);
    x = w - rb + rb * Math.cos(th);
    z = zb + rb - rb * Math.sin(th);
    [nx, nz] = [Math.cos(th), -Math.sin(th)];
  } else {
    x = (w - rb) * (1 - (n - 24) / 4);
    z = zb;
    [nx, nz] = [0, -1];
  }
  const s = k < 0 ? -1 : 1;
  return v3(s * (x + nx * out), y, z + nz * out);
}
export const CAB_IN = v3(0, 2.1, 3.3);
/** A piece of the cab's skin between two columns of the plan and through the given heights. */
export function skin(parent: THREE.Object3D, mat: THREE.Material, k0: number, k1: number, ys: number[], t = 0.022, out = 0, step = 1) {
  const columns: number[] = [];
  for (let k = k0; k < k1; k += step) columns.push(k);
  columns.push(k1);
  return panel(parent, mat, ys.map((y) => columns.map((k) => planPoint(k, y, out))), t, CAB_IN, 40);
}

/** The flat middle of the roof. */
export function crown(g: THREE.Object3D, body: THREE.Material, step: number) {
  const ring: [number, number][] = [];
  for (let k = -28; k < 28; k += step) {
    const p = planPoint(k, 3.03);
    ring.push([p.x, p.z]);
  }
  prism(g, body, ring, 0.02, "xz", 3.0195, { bevel: 0 });
}
/** How the driver sits: hands on either side of the wheel, in the seat's own frame. */
export const DRIVING: Seated = { cushion: 0.425, hands: [v3(0.2, 0.62, 0.36), v3(-0.2, 0.62, 0.36)], feet: [v3(0.13, 0.04, 0.6), v3(-0.13, 0.06, 0.62)] };
/** The cab with its inside and its driver, in short steps. */
export function* cabParts(g: THREE.Object3D, glass: THREE.Object3D, body: THREE.Material, lens: Lenses): Generator<void> {
  const black = chassis;
  const chrome = mats.chrome();
  // Firewall, back wall and roof, then the pillars.
  skin(g, body, -13, 13, [1.3, 1.5, 1.75, 2.02]);
  for (const s of sides) {
    yield;
    const at = (a: number, b: number): [number, number] => (s > 0 ? [a, b] : [-b, -a]);
    skin(g, body, ...at(18, 28), [1.08, 1.2, 1.35, 1.75, 2.02, 2.1]);
    skin(g, body, ...at(10, 13), [2.02, 2.2, 2.4, 2.6, 2.78], 0.05);
    skin(g, body, ...at(18, 24), [2.1, 2.25, 2.4, 2.6, 2.78], 0.05);
    skin(g, body, ...at(24, 28), [2.62, 2.7, 2.78], 0.04);
    skin(g, body, ...at(13, 18), [2.735, 2.78], 0.05);
    skin(g, body, ...at(13, 18), [1.08, 1.12], 0.05);
    // Door: a black jamb behind the gap, the skin, and the framed window.
    skin(g, black, ...at(13, 18), [1.1, 1.35, 1.75, 2.02], 0.01, -0.022);
    skin(g, body, ...at(14, 17), [1.135, 1.2, 1.35, 1.75, 1.99], 0.02, 0.002);
    skin(g, black, ...at(14, 17), [1.99, 2.04], 0.03, 0.006);
    skin(g, black, ...at(13, 14), [2.02, 2.2, 2.4, 2.6, 2.74], 0.04, 0.001);
    skin(g, black, ...at(17, 18), [2.02, 2.2, 2.4, 2.6, 2.74], 0.04, 0.001);
    skin(g, black, ...at(14, 17), [2.7, 2.735], 0.03, 0.001);
    skin(glass, glazing, ...at(14, 17), [2.04, 2.2, 2.4, 2.6, 2.7], 0.005, -0.012);
    // Vent-window post, pressed swage line, handle and keyhole.
    const q = (k: number, y: number, o = 0) => planPoint(s * k, y, o);
    bar(g, black, q(15, 2.03, -0.004), q(15, 2.71, -0.004), 0.011, 6);
    box(g, chrome, 0.018, 0.035, 0.15, q(17, 1.9, 0.02).x, 1.9, q(17, 1.9).z + 0.13, { r: 0.008 });
    box(g, black, 0.01, 0.07, 0.18, q(17, 1.9, 0.004).x, 1.9, q(17, 1.9).z + 0.13, { r: 0.004 });
    yield;
    // Grab rails behind the door and on the A-pillar.
    const hz = q(18, 2).z - 0.06;
    tube(g, chrome, [v3(s * 1.035, 1.22, hz), v3(s * 1.1, 1.26, hz), v3(s * 1.1, 1.7, hz), v3(s * 1.09, 2.12, hz), v3(s * 1.02, 2.16, hz)], 0.0155, { radial: 12, seg: 30 });
    // Mirrors: a tall flat glass over a round convex one, on a looped arm.
    const m = v3(s * 1.36, 2.36, 3.78);
    tube(g, black, [q(13, 2.62, 0.01), v3(s * 1.2, 2.68, 3.72), m.clone().setY(2.62)], 0.016, { radial: 8 });
    tube(g, black, [q(13, 2.04, 0.01), v3(s * 1.22, 2.02, 3.72), m.clone().setY(1.98)], 0.016, { radial: 8 });
    bar(g, black, m.clone().setY(2.66), m.clone().setY(1.92), 0.014, 8);
    box(g, chrome, 0.2, 0.4, 0.075, m.x, 2.42, m.z + 0.02, { r: 0.03, seg: 3 });
    box(g, mats.glass(), 0.175, 0.37, 0.01, m.x, 2.42, m.z - 0.022, { r: 0.004 });
    box(g, chrome, 0.2, 0.17, 0.075, m.x, 2.07, m.z + 0.02, { r: 0.03, seg: 3 });
    turn(g, mats.glass(), [[0, -0.034], [0.03, -0.032], [0.06, -0.025], [0.077, -0.016]], m.x, 2.07, m.z, { axis: "z", seg: 24 });
  }
  yield;
  skin(g, body, -28, 28, [2.78, 2.83, 2.88, 2.92, 2.955, 2.98, 3.005, 3.02, 3.03], 0.02);
  crown(g, body, 1);
  skin(g, body, -13, 13, [2.72, 2.78], 0.04);
  skin(g, black, -11, 11, [2.02, 2.05], 0.03, 0.004);
  skin(glass, glazing, -10, 10, [2.05, 2.2, 2.4, 2.6, 2.72], 0.006, -0.006);
  for (const [a, b] of [[24, 28], [-28, -24]] as const) skin(glass, glazing, a, b, [2.1, 2.4, 2.62], 0.005, -0.012);
  // A black band round the glass, as the bonding shows.
  skin(g, black, -10, 10, [2.7, 2.722], 0.012, 0.001);
  yield;
  // Visor over the windshield, five clearance lamps, horns.
  const visor = [[2.775, 0.012], [2.755, 0.1], [2.71, 0.17], [2.695, 0.175]] as const;
  panel(g, body, visor.map(([y, o]) => Array.from({ length: 21 }, (_, i) => planPoint(i - 10, y, o))), 0.004, v3(0, 2.5, 3.4), 50);
  for (const x of [-0.72, -0.16, 0, 0.16, 0.72]) {
    const z = 3.5 - 0.17 * (x / 0.86) ** 2;
    box(g, black, 0.09, 0.02, 0.14, x, 2.905 - Math.abs(x) * 0.018, z - 0.02, { r: 0.008 });
    turn(g, lens.amber, [[0, -0.05], [0.026, -0.045], [0.026, 0.03], [0.018, 0.05], [0, 0.055]], x, 2.93 - Math.abs(x) * 0.018, z, { axis: "z", seg: 16 });
  }
  for (const x of [0.36, 0.5]) turn(g, chrome, [[0.012, -0.34], [0.014, -0.1], [0.022, 0.02], [0.045, 0.1], [0.062, 0.125], [0.058, 0.125], [0.02, 0.03]], x, 3.06, 3.16, { axis: "z", seg: 24 });
  // Wipers parked on the glass.
  for (const x of [-0.18, 0.62]) {
    const a = planPoint(x > 0 ? 5 : -1, 2.07, 0.02);
    const b = planPoint(x > 0 ? 1 : -6, 2.2, 0.018);
    bar(g, black, a, b, 0.007, 6);
    bar(g, black, b.clone().add(v3(0.26, 0.02, -0.012)), b.clone().add(v3(-0.26, 0.05, -0.03)), 0.008, 6);
  }

  yield;
  // Inside: floor, seats, dash, wheel, shifter and roof lining.
  box(g, trim, 1.9, 0.04, 1.02, 0, 1.3, 3.22, { r: 0 });
  skin(g, trim, -12, 12, [1.32, 1.6, 1.9, 2.0], 0.01, -0.05);
  skin(g, trim, -28, -18, [1.32, 1.6, 2.02], 0.01, -0.045);
  skin(g, trim, 18, 28, [1.32, 1.6, 2.02], 0.01, -0.045);
  for (const s of sides) {
    const seat = node(g, s * 0.5, 1.32, 3.0);
    box(seat, chassis, 0.34, 0.26, 0.36, 0, 0.13, 0.02, { r: 0.03 });
    box(seat, trim, 0.5, 0.13, 0.5, 0, 0.36, 0.05, { r: 0.05, seg: 3 });
    box(seat, trim, 0.48, 0.66, 0.12, 0, 0.72, -0.2, { r: 0.05, seg: 3, rx: -0.13 });
    box(seat, trim, 0.27, 0.19, 0.09, 0, 1.13, -0.25, { r: 0.04, seg: 3, rx: -0.13 });
    box(seat, trim, 0.07, 0.05, 0.3, -0.28, 0.6, 0.02, { r: 0.02, seg: 2 });
    // The driver sits on the left, hands on either side of the wheel.
    if (s < 0) continue;
    yield;
    makePerson(seat, DRIVING);
  }
  yield;
  prism(g, trim, [[3.78, 1.55], [3.62, 1.6], [3.52, 1.78], [3.55, 1.98], [3.66, 2.03], [3.86, 2.02]], 1.72, "zy", 0, { bevel: 0.02 });
  box(g, dial, 0.36, 0.1, 0.01, 0.5, 1.885, 3.517, { r: 0, rx: 0.12 });
  box(g, dial, 0.24, 0.13, 0.01, 0.04, 1.86, 3.515, { r: 0, rx: 0.12 });
  prism(g, trim, [[3.44, 1.965], [3.44, 1.985], [3.6, 2.02], [3.6, 1.97]], 0.46, "zy", 0.5, { bevel: 0.004 });
  const wheel = node(g, 0.5, 1.9, 3.38, { rx: -0.95 });
  wheel.add(new THREE.Mesh(new THREE.TorusGeometry(0.225, 0.015, 10, 40), chassis));
  for (const a of [Math.PI / 2, Math.PI * 1.17, Math.PI * 1.83]) bar(wheel, chassis, v3(0, 0, -0.03), v3(Math.cos(a) * 0.22, Math.sin(a) * 0.22, 0), 0.013, 6);
  cyl(wheel, chassis, 0.055, 0.04, 0, 0, -0.03, { axis: "z", seg: 20 });
  bar(g, chassis, v3(0.5, 1.88, 3.4), v3(0.5, 1.68, 3.62), 0.035, 12);
  bar(g, chassis, v3(0.14, 1.3, 3.3), v3(0.18, 1.78, 3.22), 0.013, 8);
  sphere(g, chassis, 0.034, 0.18, 1.8, 3.215);
}

/* ---------- Hood, fenders, grille and bumper ---------- */

/** Half-width, top and lower edge of the hood at stations along it. */
export const HOOD: [z: number, a: number, top: number, base: number][] = [
  [4.02, 0.82, 2.005, 1.2], [4.2, 0.808, 1.99, 1.2], [4.5, 0.782, 1.955, 1.2], [4.8, 0.75, 1.905, 1.18], [5.05, 0.718, 1.85, 1.12], [5.25, 0.688, 1.788, 1.02], [5.36, 0.668, 1.735, 0.94], [5.41, 0.652, 1.69, 0.9],
];
export function hoodRow([z, a, top, base]: [number, number, number, number], n = 12): V3[] {
  const half: V3[] = [];
  const drop = 0.3;
  for (let i = 0; i <= n; i++) {
    const th = (i / n) * (Math.PI / 2);
    // A superellipse: nearly flat on top, rounding into upright sides, with a shallow crease along each shoulder.
    const x = a * Math.sin(th) ** 0.62;
    const y = top - drop + drop * Math.cos(th) ** 0.62;
    // The back edge follows the sweep of the windshield.
    half.push(v3(x, y, z - (z < 4.03 ? 0.2 * (x / 1.03) ** 2 : 0)));
  }
  half.push(v3(a + 0.004, (top - drop + base) / 2, half.at(-1)!.z), v3(a, base, half.at(-1)!.z));
  return [...half.slice(1).reverse().map((p) => v3(-p.x, p.y, p.z)), ...half];
}

/** Hood, fenders, lamps, grille and bumper, in short steps. */
export function* noseParts(g: THREE.Object3D, glass: THREE.Object3D, body: THREE.Material, lens: Lenses): Generator<void> {
  const chrome = mats.chrome();
  const black = chassis;
  panel(g, body, HOOD.map((h) => hoodRow(h)), 0.012, v3(0, 1.2, 4.7), 40);
  // Raised spine down the middle of the hood, side vents and rubber latches.
  panel(g, body, HOOD.slice(1, 7).map(([z, , top], k) => [-0.11, -0.085, 0, 0.085, 0.11].map((x, i) => v3(x, top + (i % 4 && k % 5 ? 0.014 : -0.004), z))), 0.004, v3(0, 1, 4.7), 20);
  for (const s of sides) {
    box(g, black, 0.012, 0.2, 0.5, s * 0.788, 1.6, 4.36, { r: 0.004, ry: s * 0.09 });
    for (let i = 0; i < 6; i++) box(g, chrome, 0.012, 0.012, 0.47, s * 0.797, 1.522 + i * 0.031, 4.36, { r: 0.004, ry: s * 0.09, rz: s * 0.4 });
    box(g, mats.hose(), 0.02, 0.13, 0.035, s * 0.83, 1.35, 4.08, { r: 0.008 });
  }

  for (const s of sides) {
    yield;
    const arch = fender(g, body, s, 18);
    yield;
    // Wheel-arch flare in black rubber.
    const flare = arch.map(([z, y]) => v3(s * 1.205, y, z));
    tube(g, mats.hose(), flare, 0.014, { seg: 40, radial: 6 });
    // Headlamp: a deep chrome bezel with a projector and a turn lamp behind one lens.
    const pod = node(g, s * 0.945, 0.9, 5.46, { rx: -0.1, ry: s * 0.1 });
    const frame = (w: number, h: number, r: number): [number, number][] =>
      Array.from({ length: 24 }, (_, i) => {
        const [q, a] = [Math.floor(i / 6), ((Math.floor(i / 6) + (i % 6) / 5) * Math.PI) / 2];
        return [(q === 0 || q === 3 ? 1 : -1) * (w / 2 - r) + r * Math.cos(a), (q < 2 ? 1 : -1) * (h / 2 - r) + r * Math.sin(a)];
      });
    prism(pod, chrome, frame(0.42, 0.25, 0.045), 0.09, "xy", 0.005, { bevel: 0.008, holes: [frame(0.372, 0.202, 0.03)] });
    box(pod, black, 0.39, 0.22, 0.03, 0, 0, -0.002, { r: 0 });
    for (const x of [-0.085, 0.045]) {
      turn(pod, bright, [[0.08, 0.05], [0.074, 0.05], [0.066, 0.036], [0.05, 0.024], [0.028, 0.018]], -s * x, 0.004, 0, { axis: "z", seg: 30 });
      turn(pod, black, [[0.036, 0.016], [0.036, 0.04], [0.03, 0.042]], -s * x, 0.004, 0, { axis: "z", seg: 24 });
      turn(pod, lens.white, [[0.031, 0.04], [0.027, 0.047], [0.017, 0.052], [0, 0.054]], -s * x, 0.004, 0, { axis: "z", seg: 24 });
    }
    const cover = node(glass, s * 0.945, 0.9, 5.46, { rx: -0.1, ry: s * 0.1 });
    box(cover, lampCover, 0.38, 0.21, 0.006, 0, 0, 0.056, { r: 0.002 });
    box(pod, lens.amber, 0.045, 0.15, 0.02, s * 0.155, 0.004, 0.03, { r: 0.008 });
    // Small mirrors on the fenders.
    const f = v3(s * 1.0, 1.24, 4.95);
    tube(g, chrome, [f, f.clone().add(v3(s * 0.05, 0.16, 0.02)), f.clone().add(v3(s * 0.12, 0.27, 0.02))], 0.009, { radial: 8 });
    turn(g, chrome, [[0, -0.03], [0.088, -0.022], [0.096, -0.015], [0.09, 0.012], [0.072, 0.036], [0.042, 0.052], [0, 0.058]], f.x + s * 0.13, 1.54, 4.97, { axis: "z", seg: 24 });
  }

  yield;
  // Grille: a chrome shell that follows the hood's section, a stone screen and horizontal bars.
  const [z, a, top] = [5.41, 0.655, 1.695];
  const section = (inset: number): [number, number][] => {
    const row = hoodRow([z, a - inset, top - inset, 0.76 + inset]);
    return row.map((p) => [p.x, p.y]);
  };
  prism(g, chrome, section(-0.004), 0.07, "xy", z + 0.025, { bevel: 0.022, holes: [section(0.055)] });
  prism(g, black, section(0.05), 0.01, "xy", z - 0.05, { bevel: 0 });
  for (let i = 0; i < 13; i++) {
    const y = 0.84 + i * 0.062;
    const w = y > top - 0.3 ? (a - 0.05) * (1 - ((y - (top - 0.3)) / 0.27) ** 3.2) ** 0.31 : a - 0.055;
    box(g, chrome, 2 * w, 0.02, 0.04, 0, y, z + 0.02, { r: 0.007, rx: 0.35 });
  }
  for (const x of [-0.32, 0, 0.32]) box(g, chrome, 0.02, 0.8, 0.03, x, 1.21, z + 0.005, { r: 0.006 });

  yield;
  bumper(g, chrome, 41);
  for (const s of sides) {
    box(g, black, 0.13, 0.1, 0.03, s * 0.42, 0.53, 5.632, { r: 0.015 });
    tube(g, mats.steel(), [v3(s * 0.42 - 0.03, 0.53, 5.6), v3(s * 0.42 - 0.025, 0.53, 5.69), v3(s * 0.42 + 0.025, 0.53, 5.69), v3(s * 0.42 + 0.03, 0.53, 5.6)], 0.013, { radial: 8 });
    lamp(g, chrome, lens.white, s * 0.82, 0.54, 5.595, { w: 0.15, h: 0.12, d: 0.1, round: true, yaw: s * 0.14 });
    beam(g, chassis, v3(s * 0.42, 0.62, 5.3), v3(s * 0.42, 0.58, 5.6), 0.08, 0.16);
  }
}
/** What is written on a truck: its license plate, and the number its owner gave it. */
export interface Lettered {
  plate: string;
  unit?: string;
}
/** Strokes narrower than the grain of a coarse truck would vanish with its small parts. */
const sharp = (o: THREE.Object3D) => o.traverse((m) => void (m.userData.thin = true));
/** A license plate, 12 by 6 inches, that faces along `yaw`. */
export function plate(g: THREE.Object3D, text: string, x: number, y: number, z: number, yaw: number) {
  const n = node(g, x, y, z, { ry: yaw });
  box(n, SIGN.plate, 0.305, 0.152, 0.003, 0, 0, 0.0015, { r: 0 });
  for (const s of sides) cyl(n, bright, 0.005, 0.004, s * 0.089, 0.06, 0.004, { axis: "z", seg: 8 });
  // Its characters are half as wide as they are tall.
  const ink = words(n, SIGN.plateInk, text, 0.07, v3(0, -0.006, 0.003));
  ink.scale.x = 0.62;
  sharp(ink);
}
/** What the owner has painted on the truck: name and mark on both doors, and its number beside the hood's vents. */
export function livery(parent: THREE.Object3D, unit?: string) {
  const g = node(parent);
  for (const s of sides) {
    const at = (y: number) => v3(planPoint(s * 15.5, y).x + s * 0.004, y, 3.35);
    const ry = (s * Math.PI) / 2;
    badge(g, { slab: SIGN.ink, crack: SIGN.white, staple: SIGN.yellow }, 0.17, at(1.72), ry);
    words(g, SIGN.ink, "FRANKEN", 0.062, at(1.555), ry);
    words(g, SIGN.ink, "CONCRETE", 0.062, at(1.465), ry);
    if (unit) words(g, SIGN.ink, unit, 0.1, v3(s * 0.761, 1.5, 4.78), s * 1.455);
  }
  sharp(g);
}
/** The bumper: a rolled steel face, bowed in plan and wrapped round at the ends. */
export function bumper(g: THREE.Object3D, mat: THREE.Material, n: number) {
  const plan = (u: number): [number, number] => {
    const bowed = (x: number) => CAB.front - 0.2 * (x / 1.2) ** 3.2;
    const a = Math.abs(u);
    if (a <= 0.8) return [(u / 0.8) * 1.08, bowed((a / 0.8) * 1.08)];
    const t = (a - 0.8) / 0.2;
    const q = (p0: number, p1: number, p2: number) => p0 * (1 - t) ** 2 + 2 * p1 * t * (1 - t) + p2 * t * t;
    return [Math.sign(u) * q(1.08, 1.215, 1.215), q(bowed(1.08), bowed(1.08) - 0.055, bowed(1.08) - 0.3)];
  };
  const face: [number, number][] = n > 20 ? [[0.7, -0.07], [0.715, -0.02], [0.7, 0], [0.55, 0.006], [0.4, 0], [0.365, -0.03], [0.36, -0.08]] : [[0.715, -0.03], [0.69, 0], [0.4, 0], [0.36, -0.05]];
  const rows = face.map(([y, o]) => Array.from({ length: n }, (_, i) => {
    const u = -1 + (2 * i) / (n - 1);
    const [[x, z], [ax, az], [bx, bz]] = [plan(u), plan(Math.max(-1, u - 0.01)), plan(Math.min(1, u + 0.01))];
    const l = Math.hypot(bx - ax, bz - az);
    return v3(x - ((bz - az) / l) * o, y, z + ((bx - ax) / l) * o);
  }));
  panel(g, mat, rows, 0.006, v3(0, 0.54, 4.6), 60);
}
/** A front fender: one pressing, thick over the tyre and rounded into the lamp pod. Returns the edge of its arch as (z, y). */
export function fender(g: THREE.Object3D, body: THREE.Material, s: number, n: number): [number, number][] {
  const arch: [number, number][] = [];
  for (let i = 0; i <= n; i++) {
    const a = (10 + (i * 146) / n) * deg;
    arch.push([STEER_Z + Math.cos(a) * 0.615, axleY + Math.sin(a) * 0.615]);
  }
  const top = [[3.665, 0.86], [3.675, 1.05], [3.76, 1.19], [3.95, 1.285], [4.3, 1.325], [4.7, 1.295], [5.05, 1.215], [5.3, 1.11], [5.42, 0.99], [5.455, 0.86], [5.452, 0.765]];
  const over = new THREE.CatmullRomCurve3(top.map(([z, y]) => v3(0, y, z)), false, "centripetal").getPoints(2 * n - 2).map((p): [number, number] => [p.z, p.y]);
  const outline: [number, number][] = [...over, [5.42, 0.735], [5.16, 0.73], [5.08, 0.64], [4.95, 0.61], ...arch, [3.7, 0.765]];
  const geometry = new THREE.ExtrudeGeometry(new THREE.Shape(outline.map(([z, y]) => new THREE.Vector2(z, y))), {
    depth: 0.46, bevelEnabled: true, bevelThickness: 0.075, bevelSize: 0.05, bevelOffset: -0.05, bevelSegments: n > 9 ? 5 : 1,
  });
  // Outline (z, y) extruded to the side.
  geometry.applyMatrix4(new THREE.Matrix4().makeBasis(v3(0, 0, 1), v3(0, 1, 0), v3(s, 0, 0)).setPosition(s * 0.665, 0, 0));
  if (s > 0) flip(geometry);
  g.add(new THREE.Mesh(toCreasedNormals(geometry, 28 * deg), body));
  return arch;
}
/** Reverses the winding of a non-indexed geometry, which a mirroring matrix leaves inside out. */
export function flip(g: THREE.BufferGeometry) {
  for (const name of ["position", "normal", "uv"]) {
    const a = g.getAttribute(name);
    if (!a) continue;
    const n = a.itemSize;
    const v = a.array as Float32Array;
    for (let i = 0; i < a.count; i += 3)
      for (let c = 0; c < n; c++) {
        const [p, q] = [(i + 1) * n + c, (i + 2) * n + c];
        [v[p], v[q]] = [v[q]!, v[p]!];
      }
  }
}
/* ---------- Moving links ---------- */

/** A rod of any length between two moving points. */
export function rod(parent: THREE.Object3D, mat: THREE.Material, r: number) {
  const m = new THREE.Mesh(new THREE.CylinderGeometry(r, r, 1, 14).translate(0, 0.5, 0), mat);
  m.castShadow = true;
  parent.add(m);
  const d = v3();
  const up = v3(0, 1, 0);
  return (a: V3, b: V3) => {
    d.subVectors(b, a);
    m.scale.set(1, d.length(), 1);
    m.position.copy(a);
    m.quaternion.setFromUnitVectors(up, d.normalize());
  };
}
/** A drive shaft from `a` to `b` with a universal joint at each end. */
export function driveShaft(parent: THREE.Object3D, a: V3, b: V3) {
  const axis = b.clone().sub(a);
  const len = axis.length();
  axis.normalize();
  const line = new THREE.Group();
  line.position.copy(a);
  line.quaternion.setFromUnitVectors(v3(0, 0, -1), axis);
  parent.add(line);
  const metal = mats.steel();
  const yoke = (g: THREE.Object3D, z: number, dir: number, turned: boolean) => {
    const y = node(g, 0, 0, z, { rz: turned ? Math.PI / 2 : 0 });
    for (const s of sides) box(y, metal, 0.024, 0.06, 0.085, s * 0.052, 0, dir * 0.03, { r: 0.01, seg: 2 });
    cyl(y, metal, 0.062, 0.03, 0, 0, dir * 0.075, { axis: "z", seg: 24 });
  };
  const shaft = new THREE.Group();
  cyl(shaft, metal, 0.05, len - 0.24, 0, 0, -len / 2, { axis: "z", seg: 28 });
  cyl(shaft, metal, 0.057, 0.12, 0, 0, -0.22, { axis: "z", seg: 24 });
  for (const [z, dir] of [[0, -1], [-len, 1]] as const) {
    yoke(shaft, z, dir, false);
    for (const axis of ["x", "y"] as const) cyl(shaft, metal, 0.014, 0.115, 0, 0, z, { axis, seg: 14 });
  }
  const spin = bakeFree(shaft, WEAR);
  line.add(spin);
  // The yokes on the gearbox and the axle turn about the truck's own axis.
  const ends = [a, b].map((p, i) => {
    const e = new THREE.Group();
    yoke(e, 0, i ? -1 : 1, true);
    const baked = bakeFree(e, WEAR);
    baked.position.copy(p);
    parent.add(baked);
    return baked;
  });
  const cos = Math.abs(axis.z);
  return (turnBy: number) => {
    for (const e of ends) e.rotation.z = turnBy;
    // A joint at an angle runs its far side a little ahead and behind twice a turn.
    const n = Math.round(turnBy / Math.PI);
    spin.rotation.z = Math.atan(Math.tan(turnBy - n * Math.PI) * cos) + n * Math.PI;
  };
}
