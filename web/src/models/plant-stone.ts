/**
 * Sand and stone as a ready-mix yard keeps them: four aggregates with their own sizes, colours and angles of repose, the
 * broken surface they show close up, the shape they take in a hopper that is filled from above and drawn from below, and
 * loose stones for the edges, where a smooth surface would give a heap away.
 */
import * as THREE from "three";
import { Noise3, clamp01, noiseTexture, rng, rockGeometry, smoothstep, v3, type V3 } from "./kit";
import { AGGREGATE, type Aggregate } from "./plant-size";
import { atOnce } from "./slowly";
import type { Treads } from "./treads";

const TAU = Math.PI * 2;

/* ---------- Surfaces ---------- */

let broken: { map: THREE.DataTexture; normal: THREE.DataTexture } | undefined;
const CELLS = 24;
/** A tile of packed broken stone: 24 stones across, each a facet with its own shade and lean. */
const brokenStone = () => broken ?? atOnce(stoneInSteps());
/** Works that tile out in short steps, before anything asks for it. */
export function* stoneInSteps(): Generator<void, NonNullable<typeof broken>> {
  if (broken) return broken;
  const S = 512;
  const r = rng(4021);
  const n = CELLS * CELLS;
  const seeds = Float32Array.from({ length: n * 6 }, () => r());
  const [shade, height] = [new Uint8Array(S * S * 4), new Float32Array(S * S)];
  const lean = new Float32Array(S * S * 2);
  const grain = noiseTexture().image.data as Uint8Array;
  for (let y = 0; y < S; y++) {
    if (y % 14 === 0) yield;
    for (let x = 0; x < S; x++) {
      const [fx, fy] = [(x / S) * CELLS, (y / S) * CELLS];
      const [cx, cy] = [Math.floor(fx), Math.floor(fy)];
      let [d1, d2, best] = [9, 9, 0];
      for (let oy = -1; oy <= 1; oy++)
        for (let ox = -1; ox <= 1; ox++) {
          const k = ((cy + oy + CELLS) % CELLS) * CELLS + ((cx + ox + CELLS) % CELLS);
          const [px, py] = [cx + ox + seeds[k * 6]! - fx, cy + oy + seeds[k * 6 + 1]! - fy];
          // Broken stone has straight sides, so distance is measured between a circle and a square.
          const [u, v] = [Math.abs(px), Math.abs(py)];
          const d = 0.62 * Math.sqrt(u * u + v * v) + 0.38 * Math.max(u, v) - 0.14 * seeds[k * 6 + 2]!;
          if (d < d1) {
            d2 = d1;
            d1 = d;
            best = k;
          } else if (d < d2) d2 = d;
        }
      const i = y * S + x;
      const gap = Math.min(1, (d2 - d1) * 3.6);
      height[i] = Math.sqrt(gap) * (0.6 + 0.6 * seeds[best * 6 + 2]!);
      lean[i * 2] = (seeds[best * 6 + 3]! - 0.5) * 0.95;
      lean[i * 2 + 1] = (seeds[best * 6 + 4]! - 0.5) * 0.95;
      const g = grain[((y & 255) * 256 + (x & 255)) * 4 + 2]! / 255;
      const tone = (0.66 + 0.5 * seeds[best * 6 + 5]!) * (0.5 + 0.5 * smoothstep(0, 0.42, gap)) * (0.88 + 0.24 * g);
      const warm = (seeds[best * 6 + 3]! - 0.5) * 0.09;
      for (const [c, k] of [[0, 1 + warm], [1, 1], [2, 1 - warm]] as const) shade[i * 4 + c] = Math.min(255, 205 * tone * k);
      shade[i * 4 + 3] = 255;
    }
  }
  const nrm = new Uint8Array(S * S * 4);
  for (let y = 0; y < S; y++) {
    if (y % 96 === 0) yield;
    for (let x = 0; x < S; x++) {
      const i = y * S + x;
      const hx = height[y * S + ((x + 1) % S)]! - height[y * S + ((x + S - 1) % S)]!;
      const hy = height[((y + 1) % S) * S + x]! - height[((y + S - 1) % S) * S + x]!;
      const [nx, ny] = [-hx * 2.4 + lean[i * 2]!, -hy * 2.4 + lean[i * 2 + 1]!];
      const l = Math.hypot(nx, ny, 1);
      nrm.set([(nx / l) * 127.5 + 127.5, (ny / l) * 127.5 + 127.5, 127.5 / l + 127.5, 255], i * 4);
    }
  }
  const make = (data: Uint8Array, colour: boolean) => {
    const t = new THREE.DataTexture(data, S, S);
    t.wrapS = t.wrapT = THREE.RepeatWrapping;
    t.magFilter = THREE.LinearFilter;
    t.minFilter = THREE.LinearMipmapLinearFilter;
    t.generateMipmaps = true;
    t.anisotropy = 8;
    t.colorSpace = colour ? THREE.SRGBColorSpace : THREE.NoColorSpace;
    t.needsUpdate = true;
    return t;
  };
  return (broken ??= { map: make(shade, true), normal: make(nrm, false) });
}

