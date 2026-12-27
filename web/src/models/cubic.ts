/**
 * One cubic yard of concrete sawn out of a slab, everything that went into it, and the slump test that was made on it.
 *
 * Stone: crushed limestone graded to ASTM C33 size No. 57 (100% through 37.5 mm, 95 to 100% through 25 mm, 25 to 60%
 * through 12.5 mm, 0 to 10% through 4.75 mm, 0 to 5% through 2.36 mm), the middle of each band. Every stone is a convex
 * solid bounded by fracture planes. Stones are placed by random sequential addition in falling order of size: each gets
 * a random place and turn and is tried again if it comes nearer than `GAP` to a stone already there, which is settled
 * by separating planes between the two solids and not by spheres round them. The faces are cut from those same solids,
 * so a stone on an edge shows the same cut on both faces. Only stones a saw would reach are placed unless `whole` is
 * asked for, because the rest can't be seen. Stones under 9.5 mm, sand and air voids are drawn by the material, from the
 * same solid field on every face, at their true sizes.
 *
 * Slump: ASTM C143 mould (100 and 200 mm across, 300 mm high), rod and base. The pile's shape is the solution of Murata
 * (1984) as corrected by Christensen (1991): each layer spreads until the weight above it no longer shears it.
 *
 * Sources: ASTM C33 No. 57 limits as printed in state specifications; C. Pashias and others, "A fifty cent rheometer for
 * yield stress measurement", J. Rheol. 40 (1996), for the slump theory; engineeringtoolbox.com angles of repose. Mix
 * volumes, voids in the heaps and the vessel are ordinary practice.
 *
 * Metres and kilograms. y is up.
 */
import * as THREE from "three";
import { Noise3, bakeFree, bar, box, clamp01, lathe, prism, rng, smoothstep, sphere, tube } from "./kit";
import { atOnce } from "./slowly";
import { still } from "./still";

export const YARD = 0.9144;
const TAU = Math.PI * 2;
const lerp = (a: number, b: number, t: number) => a + (b - a) * t;

/* ---------- Stones ---------- */

/** No. 57 stone: sieve opening, m, and the share by mass that passes it. */
export const GRADING: [opening: number, passing: number][] = [
  [0.0375, 1], [0.025, 0.975], [0.019, 0.73], [0.0125, 0.43], [0.0095, 0.25], [0.00475, 0.05], [0.00236, 0.025],
];
/** Mortar left between any two stones. */
const GAP = 0.0005;
/** Densities, kg/m³: of the solid grains, and of the concrete they make. */
export const DENSITY = { stone: 2680, sand: 2640, cement: 3150, slag: 2900, ash: 2400, water: 1000, concrete: 2320 } as const;

export type P3 = [x: number, y: number, z: number];
const dot = (a: P3, b: P3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: P3, b: P3): P3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a: P3): P3 => {
  const l = Math.hypot(...a) || 1;
  return [a[0] / l, a[1] / l, a[2] / l];
};
/** Two directions at right angles to `n` and to each other, right-handed with it. */
const across = (n: P3): [P3, P3] => {
  const u = unit(cross(Math.abs(n[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0], n));
  return [u, cross(n, u)];
};

/** A half-space: everything with p·n at most d. */
export interface Plane {
  n: P3;
  d: number;
}
/** What is left of a flat polygon on the inner side of a plane. */
function trim(poly: P3[], { n, d }: Plane): P3[] {
  const out: P3[] = [];
  for (let i = 0; i < poly.length; i++) {
    const a = poly[i]!;
    const b = poly[(i + 1) % poly.length]!;
    const [p, q] = [dot(a, n) - d, dot(b, n) - d];
    if (p <= 0) out.push(a);
    if (p <= 0 !== q <= 0) {
      const t = p / (p - q);
      out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]);
    }
  }
  return out;
}
/** The faces of the solid common to a set of half-spaces, anticlockwise from outside. A plane that bounds nothing gives an empty face. */
export function solidOf(planes: Plane[], reach: number): P3[][] {
  return planes.map((p, i) => {
    const [u, v] = across(p.n);
    const at = (a: number, b: number): P3 => [0, 1, 2].map((k) => p.n[k]! * p.d + (u[k]! * a + v[k]! * b) * reach) as P3;
    let poly: P3[] = [at(-1, -1), at(1, -1), at(1, 1), at(-1, 1)];
    for (let j = 0; j < planes.length && poly.length > 2; j++) if (j !== i) poly = trim(poly, planes[j]!);
    return poly.length > 2 ? poly : [];
  });
}

interface Form {
  /** For a stone that just passes a one-metre sieve. */
  planes: Plane[];
  points: P3[];
  volume: number;
  /** Greatest distance of a corner from the middle, and the least of a face. */
  reach: number;
  core: number;
}
/** A crushed stone: a solid bounded by fracture planes, flat or blocky as it falls. */
function crush(seed: number, least: number, more: number, apart: number): Form {
  const r = rng(seed);
  const [b, c] = [lerp(0.66, 0.92, r()), lerp(0.45, 0.78, r())];
  const planes: Plane[] = [];
  const count = least + Math.floor(r() * more);
  for (let tries = 0; planes.length < count && tries < 400; tries++) {
    const y = r() * 2 - 1;
    const a = r() * TAU;
    const n: P3 = [Math.cos(a) * Math.sqrt(1 - y * y), y, Math.sin(a) * Math.sqrt(1 - y * y)];
    if (planes.some((q) => dot(q.n, n) > apart)) continue;
    planes.push({ n, d: Math.hypot(n[0], n[1] * c, n[2] * b) * lerp(0.78, 1, r()) });
  }
  // Six far planes, so that no stone is left open on a side.
  for (const [i, half] of [[0, 1.05], [1, c * 1.05], [2, b * 1.05]] as const)
    for (const s of [1, -1]) planes.push({ n: [0, 1, 2].map((j) => (j === i ? s : 0)) as P3, d: half });
  const faces = solidOf(planes, 4);
  const points: P3[] = [];
  for (const f of faces) for (const p of f) if (!points.some((q) => Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2]) < 1e-6)) points.push(p);
  let volume = 0;
  const middle: P3 = [0, 0, 0];
  for (const f of faces)
    for (let i = 2; i < f.length; i++) {
      const v = dot(f[0]!, cross(f[i - 1]!, f[i]!)) / 6;
      volume += v;
      for (let j = 0; j < 3; j++) middle[j] = middle[j]! + (v * (f[0]![j]! + f[i - 1]![j]! + f[i]![j]!)) / 4;
    }
  for (let j = 0; j < 3; j++) middle[j] = middle[j]! / volume;
  for (const p of points) for (let j = 0; j < 3; j++) p[j] = p[j]! - middle[j]!;
  for (const p of planes) p.d -= dot(p.n, middle);
  // A stone goes through a square hole cornerwise, so its width there is that of its lesser two axes together.
  const wide = (i: 1 | 2) => (Math.max(...points.map((p) => p[i])) - Math.min(...points.map((p) => p[i]))) / 2;
  const sieve = 2 * Math.sqrt((wide(1) ** 2 + wide(2) ** 2) / 2);
  const s = 1 / sieve;
  const used = planes.filter((_, i) => faces[i]!.length);
  return {
    planes: used.map(({ n, d }) => ({ n, d: d * s })),
    points: points.map((p) => [p[0] * s, p[1] * s, p[2] * s]),
    volume: volume * s ** 3,
    reach: Math.max(...points.map((p) => Math.hypot(...p))) * s,
    core: Math.min(...used.map((p) => p.d)) * s,
  };
}
/** The stones of the cube, with 11 to 16 planes, and plainer ones for stones that are many and small. */
const FORMS = Array.from({ length: 28 }, (_, k) => crush(k * 911 + 17, 11, 6, 0.82));
const SIMPLE = Array.from({ length: 8 }, (_, k) => crush(k * 577 + 5, 4, 2, 0.3));

/** Stones as arrays, one entry each: what a physics engine needs to drop them. */
export interface Stones {
  count: number;
  /** Middle of mass, x y z. */
  position: Float32Array;
  /** Quaternion, x y z w. */
  turn: Float32Array;
  /** Radius of the ball of the same volume. */
  radius: Float32Array;
  /** Greatest distance of a corner from the middle. */
  reach: Float32Array;
  /** Sieve it just passes, and which of the solid shapes it is. */
  size: Float32Array;
  form: Uint8Array;
}
/** The planes that bound stone `i`, where it lies. */
export function planesOf(s: Stones, i: number, grow = 0): Plane[] {
  const [x, y, z, w] = [0, 1, 2, 3].map((k) => s.turn[i * 4 + k]!) as [number, number, number, number];
  const c: P3 = [s.position[i * 3]!, s.position[i * 3 + 1]!, s.position[i * 3 + 2]!];
  const size = s.size[i]!;
  return FORMS[s.form[i]!]!.planes.map(({ n, d }) => {
    const m = spin(n, x, y, z, w);
    return { n: m, d: d * size + grow + dot(m, c) };
  });
}
function spin([x, y, z]: P3, qx: number, qy: number, qz: number, qw: number): P3 {
  const tx = 2 * (qy * z - qz * y);
  const ty = 2 * (qz * x - qx * z);
  const tz = 2 * (qx * y - qy * x);
  return [x + qw * tx + qy * tz - qz * ty, y + qw * ty + qz * tx - qx * tz, z + qw * tz + qx * ty - qy * tx];
}
/** Sieve sizes of stones drawn by volume from the grading, between `least` and the top size, until they fill `target`. The largest come first. */
function* sizes(least: number, target: number, r: () => number): Generator<void, { size: number; form: number }[]> {
  const all: { size: number; form: number }[] = [];
  for (let k = 0; k + 1 < GRADING.length; k++) {
    const [[top, a], [low, b]] = [GRADING[k]!, GRADING[k + 1]!];
    if (top <= least) break;
    const floor = Math.max(low, least);
    let left = target * (a - b) * (Math.log(top / floor) / Math.log(top / low));
    let out: { size: number; form: number }[] = [];
    // Sorted in lots, which are merged below: a whole sieve's worth at once would take too long.
    const lots = [out];
    while (left > 0) {
      if (out.length === 4096) {
        lots.push((out = []));
        yield;
      }
      const form = Math.floor(r() * FORMS.length);
      // Even by volume over the logarithm of size, as a straight line on a grading chart is.
      const [u, v] = [top ** -3, floor ** -3];
      const size = (u + (v - u) * r()) ** (-1 / 3);
      const volume = FORMS[form]!.volume * size ** 3;
      left -= volume;
      if (left > -volume * r()) out.push({ size, form });
    }
    for (const lot of lots) {
      lot.sort((p, q) => q.size - p.size);
      yield;
    }
    const next = lots.map(() => 0);
    for (;;) {
      let first = -1;
      lots.forEach((lot, i) => {
        const [x, y] = [lot[next[i]!], lots[first]?.[next[first]!]];
        if (x && (!y || x.size > y.size)) first = i;
      });
      if (first < 0) break;
      all.push(lots[first]![next[first]!++]!);
      if (all.length % 4096 === 0) yield;
    }
  }
  return all;
}

