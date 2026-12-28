/**
 * How much of the light from all around the things nearby take away: the ground darkens under a tank, a wall behind a
 * shelf, a cup between two boards. The things are boxes, and for a box it can be told exactly. The share of the light that
 * comes from its direction is its view factor, by Lambert's sum along the edges of its faces, cut off at the horizon.
 */
import * as THREE from "three";

/** A box anywhere, turned any way: its middle, half its sizes, its three axes, and from how far off it hardly counts. */
export interface Block {
  at: readonly [number, number, number];
  half: readonly [number, number, number];
  /** Row by row: the direction of the box's x, y and z. */
  axes: ArrayLike<number>;
  reach: number;
}
function made(at: Block["at"], half: Block["half"], axes: ArrayLike<number>): Block {
  const [a, b] = [...half].sort((p, q) => q - p) as [number, number];
  // Seen from the ground it stands on, a box of height h and area A hides about A h / (pi d^3) at a distance d.
  const reach = Math.min(4, Math.cbrt((8 * a * a * b) / (Math.PI * 0.005))) + Math.hypot(...half);
  return { at, half, axes, reach };
}
/** A box that stands upright, turned by `yaw`. */
export function block(x: number, y: number, z: number, w: number, h: number, d: number, yaw = 0): Block {
  const [c, s] = [Math.cos(yaw), Math.sin(yaw)];
  return made([x, y, z], [w / 2, h / 2, d / 2], [c, 0, -s, 0, 1, 0, s, 0, c]);
}
/** The parts of a machine that are large enough to matter, as boxes in the frame of `root`. A round one counts with the box of its own cross-section. */
export function blocksOf(root: THREE.Object3D, least = 0.045): Block[] {
  root.updateMatrixWorld(true);
  const inverse = root.matrixWorld.clone().invert();
  const [m, size, middle, scale] = [new THREE.Matrix4(), new THREE.Vector3(), new THREE.Vector3(), new THREE.Vector3()];
  const all: Block[] = [];
  root.traverse((o) => {
    const mesh = o as THREE.Mesh;
    if (!mesh.isMesh || mesh.userData.noShadow) return;
    const g = mesh.geometry;
    if (!g.boundingBox) g.computeBoundingBox();
    g.boundingBox!.getSize(size);
    g.boundingBox!.getCenter(middle);
    if (g.type === "CylinderGeometry" || g.type === "LatheGeometry") {
      const pair = (["x", "y", "z"] as const).filter((a, _, [x, y, z]) => (a === x ? [y, z] : a === y ? [x, z] : [x, y]).some((b) => Math.abs(size[a] - size[b!]) < 0.02 * size[a]));
      if (pair.length === 2) for (const a of pair) size[a] *= Math.sqrt(Math.PI) / 2;
    }
    m.multiplyMatrices(inverse, mesh.matrixWorld);
    size.multiply(scale.setFromMatrixScale(m));
    const [a, b] = size.toArray().sort((p, q) => q - p) as [number, number, number];
    if (b < least || a * b < 0.004) return;
    middle.applyMatrix4(m);
    const e = m.elements;
    const axes = [0, 1, 2].flatMap((i) => [0, 1, 2].map((k) => e[i * 4 + k]! / (scale.getComponent(i) || 1)));
    all.push(made([middle.x, middle.y, middle.z], [size.x / 2, size.y / 2, size.z / 2], axes));
  });
  return all;
}
/** The same blocks where their machine stands. */
export function moved(all: readonly Block[], x: number, y: number, z: number): Block[] {
  return all.map((b) => ({ ...b, at: [b.at[0] + x, b.at[1] + y, b.at[2] + z] }));
}

const [q, m] = [new Float64Array(3), new Float64Array(3)];
/** Corners of a face as seen from the point, x, y, z and height over the horizon each, and the same after cutting. */
const [face, cut] = [new Float64Array(16), new Float64Array(24)];
/**
 * The share of the light from all around that a block hides from the point (x, y, z), whose surface faces (nx, ny, nz).
 * `within` is what counts for a point inside of it.
 */