/** How far one tile of the surface runs, in metres, for stones of the right size. */
export const tile = (kind: Aggregate) => CELLS * AGGREGATE[kind].size * (kind === "sand" ? 2.4 : 1.05);

const surfaces = new Map<string, THREE.MeshStandardMaterial>();
/**
 * The surface of a mass of one aggregate, coloured by its vertices. Its texture coordinates are in tiles. `scroll` gives
 * a material of its own whose texture can be moved along with a belt. `frayed` lets a `fray` attribute (0 to 1) open gaps.
 */
export function massMaterial(scroll?: string, frayed = false): THREE.MeshStandardMaterial {
  const key = `${scroll ?? ""}${frayed ? ":air" : ""}`;
  const hit = surfaces.get(key);
  if (hit && !scroll) return hit;
  const t = brokenStone();
  const [map, normalMap] = scroll ? [t.map.clone(), t.normal.clone()] : [t.map, t.normal];
  const m = new THREE.MeshStandardMaterial({ map, normalMap, vertexColors: true, roughness: 0.96, normalScale: new THREE.Vector2(1, 1), side: THREE.DoubleSide });
  m.onBeforeCompile = (s) => {
    // A blurred, turned and stretched copy of the tile hides its repeats from further off.
    s.fragmentShader = s.fragmentShader.replace(
      "#include <map_fragment>",
      `vec4 near = texture2D(map, vMapUv);
float far = texture2D(map, mat2(0.13, -0.07, 0.07, 0.13) * vMapUv + 0.37, 4.5).g;
diffuseColor *= near * (0.55 + 0.9 * far);${frayed ? "\nif (near.g < vFray) discard;" : ""}`,
    );
    if (!frayed) return;
    // Stone in the air comes apart from the gaps outwards.
    s.fragmentShader = s.fragmentShader.replace("#include <common>", "#include <common>\nvarying float vFray;");
    s.vertexShader = s.vertexShader.replace("#include <common>", "#include <common>\nattribute float fray;\nvarying float vFray;").replace("#include <begin_vertex>", "#include <begin_vertex>\nvFray = fray;");
  };
  m.customProgramCacheKey = () => `plant-mass${frayed}`;
  m.name = `mass${key}`;
  surfaces.set(key, m);
  return m;
}
let hard: THREE.MeshStandardMaterial | undefined;
/** Metres of ground to a tile of the rolled stone. */
export const ROLLED = 0.62;
/**
 * Stone rolled into its own dust, coloured by vertices: most of each stone is buried, more in some places than in others.
 * `pressed` is what tires have left in it, for ground whose texture coordinates are its place in tiles.
 */