export interface Packing {
  /** Half the sides of the box to fill, about the origin. */
  half: P3;
  /** Share of the box that is stone, all sizes counted. */
  share: number;
  /** Smallest sieve size placed as a solid. */
  least?: number;
  seed?: number;
  /** Which stones are wanted, by their middle and reach: all of them if left out. */
  keep?(x: number, y: number, z: number, reach: number): boolean;
  /** Where to try next with a stone that didn't fit at `c`: anywhere it is wanted if left out. */
  again?(c: P3, r: () => number): P3;
}
/** Random sequential addition, largest first, in short steps for `slowly`. */
export function* packInSteps(o: Packing): Generator<void, Stones> {
  const r = rng(o.seed ?? 57);
  const [hx, hy, hz] = o.half;
  const list = yield* sizes(o.least ?? 0.0095, 8 * hx * hy * hz * o.share, r);
  yield;
  const keep: { c: P3; q: number[]; size: number; form: number; points: Float64Array; planes: Float64Array; reach: number; core: number }[] = [];
  // Large stones and small ones are looked up in grids of their own, so that a small one has few neighbours to ask.
  const longest = Math.max(...FORMS.map((f) => f.reach));
  const grids = [Infinity, 0.0135].map((most) => {
    const reach = longest * (list.find((q) => q.size < most)?.size ?? 0.01);
    const cell = reach * 1.4;
    const [nx, ny, nz] = [hx, hy, hz].map((h) => Math.ceil((2 * h) / cell) + 2) as P3;
    // The last stone put in each cell. From a stone, `before` leads to the one put there before it.
    return { most, reach, cell, nx, ny, nz, last: new Int32Array(nx * ny * nz).fill(-1) };
  });
  const before = new Int32Array(list.length);
  const cellOf = (q: number, h: number, cell: number) => Math.floor((q + h) / cell);
  // Least distance of a stone's corners along a direction.
  const low = (points: Float64Array, c: P3, x: number, y: number, z: number) => {
    let m = Infinity;
    for (let i = 0; i < points.length; i += 3) {
      const v = points[i]! * x + points[i + 1]! * y + points[i + 2]! * z;
      if (v < m) m = v;
    }
    return m + c[0] * x + c[1] * y + c[2] * z;
  };
  const parted = (a: (typeof keep)[number], b: (typeof keep)[number]) => {
    const [x, y, z] = [b.c[0] - a.c[0], b.c[1] - a.c[1], b.c[2] - a.c[2]];
    const far = Math.hypot(x, y, z);
    if (far > a.reach + b.reach + GAP) return true;
    const [ux, uy, uz] = [x / far, y / far, z / far];
    if (low(b.points, b.c, ux, uy, uz) + low(a.points, a.c, -ux, -uy, -uz) > GAP) return true;
    for (const [p, q] of [[a, b], [b, a]] as const)
      for (let i = 0; i < p.planes.length; i += 4) {
        const [X, Y, Z] = [p.planes[i]!, p.planes[i + 1]!, p.planes[i + 2]!];
        const face = p.planes[i + 3]! + p.c[0] * X + p.c[1] * Y + p.c[2] * Z;
        // Cheap look first: the other stone's middle has to be beyond the face at all.
        if (q.c[0] * X + q.c[1] * Y + q.c[2] * Z > face && low(q.points, q.c, X, Y, Z) > face + GAP) return true;
      }
    return false;
  };
  /** How far a point stands off a stone's nearest plane: negative inside it. */
  const depth = ({ planes, c }: (typeof keep)[number], p: P3) => {
    const [x, y, z] = [p[0] - c[0], p[1] - c[1], p[2] - c[2]];
    let m = -Infinity;
    for (let i = 0; i < planes.length; i += 4) m = Math.max(m, planes[i]! * x + planes[i + 1]! * y + planes[i + 2]! * z - planes[i + 3]!);
    return m;
  };
  const [turned, spinner, origin, one] = [new THREE.Matrix4(), new THREE.Quaternion(), new THREE.Vector3(), new THREE.Vector3()];
  const spot = (): P3 => [(r() * 2 - 1) * hx, (r() * 2 - 1) * hy, (r() * 2 - 1) * hz];
  const near: number[] = [];
  const [X, Y, Z, cores, reaches] = Array.from({ length: 5 }, () => new Float64Array(list.length)) as [Float64Array, Float64Array, Float64Array, Float64Array, Float64Array];
  for (const { size, form } of list) {
    yield;
    const f = FORMS[form]!;
    const reach = f.reach * size;
    const core = f.core * size;
    let c = spot();
    if (o.keep && !o.keep(...c, reach)) continue;
    const stone = { c, q: [0, 0, 0, 1], size, form, reach, core, points: new Float64Array(f.points.length * 3), planes: new Float64Array(f.planes.length * 4) };
    for (let tries = 0; tries < 400; tries++) {
      if (tries) do c = o.again ? o.again(c, r) : spot();
        while (o.keep && !o.again && !o.keep(...c, reach));
      near.length = 0;
      let free = true;
      // Two stones whose inner balls meet overlap whichever way they are turned.
      for (const { reach: most, cell, nx, ny, nz, last } of grids) {
        const far = most + reach + GAP;
        const x0 = Math.max(0, cellOf(c[0] - far, hx, cell));
        const x1 = Math.min(nx - 1, cellOf(c[0] + far, hx, cell));
        const y0 = Math.max(0, cellOf(c[1] - far, hy, cell));
        const y1 = Math.min(ny - 1, cellOf(c[1] + far, hy, cell));
        const z1 = Math.min(nz - 1, cellOf(c[2] + far, hz, cell));
        for (let k = Math.max(0, cellOf(c[2] - far, hz, cell)); k <= z1 && free; k++)
          for (let j = y0; j <= y1 && free; j++)
            for (let i = x0; i <= x1 && free; i++)
              for (let n = last[(k * ny + j) * nx + i]!; n >= 0; n = before[n]!) {
                const dx = X[n]! - c[0];
                const dy = Y[n]! - c[1];
                const dz = Z[n]! - c[2];
                const d = dx * dx + dy * dy + dz * dz;
                if (d < (cores[n]! + core) ** 2) {
                  free = false;
                  break;
                }
                if (d < (reaches[n]! + reach + GAP) ** 2) near.push(n);
              }
      }
      // Nor can its inner ball reach into a neighbour's solid.
      if (!free || near.some((n) => depth(keep[n]!, c) < core)) continue;
      // A turn with no direction favoured.
      const [u, v, w] = [r(), r() * TAU, r() * TAU];
      stone.c = c;
      stone.q = [Math.sqrt(1 - u) * Math.sin(v), Math.sqrt(1 - u) * Math.cos(v), Math.sqrt(u) * Math.sin(w), Math.sqrt(u) * Math.cos(w)];
      turned.compose(origin, spinner.fromArray(stone.q), one.setScalar(size));
      const e = turned.elements;
      f.points.forEach(([x, y, z], i) => {
        for (let k = 0; k < 3; k++) stone.points[i * 3 + k] = e[k]! * x + e[4 + k]! * y + e[8 + k]! * z;
      });
      f.planes.forEach(({ n: [x, y, z], d }, i) => {
        for (let k = 0; k < 3; k++) stone.planes[i * 4 + k] = (e[k]! * x + e[4 + k]! * y + e[8 + k]! * z) / size;
        stone.planes[i * 4 + 3] = d * size;
      });
      if (!near.every((n) => parted(stone, keep[n]!))) continue;
      const { cell, nx, ny, last } = grids[size < grids[1]!.most ? 1 : 0]!;
      const home = (cellOf(c[2], hz, cell) * ny + cellOf(c[1], hy, cell)) * nx + cellOf(c[0], hx, cell);
      const n = keep.length;
      before[n] = last[home]!;
      last[home] = n;
      [X[n], Y[n], Z[n], cores[n], reaches[n]] = [c[0], c[1], c[2], core, reach];
      keep.push(stone);
      break;
    }
  }
  const n = keep.length;
  const s: Stones = {
    count: n, position: new Float32Array(n * 3), turn: new Float32Array(n * 4), radius: new Float32Array(n), reach: new Float32Array(n), size: new Float32Array(n), form: new Uint8Array(n),
  };
  keep.forEach((k, i) => {
    s.position.set(k.c, i * 3);
    s.turn.set(k.q, i * 4);
    s.radius[i] = Math.cbrt((3 * FORMS[k.form]!.volume) / (4 * Math.PI)) * k.size;
    s.reach[i] = k.reach;
    s.size[i] = k.size;
    s.form[i] = k.form;
  });
  return s;
}

/** Limestones and a few harder strangers, as they come out of one quarry and one stockpile. */
const QUARRY = ["#8f908d", "#7b7f81", "#a19d92", "#6b7074", "#aaa598", "#5f6468", "#b7b1a2", "#8c8273", "#94979a", "#74706a", "#9c8f7e", "#83898c"];
/** One of the solid shapes on its own, about its middle, for a stone that just passes a one-metre sieve. */
export const stoneShape = (k: number): THREE.BufferGeometry => shapeOf(FORMS[k % FORMS.length]!);
function shapeOf({ planes }: Form): THREE.BufferGeometry {
  const pos: number[] = [];
  for (const face of solidOf(planes, 4)) for (let i = 2; i < face.length; i++) pos.push(...face[0]!, ...face[i - 1]!, ...face[i]!);
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.computeVertexNormals();
  return g;
}
/** Colour of stone `i` as linear red, green and blue, and the number its veins and flecks are drawn from. */
export function looks(i: number, seed = 1): [r: number, g: number, b: number, seed: number] {
  const r = rng(i * 7919 + seed);
  const c = new THREE.Color(QUARRY[Math.floor(r() ** 1.3 * QUARRY.length)]!).multiplyScalar(lerp(0.8, 1.16, r()));
  return [c.r, c.g, c.b, 1 + r() * 97];
}

/* ---------- What concrete is made of, for the renderer ---------- */

const linear = (hex: string, k = 1) => {
  const c = new THREE.Color(hex).multiplyScalar(k);
  return `vec3(${c.r.toFixed(4)}, ${c.g.toFixed(4)}, ${c.b.toFixed(4)})`;
};
/**
 * A field of grains in solid space, each wholly inside its own cell: whichever face, edge or break a surface cuts through
 * it, the same grains are there. Every length is in metres. Grains too small for a pixel fade into their average.
 */
const FIELD = /* glsl */ `
struct Grain { float d; vec3 id; vec3 o; };
vec3 cHash(ivec3 c, int k) {
  uvec3 v = uvec3(c + 4096) + uint(k) * uvec3(7919u, 104729u, 1299709u);
  v = v * 1664525u + 1013904223u;
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
  v ^= v >> 16u;
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
  return vec3(v >> 8u) / 16777216.0;
}
float cNoise(vec3 p) {
  ivec3 i = ivec3(floor(p));
  vec3 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  vec4 a = vec4(cHash(i, 0).x, cHash(i + ivec3(1, 0, 0), 0).x, cHash(i + ivec3(0, 1, 0), 0).x, cHash(i + ivec3(1, 1, 0), 0).x);
  vec4 b = vec4(cHash(i + ivec3(0, 0, 1), 0).x, cHash(i + ivec3(1, 0, 1), 0).x, cHash(i + ivec3(0, 1, 1), 0).x, cHash(i + ivec3(1, 1, 1), 0).x);
  vec4 m = mix(a, b, f.z);
  vec2 n = mix(m.xy, m.zw, f.y);
  return mix(n.x, n.y, f.x);
}
mat3 cTurn(vec3 h) {
  float a = h.x * 6.2832, z = h.y * 2.0 - 1.0, s = sqrt(1.0 - z * z), b = h.z * 6.2832;
  vec3 k = vec3(s * cos(a), s * sin(a), z);
  float c = cos(b), n = sin(b);
  return mat3(c) + (1.0 - c) * outerProduct(k, k) + n * mat3(0.0, k.z, -k.y, -k.z, 0.0, k.x, k.y, -k.x, 0.0);
}
const mat3 cAskew = mat3(0.7071, 0.5, -0.5, -0.5, 0.8536, 0.1464, 0.5, 0.1464, 0.8536);
vec3 cCell(vec3 p, float size, int k, out ivec3 c) {
  vec3 q = (k % 2 == 0 ? p : cAskew * p) / size + float(k) * vec3(7.31, 3.17, 5.73);
  c = ivec3(floor(q));
  return q - vec3(c);
}
// An angular grain: a block with its corners cut off, turned any way.
Grain cGrain(vec3 p, float size, int k) {
  ivec3 c;
  vec3 f = cCell(p, size, k, c);
  vec3 id = cHash(c, k), h = cHash(c + 911, k);
  float r = mix(0.24, 0.49, h.z);
  vec3 o = f - (r + (1.0 - 2.0 * r) * vec3(h.xy, id.z));
  vec3 v = abs(cTurn(cHash(c + 577, k)) * o) * (1.0 + 0.6 * h.yzx);
  float d = max(max(v.x, max(v.y, v.z)) * 1.3, dot(v, vec3(0.68)));
  return Grain(max(d, length(o)) * size - r * size, id, o / r);
}
Grain cBubble(vec3 p, float size, int k) {
  ivec3 c;
  vec3 f = cCell(p, size, k, c);
  vec3 id = cHash(c, k), h = cHash(c + 911, k);
  float r = 0.06 + 0.42 * h.z * h.z * h.z;
  vec3 o = f - (r + (1.0 - 2.0 * r) * vec3(h.xy, id.z));
  return Grain((length(o) - r) * size, id, o / r);
}
float cIn(float d, float px) { return clamp(0.5 - d / px, 0.0, 1.0); }
vec3 cSand(float t) {
  return t < 0.5 ? mix(${linear("#9c9280")}, ${linear("#b3a78e")}, t / 0.5)
    : t < 0.64 ? ${linear("#bdb9ae")}
    : t < 0.86 ? ${linear("#7f7e7a")}
    : t < 0.95 ? ${linear("#8d7458")}
    : ${linear("#4a4947")};
}
const vec3 cPaste = ${linear("#8b8982")};
const vec3 cSandy = ${linear("#99938a")};
/** Limestone inside: tone in clouds, flecks of spar, now and then a white vein or a run of bedding. */
vec3 cRock(vec3 p, vec4 stone, float px, inout float rough) {
  float s = stone.w;
  vec3 q = cTurn(fract(vec3(s * 0.317, s * 0.731, s * 0.553))) * p + s * 0.13;
  float cloud = cNoise(q * 190.0) * 0.5 + cNoise(q * 520.0) * 0.3 + cNoise(q * 1500.0) * 0.2;
  vec3 c = stone.rgb * (0.72 + 0.56 * cloud);
  float kind = fract(s * 1.37);
  if (kind < 0.4) c *= 1.0 - 0.2 * smoothstep(0.35, 0.65, cNoise(vec3(q.x * 900.0, q.yz * 60.0)));
  if (kind > 0.62) {
    float v = abs(q.y + 0.0035 * (cNoise(q * 240.0) - 0.5) - 0.001 * floor(q.y * 90.0 + 0.5) / 0.09);
    c = mix(c, ${linear("#d8d4c8")}, 0.75 * cIn(v - 0.0002, max(px, 0.00025)));
  }
  float show = smoothstep(1.0, 0.4, px / 0.0012);
  if (show > 0.0) {
    Grain g = cGrain(q, 0.0012, 21);
    float on = cIn(g.d, max(px, 0.00012)) * show;
    if (g.id.x < 0.14 * (0.4 + s * 0.012)) { c = mix(c, g.id.y < 0.6 ? c * 1.3 + 0.02 : c * 0.7, on * 0.6); rough -= on * 0.12; }
  }
  return c;
}
/** Sand and the finest stone in cement paste. The normal is bent by grains standing out by \`proud\` and by air voids. */
vec3 cMortar(vec3 p, float px, float proud, float open, inout vec3 bump, inout float rough) {
  vec3 c = cPaste * (0.86 + 0.2 * cNoise(p * 70.0) + 0.1 * cNoise(p * 11.0));
  float SIZE[7] = float[7](0.0007, 0.0011, 0.0018, 0.0029, 0.0045, 0.0083, 0.0112);
  float SHARE[7] = float[7](0.62, 0.7, 0.68, 0.6, 0.44, 0.24, 0.62);
  float AVERAGE[7] = float[7](0.2, 0.22, 0.2, 0.17, 0.12, 0.07, 0.17);
  for (int i = 0; i < LAYERS; i++) {
    float f = smoothstep(1.0, 0.45, px / SIZE[i]);
    vec3 mean = i < 5 ? cSandy : ${linear("#868683")};
    if (f > 0.0) {
      Grain g = cGrain(p, SIZE[i], i);
      float on = g.id.x < SHARE[i] ? cIn(g.d, px) : 0.0;
      vec3 q = i < 5 ? cSand(g.id.y) * (0.82 + 0.3 * g.id.x) : mix(${linear("#6b6f72")}, ${linear("#aca79a")}, g.id.y) * (0.8 + 0.4 * cNoise(p * 700.0));
      c = mix(c, q, on * f * 0.86);
      // A thin dark line of weaker paste round the larger grains.
      if (i > 2 && g.id.x < SHARE[i]) c *= 1.0 - 0.16 * f * (cIn(g.d - 0.00016, px) - on);
      bump += g.o * on * f * proud * (g.id.y > 0.5 ? 1.0 : -0.8);
      rough -= on * f * 0.12;
    }
    c = mix(c, mean, AVERAGE[i] * (1.0 - f));
  }
  for (int i = 0; i < 3; i++) {
    float size = i == 0 ? 0.0011 : i == 1 ? 0.0034 : 0.013;
    float f = smoothstep(0.9, 0.3, px / size) * open;
    if (f <= 0.0) continue;
    Grain g = cBubble(p, size, 31 + i);
    if (g.id.x > (i == 0 ? 0.5 : i == 1 ? 0.24 : 0.1)) continue;
    float on = cIn(g.d, px) * f;
    c = mix(c, cPaste * (0.34 + 0.3 * dot(g.o, g.o)), on * 0.94);
    bump -= g.o * on * 0.9;
    rough += on * 0.1;
  }
  return c;
}
/** Paste cast against a mould: a grey skin, cloudy, with bug holes where air was trapped. */
vec3 cSkin(vec3 p, float px, inout vec3 bump, inout float rough) {
  float cloud = cNoise(p * 26.0) * 0.5 + cNoise(p * 75.0) * 0.3 + cNoise(vec3(p.x, p.y * 4.0, p.z) * 45.0) * 0.2;
  vec3 c = mix(${linear("#75746e")}, ${linear("#97958d")}, smoothstep(0.25, 0.75, cloud));
  // Lime carried out by water and left on the face.
  c = mix(c, ${linear("#b9b7af")}, 0.5 * smoothstep(0.62, 0.8, cNoise(p * vec3(30.0, 9.0, 30.0) + 4.0)));
  c *= 0.95 + 0.1 * cNoise(p * 1400.0);
  float busy = smoothstep(0.36, 0.7, cNoise(p * 17.0 + 9.0));
  for (int i = 0; i < 3; i++) {
    float size = i == 0 ? 0.003 : i == 1 ? 0.0065 : 0.0125;
    float f = smoothstep(0.9, 0.3, px / size);
    if (f <= 0.0) continue;
    Grain g = cBubble(p, size, 41 + i);
    if (g.id.x > (i == 0 ? 0.42 : i == 1 ? 0.4 : 0.3) * (0.15 + busy)) continue;
    float on = cIn(g.d, px) * f;
    c *= 1.0 - on * 0.45 * (1.0 - 0.4 * dot(g.o, g.o)) - 0.1 * f * (cIn(g.d - 0.0002, px) - on);
    bump -= g.o * on * 1.3;
  }
  // Fine sand just under the skin.
  float f = smoothstep(1.0, 0.45, px / 0.0016);
  if (f > 0.0) { Grain g = cGrain(p, 0.0016, 12); c = mix(c, cSand(g.id.y), 0.16 * f * cIn(g.d, px) * step(g.id.x, 0.5)); }
  return c;
}
`;

