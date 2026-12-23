/**
 * The stone side of the batch plant: the overhead bin with its four compartments, the clamshell gates that let the
 * aggregates down, the scale they fall into, and the turnhead that steers what the feed belt brings.
 *
 * Every gate is a real linkage. An air cylinder swings one jaw by its lever, and a crossed link carries the motion to
 * the other, so that the two open together.
 *
 * Metres and radians. y is up.
 */
import * as THREE from "three";
import { PRESSURE_20, outline, planetPhase, radii, type GearSpec } from "./gears";
import { node, v3, type V3 } from "./kit";
import { bar, box, cyl, plate, rail, tube, turn } from "./plant-draw";
import { motor } from "./plant-belt";
import { COAT, PLAIN, TAU, aim, angle, basePlate, bolt, boltRing, channel, gratingDeck, gusset, member, sheet, stain, strap, tubing, twoFlights, wide, stainInSteps } from "./plant-kit";
import { BINS, DRIVE, PLANT } from "./plant-size";
import { fill, pour, type Vessel } from "./plant-stone";
import { loadCell } from "./plant-vessels";

const UP = v3(0, 1, 0);
const { gate: GATE } = PLANT;
const START = Math.PI / 2 - GATE.open / 2;
const PULL = (42 * Math.PI) / 180;

/** Length of the crossed link when the first jaw has swung `p` and the second `q`. */
const linkLength = (p: number, q: number) => Math.hypot(2 * GATE.pin + GATE.link * (Math.cos(START + p) - Math.cos(START + q)), GATE.link * (Math.sin(START + p) + Math.sin(START + q)));
/** How far the second jaw has swung when the first has swung `a`: whatever keeps the crossed link its own length. */
export function follow(a: number): number {
  const length = linkLength(0, 0);
  let b = a;
  for (let i = 0; i < 12; i++) {
    const slope = (linkLength(a, b + 1e-4) - linkLength(a, b - 1e-4)) / 2e-4;
    if (Math.abs(slope) < 1e-6) break;
    b -= Math.max(-0.05, Math.min(0.05, (linkLength(a, b) - length) / slope));
  }
  return b;
}
/** Length of the gate's air cylinder between its pins when the jaw has swung `a`. */
const gateCylinder = (a: number) => Math.hypot(GATE.anchor[0] - GATE.pin - GATE.lever * Math.cos(PULL + a), GATE.anchor[1] - GATE.lever * Math.sin(PULL + a));

/**
 * A clamshell gate under an opening, its pins along z at the group's origin. `half` is half its width along z, `side` the
 * end its linkage is on. The cylinder lies towards +x.
 */
