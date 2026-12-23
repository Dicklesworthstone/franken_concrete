/**
 * What heat does to the look of the kiln: every hot surface glows by its own temperature (Wien's law, squeezed to the range a
 * screen can show), is lit by the flame along the axis, and is hidden from the sky inside the shell. The same patch saws the
 * window of the cutaway out of the turning parts, so the opening stays still while the kiln turns behind it.
 */
import * as THREE from "three";
import { noiseTexture } from "./kit";
import { CUT, KILN } from "./kiln-dims";

/** Points of the temperature curve, evenly spaced from the feed end to the discharge. */
export const STEPS = 25;
/** Temperature of the bed along the kiln, °C: calcined meal at 860, clinker at 1,450 under the flame, 1,340 at the lip. */
export const BED_C = [860, 870, 880, 890, 900, 910, 920, 935, 950, 965, 980, 1000, 1020, 1045, 1075, 1110, 1150, 1205, 1270, 1340, 1405, 1445, 1450, 1415, 1345] as const;

export interface Heat {
  uT: { value: Float32Array };
  /** 0 cold to 1 at working heat. */
  uHeat: { value: number };
  uGlow: { value: number };
  /** Where the flame starts, how long it is, its brightness, and how far its gas has moved. */
  uFlame: { value: THREE.Vector4 };
  /** The angle the kiln has turned. */
  uSpin: { value: number };
  /** Temperature of the steel shell along the kiln, °C, 0 where nobody read it, and how strongly a heat camera's colours show. */
  uShell: { value: Float32Array };
  uScan: { value: number };
}
export const makeHeat = (): Heat => ({
  uT: { value: new Float32Array(BED_C) },
  uHeat: { value: 1 },
  uGlow: { value: 1 },
  uFlame: { value: new THREE.Vector4(KILN.burner.tip, KILN.flame.length, 1, 0) },
  uSpin: { value: 0 },
  uShell: { value: new Float32Array(STEPS) },
  uScan: { value: 0 },
});

/** The opening, drawn in by `inset` metres, so that each layer shows a ledge of the one behind it. */
export function opening(inset: number) {
  const a = inset / (KILN.bore / 2);
  return { from: CUT.from + inset * 1.25, to: CUT.to + 1, a0: CUT.a0 + a, a1: CUT.a1 - a };
}

export interface Hot {
  key: string;
  /** Stands still, so the pattern of what turns has to be found by turning back. */
  still?: boolean;
  /** GLSL that moves an instance after its own matrix: it may change `hP` and `hN`, in the kiln's frame. */
  move?: string;
  /** Sawn away inside the opening, drawn in by this much. */
  window?: number;
  /**
   * GLSL that may set `diffuseColor.rgb`, `warm` (°C), `glowing` (share of the glow that shows), `high` (relief, metres), `rough`, `metal`, `shade` (0 dark to 1 open
   * sky). It can read `vF` (kiln frame), `vR` (the frame that turns), `fN` and `rN` (normals in each), `px` (metres a pixel),
   * `vL` (the shape's own frame).
   */
  body?: string;
  /** GLSL for light the surface gives off on top of its heat. */
  glow?: string;
  /** GLSL declared before main. */
  head?: string;
  uniforms?: Record<string, THREE.IUniform>;
  /** A cut-out test shared with the shadow pass: GLSL that may `discard`. */
  mask?: string;
}

const f = (v: number) => v.toFixed(5);
const VERTEX = `
uniform float uSpin;
varying vec3 vF; varying vec3 vR; varying vec3 vFn; varying vec3 vRn; varying vec3 vL;
vec3 aboutX(vec3 p, float a) { float c = cos(a), s = sin(a); return vec3(p.x, c * p.y - s * p.z, s * p.y + c * p.z); }`;
const place = (still: boolean, move = "") => `
vec4 hP = vec4(position, 1.0); vec3 hN = normal; vL = position;
#ifdef USE_INSTANCING
hP = instanceMatrix * hP; hN = mat3(instanceMatrix) * hN;
#endif
${move}
vF = ${still ? "hP.xyz" : "aboutX(hP.xyz, uSpin)"}; vR = ${still ? "aboutX(hP.xyz, -uSpin)" : "hP.xyz"};
vFn = ${still ? "hN" : "aboutX(hN, uSpin)"}; vRn = ${still ? "aboutX(hN, -uSpin)" : "hN"};`;
const VARY = "varying vec3 vF; varying vec3 vR; varying vec3 vFn; varying vec3 vRn; varying vec3 vL;";
const sawn = (w: number | undefined) => {
  if (w === undefined) return "";
  const o = opening(w);
  return `{ float a = atan(vF.z, vF.y); if (vF.x > ${f(o.from)} && a > ${f(o.a0)} && a < ${f(o.a1)}) discard; }`;
};

