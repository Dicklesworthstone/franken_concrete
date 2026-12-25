/**
 * The booster of a ready-mix truck: an axle on two arms behind the frame. Two cylinders push on horns above the hinges,
 * press the tyres on the road, and lift part of the load off the axles in front of them. Pulled back they swing the axle up
 * behind the drum. Its wheels steer by themselves: the king pins lean, so that the tyres trail behind them.
 *
 * Sizes and their sources are in mixer-size.ts (`BOOSTER`). The layout follows US patents 6,938,716 (arms, cylinders
 * between frame and arms) and 4,195,856 (king pins with a tie rod, an accumulator that takes the bumps of the road).
 *
 * Everything is in the truck's frame: metres, y up, +z forward, +x to the driver's left.
 */
import * as THREE from "three";
import { bar, beam, box, cyl, mats, node, paint, prism, v3, type Lenses } from "./kit";
import { arch } from "./chassis";
import { ARM, ARM_DOWN, BOOSTER, MIXER, armsAt } from "./mixer-size";
import { copies, hoses, pipe, ram, round, weld, type Detail } from "./pump-parts";
import { WEAR, WHEEL, alu, brakeChamber, bright, chassis, lightWheels, sides, steerWheel, tape, turn } from "./running";

const { hinge, foot, horn, armX, axleX, axleY, axleZ, back } = BOOSTER;
const [HY, HZ] = hinge;
/** Where the king pins stand, and how far a wheel's stub axle reaches out to the hub. */
const PIN = 0.79;
const FRAME = MIXER.frameEnd - back;

export interface BoosterPose {
  /** 0 up behind the drum, 1 on the road. */
  down: number;
  /** How far the frame stands above its place at rest, over a point of the road, and how far its nose hangs. */
  ride: (x: number, z: number) => number;
  pitch: number;
  /** Height of the road under the tyres. */
  bump: number;
  /** Metres rolled forward, and the steer of its wheels. */
  distance: number;
  swing: number;
}

