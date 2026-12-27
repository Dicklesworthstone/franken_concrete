/**
 * Water in a clear acrylic cylinder with a scale printed on it, and the sunlight it throws on the ground.
 *
 * What an eye sees in it is followed ray by ray through Snell's and Fresnel's laws: into the water, to the far wall, the
 * surface or the bottom, and out again to what stands around, given as a few plain solids. The sun goes the other way:
 * sun-through.ts sends its rays through the same water and counts where they land, so the shadow with the bright
 * line in it is worked out and not painted. Metres, y up.
 */
import * as THREE from "three";
import type { Amount } from "./cubic";
import { noiseTexture } from "./kit";
import { paper } from "./paper";
import { ACRYLIC, WATER } from "./sun-through";

const TAU = Math.PI * 2;
/** Inner radius, height, wall and base. */
export const VESSEL = { r: 0.25, h: 0.8, wall: 0.006, base: 0.018 } as const;
const GALLON = 0.003785411784;

/** What can be seen through the water and in it, on level ground at height 0. Places are [x, z]. */
export interface Around {
  sun: THREE.Vector3;
  /** The sun's color times its strength. */
  beam: THREE.Color;
  /** The slab: its middle, half its size, and how far it is turned about y. */
  slab: { at: readonly [number, number]; half: readonly [number, number]; turn: number };
  /** A block on it: its middle, half its side, its turn, and how high it is held. */
  block: { at: readonly [number, number]; half: number; turn: number; up: number };
  /** Heaps as cones: x, z, radius, height, and their colors. */
  heaps: THREE.Vector4[];
  tones: THREE.Color[];
}

/** What stands in the way of a ray that has left the water, and how it is lit. `wN` is the page's shared noise. */
const SCENE = (heaps: number) => /* glsl */ `
uniform sampler2D wN;
uniform vec3 wSun, wBeam;
uniform vec4 wSlab, wBlock;
uniform vec4 wTurns;
uniform float wUp;
uniform vec4 wHeap[${heaps}];
uniform vec3 wTone[${heaps}];
float wFresnel(float c, float n) {
  float r0 = (n - 1.0) / (n + 1.0);
  r0 *= r0;
  return r0 + (1.0 - r0) * pow(1.0 - clamp(c, 0.0, 1.0), 5.0);
}
#if defined(USE_ENVMAP) && defined(ENVMAP_TYPE_CUBE_UV)
vec3 wSky(vec3 to, float dull) { return textureCubeUV(envMap, envMapRotation * to, dull).rgb * envMapIntensity; }
#else
vec3 wSky(vec3 to, float dull) { return vec3(0.4); }
#endif
vec3 wLit(vec3 tone, vec3 n) { return tone * (wSky(n, 1.0) + wBeam * max(dot(n, wSun), 0.0) * RECIPROCAL_PI); }
vec2 wInto(vec2 p, vec2 turn) { return vec2(p.x * turn.x - p.y * turn.y, p.x * turn.y + p.y * turn.x); }
vec3 wSeen(vec3 from, vec3 to) {
  float near = 1e4;
  vec3 light = vec3(0.0);
  if (to.y < -1e-4) {
    near = -from.y / to.y;
    vec2 at = from.xz + to.xz * near;
    vec2 q = wInto(at - wSlab.xy, wTurns.xy);
    vec4 broad = texture2D(wN, q * 0.21), fine = texture2D(wN, q * 1.7);
    float on = step(abs(q.x), wSlab.z) * step(abs(q.y), wSlab.w);
    float joint = min(min(abs(q.x), abs(q.y)), min(wSlab.z - abs(q.x), wSlab.w - abs(q.y)));
    vec3 slab = vec3(0.34, 0.325, 0.3) * (0.72 + 0.36 * broad.r + 0.2 * fine.g) * (1.0 - 0.45 * smoothstep(0.02, 0.004, joint));
    vec3 yard = vec3(0.19, 0.17, 0.145) * (0.6 + 0.5 * broad.g + 0.4 * fine.r);
    light = wLit(mix(yard, slab, on), vec3(0.0, 1.0, 0.0));
  } else {
    // Woods stand round the yard.
    float edge = 0.085 + 0.05 * texture2D(wN, vec2(atan(to.x, to.z) * 0.9, 0.3)).r;
    light = mix(wLit(vec3(0.05, 0.066, 0.028), normalize(vec3(-to.x, 0.6, -to.z))) * (0.6 + 0.8 * texture2D(wN, vec2(atan(to.x, to.z) * 3.0, to.y * 3.0)).g), wSky(to, 0.05), smoothstep(edge, edge + 0.012, to.y));
  }
  for (int i = 0; i < ${heaps}; i++) {
    vec4 h = wHeap[i];
    if (h.z < 0.01) continue;
    // A cone: its radius falls evenly to nothing at the top.
    float s = h.z / h.w;
    vec3 o = vec3(from.x - h.x, h.w - from.y, from.z - h.y), t = vec3(to.x, -to.y, to.z);
    float a = dot(t.xz, t.xz) - s * s * t.y * t.y, b = dot(o.xz, t.xz) - s * s * o.y * t.y, c = dot(o.xz, o.xz) - s * s * o.y * o.y;
    float in2 = b * b - a * c;
    if (in2 < 0.0) continue;
    float go = (-b - sqrt(in2)) / a;
    vec3 at = from + to * go;
    if (go < 1e-3 || go > near || at.y < 0.0 || at.y > h.w) continue;
    near = go;
    vec3 n = normalize(vec3(at.x - h.x, s * length(at.xz - h.xy), at.z - h.y));
    light = wLit(wTone[i] * (0.8 + 0.4 * texture2D(wN, at.xz * 2.3).b), n);
  }
  {
    vec2 o = wInto(from.xz - wBlock.xy, wTurns.zw), t = wInto(to.xz, wTurns.zw);
    vec3 p = vec3(o.x, from.y - wUp - wBlock.z, o.y), v = vec3(t.x, to.y, t.y);
    vec3 inv = 1.0 / (v + sign(v) * 1e-6 + 1e-7), first = (-sign(inv) * wBlock.z - p) * inv, last = (sign(inv) * wBlock.z - p) * inv;
    float go = max(first.x, max(first.y, first.z)), end = min(last.x, min(last.y, last.z));
    if (go > 1e-3 && go < end && go < near) {
      vec3 face = go == first.x ? vec3(-sign(v.x), 0.0, 0.0) : go == first.y ? vec3(0.0, -sign(v.y), 0.0) : vec3(0.0, 0.0, -sign(v.z));
      vec2 back = wInto(face.xz, vec2(wTurns.z, -wTurns.w));
      vec3 at = p + v * go;
      light = wLit(vec3(0.36, 0.34, 0.31) * (0.6 + 0.8 * texture2D(wN, (at.xz + at.y) * 1.9).r), vec3(back.x, face.y, back.y));
    }
  }
  return light;
}`;

