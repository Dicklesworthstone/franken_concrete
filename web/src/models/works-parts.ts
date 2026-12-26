/**
 * What a cement works is put together from, round the kiln line itself: walls of slip-formed concrete and of ribbed sheet,
 * silos, bucket elevators, stair towers, bag filters, galleries on trestles. Built to be seen from 40 to 400 m away.
 *
 * Metres, y up. A part that has a front faces +z before it is turned by `ry`.
 */
import * as THREE from "three";
import { grime, mats, node, paint, v3, type V3 } from "./kit";
import { also, isCoarse, round } from "./kiln-fuse";
import { add, bar, box, casing, concrete, cyl, duct, forged, frame, girder, hbeam, machine, plain, railing, TAU, turn } from "./kiln-parts";

/* ---------- Skins ---------- */

const LAID = (s: Parameters<THREE.Material["onBeforeCompile"]>[0], look: string) => {
  s.vertexShader = s.vertexShader.replace("#include <common>", "#include <common>\nvarying vec2 vWall;").replace("#include <begin_vertex>", "#include <begin_vertex>\nvWall = uv;");
  s.fragmentShader = s.fragmentShader
    .replace("#include <common>", "#include <common>\nvarying vec2 vWall;\nfloat wHash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }")
    .replace("float gDirt = max(gMud, gDust);", `float gDirt = max(gMud, gDust);\n${look}`);
};
/**
 * Concrete cast by a form that climbs 1.25 m at a time: each lift a shade of its own, a seam between two, and dust that
 * rain has carried down from the roof. Its `uv` are metres along the wall and metres below its top.
 */
export const slip = also(grime(new THREE.MeshStandardMaterial({ color: "#aba79d", roughness: 0.93, name: "slip-formed concrete" }), { scale: 0.08, mudAmount: 0.8 }), "works-slip", (s) =>
  LAID(
    s,
    `if (gVert > 0.7) {
  float lift = vWall.y / 1.25;
  float lw = fwidth(lift);
  float seen = 1.0 - smoothstep(0.35, 1.1, lw);
  float seam = 1.0 - smoothstep(0.03, 0.03 + 1.5 * lw, min(fract(lift), 1.0 - fract(lift)));
  float tone = wHash(vec2(floor(lift), 3.0)) - 0.5;
  float cloud = texture2D(gNoise, vec2(vWall.x * 0.006, vWall.y * 0.017)).r - 0.5;
  float run = texture2D(gNoise, vec2(vWall.x * 0.045, vWall.y * 0.0021)).a * 0.6 + texture2D(gNoise, vec2(vWall.x * 0.17, vWall.y * 0.006 + 0.3)).g * 0.4;
  float streak = smoothstep(0.44, 0.7, run) * (0.22 + 0.78 * exp(-vWall.y / 13.0));
  float pale = smoothstep(0.6, 0.8, texture2D(gNoise, vec2(vWall.x * 0.12 + 0.5, vWall.y * 0.003)).b) * exp(-vWall.y / 22.0);
  diffuseColor.rgb *= (1.0 + tone * 0.1 * seen + cloud * 0.3) * (1.0 - 0.16 * seam * seen) * (1.0 - 0.42 * streak) * (1.0 + 0.2 * pale);
}`,
  ),
);
/** Ribbed steel sheet: ribs a foot apart, sheets a metre wide and 7.3 m long, faded one by one and streaked at the laps. */
const sheeted = (name: string, color: string, metal: number) =>
  also(grime(new THREE.MeshStandardMaterial({ color, roughness: 0.58, metalness: metal, name }), { scale: 0.1, mudAmount: 0.8 }), "works-sheet", (s) => {
    LAID(
      s,
      `float ribs = 0.0; vec3 ribSide = vec3(0.0);
if (gVert > 0.7) {
  ribSide = normalize(vec3(gN.z, 0.0, -gN.x));
  float along = dot(vGPos, ribSide);
  float rib = along / 0.305, rw = fwidth(rib);
  float near_ = 1.0 - smoothstep(0.3, 0.9, rw);
  float q = fract(rib) - 0.5;
  float side_ = smoothstep(0.17, 0.2, abs(q)) * (1.0 - smoothstep(0.3, 0.33, abs(q)));
  ribs = sign(q) * side_ * near_;
  vec2 sheet = vec2(floor(along), floor(vGPos.y / 7.3));
  float lap = fract(vGPos.y / 7.3) * 7.3, lw = fwidth(vGPos.y);
  float line = (1.0 - smoothstep(0.05, 0.05 + 1.5 * lw, lap)) * (1.0 - smoothstep(0.3, 1.2, lw));
  float run = texture2D(gNoise, vec2(along * 0.11, vGPos.y * 0.004 + wHash(sheet) * 0.2)).a;
  float rust = smoothstep(0.62, 0.78, texture2D(gNoise, vec2(along * 0.31, vGPos.y * 0.01)).g) * smoothstep(1.6, 0.0, 7.3 - lap);
  diffuseColor.rgb *= (1.0 + 0.13 * (wHash(sheet) - 0.5)) * (1.0 - 0.16 * step(abs(q), 0.17) * near_) * (1.0 - 0.35 * line) * (1.0 - 0.3 * smoothstep(0.48, 0.75, run));
  diffuseColor.rgb = mix(diffuseColor.rgb, vec3(0.23, 0.115, 0.06), 0.45 * rust);
}`,
    );
    s.fragmentShader = s.fragmentShader.replace("#include <normal_fragment_maps>", "#include <normal_fragment_maps>\nnormal = normalize(normal + (viewMatrix * vec4(ribSide, 0.0)).xyz * ribs * 0.55);");
  });
