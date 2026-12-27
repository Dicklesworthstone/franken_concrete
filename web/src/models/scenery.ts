/**
 * The land a scene stands on: open ground out to the horizon, asphalt roads with their markings, a belt of trees, and
 * haze that takes the far end of it all into the color of the sky. Metres, y up.
 */
import * as THREE from "three";
import { gravelNormal, grime, noiseTexture } from "./kit";
import type { Outdoors } from "./light";
import { lerp, Noise3, rng, smoothstep } from "./maths";
import { SPECIES, type ForestOptions, type Placement, type Species } from "./trees";
import { paper } from "./paper";
import { atOnce } from "./slowly";
import { still } from "./still";
import type { Shade } from "./tree-shade";

type XZ = readonly [x: number, z: number];

/* ---------- Ground ---------- */

export const EARTH = {
  /** Mown grass, as from 20 m and more. Put `meadow` over it where the camera comes near. */
  grass: { color: "#5d6a3a", other: "#83813f", normal: 0.5, repeat: 0.5, mud: "#5a4c38" },
  /** What lies under a wood: litter, ferns and shade. */
  wood: { color: "#353c20", other: "#474525", normal: 0.6, repeat: 0.5, mud: "#3b3322" },
  dirt: { color: "#8a775f", other: "#a08a6c", normal: 1, repeat: 0.55, mud: "#6e5c48" },
  gravel: { color: "#8d867a", other: "#a39c8d", normal: 0.6, repeat: 0.7, mud: "#6f675b" },
} as const;
export type Earth = keyof typeof EARTH;

export interface LandOptions {
  kind?: Earth;
  /** How far it reaches, m. */
  radius?: number;
  /** Height at a place, for hills and cuttings. Flat without it. */
  height?(x: number, z: number): number;
  /** Rectangles left open for pits and for models that bring their own ground, at most four. */
  cut?: (readonly [x0: number, z0: number, x1: number, z1: number])[];
  /** Another kind of ground showing through, 0 to 1 at a place: a worn yard in grass, a haul road in dirt. */
  worn?: { kind: Earth; at(x: number, z: number): number };
  /** Bare ground where machines have been, drawn from above. Finer than `worn`. */
  tracks?: Tracks;
  /** No water stands in the tracks. From far off under a low sun, puddles look like litter. */
  dry?: boolean;
  /** A field that was mown, drawn from above: red where the grass is short, green in every other swath, blue where it lies in shade. */
  hay?: Tracks;
  /** What the trees on it keep from the sun and drop on it, where the sun's own shadows don't reach. */
  shade?: Shade;
}

/** What a yard's traffic leaves in the grass, as a square picture of the ground: red is dirt, green gravel, blue the ruts. */
export interface Tracks {
  picture: THREE.CanvasTexture;
  /** Its middle, and its side in metres. */
  at: XZ;
  side: number;
}
/** Hands `draw` a brush that works in metres on the ground, x to the right and z down. Colors add up. */
export function tracks(at: XZ, side: number, dots: number, draw: (brush: CanvasRenderingContext2D) => void): Tracks {
  const canvas = paper(dots, dots);
  const brush = canvas.getContext("2d")!;
  brush.fillStyle = "#000";
  brush.fillRect(0, 0, dots, dots);
  brush.setTransform(dots / side, 0, 0, dots / side, dots / 2 - (at[0] * dots) / side, dots / 2 - (at[1] * dots) / side);
  brush.globalCompositeOperation = "lighter";
  brush.lineCap = brush.lineJoin = "round";
  draw(brush);
  const picture = new THREE.CanvasTexture(canvas);
  picture.flipY = false;
  picture.anisotropy = 8;
  return { picture, at, side };
}
/**
 * Crushed stone rolled into its own dust, as shades of its color. Wheels have pressed it dark in lanes and left the loose
 * stones pale between them. The dents between stones come from the picture that also bends their light. `loose` tells how
 * much of it lies loose. Only the wide patches follow the `bent` ground: bent grain would curl like fur. Where much rolls
 * over a yard it is packed smooth and dark, and elsewhere pale dust settles on it, as `rolled` tells. `sunk` is how low the
 * ground lies: damp above 0.625, under water above 0.7. Its `near` is the land's own noise of about 5 m. Needs `gNoise`.
 */
export const STONES = /* glsl */ `
vec3 rolled(vec2 at) {
  float much = 0.6 * texture2D(gNoise, mat2(0.91, -0.41, 0.41, 0.91) * at * 0.021).g + 0.4 * texture2D(gNoise, mat2(0.41, 0.91, -0.91, 0.41) * at * 0.063).r;
  return mix(vec3(0.75, 0.74, 0.725), vec3(1.17, 1.14, 1.08), smoothstep(0.3, 0.7, much));
}
float sunk(vec2 at, float near) {
  return 0.5 * texture2D(gNoise, mat2(0.91, -0.41, 0.41, 0.91) * at * 0.021).r + 0.3 * texture2D(gNoise, mat2(0.41, 0.91, -0.91, 0.41) * at * 0.063).g + 0.2 * near;
}
vec3 stones(vec2 at, vec2 bent, float dents, out float loose) {
  vec4 broad = texture2D(gNoise, mat2(0.83, 0.56, -0.56, 0.83) * bent * 0.29);
  vec4 wide = texture2D(gNoise, mat2(0.36, -0.93, 0.93, 0.36) * bent * 0.071);
  vec4 near = texture2D(gNoise, mat2(0.62, 0.78, -0.78, 0.62) * at * 0.83);
  vec4 fine = texture2D(gNoise, mat2(0.28, 0.96, -0.96, 0.28) * at * 3.1);
  // Grain of 1, 4 and 8 cm, so that some of it can be told apart from any distance.
  loose = smoothstep(0.38, 0.64, 0.26 * broad.g + 0.18 * wide.g + 0.3 * near.a + 0.26 * near.b);
  return (0.5 + 0.34 * fine.b + 0.44 * near.b + 0.3 * near.a) * mix(0.78, 1.06, smoothstep(0.55, 0.92, dents)) * mix(vec3(0.89, 0.875, 0.85), vec3(1.1, 1.09, 1.07), loose);
}`;
const TRODDEN = /* glsl */ `
{
  vec2 tU = (vGPos.xz - tAt.xy) / tAt.z + 0.5;
  vec4 tP = all(greaterThan(tU, vec2(0.0))) && all(lessThan(tU, vec2(1.0))) ? texture2D(tPlan, tU) : vec4(0.0);
  float tEdge = (gB.r - 0.5) * 0.7 + (gA.g - 0.5) * 0.3;
  vec4 tFine = texture2D(gNoise, vGPos.xz * 1.9);
  float tDirt = smoothstep(0.3, 0.62, tP.r + tEdge * step(0.02, tP.r));
  float tStone = smoothstep(0.3, 0.62, tP.g + tEdge * step(0.02, tP.g));
  diffuseColor.rgb = mix(diffuseColor.rgb, tEarth * (0.7 + 0.36 * gB.g + 0.24 * tFine.g), tDirt);
  float tLoose;
  vec3 tLaid = tGravel * stones(vGPos.xz, vGPos.xz + 1.7 * (gA.gr - 0.5), texture2D(normalMap, vNormalMapUv).z, tLoose);
  tLaid *= rolled(vGPos.xz);
  diffuseColor.rgb = mix(diffuseColor.rgb, tLaid, tStone);
  diffuseColor.rgb *= 1.0 - 0.46 * min(tP.b, 1.0) * (0.6 + 0.8 * gB.r);
  // Rain stands in the ruts and the lowest places, with damp ground round it.
  float tLow = sunk(vGPos.xz, gB.r) + 0.14 * min(tP.b, 1.0) + 0.04 * (tFine.r - 0.5);
  float tBare = max(tDirt, tStone);
  diffuseColor.rgb *= 1.0 - 0.4 * tBare * smoothstep(0.625, 0.685, tLow);
#ifndef DRY
  tWet = tBare * smoothstep(0.7, 0.718, tLow);
#endif
  diffuseColor.rgb *= 1.0 - 0.5 * tWet;
  tBump = max(tBump, tBare) * (1.0 - tWet);
}`;
/** Stubble is paler and yellower than standing grass, and shows a swath by the way its stalks lean. */
const MOWN = /* glsl */ `
{
  vec2 hU = (vGPos.xz - hAt.xy) / hAt.z + 0.5;
  vec4 hP = all(greaterThan(hU, vec2(0.0))) && all(lessThan(hU, vec2(1.0))) ? texture2D(hPlan, hU) : vec4(0.0);
  float hShort = smoothstep(0.25, 0.75, hP.r + (gB.r - 0.5) * 0.35 * step(0.02, hP.r));
  // What stands uncut beside it is taller, and darker between its stalks.
  vec3 hStubble = diffuseColor.rgb * vec3(1.62, 1.3, 1.12) + vec3(0.022, 0.016, 0.004);
  hStubble *= (0.94 + 0.2 * gB.g) * (1.07 - 0.17 * hP.g);
  diffuseColor.rgb = mix(diffuseColor.rgb, hStubble, hShort) * (1.0 - 0.75 * hP.b);
}`;
/**
 * Grass without a pattern. The picture of blades comes twice, turned and in another size, in patches; once a blade is too
 * small to see, its average takes over, and what is left is how the stand itself differs: thick and thin, lush and dry.
 */