export function clamshell(still: THREE.Object3D, live: THREE.Object3D, moving: THREE.Object3D[], at: V3, ry: number, half: number, side: 1 | -1, fine: boolean) {
  const { r, pin, half: opening, link, lever } = GATE;
  const g = node(still, at.x, at.y, at.z, { ry });
  const m = node(live, at.x, at.y, at.z, { ry });
  // Throat: four plates, the two at the ends carrying the pins.
  for (const s of [1, -1]) {
    box(g, COAT.vessel, 0.01, 0.42, 2 * half, s * opening, -0.03, 0, { r: 0 });
    box(g, COAT.vessel, 2 * opening + 0.02, 0.42, 0.01, 0, -0.03, s * half, { r: 0 });
    if (fine) {
      box(g, COAT.frame, 0.44, 0.09, 0.012, 0, 0, s * (half + 0.01), { r: 0 });
      for (const e of [1, -1]) cyl(g, COAT.dark, 0.034, 0.03, e * pin, 0, s * (half + 0.03), { axis: "z", seg: 16 });
    }
  }
  const jaw = (s: 1 | -1) => {
    const j = node(m, s * pin, 0, 0);
    // Angles are from straight down, outward for this jaw. Shut, the two edges meet in the middle.
    const [a0, a1] = [-Math.asin(pin / r), 0.46];
    const n = fine ? 7 : 2;
    const on = (a: number, rr: number) => [s * Math.sin(a) * rr, -Math.cos(a) * rr] as const;
    for (let i = 0; i < n; i++) {
      const [a, b] = [a0 + ((a1 - a0) * i) / n, a0 + ((a1 - a0) * (i + 1)) / n];
      const [p, q] = [on(a, r), on(b, r)];
      const w = half + 0.028;
      plate(j, COAT.worn, [v3(p[0], p[1], -w), v3(q[0], q[1], -w), v3(q[0], q[1], w), v3(p[0], p[1], w)], 0.01, { out: v3(Math.sin((a + b) / 2) * s, -Math.cos((a + b) / 2), 0) });
    }
    for (const e of [1, -1]) {
      const z = e * (half + 0.035);
      const pts = [v3(-0.035 * s, 0.035, z), v3(0.05 * s, 0.035, z), ...Array.from({ length: 5 }, (_, i) => on(a1 - ((a1 - a0) * i) / 4, r)).map(([x, y]) => v3(x, y, z))];
      plate(j, COAT.vessel, pts, 0.008, { out: v3(0, 0, e) });
      cyl(j, PLAIN.chrome, 0.017, 0.05, 0, 0, e * (half + 0.05), { axis: "z", seg: 14 });
    }
    // A stiffener along the back of the shell.
    const [bx, by] = on(0.16, r + 0.024);
    box(j, COAT.vessel, 0.05, 0.03, 2 * half, bx, by, 0, { rz: s * 0.16, r: 0 });
    moving.push(j);
    return j;
  };
  const [right, left] = [jaw(1), jaw(-1)];
  const z = side * (half + 0.062);
  const arm = (j: THREE.Object3D, a: number, len: number, dz: number) => {
    strap(j, COAT.frame, v3(0, 0, z + side * dz), v3(Math.cos(a) * (len + 0.02), Math.sin(a) * (len + 0.02), z + side * dz), 0.055, 0.012, v3(0, 0, 1));
    cyl(j, PLAIN.chrome, 0.012, 0.06, Math.cos(a) * len, Math.sin(a) * len, z + side * (dz + 0.014), { axis: "z", seg: 12 });
    cyl(j, COAT.frame, 0.032, 0.02, 0, 0, z + side * dz, { axis: "z", seg: 14 });
  };
  arm(right, START, link, 0);
  arm(right, PULL, lever, 0.016);
  arm(left, -START, link, 0);
  const tie = node(m);
  strap(tie, COAT.frame, v3(0, -0.02, 0), v3(0, linkLength(0, 0) + 0.02, 0), 0.036, 0.01, v3(0, 0, 1));
  moving.push(tie);
  const anchor = v3(GATE.anchor[0], GATE.anchor[1], z + side * 0.046);
  // The bracket the cylinder hangs from.
  box(g, COAT.frame, 0.09, 0.012, 0.16, anchor.x + 0.01, anchor.y + 0.07, anchor.z - side * 0.03, { r: 0 });
  for (const s of [1, -1]) box(g, COAT.frame, 0.05, 0.1, 0.008, anchor.x, anchor.y + 0.025, anchor.z + s * 0.026, { r: 0 });
  strap(g, COAT.frame, v3(anchor.x + 0.01, anchor.y + 0.08, anchor.z - side * 0.03), v3(opening + 0.02, 0.1, side * half), 0.07, 0.01, UP);
  const barrel = node(m);
  const shut = gateCylinder(0);
  const body = shut - 0.13;
  cyl(barrel, PLAIN.alu, 0.036, body - 0.08, 0, body / 2 + 0.02, 0, { seg: fine ? 18 : 8 });
  for (const y of [0.055, body - 0.02]) box(barrel, COAT.dark, 0.088, 0.034, 0.088, 0, y, 0, { r: 0.006 });
  if (fine) for (const [x, y] of [[1, 1], [1, -1], [-1, 1], [-1, -1]] as const) cyl(barrel, COAT.steel, 0.005, body - 0.05, x * 0.034, body / 2 + 0.02, y * 0.034, { seg: 6 });
  box(barrel, COAT.dark, 0.034, 0.06, 0.028, 0, 0.012, 0, { r: 0.006 });
  // Its solenoid valve and air lines ride on it.
  if (fine) {
    box(barrel, PLAIN.ink, 0.04, 0.09, 0.034, 0.066, body / 2, 0, { r: 0.004 });
    tube(barrel, PLAIN.hose, [v3(0.066, body / 2 + 0.04, 0), v3(0.075, body - 0.03, 0), v3(0.046, body - 0.02, 0)], 0.0045, { radial: 5 });
    tube(barrel, PLAIN.hose, [v3(0.066, body / 2 - 0.04, 0), v3(0.075, 0.07, 0), v3(0.046, 0.055, 0)], 0.0045, { radial: 5 });
  }
  const rod = node(m);
  cyl(rod, PLAIN.chrome, 0.011, shut - 0.06, 0, (shut - 0.06) / 2 + 0.035, 0, { seg: 12 });
  box(rod, COAT.steel, 0.034, 0.06, 0.036, 0, 0.018, 0, { r: 0.004 });
  moving.push(barrel, rod);
  const [p, q] = [v3(), v3()];
  return (open: number) => {
    const a = Math.min(1, Math.max(0, open)) * GATE.open;
    const b = follow(a);
    right.rotation.z = a;
    left.rotation.z = -b;
    p.set(pin + link * Math.cos(START + a), link * Math.sin(START + a), z + side * 0.028);
    q.set(-pin + link * Math.cos(START + b), -link * Math.sin(START + b), z + side * 0.028);
    aim(tie, p, q);
    p.set(pin + lever * Math.cos(PULL + a), lever * Math.sin(PULL + a), anchor.z);
    aim(barrel, anchor, p);
    aim(rod, p, anchor);
  };
}

