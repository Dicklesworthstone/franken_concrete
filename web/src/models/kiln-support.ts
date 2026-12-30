/**
 * What the kiln lies on: piers, bed plates, support rollers in their bearings, the hydraulic thrust roller, the walkway
 * between the piers and the fans that cool the shell. Drawn in the kiln frame, except the piers, which stand plumb.
 */
import * as THREE from "three";
import { mats, node, prism, v3 } from "./kit";
import { KILN, ROLLER_D, TILT, axisY, lineX } from "./kiln-dims";
import { THRUST_LEAN, THRUST_X } from "./kiln-shell";
import { RAD, TAU, add, bar, bolt, box, cagedLadder, concrete, cyl, flight, floor, forged, frame, handrail, hbeam, hoop, machine, motor, pedestal, revolve, settle, spoke, turn } from "./kiln-parts";

export const ROLLER_Y = -ROLLER_D * Math.cos(KILN.roller.at);
export const ROLLER_Z = ROLLER_D * Math.sin(KILN.roller.at);
const DROP = 0.55;
/** Rail level under the burner's axis. */
export const RAIL_Y = -1.55;
/** Under the bed plate, where the pier's grout begins. */
export const PIER_TOP = ROLLER_Y - DROP - 0.53;

/** Both rows of support rollers, one group for each side, and the thrust roller. Each turns about its own axis. */
export function makeRollers(tread: THREE.Material, side: THREE.Material, from: number, light: boolean) {
  const { r, width, journal, bearingX } = KILN.roller;
  const w = width / 2;
  const seg = 72;
  const row = () => {
    const g = new THREE.Group();
    for (const x of KILN.rings) {
      if (x < from + 1) continue;
      if (light) {
        hoop(g, tread, r - 0.14, r, x - w, x + w, 20);
        for (const e of [-1, 1]) turn(g, side, [[r - 0.14, w - 0.07], [journal, w - 0.07], [journal, bearingX + 0.44], [0, bearingX + 0.44]], x, 0, 0, { axis: "x", seg: 40, ry: e < 0 ? Math.PI : 0 });
        continue;
      }
      add(g, tread, revolve([[r - 0.015, x - w], [r, x - w + 0.015], [r, x + w - 0.015], [r - 0.015, x + w]], seg));
      for (const e of [-1, 1]) {
        const f = node(g, x, 0, 0, e < 0 ? { ry: Math.PI } : undefined);
        // Dished web between rim and hub, then the shaft with its thrust collar.
        add(f, side, revolve([[r - 0.015, w], [r - 0.13, w], [r - 0.16, w - 0.07], [journal + 0.2, w - 0.07], [journal + 0.17, w + 0.0], [journal + 0.05, w], [journal + 0.05, w + 0.03]], 48));
        add(f, tread, revolve([[journal + 0.05, w + 0.03], [journal, w + 0.03], [journal, bearingX + 0.42], [journal - 0.02, bearingX + 0.44], [0, bearingX + 0.44]], 36));
        for (let i = 0; i < 4; i++) {
          const s = spoke(f, (i * TAU) / 4 + 0.3, w - 0.07, 0.61);
          cyl(s, mats.black(), 0.055, 0.006, 0, 0, 0, { axis: "x", seg: 16 });
        }
        for (let i = 0; i < 6; i++) bolt(spoke(f, (i * TAU) / 6, bearingX + 0.44, 0.13), 0, 0, 0, "x", 0.022);
      }
    }
    return settle(g, { mud: 0, dust: 0.15 });
  };
  const near = new THREE.Group();
  near.add(row());
  near.position.set(0, ROLLER_Y, ROLLER_Z);
  const far = new THREE.Group();
  far.add(row());
  far.position.set(0, ROLLER_Y, -ROLLER_Z);

  const thrust = new THREE.Group();
  const { on, width: t } = KILN.thrust;
  const [a, b] = [on - t / 2, on + t / 2];
  const lean = Math.tan(THRUST_LEAN);
  const g = new THREE.Group();
  turn(g, tread, [[b * lean - 0.012, -b], [b * lean, -b + 0.012], [a * lean, -a - 0.012], [a * lean - 0.012, -a]], 0, 0, 0, { seg });
  turn(g, side, [[a * lean - 0.012, -a], [0.2, -a], [0.19, -a - 0.03], [0, -a - 0.03]], 0, 0, 0, { seg });
  turn(g, side, [[0.16, -b - 0.2], [0.16, -b], [b * lean - 0.012, -b]], 0, 0, 0, { seg });
  if (!light) for (let i = 0; i < 4; i++) cyl(g, mats.black(), 0.03, 0.006, 0.31 * Math.cos((i * TAU) / 4), -a + 0.001, 0.31 * Math.sin((i * TAU) / 4), { seg: 12 });
  thrust.add(settle(g, { mud: 0, dust: 0.1 }));
  const has = KILN.rings[KILN.thrust.ring]! > from + 1;
  thrust.visible = has;
  thrust.position.set(KILN.rings[KILN.thrust.ring]! + THRUST_X, 0, 0);

  // The housing that carries the thrust roller slides with it, on the end of the cylinder's rod.
  const carriage = new THREE.Group();
  carriage.visible = has;
  carriage.position.copy(thrust.position);
  const c = new THREE.Group();
  const top = ROLLER_Y - DROP;
  turn(c, machine, [[0.17, -b - 0.05], [0.33, -b - 0.05], [0.33, -b - 0.14], [0.27, -b - 0.17], [0.27, top + 0.22], [0.38, top + 0.2], [0.38, top + 0.12]], 0, 0, 0, { seg: light ? 24 : 32 });
  box(c, machine, 0.86, 0.12, 0.92, 0, top + 0.06, 0, { r: 0.015 });
  cyl(c, mats.chrome(), 0.06, 0.4, 0.46, top + 0.28, 0, { axis: "x", seg: 16 });
  for (let i = 0; i < 8; i++) bolt(c, 0.3 * Math.cos((i * TAU) / 8 + 0.4), -b - 0.05, 0.3 * Math.sin((i * TAU) / 8 + 0.4), "y", 0.02);
  carriage.add(settle(c, { mud: 0, dust: 0.4 }));
  return { near, far, thrust, carriage };
}

