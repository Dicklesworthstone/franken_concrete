/**
 * What stands still round the cooler: the kiln hood with its doors, ports and lining, the cooler's casing and air chambers,
 * hoppers with their drag chain, the cooling fans, the crusher's housing, the waste-air duct and the burner floor.
 */
import * as THREE from "three";
import { mats, node, paint, v3 } from "./kit";
import { BELT, beltAt } from "./cooler-grate";
import { COOLER as C, grateY } from "./cooler-dims";
import { KILN, TILT, axisY, lineX } from "./kiln-dims";
import { RAIL_Y } from "./kiln-support";
import { isCoarse } from "./kiln-fuse";
import { SKYLIGHT, hot, type Heat } from "./kiln-heat";
import { TAU, add, bolt, box, casing, concrete, cyl, duct, flight, floor, forged, frame, handrail, hbeam, hoop, loft, machine, motor, pedestal, plain, railing, revolve, spoke, turn, volute } from "./kiln-parts";
import { hopperPiece } from "./preheater-parts";

/** How far from the middle the cooling fans stand, clear of the burner floor's columns and its stair. */
export const FANS_Z = 9.7;
const skin = plain(paint("#8f979a", { rough: 0.6, coat: 0.1, metal: 0.2 }));
export interface Housing {
  /** Near side taken off. */
  open: boolean;
  /** The side the fans stand on. */
  fans: 1 | -1;
}
/** Lining that glows where the clinker lands and is dull further on. */
export const liner = (heat: Heat, open: boolean) =>
  hot(new THREE.MeshStandardMaterial({ roughness: 0.95 }), heat, {
    key: `cooler lining${open ? " open" : ""}`,
    still: true,
    head: SKYLIGHT,
    body: `
vec2 g2 = abs(fN.y) > 0.6 ? vF.xz : abs(fN.x) > 0.6 ? vF.zy : vF.xy;
vec2 cell = abs(fract(g2 / vec2(0.9, 0.7)) - 0.5);
float n1 = texture2D(uNoise, g2 * 0.21).r, n2 = texture2D(uNoise, g2 * 1.7).b;
float seam = smoothstep(0.488, 0.494, max(cell.x, cell.y));
float far = clamp((vF.x - 37.0) / 15.0, 0.0, 1.0);
diffuseColor.rgb = mix(vec3(0.3, 0.24, 0.18), vec3(0.42, 0.37, 0.3), far) * (0.7 + 0.4 * n2) * (1.0 - 0.6 * seam);
warm = mix(1130.0, 160.0, pow(far, 0.6)) + 90.0 * (n1 - 0.5) - 22.0 * abs(vF.y - 7.5); glowing = 0.75 * (1.0 - 0.5 * seam);
high = -0.004 * seam + 0.002 * n2; rough = 0.95; metal = 0.0; shade = ${open ? "0.55" : "0.1"};`,
  });

/** A stiffened steel sheet in a plane of constant z. */
function sheet(g: THREE.Object3D, x0: number, x1: number, y0: (x: number) => number, y1: (x: number) => number, z: number, out: number, pitch: number) {
  const pts = [v3(x0, y0(x0), 0), v3(x1, y0(x1), 0), v3(x1, y1(x1), 0), v3(x0, y1(x0), 0)];
  const s = new THREE.Shape(pts.map((p) => new THREE.Vector2(p.x, p.y)));
  add(g, skin, new THREE.ExtrudeGeometry(s, { depth: 0.03, bevelEnabled: false }).translate(0, 0, z - 0.015));
  if (isCoarse()) return;
  for (let x = x0; x <= x1 + 0.01; x += pitch) box(g, skin, 0.1, y1(x) - y0(x), 0.13, x, (y1(x) + y0(x)) / 2, z + out * 0.07, { r: 0 });
}