const STAND = /* glsl */ `
{
  vec2 sX = vGPos.xz;
  // Metres to a pixel, the short way across it: seen at a slant, a pixel is much longer than it is wide.
  float sFoot = min(length(dFdx(sX)), length(dFdy(sX)));
  float sKeep = 1.0 - smoothstep(0.016, 0.05, sFoot);
  tBump *= 1.0 - smoothstep(0.006, 0.018, sFoot);
  vec4 sU = texture2D(gNoise, mat2(0.97, 0.26, -0.26, 0.97) * sX * 0.0137);
  // The noise has rows, which show as stripes from afar where they are straight. The widest one bends the others.
  vec2 sW = sX + (sU.gr - 0.5) * 5.0;
  vec4 sS = texture2D(gNoise, mat2(0.83, 0.56, -0.56, 0.83) * sW * 0.29);
  vec4 sT = texture2D(gNoise, mat2(0.36, -0.93, 0.93, 0.36) * sW * 0.071);
  vec3 sOne = texture2D(map, vMapUv).rgb;
  vec3 sTwo = texture2D(map, mat2(0.6, 0.8, -0.8, 0.6) * vMapUv * 0.79 + 0.37).rgb;
  vec3 sBlade = mix(mix(sOne, sTwo, smoothstep(0.42, 0.58, sS.r)), sMean, 1.0 - sKeep);
  sBlade *= 1.0 + (sS.g - 0.5) * 0.3 + (sT.r - 0.5) * 0.28 + (sU.g - 0.5) * 0.3;
  // From where blades run together, clumps a foot or two across still stand apart: bright toward the sun, dark behind.
#if NUM_DIR_LIGHTS > 0
  vec2 sSun = normalize((vec4(directionalLights[0].direction, 0.0) * viewMatrix).xz + 1e-5);
#else
  vec2 sSun = vec2(0.8, 0.6);
#endif
  mat2 sAside = mat2(0.5, 0.87, -0.87, 0.5);
  vec4 sC = texture2D(gNoise, sAside * sW * 0.83), sD = texture2D(gNoise, sAside * (sW + sSun * 0.1) * 0.83);
  float sHigh = 0.62 * sC.g + 0.38 * sC.r;
  float sSide = sHigh - 0.62 * sD.g - 0.38 * sD.r;
  float sTuft = mix(0.35, 1.0, smoothstep(0.42, 0.6, 0.6 * sT.g + 0.4 * sS.b));
  sBlade *= 1.0 + sTuft * (clamp(sSide * 1.5, -0.17, 0.17) + (sHigh - 0.5) * 0.75) * smoothstep(0.011, 0.032, sFoot);
  float sDry = smoothstep(0.46, 0.74, 0.55 * sT.g + 0.45 * sU.r + 0.25 * (sS.b - 0.5));
  diffuseColor.rgb *= sBlade * mix(vec3(1.0), vec3(1.3, 1.08, 0.74), 0.55 * sDry);
  float sBreak = 0.6 * sS.g + 0.4 * sT.r;
  //WORN
}`;
/** Where the grass is worn away. */
const ROLLED = /* glsl */ `
{
  float sWorn = smoothstep(0.35, 0.65, vWorn + (sBreak - 0.5) * 0.5 * step(0.01, vWorn) * step(vWorn, 0.99));
  float wLoose;
  vec3 wStone = stones(sX, sW, texture2D(normalMap, vNormalMapUv).z, wLoose);
  diffuseColor.rgb = mix(diffuseColor.rgb, wStone, sWorn);
  tBump = mix(tBump, 0.55 + 0.45 * wLoose, sWorn);
}`;
let lawn: { picture: THREE.CanvasTexture; mean: THREE.Color } | undefined;
/** Two metres of mown grass from above, that go on into each other, and their average color. */
function* mowing(): Generator<void, NonNullable<typeof lawn>> {
  const n = 512;
  const canvas = paper(n, n);
  const g = canvas.getContext("2d", { willReadFrequently: true })!;
  const r = rng(31);
  g.fillStyle = "rgb(74 78 52)";
  g.fillRect(0, 0, n, n);
  const blades = 11000;
  for (let i = 0; i < blades; i++) {
    // Later blades lie on top, in more light. Some are dry.
    const light = 78 + 104 * (i / blades) * (0.55 + 0.45 * r());
    const [red, blue] = r() < 0.14 ? [1.16, 0.74] : [0.88, 0.5 + 0.16 * r()];
    g.strokeStyle = `rgb(${light * red} ${light} ${light * blue})`;
    g.lineWidth = 0.8 + r() * 1.1;
    const [x, y, a, l] = [r() * n, r() * n, r() * Math.PI * 2, 8 + r() * 20];
    const [dx, dy] = [Math.cos(a) * l, Math.sin(a) * l];
    const bent = (r() - 0.5) * l * 0.6;
    // Reading a dot has the strokes so far painted, or all of them would be when the picture is read at the end.
    if (i % 700 === 699) {
      g.getImageData(0, 0, 1, 1);
      yield;
    }
    for (const ox of [0, x + dx < 0 ? n : x + dx > n ? -n : NaN])
      for (const oy of [0, y + dy < 0 ? n : y + dy > n ? -n : NaN]) {
        if (Number.isNaN(ox + oy)) continue;
        g.beginPath();
        g.moveTo(x + ox, y + oy);
        g.quadraticCurveTo(x + ox + dx / 2 - (dy / l) * bent, y + oy + dy / 2 + (dx / l) * bent, x + ox + dx, y + oy + dy);
        g.stroke();
      }
  }
  const mean = new THREE.Color(0, 0, 0);
  const [dots, c] = [g.getImageData(0, 0, n, n).data, new THREE.Color()];
  for (let i = 0; i < dots.length; i += 4 * 37) mean.add(c.setRGB(dots[i]! / 255, dots[i + 1]! / 255, dots[i + 2]! / 255, THREE.SRGBColorSpace));
  mean.multiplyScalar(1 / Math.ceil(dots.length / (4 * 37)));
  const picture = new THREE.CanvasTexture(canvas);
  picture.wrapS = picture.wrapT = THREE.RepeatWrapping;
  picture.colorSpace = THREE.SRGBColorSpace;
  picture.anisotropy = 8;
  return (lawn ??= { picture, mean });
}
const mown = () => lawn ?? atOnce(mowing());
const shaded = new WeakMap<THREE.Material, THREE.Material>();
/**
 * Keeps the sun off the ground where it stands so low that the woods and hills around take it, inside the sun's own shadow
 * picture and out. The sky and lamps still light it.
 */