/** One bed plate with four bearings, adjusting screws, heat shields and holding-down bolts, in the kiln frame. */
function station(g: THREE.Object3D, x: number, thrust: boolean, light: boolean) {
  const { bearingX, journal } = KILN.roller;
  const top = ROLLER_Y - DROP;
  for (const e of [-1, 1]) {
    // Box girder under each line of bearings.
    box(g, machine, 0.78, 0.45, 6.5, x + e * bearingX, top - 0.225, 0, { r: 0.015 });
    if (light) {
      for (const s of [-1, 1]) box(g, machine, 0.7, 1.05, 1.1, x + e * bearingX, ROLLER_Y - 0.02, s * ROLLER_Z, { r: 0.12 });
      continue;
    }
    box(g, machine, 0.94, 0.045, 6.66, x + e * bearingX, top - 0.43, 0, { r: 0.006 });
    // Stiffeners on the outer face only: the roller runs close by the inner one.
    for (let z = -2.8; z <= 2.81; z += 0.8) box(g, machine, 0.018, 0.38, 0.075, x + e * (bearingX + 0.425), top - 0.22, z, { r: 0 });
    for (let z = -3.0; z <= 3.01; z += 1.2) {
      const bx = x + e * (bearingX + 0.43);
      cyl(g, forged, 0.032, 0.2, bx, top - 0.33, z, { seg: 8 });
      bolt(g, bx, top - 0.408, z, "y", 0.06);
    }
    for (const s of [-1, 1]) {
      pedestal(g, machine, x + e * bearingX, ROLLER_Y, s * ROLLER_Z, journal, 0.66, DROP);
      // Screw that sets the roller in or out, in its bracket.
      const z = s * (ROLLER_Z + 1.1);
      box(g, machine, 0.42, 0.3, 0.1, x + e * bearingX, top + 0.15, z, { r: 0.01 });
      for (const f of [-1, 1]) prism(g, machine, [[z, top], [z + s * 0.34, top], [z, top + 0.28]], 0.025, "zy", x + e * bearingX + f * 0.18, { bevel: 0 });
      cyl(g, forged, 0.038, 0.5, x + e * bearingX, top + 0.16, z + s * 0.02, { axis: "z", seg: 12 });
      bolt(g, x + e * bearingX, top + 0.16, z + s * 0.12, "z", 0.075, s);
      // Cooling water to and from the housing.
      bar(g, mats.galv(), v3(x + e * (bearingX + 0.2), ROLLER_Y - 0.25, s * (ROLLER_Z + 0.62)), v3(x + e * (bearingX + 0.2), top + 0.02, s * (ROLLER_Z + 0.98)), 0.017, 6);
      // Sheet that keeps the shell's heat off the bearing.
      const h = spoke(g, s > 0 ? Math.PI - KILN.roller.at : Math.PI + KILN.roller.at, x + e * (bearingX + 0.06), 3.17);
      box(h, mats.galv(), 0.74, 0.006, 1.5, 0, 0, 0, { r: 0 });
      for (const f of [-1, 1]) {
        box(h, mats.galv(), 0.74, 0.05, 0.006, 0, 0.025, f * 0.75, { r: 0 });
        bar(h, frame, v3(0.2, 0, f * 0.6), v3(0.12, 0.62, f * 0.2), 0.016, 5);
      }
    }
  }
  for (const z of [-3.05, -0.75, 0.75, 3.05]) box(g, machine, 2 * bearingX - 0.7, 0.4, 0.3, x, top - 0.24, z, { r: 0.01 });
  // Graphite blocks pressed on the treads, and the pan under each roller.
  if (!light)
    for (const s of [-1, 1]) {
      box(g, mats.galv(), 0.92, 0.012, 1.3, x, ROLLER_Y - 1.0, s * ROLLER_Z, { r: 0 });
      for (const e of [-1, 1]) box(g, mats.galv(), 0.92, 0.2, 0.012, x, ROLLER_Y - 0.9, s * ROLLER_Z + e * 0.65, { r: 0 });
      const q = spoke(g, 0, x, 0);
      q.position.set(x, ROLLER_Y, s * ROLLER_Z);
      q.rotation.x = s * 100 * RAD;
      box(q, mats.black(), 0.5, 0.16, 0.09, 0, KILN.roller.r + 0.082, 0, { r: 0.006 });
      box(q, machine, 0.6, 0.2, 0.14, 0, KILN.roller.r + 0.19, 0, { r: 0.008 });
      box(q, machine, 0.1, 0.1, 0.8, 0.0, KILN.roller.r + 0.26, s * 0.4, { r: 0.006 });
    }
  if (!thrust) return;
  // Guides for the thrust roller's carriage, and the cylinder that pushes the kiln uphill.
  const tx = x + THRUST_X;
  if (light) return;
  for (const s of [-1, 1]) box(g, machine, 1.9, 0.09, 0.1, tx + 0.45, top + 0.045, s * 0.54, { r: 0.008 });
  box(g, machine, 1.9, 0.05, 1.2, tx + 0.45, top - 0.02, 0, { r: 0.006 });
  turn(g, machine, [[0.0, 0.5], [0.15, 0.5], [0.15, 0.56], [0.125, 0.57], [0.125, 1.1], [0.15, 1.11], [0.15, 1.18], [0, 1.18]], tx, top + 0.28, 0, { axis: "x", seg: 28 });
  box(g, machine, 0.1, 0.5, 0.6, tx + 1.24, top + 0.25, 0, { r: 0.01 });
  for (const s of [-1, 1]) prism(g, machine, [[tx + 1.24, top], [tx + 1.4, top], [tx + 1.24, top + 0.45]], 0.03, "xy", s * 0.2, { bevel: 0 });
  // Hydraulic power pack beside it, with its hoses.
  const p = node(g, tx + 0.6, top - 0.45, 3.6);
  box(p, machine, 1.0, 0.5, 0.65, 0, 0.35, 0, { r: 0.02 });
  motor(p, machine, -0.1, 0.78, 0, 0.5, 0.13, 1, 14);
  turn(p, mats.red(), [[0, 0], [0.09, 0.02], [0.1, 0.06], [0.1, 0.5], [0.08, 0.58], [0.03, 0.6]], 0.38, 0.6, 0.15, { seg: 16 });
  for (const s of [-1, 1]) bar(g, mats.hose(), v3(tx + 0.75 + s * 0.2, top + 0.41, 0), v3(tx + 0.62 + s * 0.1, top + 0.1, 3.3), 0.016, 6);
}