/**
 * How the surface came about: sawn and washed, cast against a mould, struck off with a trowel, or broken. `piece` is all
 * of these on one mesh, for a part of a broken specimen: the attribute `rim` then holds one of the numbers in {@link SIDE}.
 * Before it was concrete: `crushed` stones, the `rubble` under them, a `pile` of sand, `powder` in a colour of its own. And
 * `fresh` from the mixer, whose grain is taken from the attribute `rest`, so that it goes with the concrete as that slumps.
 */
export type Face = "sawn" | "cast" | "trowelled" | "broken" | "piece" | "crushed" | "rubble" | "pile" | "powder" | "fresh" | "slab";
/** Faces of a `piece`: cast, trowelled, broken with its stones in a map, and broken with stones from the solid field. */
export const SIDE = { cast: 2, trowelled: 3, mapped: 4, broken: 5 } as const;

const LOOK = /* glsl */ `
vec3 cRough3(vec3 p, float f) { return vec3(cNoise(p * f), cNoise(p * f + 5.0), cNoise(p * f + 11.0)) - 0.5; }
vec3 cSawn(vec3 p, vec4 stone, float px, float edge) {
  if (stone.w > 0.5) {
    cRough = 0.72;
    // Each stone has a thin shadow line where the paste shrank from it.
    return cRock(p, stone, px, cRough) * (0.72 + 0.28 * smoothstep(0.0, 0.05, edge));
  }
  // The hollow a stone came out of: a smooth print in the paste.
  if (stone.w < -0.5) return cPaste * (0.8 + 0.25 * cNoise(p * 160.0) + 0.1 * cNoise(p * 900.0));
  return cMortar(p, px, 0.12, 1.0, cBump, cRough);
}
vec3 cCast(vec3 p, float px) {
  vec3 c = cSkin(p, px, cBump, cRough);
  cRough = 0.78;
  return c;
}
// Struck off by hand: sweeps of the float, and grit dragged along with it.
vec3 cTrowelled(vec3 p, float px) {
  vec2 q = p.xz + 0.006 * vec2(cNoise(p * 50.0), cNoise(p * 50.0 + 7.0));
  float sweep = cNoise(vec3(q.x * 30.0 + q.y * 10.0, q.y * 260.0 - q.x * 90.0, 1.0)) * 0.7 + 0.3 * cNoise(vec3(q.x * 60.0, q.y * 900.0 - q.x * 300.0, 3.0));
  vec3 c = mix(cSkin(p, px, cBump, cRough), cMortar(p, px, 0.3, 0.6, cBump, cRough), 0.25 + 0.45 * cNoise(p * 90.0));
  cBump += vec3(0.33, 0.0, 1.0) * (sweep - 0.5) * 0.3;
  return c * (0.9 + 0.16 * sweep);
}
// A yard slab some years old: floated, broomed across, and its edges run with a tool. The attribute \`stone\` says where the
// panel lies among the others, and half its size.
vec3 cSlab(vec3 p, float px, vec4 panel, vec3 flat3) {
  if (flat3.y < 0.5) {
    // The side was cast against the earth and a board, and dirt has splashed up it.
    float face = cNoise(p * vec3(9.0, 21.0, 9.0)) * 0.5 + cNoise(p * 48.0) * 0.3 + cNoise(p * 150.0) * 0.2;
    return mix(${linear("#7c7a73")}, ${linear("#9a978e")}, smoothstep(0.25, 0.75, face)) * mix(vec3(0.74, 0.65, 0.54), vec3(1.0), smoothstep(-0.06, 0.1, p.y + 0.05 * (face - 0.5)));
  }
  vec2 q = p.xz + panel.xy;
  vec2 inside = panel.zw - abs(p.xz);
  float edge = min(inside.x, inside.y);
  float broomed = smoothstep(0.042, 0.05, edge);
  // How the water stood on it as it set, from a hand to a stride wide.
  vec2 w = q + 0.05 * vec2(cNoise(vec3(q * 5.0, 1.0)), cNoise(vec3(q * 5.0, 6.0)));
  float cloud = cNoise(vec3(w * 1.1, 3.0)) * 0.3 + cNoise(vec3(w * 3.7, 4.0)) * 0.24 + cNoise(vec3(w * 13.0, 5.0)) * 0.22 + cNoise(vec3(w * 41.0, 8.0)) * 0.24;
  vec3 c = mix(${linear("#8b8982")}, ${linear("#aeaba2")}, smoothstep(0.26, 0.74, cloud));
  // Each pass of the broom is as wide as its head, and its bristles leave lines 5 mm apart.
  float bent = q.y + 0.03 * cNoise(vec3(q.x * 0.9, q.y * 0.4, 2.0));
  float pass = bent / 0.61;
  float turn = cHash(ivec3(int(floor(pass)), 3, 8), 1).x;
  c *= 1.0 + broomed * (0.1 * (turn - 0.5) - 0.06 * smoothstep(0.03, 0.0, abs(fract(pass) - 0.5) - 0.47));
  // Seen from further off, bristles that stick together leave streaks a finger wide.
  float tufts = cNoise(vec3(q.x * 1.1 + turn * 40.0, bent * 62.0, 5.0)) * 0.6 + cNoise(vec3(q.x * 2.4 + turn * 40.0, bent * 118.0, 9.0)) * 0.4 - 0.5;
  c *= 1.0 + 0.24 * broomed * tufts * smoothstep(1.0, 0.3, px / 0.016);
  cBump.z += 0.3 * broomed * tufts * smoothstep(1.0, 0.3, px / 0.016);
  float fine = smoothstep(1.0, 0.3, px / 0.0052) * broomed;
  if (fine > 0.0) {
    float line = cNoise(vec3(q.x * 2.2 + turn * 40.0, bent * 205.0, 2.0)) - 0.5;
    c *= 1.0 + 0.3 * fine * line;
    cBump.z += 0.55 * fine * line;
  }
  float grit = smoothstep(1.0, 0.3, px / 0.007);
  if (grit > 0.0) c *= 1.0 + grit * 0.22 * (cNoise(vec3(q * 170.0, 7.0)) - 0.5);
  // Yard dirt, carried on by wheels and boots, lies in the joints first.
  float dirt = smoothstep(0.46, 0.74, cNoise(vec3(w * 0.8 + 20.0, 1.0)) * 0.5 + cNoise(vec3(w * 4.6, 2.0)) * 0.26 + cNoise(vec3(w * 29.0, 4.0)) * 0.24);
  dirt = max(dirt * 0.42, 0.8 * smoothstep(0.07, 0.0, edge + 0.05 * (cNoise(vec3(q * 9.0, 4.0)) - 0.5)));
  c = mix(c, c * vec3(0.72, 0.62, 0.5), dirt);
  // A hairline crack or two, drawn no thinner than a pixel and fainter instead.
  float level = cNoise(vec3(q * 0.62 + 0.05 * cNoise(vec3(q * 11.0, 3.0)), 12.0)) - 0.5;
  float part = smoothstep(0.55, 0.7, cNoise(vec3(q * 0.45 + 7.0, 5.0)));
  c *= 1.0 - 0.7 * part * min(1.0, 0.0018 / px) * smoothstep(1.4, 0.3, abs(level) / max(fwidth(level), 1e-5));
  // The rounded edge.
  float round = smoothstep(0.012, 0.0, edge);
  cBump += (inside.x < inside.y ? vec3(sign(p.x), 0.0, 0.0) : vec3(0.0, 0.0, sign(p.z))) * round * 0.9;
  cRough = 0.93;
  return c;
}
vec3 cTorn(vec3 p, float px) {
  vec3 c = cMortar(p, px, 0.7, 0.8, cBump, cRough) * 1.12;
  cBump += cRough3(p, 700.0) * 0.8 + cRough3(p, 260.0) * 0.8;
  return c;
}
vec3 cBroken(vec3 p, float px) {
  Grain g = cGrain(p, 0.026, 3);
  Grain h = cGrain(p, 0.019, 4);
  if (h.id.x < 0.7 && h.d < 0.0) g = h;
  if (g.id.x > 0.8 || g.d > 0.0) return cTorn(p, px);
  vec3 tone = mix(${linear("#6b6f72")}, ${linear("#aaa598")}, g.id.y);
  vec3 c = cRock(p, vec4(tone, 1.0 + g.id.z * 60.0), px, cRough) * (0.75 + 0.35 * smoothstep(0.0, 0.0006, -g.d));
  cBump += (cHash(ivec3(g.id * 999.0), 1) - 0.5) * 0.8 + cRough3(p, 420.0) * 0.5;
  cRough = 0.76;
  return c;
}
// The map holds a stone's colour, and in alpha 64 times what became of it plus its number: 1 split across, 2 held by the
// core, 3 held by the piece outside. \`outside\` says which of the two this surface belongs to.
vec3 cMapped(vec3 p, float px, vec4 t, bool outside) {
  float a = floor(t.a * 255.0 + 0.5);
  float kind = floor(a / 64.0);
  if (kind < 0.5) return cTorn(p, px);
  float number = 1.0 + a - 64.0 * kind;
  if (kind < 1.5) {
    vec3 c = cRock(p, vec4(t.rgb, number), px, cRough) * 1.12;
    cRough = 0.72;
    cBump += cRough3(p, 420.0) * 0.6 + cRough3(p, 1300.0) * 0.3;
    return c;
  }
  if ((kind < 2.5) != outside) {
    // Paste still sticks to a stone that was pulled out whole.
    vec3 c = cRock(p, vec4(t.rgb, number), px, cRough);
    cRough = 0.86;
    return mix(c, cPaste * 1.1, 0.7 * smoothstep(0.42, 0.6, cNoise(p * 330.0)));
  }
  return cPaste * (0.8 + 0.25 * cNoise(p * 160.0) + 0.12 * cNoise(p * 900.0));
}
// Crushed stone out of a stockpile: broken faces under quarry dust.
vec3 cCrushed(vec3 p, vec4 stone, float px) {
  vec3 c = cRock(p, stone, px, cRough);
  float dust = smoothstep(0.35, 0.7, cNoise(p * 160.0) * 0.6 + cNoise(p * 700.0) * 0.4);
  cBump += cRough3(p, 420.0) * 0.5 + cRough3(p, 1300.0) * 0.35 * smoothstep(1.0, 0.3, px / 0.0008);
  cRough = 0.93;
  return mix(c * 1.05, ${linear("#b5b0a5")}, 0.16 + 0.4 * dust);
}
// What shows between the stones of a stockpile: more stones, and the dark under them.
vec3 cRubble(vec3 p, float px) {
  // Each point belongs to the nearest of a scatter of stones, 18 mm apart on the average.
  vec3 q = p / 0.018;
  ivec3 c = ivec3(floor(q - 0.5));
  float near = 9.0, next = 9.0;
  vec3 id = vec3(0.0), to = vec3(0.0);
  for (int k = 0; k < 8; k++) {
    ivec3 e = c + ivec3(k & 1, (k >> 1) & 1, k >> 2);
    vec3 h = cHash(e, 5);
    vec3 o = q - vec3(e) - 0.5 - 0.7 * (h - 0.5);
    float d = max(length(o), 1.15 * max(abs(o.x + 0.5 * o.y), max(abs(o.y - 0.4 * o.z), abs(o.z + 0.3 * o.x))));
    if (d < near) { next = near; near = d; id = cHash(e, 6); to = o; }
    else next = min(next, d);
  }
  float lit = smoothstep(0.0, 0.16, next - near);
  cBump += (id - 0.5) * 1.5 + to * 0.8 + cRough3(p, 500.0) * 0.4;
  vec3 tone = mix(${linear("#74777a")}, ${linear("#b3ada0")}, id.y) * (0.8 + 0.4 * cNoise(p * 500.0));
  // The deeper a stone lies the darker it is.
  return mix(tone * 0.5, tone * (0.16 + 0.6 * id.z) * (0.3 + 0.7 * lit), smoothstep(1.4, 0.5, px / 0.018));
}
// Washed sand: nothing but grains, each lit for itself.
vec3 cPile(vec3 p, float px) {
  float damp = smoothstep(0.42, 0.62, cNoise(p * 9.0) * 0.7 + cNoise(p * 31.0) * 0.3);
  vec3 c = ${linear("#a8997c")} * (0.82 + 0.3 * cNoise(p * 40.0));
  float SIZE[4] = float[4](0.0008, 0.0014, 0.0026, 0.0052);
  float SHARE[4] = float[4](0.95, 0.85, 0.5, 0.16);
  for (int i = 0; i < 4; i++) {
    float f = smoothstep(1.0, 0.4, px / SIZE[i]);
    if (f <= 0.0) continue;
    Grain g = cGrain(p, SIZE[i], i + 1);
    float on = g.id.x < SHARE[i] ? cIn(g.d, px) * f : 0.0;
    c = mix(c, cSand(g.id.y) * vec3(1.06, 1.0, 0.86) * (0.85 + 0.35 * g.id.x), on * 0.9);
    if (i < 2) c *= 1.0 - 0.18 * f * (1.0 - on);
    cBump += g.o * on * 0.9;
    cRough -= on * 0.08;
  }
  return c * mix(1.0, 0.72, damp * 0.7);
}
// Powder has no grain to be seen, only the lumps it cakes into, most where it has slipped (\`edge\` near 1). The material's colour is its tone.
vec3 cPowder(vec3 p, float px, float edge) {
  float n = cNoise(p * 24.0) * 0.45 + cNoise(p * 85.0) * 0.33 + cNoise(p * 300.0) * 0.22;
  cBump += cRough3(p, 60.0) * 0.3 + cRough3(p, 210.0) * 0.34 + cRough3(p, 900.0) * 0.4 * smoothstep(1.0, 0.3, px / 0.0011);
  float cake = smoothstep(0.5, 0.7, cNoise(p * 130.0) * 0.6 + cNoise(p * 330.0) * 0.4) * (0.35 + 0.65 * edge);
  cBump += cRough3(p, 130.0) * cake * 1.1;
  cRough = 0.97;
  return vec3(0.86 + 0.28 * n) * (1.0 - 0.1 * cake);
}
// Concrete an hour old at most: wet mortar over every stone.
// Stones ride along with it, from p, but sand rolls over sand and is as fine after it has slumped, so its grain is taken
// from where the concrete is now.
vec3 cFresh(vec3 p, vec3 now, float px) {
  vec3 c = mix(cMortar(now, px, 0.5, 0.35, cBump, cRough), cPaste, 0.6) * vec3(0.69, 0.72, 0.755);
  cBump *= 0.6;
  for (int i = 0; i < 2; i++) {
    Grain g = cGrain(p, i == 0 ? 0.021 : 0.012, 13 + i);
    float near = smoothstep(0.0012, -0.0012, g.d) * step(g.id.x, 0.55);
    cBump += g.o * near * 0.24;
    c *= 1.0 + 0.07 * near;
  }
  cBump += cRough3(now, 190.0) * 0.24 + cRough3(now, 620.0) * 0.2;
  // Bleed water shines in wide patches, and the sand under it dulls the shine.
  float wet = smoothstep(0.35, 0.7, cNoise(now * 34.0));
  cRough = mix(0.68, 0.44, wet);
  return c * (1.0 - 0.12 * wet);
}
`;
const cache = new Map<string, THREE.MeshStandardMaterial>();
/**
 * Concrete, drawn from solid space in the mesh's own coordinates, so a piece keeps its grain wherever it is moved. The
 * attribute `stone` gives a point its stone's colour and number; a number of 0 is mortar, and −1 the print of a stone that
 * has gone. A `piece` takes a map of its stones and the lie of its broken surface (see press.ts); on it a number below 0
 * means the piece outside that surface. `coarse` has the material draw stones up to 11 mm as well. `tint` is the colour of
 * a powder.
 */
