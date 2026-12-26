/**
 * Parts the concrete pump is made of: welded box girders, 125 mm line with its clamps, hydraulic cylinders, levers and
 * hoses. `weld` draws a whole moving part in one call, each point with its own paint.
 */
import * as THREE from "three";
import { mergeGeometries } from "three/examples/jsm/utils/BufferGeometryUtils.js";
import { bakingFree, bar, box, cyl, grime, mats, node, prism, v3, type V3, type Wear } from "./kit";
import type { XY } from "./pump-boom";
import { bright, chassis, turn } from "./running";
import { bound } from "./bound";
import { atOnce } from "./slowly";
import { still } from "./still";

export const TAU = Math.PI * 2;

/** How finely a machine is drawn. `seg` thins out round parts; `fine` parts are left off from far away. */
export interface Detail {
  fine: boolean;
  seg(n: number): number;
  /** Points closer than this become one, metres. */
  grain: number;
  /** Keeps its curves round, though the fine parts are left off. */
  round?: boolean;
}
export const FULL: Detail = { fine: true, seg: (n) => n, grain: 0 };
/** Every part, with rounder ones thinned out: for a machine that is some 50 m away. */
export const MIDDLE: Detail = { fine: true, seg: (n) => Math.max(6, Math.round(n * 0.4)), grain: 0.012 };
/** For a small screen that comes close: no small parts, but round where it is round. */
export const NEAR: Detail = { fine: false, round: true, seg: (n) => Math.max(6, Math.round(n * 0.4)), grain: 0.012 };
export const LIGHT: Detail = { fine: false, seg: (n) => Math.max(5, Math.round(n * 0.26)), grain: 0.096 };
/** Steps along a curve: `n` of them up close, `few` from far away. Always even, as the bands of a drum halve them. */
export const stepsOf = (d: Detail, n: number, few: number): number => (d.fine ? n : d.round ? Math.max(few, 2 * Math.round(n * 0.31)) : few);

/* ---------- One mesh for each moving part ---------- */

/** What lies on the paint: the site's mud, or concrete that has splashed and set. */
export type Dirt = "site" | "concrete";
const coats = new Map<Dirt, THREE.MeshPhysicalMaterial>();
/** The kit's weathered enamel, with colour, metalness, roughness and gloss read from each point. */
export function enamel(kind: Dirt): THREE.MeshPhysicalMaterial {
  if (!coats.has(kind)) coats.set(kind, coating(kind));
  return coats.get(kind)!;
}
/** The same enamel as a material of its own, for a part that is cut open by clipping planes. */
export function coating(kind: Dirt): THREE.MeshPhysicalMaterial {
  const dirty = kind === "site" ? { variation: 0.8 } : { variation: 0.8, mud: "#9d998f", dust: "#b0aba0", scale: 0.55 };
  const coat = grime(new THREE.MeshPhysicalMaterial({ vertexColors: true, metalness: 1, roughness: 1, clearcoat: 1, clearcoatRoughness: 0.3 }), dirty);
  const dirt = coat.onBeforeCompile;
  coat.onBeforeCompile = (s, r) => {
    dirt.call(coat, s, r);
    s.vertexShader = s.vertexShader
      .replace("#include <common>", "#include <common>\nattribute vec3 finish;\nvarying vec3 vFinish;")
      .replace("#include <begin_vertex>", "#include <begin_vertex>\nvFinish = finish;");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", "#include <common>\nvarying vec3 vFinish;")
      .replace("#include <roughnessmap_fragment>", "#include <roughnessmap_fragment>\nroughnessFactor = vFinish.y;")
      .replace("#include <metalnessmap_fragment>", "#include <metalnessmap_fragment>\nmetalnessFactor = vFinish.x;")
      .replace("#include <lights_physical_fragment>", "#include <lights_physical_fragment>\nmaterial.clearcoat *= vFinish.z;");
  };
  coat.customProgramCacheKey = () => "pump-enamel";
  coat.name = "enamel";
  return coat;
}

