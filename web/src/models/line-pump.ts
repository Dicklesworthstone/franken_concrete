/**
 * A trailer pump of the size that house slabs are placed with: a diesel behind louvres, two pumping cylinders, a hopper at
 * the height of a mixer's chute, and an outlet that comes round the side to a three-inch hose. 4.9 m long with its tongue
 * and 1.8 m wide, as machines of 30 to 50 cubic yards an hour are. No maker's machine is copied.
 *
 * Metres. The hopper's middle is over the origin, the tongue points to −z, and the mixer backs up from +z.
 */
import * as THREE from "three";
import { bar, beam, box, cyl, mats, node, paint, plate, prism, tyreGeometry, v3, type V3 } from "./kit";
import { type Detail, NEAR, pipe, welding } from "./pump-parts";
import { atOnce } from "./slowly";

/** Where the hose begins, lying on the ground beside the wheel. */
export const OUTLET: readonly [x: number, y: number, z: number] = [1.22, 0.07, -0.55];
/** Height of the hopper's rim, and how much hose there is across. */
export const HOPPER = 1.06;
export const HOSE_RADIUS = 0.05;

const sides = [1, -1] as const;

/** The machine in one piece. `fill` is a mesh of the concrete that stands in its hopper. */
export function* linePumpInSteps(d: Detail = NEAR): Generator<void, { group: THREE.Group; fill: THREE.Mesh }> {
  const g = new THREE.Group();
  const [white, dark, steel, black, red] = [paint("#dfe0da", { rough: 0.42, coat: 0.5 }), mats.dark(), mats.steel(), mats.black(), mats.red()];

  /* The frame: two rails with their cross members, and the tongue with its coupler and jack. */
  for (const s of sides) {
    beam(g, dark, v3(s * 0.42, 0.52, 0.45), v3(s * 0.42, 0.52, -2.9), 0.08, 0.16);
    beam(g, dark, v3(s * 0.42, 0.52, -2.86), v3(s * 0.05, 0.5, -3.95), 0.07, 0.12);
    // Legs that take the weight off the wheels while it runs.
    box(g, dark, 0.09, 0.62, 0.09, s * 0.62, 0.33, 0.42);
    box(g, steel, 0.24, 0.025, 0.24, s * 0.62, 0.014, 0.42, { r: 0 });
    beam(g, dark, v3(s * 0.42, 0.55, 0.42), v3(s * 0.62, 0.55, 0.42), 0.09, 0.09);
  }
  for (const z of [0.42, -0.72, -1.75, -2.86]) beam(g, dark, v3(-0.42, 0.52, z), v3(0.42, 0.52, z), 0.08, 0.12);
  box(g, steel, 0.12, 0.1, 0.34, 0, 0.5, -4.05);
  cyl(g, steel, 0.035, 0.72, 0, 0.42, -3.72, { seg: d.seg(12) });
  cyl(g, dark, 0.05, 0.34, 0, 0.72, -3.72, { seg: d.seg(12) });
  box(g, steel, 0.2, 0.02, 0.2, 0, 0.05, -3.72, { r: 0 });
  bar(g, steel, v3(0, 0.9, -3.72), v3(0.2, 0.9, -3.72), 0.011, 6);
  yield;

  /* One axle. */
  const tyre = tyreGeometry({ od: 0.72, width: 0.22, rim: 0.39, pattern: "road", segments: d.seg(40) });
  cyl(g, dark, 0.045, 1.6, 0, 0.36, -1.42, { axis: "x", seg: d.seg(12) });
  for (const s of sides) {
    const wheel = new THREE.Mesh(tyre, mats.rubber());
    wheel.position.set(s * 0.8, 0.36, -1.42);
    g.add(wheel);
    cyl(g, white, 0.195, 0.16, s * 0.8, 0.36, -1.42, { axis: "x", seg: d.seg(20) });
    cyl(g, steel, 0.07, 0.2, s * 0.8, 0.36, -1.42, { axis: "x", seg: d.seg(12) });
    // A bent sheet over the wheel.
    const arc = (r: number, back: boolean): [number, number][] => Array.from({ length: 9 }, (_, i) => (back ? 8 - i : i)).map((i) => [-1.42 + Math.cos((i / 8) * Math.PI) * r, 0.36 + Math.sin((i / 8) * Math.PI) * r]);
    prism(g, dark, [...arc(0.47, false), ...arc(0.45, true)], 0.27, "zy", s * 0.8, { bevel: 0 });
  }
  yield;

  /* The engine under its canopy. */
  prism(g, white, [[-2.88, 0.62], [-1.0, 0.62], [-1.0, 1.34], [-1.12, 1.5], [-2.66, 1.5], [-2.88, 1.28]], 1.18, "zy", 0, { bevel: 0.035 });
  for (const s of sides) {
    // Louvres let the air in on both sides, and a door has two latches.
    for (let i = 0; i < 8; i++) box(g, black, 0.012, 0.022, 0.62, s * 0.592, 0.84 + i * 0.055, -2.36, { r: 0 });
    box(g, dark, 0.008, 0.72, 0.012, s * 0.592, 1.02, -1.92, { r: 0 });
    for (const z of [-1.82, -1.2]) box(g, steel, 0.02, 0.05, 0.09, s * 0.598, 1.22, z, { r: 0.004 });
  }
  yield;
  box(g, black, 0.86, 0.5, 0.012, 0, 0.98, -2.886, { r: 0 });
  for (let i = 0; i < 9; i++) box(g, dark, 0.86, 0.014, 0.02, 0, 0.76 + i * 0.055, -2.89, { r: 0 });
  cyl(g, steel, 0.042, 0.36, 0.34, 1.66, -2.42, { seg: d.seg(12) });
  cyl(g, black, 0.08, 0.3, 0.34, 1.56, -2.42, { seg: d.seg(14) });
  // Lifting eye, fuel cap and the control panel with its stop button.
  bar(g, steel, v3(-0.07, 1.5, -1.9), v3(-0.07, 1.62, -1.9), 0.016, 6);
  bar(g, steel, v3(0.07, 1.5, -1.9), v3(0.07, 1.62, -1.9), 0.016, 6);
  bar(g, steel, v3(-0.085, 1.62, -1.9), v3(0.085, 1.62, -1.9), 0.016, 6);
  cyl(g, black, 0.05, 0.04, -0.4, 1.52, -1.4, { seg: d.seg(12) });
  box(g, dark, 0.09, 0.34, 0.42, 0.63, 1.1, -1.5, { r: 0.01 });
  for (const [y, z] of [[1.18, -1.62], [1.18, -1.5], [1.18, -1.38]] as const) cyl(g, steel, 0.032, 0.015, 0.68, y, z, { axis: "x", seg: d.seg(12) });
  cyl(g, red, 0.03, 0.04, 0.685, 1.02, -1.38, { axis: "x", seg: d.seg(12) });
  yield;

  /* Two cylinders push by turns, with the water box behind them. */
  box(g, dark, 0.62, 0.32, 0.24, 0, 0.7, -0.86, { r: 0.015 });
  for (const s of sides) {
    cyl(g, steel, 0.1, 0.52, s * 0.16, 0.7, -0.5, { axis: "z", seg: d.seg(20) });
    for (const x of [0.07, 0.25]) bar(g, dark, v3(s * x, 0.84, -0.74), v3(s * x, 0.84, -0.26), 0.012, 6);
  }

  /* The hopper: four sloped plates under a rim, a grate over it, and a paddle that keeps the concrete moving. */
  const top: V3[] = [v3(-0.6, HOPPER, -0.36), v3(0.6, HOPPER, -0.36), v3(0.6, HOPPER, 0.46), v3(-0.6, HOPPER, 0.46)];
  const low: V3[] = [v3(-0.34, 0.5, -0.26), v3(0.34, 0.5, -0.26), v3(0.34, 0.5, 0.3), v3(-0.34, 0.5, 0.3)];
  const mid = v3(0, 0.8, 0.05);
  top.forEach((a, i) => {
    const [b, c, e] = [top[(i + 1) % 4]!, low[(i + 1) % 4]!, low[i]!];
    plate(g, white, [a, b, c, e], 0.008, { out: a.clone().add(b).add(c).add(e).multiplyScalar(0.25).sub(mid) });
    beam(g, dark, a, b, 0.05, 0.05);
  });
  plate(g, white, low, 0.01, { out: v3(0, -1, 0) });
  // The splash board stands on the side away from the truck.
  plate(g, white, [v3(-0.6, HOPPER, -0.37), v3(0.6, HOPPER, -0.37), v3(0.52, HOPPER + 0.3, -0.46), v3(-0.52, HOPPER + 0.3, -0.46)], 0.01, { out: v3(0, 0, 1) });
  for (let i = 0; i < 9; i++) bar(g, steel, v3(-0.52 + i * 0.13, HOPPER - 0.02, -0.34), v3(-0.52 + i * 0.13, HOPPER - 0.02, 0.44), 0.009, 5);
  for (const z of [-0.14, 0.05, 0.24]) bar(g, steel, v3(-0.58, HOPPER - 0.035, z), v3(0.58, HOPPER - 0.035, z), 0.009, 5);
  cyl(g, dark, 0.085, 0.2, 0.6, 0.76, 0.05, { axis: "x", seg: d.seg(16) });
  cyl(g, steel, 0.06, 0.1, -0.52, 0.76, 0.05, { axis: "x", seg: d.seg(14) });
  yield;

  /* The outlet narrows from five inches to three and comes round to the side. */
  const out = v3(...OUTLET);
  pipe(g, steel, d, [v3(0, 0.6, 0.3), v3(0, 0.6, 0.66)], 0.07);
  pipe(g, steel, d, [v3(0, 0.6, 0.64), v3(0, 0.6, 0.86), v3(0.72, 0.52, 0.86), v3(1.22, 0.3, 0.62)], 0.055, 0.2);
  for (const [p, r] of [[v3(0, 0.6, 0.66), 0.095], [v3(1.22, 0.3, 0.62), 0.08]] as const) cyl(g, red, r, 0.06, p.x, p.y, p.z, { axis: "z", seg: d.seg(16) });
  pipe(g, black, d, [v3(1.22, 0.3, 0.62), v3(1.235, 0.09, 0.2), v3(1.23, 0.07, -0.2), out], HOSE_RADIUS, 0.18);

  yield;

  const group = new THREE.Group();
  group.add(yield* welding(d, g, { mudTop: 0.7, mudBottom: 0, mud: 0.5, dust: 0.5 }, undefined, "concrete"));
  const fill = new THREE.Mesh(new THREE.PlaneGeometry(1.06, 0.7, 6, 5).rotateX(-Math.PI / 2), new THREE.MeshStandardMaterial({ color: "#77736a", roughness: 0.5 }));
  const p = fill.geometry.getAttribute("position");
  // It stands highest where it comes off the chute.
  for (let i = 0; i < p.count; i++) p.setY(i, 0.09 * Math.exp(-(p.getX(i) ** 2 + (p.getZ(i) - 0.12) ** 2) / 0.05) + 0.02 * Math.sin(p.getX(i) * 23 + p.getZ(i) * 31));
  fill.geometry.computeVertexNormals();
  node(group, 0, HOPPER - 0.14, 0.05).add(fill);
  return { group, fill };
}

/** For the photo page. */
export function exhibit() {
  return { object: atOnce(linePumpInSteps()).group, reach: 5 };
}
