/**
 * Copies of one thing, such as parked cars or bolts, of which the graphics card is only given those that count. The mesh
 * that the camera sees gets the ones in view. A second mesh, which shows nothing and throws the shadows, gets the ones
 * whose shadow falls where the scene has any. Nothing that could be seen is ever left out, so the picture stays the same.
 */
import * as THREE from "three";
import { culled, Watch } from "./culled";
import { shadowOnly } from "./gather";

/** The copies in one mesh: `each` in a row for every thing. */
export interface Copies {
  /** Puts copy `k` somewhere, counted over all things. */
  put(k: number, m: THREE.Matrix4): void;
  paint(k: number, color: THREE.Color): void;
}
interface Row {
  mesh: THREE.InstancedMesh;
  each: number;
  /** Where all copies are, whether or not they are drawn, and what they are painted. */
  all: Float32Array;
  tints?: Float32Array;
}
/** Whose turn it is: the camera's, or the sun's. */
const [EYE, SUN] = [0, 1] as const;
const send = (a: THREE.InstancedBufferAttribute, n: number) => {
  a.clearUpdateRanges();
  if (n) a.addUpdateRange(0, n * a.itemSize);
  a.needsUpdate = n > 0;
};

export class Sieve {
  /** Where each thing is: the middle of a ball round it, and how far the ball reaches. */
  readonly #balls: Float32Array;
  readonly #rows: [Row[], Row[]] = [[], []];
  /** The place of each thing in the meshes of either kind, or -1 while it isn't drawn. */
  readonly #places: [Int32Array, Int32Array];
  readonly #drawn: [number, number];
  readonly #keep: Uint8Array;
  readonly #watch = new Watch();
  readonly #at = new THREE.Vector3();