/** Merges a part tree into one mesh, plus one for each glass, lens or printed tape in it. */
export const weld = (d: Detail, root: THREE.Object3D, wear: Wear, frame?: THREE.Matrix4, dirt?: Dirt): THREE.Group => atOnce(welding(d, root, wear, frame, dirt));
/** The same in short steps. */
export function* welding(d: Detail, root: THREE.Object3D, wear: Wear, frame?: THREE.Matrix4, dirt: Dirt = "site"): Generator<void, THREE.Group> {
  // Thin bars would vanish with the small parts, so they are joined on afterwards.
  const thin = new THREE.Group();
  if (d.grain) {
    root.updateMatrixWorld(true);
    const bars: THREE.Object3D[] = [];
    root.traverse((o) => void (o.userData.thin && bars.push(o)));
    for (const o of bars) thin.attach(o);
  }
  const baked = yield* bakingFree(root, wear, frame);
  if (thin.children.length) for (const o of [...(yield* bakingFree(thin, wear, frame)).children]) baked.add(Object.assign(o, { userData: { thin: true } }));
  const plain: THREE.BufferGeometry[] = [];
  const slim: THREE.BufferGeometry[] = [];
  for (const o of [...baked.children] as THREE.Mesh[]) {
    const m = o.material as THREE.MeshPhysicalMaterial;
    if (m.map || m.normalMap || m.transparent || m.emissive.getHex() || m.side !== THREE.FrontSide) {
      if (d.grain && !m.transparent) yield* coarse(o.geometry, d.grain);
      continue;
    }
    yield;
    const g = o.geometry;
    const n = g.getAttribute("position").count;
    const dirt = (m.userData.grime as { gAmt: { value: THREE.Vector4 } } | undefined)?.gAmt.value;
    const w = g.getAttribute("wear") as THREE.BufferAttribute;
    const [c, f] = [new Float32Array(n * 3), new Float32Array(n * 3)];
    const { r, g: green, b } = m.color;
    for (let i = 0; i < n; i++) {
      [c[i * 3], c[i * 3 + 1], c[i * 3 + 2]] = [r, green, b];
      [f[i * 3], f[i * 3 + 1], f[i * 3 + 2]] = [m.metalness, m.roughness, m.clearcoat ?? 0];
      w.setXYZ(i, w.getX(i) * (dirt?.x ?? 0.25), w.getY(i) * (dirt?.y ?? 0.35), w.getZ(i));
    }
    g.setAttribute("color", new THREE.BufferAttribute(c, 3));
    g.setAttribute("finish", new THREE.BufferAttribute(f, 3));
    g.deleteAttribute("uv");
    // Parts of one part must agree on how they number their points.
    if (!(g.index!.array instanceof Uint32Array)) g.setIndex(new THREE.BufferAttribute(new Uint32Array(g.index!.array), 1));
    (o.userData.thin ? slim : plain).push(g);
    o.removeFromParent();
  }
  yield;
  if (plain.length) {
    let all = mergeGeometries(plain);
    yield;
    if (d.grain) yield* coarse(all, d.grain);
    if (slim.length) all = mergeGeometries([all, ...slim]);
    bound(all);
    const mesh = new THREE.Mesh(still(all), enamel(dirt));
    for (const g of plain) g.dispose();
    mesh.castShadow = mesh.receiveShadow = true;
    baked.add(mesh);
  }
  return baked;
}

