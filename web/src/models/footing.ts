/**
 * A combined footing for two columns, 7.5 by 5.0 m and 0.80 m deep, being cast in a sloped excavation: side forms on
 * studs and walers with braces to stakes, rebar mats top and bottom, column dowels held by timber templates, and a sump
 * pump that keeps the hole dry enough to work in.
 *
 * It is no particular footing. Sizes follow ordinary practice: 25 mm bars at 200 mm both ways (No. 8), 75 mm of cover
 * against the ground as ACI 318 asks, dowels a lap long, 2x4 studs at 400 mm for a head of 0.8 m, and sides cut back at
 * a little flatter than 1:1, the steepest that OSHA allows in type B soil.
 *
 * Metres, kilograms and radians; y is up and 0 is the ground outside the pit. The model brings its own patch of ground.
 */
import * as THREE from "three";
import { bar, box, cyl, ladder, mats, node, Noise3, paint, rng, smoothstep, texturesInSteps, tube, v3, type V3 } from "./kit";
import { EARTH, earth, groundAt, water } from "./building-earth";
import { Cast } from "./building-cast";
import { HIGH, ply, timber, zinc } from "./building-forms";
import { wetMaterial } from "./building-pour";
import { Bars, cap } from "./building-steel";
import { TAU, member, rect, sides, slab } from "./crane-steel";
import { repeat, welding } from "./crane-weld";
import { atOnce } from "./slowly";
import { clamp01, lerp } from "./maths";

export { EARTH, groundAt } from "./building-earth";

const BED = 0.075;
export const FOOTING = {
  length: 7.5,
  width: 5,
  depth: 0.8,
  /** Lean concrete under it, and the levels of the footing's underside and top. */
  bed: BED,
  bottom: -EARTH.pit + 0.03 + BED,
  top: -EARTH.pit + 0.03 + BED + 0.8,
  /** Bars: diameter and spacing of both mats, cover below, beside and above. */
  bar: 0.025,
  pitch: 0.2,
  coverLow: 0.075,
  coverSide: 0.06,
  coverTop: 0.05,
  columns: [-1.9, 1.9],
  column: 0.6,
  dowel: 0.028,
  dowelsPer: 12,
  /** Dowels stand this far out of the footing. */
  lap: 1.35,
  volume: 30,
  concrete: 72000,
  /** Both mats, the standees, the dowels and their ties, from the lengths drawn. */
  steel: 3380,
} as const;
const { length, width, depth, bottom, top } = FOOTING;
const [L, W] = [length / 2, width / 2];

export interface FootingPose {
  /** Share of the footing's concrete that is in place, 0 to 1. */
  level: number;
}
export interface Stand {
  at: [x: number, y: number, z: number];
  /** Which way to face, radians from +z towards +x. */
  face: number;
  job: "hose" | "vibrate" | "watch" | "signal";
}

/** Where the pump's hose should end for a share of the pour. It goes over the length of the form once for each layer. */
export function hoseAt(level: number): [x: number, y: number, z: number] {
  const p = clamp01(level) * 4;
  const f = p % 2 < 1 ? p % 1 : 1 - (p % 1);
  const x = lerp(-L + 0.7, L - 0.7, f);
  // It keeps clear of the dowels, on the side of the strongback.
  return [x, top + 0.4, 1.25 + 0.35 * Math.sin(p * 5)];
}

/* ---------- Steel ---------- */

