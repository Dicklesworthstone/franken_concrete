/**
 * What stands about a concrete yard: bagged cement on a pallet, an intermediate bulk container of admixture, a
 * wheelbarrow, bundles of reinforcing bar, precast barriers, cones and drums, a portable toilet and a site fence panel.
 *
 * Published sizes: 35 bags of 94 lb to a pallet (Quikrete data sheet); a 275 gal container of 48 by 40 by 46 in, 56 kg
 * empty (The Cary Company); a 6 cu ft barrow 58.75 by 25.5 in on a 16 in wheel (True Temper); ASTM A615 bar; the New
 * Jersey profile, 32 in high, 24 in at the foot and 6 in at the top, its slope breaking 13 in up (the last from FHWA);
 * drum and cone bands (MUTCD 2009, figure 6F-7), on a 28 in cone (MUTCD 2003); a toilet of 43.5 by 47 by 88 in (Rumpke,
 * Satellite Industries); a fence panel of 6 by 12 ft in 1 3/8 in tube with 2 3/8 in mesh of 12 gauge wire. No bag maker
 * gives a bag's size: here it is the 24 by 16 in that covers a 48 by 40 in pallet five to a layer, about as thick as one
 * cubic foot makes it. The barrier's 3 in toe and 55 degree foot, and the rest, are ordinary practice.
 *
 * Metres. y is up, and everything stands on y = 0.
 */
import * as THREE from "three";
import { mergeVertices, toCreasedNormals } from "three/examples/jsm/utils/BufferGeometryUtils.js";
import { Noise3, bakeFree, box, clamp01, cyl, grime, mats, node, paint, prism, rng, smoothstep, v3, type V3, type Wear } from "./kit";
import { ink, letters, plainer } from "./press";
import { sides, turn } from "./running";
import { atOnce } from "./slowly";

const TAU = Math.PI * 2;
const lerp = (a: number, b: number, t: number) => a + (b - a) * t;
type Detail = { detail?: "full" | "light" };

export const YARD = {
  /** Length, width and height of the pallet, with 48 in stringers. */
  pallet: [1.219, 1.016, 0.121],
  /** A bag, and how many lie in a layer and in a stack. */
  bag: { long: 0.61, wide: 0.406, thick: 0.122, layer: 5, count: 35 },
  tote: { long: 1.219, wide: 1.016, high: 1.168, litres: 1041 },
  /** `axle` is the wheel's middle, x and y; `lift` the most the handles rise, radians. */
  barrow: { long: 1.49, wide: 0.648, high: 0.7, wheel: 0.203, axle: [0.57, 0.203], lift: 1.1 },
  /** A No. 5 bar, its ribs, and a bundle of five rings round one bar. */
  bar: { r: 0.00794, rib: 0.0111, long: 6.096, rings: 5, count: 91 },
  /** `gap` is what a pin and two pairs of loops keep between one barrier and the next. */
  barrier: { long: 3.048, high: 0.813, foot: 0.61, top: 0.152, toe: 0.076, bend: 0.33, gap: 0.08 },
  cone: { high: 0.711, base: 0.356 },
  drum: { high: 0.95, top: 0.47, base: 0.61 },
  toilet: { wide: 1.105, deep: 1.194, high: 2.235, door: 1.9 },
  /** `pitch` is from one panel to the next in a row. */
  fence: { long: 3.658, high: 1.829, pitch: 3.75, tube: 0.0349, wire: 0.0027, opening: 0.0603 },
} as const;
/** Kilograms, empty where a thing holds something. The barrier's is its volume at 2,400 kg/m³; pallet, cone, drum and fence foot are typical. */
export const YARD_MASS = { bag: 42.6, pallet: 18, tote: 56, barrow: 19.2, bar: 9.46, barrier: 1770, cone: 3.2, drum: 23, toilet: 82, fence: 33, foot: 11 } as const;

const WEAR: Wear = { mudTop: 0.5, mudBottom: 0, mud: 0.5, dust: 0.45 };

/* ---------- Shapes ---------- */

/** A closed ring at height y: a rectangle of half-sides hx and hz with corners of radius r, anticlockwise from above. */
function ring(hx: number, hz: number, r: number, y: number, n = 4, cx = 0, cz = 0): V3[] {
  const out: V3[] = [];
  for (let k = 0; k < 4; k++)
    for (let i = 0; i <= n; i++) {
      const a = ((k + i / n) * Math.PI) / 2;
      out.push(v3(cx + (k === 0 || k === 3 ? 1 : -1) * (hx - r) + r * Math.cos(a), y, cz - (k < 2 ? 1 : -1) * (hz - r) - r * Math.sin(a)));
    }
  return out;
}
/** A skin over closed rings, listed upwards. Its texture runs in metres, round and up. */
function loft(parent: THREE.Object3D, mat: THREE.Material, rings: V3[][], o: { foot?: boolean; lid?: boolean; crease?: number } = {}): THREE.Mesh {
  const pos: number[] = [];
  const uv: number[] = [];
  const put = (p: V3, u: number, v: number) => (pos.push(p.x, p.y, p.z), uv.push(u, v));
  const n = rings[0]!.length;
  const along = [0];
  for (let j = 0; j < n; j++) along.push(along[j]! + rings[0]![j]!.distanceTo(rings[0]![(j + 1) % n]!));
  let up = 0;
  rings.forEach((a, i) => {
    const b = rings[i + 1];
    if (!b) return;
    const next = up + a[0]!.distanceTo(b[0]!);
    for (let j = 0; j < n; j++) {
      const k = (j + 1) % n;
      const [s, t] = [along[j]!, along[j + 1]!];
      put(a[j]!, s, up), put(a[k]!, t, up), put(b[k]!, t, next);
      put(a[j]!, s, up), put(b[k]!, t, next), put(b[j]!, s, next);
    }
    up = next;
  });
  for (const [on, r, turned] of [[o.foot ?? true, rings[0]!, true], [o.lid ?? true, rings.at(-1)!, false]] as const) {
    if (!on) continue;
    const c = r.reduce((s, p) => s.add(p), v3()).divideScalar(n);
    for (let j = 0; j < n; j++) {
      const [a, b] = turned ? [r[(j + 1) % n]!, r[j]!] : [r[j]!, r[(j + 1) % n]!];
      for (const p of [c, a, b]) put(p, p.x, p.z);
    }
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("uv", new THREE.Float32BufferAttribute(uv, 2));
  const m = new THREE.Mesh(toCreasedNormals(g, o.crease ?? 0.7), mat);
  parent.add(m);
  return m;
}
/** Rounds the corners of a path off, starting each bend `r` before it. */
function bent(pts: V3[], r: number, n = 4, closed = false): V3[] {
  return pts.flatMap((p, i) => {
    const [a, b] = [pts[i - 1] ?? (closed ? pts.at(-1) : undefined), pts[i + 1] ?? (closed ? pts[0] : undefined)];
    if (!a || !b) return [p];
    const [s, e] = [a, b].map((q) => p.clone().add(q.clone().sub(p).setLength(Math.min(r, q.distanceTo(p) * 0.49)))) as [V3, V3];
    return Array.from({ length: n + 1 }, (_, k) => s.clone().lerp(p, k / n).lerp(p.clone().lerp(e, k / n), k / n));
  });
}
/** A tube or wire along a path. */
function pipe(parent: THREE.Object3D, mat: THREE.Material, pts: V3[], r: number, n = 6, closed = false): THREE.Mesh {
  const [pos, nrm, index]: [number[], number[], number[]] = [[], [], []];
  const m = pts.length;
  const [t, x, y, d] = [v3(), v3(), v3(), v3()];
  for (let i = 0; i < m; i++) {
    t.subVectors(pts[closed ? (i + 1) % m : Math.min(m - 1, i + 1)]!, pts[closed ? (i + m - 1) % m : Math.max(0, i - 1)]!).normalize();
    if (!i) x.set(Math.abs(t.y) > 0.9 ? 1 : 0, Math.abs(t.y) > 0.9 ? 0 : 1, 0);
    x.addScaledVector(t, -x.dot(t)).normalize();
    y.crossVectors(t, x);
    for (let k = 0; k < n; k++) {
      const a = (k / n) * TAU;
      d.copy(x).multiplyScalar(Math.cos(a)).addScaledVector(y, Math.sin(a));
      pos.push(pts[i]!.x + d.x * r, pts[i]!.y + d.y * r, pts[i]!.z + d.z * r);
      nrm.push(d.x, d.y, d.z);
      if (!closed && i === m - 1) continue;
      const [a0, a1, b] = [i * n + k, i * n + ((k + 1) % n), ((i + 1) % m) * n];
      index.push(a0, a1, b + ((k + 1) % n), a0, b + ((k + 1) % n), b + k);
    }
  }
  // Its cut ends, on tubes thick enough to show them.
  if (!closed && n > 4)
    for (const end of [0, m - 1]) {
      t.subVectors(pts[end]!, pts[end ? end - 1 : 1]!).normalize();
      const from = pos.length / 3;
      for (let k = 0; k < n; k++) pos.push(...pos.slice((end * n + k) * 3, (end * n + k) * 3 + 3)), nrm.push(t.x, t.y, t.z);
      for (let k = 1; k < n - 1; k++) index.push(from, from + (end ? k : k + 1), from + (end ? k + 1 : k));
    }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute(nrm, 3));
  g.setIndex(index);
  const mesh = new THREE.Mesh(g, mat);
  parent.add(mesh);
  return mesh;
}
function text(parent: THREE.Object3D, line: string, size: number, colour: string, lay: (x: number, y: number) => V3) {
  const m = new THREE.Mesh(letters(line, size, lay, { centre: true }), ink(colour));
  m.userData.noShadow = true;
  parent.add(m);
}

