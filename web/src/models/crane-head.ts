/**
 * The top of the tower crane: the ring support pinned to the mast, the toothed slewing ring and the reducers that walk
 * round it, the pivot, and the counter-jib with its ballast and tail.
 *
 * Metres, in the frame that slews: y = 0 is the top of the mast and the jib points along +z.
 */
import * as THREE from "three";
import { outline, planetPhase, ringPhase, type GearSpec } from "./gears";
import { bar, beacon, bottle, box, cyl, mats, node, paint, rail, tube, v3, type Lenses } from "./kit";
import { CRANE, JIB, SLEW } from "./crane-size";
import { pinSteel, yellow } from "./crane-mast";
import { TAU, angle, bars, bolt, flat, member, rect, sides, slab, wide, type XY } from "./crane-steel";
import { Solid, at as place } from "./solid";

const C = CRANE.chordY;
const Y = v3(0, 1, 0);
const Z = v3(0, 0, 1);
const X = v3(1, 0, 0);
/** Where the ring stands, and the underside of the pivot. */
const RING_Y = 0.6;
const CENTRES = ((SLEW.ring.teeth + SLEW.pinion.teeth) * SLEW.ring.module) / 2;

/** Lays a gear drawn about z so that its axis is y and its first tooth points along +z, turning towards +x. */
const upright = new THREE.Matrix4().makeBasis(v3(0, 0, 1), v3(1, 0, 0), v3(0, 1, 0));
function gear(spec: GearSpec, face: number, bore: number, flank: number): THREE.BufferGeometry {
  const shape = new THREE.Shape(outline(spec, flank));
  if (bore) shape.holes.push(new THREE.Path().absarc(0, 0, bore, 0, TAU, true));
  const g = new THREE.ExtrudeGeometry(shape, { depth: face, bevelEnabled: false, curveSegments: 40 });
  return g.translate(0, 0, -face / 2);
}

/** The part of the head that does not turn: the ring support and the outer ring with its teeth. */
export function ringSupport(fine: boolean): THREE.Group {
  const g = new THREE.Group();
  const steel = yellow();
  const [R, y] = [0.9, 0.4];
  // An eight-sided box: its corners have to pass behind the cab.
  const plan: XY[] = [[R, 0.66], [0.66, R], [-0.66, R], [-R, 0.66], [-R, -0.66], [-0.66, -R], [0.66, -R], [R, -0.66]];
  const sidesOf = fine ? 32 : 8;
  const bore = Array.from({ length: sidesOf }, (_, i): XY => [Math.cos((i / sidesOf) * TAU) * 0.55, Math.sin((i / sidesOf) * TAU) * 0.55]);
  flat(g, steel, plan, 0.31, v3(0, y, 0), X, Z, [bore]);
  for (const s of sides)
    for (const t of sides) {
      slab(g, steel, 0.17, 0.34, 0.17, s * 0.735, 0.12, t * 0.735);
      if (fine) for (const [dy, a] of [[0.06, X], [0.16, Z]] as const) bolt(g, pinSteel, v3(s * 0.735, dy, t * 0.735), a, 0.24, 0.024, 10);
    }
  cyl(g, steel, 0.705, 0.05, 0, 0.535, 0, { seg: fine ? 48 : 16 });
  if (!fine) {
    cyl(g, pinSteel, 0.7, 0.07, 0, RING_Y, 0, { seg: 20 });
    return g;
  }
  for (const s of sides)
    for (let i = 0; i < 4; i++) {
      const o = -0.45 + i * 0.3;
      flat(g, steel, [[-0.13, 0], [0.13, 0], [0.13, 0.27], [-0.13, 0.27]], 0.012, v3(o, 0.265, s * (R + 0.006)), X, Y);
      flat(g, steel, [[-0.13, 0], [0.13, 0], [0.13, 0.27], [-0.13, 0.27]], 0.012, v3(s * (R + 0.006), 0.265, o), Z, Y);
    }
  const ring = new THREE.Mesh(gear(SLEW.ring, SLEW.face, 0.632, 3).applyMatrix4(upright), gearSteel);
  ring.position.y = RING_Y;
  g.add(ring);
  for (let i = 0; i < 42; i++) {
    const a = (i / 42) * TAU;
    cyl(g, pinSteel, 0.0155, 0.018, Math.sin(a) * 0.658, RING_Y + SLEW.face / 2 + 0.008, Math.cos(a) * 0.658, { seg: 6 });
  }
  return g;
}
const gearSteel = new THREE.MeshStandardMaterial({ name: "greased", color: "#7f7a6c", metalness: 0.9, roughness: 0.34 });

