/**
 * What the batch plant and its yard are made of: rolled steel sections, bolts, grating, caged ladders, stencilled words,
 * paint that rusts at its chips and carries runs of cement, stains laid on plate, and a rig that draws every moving part
 * of one material together.
 *
 * Metres. y is up.
 */
import * as THREE from "three";
import { baking, discard, grime, ladder, node, noiseTexture, rng, smoothstep, v3, type Grime, type V3, type Wear } from "./kit";
import { LEAST, bar, box, isCoarse, isPlain, plainPaint, plateFlat, rail, tones } from "./plant-draw";
import { atOnce } from "./slowly";
import { still } from "./still";

export const TAU = Math.PI * 2;
export const DEG = Math.PI / 180;
export const G = 9.81;
const UP = v3(0, 1, 0);

/* ---------- Paint and metal ---------- */

/** Concrete hosed off the slab dries on whatever stands near it; cement settles on whatever faces up. */
export const FILM = { mud: "#a19d93", dust: "#c9c5ba" } as const;

/** Adds rust that starts at chips in the paint and runs down from them, and pale runs of wetted cement. */
export function weathered<M extends THREE.MeshStandardMaterial>(mat: M, o: Grime & { rust?: number; runs?: number; run?: string } = {}): M {
  grime(mat, { ...FILM, ...o });
  const dirt = mat.onBeforeCompile;
  const gAge = { value: new THREE.Vector2(o.rust ?? 0.5, o.runs ?? 0.5) };
  const gRunC = { value: new THREE.Color(o.run ?? "#c5c1b6") };
  mat.onBeforeCompile = (shader, renderer) => {
    dirt.call(mat, shader, renderer);
    shader.uniforms.gAge = gAge;
    shader.uniforms.gRunC = gRunC;
    shader.fragmentShader = shader.fragmentShader
      .replace("uniform vec4 gAmt;", "uniform vec4 gAmt;\nuniform vec2 gAge;\nuniform vec3 gRunC;")
      .replace(
        "float gDirt = max(gMud, gDust);",
        `float gTurn = smoothstep(0.3, 0.7, gN.x * gN.x / (gN.x * gN.x + gN.z * gN.z + 1e-4));
float gRust = 0.0;
for (int i = 0; i < 5; i++) {
  float d = float(i * i) * 0.021;
  vec2 at = vec2(0.3, (vGPos.y + d) * 1.7);
  vec4 c = mix(texture2D(gNoise, at + vec2(vGPos.x * 1.75, 0.0)), texture2D(gNoise, at + vec2(vGPos.z * 1.75, 0.0)), gTurn);
  float chip = smoothstep(0.745, 0.79, c.r * 0.55 + c.b * 0.45 + (gA.g - 0.5) * 0.35);
  gRust = max(gRust, chip * (i == 0 ? 1.0 : 0.62 - d * 1.5) * (i == 0 ? 1.0 : gVert));
}
gRust *= gAge.x;
float gRun = smoothstep(0.52, 0.8, mix(texture2D(gNoise, vec2(vGPos.x, vGPos.y * 0.05)).g, texture2D(gNoise, vec2(vGPos.z, vGPos.y * 0.05)).g, gTurn) + (gB.g - 0.5) * 0.25) * gVert * gAge.y;
diffuseColor.rgb = mix(diffuseColor.rgb, gRunC, gRun * 0.42);
diffuseColor.rgb = mix(diffuseColor.rgb, mix(vec3(0.2, 0.075, 0.03), vec3(0.42, 0.17, 0.06), gB.b), clamp(gRust, 0.0, 0.92));
float gDirt = max(max(gMud, gDust), max(gRust, gRun * 0.5));`,
      );
  };
  mat.customProgramCacheKey = () => "plant-weathered-3";
  return mat;
}
const enamel = (color: string, rough: number, coat: number, o: Parameters<typeof weathered>[1] = {}) =>
  weathered(new THREE.MeshPhysicalMaterial({ color, roughness: rough, metalness: 0, clearcoat: coat, clearcoatRoughness: 0.35 }), o);
const metal = (color: string, metalness: number, roughness: number, o: Parameters<typeof weathered>[1] = {}) =>
  weathered(new THREE.MeshStandardMaterial({ color, metalness, roughness }), o);

export const COAT = {
  /** Silos, bins and scales. */
  vessel: enamel("#d2cfc4", 0.5, 0.22, { rust: 0.62, runs: 1.25, run: "#6f6b60", scale: 0.13 }),
  /** Columns, trusses and stringers. */
  frame: enamel("#35566c", 0.52, 0.25, { rust: 0.85, runs: 0.55 }),
  /** Rails, ladders and guards. */
  safety: enamel("#e0a315", 0.5, 0.3, { rust: 0.7, runs: 0.3 }),
  galv: metal("#a5a9a9", 0.65, 0.48, { rust: 0.12, runs: 0.4 }),
  /** Plate that stone slides on: bright where it is rubbed. */
  worn: metal("#a3a29d", 0.88, 0.34, { rust: 0.55, runs: 0.2, dustAmount: 0.5 }),
  steel: metal("#8b8e90", 0.85, 0.42, { rust: 0.7, runs: 0.2, dustAmount: 0.7 }),
  dark: enamel("#2a2c2e", 0.6, 0.12, { rust: 0.3, runs: 0.4 }),
  motor: enamel("#3f6b88", 0.5, 0.3, { rust: 0.3, runs: 0.4 }),
  concrete: grime(new THREE.MeshStandardMaterial({ color: "#a8a59d", roughness: 0.94 }), { ...FILM, mud: "#7d776c", scale: 0.21, mudAmount: 0.9, variation: 1 }),
  rubber: grime(new THREE.MeshStandardMaterial({ color: "#1c1c1c", roughness: 0.86, side: THREE.DoubleSide }), { ...FILM, dustAmount: 0.8, mudAmount: 0.35, scale: 0.5 }),
  sheet: grime(new THREE.MeshStandardMaterial({ color: "#b9bdbc", roughness: 0.45, metalness: 0.55 }), { ...FILM }),
};
export const PLAIN = {
  hose: new THREE.MeshStandardMaterial({ color: "#161616", roughness: 0.6 }),
  brass: new THREE.MeshStandardMaterial({ color: "#c79a4d", metalness: 0.95, roughness: 0.32 }),
  chrome: new THREE.MeshStandardMaterial({ color: "#e2e5e7", metalness: 1, roughness: 0.12 }),
  alu: new THREE.MeshStandardMaterial({ color: "#c6cacc", metalness: 0.9, roughness: 0.36 }),
  red: new THREE.MeshPhysicalMaterial({ color: "#b3231b", roughness: 0.45, clearcoat: 0.4 }),
  poly: new THREE.MeshStandardMaterial({ color: "#d0561d", roughness: 0.6 }),
  ink: new THREE.MeshStandardMaterial({ color: "#1b1d1f", roughness: 0.75 }),
  white: new THREE.MeshStandardMaterial({ color: "#eceae3", roughness: 0.6 }),
  glass: new THREE.MeshPhysicalMaterial({ color: "#16242a", metalness: 0.1, roughness: 0.04, transparent: true, opacity: 0.42, envMapIntensity: 2.6, side: THREE.DoubleSide, depthWrite: false }),
};