/* ---------- Textures ---------- */

function* picture(W: number, H: number, at: (x: number, y: number) => readonly [number, number, number, number], colour: boolean): Generator<void, THREE.DataTexture> {
  const px = new Uint8Array(W * H * 4);
  for (let y = 0; y < H; y++) {
    for (let x = 0; x < W; x++) px.set(at(x, y).map((c) => clamp01(c) * 255), (y * W + x) * 4);
    if (y % 16 === 15) yield;
  }
  const t = new THREE.DataTexture(px, W, H);
  t.wrapS = t.wrapT = THREE.RepeatWrapping;
  t.magFilter = THREE.LinearFilter;
  t.minFilter = THREE.LinearMipmapLinearFilter;
  t.generateMipmaps = true;
  t.anisotropy = 8;
  if (colour) t.colorSpace = THREE.SRGBColorSpace;
  t.needsUpdate = true;
  return t;
}
/** A normal map from a height that repeats, both in pixels. */
const relief = (W: number, H: number, h: (x: number, y: number) => number) =>
  picture(W, H, (x, y) => {
    const [dx, dy] = [h((x + 1) % W, y) - h((x + W - 1) % W, y), h(x, (y + 1) % H) - h(x, (y + H - 1) % H)];
    const l = Math.hypot(dx, dy, 2);
    return [0.5 - dx / l / 2, 0.5 - dy / l / 2, 0.5 + 1 / l, 1];
  }, false);
/** Made when it is first asked for, or before that in steps. */
const once = <T>(make: () => Generator<void, T>) => {
  let made: T | undefined;
  return Object.assign(() => (made ??= atOnce(make())), {
    *early() {
      if (made) return;
      const own = yield* make();
      made ??= own;
    },
  });
};

const wood = once(function* () {
  const n = new Noise3(17);
  const map = yield* picture(256, 128, (x, y) => {
    // Growth rings cut nearly along the grain, one repeat to 1.2 m by 150 mm.
    const [u, v] = [Math.abs(x / 128 - 1), Math.abs(y / 64 - 1)];
    const rings = 0.5 + 0.5 * Math.sin(v * 46 + n.noise(u * 2.2, v * 3, 1) * 7);
    const tone = 0.78 + 0.14 * rings + 0.1 * n.noise(u * 5, v * 60, 4) + 0.12 * n.noise(u * 3, v * 5, 9);
    return [0.72 * tone, 0.6 * tone, 0.45 * tone, 1];
  }, true);
  return grime(new THREE.MeshStandardMaterial({ name: "wood", map, roughness: 0.88 }), { mudAmount: 0.8, dustAmount: 0.6 });
});
const film = once(function* () {
  const n = new Noise3(29);
  // Folds run a little uphill, as the film goes on from a roll. One repeat to 1.2 by 0.6 m.
  const fold = (x: number, y: number) => {
    const [u, v] = [Math.sin((x / 256) * TAU), Math.cos((x / 256) * TAU)];
    const w = (y / 128) * TAU;
    return Math.abs(n.noise(u * 0.9 + 3, v * 0.9, Math.sin(w) * 5 + 8)) ** 0.6 + 0.5 * Math.abs(n.noise(u * 1.7, v * 1.7 + 5, Math.cos(w) * 9)) ** 0.7;
  };
  const crest = (x: number, y: number) => 1 - smoothstep(0, 0.42, fold(x, y));
  const map = yield* picture(256, 128, (x, y) => [1, 1, 1, 0.13 + 0.5 * crest(x, y) + 0.07 * (y % 64 < 5 ? 1 : 0)], true);
  map.repeat.set(1 / 1.2, 1 / 0.6);
  const normalMap = yield* relief(256, 128, (x, y) => 2.4 * crest(x, y));
  normalMap.repeat.copy(map.repeat);
  return new THREE.MeshPhysicalMaterial({ name: "film", color: "#eef2f4", map, normalMap, transparent: true, depthWrite: false, roughness: 0.2, clearcoat: 0.6, clearcoatRoughness: 0.12 });
});
/** Deformed bar: slanted ribs, and one along either side. */
const steel = once(function* () {
  const normalMap = yield* relief(64, 24, (x, y) => {
    const side = Math.abs(((x / 32) % 1) - 0.5) * 2;
    const rib = Math.abs((((y / 24 + (x / 64) * 2) % 1) + 1) % 1 - 0.5) * 2;
    return 3.2 * Math.max(smoothstep(0.62, 0.85, rib) * smoothstep(0.98, 0.7, side), smoothstep(0.86, 0.96, side));
  });
  return (["#575250", "#65554b"] as const).map((color, i) =>
    grime(new THREE.MeshStandardMaterial({ name: `rebar${i}`, color, normalMap, metalness: 0.55, roughness: 0.62 }), { mud: "#6b4630", dust: "#7d5c46", mudAmount: 0.75, dustAmount: 0.45, scale: 2.3 }),
  );
});
/** Woven wire from too far off to count: one diamond to a repeat. */
const lattice = once(function* () {
  const thick = YARD.fence.wire / YARD.fence.opening;
  const map = yield* picture(64, 64, (x, y) => {
    const [u, v] = [(x + 0.5) / 64, (y + 0.5) / 64];
    const d = Math.min(...[u + v, u - v + 1].map((s) => Math.abs((((s % 1) + 1.5) % 1) - 0.5)));
    return [1, 1, 1, clamp01((thick / 2 - d) * 64 + 0.5)];
  }, true);
  return new THREE.MeshStandardMaterial({ name: "lattice", color: "#a3a7a6", metalness: 0.6, roughness: 0.5, map, transparent: true, depthWrite: false, side: THREE.DoubleSide });
});

/** Precast concrete out of a steel form: pale, faintly clouded, with small air holes. One repeat to 0.8 m. */
const precast = once(function* () {
  const n = new Noise3(53);
  const r = rng(53);
  const S = 512;
  const pit = new Float32Array(S * S);
  for (let i = 0; i < 110; i++) {
    const [x, y, q] = [r() * S, r() * S, 0.5 + 1.9 * r() ** 4];
    for (let a = -3; a <= 3; a++) for (let b = -3; b <= 3; b++) {
      const k = ((Math.floor(y) + b + S) % S) * S + ((Math.floor(x) + a + S) % S);
      pit[k] = Math.max(pit[k]!, clamp01(q + 0.5 - Math.hypot(a, b)));
    }
  }
  const map = yield* picture(S, S, (x, y) => {
    const [a, b] = [(x / S) * TAU, (y / S) * TAU];
    const cloud = n.noise(Math.cos(a) * 0.9, Math.sin(a) * 0.9 + Math.cos(b) * 0.9, Math.sin(b) * 0.9);
    const fine = n.noise(x * 0.16, y * 0.16, 7);
    const tone = (1 + 0.05 * cloud + 0.035 * fine) * (1 - 0.55 * pit[y * S + x]!);
    return [0.735 * tone, 0.725 * tone, 0.69 * tone, 1];
  }, true);
  map.repeat.set(1.25, 1.25);
  return grime(new THREE.MeshStandardMaterial({ name: "precast", map, roughness: 0.92 }), { mudAmount: 0.7, dustAmount: 0.5 });
});
/** Paints what rebar, bags, fences and barriers are made of, for a scene that has them all. */
export function* yardPaints(): Generator<void> {
  for (const one of [wood, film, steel, lattice, precast]) yield* one.early();
}