export function sunless<T extends THREE.Object3D>(ground: T): T {
  const lit = "getDirectionalLightInfo( directionalLight, directLight );";
  const chunk = THREE.ShaderChunk.lights_fragment_begin;
  if (!chunk.includes(lit)) throw Error("three.js lights its materials in another way now");
  const dark = chunk.replace(lit, `${lit}\ndirectLight.color *= 0.0;`);
  ground.traverse((o) => {
    if (!(o instanceof THREE.Mesh)) return;
    const old = o.material as THREE.Material;
    let m = shaded.get(old);
    if (!m) {
      const [compile, key, own] = [old.onBeforeCompile, old.customProgramCacheKey(), old.userData];
      // A copy of a material writes out what hangs on it as text, whole pictures too. Both can share that.
      old.userData = {};
      m = old.clone();
      m.userData = old.userData = own;
      m.onBeforeCompile = (s, r) => {
        compile.call(old, s, r);
        s.fragmentShader = s.fragmentShader.replace("#include <lights_fragment_begin>", dark);
      };
      m.customProgramCacheKey = () => `sunless ${key}`;
      shaded.set(old, m);
    }
    o.material = m;
  });
  return ground;
}
const sizes = new Map<number, THREE.Texture>();
/** Stones pressed into a surface, `finer` times as small as the 8 cm of the picture they come from. */
function stones(finer: number) {
  let t = sizes.get(finer);
  if (!t) {
    t = gravelNormal().clone();
    t.repeat.set(finer, finer);
    sizes.set(finer, t);
  }
  return t;
}
/** Ground out to the horizon, with rings of vertices that lie closer together towards the middle. */
export function* landInSteps(o: LandOptions = {}): Generator<void, THREE.Mesh> {
  const kind = EARTH[o.kind ?? "dirt"];
  const radius = o.radius ?? 1600;
  const [rings, around] = [o.height || o.worn ? 90 : 40, o.height || o.worn ? 144 : 72];
  const shape = new THREE.RingGeometry(0, 1, around, rings).rotateX(-Math.PI / 2);
  const p = shape.getAttribute("position");
  for (let i = 0; i < p.count; i++) {
    const [x, z] = [p.getX(i), p.getZ(i)];
    const k = Math.hypot(x, z) ** 2.2 * radius;
    const l = Math.hypot(x, z) || 1;
    p.setXYZ(i, (x / l) * k, 0, (z / l) * k);
  }
  yield;
  const n = p.count;
  const [uv, colors, bare] = [new Float32Array(n * 2), new Float32Array(n * 3), new Float32Array(n)];
  const noise = new Noise3(5);
  const [a, b, w] = [new THREE.Color(kind.color), new THREE.Color(kind.other), new THREE.Color(EARTH[o.worn?.kind ?? "dirt"].color)];
  const c = new THREE.Color();
  for (let i = 0; i < n; i++) {
    const [x, z] = [p.getX(i), p.getZ(i)];
    if (o.height) p.setY(i, o.height(x, z));
    uv.set([x * kind.repeat, z * kind.repeat], i * 2);
    c.copy(a).lerp(b, smoothstep(-0.3, 0.6, noise.noise(x / 70, 0, z / 70)));
    if (o.worn) c.lerp(w, (bare[i] = o.worn.at(x, z)));
    colors.set([c.r, c.g, c.b], i * 3);
    if (i % 800 === 799) yield;
  }
  shape.setAttribute("uv", new THREE.BufferAttribute(uv, 2));
  shape.setAttribute("color", new THREE.BufferAttribute(colors, 3));
  shape.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(n * 3), 3));
  if (o.height) shape.computeVertexNormals();
  yield;
  const green = kind === EARTH.grass;
  const worn = green && !!o.worn;
  if (worn) shape.setAttribute("bare", new THREE.BufferAttribute(bare, 1));
  const m = grime(
    new THREE.MeshStandardMaterial({ color: "#fff", vertexColors: true, roughness: 0.97, normalMap: stones(2.4), normalScale: new THREE.Vector2(kind.normal, kind.normal) }),
    { mud: kind.mud, dust: kind.other, scale: 0.035, variation: 1 },
  );
  if (green) {
    // The picture only tells blades apart. How green the land is comes from its own color.
    const { picture, mean } = lawn ?? (yield* mowing());
    m.map = picture;
    m.color.setRGB(1 / mean.r, 1 / mean.g, 1 / mean.b);
  }
  const [t, cuts, shade, hay] = [o.tracks, o.cut ?? [], o.shade, o.hay];
  {
    const grimy = m.onBeforeCompile;
    m.onBeforeCompile = (s, r) => {
      grimy.call(m, s, r);
      const cut = cuts.length && `if (${cuts.map(([x0, z0, x1, z1]) => `(vGPos.x > ${x0.toFixed(2)} && vGPos.z > ${z0.toFixed(2)} && vGPos.x < ${x1.toFixed(2)} && vGPos.z < ${z1.toFixed(2)})`).join(" || ")}) discard;`;
      if (cut) s.fragmentShader = s.fragmentShader.replace("#include <clipping_planes_fragment>", `#include <clipping_planes_fragment>\n${cut}`);
      // Grass has no stones to feel.
      s.fragmentShader = s.fragmentShader
        .replace("#include <common>", `${o.dry ? "#define DRY\n" : ""}#include <common>\nfloat tBump = ${green ? "0.12" : "1.0"};`)
        .replace("#include <normal_fragment_maps>", THREE.ShaderChunk.normal_fragment_maps.replace("mapN.xy *= normalScale;", "mapN.xy *= normalScale * tBump;"));
      if (worn || t) s.fragmentShader = s.fragmentShader.replace("void main() {", `${STONES}\nvoid main() {`);
      if (green) {
        s.uniforms.sMean = { value: mown().mean };
        const sides = /vec4 gTri\(vec3 p, vec3 n\) \{[^}]*\}/;
        if (!sides.test(s.fragmentShader)) throw Error("The grime of the land has changed");
        s.fragmentShader = s.fragmentShader
          // Land is read from above only, and in bent rows.
          .replace(sides, "vec4 gTri(vec3 p, vec3 n) { return texture2D(gNoise, mat2(0.75, 0.66, -0.66, 0.75) * p.xz + 0.11 * sin(p.zx * vec2(4.1, 5.3))); }")
          .replace("#include <common>", "#include <common>\nuniform vec3 sMean;")
          .replace("#include <map_fragment>", STAND.replace("//WORN", worn ? ROLLED : ""));
        if (worn) {
          s.vertexShader = s.vertexShader.replace("#include <common>", "#include <common>\nattribute float bare;\nvarying float vWorn;").replace("#include <begin_vertex>", "#include <begin_vertex>\nvWorn = bare;");
          s.fragmentShader = s.fragmentShader.replace("#include <common>", "#include <common>\nvarying float vWorn;");
        }
      }
      if (shade) {
        Object.assign(s.uniforms, { sPlan: { value: shade.picture }, sAt: { value: new THREE.Vector4(...shade.at, ...shade.size) }, sLitter: { value: new THREE.Color(EARTH.wood.color) } });
        s.fragmentShader = s.fragmentShader
          .replace("#include <common>", "#include <common>\nuniform sampler2D sPlan;\nuniform vec4 sAt;\nuniform vec3 sLitter;\nvec4 sSeen;")
          .replace(
            "float gDirt = max(gMud, gDust);",
            `float gDirt = max(gMud, gDust);
sSeen = texture2D(sPlan, (vGPos.xz - sAt.xy) / sAt.zw);
diffuseColor.rgb = mix(diffuseColor.rgb, sLitter * (0.6 + 0.8 * gB.g), smoothstep(0.3, 0.7, sSeen.g + (gB.r - 0.5) * 0.4));`,
          )
          // A crown lets a tenth of the sun through, and its edge is ragged. The sky still lights the ground under it.
          .replace("#include <lights_fragment_end>", "#include <lights_fragment_end>\nreflectedLight.directDiffuse *= 1.0 - 0.9 * smoothstep(0.2, 0.62, sSeen.r + ((gB.b - 0.5) * 0.5 + (gB.r - 0.5) * 0.5) * step(0.02, sSeen.r));");
      }
      if (hay) {
        Object.assign(s.uniforms, { hPlan: { value: hay.picture }, hAt: { value: new THREE.Vector3(hay.at[0], hay.at[1], hay.side) } });
        s.fragmentShader = s.fragmentShader
          .replace("#include <common>", "#include <common>\nuniform sampler2D hPlan;\nuniform vec3 hAt;")
          .replace("float gDirt = max(gMud, gDust);", `float gDirt = max(gMud, gDust);\n${MOWN}`);
      }
      if (!t) return;
      Object.assign(s.uniforms, { tPlan: { value: t.picture }, tAt: { value: new THREE.Vector3(t.at[0], t.at[1], t.side) }, tEarth: { value: new THREE.Color(EARTH.dirt.color) }, tGravel: { value: new THREE.Color(EARTH.gravel.color) } });
      // After the grime, which works out the noise that frays the edges.
      s.fragmentShader = s.fragmentShader
        .replace("#include <common>", "#include <common>\nuniform sampler2D tPlan;\nuniform vec3 tAt, tEarth, tGravel;\nfloat tWet = 0.0;")
        .replace("float gDirt = max(gMud, gDust);", `float gDirt = max(gMud, gDust);\n${TRODDEN}`)
        .replace("roughnessFactor = mix(roughnessFactor, 0.96, gDirt);", "roughnessFactor = mix(mix(roughnessFactor, 0.96, gDirt), 0.07, tWet);");
    };
    m.customProgramCacheKey = () => `land ${green} ${worn} ${!!t} ${!!o.dry} ${!!shade} ${!!hay} ${cuts.join()}`;
  }
  const mesh = new THREE.Mesh(shape, m);
  mesh.name = "land";
  mesh.receiveShadow = true;
  return mesh;
}
export const land = (o?: LandOptions) => atOnce(landInSteps(o));