/* ---------- Sections ---------- */

type Line = [x: number, y: number][];
const caps = new Map<Line, number[][]>();
/** Rolled outlines, counter-clockwise, y towards the member's `up`. */
const cache = new Map<string, Line>();
const keep = (key: string, make: () => Line) => cache.get(key) ?? (cache.set(key, make()), cache.get(key)!);
/** A wide-flange beam: depth and flange width. */
export const wide = (d: number, b: number, tw = Math.max(0.007, d * 0.035), tf = Math.max(0.01, d * 0.05)): Line =>
  keep(`w${d}:${b}:${tw}`, () => [[-b / 2, -d / 2], [b / 2, -d / 2], [b / 2, -d / 2 + tf], [tw / 2, -d / 2 + tf], [tw / 2, d / 2 - tf], [b / 2, d / 2 - tf], [b / 2, d / 2], [-b / 2, d / 2], [-b / 2, d / 2 - tf], [-tw / 2, d / 2 - tf], [-tw / 2, -d / 2 + tf], [-b / 2, -d / 2 + tf]]);
/** A channel with its back at x = 0 and its flanges towards `s` x. */
export const channel = (d: number, b: number, s = 1, t = 0.008): Line =>
  keep(`c${d}:${b}:${s}`, () => {
    const c: Line = [[0, -d / 2], [b, -d / 2], [b, -d / 2 + t], [t, -d / 2 + t], [t, d / 2 - t], [b, d / 2 - t], [b, d / 2], [0, d / 2]];
    return s > 0 ? c : c.map(([x, y]): [number, number] => [-x, y]).reverse();
  });
/** An angle with its heel at the origin, its legs towards `sx` x and `sy` y. */
export const angle = (a: number, sx = 1, sy = 1, t = 0.008): Line =>
  keep(`l${a}:${sx}:${sy}`, () => {
    const l: Line = [[0, 0], [a, 0], [a, t], [t, t], [t, a], [0, a]];
    const m = l.map(([x, y]): [number, number] => [x * sx, y * sy]);
    return sx * sy > 0 ? m : m.reverse();
  });
export const tubing = (b: number, h = b): Line => keep(`h${b}:${h}`, () => [[-b / 2, -h / 2], [b / 2, -h / 2], [b / 2, h / 2], [-b / 2, h / 2]]);
const flat = (b: number, t: number) => tubing(b, t);

/** The rectangle round a section, which is all of it that shows from a distance. */
const bounds = (l: Line): Line => {
  const [x, y] = [l.map((p) => p[0]), l.map((p) => p[1])];
  const [x0, x1, y0, y1] = [Math.min(...x), Math.max(...x), Math.min(...y), Math.max(...y)];
  return keep(`b${x0}:${x1}:${y0}:${y1}`, () => [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]);
};
const [ax, ay, az] = [v3(), v3(), v3()];
/** A straight member of the given outline from `a` to `b`. `up` is where the outline's y points. */
export function member(parent: THREE.Object3D, mat: THREE.Material, line: Line, a: V3, b: V3, up: V3 = UP, closed = true) {
  if (isCoarse()) {
    if (a.distanceTo(b) < LEAST) return;
    line = bounds(line);
    closed = false;
  }
  az.subVectors(b, a);
  const len = az.length();
  az.normalize();
  if (Math.abs(az.dot(up)) > 0.995) ax.set(1, 0, 0);
  else ax.crossVectors(up, az).normalize();
  ay.crossVectors(az, ax);
  const pos: number[] = [];
  const nrm: number[] = [];
  const n = line.length;
  for (let i = 0; i < n; i++) {
    const [p, q] = [line[i]!, line[(i + 1) % n]!];
    const l = Math.hypot(q[0] - p[0], q[1] - p[1]);
    const [nx, ny] = [(q[1] - p[1]) / l, (p[0] - q[0]) / l];
    pos.push(p[0], p[1], 0, q[0], q[1], 0, q[0], q[1], len, p[0], p[1], 0, q[0], q[1], len, p[0], p[1], len);
    for (let k = 0; k < 6; k++) nrm.push(nx, ny, 0);
  }
  if (closed) {
    let tris = caps.get(line);
    if (!tris) caps.set(line, (tris = THREE.ShapeUtils.triangulateShape(line.map(([x, y]) => new THREE.Vector2(x, y)), [])));
    for (const [i, j, k] of tris as [number, number, number][])
      for (const [z, ids] of [[0, [i, k, j]], [len, [i, j, k]]] as const)
        for (const e of ids) {
          pos.push(line[e]![0], line[e]![1], z);
          nrm.push(0, 0, z ? 1 : -1);
        }
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute(nrm, 3));
  const m = new THREE.Mesh(g, mat);
  m.matrix.makeBasis(ax, ay, az).setPosition(a);
  m.matrix.decompose(m.position, m.quaternion, m.scale);
  parent.add(m);
  return m;
}
/** A flat bar from `a` to `b`, its broad face towards `face`. */
export const strap = (parent: THREE.Object3D, mat: THREE.Material, a: V3, b: V3, w: number, t: number, face: V3) => member(parent, mat, flat(w, t), a, b, face);

