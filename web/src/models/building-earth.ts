/**
 * The ground round the footing: an excavation with sloped sides, the spoil heap beside it, crawler tracks pressed into
 * the mud, a sump, and the water that stands in the low places. Metres; y = 0 is the undisturbed ground.
 */
import * as THREE from "three";
import { bound } from "./bound";
import { Noise3, gravelNormal, noiseTexture, smoothstep } from "./kit";
import { clamp01, lerp } from "./maths";

export const EARTH = {
  /** Half sizes of the patch of ground that this model draws. */
  halfX: 17,
  halfZ: 15,
  /** Over how much of its border it thins out into crumbs. There it lies on the ground round it, which has to reach that far in. */
  rim: 1.8,
  /** The excavation: depth, half sizes of its floor, and the run of its sides for each metre of rise. */
  pit: 1.95,
  floorX: 4.95,
  floorZ: 3.7,
  slope: 1.12,
  sump: [4.25, -3.05, 0.42, 0.24],
  /** Standing water, on the floor and in the sump. */
  water: -1.962,
  /** The heap: middle, half length, and height. It stands at the angle its soil comes to rest at. */
  heap: [-1.5, -10.6, 5.2, 2.15],
  repose: 0.72,
  /** Crawler tracks: gauge, shoe width and grouser pitch of a 20 t excavator. */
  gauge: 2.38,
  shoe: 0.6,
  pitch: 0.19,
} as const;

const coarse = new Noise3(5);
const fine = new Noise3(71);
/** Two passes of the excavator, as z for a place along x. The same curves are in the shader. */
const path1 = (x: number) => 8.9 + 0.9 * Math.sin(x * 0.17 + 0.4);
const path2 = (x: number) => 10.3 - 0.06 * x + 0.5 * Math.sin(x * 0.11);

/** Distance outside the floor of the pit, with the corners rounded. */
const outside = (x: number, z: number) => Math.hypot(Math.max(0, Math.abs(x) - EARTH.floorX), Math.max(0, Math.abs(z) - EARTH.floorZ));

/** `pressed`: with the ruts of the excavator, which only a grid finer than its shoes can show. */
export function groundAt(x: number, z: number, pressed = true): number {
  const rough = 0.05 * coarse.fbm(x * 0.35, 0, z * 0.35, 3) + 0.022 * fine.fbm(x * 2.1, 0, z * 2.1, 3);
  // Sides slump unevenly, with bucket marks down them.
  const d = outside(x, z);
  const wobble = 0.22 * coarse.fbm(x * 0.6, 4.2, z * 0.6, 3);
  const rise = (d - 0.02 + wobble * smoothstep(0, 0.6, d)) / EARTH.slope;
  const teeth = 0.03 * Math.sin((Math.abs(x) - EARTH.floorX > Math.abs(z) - EARTH.floorZ ? z : x) * 9) * smoothstep(0.1, 0.5, d) * smoothstep(2.2, 1.5, d);
  let y = Math.min(0, -EARTH.pit + rise + teeth);
  // The lip is broken down where people and buckets have gone over it.
  y -= 0.12 * smoothstep(0.5, 0, Math.abs(d - EARTH.pit * EARTH.slope)) * (0.6 + coarse.noise(x * 0.8, 9, z * 0.8));
  const floor = d < 0.05 ? 0.95 : 1;
  y += rough * floor;
  const [sx, sz, sr, deep] = EARTH.sump;
  y -= deep * smoothstep(sr + 0.28, sr - 0.1, Math.hypot(x - sx, z - sz));
  // Spoil: a ridge dropped from the bucket in overlapping cones.
  const [hx, hz, half, high] = EARTH.heap;
  const along = Math.max(0, Math.abs(x - hx) - half);
  const ridge = high * (0.84 + 0.09 * Math.sin((x - hx) * 1.9 + 0.7) + 0.13 * Math.sin((x - hx) * 0.71 + 2.2));
  const heap = ridge - Math.hypot(along, z - hz) * EARTH.repose + 0.34 * coarse.fbm(x * 0.7, 2, z * 0.7, 4) + 0.07 * fine.fbm(x * 2.6, 3, z * 2.6, 2);
  y = Math.max(y, heap);
  // Tracks press the wet ground down and push it up beside them.
  if (pressed && heap < 0)
    for (const path of [path1, path2]) {
      const off = z - path(x);
      const across = Math.abs(Math.abs(off) - EARTH.gauge / 2) - EARTH.shoe / 2;
      y += -0.085 * smoothstep(0.06, -0.06, across) + 0.045 * smoothstep(-0.02, 0.08, across) * smoothstep(0.3, 0.1, across);
    }
  return y;
}

