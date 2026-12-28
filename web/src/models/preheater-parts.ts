/** Parts of the preheater: cyclones with their scrolls, linings and dip tubes, meal pipes with balanced flaps, splash boxes. */
import * as THREE from "three";
import { mats, node, paint, v3, type V3 } from "./kit";
import type { Stage } from "./preheater-dims";
import { TOWER } from "./tower-dims";
import { TAU, add, bar, bolt, box, casing, cyl, duct, forged, frame, hoop, loft, machine, plain, revolve, settle, slabAcross, turn } from "./kiln-parts";
import { isCoarse } from "./kiln-fuse";

export const lining = plain(paint("#8c6b4c", { rough: 0.95, coat: 0 }));
export const cast = plain(paint("#4c443d", { rough: 0.75, coat: 0, metal: 0.4 }));
const UP = v3(0, 1, 0);

/** Points round a rectangle of width `w` along `a` and height `h` along `b`. */
function rectangle(c: V3, a: V3, b: V3, w: number, h: number, n: number): V3[] {
  return Array.from({ length: n }, (_, i) => {
    const t = ((i + 0.5) / n) * TAU;
    const [p, q] = [Math.cos(t), Math.sin(t)];
    const k = 1 / Math.max(Math.abs(p), Math.abs(q));
    return c.clone().addScaledVector(a, (p * k * w) / 2).addScaledVector(b, (q * k * h) / 2);
  });
}
/** From a rectangular opening to a round duct as a shop folds it: a flat triangle on each side, a quarter of a cone at each corner. */
export function hopperPiece(parent: THREE.Object3D, mat: THREE.Material, from: V3, to: V3, a: V3, b: V3, w: number, h: number, r: number) {
  const n = isCoarse() ? 4 : 10;
  const [pos, normal]: [number[], number[]] = [[], []];
  const rim = (t: number) => to.clone().addScaledVector(a, r * Math.cos(t)).addScaledVector(b, r * Math.sin(t));
  const corner = (k: number) => {
    const t = (k + 0.5) * (TAU / 4);
    return from.clone().addScaledVector(a, (Math.sign(Math.cos(t)) * w) / 2).addScaledVector(b, (Math.sign(Math.sin(t)) * h) / 2);
  };
  // Along a line from a corner to the rim the sheet faces one way from end to end.
  const facing = (c: V3, t: number) => {
    const along = a.clone().multiplyScalar(-Math.sin(t)).addScaledVector(b, Math.cos(t));
    const n = along.cross(rim(t).sub(c)).normalize();
    return n.dot(rim(t).sub(to)) < 0 ? n.negate() : n;
  };
  const sheet = (p: [V3, V3, V3], q: [V3, V3, V3]) => {
    const turned = p[1].clone().sub(p[0]).cross(p[2].clone().sub(p[0])).dot(q[0]) < 0;
    for (const i of turned ? [0, 2, 1] : [0, 1, 2]) pos.push(...p[i]!.toArray()), normal.push(...q[i]!.toArray());
  };
  for (let k = 0; k < 4; k++) {
    const c = corner(k);
    const at = (i: number) => (k + i / n) * (TAU / 4);
    for (let i = 0; i < n; i++) sheet([c, rim(at(i)), rim(at(i + 1))], [facing(c, at(i + 0.5)), facing(c, at(i)), facing(c, at(i + 1))]);
    const flat = facing(c, at(n));
    sheet([c, rim(at(n)), corner(k + 1)], [flat, flat, flat]);
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute(normal, 3));
  add(parent, mat, g);
}

const LONG = 2.2;
/** Where a round duct meets the cyclone's inlet. */
export function inletOf(s: Stage): V3 {
  return s.at.clone().addScaledVector(s.heading, -(s.r + 0.6 + LONG)).addScaledVector(s.side, s.r + s.w / 4).add(v3(0, -s.h / 2 - 0.05, 0));
}
/** Bottom of the cone. */
export const apexOf = (s: Stage): V3 => s.at.clone().add(v3(0, -s.cylinder - s.cone, 0));