export function concrete(face: Face, o: { map?: THREE.Texture; relief?: THREE.Texture; coarse?: boolean; tint?: string; /** Not shared with anything else, so that it can be changed. */ own?: boolean } = {}): THREE.MeshStandardMaterial {
  const key = `${face}:${o.coarse ?? false}`;
  const name = `${key}:${o.tint ?? ""}`;
  const hit = o.map || o.own ? undefined : cache.get(name);
  if (hit) return hit;
  const m = new THREE.MeshStandardMaterial({ color: o.tint ?? "#ffffff", roughness: 0.9, metalness: 0 });
  m.name = `concrete:${face}`;
  const uniforms = { cMap: { value: o.map ?? null }, cRelief: { value: o.relief ?? null } };
  m.customProgramCacheKey = () => `concrete:${key}`;
  m.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, uniforms);
    s.vertexShader = s.vertexShader
      .replace("#include <common>", `#include <common>
attribute vec4 stone;
attribute float rim;
${face === "fresh" ? "attribute vec3 rest;\nvarying vec3 vNow;" : ""}
varying vec4 vStone;
varying float vRim;
varying vec3 vRest;
varying vec3 vFlat;
varying mat3 vFrame;
varying vec2 vAt;`)
      .replace("#include <begin_vertex>", `#include <begin_vertex>
vStone = stone;
vRim = rim;
vRest = ${face === "fresh" ? "rest;\nvNow = position" : "position"};
vFlat = normal;
vAt = uv;
vFrame = normalMatrix;
#ifdef USE_INSTANCING
vFrame = normalMatrix * mat3(instanceMatrix);
// Each its own part of the rock, at its true size, and the same wherever it goes.
vRest = vRest * length(instanceMatrix[0].xyz) + 5.0 * fract(float(gl_InstanceID) * vec3(0.618, 0.414, 0.732));
#endif
#ifdef USE_BATCHING
vFrame = normalMatrix * mat3(getBatchingMatrix(getIndirectIndex(gl_DrawID)));
#endif`);
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", `#include <common>
#define LAYERS ${o.coarse ? 7 : 6}
varying vec4 vStone;
varying float vRim;
varying vec3 vRest;
${face === "fresh" ? "varying vec3 vNow;" : ""}
varying vec3 vFlat;
varying mat3 vFrame;
varying vec2 vAt;
uniform sampler2D cMap;
uniform sampler2D cRelief;
vec3 cBump;
float cRough;
${FIELD}
${LOOK}`)
      .replace("#include <color_fragment>", `#include <color_fragment>
{
  vec3 p = vRest;
  float px = max(length(dFdx(p)), length(dFdy(p)));
  cBump = vec3(0.0);
  cRough = 0.9;
  vec4 t = texture2D(cMap, vAt);
  ${{
    sawn: "vec3 c = cSawn(p, vStone, px, vRim);",
    cast: "vec3 c = cCast(p, px);",
    trowelled: "vec3 c = cTrowelled(p, px);",
    slab: "vec3 c = cSlab(p, px, vStone, vFlat);",
    broken: "vec3 c = cBroken(p, px);",
    piece: "vec3 c = vRim < 2.5 ? cCast(p, px) : vRim < 3.5 ? cTrowelled(p, px) : vRim < 4.5 ? cMapped(p, px, t, vStone.w < 0.0) : cBroken(p, px);",
    crushed: "vec3 c = cCrushed(p, vStone, px);",
    rubble: "vec3 c = cRubble(p, px);",
    pile: "vec3 c = cPile(p, px);",
    powder: "vec3 c = cPowder(p, px, vRim);",
    fresh: "vec3 c = cFresh(p, vNow, px);",
  }[face]}
  diffuseColor.rgb *= c;
}`)
      .replace("#include <roughnessmap_fragment>", "float roughnessFactor = clamp(cRough, 0.05, 1.0);")
      .replace("#include <normal_fragment_maps>", `#include <normal_fragment_maps>
{
  vec3 flatN = normalize(vFlat);
  ${face === "piece" ? "vec3 lean = texture2D(cRelief, vAt).xyz * 2.0 - 1.0; if (vRim > 3.5 && vRim < 4.5) flatN = normalize(lean * (vStone.w < 0.0 ? -1.0 : 1.0));" : ""}
  normal = normalize(vFrame * normalize(flatN + cBump - 0.5 * flatN * dot(flatN, cBump)));
}`);
  };
  if (!o.map && !o.own) cache.set(name, m);
  return m;
}

/** Gathers polygons for {@link concrete}: position, normal, stone and how near a point is to its polygon's edge. */
export class Skin {
  private readonly at: number[] = [];
  private readonly out: number[] = [];
  private readonly stone: number[] = [];
  private readonly rim: number[] = [];
  /** A flat convex polygon, anticlockwise from outside, as a fan about its middle. */
  fan(poly: P3[], n: P3, stone: readonly number[]) {
    const c: P3 = [0, 0, 0];
    for (const p of poly) for (let k = 0; k < 3; k++) c[k] = c[k]! + p[k]! / poly.length;
    for (let i = 0; i < poly.length; i++) {
      this.at.push(...c, ...poly[i]!, ...poly[(i + 1) % poly.length]!);
      this.rim.push(1, 0, 0);
      for (let k = 0; k < 3; k++) {
        this.out.push(...n);
        this.stone.push(...stone);
      }
    }
    return this;
  }
  tri(a: P3, b: P3, c: P3, n: P3, stone: readonly number[]) {
    this.at.push(...a, ...b, ...c);
    this.rim.push(1, 1, 1);
    for (let k = 0; k < 3; k++) {
      this.out.push(...n);
      this.stone.push(...stone);
    }
    return this;
  }
  get empty() {
    return !this.at.length;
  }
  build(): THREE.BufferGeometry {
    const g = new THREE.BufferGeometry();
    const n = this.at.length / 3;
    g.setAttribute("position", new THREE.Float32BufferAttribute(this.at, 3));
    g.setAttribute("normal", new THREE.Float32BufferAttribute(this.out, 3));
    g.setAttribute("uv", new THREE.Float32BufferAttribute(new Float32Array(n * 2), 2));
    g.setAttribute("stone", new THREE.Float32BufferAttribute(this.stone, 4));
    g.setAttribute("rim", new THREE.Float32BufferAttribute(this.rim, 1));
    g.computeBoundingSphere();
    return g;
  }
}
/** Gives any geometry the attributes {@link concrete} reads: mortar all over unless told otherwise. */
export function plain(g: THREE.BufferGeometry, stone: readonly [number, number, number, number] = [0, 0, 0, 0]): THREE.BufferGeometry {
  const n = g.getAttribute("position").count;
  const s = new Float32Array(n * 4);
  for (let i = 0; i < n; i++) s.set(stone, i * 4);
  g.setAttribute("stone", new THREE.BufferAttribute(s, 4));
  g.setAttribute("rim", new THREE.BufferAttribute(new Float32Array(n).fill(1), 1));
  if (!g.getAttribute("uv")) g.setAttribute("uv", new THREE.BufferAttribute(new Float32Array(n * 2), 2));
  return g;
}

/* ---------- The cube ---------- */

export interface Cube {
  group: THREE.Group;
  /** Draws every loose stone `out` metres from its socket. */
  pull(out: number): void;
}
const FACES: P3[] = [[0, 0, 1], [1, 0, 0], [0, 0, -1], [-1, 0, 0], [0, 1, 0]];

/**
 * The cube, standing on the origin, in short steps for `slowly`. `least` is the smallest stone made as a solid; the
 * material draws those below 11 mm. The largest cut stones, `loose` of them, can come out.
 */
export function* cubeInSteps(o: { least?: number; seed?: number; loose?: number; detail?: "full" | "light" } = {}): Generator<void, Cube> {
  const h = YARD / 2;
  const light = o.detail === "light";
  const least = o.least ?? (light ? 0.016 : 0.0125);
  const margin = 0.03;
  const near = (x: number, y: number, z: number, reach: number) => {
    const out = Math.max(Math.abs(x), y, Math.abs(z)) - h;
    // The underside stands on the ground and is not dressed.
    return y > -h - reach && out < reach && out > -reach;
  };
  // A stone that doesn't fit moves along the face it is nearest to and stays as deep in it, so that no depth fills up more
  // than another.
  const along = (c: P3, r: () => number): P3 => {
    const deep = [Math.abs(c[0]), c[1], Math.abs(c[2])];
    const axis = deep.indexOf(Math.max(...deep));
    const room = Math.max(h, deep[axis]!);
    return c.map((q, k) => (k === axis ? q : (r() * 2 - 1) * room)) as P3;
  };
  const stones = yield* packInSteps({ half: [h + margin, h + margin, h + margin], share: 0.42, least, seed: o.seed ?? 57, keep: near, again: along });
  const group = new THREE.Group();
  group.position.y = h;
  const skin = new Skin();
  const cuts = FACES.map((n): Plane => ({ n, d: h }));
  const holes: { poly: P3[]; stone: number }[][] = FACES.map(() => []);
  // Each face as a square, cut down by the planes of every stone that reaches it.
  const squares = FACES.map((n) => {
    const [u, v] = across(n);
    return [[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([a, b]) => [0, 1, 2].map((k) => (n[k]! + u[k]! * a! + v[k]! * b!) * h) as P3);
  });
  for (let i = 0; i < stones.count; i++) {
    yield;
    const c: P3 = [stones.position[i * 3]!, stones.position[i * 3 + 1]!, stones.position[i * 3 + 2]!];
    const reach = stones.reach[i]!;
    let planes: Plane[] | undefined;
    let tone: number[] | undefined;
    FACES.forEach((n, f) => {
      if (Math.abs(dot(c, n) - h) >= reach) return;
      planes ??= planesOf(stones, i);
      let poly = squares[f]!;
      for (const p of planes) if ((poly = trim(poly, p)).length < 3) return;
      const inside = Math.max(...[0, 1, 2].map((k) => (n[k] ? 0 : Math.abs(c[k]!)))) < h - reach - 0.002;
      if (inside && stones.size[i]! > 0.014 && dot(c, n) < h + reach * 0.12 && dot(c, n) > h - reach * 0.55) {
        holes[f]!.push({ poly, stone: i });
        return;
      }
      skin.fan(poly.map((p) => [p[0] + n[0] * 4e-5, p[1] + n[1] * 4e-5, p[2] + n[2] * 4e-5]), n, (tone ??= looks(i)));
    });
  }
  // The largest cuts are loose; the rest of the candidates stay in the face.
  const ways: P3[] = [];
  const pulled: THREE.BufferGeometry[] = [];
  const each = Math.round((o.loose ?? (light ? 15 : 60)) / FACES.length);
  for (const [f, n] of FACES.entries()) {
    yield;
    const [u, v] = across(n);
    const flat = (p: P3) => new THREE.Vector2(dot(p, u), dot(p, v));
    const area = (poly: P3[]) => Math.abs(THREE.ShapeUtils.area(poly.map(flat)));
    const list = holes[f]!.map((q) => ({ ...q, area: area(q.poly) })).sort((a, b) => b.area - a.area);
    const out = list.slice(0, each);
    for (const q of list.slice(each)) skin.fan(q.poly.map((p) => [p[0] + n[0] * 4e-5, p[1] + n[1] * 4e-5, p[2] + n[2] * 4e-5]), n, looks(q.stone));
    const paths = [squares[f]!, ...out.map((q) => [...q.poly].reverse())];
    const at = paths.flat();
    for (const [a, b, c] of THREE.ShapeUtils.triangulateShape(paths[0]!.map(flat), paths.slice(1).map((p) => p.map(flat)))) {
      const [p, q, r] = [at[a!]!, at[b!]!, at[c!]!];
      const up = dot(cross([q[0] - p[0], q[1] - p[1], q[2] - p[2]], [r[0] - p[0], r[1] - p[1], r[2] - p[2]]), n) > 0;
      skin.tri(p, up ? q : r, up ? r : q, n, [0, 0, 0, 0]);
    }
    for (const q of out) {
      yield;
      const planes = [...planesOf(stones, q.stone), ...cuts.filter((_, k) => k === f)];
      const faces = solidOf(planes, 0.2 + h * 2);
      const piece = new Skin();
      const tone = looks(q.stone);
      faces.forEach((poly, k) => {
        if (!poly.length) return;
        const cut = k === planes.length - 1;
        piece.fan(poly, planes[k]!.n, tone);
        if (cut) return;
        // The socket: the same faces seen from within, in paste.
        const m = planes[k]!.n;
        skin.fan([...poly].reverse(), [-m[0], -m[1], -m[2]], [0, 0, 0, -1]);
      });
      ways.push(n);
      pulled.push(piece.build());
    }
  }
  yield;
  const material = concrete("sawn", { coarse: least > 0.012 });
  const body = new THREE.Mesh(still(skin.build()), material);
  yield;
  body.castShadow = body.receiveShadow = true;
  group.add(body);
  const floor = new THREE.Mesh(plain(new THREE.PlaneGeometry(YARD, YARD).rotateX(Math.PI / 2)), material);
  floor.position.y = -h;
  group.add(floor);
  const points = pulled.reduce((s, g) => s + g.getAttribute("position").count, 0);
  const parts = new THREE.BatchedMesh(Math.max(1, pulled.length), Math.max(3, points), 0, material);
  parts.castShadow = parts.receiveShadow = true;
  parts.frustumCulled = parts.perObjectFrustumCulled = false;
  parts.sortObjects = false;
  for (const g of pulled) {
    parts.addInstance(parts.addGeometry(g));
    g.dispose();
  }
  if (pulled.length) group.add(parts);
  const m = new THREE.Matrix4();
  const cube: Cube = {
    group,
    pull(out) {
      ways.forEach((way, i) => parts.setMatrixAt(i, m.makeTranslation(way[0] * out, way[1] * out, way[2] * out)));
    },
  };
  cube.pull(0);
  return cube;
}

/* ---------- Loose stones ---------- */

interface FreeStones {
  group: THREE.Group;
  /** Sieve size of each, metres. */
  size: Float32Array;
  /** Puts every stone in its place: middles as x, y, z and turns as quaternions, one after another. */
  place(position: ArrayLike<number>, turn: ArrayLike<number>): void;
}
/** Stones on their own, graded as No. 57. Eight draw calls however many. */
function makeStones(count: number, o: { seed?: number; least?: number } = {}): FreeStones {
  const r = rng(o.seed ?? 21);
  // By number, not by mass: small stones are many. But the larger are more often on top.
  const pool = atOnce(sizes(o.least ?? 0.0125, 0.05, r));
  const size = new Float32Array(count);
  const rows: number[][] = SIMPLE.map(() => []);
  for (let i = 0; i < count; i++) {
    size[i] = Math.max(pool[Math.floor(r() * pool.length)]!.size, pool[Math.floor(r() * pool.length)]!.size);
    rows[i % SIMPLE.length]!.push(i);
  }
  const group = new THREE.Group();
  const meshes = SIMPLE.map((k, f) => {
    const g = plain(shapeOf(k));
    const tone = new Float32Array(Math.max(1, rows[f]!.length) * 4);
    rows[f]!.forEach((i, j) => tone.set(looks(i, 4), j * 4));
    g.setAttribute("stone", new THREE.InstancedBufferAttribute(tone, 4));
    const m = new THREE.InstancedMesh(g, concrete("crushed"), Math.max(1, rows[f]!.length));
    m.castShadow = m.receiveShadow = true;
    m.frustumCulled = false;
    group.add(m);
    return m;
  });
  const [m, p, q, s] = [new THREE.Matrix4(), new THREE.Vector3(), new THREE.Quaternion(), new THREE.Vector3()];
  return {
    group, size,
    place(position, turn) {
      meshes.forEach((mesh, f) => {
        let n = 0;
        for (const i of rows[f]!) {
          p.set(position[i * 3]!, position[i * 3 + 1]!, position[i * 3 + 2]!);
          q.set(turn[i * 4]!, turn[i * 4 + 1]!, turn[i * 4 + 2]!, turn[i * 4 + 3]!);
          mesh.setMatrixAt(n++, m.compose(p, q, s.setScalar(size[i]!)));
        }
        mesh.instanceMatrix.needsUpdate = true;
      });
    },
  };
}

/* ---------- What goes in ---------- */

/** One cubic yard of ordinary ready mix, 28 MPa: solid volume of each part, m³. They add up to 0.7646. */
export const MIX = { stone: 0.3211, sand: 0.2063, cement: 0.055, slag: 0.0199, ash: 0.0133, water: 0.1337, air: 0.0153 } as const;
export type Part = keyof typeof MIX;
type Dry = "stone" | "sand" | "cement" | "slag" | "ash";
/** How each lies in a heap: share of voids when tipped loose, angle of repose in degrees, how blunt the top is and how rough the side (m). */
export const HEAP: Record<Dry, { voids: number; repose: number; blunt: number; rough: number }> = {
  stone: { voids: 0.42, repose: 40, blunt: 0.1, rough: 0.012 },
  sand: { voids: 0.38, repose: 34, blunt: 0.09, rough: 0.0035 },
  cement: { voids: 0.52, repose: 30, blunt: 0.2, rough: 0.007 },
  slag: { voids: 0.585, repose: 31, blunt: 0.18, rough: 0.0055 },
  ash: { voids: 0.58, repose: 27, blunt: 0.26, rough: 0.005 },
};
const TINT: Record<Dry, string> = { stone: "#ffffff", sand: "#ffffff", cement: "#80827d", slag: "#dedbd0", ash: "#a08f78" };

/** One part of the yard, standing on the ground at its own origin. */
export interface Amount {
  group: THREE.Group;
  /** Radius on the ground and height, metres. */
  readonly radius: number;
  readonly height: number;
  /** Shows `volume` cubic metres of solid material. */
  set(volume: number): void;
}
export interface Heap extends Amount {
  /** What it is made of, its own, so that its colour can change. */
  stuff: THREE.MeshStandardMaterial;
}
/** `volume` cubic metres of solid material in a heap, which is larger by its voids. Any other amount is the same heap to scale. */
export function* heapInSteps(kind: Dry, volume: number = MIX[kind], o: { detail?: "full" | "light"; seed?: number } = {}): Generator<void, Heap> {
  const fine = o.detail !== "light";
  const { voids, repose, blunt, rough } = HEAP[kind];
  const seed = (o.seed ?? 3) + kind.length * 7 + kind.charCodeAt(0);
  const r = rng(seed);
  const n = new Noise3(seed);
  const powder = kind !== "stone" && kind !== "sand";
  const [na, nr] = fine ? [112, 44] : [36, 12];
  const slope = (repose * Math.PI) / 180;
  const steep = Math.tan(slope);
  // Slips: the side has let go below a scar and run out at the foot.
  const many = powder ? 5 : kind === "sand" ? 3 : 0;
  const slips = Array.from({ length: many }, (_, i) => ({ a: ((i + r() * 0.7) * TAU) / many, wide: 0.22 + 0.3 * r(), from: 0.2 + 0.4 * r(), deep: (powder ? 0.075 : 0.02) * (0.6 + 0.7 * r()) }));
  /** How far the side has dropped at a place, and how cracked it is there. */
  const scar = (s: number, a: number): [number, number] => {
    let [drop, cake] = [0, 0];
    for (const c of slips) {
      let off = Math.abs(a - c.a) % TAU;
      if (off > Math.PI) off = TAU - off;
      off /= c.wide;
      if (off >= 1.3) continue;
      const from = c.from + 0.05 * n.fbm(Math.cos(a) * 5, Math.sin(a) * 5, c.a, 3) + 0.35 * (off * c.wide) ** 2;
      const t = (s - from) / (1.02 - from);
      drop += (1 - smoothstep(0.8, 1, off)) * c.deep * smoothstep(0, 0.03, t) * (1 - 2.1 * clamp01(t));
      cake = Math.max(cake, (1 - smoothstep(0.03, 0.22, Math.abs(t))) * (1 - smoothstep(0.9, 1.3, off)));
    }
    return [drop, cake];
  };
  /** The heap with a foot of radius 1, a share `s` of the way out: radius, height and cracking. Any other size is this one to scale. */
  const lie = (s: number, a: number): [number, number, number] => {
    const [x, z] = [Math.cos(a), Math.sin(a)];
    const [drop, cake] = scar(s, a);
    const cone = steep * (Math.hypot(1, blunt) - Math.hypot(s, blunt));
    const lumpy = (powder ? 0.02 : 0.012) * n.fbm(s * x * 6, 4, s * z * 6, 3) * (1 - s);
    return [s * (1 + 0.07 * n.fbm(x * 1.3, z * 1.3, 2, 3)), Math.max(0, cone + lumpy - drop * (1 - smoothstep(0.9, 1, s))), cake];
  };
  const unitAt = new Float32Array((nr * na + 1) * 3);
  const rim = new Float32Array(nr * na + 1);
  unitAt[1] = lie(0, 0)[1];
  let unitVolume = 0;
  for (let j = 1; j <= nr; j++)
    for (let i = 0; i < na; i++) {
      const a = (i / na) * TAU;
      const [q, y, cake] = lie(j / nr, a);
      const k = (j - 1) * na + i + 1;
      unitAt.set([Math.sin(a) * q, y, Math.cos(a) * q], k * 3);
      rim[k] = cake;
      unitVolume += (y * q * q * TAU) / (j * na);
    }
  const index: number[] = [];
  for (let i = 0; i < na; i++) {
    const b = (i + 1) % na;
    index.push(0, i + 1, b + 1);
    for (let j = 0; j < nr - 1; j++) index.push(j * na + i + 1, (j + 1) * na + i + 1, (j + 1) * na + b + 1, j * na + i + 1, (j + 1) * na + b + 1, j * na + b + 1);
  }
  const g = new THREE.BufferGeometry();
  const at = new Float32Array(unitAt.length);
  g.setAttribute("position", new THREE.BufferAttribute(at, 3));
  g.setIndex(index);
  plain(g);
  g.setAttribute("rim", new THREE.BufferAttribute(rim, 1));
  const group = new THREE.Group();
  const face: Face = kind === "stone" ? "rubble" : kind === "sand" ? "pile" : "powder";
  const stuff = concrete(face, { tint: TINT[kind], own: true });
  const mesh = new THREE.Mesh(g, stuff);
  mesh.castShadow = mesh.receiveShadow = true;
  group.add(mesh);

  const turned = () => new THREE.Quaternion(r() - 0.5, r() - 0.5, r() - 0.5, r() - 0.5).normalize();
  yield;
  // Stones lying on the stone heap, a few of them rolled clear of it.
  const count = kind === "stone" ? (fine ? 4300 : 260) : 0;
  const stones = count ? makeStones(count, { seed, least: 0.0135 }) : undefined;
  const lies = Array.from({ length: count }, () => ({ s: Math.sqrt(r()) * (r() < 0.035 ? 1.16 : 1.005), a: r() * TAU, up: r() * 0.8 - 0.2 }));
  const turns = new Float32Array(count * 4);
  const places = new Float32Array(count * 3);
  for (let i = 0; i < count; i++) turned().toArray(turns, i * 4);
  if (stones) group.add(stones.group);
  yield;
  // Clods that broke off a powder and ran to the foot of a slip.
  const bits = Array.from({ length: powder && fine ? 80 : 0 }, (_, i) => {
    const c = slips[i % slips.length]!;
    return { a: c.a + (r() + r() - 1) * c.wide * 1.1, s: 0.72 + 0.36 * r() ** 0.7, size: 0.002 + 0.011 * r() ** 4, turn: turned() };
  });
  const clods = bits.length ? new THREE.InstancedMesh(clod(seed), concrete("powder", { tint: TINT[kind] }), bits.length) : undefined;
  if (clods) {
    clods.castShadow = clods.receiveShadow = true;
    clods.frustumCulled = false;
    group.add(clods);
  }
  const k = Math.cbrt(volume / (1 - voids) / unitVolume);
  const edge = rough * Math.min(1, k * 2);
  const f = kind === "stone" ? 45 : 26;
  for (let i = 0; i < at.length; i += 3) {
    if (i % 600 === 0) yield;
    const [x, y, z] = [unitAt[i]! * k, unitAt[i + 1]! * k, unitAt[i + 2]! * k];
    at[i] = x;
    at[i + 1] = Math.max(0, y + Math.min(1, y * 40) * edge * (n.fbm(x * f, y * f, z * f, 3) + 0.5 * n.fbm(x * f * 4, y * f * 4, z * f * 4, 2)));
    at[i + 2] = z;
  }
  g.computeVertexNormals();
  yield;
  if (stones) {
    lies.forEach(({ s, a, up }, i) => {
      const [q, y] = lie(Math.min(1, s), a);
      const out = q * k * Math.max(1, s);
      places.set([Math.sin(a) * out, Math.max(y * k + up * stones.size[i]! * 0.7, stones.size[i]! * 0.36), Math.cos(a) * out], i * 3);
    });
    yield;
    stones.place(places, turns);
  }
  const [m, p, scale] = [new THREE.Matrix4(), new THREE.Vector3(), new THREE.Vector3()];
  bits.forEach(({ a, s, size, turn }, i) => {
    const [q, y] = lie(Math.min(1, s), a);
    const out = q * k * Math.max(1, s);
    const big = size * Math.min(1, k * 2);
    clods!.setMatrixAt(i, m.compose(p.set(Math.sin(a) * out, y * k + big * 0.55, Math.cos(a) * out), turn, scale.setScalar(big)));
  });
  return {
    group, stuff,
    get radius() {
      return k * group.scale.x;
    },
    get height() {
      return k * unitAt[1]! * group.scale.x;
    },
    set(solid) {
      // A handful is as good as nothing.
      group.visible = solid > 1e-5;
      group.scale.setScalar(Math.cbrt(Math.max(1e-5, solid) / volume));
    },
  };
}
/** A lump of caked powder, about 1 in radius. */
function clod(seed: number): THREE.BufferGeometry {
  const g = new THREE.IcosahedronGeometry(1, 1);
  const n = new Noise3(seed);
  const p = g.getAttribute("position");
  const v = new THREE.Vector3();
  for (let i = 0; i < p.count; i++) {
    v.fromBufferAttribute(p, i);
    v.multiplyScalar(1 + 1.1 * n.fbm(v.x * 1.4, v.y * 1.4, v.z * 1.4, 2));
    p.setXYZ(i, v.x, v.y * 0.75, v.z);
  }
  g.computeVertexNormals();
  return plain(g);
}

/** The clear vessel the water stands in: inner radius, height, wall and base. */
export const VESSEL = { r: 0.25, h: 0.8, wall: 0.006, base: 0.018 } as const;
/**
 * Water, followed ray by ray: a line of sight bends as it goes in, runs to the far wall, the surface or the bottom, and
 * leaves bent again or is thrown back, up to four times. What it meets outside is the scene's environment, or the dark floor.
 */
function waterStuff(): { material: THREE.MeshStandardMaterial; level: { value: number } } {
  const level = { value: 0.5 };
  const m = new THREE.MeshStandardMaterial({ name: "water", color: "#000000", roughness: 0.03, transparent: true });
  m.onBeforeCompile = (s) => {
    s.uniforms["wLevel"] = level;
    s.vertexShader = s.vertexShader
      .replace("#include <common>", "#include <common>\nvarying vec3 vIn;\nvarying vec3 vOutward;\nvarying vec3 vEye;\nvarying mat3 vWorld;")
      .replace("#include <begin_vertex>", "#include <begin_vertex>\nvIn = position;\nvOutward = normal;\nvEye = (inverse(modelMatrix) * vec4(cameraPosition, 1.0)).xyz;\nvWorld = mat3(modelMatrix);");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", `#include <common>
