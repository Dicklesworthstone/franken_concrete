/**
 * The driver's cab of the tower crane: a steel shell hung in front of the pivot under the jib, glazed in front from floor
 * to roof, with the seat, its two joystick consoles and the driver inside.
 *
 * Metres, in the frame that slews: y = 0 is the top of the mast and the jib points along +z.
 */
import * as THREE from "three";
import { glazing } from "./cab";
import { bar, box, cyl, mats, node, paint, tube, v3, type V3 } from "./kit";
import { makePerson } from "./person";
import { CRANE } from "./crane-size";
import { pinSteel, yellow } from "./crane-mast";
import { bars, bolt, flat, member, rect, sides, slab } from "./crane-steel";
import { chassis, panel } from "./running";

const C = CRANE.chordY;
/** Floor, roof, back wall and half-width. */
const CAB_BOX = { floor: 0.14, roof: 2.02, back: 1.2, front: 2.79, half: 0.8 } as const;
const { floor: Y0, roof: Y1, back: ZB, half: W } = CAB_BOX;
const FRONT: [y: number, z: number][] = [[Y0, 2.42], [0.45, 2.56], [0.85, 2.68], [1.25, 2.76], [1.6, 2.79], [1.85, 2.76], [Y1, 2.66]];
const frontAt = (y: number) => {
  let i = 0;
  while (i < FRONT.length - 2 && FRONT[i + 1]![0] < y) i++;
  const [a, b] = [FRONT[i]!, FRONT[i + 1]!];
  const t = (y - a[0]) / (b[0] - a[0]);
  return a[1] + (b[1] - a[1]) * t;
};
/** A point on the shell: `k` runs 0 to 6 across half the front, to 11 round the corner, and to 20 along the side. */
function skinAt(k: number, y: number, out = 0): V3 {
  const [s, n, r] = [k < 0 ? -1 : 1, Math.abs(k), 0.14];
  const zf = frontAt(y);
  const edge = W - r;
  const bow = (x: number) => 0.07 * (x / W) ** 2;
  const start = zf - bow(edge) - r;
  let [x, z, nx, nz] = [0, 0, 0, 1];
  if (n <= 6) [x, z] = [(n / 6) * edge, zf - bow((n / 6) * edge)];
  else if (n <= 11) {
    const a = ((11 - n) / 5) * (Math.PI / 2);
    [x, z, nx, nz] = [edge + r * Math.cos(a), start + r * Math.sin(a), Math.cos(a), Math.sin(a)];
  } else [x, z, nx, nz] = [W, start + ((ZB - start) * (n - 11)) / 9, 1, 0];
  return v3(s * (x + nx * out), y, z + nz * out);
}
const heights = (a: number, b: number) => {
  const n = Math.max(1, Math.round((b - a) / 0.16));
  return Array.from({ length: n + 1 }, (_, i) => a + ((b - a) * i) / n);
};
function skin(g: THREE.Object3D, mat: THREE.Material, k0: number, k1: number, y0: number, y1: number, t = 0.02, out = 0) {
  const n = Math.max(1, Math.ceil(k1 - k0));
  return panel(g, mat, heights(y0, y1).map((y) => Array.from({ length: n + 1 }, (_, i) => skinAt(k0 + ((k1 - k0) * i) / n, y, out))), t, v3(0, 1.1, 1.8), 30);
}