const hex = (() => {
  // Six sides, a flat top and the washer under it, standing on y = 0.
  const [pos, nrm]: [number[], number[]] = [[], []];
  const at = (i: number, r: number, y: number) => [Math.cos((i * TAU) / 6) * r, y, Math.sin((i * TAU) / 6) * r];
  const tri = (p: number[][], n: number[]) => p.forEach((q) => (pos.push(...q), nrm.push(...n)));
  for (let i = 0; i < 6; i++) {
    const [a, b, c, d] = [at(i, 0.86, 0.1), at(i + 1, 0.86, 0.1), at(i + 1, 0.82, 0.74), at(i, 0.82, 0.74)];
    const n = [Math.cos(((i + 0.5) * TAU) / 6), 0, Math.sin(((i + 0.5) * TAU) / 6)];
    tri([a, c, b], n);
    tri([a, d, c], n);
  }
  for (const [r, y] of [[0.82, 0.74], [1.3, 0.12]] as const) for (let i = 1; i < 5; i++) tri([at(0, r, y), at(i + 1, r, y), at(i, r, y)], [0, 1, 0]);
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute(nrm, 3));
  return g;
})();
/** A hex bolt head and washer on a face at `p` that looks along `out`. `r` is half the head's width. */
export function bolt(parent: THREE.Object3D, p: V3, out: V3, r = 0.016, mat: THREE.Material = COAT.steel) {
  if (isCoarse()) return;
  const m = new THREE.Mesh(hex, mat);
  m.position.copy(p);
  m.quaternion.setFromUnitVectors(UP, out);
  m.scale.setScalar(r);
  parent.add(m);
}
/** Bolts in a ring of radius `on` round `c`, about the axis `out`. */
export function boltRing(parent: THREE.Object3D, c: V3, out: V3, on: number, n: number, r = 0.012, mat?: THREE.Material) {
  const q = new THREE.Quaternion().setFromUnitVectors(UP, out);
  for (let i = 0; i < n; i++) {
    const a = ((i + 0.5) * TAU) / n;
    bolt(parent, v3(Math.cos(a) * on, 0, Math.sin(a) * on).applyQuaternion(q).add(c), out, r, mat);
  }
}
/** A base plate under a column, on a grout pad, with four anchor bolts. */
export function basePlate(parent: THREE.Object3D, mat: THREE.Material, x: number, z: number, w: number, y = 0, ry = 0) {
  const n = node(parent, x, y, z, { ry });
  box(n, COAT.concrete, w * 1.7, 0.16, w * 1.7, 0, 0.08, 0, { r: 0.02 });
  if (isCoarse()) return;
  box(n, mat, w * 1.3, 0.025, w * 1.3, 0, 0.172, 0, { r: 0 });
  for (const sx of [-1, 1])
    for (const sz of [-1, 1]) {
      const p = v3(sx * w * 0.53, 0.185, sz * w * 0.53);
      bolt(n, p, UP, 0.02);
      bar(n, COAT.steel, p.clone().setY(0.2), p.clone().setY(0.255), 0.011, 6, undefined, false);
    }
}
/** A triangular gusset in the corner between directions `u` and `v` from `at`, `t` thick. */
export function gusset(parent: THREE.Object3D, mat: THREE.Material, at: V3, u: V3, v: V3, size: number, t = 0.012, bolts = 2) {
  if (isCoarse()) return;
  const n = v3().crossVectors(u, v).normalize();
  const c = size * 0.28;
  const pts: V3[] = [[0, 0], [size, 0], [size, c], [c, size], [0, size]].map(([a, b]) => at.clone().addScaledVector(u, a!).addScaledVector(v, b!).addScaledVector(n, t / 2));
  const pos: number[] = [];
  const back = pts.map((p) => p.clone().addScaledVector(n, -t));
  const tri = (...p: V3[]) => p.forEach((q) => pos.push(q.x, q.y, q.z));
  for (let i = 1; i < 4; i++) {
    tri(pts[0]!, pts[i]!, pts[i + 1]!);
    tri(back[0]!, back[i + 1]!, back[i]!);
  }
  for (let i = 0; i < 5; i++) {
    const [a, b, c2, d] = [pts[i]!, pts[(i + 1) % 5]!, back[(i + 1) % 5]!, back[i]!];
    tri(a, d, c2, a, c2, b);
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.computeVertexNormals();
  parent.add(new THREE.Mesh(g, mat));
  for (let i = 0; i < bolts; i++)
    for (const s of [1, -1]) {
      const p = at.clone().addScaledVector(u, size * (0.3 + 0.32 * i)).addScaledVector(v, size * (0.44 - 0.22 * i)).addScaledVector(n, (s * t) / 2);
      bolt(parent, p, n.clone().multiplyScalar(s), 0.013);
    }
}

/** Open steel grating, top at y = 0 of `at`, `w` across x and `d` along z. Bearing bars run along the longer side. */
export function gratingDeck(parent: THREE.Object3D, mat: THREE.Material, w: number, d: number, at: V3, ry = 0, fine = true) {
  if (isCoarse()) return void plateFlat(parent, mat, w, d, at.x, at.y, at.z, ry);
  const pos: number[] = [];
  const nrm: number[] = [];
  const quad = (p: number[], n: [number, number, number]) => {
    for (const k of [0, 1, 2, 0, 2, 3]) {
      pos.push(p[k * 3]!, p[k * 3 + 1]!, p[k * 3 + 2]!);
      nrm.push(...n);
    }
  };
  const long = w > d;
  const [L, W] = long ? [w, d] : [d, w];
  const put = (a0: number, a1: number, b0: number, b1: number, y0: number) => {
    // a runs along the bar, b across it; the underside is left open.
    const P = (a: number, y: number, b: number) => (long ? [a, y, b] : [b, y, a]);
    const s = long ? 1 : -1;
    const face = (q: number[][], n: number[]) => {
      const o = s > 0 ? q : [...q].reverse();
      quad(o.flat(), (long ? n : [n[2]!, n[1]!, n[0]!]) as [number, number, number]);
    };
    face([P(a0, 0, b1), P(a1, 0, b1), P(a1, 0, b0), P(a0, 0, b0)], [0, 1, 0]);
    face([P(a0, y0, b1), P(a1, y0, b1), P(a1, 0, b1), P(a0, 0, b1)], [0, 0, 1]);
    face([P(a1, y0, b0), P(a0, y0, b0), P(a0, 0, b0), P(a1, 0, b0)], [0, 0, -1]);
  };
  // Nobody stands close to the whole of a long walkway, so its bars are set further apart.
  const far = L > 15;
  const pitch = far ? 0.055 : fine ? 0.04 : 0.12;
  const n = Math.max(2, Math.round(W / pitch));
  for (let i = 0; i <= n; i++) {
    const b = -W / 2 + (W * i) / n;
    put(-L / 2, L / 2, b - 0.0035, b + 0.0035, -0.032);
  }
  const m = Math.max(1, Math.round(L / (far ? 0.24 : fine ? 0.12 : 0.5)));
  const flip = (a: number[]) => a;
  for (let i = 0; i <= m; i++) {
    const a = -L / 2 + (L * i) / m;
    const t = i % m ? 0.004 : 0.005;
    const P = (x: number, y: number, z: number) => (long ? [x, y, z] : [z, y, x]);
    const top = [P(a - t, -0.003, W / 2), P(a + t, -0.003, W / 2), P(a + t, -0.003, -W / 2), P(a - t, -0.003, -W / 2)];
    quad(flip((long ? top : top.reverse()).flat()), [0, 1, 0]);
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute(nrm, 3));
  const mesh = new THREE.Mesh(g, mat);
  mesh.position.copy(at);
  mesh.rotation.y = ry;
  mesh.userData.wear = { dust: 0.5 };
  parent.add(mesh);
}

/** A flat hoop or band: the arc of radius `r` from `from` to `to` about y, `w` tall and `t` thick, middle at `at`. */
export function band(parent: THREE.Object3D, mat: THREE.Material, at: V3, r: number, w: number, t: number, from = 0, to = TAU, seg = 24) {
  if (isCoarse()) seg = Math.min(seg, 9);
  const pos: number[] = [];
  const nrm: number[] = [];
  const n = Math.max(2, Math.round(((isCoarse() ? Math.min(seg, 12) : seg) * (to - from)) / TAU));
  const pt = (a: number, rr: number, y: number) => [rr * Math.cos(a), y, rr * Math.sin(a)];
  for (let i = 0; i < n; i++) {
    const [a, b] = [from + ((to - from) * i) / n, from + ((to - from) * (i + 1)) / n];
    const add = (p: number[][], ns: number[][]) => {
      for (const k of [0, 1, 2, 0, 2, 3]) {
        pos.push(...p[k]!);
        nrm.push(...ns[k]!);
      }
    };
    const [na, nb] = [[Math.cos(a), 0, Math.sin(a)], [Math.cos(b), 0, Math.sin(b)]];
    const [ia, ib] = [na.map((v) => -v), nb.map((v) => -v)];
    const h = w / 2;
    add([pt(b, r + t, -h), pt(a, r + t, -h), pt(a, r + t, h), pt(b, r + t, h)], [nb, na, na, nb]);
    add([pt(a, r, -h), pt(b, r, -h), pt(b, r, h), pt(a, r, h)], [ia, ib, ib, ia]);
    const u = [0, 1, 0];
    add([pt(b, r + t, h), pt(a, r + t, h), pt(a, r, h), pt(b, r, h)], [u, u, u, u]);
    const d = [0, -1, 0];
    add([pt(a, r + t, -h), pt(b, r + t, -h), pt(b, r, -h), pt(a, r, -h)], [d, d, d, d]);
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute(nrm, 3));
  const m = new THREE.Mesh(g, mat);
  m.position.copy(at);
  parent.add(m);
  return m;
}

/**
 * A fixed ladder with a cage, facing `out` (the climber's back), from `y0` to `y1` at (x, z). The cage starts 2.3 m up
 * and the rails run 1.07 m past the landing.
 */
export function cageLadder(parent: THREE.Object3D, x: number, z: number, y0: number, y1: number, out: number, o: { standoff?: number; from?: number } = {}) {
  const n = node(parent, x, 0, z, { ry: out });
  if (isCoarse()) {
    for (const s of [-1, 1]) bar(n, COAT.safety, v3(s * 0.23, y0, 0), v3(s * 0.23, y1 + 1.07, 0), 0.03, 3);
    for (let y = y0 + 0.4; y < y1; y += 0.6) plateFlat(n, COAT.safety, 0.46, 0.05, 0, y, 0);
    const from = o.from ?? y0 + 2.3;
    for (let i = 0; i < 4; i++) bar(n, COAT.safety, v3(Math.cos(i * 1.05) * 0.35, from, 0.33 + Math.sin(i * 1.05) * 0.35), v3(Math.cos(i * 1.05) * 0.35, y1 + 1.02, 0.33 + Math.sin(i * 1.05) * 0.35), 0.026, 3);
    for (let y = from; y < y1 + 1.1; y += 1.2) {
      const hoop = Array.from({ length: 5 }, (_, i) => v3(Math.cos((i * Math.PI) / 4) * 0.36, y, 0.33 + Math.sin((i * Math.PI) / 4) * 0.36));
      hoop.slice(1).forEach((q, i) => strap(n, COAT.safety, hoop[i]!, q, 0.05, 0.02, UP));
    }
    return;
  }
  ladder(n, COAT.safety, v3(0, y0, 0), v3(0, y1, 0), 0.46, 0.305);
  for (const s of [-1, 1]) {
    bar(n, COAT.safety, v3(s * 0.23, y1, 0), v3(s * 0.23, y1 + 1.07, 0), 0.028, 6);
    // Brackets back to the wall.
    for (let y = y0 + 0.9; y < y1; y += 2.4) strap(n, COAT.safety, v3(s * 0.23, y, 0), v3(s * 0.23, y, -(o.standoff ?? 0.2)), 0.06, 0.008, v3(1, 0, 0));
  }
  const from = o.from ?? y0 + 2.3;
  const to = y1 + 1.02;
  const hoops = Math.max(2, Math.round((to - from) / 1.2));
  for (let i = 0; i <= hoops; i++) band(n, COAT.safety, v3(0, from + ((to - from) * i) / hoops, 0.33), 0.36, 0.05, 0.007, -0.72, Math.PI + 0.72, 20);
  for (let i = 0; i < 7; i++) {
    const a = -0.3 + ((Math.PI + 0.6) * i) / 6;
    strap(n, COAT.safety, v3(Math.cos(a) * 0.355, from, 0.33 + Math.sin(a) * 0.355), v3(Math.cos(a) * 0.355, to, 0.33 + Math.sin(a) * 0.355), 0.038, 0.006, v3(Math.cos(a), 0, Math.sin(a)));
  }
}

/** Two caged flights with a landing between them, side by side against a wall that faces `out`. */
export function twoFlights(parent: THREE.Object3D, x: number, z: number, land: number, y1: number, out: number, standoff: number, fine = true) {
  const n = node(parent, x, 0, z, { ry: out });
  cageLadder(n, -0.42, 0, 0.05, land, 0, { standoff });
  cageLadder(n, 0.42, 0, land, y1, 0, { standoff });
  gratingDeck(n, COAT.galv, 1.0, 1.0, v3(0.52, land, 0.3), 0, fine);
  gratingDeck(n, COAT.galv, 0.9, 0.24, v3(-0.42, land, -0.1), 0, fine);
  for (const s of [0.06, 1.0]) {
    member(n, COAT.frame, channel(0.1, 0.05, s > 0.5 ? -1 : 1), v3(s, land - 0.09, -standoff), v3(s, land - 0.09, 0.8));
    member(n, COAT.frame, angle(0.05), v3(s, land - 0.1, 0.7), v3(s, land - 0.85, -standoff), v3(1, 0, 0));
  }
  rail(n, COAT.safety, [v3(0.02, land, 0.78), v3(1.0, land, 0.78), v3(1.0, land, -0.15)], { h: 1.067, r: 0.021, posts: 1.3, toe: fine ? COAT.safety : undefined });
}

/* ---------- Words ---------- */

// Strokes on a 4 by 6 grid, corners cut the way a stencil's are.
const GLYPHS: Record<string, [number, number][][]> = {
  A: [[[0, 0], [0, 5], [1, 6], [3, 6], [4, 5], [4, 0]], [[0, 2.7], [4, 2.7]]],
  B: [[[0, 0], [0, 6], [3, 6], [4, 5], [4, 4], [3, 3.1], [4, 2.3], [4, 1], [3, 0], [0, 0]], [[0, 3.1], [3, 3.1]]],
  C: [[[4, 5], [3, 6], [1, 6], [0, 5], [0, 1], [1, 0], [3, 0], [4, 1]]],
  D: [[[0, 0], [0, 6], [3, 6], [4, 5], [4, 1], [3, 0], [0, 0]]],
  E: [[[4, 6], [0, 6], [0, 0], [4, 0]], [[0, 3], [3, 3]]],
  F: [[[4, 6], [0, 6], [0, 0]], [[0, 3], [3, 3]]],
  G: [[[4, 5], [3, 6], [1, 6], [0, 5], [0, 1], [1, 0], [4, 0], [4, 2.8], [2.3, 2.8]]],
  H: [[[0, 0], [0, 6]], [[4, 0], [4, 6]], [[0, 3], [4, 3]]],
  I: [[[2, 0], [2, 6]]],
  K: [[[0, 0], [0, 6]], [[4, 6], [0, 2.6]], [[1.4, 3.6], [4, 0]]],
  L: [[[0, 6], [0, 0], [4, 0]]],
  M: [[[0, 0], [0, 6], [2, 3], [4, 6], [4, 0]]],
  N: [[[0, 0], [0, 6], [4, 0], [4, 6]]],
  O: [[[1, 0], [0, 1], [0, 5], [1, 6], [3, 6], [4, 5], [4, 1], [3, 0], [1, 0]]],
  P: [[[0, 0], [0, 6], [3, 6], [4, 5], [4, 4], [3, 3], [0, 3]]],
  R: [[[0, 0], [0, 6], [3, 6], [4, 5], [4, 4], [3, 3], [0, 3]], [[2, 3], [4, 0]]],
  S: [[[4, 5], [3, 6], [1, 6], [0, 5], [0, 4], [1, 3.1], [3, 2.9], [4, 2], [4, 1], [3, 0], [1, 0], [0, 1]]],
  T: [[[0, 6], [4, 6]], [[2, 6], [2, 0]]],
  U: [[[0, 6], [0, 1], [1, 0], [3, 0], [4, 1], [4, 6]]],
  W: [[[0, 6], [1, 0], [2, 4], [3, 0], [4, 6]]],
  X: [[[0, 0], [4, 6]], [[0, 6], [4, 0]]],
  Y: [[[0, 6], [2, 3], [4, 6]], [[2, 3], [2, 0]]],
  "1": [[[1, 5], [2, 6], [2, 0]]],
  "2": [[[0, 5], [1, 6], [3, 6], [4, 5], [4, 4], [0, 0], [4, 0]]],
  "3": [[[0, 5], [1, 6], [3, 6], [4, 5], [4, 4], [3, 3.1], [4, 2.2], [4, 1], [3, 0], [1, 0], [0, 1]], [[1.4, 3.1], [3, 3.1]]],
  "4": [[[3, 0], [3, 6], [0, 2], [4, 2]]],
  "5": [[[4, 6], [0, 6], [0, 3.4], [3, 3.4], [4, 2.5], [4, 1], [3, 0], [1, 0], [0, 1]]],
  "6": [[[4, 5], [3, 6], [1, 6], [0, 5], [0, 1], [1, 0], [3, 0], [4, 1], [4, 2.4], [3, 3.3], [0, 3.3]]],
  "-": [[[0.8, 3], [3.2, 3]]],
};
/** Words stencilled on the plane z = 0 of a frame at `at` turned by `ry`, centred, `h` tall. `r` wraps them round a drum. */
export function words(parent: THREE.Object3D, mat: THREE.Material, text: string, h: number, at: V3, ry = 0, r = 0) {
  const n = node(parent, at.x, at.y, at.z, { ry });
  const u = h / 6;
  const pitch = 5.7 * u;
  const wide = text.length * pitch - 1.7 * u;
  const pos: number[] = [];
  const nrm: number[] = [];
  const w = u * 0.46;
  const put = (x: number, y: number) => {
    const a = r ? x / r : 0;
    pos.push(r ? Math.sin(a) * (r + 0.004) : x, y, r ? Math.cos(a) * (r + 0.004) - r : 0.003);
    nrm.push(Math.sin(a), 0, Math.cos(a));
  };
  [...text].forEach((c, i) => {
    const x0 = i * pitch - wide / 2;
    for (const line of GLYPHS[c] ?? [])
      for (let k = 0; k + 1 < line.length; k++) {
        const [p, q] = [line[k]!, line[k + 1]!];
        const l = Math.hypot(q[0] - p[0], q[1] - p[1]);
        const [dx, dy] = [((q[0] - p[0]) / l) * w, ((q[1] - p[1]) / l) * w];
        const [ax1, ay1, bx, by] = [x0 + p[0] * u - dx, p[1] * u - dy - h / 2, x0 + q[0] * u + dx, q[1] * u + dy - h / 2];
        // On a drum a stroke is cut up so that it follows the curve.
        const cuts = r ? Math.max(1, Math.ceil(Math.abs(bx - ax1) / 0.05)) : 1;
        for (let i = 0; i < cuts; i++) {
          const at = (t: number) => [ax1 + (bx - ax1) * t, ay1 + (by - ay1) * t] as const;
          const [[xa, ya], [xb, yb]] = [at(i / cuts), at((i + 1) / cuts)];
          const c4: [number, number][] = [[xa + dy, ya - dx], [xb + dy, yb - dx], [xb - dy, yb + dx], [xa - dy, ya + dx]];
          for (const e of [0, 1, 2, 0, 2, 3]) put(...c4[e]!);
        }
      }
  });
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute(nrm, 3));
  const m = new THREE.Mesh(g, mat);
  m.userData.noShadow = true;
  n.add(m);
}