const kraft = () => paint("#b79b72", { rough: 0.86, coat: 0, dust: "#a9aaa6", dustAmount: 0.9 });
const print = () => paint("#2f5d50", { rough: 0.8, coat: 0, dust: "#a9aaa6", dustAmount: 0.7 });
const orange = () => paint("#ee4e10", { rough: 0.55, coat: 0.15 });
const tape = () => paint("#eceeec", { rough: 0.32, coat: 0.5 });
const grey = () => paint("#7d8180", { rough: 0.6, coat: 0.1 });

/* ---------- Pallet and bags ---------- */

/** A board along x. */
function board(parent: THREE.Object3D, long: number, high: number, wide: number, x: number, y: number, z: number, r: () => number, ry = 0) {
  const m = box(parent, wood(), long, high, wide, x, y, z, { r: 0, ry });
  const [P, U] = [m.geometry.getAttribute("position"), m.geometry.getAttribute("uv")];
  const [a, b] = [r(), r()];
  for (let i = 0; i < P.count; i++) U.setXY(i, P.getX(i) / 1.2 + a, (P.getZ(i) + P.getY(i)) / 0.15 + b);
}
/** A 48 by 40 in stringer pallet, its stringers along x and notched for forks from the side. */
function pallet(parent: THREE.Object3D, r: () => number) {
  const [L, W, H] = YARD.pallet;
  const t = 0.016;
  const high = H - 2 * t;
  for (const z of [-1, 0, 1]) {
    const m = prism(parent, wood(), [
      [-L / 2, 0], [-0.38, 0], [-0.36, 0.038], [-0.17, 0.038], [-0.15, 0], [0.15, 0], [0.17, 0.038], [0.36, 0.038], [0.38, 0], [L / 2, 0], [L / 2, high], [-L / 2, high],
    ], 0.038, "xy", z * (W / 2 - 0.019), { bevel: 0 });
    m.position.y = t;
    const U = m.geometry.getAttribute("uv");
    for (let i = 0; i < U.count; i++) U.setXY(i, U.getX(i) / 1.2 + z * 0.3, U.getY(i) / 0.15);
  }
  for (const [y, n] of [[H - t / 2, 7], [t / 2, 5]] as const)
    for (let i = 0; i < n; i++) {
      const wide = i === 0 || i === n - 1 ? 0.14 : 0.089;
      board(parent, W, t, wide, lerp(-L / 2 + 0.07, L / 2 - 0.07, i / (n - 1)), y, 0, r, Math.PI / 2);
    }
}

/** How square a filled bag is: a superellipsoid of this power, which holds 0.94 of the box around it. */
const SQUARE = 8;
/** A point of a bag from one on the box round it, each coordinate −1 to 1. */
const swell = (x: number, y: number, z: number, half: V3, out = 0) => {
  const k = (Math.abs(x) ** SQUARE + Math.abs(y) ** SQUARE + Math.abs(z) ** SQUARE) ** (-1 / SQUARE);
  return v3(x * k * (half.x + out), y * k * (half.y + out), z * k * (half.z + out));
};
function bag(parent: THREE.Object3D, fine: boolean, seed: number, mat = kraft(), half = v3(YARD.bag.long / 2, YARD.bag.thick / 2, YARD.bag.wide / 2)) {
  const box = new THREE.BoxGeometry(2, 2, 2, fine ? 8 : 4, 2, fine ? 6 : 3);
  box.deleteAttribute("uv");
  box.deleteAttribute("normal");
  const g = mergeVertices(box);
  const n = new Noise3(seed);
  const P = g.getAttribute("position");
  for (let i = 0; i < P.count; i++) {
    // Points crowd towards the edges, where the paper bends.
    const [x, y, z] = [P.getX(i), P.getY(i), P.getZ(i)].map((c) => Math.sin((c * Math.PI) / 2)) as [number, number, number];
    const p = swell(x, y, z, half);
    // Slack paper: creases near the ends, and a sag that differs from bag to bag.
    const slack = 0.006 * n.noise(x * 1.8, y, z * 1.8) + 0.003 * n.noise(x * 6, y * 2 + 7, z * 5);
    P.setXYZ(i, p.x + slack, p.y + slack * 0.7, p.z + slack);
  }
  g.computeVertexNormals();
  const m = new THREE.Mesh(g, mat);
  parent.add(m);
  return m;
}

/** Cement in bags on a pallet, five to a layer with every other layer turned round, under stretch wrap. */
export function makeCement(o: Detail & { bags?: number; wrap?: boolean; seed?: number } = {}): { group: THREE.Group } {
  const fine = o.detail !== "light";
  const r = rng(o.seed ?? 5);
  const { long, wide, thick, layer } = YARD.bag;
  const [L, W, H] = YARD.pallet;
  const root = new THREE.Group();
  pallet(root, r);
  const count = Math.min(YARD.bag.count, o.bags ?? YARD.bag.count);
  // Bags bed into each other a little.
  const rise = thick * 0.965;
  const half = v3(long / 2, thick / 2, wide / 2);
  for (let i = 0; i < count; i++) {
    const [k, j] = [Math.floor(i / layer), i % layer];
    const flip = k % 2 ? -1 : 1;
    const across = j < 3;
    const [x, z] = across ? [(j - 1) * wide, -W / 2 + long / 2] : [(j - 3.5) * long, W / 2 - wide / 2];
    const b = node(root, x * flip + (r() - 0.5) * 0.008, H + thick / 2 + k * rise, z * flip + (r() - 0.5) * 0.008, { ry: (across ? Math.PI / 2 : 0) + (flip < 0 ? Math.PI : 0) + (r() - 0.5) * 0.03 });
    bag(b, fine, i + 1);
    if (!fine) continue;
    const top = i + layer >= count;
    if (top) {
      // A printed field with the name of what is in the bag, following the paper.
      const at = (x: number, y: number, out: number) => swell(x / half.x, 1, -y / half.z, half, out + 0.004);
      const [nx, ny] = [8, 4];
      const pos: number[] = [];
      for (let a = 0; a < nx; a++)
        for (let c = 0; c < ny; c++) {
          const q = (u: number, v: number) => at(lerp(-0.24, 0.24, u / nx), lerp(-0.12, 0.12, v / ny), 0.001).toArray();
          pos.push(...q(a, c), ...q(a + 1, c), ...q(a + 1, c + 1), ...q(a, c), ...q(a + 1, c + 1), ...q(a, c + 1));
        }
      const g = new THREE.BufferGeometry();
      g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
      g.computeVertexNormals();
      b.add(new THREE.Mesh(g, print()));
      text(b, "PORTLAND", 0.054, "#ece6d8", (x, y) => at(x, y + 0.042, 0.002));
      text(b, "CEMENT", 0.054, "#ece6d8", (x, y) => at(x, y - 0.038, 0.002));
      text(b, "TYPE I/II  94 LB  42.6 KG", 0.02, "#ece6d8", (x, y) => at(x, y - 0.095, 0.002));
    }
    // The side of each bag that shows at the edge of the stack.
    if (across) text(b, "94 LB", 0.04, "#2f5d50", (x, y) => swell(1, y / half.y - 0.3, -x / half.z, half, 0.005));
    else text(b, "PORTLAND CEMENT  94 LB", 0.027, "#2f5d50", (x, y) => swell(x / half.x, y / half.y - 0.2, 1, half, 0.005));
  }
  const group = new THREE.Group();
  group.add(bakeFree(root, WEAR));
  if (o.wrap ?? true) {
    const layers = Math.ceil(count / layer);
    const top = H + thick + (layers - 1) * rise;
    const n = new Noise3(41);
    const rows = fine ? layers * 2 + 1 : 3;
    const rings: V3[][] = [];
    const shape = (y: number, out: number) =>
      ring(L / 2 + out, W / 2 + out, 0.055, y, 3).flatMap((p, j, all) => {
        const q = all[(j + 1) % all.length]!;
        return j % 4 === 3 && fine ? Array.from({ length: 6 }, (_, k) => p.clone().lerp(q, k / 6)) : [p];
      });
    for (let i = 0; i <= rows; i++) {
      const y = lerp(H - 0.07, top - 0.02, i / rows);
      // Drawn in between the layers, where nothing holds it out.
      rings.push(shape(y, 0.008).map((p) => p.multiply(v3(1, 1, 1).addScalar(0.006 * n.noise(p.x * 3, y * 9, p.z * 3)).setY(1))));
    }
    rings.push(shape(top + 0.004, -0.02), shape(top + 0.008, -0.11).map((p) => p.add(v3(0, 0.004 + 0.008 * n.noise(p.x * 7, 1, p.z * 7), 0))));
    const m = loft(group, film(), rings, { foot: false, lid: false, crease: 1.2 });
    m.name = "film";
    m.renderOrder = 1;
  }
  return { group };
}