/** One cyclone. `cut` leaves out the side that faces the viewer, to show the lining and the dip tube. */
export function cyclone(parent: THREE.Object3D, s: Stage, cut: boolean) {
  const light = isCoarse();
  const g = new THREE.Group();
  g.matrixAutoUpdate = false;
  g.matrix.makeBasis(s.heading.clone().negate(), UP, s.side).setPosition(s.at);
  parent.add(g);
  const { r, w, h, cylinder, cone, apex, outlet } = s;
  // `a` runs from the inlet's side the way the gas turns. The scroll closes on the cylinder in three quarters of a turn.
  const scroll = (a: number) => r + 0.75 * w * Math.max(0, 1 - a / (0.75 * TAU));
  const point = (a: number, k: number, y: number) => v3(-k * Math.sin(a), y, k * Math.cos(a));
  const levels: [y: number, k: (a: number) => number][] = [[0, scroll], [-h - 0.1, scroll], [-h - 1.1, () => r], [-cylinder, () => r], [-cylinder - cone, () => apex]];
  const n = light ? 14 : 44;
  const view = Math.atan2(-v3(0, 0, 1).dot(s.heading.clone().negate()), v3(0, 0, 1).dot(s.side));
  const at = (view + TAU) % TAU;
  const spans: [number, number][] = cut ? [[at + 1.0, TAU], [0, at - 1.0]] : [[0, TAU]];
  const T = 0.26;
  for (const [a, b] of spans) {
    if (b - a < 0.01) continue;
    const k = Math.max(2, Math.round((n * (b - a)) / TAU));
    const row = (f: (a: number) => number, y: number, less: number) => Array.from({ length: k + 1 }, (_, i) => {
      const q = a + ((b - a) * i) / k;
      return point(q, f(q) - less, y);
    });
    loft(g, casing, levels.map(([y, f]) => row(f, y, 0)), { closed: false });
    if (cut) loft(g, lining, levels.map(([y, f]) => row(f, y, Math.min(T, f(0) * 0.35))), { closed: false, inward: true });
  }
  if (cut)
    for (const [a, facing] of [[at + 1.0, -1], [at - 1.0, 1]] as const) {
      const edge = (t: number) => levels.map(([y, f]) => point(a, f(a) - Math.min(t, f(a) * 0.35), y));
      const [outer, mid, inner] = [edge(0), edge(0.03), edge(T)];
      const face = (mat: THREE.Material, p: V3[], q: V3[]) => {
        const pos: number[] = [];
        for (let i = 0; i + 1 < p.length; i++) {
          const quad = facing > 0 ? [p[i]!, q[i]!, q[i + 1]!, p[i]!, q[i + 1]!, p[i + 1]!] : [p[i]!, q[i + 1]!, q[i]!, p[i]!, p[i + 1]!, q[i + 1]!];
          for (const v of quad) pos.push(v.x, v.y, v.z);
        }
        const f = new THREE.BufferGeometry();
        f.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
        f.computeVertexNormals();
        add(g, mat, f);
      };
      face(forged, outer, mid);
      face(lining, mid, inner);
    }

  // Roof with its outlet collar and stiffeners.
  const plan = new THREE.Shape(Array.from({ length: n * 2 }, (_, i) => {
    const p = point((i / (n * 2)) * TAU, scroll((i / (n * 2)) * TAU), 0);
    return new THREE.Vector2(p.x, -p.z);
  }));
  const hole = new THREE.Path();
  hole.absarc(0, 0, outlet, 0, TAU, true);
  plan.holes.push(hole);
  add(g, casing, new THREE.ExtrudeGeometry(plan, { depth: 0.16, bevelEnabled: false, curveSegments: light ? 6 : 16 }).rotateX(-Math.PI / 2));
  if (!light)
    for (let i = 0; i < 10; i++) {
      const a = ((i + 0.5) / 10) * TAU;
      const long = scroll(a) - outlet - 0.2;
      const b = node(g, 0, 0.16, 0, { ry: -a });
      box(b, casing, 0.16, 0.34, long, 0, 0.17, outlet + 0.1 + long / 2, { r: 0 });
    }
  // Inlet: a straight box, then the piece that brings it to the round duct.
  const [z, y] = [r + w / 4, -h / 2 - 0.05];
  const [x0, x1] = [-0.3, r + 0.6];
  loft(g, casing, [x0, x1].map((x) => rectangle(v3(x, y, z), v3(0, 0, 1), UP, w, h, 4 * 4)), { flat: true });
  hopperPiece(g, casing, v3(x1, y, z), v3(x1 + LONG, y, z), v3(0, 0, 1), UP, w, h, outlet);
  if (light) return;
  for (const x of [r * 0.35, r * 0.7, x1]) for (const e of [-1, 1]) {
    box(g, casing, 0.1, h + 0.3, 0.14, x, y, z + e * (w / 2 + 0.05), { r: 0 });
    box(g, casing, 0.1, 0.14, w + 0.2, x, y + e * (h / 2 + 0.05), z, { r: 0 });
  }
  // Hoops on the body, and poking holes with their caps round the cone.
  const hoops: [number, number][] = [[-cylinder + 0.05, r], [-cylinder - cone * 0.33, r + (apex - r) * 0.33], [-cylinder - cone * 0.66, r + (apex - r) * 0.66]];
  for (const [y0, k] of hoops) {
    const [from, long] = cut ? [Math.PI / 2 + at + 1.0, TAU - 2.0] : [0, TAU];
    const ring = add(g, casing, revolve([[k - 0.05, 0.07], [k + 0.13, 0.07], [k + 0.13, -0.07], [k - 0.05, -0.07]].map(([a, b]) => [a!, b!] as [number, number]).reverse(), 48, from, long));
    ring.matrixAutoUpdate = false;
    // The hoop is drawn about x: stand it up, with its zero where the angles above start.
    ring.matrix.makeBasis(UP, v3(1, 0, 0), v3(0, 0, 1)).setPosition(0, y0, 0);
  }
  for (let i = 0; i < 5; i++) {
    const a = at + 1.4 + (i * (TAU - 2.8)) / 4;
    const k = r + (apex - r) * 0.8;
    const p = node(g, 0, -cylinder - cone * 0.8, 0, { ry: Math.atan2(-Math.sin(a), Math.cos(a)) });
    cyl(p, casing, 0.09, 0.5, 0, 0, k + 0.2, { axis: "z", seg: 10 });
    cyl(p, forged, 0.12, 0.05, 0, 0, k + 0.46, { axis: "z", seg: 10 });
  }
  // Brackets that stand the body on the floor round it.
  const rest = Math.max(...TOWER.floors.filter((f) => f < s.at.y - 1)) + 0.08 - s.at.y;
  for (let i = 0; i < 4; i++) {
    const a = (i + 0.6) * (TAU / 4);
    if (cut && Math.abs(((a - at + 1.5 * TAU) % TAU) - TAU / 2) < 1.1) continue;
    const b = node(g, 0, rest, 0, { ry: -a });
    const k = rest < -h - 1 ? r : scroll(a);
    box(b, casing, 0.7, 0.12, 1.1, 0, 0, k + 0.4, { r: 0 });
    for (const e of [-0.28, 0.28]) box(b, casing, 0.04, 0.95, 0.75, e, 0.5, k + 0.3, { r: 0 });
  }
  // Dip tube: rolled plate above, rows of hung castings in the hot stages.
  const deep = 0.6 * h;
  const hot = s.celsius > 600;
  for (let row = 0; row < (hot ? 3 : 1); row++) {
    const [top, low] = hot ? [-(row * deep) / 3, -((row + 1) * deep) / 3 + 0.03] : [0, -deep];
    const plates = hot ? 16 : 1;
    if (!cut) break;
    for (let i = 0; i < plates; i++) {
      const long = TAU / plates;
      const p = hoop(g, cast, outlet - 0.05, outlet, low, top, 48, i * long + (row % 2) * 0.1, long - (hot ? 0.012 : 0));
      p.matrixAutoUpdate = false;
      p.matrix.makeBasis(UP, v3(1, 0, 0), v3(0, 0, 1));
    }
  }
}