/** Joins points that share a cell of `grain` metres and drops the faces that close up, so small parts vanish and flat ones stay whole. */
function* coarse(g: THREE.BufferGeometry, grain: number): Generator<void> {
  const [p, n, tone, old] = [g.getAttribute("position"), g.getAttribute("normal"), g.getAttribute("color"), g.getIndex()!.array];
  // A cell's number holds 17 bits for each axis, and so does a face's for each of its cells.
  const B = 131072;
  const cell = (x: number) => Math.round(x / grain) + B / 2;
  /** The first point in each cell, and its number in order of coming. */
  const first = new Map<number, number>();
  const leads: number[] = [];
  /** Points that look different ways stay apart, so edges stay sharp. */
  const same = new Map<number, number>();
  const tones = new Map<number, number>();
  const [lead, twin] = [new Uint32Array(p.count), new Uint32Array(p.count)];
  for (let i = 0; i < p.count; i++) {
    if (i % 5000 === 4999) yield;
    const key = (cell(p.getX(i)) * B + cell(p.getY(i))) * B + cell(p.getZ(i));
    let at = first.get(key);
    if (at === undefined) {
      first.set(key, (at = leads.length));
      leads.push(i);
    }
    const dye = tone ? tone.getX(i) : 0;
    if (!tones.has(dye)) tones.set(dye, tones.size);
    const look = (((at * 5 + Math.round(n.getX(i) * 2) + 2) * 5 + Math.round(n.getY(i) * 2) + 2) * 5 + Math.round(n.getZ(i) * 2) + 2) * 4096 + tones.get(dye)!;
    if (!same.has(look)) same.set(look, i);
    const k = leads[at]!;
    p.setXYZ(i, p.getX(k), p.getY(k), p.getZ(k));
    lead[i] = at;
    twin[i] = same.get(look)!;
  }
  const seen = new Set<number>();
  const keep: number[] = [];
  for (let i = 0; i < old.length; i += 3) {
    if (i % 30000 === 29997) yield;
    const [a, b, c] = [lead[old[i]!]!, lead[old[i + 1]!]!, lead[old[i + 2]!]!];
    if (a === b || b === c || a === c) continue;
    const low = Math.min(a, b, c);
    const face = low === a ? (a * B + b) * B + c : low === b ? (b * B + c) * B + a : (c * B + a) * B + b;
    if (seen.has(face)) continue;
    seen.add(face);
    keep.push(twin[old[i]!]!, twin[old[i + 1]!]!, twin[old[i + 2]!]!);
  }
  g.setIndex(keep);
}
/** Draws `count` of one part in a single call. The result puts copy `i` where a matrix says. */
export function copies(parent: THREE.Object3D, part: THREE.Group, count: number): (i: number, m: THREE.Matrix4) => void {
  const all = (part.children as THREE.Mesh[]).map((c) => {
    const k = new THREE.InstancedMesh(c.geometry, c.material, count);
    k.castShadow = c.castShadow;
    k.receiveShadow = c.receiveShadow;
    parent.add(k);
    return k;
  });
  return (i, m) => {
    for (const k of all) {
      k.setMatrixAt(i, m);
      k.instanceMatrix.needsUpdate = true;
      // Worked out again from the new places when next asked for.
      k.boundingBox = k.boundingSphere = null;
    }
  };
}

/* ---------- Plates and girders ---------- */

/** The outline round a set of circles, counter-clockwise: the shape of a plate that ties pins together. */
export function round(d: Detail, circles: readonly (readonly [x: number, y: number, r: number])[]): [number, number][] {
  const n = d.fine ? 18 : 8;
  const all = circles.flatMap(([x, y, r]) => Array.from({ length: n }, (_, i): [number, number] => [x + r * Math.cos((i / n) * TAU), y + r * Math.sin((i / n) * TAU)])).sort((p, q) => p[0] - q[0] || p[1] - q[1]);
  const half = (points: [number, number][]) => {
    const h: [number, number][] = [];
    for (const p of points) {
      while (h.length > 1) {
        const [a, b] = [h.at(-2)!, h.at(-1)!];
        if ((b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]) > 1e-9) break;
        h.pop();
      }
      h.push(p);
    }
    return h.slice(0, -1);
  };
  return [...half(all), ...half([...all].reverse())];
}
/** A band of thickness `t` along a line of points, grown to the left of its direction. */
export function band(line: readonly XY[], t: number): [number, number][] {
  const off = line.map((p, i): [number, number] => {
    const [a, b] = [line[Math.max(0, i - 1)]!, line[Math.min(line.length - 1, i + 1)]!];
    const d = Math.hypot(b[0] - a[0], b[1] - a[1]);
    return [p[0] - ((b[1] - a[1]) / d) * t, p[1] + ((b[0] - a[0]) / d) * t];
  });
  return [...line.map(([x, y]): [number, number] => [x, y]), ...off.reverse()];
}
/** A flat plate in the x-y plane, its middle at `z`. */
export const slab = (g: THREE.Object3D, mat: THREE.Material, outline: [number, number][], t: number, z: number, o: { bevel?: number; holes?: [number, number][][] } = {}) =>
  prism(g, mat, outline, t, "xy", z, { bevel: o.bevel ?? Math.min(0.003, t * 0.25), holes: o.holes });