/* ---------- Bulk container ---------- */

const milky = new THREE.MeshPhysicalMaterial({ name: "milky", color: "#eef0e8", roughness: 0.42, transparent: true, opacity: 0.6, clearcoat: 0.25, clearcoatRoughness: 0.4 });
/** How far the valve is set back into the bottle. */
const POCKET = 0.1;
const juice = new THREE.MeshStandardMaterial({ name: "juice", color: "#6d4a22", roughness: 0.5 });

/** A 275 gal container: a blow-moulded bottle in a cage of tube on a steel and plastic pallet. `fill` is a share, 0 to 1. */
export function makeTote(o: Detail & { fill?: number } = {}): { group: THREE.Group; set(pose: { fill: number }): void } {
  const fine = o.detail !== "light";
  const { long: L, wide: W, high: H } = YARD.tote;
  const group = new THREE.Group();
  const root = new THREE.Group();
  const [galv, black] = [mats.galv(), mats.black()];
  // Pallet: nine feet on three runners, and a pressed deck.
  for (const z of [-1, 0, 1]) {
    pipe(root, galv, bent([v3(-L / 2 + 0.05, 0.09, z * (W / 2 - 0.06)), v3(-L / 2 + 0.05, 0.014, z * (W / 2 - 0.06)), v3(L / 2 - 0.05, 0.014, z * (W / 2 - 0.06)), v3(L / 2 - 0.05, 0.09, z * (W / 2 - 0.06))], 0.04, 2), 0.014, fine ? 6 : 4);
    for (const x of [-1, 0, 1]) box(root, black, 0.13, 0.082, 0.1, x * (L / 2 - 0.085), 0.069, z * (W / 2 - 0.06), { r: 0.01 });
  }
  loft(root, galv, [ring(L / 2 - 0.02, W / 2 - 0.02, 0.05, 0.11), ring(L / 2 - 0.004, W / 2 - 0.004, 0.06, 0.12), ring(L / 2 - 0.004, W / 2 - 0.004, 0.06, 0.15), ring(L / 2 - 0.018, W / 2 - 0.018, 0.05, 0.15)]);
  // Cage.
  const [bottom, top, rod] = [0.17, H - 0.035, 0.009];
  const [cx, cz] = [L / 2 - 0.012, W / 2 - 0.012];
  const n = fine ? 6 : 4;
  for (let i = 0; i < 6; i++) pipe(root, galv, ring(cx, cz, 0.075, lerp(bottom, top, i / 5), fine ? 4 : 2), i === 5 ? rod * 1.2 : rod, n, true);
  const inner = 2 * rod - 0.002;
  for (const s of sides) {
    for (let i = 0; i < 8; i++) {
      const x = lerp(-L / 2 + 0.1, L / 2 - 0.1, i / 7);
      pipe(root, galv, [v3(x, 0.14, s * (cz - inner)), v3(x, top, s * (cz - inner))], rod, n);
    }
    for (let i = 0; i < 6; i++) {
      const z = lerp(-W / 2 + 0.1, W / 2 - 0.1, i / 5);
      // Cut short over the valve.
      const foot = s > 0 && Math.abs(z) < 0.12 ? lerp(bottom, top, 1 / 5) : 0.14;
      pipe(root, galv, [v3(s * (cx - inner), foot, z), v3(s * (cx - inner), top, z)], rod, n);
    }
    pipe(root, galv, bent([v3(-cx, top + 0.006, s * 0.2), v3(-cx + 0.05, top + 0.02, s * 0.2), v3(cx - 0.05, top + 0.02, s * 0.2), v3(cx, top + 0.006, s * 0.2)], 0.03, 2), rod * 1.2, n);
  }
  // Filling lid, and the outlet valve with its lever and dust cap.
  const lid = H - 0.052;
  turn(root, black, [[0.078, 0], [0.078, 0.028], [0.066, 0.034], [0, 0.034]], 0, lid, 0, { seg: fine ? 32 : 14 });
  if (fine) for (let i = 0; i < 12; i++) box(root, black, 0.012, 0.026, 0.01, Math.cos((i / 12) * TAU) * 0.079, lid + 0.013, -Math.sin((i / 12) * TAU) * 0.079, { ry: (i / 12) * TAU, r: 0 });
  const face = cx - 0.034 - POCKET + 0.045;
  turn(root, black, [[0.05, -0.02], [0.05, 0.012], [0.034, 0.016], [0.034, 0.07], [0.044, 0.074], [0.044, 0.1], [0, 0.1]], face - 0.04, 0.225, 0, { axis: "x", seg: fine ? 20 : 10 });
  cyl(root, black, 0.012, 0.04, face, 0.272, 0, { seg: 8 });
  box(root, mats.red(), 0.022, 0.012, 0.13, face, 0.294, 0.045, { r: 0.004 });
  // Plate for the label, on the cage.
  box(root, mats.white(), 0.004, 0.2, 0.32, cx + rod + 0.002, 0.74, 0, { r: 0 });
  const label = (line: string, size: number, y: number) => text(root, line, size, "#1c1e20", (x, h) => v3(cx + rod + 0.0052, y + h, -x));
  label("ADMIXTURE", 0.034, 0.785);
  label("WATER REDUCER", 0.024, 0.735);
  label("275 GAL  1041 L", 0.02, 0.69);
  group.add(bakeFree(root, WEAR));
  // Bottle, waisted at three ribs, with what is in it seen through the wall.
  const [bx, bz, floor, roof] = [cx - 0.034, cz - 0.034, 0.152, H - 0.075];
  const RIBS = [0.5, 0.69, 0.88];
  const waist = (y: number) => (fine ? 0.012 * Math.max(...RIBS.map((k) => clamp01((0.035 - Math.abs(y - k)) / 0.02))) : 0);
  // One ring of it, with a pocket moulded into the front at the foot where the valve stands.
  const slice = (hx: number, hz: number, r: number, y: number) => {
    const deep = POCKET * (1 - smoothstep(0.34, 0.39, y));
    return [...ring(hx, hz, r, y), ...([[0.135, 0], [0.115, deep], [-0.115, deep], [-0.135, 0]] as const).map(([z, d]) => v3(hx - d * Math.min(1, hz / 0.3), y, Math.min(1, hz / 0.3) * z))];
  };
  const skin = (hx: number, hz: number, from: number, to: number) => {
    const rings = [slice(hx - 0.05, hz - 0.05, 0.05, from), slice(hx - 0.015, hz - 0.015, 0.07, from + 0.018), slice(hx, hz, 0.08, from + 0.05), slice(hx, hz, 0.08, 0.34), slice(hx, hz, 0.08, 0.365), slice(hx, hz, 0.08, 0.39)];
    if (fine) for (const y of RIBS) for (const d of [-0.035, -0.015, 0.015, 0.035]) if (y + d < to - 0.002) rings.push(slice(hx - waist(y + d), hz - waist(y + d), 0.08, y + d));
    return rings;
  };
  const bottle = loft(group, milky, [...skin(bx, bz, floor, roof), slice(bx, bz, 0.08, roof - 0.06), slice(bx - 0.02, bz - 0.02, 0.07, roof - 0.015), slice(bx - 0.08, bz - 0.08, 0.06, roof + 0.004), slice(0.1, 0.1, 0.0999, roof + 0.02), slice(0.075, 0.075, 0.0749, roof + 0.024)], { crease: 1 });
  bottle.name = "bottle";
  bottle.renderOrder = 1;
  bottle.castShadow = true;
  const liquid = new THREE.Group();
  group.add(liquid);
  let shown = -1;
  const set = ({ fill }: { fill: number }) => {
    const f = clamp01(fill);
    if (Math.abs(f - shown) < 1e-3) return;
    shown = f;
    for (const c of liquid.children) (c as THREE.Mesh).geometry.dispose();
    liquid.clear();
    if (f < 0.02) return;
    const y = lerp(floor + 0.01, roof - 0.03, f);
    const wall = 0.006;
    const rings = skin(bx - wall, bz - wall, floor + 0.004, y).filter((q) => q[0]!.y < y - 0.002);
    loft(liquid, juice, [...rings, slice(bx - wall - waist(y), bz - wall - waist(y), 0.08, y)], { crease: 0.9 });
  };
  set({ fill: o.fill ?? 0.7 });
  return { group, set };
}