export interface StandOptions {
  from: number;
  light: boolean;
  /** The side the walkway and the shell fans stand on. */
  fans: 1 | -1;
  /** Cut the piers off this far below their tops, and leave out what stands on the ground. */
  short?: number;
}
/** Bed plates and the rest that stands still, in the kiln frame. */
export function makeStands(o: StandOptions): THREE.Group {
  const g = new THREE.Group();
  KILN.rings.forEach((x, i) => x >= o.from + 1 && station(g, x, i === KILN.thrust.ring, o.light));
  if (o.short !== undefined) return g;

  // Walkway on the pier tops, split where the drive stands.
  const y = PIER_TOP + 0.35;
  const z = o.fans * 4.65;
  for (const [a, b] of [[12.4, 26.4], [40.4, 65.6]] as const) {
    for (const s of [-1, 1]) hbeam(g, frame, v3(a, y - 0.24, z + s * 0.55), v3(b, y - 0.24, z + s * 0.55), 0.4, 0.18);
    floor(g, b - a, 1.2, (a + b) / 2, y, z);
    if (o.light) continue;
    const span = 7;
    for (let k = a; k < b - 1; k += span / 4) bar(g, frame, v3(k, y - 0.3, z - 0.5), v3(Math.min(b, k + span / 4), y - 0.3, z + 0.5), 0.025, 4);
    for (const s of [-1, 1]) handrail(g, [v3(a, y, z + s * 0.58), v3(b, y, z + s * 0.58)]);
  }
  // Axial fans blowing on the shell over the sintering zone.
  const n = 9;
  for (let i = 0; i < n; i++) {
    const x = 45 + i * 2.35;
    const f = node(g, x, y, z);
    f.rotation.order = "YXZ";
    f.rotation.y = o.fans > 0 ? Math.PI : 0;
    if (!o.light) {
      for (const s of [-1, 1]) {
        box(f, frame, 0.06, 0.72, 0.08, s * 0.5, 0.36, 0, { r: 0.004 });
        box(f, frame, 0.06, 0.04, 0.8, s * 0.5, 0.02, 0, { r: 0.004 });
      }
    }
    const h = node(f, 0, 0.78, 0, { rx: -46 * RAD });
    turn(h, machine, [[0.44, -0.32], [0.5, -0.32], [0.46, -0.24], [0.46, 0.3], [0.31, 0.75], [0.3, 0.75], [0.45, 0.3], [0.45, -0.24]], 0, 0, 0, { axis: "z", seg: o.light ? 12 : 28 });
    if (o.light) continue;
    for (const k of [0.12, 0.2, 0.28, 0.36, 0.44]) {
      const ringed = hoop(h, mats.galv(), k - 0.004, k + 0.004, -0.004, 0.004, 24);
      ringed.rotation.y = Math.PI / 2;
      ringed.position.z = -0.34;
    }
    cyl(h, machine, 0.13, 0.36, 0, 0, -0.05, { axis: "z", seg: 14 });
    for (let k = 0; k < 6; k++) {
      const blade = node(h, 0, 0, 0.12, { rz: (k * TAU) / 6 });
      box(blade, mats.galv(), 0.15, 0.3, 0.012, 0, 0.28, 0, { r: 0, ry: 0.6 });
    }
  }
  return g;
}