export interface Reducer {
  /** Turns the pinion, the planets and the motor for a slewed angle. */
  set(slew: number): void;
}
/**
 * The two slewing reducers: brake motor on top, three planetary stages in one housing, and the pinion below the plate.
 * With `open` the housings are cut away and the stages show.
 */
export function reducers(parent: THREE.Object3D, fine: boolean, open: boolean): Reducer {
  const { sun, planet, ring, planets } = SLEW.stage;
  const moving: ((slew: number) => void)[] = [];
  const m = 0.0034;
  const spec = (teeth: number, internal = false): GearSpec => ({ teeth, module: m, pressure: SLEW.ring.pressure, internal, backlash: 0.0002 });
  const H = 0.13;
  for (const at of SLEW.at) {
    const g = node(parent, Math.sin(at) * CENTRES, 0, Math.cos(at) * CENTRES);
    const pinion = new THREE.Mesh(gear(SLEW.pinion, SLEW.face + 0.012, 0, fine ? 5 : 1).applyMatrix4(upright), gearSteel);
    pinion.position.y = RING_Y;
    pinion.castShadow = true;
    g.add(pinion);
    if (fine) {
      const neck = new THREE.Mesh(new THREE.CylinderGeometry(0.043, 0.05, 0.07, 20), gearSteel);
      neck.position.y = 0.07;
      pinion.add(neck);
    }
    moving.push((slew) => (pinion.rotation.y = planetPhase(SLEW.ring.teeth, SLEW.pinion.teeth, at, -slew)));
    if (!open || !fine) continue;

    const [low, hot] = [0.76, new Solid()];
    // Half of the housing, and its toothed bore.
    hot.frame.copy(place(0, low, 0)).multiply(upright);
    // It is open on the side away from the pivot, and its teeth stand where the planets need them.
    const cut = 1.35;
    const phase = ringPhase(planet, ring, 0, planetPhase(sun, planet, 0, 0));
    const round = (x: number, y: number) => (((Math.atan2(y, x) + phase - at) % TAU) + 2 * TAU) % TAU;
    const wall = new THREE.Shape().absarc(0, 0, 0.145, at + cut, at + TAU - cut, false);
    const teeth = outline(spec(ring, true), 4)
      .map((p) => ({ a: round(p.x, p.y), r: Math.hypot(p.x, p.y) }))
      .filter((p) => p.a > cut && p.a < TAU - cut)
      .sort((p, q) => q.a - p.a);
    for (const p of teeth) wall.lineTo(Math.cos(p.a + at) * p.r, Math.sin(p.a + at) * p.r);
    hot.add(new THREE.ExtrudeGeometry(wall, { depth: H * SLEW.stages, bevelEnabled: false, curveSegments: 40 }), "casting");
    hot.mesh(g);
    for (let k = 0; k < SLEW.stages; k++) {
      // The motor drives the topmost sun; each carrier is the next sun down.
      const y = low + H * (SLEW.stages - 1 - k) + H / 2;
      const axis = node(g, 0, y, 0);
      const s = new Solid().add(gear(spec(sun), H - 0.03, 0.008, 5), "ground", upright).add(new THREE.CylinderGeometry(0.018, 0.018, H, 18), "steel").mesh(axis);
      const carrier = new Solid().add(new THREE.CylinderGeometry(0.1, 0.1, 0.012, 36), "dark", place(0, -H / 2 + 0.009, 0));
      for (let p = 0; p < planets; p++) {
        const a = (p / planets) * TAU;
        const r = ((sun + planet) * m) / 2;
        carrier.add(new THREE.CylinderGeometry(0.012, 0.012, H - 0.02, 16), "steel", place(Math.sin(a) * r, 0, Math.cos(a) * r));
      }
      const arm = carrier.mesh(axis);
      const wheels = Array.from({ length: planets }, (_, p) => {
        const a = (p / planets) * TAU;
        const r = ((sun + planet) * m) / 2;
        const w = new Solid().add(gear(spec(planet), H - 0.045, 0.013, 5), "ground", upright).mesh(arm);
        w.position.set(Math.sin(a) * r, 0, Math.cos(a) * r);
        return { w, a };
      });
      const step = 1 + ring / sun;
      const reduce = step ** (SLEW.stages - 1 - k);
      moving.push((slew) => {
        const out = (slew * SLEW.ring.teeth) / SLEW.pinion.teeth;
        const c = out * reduce;
        const driven = c * step;
        s.rotation.y = driven;
        arm.rotation.y = c;
        // Within the carrier the sun is seen to turn by the difference.
        for (const { w, a } of wheels) w.rotation.y = planetPhase(sun, planet, a, driven - c);
      });
    }
  }
  return { set: (slew) => moving.forEach((f) => f(slew)) };
}
/** The still parts of the reducers: plates, housings, brakes and motors. */
function reducerBody(g: THREE.Object3D, at: number, open: boolean) {
  const n = node(g, Math.sin(at) * CENTRES, 0, Math.cos(at) * CENTRES, { ry: at });
  const grey = paint("#59646a", { rough: 0.5, dustAmount: 0.6 });
  const steel = yellow();
  flat(n, steel, [[-0.2, -0.3], [0.2, -0.3], [0.19, 0.06], [0.1, 0.17], [-0.1, 0.17], [-0.19, 0.06]], 0.035, v3(0, 0.72, 0), X, Z);
  for (const s of sides) flat(n, steel, [[-0.3, 0], [0.05, 0], [-0.3, 0.34]], 0.016, v3(s * 0.185, 0.735, 0), Z, Y);
  if (!open) {
    cyl(n, grey, 0.15, 0.03, 0, 0.752, 0, { seg: 28 });
    for (let k = 0; k < 3; k++) {
      cyl(n, grey, 0.137, 0.118, 0, 0.826 + k * 0.13, 0, { seg: 28 });
      cyl(n, grey, 0.148, 0.014, 0, 0.892 + k * 0.13, 0, { seg: 28 });
    }
    for (let i = 0; i < 12; i++) bolt(n, pinSteel, v3(Math.sin((i * TAU) / 12) * 0.142, 0.892, Math.cos((i * TAU) / 12) * 0.142), Y, 0.03, 0.0045);
  }
  for (let i = 0; i < 12; i++) cyl(n, pinSteel, 0.011, 0.014, Math.sin((i * TAU) / 12) * 0.134, 0.772, Math.cos((i * TAU) / 12) * 0.134, { seg: 6 });
  const top = 0.76 + 0.39;
  cyl(n, grey, 0.115, 0.05, 0, top + 0.025, 0, { seg: 26 });
  cyl(n, grey, 0.088, 0.26, 0, top + 0.18, 0, { seg: 24 });
  for (let i = 0; i < 20; i++) slab(n, grey, 0.004, 0.24, 0.024, Math.sin((i * TAU) / 20) * 0.098, top + 0.18, Math.cos((i * TAU) / 20) * 0.098, (i * TAU) / 20);
  cyl(n, mats.dark(), 0.104, 0.1, 0, top + 0.36, 0, { seg: 24 });
  cyl(n, mats.dark(), 0.086, 0.02, 0, top + 0.415, 0, { seg: 24 });
  slab(n, grey, 0.1, 0.09, 0.08, 0, top + 0.2, 0.13);
  tube(n, mats.hose(), [v3(0, top + 0.2, 0.17), v3(0.05, top + 0.05, 0.24), v3(0.16, 0.95, 0.1), v3(0.2, 0.8, -0.2)], 0.009, { radial: 6, seg: 16 });
}