export function* boosterParts(body: THREE.Object3D, d: Detail, lens: Lenses, colour: string): Generator<void, (o: BoosterPose) => void> {
  const mat = paint(colour, { rough: 0.45, coat: 0.4 });

  /* What stays on the frame: hinge lugs, feet of the cylinders, oil block with its accumulator. */
  const fixed = new THREE.Group();
  for (const s of sides) {
    const x = s * armX;
    box(fixed, chassis, 0.016, 0.3, 0.52, s * (MIXER.frameX + 0.008), 0.83, FRAME + 0.26, { r: 0 });
    box(fixed, chassis, 0.2, 0.14, 0.17, s * 0.545, 0.73, HZ + 0.235, { r: 0.008 });
    for (const k of [-1, 1]) prism(fixed, chassis, round(d, [[HZ, HY, 0.072], [HZ + 0.19, 0.76, 0.05], [HZ + 0.19, 0.7, 0.045]]), 0.02, "zy", x + k * 0.074, { bevel: 0.002 });
    turn(fixed, mats.steel(), [[0, -0.1], [0.026, -0.1], [0.03, -0.095], [0.03, 0.095], [0.026, 0.1], [0, 0.1]], x, HY, HZ, { axis: "x", seg: d.seg(20) });
    box(fixed, chassis, 0.12, 0.22, 0.3, s * 0.5, 0.85, foot[1] + 0.02, { r: 0.006 });
    for (const k of [-1, 1]) prism(fixed, chassis, round(d, [[foot[1], foot[0], 0.052], [foot[1] + 0.12, 0.8, 0.04], [foot[1] - 0.09, 0.79, 0.04]]), 0.014, "zy", x + k * 0.047, { bevel: 0.002 });
    turn(fixed, mats.steel(), [[0, -0.068], [0.03, -0.066], [0.03, 0.066], [0, 0.068]], x, foot[0], foot[1], { axis: "x", seg: d.seg(20) });
    if (d.fine) for (const [y, z] of [[0.92, 0.1], [0.74, 0.1], [0.92, 0.42], [0.74, 0.42]] as const) cyl(fixed, bright, 0.014, 0.018, s * (MIXER.frameX + 0.022), y, FRAME + z, { axis: "x", seg: 6 });
    // Tail, stop and turn lamps of the truck itself, for the road with the axle up.
    box(fixed, chassis, 0.4, 0.13, 0.05, s * 0.9, 1.07, FRAME + 0.04, { r: 0.01 });
    bar(fixed, chassis, v3(s * 0.7, 1.07, FRAME + 0.06), v3(s * 0.44, 0.96, FRAME + 0.1), 0.02, d.seg(8));
    for (const [px, l] of [[0.78, lens.red], [0.9, lens.red], [1.02, lens.amber]] as const) {
      cyl(fixed, mats.black(), 0.055, 0.014, s * px, 1.07, FRAME + 0.01, { axis: "z", seg: d.seg(24) });
      cyl(fixed, l, 0.048, 0.016, s * px, 1.07, FRAME + 0.004, { axis: "z", seg: d.seg(24) });
    }
  }
  box(fixed, chassis, 2 * MIXER.frameX, 0.25, 0.016, 0, 0.87, FRAME, { r: 0 });
  // The oil's valve block between the rails, and the accumulator that lets the axle follow the road.
  const block = v3(0, 0.93, foot[1] + 0.36);
  box(fixed, chassis, 2 * MIXER.frameX - 0.02, 0.012, 0.3, 0, block.y - 0.065, block.z, { r: 0 });
  box(fixed, alu, 0.24, 0.11, 0.14, block.x, block.y, block.z, { r: 0.006 });
  turn(fixed, paint("#262a2d", { rough: 0.4, coat: 0.5 }), [[0, -0.17], [0.03, -0.17], [0.062, -0.14], [0.066, -0.11], [0.066, 0.1], [0.055, 0.145], [0.025, 0.165], [0, 0.168]], -0.29, block.y + 0.02, block.z, { axis: "z", seg: d.seg(28) });
  if (d.fine) {
    for (let i = 0; i < 3; i++) turn(fixed, bright, [[0, 0], [0.016, 0], [0.016, 0.035], [0.011, 0.04], [0.011, 0.06], [0, 0.06]], -0.07 + i * 0.07, block.y + 0.055, block.z, { seg: 12 });
    pipe(fixed, mats.steel(), d, [v3(-0.12, block.y + 0.02, block.z), v3(-0.18, block.y + 0.02, block.z), v3(-0.225, block.y + 0.02, block.z)], 0.009, 0, 8);
  }
  body.add(weld(d, fixed, WEAR));
  yield;

  /* The arms and everything on them, drawn with the axle on the road and hung on the hinges. */
  const arms = node(body, 0, HY, HZ);
  const g = new THREE.Group();
  g.position.set(0, -HY, -HZ);
  const [oy, oz] = armsAt(ARM_DOWN).horn;
  const along = (s: number, off = 0): [z: number, y: number] => [HZ - s * Math.cos(ARM_DOWN) + off * Math.sin(ARM_DOWN), HY + s * Math.sin(ARM_DOWN) + off * Math.cos(ARM_DOWN)];
  const seat = axleY + 0.07;
  for (const s of sides) {
    const x = s * armX;
    // A box bent from plate, deepest where the horn stands, then flat on the axle.
    prism(g, mat, [along(-0.02, -0.062), along(0.3, -0.085), along(0.75, -0.085), along(1.55, -0.04), [axleZ + 0.16, seat], [axleZ - 0.13, seat], [axleZ - 0.13, seat + 0.09], [axleZ + 0.16, seat + 0.1], along(1.55, 0.07), along(0.72, 0.09), along(0.3, 0.085), along(-0.02, 0.062)], 0.092, "zy", x, { bevel: 0.005 });
    turn(g, mat, [[0.031, -0.056], [0.074, -0.056], [0.074, 0.056], [0.031, 0.056]], x, HY, HZ, { axis: "x", seg: d.seg(28) });
    const [root, tip] = [along(0.52, 0.02), along(0.18, 0.02)];
    for (const k of [-1, 1]) prism(g, mat, round(d, [[oz, oy, 0.05], [tip[0], tip[1], 0.06], [root[0], root[1], 0.05]]), 0.012, "zy", x + k * 0.052, { bevel: 0.002 });
    turn(g, mats.steel(), [[0, -0.07], [0.029, -0.068], [0.029, 0.068], [0, 0.07]], x, oy, oz, { axis: "x", seg: d.seg(20) });
    // Clamped to the beam by four bolts and a plate below it.
    box(g, mat, 0.17, 0.022, 0.3, x, axleY - 0.077, axleZ, { r: 0.003 });
    if (d.fine) for (const dx of [-0.066, 0.066]) for (const dz of [-0.1, 0.1]) {
      cyl(g, bright, 0.01, 0.27, x + dx, axleY + 0.025, axleZ + dz, { seg: 8 });
      cyl(g, bright, 0.018, 0.02, x + dx, axleY - 0.097, axleZ + dz, { seg: 6 });
    }
  }
  yield;
  // The beam, its forks, and the king pins.
  box(g, chassis, 2 * PIN - 0.13, 0.135, 0.135, 0, axleY, axleZ, { r: 0.012 });
  for (const s of sides) {
    for (const k of [-1, 1]) prism(g, chassis, [[s * (PIN - 0.1), axleZ - 0.06], [s * (PIN + 0.05), axleZ - 0.05], [s * (PIN + 0.05), axleZ + 0.05], [s * (PIN - 0.1), axleZ + 0.06]].map(([a, b]): [number, number] => [a!, b!]), 0.035, "xz", 0, { bevel: 0.003 }).position.set(0, axleY + k * 0.085, 0);
    cyl(g, mats.steel(), 0.024, 0.24, s * PIN, axleY, axleZ, { seg: d.seg(18) });
    if (d.fine) cyl(g, bright, 0.032, 0.012, s * PIN, axleY + 0.112, axleZ, { seg: 18 });
    // Fender on two stays, and the beam that carries lamps and flaps behind the tyres.
    arch(g, d, s, axleZ, 0.82, 24, 158);
    for (const a of [55, 122]) {
      const [c, q] = [Math.cos((a * Math.PI) / 180), Math.sin((a * Math.PI) / 180)];
      bar(g, chassis, v3(s * 0.62, axleY + 0.06, axleZ + 0.03 * Math.sign(c)), v3(s * 0.66, axleY + 0.3, axleZ + c * 0.4), 0.017, d.seg(8));
      bar(g, chassis, v3(s * 0.66, axleY + 0.3, axleZ + c * 0.4), v3(s * 0.8, axleY + q * 0.59, axleZ + c * 0.59), 0.017, d.seg(8));
      bar(g, chassis, v3(s * 0.8, axleY + q * 0.588, axleZ + c * 0.588), v3(s * 1.16, axleY + q * 0.588, axleZ + c * 0.588), 0.014, d.seg(8));
    }
    beam(g, mat, v3(s * armX, seat + 0.05, axleZ - 0.1), v3(s * armX, 0.88, BAR + 0.02), 0.06, 0.08);
    // Flaps with a weight along the bottom.
    box(g, mats.hose(), 0.5, 0.6, 0.012, s * 0.97, 0.55, axleZ - BOOSTER.flaps, { r: 0 });
    if (d.fine) box(g, mats.chrome(), 0.49, 0.06, 0.004, s * 0.97, 0.29, axleZ - BOOSTER.flaps - 0.009, { r: 0 });
  }
  box(g, chassis, 2.36, 0.16, 0.05, 0, 0.92, BAR, { r: 0.01 });
  for (const s of sides) for (const [px, l] of [[0.72, lens.red], [0.86, lens.red], [1.0, lens.amber]] as const) {
    cyl(g, mats.black(), 0.06, 0.012, s * px, 0.92, BAR - 0.028, { axis: "z", seg: d.seg(26) });
    cyl(g, l, 0.052, 0.014, s * px, 0.92, BAR - 0.034, { axis: "z", seg: d.seg(26) });
  }
  if (d.fine) {
    for (const s of sides) tape(g, v3(s * 0.33 + 0.27, 0.87, BAR - 0.026), v3(s * 0.33 - 0.27, 0.87, BAR - 0.026), v3(0, 0, -1), false, 0.04);
    box(g, bright, 0.305, 0.152, 0.003, 0, 0.965, BAR - 0.0275, { r: 0 });
    box(g, paint("#e8e6dc"), 0.285, 0.132, 0.003, 0, 0.965, BAR - 0.0295, { r: 0 });
    // Brake air down each arm.
    for (const s of sides) pipe(g, mats.hose(), d, [v3(s * 0.49, HY + 0.02, HZ - 0.06), ...[0.4, 0.9, 1.5].map((k) => v3(s * 0.49, along(k, 0.03)[1], along(k, 0.03)[0])), v3(s * 0.6, axleY + 0.13, axleZ + 0.12)], 0.007, 0, 6);
  }
  const holder = new THREE.Group();
  holder.add(g);
  arms.add(weld(d, holder, WEAR, new THREE.Matrix4().makeTranslation(0, HY, HZ)));
  yield;

  /* A knuckle for each side with its wheel; the left one, which the right one is turned from. */
  const hub = new THREE.Group();
  box(hub, chassis, 0.09, 0.125, 0.12, PIN - axleX, 0, 0, { r: 0.012 });
  turn(hub, chassis, [[0, -0.18], [0.055, -0.18], [0.055, -0.1], [0.04, 0.1], [0, 0.1]], 0, 0, 0, { axis: "x", seg: d.seg(20) });
  if (d.fine) brakeChamber(hub, PIN - axleX + 0.02, 0.15, -0.06);
  const knuckles = copies(arms, weld(d, hub, WEAR), 2);
  const wheels = copies(arms, weld(d, d.fine ? steerWheel(d.seg(32)) : lightWheels(), WEAR), 2);
  // Steering arms reach back to the tie rod.
  const lever = new THREE.Group();
  prism(lever, chassis, round(d, [[0, 0, 0.036], [0, -0.27, 0.027]]), 0.026, "xz", 0, { bevel: 0.002 });
  const levers = copies(arms, weld(d, lever, WEAR), 2);
  const rod = node(arms);
  const tie = new THREE.Group();
  bar(tie, mats.steel(), v3(-PIN + 0.03, 0, 0), v3(PIN - 0.03, 0, 0), 0.017, d.seg(12));
  for (const s of sides) cyl(tie, chassis, 0.03, 0.06, s * (PIN - 0.03), 0.012, 0, { seg: d.seg(16) });
  rod.add(weld(d, tie, WEAR));
  yield;

  /* Cylinders between the frame and the horns, and their hoses. */
  const lift = ram(body, mats.dark(), d, { bore: BOOSTER.bore, rod: BOOSTER.rod, closed: 0.6, open: 1.03, eye: 0.074, pin: 0.029, axis: v3(1, 0, 0) }, WEAR, 2);
  const oil = d.fine ? hoses(body, mats.hose(), d, [{ r: 0.012, length: 0.62 }, { r: 0.012, length: 0.62 }]) : undefined;
  yield;

  const turnTo = new THREE.Object3D();
  let rolled = 0;
  return (o) => {
    // On the road the tyres stay where it is, whatever the frame does above them.
    const reach = Math.asin(Math.max(-0.6, Math.min(0.9, (axleY + o.bump - HY - o.ride(0, HZ)) / ARM))) - o.pitch;
    const angle = BOOSTER.up + (reach - BOOSTER.up) * o.down;
    arms.rotation.x = angle - ARM_DOWN;
    // A lifted wheel stands still.
    if (o.down > 0.98) rolled = o.distance / WHEEL.r;
    sides.forEach((s, i) => {
      const put = (to: (i: number, m: THREE.Matrix4) => void, x: number, roll: number, turned: boolean) => {
        const [c, q] = [Math.cos(o.swing), Math.sin(o.swing)];
        const out = x - PIN;
        turnTo.position.set(s * PIN + s * out * c, axleY - HY, axleZ - HZ - s * out * q);
        turnTo.rotation.set((turned ? -1 : 1) * roll, o.swing + (turned ? Math.PI : 0), 0, "YXZ");
        turnTo.updateMatrix();
        to(i, turnTo.matrix);
      };
      put(knuckles, axleX, 0, s < 0);
      put(wheels, axleX, rolled, s < 0);
      turnTo.position.set(s * PIN, axleY - HY - 0.03, axleZ - HZ);
      turnTo.rotation.set(0, o.swing, 0);
      turnTo.updateMatrix();
      levers(i, turnTo.matrix);
    });
    rod.position.set(-0.27 * Math.sin(o.swing), axleY - HY - 0.03, axleZ - HZ - 0.27 * Math.cos(o.swing));
    const at = armsAt(angle);
    sides.forEach((s, i) => {
      const [a, b] = [v3(s * armX, foot[0], foot[1]), v3(s * armX, at.horn[0], at.horn[1])];
      lift.set(a, b, i);
      if (!oil) return;
      const dir = b.clone().sub(a).normalize();
      oil.lay(i, { at: v3(s * 0.12, block.y, block.z - 0.02), along: v3(s, 0, 0) }, { at: a.clone().addScaledVector(dir, 0.17).add(v3(-s * 0.09, 0.02, 0)), along: v3(s, 0, 0) }, v3(0, -1, 0));
    });
  };
}
/** Place of the bar with lamps and flaps, along the truck. */
const BAR = axleZ - BOOSTER.flaps - 0.04;
