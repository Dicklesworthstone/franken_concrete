/**
 * Parts the kiln, its tower and its cooler share: rings and sectors turned about the kiln's axis, rolled sections, bolts,
 * bearings, fans, motors, walkways and stairs. Metres, y up. Angles round x run from +y towards +z.
 */
import * as THREE from "three";
import { toCreasedNormals } from "three/examples/jsm/utils/BufferGeometryUtils.js";
import { mats, node, paint, v3, type PartWear, type V3 } from "./kit";
import { bar, bolt, box, cyl, grating, isCoarse, plain, round, sides, turn } from "./kiln-fuse";

export { bar, bolt, box, cyl, settle, settling, coarse, fromAfar, plain, turn } from "./kiln-fuse";

export const TAU = Math.PI * 2;
export const RAD = Math.PI / 180;
export type RX = [r: number, x: number];

/* ---------- Materials ---------- */

export const machine = plain(paint("#2f5871", { rough: 0.5, coat: 0.3 }));
export const guard = plain(paint("#d8a11d", { rough: 0.5, coat: 0.3 }));
export const railing = plain(paint("#dcae22", { rough: 0.52, coat: 0.25 }));
export const frame = plain(paint("#7d8587", { rough: 0.6, coat: 0.12 }));
export const casing = plain(paint("#bdb8ab", { rough: 0.62, coat: 0.08, metal: 0.15 }));
/** The tower's steelwork. */
export const girder = plain(paint("#4f6a74", { rough: 0.6, coat: 0.12 }));
export const forged = mats.steel();
export const floorMesh = grating;
export const concrete = mats.concrete();
export const cut = new THREE.MeshStandardMaterial({ color: "#c9cdd0", metalness: 0.9, roughness: 0.34, name: "sawn steel" });

/* ---------- Turned about x ---------- */

/**
 * Turns a profile of [radius, x] about the x axis, all the way round or from the angle `from` for `length`. The side to the
 * left of the profile's direction faces out: +x along an outer face, -x along a bore. Corners sharper than 35° stay hard.
 */
export function revolve(profile: RX[], seg = 64, from = 0, length = TAU): THREE.BufferGeometry {
  const n = Math.max(1, Math.round((round(seg) * length) / TAU));
  const pos: number[] = [];
  const nrm: number[] = [];
  const uv: number[] = [];
  const idx: number[] = [];
  const steps = profile.slice(1).map(([r, x], i) => {
    const [r0, x0] = profile[i]!;
    const l = Math.hypot(r - r0, x - x0) || 1;
    return { nx: -(r - r0) / l, nr: (x - x0) / l, l: Math.hypot(r - r0, x - x0) };
  });
  const closed = Math.hypot(profile[0]![0] - profile.at(-1)![0], profile[0]![1] - profile.at(-1)![1]) < 1e-9;
  const soft = (a: (typeof steps)[number] | undefined, b: (typeof steps)[number]): [number, number] => {
    if (!a || !a.l || a.nx * b.nx + a.nr * b.nr < 0.82) return [b.nx, b.nr];
    const l = Math.hypot(a.nx + b.nx, a.nr + b.nr);
    return [(a.nx + b.nx) / l, (a.nr + b.nr) / l];
  };
  let v = 0;
  steps.forEach((s, k) => {
    if (s.l < 1e-7) return;
    const before = steps[k - 1] ?? (closed ? steps.at(-1) : undefined);
    const after = steps[k + 1] ?? (closed ? steps[0] : undefined);
    const base = pos.length / 3;
    const ends: [RX, [number, number]][] = [[profile[k]!, soft(before, s)], [profile[k + 1]!, soft(after, s)]];
    ends.forEach(([[r, x], [nx, nr]], e) => {
      for (let i = 0; i <= n; i++) {
        const a = from + (length * i) / n;
        const [c, d] = [Math.cos(a), Math.sin(a)];
        pos.push(x, r * c, r * d);
        nrm.push(nx, nr * c, nr * d);
        uv.push(i / n, v + e * s.l);
      }
    });
    for (let i = 0; i < n; i++) {
      const [p, q] = [base + i, base + n + 1 + i];
      if (profile[k]![0] > 1e-6) idx.push(p, p + 1, q + 1);
      if (profile[k + 1]![0] > 1e-6) idx.push(p, q + 1, q);
    }
    v += s.l;
  });
  if (length < TAU - 1e-6 && closed) {
    const loop = profile.slice(0, -1);
    const flat = loop.map(([r, x]) => new THREE.Vector2(x, r));
    const tris = THREE.ShapeUtils.triangulateShape(flat, []);
    for (const [a, side] of [[from, -1], [from + length, 1]] as const) {
      const base = pos.length / 3;
      const [c, d] = [Math.cos(a), Math.sin(a)];
      for (const [r, x] of loop) {
        pos.push(x, r * c, r * d);
        nrm.push(0, -d * side, c * side);
        uv.push(r, x);
      }
      // The triangles come back counter-clockwise in (x, r), which faces along the turning.
      for (const [i, j, k] of tris as [number, number, number][]) idx.push(base + i, ...(side < 0 ? [base + k, base + j] : [base + j, base + k]));
    }
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute(nrm, 3));
  g.setAttribute("uv", new THREE.Float32BufferAttribute(uv, 2));
  g.setIndex(idx);
  return g;
}
export function add(parent: THREE.Object3D, mat: THREE.Material, g: THREE.BufferGeometry, wear?: PartWear): THREE.Mesh {
  const m = new THREE.Mesh(g, mat);
  if (wear) m.userData.wear = wear;
  parent.add(m);
  return m;
}
/** A solid hoop or a curved block: radii `r0` to `r1`, from `x0` to `x1`. */
export const hoop = (parent: THREE.Object3D, mat: THREE.Material, r0: number, r1: number, x0: number, x1: number, seg = 64, from = 0, length = TAU, wear?: PartWear) =>
  add(parent, mat, revolve([[r1, x0], [r1, x1], [r0, x1], [r0, x0], [r1, x0]], seg, from, length), wear);