/** From the kiln frame to the line's own, on the plane through the axis. */
const at = (x: number, y: number) => v3(lineX(x) + y * Math.sin(TILT), axisY(x) + y * Math.cos(TILT), 0);
/** Half the length and half the width of the deck round a pier's top, and the middle of its floor. */
const DECK = { w: 3.0, d: 5.15 } as const;
const deckOf = (ring: number) => at(ring, PIER_TOP + 0.34).add(v3(0, -0.42, 0));

/** Concrete piers, footings, decks, ladders and stairs, in the line's own frame with the ground at y = 0. */
export function makePiers(o: StandOptions): THREE.Group {
  const g = new THREE.Group();
  const block = (x0: number, x1: number, top: number, z0: number, z1: number, base = 0) => {
    const [a, b] = [at(x0, top), at(x1, top)];
    const lift = 2.4;
    for (let y = base; y < b.y - 0.1; y += lift) {
      const last = y + lift >= b.y - 0.3;
      const line: [number, number][] = last ? [[a.x, y], [b.x, y], [b.x, b.y], [a.x, a.y]] : [[a.x, y], [b.x, y], [b.x, y + lift], [a.x, y + lift]];
      prism(g, concrete, line, z1 - z0, "xy", (z0 + z1) / 2, { bevel: o.light ? 0 : 0.018 });
      if (last) break;
    }
  };
  for (const [i, x] of KILN.rings.entries()) {
    if (x < o.from + 1) continue;
    const top = PIER_TOP;
    const ground = o.short === undefined ? 0 : at(x, top).y - o.short;
    block(x - 1.85, x + 1.95, top, -4.05, 4.05, ground);
    if (o.short !== undefined) {
      // A table for the burner's rails, which stand on the firing floor when the hood is there.
      const [a, b] = [at(KILN.burner.tip + 7.2, RAIL_Y - 0.1), at(KILN.burner.tip + 17.2, RAIL_Y - 0.1)];
      prism(g, concrete, [[a.x, a.y - 0.4], [b.x, b.y - 0.4], [b.x, b.y], [a.x, a.y]], 3.2, "xy", 0.2, { bevel: 0.02 });
      for (const px of [a.x + 0.6, b.x - 0.6]) for (const z of [-1.0, 1.4]) box(g, concrete, 0.5, b.y - 0.38 - ground, 0.5, px, (b.y - 0.38 + ground) / 2, z, { r: 0.02 });
      continue;
    }
    box(g, concrete, 6.4, 0.9, 10.6, lineX(x), 0.1, 0, { r: 0.04 });
    // Deck round the pier top, carried on brackets.
    const c = deckOf(x);
    const { w, d } = DECK;
    const { y } = c;
    for (const s of [-1, 1]) {
      // The drive deck takes the uphill part of the middle pier's near side.
      const cutOff = i === 1 && s > 0 ? 1.45 : 0;
      floor(g, 2 * w - cutOff, d - 4.05, c.x + cutOff / 2, y, s * (4.05 + d) / 2);
      floor(g, w - 1.95, 8.1, c.x + s * (w + 1.95) / 2, y, 0);
      if (o.light) continue;
      for (const e of cutOff ? [0.1, 1] : [-1, 0, 1]) {
        const q = v3(c.x + e * 1.6, y - 0.12, s * 4.05);
        hbeam(g, frame, q, q.clone().setZ(s * d), 0.16, 0.1);
        bar(g, frame, v3(q.x, y - 1.0, s * 4.05), v3(q.x, y - 0.18, s * (d - 0.1)), 0.035, 6);
      }
    }
    const e = 0.03;
    handrail(g, [v3(c.x - w + e, y, -d + e), v3(c.x + w - e, y, -d + e), v3(c.x + w - e, y, d - e), v3(c.x - w + (i === 1 ? 1.5 : 1.2), y, d - e)], { near: true });
    handrail(g, [v3(c.x - w + e, y, i === 1 ? -3.7 : d - e), v3(c.x - w + e, y, -d + e)], { near: true });
    if (i !== 1) cagedLadder(g, c.x - w + 0.6, 0, y, d + 0.02, 0);
  }
  if (o.short === undefined) {
    // The scanner that reads the shell's temperature, on a mast across from the sintering zone.
    const s = node(g, 16, 0, -21);
    box(s, concrete, 1.2, 0.4, 1.2, 0, 0.1, 0, { r: 0.02 });
    bar(s, frame, v3(0, 0.3, 0), v3(0, 9.2, 0), 0.14, 10, 0.1);
    const head = node(s, 0, 9.5, 0, { rx: -0.2 });
    box(head, mats.white(), 0.5, 0.36, 0.62, 0, 0, 0, { r: 0.03 });
    box(head, mats.black(), 0.36, 0.1, 0.02, 0, 0.02, 0.312, { r: 0 });
    box(head, mats.galv(), 0.66, 0.02, 0.8, 0, 0.24, 0.02, { r: 0 });
    box(s, frame, 0.4, 0.6, 0.25, 0, 1.4, 0.24, { r: 0.02 });
    cagedLadder(s, 0, 0, 8.4, -0.45, Math.PI);
  }
  return g;
}

