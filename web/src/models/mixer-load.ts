/**
 * The concrete in a drum that has been sawn through square to its axis: the face the saw left, the surface behind it as
 * far as the head, and the stones in both. Its shape comes from a field, the share of each cell of a square across the
 * drum that concrete fills. The same square serves every station: turned as far as the fins have wound there, and moved
 * up or down with the level, because the drum leans and concrete lies level.
 *
 * Everything is in the frame of the drum's axis, which mixer-drum.ts describes: x to the driver's left, z = -s.
 */
import * as THREE from "three";
import { concrete, looks, plain, stoneShape } from "./cubic";
import { rng } from "./kit";
import { finAt, wound } from "./mixer-drum";
import { DRUM, heldBelow, levelOf, radiusAt } from "./mixer-size";
import type { Detail } from "./pump-parts";

/** Concrete across the drum, on a square of cells round its axis, row by row from the lowest, x rising along a row. */
export interface Filled {
  /** Cells along a side, and the side of a cell in metres. */
  side: number;
  cell: number;
  /** Radius of the drum it was worked out for, and how far over the axis its load would lie level, m. */
  radius: number;
  up: number;
  /** Share of each cell that is concrete while a fin stands at this angle. Read it at once: the next call moves it. */
  fill(fin: number): Float32Array;
  /** How fast the concrete there moves against the drum, x and y for each cell, m/s. Nothing while it lies still. */
  flow?(fin: number): Float32Array;
  /** How fast the drum turns, rad/s. */
  spin: number;
}

const [sin, cos] = [Math.sin(DRUM.tilt), Math.cos(DRUM.tilt)];
/** How far over the axis a level surface lies at `s`, square to it. */
const over = (level: number, s: number) => (level - DRUM.head[0] - s * sin) / cos;
/** Where the middle of a load lies along the axis, and how far over the axis it lies level there. */
export function middleOf(volume: number): { at: number; level: number; up: number } {
  const level = levelOf(volume);
  const at = heldBelow(level).along;
  return { at, level, up: over(level, at) };
}

/** A load at rest, its surface leaning up towards the driver's left by `climb` radians. */
export function resting(volume: number, climb = 0): Filled {
  const { at, up } = middleOf(volume);
  const [side, radius] = [44, radiusAt(at)];
  const cell = (2 * radius) / (side - 4);
  const [c, s] = [Math.cos(climb), Math.sin(climb)];
  const mid = (side - 1) / 2;
  const cells = Float32Array.from({ length: side * side }, (_, i) => {
    const [x, y] = [((i % side) - mid) * cell, (Math.floor(i / side) - mid) * cell];
    return Math.min(1, Math.max(0, 0.5 + (up + x * s - y * c) / cell));
  });
  return { side, cell, radius, up, fill: () => cells, spin: 0 };
}

export interface Load {
  /** Stands still on the axis. */
  group: THREE.Group;
  /** Turns with the drum. */
  turning: THREE.Group;
  /** Draws `volume` m³ up to the cut at `s` in a drum that has turned this far. */
  set(volume: number, cut: number, turn: number, f: Filled): void;
  /** Carries the stones along for some seconds, after `set`. */
  drift(seconds: number): void;
}

/** Between two stations, m. */
const STEP = 0.05;
/** Concrete stops this far inside the shell, m. */
const SKIN = 0.004;
const FADE = 0.35;

/** Fresh concrete, trimmed where it meets the shell. */
function trimmed(): THREE.MeshStandardMaterial {
  const wet = concrete("fresh");
  const m = wet.clone();
  m.onBeforeCompile = (s, renderer) => {
    wet.onBeforeCompile(s, renderer);
    s.vertexShader = `attribute float past;\nvarying float vPast;\n${s.vertexShader}`.replace("#include <begin_vertex>", "#include <begin_vertex>\nvPast = past;");
    s.fragmentShader = `varying float vPast;\n${s.fragmentShader}`.replace("#include <clipping_planes_fragment>", "#include <clipping_planes_fragment>\nif (vPast > 0.0) discard;");
  };
  m.customProgramCacheKey = () => `${wet.customProgramCacheKey()} trimmed`;
  return m;
}

