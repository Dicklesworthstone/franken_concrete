/**
 * An inclined troughed belt conveyor that runs as a real one does: one endless belt round its pulleys, 35° troughing
 * idlers turned by the belt over them, a take-up, a scraper, a shaft-mounted reducer whose gears mesh, and a load that
 * rides up on the belt and leaves the head pulley in free fall.
 *
 * Sources: idlers to CEMA C5, 30 in belt, 35° (Precision Pulley C5-35TE-30SB: rolls 5 in by 11 1/8 in, centre roll
 * 8 5/8 in high, base 41 1/2 in with bolts on 39 in). The load's section follows CEMA: a clear edge of 0.055 b + 0.9 in
 * and a 20° surcharge.
 *
 * Metres and radians. The belt runs in the x-y plane of its own frame, uphill towards +x, and is `BELT.width` wide in z.
 */
import * as THREE from "three";
import { PRESSURE_20, planetPhase, radii, spur, type GearSpec } from "./gears";
import { Noise3, node, noiseTexture, rng, smoothstep, v3, type V3 } from "./kit";
import { bar, beam, box, cyl, turn } from "./plant-draw";
import { COAT, DEG, G, PLAIN, TAU, angle, band, bolt, boltRing, channel, gratingDeck, gusset, member, strap, tubing } from "./plant-kit";
import { airborne, chip, massMaterial, stoneMaterial, stoneShade, thrown, tile, tint, AGGREGATE, type Aggregate } from "./plant-stone";

export const BELT = {
  width: 0.762,
  thick: 0.011,
  /** Lagged pulleys, and the smaller ones the belt bends round. */
  pulley: 0.2032,
  bend: 0.1524,
  roll: 0.0635,
  rollLength: 0.2826,
  returnLength: 0.838,
  trough: 35 * DEG,
  surcharge: 20 * DEG,
  /** Half of the flat part, over the centre roll. */
  flat: 0.1465,
  /** Clear edge each side, 0.055 b + 0.9 in. */
  edge: 0.055 * 0.762 + 0.0229,
  idlerEvery: 1.22,
  returnEvery: 3.05,
  /** Belt line to the top of the stringers. */
  stand: 0.219,
} as const;
/** The two gear pairs in the reducer, tooth counts and modules, and the ratio they make. */
export const REDUCER = { first: [19, 79], second: [21, 76], m1: 0.0025, m2: 0.004, face1: 0.036, face2: 0.062, ratio: (79 / 19) * (76 / 21) } as const;

/** Area of a full load on the belt, square metres. */
export const FULL_SECTION = (() => {
  const wing = BELT.width / 2 - BELT.flat - BELT.edge;
  const half = BELT.flat + wing * Math.cos(BELT.trough);
  const s = BELT.surcharge;
  const R = half / Math.sin(s);
  return (BELT.flat + half) * wing * Math.sin(BELT.trough) + R * R * (s - Math.sin(s) * Math.cos(s));
})();

interface Pulley { x: number; y: number; r: number; /** 1 turns counter-clockwise seen from +z, -1 clockwise. */ s: 1 | -1 }
interface Spot { x: number; y: number; tx: number; ty: number; s: number; trough: number }
/** The line of an endless belt round its pulleys, in order of travel, with the length along it. */
function belting(pulleys: Pulley[], step: number, bend: number, back: number) {
  const n = pulleys.length;
  const runs = pulleys.map((a, i) => {
    const b = pulleys[(i + 1) % n]!;
    const [dx, dy] = [b.x - a.x, b.y - a.y];
    const mu = Math.atan2(dy, dx) - Math.acos((a.r * a.s - b.r * b.s) / Math.hypot(dx, dy));
    const [mx, my] = [Math.cos(mu), Math.sin(mu)];
    return { a: [a.x + a.r * a.s * mx, a.y + a.r * a.s * my] as const, b: [b.x + b.r * b.s * mx, b.y + b.r * b.s * my] as const, tx: -my, ty: mx };
  });
  const spots: Spot[] = [];
  let s = 0;
  const put = (x: number, y: number, tx: number, ty: number) => {
    const q = spots.at(-1);
    if (q) s += Math.hypot(x - q.x, y - q.y);
    spots.push({ x, y, tx, ty, s, trough: 0 });
  };
  runs.forEach((run, i) => {
    const len = Math.hypot(run.b[0] - run.a[0], run.b[1] - run.a[1]);
    const steps = i ? Math.max(1, Math.round(len / back)) : Math.round(len / step);
    for (let k = 0; k <= steps; k++) put(run.a[0] + ((run.b[0] - run.a[0]) * k) / steps, run.a[1] + ((run.b[1] - run.a[1]) * k) / steps, run.tx, run.ty);
    const p = pulleys[(i + 1) % n]!;
    const next = runs[(i + 1) % n]!;
    const from = Math.atan2(run.b[1] - p.y, run.b[0] - p.x);
    let to = Math.atan2(next.a[1] - p.y, next.a[0] - p.x);
    while ((to - from) * p.s < 0) to += p.s * TAU;
    const m = Math.max(2, Math.round(Math.abs(to - from) / bend));
    for (let k = 1; k < m; k++) {
      const a = from + ((to - from) * k) / m;
      put(p.x + p.r * Math.cos(a), p.y + p.r * Math.sin(a), -p.s * Math.sin(a), p.s * Math.cos(a));
    }
  });
  put(spots[0]!.x, spots[0]!.y, spots[0]!.tx, spots[0]!.ty);
  return { spots, length: s, carry: Math.hypot(runs[0]!.b[0] - runs[0]!.a[0], runs[0]!.b[1] - runs[0]!.a[1]) };
}

/** Where a point `q` across the belt lies, sideways and up, when it is troughed by `k` of 35°. */
function across(q: number, k: number): [z: number, up: number] {
  const m = Math.abs(q);
  if (m <= BELT.flat) return [q, 0];
  const a = BELT.trough * k;
  return [Math.sign(q) * (BELT.flat + (m - BELT.flat) * Math.cos(a)), (m - BELT.flat) * Math.sin(a)];
}
const LANES = [-0.381, -0.27, -0.165, -0.13, 0, 0.13, 0.165, 0.27, 0.381];

let rubberTile: THREE.DataTexture | undefined;
/** Three metres of belt cover: scuffed black at the edges, grey with stone dust along the middle. */
function beltTexture() {
  if (rubberTile) return rubberTile;
  const [W, H] = [64, 512];
  const px = new Uint8Array(W * H * 4);
  const noise = noiseTexture().image.data as Uint8Array;
  const at = (x: number, y: number, ch: number) => noise[(((y & 255) << 8) + (x & 255)) * 4 + ch]! / 255;
  for (let y = 0; y < H; y++)
    for (let x = 0; x < W; x++) {
      const u = Math.abs(x / 63 - 0.5) * 2;
      const dust = smoothstep(0.86, 0.45, u) * (0.35 + 0.9 * at(x * 2, y >> 1, 0)) + 0.35 * smoothstep(0.62, 0.8, at(x * 9, y, 1));
      const v = 30 + 88 * Math.min(1, dust) + 20 * at(x * 4, y * 4, 2);
      px.set([v * 1.02, v, v * 0.95, 255], (y * W + x) * 4);
    }
  const t = new THREE.DataTexture(px, W, H);
  t.colorSpace = THREE.SRGBColorSpace;
  t.wrapS = t.wrapT = THREE.RepeatWrapping;
  t.magFilter = THREE.LinearFilter;
  t.minFilter = THREE.LinearMipmapLinearFilter;
  t.generateMipmaps = true;
  t.anisotropy = 8;
  t.needsUpdate = true;
  return (rubberTile = t);
}