export const blueSheet = sheeted("blue sheet", "#7f929b", 0.25);
export const paleSheet = sheeted("pale sheet", "#c1beb3", 0.15);
export const roofing = plain(paint("#626b6f", { rough: 0.6, coat: 0.1, metal: 0.3 }));
export const dark = plain(paint("#15181a", { rough: 0.8, coat: 0.02 }));
const door = plain(paint("#4a6876", { rough: 0.55, coat: 0.15 }));

/** A round wall of slip-formed concrete between two heights. */
export function drum(g: THREE.Object3D, x: number, z: number, r: number, y0: number, y1: number, o: { top?: number; seg?: number; r1?: number } = {}) {
  const [n, h] = [round(o.seg ?? 72), y1 - y0];
  const c = new THREE.CylinderGeometry(o.r1 ?? r, r, h, n, 1, true);
  const uv = c.getAttribute("uv");
  for (let i = 0; i < uv.count; i++) uv.setXY(i, uv.getX(i) * TAU * r, (1 - uv.getY(i)) * h + (o.top ?? 0));
  c.translate(x, (y0 + y1) / 2, z);
  return add(g, slip, c);
}
/** A block of the same concrete standing at `y`, with its upper edge `top` metres below the top of the wall it belongs to. */
export function pier(g: THREE.Object3D, w: number, h: number, d: number, x: number, y: number, z: number, o: { ry?: number; top?: number } = {}) {
  const c = new THREE.BoxGeometry(w, h, d);
  const uv = c.getAttribute("uv");
  for (let i = 0; i < uv.count; i++) uv.setXY(i, uv.getX(i) * (i < 8 ? d : w) + x * 0.7 + Math.floor(i / 4) * 5, (1 - uv.getY(i)) * h + (o.top ?? 0));
  const m = add(g, slip, c);
  m.position.set(x, y + h / 2, z);
  m.rotation.y = o.ry ?? 0;
  return m;
}

/* ---------- Small things that show how large the rest is ---------- */