/* ---------- Stains ---------- */

let stainMat: THREE.MeshStandardMaterial | undefined;
/** Eight runs side by side: four of rust, four of cement. Each starts at the top and dies away downwards. */
const stainMaterial = () => stainMat ?? atOnce(stainInSteps());
/** Draws them in short steps, before anything asks for them. */
export function* stainInSteps(): Generator<void, THREE.MeshStandardMaterial> {
  if (stainMat) return stainMat;
  const [W, H] = [512, 128];
  const px = new Uint8Array(W * H * 4);
  const noise = noiseTexture().image.data as Uint8Array;
  const at = (x: number, y: number, ch: number) => noise[(((y & 255) << 8) + (x & 255)) * 4 + ch]! / 255;
  const r = rng(97);
  for (let k = 0; k < 8; k++) {
    yield;
    const rust = k < 4;
    // A few threads of different lengths, each wandering a little.
    const threads = Array.from({ length: rust ? 5 : 9 }, () => ({ x: 0.14 + r() * 0.72, len: 0.35 + r() * 0.65, w: (rust ? 0.035 : 0.05) * (0.6 + r()), a: 0.55 + r() * 0.45, s: Math.floor(r() * 255) }));
    for (let y = 0; y < H; y++) {
      const v = y / (H - 1);
      for (let x = 0; x < 64; x++) {
        const u = x / 63;
        let a = 0;
        for (const t of threads) {
          if (v > t.len) continue;
          const mid = t.x + (at(t.s, y, 0) - 0.5) * 0.07;
          const fade = 1 - (v / t.len) ** 1.6;
          a = Math.max(a, t.a * fade * Math.exp(-(((u - mid) / (t.w * (1 - 0.4 * v))) ** 2)));
        }
        // Where it starts the threads join in a ragged smear.
        const ragged = 0.03 + 0.13 * at(k * 53 + x, 9, 0) * at(k * 17 + x * 4, 40, 2);
        a = Math.max(a, smoothstep(ragged, ragged * 0.35, v) * smoothstep(0.08, 0.4, u) * smoothstep(0.92, 0.6, u) * (0.35 + 0.5 * at(x * 3, y * 3, 2)));
        a *= smoothstep(0, 0.02, v) * (0.72 + 0.5 * at(x * 2 + k * 40, y * 2, 2));
        const i = ((H - 1 - y) * W + k * 64 + x) * 4;
        const j = at(x + k * 31, y, 2);
        px.set(rust ? [104 + 50 * j, 52 + 26 * j, 24 + 12 * j] : [158 + 26 * j, 154 + 26 * j, 143 + 26 * j], i);
        px[i + 3] = Math.min(255, Math.round(a * (rust ? 215 : 150)));
      }
    }
  }
  const map = new THREE.DataTexture(px, W, H);
  map.colorSpace = THREE.SRGBColorSpace;
  map.magFilter = THREE.LinearFilter;
  map.minFilter = THREE.LinearMipmapLinearFilter;
  map.generateMipmaps = true;
  map.anisotropy = 8;
  map.needsUpdate = true;
  return (stainMat ??= new THREE.MeshStandardMaterial({ map, transparent: true, depthWrite: false, roughness: 0.95, polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -4 }));
}
/** A run of rust or cement down a wall from its top middle at `p`, on a face that looks along `out`. */
export function stain(parent: THREE.Object3D, kind: "rust" | "cement", p: V3, out: V3, w: number, h: number, seed: number, r = 0) {
  if (isCoarse()) return;
  const g = new THREE.PlaneGeometry(w, h, r ? 5 : 1, 1).translate(0, -h / 2, 0.003);
  const uv = g.getAttribute("uv");
  const k = (kind === "rust" ? 0 : 4) + (Math.abs(seed) % 4);
  for (let i = 0; i < uv.count; i++) uv.setX(i, (k + 0.02 + uv.getX(i) * 0.96) / 8);
  if (r) {
    // Wrapped round a drum of radius `r`.
    const at = g.getAttribute("position");
    for (let i = 0; i < at.count; i++) {
      const a = at.getX(i) / r;
      at.setX(i, Math.sin(a) * (r + 0.003));
      at.setZ(i, Math.cos(a) * (r + 0.003) - r);
    }
    g.computeVertexNormals();
  }
  const m = new THREE.Mesh(g, stainMaterial());
  m.position.copy(p);
  m.rotation.y = Math.atan2(out.x, out.z);
  if (Math.abs(out.y) > 0.01) m.quaternion.setFromUnitVectors(v3(0, 0, 1), out);
  m.userData.noShadow = true;
  parent.add(m);
}