export function rolledMaterial(pressed?: Treads) {
  if (hard && !pressed) return hard;
  const t = brokenStone();
  const m = new THREE.MeshStandardMaterial({ map: t.map, normalMap: t.normal, vertexColors: true, roughness: 0.97, normalScale: new THREE.Vector2(0.28, 0.28) });
  if (!pressed) hard = m;
  m.name = "rolled";
  const drift = { value: noiseTexture() };
  m.onBeforeCompile = (s) => {
    s.uniforms.drift = drift;
    if (pressed) {
      const { picture, at, dot } = pressed;
      s.uniforms.tread = { value: picture };
      s.uniforms.tAt = { value: new THREE.Vector4(at.x0, at.z0, 1 / (at.x1 - at.x0), 1 / (at.z1 - at.z0)) };
      const last = "normal = normalize( tbn * mapN );";
      const chunk = THREE.ShaderChunk.normal_fragment_maps;
      if (!chunk.includes(last)) throw Error("three.js bends its normals in another way now");
      s.fragmentShader = s.fragmentShader
        .replace("#include <common>", "#include <common>\nuniform sampler2D tread;\nuniform vec4 tAt;")
        .replace(
          "#include <color_fragment>",
          `#include <color_fragment>
vec2 tHere = (vMapUv * ${ROLLED} - tAt.xy) * tAt.zw;
// A print keeps where fine dust lies, and is gone where stones stand out of it.
float tKeep = smoothstep(0.26, 0.54, 0.55 * texture2D(drift, vMapUv * 0.071).b + 0.45 * texture2D(drift, vMapUv * 0.23).r) * (1.0 - 0.45 * bare);
float tDeep = 2.0 * (0.502 - texture2D(tread, tHere).r) * tKeep;
diffuseColor.rgb *= 1.0 - 0.44 * max(tDeep, 0.0) + 0.3 * max(-tDeep, 0.0);`,
        )
        .replace(
          "#include <normal_fragment_maps>",
          chunk.replace(
            last,
            `vec2 tStep = ${dot.toFixed(5)} * tAt.zw;
vec2 tSlope = vec2(texture2D(tread, tHere + vec2(tStep.x, 0.0)).r - texture2D(tread, tHere - vec2(tStep.x, 0.0)).r, texture2D(tread, tHere + vec2(0.0, tStep.y)).r - texture2D(tread, tHere - vec2(0.0, tStep.y)).r);
// Lugs sink in by about two centimeters.
mapN.xy -= tSlope * tKeep * ${(0.02 / dot).toFixed(3)};
${last}`,
          ),
        );
    }
    s.fragmentShader = s.fragmentShader.replace("#include <common>", "#include <common>\nuniform sampler2D drift;").replace(
      "#include <map_fragment>",
      `vec3 stone = texture2D(map, vMapUv).rgb;
float bare = smoothstep(0.42, 0.72, texture2D(drift, vMapUv * 0.043).g * 0.6 + texture2D(drift, vMapUv * 0.21).r * 0.4);
float grit = texture2D(drift, vMapUv * 1.7).b;
float dust = texture2D(drift, mat2(0.8, 0.6, -0.6, 0.8) * vMapUv * 0.47).g;
diffuseColor.rgb *= mix(vec3(0.34 + 0.2 * dust + 0.2 * grit), stone * 1.16, 0.18 + 0.52 * bare);`,
    );
  };
  m.customProgramCacheKey = () => `plant-rolled${pressed ? `:${pressed.dot.toFixed(5)}` : ""}`;
  return m;
}
const shades = new Map<Aggregate, THREE.Color[]>();
const paletteOf = (kind: Aggregate) => shades.get(kind) ?? (shades.set(kind, AGGREGATE[kind].shades.map((c) => new THREE.Color(c))), shades.get(kind)!);
const patches = new Noise3(311);
/** The colour of a mass at a point: patches of its own shades, darker where `damp`. Texture is darker than its tint, so this is lifted. */
export function tint(kind: Aggregate, x: number, y: number, z: number, damp: number, out: THREE.Color) {
  const p = paletteOf(kind);
  const t = clamp01(0.5 + 0.9 * patches.fbm(x * 0.7, y * 0.7, z * 0.7, 3));
  const i = Math.min(2, Math.floor(t * 3));
  return out.copy(p[i]!).lerp(p[i + 1]!, t * 3 - i).multiplyScalar(1.55 * (1 - 0.42 * damp));
}