/** Where lamps hang, and which way the wall behind each of them faces. */
export interface Lit {
  /** Lamps in the open. */
  lamps: V3[];
  /** Lamps on walls, with the light they throw down them: how far below the wall ends, and the way it faces about y. */
  walls: { at: V3; drop: number; ry: number }[];
  /** Red lamps that warn aircraft of what stands over 200 ft high. */
  beacons: V3[];
  /** Lighted windows: the middle, width, height and the way they face. */
  windows: { at: V3; w: number; h: number; ry: number }[];
}
/** A place given in the frame of `g`, in the frame of the whole works. */
export const placed = (g: THREE.Object3D, p: V3) => {
  g.updateWorldMatrix(true, false);
  return p.applyMatrix4(g.matrixWorld);
};
const facing = (g: THREE.Object3D, ry = 0) => {
  const d = v3(Math.sin(ry), 0, Math.cos(ry)).transformDirection(g.matrixWorld);
  return Math.atan2(d.x, d.z);
};
/** A lamp over a door or on a corner, on the wall at `z` that faces +z, or as `ry` says. */
export function wallLamp(g: THREE.Object3D, lit: Lit, x: number, y: number, z: number, drop = y, ry = 0) {
  const out = v3(Math.sin(ry), 0, Math.cos(ry));
  const at = v3(x, y, z).addScaledVector(out, 0.35);
  if (!isCoarse()) box(g, dark, 0.5, 0.22, 0.45, at.x, at.y + 0.12, at.z, { ry });
  const p = placed(g, at);
  lit.walls.push({ at: p.clone().addScaledVector(v3(Math.sin(facing(g, ry)), 0, Math.cos(facing(g, ry))), -0.2), drop, ry: facing(g, ry) });
  lit.lamps.push(p);
}
export function windowAt(g: THREE.Object3D, lit: Lit, x: number, y: number, z: number, w: number, h: number, on = true, ry = 0) {
  const out = v3(Math.sin(ry), 0, Math.cos(ry));
  if (!isCoarse()) box(g, dark, w + 0.24, h + 0.24, 0.24, x, y, z, { ry });
  if (on) lit.windows.push({ at: placed(g, v3(x, y, z).addScaledVector(out, 0.24)), w, h, ry: facing(g, ry) });
}
/** Rail along points at walking height, with posts: thinner than the kiln's own, which stands nearer. */
export function rail(g: THREE.Object3D, points: V3[], closed = false) {
  const list = closed ? [...points, points[0]!] : points;
  const up = (p: V3, h: number) => v3(p.x, p.y + h, p.z);
  for (let i = 0; i + 1 < list.length; i++) {
    const [a, b] = [list[i]!, list[i + 1]!];
    bar(g, railing, up(a, 1.07), up(b, 1.07), 0.04, 3);
    if (isCoarse()) continue;
    bar(g, railing, up(a, 0.55), up(b, 0.55), 0.03, 3);
    const n = Math.max(1, Math.round(a.distanceTo(b) / 2));
    for (let k = 0; k < n; k++) {
      const p = a.clone().lerp(b, k / n);
      bar(g, railing, p, up(p, 1.07), 0.035, 3);
    }
  }
}
const ring = (x: number, y: number, z: number, r: number, n: number) => Array.from({ length: n }, (_, i) => v3(x + r * Math.cos((i * TAU) / n), y, z + r * Math.sin((i * TAU) / n)));
const square = (x0: number, x1: number, y: number, z0: number, z1: number) => [v3(x0, y, z0), v3(x1, y, z0), v3(x1, y, z1), v3(x0, y, z1)];
/** A ladder in its cage up a wall at `z` that faces +z, with a landing every 9 m where the next one stands beside it. */
export function ladder(g: THREE.Object3D, x: number, y0: number, y1: number, z: number) {
  const n = Math.max(1, Math.round((y1 - y0) / 9));
  const step = (y1 - y0) / n;
  for (let i = 0; i < n; i++) {
    const [a, b] = [y0 + i * step, y0 + (i + 1) * step];
    const at = x + (i % 2 ? 0.9 : -0.9);
    for (const s of [-0.24, 0.24]) bar(g, railing, v3(at + s, a, z + 0.22), v3(at + s, b + 1, z + 0.22), 0.035, 3);
    if (!isCoarse()) {
      for (let y = a + 0.6; y < b; y += 0.6) bar(g, railing, v3(at - 0.24, y, z + 0.22), v3(at + 0.24, y, z + 0.22), 0.02, 3);
      for (let y = a + 2.4; y < b + 1; y += 1.5) {
        const hoop = [v3(at - 0.36, y, z + 0.22), v3(at - 0.3, y, z + 0.8), v3(at, y, z + 1), v3(at + 0.3, y, z + 0.8), v3(at + 0.36, y, z + 0.22)];
        for (let k = 0; k < 4; k++) bar(g, railing, hoop[k]!, hoop[k + 1]!, 0.022, 3);
      }
      for (const s of [-0.3, 0, 0.3]) bar(g, railing, v3(at + s, a + 2.4, z + (s ? 0.8 : 1)), v3(at + s, b + 0.9, z + (s ? 0.8 : 1)), 0.018, 3);
    }
    if (i + 1 < n) {
      box(g, frame, 3.2, 0.12, 1.3, x, b, z + 0.65);
      rail(g, [v3(x - 1.6, b, z + 0.05), v3(x - 1.6, b, z + 1.3), v3(x + 1.6, b, z + 1.3), v3(x + 1.6, b, z + 0.05)]);
    }
  }
}
/** A small filter that keeps a silo's or a belt's own dust in: casing on legs, hopper, fan, and a stub of a chimney. */
export function sock(g: THREE.Object3D, x: number, y: number, z: number, ry = 0, s = 1) {
  const p = node(g, x, y, z, { ry });
  p.scale.setScalar(s);
  box(p, casing, 1.9, 2.5, 1.7, 0, 2.9, 0);
  box(p, frame, 2.05, 0.12, 1.85, 0, 4.2, 0);
  turn(p, casing, [[0.25, 0.75], [1.24, 1.66]], 0, 0, 0, { seg: 4, ry: Math.PI / 4 });
  for (const a of [-0.85, 0.85]) for (const b of [-0.75, 0.75]) bar(p, frame, v3(a, 0, b), v3(a, 1.7, b), 0.06, 4);
  cyl(p, machine, 0.55, 0.5, 1.5, 3.4, 0, { axis: "z", seg: 14 });
  cyl(p, casing, 0.26, 2.6, 1.75, 4.9, 0, { seg: 10 });
  if (!isCoarse()) for (const k of [-0.5, 0, 0.5]) box(p, frame, 0.08, 2.5, 1.8, k, 2.9, 0);
}

/* ---------- Towers ---------- */