/* ---------- Wheelbarrow ---------- */

export interface BarrowPose {
  /** Turn of the wheel, radians. A roll of x metres is x / `YARD.barrow.wheel`. */
  wheel: number;
  /** How far the handles are raised about the axle, radians: 0 on its legs, about 0.2 wheeled along, 1.1 tipped out. */
  lift: number;
}
/** A 6 cu ft barrow, heaped; it faces +x. */
export function makeBarrow(o: Detail = {}): { group: THREE.Group; set(pose: Partial<BarrowPose>): void } {
  const fine = o.detail !== "light";
  const { axle, wheel: R, wide, high } = YARD.barrow;
  const [ax, ay] = axle;
  const group = new THREE.Group();
  const body = node(group, ax, ay, 0);
  const root = new THREE.Group();
  const frame = node(root, -ax, -ay, 0);
  const [green, black, timber] = [paint("#24563f", { rough: 0.45, coat: 0.4 }), mats.black(), wood()];
  // Handles run straight from the grips to the axle, closing in on the wheel.
  const line = (x: number, s: number) => v3(x, 0.56 - 0.215 * (x + 0.69), s * (0.29 - 0.13 * (x + 0.69)));
  for (const s of sides) {
    const [a, b] = [line(-0.52, s), line(0.68, s)];
    const h = node(frame);
    h.position.copy(a).lerp(b, 0.5);
    h.quaternion.setFromUnitVectors(v3(1, 0, 0), b.clone().sub(a).normalize());
    const m = box(h, timber, a.distanceTo(b), 0.042, 0.034, 0, 0, 0, { r: 0.006 });
    const [P, U] = [m.geometry.getAttribute("position"), m.geometry.getAttribute("uv")];
    for (let i = 0; i < P.count; i++) U.setXY(i, P.getX(i) / 1.2, (P.getZ(i) + P.getY(i)) / 0.15);
    // Turned grips.
    pipe(frame, timber, [line(-0.53, s), line(-0.5, s)], 0.02, 10);
    pipe(frame, black, [line(-0.69, s), line(-0.52, s)], 0.0185, fine ? 12 : 6);
    const cap = cyl(frame, black, 0.0185, 0.004, 0, 0, 0, { axis: "x", seg: 12 });
    cap.position.copy(line(-0.69, s));
    // Legs: one strap down from the handle, along the ground and up again, and a stay.
    const foot = line(-0.25, s).z + s * 0.015;
    pipe(frame, black, bent([line(-0.4, s).add(v3(0, -0.02, 0)), v3(-0.33, 0.012, foot), v3(-0.2, 0.012, foot), line(-0.06, s).add(v3(0, -0.02, 0))], 0.05, fine ? 4 : 2), 0.012, fine ? 8 : 5);
    // Bearing bracket under the handle.
    const z = line(ax, s).z;
    prism(frame, black, [[ax - 0.05, line(ax - 0.05, s).y - 0.02], [ax - 0.022, ay - 0.022], [ax + 0.022, ay - 0.022], [ax + 0.05, line(ax + 0.05, s).y - 0.02]], 0.006, "xy", z, { bevel: 0 });
    // Stays from the axle end up to the front of the tray.
    pipe(frame, black, [line(0.5, s).add(v3(0, 0.02, 0)), v3(0.44, 0.555, s * 0.13)], 0.008, 6);
    pipe(frame, black, [v3(-0.358, 0.2, foot + s * 0.002), line(-0.02, s).add(v3(0, -0.02, 0))], 0.007, 5);
  }
  pipe(frame, black, [v3(-0.355, 0.18, -0.25), v3(-0.355, 0.18, 0.25)], 0.008, 6);
  pipe(frame, black, bent([line(0.6, 1).add(v3(0, -0.028, 0)), v3(0.792, 0.236, 0.1), v3(0.792, 0.236, -0.1), line(0.6, -1).add(v3(0, -0.028, 0))], 0.05, 4), 0.008, 6);
  cyl(frame, mats.steel(), 0.008, 0.27, ax, ay, 0, { axis: "z", seg: 8 });
  // Tray: one pressing, with a rolled rim. Inside and outside are both seen.
  const floor = (p: V3) => p.setY(0.56 - 0.215 * (p.x + 0.69) + 0.024);
  const steps = fine ? 5 : 2;
  const rings: V3[][] = [];
  const at = (t: number, inset: number) => {
    // The front leans far out over the wheel, the back and sides much less.
    const [rear, front, half] = [lerp(-0.36, -0.465, t), lerp(0.2, 0.6, t), lerp(0.215, wide / 2 - 0.008, t)];
    const base = ring((front - rear) / 2 - inset, half - inset, lerp(0.09, 0.13, t), 0, fine ? 6 : 3, (front + rear) / 2);
    return base.map((p) => (floor(p), p.setY(lerp(p.y + inset, high - 0.008, t))));
  };
  const under = at(0, 0.03);
  rings.push(under, ...Array.from({ length: steps + 1 }, (_, i) => at(i / steps, 0).map((p) => (i ? p : p.setY(p.y + 0.012)))));
  const tray = loft(frame, green, rings, { lid: false, crease: 0.9 });
  const inside = new THREE.Mesh(tray.geometry.clone(), green);
  // The same pressing seen from within, a sheet's thickness smaller.
  const P = inside.geometry.getAttribute("position");
  for (let i = 0; i < P.count; i += 3) {
    const q = [0, 2, 1].map((k) => v3().fromBufferAttribute(P, i + k));
    q.forEach((p, k) => P.setXYZ(i + k, p.x + (0.07 - p.x) * 0.004, p.y + 0.0015, p.z * 0.995));
  }
  inside.geometry.computeVertexNormals();
  inside.geometry = toCreasedNormals(inside.geometry, 0.9);
  frame.add(inside);
  pipe(frame, green, rings.at(-1)!, 0.008, fine ? 8 : 5, true);
  body.add(bakeFree(root, { ...WEAR, dust: 0.7 }, new THREE.Matrix4().makeTranslation(ax, ay, 0)));
  // Wheel: a ribbed 4 in tyre on a pressed two-piece rim.
  const w = new THREE.Group();
  const seg = fine ? 40 : 18;
  const tyre: [number, number][] = [[0.105, -0.034], [0.13, -0.046], [0.165, -0.049], [0.19, -0.04]];
  if (fine) for (const z of [-0.026, -0.009, 0.009, 0.026]) tyre.push([R - 0.0045, z - 0.0065], [R - Math.abs(z) * 0.09, z - 0.0055], [R - Math.abs(z) * 0.09, z + 0.0055], [R - 0.0045, z + 0.0065]);
  else tyre.push([R, -0.02], [R, 0.02]);
  tyre.push([0.19, 0.04], [0.165, 0.049], [0.13, 0.046], [0.105, 0.034]);
  turn(w, mats.rubber(), tyre, 0, 0, 0, { axis: "z", seg });
  for (const s of sides) {
    const rim: [number, number][] = [[0.112, 0.036], [0.108, 0.034], [0.1, 0.014], [0.05, 0.02], [0.03, 0.045], [0.016, 0.05], [0.009, 0.05]];
    const m = turn(w, grey(), rim, 0, 0, 0, { axis: "z", seg });
    if (s < 0) m.rotation.y = Math.PI;
    for (let i = 0; i < 4 && fine; i++) cyl(w, mats.steel(), 0.007, 0.006, Math.cos(i * 1.571) * 0.072, Math.sin(i * 1.571) * 0.072, s * 0.02, { axis: "z", seg: 6 });
  }
  const spin = node(group, ax, ay, 0);
  spin.add(bakeFree(w, { mud: 0.7, dust: 0.2 }));
  return {
    group,
    set(p) {
      if (p.wheel !== undefined) spin.rotation.z = -p.wheel;
      if (p.lift !== undefined) body.rotation.z = -Math.min(YARD.barrow.lift, Math.max(0, p.lift));
    },
  };
}