/* ---------- Meal pipes ---------- */

/** Offset of a flap's shaft from the middle of its pipe. */
const SHAFT = 0.42;
/** Height of the shaft above the middle of the valve box: the plate stays inside when it hangs wide open. */
const HINGE = 0.55;
/**
 * A meal pipe from a cyclone's cone through points down to a riser, with a flap box in one of its legs. Returns where the
 * flap's shaft lies: x along the shaft, y up the pipe.
 */
export function mealPipe(parent: THREE.Object3D, points: V3[], r: number, leg: number, t: number): THREE.Matrix4 {
  const light = isCoarse();
  duct(parent, casing, points, r, { seg: light ? 6 : 18, bend: r * 1.4, steps: light ? 1 : 2, flange: light ? 0 : 3.4 });
  const [a, b] = [points[leg]!, points[leg + 1]!];
  const up = a.clone().sub(b).normalize();
  const c = a.clone().lerp(b, t);
  // The shaft is level and square to the pipe, along its upper wall, so that the meal sliding below lifts the flap.
  const x = v3(0, 1, 0).cross(up).normalize();
  const z = x.clone().cross(up);
  const g = new THREE.Group();
  g.matrixAutoUpdate = false;
  g.matrix.makeBasis(x, up, z).setPosition(c);
  parent.add(g);
  const k = r * 1.28;
  box(g, casing, 2 * k, 1.8, 2 * k, 0, 0, 0, { r: 0.02 });
  if (!light) {
    for (const e of [-1, 1]) {
      box(g, casing, 2 * k + 0.16, 0.06, 2 * k + 0.16, 0, e * 0.9, 0, { r: 0 });
      for (const p of [-0.8, -0.27, 0.27, 0.8]) for (const q of [-1, 1]) bolt(g, p * k, e * 0.93, q * (k + 0.045), "y", 0.026, e);
      turn(g, machine, [[0.05, 0], [0.13, 0], [0.13, 0.16], [0.09, 0.2], [0.05, 0.2]], e * k, HINGE, -SHAFT, { axis: "x", seg: 14, ry: e < 0 ? Math.PI : 0 });
    }
    // Bolted cover with handles, to change the flap.
    box(g, machine, 1.5 * k, 0.9, 0.05, 0, -0.05, k + 0.025, { r: 0.008 });
    for (const p of [-0.62, 0.62]) for (const q of [-0.42, 0, 0.32]) bolt(g, p * k, q, k + 0.05, "z", 0.024);
    bar(g, forged, v3(-0.2, -0.1, k + 0.12), v3(0.2, -0.1, k + 0.12), 0.016, 6);
  }
  return g.matrix.clone().multiply(new THREE.Matrix4().makeTranslation(0, HINGE, -SHAFT));
}
/** The plate of a flap valve on its shaft. */
export function flapParts(r: number): THREE.Mesh {
  const g = new THREE.Group();
  const k = r * 1.28;
  cyl(g, forged, 0.045, 2 * k + 0.3, 0, 0, 0, { axis: "x", seg: 10 });
  const plate = node(g, 0, 0, 0, { rx: 0.5 });
  box(plate, cast, 1.9 * k, 0.05, 2 * SHAFT + 0.3, 0, -0.03, SHAFT + 0.1, { r: 0 });
  return settle(g, { mud: 0, dust: 0.5 }).children[0] as THREE.Mesh;
}
/** Lever and counterweight on the shaft's end towards +x. Turned over about its own arm it fits the other end. */
export function leverParts(r: number): THREE.Mesh {
  const g = new THREE.Group();
  const x = r * 1.28 + 0.4;
  cyl(g, forged, 0.045, 0.42, x - 0.08, 0, 0, { axis: "x", seg: 10 });
  box(g, machine, 0.05, 0.12, 1.5, x, 0, -0.62, { r: 0.01 });
  cyl(g, machine, 0.1, 0.14, x, 0, 0, { axis: "x", seg: 14 });
  cyl(g, mats.dark(), 0.21, 0.17, x, 0, -1.12, { axis: "x", seg: 20 });
  return settle(g, { mud: 0, dust: 0.5 }).children[0] as THREE.Mesh;
}

