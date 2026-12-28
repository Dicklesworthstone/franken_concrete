/**
 * The preheater of the kiln line: one string of five cyclone stages with a twin top stage, an in-line calciner over the kiln
 * riser, meal pipes with balanced flaps, tertiary air duct, down-comer and induced-draught fan, in a steel tower 93 m to
 * its top floor. preheater-dims.ts holds the sources, the dimensions and what they were worked out from.
 *
 * Gas goes calciner, C5, C4, C3, C2, C1, down-comer, fan. Meal goes the other way: fed below C1, caught in each stage in
 * turn, from C4 into the calciner and from C5 into the kiln. Drawn in the line's frame, ground at y = 0.
 */
import * as THREE from "three";
import { mats, node, v3, type V3 } from "./kit";
import { axisY } from "./kiln-dims";
import { TAU, add, bar, bolt, box, casing, coarse, concrete, cyl, duct, forged, girder, hbeam, hoop, loft, machine, motor, pedestal, revolve, settle, turn, volute } from "./kiln-parts";
import { isCoarse } from "./kiln-fuse";
import { FLAPS, FLAP_MASS, FLAP_OPEN, STAGES, radiusAtAll, type Stage } from "./preheater-dims";
import { apexOf, cannon, cyclone, flapParts, leverParts, hopperPiece, inletOf, mealPipe, splashBox } from "./preheater-parts";
import { ELEVATOR, along, makeTower, type Passer } from "./preheater-tower";
import { TOWER } from "./tower-dims";

export { FLAPS, FLAP_MASS, FLAP_OPEN, STAGES, TOWER };

export interface PreheaterPose {
  /** How far each meal flap hangs open, radians from 0 to FLAP_OPEN, in the order of FLAPS. */
  flaps: readonly number[];
  /** Turn of the fan's shaft, radians. */
  fan: number;
}
export interface PreheaterOptions {
  /** Take the near side off the cyclones to show their linings and dip tubes. */
  open?: boolean;
  detail?: "full" | "light";
}
export interface Preheater {
  group: THREE.Group;
  set(pose: Partial<PreheaterPose>): void;
}

const MEAL = 0.5;
/** Which end of its shaft each flap's lever sits on, and the angle it is keyed at, chosen to swing clear of all round it. */
const LEVERS: readonly (readonly [side: 1 | -1, set: number])[] = [[1, 0.3], [-1, -0.9], [-1, 0.9], [1, -0.9], [1, 0.3], [1, 0.3]];
const [C5, C4, C3, C2, C1A, C1B] = STAGES as [Stage, Stage, Stage, Stage, Stage, Stage];
const { calciner: K, chamber: H, tertiary: T, downcomer: D, fan: F } = TOWER;
const roof = (s: Stage, up = 0.05) => s.at.clone().add(v3(0, up, 0));
/** From one cyclone's roof up and over to the next one's inlet. */
const riser = (from: Stage, to: Stage, corner: number): V3[] => {
  const end = inletOf(to);
  return [roof(from), from.at.clone().setY(corner), end.clone().addScaledVector(to.heading, -0.5), end];
};
const below = (s: Stage, y = 0.7) => apexOf(s).add(v3(0, -y, 0));

/** Centre line and radius of each gas duct between two stages, from the calciner up. The bends lie low, clear of the cone above. */
export const RISERS: readonly { line: V3[]; r: number }[] = [
  { line: [v3(K.x, 48.8, K.z), v3(K.x, 51.6, K.z), v3(inletOf(C5).x, 51.6, K.z), inletOf(C5).setZ(K.z), inletOf(C5)], r: C5.outlet },
  { line: riser(C5, C4, 49.5), r: C5.outlet },
  { line: riser(C4, C3, 63.2), r: C4.outlet },
  { line: riser(C3, C2, 76.5), r: C3.outlet },
];
/** Meal pipes in the order of FLAPS: centre line, radius, place of the flap along the second leg, and the way out of the riser. */
export const PIPES: readonly { line: V3[]; r: number; flap: number; out?: V3 }[] = [
  { line: [apexOf(C5), below(C5), v3(-39.5, 17.4, 2.3)], r: MEAL, flap: 0.28 },
  { line: [apexOf(C4), below(C4), v3(-43.15, 25.9, 1.7)], r: MEAL, flap: 0.22, out: v3(-0.84, 0, 0.55) },
  { line: [apexOf(C3), below(C3), v3(-39.0, 50.4, 9.7), v3(-40.3, 47.7, 9.2)], r: MEAL, flap: 0.5, out: v3(1, 0, 0) },
  { line: [apexOf(C2), below(C2), v3(-57.3, 63.7, 9.5), v3(-55.8, 61.5, 9.1)], r: MEAL, flap: 0.5, out: v3(-1, 0, 0) },
  { line: [apexOf(C1A), below(C1A, 0.5), v3(-39.7, 77.3, 5.6), v3(-41.1, 74.8, 7.3)], r: 0.38, flap: 0.45, out: v3(0.76, 0, -0.65) },
  { line: [apexOf(C1B), below(C1B, 0.5), v3(-39.6, 77.5, 11.3), v3(-41.1, 74.8, 10.5)], r: 0.38, flap: 0.45, out: v3(0.76, 0, 0.65) },
];

