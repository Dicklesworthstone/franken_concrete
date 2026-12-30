/**
 * Draws machines in fewer calls without changing how they look: meshes of one material that never move against each other
 * become one mesh, also across machines. `fuse.ts` goes further, for views from afar.
 */
import * as THREE from "three";
import { mergeGeometries, mergeVertices } from "three/addons/utils/BufferGeometryUtils.js";
import { still } from "./still";

export interface Restless {
  /** Nodes that turn, slide, or come and go. */
  moving: Set<THREE.Object3D>;
  /** Meshes whose own points move, such as ropes and hoses, or whose copies do. */
  bending: Set<THREE.Object3D>;
}
const print = (m: THREE.Mesh) => {
  const all = m instanceof THREE.InstancedMesh ? m.instanceMatrix.array : m.geometry.getAttribute("position").array;
  return Array.from({ length: 24 }, (_, i) => all[Math.floor(((i + 0.5) / 24) * all.length)]!.toFixed(4)).join();
};
/** Finds what `shake` changes in a machine, and puts it back with `rest`. */
export function restless(root: THREE.Object3D, shake: () => void, rest: () => void): Restless {
  const before = new Map<THREE.Object3D, { matrix: THREE.Matrix4; visible: boolean; print?: string }>();
  root.updateMatrixWorld(true);
  root.traverse((o) => void before.set(o, { matrix: o.matrix.clone(), visible: o.visible, print: o instanceof THREE.Mesh ? print(o) : undefined }));
  shake();
  root.updateMatrixWorld(true);
  const found: Restless = { moving: new Set(), bending: new Set() };
  root.traverse((o) => {
    const was = before.get(o);
    if (!was || !was.matrix.equals(o.matrix) || was.visible !== o.visible) found.moving.add(o);
    if (o instanceof THREE.Mesh && was?.print !== print(o)) found.bending.add(o);
  });
  rest();
  root.updateMatrixWorld(true);
  return found;
}

interface Lot {
  part: THREE.Object3D;
  first: THREE.Mesh;
  pieces: THREE.BufferGeometry[];
  from: THREE.Mesh[];
}
/** Copies of a part are only written out while that stays below this many points. */
const MOST = 60_000;

/** Merges what can be merged under `root`, a little at a time. Nothing may move or draw it until that is done. */
export function* gathering(root: THREE.Object3D, { moving, bending }: Restless): Generator<void> {
  root.updateMatrixWorld(true);
  const lots = new Map<string, Lot>();
  const all: THREE.Mesh[] = [];
  // A figure with bones stays whole: its points move with them, whether or not anything was seen to bend.
  root.traverseVisible((o) => void (o instanceof THREE.Mesh && !(o instanceof THREE.SkinnedMesh) && !bending.has(o) && all.push(o)));
  const [m, one] = [new THREE.Matrix4(), new THREE.Matrix4()];
  for (const o of all) {
    const points = o.geometry.getAttribute("position").count;
    const many = o instanceof THREE.InstancedMesh ? (o as THREE.InstancedMesh) : undefined;
    const copies = many?.count ?? 1;
    if (Array.isArray(o.material) || (copies > 1 && copies * points > MOST) || many?.instanceColor || o.geometry.morphAttributes.position) continue;
    let part: THREE.Object3D = o;
    while (part !== root && !moving.has(part)) part = part.parent!;
    const names = Object.keys(o.geometry.attributes).sort();
    const key = [part.uuid, o.material.uuid, names.join(), o.castShadow].join();
    const lot: Lot = lots.get(key) ?? { part, first: o, pieces: [], from: [] };
    lots.set(key, lot);
    lot.from.push(o);
    m.copy(part.matrixWorld).invert().multiply(o.matrixWorld);
    // The renderer turns a mirrored mesh's faces round by itself. Once merged they have to be turned here.
    const flipped = m.determinant() < 0;
    for (let k = 0; k < copies; k++) {
      const g = o.geometry.clone();
      if (!g.index) g.setIndex(Array.from({ length: points }, (_, i) => i));
      if (!(g.index!.array instanceof Uint32Array)) g.setIndex(new THREE.BufferAttribute(new Uint32Array(g.index!.array), 1));
      many?.getMatrixAt(k, one);
      g.applyMatrix4(many ? one.premultiply(m) : m);
      if (flipped) (g.index!.array as Uint32Array).reverse();
      lot.pieces.push(g);
    }
    yield;
  }
  for (const { part, first, pieces, from } of lots.values()) {
    if (from.length < 2) continue;
    const g = mergeGeometries(pieces);
    // Meshes that number or pack their points in different ways stay as they are.
    if (!g) continue;
    const mesh = new THREE.Mesh(still(g), first.material);
    mesh.castShadow = first.castShadow;
    mesh.receiveShadow = first.receiveShadow;
    for (const o of from) o.removeFromParent();
    part.add(mesh);
    yield;
  }
}