export function* housing(o: Housing): Generator<void, THREE.Group> {
  const g = new THREE.Group();
  const light = isCoarse();
  const { hood: H, half, wall, roof } = C;
  const outer = half + wall;
  const below = (x: number) => grateY(x) - 1.75;
  const ends = C.to + 0.5;

  /* ---------- Casing over the grate, air chambers under it ---------- */
  for (const s of o.open ? [-1] : [-1, 1]) {
    sheet(g, H.x1, ends, (x) => grateY(x) - 0.1, () => roof, s * outer, s, 1.5);
    // Under the hood the casing closes the wedge between the falling grate and the hood's foot.
    sheet(g, C.inlet, C.from, (x) => grateY(x) + 0.05, () => roof - 1.87, s * outer, s, 1.2);
    sheet(g, C.from, H.x1, (x) => grateY(x) - 0.1, () => roof - 1.87, s * outer, s, 1.15);
    sheet(g, C.inlet - 0.2, C.from, below, (x) => grateY(x) + 0.05, s * outer, s, 1.2);
    sheet(g, C.from, ends, below, (x) => grateY(x) - 0.1, s * outer, s, 1.5);
  }
  box(g, skin, ends - H.x1, 0.08, 2 * outer, (ends + H.x1) / 2, roof + 0.04, 0, { r: 0 });
  if (!light) for (let x = H.x1 + 0.4; x < ends; x += 1.5) box(g, skin, 0.12, 0.16, 2 * outer, x, roof + 0.14, 0, { r: 0 });
  let x = C.inlet as number;
  for (const [i, long] of C.compartments.entries()) {
    yield;
    const [a, b] = [x, x + long];
    x = b;
    const m = (a + b) / 2;
    const [ya, yb] = [below(a), below(b)];
    // Partition, hopper, double flap and the drag chain's trough below.
    // The partition is notched where the moving frame's beams run through it.
    const g0 = grateY(b);
    box(g, skin, 0.05, g0 - 0.86 - yb, 2 * outer - 0.1, b, (g0 - 0.86 + yb) / 2, 0, { r: 0 });
    for (const [z0, z1] of [[-outer + 0.05, -1.36], [-1.14, 1.14], [1.36, outer - 0.05]] as const) box(g, skin, 0.05, 0.38, z1 - z0, b, g0 - 0.68, (z0 + z1) / 2, { r: 0 });
    const low = Math.min(ya, yb) - 1.25;
    const ring = (x0: number, x1: number, y0: number, y1: number, z: number) => [v3(x0, y0, -z), v3(x1, y1, -z), v3(x1, y1, z), v3(x0, y0, z)];
    loft(g, skin, [ring(a + 0.03, b - 0.03, ya, yb, outer), ring(m - 0.25, m + 0.25, low, low, 0.25)], { flat: true });
    hopperParts(g, { a, b, ya, yb, low, outer });

    /* ---------- The compartment's fan ---------- */
    const r = 0.52 + 0.05 * Math.min(3, i * 0.6);
    const s = o.fans;
    const f = node(g, m, 1.05, s * FANS_Z, s < 0 ? { ry: Math.PI } : undefined);
    volute(f, machine, 0, 0, 0, r, 0.5, -Math.PI / 2, light ? 8 : 26);
    box(f, concrete, 3.3, 0.42, 1.7, -0.15, -0.86, 0, { r: 0.02 });
    for (const e of [-1, 1]) box(f, frame, 0.6, 1.05 - 0.4, 0.12, 0, -0.33, e * r * 0.75, { r: 0 });
    box(f, frame, 1.05, 0.62, 0.55, -1.15, -0.4, 0, { r: 0.01 });
    motor(f, machine, -1.22, 0.12, 0, 0.8, 0.23, 1, light ? 0 : 16);
    const [ox, oy, oz] = [m, 1.05 + r * 1.47, s * (FANS_Z - r * 1.21)];
    hopperPiece(g, casing, v3(ox, oy, oz), v3(ox, oy + 0.45, oz), v3(1, 0, 0), v3(0, 0, 1), 0.5, r * 0.72, 0.3);
    const to = grateY(m) - 1.05;
    duct(g, casing, [v3(ox, oy + 0.4, oz), v3(ox, Math.max(to, oy + 0.95), oz), v3(ox, to, s * outer)], 0.3, { seg: light ? 6 : 18, bend: 0.5, steps: 3, flange: light ? 0 : 2.4 });
    if (light) continue;
    // On the suction side the vanes that throttle the fan, each on its lever, then the silencer on a stand.
    turn(f, machine, [[0.3, -0.02], [0.43, -0.02], [0.43, 0.03], [0.36, 0.04], [0.36, 0.36], [0.43, 0.37], [0.43, 0.42], [0.3, 0.42]], 0.25, 0, 0, { axis: "x", seg: 20 });
    for (let k = 0; k < 8; k++) {
      const vane = spoke(f, ((k + 0.5) * TAU) / 8, 0.45, 0.36);
      box(vane, forged, 0.035, 0.1, 0.035, 0, 0.05, 0, { r: 0 });
      box(vane, forged, 0.14, 0.016, 0.03, 0.05, 0.09, 0, { r: 0 });
    }
    hoop(f, forged, 0.45, 0.47, 0.54, 0.57, 20);
    box(f, frame, 0.5, 0.05, 0.62, 1.0, -0.47, 0, { r: 0 });
    for (const e of [-1, 1]) box(f, frame, 0.4, 0.2, 0.06, 1.0, -0.56, e * 0.24, { r: 0 });
    turn(f, skin, [[0.36, 0.4], [0.46, 0.42], [0.46, 1.1], [0.36, 1.12]], 0.25, 0, 0, { axis: "x", seg: 20 });
    for (const k of [0.1, 0.2, 0.3]) hoop(f, mats.galv(), k, k + 0.012, 1.4, 1.41, 20);
    // Doors in the chamber and in the casing, with their clamps.
    if (!o.open) {
      for (const [dy, w, h] of [[grateY(m) - 0.95, 0.7, 0.9], [roof - 1.0, 0.8, 1.0]] as const) {
        if (m < H.x1 + 0.6 && dy > 6) continue;
        const dx = dy < 6 ? m + 0.9 : m;
        box(g, machine, w, h, 0.1, dx, dy, outer + 0.06, { r: 0.015 });
        for (const e of [-1, 1]) for (const u of [-0.3, 0.3]) box(g, forged, 0.14, 0.05, 0.07, dx + (e * w) / 2, dy + u, outer + 0.12, { r: 0 });
      }
    }
  }
  yield;
  const near = o.open ? 1.05 : outer;
  box(g, skin, 0.05, 2.9, near + outer, C.inlet - 0.22, 6.65, (near - outer) / 2, { r: 0 });
  if (o.open) sheet(g, C.from, ends, below, (x) => below(x) + 0.26, outer, 1, 1.5);
  dragChain(g);
  // Posts under the casing, one at each partition.
  for (let k = 0; k <= C.compartments.length; k++) for (const s of [-1, 1]) {
    const px = C.inlet + 0.1 + C.compartments.slice(0, k).reduce((a, b) => a + b, 0) - (k === C.compartments.length ? 0.2 : 0);
    hbeam(g, frame, v3(px, 0, s * (outer + 0.12)), v3(px, grateY(px) - 0.2, s * (outer + 0.12)), 0.3, 0.28, v3(1, 0, 0));
    box(g, concrete, 0.8, 0.3, 0.8, px, 0.08, s * (outer + 0.12), { r: 0.01 });
  }
  // Cylinder that drives the moving frame, on its cross girder.
  const rod = grateY(C.push) - 0.9;
  box(g, machine, 0.4, 0.5, 2 * outer, C.push - 2.4, rod - 0.22, 0, { r: 0.02 });
  turn(g, machine, [[0, 0], [0.12, 0.02], [0.12, 1.2], [0.14, 1.21], [0.14, 1.3], [0.055, 1.3]], C.push - 2.2, rod, 0, { axis: "x", seg: 20 });
  // Cross beams with the cheeks that hold the frame's rollers.
  for (let k = 0; k < (o.open && !light ? C.roller.pairs : 0); k++) {
    const px = C.roller.x + k * C.roller.pitch;
    const py = grateY(px) - C.roller.below;
    box(g, machine, 0.16, 0.2, 2 * outer, px, py - 0.36, 0, { r: 0 });
    for (const s of [-1, 1]) for (const e of [-1, 1]) box(g, machine, 0.2, 0.36, 0.05, px, py - 0.1, s * C.roller.z + e * 0.13, { r: 0 });
  }

  /* ---------- Crusher ---------- */
  yield;
  const K = C.crusher;
  for (const s of o.open ? [-1] : [-1, 1]) box(g, skin, 3.0, 3.4, 0.05, 69.9, 4.1, s * (outer - 0.03), { r: 0 });
  box(g, skin, 0.06, roof - 2.6, 2 * outer, 71.35, (roof + 2.6) / 2, 0, { r: 0 });
  box(g, skin, 71.35 - ends + 0.05, 0.08, 2 * outer, (71.35 + ends) / 2, roof + 0.04, 0, { r: 0 });
  for (const s of o.open ? [-1] : [-1, 1]) box(g, skin, 71.35 - ends, roof - 5.8, 0.05, (71.35 + ends) / 2, (roof + 5.8) / 2, s * (outer - 0.03), { r: 0 });
  if (!light) for (let k = 0; k < 17; k++) box(g, forged, 1.0, 0.09, 0.045, 68.95, 4.02, -1.85 + k * 0.231, { r: 0, rz: -0.5 }).position.x = 68.55;
  for (const s of [-1, 1]) {
    const b = node(g, K.x, K.y, s * (outer + 0.35), { ry: Math.PI / 2 });
    pedestal(b, machine, 0, 0, 0, 0.13, 0.4, 0.45, 18);
    box(g, frame, 0.9, K.y - 0.5, 0.5, K.x, (K.y - 0.5) / 2, s * (outer + 0.35), { r: 0.01 });
  }
  // Belt drive with its guard on the far side.
  box(g, railing, 2.6, 1.1, 0.35, K.x + 0.9, K.y, -(outer + 0.95), { r: 0.04 });
  const drive = node(g, K.x + 1.9, K.y - 0.1, -(outer + 1.6), { ry: Math.PI / 2 });
  motor(drive, machine, 0, 0, 0, 1.2, 0.36, 1, light ? 0 : 18);
  box(g, frame, 1.2, K.y - 0.55, 1.3, K.x + 1.9, (K.y - 0.55) / 2, -(outer + 1.7), { r: 0.01 });
  // Chute on to the pans.
  loft(g, skin, [[v3(68.4, 2.9, -1.9), v3(70.8, 2.9, -1.9), v3(70.8, 2.9, 1.9), v3(68.4, 2.9, 1.9)], [v3(69.0, 1.45, -0.55), v3(70.4, 1.45, -0.55), v3(70.4, 1.45, 0.55), v3(69.0, 1.45, 0.55)]], { flat: true });

  /* ---------- Pan conveyor frame ---------- */
  yield;
  const [p, q] = [new THREE.Vector3(), new THREE.Vector3()];
  for (let s = 0; s < 22; s += 1.6) {
    beltAt(s, p);
    beltAt(s + 1.6, q);
    for (const e of [-1, 1]) hbeam(g, frame, v3(p.x, p.y - 0.28, e * 0.86), v3(q.x, q.y - 0.28, e * 0.86), 0.24, 0.12);
    if (!light) box(g, frame, 0.1, 0.1, 1.8, p.x, p.y - 0.45, 0, { r: 0 });
    if (p.y > 1.5 && Math.round(s / 1.6) % 3 === 0) for (const e of [-1, 1]) hbeam(g, frame, v3(p.x, 0, e * 0.86), v3(p.x, p.y - 0.4, e * 0.86), 0.22, 0.2, v3(1, 0, 0));
  }
  if (!light) {
    const rail = [6.8, 11, 15, 19, 22.4].map((s) => beltAt(s, p).clone().add(v3(0, -0.15, 1.75)));
    for (let i = 0; i + 1 < rail.length; i++) {
      const [a, b] = [rail[i]!, rail[i + 1]!];
      box(g, frame, a.distanceTo(b), 0.04, 0.8, (a.x + b.x) / 2, (a.y + b.y) / 2, 1.38, { r: 0, rz: Math.atan2(b.y - a.y, b.x - a.x) });
    }
    handrail(g, rail, { toe: false });
  }
  beltAt(BELT.count * BELT.pitch, p);
  box(g, skin, 1.6, 1.5, 2.0, p.x + 0.4, p.y + 0.1, 0, { r: 0.03 });

  /* ---------- Waste air ---------- */
  hopperPiece(g, casing, v3(63.4, roof, 0), v3(63.4, roof + 2.2, 0), v3(1, 0, 0), v3(0, 0, 1), 3.6, 3.4, 1.25);
  duct(g, casing, [v3(63.4, roof + 2.1, 0), v3(63.4, 15.2, 0), v3(63.4, 15.2, -13)], 1.25, { seg: light ? 10 : 28, flange: light ? 0 : 5 });
  for (const s of [-1.2, 1.2]) hbeam(g, frame, v3(63.4 + s, 0, -11), v3(63.4 + s * 0.8, 14, -11), 0.3, 0.28, v3(1, 0, 0));

  hoodParts(g, o);
  burnerFloor(g, o.open);
  return g;
}