varying vec3 vIn;
varying vec3 vOutward;
varying vec3 vEye;
varying mat3 vWorld;
uniform float wLevel;
float wFresnel(float c) { return 0.02 + 0.98 * pow(1.0 - clamp(c, 0.0, 1.0), 5.0); }`)
      .replace("#include <opaque_fragment>", `
#if defined(USE_ENVMAP) && defined(ENVMAP_TYPE_CUBE_UV)
{
  const float R = ${VESSEL.r.toFixed(4)};
  vec3 d = normalize(vIn - vEye), n = normalize(vOutward);
  float f = wFresnel(-dot(d, n));
  vec3 t = refract(d, n, 1.0 / 1.333), at = vIn, light = vec3(0.0);
  vec3 over = textureCubeUV(envMap, envMapRotation * vec3(0.0, 1.0, 0.0), 0.8).rgb * envMapIntensity;
  float left = 1.0, run = 0.0, solid = 0.0;
  for (int i = 0; i < 4; i++) {
    float a = dot(t.xz, t.xz), b = dot(at.xz, t.xz), c = dot(at.xz, at.xz) - R * R;
    float side = a > 1e-6 ? (-b + sqrt(max(0.0, b * b - a * c))) / a : 1e3;
    float cap = t.y > 1e-5 ? (wLevel - at.y) / t.y : t.y < -1e-5 ? -at.y / t.y : 1e3;
    float go = max(0.0, min(side, cap));
    at += t * go;
    run += go;
    vec3 thin = exp(-vec3(0.62, 0.16, 0.1) * run);
    if (cap < side && t.y < 0.0) {
      // The base, under a net of light the surface throws down.
      float net = pow(abs(sin(at.x * 23.0 + 2.0 * sin(at.z * 17.0)) * sin(at.z * 27.0 + 2.0 * sin(at.x * 19.0))), 0.5);
      light += left * thin * over * vec3(0.3, 0.26, 0.22) * (1.1 - 0.25 * net);
      solid += left;
      break;
    }
    vec3 wall = cap < side ? vec3(0.0, 1.0, 0.0) : vec3(at.x / R, 0.0, at.z / R);
    vec3 leave = refract(t, -wall, 1.333);
    float back = 1.0;
    if (dot(leave, leave) > 0.5) {
      back = wFresnel(dot(leave, wall));
      vec3 far = vWorld * leave;
      vec3 sky = textureCubeUV(envMap, envMapRotation * far, 0.12).rgb * envMapIntensity;
      float up = smoothstep(-0.03, 0.05, far.y);
      light += left * (1.0 - back) * thin * sky * up;
      solid += left * (1.0 - back) * up;
    }
    left *= back;
    t = reflect(t, -wall);
  }
  vec3 glint = textureCubeUV(envMap, envMapRotation * (vWorld * reflect(d, n)), 0.05).rgb * envMapIntensity;
  // Daylight scattered back out of the water itself; and what is behind shows through where a ray went straight on.
  light += over * vec3(0.012, 0.06, 0.07) * (1.0 - exp(-2.6 * run));
  outgoingLight = light * (1.0 - f) + glint * f + reflectedLight.directSpecular;
  diffuseColor.a = clamp(0.5 + 0.5 * max(solid, f), 0.0, 1.0);
}
#endif
#include <opaque_fragment>`);
  };
  m.customProgramCacheKey = () => "water";
  return { material: m, level };
}
/** Water in a clear cylinder, its surface drawn up 3 mm where it meets the wall. `set` takes cubic metres. */
export function makeWater(volume: number = MIX.water, o: { detail?: "full" | "light" } = {}): Amount {
  const seg = o.detail === "light" ? 32 : 96;
  const { r: R, h, wall, base } = VESSEL;
  const group = new THREE.Group();
  const { material, level } = waterStuff();
  // Up the wall, then the curl of the meniscus in to the middle. Radius, height (0 the foot, 1 the level) and normal.
  const profile: [number, number, number, number][] = [[R - 0.0004, 0, 1, 0], [R - 0.0004, 1, 1, 0]];
  const capillary = 0.0027;
  for (const d of [0, 0.0006, 0.0015, 0.003, 0.0055, 0.009, 0.016]) {
    const y = 0.003 * Math.exp(-d / capillary);
    const l = Math.hypot(1, y / capillary);
    profile.push([R - 0.0004 - d, 1 + y, -y / capillary / l, 1 / l]);
  }
  profile.push([0, 1, 0, 1]);
  const n = profile.length;
  const pos = new Float32Array(n * (seg + 1) * 3);
  const out = new Float32Array(pos.length);
  const index: number[] = [];
  const angle = (i: number) => (i / seg) * TAU;
  for (let i = 0; i <= seg; i++)
    profile.forEach(([, , nr, ny], j) => {
      const [a, k] = [angle(i), i * n + j];
      out.set([Math.sin(a) * nr, ny, Math.cos(a) * nr], k * 3);
      if (i < seg && j < n - 1) index.push(k, k + n, k + n + 1, k, k + n + 1, k + 1);
    });
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.BufferAttribute(pos, 3));
  g.setAttribute("normal", new THREE.BufferAttribute(out, 3));
  g.setIndex(index);
  const water = new THREE.Mesh(g, material);
  water.position.y = base;
  const clear = new THREE.MeshPhysicalMaterial({ name: "acrylic", color: "#e9f3f5", roughness: 0.04, transparent: true, opacity: 0.1, envMapIntensity: 1.6, depthWrite: false, side: THREE.DoubleSide });
  const edge = new THREE.MeshPhysicalMaterial({ name: "acrylic edge", color: "#cfe3e6", roughness: 0.12, transparent: true, opacity: 0.5, envMapIntensity: 1.6 });
  const shell = new THREE.Mesh(new THREE.CylinderGeometry(R + wall, R + wall, h, seg, 1, true).translate(0, base + h / 2, 0), clear);
  shell.renderOrder = 4;
  const lip = new THREE.Mesh(new THREE.RingGeometry(R, R + wall, seg).rotateX(-Math.PI / 2).translate(0, base + h, 0), edge);
  const foot = new THREE.Mesh(new THREE.CylinderGeometry(R + 0.022, R + 0.022, base, seg).translate(0, base / 2, 0), edge);
  // A mark for every ten litres, a long one every fifty.
  const ticks: number[] = [];
  for (let i = 1; i * 0.01 < h * Math.PI * R * R; i++) {
    const arc = new THREE.CylinderGeometry(R + wall + 0.0004, R + wall + 0.0004, 0.0016, 6, 1, true, 0.35, i % 5 ? 0.07 : 0.15);
    ticks.push(...arc.translate(0, base + (i * 0.01) / (Math.PI * R * R), 0).toNonIndexed().getAttribute("position").array);
    arc.dispose();
  }
  const lines = new THREE.BufferGeometry();
  lines.setAttribute("position", new THREE.Float32BufferAttribute(ticks, 3));
  lines.computeVertexNormals();
  group.add(water, shell, lip, foot, new THREE.Mesh(lines, new THREE.MeshStandardMaterial({ name: "ticks", color: "#dfe4e4", roughness: 0.6, side: THREE.DoubleSide })));
  const set = (v: number) => {
    const y = Math.min(h - 0.01, Math.max(0.001, v / (Math.PI * R * R)));
    level.value = y;
    for (let i = 0; i <= seg; i++) profile.forEach(([q, t], j) => pos.set([Math.sin(angle(i)) * q, t < 1 ? 0 : y + t - 1, Math.cos(angle(i)) * q], (i * n + j) * 3));
    g.getAttribute("position").needsUpdate = true;
    g.computeBoundingSphere();
  };
  set(volume);
  return { group, radius: R + 0.022, height: h + base, set };
}
/** Air: a cube of that volume, marked out and empty. */
export function makeAir(volume: number = MIX.air): Amount {
  const group = new THREE.Group();
  const dash = 13;
  const bars = new THREE.InstancedMesh(new THREE.BoxGeometry(1, 1, 1), new THREE.MeshBasicMaterial({ name: "outline", color: "#eaf6fa" }), 12 * dash);
  bars.frustumCulled = false;
  group.add(bars);
  const [m, p, s, none] = [new THREE.Matrix4(), new THREE.Vector3(), new THREE.Vector3(), new THREE.Quaternion()];
  const api = {
    group, radius: 0, height: 0,
    set(v: number) {
      const a = Math.cbrt(Math.max(0, v));
      api.radius = a / 2;
      api.height = a;
      let i = 0;
      for (let axis = 0; axis < 3; axis++)
        for (const u of [-0.5, 0.5])
          for (const w of [-0.5, 0.5])
            for (let k = 0; k < dash; k++) {
              // Unbroken at the corners, so that they read.
              const long = (a / dash) * (k === 0 || k === dash - 1 ? 1 : 0.5);
              const c = [0, 0, 0];
              c[axis] = ((k + 0.5) / dash - 0.5) * a;
              c[(axis + 1) % 3] = u * a;
              c[(axis + 2) % 3] = w * a;
              s.setScalar(0.004).setComponent(axis, long);
              bars.setMatrixAt(i++, m.compose(p.set(c[0]!, c[1]! + a / 2 + 0.001, c[2]!), none, s));
            }
      bars.instanceMatrix.needsUpdate = true;
    },
  };
  api.set(volume);
  return api;
}