/** Open stairs in a steel frame: two flights a floor. */
export function stairs(g: THREE.Object3D, x: number, z: number, h: number, ry = 0) {
  const p = node(g, x, 0, z, { ry });
  const [w, l] = [2.7, 6.2];
  const n = Math.max(1, Math.round(h / 3.4));
  const rise = h / n;
  for (const a of [-w / 2, w / 2]) for (const b of [-l / 2, l / 2]) hbeam(p, girder, v3(a, 0, b), v3(a, h + 1.1, b), 0.26, 0.22, v3(0, 0, 1));
  for (let i = 0; i < n; i++) {
    const y = i * rise;
    for (const [s, from, to] of [[-1, 0, 0.5], [1, 0.5, 1]] as const) {
      const [a, b] = [v3((s * w) / 4, y + from * rise, (-s * l) / 2 + s * 1.05), v3((s * w) / 4, y + to * rise, (s * l) / 2 - s * 1.05)];
      const run = b.clone().sub(a);
      const f = box(p, frame, 1.05, 0.1, run.length(), (a.x + b.x) / 2, (a.y + b.y) / 2, (a.z + b.z) / 2);
      f.rotation.x = -Math.atan2(run.y, Math.abs(run.z)) * Math.sign(run.z);
      if (run.z < 0) f.rotation.x = Math.atan2(run.y, -run.z);
      for (const e of [-0.55, 0.55]) bar(p, railing, v3(a.x + e, a.y + 1, a.z), v3(b.x + e, b.y + 1, b.z), 0.035, 3);
      box(p, frame, w, 0.1, 1.05, 0, y + to * rise, (s * l) / 2 - s * 0.52);
      const edge = (s * l) / 2;
      rail(p, [v3(-w / 2, y + to * rise, edge - s), v3(-w / 2, y + to * rise, edge), v3(w / 2, y + to * rise, edge), v3(w / 2, y + to * rise, edge - s)]);
    }
    for (const a of [-w / 2, w / 2]) bar(p, girder, v3(a, y, -l / 2), v3(a, y + rise, l / 2), 0.05, 4);
  }
}
/** A bucket elevator in its lattice: the two legs of its casing, the boot in the ground, head, drive and landing. */
export function elevator(g: THREE.Object3D, x: number, z: number, h: number, ry = 0) {
  const p = node(g, x, 0, z, { ry });
  const [a, b] = [1.9, 1.5];
  for (const s of [-1, 1]) {
    box(p, casing, 1.05, h, 1.1, s * 0.95, h / 2, 0);
    if (!isCoarse()) for (let y = 3; y < h; y += 3) box(p, frame, 1.17, 0.1, 1.22, s * 0.95, y, 0);
  }
  for (const s of [-1, 1]) for (const e of [-1, 1]) hbeam(p, girder, v3(s * a, 0, e * b), v3(s * a, h, e * b), 0.24, 0.2);
  const bays = Math.round(h / 5);
  for (let i = 0; i < bays; i++) {
    const [y0, y1] = [(i * h) / bays, ((i + 1) * h) / bays];
    for (const s of [-1, 1]) {
      bar(p, girder, v3(-a, y1, s * b), v3(a, y1, s * b), 0.07, 4);
      bar(p, girder, v3(s * a, y1, -b), v3(s * a, y1, b), 0.07, 4);
      const k = i % 2 ? 1 : -1;
      bar(p, girder, v3(-a * k, y0, s * b), v3(a * k, y1, s * b), 0.05, 4);
      bar(p, girder, v3(s * a, y0, -b * k), v3(s * a, y1, b * k), 0.05, 4);
    }
  }
  box(p, frame, a * 2 + 1.8, 0.12, b * 2 + 1.8, 0, h - 1.4, 0);
  rail(p, square(-a - 0.9, a + 0.9, h - 1.4, -b - 0.9, b + 0.9), true);
  turn(p, casing, [[1.75, -0.6], [1.75, 0.6]], 0, h + 0.6, 0, { axis: "z", seg: 28 });
  for (const s of [-1, 1]) turn(p, casing, [[1.75, 0.6], [0, 0.6]], 0, h + 0.6, 0, { axis: "z", seg: 28, ry: s < 0 ? Math.PI : 0 });
  box(p, casing, 3.4, 1.5, 1.2, 0, h - 0.2, 0);
  box(p, machine, 1, 0.9, 1.3, 0, h + 0.7, 1.4);
  cyl(p, machine, 0.4, 1.3, 1.1, h + 0.7, 1.5, { axis: "x", seg: 14 });
  box(p, concrete, 4.6, 0.8, 3.8, 0, 0.4, 0);
}

/* ---------- Silos ---------- */