/** Sends what stands around to a material that uses {@link SCENE}. The numbers are shared, so a change shows at once. */
function lent(o: Around) {
  const [a, b] = [o.slab, o.block];
  return {
    wN: { value: noiseTexture() },
    wSun: { value: o.sun },
    wBeam: { value: o.beam },
    wSlab: { value: new THREE.Vector4(...a.at, ...a.half) },
    wBlock: { value: new THREE.Vector4(...b.at, b.half, 0) },
    wTurns: { value: new THREE.Vector4(Math.cos(a.turn), Math.sin(a.turn), Math.cos(b.turn), Math.sin(b.turn)) },
    wUp: { value: b.up },
    wHeap: { value: o.heaps },
    wTone: { value: o.tones },
  };
}
/** Hands on where a point lies in the vessel and in the world. */
const SENT = (s: { vertexShader: string }) =>
  void (s.vertexShader = s.vertexShader
    .replace("#include <common>", "#include <common>\nvarying vec3 vIn, vWall, vThere, vEye;\nvarying mat3 vWorld;")
    .replace("#include <begin_vertex>", "#include <begin_vertex>\nvIn = position;\nvWall = normal;\nvThere = (modelMatrix * vec4(position, 1.0)).xyz;\nvEye = (inverse(modelMatrix) * vec4(cameraPosition, 1.0)).xyz;\nvWorld = mat3(modelMatrix);"));
const TAKEN = "varying vec3 vIn, vWall, vThere, vEye;\nvarying mat3 vWorld;";

