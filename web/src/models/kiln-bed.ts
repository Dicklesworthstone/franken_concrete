/**
 * The clinker in the kiln. A physics engine can hand over a slice of the bed as grains; where there are none, a still bed
 * lies at its dynamic angle of repose up the rising side. Kiln frame: x from the feed end, y up square to the axis, z to
 * the viewer.
 */
import * as THREE from "three";
import { Noise3, rng } from "./kit";
import { SKYLIGHT, hot, type Heat } from "./kiln-heat";
import { isFar } from "./kiln-fuse";
import { CUT, KILN, bedHalfAngle, insideRadius } from "./kiln-dims";

export const MAX_GRAINS = 6000;

export const PEBBLES = `
${SKYLIGHT}
vec2 hash2(vec2 p) { p = vec2(dot(p, vec2(127.1, 311.7)), dot(p, vec2(269.5, 183.3))); return fract(sin(p) * 43758.5453); }
// Round stones: height in x, a number for each stone in y, and in zw the way from its middle, 1 long at the rim.
vec4 stones(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  vec4 best = vec4(0.0, 0.5, 1.0, 0.0);
  for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
    vec2 g = vec2(float(x), float(y)), h = hash2(i + g), r = g + 0.1 + h * 0.8 - f;
    float s = 0.34 + 0.4 * fract(h.x * 7.7 + h.y * 3.1);
    r += 0.12 * s * sin(r.yx * 5.0 / s + h * 6.28);
    float z = s * sqrt(max(0.0, 1.0 - dot(r, r) / (s * s)));
    if (z > best.x) best = vec4(z, h.x, r / s);
  }
  return best * vec4(1.6, 1.0, 1.0, 1.0);
}
vec2 pebbles(vec2 p) { return stones(p).xy; }`;
export const TONE = "vec3(0.075, 0.084, 0.068)";
/** Lumps glow most where they look at the flame and out of the gaps between them. */
const FACING = "max(0.0, dot(fN, -normalize(vec3(0.0, vF.yz) + 1e-4)))";

// A cube with a corner raised on each face is rounder than an icosahedron of nearly as many faces.
const CORNERS = [-1, -1, -1, 1, -1, -1, 1, 1, -1, -1, 1, -1, -1, -1, 1, 1, -1, 1, 1, 1, 1, -1, 1, 1, 0, 0, -1, 0, 0, 1, 0, -1, 0, 0, 1, 0, -1, 0, 0, 1, 0, 0];
const FACES = ([[8, 0, 3, 2, 1], [9, 4, 5, 6, 7], [10, 0, 1, 5, 4], [11, 3, 7, 6, 2], [12, 0, 4, 7, 3], [13, 1, 2, 6, 5]] as const).flatMap(([m, ...ring]) => ring.flatMap((a, i) => [m, a, ring[(i + 1) % 4]!]));
/** A knobbly nodule of unit radius: 24 faces, shaded round. */
export function nodule(): THREE.BufferGeometry {
  const g = new THREE.PolyhedronGeometry(CORNERS, FACES, 1, 0);
  const n = new Noise3(19);
  const flat = g.getAttribute("position");
  // Join the corners the octahedron leaves apart, so that the shading runs round.
  const seen = new Map<string, number>();
  const pos: number[] = [];
  const idx: number[] = [];
  for (let i = 0; i < flat.count; i++) {
    const p = [flat.getX(i), flat.getY(i), flat.getZ(i)] as const;
    const key = p.map((v) => v.toFixed(3)).join();
    let k = seen.get(key);
    if (k === undefined) {
      k = pos.length / 3;
      seen.set(key, k);
      const s = 1.05 + 0.22 * n.noise(p[0] * 1.7 + 3, p[1] * 1.7, p[2] * 1.7);
      pos.push(p[0] * s, p[1] * s * 0.93, p[2] * s);
    }
    idx.push(k);
  }
  const out = new THREE.BufferGeometry();
  out.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  out.setIndex(idx);
  out.computeVertexNormals();
  return out;
}