export const HEAT_GLSL = `
uniform float uT[${STEPS}]; uniform float uHeat; uniform float uGlow; uniform vec4 uFlame; uniform sampler2D uNoise;
float bedC(float x) {
  float t = clamp(x / ${f(KILN.length)}, 0.0, 1.0) * ${f(STEPS - 1)};
  int i = int(min(floor(t), ${f(STEPS - 2)}));
  return mix(uT[i], uT[i + 1], t - float(i)) * mix(0.25, 1.0, uHeat);
}
vec3 glowOf(float c) {
  float k = 1.0 / 1723.0 - 1.0 / max(c + 273.0, 300.0);
  return uGlow * 1.5 * vec3(1.0, 0.3, 0.045) * exp(vec3(23587.0, 26160.0, 31278.0) * 0.72 * k);
}
float coatOf(float x) { return 0.2 * smoothstep(43.0, 50.0, x) * (1.0 - smoothstep(66.4, 69.6, x)) + 0.012; }
vec3 flameOn(vec3 p, vec3 n) {
  float q = clamp((uFlame.x - p.x) / uFlame.y, 0.08, 0.8);
  vec3 d = vec3(uFlame.x - q * uFlame.y, 0.0, 0.0) - p;
  float r2 = dot(d, d);
  float c = max(0.0, 0.25 + 0.75 * dot(n, d) / sqrt(r2 + 1e-4));
  float beat = 0.86 + 0.28 * texture2D(uNoise, vec2((p.x + uFlame.w) * 0.031, 0.37)).g;
  return vec3(1.0, 0.5, 0.16) * uFlame.z * beat * c * 5.0 / (r2 + 1.2);
}`;

/** Patches a standard material so that it takes part in the heat of the kiln. */
export function hot<M extends THREE.MeshStandardMaterial>(mat: M, heat: Heat, o: Hot): M {
  const uniforms = { ...heat, uNoise: { value: noiseTexture() }, ...o.uniforms };
  mat.name = o.key;
  mat.customProgramCacheKey = () => `kiln:${o.key}`;
  mat.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, uniforms);
    s.vertexShader = s.vertexShader.replace("#include <common>", `#include <common>\n${VERTEX}\n${o.move ? (o.head ?? "") : ""}`).replace("#include <begin_vertex>", `#include <begin_vertex>\n${place(!!o.still, o.move)}`);
    if (o.move)
      s.vertexShader = s.vertexShader
        .replace("#include <project_vertex>", "vec4 mvPosition = modelViewMatrix * hP;\ngl_Position = projectionMatrix * mvPosition;")
        .replace("#include <worldpos_vertex>", "#include <worldpos_vertex>\n#if defined(USE_ENVMAP) || defined(USE_SHADOWMAP)\nworldPosition = modelMatrix * hP;\n#endif");
    s.fragmentShader = s.fragmentShader
      .replace(
        "#include <common>",
        `#include <common>\n${VARY}\n${HEAT_GLSL}\n${o.head ?? ""}
vec3 relief(vec3 n, vec3 v, float h) {
  vec3 x = dFdx(v), y = dFdy(v), a = cross(y, n), b = cross(n, x);
  float d = dot(x, a);
  return normalize(abs(d) * n - sign(d) * (dFdx(h) * a + dFdy(h) * b));
}`,
      )
      .replace(
        "#include <color_fragment>",
        `#include <color_fragment>
${sawn(o.window)}
${o.mask ?? ""}
vec3 fN = normalize(vFn), rN = normalize(vRn);
float px = length(fwidth(vR)) * 0.7;
float warm = 20.0, glowing = 1.0, high = 0.0, rough = roughness, metal = metalness, shade = 1.0;
${o.body ?? ""}`,
      )
      .replace("#include <roughnessmap_fragment>", "#include <roughnessmap_fragment>\nroughnessFactor = rough;")
      .replace("#include <metalnessmap_fragment>", "#include <metalnessmap_fragment>\nmetalnessFactor = metal;")
      .replace("#include <normal_fragment_maps>", "#include <normal_fragment_maps>\nif (high != 0.0) normal = relief(normal, -vViewPosition, high);")
      .replace(
        "#include <emissivemap_fragment>",
        `#include <emissivemap_fragment>
{ float rho = length(vF.yz);
  totalEmissiveRadiance += glowOf(warm) * glowing * uHeat;${o.glow ? `
  totalEmissiveRadiance += ${o.glow};` : ""}
  if (rho < 2.42) totalEmissiveRadiance += diffuseColor.rgb * flameOn(vF, fN) * (1.0 - metal * 0.6); }`,
      )
      .replace("#include <aomap_fragment>", "#include <aomap_fragment>\nreflectedLight.indirectDiffuse *= shade; reflectedLight.indirectSpecular *= shade;");
  };
  return mat;
}
/** The matching shadow pass, for parts with an opening sawn in them: the sun shines in through it. */
export function hotShadow(mesh: THREE.Mesh, heat: Heat, o: Hot) {
  const m = new THREE.MeshDepthMaterial({ depthPacking: THREE.RGBADepthPacking, side: THREE.DoubleSide });
  m.customProgramCacheKey = () => `kiln-shadow:${o.key}`;
  m.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, heat, o.uniforms);
    s.vertexShader = s.vertexShader.replace("#include <common>", `#include <common>\n${VERTEX}`).replace("#include <begin_vertex>", `#include <begin_vertex>\n${place(!!o.still)}`);
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", `#include <common>\n${VARY}\n${o.head ?? ""}`)
      .replace("#include <map_fragment>", `#include <map_fragment>\n${sawn(o.window)}\n${o.mask ?? ""}`);
  };
  mesh.customDepthMaterial = m;
}

/** How open to the sky a point inside the shell is: bright by the opening, dark deep in the tube. */
export const SKYLIGHT = `float skylight(vec3 p, bool open) {
  if (!open) return 0.04;
  float in_ = smoothstep(${f(CUT.from - 3.5)}, ${f(CUT.from + 2.5)}, p.x);
  return mix(0.03, 0.34, in_);
}`;