/** A pass of a tracked machine, in GLSL over the place `vE`: how far off its middle, how far along it, and where it shows. */
export interface Pass {
  off: string;
  along: string;
  where: string;
}
const PASSES: Pass[] = [
  { off: "vE.z - 8.9 - 0.9 * sin(vE.x * 0.17 + 0.4)", along: "vE.x", where: "vE.y > -0.4" },
  { off: "vE.z - 10.3 + 0.06 * vE.x - 0.5 * sin(vE.x * 0.11)", along: "vE.x + 0.07", where: "vE.y > -0.4" },
];
/** How light a wide stretch of bare ground is at a place: darker where it's damp, pale where wheels have ground it to dust. */
export const patchy = (noise: string, at: string) => `(0.68 + 0.62 * smoothstep(0.3, 0.7, texture2D(${noise}, mat2(0.6, 0.8, -0.8, 0.6) * ${at} * 0.043).r))`;
/** Bare where the noise is higher than the soil is thick, so that it ends in crumbs and no line. Takes `eA` to `eC`. */
const CRUMBS = /* glsl */ `
float eThin = min(${EARTH.halfX.toFixed(1)} - abs(vE.x), ${EARTH.halfZ.toFixed(1)} - abs(vE.z)) / ${EARTH.rim.toFixed(1)};
if (eThin < 0.85 * smoothstep(0.28, 0.72, 0.34 * eA.r + 0.36 * eB.g + 0.3 * eC.a)) discard;
`;
const tracked = (passes: Pass[], wide: boolean) => /* glsl */ `
#include <color_fragment>
vec4 eA = texture2D(eNoise, vE.xz * 0.11);
vec2 eStep = max(abs(dFdx(vE.xz)), abs(dFdy(vE.xz)));
// Tiles of a meter show as rows where a pixel is wider than their grain. There a wider one, turned, takes over.
float eFine = smoothstep(0.13, 0.045, max(eStep.x, eStep.y));
vec4 eB = mix(texture2D(eNoise, mat2(0.57, 0.82, -0.82, 0.57) * vE.xz * 0.19 + 0.6), texture2D(eNoise, vE.xz * 0.71 + 0.3), eFine);
vec4 eC = ${
  // From far enough one tile of grain after the other shows as a weave. Two that are turned against each other don't.
  wide ? "0.5 * (texture2D(eNoise, mat2(0.83, 0.56, -0.56, 0.83) * vE.xz * 2.1) + texture2D(eNoise, mat2(0.31, -0.95, 0.95, 0.31) * vE.xz * 1.13))" : "texture2D(eNoise, vE.zx * 2.9 + 0.1)"
};
${wide ? "" : `eC = mix(vec4(0.5), eC, eFine);
${CRUMBS}`}// Its relief is this noise: lumps of a few centimeters, more of them in some places, and grit. Lumps smaller than a pixel
// would only flicker.
vec4 eD = texture2D(eNoise, mat2(0.28, 0.96, -0.96, 0.28) * vE.xz * 1.27);
float eSeen = smoothstep(0.07, 0.012, max(eStep.x, eStep.y));
eH = 0.022 * eC.r + eSeen * (0.005 * eC.b + (0.006 + 0.016 * smoothstep(0.42, 0.68, eB.g)) * eD.a) + 0.014 * smoothstep(0.5, 0.8, eD.g);
float ePress = 0.0;
${passes
  .map(
    (pass) => `if (${pass.where}) {
  float side = ${pass.off};
  float across = abs(abs(side) - ${(EARTH.gauge / 2).toFixed(3)});
  float on = 1.0 - smoothstep(${(EARTH.shoe / 2 - 0.02).toFixed(3)}, ${(EARTH.shoe / 2 + 0.02).toFixed(3)}, across + 0.03 * eC.g);
  float f = fract((${pass.along}) / ${EARTH.pitch.toFixed(3)});
  float bar = smoothstep(0.0, 0.10, f) - smoothstep(0.20, 0.30, f);
  float worn = smoothstep(0.30, 0.5, eB.r) * on;
  // Bars closer together than two pixels have no relief left to show.
  eH = mix(eH, 0.006 * eC.b - 0.045 * bar, worn * smoothstep(0.1, 0.04, max(eStep.x, eStep.y)));
  ePress = max(ePress, worn);
}`,
  )
  .join("\n")}
float eWet = clamp(vDamp + 0.35 * (eA.g - 0.45) + 0.3 * ePress, 0.0, 1.0);
diffuseColor.rgb *= 0.74 + 0.36 * eB.g + 0.3 * (eC.b - 0.5) + 0.3 * (eD.a - 0.5);
diffuseColor.rgb *= mix(1.0, 0.5, eWet);${wide ? `\ndiffuseColor.rgb *= mix(1.0, ${patchy("eNoise", "vE.xz")}, smoothstep(-0.7, -0.1, vE.y));` : ""}
`;
const made = new Map<string, THREE.MeshStandardMaterial>();
/** Dug and driven-over soil. A mesh gives it colors and how damp it is. `wide` is for ground that is seen from tens of metres away. */
export function soil(passes = PASSES, wide = false): THREE.MeshStandardMaterial {
  const key = `building-earth-6:${wide}:${passes.map((p) => p.off + p.where).join()}`;
  const had = made.get(key);
  if (had) return had;
  const normalMap = gravelNormal().clone();
  normalMap.needsUpdate = true;
  const m = new THREE.MeshStandardMaterial({ name: "earth", vertexColors: true, roughness: 0.96, normalMap, normalScale: new THREE.Vector2(0.45, 0.45) });
  m.onBeforeCompile = (s) => {
    s.uniforms.eNoise = { value: noiseTexture() };
    s.vertexShader = s.vertexShader
      .replace("#include <common>", "#include <common>\nattribute float damp;\nvarying float vDamp;\nvarying vec3 vE;")
      .replace("#include <begin_vertex>", "#include <begin_vertex>\nvDamp = damp;\nvE = position;");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", "#include <common>\nuniform sampler2D eNoise;\nvarying float vDamp;\nvarying vec3 vE;\nfloat eH;")
      .replace("#include <color_fragment>", tracked(passes, wide))
      .replace("#include <roughnessmap_fragment>", "#include <roughnessmap_fragment>\nroughnessFactor = mix(roughnessFactor, 0.42, eWet * eWet);")
      .replace(
        "#include <normal_fragment_maps>",
        // Little of the pebbles, for they are all of a size, and ground full of them looks like leather.
        `${THREE.ShaderChunk.normal_fragment_maps.replace(
          "vec3 mapN = texture2D( normalMap, vNormalMapUv ).xyz * 2.0 - 1.0;",
          `vec3 mapN = texture2D(normalMap, vNormalMapUv * 1.9).xyz * 2.0 - 1.0;
mapN.xy *= 0.1 + 0.8 * smoothstep(0.55, 0.75, eD.r);`,
        )}
{
  vec3 sx = dFdx(-vViewPosition), sy = dFdy(-vViewPosition);
  vec3 r1 = cross(sy, normal), r2 = cross(normal, sx);
  float det = dot(sx, r1) * faceDirection;
  vec3 grad = sign(det) * (dFdx(eH) * r1 + dFdy(eH) * r2);
  normal = normalize(abs(det) * normal - grad);
}`,
      );
  };
  m.customProgramCacheKey = () => key;
  made.set(key, m);
  return m;
}