type Rect = [x0: number, x1: number, z0: number, z1: number];
/** A flat-sided hopper section: four plates between an upper and a lower rectangle, painted outside and worn inside. */
function funnel(g: THREE.Object3D, top: Rect, y1: number, low: Rect, y0: number, ribs = 0) {
  const c = (b: Rect, y: number) => [v3(b[0], y, b[2]), v3(b[1], y, b[2]), v3(b[1], y, b[3]), v3(b[0], y, b[3])];
  const [T, L] = [c(top, y1), c(low, y0)];
  const mid = v3((top[0] + top[1] + low[0] + low[1]) / 4, (y0 + y1) / 2, (top[2] + top[3] + low[2] + low[3]) / 4);
  for (let i = 0; i < 4; i++) {
    const j = (i + 1) % 4;
    const quad = [T[i]!, T[j]!, L[j]!, L[i]!];
    const out = quad.reduce((s, p) => s.add(p), v3()).divideScalar(4).sub(mid);
    const n = v3().crossVectors(quad[1]!.clone().sub(quad[0]!), quad[3]!.clone().sub(quad[0]!)).normalize();
    if (n.dot(out) < 0) n.negate();
    sheet(g, COAT.vessel, COAT.worn, quad, n);
    for (let k = 1; k <= ribs; k++) {
      const t = k / (ribs + 1);
      // One leg lies up the slope, where the plate is wider, so that its ends stay on the plate.
      const [a, b] = [T[i]!.clone().lerp(L[i]!, t).addScaledVector(n, 0.003), T[j]!.clone().lerp(L[j]!, t).addScaledVector(n, 0.003)];
      const up = v3().crossVectors(n, b.clone().sub(a)).y > 0 ? 1 : -1;
      member(g, COAT.vessel, angle(0.064, up, 1, 0.007), a, b, n);
    }
  }
}
/** Half-sizes and middle of the inside of such a hopper at a height. */
const inside = (top: Rect, knee: number, low: Rect, bottom: number) => (y: number) => {
  const t = Math.min(1, Math.max(0, (y - bottom) / (knee - bottom)));
  const e = top.map((v, i) => low[i]! + (v - low[i]!) * t) as Rect;
  return { hx: (e[1] - e[0]) / 2 - 0.006, hz: (e[3] - e[2]) / 2 - 0.006, x: (e[0] + e[1]) / 2, z: (e[2] + e[3]) / 2 };
};