function waterStuff(around: Around, level: { value: number }): THREE.MeshStandardMaterial {
  const m = new THREE.MeshStandardMaterial({ name: "water", color: "#000000", roughness: 0.03 });
  m.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, lent(around), { wLevel: level });
    SENT(s);
    s.fragmentShader = s.fragmentShader
      .replace("#include <lights_physical_pars_fragment>", `#include <lights_physical_pars_fragment>\n${TAKEN}\nuniform float wLevel;\n${SCENE(around.heaps.length)}`)
      .replace("#include <opaque_fragment>", `
{
  const float R = ${VESSEL.r.toFixed(4)};
  vec3 d = normalize(vIn - vEye), n = normalize(vWall);
  float f = wFresnel(-dot(d, n), n.y > 0.5 ? ${WATER.toFixed(3)} : ${ACRYLIC.toFixed(3)});
  vec3 t = refract(d, n, 1.0 / ${WATER.toFixed(3)}), at = vIn, light = vec3(0.0);
  float left = 1.0, run = 0.0;
  for (int i = 0; i < 5; i++) {
    float a = dot(t.xz, t.xz), b = dot(at.xz, t.xz), c = dot(at.xz, at.xz) - R * R;
    float side = a > 1e-6 ? (-b + sqrt(max(0.0, b * b - a * c))) / a : 1e3;
    float cap = t.y > 1e-5 ? (wLevel - at.y) / t.y : t.y < -1e-5 ? -at.y / t.y : 1e3;
    float go = max(0.0, min(side, cap));
    at += t * go;
    run += go;
    // Half a metre of clean water takes a fifth of the red and next to none of the blue.
    vec3 thin = exp(-vec3(0.45, 0.1, 0.06) * run);
    if (cap < side && t.y < 0.0) {
      // The base, and the slab under it.
      light += left * thin * wLit(vec3(0.3, 0.31, 0.3) * (0.9 + 0.2 * texture2D(wN, at.xz * 1.3).r), vec3(0.0, 1.0, 0.0));
      break;
    }
    vec3 wall = cap < side ? vec3(0.0, 1.0, 0.0) : vec3(at.x / R, 0.0, at.z / R);
    vec3 leave = refract(t, -wall, ${WATER.toFixed(3)});
    float back = 1.0;
    if (dot(leave, leave) > 0.5) {
      back = wFresnel(dot(leave, wall), ${WATER.toFixed(3)});
      light += left * (1.0 - back) * thin * wSeen(vThere + vWorld * (at - vIn), vWorld * leave);
    }
    left *= back;
    if (left < 0.02) break;
    t = reflect(t, -wall);
  }
  // Daylight scattered back out of the water itself.
  light += wSky(vec3(0.0, 1.0, 0.0), 0.8) * vec3(0.006, 0.02, 0.024) * (1.0 - exp(-2.6 * run));
  outgoingLight = light * (1.0 - f) + wSeen(vThere, vWorld * reflect(d, n)) * f + reflectedLight.directSpecular;
}
#include <opaque_fragment>`);
  };
  m.customProgramCacheKey = () => `water ${around.heaps.length}`;
  return m;
}
/** The wall where no water stands behind it: all but clear, and a mirror where the eye grazes it. */
function acrylic(around: Around, level: { value: number }): THREE.MeshStandardMaterial {
  const m = new THREE.MeshStandardMaterial({ name: "acrylic", color: "#000000", roughness: 0.05, transparent: true, depthWrite: false, side: THREE.DoubleSide });
  m.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, lent(around), { wLevel: level });
    SENT(s);
    s.fragmentShader = s.fragmentShader
      .replace("#include <lights_physical_pars_fragment>", `#include <lights_physical_pars_fragment>\n${TAKEN}\nuniform float wLevel;\n${SCENE(around.heaps.length)}`)
      .replace("#include <opaque_fragment>", `
{
  vec3 d = normalize(vIn - vEye), n = normalize(vWall);
  if (dot(d, n) > 0.0) n = -n;
  float f = wFresnel(-dot(d, n), ${ACRYLIC.toFixed(3)});
  // Both faces of the wall send light back.
  f = 2.0 * f / (1.0 + f);
  // A little dust and handling, and the wall seen through its own thickness at the sides.
  float film = 0.035 + 0.05 * texture2D(wN, vec2(atan(vIn.x, vIn.z) * 0.7, vIn.y * 1.1)).r + 0.4 * pow(1.0 + dot(d, n), 6.0);
  vec3 dusty = wLit(vec3(0.5, 0.55, 0.55), vWorld * n);
  diffuseColor.a = f + (1.0 - f) * film;
  outgoingLight = (wSeen(vThere, vWorld * reflect(d, n)) * f + dusty * (1.0 - f) * film) / diffuseColor.a + reflectedLight.directSpecular;
  if (vIn.y < wLevel) discard;
}
#include <opaque_fragment>`);
  };
  m.customProgramCacheKey = () => `acrylic ${around.heaps.length}`;
  return m;
}
/** The scale: a mark for every US gallon, a longer one with its number for every five. */
function scale(): THREE.Mesh {
  const { r, h, wall, base } = VESSEL;
  const [wide, high] = [160, 1024];
  const sheet = paper(wide, high);
  const g = sheet.getContext("2d")!;
  g.fillStyle = "#fff";
  g.textBaseline = "middle";
  g.font = "600 40px sans-serif";
  const step = GALLON / (Math.PI * r * r);
  for (let i = 1; i * step < h - 0.02; i++) {
    const y = high * (1 - (i * step) / h);
    const long = i % 5 === 0;
    g.fillRect(0, y - (long ? 2.5 : 1.5), long ? 62 : 34, long ? 5 : 3);
    if (long) g.fillText(String(i), 74, y + 2);
  }
  g.font = "600 26px sans-serif";
  g.fillText("GAL", 74, high * (1 - (5 * step) / h) + 44);
  const print = new THREE.CanvasTexture(sheet);
  print.anisotropy = 8;
  const arc = (wide / high) * (h / (r + wall));
  const g2 = new THREE.CylinderGeometry(r + wall + 0.0006, r + wall + 0.0006, h, 8, 1, true, 0.12, arc).translate(0, base + h / 2, 0);
  const mark = new THREE.Mesh(g2, new THREE.MeshStandardMaterial({ name: "print", color: "#12222b", roughness: 0.6, alphaMap: print, transparent: true, depthWrite: false }));
  mark.renderOrder = 5;
  return mark;
}