/* ---------- Grass near by ---------- */

export interface Meadow {
  mesh: THREE.Mesh;
  /** Lays the patch round a place, and lets the wind through it for `dt` seconds. The tufts stay where they stand. */
  step(x: number, z: number, dt: number): void;
}
/**
 * Blades of grass on a square patch that goes along with the camera. Every tuft has its own place in the world: one that
 * falls out behind comes back in front, on the spot that is due there. None grow on `bare` ground.
 */
export function meadow({ side = 64, tufts = 20000, tall = 0.17, y = 0, bare, wind = [0.8, 0.6], thick, rise }: { side?: number; tufts?: number; /** Length of a blade, m. */ tall?: number; y?: number; bare?: Tracks; wind?: readonly [number, number]; /** How well it grows at the place `mP`, 0 to 1, and how high the ground is there, m. In GLSL. */ thick?: string; rise?: string }): Meadow {
  const r = rng(83);
  const g = new THREE.InstancedBufferGeometry();
  const [at, colors, index]: [number[], number[], number[]] = [[], [], []];
  const [root, tip, straw, c] = [new THREE.Color("#3d4622"), new THREE.Color("#7f8c43"), new THREE.Color("#a99c5a"), new THREE.Color()];
  for (let i = 0; i < 8; i++) {
    const [a, from, long, lean, half] = [r() * Math.PI * 2, 0.09 * Math.sqrt(r()), lerp(0.55, 1.2, r()), lerp(0.2, 0.9, r()), lerp(0.004, 0.0075, r())];
    const [dx, dz] = [Math.cos(a), Math.sin(a)];
    const dry = r() < 0.2 ? 0.8 : 0.2 * r();
    const start = at.length / 3;
    for (const [t, w] of [[0, 1], [0.55, 0.8], [1, 0]] as const) {
      const out = from + long * lean * t * t * tall;
      c.copy(root).lerp(tip, smoothstep(0, 0.6, t)).lerp(straw, dry * t);
      for (const q of w ? [-1, 1] : [0]) {
        at.push(dx * out - dz * half * w * q, long * tall * t * (1 - 0.3 * lean * t), dz * out + dx * half * w * q);
        colors.push(c.r, c.g, c.b);
      }
    }
    index.push(start, start + 1, start + 3, start, start + 3, start + 2, start + 2, start + 3, start + 4);
  }
  const n = at.length / 3;
  g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute(Array.from({ length: n * 3 }, (_, i) => (i % 3 === 1 ? 1 : 0)), 3));
  g.setAttribute("color", new THREE.Float32BufferAttribute(colors, 3));
  g.setIndex(index);
  g.setAttribute("spot", new THREE.InstancedBufferAttribute(Float32Array.from({ length: tufts * 4 }, () => r()), 4));
  g.instanceCount = tufts;
  const uniforms = {
    mAt: { value: new THREE.Vector4(0, 0, side, 0) },
    mWind: { value: new THREE.Vector2(...wind) },
    mPlan: { value: bare?.picture ?? null },
    mArea: { value: new THREE.Vector3(bare?.at[0], bare?.at[1], bare?.side) },
  };
  const m = new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.85, side: THREE.DoubleSide });
  m.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, uniforms);
    s.vertexShader = s.vertexShader
      .replace("#include <common>", "#include <common>\nattribute vec4 spot;\nuniform vec4 mAt;\nuniform vec2 mWind;\nuniform vec3 mArea;\nuniform sampler2D mPlan;")
      .replace(
        "#include <begin_vertex>",
        `vec2 mOff = (fract(spot.xy - mAt.xy / mAt.z + 0.5) - 0.5) * mAt.z;
vec2 mP = mAt.xy + mOff;
float mSize = (0.55 + 0.9 * spot.w) * (1.0 - smoothstep(0.34, 0.5, length(mOff) / mAt.z));
${bare ? "vec4 mGone = texture2D(mPlan, (mP - mArea.xy) / mArea.z + 0.5);\nmSize *= 1.0 - smoothstep(0.12, 0.4, max(mGone.r, mGone.g));" : ""}
${thick ? `mSize *= ${thick};` : ""}
float mTurn = spot.z * 6.2832;
vec3 transformed = position * mSize;
transformed.xz = mat2(cos(mTurn), sin(mTurn), -sin(mTurn), cos(mTurn)) * transformed.xz;
float mGust = 0.5 + 0.5 * sin(mAt.w * 1.9 - dot(mP, mWind) * 0.42 + spot.z * 1.3) + 0.35 * sin(mAt.w * 5.1 + spot.w * 6.0);
transformed.xz += mWind * mGust * transformed.y * transformed.y * 1.6;
transformed.xz += mP;
${rise ? `transformed.y += ${rise};` : ""}`,
      )
      .replace("#include <color_vertex>", "#include <color_vertex>\nvColor.rgb *= mix(vec3(0.82, 0.92, 0.8), vec3(1.22, 1.1, 0.92), spot.w);");
    // Lit from above on both sides, like the lawn it stands on.
    s.fragmentShader = s.fragmentShader.replace("#include <normal_fragment_begin>", THREE.ShaderChunk.normal_fragment_begin.replace("normal *= faceDirection;", ""));
  };
  m.customProgramCacheKey = () => `meadow ${!!bare} ${thick} ${rise}`;
  const mesh = new THREE.Mesh(g, m);
  mesh.name = "meadow";
  mesh.position.y = y;
  mesh.frustumCulled = false;
  mesh.receiveShadow = true;
  return {
    mesh,
    step(x, z, dt) {
      const v = uniforms.mAt.value;
      v.set(x, z, side, v.w + dt);
    },
  };
}