/** What a cyclone takes out of a floor: its body, and the box its gas comes in by. */
export const roundStage = (s: Stage): Passer => (y) => {
  const r = radiusAtAll(s, y - 1.0, y);
  const out = r ? [{ x: s.at.x, z: s.at.z, r: r + 0.1 }] : [];
  if (y < s.at.y - s.h - 0.4 || y > s.at.y + 1.6) return out;
  const p = s.at.clone().addScaledVector(s.side, s.r + s.w / 4);
  for (let d = 0; d <= s.r + 0.8; d += 0.7) out.push({ x: p.x - d * s.heading.x, z: p.z - d * s.heading.z, r: s.w / 2 + 0.35 });
  return out;
};

/** The tertiary air duct from the tower down to the hood, for the whole line. */
export const TERTIARY = { x: 38.2, y: 13.2, z: -3.55 } as const;
export function makeTertiary(): THREE.Group {
  const g = new THREE.Group();
  const [a, b] = [v3(TERTIARY.x, TERTIARY.y, T.z), v3(-33, 24.8, T.z)];
  duct(g, casing, [v3(TERTIARY.x, TERTIARY.y, TERTIARY.z), a, b], T.r, { seg: isCoarse() ? 10 : 26, bend: 2.4, flange: isCoarse() ? 0 : 6 });
  for (const x of [-15, 9.5, 25]) {
    const y = a.y + ((b.y - a.y) * (x - a.x)) / (b.x - a.x) - T.r;
    for (const s of [-1, 1]) {
      hbeam(g, girder, v3(x, 0, T.z + s * 2.1), v3(x, y - 0.1, T.z + s * 1.0), 0.4, 0.36, v3(1, 0, 0));
      box(g, concrete, 1.3, 0.5, 1.3, x, 0.15, T.z + s * 2.1, { r: 0.02 });
    }
    hbeam(g, girder, v3(x, y - 0.22, T.z - 1.4), v3(x, y - 0.22, T.z + 1.4), 0.4, 0.3);
    for (let k = 0; k < 4; k++) {
      const [p, q] = [(y * k) / 4 + 0.3, (y * (k + 1)) / 4 - 0.3];
      const w = (h: number) => 2.1 - (1.1 * h) / y;
      const s = k % 2 ? 1 : -1;
      bar(g, girder, v3(x, p, T.z - s * w(p)), v3(x, q, T.z + s * w(q)), 0.08, 6);
    }
    hoop(g, girder, T.r, T.r + 0.12, x - 0.2, x + 0.2, 26).position.set(0, y + T.r, T.z);
  }
  return g;
}

function calciner(g: THREE.Object3D) {
  const light = isCoarse();
  const seg = 44;
  turn(g, casing, [[1.35, H.top + 1.6], [1.35, 21], [K.r, 26.6], [K.r, 35.6], [2.55, 37.2], [2.55, 38.1], [K.r, 39.7], [K.r, 45.4], [2.5, 48.4], [2.5, 48.9]], K.x, 0, K.z, { seg: light ? 40 : seg });
  if (light) return;
  for (const [y, r] of [[21, 1.35], [26.6, K.r], [29.6, K.r], [32.6, K.r], [35.6, K.r], [39.7, K.r], [42.5, K.r], [45.4, K.r], [48.7, 2.5]] as const) turn(g, casing, [[r, -0.08], [r + 0.14, -0.08], [r + 0.14, 0.08], [r, 0.08]], K.x, y, K.z, { seg });
  // Four burners into the cone, with their coal hoses and valves.
  for (let i = 0; i < 4; i++) {
    const s = node(g, K.x, 28, K.z, { ry: (i + 0.5) * (TAU / 4) });
    cyl(s, casing, 0.34, 0.5, 0, 0, K.r + 0.15, { axis: "z", seg: 18 });
    cyl(s, machine, 0.16, 1.7, 0, 0, K.r + 0.95, { axis: "z", seg: 14 });
    cyl(s, machine, 0.26, 0.06, 0, 0, K.r + 0.42, { axis: "z", seg: 18 });
    box(s, machine, 0.3, 0.34, 0.24, 0, 0.05, K.r + 1.3, { r: 0.02 });
    bar(s, mats.hose(), v3(0, 0, K.r + 1.8), v3(0, -1.5, K.r + 2.3), 0.13, 10);
  }
  for (let i = 0; i < 5; i++) cannon(g, v3(K.x + 2.35 * Math.sin(i * 1.25 + 2.4), 23.6, K.z + 2.35 * Math.cos(i * 1.25 + 2.4)), v3(Math.sin(i * 1.25 + 2.4), 0, Math.cos(i * 1.25 + 2.4)));
}

