/**
 * What turns the drum: an oil motor on a three-stage planetary gearbox, standing on the front pedestal between the cab
 * and the drum's head. Its teeth add up: a motor turn of 143.15 makes one turn of the drum.
 *
 * `open` saws a window in the housing. The gears behind it are true involutes at their working centres.
 */
import * as THREE from "three";
import { PRESSURE_20, outline, planetPhase, radii, ringPhase, spur, type GearSpec } from "./gears";
import { bar, box, cyl, mats, node, paint, prism, v3 } from "./kit";
import { DRIVE, DRUM } from "./mixer-size";
import { TAU, copies, pipe, slab, weld, type Detail } from "./pump-parts";
import { bright, chassis, sides, turn } from "./running";
import { sawn, turned, type XY } from "./solid";

/** Places along the drum's axis, forward from its head: the middle of each stage, from the motor to the drum. */
const AT = [0.345, 0.265, 0.155] as const;
const WALL = 0.026;
/** The sawn window: from this angle, this much of the housing is left out. */
const WINDOW = { from: 0.35, sweep: 2.2 } as const;

const STAGES = DRIVE.stages.map(([sun, planet, ring, count], i) => {
  const gear = (teeth: number, internal = false): GearSpec => ({ teeth, module: DRIVE.modules[i]!, pressure: PRESSURE_20, internal, backlash: 0.00025 });
  return { sun: gear(sun), planet: gear(planet), ring: gear(ring, true), count, face: DRIVE.faces[i]!, z: AT[i]!, centre: ((sun + planet) * DRIVE.modules[i]!) / 2 };
});
/** Turns of the motor for one of the drum. */
export const RATIO = DRIVE.stages.reduce((n, [sun, , ring]) => n * (1 + ring / sun), 1);

const cast = () => paint("#5c6266", { rough: 0.5, coat: 0.3 });
const cutFace = () => paint("#c0281c", { rough: 0.5, coat: 0.2, mudAmount: 0, dustAmount: 0 });
const oiled = new THREE.MeshStandardMaterial({ color: "#b9bcbd", metalness: 0.92, roughness: 0.27 });
const CLEAN = { mudTop: -9, mudBottom: -10, mud: 0, dust: 0, under: 0.1 };

/** The housing as a closed outline of [radius, place along the axis]: outside going forward, inside coming back. */
function housing(): XY[] {
  const root = STAGES.map((s) => radii(s.ring).root);
  const [r1, r2, r3] = [root[0]! + WALL, root[1]! + WALL, root[2]! + WALL];
  return [
    [r3 + 0.028, 0.062], [r3 + 0.03, 0.066], [r3 + 0.03, 0.09], [r3, 0.1], [r3, 0.205], [r3 - 0.01, 0.214],
    [r2 + 0.018, 0.222], [r2 + 0.018, 0.236], [r2, 0.242], [r2, 0.296], [r2 - 0.01, 0.304],
    [r1 + 0.016, 0.31], [r1 + 0.016, 0.322], [r1, 0.328], [r1, 0.37], [r1 - 0.02, 0.384], [0.075, 0.39],
    [0.075, 0.376], [root[0]!, 0.368], [root[0]!, 0.308], [root[1]!, 0.294], [root[1]!, 0.226], [root[2]!, 0.2], [root[2]!, 0.1], [0.2, 0.086], [0.2, 0.062], [r3 + 0.028, 0.062],
  ];
}
/** A ring gear with the window sawn out of it. `turned` is the angle its teeth stand at. */
function openRing(g: GearSpec, face: number, phase: number): THREE.BufferGeometry {
  const [a, b] = [WINDOW.from + WINDOW.sweep, WINDOW.from + TAU];
  const rim = radii(g).root + 0.004;
  const inner = outline(g)
    .map((p) => {
      let t = Math.atan2(p.y, p.x) + phase;
      while (t < a) t += TAU;
      while (t >= a + TAU) t -= TAU;
      return [t, p.length()] as const;
    })
    .filter(([t]) => t <= b)
    .sort((p, q) => p[0] - q[0]);
  const shape = new THREE.Shape();
  shape.setFromPoints(inner.map(([t, r]) => new THREE.Vector2(r * Math.cos(t), r * Math.sin(t))));
  for (let i = 0; i <= 60; i++) {
    const t = b + ((a - b) * i) / 60;
    shape.lineTo(rim * Math.cos(t), rim * Math.sin(t));
  }
  return new THREE.ExtrudeGeometry(shape, { depth: face, bevelEnabled: false }).translate(0, 0, -face / 2);
}