/* ---------- Loose stones ---------- */

const chips = new Map<number, THREE.BufferGeometry>();
/** A crushed stone about 1 across: an octahedron knocked out of true, for stones too small to show more. */
export function chip(seed: number): THREE.BufferGeometry {
  const have = chips.get(seed);
  if (have) return have;
  const r = rng(seed * 7 + 3);
  const p = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]].map((v) => v.map((c) => c * (0.42 + 0.2 * r()) + (r() - 0.5) * 0.3));
  const pos: number[] = [];
  for (const x of [0, 1]) for (const y of [2, 3]) for (const z of [4, 5]) pos.push(...((x + y + z) % 2 ? [p[x]!, p[z]!, p[y]!] : [p[x]!, p[y]!, p[z]!]).flat());
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.computeVertexNormals();
  chips.set(seed, g);
  return g;
}

/** Loose stones, one draw call for each of `shapes` outlines. `place` gives position, size across, and how it is turned. */
export function loose(count: number, seed: number, place: (i: number, r: () => number) => { at: V3; size: number; kind: Aggregate } | undefined, shapeCount = 2, detail = 0) {
  const g = new THREE.Group();
  const r = rng(seed);
  const lots: THREE.Matrix4[][] = Array.from({ length: shapeCount }, () => []);
  const colours: THREE.Color[][] = lots.map(() => []);
  const [q, e, s] = [new THREE.Quaternion(), new THREE.Euler(), v3()];
  for (let i = 0; i < count; i++) {
    const p = place(i, r);
    if (!p) continue;
    const k = i % shapeCount;
    q.setFromEuler(e.set(r() * TAU, r() * TAU, r() * TAU));
    lots[k]!.push(new THREE.Matrix4().compose(p.at, q, s.set(p.size * (0.8 + r() * 0.5), p.size * (0.8 + r() * 0.5), p.size * (0.8 + r() * 0.5))));
    const pal = paletteOf(p.kind);
    colours[k]!.push(pal[Math.floor(r() * 4)]!.clone().multiplyScalar(0.75 + r() * 0.45));
  }
  lots.forEach((list, k) => {
    if (!list.length) return;
    const m = new THREE.InstancedMesh(detail ? rockGeometry(7 + k * 5, detail - 1) : chip(7 + k * 5), stoneMaterial(), list.length);
    list.forEach((mat, i) => {
      m.setMatrixAt(i, mat);
      m.setColorAt(i, colours[k]![i]!);
    });
    m.castShadow = m.receiveShadow = true;
    m.computeBoundingSphere();
    g.add(m);
  });
  return g;
}
let bare: THREE.MeshStandardMaterial | undefined;
export const stoneMaterial = () => (bare ??= new THREE.MeshStandardMaterial({ color: "#ffffff", roughness: 0.95, flatShading: true }));
export const stoneShade = (kind: Aggregate, r: () => number) => paletteOf(kind)[Math.floor(r() * 4)]!.clone().multiplyScalar(0.8 + r() * 0.4);

/* ---------- What a hopper holds ---------- */