/** The kiln inlet chamber: gas turns up into the riser, meal slides down its floor into the kiln. */
function chamber(g: THREE.Object3D) {
  const axis = axisY(0);
  const ring = (x: number, w: number, y0: number, y1: number) => [v3(x, y0, -w), v3(x, y0, w), v3(x, y1, w), v3(x, y1, -w)];
  const front = -36.14;
  loft(g, casing, [ring(front, 3.1, axis - 3.2, axis + 3.2), ring(front - 1.3, H.half, axis - 2.9, H.top), ring(K.x - 1.75, H.half, 14.2, H.top), ring(K.x - 1.8, 0.1, 15, H.top - 0.5)], { flat: true });
  const plate = new THREE.Shape([[-3.1, -3.2], [3.1, -3.2], [3.1, 3.2], [-3.1, 3.2]].map(([a, b]) => new THREE.Vector2(a, b)));
  const hole = new THREE.Path();
  hole.absarc(0, 0, 2.72, 0, TAU, true);
  plate.holes.push(hole);
  const p = add(g, casing, new THREE.ExtrudeGeometry(plate, { depth: 0.05, bevelEnabled: false, curveSegments: isCoarse() ? 6 : 20 }).rotateY(Math.PI / 2));
  p.position.set(front, axis, 0);
  hopperPiece(g, casing, v3(K.x, H.top - 0.4, 0), v3(K.x, H.top + 1.7, 0), v3(1, 0, 0), v3(0, 0, 1), 3.5, 2 * H.half, 1.35);
  if (isCoarse()) return;
  for (const s of [-1, 1]) {
    for (const x of [-37.6, -38.9, -40.2, -41.6]) box(g, casing, 0.1, 3.6, 0.16, x, 16.6, s * (H.half + 0.08), { r: 0 });
    cannon(g, v3(-38.3, 14.6, s * H.half), v3(0, 0, s));
    cannon(g, v3(-40.9, 16.6, s * H.half), v3(0, 0, s));
    // Cleaning door.
    box(g, machine, 0.9, 1.0, 0.1, -39.4, 14.9, s * (H.half + 0.1), { r: 0.01 });
    for (const a of [-0.38, 0.38]) for (const b of [-0.42, 0, 0.42]) bolt(g, -39.4 + a, 14.9 + b, s * (H.half + 0.15), "z", 0.03, s);
  }
}