/* ---------- Reinforcing bar ---------- */

/** One to three bundles of 91 No. 5 bars, 20 ft long, wired up and tagged, on timbers. They lie along x. */
export function makeRebar(o: Detail & { bundles?: 1 | 2 | 3; seed?: number } = {}): { group: THREE.Group; mass: number } {
  const fine = o.detail !== "light";
  const r = rng(o.seed ?? 3);
  const { r: R, rib, long, rings, count } = YARD.bar;
  const bundles = o.bundles ?? 3;
  const root = new THREE.Group();
  const timber = 0.089;
  for (const x of [-2.3, -0.8, 0.8, 2.3]) board(root, 0.62, timber, timber, x, timber / 2, 0, r, Math.PI / 2);
  // Bars lie on their ribs, a little more than a diameter apart.
  const d = R * 2.12;
  const flat = rings * d * 0.866 + R;
  for (let b = 0; b < bundles; b++) {
    const g = node(root, (r() - 0.5) * 0.12, timber + flat + (b === 2 ? 2 * flat : 0), bundles === 1 || b === 2 ? 0 : (b ? 1 : -1) * (rings * d + R + 0.003));
    for (let i = -rings; i <= rings; i++)
      for (let j = -rings; j <= rings; j++) {
        if (Math.abs(i + j) > rings) continue;
        const edge = Math.max(Math.abs(i), Math.abs(j), Math.abs(i + j)) === rings;
        // From a distance only the outside of a bundle and its ends are seen.
        const m = cyl(g, steel()[r() < 0.35 ? 1 : 0]!, R, long, (r() - 0.5) * 0.05, i * d * 0.866, (j + i / 2) * d, { axis: "x", seg: fine ? (edge ? 8 : 6) : 5 });
        const U = m.geometry.getAttribute("uv");
        const side = (fine ? (edge ? 8 : 6) : 5) * 2 + 2;
        for (let k = 0; k < U.count; k++) U.setXY(k, k < side ? U.getX(k) : 0.25, k < side ? (U.getY(k) * long) / rib : 0.25);
      }
    const wire = mats.steel();
    for (const x of [-2.45, -1.1, 1.1, 2.45]) {
      const loop = Array.from({ length: 6 }, (_, k) => v3(x, Math.sin((k * TAU) / 6) * (rings * d + R + 0.004), Math.cos((k * TAU) / 6) * (rings * d + R + 0.004)));
      pipe(g, wire, bent(loop, 0.012, fine ? 2 : 1, true), 0.0022, 4, true);
      if (fine) pipe(g, wire, [v3(x, flat + 0.001, 0.0), v3(x + 0.012, flat + 0.012, 0.01), v3(x + 0.03, flat + 0.008, 0.016)], 0.003, 4);
    }
    // Tag, wired to the end of the bundle.
    const tag = node(g, long / 2 + 0.034, 0.012, (r() - 0.5) * 0.05, { rx: (r() - 0.5) * 0.3 });
    pipe(tag, wire, [v3(-0.05, 0.03, 0), v3(-0.004, 0.045, 0), v3(0, 0.034, 0)], 0.0012, 4);
    box(tag, paint("#e7c21d", { rough: 0.5, coat: 0.2 }), 0.0012, 0.07, 0.11, 0, 0, 0, { r: 0 });
    if (fine) ["NO 5  GR 60", "20 FT  91 PC", "861 KG"].forEach((line, i) => text(tag, line, 0.0098, "#1c1e20", (x, y) => v3(0.0009, 0.013 - i * 0.018 + y, -x)));
  }
  const group = new THREE.Group();
  group.add(bakeFree(root, { mudTop: 1.6, mudBottom: -0.6, mud: 0.75, dust: 0.6 }));
  return { group, mass: bundles * count * YARD_MASS.bar };
}

/* ---------- Barrier, cone and drum ---------- */

/**
 * A 10 ft precast barrier along x. Each end has two loops of bar, set so that the next barrier's fall just under them;
 * `pin` drops the pin through at +x. Barriers in a row stand `long + gap` apart.
 */
export function makeBarrier(o: Detail & { pin?: boolean } = {}): { group: THREE.Group } {
  const fine = o.detail !== "light";
  const { long: L, high, foot, top, toe, bend, gap } = YARD.barrier;
  // Upright toe, then 55° to the bend and 84° to the top.
  const waist = foot / 2 - (bend - toe) / Math.tan((55 * Math.PI) / 180);
  const upper: [number, number][] = [[foot / 2, toe], [waist, bend], [top / 2 + 0.002, high - 0.02], [top / 2 - 0.018, high]];
  const whole: [number, number][] = [[foot / 2, 0], ...upper];
  const shape = (half: [number, number][]) => [...half, ...half.map(([z, y]): [number, number] => [-z, y]).reverse()];
  const group = new THREE.Group();
  const root = new THREE.Group();
  // Two openings through the toe let water out and forks in.
  const cuts = [-L / 2, -0.95, -0.55, 0.55, 0.95, L / 2];
  cuts.slice(1).forEach((b, i) => {
    const a = cuts[i]!;
    prism(root, precast(), shape(i % 2 ? upper : whole), b - a, "zy", (a + b) / 2, { bevel: 0 });
  });
  const bar = paint("#7a5a44", { rough: 0.75, coat: 0, metal: 0.4 });
  for (const s of sides)
    for (const y of [0.2, 0.6]) {
      const h = y + (s > 0 ? 0.022 : 0);
      pipe(root, bar, bent([v3(s * (L / 2 - 0.02), h, -0.045), v3(s * (L / 2 + 0.07), h, -0.045), v3(s * (L / 2 + 0.07), h, 0.045), v3(s * (L / 2 - 0.02), h, 0.045)], 0.045, fine ? 5 : 2), 0.0095, fine ? 8 : 5);
    }
  if (o.pin) {
    cyl(root, bar, 0.0127, 0.66, L / 2 + gap / 2, 0.36, 0, { seg: fine ? 12 : 6 });
    cyl(root, bar, 0.03, 0.01, L / 2 + gap / 2, 0.69, 0, { seg: fine ? 16 : 8 });
  }
  group.add(bakeFree(root, WEAR));
  return { group };
}

/** A 28 in cone with the two white bands used at night: 6 in, 2 in of orange, and 4 in. */
export function makeCone(o: Detail = {}): { group: THREE.Group } {
  const seg = o.detail === "light" ? 14 : 36;
  const { high, base } = YARD.cone;
  const root = new THREE.Group();
  const [foot, lip] = [0.034, 0.03];
  loft(root, mats.black(), [ring(base / 2, base / 2, 0.05, 0), ring(base / 2, base / 2, 0.05, 0.02), ring(base / 2 - 0.008, base / 2 - 0.008, 0.045, 0.028)]);
  const at = (y: number, out = 0): [number, number] => [lerp(0.128, lip, (y - foot) / (high - foot)) + out, y];
  turn(root, orange(), [[0.16, 0.0282], [0.158, 0.033], [0.14, 0.036], at(0.05), at(high - 0.006), [lip - 0.004, high], [lip - 0.008, high - 0.002], [lip - 0.006, high - 0.05]], 0, 0, 0, { seg });
  cyl(root, mats.black(), lip - 0.005, 0.002, 0, high - 0.05, 0, { seg: 14 });
  const crown = high - 0.089;
  for (const [a, b] of [[crown - 0.152, crown], [crown - 0.305, crown - 0.203]] as const) turn(root, tape(), [at(a), at(a, 0.0012), at(b, 0.0012), at(b)], 0, 0, 0, { seg });
  const group = new THREE.Group();
  group.add(bakeFree(root, { mudTop: 0.3, mudBottom: 0, mud: 0.5, dust: 0.4 }));
  return { group };
}