/** What holds one hopper and lets its clinker out: girders from post to post, ribs, a door, and two flaps that open in turn. */
function hopperParts(g: THREE.Object3D, { a, b, ya, yb, low, outer }: { a: number; b: number; ya: number; yb: number; low: number; outer: number }) {
  const light = isCoarse();
  const m = (a + b) / 2;
  const mix = THREE.MathUtils.lerp;
  const top = CHAIN.y + CHAIN.h / 2;
  if (low - 0.5 > top) cyl(g, skin, 0.2, low - 0.5 - top, m, (low - 0.5 + top) / 2, 0, { seg: 16 });
  box(g, machine, 0.5, 0.44, 0.5, m, low - 0.28, 0, { r: light ? 0 : 0.02 });
  for (const s of [-1, 1]) {
    const z = s * (outer + 0.12);
    hbeam(g, frame, v3(a, ya - 0.15, z), v3(b, yb - 0.15, z), 0.3, 0.2);
    if (light) continue;
    // Knee braces to the posts at both ends.
    const reach = Math.min(0.85, (b - a) * 0.3);
    for (const [x, y, d] of [[a, ya, 1], [b, yb, -1]] as const) hbeam(g, frame, v3(x + d * 0.12, y - 0.3 - reach, z), v3(x + d * reach, y - 0.28, z), 0.1, 0.1);
  }
  if (light) return;
  for (const f of [0.34, 0.68]) {
    const [x0, x1, z] = [mix(a + 0.03, m - 0.25, f), mix(b - 0.03, m + 0.25, f), mix(outer, 0.25, f) + 0.03];
    const [y0, y1] = [mix(ya, low, f), mix(yb, low, f)];
    for (const s of [-1, 1]) hbeam(g, skin, v3(x0 - 0.03, y0, s * z), v3(x1 + 0.03, y1, s * z), 0.1, 0.07);
    hbeam(g, skin, v3(x0 - 0.03, y0, -z), v3(x0 - 0.03, y0, z), 0.1, 0.07);
    hbeam(g, skin, v3(x1 + 0.03, y1, -z), v3(x1 + 0.03, y1, z), 0.1, 0.07);
  }
  const drop = (ya + yb) / 2 - low;
  const door = node(g, m, low + drop * 0.49, mix(outer, 0.25, 0.51), { rx: Math.atan2(outer - 0.25, drop) });
  box(door, machine, 0.62, 0.42, 0.05, 0, 0, 0.03, { r: 0.01 });
  for (const x of [-0.25, 0, 0.25]) for (const y of [-0.16, 0.16]) bolt(door, x, y, 0.055, "z", 0.018);
  box(door, forged, 0.24, 0.025, 0.05, 0, 0, 0.08, { r: 0.005 });
  // The valve: flange, two chambers, each with the shaft of its flap and a weight that shuts it.
  box(g, machine, 0.66, 0.05, 0.66, m, low - 0.03, 0, { r: 0.005 });
  box(g, machine, 0.58, 0.04, 0.58, m, low - 0.28, 0, { r: 0.005 });
  for (const [k, y] of [low - 0.15, low - 0.38].entries()) {
    const d = k ? -1 : 1;
    cyl(g, forged, 0.028, 0.74, m + d * 0.12, y, 0.06, { axis: "z", seg: 10 });
    box(g, forged, 0.36, 0.05, 0.02, m + d * 0.27, y + 0.03, 0.4, { r: 0, rz: d * 0.16 });
    cyl(g, machine, 0.085, 0.09, m + d * 0.42, y + 0.055, 0.4, { axis: "z", seg: 14 });
  }
}