/** A geometry whose points are written anew for every picture. */
class Sheet {
  readonly at: Float32Array;
  /** How far each point lies beyond the shell, m. */
  readonly past: Float32Array;
  readonly out: Float32Array;
  readonly index: Uint32Array;
  readonly mesh: THREE.Mesh;
  points = 0;
  corners = 0;
  constructor(most: number, material: THREE.Material) {
    this.at = new Float32Array(most * 3);
    this.out = new Float32Array(most * 3);
    this.past = new Float32Array(most);
    this.index = new Uint32Array(most * 6);
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.BufferAttribute(this.at, 3).setUsage(THREE.DynamicDrawUsage));
    g.setAttribute("normal", new THREE.BufferAttribute(this.out, 3).setUsage(THREE.DynamicDrawUsage));
    g.setAttribute("past", new THREE.BufferAttribute(this.past, 1).setUsage(THREE.DynamicDrawUsage));
    // Its grain is that of the place in the drum.
    g.setAttribute("rest", g.getAttribute("position"));
    plain(g);
    g.setIndex(new THREE.BufferAttribute(this.index, 1).setUsage(THREE.DynamicDrawUsage));
    this.mesh = new THREE.Mesh(g, material);
    this.mesh.frustumCulled = false;
    this.mesh.receiveShadow = true;
  }
  clear() {
    this.points = this.corners = 0;
  }
  get full() {
    return (this.points + 8) * 3 > this.at.length;
  }
  point(x: number, y: number, z: number, past = 0) {
    const i = this.points * 3;
    this.past[this.points] = past;
    this.at[i] = x;
    this.at[i + 1] = y;
    this.at[i + 2] = z;
    return this.points++;
  }
  tri(a: number, b: number, c: number) {
    this.index[this.corners++] = a;
    this.index[this.corners++] = b;
    this.index[this.corners++] = c;
  }
  /** Sends off what was written. */
  done() {
    const g = this.mesh.geometry;
    for (const name of ["position", "normal", "past"]) {
      const a = g.getAttribute(name) as THREE.BufferAttribute;
      a.clearUpdateRanges();
      a.addUpdateRange(0, this.points * a.itemSize);
      a.needsUpdate = true;
    }
    g.index!.clearUpdateRanges();
    g.index!.addUpdateRange(0, this.corners);
    g.index!.needsUpdate = true;
    g.setDrawRange(0, this.corners);
  }
  /** Normals that lean with all the triangles round a point. */
  smooth() {
    const { at, out, index } = this;
    out.fill(0, 0, this.points * 3);
    for (let i = 0; i < this.corners; i += 3) {
      const [a, b, c] = [index[i]! * 3, index[i + 1]! * 3, index[i + 2]! * 3];
      const [ux, uy, uz] = [at[b]! - at[a]!, at[b + 1]! - at[a + 1]!, at[b + 2]! - at[a + 2]!];
      const [vx, vy, vz] = [at[c]! - at[a]!, at[c + 1]! - at[a + 1]!, at[c + 2]! - at[a + 2]!];
      const [nx, ny, nz] = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
      for (const p of [a, b, c]) {
        out[p]! += nx;
        out[p + 1]! += ny;
        out[p + 2]! += nz;
      }
    }
    for (let i = 0; i < this.points * 3; i += 3) {
      const l = Math.hypot(out[i]!, out[i + 1]!, out[i + 2]!) || 1;
      out[i]! /= l;
      out[i + 1]! /= l;
      out[i + 2]! /= l;
    }
  }
}

