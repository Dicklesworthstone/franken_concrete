/**
 * The kit's shapes as the batch plant draws them. The same calls build the full plant and the light one: while
 * `coarsely` runs, round parts get few sides, small parts are left out, and rolled sections become plain bars.
 *
 * It also holds the plain paint that lets many small parts of different colours share one draw call.
 *
 * Metres. y is up.
 */
import * as THREE from "three";
import { bound } from "./bound";
import * as kit from "./kit";
import { node, v3, type Place, type V3 } from "./kit";
import * as running from "./running";
import { still } from "./still";

let coarse = false;
/** Whether the light plant is being built. */
export const isCoarse = () => coarse;
/** Builds with few triangles while `make` runs. */
function coarsely<T>(on: boolean, make: () => T): T {
  const before = coarse;
  coarse = on;
  try {
    return make();
  } finally {
    coarse = before;
  }
}
/** The same for a job in steps. What runs between its steps is drawn as it was. */
export function* coarselyInSteps<T>(on: boolean, job: Generator<void, T>): Generator<void, T> {
  for (;;) {
    const r = coarsely(on, () => job.next());
    if (r.done) return r.value;
    yield;
  }
}
/** Parts shorter than this are left out of the light plant. */
export const LEAST = 0.6;
/** Stands for a part that was left out. */
const none = () => new THREE.Mesh() as never;
const sidesOf = (r: number, seg: number) => Math.min(seg, r < 0.045 ? 3 : r < 0.2 ? 5 : r < 0.7 ? 9 : 14);

function put(parent: THREE.Object3D, g: THREE.BufferGeometry, mat: THREE.Material, x: number, y: number, z: number, p: Place): THREE.Mesh {
  const m = new THREE.Mesh(g, mat);
  m.position.set(x, y, z);
  m.rotation.set(p.rx ?? 0, p.ry ?? 0, p.rz ?? 0);
  if (p.wear) m.userData.wear = p.wear;
  parent.add(m);
  return m;
}