/** The fan at the foot of the down-comer: foundation, volute, bearings, motor, and the duct on to the filter. */
function fanStand(g: THREE.Object3D) {
  const light = isCoarse();
  const w = 1.5;
  box(g, concrete, 9.5, 1.5, 5.2, F.x - 2.3, 0.55, F.z, { r: 0.04 });
  volute(g, casing, F.x, F.y, F.z, F.r, w, -Math.PI / 2, light ? 14 : 40);
  for (const s of [-1, 1]) box(g, girder, w + 0.5, F.y - 1.3 - 0.4, 0.3, F.x, (F.y + 1.3 - 0.4) / 2, F.z + s * 1.5, { r: 0 });
  turn(g, casing, [[D.r, 0], [D.r, 0.12], [1.24, 1.0], [1.24, 1.15]], F.x + w / 2 + 1.7, F.y, F.z, { axis: "x", seg: light ? 40 : 40, ry: Math.PI });
  for (const x of [1.45, 2.95]) {
    pedestal(g, machine, F.x - x, F.y, F.z, 0.17, 0.5, 0.6, 20);
    box(g, concrete, 0.9, F.y - 0.6 - 1.2, 1.7, F.x - x, (F.y - 0.6 + 1.2) / 2, F.z, { r: 0.02 });
  }
  motor(g, machine, F.x - 5.6, F.y, F.z, 2.9, 0.85, 1, light ? 0 : 30);
  box(g, concrete, 2.9, F.y - 0.95 - 1.2, 2.3, F.x - 5.6, (F.y - 0.95 + 1.2) / 2, F.z, { r: 0.02 });
  box(g, machine, 1.9, 0.8, 1.5, F.x - 5.5, F.y + 1.25, F.z, { r: 0.04 });
  // Outlet with its damper, on the way to the filter.
  const out = v3(F.x, F.y + F.r * 1.5, F.z - F.r * 1.2);
  hopperPiece(g, casing, out, out.clone().add(v3(0, 1.7, 0)), v3(1, 0, 0), v3(0, 0, 1), w, F.r * 0.74, 1.35);
  const up = out.clone().add(v3(0, 1.6, 0));
  duct(g, casing, [up, up.clone().add(v3(0, 4.2, 0)), up.clone().add(v3(-8.5, 4.2, 0))], 1.35, { seg: light ? 10 : 28, flange: light ? 0 : 4 });
  for (const s of [-1, 1]) hbeam(g, girder, v3(up.x - 6.6, 0, up.z + s), v3(up.x - 6.6, up.y + 2.8, up.z + s), 0.3, 0.28, v3(1, 0, 0));
}