/** The drag chain's trough: level under the hoppers, then up to drop the fine clinker on the first pans. */
const CHAIN = { from: 35.4, rise: 65.6, to: 68.0, y: 0.55, end: 1.85, h: 0.62, w: 0.72 } as const;
function dragChain(g: THREE.Object3D) {
  const { from, rise, to, y, end, h, w } = CHAIN;
  box(g, machine, rise - from, h, w, (rise + from) / 2, y, 0, { r: 0.01 });
  const ring = (x: number, at: number) => [v3(x, at - h / 2, -w / 2), v3(x, at + h / 2, -w / 2), v3(x, at + h / 2, w / 2), v3(x, at - h / 2, w / 2)];
  loft(g, machine, [ring(rise, y), ring(to, end)], { flat: true });
  if (isCoarse()) return;
  // Sections bolted flange to flange, each joint on its own feet, and a lid between every two hoppers.
  let x = C.inlet as number;
  for (const long of C.compartments) {
    for (const f of [0.24, 0.76]) {
      const at = Math.min(x + f * long, rise);
      box(g, machine, 0.05, h + 0.12, w + 0.14, at, y, 0, { r: 0 });
      for (const z of [-0.33, 0.33]) {
        box(g, frame, 0.1, y - h / 2, 0.1, at, (y - h / 2) / 2, z, { r: 0 });
        box(g, frame, 0.26, 0.02, 0.22, at, 0.03, z, { r: 0 });
      }
    }
    x += long;
    if (x > rise) break;
    box(g, machine, 0.7, 0.035, 0.56, x, y + h / 2 + 0.018, 0, { r: 0.005 });
    for (const e of [-0.2, 0.2]) box(g, forged, 0.025, 0.05, 0.2, x + e, y + h / 2 + 0.06, 0, { r: 0 });
  }
  // The tail's bearings on their tightening screws.
  for (const s of [-1, 1]) {
    box(g, machine, 0.2, 0.2, 0.1, from + 0.35, y + 0.05, s * (w / 2 + 0.06), { r: 0.02 });
    cyl(g, forged, 0.018, 0.5, from + 0.02, y + 0.05, s * (w / 2 + 0.06), { axis: "x", seg: 8 });
  }
  // The head over the pans: sprocket shaft, bearings, gear unit and motor.
  const [hx, hy] = [to + 0.15, end + 0.04];
  box(g, machine, 0.64, 0.76, w + 0.08, hx, hy, 0, { r: 0.03 });
  box(g, machine, 0.44, 0.24, w - 0.06, hx, hy - 0.46, 0, { r: 0 });
  cyl(g, forged, 0.05, 1.5, hx, hy, -0.25, { axis: "z", seg: 14 });
  for (const s of [-1, 1]) box(g, machine, 0.26, 0.18, 0.11, hx, hy, s * (w / 2 + 0.1), { r: 0.03 });
  box(g, machine, 0.36, 0.52, 0.3, hx, hy, -0.84, { r: 0.04 });
  motor(g, machine, hx - 0.55, hy + 0.04, -0.84, 0.6, 0.15, 1, 14);
  hbeam(g, frame, v3(hx, 0.88, -0.86), v3(hx, hy - 0.26, -0.86), 0.12, 0.12, v3(1, 0, 0));
}