export interface Silo {
  x: number;
  z: number;
  r: number;
  h: number;
  /** Ribs on the outside in which the hoops of prestressing steel are anchored. */
  ribs?: number;
  /** Turns ribs, ladder and door, radians: 0 has the ladder towards +z. */
  ry?: number;
  /** A filter on the roof, and its place there as a share of the radius. */
  sock?: readonly [across: number, deep: number];
  climb?: boolean;
  door?: boolean;
}
/** A concrete silo from its footing to the filter on its roof. */
export function silo(g: THREE.Object3D, lit: Lit, o: Silo) {
  const p = node(g, o.x, 0, o.z, { ry: o.ry ?? 0 });
  const { r, h } = o;
  drum(p, 0, 0, r, -0.5, h);
  turn(p, concrete, [[r, h], [r + 0.3, h], [r + 0.3, h + 0.55], [r - 0.1, h + 0.55], [r - 0.1, h + 0.25], [0, h + 0.5]], 0, 0, 0, { seg: 72 });
  turn(p, concrete, [[r + 0.5, -0.5], [r + 0.5, 0.7], [r, 0.9]], 0, 0, 0, { seg: 72 });
  const ribs = o.ribs ?? 0;
  for (let i = 0; i < ribs; i++) {
    const a = ((i + 0.5) * TAU) / ribs;
    pier(p, 1.8, h + 0.5, 1.1, (r + 0.05) * Math.sin(a), 0, (r + 0.05) * Math.cos(a), { ry: a });
  }
  rail(p, ring(0, h + 0.5, 0, r - 0.05, isCoarse() ? 12 : 28), true);
  if (o.sock) sock(p, o.sock[0] * r, h + 0.45, o.sock[1] * r, 0.4);
  // Relief valve, manhole and the pipe that fills it.
  if (!isCoarse()) for (const [a, k, w] of [[1.1, 0.45, 0.5], [3.4, 0.6, 0.35], [4.6, 0.3, 0.3]] as const) cyl(p, casing, w, 1, k * r * Math.cos(a), h + 0.9, k * r * Math.sin(a), { seg: 12 });
  if (o.climb) ladder(p, 0, 0.5, h + 0.4, r);
  if (o.door) {
    box(p, girder, 5, 5.6, 1, 0, 2.8, r - 0.15);
    box(p, dark, 4.2, 5, 1.1, 0, 2.5, r - 0.12);
    wallLamp(p, lit, 0, 7, r, 7);
  }
}

/* ---------- Halls ---------- */

export interface Hall {
  x: number;
  z: number;
  w: number;
  h: number;
  d: number;
  ry?: number;
  mat?: THREE.Material;
  /** Doors in the front, by their middle: a lorry's, or a person's where the width is under 2 m. */
  doors?: readonly (readonly [x: number, w: number, h: number])[];
  /** Rows of windows by height, on the front and on the +x side. */
  windows?: readonly number[];
  /** Height of the band of louvres under the eaves. */
  louvres?: number;
  /** Ventilators along the ridge. */
  vents?: number;
  seed?: number;
}
/** A clad hall on a concrete plinth: doors, windows, a band of louvres, gutters and ventilators. Its frame stands on the ground. */
export function hall(g: THREE.Object3D, lit: Lit, o: Hall) {
  const p = node(g, o.x, 0, o.z, { ry: o.ry ?? 0 });
  const { w, h, d } = o;
  const mat = o.mat ?? blueSheet;
  box(p, mat, w, h - 2.2, d, 0, 2.2 + (h - 2.2) / 2, 0);
  pier(p, w + 0.3, 2.7, d + 0.3, 0, -0.5, 0, { top: 8 });
  box(p, roofing, w + 0.7, 0.55, d + 0.7, 0, h + 0.15, 0);
  // Corner flashings and rainwater pipes.
  for (const s of [-1, 1]) for (const e of [-1, 1]) box(p, roofing, 0.45, h - 2.2, 0.45, s * (w / 2 - 0.12), 2.2 + (h - 2.2) / 2, e * (d / 2 - 0.12));
  const pipes = Math.max(1, Math.round(w / 12));
  for (let i = 1; i < pipes; i++) cyl(p, roofing, 0.11, h - 0.5, -w / 2 + (i * w) / pipes, h / 2, d / 2 + 0.16, { seg: 6 });
  if (o.louvres) {
    const y = h - 1 - o.louvres / 2;
    for (const [a, long, ry] of [[d / 2, w - 2.4, 0], [w / 2, d - 2.4, Math.PI / 2]] as const) {
      const out = v3(Math.sin(ry), 0, Math.cos(ry));
      box(p, dark, long, o.louvres, 0.1, out.x * a, y, out.z * a, { ry });
      if (isCoarse()) continue;
      for (let k = 0; k < o.louvres / 0.45; k++) {
        const b = box(p, frame, long, 0.05, 0.4, out.x * (a + 0.14), y - o.louvres / 2 + 0.25 + k * 0.45, out.z * (a + 0.14));
        b.rotation.set(0.7, ry, 0, "YXZ");
      }
      for (let k = 0; k <= long / 3; k++) box(p, frame, 0.14, o.louvres + 0.2, 0.36, out.x * (a + 0.1) + out.z * (k * 3 - long / 2), y, out.z * (a + 0.1) - out.x * (k * 3 - long / 2), { ry });
    }
  }
  (o.doors ?? []).forEach(([x, dw, dh]) => {
    const z = d / 2 + 0.16;
    if (dw < 2) {
      box(p, door, dw, dh, 0.14, x, dh / 2, z);
      return wallLamp(p, lit, x, dh + 1.1, z, dh + 1.1);
    }
    box(p, girder, dw + 0.7, dh + 0.35, 0.3, x, dh / 2, z);
    box(p, door, dw, dh, 0.38, x, dh / 2, z);
    if (!isCoarse()) for (let y = 0.35; y < dh; y += 0.35) box(p, dark, dw, 0.03, 0.4, x, y, z);
    for (const s of [-1, 1]) box(p, railing, 0.3, 1.2, 0.3, x + s * (dw / 2 + 0.7), 0.6, z + 0.5);
    wallLamp(p, lit, x, dh + 1.6, z, dh + 1.6);
  });
  let n = o.seed ?? 1;
  const lights = () => ((n = (n * 48271) % 2147483647) / 2147483647) > 0.42;
  for (const y of o.windows ?? []) {
    for (let i = 0; i < Math.floor((w - 2) / 4.4); i++) windowAt(p, lit, -w / 2 + 3 + i * 4.4, y, d / 2, 2.2, 1.3, lights());
    for (let i = 0; i < Math.floor((d - 2) / 4.4); i++) windowAt(p, lit, w / 2, y, d / 2 - 3 - i * 4.4, 2.2, 1.3, lights(), Math.PI / 2);
  }
  const vents = o.vents ?? 0;
  for (let i = 0; i < vents; i++) {
    const x = -w / 2 + ((i + 0.5) * w) / vents;
    turn(p, casing, [[0.75, 0], [0.75, 1.1], [1.15, 1.25], [1.15, 1.75], [0.3, 2.15], [0, 2.15]], x, h + 0.4, 0, { seg: 18 });
  }
  return p;
}