export const copiesOf = (o: THREE.Mesh) => (o instanceof THREE.InstancedMesh ? o.count : 1);
/** Where copy `k` of a mesh stands. */
export const copyAt = (o: THREE.Mesh, k: number, into: THREE.Matrix4) => {
  if (o instanceof THREE.InstancedMesh) o.getMatrixAt(k, into);
  else into.identity();
  return into;
};
/** Everything that throws a shadow in a model, as one shape without any paint. */
export function* silhouette(root: THREE.Object3D): Generator<void, THREE.BufferGeometry> {
  root.updateMatrixWorld(true);
  const pieces: THREE.BufferGeometry[] = [];
  const meshes: THREE.Mesh[] = [];
  root.traverseVisible((o) => void (o instanceof THREE.Mesh && o.castShadow && meshes.push(o)));
  const own = new THREE.Matrix4();
  for (const o of meshes) {
    const bare = new THREE.BufferGeometry().setAttribute("position", o.geometry.getAttribute("position")).setIndex(o.geometry.index);
    // Points that only differed in their paint or the way they face are one here.
    const one = mergeVertices(bare, 1e-5);
    for (let k = 0; k < copiesOf(o); k++) pieces.push(one.clone().applyMatrix4(copyAt(o, k, own).premultiply(o.matrixWorld)));
    yield;
  }
  return mergeGeometries(pieces);
}

/** What throws shadows is drawn from the side away from the sun, so what is open to both sides has to say so. */
const SHADOWS = [THREE.FrontSide, THREE.BackSide, THREE.DoubleSide].map((side) => new THREE.MeshBasicMaterial({ name: "shadows", colorWrite: false, depthWrite: false, side }));
const shadowOf = (like?: THREE.Material | THREE.Material[]) => SHADOWS.find((s) => s.side === ([like].flat()[0]?.side ?? THREE.FrontSide))!;
const nothing = () => {};
let range = Infinity;
/** Leaves a mesh out of the picture, where it costs nothing, and keeps its shadow. Its own `skin` brings it back. */
export function shadowOnly(mesh: THREE.Mesh, skin?: THREE.Material | THREE.Material[]) {
  mesh.material = skin ?? shadowOf(mesh.material);
  // Only the picture calls these two. The renderer skips a mesh with less than nothing to draw.
  mesh.onBeforeRender = skin ? nothing : (_r, _s, _c, g) => ([range, g.drawRange.count] = [g.drawRange.count, -1]);
  mesh.onAfterRender = skin ? nothing : (_r, _s, _c, g) => (g.drawRange.count = range);
}

/** Who throws the shadow of a detailed model: its own parts, a plain body in their place, or nobody. */
export type Shadows = "own" | "plain" | "none";
/** Lets `plain`, one shape in the model's own space, throw its shadow while the model is too far off for anybody to tell. */
export function understudy(model: THREE.Object3D, plain: THREE.BufferGeometry): (who: Shadows) => void {
  const own: THREE.Object3D[] = [];
  model.traverse((o) => void (o.castShadow && own.push(o)));
  const stand = new THREE.Mesh(plain);
  stand.name = "shadows";
  stand.userData.noShadow = true;
  shadowOnly(stand);
  stand.castShadow = true;
  stand.visible = false;
  model.add(stand);
  let now: Shadows = "own";
  return (who) => {
    if (who === now) return;
    now = who;
    stand.visible = who === "plain";
    for (const o of own) o.castShadow = who === "own";
  };
}