let rollGeo: THREE.BufferGeometry | undefined;
/** An idler roll about x, its middle at the origin. Rust and packed dirt lie unevenly round it, so that it is seen to turn. */
function roll() {
  if (rollGeo) return rollGeo;
  const [L, R, n] = [BELT.rollLength / 2, BELT.roll, 11];
  const profile: [x: number, r: number, tone: number][] = [[-L - 0.016, 0.001, 0.14], [-L, 0.034, 0.14], [-L, R, 0.45], [L, R, 0.72], [L, 0.034, 0.4], [L + 0.016, 0.001, 0.14]];
  const [pos, nrm, col]: [number[], number[], number[]] = [[], [], []];
  const r = rng(61);
  const dirt = Array.from({ length: n }, () => 0.72 + 0.5 * r());
  dirt[2] = 0.34;
  for (let k = 0; k + 1 < profile.length; k++) {
    const [[x0, r0, c0], [x1, r1, c1]] = [profile[k]!, profile[k + 1]!];
    const l = Math.hypot(x1 - x0, r1 - r0);
    if (l < 1e-6) continue;
    const [nx, nr] = [-(r1 - r0) / l, (x1 - x0) / l];
    for (let i = 0; i < n; i++) {
      const [a, b] = [(i / n) * TAU, ((i + 1) / n) * TAU];
      const quad = [[x0, r0, a, c0], [x1, r1, a, c1], [x1, r1, b, c1], [x0, r0, b, c0]] as const;
      for (const e of [0, 2, 1, 0, 3, 2]) {
        const [x, rr, t, c] = quad[e]!;
        pos.push(x, rr * Math.cos(t), rr * Math.sin(t));
        nrm.push(nx, nr * Math.cos(t), nr * Math.sin(t));
        const d = c * dirt[i]!;
        col.push(d, d * 0.94, d * 0.86);
      }
    }
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute(nrm, 3));
  g.setAttribute("color", new THREE.Float32BufferAttribute(col, 3));
  return (rollGeo = g);
}
const rollMat = new THREE.MeshStandardMaterial({ vertexColors: true, metalness: 0.45, roughness: 0.58 });

/** A lagged drum about z with its end discs, hubs and shaft, for a pulley that turns. */
function drum(g: THREE.Object3D, r: number, lagged: boolean, shaft: [number, number], seg: number) {
  const w = 0.43;
  turn(g, lagged ? COAT.rubber : COAT.worn, [[r - 0.028, -w], [r - 0.004, -w], [r, -w + 0.02], [r, w - 0.02], [r - 0.004, w], [r - 0.028, w]], 0, 0, 0, { axis: "z", seg });
  for (const s of [1, -1]) {
    turn(g, COAT.steel, [[r - 0.012, 0.005], [0.09, 0.012], [0.088, 0.03], [0.05, 0.032], [0.037, 0.05]], 0, 0, s * (w - 0.04), { axis: "z", seg: Math.max(12, seg >> 1), ry: s < 0 ? Math.PI : 0 });
    // Marks on the end disc: the welds of its gusset ribs.
    for (let i = 0; i < 6; i++) box(g, COAT.steel, r - 0.1, 0.014, 0.02, Math.cos((i * TAU) / 6) * (r / 2 + 0.035), Math.sin((i * TAU) / 6) * (r / 2 + 0.035), s * (w - 0.028), { rz: (i * TAU) / 6, r: 0 });
  }
  if (lagged)
    // Herringbone grooves, worn pale by the belt.
    for (let i = 0; i < 16; i++)
      for (const s of [1, -1]) {
        const pos: number[] = [];
        const at = (k: number, d: number) => {
          const t = (i * TAU) / 16 + k * 0.11 + d;
          return [Math.cos(t) * (r + 0.0012), Math.sin(t) * (r + 0.0012), (s * k * (w - 0.02)) / 5];
        };
        for (let k = 0; k < 5; k++) {
          const [a, b, c, d] = [at(k, -0.022), at(k + 1, -0.022), at(k + 1, 0.022), at(k, 0.022)];
          pos.push(...(s > 0 ? [a, c, b, a, d, c] : [a, b, c, a, c, d]).flat());
        }
        const e = new THREE.BufferGeometry();
        e.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
        g.add(new THREE.Mesh(e, COAT.dark));
      }
  cyl(g, COAT.steel, 0.036, shaft[1] - shaft[0], 0, 0, (shaft[0] + shaft[1]) / 2, { axis: "z", seg: 18 });
  // A key in the shaft's end shows it turning.
  for (const z of shaft) box(g, COAT.steel, 0.012, 0.02, 0.05, 0, 0.034, z - Math.sign(z) * 0.03, { r: 0 });
}
/** A split pillow block for a shaft along z at (x, y), standing on `foot` below it. */
export function pillow(g: THREE.Object3D, x: number, y: number, z: number, r = 0.036, foot = 0.075) {
  box(g, COAT.dark, 0.26, 0.024, 0.07, x, y - foot + 0.012, z, { r: 0.005 });
  turn(g, COAT.dark, [[r + 0.003, -0.036], [r + 0.035, -0.036], [r + 0.04, -0.03], [r + 0.04, 0.03], [r + 0.035, 0.036], [r + 0.003, 0.036]], x, y, z, { axis: "z", seg: 22 });
  box(g, COAT.dark, 0.13, foot, 0.05, x, y - foot / 2, z, { r: 0.008 });
  for (const s of [-1, 1]) {
    bolt(g, v3(x + s * 0.1, y - foot + 0.024, z), v3(0, 1, 0), 0.014);
    bolt(g, v3(x + s * (r + 0.026), y + 0.02, z), v3(0, 1, 0), 0.01);
  }
  cyl(g, PLAIN.brass, 0.005, 0.02, x, y + r + 0.048, z, { seg: 8 });
}

const PAIRS: [GearSpec, GearSpec][] = [
  [{ teeth: 19, module: REDUCER.m1, pressure: PRESSURE_20, backlash: 0.0002 }, { teeth: 79, module: REDUCER.m1, pressure: PRESSURE_20, backlash: 0.0002 }],
  [{ teeth: 21, module: REDUCER.m2, pressure: PRESSURE_20, backlash: 0.0003 }, { teeth: 76, module: REDUCER.m2, pressure: PRESSURE_20, backlash: 0.0003 }],
];
/** Centre distances of the two pairs. */
const [C1, C2] = PAIRS.map(([a, b]) => radii(a).pitch + radii(b).pitch) as [number, number];

/** Squirrel-cage motor about z, its shaft end towards +z at the origin. */
export function motor(g: THREE.Object3D, x: number, y: number, z: number, o: { r?: number; len?: number; ry?: number; mat?: THREE.Material; fins?: boolean } = {}) {
  const [r, len] = [o.r ?? 0.12, o.len ?? 0.34];
  const m = node(g, x, y, z, { ry: o.ry ?? 0 });
  const mat = o.mat ?? COAT.motor;
  turn(m, mat, [[0.03, -len - 0.11], [r * 0.95, -len - 0.1], [r * 1.02, -len - 0.02], [r * 0.93, -len], [r * 0.93, -0.05], [r * 1.02, -0.045], [r * 1.02, -0.02], [r * 0.5, 0.005], [0.03, 0.01]], 0, 0, 0, { axis: "z", seg: 24 });
  if (o.fins ?? r > 0.09)
    for (let i = 0; i < 26; i++) {
      const a = (i * TAU) / 26;
      if (Math.sin(a) > -0.8) box(m, mat, r * 0.13, 0.005, len - 0.08, Math.cos(a) * r, Math.sin(a) * r, -len / 2 - 0.02, { rz: a, r: 0 });
    }
  for (const s of [-1, 1]) box(m, mat, 0.05, 0.025, len * 0.7, s * r * 0.8, -r * 1.12, -len / 2, { r: 0.004 });
  box(m, mat, r * 0.9, 0.09, 0.13, r * 0.6, r * 0.88, -len / 2, { r: 0.012 });
  bar(m, PLAIN.hose, v3(r * 0.95, r * 0.88, -len / 2), v3(r * 1.7, r * 0.3, -len / 2), 0.013, 8);
  // Fan cowl grille.
  for (let i = 0; i < 4; i++) band(node(m, 0, 0, -len - 0.112, { rx: Math.PI / 2 }), PLAIN.ink, v3(), r * (0.22 + i * 0.17), 0.004, 0.006, 0, TAU, 20);
}

export interface BeltSpec {
  /** Centres of the tail and head pulleys. */
  tail: [x: number, y: number];
  head: [x: number, y: number];
  /** Distance up the belt from the tail at which the load is put on it. */
  loadAt: number;
  /** How far the load falls once it has left the head pulley. */
  drop: number;
  kind: Aggregate;
  /** Rolled channels, or a lattice truss with a walkway. */
  frame: "channel" | "truss";
  /** Height of the plates beside the load where it lands, 0.24 m if not given. */
  skirt?: number;
  /** A weighted take-up this far up the belt; otherwise screws at the tail. */
  weight?: number;
  /** Side the drive hangs on, as the sign of z. */
  drive: 1 | -1;
  /** Shows the reducer with its cover off. */
  open?: boolean;
  light?: boolean;
  seed: number;
}
export interface BeltPose {
  /** How far the belt has run, metres. */
  travel: number;
  /** Belt speed, m/s, which sets how far the stone is thrown. */
  speed: number;
  /** Load on the belt as a share of the full section, from the loading point to the head. One number loads it evenly. */
  load: number | ArrayLike<number>;
}