/* ---------- Belts ---------- */

/** A clad gallery with a belt in it, from one place up to another, on trestles that widen to the ground. */
export function gallery(g: THREE.Object3D, lit: Lit, a: V3, b: V3, o: { w?: number; legs?: number; height?: (x: number, z: number) => number } = {}) {
  const [w, legs] = [o.w ?? 3.2, o.legs ?? 3];
  const height = o.height ?? (() => 0);
  const d = b.clone().sub(a);
  const [flat, long] = [Math.hypot(d.x, d.z), d.length()];
  const p = node(g, (a.x + b.x) / 2, (a.y + b.y) / 2, (a.z + b.z) / 2);
  p.rotation.set(0, -Math.atan2(d.z, d.x), Math.atan2(d.y, flat), "YZX");
  box(p, paleSheet, long, 2.7, w, 0, 0, 0);
  box(p, roofing, long, 0.18, w + 0.5, 0, 1.44, 0);
  for (const s of [-1, 1]) {
    box(p, girder, long, 0.35, 0.3, 0, -1.45, s * (w / 2 - 0.1));
    box(p, dark, long - 2, 0.55, 0.06, 0, 0.45, s * (w / 2 + 0.01));
  }
  const bays = Math.max(2, Math.round(long / 3.4));
  if (!isCoarse()) for (let i = 0; i <= bays; i++) box(p, frame, 0.12, 2.75, w + 0.16, -long / 2 + (i * long) / bays, 0, 0);
  for (let i = 1; i <= Math.floor(long / 14); i++) lit.lamps.push(placed(p, v3(-long / 2 + (i * long) / (Math.floor(long / 14) + 1), -1.9, w / 2 + 0.3)));
  const across = v3(-d.z, 0, d.x).normalize();
  for (let i = 1; i <= legs; i++) {
    const top = a.clone().lerp(b, i / (legs + 1));
    top.y -= 1.6;
    const foot = height(top.x, top.z);
    const tall = top.y - foot;
    const at = (y: number, s: number) => v3(top.x, y, top.z).addScaledVector(across, s * (w / 2 - 0.2 + (top.y - y) * 0.09));
    for (const s of [-1, 1]) {
      hbeam(g, girder, at(foot, s), at(top.y, s), 0.42, 0.36, across);
      const base = at(foot, s);
      box(g, concrete, 1.4, 1.2, 1.4, base.x, foot + 0.3, base.z);
    }
    const n = Math.max(1, Math.round(tall / 5.5));
    for (let k = 0; k < n; k++) {
      const [y0, y1] = [foot + (k * tall) / n + (k ? 0 : 0.6), foot + ((k + 1) * tall) / n];
      bar(g, girder, at(y1, -1), at(y1, 1), 0.1, 4);
      bar(g, girder, at(y0, -1), at(y1, 1), 0.07, 4);
      bar(g, girder, at(y0, 1), at(y1, -1), 0.07, 4);
    }
  }
}