export interface Drive {
  /** Moving parts. Give them the drum's turn. */
  set(turn: number): void;
}
/** Adds the fixed parts to `parts` (in the truck's frame), and with `open` the gears to `body`. */
export function* driveParts(parts: THREE.Object3D, body: THREE.Object3D, d: Detail, open: boolean): Generator<void, Drive> {
  const place = (g: THREE.Object3D) => node(g, 0, DRUM.head[0], DRUM.head[1], { rx: DRUM.tilt });
  const n = place(parts);
  const grey = cast();
  const line = housing();
  if (open) {
    const [from, length] = [WINDOW.from + WINDOW.sweep, TAU - WINDOW.sweep];
    n.add(new THREE.Mesh(turned(line, 96, from, length), grey), new THREE.Mesh(sawn(line, from, length), cutFace()));
  } else turn(n, grey, line.slice(0, 17) as [number, number][], 0, 0, 0, { axis: "z", seg: d.seg(56) });
  if (d.fine) {
    const flange = (r: number, z: number, count: number, size: number) => {
      for (let i = 0; i < count; i++) {
        const a = ((i + 0.5) / count) * TAU;
        if (open && a > WINDOW.from - 0.03 && a < WINDOW.from + WINDOW.sweep + 0.03) continue;
        cyl(n, bright, size, size * 1.4, r * Math.cos(a), r * Math.sin(a), z, { axis: "z", seg: 6 });
      }
    };
    const [r1, r2, r3] = STAGES.map((s) => radii(s.ring).root + WALL) as [number, number, number];
    flange(r3 + 0.014, 0.096, 24, 0.009);
    flange(r2 + 0.009, 0.24, 20, 0.007);
    flange(r1 + 0.008, 0.326, 16, 0.006);
    // Ribs that stiffen the big end, filler, breather and drain plugs.
    if (!open) for (let i = 0; i < 12; i++) {
      const a = (i / 12) * TAU;
      box(n, grey, 0.012, 0.012, 0.1, (r3 + 0.004) * Math.cos(a), (r3 + 0.004) * Math.sin(a), 0.15, { rz: a, r: 0 });
    }
    if (!open) cyl(n, bright, 0.014, 0.03, 0.02, r2 + 0.01, 0.27, { seg: 12 });
    cyl(n, bright, 0.012, 0.03, 0.02, -r3 - 0.01, 0.15, { seg: 6 });
  }

  // Bent-axis oil motor: flange, cylinder block turned down out of the way, port block with two flanged hoses.
  turn(n, chassis, [[0, 0.386], [0.11, 0.386], [0.112, 0.39], [0.112, 0.41], [0.08, 0.418], [0.078, 0.45], [0, 0.45]], 0, 0, 0, { axis: "z", seg: d.seg(28) });
  const m = node(n, 0, 0, 0.44, { rx: 0.38 });
  turn(m, chassis, [[0, -0.04], [0.082, -0.03], [0.086, 0], [0.086, 0.13], [0.074, 0.15], [0, 0.152]], 0, 0, 0, { axis: "z", seg: d.seg(28) });
  box(m, chassis, 0.17, 0.085, 0.07, 0, 0, 0.18, { r: 0.008 });
  const hose = mats.hose();
  if (d.fine) {
    for (let i = 0; i < 4; i++) cyl(n, bright, 0.009, 0.016, 0.092 * Math.cos((i + 0.5) * (TAU / 4)), 0.092 * Math.sin((i + 0.5) * (TAU / 4)), 0.418, { axis: "z", seg: 6 });
    m.updateWorldMatrix(true, false);
    parts.updateMatrixWorld(true);
    const port = (x: number) => parts.worldToLocal(m.localToWorld(v3(x, 0, 0.2)));
    for (const s of sides) {
      const p = port(s * 0.05);
      cyl(m, bright, 0.024, 0.05, s * 0.05, 0, 0.225, { axis: "z", seg: 14 });
      pipe(parts, hose, d, [p, p.clone().add(v3(s * 0.01, -0.03, 0.09)), v3(s * 0.13, 1.42, 1.02), v3(s * 0.16, 1.12, 1.0), v3(s * 0.16, 0.95, 1.2)], 0.019, 0.07, 10);
    }
    // Case drain up to the cooler.
    pipe(parts, hose, d, [port(0).add(v3(-0.06, 0.07, -0.1)), v3(-0.2, 1.93, 0.78), v3(-0.36, 1.92, 0.7), v3(-0.44, 1.86, 0.66)], 0.011, 0.06, 8);
  }

  pedestal(parts, d);

  if (!open) return { set() {} };
  yield;

  /* The train: each carrier turns the sun of the stage behind it, and the last carrier turns the drum. */
  const inside = place(body);
  const rings = new THREE.Group();
  for (const s of STAGES) {
    const teeth = new THREE.Mesh(openRing(s.ring, s.face + 0.012, ringPhase(s.planet.teeth, s.ring.teeth, 0, planetPhase(s.sun.teeth, s.planet.teeth, 0, 0))), oiled);
    teeth.position.z = s.z;
    rings.add(teeth);
    yield;
  }
  inside.add(weld(d, rings, CLEAN));
  yield;

  const shafts: THREE.Group[] = [];
  for (const [i, s] of STAGES.entries()) {
    const g = new THREE.Group();
    const sun = new THREE.Mesh(spur(s.sun, s.face + 0.006, { bore: 0.004 }), oiled);
    sun.position.z = s.z;
    g.add(sun);
    const feed = i ? STAGES[i - 1]! : undefined;
    const r = radii(s.sun).root * 0.92;
    // The sun's shaft reaches forward to the carrier that turns it, or to the motor.
    const to = feed ? feed.z - feed.face / 2 - 0.004 : 0.4;
    cyl(g, oiled, r, to - s.z, 0, 0, (to + s.z) / 2, { axis: "z", seg: 24 });
    if (feed) carrier(g, feed);
    const holder = weld(d, g, CLEAN);
    inside.add(holder);
    shafts.push(holder);
    yield;
  }
  const out = new THREE.Group();
  const last = STAGES[2]!;
  carrier(out, last);
  turn(out, oiled, [[0, 0.02], [0.31, 0.02], [0.312, 0.024], [0.312, 0.046], [0.3, 0.05], [0.196, 0.052], [0.196, 0.1], [0, 0.1]], 0, 0, 0, { axis: "z", seg: 64 });
  const flange = weld(d, out, CLEAN);
  inside.add(flange);
  yield;
  const planets: ReturnType<typeof copies>[] = [];
  for (const s of STAGES) {
    const g = new THREE.Group();
    g.add(new THREE.Mesh(spur(s.planet, s.face, { bore: radii(s.planet).root * 0.42, holes: s.planet.teeth > 30 ? { n: 6, r: radii(s.planet).root * 0.13, on: radii(s.planet).root * 0.7 } : undefined }), oiled));
    planets.push(copies(inside, weld(d, g, CLEAN), s.count));
    yield;
  }
  const at = new THREE.Matrix4();
  return {
    set(turnOf) {
      flange.rotation.z = turnOf;
      // From the drum back to the motor: a carrier's turn is the next sun's.
      let carried = turnOf;
      for (let i = 2; i >= 0; i--) {
        const s = STAGES[i]!;
        const sun = carried * (1 + s.ring.teeth / s.sun.teeth);
        shafts[i]!.rotation.z = sun;
        for (let k = 0; k < s.count; k++) {
          const a = carried + (k * TAU) / s.count;
          planets[i]!(k, at.makeRotationZ(planetPhase(s.sun.teeth, s.planet.teeth, a, sun)).setPosition(s.centre * Math.cos(a), s.centre * Math.sin(a), s.z));
        }
        carried = sun;
      }
    },
  };
}
/** Two plates and the pins its planets turn on. */
function carrier(g: THREE.Object3D, s: (typeof STAGES)[number]) {
  const pinR = radii(s.planet).root * 0.4;
  const reach = s.centre + pinR + 0.006;
  const lobes = Array.from({ length: 72 }, (_, i): [number, number] => {
    const a = (i / 72) * TAU;
    const r = reach - (reach - s.centre * 0.72) * (0.5 - 0.5 * Math.cos(s.count * a)) ** 1.5;
    return [r * Math.cos(a), r * Math.sin(a)];
  });
  for (const k of [-1, 1]) slab(g, oiled, lobes, 0.009, s.z + k * (s.face / 2 + 0.0075), { bevel: 0.0015, holes: k > 0 ? [Array.from({ length: 24 }, (_, i): [number, number] => [radii(s.sun).tip * 1.12 * Math.cos((-i / 24) * TAU), radii(s.sun).tip * 1.12 * Math.sin((-i / 24) * TAU)])] : [] });
  for (let k = 0; k < s.count; k++) {
    const a = (k * TAU) / s.count;
    cyl(g, bright, pinR, s.face + 0.03, s.centre * Math.cos(a), s.centre * Math.sin(a), s.z, { axis: "z", seg: 20 });
  }
}