export function conveyor(still: THREE.Object3D, live: THREE.Object3D, moving: THREE.Object3D[], o: BeltSpec) {
  const fine = !o.light;
  const seg = fine ? 40 : 14;
  const a = Math.atan2(o.head[1] - o.tail[1], o.head[0] - o.tail[0]);
  const run = Math.hypot(o.head[1] - o.tail[1], o.head[0] - o.tail[0]);
  const [ca, sa] = [Math.cos(a), Math.sin(a)];
  const { pulley: R, bend: B, stand, width: W } = BELT;
  /** A point `u` up the belt from the tail and `n` square to it, from the line of the pulley centres. */
  const P = (u: number, n: number, z = 0) => v3(o.tail[0] + u * ca - n * sa, o.tail[1] + u * sa + n * ca, z);
  const pulleys: Pulley[] = [{ x: o.tail[0], y: o.tail[1], r: R, s: -1 }, { x: o.head[0], y: o.head[1], r: R, s: -1 }];
  const under = (u: number, n: number, r: number, s: 1 | -1) => {
    const p = P(u, n);
    pulleys.push({ x: p.x, y: p.y, r, s });
    return p;
  };
  under(run - 0.62, -R - B + 0.03, B, 1);
  let weightAt: V3 | undefined;
  if (o.weight) {
    const b1 = under(o.weight, -R - B - 0.06, B, 1);
    weightAt = v3(b1.x - R - B, b1.y - 2.15, 0);
    pulleys.push({ x: weightAt.x, y: weightAt.y, r: R, s: -1 });
    const x2 = weightAt.x - R - B;
    pulleys.push({ x: x2, y: b1.y + (x2 - b1.x) * Math.tan(a), r: B, s: 1 });
  }
  under(0.6, -R - B + 0.02, B, 1);
  const path = belting(pulleys, fine ? 0.3 : 1.6, (fine ? 15 : 45) * DEG, fine ? 1.5 : 9);
  const lanes = fine ? LANES : [-W / 2, -BELT.flat, BELT.flat, W / 2];
  const { spots, length, carry } = path;
  for (const p of spots) if (p.s < carry) p.trough = smoothstep(0.1, 1.0, p.s) * smoothstep(carry - 0.05, carry - 0.95, p.s);

  /* The belt. */
  const [n, m] = [spots.length, lanes.length];
  const pos = new Float32Array(n * m * 2 * 3);
  const uv = new Float32Array(n * m * 2 * 2);
  const index: number[] = [];
  const tiles = Math.round(length / 3);
  const place = (p: Spot, q: number, up: number, to: number[]) => {
    const [z, h] = across(q, p.trough);
    // The carrying side is to the left of the way the belt runs.
    to[0] = p.x - p.ty * (h + up);
    to[1] = p.y + p.tx * (h + up);
    to[2] = z;
  };
  const at = [0, 0, 0];
  spots.forEach((p, i) =>
    lanes.forEach((q, j) => {
      for (const side of [0, 1]) {
        const k = (side * n + i) * m + j;
        place(p, q, side ? 0 : BELT.thick, at);
        pos.set(at, k * 3);
        uv.set([(q / W + 0.5) * (side ? 0.12 : 1), (p.s / length) * tiles], k * 2);
        if (i + 1 < n && j + 1 < m) {
          const [e, f] = [k, k + m];
          if (side) index.push(e, f, e + 1, e + 1, f, f + 1);
          else index.push(e, e + 1, f, e + 1, f + 1, f);
        }
      }
      if (i + 1 < n && (j === 0 || j === m - 1)) {
        const [e, f, g2, h2] = [i * m + j, (i + 1) * m + j, (n + i) * m + j, (n + i + 1) * m + j];
        if (j) index.push(e, g2, f, f, g2, h2);
        else index.push(e, f, g2, f, h2, g2);
      }
    }),
  );
  const beltGeo = new THREE.BufferGeometry();
  beltGeo.setAttribute("position", new THREE.BufferAttribute(pos, 3));
  beltGeo.setAttribute("uv", new THREE.BufferAttribute(uv, 2));
  beltGeo.setIndex(index);
  beltGeo.computeVertexNormals();
  const cover = beltTexture().clone();
  const belt = new THREE.Mesh(beltGeo, new THREE.MeshStandardMaterial({ map: cover, roughness: 0.82, side: THREE.DoubleSide }));
  belt.name = "belt";
  belt.castShadow = belt.receiveShadow = true;
  live.add(belt);

  /** The spot a length along the belt from the top of the tail pulley. */
  const spot = (s: number, out: Spot): Spot => {
    const d = ((s % length) + length) % length;
    let [lo, hi] = [0, n - 1];
    while (hi - lo > 1) {
      const mid = (lo + hi) >> 1;
      if (spots[mid]!.s <= d) lo = mid;
      else hi = mid;
    }
    const [p, q] = [spots[lo]!, spots[hi]!];
    const t = q.s > p.s ? (d - p.s) / (q.s - p.s) : 0;
    for (const k of ["x", "y", "tx", "ty", "trough"] as const) out[k] = p[k] + (q[k] - p[k]) * t;
    out.s = d;
    return out;
  };

  /* The belt's one splice: plates riveted across it, which come round once a turn. */
  const spliceGeo = new THREE.BufferGeometry();
  const splicePos = new Float32Array(3 * m * 3);
  spliceGeo.setAttribute("position", new THREE.BufferAttribute(splicePos, 3));
  spliceGeo.setIndex([0, 1].flatMap((i) => Array.from({ length: m - 1 }, (_, j) => [i * m + j, i * m + j + 1, (i + 1) * m + j, i * m + j + 1, (i + 1) * m + j + 1, (i + 1) * m + j]).flat()));
  const splice = new THREE.Mesh(spliceGeo, COAT_SPLICE);
  splice.frustumCulled = false;
  if (fine) live.add(splice);

  /* Rolls. */
  const inc = node(still, o.tail[0], o.tail[1], 0, { rz: a });
  const rollAt: THREE.Matrix4[] = [];
  const spin: number[] = [];
  const frame = new THREE.Matrix4().makeRotationZ(a).setPosition(o.tail[0], o.tail[1], 0);
  const put = (u: number, y: number, z: number, lean: number, s: number, long = 1) => {
    // A roll is drawn about x: lay it across the belt, then lean it.
    const e = new THREE.Matrix4().makeRotationX(-lean).multiply(new THREE.Matrix4().makeRotationY(-Math.PI / 2)).multiply(new THREE.Matrix4().makeScale(long, 1, 1));
    e.setPosition(u, y, z);
    rollAt.push(frame.clone().multiply(e));
    spin.push(s);
  };
  const { roll: r, rollLength, flat, trough } = BELT;
  const idler = new THREE.Group();
  const top = R - stand;
  member(idler, COAT.frame, angle(0.064, 1, -1, 0.007), v3(-0.032, top + 0.064, -0.527), v3(-0.032, top + 0.064, 0.527));
  const [wz, wy] = [flat + (rollLength / 2 + 0.006) * Math.cos(trough) + r * Math.sin(trough), R + (rollLength / 2 + 0.006) * Math.sin(trough) - r * Math.cos(trough)];
  for (const s of [1, -1]) {
    const reach = rollLength / 2 + 0.016;
    const [oz, oy] = [wz + reach * Math.cos(trough), wy + reach * Math.sin(trough)];
    strap(idler, COAT.frame, v3(0, top + 0.05, s * 0.47), v3(0, oy + 0.02, s * (oz + 0.006)), 0.05, 0.007, v3(0, 0, 1));
    strap(idler, COAT.frame, v3(0, top + 0.05, s * 0.19), v3(0, R - r + 0.02, s * (flat + 0.013)), 0.05, 0.007, v3(0, 0, 1));
    if (fine) for (const du of [-0.02]) bolt(idler, v3(du, top + 0.064, s * 0.505), v3(0, 1, 0), 0.012);
  }
  const every = o.light ? BELT.idlerEvery * 2.6 : BELT.idlerEvery;
  const count = Math.max(1, Math.floor((run - 1.9) / every));
  const stands: number[] = [];
  for (let i = 0; i <= count; i++) stands.push(0.95 + ((run - 1.9) * i) / count);
  // Closer together under the loading point.
  if (fine) for (const e of [0.42, 0.84]) stands.push(o.loadAt + e - 0.3);
  for (const u of stands) {
    const f = idler.clone();
    f.position.set(u, 0, 0);
    inc.add(f);
    put(u, R - r, 0, 0, -1);
    for (const s of [1, -1]) put(u, wy, s * wz, -s * trough, -1);
  }
  const returns = Math.max(2, Math.round((run - 2) / BELT.returnEvery));
  for (let i = 0; i < returns; i++) {
    const u = 1.4 + ((run - 2.6) * (i + 0.5)) / returns;
    if (o.weight && Math.abs(u - o.weight + 0.35) < 0.75) continue;
    put(u, -R - r - BELT.thick, 0, 0, 1, BELT.returnLength / rollLength);
    for (const s of [1, -1]) strap(inc, COAT.frame, v3(u, top - 0.03, s * 0.468), v3(u, -R - r - 0.03, s * 0.452), 0.05, 0.007, v3(0, 0, 1));
  }
  const rolls = new THREE.InstancedMesh(o.light ? new THREE.CylinderGeometry(r, r, rollLength, 6, 1, true).rotateZ(Math.PI / 2) : roll(), o.light ? LIGHT_ROLL : rollMat, rollAt.length);
  rolls.name = "rolls";
  rolls.castShadow = rolls.receiveShadow = true;
  rolls.frustumCulled = false;
  live.add(rolls);

  /* Pulleys, each on its own shaft. */
  const wheels = pulleys.map((p, i) => {
    const g = node(live, p.x, p.y, 0);
    const head = i === 1;
    if (o.light) cyl(g, COAT.rubber, p.r, 0.86, 0, 0, 0, { axis: "z", seg: 12 });
    else drum(g, p.r, head, head ? [o.drive > 0 ? -0.62 : -0.98, o.drive > 0 ? 0.98 : 0.62] : [-0.585, 0.585], seg);
    moving.push(g);
    return g;
  });

  /* Frame. */
  const zs = 0.495;
  if (o.frame === "channel") {
    for (const s of [1, -1]) {
      member(inc, COAT.frame, channel(0.203, 0.057, s), v3(-0.28, top - 0.1015, s * zs), v3(run + 0.26, top - 0.1015, s * zs), v3(0, 1, 0));
      if (fine) for (let u = 3; u < run; u += 6.1) {
        // Splice plates where lengths of channel meet.
        box(inc, COAT.frame, 0.3, 0.15, 0.01, u, top - 0.1, s * (zs - 0.006), { r: 0 });
        for (const du of [-0.1, -0.04, 0.04, 0.1]) for (const dy of [-0.045, 0.045]) bolt(inc, v3(u + du, top - 0.1 + dy, s * (zs + 0.008)), v3(0, 0, s), 0.012);
      }
    }
    for (let u = 0.9; u < run - 1; u += 1.83) member(inc, COAT.frame, angle(0.05, 1, 1, 0.006), v3(u, top - 0.2, -zs), v3(u, top - 0.2, zs));
  } else {
    const low = top - 0.82;
    const S = 0.052;
    // The bottom chord starts where there is room for it over the ground.
    const u0 = Math.max(0.9, (0.16 - o.tail[1] - low * ca) / sa);
    const deep = run - 0.2 - u0;
    const panels = Math.round(run / (fine ? 1.2 : 3.6));
    for (const s of [1, -1]) {
      const z = s * 0.535;
      member(inc, COAT.frame, angle(0.076, -s, -1), v3(-0.3, top, z), v3(run + 0.28, top, z), v3(0, 1, 0));
      member(inc, COAT.frame, angle(0.076, -s, 1), v3(u0, low, z), v3(run - 0.2, low, z), v3(0, 1, 0));
      for (let i = 0; i <= panels; i++) {
        const u = u0 + (deep * i) / panels;
        const v = u0 + (deep * (i + 1)) / panels;
        member(inc, COAT.frame, angle(S, 1, 1, 0.006), v3(u, low, z - s * 0.01), v3(u, top, z - s * 0.01), v3(0, 0, -s), false);
        if (i < panels) member(inc, COAT.frame, angle(S, 1, 1, 0.006), v3(i % 2 ? u : v, low + 0.03, z - s * 0.018), v3(i % 2 ? v : u, top - 0.03, z - s * 0.018), v3(0, 0, -s), false);
        if (fine) {
          box(inc, COAT.frame, 0.2, 0.13, 0.008, u, low + 0.075, z - s * 0.012, { r: 0 });
          for (const du of [i % 2 ? 0.06 : -0.06]) bolt(inc, v3(u + du, low + 0.09, z), v3(0, 0, s), 0.011);
        }
      }
    }
    // Cross members and wind bracing in the plane of the bottom chords.
    for (let i = 0; i <= panels; i++) {
      const u = u0 + (deep * i) / panels;
      const v = u0 + (deep * (i + 1)) / panels;
      member(inc, COAT.frame, angle(S, 1, 1, 0.006), v3(u, low, -0.535), v3(u, low, 0.535), v3(0, 1, 0), false);
      const gap = o.weight && Math.abs((u + v) / 2 - o.weight + 0.3) < 1.1;
      if (i < panels && !gap) member(inc, COAT.frame, angle(S, 1, 1, 0.006), v3(u, low + 0.01, i % 2 ? -0.52 : 0.52), v3(v, low + 0.01, i % 2 ? 0.52 : -0.52), v3(0, 1, 0), false);
    }
    // Walkway on brackets along the +z side, with a rail and toe board, and cleats for a foothold on the slope.
    const [w0, w1, wy0] = [2.4, run - 0.3, -0.42];
    const half = (w0 + w1) / 2;
    gratingDeck(inc, COAT.galv, w1 - w0, 0.61, v3(half, wy0, 0.88), 0, fine);
    for (const z of [0.575, 1.185]) member(inc, COAT.frame, angle(0.05, z > 1 ? -1 : 1, -1, 0.006), v3(w0, wy0 + 0.002, z), v3(w1, wy0 + 0.002, z), v3(0, 1, 0));
    for (let u = w0; u < w1; u += 2.4) member(inc, COAT.frame, angle(0.05, 1, 1, 0.006), v3(u, wy0 - 0.04, 0.55), v3(u, wy0 - 0.04, 1.19), v3(0, 1, 0), false), member(inc, COAT.frame, angle(0.045, 1, 1, 0.006), v3(u, wy0 - 0.45, 0.55), v3(u, wy0 - 0.05, 1.13), v3(1, 0, 0), false);
    const posts = Math.round((w1 - w0) / (fine ? 1.8 : 3.6));
    for (let i = 0; i <= posts; i++) {
      const u = w0 + ((w1 - w0) * i) / posts;
      // Posts stand plumb on a sloping deck.
      const foot = P(u, wy0, 1.17).sub(v3(o.tail[0], o.tail[1], 0));
      const head = foot.clone().add(v3(0, 1.067, 0));
      const un = node(inc, 0, 0, 0, { rz: -a });
      bar(un, COAT.safety, foot, head, 0.0215, fine ? 7 : 4);
      if (i < posts) {
        const next = P(w0 + ((w1 - w0) * (i + 1)) / posts, wy0, 1.17).sub(v3(o.tail[0], o.tail[1], 0));
        for (const h of [0.533, 1.067]) bar(un, COAT.safety, foot.clone().setY(foot.y + h), next.clone().setY(next.y + h), 0.0205, fine ? 7 : 4);
      }
    }
    box(inc, COAT.safety, w1 - w0, 0.1, 0.006, half, wy0 + 0.055, 1.185, { r: 0 });
  }

  /* The wire that stops the belt when it is pulled, on eyes along both sides. */
  if (fine)
    for (const s of [1, -1]) {
      const z = s * 0.66;
      bar(inc, PLAIN.red, v3(0.4, R + 0.02, z), v3(run - 0.4, R + 0.02, z), 0.0042, 5);
      for (let u = 0.6; u < run - 0.3; u += 3.05) {
        strap(inc, COAT.frame, v3(u, top - 0.05, s * zs), v3(u, R + 0.02, z), 0.03, 0.006, v3(1, 0, 0));
        band(node(inc, u, R + 0.02, z, { rz: Math.PI / 2 }), COAT.galv, v3(), 0.008, 0.006, 0.004, 0, TAU, 8);
      }
      box(inc, COAT.safety, 0.17, 0.13, 0.08, run * 0.5, R + 0.01, z + s * 0.03, { r: 0.012 });
      box(inc, PLAIN.red, 0.03, 0.09, 0.02, run * 0.5, R + 0.1, z + s * 0.03, { r: 0.004 });
    }

  /* Tail: bearings on screw take-ups, and a guard over the pinch. */
  for (const s of [1, -1]) {
    const z = s * 0.545;
    pillow(inc, 0, 0, z);
    box(inc, COAT.frame, 0.62, 0.03, 0.12, 0.06, -0.09, z, { r: 0.004 });
    if (!o.weight) {
      cyl(inc, COAT.steel, 0.014, 0.62, 0.3, 0.004, z, { axis: "x", seg: 10 });
      for (const x of [0.17, 0.42]) box(inc, COAT.steel, 0.02, 0.045, 0.045, x, 0.004, z, { r: 0.004 });
      box(inc, COAT.frame, 0.02, 0.16, 0.1, 0.45, -0.03, z, { r: 0.003 });
    }
    if (fine) guard(inc, v3(-0.36, -0.28, s * 0.64), v3(0.62, 0.3, s * 0.64));
  }

  /* Head: bearings, scrapers, drive. */
  for (const s of [1, -1]) {
    const z = s * 0.545;
    pillow(inc, run, 0, z);
    box(inc, COAT.frame, 0.5, 0.03, 0.12, run, -0.09, z, { r: 0.004 });
  }
  const pinch = 0.32 * Math.PI;
  const scraper = node(inc, run, 0, 0);
  const blade = v3(Math.cos(-pinch * 0.35) * (R + BELT.thick + 0.012), Math.sin(-pinch * 0.35) * (R + BELT.thick + 0.012), 0);
  if (fine) {
    for (let i = 0; i < 5; i++) box(scraper, PLAIN.poly, 0.026, 0.1, 0.138, blade.x + 0.012, blade.y - 0.03, -0.29 + i * 0.145, { rz: -0.35, r: 0.006 });
    cyl(scraper, COAT.steel, 0.03, 1.24, blade.x + 0.035, blade.y - 0.1, 0, { axis: "z", seg: 14 });
    for (const s of [1, -1]) {
      box(scraper, COAT.steel, 0.05, 0.16, 0.012, blade.x + 0.035, blade.y - 0.08, s * 0.6, { r: 0.004 });
      cyl(scraper, COAT.steel, 0.007, 0.2, blade.x + 0.035, blade.y + 0.04, s * 0.6, { seg: 8 });
      for (let i = 0; i < 6; i++) band(scraper, PLAIN.poly, v3(blade.x + 0.035, blade.y + 0.02 + i * 0.016, s * 0.6), 0.014, 0.007, 0.005, 0, TAU, 10);
    }
  }
  const gears = drive(inc, live, moving, { at: P(run, 0), x: run, side: o.drive, open: !!o.open, light: !!o.light, a });

  /* The small pulleys that press the return belt up are hung from the stringers. */
  const [snub, last] = [pulleys[2]!, pulleys.at(-1)!];
  for (const [p, u] of [[snub, run - 0.62], [last, 0.6]] as const)
    for (const s of [1, -1]) {
      pillow(still, p.x, p.y, s * 0.53, 0.036, 0.06);
      for (const du of [-0.09, 0.09]) strap(inc, COAT.frame, v3(u + du, top - 0.02, s * 0.53), v3(u + du, -R - B - 0.06, s * 0.53), 0.05, 0.01, v3(0, 0, 1));
      box(inc, COAT.frame, 0.26, 0.014, 0.08, u, -R - B - 0.045, s * 0.53, { r: 0 });
    }

  /* Loading: skirts with rubber strips, and a plate that turns the stone up the belt. */
  const skirt = 2.3;
  const tall = o.skirt ?? 0.24;
  for (const s of [1, -1]) {
    const g = node(inc, o.loadAt + skirt / 2 - 0.35, R + 0.2, s * 0.262, { rx: s * 0.12 });
    box(g, COAT.worn, skirt, tall, 0.008, 0, tall / 2 - 0.07, 0, { r: 0 });
    box(g, COAT.rubber, skirt, 0.16, 0.012, 0, -0.06, s * 0.011, { r: 0 });
    member(g, COAT.frame, angle(0.05, 1, 1, 0.006), v3(-skirt / 2, tall - 0.08, s * 0.01), v3(skirt / 2, tall - 0.08, s * 0.01));
    for (const x of [-0.95, 0, 0.95]) {
      strap(inc, COAT.frame, v3(o.loadAt + skirt / 2 - 0.35 + x, top, s * zs), v3(o.loadAt + skirt / 2 - 0.35 + x, R + tall + 0.12, s * 0.3), 0.05, 0.008, v3(1, 0, 0));
      if (fine) for (const dx of [-0.2, 0.12]) bolt(g, v3(x + dx, -0.02, s * 0.017), v3(0, 0, s), 0.012);
    }
  }
  box(inc, COAT.worn, 0.008, tall + 0.06, 0.56, o.loadAt - 0.38, R + 0.1 + (tall + 0.06) / 2, 0, { rz: 0.2, r: 0 });

  /* The weight that keeps the belt tight. */
  if (weightAt) {
    const w = weightAt;
    for (const i of [3, 5]) for (const s of [1, -1]) pillow(still, pulleys[i]!.x, pulleys[i]!.y, s * 0.545);
    const low = P(o.weight!, top - 0.82).y;
    for (const s of [1, -1]) {
      member(still, COAT.frame, channel(0.1, 0.045, -s), v3(w.x - 0.17, 0.9, s * 0.69), v3(w.x - 0.17, low + 0.3, s * 0.69), v3(1, 0, 0));
      member(still, COAT.frame, channel(0.1, 0.045, -s), v3(w.x + 0.17, 0.9, s * 0.69), v3(w.x + 0.17, low + 0.3, s * 0.69), v3(1, 0, 0));
      pillow(still, w.x, w.y, s * 0.56);
      box(still, COAT.dark, 0.24, 0.1, 0.05, w.x, w.y - 0.12, s * 0.62, { r: 0.006 });
      box(still, COAT.dark, 0.08, 0.6, 0.02, w.x, w.y - 0.36, s * 0.62, { r: 0 });
      for (let y = 1.6; y < low; y += 1.5) strap(still, COAT.frame, v3(w.x - 0.2, y, s * 0.7), v3(w.x + 0.2, y, s * 0.7), 0.06, 0.008, v3(0, 0, 1));
    }
    for (const x of [-0.17, 0.17]) member(still, COAT.frame, angle(0.064, 1, 1), v3(w.x + x, 0.95, -0.69), v3(w.x + x, 0.95, 0.69));
    box(still, COAT.dark, 0.5, 0.05, 1.2, w.x, w.y - 0.62, 0, { r: 0.006 });
    // Concrete poured in a steel box, and scrap plate laid on it to trim.
    box(still, COAT.dark, 0.56, 0.62, 1.16, w.x, w.y - 0.95, 0, { r: 0.01 });
    box(still, COAT.concrete, 0.5, 0.05, 1.1, w.x, w.y - 0.625, 0, { r: 0.01 });
    for (let i = 0; i < 3; i++) box(still, COAT.steel, 0.36, 0.025, 0.5 - i * 0.07, w.x + 0.02 * i, w.y - 0.585 + i * 0.026, 0.1 * i - 0.1, { r: 0, ry: 0.08 * i });
  }

  /* The load. */
  const from = o.loadAt;
  const long = carry - from;
  const rows = o.light ? 22 : Math.round(long / 0.16);
  const cols = o.light ? 4 : 10;
  const massGeo = new THREE.BufferGeometry();
  const mp = new Float32Array((rows + 1) * (cols + 1) * 3);
  const [mu, mc] = [new Float32Array((rows + 1) * (cols + 1) * 2), new Float32Array(mp.length)];
  const mi: number[] = [];
  const size = tile(o.kind);
  const colour = tint(o.kind, o.seed, 1, 2, 0.35, new THREE.Color());
  for (let i = 0; i <= rows; i++)
    for (let j = 0; j <= cols; j++) {
      const k = i * (cols + 1) + j;
      mu.set([((j / cols) * 0.56) / size, (from + (long * i) / rows) / size], k * 2);
      mc.set([colour.r, colour.g, colour.b], k * 3);
      if (i < rows && j < cols) mi.push(k, k + 1, k + cols + 1, k + 1, k + cols + 2, k + cols + 1);
    }
  massGeo.setAttribute("position", new THREE.BufferAttribute(mp, 3));
  massGeo.setAttribute("uv", new THREE.BufferAttribute(mu, 2));
  massGeo.setAttribute("color", new THREE.BufferAttribute(mc, 3));
  massGeo.setIndex(mi);
  const massMat = massMaterial(`belt-${o.seed}`);
  const mass = new THREE.Mesh(massGeo, massMat);
  mass.frustumCulled = false;
  mass.castShadow = mass.receiveShadow = true;
  mass.name = "load";
  live.add(mass);
  // Lumps that belong to the belt, not to the place it passes.
  const lumps = new Noise3(o.seed);
  const LUMP = 256;
  const bump = Float32Array.from({ length: LUMP * (cols + 1) }, (_, k) => {
    const [i, j] = [Math.floor(k / (cols + 1)), k % (cols + 1)];
    const t = (i / LUMP) * TAU;
    return lumps.fbm(Math.cos(t) * 9, Math.sin(t) * 9, j * 0.55, 3) * 0.045;
  });

  /* The stone in the air: a solid stream with loose stones round it. */
  const around = fine ? 12 : 6;
  const steps = fine ? 14 : 7;
  const airGeo = new THREE.BufferGeometry();
  const ap = new Float32Array((steps + 1) * (around + 1) * 3);
  const au = new Float32Array((steps + 1) * (around + 1) * 2);
  const ac = new Float32Array(ap.length);
  const ai: number[] = [];
  for (let i = 0; i <= steps; i++)
    for (let j = 0; j <= around; j++) {
      const k = i * (around + 1) + j;
      ac.set([colour.r, colour.g, colour.b], k * 3);
      if (i < steps && j < around) ai.push(k, k + 1, k + around + 1, k + 1, k + around + 2, k + around + 1);
    }
  airGeo.setAttribute("position", new THREE.BufferAttribute(ap, 3));
  airGeo.setAttribute("uv", new THREE.BufferAttribute(au, 2));
  airGeo.setAttribute("color", new THREE.BufferAttribute(ac, 3));
  airGeo.setIndex(ai);
  airGeo.setAttribute("fray", new THREE.BufferAttribute(Float32Array.from({ length: ap.length / 3 }, (_, i) => 0.5 * smoothstep(0, 0.8, Math.floor(i / (around + 1)) / steps)), 1));
  const air = new THREE.Mesh(airGeo, massMaterial(undefined, true));
  air.frustumCulled = false;
  air.castShadow = true;
  air.name = "stream";
  live.add(air);

  const rand = rng(o.seed * 31);
  const many = o.light ? 8 : Math.round(long * 18) + 50;
  const loop = long;
  const bits = Array.from({ length: many }, (_, i) => ({ s: ((i + rand()) / many) * loop, q: rand() * 2 - 1, up: rand(), size: AGGREGATE[o.kind].size * (0.85 + rand() * 0.65) + 0.003, a: rand() * TAU, b: rand() * TAU, gone: rand() }));
  // More of them fly than ride, because in the air each one is seen.
  const flying = o.light ? 8 : 190;
  const sparks = Array.from({ length: flying }, (_, i) => ({ s: (i + rand()) / flying, q: rand() * 2 - 1, n: rand() * 1.15 - 0.05, size: AGGREGATE[o.kind].size * (0.8 + rand()) + 0.003, a: rand() * TAU, b: rand() * TAU, w: 4 + rand() * 14, v: 0.97 + 0.06 * rand() }));
  const stones = new THREE.InstancedMesh(chip(7), stoneMaterial(), many + flying);
  for (let i = 0; i < many + flying; i++) stones.setColorAt(i, stoneShade(o.kind, rand));
  stones.frustumCulled = false;
  stones.castShadow = !o.light;
  stones.receiveShadow = true;
  stones.name = "stones";
  live.add(stones);

  const p0: Spot = { x: 0, y: 0, tx: 0, ty: 0, s: 0, trough: 0 };
  const [m4, q4, e3, pv, sv] = [new THREE.Matrix4(), new THREE.Quaternion(), new THREE.Euler(), v3(), v3()];
  const wingFull = W / 2 - flat - BELT.edge;
  /** The load's section at a spot: half its width, the height of its edges and the rise of its crown. */
  /** `held` is for where the skirts keep it narrower and deeper. */
  const section = (f: number, k: number, held = 0) => {
    const q = Math.sqrt(f) * (flat + wingFull);
    const [z, h] = across(q, k);
    if (held > 0 && z > 0.246) {
      const m = z + (0.246 - z) * held;
      const [, low] = across(flat + (m - flat) / Math.cos(BELT.trough * k), k);
      return { z: m, h: low + BELT.thick + 0.03 * held, rise: m * Math.tan(BELT.surcharge / 2) * 1.6 + 0.02 };
    }
    return { z, h: h + BELT.thick, rise: z * Math.tan(BELT.surcharge / 2) * (1 + (1 - k) * 0.9) + (1 - k) * 0.05 * Math.sqrt(f) };
  };
  const end = spot(carry - 1e-4, { ...p0 });
  const leave = { x: end.x, y: end.y };

  const set = (pose: BeltPose) => {
    const { travel, speed } = pose;
    const load = (s: number) => {
      if (typeof pose.load === "number") return pose.load;
      const t = Math.min(1, Math.max(0, (s - from) / long)) * (pose.load.length - 1);
      const i = Math.min(pose.load.length - 2, Math.floor(t));
      return pose.load.length < 2 ? (pose.load[0] ?? 0) : pose.load[i]! + (pose.load[i + 1]! - pose.load[i]!) * (t - i);
    };
    cover.offset.y = -((travel / length) * tiles) % 1;
    for (let i = 0; i < 3; i++) {
      spot(travel + (i - 1) * 0.03, p0);
      lanes.forEach((q, j) => {
        place(p0, q, BELT.thick + 0.003, at);
        splicePos.set(at, (i * m + j) * 3);
      });
    }
    if (fine) {
      spliceGeo.getAttribute("position").needsUpdate = true;
      spliceGeo.computeVertexNormals();
    }
    rollAt.forEach((base, i) => rolls.setMatrixAt(i, m4.makeRotationX((spin[i]! * travel) / r).premultiply(base)));
    rolls.instanceMatrix.needsUpdate = true;
    wheels.forEach((w, i) => (w.rotation.z = (pulleys[i]!.s * travel) / pulleys[i]!.r));
    gears(-travel / R);

    /* On the belt. */
    let any = false;
    for (let i = 0; i <= rows; i++) {
      const s = from + (long * i) / rows;
      // Where it lands it starts from nothing, and the skirts let go of it further on.
      const f = load(s) * smoothstep(0, 0.22, s - from);
      any ||= f > 0.01;
      spot(Math.min(s, carry - 1e-4), p0);
      const c = section(Math.max(f, 0), p0.trough, smoothstep(2.15, 1.75, s - from));
      const row = (((s - travel) / (0.16 * LUMP)) % 1 + 1) % 1 * LUMP;
      const [r0, rt] = [Math.floor(row), row % 1];
      for (let j = 0; j <= cols; j++) {
        const u = (j / cols) * 2 - 1;
        const lump = (bump[(r0 % LUMP) * (cols + 1) + j]! * (1 - rt) + bump[((r0 + 1) % LUMP) * (cols + 1) + j]! * rt) * (1 - u * u) * Math.sqrt(f);
        // With nothing on it the surface hides under the belt.
        const h = f > 0.01 ? c.h + c.rise * (1 - u * u) + lump : -0.004;
        mp.set([p0.x - p0.ty * h, p0.y + p0.tx * h, u * (c.z - 0.002)], (i * (cols + 1) + j) * 3);
      }
    }
    mass.visible = any;
    if (any) {
      massGeo.getAttribute("position").needsUpdate = true;
      massGeo.computeVertexNormals();
      for (const t of [massMat.map!, massMat.normalMap!]) t.offset.y = -((travel / size) % 1);
    }

    /* In the air. */
    const head = load(carry);
    const flight = airborne(speed, a, o.drop);
    air.visible = head > 0.02 && speed > 0.05;
    if (air.visible) {
      const c = section(head, 0);
      const thick0 = c.rise * 1.15 + 0.012;
      // Whole tiles round the stream. Down it they are packed closer than on the belt, because they draw apart in the air.
      const tiles = Math.max(1, Math.round((4 * c.z + 2 * thick0) / size));
      const [pack, ran] = [1.7, ((1.7 * travel) / size) % 1];
      for (let i = 0; i <= steps; i++) {
        const t = (flight * i) / steps;
        const [x, y] = thrown(speed, a, t);
        const [vx, vy] = [speed * ca, speed * sa - G * t];
        const vv = Math.hypot(vx, vy);
        // The same stone passes every point, so the stream thins as it gathers speed.
        const thick = (thick0 * speed) / vv;
        const z = c.z * (1 + 0.16 * (i / steps));
        for (let j = 0; j <= around; j++) {
          const th = (j / around) * TAU;
          const wob = 1 + 0.1 * lumps.noise(j * 0.9, (travel - speed * t) * 6, 7);
          const n0 = (Math.sin(th) * 0.5 * wob + 0.5) * thick + BELT.thick;
          const k = i * (around + 1) + j;
          ap.set([leave.x + x - (vy / vv) * n0, leave.y + y + (vx / vv) * n0, Math.cos(th) * z * wob], k * 3);
          au.set([(j / around) * tiles, (pack * speed * t) / size - ran], k * 2);
        }
      }
      airGeo.getAttribute("position").needsUpdate = true;
      airGeo.getAttribute("uv").needsUpdate = true;
      airGeo.computeVertexNormals();
    }

    bits.forEach((b, i) => {
      const s = (((b.s + travel) % loop) + loop) % loop;
      let shown = 0;
      if (s <= long) {
        const f = load(from + s);
        if (f > 0.02 + b.gone * 0.12) {
          spot(from + s, p0);
          const c = section(f, p0.trough, smoothstep(2.15, 1.75, s));
          const h = c.h + c.rise * (1 - b.q * b.q) + 0.002 + 0.006 * b.up;
          pv.set(p0.x - p0.ty * h, p0.y + p0.tx * h, b.q * c.z * 0.97);
          e3.set(b.a, b.b, 0);
          shown = 1;
        }
      }
      stones.setMatrixAt(i, m4.compose(pv, q4.setFromEuler(e3), sv.setScalar(shown * b.size)));
    });
    sparks.forEach((b, i) => {
      const t = ((((b.s + travel / (speed * flight)) % 1) + 1) % 1) * flight;
      if (air.visible) {
        const [x, y] = thrown(speed * b.v, a, t);
        const [vx, vy] = [speed * ca, speed * sa - G * t];
        const vv = Math.hypot(vx, vy);
        const c = section(head, 0);
        const off = b.n * (c.rise * 1.15 + 0.012) * (speed / vv) * (1 + 0.5 * (t / flight)) + BELT.thick;
        pv.set(leave.x + x - (vy / vv) * off, leave.y + y + (vx / vv) * off, b.q * c.z * (1.02 + 0.22 * (t / flight)));
        e3.set(b.a + b.w * t, b.b, b.w * t * 0.7);
      }
      stones.setMatrixAt(many + i, m4.compose(pv, q4.setFromEuler(e3), sv.setScalar(air.visible ? b.size : 0)));
    });
    stones.instanceMatrix.needsUpdate = true;
  };
  return { set, P, slope: a, run, length, carry, long, leave: v3(leave.x, leave.y, 0), keep: [belt, splice, mass, air, stones] as THREE.Object3D[], weightAt };
}
const COAT_SPLICE = new THREE.MeshStandardMaterial({ color: "#a9adae", metalness: 0.8, roughness: 0.4, side: THREE.DoubleSide });
const LIGHT_ROLL = new THREE.MeshStandardMaterial({ color: "#8a8881", roughness: 0.6, metalness: 0.3 });