/** Height of the bed's surface above the chord through its two edges, `t` from -1 at the toe to 1 at the top. */
const crownOf = (t: number) => 0.05 * Math.sin(Math.PI * t) + 0.03 * (1 - t * t);

/** Grains in a slice of the kiln that runs on into itself, so that copies of it end to end fill any length of the bed. */
export interface GrainSlice {
  /** x, y and z of each grain, x from 0 to `long`, in a bore of this radius. */
  places: Float32Array;
  radii: Float32Array;
  radius: number;
  long: number;
  /** The part of the cutaway that the copies fill, metres from the feed end. */
  from: number;
  to: number;
}
/** Pushes each corner of a nodule in or out by a number of its own, so that no two have the same shape. */
const KNOBS = `
{ float k = fract(sin(dot(vec2(float(gl_VertexID), float(gl_InstanceID % 4093)), vec2(12.9898, 78.233))) * 43758.5453);
  hP = instanceMatrix * vec4(position * (0.8 + 0.42 * k), 1.0); }`;
/** Carries a grain to its copy's place, and out or in to where the lining is there. */
const COPIES = {
  head: "uniform float uCopies; uniform float uLong; uniform float uFrom; uniform float uBore;",
  move: `
${KNOBS}
float copy = mod(float(gl_InstanceID), uCopies);
hP.x += uFrom + copy * uLong;
hP.yz *= (${(KILN.bore / 2 - KILN.brick.height - 0.012).toFixed(3)} - 0.2 * smoothstep(43.0, 50.0, hP.x) * (1.0 - smoothstep(66.4, 69.6, hP.x))) / uBore;`,
};