/* ---------- The rig ---------- */

/**
 * Draws every moving part of one material in one call. The groups in `moving` are emptied of their meshes and become the
 * bones of rigid skins, so turning a group moves its part as before. A moving group may hang from another.
 */
export function* rigging(root: THREE.Object3D, moving: THREE.Object3D[], wear: Wear = {}, all = false): Generator<void, THREE.Skeleton> {
  root.updateMatrixWorld(true);
  const inverse = root.matrixWorld.clone().invert();
  const own = new Set(moving);
  interface Lot { geometry: THREE.BufferGeometry; bone: number; shadow: boolean; tone?: THREE.MeshStandardMaterial }
  const lots = new Map<THREE.Material, Lot[]>();
  for (const [bone, part] of moving.entries()) {
    yield;
    // Parts that move on this one are baked on their own.
    const hung: [THREE.Object3D, THREE.Object3D][] = [];
    part.traverse((o) => {
      if (o !== part && own.has(o)) hung.push([o, o.parent!]);
    });
    for (const [o] of hung) o.removeFromParent();
    const baked = yield* baking(part, wear, inverse.clone().multiply(part.matrixWorld));
    discard(part);
    part.clear();
    for (const [o, parent] of hung) (parent === part || own.has(parent) ? parent : part).add(o);
    for (const m of baked.children as THREE.Mesh[]) {
      const own = m.material as THREE.Material;
      const plain = isPlain(own, all);
      const mat = plain ? plainPaint() : own;
      const list = lots.get(mat) ?? [];
      list.push({ geometry: m.geometry, bone, shadow: m.castShadow, tone: plain ? own : undefined });
      lots.set(mat, list);
    }
  }
  const skeleton = new THREE.Skeleton(moving as THREE.Bone[], moving.map(() => new THREE.Matrix4()));
  for (const [mat, list] of lots) {
    yield;
    const total = list.reduce((n, l) => n + l.geometry.getAttribute("position").count, 0);
    const g = new THREE.BufferGeometry();
    for (const [name, size] of [["position", 3], ["normal", 3], ["uv", 2], ["wear", 3]] as const) {
      const a = new Float32Array(total * size);
      let at = 0;
      for (const l of list) {
        a.set(l.geometry.getAttribute(name).array as Float32Array, at);
        at += l.geometry.getAttribute(name).count * size;
      }
      g.setAttribute(name, new THREE.BufferAttribute(a, size));
    }
    if (list[0]!.tone) {
      const [color, gloss] = [new Float32Array(total * 3), new Float32Array(total * 2)];
      let at = 0;
      for (const l of list) {
        yield;
        const n = l.geometry.getAttribute("position").count;
        const t = tones(l.tone!, n, all);
        color.set(t.color, at * 3);
        gloss.set(t.gloss, at * 2);
        at += n;
      }
      g.setAttribute("color", new THREE.BufferAttribute(color, 3));
      g.setAttribute("gloss", new THREE.BufferAttribute(gloss, 2));
    }
    const [bones, weights] = [new Uint16Array(total * 4), new Float32Array(total * 4)];
    const index = new Uint32Array(list.reduce((n, l) => n + l.geometry.index!.count, 0));
    let [v, i] = [0, 0];
    for (const l of list) {
      yield;
      const n = l.geometry.getAttribute("position").count;
      for (let k = 0; k < n; k++) {
        bones[(v + k) * 4] = l.bone;
        weights[(v + k) * 4] = 1;
      }
      const ids = l.geometry.index!;
      for (let k = 0; k < ids.count; k++) index[i++] = v + ids.getX(k);
      v += n;
      l.geometry.dispose();
    }
    g.setAttribute("skinIndex", new THREE.BufferAttribute(bones, 4));
    g.setAttribute("skinWeight", new THREE.BufferAttribute(weights, 4));
    g.setIndex(new THREE.BufferAttribute(index, 1));
    const skin = new THREE.SkinnedMesh(still(g), mat);
    skin.name = `moving:${mat.name}`;
    skin.bind(skeleton, new THREE.Matrix4());
    // Its parts leave the box they were built in.
    skin.frustumCulled = false;
    skin.castShadow = list.some((l) => l.shadow);
    skin.receiveShadow = true;
    root.add(skin);
  }
  return skeleton;
}