/** A pin across the x-y plane with a retaining plate at each end. */
export function pin(g: THREE.Object3D, d: Detail, x: number, y: number, r: number, half: number) {
  const steel = mats.steel();
  cyl(g, steel, r, 2 * half, x, y, 0, { axis: "z", seg: d.seg(20) });
  if (!d.fine) return;
  for (const s of [1, -1]) {
    box(g, chassis, r * 1.7, 0.012, 0.012, x, y + r * 0.55, s * (half + 0.004), { r: 0 });
    for (const k of [-0.55, 0.55]) cyl(g, bright, 0.008, 0.012, x + k * r, y + r * 0.55, s * (half + 0.014), { axis: "z", seg: 6 });
    // Grease nipple.
    cyl(g, bright, 0.006, 0.016, x, y - r * 0.4, s * (half + 0.008), { axis: "z", seg: 6 });
  }
}
/** A turned collar round a pin on the outside of a plate, facing `s`. */
export const boss = (g: THREE.Object3D, mat: THREE.Material, d: Detail, x: number, y: number, z: number, s: number, r0: number, r1: number, h: number) =>
  turn(g, mat, s > 0 ? [[r1, 0], [r1, h * 0.7], [r1 - h * 0.3, h], [r0, h]] : [[r0, -h], [r1 - h * 0.3, -h], [r1, -h * 0.7], [r1, 0]], x, y, z, { axis: "z", seg: d.seg(28) });

/* ---------- Pipe ---------- */

/** Points along a path of straights joined by bends of radius `bend`. */
export function route(points: readonly V3[], bend: number, steps = 8): V3[] {
  const out: V3[] = [points[0]!.clone()];
  for (let i = 1; i < points.length - 1; i++) {
    const p = points[i]!;
    const [u, w] = [points[i - 1]!.clone().sub(p).normalize(), points[i + 1]!.clone().sub(p).normalize()];
    const half = Math.acos(THREE.MathUtils.clamp(u.dot(w), -1, 1)) / 2;
    if (half > 1.565) {
      out.push(p.clone());
      continue;
    }
    const mid = u.clone().add(w).normalize();
    const centre = p.clone().addScaledVector(mid, bend / Math.sin(half));
    const a = p.clone().addScaledVector(u, bend / Math.tan(half)).sub(centre);
    const b = p.clone().addScaledVector(w, bend / Math.tan(half)).sub(centre);
    const sweep = Math.PI - 2 * half;
    const n = Math.max(2, Math.ceil((steps * sweep) / (Math.PI / 2)));
    for (let k = 0; k <= n; k++) {
      const t = (k / n) * sweep;
      out.push(centre.clone().addScaledVector(a, Math.sin(sweep - t) / Math.sin(sweep)).addScaledVector(b, Math.sin(t) / Math.sin(sweep)));
    }
  }
  out.push(points.at(-1)!.clone());
  return out;
}
/** A run of three-sided bars that stays however coarse the rest is drawn. */
export function wire(g: THREE.Object3D, mat: THREE.Material, points: readonly V3[], r: number) {
  for (let i = 0; i + 1 < points.length; i++) bar(g, mat, points[i]!, points[i + 1]!, r, 3).userData.thin = true;
}
/** A round skin along a path of points. `r` may change along it. */
export function sweep(path: readonly V3[], r: number | ((share: number) => number), radial: number, closed = true): THREE.BufferGeometry {
  const n = path.length;
  const pos: number[] = [];
  const nrm: number[] = [];
  const uv: number[] = [];
  const idx: number[] = [];
  let run = 0;
  const tangent = (i: number) => path[Math.min(n - 1, i + 1)]!.clone().sub(path[Math.max(0, i - 1)]!).normalize();
  let t = tangent(0);
  const side = Math.abs(t.y) > 0.9 ? v3(1, 0, 0) : v3(0, 1, 0);
  const u = side.addScaledVector(t, -side.dot(t)).normalize();
  const q = new THREE.Quaternion();
  const w = v3();
  for (let i = 0; i < n; i++) {
    const next = tangent(i);
    u.applyQuaternion(q.setFromUnitVectors(t, next));
    u.addScaledVector(next, -u.dot(next)).normalize();
    t = next;
    w.crossVectors(t, u);
    if (i) run += path[i]!.distanceTo(path[i - 1]!);
    const rad = typeof r === "number" ? r : r(i / (n - 1));
    for (let k = 0; k <= radial; k++) {
      const a = (k / radial) * TAU;
      const [c, s] = [Math.cos(a), Math.sin(a)];
      const [x, y, z] = [u.x * c + w.x * s, u.y * c + w.y * s, u.z * c + w.z * s];
      nrm.push(x, y, z);
      uv.push(a * rad, run);
      pos.push(path[i]!.x + x * rad, path[i]!.y + y * rad, path[i]!.z + z * rad);
      if (i && k) {
        const e = i * (radial + 1) + k;
        idx.push(e - radial - 2, e - radial - 1, e, e - radial - 2, e, e - 1);
      }
    }
  }
  if (closed)
    for (const end of [0, n - 1]) {
      const c = pos.length / 3;
      const [p, d] = [path[end]!, tangent(end).multiplyScalar(end ? 1 : -1)];
      const ring = end * (radial + 1);
      pos.push(p.x, p.y, p.z);
      nrm.push(d.x, d.y, d.z);
      uv.push(0, 0);
      for (let k = 0; k <= radial; k++) {
        pos.push(pos[(ring + k) * 3]!, pos[(ring + k) * 3 + 1]!, pos[(ring + k) * 3 + 2]!);
        nrm.push(d.x, d.y, d.z);
        uv.push(Math.cos((k / radial) * TAU) * 0.1, Math.sin((k / radial) * TAU) * 0.1);
        if (k) idx.push(...(end ? [c, c + k, c + k + 1] : [c, c + k + 1, c + k]));
      }
    }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute(nrm, 3));
  g.setAttribute("uv", new THREE.Float32BufferAttribute(uv, 2));
  g.setIndex(idx);
  return g;
}
export function pipe(g: THREE.Object3D, mat: THREE.Material, d: Detail, points: readonly V3[], r: number, bend = 0, radial = 20) {
  const m = new THREE.Mesh(sweep(bend ? route(points, bend, d.fine ? 8 : 3) : points, r, d.seg(radial)), mat);
  g.add(m);
  return m;
}
/**
 * A thick-walled pipe with a window cut in it, from angle `a0` round to `a1`. Angles are measured from `side` towards
 * (direction of the path) x (side). `cut` colours the sawn edges.
 */