/** The overhead bin with everything that hangs from it. */
export function* overheadBin(still: THREE.Object3D, live: THREE.Object3D, moving: THREE.Object3D[], o: { fine: boolean }) {
  const { x, hx, hz, gate, knee, top, gateX, gateZ, pin } = PLANT.bin;
  const { fine } = o;
  const g = node(still, x, 0, 0);
  const l = node(live, x, 0, 0);
  const H = GATE.half;

  yield;
  /* Walls: plate with channels round them, a long wall and a cross wall inside. */
  const wall = (a: V3, b: V3, out: V3) => {
    const quad = [a.clone().setY(top), b.clone().setY(top), b.clone().setY(knee), a.clone().setY(knee)];
    sheet(g, COAT.vessel, COAT.worn, quad, out);
    const n = 4;
    for (let i = 0; i <= n; i++) {
      const y = knee + 0.05 + ((top - knee - 0.1) * i) / n;
      const edge = i === n || i === 0;
      const at = (p: V3) => p.clone().setY(y).addScaledVector(out, 0.004);
      member(g, COAT.vessel, edge ? channel(0.127, 0.05, -1) : angle(0.076, 1, 1, 0.007), at(a), at(b), edge ? UP : out);
    }
  };
  wall(v3(-hx, 0, hz), v3(hx, 0, hz), v3(0, 0, 1));
  wall(v3(hx, 0, -hz), v3(-hx, 0, -hz), v3(0, 0, -1));
  wall(v3(hx, 0, hz), v3(hx, 0, -hz), v3(1, 0, 0));
  wall(v3(-hx, 0, -hz), v3(-hx, 0, hz), v3(-1, 0, 0));
  // The two dividers stop at the hoppers' knee and stand a little proud of the walls, their edges bright with wear.
  const tall = top + 0.1 - knee;
  box(g, COAT.worn, 2 * hx, tall, 0.012, 0, knee + tall / 2, 0, { r: 0 });
  box(g, COAT.worn, 0.012, tall, 2 * hz, 0, knee + tall / 2, 0, { r: 0 });
  box(g, COAT.worn, 2 * hx, 0.03, 0.05, 0, top + 0.11, 0, { r: 0.004 });
  box(g, COAT.worn, 0.05, 0.03, 2 * hz, 0, top + 0.11, 0, { r: 0.004 });

  const pours: ((open: number, drawn: number) => void)[] = [];
  const gates: ((open: number) => void)[] = [];
  const fills: ((level: number, crater?: number) => void)[] = [];
  for (const { kind, sx, sz } of BINS) {
    yield;
    const rect = (x0: number, x1: number, z0: number, z1: number): Rect => [Math.min(sx * x0, sx * x1), Math.max(sx * x0, sx * x1), Math.min(sz * z0, sz * z1), Math.max(sz * z0, sz * z1)];
    const [upper, lower] = [rect(0, hx, 0, hz), rect(gateX - H, gateX + H, gateZ - H, gateZ + H)];
    funnel(g, upper, knee, lower, gate, fine ? 3 : 0);
    gates.push(clamshell(g, l, moving, v3(sx * gateX, pin, sz * gateZ), sx > 0 ? 0 : Math.PI, H, (sx * sz) as 1 | -1, fine));
    pours.push(pour(l, kind, v3(sx * gateX, pin - 0.16, sz * gateZ), [0.19, 0.19], 1.3, 1.55, fine ? 26 : 3));
    const v: Vessel = { at: inside(upper, knee, lower, gate), low: gate + 0.5, high: top - 0.12, pour: [sx * 1.55, sz * 1.0], draw: [sx * gateX, sz * gateZ] };
    fills.push(fill(l, kind, v, fine ? 18 : 6, !fine));
  }

  yield;
  /* Columns, beams and bracing. */
  const W = wide(0.254, 0.203);
  const feet = [-hx + 0.05, 0, hx - 0.05];
  const cz = hz + 0.13;
  for (const s of [1, -1])
    for (const fx of feet) {
      member(g, COAT.frame, W, v3(fx, 0.185, s * cz), v3(fx, knee + 0.12, s * cz), v3(0, 0, 1));
      basePlate(g, COAT.frame, fx, s * cz, 0.3);
      if (fine) {
        for (const d of [1, -1]) if (Math.abs(fx + d * 0.5) < hx) gusset(g, COAT.frame, v3(fx + d * 0.1, knee - 0.17, s * cz), v3(d, 0, 0), v3(0, -1, 0), 0.38);
        box(g, COAT.vessel, 0.2, top - knee, 0.012, fx, (top + knee) / 2, s * (hz + 0.07), { r: 0 });
      }
    }
  const L = angle(0.09, 1, 1, 0.009);
  for (const s of [1, -1]) {
    member(g, COAT.frame, wide(0.3, 0.203), v3(-hx - 0.1, knee - 0.02, s * cz), v3(hx + 0.1, knee - 0.02, s * cz));
    member(g, COAT.frame, wide(0.203, 0.165), v3(feet[0]!, 4.0, s * cz), v3(feet[2]!, 4.0, s * cz));
    for (let i = 0; i < 2; i++) {
      const [a, b] = [feet[i]! + 0.1, feet[i + 1]! - 0.1];
      member(g, COAT.frame, L, v3(a, 4.25, s * (cz + 0.02)), v3(b, knee - 0.3, s * (cz + 0.02)), v3(0, 0, s));
      member(g, COAT.frame, L, v3(b, 4.25, s * (cz + 0.02)), v3(a, knee - 0.3, s * (cz + 0.02)), v3(0, 0, s));
      if (fine) for (const [ax, dir] of [[a, 1], [b, -1]] as const) gusset(g, COAT.frame, v3(ax, 4.1, s * (cz + 0.02)), v3(dir, 0, 0), UP, 0.34);
    }
  }
  for (const e of [feet[0]!, feet[2]!]) {
    member(g, COAT.frame, wide(0.3, 0.203), v3(e, knee - 0.02, -cz), v3(e, knee - 0.02, cz));
    // The belt runs through the bay below, so the ends are braced above it only.
    member(g, COAT.frame, L, v3(e, 5.2, -cz + 0.1), v3(e, knee - 0.3, cz - 0.1), v3(1, 0, 0));
    member(g, COAT.frame, L, v3(e, 5.2, cz - 0.1), v3(e, knee - 0.3, -cz + 0.1), v3(1, 0, 0));
    member(g, COAT.frame, wide(0.203, 0.165), v3(e, 5.05, -cz), v3(e, 5.05, cz));
  }

  yield;
  /* Access: two flights up to a deck across the bin beside the turnhead. */
  const deck = top + 0.16;
  twoFlights(g, -hx + 0.95, hz + 0.62, 5.0, deck, 0, 0.55, fine);
  for (const z of [0.72, -0.72]) member(g, COAT.frame, wide(0.203, 0.133), v3(-hx - 0.05, top + 0.03, z), v3(hx + 0.05, top + 0.03, z));
  gratingDeck(g, COAT.galv, 1.0, 1.7, v3(-hx + 1.4, deck, 1.6), 0, fine);
  gratingDeck(g, COAT.galv, 1.5, 0.62, v3(-1.85, deck, 0.42), 0, fine);
  rail(g, COAT.safety, [v3(-hx + 1.9, deck, 2.4), v3(-hx + 1.9, deck, 0.76), v3(-1.12, deck, 0.76)], { h: 1.067, r: 0.021, posts: 1.4, toe: fine ? COAT.safety : undefined });
  rail(g, COAT.safety, [v3(-hx + 0.92, deck, 2.1), v3(-hx + 0.92, deck, 0.1), v3(-1.12, deck, 0.1)], { h: 1.067, r: 0.021, posts: 1.4 });

  if (fine) {
    yield* stainInSteps();
    yield;
    let k = 60;
    for (let i = 0; i < 13; i++) stain(g, i % 3 === 1 ? "cement" : "rust", v3(-2.9 + i * 0.48, top - 0.12 - (i % 4) * 0.52, hz + 0.004), v3(0, 0, 1), 0.2 + (i % 3) * 0.12, 0.55 + (i % 5) * 0.18, k++);
    for (let i = 0; i < 8; i++) stain(g, i % 3 === 1 ? "cement" : "rust", v3(hx + 0.004, top - 0.12 - (i % 3) * 0.52, -1.8 + i * 0.5), v3(1, 0, 0), 0.2 + (i % 3) * 0.1, 0.6 + (i % 4) * 0.2, k++);
    // A vibrator on the sand hopper, where it hangs up.
    const vib = node(g, -2.0, 6.55, 1.52, { rx: 0.45 });
    box(vib, COAT.steel, 0.3, 0.16, 0.02, 0, 0, 0, { r: 0.004 });
    cyl(vib, COAT.motor, 0.075, 0.28, 0, 0, 0.09, { axis: "x", seg: 18 });
    // Air main to the gates.
    bar(g, COAT.galv, v3(-hx, 4.16, cz + 0.13), v3(hx, 4.16, cz + 0.13), 0.021, 8);
    for (const sx of [1, -1]) tube(g, PLAIN.hose, [v3(sx * 1.7, 4.16, cz + 0.13), v3(sx * 1.72, 4.5, cz), v3(sx * 1.7, 5.0, 1.4), v3(sx * 1.6, 5.3, 0.85)], 0.009, { radial: 6 });
  }
  return { gates, pours, fills };
}