/* ---------- The slump test ---------- */

/** ASTM C143: mould radii at the top and foot and its height, sheet thickness, base plate, tamping rod (radius, length); weights in kg. */
export const SLUMP = { top: 0.05, foot: 0.1, h: 0.3, sheet: 0.0016, plate: [0.76, 0.6], rod: [0.008, 0.6], volume: 0.005498, mass: 12.8, mould: 1.9 } as const;
const LAYERS = 48;
/** Radius of the mould a share `v` of the way up. */
const inMould = (v: number) => lerp(SLUMP.foot, SLUMP.top, v);
/** Side of a pile: radius and height of what was layer i, counted from the foot. */
interface Side {
  r: Float64Array;
  y: Float64Array;
}
/**
 * The side for a yield stress given as a share of ρgH. The weight above a layer over twice its area is the shear in it; a
 * layer that can't bear that spreads until it can, and gets thinner by as much.
 */
function sideOf(yields: number): Side {
  const { top, h } = SLUMP;
  const spread = (v: number) => {
    const q = inMould(v);
    const above = ((1 - v) / 3) * (q * q + q * top + top * top);
    return Math.max(q, Math.sqrt(above / (2 * yields)));
  };
  const [r, y] = [new Float64Array(LAYERS + 1), new Float64Array(LAYERS + 1)];
  /** How thick a layer still is, as a share of what it was, by the theory, and on the average of all layers. */
  const left = (v: number) => (inMould(v) / spread(v)) ** 2;
  let mean = 0;
  for (let i = 1; i <= LAYERS; i++) mean += left((i - 0.5) / LAYERS) / LAYERS;
  // The theory leaves the upper layers as they were. Real concrete gives a little there too, and so less at the foot.
  const thick = (v: number) => lerp(left(v), mean, 0.42);
  for (let i = 0; i <= LAYERS; i++) {
    r[i] = inMould(i / LAYERS) / Math.sqrt(thick(i / LAYERS));
    if (i) y[i] = y[i - 1]! + (h / LAYERS) * thick((i - 0.5) / LAYERS);
  }
  // The theory takes no account of the plate's drag and runs out to a feather edge. Real concrete can't be thinner there
  // than its stones, so the foot stops short and is blunt; `draw` gives the volume back.
  const blunt = Math.min(0.022, y[LAYERS]! / 3);
  const stop = r[y.findIndex((q) => q >= blunt)]!;
  for (let i = 0; y[i]! < blunt; i++) r[i] = Math.min(r[i]!, stop + 0.009 * Math.sqrt(Math.max(0, 1 - (y[i]! / blunt) ** 2)));
  return { r, y };
}
/** Yield stress, as a share of ρgH, of concrete that slumps this many metres. */
export function yieldFor(slump: number): number {
  let [stiff, soft] = [0.5, 0.002];
  for (let i = 0; i < 40; i++) {
    const mid = Math.sqrt(stiff * soft);
    if (SLUMP.h - sideOf(mid).y[LAYERS]! < slump) stiff = mid;
    else soft = mid;
  }
  return Math.sqrt(stiff * soft);
}
export interface SlumpPose {
  /** Slump the concrete comes to rest at, millimetres, 0 to 250. */
  slump: number;
  /** How far the mould is raised off the plate, metres. The concrete follows it down. */
  lift: number;
  /** 0 above the pile, 1 upside down beside it with the rod across, as the slump is measured. */
  aside: number;
}
/** A run of the test as a solver gives it, from the moment the mould is gone: heights over a square plate, m, row by row. */
export interface SlumpRecord {
  /** Cells along a side of the plate, and the side of a cell. */
  side: number;
  cell: number;
  /** Pictures a second. */
  rate: number;
  frames: readonly Float32Array[];
}
export interface SlumpTest {
  group: THREE.Group;
  /** Yield stress of the concrete, Pa. */
  readonly stress: number;
  /** Height of the middle of the concrete's top over the floor. */
  readonly top: number;
  set(pose: Partial<SlumpPose>): void;
  /** Moves the mould and the rod only. */
  place(lift: number, aside: number): void;
  /**
   * Works out how the concrete looks all through a recorded run, while its mould is so far off the plate, m. What it gives
   * then shows the concrete so many seconds in, and makes nothing new.
   */
  film(run: SlumpRecord, lifted: (seconds: number) => number): Generator<void, (seconds: number) => void>;
}
/** The cone's side as a record has it: its mean height by the distance from the middle, cut into layers that keep their volume. */
function sideIn({ side, cell }: SlumpRecord, heights: Float32Array): Side {
  const [rings, turns] = [96, 24];
  const step = ((side / 2 - 0.5) * cell) / rings;
  const at = (x: number, z: number) => {
    const [u, v] = [x / cell + side / 2 - 0.5, z / cell + side / 2 - 0.5];
    const [i, j] = [Math.min(side - 2, Math.max(0, Math.floor(u))), Math.min(side - 2, Math.max(0, Math.floor(v)))];
    const k = j * side + i;
    return lerp(lerp(heights[k]!, heights[k + 1]!, u - i), lerp(heights[k + side]!, heights[k + side + 1]!, u - i), v - j);
  };
  const tall = Array.from({ length: rings + 1 }, (_, q) => {
    let sum = 0;
    for (let i = 0; i < turns; i++) sum += at(q * step * Math.sin((i * TAU) / turns), q * step * Math.cos((i * TAU) / turns));
    return sum / turns;
  });
  // Nothing overhangs: from the rim in, no ring is lower than the one outside it.
  for (let q = rings - 1; q >= 0; q--) tall[q] = Math.max(tall[q]!, tall[q + 1]!);
  // Area of the cone at a height, and the volume under it.
  const fine = 240;
  const [area, under] = [new Float64Array(fine + 1), new Float64Array(fine + 1)];
  const high = tall[0]!;
  for (let k = 0, q = rings; k <= fine; k++) {
    const y = (high * k) / fine;
    while (q > 0 && tall[q]! <= y) q--;
    const [a, b] = [tall[q]!, tall[Math.min(rings, q + 1)]!];
    area[k] = Math.PI * ((q + (a > b ? clamp01((a - y) / (a - b)) : 0)) * step) ** 2;
    if (k) under[k] = under[k - 1]! + ((area[k]! + area[k - 1]!) / 2) * (high / fine);
  }
  const [r, y] = [new Float64Array(LAYERS + 1), new Float64Array(LAYERS + 1)];
  for (let i = 0, k = 1; i <= LAYERS; i++) {
    const v = i / LAYERS;
    const q = inMould(v);
    // Share of the mould's volume that lies under this layer.
    const share = 1 - ((1 - v) * (q * q + q * SLUMP.top + SLUMP.top ** 2)) / (SLUMP.foot ** 2 + SLUMP.foot * SLUMP.top + SLUMP.top ** 2);
    const want = share * under[fine]!;
    while (k < fine && under[k]! < want) k++;
    const t = clamp01((want - under[k - 1]!) / (under[k]! - under[k - 1]! || 1));
    y[i] = ((k - 1 + t) / fine) * high;
    // The top is a point in cells this coarse, so its width is read a little below it.
    r[i] = Math.sqrt(Math.max(lerp(area[k - 1]!, area[k]!, t), area[Math.round(fine * 0.9)]!) / Math.PI);
  }
  return { r, y };
}
export const makeSlump = (o?: { detail?: "full" | "light"; seed?: number }): SlumpTest => atOnce(slumpInSteps(o));
/** The same in short steps, for `slowly`. */
export function* slumpInSteps(o: { detail?: "full" | "light"; seed?: number } = {}): Generator<void, SlumpTest> {
  const fine = o.detail !== "light";
  const group = new THREE.Group();
  const r = rng(o.seed ?? 8);
  const n = new Noise3(o.seed ?? 8);
  const deck = 0.006;
  const steel = new THREE.MeshStandardMaterial({ name: "mould steel", color: "#a7aaaa", metalness: 0.9, roughness: 0.36 });
  const worn = new THREE.MeshStandardMaterial({ name: "plate steel", color: "#85888a", metalness: 0.85, roughness: 0.48 });
  const wood = new THREE.MeshStandardMaterial({ name: "ash wood", color: "#b58b57", roughness: 0.62 });
  const seg = fine ? 72 : 24;
  const wire = { seg: fine ? 44 : 14, radial: fine ? 10 : 5 };
  const v3 = (x: number, y: number, z: number) => new THREE.Vector3(x, y, z);

  // Base plate with a lifting handle.
  const base = new THREE.Group();
  // The mould stands on it too when the slump is measured, so the pile is to one side.
  box(base, worn, SLUMP.plate[0], deck, SLUMP.plate[1], 0.1, deck / 2, 0, { r: fine ? 0.0015 : 0 });
  tube(base, steel, [[0.06, deck], [0.06, 0.026], [0.05, 0.04], [-0.05, 0.04], [-0.06, 0.026], [-0.06, deck]].map(([z, y]) => v3(0.46, y!, z!)), 0.004, wire);
  group.add(bakeFree(base));

  yield;
  // Mould: rolled sheet with a wired rim and a welded seam. Its origin is the middle of its foot.
  const mould = new THREE.Group();
  const parts = new THREE.Group();
  const { top, foot, h, sheet } = SLUMP;
  lathe(parts, steel, [[foot, 0], [foot + sheet, 0.0006], [top + sheet, h - 0.004], [top + sheet + 0.0016, h - 0.002], [top + sheet, h], [top, h], [foot, 0]], 0, 0, 0, { seg });
  bar(parts, steel, v3(0, 0.002, foot + sheet), v3(0, h - 0.004, top + sheet), 0.0016, 6);
  for (const s of [-1, 1]) {
    // Handles at two thirds of the height, feet to stand on, and the welds that hold them.
    const y = h * 0.62;
    const wall = (up: number) => inMould((y + up) / h) + sheet;
    const q = wall(0);
    tube(parts, steel, [v3(s * wall(0.03), y + 0.03, 0), v3(s * (q + 0.034), y + 0.032, 0), v3(s * (q + 0.044), y + 0.02, 0), v3(s * (q + 0.044), y - 0.025, 0), v3(s * (q + 0.036), y - 0.036, 0), v3(s * wall(-0.034), y - 0.034, 0)], 0.0048, wire);
    box(parts, steel, 0.07, 0.0034, 0.05, s * (foot + 0.036), 0.0017, 0, { r: fine ? 0.001 : 0 });
    if (fine) {
      prism(parts, steel, [[s * (foot + 0.003), 0.003], [s * (foot + 0.045), 0.003], [s * (foot - 0.003), 0.032]], 0.003, "xy", 0);
      for (const up of [0.03, -0.034]) sphere(parts, steel, 0.0062, s * wall(up), y + up, 0, { seg: 10 });
      bar(parts, steel, v3(s * (foot + 0.002), 0.0035, -0.024), v3(s * (foot + 0.002), 0.0035, 0.024), 0.0022, 6);
    }
  }
  mould.add(bakeFree(parts));
  group.add(mould);

  yield;
  // Tamping rod with round ends, on the plate or across the upturned mould.
  const [rr, rl] = SLUMP.rod;
  const rod = new THREE.Mesh(new THREE.CapsuleGeometry(rr, rl - 2 * rr, fine ? 8 : 3, fine ? 20 : 8).rotateZ(Math.PI / 2), steel);
  rod.castShadow = rod.receiveShadow = true;
  group.add(rod);

  yield;
  // Scoop: a cast trough with a closed back and a turned handle.
  const cast = new THREE.MeshStandardMaterial({ name: "cast aluminium", color: "#b9bcbd", metalness: 0.85, roughness: 0.42, side: THREE.DoubleSide });
  const tin = new THREE.Group();
  const [sa, sl] = fine ? [22, 14] : [8, 3];
  const half = 1.75;
  for (const q of [0.044, 0.0462]) {
    const at: number[] = [];
    const idx: number[] = [];
    for (let j = 0; j <= sl; j++)
      for (let i = 0; i <= sa; i++) {
        // Cut back at the sides, so that the trough ends in a rounded nose.
        const a = lerp(-half, half, i / sa);
        at.push(Math.sin(a) * q, 0.0462 - Math.cos(a) * q, ((0.155 - 0.07 * (a / half) ** 2) * j) / sl);
        const k = j * (sa + 1) + i;
        if (i < sa && j < sl) idx.push(k, k + sa + 1, k + sa + 2, k, k + sa + 2, k + 1);
      }
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
    g.setAttribute("uv", new THREE.Float32BufferAttribute(new Float32Array((at.length / 3) * 2), 2));
    g.setIndex(idx);
    g.computeVertexNormals();
    tin.add(new THREE.Mesh(g, cast));
  }
  tin.add(new THREE.Mesh(new THREE.CircleGeometry(0.0462, fine ? 28 : 10, -Math.PI / 2 - half, 2 * half).translate(0, 0.0462, 0), cast));
  bar(tin, cast, v3(0, 0.046, 0.002), v3(0, 0.058, -0.045), 0.0085, fine ? 14 : 6);
  bar(tin, wood, v3(0, 0.0575, -0.043), v3(0, 0.076, -0.125), 0.0145, fine ? 18 : 8, 0.0125, false);
  const scoop = bakeFree(tin);
  scoop.position.set(-0.4, 0, 0.16);
  scoop.rotation.y = 0.7;
  group.add(scoop);

  yield;
  // The concrete. Rows run up the side by the height each had in the mould, then in over the top.
  const [na, nt] = fine ? [144, 10] : [32, 3];
  const rows = LAYERS + 1 + nt;
  const pos = new Float32Array((rows * na + 1) * 3);
  const rest = new Float32Array(pos.length);
  const index: number[] = [];
  for (let j = 0; j < rows; j++)
    for (let i = 0; i < na; i++) {
      const [a, b] = [j * na + i, j * na + ((i + 1) % na)];
      if (j < rows - 1) index.push(a, b, b + na, a, b + na, a + na);
      else index.push(a, b, rows * na);
    }
  // Stones just under the surface push it out. They keep their place in the concrete, so they ride down with it.
  const push = new Float32Array(rows * na);
  const lumps = Array.from({ length: fine ? 900 : 60 }, () => ({ a: r() * TAU, v: r() * 1.1, size: 0.0045 + 0.0085 * r() ** 2, high: 0.35 + 0.5 * r() }));
  /** Radius and height in the mould of a row: up to 1 the side, from there to 1.1 the top. */
  const place = (v: number) => (v <= 1 ? { q: inMould(v), up: h * v } : { q: top * (1 - (v - 1) * 9.6), up: h });
  for (let j = 0; j < rows; j++) {
    const v = j <= LAYERS ? j / LAYERS : 1 + ((j - LAYERS) / nt) * 0.1;
    const here = place(v);
    yield;
    for (const l of lumps) {
      const c = place(l.v);
      if (Math.abs(here.up - c.up) > l.size || Math.abs(here.q - c.q) > l.size * 2) continue;
      for (let i = 0; i < na; i++) {
        const a = (i / na) * TAU;
        const d = Math.hypot(here.q * Math.sin(a) - c.q * Math.sin(l.a), here.q * Math.cos(a) - c.q * Math.cos(l.a), here.up - c.up);
        if (d < l.size) push[j * na + i] = Math.max(push[j * na + i]!, Math.sqrt(l.size * l.size - d * d) * l.high * (v > 1 ? 0.2 : 0.46));
      }
    }
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.BufferAttribute(pos, 3));
  g.setAttribute("rest", new THREE.BufferAttribute(rest, 3));
  g.setIndex(index);
  plain(g);
  const pile = new THREE.Mesh(g, concrete("fresh"));
  pile.castShadow = pile.receiveShadow = true;
  pile.position.y = deck;
  group.add(pile);
  /** Lays the rows on a side. `free` is 0 for the smooth cast of the mould and 1 once the concrete is out of it. */
  const draw = (to: Float32Array, side: Side, free: number) => {
    const [high, rim] = [side.y[LAYERS]!, side.r[LAYERS]!];
    const round = 0.016 + 0.045 * Math.max(0, 1 - high / h - 0.1);
    const middle = n.fbm(0, 9, 0, 2);
    const dome = (x: number, z: number) => 0.02 * (n.fbm(x * 18, 9, z * 18, 2) - middle);
    for (let j = 0; j < rows; j++) {
      const t = j <= LAYERS ? 0 : (j - LAYERS) / nt;
      const [q0, y0] = t ? [rim * (1 - t * 0.96), high] : [side.r[j]!, side.y[j]!];
      // The edge of the top is rounded once it is out of the mould, the more so the softer the concrete.
      const near = Math.max(0, 1 - Math.hypot(q0 - rim, y0 - high) / round) ** 2;
      // A layer that has been squeezed flat has its bumps squeezed with it.
      const flat = t ? 1 : Math.min(1, ((side.y[Math.min(LAYERS, j + 1)]! - side.y[Math.max(0, j - 1)]!) * LAYERS) / h / (j && j < LAYERS ? 1.4 : 0.7));
      for (let i = 0; i < na; i++) {
        const a = (i / na) * TAU;
        const [x, z, k] = [Math.sin(a), Math.cos(a), j * na + i];
        const bulge = free * flat * push[k]!;
        const q = q0 * (1 + 0.12 * free * n.fbm(x * 1.4, y0 * 7, z * 1.4, 3) * (1 - y0 / h)) + (t ? 0 : bulge) - free * near * round * 0.4;
        to.set([x * q, Math.max(0, y0 + (t ? bulge : 0) + free * dome(x * q, z * q) * (y0 / high) ** 3 - free * near * round * 0.3), z * q], k * 3);
      }
    }
    to.set([0, high + free * dome(0, 0), 0], rows * na * 3);
    // The bumps are part of the concrete, not added to it: draw the side in by as much as they put on.
    let volume = 0;
    for (let i = 0; i < index.length; i += 3) {
      const [a, b, c] = [index[i]! * 3, index[i + 1]! * 3, index[i + 2]! * 3];
      volume += ((to[a + 1]! + to[b + 1]! + to[c + 1]!) * ((to[b + 2]! - to[a + 2]!) * (to[c]! - to[a]!) - (to[b]! - to[a]!) * (to[c + 2]! - to[a + 2]!))) / 6;
    }
    const k = Math.sqrt(SLUMP.volume / volume);
    for (let i = 0; i < to.length; i += 3) {
      to[i]! *= k;
      to[i + 2]! *= k;
    }
  };
  const pose: SlumpPose = { slump: 100, lift: 0.4, aside: 1 };
  let [known, soft] = [-1, 0.2];
  const api: SlumpTest = {
    group,
    get stress() {
      return soft * DENSITY.concrete * 9.81 * h;
    },
    get top() {
      return deck + pos[rows * na * 3 + 1]!;
    },
    set(next) {
      Object.assign(pose, next);
      const slump = Math.min(0.25, Math.max(0.001, pose.slump / 1000));
      if (slump !== known) {
        [known, soft] = [slump, yieldFor(slump)];
        draw(rest, sideOf(soft), 1);
        g.getAttribute("rest").needsUpdate = true;
      }
      const lift = Math.max(0, pose.lift);
      const free = smoothstep(0, 0.05, lift);
      // While the mould is still round it, the concrete can only go as far as the mould lets it.
      const fits = (s: Side) => s.r.every((q, i) => s.y[i]! < lift || q <= inMould((s.y[i]! - lift) / h) - 0.0002 - 0.0058 * free);
      // It also needs time: it comes to rest when the mould is two thirds of its own height up.
      const now = lift < 0.2 ? yieldFor(slump * smoothstep(0, 0.2, lift)) : soft;
      let side = sideOf(now);
      if (lift < h && !fits(side)) {
        let [hold, slack] = [0.5, now];
        for (let i = 0; i < 14; i++) {
          const mid = Math.sqrt(hold * slack);
          if (fits(sideOf(mid))) hold = mid;
          else slack = mid;
        }
        side = sideOf(hold);
      }
      draw(pos, side, free);
      g.getAttribute("position").needsUpdate = true;
      g.computeVertexNormals();
      g.computeBoundingSphere();
      api.place(lift, pose.aside);
    },
    place(lift, aside) {
      // The mould goes over the pile and down beside it, foot uppermost.
      const k = clamp01(aside);
      mould.position.set(lerp(0, 0.36, smoothstep(0, 0.8, k)), lerp(deck + lift, deck + h, smoothstep(0.45, 1, k)) + (k < 1 ? 0.32 * Math.sin(Math.PI * k) : 0), 0);
      mould.rotation.z = -Math.PI * smoothstep(0.1, 0.9, k);
      const laid = smoothstep(0.96, 1, k);
      // It reaches over the pile's middle, and its own middle stays inside the mould's rim.
      rod.position.set(lerp(0.1, 0.285, laid), lerp(deck + rr, deck + h + rr, laid), lerp(-0.265, 0, laid));
    },
    *film(run, lifted) {
      const first = sideIn(run, run.frames[0]!);
      // Every second picture, blended, looks like all of them.
      const taken = run.frames.map((_, i) => i).filter((i) => i % 2 === 0 || i === run.frames.length - 1);
      const shots: { at: number; pos: Float32Array; out: Float32Array }[] = [];
      const work = g.clone();
      for (const i of taken) {
        yield;
        const lift = lifted(i / run.rate);
        const free = smoothstep(0, 0.05, lift);
        const now = sideIn(run, run.frames[i]!);
        yield;
        // The solver's cells are too coarse for the mould's edges, so the record says how far each layer went from its start.
        const side: Side = {
          y: now.y.map((y, k) => (k ? ((h * k) / LAYERS) * (y / first.y[k]!) : 0)),
          r: now.r.map((q, k) => inMould(k / LAYERS) * (q / first.r[k]!)),
        };
        for (let k = 0; k <= LAYERS; k++) if (side.y[k]! > lift && lift < h) side.r[k] = Math.min(side.r[k]!, inMould((side.y[k]! - lift) / h) - 0.0002 - 0.0058 * free);
        const at = new Float32Array(pos.length);
        draw(at, side, free);
        yield;
        (work.getAttribute("position").array as Float32Array).set(at);
        work.computeVertexNormals();
        shots.push({ at: i / run.rate, pos: at, out: (work.getAttribute("normal").array as Float32Array).slice() });
      }
      work.dispose();
      const [where, out, still] = [g.getAttribute("position"), g.getAttribute("normal"), g.getAttribute("rest")] as THREE.BufferAttribute[];
      let shown = -1;
      return (seconds) => {
        if (shown < 0) {
          (still!.array as Float32Array).set(shots.at(-1)!.pos);
          still!.needsUpdate = true;
          g.boundingSphere = new THREE.Sphere(v3(0, 0.1, 0), 0.45);
        }
        const t = Math.min(Math.max(0, seconds), shots.at(-1)!.at);
        if (t === shown) return;
        shown = t;
        let k = 1;
        while (k < shots.length - 1 && shots[k]!.at < t) k++;
        const [a, b] = [shots[k - 1]!, shots[k] ?? shots[k - 1]!];
        const mid = b.at > a.at ? (t - a.at) / (b.at - a.at) : 0;
        const [to, face] = [where!.array as Float32Array, out!.array as Float32Array];
        for (let i = 0; i < to.length; i++) {
          to[i] = a.pos[i]! + (b.pos[i]! - a.pos[i]!) * mid;
          face[i] = a.out[i]! + (b.out[i]! - a.out[i]!) * mid;
        }
        where!.needsUpdate = out!.needsUpdate = true;
      };
    },
  };
  api.set({});
  return api;
}