export function window(g: THREE.Object3D, skin: THREE.Material, cut: THREE.Material, path: readonly V3[], inner: (share: number) => number, outer: (share: number) => number, side: V3, a0: number, a1: number, radial = 28) {
  const n = path.length;
  const frames = path.map((p, i) => {
    const t = path[Math.min(n - 1, i + 1)]!.clone().sub(path[Math.max(0, i - 1)]!).normalize();
    const u = side.clone().addScaledVector(t, -side.dot(t)).normalize();
    return { p, t, u, w: t.clone().cross(u), share: i / (n - 1) };
  });
  const ray = (i: number, a: number) => frames[i]!.u.clone().multiplyScalar(Math.cos(a)).addScaledVector(frames[i]!.w, Math.sin(a));
  const sheet = (mat: THREE.Material, rows: { at: V3; out: V3 }[][]) => {
    const [pos, nrm, idx]: [number[], number[], number[]] = [[], [], []];
    const across = rows[0]!.length;
    rows.forEach((row, i) => row.forEach(({ at, out }, k) => {
      pos.push(at.x, at.y, at.z);
      nrm.push(out.x, out.y, out.z);
      if (!i || !k) return;
      const e = i * across + k;
      const quad = [e - across - 1, e - across, e, e - 1];
      // Wind each face to agree with the way it looks.
      const [A, B, C] = [rows[i - 1]![k - 1]!.at, rows[i - 1]![k]!.at, row[k]!.at];
      const turn = B.clone().sub(A).cross(C.clone().sub(A)).dot(out) < 0;
      idx.push(...(turn ? [quad[0]!, quad[2]!, quad[1]!, quad[0]!, quad[3]!, quad[2]!] : [quad[0]!, quad[1]!, quad[2]!, quad[0]!, quad[2]!, quad[3]!]));
    }));
    const geo = new THREE.BufferGeometry();
    geo.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
    geo.setAttribute("normal", new THREE.Float32BufferAttribute(nrm, 3));
    geo.setIndex(idx);
    g.add(new THREE.Mesh(geo, mat));
  };
  const angles = Array.from({ length: radial + 1 }, (_, k) => a0 + ((a1 - a0) * k) / radial);
  const at = (i: number, a: number, r: (share: number) => number) => frames[i]!.p.clone().addScaledVector(ray(i, a), r(frames[i]!.share));
  sheet(skin, frames.map((_, i) => angles.map((a) => ({ at: at(i, a, outer), out: ray(i, a) }))));
  sheet(skin, frames.map((_, i) => angles.map((a) => ({ at: at(i, a, inner), out: ray(i, a).negate() }))));
  for (const [a, s] of [[a0, -1], [a1, 1]] as const)
    sheet(cut, frames.map((_, i) => [inner, outer].map((r) => ({ at: at(i, a, r), out: ray(i, a + (s * Math.PI) / 2) }))));
  for (const [i, s] of [[0, -1], [n - 1, 1]] as const) sheet(cut, [inner, outer].map((r) => angles.map((a) => ({ at: at(i, a, r), out: frames[i]!.t.clone().multiplyScalar(s) }))));
}
const from = v3(0, 0, 1);
/** Turns a group so that its z lies along `axis`. */
export function along(g: THREE.Object3D, at: V3, axis: V3, roll = 0): THREE.Group {
  const n = node(g, at.x, at.y, at.z);
  n.quaternion.setFromUnitVectors(from, axis.clone().normalize());
  n.rotateZ(roll);
  return n;
}
/** A two-piece clamp over the raised ends of two pipes, with its hinge and toggle. */
export function clamp(g: THREE.Object3D, mat: THREE.Material, d: Detail, at: V3, axis: V3, r: number, roll = 0) {
  const n = along(g, at, axis, roll);
  const h = 0.031;
  turn(n, mat, [[r * 0.72, -h], [r * 0.93, -h], [r, -h * 0.75], [r, h * 0.75], [r * 0.93, h], [r * 0.72, h]], 0, 0, 0, { axis: "z", seg: d.seg(26) });
  if (!d.fine) return;
  for (const s of [1, -1]) {
    box(n, mat, 0.045, 0.03, 0.05, s * (r + 0.012), 0.017, 0, { r: 0 });
    box(n, mat, 0.045, 0.03, 0.05, s * (r + 0.012), -0.017, 0, { r: 0 });
    cyl(n, bright, 0.007, 0.095, s * (r + 0.016), 0, 0, { seg: 6 });
    cyl(n, bright, 0.012, 0.012, s * (r + 0.016), 0.04, 0, { seg: 6 });
  }
}
/** Bands of tape wound along a white pipe. */
export function stripes(g: THREE.Object3D, red: THREE.Material, a: V3, b: V3, r: number, lanes = 3) {
  const n = along(g, a, b.clone().sub(a));
  const len = a.distanceTo(b);
  const [slices, across] = [8, 5];
  {
    const [pos, nrm, idx]: [number[], number[], number[]] = [[], [], []];
    for (let l = 0; l < lanes; l++) {
      const base = pos.length / 3;
      for (let i = 0; i <= slices; i++)
        for (let k = 0; k <= across; k++) {
          const th = ((l + k / across / 2) / lanes) * TAU + (i / slices) * (len / r) * 0.7;
          pos.push(r * Math.cos(th), r * Math.sin(th), (i / slices) * len);
          nrm.push(Math.cos(th), Math.sin(th), 0);
          if (i && k) {
            const e = base + i * (across + 1) + k;
            idx.push(e - across - 2, e - across - 1, e, e - across - 2, e, e - 1);
          }
        }
    }
    const geo = new THREE.BufferGeometry();
    geo.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
    geo.setAttribute("normal", new THREE.Float32BufferAttribute(nrm, 3));
    geo.setIndex(idx);
    n.add(new THREE.Mesh(geo, red));
  }
}