/** Paste clings to a stone that comes out of the mix, so its color lies between its own and the paste's. */
const PASTE = 0.26;
const tone = (look: readonly number[], i: number) => (i < 3 ? look[i]! * 0.6 + PASTE * 0.4 : look[i]!);
/** Stones that come and go: each has a place, and fades out and in again somewhere else when its time is up. */
class Gravel {
  readonly group = new THREE.Group();
  readonly x: Float32Array;
  readonly y: Float32Array;
  /** How wide each is, m. */
  readonly size: Float32Array;
  readonly left: Float32Array;
  readonly age: Float32Array;
  private readonly base: Float32Array;
  private readonly sets: THREE.InstancedMesh[];
  constructor(readonly count: number, shapes: number, flat: number, seed: number, material: THREE.Material) {
    const r = rng(seed);
    [this.x, this.y, this.size, this.left, this.age] = Array.from({ length: 5 }, () => new Float32Array(count)) as [Float32Array, Float32Array, Float32Array, Float32Array, Float32Array];
    this.base = new Float32Array(count * 9);
    const m = new THREE.Matrix4();
    const q = new THREE.Quaternion();
    for (let i = 0; i < count; i++) {
      // More small ones than large, from 11 to 38 mm.
      const size = (this.size[i] = 0.011 * (0.038 / 0.011) ** (r() ** 1.7));
      q.set(r() - 0.5, r() - 0.5, r() - 0.5, r() - 0.5).normalize();
      m.makeRotationFromQuaternion(q);
      const e = m.elements;
      // Pressed flat towards the face they lie in.
      for (let k = 0; k < 3; k++) this.base.set([e[k * 4]! * size, e[k * 4 + 1]! * size, e[k * 4 + 2]! * size * flat], i * 9 + k * 3);
    }
    this.sets = Array.from({ length: shapes }, (_, k) => {
      const own = Math.ceil((count - k) / shapes);
      const g = plain(stoneShape(k * 5 + 2));
      g.setAttribute("stone", new THREE.InstancedBufferAttribute(Float32Array.from({ length: own * 4 }, (_, i) => tone(looks(k + shapes * Math.floor(i / 4), seed), i % 4)), 4));
      const mesh = new THREE.InstancedMesh(g, material, own);
      mesh.instanceMatrix.setUsage(THREE.DynamicDrawUsage);
      mesh.frustumCulled = false;
      mesh.receiveShadow = true;
      this.group.add(mesh);
      return mesh;
    });
  }
  /** Puts stone `i` here, rolled by `roll` about the axis. `shown` 0 hides it. */
  put(i: number, x: number, y: number, z: number, shown: number, roll = 0) {
    const mesh = this.sets[i % this.sets.length]!;
    const a = mesh.instanceMatrix.array as Float32Array;
    const [o, b] = [Math.floor(i / this.sets.length) * 16, i * 9];
    const [c, s] = roll ? [Math.cos(roll) * shown, Math.sin(roll) * shown] : [shown, 0];
    for (let k = 0; k < 3; k++) {
      const [p, q] = [this.base[b + k * 3]!, this.base[b + k * 3 + 1]!];
      a[o + k * 4] = p * c - q * s;
      a[o + k * 4 + 1] = p * s + q * c;
      a[o + k * 4 + 2] = this.base[b + k * 3 + 2]! * shown;
    }
    a[o + 12] = x;
    a[o + 13] = y;
    a[o + 14] = z;
    a[o + 15] = 1;
  }
  done() {
    for (const m of this.sets) m.instanceMatrix.needsUpdate = true;
  }
}