/** A guard of expanded metal in an angle frame, over the rectangle from `a` to `b` in a plane of constant z. */
export function guard(g: THREE.Object3D, a: V3, b: V3, pitch = 0.05) {
  const [w, h] = [b.x - a.x, b.y - a.y];
  const [cx, cy, z] = [(a.x + b.x) / 2, (a.y + b.y) / 2, a.z];
  for (const s of [-1, 1]) {
    box(g, COAT.safety, w, 0.035, 0.03, cx, cy + (s * h) / 2, z, { r: 0 });
    box(g, COAT.safety, 0.035, h, 0.03, cx + (s * w) / 2, cy, z, { r: 0 });
  }
  // Diamonds: two sets of slanting strands.
  const pos: number[] = [];
  const line = (x0: number, y0: number, x1: number, y1: number) => {
    const l = Math.hypot(x1 - x0, y1 - y0);
    const [nx, ny] = [(-(y1 - y0) / l) * 0.0032, ((x1 - x0) / l) * 0.0032];
    const c = [[x0 - nx, y0 - ny], [x1 - nx, y1 - ny], [x1 + nx, y1 + ny], [x0 + nx, y0 + ny]];
    for (const s of [0, 1]) for (const e of s ? [0, 2, 1, 0, 3, 2] : [0, 1, 2, 0, 2, 3]) pos.push(c[e]![0]!, c[e]![1]!, z);
  };
  const [x0, x1, y0, y1] = [a.x, b.x, a.y, b.y];
  for (const s of [1, -1])
    for (let c = -h; c < w + (s > 0 ? 0 : h); c += pitch) {
      // y = y0 + s (x - x0 - c), clipped to the frame.
      let [p, q] = s > 0 ? [x0 + c, x0 + c + h] : [x0 + c, x0 + c + h];
      const Y = (x: number) => (s > 0 ? y0 + (x - x0 - c) : y1 - (x - x0 - c));
      p = Math.max(p, x0);
      q = Math.min(q, x1);
      if (q - p > 0.01) line(p, Y(p), q, Y(q));
    }
  const geo = new THREE.BufferGeometry();
  geo.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  geo.computeVertexNormals();
  g.add(new THREE.Mesh(geo, COAT.safety));
}