/** Hides the sky, so that a model is seen as it will be on a page that is nearly black. */
export function darkness(r = 60): THREE.Mesh {
  return new THREE.Mesh(new THREE.SphereGeometry(r, 24, 16), new THREE.MeshBasicMaterial({ color: "#0b0d11", side: THREE.BackSide, toneMapped: false }));
}

/** `mix` for what goes in, `yard` for that with the cube, `slump150`, or the cube alone; `light` anywhere in it. */
export function exhibit(option: string) {
  const object = new THREE.Group();
  object.add(darkness());
  const floor = new THREE.Mesh(new THREE.CircleGeometry(14, 64).rotateX(-Math.PI / 2), new THREE.MeshStandardMaterial({ color: "#23262a", roughness: 0.75 }));
  floor.receiveShadow = true;
  object.add(floor);
  const detail = option.includes("light") ? "light" : "full";
  if (option.includes("slump")) {
    const test = makeSlump({ detail });
    object.add(test.group);
    const slump = Number(/\d+/.exec(option)?.[0] ?? 100);
    // Five seconds to raise the mould, as the standard has it, then over to the side.
    return { object, grounded: true, reach: 0.8, at: (t: number) => test.set({ slump, lift: 0.42 * clamp01(t / 5), aside: clamp01((t - 5) / 2) }) };
  }
  const cube = option.includes("mix") ? undefined : atOnce(cubeInSteps({ detail }));
  if (cube) object.add(cube.group);
  if (option.includes("mix") || option.includes("yard")) {
    let x = cube ? 0.8 : -3.7;
    for (const part of [...(["stone", "sand", "cement", "slag", "ash"] as const).map((k) => atOnce(heapInSteps(k, MIX[k], { detail }))), makeWater(MIX.water, { detail }), makeAir()]) {
      part.group.position.x = x + part.radius;
      x += part.radius * 2 + 0.16;
      object.add(part.group);
    }
  }
  return { object, grounded: true, reach: 1.4, at: (t: number) => cube?.pull(0.02 * t) };
}