/* ---------- Hydraulic cylinders ---------- */

export interface Ram {
  /** Stretches cylinder `i` of the set from pin `a` on its barrel to pin `b` on its rod. */
  set(a: V3, b: V3, i?: number): void;
}
export interface RamSpec {
  bore: number;
  rod: number;
  /** Pin to pin, shut and open. */
  closed: number;
  open: number;
  /** Width of the two eyes along their pins, and the pins' radius. */
  eye?: number;
  pin?: number;
  /** Where the pins point. They are square to the cylinder. */
  axis?: V3;
}
/** One or more double-acting cylinders alike: welded barrel with its ports, hard line and valve block, bolted gland, chromed rod. */
export function ram(parent: THREE.Object3D, mat: THREE.Material, d: Detail, o: RamSpec, wear: Wear, count = 1): Ram {
  const wall = o.bore / 2 + Math.max(0.008, o.bore * 0.075);
  const eye = o.eye ?? wall * 1.1;
  const hole = o.pin ?? wall * 0.42;
  const collar = hole * 1.9;
  const end = o.closed - collar - 0.035;
  const barrel = new THREE.Group();
  // Eyes lie along the pins, which are this part's own z.
  turn(barrel, mat, [[hole, -eye / 2], [collar, -eye / 2], [collar, eye / 2], [hole, eye / 2]], 0, 0, 0, { axis: "z", seg: d.seg(24) });
  turn(barrel, mat, [[0, collar * 0.7], [wall * 0.9, collar * 0.86], [wall, collar + 0.02], [wall, end - 0.09], [wall + 0.014, end - 0.085], [wall + 0.014, end - 0.012], [wall + 0.004, end], [o.rod / 2, end]], 0, 0, 0, { axis: "y", seg: d.seg(28) });
  if (d.fine) {
    for (let i = 0; i < 8; i++) {
      const a = ((i + 0.5) * TAU) / 8;
      cyl(barrel, bright, 0.008, 0.012, Math.cos(a) * (wall - 0.004), end + 0.005, Math.sin(a) * (wall - 0.004), { seg: 6 });
    }
    // Load-holding valve at the base, a port at the gland, and the hard line between them.
    const low = collar + 0.11;
    box(barrel, chassis, 0.06, 0.1, 0.07, wall + 0.02, low, 0, { r: 0.006 });
    cyl(barrel, bright, 0.014, 0.05, wall + 0.03, low + 0.07, 0.015, { seg: 8 });
    box(barrel, mat, 0.045, 0.05, 0.045, wall + 0.012, end - 0.14, 0, { r: 0.006 });
    pipe(barrel, mats.steel(), d, [v3(wall + 0.022, low + 0.05, -0.018), v3(wall + 0.022, end - 0.12, -0.018)], 0.009, 0, 8);
    for (let y = low + 0.35; y < end - 0.25; y += 0.55) box(barrel, chassis, 0.03, 0.03, 0.045, wall + 0.012, y, -0.018, { r: 0 });
  }
  const stick = new THREE.Group();
  // Long enough to stay in the gland when open, short enough to clear the base when shut.
  const reach = Math.min(o.open - end + 0.09, o.closed - collar);
  cyl(stick, mats.chrome(), o.rod / 2, reach, 0, -reach / 2, 0, { seg: d.seg(22), open: true });
  turn(stick, mat, [[hole, -eye / 2], [collar, -eye / 2], [collar, eye / 2], [hole, eye / 2]], 0, 0, 0, { axis: "z", seg: d.seg(24) });
  if (d.fine) turn(stick, mat, [[o.rod / 2, -collar - 0.03], [o.rod / 2 + 0.012, -collar - 0.028], [o.rod / 2 + 0.012, -collar * 0.7], [0, -collar * 0.6]], 0, 0, 0, { axis: "y", seg: 20 });
  const [body, rod] = [copies(parent, weld(d, barrel, wear), count), copies(parent, weld(d, stick, wear), count)];
  const z = (o.axis ?? v3(0, 0, 1)).clone();
  const [x, y, square] = [v3(), v3(), v3()];
  const m = new THREE.Matrix4();
  return {
    set(a, b, i = 0) {
      y.subVectors(b, a).normalize();
      x.crossVectors(y, z).normalize();
      square.crossVectors(x, y);
      m.makeBasis(x, y, square);
      body(i, m.setPosition(a));
      rod(i, m.setPosition(b));
    },
  };
}