function cageOf(g: Bars, fine: boolean): V3[] {
  const { bar: d, pitch, coverLow, coverSide, coverTop } = FOOTING;
  const seg = fine ? 7 : 3;
  const r = rng(14);
  const y = { low: bottom + coverLow + d / 2, second: bottom + coverLow + d * 1.5, third: top - coverTop - d * 1.5, top: top - coverTop - d / 2 };
  const [ex, ez] = [L - coverSide - d / 2, W - coverSide - d / 2];
  const step = fine ? pitch : pitch * 2;
  const hook = 0.3;
  /** A bar with both ends turned through a right angle, up from the bottom mat or down from the top one. */
  const hooked = (at: (s: number, h: number) => V3, end: number, turn: number) => {
    const rad = 0.075;
    const bend = (s: number): V3[] => {
      const list = [at(s * end, turn * hook)];
      for (const a of fine ? [0, 0.5, 1] : [1]) list.push(at(s * (end - rad + rad * Math.cos((a * Math.PI) / 2)), turn * (rad - rad * Math.sin((a * Math.PI) / 2))));
      return list;
    };
    g.add([...bend(-1), ...bend(1).reverse()], d / 2, seg);
  };
  const w = () => (r() - 0.5) * 0.014;
  // Long bars lie outermost in both mats.
  for (let z = -ez + 0.04; z <= ez; z += step) {
    const q = z + w();
    hooked((s, h) => v3(s, y.low + h, q), ex, 1);
    hooked((s, h) => v3(s, y.top + h, q + d * 1.2), ex, -1);
  }
  for (let x = -ex + 0.05; x <= ex; x += step) {
    const q = x + w();
    hooked((s, h) => v3(q, y.second + h, s), ez, 1);
    hooked((s, h) => v3(q + d * 1.2, y.third + h, s), ez, -1);
  }
  // Standees: bent bars that carry the top mat off the bottom one.
  if (fine)
    for (const x of [-3, -1, 0.95, 3])
      for (const z of [-1.7, -0.02, 1.7]) {
        const [a, b] = [y.second + d / 2 + 0.008, y.third - d / 2 - 0.008];
        g.add([v3(x - 0.35, a, z - 0.12), v3(x - 0.22, a, z), v3(x - 0.22, b, z), v3(x + 0.22, b, z), v3(x + 0.22, a, z), v3(x + 0.35, a, z + 0.12)], 0.008, 5);
      }

  /* Dowels stand on the bottom mat with their feet turned out. */
  const caps: V3[] = [];
  const o = FOOTING.column / 2 - 0.055;
  for (const cx of FOOTING.columns) {
    for (let k = 0; k < 12; k++) {
      const [i, j] = [Math.floor(k / 3), (k % 3) / 3];
      const [p, q] = [[-o + 2 * o * j, -o], [o, -o + 2 * o * j], [o - 2 * o * j, o], [-o, o - 2 * o * j]][i] as [number, number];
      const n = Math.hypot(p, q);
      const h = top + FOOTING.lap + (r() - 0.5) * 0.07;
      const lean = v3((r() - 0.5) * 0.02, 0, (r() - 0.5) * 0.02);
      const base = y.second + d / 2 + FOOTING.dowel / 2 + 0.002;
      const foot = fine ? [v3(cx + p * (1 + 0.34 / n), base, q * (1 + 0.34 / n)), v3(cx + p * (1 + 0.05 / n), base, q * (1 + 0.05 / n)), v3(cx + p, base + 0.05, q)] : [v3(cx + p, base, q)];
      g.add([...foot, v3(cx + p + lean.x, h, q + lean.z)], FOOTING.dowel / 2, seg);
      caps.push(v3(cx + p + lean.x, h, q + lean.z));
    }
    if (!fine) continue;
    const k = o + FOOTING.dowel / 2 + 0.007;
    for (const h of [bottom + 0.25, bottom + 0.55, top + 0.12, top + 0.42, top + 0.72, top + 1.05]) {
      const y1 = h + (r() - 0.5) * 0.02;
      g.add([v3(cx - k + 0.09, y1, -k), v3(cx + k, y1, -k), v3(cx + k, y1, k), v3(cx - k, y1, k), v3(cx - k, y1, -k), v3(cx - k, y1 + 0.014, -k + 0.11)], 0.006, 5);
    }
  }
  return caps;
}

/* ---------- Forms ---------- */

