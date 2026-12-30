/**
 * The drive: a girth gear in two bolted halves on tangential spring plates, the pinion that runs with it, a gear coupling, a
 * three-stage reducer, the main motor with its brake, and the barring drive on the reducer's second input. Kiln frame.
 */
import * as THREE from "three";
import { mats } from "./kit";
import { PRESSURE_20, outline, spur, type GearSpec } from "./gears";
import { GEAR_R, KILN, PINION_R } from "./kiln-dims";
import { DECK_Y } from "./kiln-support";
import { isFar } from "./kiln-fuse";
import { ABOUT_X, RAD, TAU, add, bolt, box, cyl, forged, guard, hoop, machine, motor, pedestal, plain, revolve, settle, spoke, turn } from "./kiln-parts";

const { gear: G, pinion: P } = KILN;
const BACKLASH = 0.0012;
export const GIRTH: GearSpec = { teeth: G.teeth, module: G.module, pressure: PRESSURE_20, backlash: BACKLASH };
export const PINION: GearSpec = { teeth: P.teeth, module: G.module, pressure: PRESSURE_20, backlash: BACKLASH };
const CENTRE = GEAR_R + PINION_R;
export const PINION_Y = CENTRE * Math.cos(P.at);
export const PINION_Z = CENTRE * Math.sin(P.at);
/** Offset of the fast shaft from the pinion's. */
const FAST = 1.3;
export const FAST_Z = PINION_Z + FAST;
const RIM = 2.9;
const SEAT = 2.47;

/** Teeth and rim of the girth gear, drawn as strips so that no part of it is hidden waste. */
function toothed(face: number, light: boolean): THREE.BufferGeometry {
  const line = outline(GIRTH, isFar() ? 1 : 3);
  const pos: number[] = [];
  const quad = (...p: [number, number, number][]) => {
    for (const i of [0, 1, 2, 0, 2, 3]) pos.push(...p[i]!);
  };
  const h = face / 2;
  // The teeth's broken edges are too fine for a phone.
  const c = light ? 0 : 0.004;
  line.forEach((a, i) => {
    const b = line[(i + 1) % line.length]!;
    const [ra, rb] = [a.length(), b.length()];
    const [sa, sb] = [(ra - c) / ra, (rb - c) / rb];
    const [ia, ib] = [RIM / ra, RIM / rb];
    quad([a.x, a.y, -h + c], [b.x, b.y, -h + c], [b.x, b.y, h - c], [a.x, a.y, h - c]);
    for (const e of [1, -1]) {
      const [p, q] = e > 0 ? [a, b] : [b, a];
      const [sp, sq, ip, iq] = e > 0 ? [sa, sb, ia, ib] : [sb, sa, ib, ia];
      if (c) quad([p.x, p.y, e * (h - c)], [q.x, q.y, e * (h - c)], [q.x * sq, q.y * sq, e * h], [p.x * sp, p.y * sp, e * h]);
      quad([p.x * sp, p.y * sp, e * h], [q.x * sq, q.y * sq, e * h], [q.x * iq, q.y * iq, e * h], [p.x * ip, p.y * ip, e * h]);
    }
  });
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.computeVertexNormals();
  return g.applyMatrix4(ABOUT_X);
}