/** The ground as one surface, finer over the pit and the heap than at its rim. */
export function* earth(parent: THREE.Object3D, detail: boolean): Generator<void> {
  const [nx, nz] = detail ? [196, 172] : [52, 46];
  // Points crowd towards the middle.
  const spread = (t: number, half: number) => half * (0.72 * t + 0.28 * t ** 3);
  const [pos, uv, col, damp, index]: number[][] = [[], [], [], [], []];
  const [c, top, clay, sand] = [new THREE.Color(), new THREE.Color("#5b4634"), new THREE.Color("#94724c"), new THREE.Color("#a98a62")];
  const [hx, hz, half] = EARTH.heap;
  for (let j = 0; j <= nz; j++) {
    if (j % 16 === 15) yield;
    for (let i = 0; i <= nx; i++) {
      const x = spread((i / nx) * 2 - 1, EARTH.halfX);
      const z = spread((j / nz) * 2 - 1, EARTH.halfZ);
      // Over its border it lies on the ground round it, everywhere by as much as keeps the two apart.
      const edge = Math.min(EARTH.halfX - Math.abs(x), EARTH.halfZ - Math.abs(z));
      const own = groundAt(x, z, detail);
      const y = lerp(own, 0.03 + 0.5 * Math.max(0, own) * smoothstep(0, 1, edge), smoothstep(EARTH.rim + 0.9, EARTH.rim + 0.1, edge));
      pos!.push(x, y, z);
      // Turned a little, so that the repeats of the grain do not line up with the pit.
      uv!.push((0.86 * x - 0.51 * z) / 1.9, (0.51 * x + 0.86 * z) / 1.9);
      // Dark topsoil over clay over sandier ground; the heap is all of them mixed.
      const band = 0.08 * coarse.fbm(x * 0.9, y * 2, z * 0.9, 2);
      const inHeap = y > 0.12 && Math.abs(z - hz) < 4 && Math.abs(x - hx) < half + 4;
      if (inHeap) c.copy(clay).lerp(top, clamp01(0.45 + 1.1 * coarse.fbm(x * 1.1, y, z * 1.1, 3)));
      else c.copy(top).lerp(clay, smoothstep(-0.22, -0.42, y + band)).lerp(sand, smoothstep(-1.0, -1.35, y + band));
      if (y > -0.15 && !inHeap) c.lerp(sand, 0.35);
      col!.push(c.r, c.g, c.b);
      damp!.push(y < -1 ? lerp(0.25, 0.95, smoothstep(-1.55, -1.93, y)) : inHeap ? 0.12 : 0.1);
      if (i < nx && j < nz) {
        const o = j * (nx + 1) + i;
        index!.push(o, o + nx + 1, o + 1, o + 1, o + nx + 1, o + nx + 2);
      }
    }
  }
  yield;
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos!, 3));
  g.setAttribute("uv", new THREE.Float32BufferAttribute(uv!, 2));
  g.setAttribute("color", new THREE.Float32BufferAttribute(col!, 3));
  g.setAttribute("damp", new THREE.Float32BufferAttribute(damp!, 1));
  g.setIndex(index!);
  yield;
  g.computeVertexNormals();
  bound(g);
  yield;
  const m = new THREE.Mesh(g, soil());
  m.castShadow = m.receiveShadow = true;
  parent.add(m);
}

/** Muddy water, level, so that the ground's own shape draws the edges of the puddles. */
export function water(parent: THREE.Object3D) {
  const g = new THREE.PlaneGeometry(2 * EARTH.floorX + 0.5, 2 * EARTH.floorZ + 0.5).rotateX(-Math.PI / 2);
  const m = new THREE.Mesh(g, new THREE.MeshPhysicalMaterial({ name: "water", color: "#4a3c2a", roughness: 0.06, transparent: true, opacity: 0.82, depthWrite: false, envMapIntensity: 1.4 }));
  m.position.y = EARTH.water;
  m.receiveShadow = true;
  parent.add(m);
}