function sideForms(g: THREE.Object3D, fine: boolean) {
  const [board, stick, steel] = [ply(), timber(), zinc()];
  const r = rng(3);
  const [low, high] = [bottom, top + 0.06];
  const t = 0.019;
  for (const flat of [true, false])
    for (const s of sides) {
      const half = flat ? L : W;
      const face = flat ? W : L;
      // `a` runs along this side and `o` out from the concrete.
      const at = (a: number, y: number, o: number) => (flat ? v3(a, y, s * (face + o)) : v3(s * (face + o), y, a));
      const block = (m: THREE.Material, a0: number, a1: number, y0: number, y1: number, o0: number, o1: number) => {
        const c = at((a0 + a1) / 2, (y0 + y1) / 2, (o0 + o1) / 2);
        slab(g, m, flat ? a1 - a0 : o1 - o0, y1 - y0, flat ? o1 - o0 : a1 - a0, c.x, c.y, c.z);
      };
      const reach = half + (flat ? t : 0);
      const n = Math.ceil((2 * reach) / 2.44);
      for (let i = 0; i < n; i++) block(board, -reach + (2 * reach * i) / n, -reach + (2 * reach * (i + 1)) / n - 0.003, low, high, 0, t);
      if (!fine) {
        block(stick, -reach, reach, low + 0.5, low + 0.6, t, 0.16);
        continue;
      }
      block(stick, -reach, reach, low, low + 0.038, t, t + 0.089);
      block(stick, -reach, reach, high - 0.038, high, t, t + 0.089);
      const studs = Math.round((2 * reach) / 0.4);
      for (let i = 0; i <= studs; i++) {
        const a = Math.max(-reach + 0.02, Math.min(reach - 0.02, -reach + (2 * reach * i) / studs));
        block(stick, a - 0.019, a + 0.019, low + 0.038, high - 0.038, t, t + 0.089);
      }
      // Two double walers run past each other at the corners.
      const over = reach + (flat ? 0.35 : 0.14);
      for (const y of [low + 0.2, low + 0.62]) for (const k of [0, 1]) block(stick, -over + r() * 0.05, over - r() * 0.05, y + (flat ? 0 : 0.09), y + 0.089 + (flat ? 0 : 0.09), t + 0.089 + k * 0.039, t + 0.127 + k * 0.039);
      // Braces to stakes in the floor of the pit: one level at the foot, one raking up to the higher waler.
      const count = flat ? 7 : 4;
      for (let i = 0; i < count; i++) {
        const a = -half + 0.45 + ((2 * half - 0.9) * i) / (count - 1);
        const o = 0.78 + r() * 0.1;
        const p = at(a, 0, o);
        const y = groundAt(p.x, p.z);
        member(g, stick, rect(0.038, 0.089), at(a + 0.03, y + 0.1, o - 0.02), at(a + 0.03, low + 0.66 + (flat ? 0 : 0.09), t + 0.17), v3(0, 1, 0));
        member(g, stick, rect(0.038, 0.089), at(a + 0.03, y + 0.075, o - 0.02), at(a + 0.03, low + 0.04, t + 0.095), v3(0, 1, 0));
        const lean = (r() - 0.5) * 0.05;
        member(g, stick, rect(0.04, 0.05), at(a - 0.012, y - 0.4, o + 0.02), at(a - 0.012 + lean, y + 0.42 + r() * 0.08, o + 0.03), flat ? v3(1, 0, 0) : v3(0, 0, 1));
        for (const h of [0.09, 0.13]) bar(g, steel, at(a - 0.035, y + h, o), at(a + 0.055, y + h, o), 0.004, 5);
      }
      // Nails half driven into the face at the level the concrete is struck to, and a string between them.
      for (let a = -half + 0.3; a < half; a += 1.15) bar(g, steel, at(a, top, 0.001), at(a, top, -0.028), 0.002, 4);
    }
  // Templates that hold the dowels: four sticks round each cage, lying on two beams across the forms.
  for (const cx of FOOTING.columns) {
    const o = FOOTING.column / 2;
    for (const s of sides) {
      slab(g, stick, 0.045, 0.14, width + 0.5, cx + s * (o + 0.03), high + 0.07, 0);
      if (fine) slab(g, stick, 2 * o + 0.4, 0.04, 0.089, cx, high + 0.16, s * (o + 0.045));
    }
  }
}