/* ---------- Roads ---------- */

export interface RoadOptions {
  /** Paved width, kerb to kerb or edge to edge, m. US lanes are 3.6 m (12 ft). */
  width?: number;
  /** Lanes side by side. Two lanes have a double yellow line between them. */
  lanes?: number;
  marks?: boolean;
  /** Height of the paved edges over y = 0, m. The middle lies higher by the crown. They have to clear the land, or it swallows them. */
  lift?: number;
  /** Fall from the middle to the edges, metres for each metre. */
  fall?: number;
  height?(x: number, z: number): number;
  /** Worn concrete in place of asphalt. */
  concrete?: boolean;
  /** Gravel lies beside the concrete, and wheels have carried some of it over the edge. */
  strewn?: boolean;
  closed?: boolean;
}
let asphalt: THREE.MeshStandardMaterial | undefined;
let slab: THREE.MeshStandardMaterial | undefined;
let paint: THREE.MeshStandardMaterial | undefined;
/** Concrete is cast in bays and sawn across every 15 ft. Wheels leave their dirt in two tracks. */
const CAST = /* glsl */ `
{
  vec2 cAt = vCast.xy;
  vec2 cPx = max(fwidth(cAt), vec2(1e-4));
  vec4 cFar = texture2D(gNoise, vGPos.xz * 0.051 + 0.2);
  vec4 cMid = texture2D(gNoise, vGPos.xz * 0.31);
  vec4 cNear = texture2D(gNoise, vGPos.xz * 1.3);
  float cBay = floor(cAt.y / 4.57) * 2.0 + step(0.0, cAt.x) * step(2.5, vCast.z);
  diffuseColor.rgb *= 0.93 + 0.14 * fract(sin(cBay * 12.9898) * 43758.5453) + 0.34 * (cFar.r - 0.5) + 0.24 * (cMid.g - 0.5) + 0.16 * (cNear.b - 0.5);
  float cTrack = exp(-pow((abs(cAt.x) - 0.98) / 0.36, 2.0));
  diffuseColor.rgb *= 1.0 - 0.42 * cTrack * smoothstep(0.32, 0.7, texture2D(gNoise, vec2(cAt.x * 0.9, cAt.y * 0.045)).a);
  // Old leaks of oil and wash water down the middle.
  diffuseColor.rgb *= 1.0 - 0.3 * exp(-cAt.x * cAt.x * 0.9) * smoothstep(0.58, 0.74, cMid.r);
  vec2 cOff = vec2(abs(cAt.x) + 9.0 * step(vCast.z, 2.5), abs(fract(cAt.y / 4.57 + 0.5) - 0.5) * 4.57);
  vec2 cLine = (1.0 - smoothstep(vec2(0.004), max(cPx, vec2(0.012)), cOff)) * min(vec2(1.0), 0.012 / cPx);
  diffuseColor.rgb *= 1.0 - 0.65 * max(cLine.x, cLine.y);
  if (vCast.w > 0.5) {
    float cIn = vCast.z - abs(cAt.x);
    float cReach = 0.12 + 1.5 * smoothstep(0.42, 0.8, 0.6 * cMid.g + 0.4 * cFar.b);
    float cLies = smoothstep(0.32, 0.52, smoothstep(cReach, 0.15 * cReach, cIn) + (cNear.a - 0.5) * 0.9) * step(cIn, 2.0 * cReach);
    float cLoose;
    diffuseColor.rgb = mix(diffuseColor.rgb, cGravel * rolled(vGPos.xz) * stones(vGPos.xz, vGPos.xz, 0.8, cLoose), max(cLies, step(cIn, 0.02)));
  }
}`;
function cast(m: THREE.MeshStandardMaterial) {
  const grimy = m.onBeforeCompile;
  m.onBeforeCompile = (s, r) => {
    grimy.call(m, s, r);
    s.uniforms.cGravel = { value: new THREE.Color(EARTH.gravel.color) };
    s.vertexShader = s.vertexShader.replace("#include <common>", "#include <common>\nattribute vec2 edge;\nvarying vec4 vCast;").replace("#include <begin_vertex>", "#include <begin_vertex>\nvCast = vec4(uv, edge);");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", "#include <common>\nvarying vec4 vCast;\nuniform vec3 cGravel;")
      .replace("void main() {", `${STONES}\nvoid main() {`)
      .replace("float gDirt = max(gMud, gDust);", `float gDirt = max(gMud, gDust);\n${CAST}`);
  };
  m.customProgramCacheKey = () => "cast road";
  return m;
}
/**
 * Asphalt that has lain for years: gray, with its stones showing, cracks across it that a crew has sealed, and an edge that
 * crumbles into a shoulder of gravel. The shoulder frays into the grass. All of it comes round again after 1000/9 m, since
 * the road under a driving truck does, so every step along it is a multiple of 0.009. Where each crack lies is made up.
 */