/** The deck that carries the drive, beside the middle pier. */
export function makeDriveDeck(light: boolean): THREE.Group {
  const g = new THREE.Group();
  const top = DECK_Y;
  const slab = (x0: number, x1: number, z0: number, z1: number) => {
    const [a, b] = [at(x0, top), at(x1, top)];
    prism(g, concrete, [[a.x, a.y - 0.55], [b.x, b.y - 0.55], [b.x, b.y], [a.x, a.y]], z1 - z0, "xy", (z0 + z1) / 2, { bevel: light ? 0 : 0.02 });
    return [a, b] as const;
  };
  const [a, b] = slab(26.4, 36.5, 0.75, 5.4);
  const [p, q] = slab(33.6, 36.5, -3.6, 0.75);
  for (const [x, z] of [[a.x + 0.6, 1.4], [a.x + 0.6, 4.8], [(a.x + b.x) / 2, 1.4], [(a.x + b.x) / 2, 4.8], [b.x - 0.6, 1.4], [b.x - 0.6, 4.8], [p.x + 0.5, -3.0], [q.x - 0.6, -3.0]] as const) {
    const y = a.y - 0.55 - (x - a.x) * Math.tan(TILT);
    box(g, concrete, 0.7, y, 0.7, x, y / 2, z, { r: 0.03 });
    box(g, concrete, 1.9, 0.7, 1.9, x, 0.1, z, { r: 0.03 });
  }
  const e = 0.08;
  const near = { near: true };
  handrail(g, [v3(a.x + 1.3, a.y - 1.3 * Math.tan(TILT), 5.4 - e), v3(b.x - e, b.y, 5.4 - e)], near);
  handrail(g, [v3(a.x + e, a.y, 5.4 - e), v3(a.x + e, a.y, 0.75 + e), v3(p.x, p.y, 0.75 + e)], near);
  // Stairs up from the yard in two flights, with a landing.
  const mid = a.y / 2;
  const z = 6.0;
  flight(g, v3(a.x + 11.2, 0, z), v3(a.x + 6.2, mid, z), 0.9, near);
  floor(g, 1.3, 1.0, a.x + 5.55, mid, z);
  flight(g, v3(a.x + 4.9, mid, z), v3(a.x + 0.75, a.y, z), 0.9, near);
  for (const x of [a.x + 6.1, a.x + 5.0]) for (const s of [-0.42, 0.42]) hbeam(g, frame, v3(x, 0, z + s), v3(x, mid - 0.05, z + s), 0.14, 0.14, v3(1, 0, 0));
  return g;
}
/** Top of the drive deck in the kiln frame. */
export const DECK_Y = -3.68;

/** Where lamps are clamped to the near railings: at a corner of each pier's deck, away from the ladders and the hood, and of the drive's. */
export const railLamps = () => [
  ...KILN.rings.map((ring, i) => deckOf(ring).add(v3(i === 2 ? -1.7 : DECK.w - 0.1, 0, DECK.d - 0.03))),
  at(26.4, DECK_Y).add(v3(0.08, 0, 5.32)),
];