export const makePreheater = (options: PreheaterOptions = {}): Preheater => coarse(options.detail === "light", () => build(options));
function build({ open = false }: PreheaterOptions): Preheater {
  const group = new THREE.Group();
  const g = new THREE.Group();
  const light = isCoarse();
  const seg = light ? 10 : 30;
  const passers: Passer[] = STAGES.map(roundStage);
  passers.push((y) => (y > H.bottom && y < K.top ? [{ x: K.x, z: K.z, r: y < 20 ? 3.2 : K.r + 0.15 }] : []), (y) => (y < 20 ? [{ x: -37.6, z: 0, r: 3.3 }] : []));

  for (const s of STAGES) cyclone(g, s, open);
  calciner(g);
  chamber(g);

  const run = (points: V3[], r: number, flange = 4.5) => {
    duct(g, casing, points, r, { seg, flange: light ? 0 : flange });
    passers.push(along(points, r));
  };
  for (const { line, r } of RISERS) run(line, r);
  // C2's gas parts for the two top cyclones.
  run([roof(C2), C2.at.clone().setY(89.4)], C2.outlet);
  for (const s of [C1A, C1B]) {
    const end = inletOf(s);
    run([C2.at.clone().setY(88.5).add(v3(0.3, 0, Math.sign(s.at.z - 8) * 0.7)), end.clone().addScaledVector(s.heading, -1.6), end], C1A.outlet);
    run([roof(s), s.at.clone().setY(101.7), v3(-47.2, 101.7, s.at.z), v3(-52.6, 101.7, 7.4)], C1A.outlet);
  }
  run([v3(-51.2, 101.7, 7.4), v3(D.x, 101.7, D.z), v3(D.x, F.y, D.z), v3(F.x + 2.4, F.y, F.z)], D.r, 6);
  turn(g, casing, [[0.9, -1.0], [1.3, -0.7], [1.96, 0.5]], -51.4, 101.7, 7.4, { axis: "x", seg: 30, ry: Math.PI });
  // Down-comer ties, and trestles under the duct on the roof.
  for (const y of TOWER.floors) for (const e of [-1, 1]) hbeam(g, girder, v3(TOWER.x[0], y - 0.4, D.z + e * 2.15), v3(D.x - 1, y - 0.4, D.z + e * 2.15), 0.3, 0.2);
  for (const x of [-49.6, -58.5]) {
    // On the line of the duct, which runs askew to the down-comer.
    const z = 7.4 + ((D.z - 7.4) * Math.max(0, -51.2 - x)) / (-51.2 - D.x);
    for (const e of [-1.3, 1.3]) hbeam(g, girder, v3(x, 92.9, z + e), v3(x, 99.8, z + e), 0.24, 0.22, v3(1, 0, 0));
    hbeam(g, girder, v3(x, 99.6, z - 1.6), v3(x, 99.6, z + 1.6), 0.3, 0.2);
  }

  // Tertiary air, tangent to the calciner's cone, with the damper blade's drive.
  const inside = [v3(-33, 24.8, T.z), v3(-38.8, 25.5, T.z), v3(-38.8, 25.5, -1.6)];
  run(inside, T.r, 5);
  if (!light) {
    box(g, machine, 0.5, 3.4, 3.2, -35.2, 25.1, T.z, { r: 0.02 });
    motor(g, machine, -35.2, 27.3, T.z, 0.8, 0.22, 1, 14);
  }

  /* ---------- Meal ---------- */
  const flaps: THREE.Matrix4[] = [];
  for (const { line, r, flap, out } of PIPES) {
    flaps.push(mealPipe(g, line, r, 1, flap));
    passers.push(along(line, r + 0.25));
    if (out) splashBox(g, line.at(-1)!.clone(), out, r, line.at(-2)!);
  }
  // Raw meal from the elevator to the riser under the top stage.
  const feed = [v3(ELEVATOR.x + 0.6, 97.6, ELEVATOR.z), v3(-58.6, 93.4, 10.8), v3(-55.5, 88.0, 9.5)];
  duct(g, casing, feed, 0.26, { seg: light ? 6 : 14, bend: 0.6, steps: 2, flange: light ? 0 : 3 });
  passers.push(along(feed, 0.3));
  splashBox(g, feed.at(-1)!.clone(), v3(-1, 0, 0.45), 0.3, feed[1]!);

  g.add(makeTower(passers));
  fanStand(g);
  group.add(settle(g, { mudTop: 1.6, mudBottom: 0, mud: 0.5, dust: 0.9 }));

  /* ---------- What moves ---------- */
  const part = flapParts(MEAL);
  const blades = new THREE.InstancedMesh(part.geometry, part.material, flaps.length);
  blades.castShadow = blades.receiveShadow = true;
  blades.frustumCulled = false;
  group.add(blades);
  const arm = leverParts(MEAL);
  const levers = new THREE.InstancedMesh(arm.geometry, arm.material, flaps.length);
  levers.castShadow = levers.receiveShadow = true;
  levers.frustumCulled = false;
  group.add(levers);
  const shaft = new THREE.Group();
  cyl(shaft, forged, 0.16, 4.2, -2.2, 0, 0, { axis: "x", seg: 24 });
  add(shaft, machine, revolve([[0.17, -3.85], [0.42, -3.85], [0.42, -3.72], [0.24, -3.7], [0.24, -3.5], [0.17, -3.5]], 28));
  for (let i = 0; i < 8; i++) bolt(shaft, -3.72, 0.34 * Math.cos((i * TAU) / 8), 0.34 * Math.sin((i * TAU) / 8), "x", 0.04);
  const wheel = settle(shaft, { mud: 0, dust: 0 });
  wheel.position.set(F.x, F.y, F.z);
  group.add(wheel);

  const pose: PreheaterPose = { flaps: FLAPS.map(() => 0.3), fan: 0 };
  const [m, s, q] = [new THREE.Matrix4(), new THREE.Matrix4(), new THREE.Matrix4()];
  const set = (next: Partial<PreheaterPose>) => {
    Object.assign(pose, next);
    wheel.rotation.x = pose.fan;
    flaps.forEach((at, i) => {
      // The top stage's pipes are thinner, and so are their flaps.
      const k = i > 3 ? 0.38 / MEAL : 1;
      const angle = Math.min(FLAP_OPEN, Math.max(0, pose.flaps[i] ?? 0));
      blades.setMatrixAt(i, m.copy(at).multiply(q.makeRotationX(angle)).multiply(s.makeScale(k, k, k)));
      const [side, set] = LEVERS[i]!;
      levers.setMatrixAt(i, m.copy(at).multiply(q.makeRotationX(angle + set)).multiply(q.makeRotationZ(side < 0 ? Math.PI : 0)).multiply(s));
    });
    blades.instanceMatrix.needsUpdate = levers.instanceMatrix.needsUpdate = true;
  };
  set({});
  return { group, set };
}

/** Flaps swing with the meal: a slow surge down the tower and a quick flutter. `t` in seconds, `feed` from 0 to 1. */
export const flapsAt = (t: number, feed = 1) => FLAPS.map((_, i) => feed * (0.34 + 0.13 * Math.sin(t * 0.9 - i * 1.1) + 0.06 * Math.sin(t * 5.3 + i * 2.1)));

/** The studio's ways of looking: "open" and "light". */
export function exhibit(option: string) {
  const p = makePreheater({ open: option.includes("open"), detail: option.includes("light") ? "light" : "full" });
  p.group.position.x = 49;
  return { object: p.group, reach: 62, at: (t: number) => p.set({ flaps: flapsAt(t), fan: (t * F.rpm * TAU) / 60 }) };
}