function hoodParts(g: THREE.Object3D, o: Housing) {
  const light = isCoarse();
  const { x0, x1, half, top } = C.hood;
  const { roof } = C;
  const sides = o.open ? [-1] : [-1, 1];
  const chamfer = 1.2;
  for (const s of sides) {
    sheet(g, x0, x1, () => roof - 1.9, () => top - chamfer, s * half, s, 1.42);
    if (!light) for (const y of [9.6, 11.6, 13.4]) box(g, skin, x1 - x0, 0.1, 0.14, (x0 + x1) / 2, y, s * (half + 0.08), { r: 0 });
    // Inspection port with its slide, and the stub for the kiln camera.
    if (s < 0) continue;
    const y = 12.6;
    const p = node(g, 38.6, y, s * half);
    turn(p, machine, [[0.15, 0], [0.28, 0], [0.28, 0.1], [0.2, 0.12], [0.2, 0.34], [0.15, 0.34]], 0, 0, 0, { axis: "z", seg: 24 });
    cyl(p, mats.black(), 0.15, 0.02, 0, 0, 0.3, { axis: "z", seg: 20 });
  }
  // Sloping shoulders and roof; step from the hood's width to the cooler's.
  for (const s of sides) add(g, skin, new THREE.BoxGeometry(x1 - x0, Math.hypot(chamfer, 1.0), 0.05).rotateX(s * -Math.atan2(1.0, chamfer)).translate((x0 + x1) / 2, top - chamfer / 2, s * (half - 0.5)));
  const w = o.open ? 0 : half - 1.0;
  box(g, skin, x1 - x0, 0.06, half - 1.0 + (o.open ? 1.4 : w), (x0 + x1) / 2, top, o.open ? (1.4 - half + 1.0) / 2 : 0, { r: 0 });
  for (const s of sides) box(g, skin, x1 - x0, 0.06, half - C.half - 0.3, (x0 + x1) / 2, roof - 1.9, s * ((half + C.half + 0.3) / 2), { r: 0 });

  // Wall round the kiln's nose, with the collar the seal is fixed to.
  const plate = (x: number, r: number, cy: number, near: number) => {
    const s = new THREE.Shape([[-half, roof - 1.9], [near, roof - 1.9], [near, near < half ? top : top - chamfer], ...(near < half ? [] : [[half - 1, top]]), [-half + 1, top], [-half, top - chamfer]].map(([a, b]) => new THREE.Vector2(-a!, b)));
    if (near >= half) {
      const hole = new THREE.Path();
      hole.absarc(0, cy, r, 0, TAU, true);
      s.holes.push(hole);
    }
    return add(g, skin, new THREE.ExtrudeGeometry(s, { depth: 0.05, bevelEnabled: false, curveSegments: light ? 8 : 24 }).rotateY(Math.PI / 2).translate(x, 0, 0));
  };
  const nose = axisY(71.3);
  if (o.open) {
    // Cut back to the far side of the kiln, so that the nose and the flame can be seen.
    const s = new THREE.Shape();
    const r = 3.05;
    s.moveTo(half, roof - 1.9);
    s.lineTo(1.3, roof - 1.9);
    s.lineTo(1.3, nose - Math.sqrt(r * r - 1.69));
    s.absarc(0, nose, r, -Math.acos(1.3 / r), Math.acos(1.3 / r), false);
    s.lineTo(1.3, top);
    s.lineTo(half - 1, top);
    s.lineTo(half, top - chamfer);
    add(g, skin, new THREE.ExtrudeGeometry(s, { depth: 0.05, bevelEnabled: false, curveSegments: 24 }).rotateY(Math.PI / 2).translate(x0 - 0.05, 0, 0));
  } else plate(x0 - 0.05, 3.05, nose, half);

  // Burner side: two doors on wheels that swing out for bricking work, parted round the burner.
  const by = axisY(76.7);
  for (const s of sides) {
    const d = node(g, x1, 0, 0);
    const shape = new THREE.Shape();
    const [r, y0, y1] = [0.62, roof + 0.25, top - 0.7];
    shape.moveTo(-s * 0.02, y0);
    shape.lineTo(-s * 2.7, y0);
    shape.lineTo(-s * 2.7, y1);
    shape.lineTo(-s * 0.02, y1);
    shape.lineTo(-s * 0.02, by + r);
    shape.absarc(0, by, r, Math.PI / 2, -Math.PI / 2, s < 0);
    add(d, skin, new THREE.ExtrudeGeometry(shape, { depth: 0.16, bevelEnabled: false, curveSegments: light ? 4 : 14 }).rotateY(Math.PI / 2));
    // The fixed strip beside the door, cut to the slope of the shoulder.
    const strip = new THREE.Shape([[2.7, roof - 1.0], [half, roof - 1.0], [half, top - chamfer], [2.7, top - chamfer * (2.7 - half + 1)]].map(([z, y]) => new THREE.Vector2(-s * z!, y)));
    add(g, skin, new THREE.ExtrudeGeometry(strip, { depth: 0.16, bevelEnabled: false }).rotateY(Math.PI / 2).translate(x1 - 0.04, 0, 0));
    if (light) continue;
    for (const y of [y0 + 0.4, by - 1.0, by + 1.2, y1 - 0.4]) box(d, skin, 0.12, 0.12, 2.6, 0.22, y, s * 1.4, { r: 0 });
    for (const z of [0.75, 1.7, 2.6]) box(d, skin, 0.12, y1 - y0 - 0.1, 0.1, 0.22, (y0 + y1) / 2, s * z, { r: 0 });
    for (const y of [y0 + 0.7, y1 - 0.7]) cyl(d, forged, 0.08, 0.5, 0.2, y, s * 2.76, { seg: 12 });
    // Wheel under the free edge, and a port to watch the flame.
    cyl(d, forged, 0.13, 0.07, 0.24, C.floor.y + 0.13, s * 0.8, { axis: "x", seg: 18 });
    box(d, machine, 0.1, y0 - C.floor.y + 0.1, 0.12, 0.24, (y0 + C.floor.y + 0.26) / 2, s * 0.92, { r: 0 });
    turn(d, machine, [[0.13, 0], [0.25, 0], [0.25, 0.08], [0.18, 0.1], [0.18, 0.4], [0.13, 0.4]], 0.16, by + 0.5, s * 1.2, { axis: "x", seg: 22 });
    cyl(d, mats.black(), 0.13, 0.02, 0.5, by + 0.5, s * 1.2, { axis: "x", seg: 18 });
  }
  box(g, skin, 0.16, 0.7, 2 * half - 2.0 - (o.open ? half - 0.4 : 0), x1 + 0.04, top - 0.35, o.open ? -(half - 0.4) / 2 : 0, { r: 0 });
  const cover = [[0.485, x1 + 0.19], [0.85, x1 + 0.19], [0.85, x1 + 0.24], [0.485, x1 + 0.24], [0.485, x1 + 0.19]] as [number, number][];
  add(g, machine, revolve(cover, 30, o.open ? Math.PI : 0, o.open ? Math.PI : TAU)).position.set(0, by, 0);
  if (light) return;
  for (let i = o.open ? 5.5 : 0; i < 10; i++) bolt(g, x1 + 0.24, by + 0.76 * Math.cos((i * TAU) / 10), 0.76 * Math.sin((i * TAU) / 10), "x", 0.03);
}