/** The girth gear, turning with the shell. */
export function makeGirthGear(tooth: THREE.Material, light: boolean): THREE.Group {
  const g = new THREE.Group();
  const x = G.x;
  const h = G.face / 2;
  add(g, tooth, toothed(G.face, light)).position.x = x;
  if (!light) {
    add(g, machine, revolve([[RIM, x + h], [RIM, x - h]], 128));
    for (const e of [-1, 1]) hoop(g, machine, RIM - 0.05, RIM + 0.002, x + e * (h - 0.025) - 0.025, x + e * (h - 0.025) + 0.025, 96);
  }
  // Each plate leaves its seat on the shell at a tangent and is pinned under the rim.
  const reach = Math.sqrt((RIM - 0.06) ** 2 - SEAT ** 2);
  const sweep = Math.acos(SEAT / (RIM - 0.06));
  const split = Math.PI / G.teeth;
  for (let i = 0; i < G.plates; i++) {
    const a = split - 5 * RAD + (i * TAU) / G.plates;
    const s = spoke(g, a, x, SEAT);
    box(s, machine, G.face * 0.86, 0.028, reach + 0.12, 0, 0.014, reach / 2 - 0.06, { r: 0 });
    if (light) continue;
    box(s, machine, G.face * 0.95, 0.035, 0.42, 0, -0.012, -0.03, { r: 0.004 });
    for (const e of [-0.18, 0, 0.18]) for (const z of [-0.13, 0.03]) bolt(s, e, 0.028, z, "y", 0.024);
    const l = spoke(g, a + sweep, x, RIM - 0.045);
    box(l, machine, G.face * 0.9, 0.09, 0.17, 0, 0, 0, { r: 0.008 });
    cyl(l, forged, 0.034, G.face * 0.98, 0, -0.02, 0, { axis: "x", seg: 14 });
  }
  if (!light)
    for (const a of [split, split + Math.PI]) {
      // The joint of the two halves: heavy flanges inside the rim, fitted bolts, and a line across the gear.
      const s = spoke(g, a, x, 0);
      for (const e of [-1, 1]) {
        box(s, machine, G.face * 0.98, 0.3, 0.07, 0, RIM - 0.13, e * 0.0365, { r: 0.006 });
        for (const px of [-0.19, 0, 0.19]) for (const py of [-0.07, -0.2]) bolt(s, px, RIM + py, e * 0.0715, "z", 0.03, e);
        for (const px of [-0.1, 0.1]) box(s, machine, 0.022, 0.2, 0.16, px, RIM - 0.1, e * 0.15, { r: 0 });
      }
      for (const e of [-1, 1]) box(s, mats.black(), 0.002, 0.15, 0.004, e * (h + 0.0006), RIM + 0.075, 0, { r: 0 });
    }
  return settle(g, { mud: 0, dust: 0.1 });
}

/** Pinion, its shaft and the coupling, about the shaft's own axis. Put the group at (gear x, PINION_Y, PINION_Z). */
export function makePinion(tooth: THREE.Material, light: boolean): THREE.Group {
  const g = new THREE.Group();
  add(g, tooth, spur(PINION, P.face, light ? { bore: 0.16 } : { bore: 0.16, chamfer: 0.005 }).applyMatrix4(ABOUT_X));
  turn(g, forged, [[0, -1.5], [0.15, -1.5], [0.15, -0.98], [0.17, -0.97], [0.17, -0.5], [0.21, -0.49], [0.21, -0.31], [0.17, -0.3], [0.17, 0.3], [0.21, 0.31], [0.21, 0.49], [0.17, 0.5], [0.17, 0.97], [0.15, 0.98], [0.15, 1.11], [0.14, 1.12], [0, 1.12]], 0, 0, 0, { axis: "x", seg: light ? 10 : 32 });
  // Gear coupling between pinion and reducer.
  turn(g, machine, [[0.16, -1.95], [0.25, -1.95], [0.25, -1.88], [0.33, -1.86], [0.33, -1.68], [0.43, -1.67], [0.43, -1.53], [0.33, -1.52], [0.33, -1.34], [0.25, -1.32], [0.25, -1.25], [0.16, -1.25]], 0, 0, 0, { axis: "x", seg: light ? 12 : 40 });
  if (!light)
    for (let i = 0; i < 14; i++) {
      const s = spoke(g, (i * TAU) / 14, 0, 0.38);
      bolt(s, -1.53, 0, 0, "x", 0.026);
      bolt(s, -1.67, 0, 0, "x", 0.026, -1);
    }
  return settle(g, { mud: 0, dust: 0.1 });
}