/** The pivot that stands on the ring, with the platform round it and the switch cabinet behind. */
export function pivot(fine: boolean, open: boolean): THREE.Group {
  const g = new THREE.Group();
  const steel = yellow();
  const base = RING_Y + SLEW.face / 2;
  const top = C - 0.31;
  if (!fine) {
    cyl(g, steel, 0.6, top - base, 0, (top + base) / 2, 0, { seg: 14 });
  } else {
    // The tube has a doorway behind, where the climber steps off the mast's ladder.
    const door = 0.5;
    const shell = new THREE.CylinderGeometry(0.6, 0.6, top - base, 44, 1, true, Math.PI + door, TAU - 2 * door);
    const m = new THREE.Mesh(shell, steel);
    m.position.y = (top + base) / 2;
    g.add(m);
    const inside = new THREE.Mesh(new THREE.CylinderGeometry(0.584, 0.584, top - base, 44, 1, true, Math.PI + door, TAU - 2 * door), steel);
    inside.position.copy(m.position);
    flip(inside.geometry);
    g.add(inside);
    for (const s of sides) flat(g, steel, [[0, base], [0.07, base], [0.07, top], [0, top]], 0.02, v3(Math.sin(Math.PI + s * door) * 0.57, 0, Math.cos(Math.PI + s * door) * 0.57), v3(Math.sin(Math.PI + s * door), 0, Math.cos(Math.PI + s * door)), Y);
    cyl(g, steel, 0.632, 0.035, 0, base + 0.02, 0, { seg: 48 });
    for (let i = 0; i < 42; i++) {
      const a = (i / 42) * TAU;
      if (Math.abs(a - Math.PI) < door) continue;
      cyl(g, pinSteel, 0.0155, 0.02, Math.sin(a) * 0.6155, base + 0.047, Math.cos(a) * 0.6155, { seg: 6 });
    }
    for (let i = 0; i < 12; i++) {
      const a = ((i + 0.5) / 12) * TAU;
      flat(g, steel, [[0, 0], [0.03, 0], [0.03, 0.05], [0, 0.2]], 0.012, v3(Math.sin(a) * 0.6, base + 0.037, Math.cos(a) * 0.6), v3(Math.sin(a), 0, Math.cos(a)), Y);
    }
  }
  // The head: a stiff frame under both jibs, with a pair of lugs at each corner.
  cyl(g, steel, 0.68, 0.04, 0, top + 0.01, 0, { seg: fine ? 44 : 14 });
  const beam = CRANE.jibFoot;
  for (const s of sides) {
    member(g, steel, rect(0.16, 0.26), v3(s * 0.47, C - 0.16, -beam - 0.02), v3(s * 0.47, C - 0.16, beam + 0.02), Y);
    member(g, steel, rect(0.14, 0.24), v3(-0.39, C - 0.16, s * (beam - 0.07)), v3(0.39, C - 0.16, s * (beam - 0.07)), Y);
    for (const q of sides)
      for (const o of sides) flat(g, steel, [[-0.12, -0.18], [0.1, -0.18], [0.12, 0], [0.06, 0.08], [-0.06, 0.08], [-0.12, 0]], 0.025, v3(s * 0.47 + o * 0.078, C, q * beam), Z, Y);
    for (const q of sides) if (fine) bolt(g, pinSteel, v3(s * 0.47, C, q * beam), X, 0.24, 0.032, 12);
  }
  if (!fine) {
    for (const at of SLEW.at) cyl(g, mats.dark(), 0.13, 0.85, Math.sin(at) * CENTRES, 1.17, Math.cos(at) * CENTRES, { seg: 7 });
    slab(g, paint("#d5d3ca"), 1.0, 1.05, 0.42, 0, 1.27, -1.05);
    return g;
  }
  for (const at of SLEW.at) reducerBody(g, at, open);

  // Ladder inside, going on up to the doorway.
  const zinc = mats.galv();
  for (const s of sides) member(g, zinc, rect(0.02, 0.05), v3(s * 0.2, 0.2, 0.3), v3(s * 0.2, C - 0.4, 0.3), X);
  for (let i = 0; i < 6; i++) bar(g, zinc, v3(-0.2, 0.4 + i * 0.28, 0.3), v3(0.2, 0.4 + i * 0.28, 0.3), 0.013, 6);

  // Gangway: behind the pivot, and along the driver's side to the cab door.
  const y = 0.74;
  bars(g, zinc, 2.06, 0.62, 0.34, y, -1.02, "z", 0.045, 0.12);
  bars(g, zinc, 0.62, 1.75, 1.06, y, 0.18, "z", 0.045, 0.12);
  for (const x of [-0.6, 0.6]) member(g, steel, rect(0.07, 0.09), v3(x, y - 0.08, -0.3), v3(x, y - 0.08, -1.33), Y);
  for (const z of [-0.6, 0.1, 0.8]) member(g, steel, rect(0.07, 0.09), v3(0.5, y - 0.08, z), v3(1.37, y - 0.08, z), Y);
  rail(g, zinc, [v3(1.37, y, 1.05), v3(1.37, y, -1.33), v3(0.62, y, -1.33)], { h: 1.08, r: 0.017, posts: 0.8, toe: zinc });
  rail(g, zinc, [v3(-0.69, y, -0.74), v3(-0.69, y, -1.33)], { h: 1.08, r: 0.017, toe: zinc });
  // Switch cabinet with its fan, isolator and cable gland plate.
  const box1 = node(g, -0.04, y, -1.18, { ry: Math.PI });
  const pale = paint("#d5d3ca", { rough: 0.42, dustAmount: 0.7 });
  box(box1, pale, 1.2, 1.1, 0.34, 0, 0.6, 0, { r: 0.012 });
  slab(box1, pale, 1.26, 0.03, 0.42, 0, 1.17, 0.02);
  for (const x of [-0.3, 0.3]) {
    slab(box1, pale, 0.58, 1.02, 0.014, x, 0.6, 0.176);
    slab(box1, mats.black(), 0.022, 0.13, 0.03, x + 0.22, 0.64, 0.19);
  }
  for (let i = 0; i < 7; i++) slab(box1, mats.dark(), 0.24, 0.012, 0.012, -0.32, 0.92 + i * 0.022, 0.186, 0, 0.5);
  cyl(box1, mats.red(), 0.03, 0.035, 0.36, 0.95, 0.2, { axis: "z", seg: 14 });
  for (let i = 0; i < 4; i++) tube(g, mats.hose(), [v3(-0.4 + i * 0.09, y + 0.06, -1.05), v3(-0.36 + i * 0.09, y - 0.05, -0.85), v3(-0.2 + i * 0.05, y + 0.05, -0.7), v3(-0.15 + i * 0.05, 1.5, -0.64), v3(-0.3 + i * 0.03, C + 0.05, -0.55)], 0.013, { radial: 6, seg: 20 });
  bottle(g, mats.red(), mats.black(), 1.22, y, -1.18, 0.5, 0.075);
  return g;
}
function flip(g: THREE.BufferGeometry) {
  const i = g.index!;
  for (let k = 0; k < i.count; k += 3) {
    const a = i.getX(k + 1);
    i.setX(k + 1, i.getX(k + 2));
    i.setX(k + 2, a);
  }
  g.computeVertexNormals();
}