/** The aggregate scale under the bin: a hopper on four load cells and the gate that feeds the belt. */
export function aggregateScale(still: THREE.Object3D, live: THREE.Object3D, moving: THREE.Object3D[], o: { fine: boolean }) {
  const { hx, hz, top, knee, outlet, ox, oz, pin } = PLANT.scale;
  const g = node(still, PLANT.bin.x, 0, 0);
  const l = node(live, PLANT.bin.x, 0, 0);
  const { fine } = o;
  const [wide0, narrow]: [Rect, Rect] = [[-hx, hx, -hz, hz], [-ox, ox, -oz, oz]];
  funnel(g, wide0, top, wide0, knee, 1);
  funnel(g, wide0, knee, narrow, outlet, fine ? 2 : 0);
  for (const s of [1, -1]) {
    member(g, COAT.vessel, angle(0.09, 1, 1, 0.009), v3(-hx, top - 0.002, s * hz), v3(hx, top - 0.002, s * hz), v3(0, 0, s));
    member(g, COAT.vessel, angle(0.09, 1, 1, 0.009), v3(s * hx, top - 0.002, -hz), v3(s * hx, top - 0.002, hz), v3(s, 0, 0));
  }
  // Two beams between the bin's columns carry the cells.
  const beamTop = 3.62;
  const cz = PLANT.bin.hz + 0.13;
  for (const s of [1, -1]) {
    const bx = s * (hx + 0.24);
    member(g, COAT.frame, wide(0.254, 0.146), v3(bx, beamTop - 0.127, -cz), v3(bx, beamTop - 0.127, cz));
    for (const e of [1, -1]) {
      const z = e * (hz - 0.32);
      loadCell(g, v3(bx - s * 0.06, beamTop + 0.115, z), s > 0 ? 0 : Math.PI, fine);
      box(g, COAT.frame, 0.3, 0.016, 0.22, s * (hx + 0.13), beamTop + 0.125, z, { r: 0 });
      for (const d of [-0.08, 0.08]) gusset(g, COAT.frame, v3(s * hx, beamTop + 0.133, z + d), v3(s, 0, 0), UP, 0.26, 0.012, 0);
      strap(g, COAT.frame, v3(bx, 3.4, e * cz), v3(bx, 4.0, e * cz), 0.2, 0.012, v3(0, 0, 1));
    }
  }
  const gate = clamshell(g, l, moving, v3(0, pin, 0), -Math.PI / 2, ox, 1, fine);
  const vessel: Vessel = { at: inside(wide0, knee, narrow, outlet), low: outlet + 0.3, high: top - 0.32, pour: [0.35, 0.2], draw: [0, 0] };
  const level = fill(l, "stone", vessel, fine ? 18 : 6, !fine);
  if (fine) for (let i = 0; i < 6; i++) stain(g, i % 2 ? "cement" : "rust", v3(-1.5 + i * 0.6, top - 0.02, hz + 0.004), v3(0, 0, 1), 0.2 + (i % 3) * 0.12, 0.5, 90 + i);
  const stream = pour(l, "stone", v3(0, pin - 0.17, 0), [0.34, 0.2], 1.4, 0.62, fine ? 20 : 6);
  return { gate, level, stream };
}