/** Everything on the motor's shaft: the flexible coupling with its brake disc, and the barring clutch. */
export function makeFastShaft(light: boolean): THREE.Group {
  const g = new THREE.Group();
  cyl(g, forged, 0.062, 5.1, -2.9, 0, 0, { axis: "x", seg: light ? 8 : 20 });
  turn(g, forged, [[0.07, -3.72], [0.34, -3.72], [0.34, -3.69], [0.07, -3.69]], 0, 0, 0, { axis: "x", seg: light ? 12 : 40 });
  if (light) return settle(g, { mud: 0, dust: 0 });
  turn(g, machine, [[0.063, -4.02], [0.12, -4.02], [0.12, -3.92], [0.185, -3.91], [0.185, -3.83], [0.063, -3.83]], 0, 0, 0, { axis: "x", seg: 32 });
  turn(g, machine, [[0.063, -3.8], [0.185, -3.8], [0.185, -3.73], [0.063, -3.73]], 0, 0, 0, { axis: "x", seg: 32 });
  for (let i = 0; i < 8; i++) {
    const s = spoke(g, (i * TAU) / 8, 0, 0.15);
    cyl(s, forged, 0.016, 0.14, -3.84, 0, 0, { axis: "x", seg: 8 });
    // Vent slots show the disc turning.
    cyl(spoke(g, ((i + 0.5) * TAU) / 8, 0, 0.26), mats.black(), 0.022, 0.034, -3.705, 0, 0, { axis: "x", seg: 12 });
  }
  return settle(g, { mud: 0, dust: 0 });
}