/* ---------- Pumping out ---------- */

function sumpPump(g: THREE.Object3D) {
  const [sx, sz] = EARTH.sump;
  const y = groundAt(sx, sz);
  const [blue, steel, black] = [paint("#1f5fa0", { rough: 0.45, coat: 0.4 }), zinc(), mats.black()];
  const n = node(g, sx, y + 0.02, sz, { rz: 0.07 });
  cyl(n, steel, 0.11, 0.09, 0, 0.05, 0, { seg: 22 });
  for (let i = 0; i < 18; i++) slab(n, black, 0.006, 0.06, 0.004, Math.sin((i * TAU) / 18) * 0.111, 0.05, Math.cos((i * TAU) / 18) * 0.111, (i * TAU) / 18);
  cyl(n, blue, 0.105, 0.3, 0, 0.25, 0, { seg: 22 });
  cyl(n, blue, 0.09, 0.05, 0, 0.425, 0, { seg: 22, r2: 0.06 });
  tube(n, steel, [v3(-0.06, 0.42, 0), v3(-0.06, 0.53, 0), v3(0.06, 0.53, 0), v3(0.06, 0.42, 0)], 0.008, { radial: 6, seg: 20 });
  cyl(n, steel, 0.034, 0.12, 0.1, 0.4, 0.05, { seg: 14 });
  cyl(n, steel, 0.041, 0.03, 0.1, 0.46, 0.05, { seg: 14 });
  // Lay-flat hose: round where it is full at the pump, flat on the ground, over the lip and away.
  const way: [number, number][] = [[sx + 0.1, sz + 0.05], [sx + 0.45, sz - 0.25], [sx + 1.1, sz - 0.9], [sx + 2.0, sz - 1.7], [sx + 3.2, sz - 2.3], [sx + 5.2, sz - 2.2], [sx + 7.4, sz - 3.2], [sx + 9.6, sz - 3.0]];
  const line = new THREE.CatmullRomCurve3(way.map(([a, b]) => v3(a, 0, b)), false, "centripetal");
  const pts: V3[] = [];
  for (let i = 0; i <= 90; i++) {
    const p = line.getPoint(i / 90);
    const rise = smoothstep(0.07, 0, i / 90);
    pts.push(p.setY(Math.max(groundAt(p.x, p.z), groundAt(p.x + 0.05, p.z), groundAt(p.x, p.z + 0.05)) + 0.02 + rise * 0.5));
  }
  const laid = new THREE.CatmullRomCurve3(pts);
  laid.arcLengthDivisions = 600;
  const hose = new THREE.Mesh(new THREE.TubeGeometry(laid, 180, 0.042, 10), blue);
  const p = hose.geometry.getAttribute("position");
  for (let i = 0; i < p.count; i++) {
    const k = Math.floor(i / 11) / 180;
    const c = laid.getPointAt(k);
    const flatness = smoothstep(0.05, 0.12, k) * 0.45;
    p.setY(i, lerp(p.getY(i), c.y - 0.012, flatness));
  }
  hose.geometry.computeVertexNormals();
  g.add(hose);
  for (const k of [0, 90]) {
    const c = pts[k]!;
    cyl(g, steel, 0.048, 0.09, c.x, c.y, c.z, { axis: k ? "x" : "y", seg: 14 });
  }
  // Its cable, up the same bank to a post with a socket.
  const post = v3(sx + 3.6, groundAt(sx + 3.6, sz - 0.2), sz - 0.2);
  slab(g, timber(), 0.09, 1.3, 0.09, post.x, post.y + 0.45, post.z);
  box(g, mats.yellow(), 0.22, 0.28, 0.14, post.x - 0.1, post.y + 0.85, post.z, { r: 0.012 });
  tube(g, black, [v3(sx - 0.03, y + 0.47, sz), v3(sx + 0.3, y + 0.62, sz + 0.1), ...[0.7, 1.2, 1.7, 2.2, 2.7, 3.1].map((d) => v3(sx + d, groundAt(sx + d, sz + 0.05) + 0.012, sz + 0.05 + 0.1 * Math.sin(d * 4))), v3(post.x - 0.12, post.y + 0.1, post.z + 0.05), v3(post.x - 0.12, post.y + 0.72, post.z)], 0.009, { radial: 6, seg: 90 });
}