  /** For `count` things that hang in `group`, in whose space all their places are given. */
  constructor(
    readonly group: THREE.Object3D,
    readonly count: number,
  ) {
    const whole = () => Int32Array.from({ length: count }, (_, i) => i);
    this.#balls = new Float32Array(count * 4);
    this.#places = [whole(), whole()];
    this.#drawn = [count, count];
    this.#keep = new Uint8Array(count);
    culled.set(group, (eyes, sun) => this.#sift(eyes, sun));
  }

  /** Takes over a mesh with `each` copies in a row for every thing. One that throws a shadow leaves that to another mesh. */
  take(mesh: THREE.InstancedMesh, each = 1): Copies {
    const eye = this.#row(mesh, each, EYE);
    if (!mesh.castShadow) return this.#copies(each, [[EYE, eye]]);
    mesh.castShadow = false;
    const sun = this.#row(this.#dark(mesh.geometry, mesh.count, mesh.material), each, SUN);
    sun.all.set(eye.all);
    sun.mesh.instanceMatrix.array.set(eye.all);
    sun.mesh.position.copy(mesh.position);
    return this.#copies(each, [
      [EYE, eye],
      [SUN, sun],
    ]);
  }
  /** One shape that throws the shadow of every thing, in place of its own parts. */
  shade(shape: THREE.BufferGeometry): Copies {
    const mesh = this.#dark(shape, this.count);
    return this.#copies(1, [[SUN, this.#row(mesh, 1, SUN)]]);
  }
  /** Says where thing `i` is: nothing of it reaches further than `round` from there. */
  ball(i: number, x: number, y: number, z: number, round: number) {
    const [b, at] = [this.#balls, i * 4];
    [b[at], b[at + 1], b[at + 2], b[at + 3]] = [x, y, z, round];
  }

  #dark(shape: THREE.BufferGeometry, count: number, like?: THREE.Material | THREE.Material[]) {
    const mesh = new THREE.InstancedMesh(shape, like, count);
    mesh.name = "shadows";
    // The soft shade under a machine is worked out from what is seen of it.
    mesh.userData.noShadow = true;
    shadowOnly(mesh);
    mesh.castShadow = true;
    this.group.add(mesh);
    return mesh;
  }
  #row(mesh: THREE.InstancedMesh, each: number, kind: 0 | 1): Row {
    if (mesh.count !== this.count * each) throw Error(`${mesh.count} copies for ${this.count} things of ${each}`);
    // Its bounds would have to follow every change.
    mesh.frustumCulled = false;
    const row: Row = { mesh, each, all: Float32Array.from(mesh.instanceMatrix.array), tints: mesh.instanceColor ? Float32Array.from(mesh.instanceColor.array) : undefined };
    this.#rows[kind].push(row);
    return row;
  }
  #copies(each: number, rows: (readonly [kind: 0 | 1, row: Row])[]): Copies {
    /** The place of a copy in the mesh, or -1. */
    const spot = (kind: 0 | 1, k: number) => {
      const place = this.#places[kind][Math.floor(k / each)]!;
      return place < 0 ? -1 : place * each + (k % each);
    };
    return {
      put: (k, m) => {
        for (const [kind, row] of rows) {
          m.toArray(row.all, k * 16);
          const at = spot(kind, k);
          if (at < 0) continue;
          m.toArray(row.mesh.instanceMatrix.array, at * 16);
          send(row.mesh.instanceMatrix, this.#drawn[kind] * each);
        }
      },
      paint: (k, color) => {
        const [kind, row] = rows[0]!;
        row.tints ??= new Float32Array(this.count * each * 3).fill(1);
        row.mesh.instanceColor ??= new THREE.InstancedBufferAttribute(row.tints.slice(), 3);
        color.toArray(row.tints, k * 3);
        const at = spot(kind, k);
        if (at < 0) return;
        row.mesh.setColorAt(at, color);
        send(row.mesh.instanceColor!, this.#drawn[kind] * each);
      },
    };
  }

  /** Before each picture. */
  #sift(eyes: THREE.Camera[], sun?: THREE.DirectionalLight) {
    const [watch, at, balls, keep] = [this.#watch, this.#at, this.#balls, this.#keep];
    watch.aim(this.group, eyes, sun);
    for (const kind of [EYE, SUN] as const) {
      const rows = this.#rows[kind];
      if (!rows.length || (kind === SUN && !sun)) continue;
      const places = this.#places[kind];
      const sees = kind === SUN ? watch.lit : watch.seen;
      let [missing, wanted] = [false, 0];
      for (let i = 0; i < this.count; i++) {
        at.fromArray(balls, i * 4);
        const round = balls[i * 4 + 3]!;
        // A few more than are needed, so that a moving camera does not ask for others in every picture.
        keep[i] = sees(at, round + 1 + (kind === SUN ? 0 : 0.02 * at.distanceTo(watch.from))) ? 1 : 0;
        if (!keep[i]) continue;
        wanted++;
        if (places[i]! < 0 && !missing) missing = sees(at, round);
      }
      const drawn = this.#drawn[kind];
      const spare = drawn - wanted;
      if (!missing && spare < Math.max(2, drawn * 0.25) && (wanted || !drawn)) continue;
      let n = 0;
      for (let i = 0; i < this.count; i++) places[i] = keep[i] ? n++ : -1;
      this.#drawn[kind] = n;
      for (const { mesh, each, all, tints } of rows) {
        const [to, paints] = [mesh.instanceMatrix.array, mesh.instanceColor?.array];
        for (let i = 0; i < this.count; i++) {
          const place = places[i]!;
          if (place < 0) continue;
          to.set(all.subarray(i * each * 16, (i + 1) * each * 16), place * each * 16);
          if (tints) paints!.set(tints.subarray(i * each * 3, (i + 1) * each * 3), place * each * 3);
        }
        mesh.count = n * each;
        // The renderer passes over a mesh without copies only after it has set everything up for it.
        mesh.visible = n > 0;
        send(mesh.instanceMatrix, mesh.count);
        if (mesh.instanceColor) send(mesh.instanceColor, mesh.count);
      }
    }
  }
}

/** A group with a mesh in it whose copies stand still, and of which only those in view are drawn. */
export function sifted(mesh: THREE.InstancedMesh): THREE.Group {
  const group = new THREE.Group().add(mesh);
  const [m, ball] = [new THREE.Matrix4(), new THREE.Sphere()];
  const sieve = new Sieve(group, mesh.count);
  mesh.geometry.computeBoundingSphere();
  for (let i = 0; i < mesh.count; i++) {
    mesh.getMatrixAt(i, m);
    const { center, radius } = ball.copy(mesh.geometry.boundingSphere!).applyMatrix4(m);
    sieve.ball(i, center.x, center.y, center.z, radius);
  }
  sieve.take(mesh);
  return group;
}