/**
 * A shaft-mounted reducer on the head shaft with its motor above, joined by V-belts under a guard. With its cover off it
 * shows both gear pairs. Returns what turns them with the pulley.
 */
function drive(inc: THREE.Object3D, live: THREE.Object3D, moving: THREE.Object3D[], o: { at: V3; x: number; side: 1 | -1; open: boolean; light: boolean; a: number }) {
  const s = o.side;
  const z0 = 0.66;
  // Seen from outside: the output on the head shaft, the middle shaft below and behind it, the input beyond that.
  const mid: [number, number] = [-C2 * Math.cos(0.35), -C2 * Math.sin(0.35)];
  const inn: [number, number] = [mid[0] - C1 * Math.cos(-0.5), mid[1] - C1 * Math.sin(-0.5)];
  const g = node(inc, o.x, 0, s * z0);
  const shell = (z: number, t: number, grow: number, mat: THREE.Material) => {
    // The case follows its gears: the hull of three circles.
    const hull = hullOf([[0, 0, radii(PAIRS[1]![1]).tip + 0.024 + grow], [mid[0], mid[1], radii(PAIRS[0]![1]).tip + 0.03 + grow], [inn[0], inn[1], 0.055 + grow]]);
    const shape = new THREE.Shape(hull.map(([x, y]) => new THREE.Vector2(x, y)));
    if (o.open && z >= 0.05) {
      const hole = hullOf([[0, 0, radii(PAIRS[1]![1]).tip + 0.012], [mid[0], mid[1], radii(PAIRS[0]![1]).tip + 0.014], [inn[0], inn[1], 0.04]]);
      shape.holes.push(new THREE.Path(hole.reverse().map(([x, y]) => new THREE.Vector2(x, y))));
    }
    const e = new THREE.ExtrudeGeometry(shape, { depth: t - 0.012, bevelEnabled: true, bevelThickness: 0.006, bevelSize: 0.006, bevelSegments: 1 });
    const m = new THREE.Mesh(e, mat);
    m.position.z = s > 0 ? z + 0.006 : -(z + t - 0.006);
    g.add(m);
    return hull;
  };
  const cast = COAT.motor;
  if (o.light) {
    box(g, cast, 0.55, 0.34, 0.2, -0.15, -0.03, s * 0.1);
    box(g, COAT.safety, 0.5, 0.75, 0.09, inn[0] + 0.08, 0.2, s * 0.29);
    cyl(g, cast, 0.12, 0.38, inn[0] + 0.12, 0.42, -s * 0.05, { axis: "z", seg: 10 });
    return () => {};
  }
  shell(0, o.open ? 0.02 : 0.1, 0, cast);
  const rim = shell(o.open ? 0.02 : 0.1, 0.03, 0.018, cast);
  if (!o.open) shell(0.13, 0.07, 0, cast);
  else shell(0.05, 0.12, 0, cast);
  for (let i = 0; i < rim.length; i += Math.round(rim.length / 14)) {
    const [x, y] = rim[i]!;
    const l = Math.hypot(x + 0.15, y);
    bolt(g, v3(x - ((x + 0.15) / l) * 0.012, y - (y / l) * 0.012, s * (o.open ? 0.05 : 0.13)), v3(0, 0, s), 0.009);
  }
  if (!o.open)
    for (const [x, y, r] of [[0, 0, 0.075], [mid[0], mid[1], 0.05]] as const) {
      turn(g, cast, [[r, 0], [r, 0.014], [r - 0.01, 0.02], [0.04, 0.02]], x, y, s * 0.2, { axis: "z", seg: 24, ry: s < 0 ? Math.PI : 0 });
      boltRing(g, v3(x, y, s * 0.214), v3(0, 0, s), r - 0.014, 6, 0.007);
    }
  // The torque arm that keeps the case from turning with the shaft.
  bar(g, COAT.steel, v3(mid[0] - 0.02, mid[1] - 0.16, s * 0.08), v3(mid[0] - 0.1, -0.52, s * 0.02), 0.013, 10);
  box(g, COAT.frame, 0.12, 0.012, 0.36, mid[0] - 0.1, -0.52, -s * 0.06, { r: 0 });
  strap(g, COAT.frame, v3(mid[0] - 0.1, -0.52, -s * 0.16), v3(mid[0] - 0.1, -0.05, -s * 0.16), 0.09, 0.01, v3(0, 0, 1));
  // Motor over the reducer, on a hinged plate that sets the belts' tension.
  const my = 0.46;
  const mx = inn[0] + 0.05;
  motor(g, mx, my, s * 0.2, { ry: s > 0 ? 0 : Math.PI, r: 0.11, len: 0.36 });
  box(g, COAT.frame, 0.36, 0.018, 0.4, mx, my - 0.137, s * 0.02, { r: 0.004 });
  for (const x of [-0.15, 0.15]) cyl(g, COAT.steel, 0.012, my - 0.27, mx + x, (my - 0.137 + 0.13) / 2 + 0.03, s * 0.08, { seg: 8 });
  // Guard: the hull of the two sheaves, vented.
  const cover = hullOf([[inn[0], inn[1], 0.12], [mx, my, 0.105]]);
  const face = new THREE.ExtrudeGeometry(new THREE.Shape(cover.map(([x, y]) => new THREE.Vector2(x, y))), { depth: 0.086, bevelEnabled: true, bevelThickness: 0.006, bevelSize: 0.006, bevelSegments: 1 });
  const gm = new THREE.Mesh(face, COAT.safety);
  gm.position.z = s > 0 ? 0.24 : -0.332;
  if (!o.open) {
    g.add(gm);
    for (const e of [0.25, 0.4, 0.55, 0.7]) box(g, PLAIN.ink, 0.13, 0.012, 0.004, inn[0] + (mx - inn[0]) * e, inn[1] + (my - inn[1]) * e, s * 0.334, { r: 0 });
  }

  // What turns: the input with its sheave, the middle shaft, and the big gear on the head shaft.
  const at = (x: number, y: number, z: number) => o.at.clone().add(v3(x * Math.cos(o.a) - y * Math.sin(o.a), x * Math.sin(o.a) + y * Math.cos(o.a), z));
  const shafts = [at(inn[0], inn[1], s * z0), at(mid[0], mid[1], s * z0), at(0, 0, s * z0), at(mx, my, s * z0)].map((p) => {
    const n = node(live, p.x, p.y, p.z);
    moving.push(n);
    return n;
  }) as [THREE.Group, THREE.Group, THREE.Group, THREE.Group];
  const sheave = (n: THREE.Object3D, r: number) => {
    turn(n, COAT.steel, [[0.02, 0.255], [r, 0.255], [r - 0.012, 0.262], [r - 0.012, 0.268], [r, 0.275], [r - 0.012, 0.282], [r - 0.012, 0.288], [r, 0.295], [0.02, 0.295]].map(([q, z]): [number, number] => [q!, s > 0 ? z! : z!]), 0, 0, 0, { axis: "z", seg: 26, ry: s < 0 ? Math.PI : 0 });
    for (let i = 0; i < 4; i++) cyl(n, PLAIN.ink, 0.011, 0.004, Math.cos((i * TAU) / 4) * r * 0.55, Math.sin((i * TAU) / 4) * r * 0.55, s * 0.297, { axis: "z", seg: 10 });
  };
  cyl(shafts[0], COAT.steel, 0.014, 0.3, 0, 0, s * 0.15, { axis: "z", seg: 14 });
  cyl(shafts[1], COAT.steel, 0.019, 0.17, 0, 0, s * 0.09, { axis: "z", seg: 14 });
  sheave(shafts[0], 0.09);
  sheave(shafts[3], 0.0785);
  if (o.open) {
    const gear = (n: THREE.Object3D, spec: GearSpec, face: number, z: number, bore: number, holes?: { n: number; r: number; on: number }) => {
      const m = new THREE.Mesh(spur(spec, face, { bore, holes }), BRIGHT);
      m.position.z = s * z;
      n.add(m);
    };
    gear(shafts[0], PAIRS[0]![0], REDUCER.face1 + 0.004, 0.05, 0.013);
    gear(shafts[1], PAIRS[0]![1], REDUCER.face1, 0.05, 0.02, { n: 5, r: 0.018, on: 0.058 });
    gear(shafts[1], PAIRS[1]![0], REDUCER.face2 + 0.004, 0.115, 0.019);
    gear(shafts[2], PAIRS[1]![1], REDUCER.face2, 0.115, 0.036, { n: 6, r: 0.026, on: 0.095 });
    // Two V-belts, drawn as the line they run.
    for (const dz of [0.265, 0.285]) {
      const hull = hullOf([[inn[0], inn[1], 0.088], [mx, my, 0.0765]]).map(([x, y]) => v3(x, y, s * dz));
      for (let i = 0; i < hull.length; i++) beam(g, PLAIN.hose, hull[i]!, hull[(i + 1) % hull.length]!, 0.011, 0.011);
    }
  }
  const [mu, nu] = [Math.atan2(mid[1], mid[0]) + o.a, Math.atan2(inn[1] - mid[1], inn[0] - mid[0]) + o.a];
  return (head: number) => {
    // From the head shaft back: each gear is put tooth to gap with the one that it drives.
    shafts[2].rotation.z = head;
    const middle = planetPhase(76, 21, mu, head);
    shafts[1].rotation.z = middle;
    const input = planetPhase(79, 19, nu, middle);
    shafts[0].rotation.z = input;
    shafts[3].rotation.z = (input * 0.09) / 0.0785;
  };
}
const BRIGHT = new THREE.MeshStandardMaterial({ color: "#c3c7ca", metalness: 0.95, roughness: 0.26 });
/** The outline of a string drawn tight round circles, counter-clockwise. */
function hullOf(circles: [x: number, y: number, r: number][]): [number, number][] {
  const all = circles.flatMap(([x, y, r]) => Array.from({ length: 28 }, (_, i): [number, number] => [x + r * Math.cos((i / 28) * TAU), y + r * Math.sin((i / 28) * TAU)])).sort((p, q) => p[0] - q[0] || p[1] - q[1]);
  const side = (points: [number, number][]) => {
    const h: [number, number][] = [];
    for (const p of points) {
      while (h.length > 1) {
        const [u, v] = [h.at(-2)!, h.at(-1)!];
        if ((v[0] - u[0]) * (p[1] - u[1]) - (v[1] - u[1]) * (p[0] - u[0]) > 0) break;
        h.pop();
      }
      h.push(p);
    }
    return h.slice(0, -1);
  };
  return [...side(all), ...side([...all].reverse())];
}