/* ---------- Levers ---------- */

/** Outline of a lever from an eye at the origin to one at (length, 0), its waist bowed sideways by `bow`. */
export function leverOutline(length: number, bow: number, eye: number, waist: number): [number, number][] {
  const n = 12;
  const mid = (t: number): XY => [length * t, 4 * bow * t * (1 - t)];
  const wide = (t: number) => waist + (eye - waist) * Math.abs(2 * t - 1) ** 2.2;
  const side = (s: number) => Array.from({ length: n + 1 }, (_, i): [number, number] => {
    const t = i / n;
    const slope = Math.atan2(4 * bow * (1 - 2 * t), length);
    return [mid(t)[0] - s * Math.sin(slope) * wide(t), mid(t)[1] + s * Math.cos(slope) * wide(t)];
  });
  const cap = (x: number, start: number) => Array.from({ length: 9 }, (_, i): [number, number] => [x + eye * Math.cos(start + ((i + 1) * Math.PI) / 10), eye * Math.sin(start + ((i + 1) * Math.PI) / 10)]);
  const lean = Math.atan2(4 * bow, length);
  return [...side(-1), ...cap(length, -Math.PI / 2 - lean), ...side(1).reverse(), ...cap(0, Math.PI / 2 + lean)];
}

/* ---------- Hoses that follow a joint ---------- */