/** A box with chamfers of `r` shaded round, on fewer triangles than a rounded box. */
function chamfered(w: number, h: number, d: number, r: number) {
  const half = [w / 2, h / 2, d / 2];
  const [pos, nrm]: [number[], number[]] = [[], []];
  // A corner is named by its three signs, and by the face it is on.
  type Corner = [axis: number, s: number[]];
  const point = ([axis, s]: Corner) => s.map((v, i) => v * (half[i]! - (i === axis ? 0 : r)));
  const tri = (list: Corner[], out: number[]) => {
    const [a, b, c] = list.map(point) as [number[], number[], number[]];
    const [u, v] = [b.map((e, i) => e - a[i]!), c.map((e, i) => e - a[i]!)] as [number[], number[]];
    const facing = (u[1]! * v[2]! - u[2]! * v[1]!) * out[0]! + (u[2]! * v[0]! - u[0]! * v[2]!) * out[1]! + (u[0]! * v[1]! - u[1]! * v[0]!) * out[2]!;
    for (const k of facing > 0 ? list : [list[0]!, list[2]!, list[1]!]) {
      pos.push(...point(k));
      k[1].forEach((e, i) => nrm.push(i === k[0] ? e : 0));
    }
  };
  for (let a = 0; a < 3; a++) {
    const [b, c] = [(a + 1) % 3, (a + 2) % 3];
    const S = (sa: number, sb: number, sc: number) => {
      const s = [0, 0, 0];
      [s[a], s[b], s[c]] = [sa, sb, sc];
      return s;
    };
    for (const s of [1, -1]) {
      const q = [S(s, 1, 1), S(s, -1, 1), S(s, -1, -1), S(s, 1, -1)].map((e): Corner => [a, e]);
      tri([q[0]!, q[1]!, q[2]!], S(s, 0, 0));
      tri([q[0]!, q[2]!, q[3]!], S(s, 0, 0));
      // The edge between faces a and b, along c.
      for (const e of [1, -1]) {
        const [m, n] = [S(s, e, 1), S(s, e, -1)];
        tri([[a, m], [a, n], [b, n]], S(s, e, 0));
        tri([[a, m], [b, n], [b, m]], S(s, e, 0));
      }
    }
  }
  for (const i of [1, -1]) for (const j of [1, -1]) for (const k of [1, -1]) tri([[0, [i, j, k]], [1, [i, j, k]], [2, [i, j, k]]], [i, j, k]);
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute(nrm, 3));
  return g;
}
/** Box centred at (x, y, z); `r` is its chamfer, 0 for none. */
export function box(parent: THREE.Object3D, mat: THREE.Material, w: number, h: number, d: number, x: number, y: number, z: number, p: Place & { r?: number; seg?: number } = {}): THREE.Mesh {
  if (coarse && Math.max(w, h, d) < LEAST) return none();
  const least = Math.min(w, h, d);
  const r = Math.min(p.r ?? 0.04, least * (p.r === undefined ? 0.2 : 0.49));
  return put(parent, coarse || r <= 0.001 ? new THREE.BoxGeometry(w, h, d) : chamfered(w, h, d, r), mat, x, y, z, p);
}
export const cyl: typeof kit.cyl = (parent, mat, r, len, x, y, z, p = {}) => {
  if (!coarse) return kit.cyl(parent, mat, r, len, x, y, z, p);
  if (Math.max(2 * r, len) < LEAST) return none();
  return kit.cyl(parent, mat, r, len, x, y, z, { ...p, seg: sidesOf(r, p.seg ?? 16), open: p.open ?? r < 0.1 });
};
export const sphere: typeof kit.sphere = (parent, mat, r, x, y, z, p = {}) => (coarse && 2 * r < LEAST ? none() : kit.sphere(parent, mat, r, x, y, z, coarse ? { ...p, seg: 6 } : p));
export const bar: typeof kit.bar = (parent, mat, a, b, r, seg = 8, r2, open = true) => {
  if (!coarse) return kit.bar(parent, mat, a, b, r, seg, r2, open);
  return Math.max(a.distanceTo(b), 2 * r) < LEAST ? none() : kit.bar(parent, mat, a, b, r, sidesOf(r, seg), r2, true);
};
export const beam: typeof kit.beam = (parent, mat, a, b, w, h, up, r) => (coarse && a.distanceTo(b) < LEAST ? none() : kit.beam(parent, mat, a, b, w, h, up, coarse ? 0 : r));
export const plate: typeof kit.plate = (parent, mat, pts, t, o) => kit.plate(parent, mat, pts, t, o);
export function tube(parent: THREE.Object3D, mat: THREE.Material, pts: V3[], r: number, p: { seg?: number; radial?: number } = {}) {
  if (coarse && r < 0.03) return none();
  return kit.tube(parent, mat, pts, r, coarse ? { seg: Math.min(8, p.seg ?? 8), radial: 5 } : p);
}
export const turn: typeof running.turn = (parent, mat, profile, x, y, z, p = {}) => {
  if (!coarse) return running.turn(parent, mat, profile, x, y, z, p);
  const r = Math.max(...profile.map(([a]) => a));
  const long = Math.max(...profile.map(([, h]) => h)) - Math.min(...profile.map(([, h]) => h));
  if (Math.max(2 * r, long) < LEAST) return none();
  // Steps too small to see are taken out.
  const kept = profile.filter((q, i) => i === 0 || i === profile.length - 1 || Math.hypot(q[0] - profile[i - 1]![0], q[1] - profile[i - 1]![1]) > 0.06);
  return running.turn(parent, mat, kept, x, y, z, { ...p, seg: sidesOf(r, p.seg ?? 32) });
};
export const rail: typeof kit.rail = (parent, mat, pts, p = {}) => {
  if (!coarse) return kit.rail(parent, mat, pts, p);
  const h = p.h ?? 1.1;
  const up = (q: V3, k: number) => q.clone().add(v3(0, h * k, 0));
  pts.slice(1).forEach((b, i) => {
    const a = pts[i]!;
    for (const k of [1, 0.5]) bar(parent, mat, up(a, k), up(b, k), 0.024, 3);
    const n = Math.max(1, Math.ceil(a.distanceTo(b) / 2.4));
    for (let k = 0; k <= n; k++) if (k < n || i === pts.length - 2) bar(parent, mat, a.clone().lerp(b, k / n), up(a.clone().lerp(b, k / n), 1), 0.024, 3);
  });
};
/** Stairs with grating treads between channel stringers and a rail on both sides. */
export function stairs(parent: THREE.Object3D, frame: THREE.Material, tread: THREE.Material, railing: THREE.Material, bottom: V3, top: V3, width: number, p: { rise?: number } = {}) {
  if (!coarse) {
    const g = kit.stairs(parent, frame, tread, railing, bottom, top, width, p);
    // The kit's treads are chamfered boxes. Plain ones do for the eye at this size.
    g.children.forEach((o) => {
      const m = o as THREE.Mesh;
      if (m.material !== tread) return;
      const b = new THREE.Box3().setFromBufferAttribute(m.geometry.getAttribute("position") as THREE.BufferAttribute).getSize(v3());
      m.geometry.dispose();
      m.geometry = new THREE.BoxGeometry(b.x, b.y, b.z);
    });
    return;
  }
  const g = node(parent, bottom.x, bottom.y, bottom.z, { ry: Math.atan2(top.x - bottom.x, top.z - bottom.z) });
  const [run, rise] = [Math.hypot(top.x - bottom.x, top.z - bottom.z), top.y - bottom.y];
  const n = Math.round(rise / 0.42);
  for (let i = 1; i <= n; i++) plateFlat(g, tread, width, run / n / 1.6, 0, (rise * i) / n - 0.05, (run * i) / n);
  for (const s of [1, -1]) {
    const x = (s * width) / 2;
    beam(g, frame, v3(x, -0.12, 0), v3(x, rise - 0.12, run), 0.05, 0.24);
    for (const h of [1, 0.5]) bar(g, railing, v3(x, h, 0), v3(x, rise + h, run), 0.024, 3);
    for (const t of [0, 0.5, 1]) bar(g, railing, v3(x, rise * t, run * t), v3(x, rise * t + 1, run * t), 0.024, 3);
  }
}
/** A flat sheet seen from above and below, `w` along x and `d` along z. */
export function plateFlat(parent: THREE.Object3D, mat: THREE.Material, w: number, d: number, x: number, y: number, z: number, ry = 0) {
  const g = new THREE.BufferGeometry();
  const [a, b, c, e] = [[-w / 2, 0, d / 2], [w / 2, 0, d / 2], [w / 2, 0, -d / 2], [-w / 2, 0, -d / 2]];
  g.setAttribute("position", new THREE.Float32BufferAttribute([a, b, c, a, c, e, a, c, b, a, e, c].flatMap((q) => q!), 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute([1, 1, 1, 1, 1, 1, -1, -1, -1, -1, -1, -1].flatMap((s) => [0, s, 0]), 3));
  return put(parent, g, mat, x, y, z, { ry });
}
/** Floodlight: a housing with its lens towards +z, turned by yaw and then tipped by pitch. */
export function lamp(parent: THREE.Object3D, housing: THREE.Material, lens: THREE.Material, x: number, y: number, z: number, p: { w?: number; h?: number; d?: number; yaw?: number; pitch?: number } = {}) {
  const [w, h, d] = [p.w ?? 0.36, p.h ?? 0.22, p.d ?? 0.16];
  const g = node(node(parent, x, y, z, { ry: p.yaw ?? 0 }), 0, 0, 0, { rx: p.pitch ?? 0 });
  box(g, housing, Math.max(w, coarse ? LEAST : 0), h, d, 0, 0, -d / 2, { r: 0.02 });
  box(g, lens, Math.max(w - 0.05, coarse ? LEAST : 0), h - 0.05, 0.03, 0, 0, 0.005, { r: 0 });
}

/* ---------- One material for many plain colours ---------- */

/**
 * What years outdoors leave on the coarse plant, in four looks at the noise: paint that has faded unevenly, runs of rain down
 * whatever stands upright, dark on pale paint and pale on dark, and the splashes of the yard on what is near the ground. What
 * rolls has no lower end, so it is dusty all the way round.
 */
const WORN = /* glsl */ `
#include <color_fragment>
vec3 pN = normalize(vPNrm);
float pTurn = smoothstep(0.3, 0.7, pN.x * pN.x / (pN.x * pN.x + pN.z * pN.z + 1e-4));
vec4 pA = texture2D(pNoise, vPAt.xz * 0.11 + vPAt.y * vec2(0.083, 0.061));
vec4 pB = texture2D(pNoise, vPAt.zx * 0.53 + vPAt.y * vec2(0.47, 0.39) + 0.37);
float pRolls = step(0.75, vGloss.z);
float pLines = mix(texture2D(pNoise, vec2(vPAt.x, vPAt.y * 0.05)).g, texture2D(pNoise, vec2(vPAt.z, vPAt.y * 0.05)).g, pTurn);
float pRun = smoothstep(0.46, 0.78, pLines + (pA.g - 0.5) * 0.5 + (pB.g - 0.5) * 0.2) * (1.0 - abs(pN.y)) * vGloss.z * 2.0 * (1.0 - pRolls);
float pPale = smoothstep(0.1, 0.3, dot(diffuseColor.rgb, vec3(0.3, 0.6, 0.1)));
float pSplash = mix(smoothstep(1.1, 0.0, vPAt.y + (pB.r - 0.5) * 1.2) * 0.5, 0.18 + 0.3 * pA.b, pRolls);
diffuseColor.rgb *= 0.8 + 0.28 * pA.r + 0.12 * pB.b;
diffuseColor.rgb = mix(diffuseColor.rgb, mix(vec3(0.5, 0.47, 0.41), vec3(0.15, 0.14, 0.11), pPale), pRun * mix(0.2, 0.46, pPale));
diffuseColor.rgb = mix(diffuseColor.rgb, vec3(0.3, 0.28, 0.24), pSplash);
float pDull = max(pRun * 0.5, pSplash);`;
const shared: THREE.MeshStandardMaterial[] = [];
/** Paint whose colour, roughness and metalness come from the vertices. That of the coarse plant is `worn` too. */
export function plainPaint(worn = false) {
  const had = shared[+worn];
  if (had) return had;
  const m = (shared[+worn] = new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 1, metalness: 1 }));
  m.name = worn ? "plain-worn" : "plain";
  const kind = worn ? "vec3" : "vec2";
  m.onBeforeCompile = (s) => {
    if (worn) s.uniforms.pNoise = { value: kit.noiseTexture() };
    s.vertexShader = s.vertexShader
      .replace("#include <common>", `#include <common>\nattribute ${kind} gloss;\nvarying ${kind} vGloss;${worn ? "\nvarying vec3 vPAt;\nvarying vec3 vPNrm;" : ""}`)
      .replace("#include <begin_vertex>", `#include <begin_vertex>\nvGloss = gloss;${worn ? "\nvPAt = position;\nvPNrm = normal;" : ""}`);
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", `#include <common>\nvarying ${kind} vGloss;${worn ? "\nvarying vec3 vPAt;\nvarying vec3 vPNrm;\nuniform sampler2D pNoise;" : ""}`)
      .replace("#include <color_fragment>", worn ? WORN : "#include <color_fragment>")
      .replace("#include <roughnessmap_fragment>", worn ? "float roughnessFactor = mix(vGloss.x, 0.95, pDull);" : "float roughnessFactor = vGloss.x;")
      .replace("#include <metalnessmap_fragment>", worn ? "float metalnessFactor = vGloss.y * (1.0 - pDull);" : "float metalnessFactor = vGloss.y;");
  };
  m.customProgramCacheKey = () => (worn ? "plant-worn-2" : "plant-plain-1");
  return m;
}
/** Whether a material can give up its colour to {@link plainPaint}. With `all`, one with dirt on it can too. */
export function isPlain(mat: THREE.Material, all: boolean): mat is THREE.MeshStandardMaterial {
  if (!(mat instanceof THREE.MeshStandardMaterial) || mat.map || mat.normalMap || mat.transparent || mat.vertexColors || mat.name === "slab") return false;
  if (mat.name.startsWith("lens") || mat.emissive.getHex() !== 0) return false;
  return all || (!Object.hasOwn(mat, "onBeforeCompile") && mat.side === THREE.FrontSide);
}
/**
 * Colour and gloss for `count` vertices of a plain material. Dirty paint is taken as it looks from a distance, and says how
 * much rain has run down it, from 0 to a half, or that it rolls, with 1.
 */