export interface Bed {
  group: THREE.Group;
  /** Shows these grains in place of the still bed. Without any the still bed comes back. */
  setGrains(slice?: GrainSlice): void;
  /** Share of the bore the still bed fills. */
  setFill(fill: number): void;
}
export function makeBed(heat: Heat, o: { open: boolean; from: number; light: boolean }): Bed {
  const group = new THREE.Group();
  const look = `
shade = skylight(vF, ${o.open}) * 0.9; rough = 0.93; metal = 0.0;`;
  const heap = hot(new THREE.MeshStandardMaterial({ roughness: 0.95 }), heat, {
    key: `bed${o.open ? " open" : ""}`,
    still: true,
    head: PEBBLES,
    body: `
vec2 q = abs(fN.x) > 0.6 ? vF.yz : vec2(vF.x, (vF.y - vF.z) * 0.72);
vec4 top = stones(q * 13.0), mid = stones(q * 27.0 + 4.0), fine = stones(q * 60.0 + 9.0);
top.x *= 0.9; mid.x *= 0.62; fine.x *= 0.36;
if (mid.x > top.x) top = mid;
if (fine.x > top.x) top = fine;
float h = min(1.0, top.x), id = top.y, pit = texture2D(uNoise, q * 4.7).b;
// Each stone is a ball that looks up at the flame. From far off only the mean of them is seen.
float face = mix(0.72, sqrt(max(0.0, 1.0 - dot(top.zw, top.zw))), clamp(0.012 / px, 0.0, 1.0));
diffuseColor.rgb = ${TONE} * (0.55 + 1.1 * id) * (0.25 + 0.75 * face) * (0.6 + 0.7 * pit);
high = clamp(0.004 / px, 0.0, 1.0) * (0.05 * h + 0.004 * pit);
warm = bedC(vF.x) - 30.0 + 110.0 * (id - 0.5);
glowing = (0.1 + 0.82 * pow(face, 1.6)) * (1.25 - 0.6 * pit);${look}`,
  });
  const uniforms = { uCopies: { value: 1 }, uLong: { value: 1 }, uFrom: { value: 0 }, uBore: { value: 2 } };
  const grainOf = (copied: boolean) => hot(new THREE.MeshStandardMaterial({ roughness: 0.93 }), heat, {
    key: `grain${o.open ? " open" : ""}${copied ? " copied" : ""}`,
    still: true,
    head: copied ? `${COPIES.head}\n${PEBBLES}` : PEBBLES,
    move: copied ? COPIES.move : KNOBS,
    uniforms: copied ? uniforms : undefined,
    body: `
float tint = ${copied ? "fract(vColor.r + 0.618 * floor((vF.x - uFrom) / uLong))" : "vColor.r"};
vec4 pit = texture2D(uNoise, vL.xy * 0.55 + vL.z * 0.31 + tint);
// A nodule is fused of smaller ones. They are laid on whichever of its three sides the point is on.
vec3 side = abs(vL);
vec2 q = side.z > max(side.x, side.y) ? vL.xy : side.x > side.y ? vL.yz : vL.xz;
vec4 lump = stones(q * 2.1 + tint * 17.0);
float seam = 1.0 - smoothstep(0.04, 0.42, lump.x), near = clamp(0.006 / px, 0.0, 1.0);
float pore = smoothstep(0.6, 0.72, texture2D(uNoise, q * 0.9 + tint * 3.0).b) * near;
high = near * (0.011 * min(lump.x, 1.0) + 0.006 * pit.g + 0.004 * pit.b - 0.004 * pore);
vec3 facet = normalize(cross(dFdx(vF), dFdy(vF)));
fN = relief(normalize(mix(fN, facet * sign(dot(facet, fN) + 1e-5), 0.4)), vF, high);
diffuseColor.rgb = ${TONE} * (0.55 + 1.1 * tint) * (0.55 + 0.75 * pit.b) * (1.0 - 0.6 * pore);
// Past the flame the outside of a nodule goes dark first, and its seams still show the heat within.
float cool = smoothstep(-1.2, 2.6, vF.x - uFlame.x);
warm = bedC(vF.x) - 30.0 + 110.0 * (tint - 0.5) - cool * (70.0 + 260.0 * pit.r * (0.4 + tint)) * (1.0 - seam);
glowing = (0.12 + 0.8 * pow(${FACING}, 1.6)) * (1.25 - 0.6 * pit.b) * (1.0 - 0.45 * pore) * mix(1.0 - 0.5 * seam, 1.0 + 0.5 * seam, cool);${look}`,
  });

  /* ---------- The still bed ---------- */

  const n = new Noise3(23);
  const rows = o.light ? 6 : 18;
  let fill: number = KILN.fill;
  /** Where the still bed in the cutaway stops, and grains take over. It runs on under them for `UNDER` metres and sinks away. */
  let stop: number = KILN.length + 0.08;
  const UNDER = 0.8;
  /** A point of the bed's surface. The far side rises, so the bed's middle lies past the bottom by the angle of repose. */
  const surface = (x: number, t: number, to: THREE.Vector3) => {
    const lip = Math.min(1, Math.max(0, (KILN.length + 0.1 - x) / 0.9));
    const half = bedHalfAngle(fill * (0.45 + 0.55 * lip));
    const R = insideRadius(Math.min(71.9, x)) + 0.05;
    const c = Math.PI + KILN.repose * (0.8 + 0.2 * lip);
    const [down, along] = [R * Math.cos(half) - crownOf(t) + 0.02 * n.fbm(x * 1.4, t * 2.1, 0, 3) + 0.22 * Math.min(1, Math.max(0, (x - stop) / UNDER)), -t * R * Math.sin(half)];
    // `along` runs from the toe on the near side up to the far side.
    return to.set(x, down * Math.cos(c) + along * Math.sin(c), down * Math.sin(c) - along * Math.cos(c));
  };
  const ends = [Math.max(o.from, 28), CUT.from, KILN.length + 0.08] as const;
  const p = new THREE.Vector3();
  const heaps = ([[ends[0], ends[1]], [ends[1], ends[2]]] as const).map(([a, full], cutaway) => {
    const m = new THREE.Mesh(new THREE.BufferGeometry(), heap);
    const nx = Math.max(2, Math.round((full - a) / (o.light ? 1.2 : isFar() ? 0.3 : 0.14)));
    const wall = 9;
    const idx: number[] = [];
    for (let i = 0; i < nx; i++)
      for (let j = 0; j < rows; j++) {
        const [e, f] = [i * (rows + 1) + j, (i + 1) * (rows + 1) + j];
        idx.push(e, f, f + 1, e, f + 1, e + 1);
      }
    const caps = (nx + 1) * (rows + 1);
    const ring = rows + 1 + wall;
    for (const [k, flip] of [[0, false], [1, true]] as const) for (let j = 1; j + 1 < ring; j++) idx.push(caps + k * ring, ...(flip ? [caps + k * ring + j + 1, caps + k * ring + j] : [caps + k * ring + j, caps + k * ring + j + 1]));
    m.geometry.setIndex(idx);
    m.userData.shape = () => {
      const pos: number[] = [];
      const b = cutaway ? Math.min(full, stop + UNDER) : full;
      for (let i = 0; i <= nx; i++) for (let j = 0; j <= rows; j++) pos.push(...surface(a + ((b - a) * i) / nx, -1 + (2 * j) / rows, p).toArray());
      for (const x of [a, b]) {
        for (let j = 0; j <= rows; j++) pos.push(...surface(x, -1 + (2 * j) / rows, p).toArray());
        // Back round the wall from the top edge to the toe.
        surface(x, 1, p);
        const [a1, r1] = [Math.atan2(p.z, p.y), Math.hypot(p.y, p.z)];
        surface(x, -1, p);
        const [a0, r0] = [Math.atan2(p.z, p.y), Math.hypot(p.y, p.z)];
        const turn = (((a1 - a0) % (2 * Math.PI)) + 2 * Math.PI) % (2 * Math.PI);
        for (let k = 1; k <= wall; k++) {
          const s = k / (wall + 1);
          const [q, r] = [a0 + turn * (1 - s), r1 + (r0 - r1) * s];
          pos.push(x, r * Math.cos(q), r * Math.sin(q));
        }
      }
      m.geometry.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
      m.geometry.computeVertexNormals();
      m.geometry.computeBoundingSphere();
    };
    m.receiveShadow = true;
    group.add(m);
    return m;
  });

  /* ---------- Grains ---------- */

  const count = MAX_GRAINS;
  const shape = nodule();
  const grains = new THREE.InstancedMesh(shape, grainOf(true), count);
  grains.frustumCulled = false;
  grains.receiveShadow = true;
  grains.visible = false;
  // Here from the start, since the shader is built for grains that have a color each.
  grains.instanceColor = new THREE.InstancedBufferAttribute(new Float32Array(count * 3), 3);
  let placed = false;
  const r = rng(5);
  const colour = new THREE.Color();
  const poses = Array.from({ length: count }, () => new THREE.Quaternion().setFromEuler(new THREE.Euler(r() * 6.28, r() * 6.28, r() * 6.28)));
  const stretch = Array.from({ length: count }, () => new THREE.Vector3(0.9 + r() * 0.2, 0.86 + r() * 0.2, 0.9 + r() * 0.2));
  const rolled = new Float32Array(count);
  const last = new Float32Array(count * 3);
  let tracked = 0;
  const tints = Float32Array.from({ length: count * 3 }, () => r());
  // Lumps strewn over the still bed: mostly 30 to 80 mm across, a few larger.
  const strewn = Array.from({ length: o.light ? 0 : o.from > 0 && !isFar() ? count : 950 }, () => {
    const s = r();
    return { x: ends[1] - 1 + r() * (ends[2] - ends[1] + 0.95), t: 1 - 2 * r(), size: 0.015 + 0.024 * r() + (s > 0.86 ? 0.022 * r() : 0) + (s > 0.985 ? 0.05 * r() : 0) };
  });
  const [m4, q4, roll, across, s3] = [new THREE.Matrix4(), new THREE.Quaternion(), new THREE.Quaternion(), new THREE.Vector3(1, 0, 0), new THREE.Vector3()];
  const loose = new THREE.InstancedMesh(shape, grainOf(false), Math.max(1, strewn.length));
  loose.frustumCulled = false;
  loose.castShadow = loose.receiveShadow = true;
  strewn.forEach((_, i) => loose.setColorAt(i, colour.setRGB(tints[i * 3]!, 0, 0)));
  const scatter = () => {
    strewn.forEach((g, i) => {
      surface(g.x, g.t * 0.985, p);
      const rho = Math.hypot(p.y, p.z);
      s3.copy(stretch[i]!).multiplyScalar(g.x < stop ? g.size : 0);
      p.y += (-p.y / rho) * g.size * 0.35;
      p.z += (-p.z / rho) * g.size * 0.35;
      loose.setMatrixAt(i, m4.compose(p, poses[i]!, s3));
    });
    loose.instanceMatrix.needsUpdate = true;
  };
  const still = () => {
    for (const h of heaps) (h.userData.shape as () => void)();
    scatter();
  };
  still();
  group.add(grains);
  if (strewn.length) group.add(loose);
  /** Hands the graphics card each grain once for all its copies. */
  const shared = (values: Float32Array, size: number, copies: number) => new THREE.InstancedBufferAttribute(values, size, false, copies).setUsage(THREE.DynamicDrawUsage) as THREE.InstancedBufferAttribute;

  return {
    group,
    setGrains(slice) {
      const k = slice ? Math.min(count, slice.radii.length) : 0;
      // Whole copies, from the outlet up.
      const copies = slice ? Math.max(1, Math.round((slice.to - slice.from) / slice.long)) : 0;
      const from = slice ? slice.to - copies * slice.long : ends[2];
      if (from !== stop) {
        stop = Math.max(ends[1] + 0.01, from);
        heaps[1]!.visible = stop > ends[1] + 0.5;
        still();
      }
      grains.visible = k > 0;
      if (!slice) return void (tracked = 0);
      if (uniforms.uCopies.value !== copies || !placed) {
        placed = true;
        uniforms.uCopies.value = copies;
        grains.instanceMatrix = shared(new Float32Array(count * 16), 16, copies);
        grains.instanceColor = shared(tints, 3, copies);
      }
      [uniforms.uLong.value, uniforms.uFrom.value, uniforms.uBore.value] = [slice.long, from, slice.radius];
      const { places, radii } = slice;
      for (let i = 0; i < k; i++) {
        const [x, y, z, size] = [places[i * 3]!, places[i * 3 + 1]!, places[i * 3 + 2]!, radii[i]!];
        if (i < tracked) {
          // The engine sends places only. Going up, a grain rides the wall; coming down, it rolls over its neighbours.
          const [dy, dz] = [y - last[i * 3 + 1]!, z - last[i * 3 + 2]!];
          const d = Math.hypot(dy, dz);
          if (d < 0.4) rolled[i]! += dz < 0 ? d / Math.max(0.5, Math.hypot(y, z)) : (0.6 * d) / size;
        }
        last.set([x, y, z], i * 3);
        roll.setFromAxisAngle(across, rolled[i]!);
        q4.copy(roll).multiply(poses[i]!);
        grains.setMatrixAt(i, m4.compose(p.set(x, y, z), q4, s3.copy(stretch[i]!).multiplyScalar(size)));
      }
      tracked = k;
      grains.count = k * copies;
      grains.instanceMatrix.needsUpdate = true;
    },
    setFill(next) {
      if (Math.abs(next - fill) < 1e-4) return;
      fill = Math.max(0.005, next);
      still();
    },
  };
}