export function makeLoad(d: Detail): Load {
  const [group, turning] = [new THREE.Group(), new THREE.Group()];
  const top = new Sheet(d.fine ? 16000 : 8000, trimmed());
  const face = new Sheet(d.fine ? 24000 : 14000, concrete("sawn", { tint: "#b4babf", coarse: true }));
  turning.add(top.mesh, face.mesh);

  /* Red where the saw went through steel: the shell and the two fins. */
  const steel = new THREE.MeshStandardMaterial({ color: "#c8281a", roughness: 0.45, side: THREE.DoubleSide });
  const ring = new THREE.Mesh(new THREE.BufferGeometry(), steel);
  turning.add(ring);
  let sawn = -1;
  const saw = (s: number) => {
    if (Math.abs(s - sawn) < 1e-4) return;
    sawn = s;
    const shape = new THREE.RingGeometry(radiusAt(s) - 0.002, radiusAt(s) + DRUM.shell + 0.004, 128, 1);
    const at = [...(shape.getAttribute("position").array as Float32Array)];
    // Seen from behind, the ring's own triangles run the wrong way round.
    const index = [...shape.index!.array].reverse();
    for (let k = 0; k < DRUM.fins.n; k++) {
      const [foot, tip] = [finAt(k, s, 0), finAt(k, s, 1)];
      const across = tip.clone().sub(foot).setZ(0).normalize();
      const n = at.length / 3;
      for (const p of [foot, tip]) for (const w of [-0.005, 0.005]) at.push(p.x - across.y * w, p.y + across.x * w, 0);
      index.push(n, n + 1, n + 3, n, n + 3, n + 2);
    }
    ring.geometry.dispose();
    ring.geometry = new THREE.BufferGeometry();
    ring.geometry.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
    ring.geometry.setAttribute("normal", new THREE.Float32BufferAttribute(at.map((_, i) => (i % 3 === 2 ? -1 : 0)), 3));
    ring.geometry.setIndex(index);
    ring.position.z = -s - 0.0035;
  };

  /* Stones in the face, in the drum's frame, and stones on the surface, in the axis's. */
  const rock = concrete("sawn");
  const inFace = new Gravel(d.fine ? 4600 : 2400, d.fine ? 6 : 3, 0.26, 41, rock);
  const onTop = new Gravel(d.fine ? 900 : 260, 3, 1, 42, rock);
  // Concrete cannot be squeezed, so its stones stay evenly spread: where they crowd, some go and turn up elsewhere.
  const PLOT = 0.16;
  const crowd = new Uint16Array(24 * 24);
  const plotOf = (x: number, y: number) => (Math.floor(y / PLOT) + 12) * 24 + Math.floor(x / PLOT) + 12;
  const along = new Float32Array(onTop.count);
  const rolled = new Float32Array(onTop.count);
  turning.add(inFace.group);
  group.add(onTop.group);
  const chance = rng(77);

  let now: { cut: number; turn: number; level: number; f: Filled } | undefined;
  let [grid, tops, ids] = [new Float32Array(0), new Float32Array(0), new Int32Array(0)];
  let [stations, side] = [0, 0];
  const placeOf = (i: number) => 0.02 + i * STEP;

  /** The field at a place of the station whose level lies `shift` higher than the field's own. Beyond the drum it reads as at the shell. */
  const sample = (a: Float32Array, f: Filled, x: number, y: number) => {
    const most = f.radius - 0.8 * f.cell;
    const far = Math.sqrt(x * x + y * y);
    const k = far > most ? most / far : 1;
    const [u, v] = [(x * k) / f.cell + (f.side - 1) / 2, (y * k) / f.cell + (f.side - 1) / 2];
    const [j, i] = [Math.floor(u), Math.floor(v)];
    const [p, q, o] = [u - j, v - i, i * f.side + j];
    return (a[o]! * (1 - p) + a[o + 1]! * p) * (1 - q) + (a[o + f.side]! * (1 - p) + a[o + f.side + 1]! * p) * q;
  };

  /**
   * The surface between the head and the cut: a point in every cell it goes through, joined to its neighbours. The grid
   * winds along the drum with the fins, so that what clings to a fin at one station meets what clings to it at the next.
   */
  const skin = (level: number, cut: number, turn: number, f: Filled) => {
    const n = f.side;
    const c = f.cell;
    const mid = (n - 1) / 2;
    const count = Math.ceil(cut / STEP) + 2;
    if (grid.length < count * n * n || side !== n) {
      grid = new Float32Array(count * n * n);
      ids = new Int32Array(count * n * n);
      tops = new Float32Array(count * n);
    }
    [stations, side] = [count, n];
    for (let i = 0; i < count; i++) {
      const s = placeOf(i);
      const r = Math.max(radiusAt(Math.max(0, s - STEP)), radiusAt(s), radiusAt(s + STEP)) + 1.6 * c;
      const shift = over(level, s) - f.up;
      const fin = turn + wound(s);
      const a = f.fill(fin);
      const [cf, sf] = [Math.cos(fin), Math.sin(fin)];
      for (let k = 0; k < n; k++)
        for (let j = 0; j < n; j++) {
          const [x, y] = [(j - mid) * c, (k - mid) * c];
          grid[(i * n + k) * n + j] = x * x + y * y > r * r ? -1 : sample(a, f, x * cf - y * sf, x * sf + y * cf - shift);
        }
      // Where the surface is highest over every place across the drum, for the stones that lie on it.
      const rim = radiusAt(s);
      for (let j = 0; j < n; j++) {
        tops[i * n + j] = -9;
        const x = (j - mid) * c;
        if (Math.abs(x) >= rim) continue;
        const high = Math.sqrt(rim * rim - x * x);
        let above = sample(a, f, x, high - shift);
        for (let y = high - c; y > -high; y -= c) {
          const here = sample(a, f, x, y - shift);
          if (here >= 0.5) {
            if (above < 0.5) tops[i * n + j] = y + (c * (here - 0.5)) / (here - above);
            break;
          }
          above = here;
        }
      }
    }
    const layer = n * n;
    ids.fill(-1, 0, count * layer);
    top.clear();
    const step = [layer, 1, n];
    for (let i = 0; i + 1 < count; i++)
      for (let k = 0; k + 1 < n; k++)
        for (let j = 0; j + 1 < n; j++) {
          const o = i * layer + k * n + j;
          const [v0, v1, v2, v3] = [grid[o]!, grid[o + 1]!, grid[o + n]!, grid[o + n + 1]!];
          const [w0, w1, w2, w3] = [grid[o + layer]!, grid[o + layer + 1]!, grid[o + layer + n]!, grid[o + layer + n + 1]!];
          const inside = +(v0 >= 0.5) + +(v1 >= 0.5) + +(v2 >= 0.5) + +(v3 >= 0.5) + +(w0 >= 0.5) + +(w1 >= 0.5) + +(w2 >= 0.5) + +(w3 >= 0.5);
          if (inside === 0 || inside === 8 || top.full) continue;
          if (v0 < 0 || v1 < 0 || v2 < 0 || v3 < 0 || w0 < 0 || w1 < 0 || w2 < 0 || w3 < 0) continue;
          let [x, y, z, m] = [0, 0, 0, 0];
          const cross = (a: number, b: number, ax: number, ay: number, az: number, axis: number) => {
            if (a >= 0.5 === b >= 0.5) return;
            const t = (0.5 - a) / (b - a);
            x += ax + (axis === 0 ? t : 0);
            y += ay + (axis === 1 ? t : 0);
            z += az + (axis === 2 ? t : 0);
            m++;
          };
          cross(v0, v1, 0, 0, 0, 0);
          cross(v2, v3, 0, 1, 0, 0);
          cross(w0, w1, 0, 0, 1, 0);
          cross(w2, w3, 0, 1, 1, 0);
          cross(v0, v2, 0, 0, 0, 1);
          cross(v1, v3, 1, 0, 0, 1);
          cross(w0, w2, 0, 0, 1, 1);
          cross(w1, w3, 1, 0, 1, 1);
          cross(v0, w0, 0, 0, 0, 2);
          cross(v1, w1, 1, 0, 0, 2);
          cross(v2, w2, 0, 1, 0, 2);
          cross(v3, w3, 1, 1, 0, 2);
          const s = placeOf(i + z / m);
          const [px, py] = [(j + x / m - mid) * c, (k + y / m - mid) * c];
          const [cw, sw] = [Math.cos(wound(s)), Math.sin(wound(s))];
          ids[o] = top.point(px * cw - py * sw, px * sw + py * cw, -s, Math.hypot(px, py) - radiusAt(s) + SKIN);
        }
    // One square for every edge of the grid that the surface goes through, seen from the empty side.
    for (let i = 0; i + 1 < count; i++)
      for (let k = 0; k + 1 < n; k++)
        for (let j = 0; j + 1 < n; j++) {
          const o = i * layer + k * n + j;
          if (ids[o]! < 0) continue;
          const here = grid[o]! >= 0.5;
          for (let axis = 0; axis < 3; axis++) {
            if (grid[o + step[axis]!]! >= 0.5 === here) continue;
            const [u, v] = [step[(axis + 1) % 3]!, step[(axis + 2) % 3]!];
            if (o < u + v) continue;
            const [p, q, r, s] = [ids[o]!, ids[o - u]!, ids[o - u - v]!, ids[o - v]!];
            if (q < 0 || r < 0 || s < 0 || Math.min(top.past[p]!, top.past[q]!, top.past[r]!, top.past[s]!) > 0) continue;
            // The grid's first axis runs against z, so its squares turn the other way round.
            if (here) {
              top.tri(p, r, q);
              top.tri(p, s, r);
            } else {
              top.tri(p, q, r);
              top.tri(p, r, s);
            }
          }
        }
    top.smooth();
    top.done();
  };

  /** The sawn face: every cell of the square, trimmed to where there is concrete. */
  const slice = (level: number, cut: number, turn: number, f: Filled) => {
    const n = f.side;
    const c = f.cell;
    const mid = (n - 1) / 2;
    const r = radiusAt(cut) - 0.001;
    const shift = over(level, cut) - f.up;
    const a = f.fill(turn + wound(cut));
    const [ca, sa] = [Math.cos(turn), Math.sin(turn)];
    const at = (j: number, k: number) => sample(a, f, (j - mid) * c, (k - mid) * c - shift);
    let [low, high] = [new Float32Array(n), new Float32Array(n)];
    for (let j = 0; j < n; j++) high[j] = at(j, 0);
    face.clear();
    const corner = [[0, 0], [1, 0], [1, 1], [0, 1]] as const;
    for (let k = 0; k + 1 < n; k++) {
      [low, high] = [high, low];
      for (let j = 0; j < n; j++) high[j] = at(j, k + 1);
      for (let j = 0; j + 1 < n; j++) {
        const [cx, cy] = [Math.abs(j + 0.5 - mid) - 0.5, Math.abs(k + 0.5 - mid) - 0.5];
        if (Math.hypot(Math.max(0, cx), Math.max(0, cy)) * c > r || face.full) continue;
        const v = [low[j]!, low[j + 1]!, high[j + 1]!, high[j]!];
        if (v[0]! < 0.5 && v[1]! < 0.5 && v[2]! < 0.5 && v[3]! < 0.5) continue;
        const first = face.points;
        const add = (x: number, y: number) => {
          let [px, py] = [(j + x - mid) * c, (k + y - mid) * c];
          const far = Math.hypot(px, py);
          if (far > r) [px, py] = [(px * r) / far, (py * r) / far];
          const p = face.point(px * ca + py * sa, py * ca - px * sa, -cut) * 3;
          face.out[p] = face.out[p + 1] = 0;
          face.out[p + 2] = -1;
        };
        for (let q = 0; q < 4; q++) {
          const [p0, p1, a0, a1] = [corner[q]!, corner[(q + 1) % 4]!, v[q]!, v[(q + 1) % 4]!];
          if (a0 >= 0.5) add(p0[0], p0[1]);
          if (a0 >= 0.5 !== a1 >= 0.5) {
            const t = (0.5 - a0) / (a1 - a0);
            add(p0[0] + (p1[0] - p0[0]) * t, p0[1] + (p1[1] - p0[1]) * t);
          }
        }
        for (let q = first + 1; q + 1 < face.points; q++) face.tri(first, q + 1, q);
      }
    }
    face.done();
  };

  /** Height of the surface over a place, or nothing where there is none. */
  const topAt = (x: number, s: number) => {
    const [u, v] = [x / now!.f.cell + (side - 1) / 2, (s - 0.02) / STEP];
    const [j, i] = [Math.floor(u), Math.floor(v)];
    if (j < 0 || i < 0 || j + 1 >= side || i + 1 >= stations) return;
    const [a, b, c, d2] = [tops[i * side + j]!, tops[i * side + j + 1]!, tops[(i + 1) * side + j]!, tops[(i + 1) * side + j + 1]!];
    if (Math.min(a, b, c, d2) < -8 || Math.max(a, b, c, d2) - Math.min(a, b, c, d2) > 0.35) return;
    const [p, q] = [u - j, v - i];
    return (a * (1 - p) + b * p) * (1 - q) + (c * (1 - p) + d2 * p) * q;
  };
  /** Speed against the drum at a place, x and y. */
  const flowAt = (a: Float32Array, f: Filled, x: number, y: number): [number, number] => {
    const [j, i] = [Math.round(x / f.cell + (f.side - 1) / 2), Math.round(y / f.cell + (f.side - 1) / 2)];
    if (j < 0 || i < 0 || j >= f.side || i >= f.side) return [0, 0];
    const o = (i * f.side + j) * 2;
    return [a[o]!, a[o + 1]!];
  };

  const drift = (seconds: number) => {
    if (!now) return;
    const { cut, turn, level, f } = now;
    const [ca, sa] = [Math.cos(turn), Math.sin(turn)];
    const fin = turn + wound(cut);
    const flow = f.flow?.(fin);
    const fill = f.fill(fin);
    const r = radiusAt(cut) - 0.012;
    const shift = over(level, cut) - f.up;
    const held = (x: number, y: number) => x * x + y * y < r * r && sample(fill, f, x, y - shift) > 0.62;
    // The square metres of concrete in the face, and from them the most stones a plot should hold.
    let area = 0;
    for (let k = -12; k < 12; k++) for (let j = -12; j < 12; j++) if (held((j + 0.5) * PLOT, (k + 0.5) * PLOT)) area++;
    const most = (1.35 * inFace.count) / Math.max(area, 1);
    crowd.fill(0);
    for (let i = 0; i < inFace.count; i++) {
      let [x, y] = [inFace.x[i]! * ca - inFace.y[i]! * sa, inFace.x[i]! * sa + inFace.y[i]! * ca];
      if (flow) {
        const [u, v] = flowAt(flow, f, x, y - shift);
        x += u * seconds;
        y += v * seconds;
      }
      inFace.left[i]! -= seconds;
      inFace.age[i]! += seconds;
      if (++crowd[plotOf(x, y)]! > most) inFace.left[i] = Math.min(inFace.left[i]!, FADE);
      let there = held(x, y);
      if (!there || inFace.left[i]! <= 0) {
        // Let go by the concrete, or its time is up: it comes back somewhere else.
        for (let tries = 0; tries < 12; tries++) {
          const [a, q] = [chance() * Math.PI * 2, r * Math.sqrt(chance())];
          [x, y] = [q * Math.cos(a), q * Math.sin(a)];
          if ((there = held(x, y))) break;
        }
        inFace.left[i] = 2 + chance() * 6;
        inFace.age[i] = seconds ? 0 : FADE;
      }
      [inFace.x[i], inFace.y[i]] = [x * ca + y * sa, y * ca - x * sa];
      inFace.put(i, inFace.x[i]!, inFace.y[i]!, -cut, there ? Math.min(1, inFace.age[i]! / FADE, inFace.left[i]! / FADE) : 0);
    }
    inFace.done();
    for (let i = 0; i < onTop.count; i++) {
      let [x, s] = [onTop.x[i]!, along[i]!];
      let y = topAt(x, s);
      if (y !== undefined && flow) {
        const lift = over(level, s) - f.up;
        const [u] = flowAt(flow, f, x, y - lift - 1.2 * f.cell);
        const by = (u - f.spin * y) * seconds;
        x += by;
        rolled[i]! -= (by / onTop.size[i]!) * 0.8;
        y = topAt(x, s);
      }
      onTop.left[i]! -= seconds;
      onTop.age[i]! += seconds;
      if (y === undefined || onTop.left[i]! <= 0) {
        for (let tries = 0; tries < 10; tries++) {
          s = 0.1 + Math.sqrt(chance()) * (cut - 0.12);
          x = (chance() * 2 - 1) * radiusAt(s);
          y = topAt(x, s);
          if (y !== undefined && Math.hypot(x, y) < radiusAt(s) - 0.03) break;
        }
        along[i] = s;
        onTop.left[i] = 1.5 + chance() * 4;
        onTop.age[i] = seconds ? 0 : FADE;
      }
      onTop.x[i] = x;
      const size = onTop.size[i]!;
      const ok = y !== undefined && s < cut - size / 2 && Math.hypot(x, y) < radiusAt(s) - 0.02;
      onTop.put(i, x, (y ?? 0) - size * 0.12, -s, ok ? Math.min(1, onTop.age[i]! / FADE, Math.max(0, onTop.left[i]! / FADE)) : 0, rolled[i]!);
    }
    onTop.done();
  };

  return {
    group,
    turning,
    set(volume, cut, turn, f) {
      const level = levelOf(volume);
      const first = !now;
      now = { cut, turn, level, f };
      turning.rotation.z = turn;
      saw(cut);
      skin(level, cut, turn, f);
      slice(level, cut, turn, f);
      if (first) drift(0);
    },
    drift,
  };
}