/** A plastic drum with orange and white bands, held down by a ring cut from a tyre. */
export function makeDrum(o: Detail = {}): { group: THREE.Group } {
  const seg = o.detail === "light" ? 16 : 40;
  const { high, top, base } = YARD.drum;
  const root = new THREE.Group();
  turn(root, mats.rubber(), [[0.285, 0], [base / 2, 0.012], [base / 2, 0.05], [0.292, 0.072], [0.262, 0.078]], 0, 0, 0, { seg });
  const at = (y: number) => lerp(0.262, top / 2, (y - 0.05) / (high - 0.09));
  const band = 0.14;
  const crown = high - 0.05;
  turn(root, orange(), [[0.29, 0.079], [0.285, 0.09], [at(0.1), 0.1], [at(0.18), crown - 5 * band - 0.0005]], 0, 0, 0, { seg });
  // Each band is its own step, so that drums stack without rubbing the sheeting.
  for (let i = 0; i < 5; i++) {
    const [a, b] = [crown - (i + 1) * band, crown - i * band];
    const r = at((a + b) / 2);
    turn(root, i % 2 ? tape() : orange(), [[r - 0.004, a], [r + 0.003, a + 0.006], [r + 0.001, b - 0.006], [r - 0.006, b]], 0, 0, 0, { seg });
  }
  const r = top / 2;
  turn(root, orange(), [[r - 0.006, crown], [r - 0.002, crown + 0.006], [r - 0.012, crown + 0.02], [r - 0.05, crown + 0.026], [0, crown + 0.026]], 0, 0, 0, { seg });
  // Handle, with the two holes for a lamp's bolt.
  prism(root, orange(), [[-0.11, crown + 0.024], [0.11, crown + 0.024], [0.09, high], [-0.09, high]], 0.03, "xy", 0, {
    bevel: 0.004,
    holes: [[[-0.05, crown + 0.03], [0.05, crown + 0.03], [0.045, high - 0.01], [-0.045, high - 0.01]]],
  });
  const group = new THREE.Group();
  group.add(bakeFree(root, { mudTop: 0.5, mudBottom: 0, mud: 0.55, dust: 0.4 }));
  return { group };
}

/* ---------- Toilet ---------- */

/** A moulded single toilet, its door at +z. `door` is radians open. */
export function makeToilet(o: Detail & { colour?: string } = {}): { group: THREE.Group; set(pose: { door: number }): void } {
  const fine = o.detail !== "light";
  const { wide: W, deep: D, high: H, door: most } = YARD.toilet;
  const { box } = plainer(fine);
  const skin = paint(o.colour ?? "#2c6a86", { rough: 0.6, coat: 0.1 });
  const [pale, black] = [paint("#d8dad5", { rough: 0.55, coat: 0.1 }), mats.black()];
  const root = new THREE.Group();
  const [floor, eaves] = [0.15, 2.0];
  for (const x of [-0.4, 0, 0.4]) box(root, black, 0.1, 0.09, D - 0.02, x, 0.045, 0, { r: 0.012 });
  box(root, grey(), W - 0.01, 0.06, D - 0.01, 0, 0.12, 0, { r: 0.012 });
  const [hx, hz, t] = [W / 2 - 0.036, D / 2 - 0.042, 0.028];
  const mid = (floor + eaves) / 2;
  const tall = eaves - floor;
  /** A wall with ribs moulded into both faces and louvres at the top, `l` long, in its own frame facing +z. */
  const wall = (x: number, z: number, ry: number, l: number) => {
    const g = node(root, x, 0, z, { ry });
    box(g, skin, l, tall, t, 0, mid, 0, { r: 0.004 });
    const n = Math.round(l / 0.17);
    for (let i = 0; i < n; i++) for (const s of sides) box(g, skin, 0.095, tall - 0.42, 0.012, (i - (n - 1) / 2) * 0.165, mid - 0.13, s * (t / 2 + 0.004), { r: 0.005 });
    for (let i = 0; i < 4; i++) box(g, i % 2 && !fine ? skin : black, l - 0.16, 0.012, 0.002, 0, eaves - 0.09 - i * 0.045, t / 2 + 0.0006, { r: 0 });
    if (fine) for (let i = 0; i < 4; i++) box(g, skin, l - 0.14, 0.007, 0.024, 0, eaves - 0.08 - i * 0.045, t / 2 + 0.008, { r: 0, rx: 0.6 });
  };
  wall(-hx, 0, -Math.PI / 2, D - 0.12);
  wall(hx, 0, Math.PI / 2, D - 0.12);
  wall(0, -hz, Math.PI, W - 0.12);
  for (const x of sides) for (const z of sides) loft(root, skin, [ring(0.045, 0.045, 0.02, floor, 3, x * (hx - 0.012), z * (hz - 0.012)), ring(0.045, 0.045, 0.02, eaves, 3, x * (hx - 0.012), z * (hz - 0.012))]);
  // Front: jambs and a head round the doorway.
  const [dw, dh] = [0.66, 1.76];
  const jamb = hx - dw / 2 - 0.03;
  for (const s of sides) box(root, skin, jamb, tall, t, s * (dw / 2 + jamb / 2 + 0.004), mid, hz, { r: 0.004 });
  box(root, skin, dw + 0.02, eaves - floor - dh - 0.01, t, 0, (eaves + floor + dh + 0.01) / 2, hz, { r: 0.004 });
  box(root, grey(), dw, 0.012, 0.05, 0, floor + 0.004, hz, { r: 0 });
  // Roof, pale to let the light in, and the pipe that airs the tank.
  loft(root, pale, [ring(W / 2, D / 2, 0.06, eaves - 0.02), ring(W / 2, D / 2, 0.06, eaves + 0.03), ring(W / 2 - 0.05, D / 2 - 0.05, 0.08, eaves + 0.06), ring(W / 2 - 0.14, D / 2 - 0.14, 0.12, eaves + 0.14), ring(W / 2 - 0.26, D / 2 - 0.26, 0.14, eaves + 0.165)]);
  cyl(root, black, 0.05, H - 0.5, 0.36, (H + 0.5) / 2 - 0.006, -hz + 0.09, { seg: fine ? 16 : 8 });
  turn(root, black, [[0.05, 0], [0.066, 0.004], [0.066, 0.02], [0, 0.03]], 0.36, H - 0.03, -hz + 0.09, { seg: fine ? 16 : 8 });
  // Tank across the back, its seat and lid, a urinal, and paper.
  const front = -0.02;
  const [tz, td] = [(front - hz + 0.02) / 2, (front + hz - 0.02) / 2];
  loft(root, grey(), [ring(hx - 0.02, td, 0.03, floor, 3, 0, tz), ring(hx - 0.02, td - 0.02, 0.03, 0.56, 3, 0, tz - 0.02), ring(hx - 0.035, td - 0.035, 0.03, 0.575, 3, 0, tz - 0.02)]);
  const sz = front - 0.27;
  turn(root, black, [[0.13, 0.576], [0.132, 0.6], [0.15, 0.61], [0.19, 0.606], [0.198, 0.592], [0.198, 0.576]].reverse() as [number, number][], 0, 0, sz, { seg: fine ? 28 : 12 });
  cyl(root, black, 0.131, 0.003, 0, 0.579, sz, { seg: fine ? 28 : 12 });
  turn(root, grey(), [[0.2, 0], [0.2, 0.014], [0.18, 0.022], [0, 0.026]], 0, 0.81, sz - 0.23, { seg: fine ? 28 : 12, rx: 1.42 });
  loft(root, pale, [ring(0.05, 0.05, 0.03, 0.78, 3, -hx + 0.07, 0.24), ring(0.07, 0.12, 0.05, 0.92, 3, -hx + 0.085, 0.24), ring(0.075, 0.13, 0.05, 1.02, 3, -hx + 0.09, 0.24), ring(0.06, 0.115, 0.045, 1.02, 3, -hx + 0.09, 0.24), ring(0.04, 0.06, 0.03, 0.9, 3, -hx + 0.08, 0.24)], { lid: true });
  for (const x of [0, 0.13]) cyl(root, paint("#eceae4", { rough: 0.95, coat: 0 }), 0.055, 0.1, hx - 0.09, 0.8, -0.36 + x * 1.1, { axis: "z", seg: fine ? 18 : 8 });
  cyl(root, mats.steel(), 0.01, 0.34, hx - 0.09, 0.8, -0.29, { axis: "z", seg: 6 });
  const group = new THREE.Group();
  group.add(bakeFree(root, WEAR));

  // Door, hung on the left, with a latch that shows whether it is shut.
  const leaf = new THREE.Group();
  const cx = dw / 2;
  box(leaf, skin, dw - 0.008, dh - 0.012, t, cx, dh / 2 + 0.004, 0, { r: 0.006 });
  for (const s of sides) {
    for (const [y, h] of [[0.46, 0.72], [1.4, 0.5]] as const) box(leaf, skin, dw - 0.16, h, 0.012, cx, y, s * (t / 2 + 0.003), { r: 0.005 });
    box(leaf, black, 0.026, 0.13, 0.03, dw - 0.06, 0.98, s * (t / 2 + 0.018), { r: 0.006 });
  }
  box(leaf, pale, 0.11, 0.05, 0.008, dw - 0.085, 1.09, t / 2 + 0.004, { r: 0.003 });
  box(leaf, mats.red(), 0.05, 0.022, 0.003, dw - 0.085, 1.09, t / 2 + 0.009, { r: 0 });
  for (const y of [0.18, 0.9, 1.6]) cyl(leaf, black, 0.011, 0.12, 0, y, t / 2 + 0.004, { seg: 8 });
  const hinge = node(group, -dw / 2, floor + 0.012, hz);
  hinge.add(bakeFree(leaf, WEAR, new THREE.Matrix4().makeTranslation(0, floor, 0)));
  return { group, set: ({ door }) => void (hinge.rotation.y = -Math.min(most, Math.max(0, door))) };
}