/** Points a group's y axis from `a` to `b` and puts it at `a`. */
export function aim(o: THREE.Object3D, a: V3, b: V3) {
  o.position.copy(a);
  o.quaternion.setFromUnitVectors(UP, v3().subVectors(b, a).normalize());
}
/** The two points at `ra` from `a` and `rb` from `b` in a plane; `side` picks the one to the left (1) or right (-1) of a to b. */
export function meet(a: [number, number], ra: number, b: [number, number], rb: number, side: 1 | -1): [number, number] {
  const [dx, dy] = [b[0] - a[0], b[1] - a[1]];
  const d = Math.hypot(dx, dy);
  const s = (ra * ra - rb * rb + d * d) / (2 * d);
  const h = Math.sqrt(Math.max(0, ra * ra - s * s)) * side;
  return [a[0] + (s * dx - h * dy) / d, a[1] + (s * dy + h * dx) / d];
}

/* ---------- Pipes and sheet ---------- */

/** Pipe or duct along straight runs with round elbows. `flanges` puts a coupling at both ends of each elbow, `ribs` makes it a corrugated hose. */
export function pipe(parent: THREE.Object3D, mat: THREE.Material, pts: V3[], r: number, o: { bend?: number; seg?: number; flanges?: THREE.Material; ribs?: number; caps?: boolean } = {}) {
  if (isCoarse()) {
    if (r < 0.022) return;
    o = { ...o, seg: r < 0.06 ? 3 : 6, flanges: undefined, ribs: undefined };
  }
  const seg = o.seg ?? 12;
  const path: V3[] = [pts[0]!.clone()];
  const joints: [V3, V3][] = [];
  for (let i = 1; i < pts.length - 1; i++) {
    const [p, q, s] = [pts[i - 1]!, pts[i]!, pts[i + 1]!];
    const [u, w] = [v3().subVectors(q, p), v3().subVectors(s, q)];
    const [lu, lw] = [u.length(), w.length()];
    u.normalize();
    w.normalize();
    const turnBy = Math.acos(Math.max(-1, Math.min(1, u.dot(w))));
    // A hose drawn through many points needs no elbows between them.
    if (turnBy < 0.5) {
      path.push(q.clone());
      continue;
    }
    // The tangent length of an elbow, held to what the runs leave room for.
    const cut = Math.min((o.bend ?? r * 2.5) * Math.tan(turnBy / 2), lu * 0.48, lw * 0.48);
    const R = cut / Math.tan(turnBy / 2);
    const a = q.clone().addScaledVector(u, -cut);
    const inward = w.clone().addScaledVector(u, -w.dot(u)).normalize();
    const c = a.clone().addScaledVector(inward, R);
    const n = Math.max(2, Math.ceil(turnBy / (isCoarse() ? 0.7 : 0.26)));
    for (let k = 0; k <= n; k++) {
      const t = (turnBy * k) / n;
      path.push(c.clone().addScaledVector(inward, -R * Math.cos(t)).addScaledVector(u, R * Math.sin(t)));
    }
    joints.push([a, u.clone()], [q.clone().addScaledVector(w, cut), w.clone()]);
  }
  path.push(pts[pts.length - 1]!.clone());
  if (o.ribs) {
    // A hose has a ring for each rib.
    const fine: V3[] = [];
    for (let i = 0; i < path.length - 1; i++) {
      const n = Math.max(1, Math.round((path[i]!.distanceTo(path[i + 1]!) / o.ribs) * 2));
      for (let k = 0; k < n; k++) fine.push(path[i]!.clone().lerp(path[i + 1]!, k / n));
    }
    fine.push(path[path.length - 1]!);
    path.splice(0, path.length, ...fine);
  }
  const [pos, nrm, index]: [number[], number[], number[]] = [[], [], []];
  const t = v3().subVectors(path[1]!, path[0]!).normalize();
  const side = (Math.abs(t.y) > 0.9 ? v3(1, 0, 0) : v3(0, 1, 0)).cross(t).normalize();
  const last = t.clone();
  const q = new THREE.Quaternion();
  path.forEach((p, i) => {
    const [a, b] = [path[Math.max(0, i - 1)]!, path[Math.min(path.length - 1, i + 1)]!];
    t.subVectors(b, a).normalize();
    side.applyQuaternion(q.setFromUnitVectors(last, t));
    last.copy(t);
    const up = v3().crossVectors(t, side);
    const rr = o.ribs ? r * (i % 2 ? 1.0 : 0.9) : r;
    for (let j = 0; j <= seg; j++) {
      const e = (j / seg) * TAU;
      const d = side.clone().multiplyScalar(Math.cos(e)).addScaledVector(up, Math.sin(e));
      pos.push(p.x + d.x * rr, p.y + d.y * rr, p.z + d.z * rr);
      nrm.push(d.x, d.y, d.z);
      if (i < path.length - 1 && j < seg) {
        const k = i * (seg + 1) + j;
        index.push(k, k + 1, k + seg + 1, k + 1, k + seg + 2, k + seg + 1);
      }
    }
  });
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute(nrm, 3));
  g.setIndex(index);
  parent.add(new THREE.Mesh(g, mat));
  const collar = (p: V3, d: V3) => bar(parent, o.flanges!, p.clone().addScaledVector(d, -r * 0.16), p.clone().addScaledVector(d, r * 0.16), r * 1.28, seg, undefined, false);
  if (o.flanges) for (const [p, d] of joints) collar(p, d);
}