export interface Vessel {
  /** Half-widths of the inside along x and z at a height, and where its middle is there. */
  at(y: number): { hx: number; hz: number; x: number; z: number };
  /** The lowest and highest the middle of the surface stands. */
  low: number;
  high: number;
  /** Where the stone lands and where it is drawn off, in x and z. */
  pour: [number, number];
  draw: [number, number];
}
/** The surface of what a hopper holds. `set` takes how full it is, and how much of its cone has been drawn down into a crater. */
export function fill(parent: THREE.Object3D, kind: Aggregate, v: Vessel, n = 18, light = false) {
  const count = (n + 1) * (n + 1);
  const pos = new Float32Array(count * 3);
  const [uv, col] = [new Float32Array(count * 2), new Float32Array(count * 3)];
  const index: number[] = [];
  for (let j = 0; j < n; j++)
    for (let i = 0; i < n; i++) {
      const a = j * (n + 1) + i;
      index.push(a, a + n + 1, a + 1, a + 1, a + n + 1, a + n + 2);
    }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.BufferAttribute(pos, 3));
  g.setAttribute("uv", new THREE.BufferAttribute(uv, 2));
  g.setAttribute("color", new THREE.BufferAttribute(col, 3));
  g.setIndex(index);
  const mesh = new THREE.Mesh(g, massMaterial());
  mesh.receiveShadow = true;
  mesh.name = `fill:${kind}`;
  parent.add(mesh);
  const slope = Math.tan(AGGREGATE[kind].repose);
  const size = tile(kind);
  const colour = new THREE.Color();
  let last = "";
  return (level: number, crater = 0) => {
    const key = `${level.toFixed(4)}:${crater.toFixed(3)}`;
    if (key === last) return;
    last = key;
    mesh.visible = level > 0.002;
    if (!mesh.visible) return;
    const y0 = v.low + (v.high - v.low) * level;
    for (let j = 0; j <= n; j++)
      for (let i = 0; i <= n; i++) {
        const k = j * (n + 1) + i;
        const [u, w] = [(i / n) * 2 - 1, (j / n) * 2 - 1];
        // The surface meets the wall where the wall is at that height, so step to it twice.
        let y = y0;
        let [x, z] = [0, 0];
        for (let step = 0; step < 3; step++) {
          const c = v.at(y);
          x = c.x + u * c.hx;
          z = c.z + w * c.hz;
          const up = -slope * Math.hypot(x - v.pour[0], z - v.pour[1]);
          const down = slope * Math.hypot(x - v.draw[0], z - v.draw[1]);
          const c0 = v.at(y0);
          const mean = 0.62 * Math.hypot(c0.hx, c0.hz) * slope;
          const rough = light ? 0 : patches.fbm(x * 3.1, z * 3.1, 2.2, 2) * 0.05;
          y = y0 + (up + mean) * (1 - crater) + Math.min(down - mean, up + mean) * crater + rough;
        }
        pos.set([x, y, z], k * 3);
        uv.set([x / size, z / size], k * 2);
        tint(kind, x, y, z, 0.25, colour);
        col.set([colour.r, colour.g, colour.b], k * 3);
      }
    for (const name of ["position", "uv", "color"]) g.getAttribute(name).needsUpdate = true;
    g.computeVertexNormals();
    g.computeBoundingSphere();
  };
}

/* ---------- Free fall ---------- */

/** Where a stone thrown off a belt is after `t` seconds, from where it left: x = v t along the throw, y = v t - g t²/2. */
export const thrown = (speed: number, slope: number, t: number): [x: number, y: number] => [speed * Math.cos(slope) * t, speed * Math.sin(slope) * t - (9.81 * t * t) / 2];
/** Seconds until such a stone has fallen `drop` below where it left. */
export const airborne = (speed: number, slope: number, drop: number) => (speed * Math.sin(slope) + Math.sqrt((speed * Math.sin(slope)) ** 2 + 2 * 9.81 * drop)) / 9.81;

/**
 * A stream of stone that falls straight down out of a gate, starting at `v0` and drawing in as it gathers speed. A
 * `curtain` off a wide lip keeps its width and only thins.
 */