/** Heights of the counter-jib's lower and upper edges at `z`, over the chords. */
const under = (z: number) => (z > -10.7 ? 0.28 * ((-z - 0.95) / 9.75) : 0.28 + 0.59 * ((-z - 10.7) / 3.4));
const over = (z: number) => (z > -10.7 ? 0.42 + 0.51 * ((-z - 0.95) / 9.75) : 1.21 + 0.13 * ((-z - 10.7) / 3.4));

export function counterJib(fine: boolean, lens: Lenses): THREE.Group {
  const g = new THREE.Group();
  const steel = yellow();
  const zinc = mats.galv();
  const [near, box0, box1, end] = [-0.9, -10.7, -14.1, -CRANE.tail];
  const side = 0.53;
  const roof = JIB[0]!.h0;
  const p = (x: number, y: number, z: number) => v3(x, C + y, z);

  /* The upright frame over the pivot, and the link from its top to the jib's upper chord. */
  for (const s of sides) {
    member(g, steel, rect(0.13, 0.2), p(s * 0.47, 0.02, -0.76), p(s * 0.47, roof + 0.14, -0.8), X, fine);
    member(g, steel, rect(0.13, 0.17), p(s * 0.47, 0.17, -0.7), p(s * 0.47, 0.13, 0.62), Y, fine);
    member(g, steel, rect(0.12, 0.17), p(s * 0.47, roof - 0.06, -0.72), p(s * 0.47, 0.16, 0.56), Y, fine);
    if (fine) {
      flat(g, steel, [[-0.72, roof - 0.42], [-0.42, roof - 0.52], [-0.55, roof], [-0.72, roof]], 0.02, p(s * 0.47, 0, 0), Z, Y);
      flat(g, steel, [[-0.7, 0.22], [-0.35, 0.22], [-0.7, 0.6]], 0.02, p(s * 0.47, 0, 0), Z, Y);
      flat(g, steel, [[0.2, 0.2], [0.55, 0.2], [0.3, 0.55]], 0.02, p(s * 0.47, 0, 0), Z, Y);
    }
    flat(g, steel, [[-0.86, roof - 0.07], [0.5, roof - 0.09], [0.78, roof - 0.06], [0.8, roof + 0.05], [0.72, roof + 0.08], [-0.86, roof + 0.1]], 0.03, p(s * 0.082, 0, 0), Z, Y);
    // Tie from the frame's head to the root of the ballast box.
    const [a, b] = [p(s * 0.36, roof + 0.05, -0.95), p(s * side, over(-10.05) + 0.12, -10.05)];
    if (fine) {
      member(g, steel, rect(0.03, 0.1), a, b, Y);
      for (const f of [0.34, 0.67]) {
        const q = a.clone().lerp(b, f);
        for (const o of sides) flat(g, steel, [[-0.2, -0.065], [0.2, -0.065], [0.2, 0.065], [-0.2, 0.065]], 0.012, q.clone().add(v3(o * 0.022, 0, 0)), b.clone().sub(a).normalize(), Y);
        for (const o of [-0.12, 0.12]) bolt(g, pinSteel, q.clone().addScaledVector(b.clone().sub(a).normalize(), o), X, 0.09, 0.02, 10);
      }
      flat(g, steel, [[-0.35, -0.12], [0.3, -0.12], [0.1, 0.16], [-0.1, 0.16]], 0.025, b.clone().add(v3(0, -0.02, 0)), Z, Y);
      bolt(g, pinSteel, b, X, 0.12, 0.024, 10);
      bolt(g, pinSteel, a, X, 0.14, 0.024, 10);
    } else member(g, steel, rect(0.05, 0.09), a, b, Y, false);
  }
  member(g, steel, rect(0.2, 0.18), p(-0.53, roof + 0.02, -0.8), p(0.53, roof + 0.02, -0.8), Y);
  if (fine) bolt(g, pinSteel, p(0, roof, CRANE.jibFoot), X, 0.26, 0.036, 12);

  /* Girders. */
  for (const s of sides) {
    const web: XY[] = [[near, under(near)], [box0, under(box0)], [box0, over(box0 + 0.01)], [near, over(near)]];
    flat(g, steel, web, 0.014, p(s * side, 0, 0), Z, Y);
    for (const f of [under, over]) member(g, steel, rect(0.13, 0.02), p(s * side, f(near), near), p(s * side, f(box0 + 0.01), box0), Y, fine);
    if (fine) for (let k = 1; k < 7; k++) {
      const z = near + ((box0 - near) * k) / 7;
      slab(g, steel, 0.115, over(z) - under(z) - 0.02, 0.01, s * side, C + (under(z) + over(z)) / 2, z);
    }
    // The ballast box: deep side sheets, stiffened, with a rail on top that the slabs' bars sit in.
    flat(g, steel, [[box0, under(box0 + 0.01)], [box1, under(box1)], [box1, over(box1)], [box0, over(box0 - 0.01)]], 0.016, p(s * side, 0, 0), Z, Y);
    for (const f of [under, over]) member(g, steel, rect(0.12, 0.022), p(s * side, f(box0 - 0.01), box0), p(s * side, f(box1), box1), Y, fine);
    flat(g, steel, [[-11.0, over(-11) - 0.05], [-14.05, over(-14.05) - 0.05], [-14.05, 1.92], [-13.9, 1.92], [-11.0, 1.3]], 0.03, p(s * side, 0, 0), Z, Y);
    if (fine) {
      for (const z of [box0, -11.8, -12.9, box1 + 0.02]) slab(g, steel, 0.1, over(z - 0.01) - under(z - 0.01), 0.012, s * side, C + (under(z - 0.01) + over(z - 0.01)) / 2, z);
      member(g, steel, rect(0.05, 0.05), p(s * side, 1.15, -10.75), p(s * side, 1.9, -13.95), Y);
    }
  }
  for (const z of fine ? [-1.6, -3.4, -5.2, -7.0, -8.8, -10.6] : [-5.2, -10.6]) member(g, steel, fine ? wide(0.18, 0.1, 0.01, 0.007) : rect(0.1, 0.18), p(-side, under(z) + 0.13, z), p(side, under(z) + 0.13, z), Y);
  for (const z of [box1 + 0.06, -11.05]) slab(g, steel, 2 * side, 0.3, 0.02, 0, C + under(z) + 0.2, z);

  /* Ballast: two thick slabs next to the mast and five thin ones behind them, hung by bars through their heads. */
  let z = -11.27;
  const cast = mats.concrete();
  for (const t of [0.78, 0.78, 0.23, 0.23, 0.23, 0.23, 0.23]) {
    const mid = z - t / 2;
    const f = (-11.27 - mid) / 2.71;
    const [h, foot] = [t > 0.5 ? 2.8 : 2.85, -1.2 + 0.6 * f];
    box(g, cast, 0.74, h, t - 0.012, 0, C + foot + h / 2, mid, { r: fine ? 0.02 : 0 });
    if (fine) {
      const hang = 1.3 + 0.62 * ((-mid - 11) / 3.05) + 0.03;
      for (const o of t > 0.5 ? [-0.2, 0.2] : [0]) bar(g, pinSteel, p(-side - 0.09, hang, mid + o), p(side + 0.09, hang, mid + o), 0.03, 10, undefined, false);
      for (const x of [-0.18, 0.18]) tube(g, pinSteel, [p(x - 0.06, foot + h - 0.01, mid), p(x - 0.05, foot + h + 0.07, mid), p(x + 0.05, foot + h + 0.07, mid), p(x + 0.06, foot + h - 0.01, mid)], 0.011, { radial: 6, seg: 10 });
    }
    z -= t;
  }

  /* Tail: a sheet-metal vane that evens out the wind on the two arms. */
  const vane: XY[] = [[box1, 0.9], [end, 1.3], [-15.84, 2.66], [box1, 2.62]];
  for (const s of sides) {
    flat(g, steel, vane, 0.004, p(s * 0.55, 0, 0), Z, Y);
    for (const o of [0, 0.42]) flat(g, mats.black(), [[-15.9 - 0.02 + o, 1.18 - o * 0.28], [-16.12 + o, 1.24 - o * 0.28], [-15.3 + o, 2.648], [-15.08 + o, 2.642]], 0.005, p(s * 0.551, 0, 0), Z, Y);
    if (fine) for (const [a, b] of [[0, 1], [1, 2], [2, 3], [3, 0]] as const) member(g, steel, angle(0.04, 0.004), p(s * 0.548, vane[a]![1], vane[a]![0]), p(s * 0.548, vane[b]![1], vane[b]![0]), X);
  }
  flat(g, steel, [[-0.55, 0], [0.55, 0], [0.55, 1.6], [-0.55, 1.6]], 0.004, p(0, 1.3, end), X, v3(0, 1.36, -15.84 - end).normalize());
  if (fine) {
    for (const [zz, y] of [[-15.84, 2.64], [box1, 2.6], [box1, 0.92], [-15.4, 1.12]] as const) member(g, steel, angle(0.04, 0.004), p(-0.55, y, zz), p(0.55, y, zz), Y);
    member(g, steel, angle(0.04, 0.004), p(-0.55, 0.95, box1), p(0.55, 2.55, -14.2), Z);
  }
  beacon(g, mats.dark(), lens.red, 0.3, C + 2.68, -15.6, 0.9);

  /* Walkway between the girders, with folding rails. */
  if (fine) {
    for (let i = 0; i < 4; i++) {
      const [a, b] = [-1.0 - i * 2.42, -1.0 - (i + 1) * 2.42 + 0.03];
      const n = node(g, 0, C + under((a + b) / 2) + 0.24, (a + b) / 2, { rx: 0.0287 });
      bars(n, zinc, 0.92, a - b, 0, 0, 0, "z", 0.045, 0.12);
    }
    for (const s of sides) {
      const top = (q: number) => p(s * side, over(q) + 0.01, q);
      const posts = [-1.15, -2.7, -4.25, -4.4, -5.9, -7.4, -7.55, -9.0, -10.45];
      posts.forEach((q, i) => {
        bar(g, zinc, top(q), top(q).add(v3(0, 1.05, 0)), 0.018, 6);
        const next = posts[i + 1];
        if (!next || i === 2 || i === 5) return;
        for (const h of [0.55, 1.05]) bar(g, zinc, top(q).add(v3(0, h, 0)), top(next).add(v3(0, h, 0)), h > 1 ? 0.019 : 0.015, 6);
        member(g, zinc, rect(0.006, 0.12), top(q).add(v3(0, 0.07, 0)), top(next).add(v3(0, 0.07, 0)), Y);
      });
    }
    // Mast for the wind gauge: three cups on a spindle.
    const w = node(g, 0.45, C + roof + 0.1, -0.8);
    bar(w, zinc, v3(), v3(0, 0.9, 0), 0.014, 8);
    cyl(w, mats.dark(), 0.022, 0.1, 0, 0.93, 0, { seg: 12 });
    for (let i = 0; i < 3; i++) {
      const a = (i / 3) * TAU;
      const e = v3(Math.cos(a) * 0.1, 1.0, Math.sin(a) * 0.1);
      bar(w, mats.dark(), v3(0, 1.0, 0), e, 0.004, 5);
      const cup = new THREE.Mesh(new THREE.SphereGeometry(0.034, 10, 6, 0, Math.PI), mats.dark());
      cup.position.copy(e);
      cup.rotation.y = -a;
      w.add(cup);
    }
    const f = node(g, -0.5, C + roof + 0.16, -0.8, { ry: Math.PI });
    slab(f, mats.black(), 0.36, 0.28, 0.09, 0, 0.12, 0, 0, 0.7);
    slab(f, lens.white, 0.32, 0.24, 0.01, 0, 0.09, 0.044, 0, 0.7);
  }
  return g;
}