const COUNTY = /* glsl */ `
float cSeal = 0.0, cLies = 0.0;
{
  float d = vCast.x, s = vCast.y, end = vCast.z, side = d > 0.0 ? 1.0 : -1.0;
  vec2 px = max(fwidth(vCast.xy), vec2(1e-4));
  vec4 wide = texture2D(gNoise, vec2(d * 0.045 + side * 0.3, s * 0.027));
  vec4 mid = texture2D(gNoise, vec2(d * 0.31, s * 0.288));
  vec4 near = texture2D(gNoise, vec2(d * 0.83, s * 0.828));
  vec4 fine = texture2D(gNoise, vec2(d * 3.1, s * 3.105));
  float seen = 1.0 - smoothstep(0.006, 0.05, length(px));
  diffuseColor.rgb *= vec3(1.0, 0.985, 0.95) * (1.95 + 0.7 * (wide.r - 0.5) + 0.4 * (mid.b - 0.5)) * (1.0 + seen * ((fine.b - 0.5) * 0.7 + (near.r - 0.5) * 0.3));
  // Oil between the wheels.
  float lane = abs(d) - 1.8 + (texture2D(gNoise, vec2(s * 0.009, side * 0.21)).r - 0.5) * 0.4;
  diffuseColor.rgb *= 1.0 - 0.3 * exp(-pow(lane / 0.28, 2.0)) * (0.3 + texture2D(gNoise, vec2(side * 0.37, s * 0.018)).g) * (0.5 + mid.g);
  // Cracks across, over one lane or both.
  float across = s * 0.126, no = mod(floor(across), 14.0);
  vec2 dice = fract(sin(vec2(no * 12.9898 + 4.1, no * 78.233 + side * 3.7)) * 43758.5453);
  float bend = (textureLod(gNoise, vec2(d * 0.06, no * 0.37), 0.0).r - 0.5) * 1.6 + (textureLod(gNoise, vec2(d * 0.41, no * 0.61), 0.0).g - 0.5) * 0.24;
  float gap = abs((fract(across) - 0.3 - 0.4 * dice.x) * 7.937 + bend);
  if (dice.x < 0.42 || dice.y < 0.3) cSeal = (1.0 - smoothstep(0.018, 0.018 + px.y, gap)) * min(1.0, 0.034 / px.y);
  float run = abs(d - 0.32 + (textureLod(gNoise, vec2(0.7, s * 0.018), 0.0).r - 0.5) * 0.24 + (textureLod(gNoise, vec2(0.3, s * 0.171), 0.0).g - 0.5) * 0.08);
  cSeal = max(cSeal, (1.0 - smoothstep(0.014, 0.014 + px.x, run)) * min(1.0, 0.028 / px.x) * smoothstep(0.44, 0.5, texture2D(gNoise, vec2(0.11, s * 0.009)).b));
  diffuseColor.rgb = mix(diffuseColor.rgb, vec3(0.022, 0.022, 0.024), cSeal * 0.9);
  // The pavement ends a hand's breadth beyond the white line, where there is room for a shoulder.
  if (end > 4.0) {
    float over = abs(d) - 3.88 + (mid.g - 0.5) * 0.36 + (wide.b - 0.5) * 0.3;
    float loose = smoothstep(-0.9, 0.0, over);
    cLies = max(smoothstep(-px.x - 0.02, px.x + 0.02, over), step(1.02 - 0.42 * loose, near.a * 0.6 + fine.g * 0.5) * step(0.01, loose) * seen);
    diffuseColor.rgb = mix(diffuseColor.rgb, cGravel * 0.8, 0.3 * loose * smoothstep(0.35, 0.7, mid.r));
    diffuseColor.rgb = mix(diffuseColor.rgb, cGravel * (0.42 + 0.34 * fine.b + 0.4 * near.b + 0.26 * near.a) * (0.8 + 0.4 * wide.g), cLies);
    if (abs(d) > end - 0.75 * smoothstep(0.3, 0.75, 0.5 * mid.r + 0.3 * near.g + 0.2 * wide.a)) discard;
  }
}`;
function aged(m: THREE.MeshStandardMaterial) {
  const grimy = m.onBeforeCompile;
  m.onBeforeCompile = (s, r) => {
    grimy.call(m, s, r);
    s.uniforms.cGravel = { value: new THREE.Color(EARTH.gravel.color) };
    s.vertexShader = s.vertexShader.replace("#include <common>", "#include <common>\nattribute vec2 edge;\nvarying vec4 vCast;").replace("#include <begin_vertex>", "#include <begin_vertex>\nvCast = vec4(uv, edge);");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", "#include <common>\nvarying vec4 vCast;\nuniform vec3 cGravel;")
      .replace("float gDirt = max(gMud, gDust);", `float gDirt = max(gMud, gDust);\n${COUNTY}`)
      .replace("roughnessFactor = mix(roughnessFactor, 0.96, gDirt);", "roughnessFactor = mix(mix(roughnessFactor, 0.96, max(gDirt, cLies)), 0.5, cSeal);");
  };
  m.customProgramCacheKey = () => "county road";
  return m;
}
/**
 * Paint on asphalt, which shows through where tires have worn it. What is darker than any paint, as tar is, stays whole. It
 * comes round again after 1000/9 m along z, as the road does.
 */
export function wornPaint(m: THREE.MeshStandardMaterial): THREE.MeshStandardMaterial {
  m.customProgramCacheKey = () => "worn paint";
  m.onBeforeCompile = (s) => {
    s.uniforms.gNoise = { value: noiseTexture() };
    s.vertexShader = s.vertexShader.replace("#include <common>", "#include <common>\nvarying vec2 vRoad;").replace("#include <begin_vertex>", "#include <begin_vertex>\nvRoad = position.xz;");
    s.fragmentShader = s.fragmentShader.replace("#include <common>", "#include <common>\nvarying vec2 vRoad;\nuniform sampler2D gNoise;").replace(
      "#include <color_fragment>",
      `#include <color_fragment>
if (diffuseColor.r > 0.3) {
  float grit = texture2D(gNoise, vRoad * 2.304).r * 0.5 + texture2D(gNoise, vRoad * 0.369).g * 0.5;
  float seen = 1.0 - smoothstep(0.008, 0.045, length(fwidth(vRoad)));
  float gone = mix(0.2, smoothstep(0.5, 0.62, grit), seen) * (0.55 + 0.9 * texture2D(gNoise, vRoad * 0.027).b);
  diffuseColor.rgb = mix(diffuseColor.rgb, vec3(0.1), min(0.9, gone));
}`,
    );
  };
  return m;
}
/**
 * A road along a line of points, with a 2 % crown, wheel paths a little darker and smoother than the rest, and markings of
 * the MUTCD: 4 in lines, and dashes of 10 ft every 40.
 */