/* ---------- Round the pit ---------- */

let mesh: THREE.DataTexture | undefined;
/** Orange barrier fence: rows of stretched oval holes. */
function fencing(): THREE.MeshStandardMaterial {
  const n = 64;
  const px = new Uint8Array(n * n * 4);
  for (let j = 0; j < n; j++)
    for (let i = 0; i < n; i++) {
      const [u, v] = [(((i / n) * 2 + (Math.floor((j / n) * 2) % 2) * 0.5) % 1) - 0.5, (((j / n) * 2) % 1) - 0.5];
      const hole = (u / 0.4) ** 2 + (v / 0.31) ** 2 < 1;
      px.set([255, 255, 255, hole ? 0 : 255], (j * n + i) * 4);
    }
  mesh ??= new THREE.DataTexture(px, n, n);
  mesh.wrapS = mesh.wrapT = THREE.RepeatWrapping;
  mesh.magFilter = THREE.LinearFilter;
  mesh.minFilter = THREE.LinearMipmapLinearFilter;
  mesh.generateMipmaps = true;
  mesh.anisotropy = 8;
  mesh.needsUpdate = true;
  return new THREE.MeshStandardMaterial({ name: "fence", color: "#f0641c", map: mesh, transparent: true, depthWrite: false, side: THREE.DoubleSide, roughness: 0.6 });
}
function fence(parent: THREE.Object3D, posts: THREE.Object3D, fine: boolean) {
  const r = rng(19);
  const line: [number, number][] = [[-7.9, 6.9], [-5.4, 7.0], [-2.9, 6.85], [-0.4, 6.95], [2.0, 6.9], [4.5, 7.05], [7.2, 6.95], [9.7, 6.8], [9.8, 4.4], [9.7, 1.9], [9.75, -0.5]];
  const rows = fine ? 6 : 1;
  const cols = fine ? 12 : 1;
  const [pos, uv, index]: [number[], number[], number[]] = [[], [], []];
  let run = 0;
  line.forEach(([x, z], i) => {
    const y = groundAt(x, z);
    const lean = [(r() - 0.5) * 0.09, (r() - 0.5) * 0.09] as const;
    member(posts, paint("#3f6b4a", { rough: 0.6 }), rect(0.035, 0.035), v3(x, y - 0.3, z), v3(x + lean[0], y + 1.32, z + lean[1]), v3(1, 0, 0));
    const next = line[i + 1];
    if (!next) return;
    const [nx, nz] = next;
    const long = Math.hypot(nx - x, nz - z);
    const [a, b] = [y + 0.12, groundAt(nx, nz) + 0.12];
    const sag = 0.06 + r() * 0.12;
    const start = pos.length / 3;
    for (let k = 0; k <= cols; k++)
      for (let j = 0; j <= rows; j++) {
        const [s, t] = [k / cols, j / rows];
        const belly = 0.05 * Math.sin(s * 7 + i) * Math.sin(Math.PI * s) * (0.4 + t);
        pos.push(lerp(x, nx, s) - ((nz - z) / long) * belly, lerp(a, b, s) + t * (1.05 - sag * 4 * s * (1 - s)), lerp(z, nz, s) + ((nx - x) / long) * belly);
        uv.push((run + s * long) / 0.16, (t * 1.05) / 0.1);
        if (k < cols && j < rows) {
          const o = start + k * (rows + 1) + j;
          index.push(o, o + rows + 1, o + 1, o + 1, o + rows + 1, o + rows + 2);
        }
      }
    run += long;
  });
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("uv", new THREE.Float32BufferAttribute(uv, 2));
  g.setIndex(index);
  g.computeVertexNormals();
  const m = new THREE.Mesh(g, fencing());
  m.castShadow = m.receiveShadow = true;
  parent.add(m);
}