/** Water in the cylinder, its surface drawn up 3 mm where it meets the wall. `set` takes cubic metres. The scale looks along +z. */
export function makeWater(volume: number, o: { detail?: "full" | "light"; around: Around }): Amount {
  const seg = o.detail === "light" ? 40 : 96;
  const { r: R, h, wall, base } = VESSEL;
  const group = new THREE.Group();
  const level = { value: 0.5 };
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
  const water = new THREE.Mesh(g, waterStuff(o.around, level));
  water.position.y = base;
  const shell = new THREE.Mesh(new THREE.CylinderGeometry(R + wall, R + wall, h, seg, 1, true).translate(0, h / 2, 0), acrylic(o.around, level));
  shell.position.y = base;
  shell.renderOrder = 4;
  // A cut edge gathers the light that has run up inside the wall.
  const edge = new THREE.MeshStandardMaterial({ name: "acrylic edge", color: "#b9cfcd", roughness: 0.25, envMapIntensity: 1.3 });
  const lip = new THREE.Mesh(new THREE.TorusGeometry(R + wall / 2, wall / 2, 6, seg).rotateX(Math.PI / 2).translate(0, base + h, 0), edge);
  const foot = new THREE.Mesh(new THREE.LatheGeometry([[0, 0], [R + 0.024, 0], [R + 0.026, 0.003], [R + 0.026, base - 0.003], [R + 0.023, base], [R + wall, base]].map(([x, y]) => new THREE.Vector2(x, y)), seg), new THREE.MeshStandardMaterial({ name: "acrylic foot", color: "#8d9c99", roughness: 0.3 }));
  foot.receiveShadow = true;
  group.add(water, shell, lip, foot, scale());
  const set = (v: number) => {
    const y = Math.min(h - 0.01, Math.max(0.001, v / (Math.PI * R * R)));
    level.value = y;
    for (let i = 0; i <= seg; i++) profile.forEach(([q, t], j) => pos.set([Math.sin(angle(i)) * q, t < 1 ? 0 : y + t - 1, Math.cos(angle(i)) * q], (i * n + j) * 3));
    g.getAttribute("position").needsUpdate = true;
    g.computeBoundingSphere();
  };
  set(volume);
  return { group, radius: R + 0.026, height: h + base, set };
}