export function* cabin(body: THREE.Object3D, glass: THREE.Object3D, fine: boolean): Generator<void, THREE.Mesh | undefined> {
  const white = paint("#e4e2da", { rough: 0.4, coat: 0.5, dustAmount: 0.5 });
  const dark = chassis;
  const steel = yellow();
  // Hangers from the pivot's head, and the frame behind the cab.
  for (const s of sides) {
    member(body, steel, rect(0.09, 0.12), v3(s * 0.5, C - 0.15, 0.7), v3(s * 0.5, C - 0.15, 2.35));
    member(body, steel, rect(0.09, 0.09), v3(s * 0.7, 0.06, ZB - 0.06), v3(s * 0.7, C - 0.1, ZB - 0.06), v3(1, 0, 0));
    if (fine) member(body, steel, rect(0.07, 0.07), v3(s * 0.42, 1.5, 0.45), v3(s * 0.7, 1.5, ZB - 0.06));
  }
  member(body, steel, rect(0.09, 0.09), v3(-0.75, C - 0.15, ZB - 0.06), v3(0.75, C - 0.15, ZB - 0.06));
  if (!fine) {
    slab(body, white, 2 * W, Y1 - Y0, 0.5, 0, (Y0 + Y1) / 2, ZB + 0.25);
    slab(body, white, 2 * W, 0.08, 1.5, 0, Y1, 1.95);
    slab(body, dark, 2 * W, 0.1, 1.25, 0, Y0, 1.8);
    const wide = Array.from({ length: 4 }, (_, i) => Y0 + ((Y1 - Y0) * i) / 3).map((y) => [-13, -9, -6, 0, 6, 9, 13].map((k) => skinAt(k, y)));
    panel(body, mats.glass(), wide, 0.01, v3(0, 1.1, 1.8), 30);
    return undefined;
  }
  // Shell: back, sill, pillars, side panels and the roof.
  const [low, belt, head] = [0.22, 0.92, 1.93];
  slab(body, white, 2 * W, Y1 - Y0, 0.03, 0, (Y0 + Y1) / 2, ZB);
  skin(body, dark, -20, 20, Y0, low, 0.03);
  skin(body, white, -20, 20, head, Y1, 0.03);
  for (const s of sides) {
    const at = (a: number, b: number): [number, number] => (s > 0 ? [a, b] : [-b, -a]);
    skin(body, dark, ...at(6.6, 10.6), low, head, 0.035, 0.002);
    skin(body, white, ...at(17.5, 20), low, head, 0.03);
    skin(body, dark, ...at(15.2, 15.6), low, head, 0.03, 0.002);
    skin(body, white, ...at(15.6, 17.5), low, 0.66, 0.03);
    skin(body, dark, ...at(10.6, 17.5), 0.9, 0.95, 0.03, 0.004);
    skin(glass, glazing, ...at(10.6, 15.2), low, 0.9, 0.006, -0.008);
    skin(glass, glazing, ...at(10.6, 15.2), 0.95, head, 0.006, -0.008);
    skin(glass, glazing, ...at(15.6, 17.5), 0.95, head, 0.006, -0.008);
    skin(body, white, ...at(15.6, 17.5), 0.66, 0.9, 0.03);
    // Seals round the glass.
    for (const y of [low, 0.9, 0.95, head]) tube(body, mats.black(), Array.from({ length: 6 }, (_, i) => skinAt(s * (10.6 + i * 0.92), y, 0.004)), 0.007, { radial: 5, seg: 10 });
  }
  yield;
  skin(body, dark, -6.6, 6.6, belt - 0.03, belt + 0.03, 0.03, 0.002);
  skin(glass, glazing, -6.6, 6.6, low, belt - 0.03, 0.006, -0.008);
  skin(glass, glazing, -6.6, 6.6, belt + 0.03, head, 0.006, -0.008);
  // Roof, its visor and the air conditioner.
  const rim = Array.from({ length: 41 }, (_, i) => skinAt(i - 20, Y1));
  flat(body, white, rim.map((p) => [p.x, p.z]), 0.03, v3(0, Y1, 0), v3(1, 0, 0), v3(0, 0, 1));
  panel(body, white, [0, 1].map((t) => Array.from({ length: 15 }, (_, i) => skinAt(i - 7, Y1 - t * 0.11, 0.02 + t * 0.2))), 0.006, v3(0, 1.4, 1.8), 50);
  box(body, paint("#cfcdc4", { rough: 0.5 }), 0.62, 0.09, 0.5, 0, Y1 + 0.055, 1.62, { r: 0.02, seg: 2 });
  for (let i = 0; i < 5; i++) slab(body, mats.black(), 0.4, 0.006, 0.02, 0, Y1 + 0.03 + i * 0.012, 1.875);
  yield;
  // Floor on its frame, with the guard bars across the lower glass.
  slab(body, dark, 2 * W - 0.06, 0.05, 1.24, 0, Y0 + 0.025, 1.84);
  for (const x of [-0.7, 0.7]) member(body, steel, rect(0.08, 0.1), v3(x, Y0 - 0.05, ZB - 0.1), v3(x, Y0 - 0.05, 2.36));
  for (const z of [1.24, 1.8, 2.34]) member(body, steel, rect(0.06, 0.08), v3(-0.7, Y0 - 0.05, z), v3(0.7, Y0 - 0.05, z));
  for (const y of [0.42, 0.66]) tube(body, dark, Array.from({ length: 13 }, (_, i) => skinAt((i - 6) * 1.6, y, 0.07)), 0.013, { radial: 7, seg: 24 });
  for (const k of [-9.6, 0, 9.6]) for (const y of [0.42, 0.66]) bar(body, dark, skinAt(k, y, 0), skinAt(k, y, 0.072), 0.009, 6);
  // Wiper, hanging from the head of the glass.
  const [a, b] = [skinAt(0, 1.95, 0.03), skinAt(1.9, 1.32, 0.03)];
  bar(body, mats.black(), a, b, 0.008, 6);
  bar(body, mats.black(), skinAt(1.5, 1.66, 0.02), skinAt(2.3, 0.99, 0.02), 0.01, 6);
  cyl(body, mats.black(), 0.03, 0.05, a.x, a.y, a.z, { axis: "z", seg: 14 });
  // Door on the gangway's side: hinges, handle and a grab rail.
  for (const y of [0.5, 1.6]) box(body, dark, 0.02, 0.09, 0.05, W + 0.012, y, skinAt(17.4, y).z, { r: 0.004 });
  box(body, mats.chrome(), 0.03, 0.03, 0.13, W + 0.03, 1.02, skinAt(16, 1).z, { r: 0.01 });
  tube(body, steel, [v3(W + 0.01, 0.75, 1.28), v3(W + 0.07, 0.78, 1.28), v3(W + 0.07, 1.5, 1.28), v3(W + 0.01, 1.53, 1.28)], 0.013, { radial: 8, seg: 18 });
  for (const s of sides) {
    const m = node(body, s * 0.95, 1.5, 2.66, { ry: s * 0.4 });
    box(m, dark, 0.17, 0.28, 0.03, 0, 0, 0, { r: 0.012 });
    slab(m, mats.glass(), 0.145, 0.25, 0.006, 0, 0, -0.017);
    tube(body, dark, [skinAt(s * 10, 1.75, 0), v3(s * 0.93, 1.76, 2.68), v3(s * 0.95, 1.6, 2.66)], 0.009, { radial: 6, seg: 12 });
  }

  yield;
  /* Inside. */
  const cloth = new THREE.MeshStandardMaterial({ name: "cloth", color: "#2a2d31", roughness: 0.95 });
  const seat = node(body, 0, Y0 + 0.05, 1.72);
  cyl(seat, dark, 0.13, 0.03, 0, 0.015, 0, { seg: 20 });
  cyl(seat, dark, 0.05, 0.26, 0, 0.15, 0, { seg: 14 });
  box(seat, dark, 0.4, 0.06, 0.42, 0, 0.3, 0, { r: 0.015 });
  box(seat, cloth, 0.5, 0.12, 0.5, 0, 0.38, 0.03, { r: 0.045, seg: 3 });
  box(seat, cloth, 0.48, 0.68, 0.12, 0, 0.76, -0.23, { r: 0.05, seg: 3, rx: -0.14 });
  box(seat, cloth, 0.26, 0.18, 0.09, 0, 1.2, -0.3, { r: 0.04, seg: 3, rx: -0.14 });
  for (const s of sides) {
    // One console each side: slewing and trolley on the left stick, the hoist on the right.
    box(seat, dark, 0.13, 0.34, 0.4, s * 0.36, 0.4, 0.16, { r: 0.02 });
    box(seat, dark, 0.15, 0.03, 0.46, s * 0.36, 0.585, 0.16, { r: 0.012 });
    box(seat, cloth, 0.08, 0.045, 0.26, s * 0.36, 0.67, -0.04, { r: 0.018, seg: 2 });
    cyl(seat, mats.black(), 0.028, 0.03, s * 0.36, 0.615, 0.28, { seg: 14, r2: 0.012 });
    bar(seat, mats.black(), v3(s * 0.36, 0.62, 0.28), v3(s * 0.35, 0.72, 0.3), 0.008, 8);
    box(seat, mats.black(), 0.035, 0.09, 0.04, s * 0.35, 0.745, 0.303, { r: 0.012, seg: 2 });
    for (let i = 0; i < 3; i++) cyl(seat, i ? mats.black() : mats.red(), 0.011, 0.014, s * (0.32 + i * 0.03), 0.607, 0.17, { seg: 10 });
  }
  yield;
  const driver = makePerson(seat, { who: 4, cushion: 0.44, hands: [v3(0.35, 0.77, 0.29), v3(-0.35, 0.77, 0.29)], feet: [v3(0.13, 0.03, 0.55), v3(-0.13, 0.03, 0.55)] });
  yield;
  // Load display on the right pillar.
  const d = node(body, -0.62, 1.12, 2.42, { ry: 0.6 + Math.PI });
  box(d, dark, 0.27, 0.19, 0.035, 0, 0, 0, { r: 0.012 });
  slab(d, new THREE.MeshStandardMaterial({ name: "screen", color: "#0b1418", emissive: "#6fc3d2", emissiveIntensity: 0.45, roughness: 0.2 }), 0.24, 0.16, 0.004, 0, 0, 0.019);
  bar(body, dark, v3(-0.62, 0.2, 2.44), v3(-0.62, 1.05, 2.43), 0.014, 8);
  // Landing at the door, out past the corner of the mast, and the step down to it.
  const zinc = mats.galv();
  bars(body, zinc, 0.52, 0.82, 1.12, 0.32, 1.62, "z", 0.045, 0.12);
  for (const z of [1.25, 1.95]) member(body, steel, rect(0.05, 0.06), v3(0.72, 0.26, z), v3(1.38, 0.26, z));
  for (const z of [1.25, 1.62, 2.0]) bar(body, zinc, v3(1.37, 0.3, z), v3(1.37, 1.4, z), 0.017, 6);
  for (const y of [0.85, 1.4]) {
    bar(body, zinc, v3(1.37, y, 1.25), v3(1.37, y, 2.0), 0.017, 6);
    bar(body, zinc, v3(1.37, y, 2.0), v3(0.86, y, 2.0), 0.017, 6);
  }
  slab(body, zinc, 0.5, 0.03, 0.2, 1.1, 0.53, 1.16);
  for (const s of sides) bolt(body, pinSteel, v3(s * 0.5, C - 0.16, 2.2), v3(1, 0, 0), 0.14, 0.018, 8);
  // Kept apart, because merging would lose the colours of the clothes.
  driver.position.add(seat.position);
  driver.removeFromParent();
  return driver;
}