export function pour(parent: THREE.Object3D, kind: Aggregate, at: V3, half: [number, number], v0: number, drop: number, stones = 26, curtain = false) {
  const [rows, round] = stones > 10 ? [9, curtain ? 28 : 10] : [4, 6];
  const pos = new Float32Array((rows + 1) * (round + 1) * 3);
  const [uv, col] = [new Float32Array((rows + 1) * (round + 1) * 2), new Float32Array(pos.length)];
  const index: number[] = [];
  for (let j = 0; j < rows; j++)
    for (let i = 0; i < round; i++) {
      const a = j * (round + 1) + i;
      index.push(a, a + 1, a + round + 1, a + 1, a + round + 2, a + round + 1);
    }
  const c = tint(kind, at.x, at.y, at.z, 0.3, new THREE.Color());
  for (let i = 0; i < col.length; i += 3) col.set([c.r, c.g, c.b], i);
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.BufferAttribute(pos, 3));
  g.setAttribute("uv", new THREE.BufferAttribute(uv, 2));
  g.setAttribute("color", new THREE.BufferAttribute(col, 3));
  g.setAttribute("fray", new THREE.BufferAttribute(Float32Array.from({ length: pos.length / 3 }, (_, i) => 0.42 * (Math.floor(i / (round + 1)) / rows)), 1));
  g.setIndex(index);
  const mesh = new THREE.Mesh(g, massMaterial(undefined, true));
  mesh.castShadow = true;
  mesh.name = "falling";
  mesh.position.copy(at);
  mesh.frustumCulled = false;
  parent.add(mesh);
  const r = rng(Math.round(at.x * 100 + at.z * 37 + 5000));
  const bits = new THREE.InstancedMesh(chip(12), stoneMaterial(), stones);
  const own = Array.from({ length: stones }, (_, i) => ({ a: r() * TAU, on: 0.85 + r() * 0.35, s: (i + r()) / stones, turn: r() * 9, size: Math.max(0.012, AGGREGATE[kind].size) * (0.8 + r() * 0.8) }));
  own.forEach((_, i) => bits.setColorAt(i, stoneShade(kind, r)));
  bits.frustumCulled = false;
  bits.name = "falling";
  bits.position.copy(at);
  parent.add(bits);
  const fallTime = (-v0 + Math.sqrt(v0 * v0 + 2 * 9.81 * drop)) / 9.81;
  const size = tile(kind);
  // Whole tiles round the stream, so that its stones are their real size and meet at the seam.
  const tiles = Math.max(1, Math.round((4 * (half[0] + half[1]) * 0.8) / size));
  const [m4, q, e, p, s] = [new THREE.Matrix4(), new THREE.Quaternion(), new THREE.Euler(), v3(), v3()];
  /** `drawn` is the length of stone that has left the gate, metres; `open` how far the gate stands open. */
  return (open: number, drawn: number) => {
    mesh.visible = bits.visible = open > 0.03;
    if (!mesh.visible) return;
    for (let j = 0; j <= rows; j++) {
      const t = (fallTime * j) / rows;
      const y = -(v0 * t + (9.81 * t * t) / 2);
      // The same stone passes every level, so the stream thins as it speeds up.
      const k = Math.sqrt(v0 / (v0 + 9.81 * t));
      for (let i = 0; i <= round; i++) {
        const a = (i / round) * TAU;
        const id = j * (round + 1) + i;
        const lump = 1 + 0.12 * patches.noise(i * 1.7, drawn * 5 - v0 * t * 5, 3);
        // Rounded off square for a curtain, whose stones leave the whole length of the lip.
        const c = curtain ? Math.sign(Math.cos(a)) * Math.abs(Math.cos(a)) ** 0.4 : Math.cos(a);
        pos.set([c * half[0] * (curtain ? 0.75 + 0.25 * open : open * k * lump), y, Math.sin(a) * half[1] * (0.4 + 0.6 * open) * (curtain ? k * k : k) * lump], id * 3);
        uv.set([(i / round) * tiles, (1.8 * v0 * t) / size - (((1.8 * drawn) / size) % 1)], id * 2);
      }
    }
    for (const name of ["position", "uv"]) g.getAttribute(name).needsUpdate = true;
    g.computeVertexNormals();
    own.forEach((o, i) => {
      const u = (((o.s + drawn / (v0 * fallTime)) % 1) + 1) % 1;
      const t = u * fallTime;
      const k = Math.sqrt(v0 / (v0 + 9.81 * t)) * o.on;
      p.set(curtain ? (o.a / Math.PI - 1) * half[0] * 1.02 : Math.cos(o.a) * half[0] * open * k, -(v0 * t + (9.81 * t * t) / 2), Math.sin(o.a * (curtain ? 7 : 1)) * half[1] * k);
      q.setFromEuler(e.set(o.turn * t * 3, o.turn, o.turn * t));
      bits.setMatrixAt(i, m4.compose(p, q, s.setScalar(o.size)));
    });
    bits.instanceMatrix.needsUpdate = true;
  };
}