export const road = (points: XZ[], o?: RoadOptions) => atOnce(roadInSteps(points, o));
export function* roadInSteps(points: XZ[], o: RoadOptions = {}): Generator<void, THREE.Group> {
  const lanes = o.lanes ?? 2;
  const width = o.width ?? lanes * 3.6 + 1.2;
  const [lift, fall] = [o.lift ?? 0.01, o.fall ?? 0.02];
  const line = new THREE.CatmullRomCurve3(points.map(([x, z]) => new THREE.Vector3(x, 0, z)), o.closed, "centripetal");
  const long = line.getLength();
  const steps = Math.max(2, Math.ceil(long / 1.5));
  const at = line.getSpacedPoints(steps);
  const side = at.map((_, i) => {
    const t = line.getTangentAt(i / steps);
    return new THREE.Vector3(-t.z, 0, t.x);
  });
  const height = (x: number, z: number, across: number) => (o.height?.(x, z) ?? 0) + lift + (width / 2 - Math.abs(across)) * fall;
  /** A strip between two distances from the middle, from one share of the length to another. */
  const strip = function* (from: number, to: number, cols: number, up: number, tone: (across: number, along: number) => number, a = 0, b = steps): Generator<void, THREE.BufferGeometry> {
    const [pos, uv, col, index]: number[][] = [[], [], [], []];
    for (let i = a; i <= b; i++) {
      if (i % 100 === 99) yield;
      for (let k = 0; k <= cols; k++) {
        const d = lerp(from, to, k / cols);
        const [x, z] = [at[i]!.x + side[i]!.x * d, at[i]!.z + side[i]!.z * d];
        pos!.push(x, height(x, z, d) + up, z);
        uv!.push(d, (i / steps) * long);
        const v = tone(d, (i / steps) * long);
        col!.push(v, v, v);
      }
    }
    yield;
    // Where the road runs straight on, one long piece does for many short ones. Off by 4 mm is as good as straight.
    const row = cols + 1;
    const bent = (from: number, to: number) => {
      for (let i = from + 1; i < to; i++)
        for (const k of [0, cols]) {
          const t = (i - from) / (to - from);
          const off = (n: number) => pos![(i * row + k) * 3 + n]! - lerp(pos![(from * row + k) * 3 + n]!, pos![(to * row + k) * 3 + n]!, t);
          if (Math.hypot(off(0), off(1), off(2)) > 0.004) return true;
        }
      return false;
    };
    for (let i = 0; i < b - a; ) {
      let to = i + 1;
      while (to < b - a && to - i < 24 && !bent(i, to + 1)) to++;
      for (let k = 0; k < cols; k++) index!.push(i * row + k, i * row + k + 1, to * row + k, i * row + k + 1, to * row + k + 1, to * row + k);
      i = to;
    }
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.Float32BufferAttribute(pos!, 3));
    g.setAttribute("uv", new THREE.Float32BufferAttribute(uv!, 2));
    g.setAttribute("color", new THREE.Float32BufferAttribute(col!, 3));
    g.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(pos!.length), 3));
    g.setIndex(index!);
    g.computeVertexNormals();
    return still(g);
  };
  asphalt ??= aged(grime(new THREE.MeshStandardMaterial({ color: "#4a4a4b", vertexColors: true, roughness: 0.9, polygonOffset: true, polygonOffsetFactor: -1, polygonOffsetUnits: -1, normalMap: stones(3), normalScale: new THREE.Vector2(0.22, 0.22) }), { mud: "#5f564a", dust: "#8c8577", scale: 0.09, variation: 1 }));
  slab ??= cast(grime(new THREE.MeshStandardMaterial({ color: "#9b978d", vertexColors: true, roughness: 0.9, polygonOffset: true, polygonOffsetFactor: -1, polygonOffsetUnits: -1, normalMap: stones(3), normalScale: new THREE.Vector2(0.15, 0.15) }), { mud: "#6b6356", dust: "#b3ab9c", scale: 0.08, variation: 1 }));
  paint ??= wornPaint(new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.62, polygonOffset: true, polygonOffsetFactor: -3, polygonOffsetUnits: -3 }));
  const group = new THREE.Group();
  group.name = "road";
  const wheels = Array.from({ length: lanes }, (_, i) => (i - (lanes - 1) / 2) * 3.6).flatMap((m) => [m - 0.95, m + 0.95]);
  const worn = (d: number) => 1 - 0.16 * Math.max(...wheels.map((w) => Math.exp(-(((d - w) / 0.35) ** 2))));
  const surface = new THREE.Mesh(yield* strip(-width / 2, width / 2, Math.ceil(width / 0.3), 0, worn), o.concrete ? slab : asphalt);
  surface.geometry.setAttribute("edge", new THREE.BufferAttribute(new Float32Array(surface.geometry.getAttribute("position").count * 2).map((_, i) => (i % 2 ? Number(o.strewn ?? false) : width / 2)), 2));
  surface.receiveShadow = true;
  group.add(surface);
  if (o.marks !== false) {
    const [white, yellow] = [new THREE.Color("#d8d6cc"), new THREE.Color("#d39b1c")];
    const mark = function* (d: number, color: THREE.Color, dashed: boolean): Generator<void> {
      yield;
      const [on, every] = [3.05 / (long / steps), 12.2 / (long / steps)];
      for (let i = 0; i < steps; i += dashed ? every : steps) {
        const g = yield* strip(d - 0.05, d + 0.05, 1, 0.004, () => 1, Math.round(i), Math.min(steps, Math.round(dashed ? i + on : steps)));
        const c = g.getAttribute("color");
        for (let k = 0; k < c.count; k++) c.setXYZ(k, color.r, color.g, color.b);
        const m = new THREE.Mesh(g, paint);
        m.receiveShadow = true;
        group.add(m);
      }
    };
    for (const s of [-1, 1]) yield* mark(s * lanes * 1.8, white, false);
    if (lanes % 2 === 0) for (const s of [-1, 1]) yield* mark(s * 0.11, yellow, false);
    for (let i = 1; i < lanes; i++) if (lanes % 2 || i !== lanes / 2) yield* mark((i - lanes / 2) * 3.6, white, true);
  }
  return group;
}

/* ---------- Trees at a distance ---------- */