/** Column lines of the burner floor, between the air ducts. */
const FLOOR_POSTS = [43.85, 51.9, 57.2] as const;
/** The floor the burner's trolley runs on, with stools under its rails and a stair down to the yard. */
function burnerFloor(g: THREE.Object3D, open: boolean) {
  // Sawn off beside the rails when the cooler below is to be seen.
  const F = { ...C.floor, z1: open ? 1.5 : C.floor.z1 };
  const light = isCoarse();
  box(g, concrete, F.x1 - F.x0, 0.35, F.z1 - F.z0, (F.x0 + F.x1) / 2, F.y - 0.175, (F.z0 + F.z1) / 2, { r: 0.02, wear: { dust: 1.4 } });
  for (const x of FLOOR_POSTS) for (const z of open ? [F.z0 + 0.4] : [F.z0 + 0.4, F.z1 - 0.4]) box(g, concrete, 0.6, F.y - 0.3, 0.6, x, (F.y - 0.3) / 2, z, { r: 0.02 });
  for (const x of FLOOR_POSTS) box(g, concrete, 0.6, 0.16, F.z1 - F.z0, x, F.y - 0.43, (F.z0 + F.z1) / 2, { r: 0 });
  // Rails follow the kiln's slope, so the beams under them do too.
  const at = (k: number) => v3(lineX(k) + (RAIL_Y - 0.1) * Math.sin(TILT), axisY(k) + (RAIL_Y - 0.1) * Math.cos(TILT), 0);
  const [a, b] = [at(KILN.burner.tip + 7.5), at(KILN.burner.tip + 21.8)];
  for (const s of [-1, 1]) {
    const h = 0.14;
    hbeam(g, frame, v3(a.x, a.y - h / 2, s * 0.75), v3(b.x, b.y - h / 2, s * 0.75), h, 0.16);
    for (let k = 0; k <= 8; k++) {
      const p = a.clone().lerp(b, k / 8);
      const tall = p.y - h - F.y;
      if (tall > 0.03) box(g, frame, 0.2, tall, 0.2, p.x, F.y + tall / 2, s * 0.75, { r: 0 });
    }
  }
  const e = 0.07;
  if (!open) handrail(g, [v3(F.x0 + e, F.y, 4.0), v3(F.x0 + e, F.y, F.z1 - e), v3(F.x1 - 1.3, F.y, F.z1 - e)]);
  handrail(g, [v3(F.x1 - e, F.y, F.z1 - e), v3(F.x1 - e, F.y, F.z0 + e), v3(F.x0 + e, F.y, F.z0 + e), v3(F.x0 + e, F.y, -4.0)], { near: true });
  if (light) return;
  // Panel with the flame camera's screen.
  box(g, machine, 0.7, 1.9, 1.5, F.x0 + 1.2, F.y + 0.95, -4.9, { r: 0.02 });
  box(g, mats.black(), 0.02, 0.5, 0.7, F.x0 + 1.56, F.y + 1.35, -4.9, { r: 0 });
  if (open) return;
  // Stairs, in two flights along the near edge.
  const z = F.z1 + 0.55;
  const mid = F.y / 2;
  floor(g, 1.3, 1.1, F.x1 - 0.65, F.y, z);
  flight(g, v3(F.x1 + 5.0, mid, z), v3(F.x1, F.y, z), 0.95);
  floor(g, 1.2, 1.1, F.x1 + 5.6, mid, z);
  flight(g, v3(F.x1 + 11.2, 0, z), v3(F.x1 + 6.2, mid, z), 0.95);
  for (const x of [F.x1 + 5.1, F.x1 + 6.1]) for (const s of [-0.45, 0.45]) hbeam(g, frame, v3(x, 0, z + s), v3(x, mid - 0.05, z + s), 0.14, 0.14, v3(1, 0, 0));
}