/** Lays geometry drawn about z, such as a gear, about x with its zero angle at +y. */
export const ABOUT_X = new THREE.Matrix4().makeBasis(v3(0, 1, 0), v3(0, 0, 1), v3(1, 0, 0));
/** A frame at `angle` round x whose y points outwards and z along the turning. */
export const spoke = (parent: THREE.Object3D, angle: number, x = 0, r = 0) => {
  const g = node(parent, x, r * Math.cos(angle), r * Math.sin(angle));
  g.rotation.x = angle;
  return g;
};

/* ---------- Structure ---------- */

/** A rolled H-section from `a` to `b`: depth `h` along `up`, flange width `w`. */
export function hbeam(parent: THREE.Object3D, mat: THREE.Material, a: V3, b: V3, h = 0.3, w = 0.2, up: V3 = v3(0, 1, 0), wear?: PartWear) {
  const d = b.clone().sub(a);
  const len = d.length();
  d.normalize();
  const side = v3().crossVectors(Math.abs(d.dot(up)) > 0.99 ? v3(1, 0, 0) : up, d).normalize();
  const y = v3().crossVectors(d, side);
  const [tw, tf] = [Math.max(0.008, h * 0.035), Math.max(0.01, h * 0.05)];
  const [p, q, s] = [w / 2, h / 2, tw / 2];
  const line: [number, number][] = [[-p, -q], [p, -q], [p, -q + tf], [s, -q + tf], [s, q - tf], [p, q - tf], [p, q], [-p, q], [-p, q - tf], [-s, q - tf], [-s, -q + tf], [-p, -q + tf]];
  const pos: number[] = [];
  const put = ([u, v]: [number, number], t: number) => {
    const o = a.clone().addScaledVector(side, u).addScaledVector(y, v).addScaledVector(d, t);
    pos.push(o.x, o.y, o.z);
  };
  line.forEach((m, i) => {
    const n = line[(i + 1) % line.length]!;
    put(m, 0), put(n, 0), put(n, len), put(m, 0), put(n, len), put(m, len);
  });
  for (const [i, j, k, l] of [[0, 1, 2, 11], [10, 3, 4, 9], [8, 5, 6, 7]] as const) {
    for (const [m, n, o] of [[i, k, j], [i, l, k]] as const) put(line[m]!, 0), put(line[n]!, 0), put(line[o]!, 0);
    for (const [m, n, o] of [[i, j, k], [i, k, l]] as const) put(line[m]!, len), put(line[n]!, len), put(line[o]!, len);
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.computeVertexNormals();
  return add(parent, mat, g, wear);
}
/** A floor of open grating with its top at `y`. */
export function floor(parent: THREE.Object3D, w: number, d: number, x: number, y: number, z: number, t = 0.035, mat: THREE.Material = floorMesh) {
  return box(parent, mat, w, t, d, x, y - t / 2, z, { r: 0 });
}
/** Handrail to code: 42 in high with a knee rail, posts at most 1.8 m apart, and a toe board. */
/** With `near` it is drawn on a phone as well, for the camera comes close. */
export function handrail(parent: THREE.Object3D, points: V3[], o: { closed?: boolean; toe?: boolean; seg?: number; mat?: THREE.Material; near?: boolean } = {}) {
  const list = o.closed ? [...points, points[0]!] : points;
  const [m, seg] = [o.mat ?? railing, isCoarse() ? 3 : (o.seg ?? 5)];
  const up = (p: V3, h: number) => v3(p.x, p.y + h, p.z);
  if (isCoarse() && !o.near) return;
  for (let i = 0; i + 1 < list.length; i++) {
    const [a, b] = [list[i]!, list[i + 1]!];
    bar(parent, m, up(a, 1.067), up(b, 1.067), 0.022, seg);
    bar(parent, m, up(a, 0.55), up(b, 0.55), 0.017, seg);
    const n = Math.max(1, Math.ceil(a.distanceTo(b) / 1.8));
    for (let k = 0; k < n + (i === list.length - 2 && !o.closed ? 1 : 0); k++) {
      const p = a.clone().lerp(b, k / n);
      bar(parent, m, p, up(p, 1.067), 0.022, seg);
    }
    if (o.toe !== false) {
      const c = a.clone().lerp(b, 0.5);
      const flat = Math.hypot(b.x - a.x, b.z - a.z);
      const t = box(parent, m, 0.008, 0.1, flat, c.x, c.y + 0.055, c.z, { r: 0, ry: Math.atan2(b.x - a.x, b.z - a.z) });
      if (Math.abs(b.y - a.y) > 0.01) t.visible = false;
      if (!t.visible) t.removeFromParent();
    }
  }
}
/** A flight of grating treads between channel stringers with a rail on both sides. */
export function flight(parent: THREE.Object3D, a: V3, b: V3, width = 0.9, o: { rails?: boolean; seg?: number; near?: boolean } = {}) {
  const run = Math.hypot(b.x - a.x, b.z - a.z);
  const rise = b.y - a.y;
  const g = node(parent, a.x, a.y, a.z, { ry: Math.atan2(b.x - a.x, b.z - a.z) });
  const n = Math.round(rise / 0.19);
  if (isCoarse() && !o.near) return void bar(g, frame, v3(0, 0, 0), v3(0, rise, run), width / 2, 4);
  for (const s of [-1, 1]) {
    const x = (s * width) / 2;
    hbeam(g, frame, v3(x, -0.09, 0), v3(x, rise - 0.09, run), 0.2, 0.06);
    if (o.rails === false) continue;
    handrail(g, [v3(x, 0, 0), v3(x, rise, run)], { toe: false, seg: o.seg, near: o.near });
  }
  for (let i = 1; i < n; i++) box(g, floorMesh, width - 0.06, 0.03, 0.26, 0, (rise * i) / n - 0.015, (run * i) / n, { r: 0 });
}
/** A vertical ladder in a safety cage, climbing at (x, z) and facing `yaw`. */
export function cagedLadder(parent: THREE.Object3D, x: number, y0: number, y1: number, z: number, yaw = 0) {
  if (isCoarse()) return;
  const g = node(parent, x, 0, z, { ry: yaw });
  for (const s of [-0.24, 0.24]) box(g, railing, 0.05, y1 - y0 + 1.1, 0.012, s, (y0 + y1 + 1.1) / 2, 0, { r: 0 });
  for (let y = y0 + 0.3; y < y1 + 0.1; y += 0.3) cyl(g, railing, 0.012, 0.48, 0, y, 0, { axis: "x", seg: 5 });
  const arc = Array.from({ length: 9 }, (_, i) => v3(Math.cos(Math.PI * (i / 8)) * 0.36, 0, 0.06 + Math.sin(Math.PI * (i / 8)) * 0.68));
  arc.unshift(v3(0.24, 0, 0));
  arc.push(v3(-0.24, 0, 0));
  for (let y = y0 + 2.3; y < y1 + 1.1; y += 1.1)
    for (let i = 0; i + 1 < arc.length; i++) bar(g, railing, arc[i]!.clone().setY(y), arc[i + 1]!.clone().setY(y), 0.012, 4);
  for (const i of [2, 4, 5, 6, 8]) bar(g, railing, arc[i]!.clone().setY(y0 + 2.3), arc[i]!.clone().setY(y1 + 1), 0.01, 4);
}

/* ---------- Machinery ---------- */

/** A split pedestal bearing for a shaft along x at (x, y, z): base, body, cap with four bolts, end seals and a grease line. */
export function pedestal(parent: THREE.Object3D, mat: THREE.Material, x: number, y: number, z: number, r: number, width: number, drop: number, seg = 28) {
  const g = node(parent, x, y, z);
  const R = r * 1.95;
  if (isCoarse()) return void box(g, mat, width, drop + R * 0.9, R * 2.1, 0, (R * 0.9 - drop) / 2, 0);
  const shape = (top: boolean) => {
    const pts: THREE.Vector2[] = [];
    if (top) for (let i = 0; i <= seg / 2; i++) pts.push(new THREE.Vector2(R * Math.cos((Math.PI * i) / (seg / 2)), 0.012 + R * Math.sin((Math.PI * i) / (seg / 2))));
    else pts.push(new THREE.Vector2(-R, 0), new THREE.Vector2(-R * 1.18, -drop + 0.08), new THREE.Vector2(R * 1.18, -drop + 0.08), new THREE.Vector2(R, 0));
    const s = new THREE.Shape(pts);
    return new THREE.ExtrudeGeometry(s, { depth: width - 0.05, bevelEnabled: true, bevelSize: 0.022, bevelOffset: -0.022, bevelThickness: 0.025, bevelSegments: 1 }).translate(0, 0, -width / 2 + 0.025).rotateY(Math.PI / 2);
  };
  add(g, mat, toCreasedNormals(shape(true), 0.7));
  add(g, mat, shape(false));
  box(g, mat, width * 1.1, 0.09, R * 3.1, 0, -drop + 0.045, 0, { r: 0.012 });
  for (const s of [-1, 1]) {
    // Cap flange, its bolts, and the holding-down bolts.
    box(g, mat, width * 0.86, 0.1, R * 0.34, 0, 0.02, s * R * 1.1, { r: 0.012 });
    for (const e of [-1, 1]) {
      bolt(g, e * width * 0.28, 0.07, s * R * 1.12, "y", r * 0.13);
      cyl(g, forged, r * 0.075, r * 0.3, e * width * 0.28, 0.07 + r * 0.15, s * R * 1.12, { seg: 8 });
      bolt(g, e * width * 0.36, -drop + 0.09, s * R * 1.38, "y", r * 0.13);
    }
    turn(g, mats.black(), [[r * 1.02, 0], [r * 1.5, 0], [r * 1.5, 0.03], [r * 1.35, 0.045], [r * 1.02, 0.045]], s * width * 0.5, 0, 0, { axis: "x", seg, ry: s < 0 ? Math.PI : 0 });
  }
  box(g, mat, width * 0.42, 0.05, R * 0.7, 0, R + 0.015, 0, { r: 0.01 });
  for (const e of [-1, 1]) for (const s of [-1, 1]) bolt(g, e * width * 0.16, R + 0.04, s * R * 0.26, "y", 0.014);
}
/** A foot-mounted box-cooled motor along x with its shaft end towards `dir`. Length and body radius in metres. */
export function motor(parent: THREE.Object3D, mat: THREE.Material, x: number, y: number, z: number, length: number, r: number, dir = 1, fins = 26) {
  const g = node(parent, x, y, z, { ry: dir > 0 ? 0 : Math.PI });
  const L = length;
  turn(g, mat, [[0, -L / 2 - 0.02], [r * 0.7, -L / 2 - 0.02], [r * 0.98, -L / 2 + L * 0.04], [r * 0.98, -L * 0.34], [r * 0.9, -L * 0.33], [r * 0.9, L * 0.4], [r * 0.99, L * 0.41], [r * 0.99, L * 0.46], [r * 0.6, L / 2], [r * 0.25, L / 2 + 0.03], [0, L / 2 + 0.03]], 0, 0, 0, { axis: "x", seg: 28 });
  if (isCoarse()) return void box(g, mat, L * 0.7, r * 0.6, r * 1.9, 0, -r * 0.85, 0);
  for (let i = 0; i < fins; i++) {
    const a = ((i + 0.5) / fins) * TAU;
    if (Math.cos(a) < -0.86) continue;
    const s = spoke(g, a, L * 0.035, r * 0.94);
    box(s, mat, L * 0.7, r * 0.13, 0.012, 0, 0, 0, { r: 0 });
  }
  for (const s of [-1, 1]) {
    box(g, mat, L * 0.66, r * 0.12, r * 0.42, L * 0.03, -r * 1.06, s * r * 0.82, { r: 0.012 });
    box(g, mat, L * 0.5, r * 0.55, 0.03, L * 0.03, -r * 0.82, s * r * 0.72, { r: 0.004 });
    for (const e of [-1, 1]) bolt(g, L * 0.03 + e * L * 0.26, -r, s * r * 0.92, "y", r * 0.05);
  }
  box(g, mat, L * 0.26, r * 0.5, r * 0.62, L * 0.02, r * 0.35, r * 1.12, { r: 0.02 });
  box(g, mats.black(), L * 0.27, r * 0.05, r * 0.64, L * 0.02, r * 0.62, r * 1.12, { r: 0.006 });
  // Air inlet grille over the fan.
  for (const k of [0.25, 0.42, 0.58]) hoop(g, mats.black(), r * k, r * (k + 0.05), -L / 2 - 0.035, -L / 2 - 0.018, 24);
}
/** A single-inlet centrifugal fan: the shaft along x at (x, y, z), its scroll blowing along +z when `out` is 0. */
export function volute(parent: THREE.Object3D, mat: THREE.Material, x: number, y: number, z: number, r: number, width: number, out = 0, seg = 26) {
  const g = node(parent, x, y, z, { rx: out });
  const line: [number, number][] = [];
  // Archimedean scroll, opening towards the outlet on top.
  for (let i = 0; i <= seg; i++) {
    const a = 0.12 * TAU + ((TAU * 0.88) * i) / seg;
    const k = r * (1.02 + 0.55 * (i / seg));
    line.push([k * Math.cos(a), k * Math.sin(a)]);
  }
  const end = line.at(-1)!;
  line.push([end[0], 0]);
  // Drawn in (y, z): the outlet mouth runs along +z at the top.
  const top = r * 1.57;
  const shape = new THREE.Shape();
  line.forEach(([u, v], i) => (i ? shape.lineTo(u, -v) : shape.moveTo(u, -v)));
  shape.closePath();
  const body = new THREE.ExtrudeGeometry(shape, { depth: width, bevelEnabled: false }).translate(0, 0, -width / 2).applyMatrix4(ABOUT_X);
  add(g, mat, body);
  box(g, mat, width, r * 0.72, r * 1.5, 0, top - r * 0.36, r * 0.72, { r: 0.004 });
  for (const s of [-1, 1]) {
    // Rim angles and stiffening flats on both side plates.
    box(g, mat, 0.05, r * 0.05, r * 1.5, (s * width) / 2, top, r * 0.72, { r: 0 });
    for (const a of [0.4, 1.3, 2.2, 3.1]) {
      const q = spoke(g, a * 1.15 + 1.1, (s * width) / 2, r * 0.72);
      box(q, mat, 0.04, r * 0.9, 0.012, 0, 0, 0, { r: 0 });
    }
  }
  box(g, mat, width + 0.1, r * 0.78 + 0.08, 0.03, 0, top - r * 0.36, r * 1.47, { r: 0.004 });
  turn(g, mat, [[r * 0.6, 0], [r * 0.62, 0.02], [r * 0.66, r * 0.28], [r * 0.7, r * 0.3], [r * 0.7, r * 0.33], [r * 0.6, r * 0.33], [r * 0.55, 0.02]], width / 2, 0, 0, { axis: "x", seg });
  return g;
}
/** A round duct through points with straight runs, mitred bends and a flange ring at every joint. */
export function duct(parent: THREE.Object3D, mat: THREE.Material, points: V3[], r: number, o: { seg?: number; bend?: number; steps?: number; flange?: number; end?: number } = {}) {
  const seg = sides(o.seg ?? 28);
  const bend = o.bend ?? r * 1.6;
  const steps = o.steps ?? 4;
  // Replace each corner by a run of short mitred lobster-back pieces.
  const path: V3[] = [points[0]!.clone()];
  const joints: { at: V3; dir: V3 }[] = [];
  for (let i = 1; i + 1 < points.length; i++) {
    const [a, b, c] = [points[i - 1]!, points[i]!, points[i + 1]!];
    const [u, w] = [a.clone().sub(b).normalize(), c.clone().sub(b).normalize()];
    const half = Math.acos(THREE.MathUtils.clamp(u.dot(w), -1, 1)) / 2;
    const back = Math.min(bend / Math.tan(half), a.distanceTo(b) * 0.49, c.distanceTo(b) * 0.49);
    const [p, q] = [b.clone().addScaledVector(u, back), b.clone().addScaledVector(w, back)];
    joints.push({ at: p.clone(), dir: u.clone().negate() }, { at: q.clone(), dir: w.clone() });
    for (let k = 0; k <= steps; k++) {
      const t = k / steps;
      path.push(p.clone().multiplyScalar((1 - t) ** 2).addScaledVector(b, 2 * t * (1 - t)).addScaledVector(q, t * t));
    }
  }
  path.push(points.at(-1)!.clone());
  const radius = (i: number) => (o.end === undefined ? r : r + (o.end - r) * (i / (path.length - 1)));
  const pos: number[] = [];
  const nrm: number[] = [];
  const idx: number[] = [];
  let side = v3();
  path.forEach((p, i) => {
    const into = i ? p.clone().sub(path[i - 1]!).normalize() : path[1]!.clone().sub(p).normalize();
    const away = i + 1 < path.length ? path[i + 1]!.clone().sub(p).normalize() : into.clone();
    const dir = into.clone().add(away).normalize();
    if (!i) side = Math.abs(dir.y) > 0.9 ? v3(1, 0, 0) : v3(0, 1, 0);
    side.addScaledVector(dir, -side.dot(dir)).normalize();
    const other = v3().crossVectors(dir, side);
    const stretch = 1 / Math.max(0.5, into.dot(dir));
    const k = away.clone().sub(into);
    const across = k.lengthSq() > 1e-8 ? k.normalize() : undefined;
    for (let j = 0; j <= seg; j++) {
      const a = (j / seg) * TAU;
      const n = side.clone().multiplyScalar(Math.cos(a)).addScaledVector(other, Math.sin(a));
      const at = n.clone().multiplyScalar(radius(i));
      if (across) at.addScaledVector(across, at.dot(across) * (stretch - 1));
      pos.push(p.x + at.x, p.y + at.y, p.z + at.z);
      nrm.push(n.x, n.y, n.z);
    }
    if (!i) return;
    for (let j = 0; j < seg; j++) {
      const [e, f] = [(i - 1) * (seg + 1) + j, i * (seg + 1) + j];
      idx.push(e, e + 1, f + 1, e, f + 1, f);
    }
  });
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute(nrm, 3));
  g.setIndex(idx);
  add(parent, mat, g);
  // Flanges at the bends and along the straights.
  const ringAt = (at: V3, dir: V3, k: number) => {
    const f = add(parent, mat, revolve([[k, -0.03], [k * 1.035 + 0.03, -0.03], [k * 1.035 + 0.03, 0.03], [k, 0.03]], seg));
    f.position.copy(at);
    f.quaternion.setFromUnitVectors(v3(1, 0, 0), dir);
  };
  if (o.flange === 0) return;
  const every = o.flange ?? 5;
  for (const j of joints) ringAt(j.at, j.dir, r);
  for (let i = 0; i + 1 < points.length; i++) {
    const [a, b] = [i ? joints[i * 2 - 1]!.at : points[0]!, i + 2 < points.length ? joints[i * 2]!.at : points.at(-1)!];
    const [d, len] = [b.clone().sub(a).normalize(), a.distanceTo(b)];
    const n = Math.floor(len / every);
    for (let k = i ? 1 : 0; k <= (i + 2 < points.length ? n - 1 : n); k++) ringAt(a.clone().addScaledVector(d, n ? (len * k) / n : 0), d, r);
  }
}