/** Plate seen from both sides, painted `outer` where it looks along `out` and `inner` behind. */
export function sheet(parent: THREE.Object3D, outer: THREE.Material, inner: THREE.Material, quad: V3[], out: V3) {
  const n = v3().crossVectors(quad[1]!.clone().sub(quad[0]!), quad[2]!.clone().sub(quad[0]!)).normalize();
  const order = n.dot(out) > 0 ? [0, 1, 2, 0, 2, 3] : [0, 2, 1, 0, 3, 2];
  if (n.dot(out) < 0) n.negate();
  for (const [mat, ids, s] of [[outer, order, 1], [inner, [...order].reverse(), -1]] as const) {
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.Float32BufferAttribute(ids.flatMap((i) => quad[i]!.toArray()), 3));
    g.setAttribute("normal", new THREE.Float32BufferAttribute(ids.flatMap(() => [n.x * s, n.y * s, n.z * s]), 3));
    parent.add(new THREE.Mesh(g, mat));
  }
}

/** Ribbed wall or roof sheet filling the rectangle from `a` along `u` (across the ribs) and `v`, its good side along u × v. */
export function sheeting(parent: THREE.Object3D, mat: THREE.Material, a: V3, u: V3, w: V3, rib = 0.2, depth = 0.032) {
  if (isCoarse()) rib = 9;
  const [lu, n] = [u.length(), v3().crossVectors(u, w).normalize()];
  const d = u.clone().normalize();
  const count = Math.max(1, Math.round(lu / rib));
  const p = lu / count;
  const line: [number, number][] = [];
  for (let i = 0; i < count; i++) for (const [t, h] of [[0, 0], [0.62, 0], [0.72, 1], [0.9, 1]] as const) line.push([(i + t) * p, h * depth]);
  line.push([lu, 0]);
  const pos: number[] = [];
  for (let i = 0; i < line.length - 1; i++) {
    const at = ([x, h]: [number, number], k: number) => a.clone().addScaledVector(d, x).addScaledVector(n, h).addScaledVector(w, k);
    const [A, B, C, D] = [at(line[i]!, 0), at(line[i + 1]!, 0), at(line[i + 1]!, 1), at(line[i]!, 1)];
    for (const q of [A, B, C, A, C, D]) pos.push(q.x, q.y, q.z);
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.computeVertexNormals();
  const m = new THREE.Mesh(g, mat);
  parent.add(m);
  return m;
}
