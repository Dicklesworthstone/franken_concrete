/**
 * Keeps the kiln line cheap to draw. Painted and bare metal parts of every colour become one mesh with one material, their
 * colour and finish carried by the points. Boxes and bolt heads are cut down to the faces that can be seen, and `coarse`
 * builds the light version from the same code with fewer sides.
 */
import * as THREE from "three";
import { bakingFree, grime, mats, node as kitNode, type PartWear, type Place, type V3, type Wear } from "./kit";
import * as kit from "./kit";
import { turn as kitTurn } from "./running";
import { atOnce } from "./slowly";

/* ---------- One material for all metal ---------- */

type Patch = Parameters<THREE.Material["onBeforeCompile"]>[0];
/** Adds a step to a material that is already patched. */
export function also<M extends THREE.Material>(mat: M, key: string, change: (s: Patch) => void): M {
  const first = mat.onBeforeCompile;
  mat.customProgramCacheKey = () => key;
  mat.onBeforeCompile = (s, r) => {
    first.call(mat, s, r);
    change(s);
  };
  return mat;
}
const metal = also(grime(new THREE.MeshPhysicalMaterial({ clearcoat: 1, clearcoatRoughness: 0.32, vertexColors: true, name: "metal" })), "kiln-metal", (s) => {
  s.vertexShader = s.vertexShader.replace("#include <common>", "#include <common>\nattribute vec3 look; varying vec3 vLook;").replace("#include <begin_vertex>", "#include <begin_vertex>\nvLook = look;");
  s.fragmentShader = s.fragmentShader
    .replace("#include <common>", "#include <common>\nvarying vec3 vLook;")
    .replace("#include <roughnessmap_fragment>", "#include <roughnessmap_fragment>\nroughnessFactor = vLook.x;")
    .replace("#include <metalnessmap_fragment>", "#include <metalnessmap_fragment>\nmetalnessFactor = vLook.y;")
    .replace("#include <lights_physical_fragment>", "#include <lights_physical_fragment>\nmaterial.clearcoat = vLook.z;");
});
const fusible = new Set<THREE.Material>([mats.steel(), mats.galv(), mats.dark(), mats.black(), mats.red(), mats.white(), mats.chrome(), mats.hose()]);
/** Lets a material without a pattern of its own be drawn with the rest of the metal. */
export function plain<M extends THREE.Material>(mat: M): M {
  fusible.add(mat);
  return mat;
}
/** Bakes a tree of parts to one mesh a material, with all plain metal in a single mesh. Frees the parts. */
export const settle = (root: THREE.Object3D, wear?: Wear) => atOnce(settling(root, wear));
export function* settling(root: THREE.Object3D, wear?: Wear): Generator<void, THREE.Group> {
  const [colour, look]: [number[], number[]] = [[], []];
  const parts: THREE.Mesh[] = [];
  root.traverse((o) => {
    const m = o as THREE.Mesh;
    if (m.isMesh && !(o as THREE.InstancedMesh).isInstancedMesh && fusible.has(m.material as THREE.Material)) parts.push(m);
  });
  for (const [n, m] of parts.entries()) {
    const mat = m.material as THREE.MeshPhysicalMaterial;
    if (n % 100 === 99) yield;
    for (let i = m.geometry.getAttribute("position").count; i > 0; i--) {
      colour.push(mat.color.r, mat.color.g, mat.color.b);
      look.push(mat.roughness, mat.metalness, mat.clearcoat ?? 0);
    }
    m.material = metal;
  }
  yield;
  const out = yield* bakingFree(root, wear);
  for (const c of out.children as THREE.Mesh[])
    if (c.material === metal) {
      c.geometry.setAttribute("color", new THREE.Float32BufferAttribute(colour, 3));
      c.geometry.setAttribute("look", new THREE.Float32BufferAttribute(look, 3));
      c.geometry.deleteAttribute("uv");
    }
  return out;
}