/** A plate `width` thick along x, its middle at `x` and its outline drawn in (z, y). */
export function slabAcross(parent: THREE.Object3D, mat: THREE.Material, line: [z: number, y: number][], width: number, x: number, bevel = 0) {
  const s = new THREE.Shape(line.map(([a, b]) => new THREE.Vector2(-a, b)));
  const cutBack = isCoarse() ? 0 : bevel;
  const e = new THREE.ExtrudeGeometry(s, { depth: width - 2 * cutBack, bevelEnabled: cutBack > 0, bevelSize: cutBack, bevelOffset: -cutBack, bevelThickness: cutBack, bevelSegments: 1 });
  return add(parent, mat, e.translate(0, 0, -(width - 2 * cutBack) / 2).rotateY(Math.PI / 2).translate(x, 0, 0));
}

/* ---------- Skins ---------- */

/**
 * A skin through rings of points, with a hard edge at every ring. It faces away from the rings' middles, or towards them
 * when `inward` is set. `flat` keeps hard edges along it as well.
 */
export function loft(parent: THREE.Object3D, mat: THREE.Material, rings: V3[][], o: { closed?: boolean; inward?: boolean; flat?: boolean } = {}): THREE.Mesh {
  const n = rings[0]!.length;
  const [pos, idx]: [number[], number[]] = [[], []];
  for (let k = 0; k + 1 < rings.length; k++) {
    const base = pos.length / 3;
    for (const ring of [rings[k]!, rings[k + 1]!]) for (const p of ring) pos.push(p.x, p.y, p.z);
    for (let i = 0; i < (o.closed === false ? n - 1 : n); i++) {
      const [a, b] = [base + i, base + ((i + 1) % n)];
      idx.push(a, b, b + n, a, b + n, a + n);
    }
  }
  // Which way the first wide triangle faces settles the rest.
  const at = (i: number) => v3(pos[i * 3], pos[i * 3 + 1], pos[i * 3 + 2]);
  let turn = 0;
  const middle = rings.map((r) => r.reduce((s, p) => s.add(p), v3()).divideScalar(n));
  for (let t = 0; t < idx.length; t += 3) {
    const [a, b, c] = [at(idx[t]!), at(idx[t + 1]!), at(idx[t + 2]!)];
    const band = Math.floor(idx[t]! / (2 * n));
    turn += b.sub(a).cross(c.sub(a)).dot(a.sub(middle[band]!.clone().lerp(middle[band + 1]!, 0.5)));
  }
  if (turn < 0 !== !!o.inward) for (let t = 0; t < idx.length; t += 3) [idx[t + 1], idx[t + 2]] = [idx[t + 2]!, idx[t + 1]!];
  let g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setIndex(idx);
  if (o.flat) g = g.toNonIndexed();
  g.computeVertexNormals();
  return add(parent, mat, g);
}