/** The box where a meal pipe enters a riser, whose floor plate throws the meal across the gas. */
export function splashBox(parent: THREE.Object3D, at: V3, out: V3, r: number, from: V3) {
  const g = node(parent, at.x, at.y, at.z, { ry: Math.atan2(out.x, out.z) });
  // The front leans out with the pipe, so that the pipe comes in through the lid.
  const way = from.clone().sub(at);
  const lean = Math.max(0, way.dot(out) / out.length()) / way.y;
  const lid = 1.2;
  const askew = (way.x * out.z - way.z * out.x) / out.length() / way.y;
  const side = r * 2.5 + 2 * Math.abs(askew) * lid + 0.1;
  const front = Math.max(0.75, lean * lid + r * 1.25 + 0.1);
  slabAcross(g, casing, [[-0.5, -0.9], [0.75, -0.55], [front, lid - 0.35], [front, lid], [-0.5, lid]], side, 0, 0.012);
  if (isCoarse()) return;
  box(g, casing, side + 0.14, 0.05, front + 0.57, 0, lid, (front - 0.5) / 2, { r: 0 });
  // Collar where the pipe is welded in.
  const tilt = node(g, askew * lid, lid, lean * lid);
  tilt.quaternion.setFromUnitVectors(v3(0, 1, 0), v3(askew, 1, lean).normalize());
  turn(tilt, casing, [[r, -0.12], [r + 0.09, -0.12], [r + 0.09, 0.16], [r, 0.16]], 0, 0, 0, { seg: 22 });
  box(g, frame, side + 0.16, 0.06, 1.5, 0, -0.79, 0.12, { r: 0, rx: -0.273 });
  // Handle that sets how far the plate reaches in.
  bar(g, forged, v3(0, -0.55, 0.7), v3(0, -0.45, 1.5), 0.03, 8);
  box(g, machine, 0.35, 0.05, 0.05, 0, -0.45, 1.5, { r: 0 });
}

/** An air cannon: a pressure vessel with its valve and the blast pipe into the wall. */
export function cannon(parent: THREE.Object3D, at: V3, out: V3) {
  if (isCoarse()) return;
  const g = node(parent, at.x, at.y, at.z, { ry: Math.atan2(out.x, out.z) });
  bar(g, forged, v3(0, 0, -0.1), v3(0, 0.12, 0.55), 0.06, 8);
  turn(g, mats.red(), [[0, -0.5], [0.14, -0.47], [0.2, -0.38], [0.2, 0.34], [0.14, 0.43], [0.06, 0.46], [0.06, 0.54], [0, 0.54]], 0, 0.55, 0.72, { seg: 14 });
  cyl(g, mats.black(), 0.09, 0.14, 0, 0.0, 0.7, { seg: 10 });
}