/* ---------- Fence ---------- */

/**
 * A chain-link panel along x. Close up its mesh is woven wire; the light version paints it. A foot stands under the joint
 * and holds the panels either side of it, so the first panel of a row has `feet: 2` and the rest 1, at +x.
 */
export function makeFence(o: Detail & { feet?: 1 | 2 } = {}): { group: THREE.Group } {
  const fine = o.detail !== "light";
  const { long: L, high: H, pitch, tube, wire, opening } = YARD.fence;
  const root = new THREE.Group();
  const galv = mats.galv();
  const n = fine ? 10 : 5;
  const [r, lift] = [tube / 2, 0.06];
  const [x1, y0, y1] = [L / 2 - r, lift + r, lift + H - r];
  pipe(root, galv, bent([v3(-x1, y0, 0), v3(x1, y0, 0), v3(x1, y1, 0), v3(-x1, y1, 0)], 0.045, fine ? 4 : 1, true), r, n, true);
  pipe(root, galv, [v3(0, y0, 0), v3(0, y1, 0)], r, n);
  const step = opening / Math.SQRT2;
  const [w, h] = [L - 2 * tube, H - 2 * tube];
  const group = new THREE.Group();
  if (fine) {
    // Each wire zigzags up the panel and hooks round its neighbours at every bend, in front of one and behind the other.
    const [across, up] = [Math.floor(w / step), Math.floor(h / step)];
    const [sx, sy] = [w / across, h / up];
    for (let k = 0; k < across; k++)
      pipe(root, galv, Array.from({ length: up + 1 }, (_, i) => {
        const right = (i + k) % 2;
        return v3(-w / 2 + (k + right) * sx + (right ? wire : -wire) / 2, lift + tube + i * sy, r + (right ? 1 : -1) * wire * 0.5);
      }), wire / 2, 3);
    for (const x of sides) for (let i = 0; i < 5; i++) pipe(root, galv, Array.from({ length: 6 }, (_, k) => v3(x * x1 + Math.cos((k * TAU) / 6) * (r + 0.004), lerp(0.25, 1.65, i / 4), Math.sin((k * TAU) / 6) * (r + 0.004))), wire, 4, true);
  } else {
    const g = new THREE.PlaneGeometry(w, h);
    const U = g.getAttribute("uv");
    for (let i = 0; i < U.count; i++) U.setXY(i, (U.getX(i) * w) / (2 * step), (U.getY(i) * h) / (2 * step));
    const m = new THREE.Mesh(g, lattice());
    m.position.set(0, lift + H / 2, r);
    group.add(m);
  }
  // A foot: a bent tube on the ground, with a peg up into each panel's upright and a sandbag across it.
  for (const s of sides.slice(0, o.feet ?? 2)) {
    const x = (s * pitch) / 2;
    pipe(root, galv, bent([v3(x - 0.17, 0.0165, -0.42), v3(x - 0.17, 0.0165, 0.42), v3(x + 0.17, 0.0165, 0.42), v3(x + 0.17, 0.0165, -0.42)], 0.07, fine ? 4 : 1, true), 0.0165, n, true);
    pipe(root, galv, [v3(x - 0.17, 0.0165, 0), v3(x + 0.17, 0.0165, 0)], 0.0165, n);
    for (const k of sides) pipe(root, galv, [v3(x + k * (pitch / 2 - x1), 0.02, 0), v3(x + k * (pitch / 2 - x1), lift + 0.02, 0)], 0.0145, n);
    const sand = bag(root, fine, s + 5, paint("#c9c2a8", { rough: 0.95, coat: 0 }), v3(0.23, 0.055, 0.13));
    sand.position.set(x, 0.088, 0.24);
    sand.rotation.y = 0.12 * s;
  }
  group.add(bakeFree(root, WEAR));
  return { group };
}

/* ---------- On show ---------- */

/** One of the names below, with `light` anywhere in it; otherwise all of them in a yard. */
export function exhibit(option: string) {
  const detail = option.includes("light") ? "light" : "full";
  const object = new THREE.Group();
  const [barrow, toilet, tote] = [makeBarrow({ detail }), makeToilet({ detail }), makeTote({ detail })];
  const row = () => {
    const g = new THREE.Group();
    for (const k of [0, 1]) {
      const b = makeBarrier({ detail, pin: !k });
      b.group.position.x = (k - 0.5) * (YARD.barrier.long + YARD.barrier.gap);
      g.add(b.group);
    }
    return g;
  };
  const make: Record<string, () => THREE.Object3D> = {
    cement: () => makeCement({ detail }).group,
    tote: () => tote.group,
    barrow: () => barrow.group,
    rebar: () => makeRebar({ detail }).group,
    barrier: row,
    cone: () => makeCone({ detail }).group,
    drum: () => makeDrum({ detail }).group,
    toilet: () => toilet.group,
    fence: () => makeFence({ detail }).group,
    next: () => makeFence({ detail, feet: 1 }).group,
  };
  const one = Object.keys(make).find((k) => option.includes(k));
  const spots: [string, number, number, number][] = [
    ["fence", -3.75, -3.4, 0], ["next", 0, -3.4, 0], ["next", 3.75, -3.4, 0], ["toilet", -4.3, -2, 0.25], ["tote", -2.4, -1.9, -1.3], ["cement", -0.6, -1.8, 0.05], ["cement", 1.1, -1.85, 1.6],
    ["rebar", 1.6, 0.35, 0.04], ["barrow", -2.6, 0.5, -0.5], ["barrier", 0.4, 2.3, 0], ["drum", -3.7, 2.2, 0], ["drum", 4.6, 2.2, 0], ["cone", -4.6, 1.2, 0.3], ["cone", 4.8, 1.2, 0.8],
  ];
  if (one) object.add(make[one]!());
  else
    for (const [name, x, z, ry] of spots) {
      const g = make[name]!();
      g.position.set(x, 0, z);
      g.rotation.y = ry;
      object.add(g);
    }
  return {
    object, reach: one ? 1.5 : 6,
    /** The barrow is lifted, wheeled a metre and tipped; the toilet's door opens; the container empties. */
    at(t: number) {
      const s = t % 12;
      const run = smoothstep(1.5, 4.5, s) - smoothstep(9, 11.5, s);
      barrow.set({ lift: 0.2 * (smoothstep(0.5, 1.5, s) - smoothstep(11.3, 12, s)) + 0.9 * (smoothstep(5, 6.5, s) - smoothstep(7.5, 8.8, s)), wheel: run / YARD.barrow.wheel });
      if (one === "barrow") barrow.group.position.x = run;
      else barrow.group.position.set(-2.6 + run * Math.cos(0.5), 0, 0.5 + run * Math.sin(0.5));
      toilet.set({ door: YARD.toilet.door * (smoothstep(1, 3, s) - smoothstep(8, 10, s)) });
      tote.set({ fill: lerp(0.85, 0.2, s / 12) });
    },
  };
}