export interface HoseEnd {
  at: V3;
  /** Unit vector along the hose, away from the first end and into the second. */
  along: V3;
}
/** A set of hoses of fixed length, redrawn as their ends move. `bulge` points where the slack goes. */
export function hoses(parent: THREE.Object3D, mat: THREE.Material, d: Detail, list: { r: number; length: number }[]) {
  const [steps, radial] = [d.fine ? 18 : 6, d.fine ? 7 : 3];
  const each = (steps + 1) * radial;
  const pos = new Float32Array(list.length * each * 3);
  const nrm = new Float32Array(pos.length);
  const idx: number[] = [];
  list.forEach((_, n) => {
    for (let i = 0; i < steps; i++)
      for (let k = 0; k < radial; k++) {
        const [a, b] = [n * each + i * radial + k, n * each + i * radial + ((k + 1) % radial)];
        idx.push(a, b, a + radial, b, b + radial, a + radial);
      }
  });
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.BufferAttribute(pos, 3));
  g.setAttribute("normal", new THREE.BufferAttribute(nrm, 3));
  g.setIndex(idx);
  const mesh = new THREE.Mesh(g, mat);
  mesh.castShadow = mesh.receiveShadow = true;
  mesh.frustumCulled = false;
  parent.add(mesh);
  const c = [v3(), v3(), v3(), v3()] as const;
  const [p, t, u, w, last] = [v3(), v3(), v3(), v3(), v3()];
  const at = (s: number, out: V3) => {
    const r = 1 - s;
    return out.set(0, 0, 0).addScaledVector(c[0], r * r * r).addScaledVector(c[1], 3 * r * r * s).addScaledVector(c[2], 3 * r * s * s).addScaledVector(c[3], s * s * s);
  };
  const shape = (a: HoseEnd, b: HoseEnd, bulge: V3, aside: number, reach: number, out: number) => {
    c[0].copy(a.at);
    c[1].copy(a.at).addScaledVector(a.along, reach).addScaledVector(bulge, out);
    c[2].copy(b.at).addScaledVector(b.along, -reach).addScaledVector(bulge, out);
    c[3].copy(b.at);
    c[1].z += aside;
    c[2].z += aside;
    let len = 0;
    last.copy(c[0]);
    for (let i = 1; i <= 16; i++) {
      at(i / 16, p);
      len += p.distanceTo(last);
      last.copy(p);
    }
    return len;
  };
  return {
    /** Lays hose `n` from `a` to `b` and takes up its slack towards `bulge`. It stands `aside` along z on its way. */
    lay(n: number, a: HoseEnd, b: HoseEnd, bulge: V3, aside = 0) {
      const { r, length } = list[n]!;
      const reach = length * 0.3;
      let [lo, hi] = [0, length];
      if (shape(a, b, bulge, aside, reach, 0) > length) hi = 0;
      for (let i = 0; i < 14 && hi; i++) {
        const mid = (lo + hi) / 2;
        if (shape(a, b, bulge, aside, reach, mid) > length) hi = mid;
        else lo = mid;
      }
      shape(a, b, bulge, aside, reach, lo);
      u.set(0, 0, 0);
      for (let i = 0; i <= steps; i++) {
        const s = i / steps;
        at(s, p);
        at(Math.min(1, s + 0.01), t).sub(at(Math.max(0, s - 0.01), last)).normalize();
        if (!i) u.set(0.13, 0.21, 0.97).normalize();
        u.addScaledVector(t, -u.dot(t)).normalize();
        w.crossVectors(t, u);
        for (let k = 0; k < radial; k++) {
          const a1 = (k / radial) * TAU;
          const [x, y] = [Math.cos(a1), Math.sin(a1)];
          const o = (n * each + i * radial + k) * 3;
          for (const [e, v] of [u.x * x + w.x * y, u.y * x + w.y * y, u.z * x + w.z * y].entries()) {
            nrm[o + e] = v;
            pos[o + e] = [p.x, p.y, p.z][e]! + v * r;
          }
        }
      }
      g.getAttribute("position").needsUpdate = true;
      g.getAttribute("normal").needsUpdate = true;
    },
  };
}