/** Places for `makeForest`: a belt of woodland between two distances from the middle, thicker towards the back. */
export function belt(o: { near: number; far: number; count: number; mix: Species[]; seed?: number; /** Skips places where this is false. */ where?(x: number, z: number): boolean; height?(x: number, z: number): number }): Placement[] {
  const r = rng(o.seed ?? 3);
  const out: Placement[] = [];
  for (let tries = 0; out.length < o.count && tries < o.count * 20; tries++) {
    const [a, d] = [r() * Math.PI * 2, lerp(o.near, o.far, r() ** 0.8)];
    const [x, z] = [Math.sin(a) * d, Math.cos(a) * d];
    if (o.where && !o.where(x, z)) continue;
    const species = o.mix[Math.floor(r() * o.mix.length)]!;
    out.push({ species, x, z, y: o.height?.(x, z), height: SPECIES[species].height * lerp(0.7, 1.12, r()), yaw: r() * 6.28 });
  }
  return out;
}
export interface WoodOptions {
  apart: number;
  reach: number;
  mix: Species[];
  seed?: number;
  where(x: number, z: number): boolean;
  /** How deep inside it a place lies, m, if its trunks are to stand in the dark there. */
  inside?(x: number, z: number): number;
  height?(x: number, z: number): number;
  /** Size of the trees against their usual one, least and most. */
  size?: readonly [number, number];
}
/** The share of daylight on a trunk `deep` metres inside a wood in leaf. */
export const gloom = (deep: number) => lerp(1, 0.3, smoothstep(1, 14, deep));
/** A wood: trees on a loose grid with `apart` metres between them, wherever `where` lets them stand. */
export function* woodInSteps(o: WoodOptions): Generator<void, Placement[]> {
  const r = rng(o.seed ?? 3);
  const out: Placement[] = [];
  const [least, most] = o.size ?? [0.72, 1.08];
  for (let i = -Math.ceil(o.reach / o.apart); i * o.apart <= o.reach; i++) {
    for (let k = -Math.ceil(o.reach / o.apart); k * o.apart <= o.reach; k++) {
      const [x, z] = [(i + (r() - 0.5) * 0.9) * o.apart, (k + (r() - 0.5) * 0.9) * o.apart];
      const species = o.mix[Math.floor(r() * o.mix.length)]!;
      const height = SPECIES[species].height * lerp(least, most, r());
      if (Math.hypot(x, z) < o.reach && o.where(x, z)) out.push({ species, x, z, y: o.height?.(x, z), height, yaw: r() * 6.28, ...(o.inside && { dim: gloom(o.inside(x, z)) }) });
    }
    yield;
  }
  return out;
}
export const wood = (o: WoodOptions) => atOnce(woodInSteps(o));
/**
 * The forms of trees that all scenes share: of those that grew with room on every side, and of those from the middle of a
 * wood. To grow one takes far longer than all that is made from it, and each tree stands at a size of its own and turned
 * its own way.
 */
export const [APART, AMONG] = [{ seed: 4, open: true }, { seed: 21, open: false }] as const;
/** What to ask of `makeForest` for a belt nobody comes near. */
export const DISTANT: ForestOptions = { small: true, lod: "far", variants: 2, smooth: true };

/* ---------- Haze ---------- */

/** three.js's own ACES curve, for a color that is drawn after the rest has been through it. */
function developed(c: THREE.Color, exposure: number): THREE.Color {
  const m = (v: number[], ...r: number[][]) => r.map((k) => k[0]! * v[0]! + k[1]! * v[1]! + k[2]! * v[2]!);
  const v = [c.r, c.g, c.b].map((x) => (x * exposure) / 0.6);
  const a = m(v, [0.59719, 0.35458, 0.04823], [0.076, 0.90834, 0.01566], [0.0284, 0.13383, 0.83777]).map((x) => (x * (x + 0.0245786) - 0.000090537) / (x * (0.983729 * x + 0.432951) + 0.238081));
  const [r, g, b] = m(a, [1.60475, -0.53108, -0.07367], [-0.10208, 1.10813, -0.00605], [-0.00327, -0.07276, 1.07602]).map((x) => Math.min(1, Math.max(0, x)));
  return new THREE.Color(r!, g!, b!);
}
const [E, PI] = [Math.E, Math.PI];
const clamp = (v: number, lo = 0, hi = 1) => Math.min(hi, Math.max(lo, v));
/**
 * The light three.js's Sky draws in a direction, worked out here the way its shader does, without the sun's own disc.
 * Asking the graphics card for it would stop everything until the card had caught up.
 */
function skylight(sky: Outdoors["sky"], direction: THREE.Vector3): THREE.Color {
  const u = (sky.material as THREE.ShaderMaterial).uniforms as Record<string, THREE.IUniform>;
  const sun = (u.sunPosition!.value as THREE.Vector3).clone().normalize();
  const sunny = 1000 * Math.max(0, 1 - E ** -((1.6110731556870734 - Math.acos(clamp(sun.y, -1, 1))) / 1.5));
  const fade = 1 - clamp(1 - Math.exp((u.sunPosition!.value as THREE.Vector3).y / 450000));
  const rayleigh = u.rayleigh!.value - (1 - fade);
  const zenith = Math.acos(Math.max(0, direction.y));
  const long = 1 / (Math.cos(zenith) + 0.15 * (93.885 - (zenith * 180) / PI) ** -1.253);
  const cos = direction.dot(sun);
  const air = 0.05968310365946075 * (1 + (cos * 0.5 + 0.5) ** 2);
  const g = u.mieDirectionalG!.value as number;
  const dust = (0.07957747154594767 * (1 - g * g)) / (1 - 2 * g * cos + g * g) ** 1.5;
  const low = clamp((1 - sun.y) ** 5);
  const one = (scatter: number, mie: number, floor: number) => {
    const [r, m] = [scatter * rayleigh, 0.434 * 0.2 * u.turbidity!.value * 10e-18 * mie * u.mieCoefficient!.value];
    const through = Math.exp(-(r * 8400 + m * 1250) * long);
    const share = (sunny * (r * air + m * dust)) / (r + m);
    const seen = (share * (1 - through)) ** 1.5 * (1 + (Math.sqrt(share * through) - 1) * low);
    return ((seen + 0.1 * through) * 0.04 + floor) ** (1 / (1.2 + 1.2 * fade));
  };
  return new THREE.Color(one(5.804542996261093e-6, 1.8399918514433978e14, 0), one(1.3562911419845635e-5, 2.7798023919660528e14, 0.0003), one(3.0265902468824876e-5, 4.0790479543861094e14, 0.00075));
}
/**
 * Fog in the color the sky has at the horizon, so that ground and trees go over into it. `away` is where most of a thing
 * is gone, m. `toward` is the way the camera mostly looks, degrees clockwise from north: the sky near the sun is
 * brighter than behind it, and fog has a single color. It is cheap enough to follow the sun, or the camera, on every
 * frame. `dim` is for a sky that is drawn darker than it shines.
 */
export function haze(scene: THREE.Scene, air: Outdoors, away: number, toward = 0, dim = 1) {
  const c = new THREE.Color(0, 0, 0);
  for (let i = -4; i <= 4; i++) {
    const a = THREE.MathUtils.degToRad(toward + i * 1.1);
    c.add(skylight(air.sky, new THREE.Vector3(Math.sin(a), 0.03, -Math.cos(a)).normalize()).multiplyScalar(1 / 9));
  }
  // Fog is mixed in after tone mapping, so its color has to be tone-mapped already.
  const color = developed(c, air.exposure * dim);
  if (scene.fog instanceof THREE.FogExp2) {
    scene.fog.color.copy(color);
    scene.fog.density = 1.5 / away;
  } else scene.fog = new THREE.FogExp2(color, 1.5 / away);
}