/** Lumber, spare stakes, a level on its tripod, and clods that rolled off the heap. */
function litter(g: THREE.Object3D) {
  const [stick, board] = [timber(), ply()];
  const r = rng(27);
  const pile = node(g, -10.4, groundAt(-10.4, 3.4), 3.4, { ry: 0.2 });
  for (const x of [-0.2, 0.2]) slab(pile, stick, 0.09, 0.09, 1.3, x * 5, 0.045, 0);
  for (let k = 0; k < 4; k++) for (let i = 0; i < 9; i++) if (k < 3 || r() > 0.4) slab(pile, stick, 3.0 + r() * 0.2, 0.038, 0.089, (r() - 0.5) * 0.12, 0.11 + k * 0.04, -0.42 + i * 0.1);
  const sheets = node(g, -10.2, groundAt(-10.2, 0.2), 0.2, { ry: -0.1 });
  for (const x of [-0.7, 0.7]) slab(sheets, stick, 0.09, 0.09, 1.2, x, 0.045, 0);
  for (let k = 0; k < 7; k++) slab(sheets, board, 2.44, 0.018, 1.22, (r() - 0.5) * 0.05, 0.1 + k * 0.0195, (r() - 0.5) * 0.05, (r() - 0.5) * 0.02);
  // Laser level.
  const [x, z] = [-8.4, 7.9];
  const y = groundAt(x, z);
  const yellow = mats.yellow();
  const hub = v3(x, y + 1.35, z);
  for (let i = 0; i < 3; i++) {
    const a = (i * TAU) / 3 + 0.3;
    const foot = v3(x + Math.cos(a) * 0.55, 0, z + Math.sin(a) * 0.55);
    foot.y = groundAt(foot.x, foot.z) - 0.03;
    const knee = hub.clone().lerp(foot, 0.5);
    member(g, stick, rect(0.045, 0.025), hub, knee, v3(0, 1, 0));
    member(g, zinc(), rect(0.022, 0.022), knee.clone().lerp(hub, 0.12), foot, v3(0, 1, 0));
  }
  cyl(g, zinc(), 0.07, 0.03, hub.x, hub.y + 0.01, hub.z, { seg: 16 });
  box(g, yellow, 0.16, 0.13, 0.16, hub.x, hub.y + 0.1, hub.z, { r: 0.02, seg: 2 });
  cyl(g, mats.glass(), 0.045, 0.06, hub.x, hub.y + 0.195, hub.z, { seg: 16 });
  cyl(g, yellow, 0.055, 0.02, hub.x, hub.y + 0.235, hub.z, { seg: 16 });
}
function clods(parent: THREE.Object3D) {
  const r = rng(52);
  const g = new THREE.IcosahedronGeometry(1, 1);
  const p = g.getAttribute("position");
  const n = new Noise3(4);
  for (let i = 0; i < p.count; i++) {
    const k = 0.8 + 0.45 * n.noise(p.getX(i) * 1.6, p.getY(i) * 1.6, p.getZ(i) * 1.6);
    p.setXYZ(i, p.getX(i) * k, p.getY(i) * k * 0.75, p.getZ(i) * k);
  }
  g.computeVertexNormals();
  const [hx, hz, half] = EARTH.heap;
  const spots: THREE.Matrix4[] = [];
  const e = new THREE.Euler();
  for (let i = 0; i < 230; i++) {
    const near = i < 160;
    const x = near ? hx + (r() - 0.5) * 2 * (half + 2.6) : (r() - 0.5) * 2 * (EARTH.floorX + 1.8);
    const z = near ? hz + (r() < 0.6 ? 1 : -1) * (1.6 + r() ** 1.6 * 2.6) : (r() < 0.5 ? 1 : -1) * (EARTH.floorZ - 0.5 + r() * 1.7);
    if (Math.abs(x) < L + 0.95 && Math.abs(z) < W + 0.95) continue;
    const s = 0.02 + r() ** 3 * (near ? 0.13 : 0.06);
    spots.push(new THREE.Matrix4().makeRotationFromEuler(e.set(r() * 6, r() * 6, r() * 6)).scale(v3(s, s, s)).setPosition(x, groundAt(x, z) + s * 0.3, z));
  }
  const m = new THREE.InstancedMesh(g, new THREE.MeshStandardMaterial({ name: "clod", color: "#76593b", roughness: 1 }), spots.length);
  const c = new THREE.Color();
  spots.forEach((s, i) => {
    m.setMatrixAt(i, s);
    m.setColorAt(i, c.setScalar(0.75 + r() * 0.5));
  });
  m.castShadow = m.receiveShadow = true;
  m.computeBoundingSphere();
  parent.add(m);
}