/** Open steel grating: bearing bars 34 mm apart and cross rods at 100 mm, see-through from near by. */
export const grating = also(grime(new THREE.MeshStandardMaterial({ color: "#8b8e88", metalness: 0.35, roughness: 0.6, name: "grating" }), { dustAmount: 0.6 }), "kiln-grating", (s) => {
  s.fragmentShader = s.fragmentShader.replace(
    "float gDirt = max(gMud, gDust);",
    `float gDirt = max(gMud, gDust);
if (abs(gN.y) > 0.6) {
  vec2 gq = vGPos.xz / vec2(0.034, 0.1);
  vec2 gw = fwidth(gq);
  vec2 gd = abs(fract(gq) - 0.5);
  bool hole = gd.x < 0.4 && gd.y < 0.46;
  float near_ = 1.0 - smoothstep(0.25, 0.5, gw.x);
  if (hole && near_ > 0.5) discard;
  diffuseColor.rgb *= mix(0.62, 1.0, near_);
}`,
  );
});

/* ---------- Coarse and fine ---------- */

let light = false;
let wide = false;
export const isCoarse = () => light;
/** True for the light version and for pictures of the whole plant. */
export const isFar = () => light || wide;
/** Fewer sides round the large turned parts when the whole plant is in the picture. */
export const round = (n: number) => (light ? Math.max(Math.min(n, 24), Math.round(n / 2)) : wide ? Math.round(n * 0.7) : n);
/** Builds with few sides and no small fittings when `on`. */
export function coarse<T>(on: boolean, make: () => T): T {
  const before = light;
  light = on;
  try {
    return make();
  } finally {
    light = before;
  }
}
/** Builds for a picture of the whole plant: all parts there, but no bolt heads or cut edges, which are too small to see. */
export function fromAfar<T>(make: () => T): T {
  const before = wide;
  wide = true;
  try {
    return make();
  } finally {
    wide = before;
  }
}
/** Sides for a round part. */
export const sides = (n: number) => (wide && !light ? Math.max(Math.min(n, 5), Math.round(n * 0.6)) : light ? Math.min(n, Math.max(6, Math.round(n * 0.3))) : n);

/* ---------- Cheap solids ---------- */