/** The welded stand under the gearbox, with the oil tank, cooler and filter on its right. */
function pedestal(g: THREE.Object3D, d: Detail) {
  const mat = paint("#3c4146", { rough: 0.5, coat: 0.35 });
  const top = 1.15;
  for (const s of sides) {
    prism(g, mat, [[0.14, top], [0.92, top], [0.74, 1.5], [0.6, 1.84], [0.27, 1.9], [0.24, 1.72], [0.3, 1.5]], 0.018, "zy", s * 0.322, { bevel: 0.003 });
    box(g, mat, 0.12, 0.02, 0.84, s * 0.36, top + 0.01, 0.53, { r: 0 });
    // Trunnion block that holds the gearbox and lets the frame twist under it.
    box(g, cast(), 0.05, 0.17, 0.12, s * 0.3, 1.82, 0.36, { r: 0.012, rx: DRUM.tilt });
    if (!d.fine) continue;
    for (const [y, z] of [[1.79, 0.31], [1.86, 0.33], [1.78, 0.4], [1.85, 0.42]] as const) cyl(g, bright, 0.012, 0.03, s * 0.336, y, z, { axis: "x", seg: 6 });
    for (const z of [0.2, 0.42, 0.64, 0.86]) cyl(g, bright, 0.012, 0.02, s * 0.39, top + 0.026, z, { seg: 6 });
  }
  box(g, mat, 0.64, 0.33, 0.014, 0, 1.33, 0.86, { r: 0 });
  box(g, mat, 0.64, 0.22, 0.014, 0, 1.27, 0.24, { r: 0 });

  // Oil cooler over its tank: finned core, shroud, seven-bladed fan and guard, facing out to the right.
  const [x, y, z] = [-0.5, 1.68, 0.5];
  box(g, chassis, 0.2, 0.24, 0.44, x, 1.31, z, { r: 0.03, seg: 2 });
  box(g, mats.steel(), 0.07, 0.46, 0.44, x + 0.02, y, z, { r: 0 });
  box(g, chassis, 0.012, 0.5, 0.48, x - 0.03, y, z, { r: 0 });
  turn(g, chassis, [[0.17, 0], [0.18, 0], [0.18, 0.05], [0.17, 0.05]], x - 0.085, y, z, { axis: "x", seg: d.seg(40) });
  if (d.fine) {
    for (let i = 0; i < 40; i++) box(g, mats.steel(), 0.074, 0.003, 0.4, x + 0.02, y - 0.21 + i * 0.0108, z, { r: 0 });
    const fan = node(g, x - 0.06, y, z);
    cyl(fan, mats.black(), 0.045, 0.03, 0, 0, 0, { axis: "x", seg: 20 });
    for (let i = 0; i < 7; i++) {
      const blade = node(fan, 0, 0, 0, { rx: (i / 7) * TAU });
      box(blade, mats.black(), 0.004, 0.118, 0.07, 0, 0.1, 0, { r: 0, ry: 0.55 });
    }
    for (let r = 0.035; r < 0.18; r += 0.024) g.add(new THREE.Mesh(new THREE.TorusGeometry(r, 0.0022, 4, 40).rotateY(Math.PI / 2).translate(x - 0.09, y, z), bright));
    for (let i = 0; i < 4; i++) bar(g, bright, v3(x - 0.09, y - 0.176 * Math.cos((i * TAU) / 8), z - 0.176 * Math.sin((i * TAU) / 8)), v3(x - 0.09, y + 0.176 * Math.cos((i * TAU) / 8), z + 0.176 * Math.sin((i * TAU) / 8)), 0.003, 5);
    // Filler cap, sight glass, spin-on filter.
    cyl(g, bright, 0.035, 0.035, x + 0.02, 1.445, z + 0.2, { seg: 20 });
    turn(g, paint("#d8d6ce"), [[0, -0.1], [0.045, -0.095], [0.05, -0.08], [0.05, 0.06], [0.03, 0.07]], -0.44, 1.33, 0.82, { seg: 24 });
  }
  // Brackets from the pedestal.
  for (const dz of [-0.16, 0.16]) box(g, mat, 0.16, 0.05, 0.05, -0.4, 1.4, z + dz, { r: 0 });
}