/* ---------- Assembly ---------- */

export interface Footing {
  group: THREE.Group;
  set(pose: Partial<FootingPose>): void;
  hose(): THREE.Vector3;
  stands(): Stand[];
}
export const makeFooting = (o?: { detail?: "full" | "light" }): Footing => atOnce(footingInSteps(o));
/** The same in short steps, for `slowly`. */
export function* footingInSteps({ detail = "full" }: { detail?: "full" | "light" } = {}): Generator<void, Footing> {
  yield* texturesInSteps();
  const fine = detail === "full";
  const group = new THREE.Group();
  yield* earth(group, fine);
  yield;
  water(group);
  const bed = new Cast().tone("#a19c90", 0.92);
  bed.block(-L - 0.3, bottom - BED - 0.12, -W - 0.3, L + 0.3, bottom, W + 0.3, "plain", "top");
  bed.mesh(group);

  yield;
  const steel = new Bars();
  const ends = cageOf(steel, fine);
  yield;
  steel.mesh(group);
  yield;
  repeat(yield* welding(cap(fine)), ends.map((p) => new THREE.Matrix4().setPosition(p)), group);

  yield;
  const wood = new THREE.Group();
  sideForms(wood, fine);
  yield;
  fence(group, wood, fine);
  yield;
  // The ladder lies up the bank, as steep as the ground under it lets it, and runs on 0.95 m above the lip.
  const [lx, lz] = [EARTH.floorX - 0.25, 1.9];
  const foot = v3(lx, groundAt(lx, lz) + 0.04, lz);
  let climb = 0;
  for (let d = 0.4; d < 4; d += 0.05) for (const s of [-0.21, 0, 0.21]) climb = Math.max(climb, (groundAt(lx + d, lz + s) + 0.04 - foot.y) / d);
  const over = 0.95 - foot.y;
  ladder(wood, paint("#d98a1e", { rough: 0.5, coat: 0.2 }), foot, v3(lx + over / climb, foot.y + over, lz), 0.42, 0.3);
  if (fine) {
    sumpPump(wood);
    yield;
    litter(wood);
    yield;
    clods(group);
    yield;
    // Concrete blocks under the bottom mat.
    const grey = paint("#a5a29a", { rough: 0.95, coat: 0 });
    for (let x = -3.4; x < L; x += 0.97) for (let z = -2.2; z < W; z += 0.88) slab(wood, grey, 0.075, FOOTING.coverLow, 0.075, x, bottom + FOOTING.coverLow / 2, z);
  }
  yield;
  group.add(yield* welding(wood, { ...HIGH, mudTop: bottom + 0.75, mudBottom: bottom - 0.1, mud: 0.75, dust: 0.45 }));

  yield;
  /* The concrete. Each layer is dropped along the form and settles to a low slope either side of the hose. */
  const [nx, nz] = fine ? [84, 56] : [14, 10];
  const plane = new THREE.PlaneGeometry(length, width, nx, nz).rotateX(-Math.PI / 2);
  const p = plane.getAttribute("position");
  const flat = Float32Array.from(p.array as Float32Array);
  const back = new THREE.BufferAttribute(new Float32Array(p.count), 1);
  plane.setAttribute("back", back);
  plane.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(p.count * 3), 3));
  const surface = new THREE.Mesh(plane, wetMaterial());
  surface.receiveShadow = true;
  surface.frustumCulled = false;
  group.add(surface);
  const lumps = new Noise3(33);
  const heights = new Float32Array(p.count);
  /** The part of the footing's area that each point stands for. */
  const share = Float32Array.from({ length: p.count }, (_, i) => {
    const [a, b] = [i % (nx + 1), Math.floor(i / (nx + 1))];
    return ((a % nx ? 1 : 0.5) * (b % nz ? 1 : 0.5)) / (nx * nz);
  });

  const pose: FootingPose = { level: 0.42 };
  const set = (next: Partial<FootingPose>) => {
    Object.assign(pose, next);
    const level = clamp01(pose.level);
    surface.visible = level > 0.002;
    if (!surface.visible) return;
    const [hx, , hz] = hoseAt(level);
    // Near the end the heaps are worked flat.
    const raw = smoothstep(1, 0.93, level) * smoothstep(0, 0.06, level);
    for (let i = 0; i < p.count; i++) {
      const [x, z] = [flat[i * 3]!, flat[i * 3 + 2]!];
      const d = Math.hypot((x - hx) * 0.8, z - hz);
      const h = raw * (0.26 * Math.exp(-(d * d) / 2.6) + 0.045 * lumps.fbm(x * 1.5, level * 3, z * 1.5, 3));
      heights[i] = h;
    }
    // The mean stays where the volume in place puts it, with what the form and the finished level cut off made up.
    let base = level * depth;
    for (let k = 0; k < 8; k++) {
      let sum = 0;
      for (let i = 0; i < p.count; i++) sum += share[i]! * Math.min(depth, Math.max(0, base + heights[i]!));
      base += level * depth - sum;
    }
    for (let i = 0; i < p.count; i++) {
      p.setY(i, bottom + 0.002 + Math.min(depth, Math.max(0, base + heights[i]!)));
      back.setX(i, lerp(4.4, 0.4, raw));
    }
    p.needsUpdate = back.needsUpdate = true;
    plane.computeVertexNormals();
  };
  set({});
  return {
    group,
    set,
    hose: () => v3(...hoseAt(pose.level)),
    stands() {
      const [hx, , hz] = hoseAt(pose.level);
      const on = top - FOOTING.coverTop;
      // Nobody stands where the beams of the dowel templates cross.
      const clear = (x: number) => {
        const c = FOOTING.columns.find((k) => Math.abs(x - k) < 0.7);
        return c === undefined ? x : c + (x < c ? -0.7 : 0.7);
      };
      const x = clear(hx < 0 ? hx + 0.95 : hx - 0.95);
      return [
        { at: [x, on, hz + 0.35], face: Math.atan2(hx - x, -0.35), job: "hose" },
        { at: [clear(hx + (hx < 0 ? 0.3 : -0.3)), on, -0.15], face: 0, job: "vibrate" },
        { at: [-5.0, groundAt(-5.0, 0.6), 0.6], face: Math.PI / 2, job: "watch" },
        { at: [-7.4, groundAt(-7.4, 6.0), 6.0], face: Math.PI * 0.65, job: "signal" },
      ];
    },
  };
}

/** For src/studio.ts. `option` may hold `light`, `level=`, and `pace=` to run the pour faster than life. */
export function exhibit(option: string) {
  const f = makeFooting({ detail: option.includes("light") ? "light" : "full" });
  const from = Number(/level=([\d.]+)/.exec(option)?.[1] ?? 0.42);
  const pace = Number(/pace=([\d.]+)/.exec(option)?.[1] ?? 1);
  f.set({ level: from });
  // Thirty cubic metres at 40 an hour.
  return { object: f.group, reach: 14, grounded: true, at: (t: number) => f.set({ level: Math.min(1, from + (t * pace) / 2700) }) };
}