/* ---------- Filters ---------- */

export interface BagFilter {
  /** Middle of the casing on the ground, and how many hoppers it has along x. */
  x: number;
  z: number;
  bays: number;
  /** Two rows of hoppers with the ducts between them, or one. */
  rows?: 1 | 2;
  /** Height of the casing's floor, its own height, and the width of a bay. */
  base?: number;
  tall?: number;
  bay?: number;
  ry?: number;
}
/** A bag filter: chambers over hoppers on a steel frame, screws under them, lids and air lines on top, stairs at one end. */
export function bagFilter(g: THREE.Object3D, lit: Lit, o: BagFilter) {
  const p = node(g, o.x, 0, o.z, { ry: o.ry ?? 0 });
  const [rows, base, tall, bay] = [o.rows ?? 1, o.base ?? 8, o.tall ?? 9, o.bay ?? 4.4];
  const long = o.bays * bay;
  const deep = 4.6;
  const lines = rows === 2 ? [-1, 1].map((s) => s * (deep / 2 + 1.3)) : [0];
  const top = base + tall;
  for (const z of lines) {
    box(p, casing, long, tall, deep, 0, base + tall / 2, z);
    for (const y of [base, base + tall * 0.36, base + tall * 0.72, top]) box(p, frame, long + 0.24, 0.22, deep + 0.24, 0, y, z);
    for (let i = 0; i < o.bays; i++) {
      const x = -long / 2 + (i + 0.5) * bay;
      if (!isCoarse()) for (const k of [-0.5, -0.17, 0.17]) box(p, frame, 0.14, tall, deep + 0.2, x + k * bay, base + tall / 2, z);
      turn(p, casing, [[0.35, base - 4.1], [deep * 0.7, base]], x, 0, z, { seg: 4, ry: Math.PI / 4 }).scale.x = bay / deep;
      cyl(p, machine, 0.3, 0.7, x, base - 4.4, z, { seg: 8 });
      // Lids over the bags, with the tank of pulse air beside them.
      for (const e of [-1, 1]) box(p, paleSheet, bay * 0.86, 0.28, deep * 0.36, x, top + 0.25, z + e * deep * 0.22);
    }
    cyl(p, forged, 0.2, long, 0, top + 0.45, z, { axis: "x", seg: 8 });
    cyl(p, machine, 0.32, long + 1.6, 0, base - 4.9, z, { axis: "x", seg: 10 });
    rail(p, square(-long / 2, long / 2, top + 0.1, z - deep / 2, z + deep / 2), true);
    for (let i = 0; i <= o.bays; i += i + 2 > o.bays && i < o.bays ? 1 : 2) {
      const x = -long / 2 + i * bay;
      for (const e of [-1, 1]) {
        hbeam(p, girder, v3(x, 0, z + (e * deep) / 2), v3(x, base, z + (e * deep) / 2), 0.36, 0.32);
        if (i + 2 <= o.bays) bar(p, girder, v3(x, 0.3, z + (e * deep) / 2), v3(x + 2 * bay, base - 0.3, z + (e * deep) / 2), 0.08, 4);
      }
      bar(p, girder, v3(x, 0.3, z - deep / 2), v3(x, base - 0.3, z + deep / 2), 0.07, 4);
    }
    // Walk along the hoppers.
    box(p, frame, long, 0.1, 1.1, 0, base - 4.2, z + (z < 0 ? -1 : 1) * (deep / 2 + 0.6));
    const edge = z + (z < 0 ? -1 : 1) * (deep / 2 + 1.1);
    rail(p, [v3(-long / 2, base - 4.2, edge), v3(long / 2, base - 4.2, edge)]);
  }
  if (rows === 2) {
    // Dirty gas comes along the lower box between the rows and leaves clean by the upper one.
    box(p, casing, long + 1.2, tall * 0.42, 2.8, 0.6, base + tall * 0.21, 0);
    box(p, casing, long + 1.2, tall * 0.42, 2.8, -0.6, base + tall * 0.74, 0);
  }
  // Beside the duct that comes in at this end.
  stairs(p, long / 2 + 1.8, 5, top + 0.1);
  for (let i = 0; i < o.bays; i += 2) lit.lamps.push(placed(p, v3(-long / 2 + (i + 0.5) * bay, base - 1.7, lines.at(-1)! + deep / 2 + 1)));
  lit.lamps.push(placed(p, v3(long / 2, top + 2.6, deep / 2)));
  return p;
}
/** A big fan with its motor on a block: gas in along x, out upwards. */
export function blower(g: THREE.Object3D, x: number, y: number, z: number, r: number, ry = 0) {
  const p = node(g, x, y, z, { ry });
  box(p, concrete, r * 5.4, r * 1.6, r * 3.4, r * 0.9, -r * 2, 0);
  turn(p, casing, [[r * 1.5, -r * 0.42], [r * 1.5, r * 0.42]], 0, 0, 0, { axis: "x", seg: 30 });
  for (const s of [-1, 1]) turn(p, casing, [[r * 1.5, r * 0.42], [0, r * 0.42]], 0, 0, 0, { axis: "x", seg: 30, ry: s < 0 ? Math.PI : 0 });
  box(p, casing, r * 0.84, r * 1.9, r * 1.1, 0, r * 1.2, -r * 0.95);
  cyl(p, forged, r * 0.13, r * 1.5, r * 1.1, 0, 0, { axis: "x", seg: 10 });
  cyl(p, machine, r * 0.55, r * 1.3, r * 2.5, 0, 0, { axis: "x", seg: 18 });
  box(p, machine, r * 1.1, r * 0.8, r * 1.1, r * 2.5, -r * 0.7, 0);
}
/** Where a fan of radius `r` at (x, y, z) lets its gas go. */
export const blows = (x: number, y: number, z: number, r: number, ry = 0) => v3(0, r * 2.15, -r * 0.95).applyAxisAngle(v3(0, 1, 0), ry).add(v3(x, y, z));