/** Topology of a box with its edges cut: three points a corner, one on each face. */
const BOX = (() => {
  const point = (corner: number, axis: number) => corner * 3 + axis;
  const sign = (corner: number, axis: number) => ((corner >> axis) & 1 ? 1 : -1);
  const at = (i: number) => {
    const [c, a] = [Math.floor(i / 3), i % 3];
    return new THREE.Vector3(...[0, 1, 2].map((k) => sign(c, k) * (k === a ? 1 : 0.8)));
  };
  const idx: number[] = [];
  const face = (...p: number[]) => {
    const [a, b, c] = [at(p[0]!), at(p[1]!), at(p[2]!)];
    const out = b.clone().sub(a).cross(c.clone().sub(a)).dot(a) > 0;
    for (let i = 1; i + 1 < p.length; i++) idx.push(p[0]!, ...(out ? [p[i]!, p[i + 1]!] : [p[i + 1]!, p[i]!]));
  };
  for (let a = 0; a < 3; a++) {
    const [b, c] = [(a + 1) % 3, (a + 2) % 3];
    for (const s of [0, 1]) face(...[[0, 0], [1, 0], [1, 1], [0, 1]].map(([u, v]) => point((s << a) | (u! << b) | (v! << c), a)));
    // The four edges along this axis.
    for (const u of [0, 1])
      for (const v of [0, 1]) {
        const [p, q] = [(u << b) | (v << c), (1 << a) | (u << b) | (v << c)];
        face(point(p, b), point(q, b), point(q, c), point(p, c));
      }
  }
  for (let c = 0; c < 8; c++) face(point(c, 0), point(c, 1), point(c, 2));
  return { idx, sign };
})();
function chamfered(size: readonly [number, number, number], r: number): THREE.BufferGeometry {
  const [pos, nrm] = [new Float32Array(72), new Float32Array(72)];
  for (let c = 0; c < 8; c++)
    for (let a = 0; a < 3; a++)
      for (let k = 0; k < 3; k++) {
        const s = BOX.sign(c, k);
        pos[(c * 3 + a) * 3 + k] = s * (size[k]! / 2 - (k === a ? 0 : r));
        nrm[(c * 3 + a) * 3 + k] = k === a ? s : 0;
      }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.BufferAttribute(pos, 3));
  g.setAttribute("normal", new THREE.BufferAttribute(nrm, 3));
  g.setIndex(BOX.idx);
  return g;
}
/** A box centred at (x, y, z). Edges are cut by `r`, or by a little when it is left out. */
export function box(parent: THREE.Object3D, mat: THREE.Material, w: number, h: number, d: number, x: number, y: number, z: number, p: Place & { r?: number } = {}): THREE.Mesh {
  const r = light || wide ? 0 : (p.r ?? Math.min(0.04, Math.min(w, h, d) * 0.2));
  const m = new THREE.Mesh(r > 0.001 ? chamfered([w, h, d], Math.min(r, Math.min(w, h, d) * 0.45)) : new THREE.BoxGeometry(w, h, d), mat);
  m.position.set(x, y, z);
  m.rotation.set(p.rx ?? 0, p.ry ?? 0, p.rz ?? 0);
  if (p.wear) m.userData.wear = p.wear;
  parent.add(m);
  return m;
}
export const cyl: typeof kit.cyl = (parent, mat, r, len, x, y, z, p = {}) => kit.cyl(parent, mat, r, len, x, y, z, { ...p, seg: sides(p.seg ?? 16) });
export const bar = (parent: THREE.Object3D, mat: THREE.Material, a: V3, b: V3, r: number, seg = 8, r2?: number, open = true) => kit.bar(parent, mat, a, b, r, light ? Math.min(seg, r > 0.2 ? 10 : 4) : wide && r < 0.05 ? 3 : sides(seg), r2, open);
export const turn: typeof kitTurn = (parent, mat, profile, x, y, z, p = {}) => kitTurn(parent, mat, profile, x, y, z, { ...p, seg: sides(p.seg ?? 32) });

const HEX = (() => {
  const [pos, idx]: [number[], number[]] = [[], []];
  for (let i = 0; i < 6; i++) {
    const [a, b] = [(i * Math.PI) / 3, ((i + 1) * Math.PI) / 3];
    const n = pos.length / 3;
    for (const [t, h] of [[a, 0], [a, 1], [b, 1], [b, 0]] as const) pos.push(Math.sin(t), h, Math.cos(t));
    idx.push(n, n + 3, n + 2, n, n + 2, n + 1);
  }
  const n = pos.length / 3;
  for (let i = 0; i < 6; i++) pos.push(Math.sin((i * Math.PI) / 3), 1, Math.cos((i * Math.PI) / 3));
  for (let i = 1; i < 5; i++) idx.push(n, n + i, n + i + 1);
  return { pos, idx };
})();
const LAY = { x: new THREE.Matrix4().makeRotationZ(-Math.PI / 2), y: new THREE.Matrix4(), z: new THREE.Matrix4().makeRotationX(Math.PI / 2) };
/** A hexagon bolt head standing on a surface at (x, y, z) and pointing along `axis`. */
export function bolt(parent: THREE.Object3D, x: number, y: number, z: number, axis: "x" | "y" | "z", size = 0.03, dir = 1, mat: THREE.Material = mats.steel(), wear?: PartWear) {
  if (light || wide) return;
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(HEX.pos, 3));
  g.setIndex(HEX.idx);
  g.scale(size, size * 0.7, size);
  if (dir < 0) g.rotateX(Math.PI);
  g.applyMatrix4(LAY[axis]);
  g.computeVertexNormals();
  const m = new THREE.Mesh(g, mat);
  m.position.set(x, y, z);
  if (wear) m.userData.wear = wear;
  parent.add(m);
}
export const node = kitNode;