/** Bearings, reducer, motors, base frames and the gear guard with its near side taken off. */
export function makeDriveStand(light: boolean): THREE.Group {
  const g = new THREE.Group();
  const x = G.x;
  const [y, z] = [PINION_Y, PINION_Z];
  const seat = y - 0.5;
  for (const e of [-1, 1]) {
    if (light) box(g, machine, 0.42, 0.75, 0.7, x + e * 0.76, y - 0.1, z, { r: 0.1 });
    else pedestal(g, machine, x + e * 0.76, y, z, 0.17, 0.42, 0.5, 24);
    box(g, machine, 0.62, seat - DECK_Y, 1.16, x + e * 0.76, (seat + DECK_Y) / 2, z, { r: 0.012 });
    if (!light) for (const s of [-1, 1]) for (const f of [-1, 1]) box(g, machine, 0.09, seat - DECK_Y - 0.06, 0.02, x + e * 0.76 + f * 0.35, (seat + DECK_Y) / 2, z + s * 0.4, { r: 0 });
  }

  // Reducer: a split welded case with ribs, long towards the fast shaft. Its low end is rounded to clear the kiln.
  const w = 1.24;
  const rx = x - 1.98 - w / 2;
  const [z0, z1] = [z - 0.72, FAST_Z + 0.44];
  const half = (up: boolean): [number, number][] =>
    up
      ? [[z0, y + 0.02], [z1, y + 0.02], [z1, y + 0.3], [z1 - 0.14, y + 0.44], [z + 0.62, y + 0.7], [z - 0.15, y + 0.72], [z - 0.5, y + 0.52], [z0, y + 0.18]]
      : [[z0, y - 0.6], [z1, y - 0.6], [z1, y - 0.02], [z0, y - 0.02]];
  const prismZ = (line: [number, number][], width: number, at: number, bevel = 0.02) => {
    const s = new THREE.Shape(line.map(([a, b]) => new THREE.Vector2(a, b)));
    const e = new THREE.ExtrudeGeometry(s, { depth: width - 2 * bevel, bevelEnabled: bevel > 0, bevelSize: bevel, bevelOffset: -bevel, bevelThickness: bevel, bevelSegments: 1 });
    // Drawn in (z, y): turn the extrusion to run along -x.
    e.translate(0, 0, -(width - 2 * bevel) / 2).rotateY(-Math.PI / 2);
    add(g, machine, e).position.x = at;
  };
  prismZ(half(true), w, rx);
  prismZ(half(false), w, rx);
  box(g, machine, w + 0.16, 0.075, z1 - z0 + 0.14, rx, y, (z0 + z1) / 2, { r: 0.008 });
  box(g, machine, w + 0.2, 0.06, z1 - z0 + 0.2, rx, y - 0.62, (z0 + z1) / 2, { r: 0.008 });
  if (!light) {
    for (const e of [-1, 1]) {
      for (let k = 0; k < 8; k++) {
        const bz = z0 + 0.06 + (k * (z1 - z0 - 0.12)) / 7;
        bolt(g, rx + e * (w / 2 + 0.045), y + 0.037, bz, "y", 0.022);
        if (k % 2) box(g, machine, 0.05, 0.52, 0.025, rx + e * (w / 2 + 0.02), y - 0.32, bz, { r: 0 });
      }
      // Bearing covers of the four shafts.
      for (const [cz, r] of [[z, 0.36], [z + 0.62, 0.26], [z + 1.0, 0.19], [FAST_Z, 0.15]] as const) {
        turn(g, machine, [[r, 0], [r, 0.035], [r * 0.6, 0.04], [r * 0.55, 0.06], [0, 0.06]], rx + (e * w) / 2, y, cz, { axis: "x", seg: 28, ry: e < 0 ? Math.PI : 0 });
        for (let k = 0; k < 6; k++) bolt(g, rx + e * (w / 2 + 0.035), y + r * 0.8 * Math.cos((k * TAU) / 6 + 0.5), cz + r * 0.8 * Math.sin((k * TAU) / 6 + 0.5), "x", 0.014, e);
      }
    }
    // Inspection cover, breather, lifting eyes, oil gauge and cooler.
    box(g, machine, 0.62, 0.03, 0.44, rx, y + 0.735, z + 0.24, { r: 0.006, rx: 0.02 });
    for (const a of [-0.26, 0, 0.26]) for (const b of [-0.17, 0.17]) bolt(g, rx + a, y + 0.75, z + 0.24 + b, "y", 0.013);
    turn(g, mats.galv(), [[0.03, 0], [0.03, 0.06], [0.055, 0.065], [0.055, 0.12], [0.03, 0.14], [0, 0.14]], rx + 0.4, y + 0.55, z + 0.95, { seg: 16 });
    for (const a of [-0.45, 0.45]) {
      const eye = add(g, machine, new THREE.TorusGeometry(0.05, 0.015, 8, 18));
      eye.position.set(rx + a, y + 0.76, z - 0.1);
    }
  }
  box(g, machine, w + 0.5, y - 0.65 - DECK_Y, z1 - z0 + 0.4, rx, (y - 0.65 + DECK_Y) / 2, (z0 + z1) / 2, { r: 0.015 });

  // Main motor, brake caliper and coupling guard.
  const mx = x - 5.42;
  const r = 0.56;
  motor(g, machine, mx, y, FAST_Z, 2.3, r, 1, light ? 0 : 30);
  if (!light) {
    // Air-to-air cooler box on top of the motor.
    box(g, machine, 1.5, 0.5, 0.95, mx + 0.1, y + r + 0.27, FAST_Z, { r: 0.03 });
    for (let k = 0; k < 9; k++) box(g, mats.black(), 0.012, 0.03, 0.8, mx + 0.857, y + r + 0.09 + k * 0.045, FAST_Z, { r: 0 });
    for (const s of [-1, 1]) box(g, forged, 0.16, 0.2, 0.16, x - 3.705, y + 0.1, FAST_Z + s * 0.35, { r: 0.02 });
    box(g, machine, 0.14, y - DECK_Y - 0.1, 0.9, x - 3.705, (y + DECK_Y) / 2 - 0.14, FAST_Z, { r: 0.01 });
    add(g, guard, revolve([[0.23, x - 4.12], [0.23, x - 3.8], [0.225, x - 3.8], [0.225, x - 4.12]], 32, -Math.PI / 2 - 0.4, Math.PI + 0.8)).position.set(0, y, FAST_Z);
  }
  box(g, machine, 2.5, y - r * 1.12 - DECK_Y, 1.5, mx + 0.05, (y - r * 1.12 + DECK_Y) / 2, FAST_Z, { r: 0.015 });

  // Barring drive on the other end of the fast shaft: overrunning clutch, bevel gearmotor, its own base.
  const ax = x - 1.98;
  turn(g, guard, [[0.07, 0.02], [0.2, 0.02], [0.2, 0.34], [0.16, 0.36], [0.07, 0.36]], ax, y, FAST_Z, { axis: "x", seg: light ? 12 : 28 });
  box(g, machine, 0.42, 0.5, 0.42, ax + 0.6, y - 0.06, FAST_Z, { r: 0.05 });
  motor(g, machine, ax + 1.12, y, FAST_Z, 0.62, 0.17, -1, light ? 0 : 16);
  box(g, machine, 1.3, y - 0.31 - DECK_Y, 0.5, ax + 0.85, (y - 0.31 + DECK_Y) / 2, FAST_Z, { r: 0.012 });
  if (!light) {
    // Grease spray cabinet for the open gear, on a post.
    box(g, machine, 0.45, 0.6, 0.3, x + 1.0, DECK_Y + 1.35, z + 1.7, { r: 0.02 });
    box(g, machine, 0.08, 1.1, 0.08, x + 1.0, DECK_Y + 0.55, z + 1.7, { r: 0.006 });
    cyl(g, mats.red(), 0.19, 0.6, x + 1.35, DECK_Y + 0.3, z + 1.6, { seg: 20 });
  }

  // Guard: a sheet steel channel round the gear, left off where the pinion runs.
  const [ro, ri, hw, t] = [3.34, 2.72, 0.46, 0.008];
  const from = 172 * RAD;
  const span = 244 * RAD;
  // It is large and in the middle of the picture, and a phone would leave a third of the pieces asked for.
  const AROUND = light ? 140 : 90;
  add(g, guard, revolve([[ri, x - hw], [ro, x - hw], [ro, x + hw], [ri, x + hw], [ri, x + hw - t], [ro - t, x + hw - t], [ro - t, x - hw + t], [ri, x - hw + t], [ri, x - hw]], AROUND, from, span));
  for (let k = 0; k <= 12; k++) {
    const a = from + (span * k) / 12;
    const joint = k % 4 === 0;
    const s = spoke(g, a, x, 0);
    for (const e of [-1, 1]) {
      box(s, guard, joint ? 0.06 : 0.045, ro - ri + 0.02, joint ? 0.02 : 0.008, e * (hw + 0.024), (ro + ri) / 2, 0, { r: 0 });
      if (joint && !light) for (let q = 0; q < 4; q++) bolt(s, e * (hw + 0.028), ri + 0.08 + q * 0.16, 0.012, "z", 0.014);
    }
    box(s, guard, 2 * hw + 0.09, 0.05, joint ? 0.02 : 0.008, 0, ro + 0.02, 0, { r: 0 });
  }
  for (const e of [-1, 1]) add(g, guard, revolve([[ri, x + e * hw - 0.02], [ri + 0.03, x + e * hw - 0.02], [ri + 0.03, x + e * hw + 0.02], [ri, x + e * hw + 0.02], [ri, x + e * hw - 0.02]], AROUND, from, span));
  // Legs down to the deck.
  for (const [a, s] of [[186, 1], [222, -1]] as const) {
    const [py, pz] = [ro * Math.cos(a * RAD), ro * Math.sin(a * RAD)];
    for (const e of [-1, 1]) box(g, guard, 0.1, Math.max(0.1, py - DECK_Y), 0.1, x + e * hw, (py + DECK_Y) / 2, pz + s * 0.02, { r: 0.006 });
  }
  return g;
}

/** Tooth material shared by gear and pinion: ground flanks under a film of open-gear grease. */
export const toothSteel = plain(new THREE.MeshStandardMaterial({ color: "#7e7f7d", metalness: 0.92, roughness: 0.3, name: "gear teeth" }));
export const PINION_AT = P.at;