/** A chimney of slip-formed concrete with its landings, ladder and lamps. */
export function chimney(g: THREE.Object3D, lit: Lit, x: number, z: number, h: number, r0: number, r1: number) {
  const at = (y: number) => r0 + ((r1 - r0) * y) / h;
  drum(g, x, z, r0, -0.5, h, { r1, seg: 44 });
  turn(g, dark, [[r1, h], [r1 - 0.35, h], [r1 - 0.35, h - 3]], x, 0, z, { seg: 40 });
  turn(g, forged, [[r1 + 0.1, h - 1.2], [r1 + 0.1, h + 0.3], [r1 - 0.4, h + 0.3]], x, 0, z, { seg: 40 });
  for (const y of [h * 0.5, h * 0.75, h - 3.4]) {
    const r = at(y);
    turn(g, frame, [[r, y - 0.12], [r + 1.25, y - 0.12], [r + 1.25, y], [r, y]], x, 0, z, { seg: 32 });
    rail(g, ring(x, y, z, r + 1.2, isCoarse() ? 10 : 18), true);
    if (!isCoarse()) for (const p of ring(x, y - 0.1, z, r + 1.1, 9)) bar(g, frame, p, v3(x + (p.x - x) * (r / (r + 1.1)), y - 1.3, z + (p.z - z) * (r / (r + 1.1))), 0.05, 3);
    for (const a of [0.4, 2.5, 4.6]) lit.beacons.push(v3(x + (r + 1.2) * Math.cos(a), y + 1.3, z + (r + 1.2) * Math.sin(a)));
  }
  for (let i = 0; i < h / 12; i++) ladder(node(g, x, 0, z), 0, (i * h) / Math.ceil(h / 12), Math.min(h, ((i + 1) * h) / Math.ceil(h / 12)) - 0.2, at(((i + 0.5) * h) / Math.ceil(h / 12)));
}

/** Frames across the yard that carry pipes and cables from one place to the next. */
export function rack(g: THREE.Object3D, lit: Lit, points: V3[], y = 6.4) {
  for (let i = 0; i + 1 < points.length; i++) {
    const [a, b] = [points[i]!, points[i + 1]!];
    const d = b.clone().sub(a);
    const n = Math.max(1, Math.round(d.length() / 7.5));
    const across = v3(-d.z, 0, d.x).normalize();
    for (let k = 0; k <= n; k++) {
      const p = a.clone().lerp(b, k / n);
      const [l, r] = [p.clone().addScaledVector(across, -1.5), p.clone().addScaledVector(across, 1.5)];
      for (const q of [l, r]) hbeam(g, girder, q.clone().setY(0), q.clone().setY(y + 1.5), 0.26, 0.26, across);
      for (const h of [y, y + 1.5]) hbeam(g, girder, l.clone().setY(h), r.clone().setY(h), 0.26, 0.2);
      if (k % 2) lit.lamps.push(l.clone().setY(y - 0.4));
    }
    const lay = (off: number, h: number, r: number, mat: THREE.Material) => bar(g, mat, a.clone().addScaledVector(across, off).setY(y + h), b.clone().addScaledVector(across, off).setY(y + h), r, 8);
    lay(-1, 0.42, 0.28, casing), lay(-0.35, 0.33, 0.18, forged), lay(0.05, 0.27, 0.12, machine), lay(0.35, 0.25, 0.1, casing);
    const mid = a.clone().lerp(b, 0.5).addScaledVector(across, 0.2);
    box(g, frame, d.length(), 0.14, 1.8, mid.x, y + 1.75, mid.z, { ry: -Math.atan2(d.z, d.x) });
  }
}
export { bar, box, casing, concrete, cyl, duct, frame, girder, hbeam, machine, plain, railing, TAU, turn };