/** A trestle under a conveyor: two raked legs on pads, tied and cross-braced. `y` is the height it carries. */
export function trestle(g: THREE.Object3D, x: number, y: number, half: number, spread: number, light = false) {
  const leg = tubing(0.127);
  const feet = half + spread;
  const at = (t: number, s: number) => v3(x, y * t + 0.17 * (1 - t), s * (feet + (half - feet) * t));
  for (const s of [1, -1]) {
    member(g, COAT.frame, leg, at(0, s), at(1, s), v3(1, 0, 0));
    box(g, COAT.concrete, 0.6, 0.18, 0.6, x, 0.07, s * feet, { r: 0.03 });
    if (!light) {
      box(g, COAT.frame, 0.28, 0.02, 0.28, x, 0.17, s * feet, { r: 0 });
      for (const dx of [-0.1, 0.1]) for (const dz of [-0.1, 0.1]) bolt(g, v3(x + dx, 0.18, s * feet + dz), v3(0, 1, 0), 0.016);
    }
  }
  member(g, COAT.frame, tubing(0.13, 0.1), v3(x, y - 0.05, -half - 0.15), v3(x, y - 0.05, half + 0.15));
  const bays = Math.max(1, Math.round(y / 2.8));
  for (let i = 0; i < bays; i++) {
    const [t0, t1] = [0.06 + (0.9 * i) / bays, 0.06 + (0.9 * (i + 1)) / bays];
    member(g, COAT.frame, angle(0.064, 1, 1, 0.006), at(t0, 1), at(t0, -1), v3(0, 1, 0), false);
    member(g, COAT.frame, angle(0.064, 1, 1, 0.006), at(t0, 1), at(t1, -1), v3(1, 0, 0), false);
    member(g, COAT.frame, angle(0.064, 1, 1, 0.006), at(t0, -1), at(t1, 1), v3(1, 0, 0), false);
    if (!light)
      for (const s of [1, -1]) {
        const p = at(t0, s);
        gusset(g, COAT.frame, p, v3(0, 0, -s), v3(0, 1, 0), 0.26, 0.01, 1);
      }
  }
}