export function hidden(b: Block, x: number, y: number, z: number, nx: number, ny: number, nz: number, within: number): number {
  // A hair in front of the surface, so that what touches it counts.
  const [dx, dy, dz] = [x + nx * 0.002 - b.at[0], y + ny * 0.002 - b.at[1], z + nz * 0.002 - b.at[2]];
  if (dx * dx + dy * dy + dz * dz > b.reach * b.reach) return 0;
  const { axes, half } = b;
  let out = 0;
  for (let i = 0; i < 3; i++) {
    q[i] = axes[i * 3]! * dx + axes[i * 3 + 1]! * dy + axes[i * 3 + 2]! * dz;
    m[i] = axes[i * 3]! * nx + axes[i * 3 + 1]! * ny + axes[i * 3 + 2]! * nz;
    if (Math.abs(q[i]!) > half[i]!) out++;
  }
  if (!out) return within;
  let sum = 0;
  for (let a = 0; a < 3; a++) {
    if (Math.abs(q[a]!) <= half[a]!) continue;
    const side = Math.sign(q[a]!);
    const [u, v] = [(a + 1) % 3, (a + 2) % 3];
    let up = 0;
    for (let i = 0; i < 4; i++) {
      const k = i * 4;
      face[k + a] = side * half[a]! - q[a]!;
      face[k + u] = (i === 1 || i === 2 ? half[u]! : -half[u]!) - q[u]!;
      face[k + v] = (i > 1 ? half[v]! : -half[v]!) - q[v]!;
      face[k + 3] = face[k]! * m[0]! + face[k + 1]! * m[1]! + face[k + 2]! * m[2]!;
      if (face[k + 3]! > 0) up++;
    }
    if (!up) continue;
    let corners = 0;
    let shape = face;
    if (up === 4) corners = 4;
    else {
      shape = cut;
      for (let i = 0; i < 4; i++) {
        const [k, l] = [i * 4, ((i + 1) % 4) * 4];
        const [h0, h1] = [face[k + 3]!, face[l + 3]!];
        if (h0 > 0) for (let j = 0, to = corners++ * 4; j < 3; j++) cut[to + j] = face[k + j]!;
        if (h0 > 0 !== h1 > 0) for (let j = 0, to = corners++ * 4, t = h0 / (h0 - h1); j < 3; j++) cut[to + j] = face[k + j]! + t * (face[l + j]! - face[k + j]!);
      }
    }
    let turned = 0;
    for (let i = 0; i < corners; i++) {
      const [k, l] = [i * 4, ((i + 1) % corners) * 4];
      const [ax, ay, az, bx, by, bz] = [shape[k]!, shape[k + 1]!, shape[k + 2]!, shape[l]!, shape[l + 1]!, shape[l + 2]!];
      const [cx, cy, cz] = [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx];
      const long = Math.sqrt(cx * cx + cy * cy + cz * cz);
      if (long > 1e-12) turned += (Math.atan2(long, ax * bx + ay * by + az * bz) * (cx * m[0]! + cy * m[1]! + cz * m[2]!)) / long;
    }
    sum += Math.abs(turned);
  }
  return Math.min(1, sum / (2 * Math.PI));
}
/** What things take away they give back in part, for light falls on them too. */
const LOST = 0.8;
/** The share of the light from all around that still comes to a point past all the blocks. Where one stands before another both count, as if by chance. */
export function open(all: readonly Block[], x: number, y: number, z: number, nx: number, ny: number, nz: number, within: number): number {
  let left = 1;
  for (const b of all) left *= 1 - hidden(b, x, y, z, nx, ny, nz, within);
  return 1 - LOST * (1 - left);
}
/** A flat piece of ground or wall: a corner, both its sides, and where it faces, m. */
export interface Sheet {
  from: readonly [number, number, number];
  along: readonly [number, number, number];
  up: readonly [number, number, number];
  faces: readonly [number, number, number];
}
/** How far a point is from a block, m. */
function apart(b: Block, x: number, y: number, z: number): number {
  const [dx, dy, dz] = [x - b.at[0], y - b.at[1], z - b.at[2]];
  let sum = 0;
  for (let i = 0; i < 3; i++) sum += Math.max(0, Math.abs(b.axes[i * 3]! * dx + b.axes[i * 3 + 1]! * dy + b.axes[i * 3 + 2]! * dz) - b.half[i]!) ** 2;
  return Math.sqrt(sum);
}
/** Dots between two points that are always worked out. */
const WIDE = 4;
/** Pictures of how open each sheet is, one above the other in one texture, `dots` wide and each `high`. Where nothing stands close the light changes slowly, and what lies between four points is drawn from them. */
export function* openInSteps(sheets: readonly Sheet[], all: readonly Block[], dots: number, high: number): Generator<void, THREE.DataTexture> {
  const data = new Uint8Array(dots * high * sheets.length);
  const [cols, rows] = [dots, high].map((n) => Math.ceil((n - 1) / WIDE)) as [number, number];
  const node = (i: number, n: number) => Math.min(i * WIDE, n - 1);
  let work = 0;
  for (const [n, { from, along, up, faces }] of sheets.entries()) {
    const spot = (k: 0 | 1 | 2, i: number, j: number) => from[k] + (along[k] * (i + 0.5)) / dots + (up[k] * (j + 0.5)) / high;
    const [nx, ny, nz] = faces;
    const value = (near: readonly Block[], i: number, j: number) => {
      work += near.length + 1;
      return open(near, spot(0, i, j), spot(1, i, j), spot(2, i, j), nx, ny, nz, 1);
    };
    const cell = (WIDE / 2) * (Math.hypot(...along) / dots + Math.hypot(...up) / high);
    const nodes = new Float32Array((cols + 1) * (rows + 1));
    for (let r = 0; r <= rows; r++)
      for (let c = 0; c <= cols; c++) {
        nodes[r * (cols + 1) + c] = value(all, node(c, dots), node(r, high));
        if (work > 6000) yield void (work = 0);
      }
    for (let r = 0; r < rows; r++)
      for (let c = 0; c < cols; c++) {
        const [i0, i1, j0, j1] = [node(c, dots), node(c + 1, dots), node(r, high), node(r + 1, high)];
        const at = r * (cols + 1) + c;
        const [p, q, s, t] = [nodes[at]!, nodes[at + 1]!, nodes[at + cols + 1]!, nodes[at + cols + 2]!];
        const [i, j] = [(i0 + i1) / 2, (j0 + j1) / 2];
        const [x, y, z] = [spot(0, i, j), spot(1, i, j), spot(2, i, j)];
        const flat = Math.max(p, q, s, t) - Math.min(p, q, s, t) < 0.07 && !all.some((b) => apart(b, x, y, z) < cell + 0.06);
        const near = flat ? all : all.filter((b) => Math.hypot(x - b.at[0], y - b.at[1], z - b.at[2]) < b.reach + cell);
        for (let j = j0; j <= j1; j++)
          for (let i = i0; i <= i1; i++) {
            const [u, v] = [(i - i0) / (i1 - i0), (j - j0) / (j1 - j0)];
            const light = flat ? (p * (1 - u) + q * u) * (1 - v) + (s * (1 - u) + t * u) * v : value(near, i, j);
            data[(n * high + j) * dots + i] = Math.round(255 * light);
          }
        if (work > 6000) yield void (work = 0);
      }
  }
  const t = new THREE.DataTexture(data, dots, high * sheets.length, THREE.RedFormat, THREE.UnsignedByteType);
  t.unpackAlignment = 1;
  t.minFilter = t.magFilter = THREE.LinearFilter;
  t.needsUpdate = true;
  return t;
}