const RING: GearSpec = { teeth: DRIVE.turnhead.ring, module: DRIVE.turnhead.module, pressure: PRESSURE_20, backlash: 0.0006 };
const PINION: GearSpec = { teeth: DRIVE.turnhead.pinion, module: DRIVE.turnhead.module, pressure: PRESSURE_20, backlash: 0.0006 };
/** A flame-cut gear lying flat, its axis along y. */
function flatGear(spec: GearSpec, face: number, bore: number) {
  const shape = new THREE.Shape(outline(spec, 3));
  shape.holes.push(new THREE.Path().absarc(0, 0, bore, 0, TAU, true));
  return new THREE.ExtrudeGeometry(shape, { depth: face, bevelEnabled: false, curveSegments: 24 }).translate(0, 0, -face / 2).rotateX(-Math.PI / 2);
}
/** The turn that points the spout at compartment `i`. */
export const aimOf = (i: number) => Math.atan2(-BINS[i]!.sz * 1.0, BINS[i]!.sx * 1.55);

/** The turnhead: a fixed inlet cone, a spout that turns on a ring gear, and the pinion that drives it. */
export function* turnhead(still: THREE.Object3D, live: THREE.Object3D, moving: THREE.Object3D[], o: { fine: boolean }) {
  const { rim, ring, spoutR, spoutY } = PLANT.turnhead;
  const { x, top } = PLANT.bin;
  const g = node(still, x, 0, 0);
  const { fine } = o;
  const seg = fine ? 40 : 12;
  // Four posts on the bin's beams carry the ring.
  const deck = top + 0.13;
  for (const sx of [1, -1])
    for (const sz of [1, -1]) {
      member(g, COAT.frame, tubing(0.102), v3(sx * 0.98, deck, sz * 0.72), v3(sx * 0.98, rim - 0.1, sz * 0.72));
      box(g, COAT.frame, 0.2, 0.016, 0.18, sx * 0.98, deck + 0.01, sz * 0.72, { r: 0 });
    }
  for (const s of [1, -1]) {
    member(g, COAT.frame, channel(0.127, 0.05, -s), v3(s * 0.98, ring + 0.14, -0.72), v3(s * 0.98, ring + 0.14, 0.72));
    member(g, COAT.frame, channel(0.127, 0.05, s), v3(-0.98, ring + 0.14, s * 0.72), v3(0.98, ring + 0.14, s * 0.72));
    member(g, COAT.frame, angle(0.064), v3(-0.98, rim - 0.1, s * 0.72), v3(0.98, rim - 0.1, s * 0.72));
    member(g, COAT.frame, angle(0.064), v3(s * 0.98, rim - 0.1, -0.72), v3(s * 0.98, rim - 0.1, 0.72));
  }
  const n = 0.44;
  funnel(g, [-0.8, 0.8, -0.66, 0.66], rim, [-n * 0.8, n * 0.8, -n * 0.8, n * 0.8], ring + 0.1, 0);
  // Fixed plate that the ring hangs from, on a race of balls.
  turn(g, COAT.dark, [[n, ring + 0.02], [0.7, ring + 0.02], [0.7, ring + 0.075], [n, ring + 0.075], [n, ring + 0.02]], 0, 0, 0, { seg });
  if (fine) boltRing(g, v3(0, ring + 0.075, 0), UP, 0.65, 20, 0.011);

  yield;
  // What turns: ring gear, collar and spout. It is drawn pointing along +x.
  const head = node(live, x, 0, 0);
  moving.push(head);
  const face = 0.055;
  if (fine) {
    const gear = new THREE.Mesh(flatGear(RING, face, n + 0.02), COAT.steel);
    gear.position.y = ring - 0.02;
    head.add(gear);
  } else cyl(head, COAT.steel, 0.56, face, 0, ring - 0.02, 0, { seg: 14 });
  turn(head, COAT.vessel, [[n - 0.03, ring - 0.18], [n, ring - 0.18], [n, ring + 0.005], [n - 0.03, ring + 0.005]], 0, 0, 0, { seg });
  yield;
  // Spout: a round collar that runs into a sloping pipe.
  const [a, b] = [v3(0.02, ring - 0.17, 0), v3(spoutR, spoutY, 0)];
  const rows = fine ? 9 : 4;
  const round = fine ? 28 : 8;
  const middle = (i: number) => a.clone().lerp(b, i / rows);
  const pts = Array.from({ length: rows + 1 }, (_, i) => {
    const t = i / rows;
    // The section turns from level to square with the slope, and narrows.
    const lean = Math.min(1, t * 2) * 0.72;
    const rr = 0.43 - 0.15 * Math.min(1, t * 1.5);
    return Array.from({ length: round + 1 }, (_, j) => {
      const q = (j / round) * TAU;
      return middle(i).add(v3(Math.cos(q) * rr * Math.cos(lean), Math.cos(q) * rr * Math.sin(lean), Math.sin(q) * rr));
    });
  });
  for (const [mat, inner] of [[COAT.vessel, false], [COAT.worn, true]] as const) {
    const [pos, index]: [number[], number[]] = [[], []];
    pts.forEach((row, i) =>
      row.forEach((p, j) => {
        const e = inner ? p.clone().lerp(middle(i), 0.02) : p;
        pos.push(e.x, e.y, e.z);
        if (i === rows || j === round) return;
        const k = i * (round + 1) + j;
        const q = [k, k + round + 1, k + 1, k + 1, k + round + 1, k + round + 2];
        index.push(...(inner ? q : q.reverse()));
      }),
    );
    const s = new THREE.BufferGeometry();
    s.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
    s.setIndex(index);
    s.computeVertexNormals();
    head.add(new THREE.Mesh(s, mat));
  }

  // What runs out of the spout, down to where the walls of the bin draw in.
  const mouth = node(live, x, 0, 0);
  const stream = pour(mouth, "stone", v3(spoutR + 0.03, spoutY - 0.08, 0), [0.2, 0.2], 2.1, spoutY - PLANT.bin.knee, fine ? 36 : 3);

  // Pinion on a small gear motor, its shaft down.
  const reach = radii(RING).pitch + radii(PINION).pitch;
  const where = -0.55;
  const px = v3(Math.cos(where) * reach, ring - 0.02, -Math.sin(where) * reach);
  const small = node(live, x + px.x, px.y, px.z);
  moving.push(small);
  if (fine) {
    small.add(new THREE.Mesh(flatGear(PINION, face + 0.012, 0.018), COAT.steel));
    cyl(small, COAT.steel, 0.018, 0.24, 0, 0.08, 0, { seg: 12 });
    box(g, COAT.motor, 0.2, 0.14, 0.2, px.x, ring + 0.25, px.z, { r: 0.02 });
    motor(node(g, px.x, ring + 0.33, px.z, { rx: Math.PI / 2 }), 0, 0, 0, { r: 0.08, len: 0.2 });
    box(g, COAT.frame, 0.34, 0.014, 0.36, px.x, ring + 0.17, px.z, { r: 0 });
    // Switches on the fixed plate find the four stops when the flag on the ring passes them.
    for (let i = 0; i < 4; i++) box(g, PLAIN.ink, 0.03, 0.05, 0.03, Math.cos(aimOf(i)) * 0.67, ring - 0.0, -Math.sin(aimOf(i)) * 0.67, { r: 0.004 });
    box(head, COAT.safety, 0.07, 0.012, 0.05, 0.6, ring - 0.055, 0, { r: 0 });
    for (const s of [1, -1]) bolt(head, v3(spoutR - 0.24, spoutY + 0.27, s * 0.285), v3(0, 0, s), 0.012);
  }
  /** `flow` is how full the spout runs, and `ran` the length of stone that has left it, m. */
  return (angleOf: number, flow = 0, ran = 0) => {
    head.rotation.y = mouth.rotation.y = angleOf;
    stream(flow, ran);
    // The gears are drawn about z and laid down, which keeps their sense about +y.
    small.rotation.y = planetPhase(RING.teeth, PINION.teeth, where, angleOf);
  };
}