export function tones(mat: THREE.MeshStandardMaterial, count: number, dulled: boolean) {
  const c = mat.color.clone();
  if (dulled) c.lerp(new THREE.Color("#a19d93"), 0.14).multiplyScalar(1 - 0.35 * mat.metalness);
  const size = dulled ? 3 : 2;
  const runs = mat.userData.rolls ? 1 : Math.min(1, (mat.userData.runs as number | undefined) ?? 0) / 2;
  const [color, gloss] = [new Float32Array(count * 3), new Float32Array(count * size)];
  const [rough, metal] = [dulled ? Math.max(0.5, mat.roughness) : mat.roughness, mat.metalness * (dulled ? 0.25 : 1)];
  for (let i = 0; i < count; i++) {
    color[i * 3] = c.r;
    color[i * 3 + 1] = c.g;
    color[i * 3 + 2] = c.b;
    gloss[i * size] = rough;
    gloss[i * size + 1] = metal;
    if (dulled) gloss[i * size + 2] = runs;
  }
  return { color, gloss };
}
/** Merges the meshes of plain materials under `root` into one. */
export function* gathering(root: THREE.Object3D, all = false): Generator<void> {
  const list = root.children.filter((o): o is THREE.Mesh<THREE.BufferGeometry, THREE.MeshStandardMaterial> => o instanceof THREE.Mesh && isPlain(o.material, all));
  if (list.length < 2) return;
  const sum = (f: (g: THREE.BufferGeometry) => number) => list.reduce((n, m) => n + f(m.geometry), 0);
  const total = sum((g) => g.getAttribute("position").count);
  const size = all ? 3 : 2;
  const out = new THREE.BufferGeometry();
  const arrays = { position: new Float32Array(total * 3), normal: new Float32Array(total * 3), color: new Float32Array(total * 3), gloss: new Float32Array(total * size) };
  const index = new Uint32Array(sum((g) => g.index!.count));
  let [v, i] = [0, 0];
  for (const m of list) {
    yield;
    const g = m.geometry;
    const n = g.getAttribute("position").count;
    arrays.position.set(g.getAttribute("position").array, v * 3);
    arrays.normal.set(g.getAttribute("normal").array, v * 3);
    const t = tones(m.material, n, all);
    arrays.color.set(t.color, v * 3);
    arrays.gloss.set(t.gloss, v * size);
    for (let k = 0; k < g.index!.count; k++) index[i++] = v + g.index!.getX(k);
    v += n;
    g.dispose();
    m.removeFromParent();
  }
  for (const [name, a] of Object.entries(arrays)) out.setAttribute(name, new THREE.BufferAttribute(a, name === "gloss" ? size : 3));
  out.setIndex(new THREE.BufferAttribute(index, 1));
  bound(out);
  const mesh = new THREE.Mesh(still(out), plainPaint(all));
  mesh.castShadow = mesh.receiveShadow = true;
  root.add(mesh);
}
