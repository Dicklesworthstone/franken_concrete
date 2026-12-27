/**
 * The concrete going into the top deck. Its sloped edge runs across the deck as the share poured grows, covers the bars
 * on the way, and turns from raw heaps to a struck and then a floated face behind. Metres.
 */
import * as THREE from "three";
import { Noise3, grime, smoothstep, v3 } from "./kit";
import { lerp } from "./maths";
import { FORM, FRAME, POUR, depthAt, frontAt, hoseAt, runAt } from "./building-size";

const [L, W] = [FRAME.length / 2, FRAME.width / 2];

/** Boot prints: one in most squares of a loose grid, 30 cm long, each turned its own way. */
const PRINT = /* glsl */ `
float wPrint(vec2 q) {
  vec2 c = floor(q / 0.6);
  vec3 h = fract(sin(vec3(dot(c, vec2(12.99, 78.23)), dot(c, vec2(39.35, 11.14)), dot(c, vec2(73.16, 52.24)))) * 43758.5);
  vec2 d = q - (c + 0.5 + (h.xy - 0.5) * 0.4) * 0.6;
  float a = (h.z - 0.5) * 2.2;
  d = vec2(d.x * cos(a) + d.y * sin(a), d.y * cos(a) - d.x * sin(a));
  return (1.0 - smoothstep(0.7, 1.1, length(vec2(d.x / 0.15, d.y / (0.05 + 0.03 * d.x))))) * step(h.y, 0.75);
}`;
const WET = /* glsl */ `
#include <color_fragment>
vec4 wA = gTri(vGPos * 0.35, vec3(0.0, 1.0, 0.0));
vec4 wB = gTri(vGPos * 2.1 + 0.4, vec3(0.0, 1.0, 0.0));
vec4 wC = gTri(vGPos * 6.0 + 0.7, vec3(0.0, 1.0, 0.0));
float wPx = max(length(fwidth(vGPos)), 1e-5);
float wNear = 1.0 - smoothstep(0.008, 0.045, wPx);
float edge = vBack + (wA.r - 0.5) * 1.3;
float struck = smoothstep(${POUR.struck.toFixed(2)} - 0.25, ${POUR.struck.toFixed(2)} + 0.15, edge);
float floated = smoothstep(${POUR.floated.toFixed(2)} - 0.4, ${POUR.floated.toFixed(2)} + 0.3, edge);
float set = smoothstep(${POUR.floated.toFixed(2)}, 19.0, edge);
/* What is wider than a hand still shows where a stone doesn't. */
float wFar = 1.0 - smoothstep(0.02, 0.09, wPx);
/* Stone and paste in the raw heaps, trodden by the crew; ridges that the straightedge leaves; long low strokes of the float. */
float raw = (wB.b * 0.6 + wC.r * 0.4) * (1.0 - struck);
float trodden = wPrint(vGPos.xz) * (1.0 - struck) * smoothstep(0.5, 1.1, vBack);
float clods = (wB.r - 0.5) * (1.0 - struck);
float ridge = sin((vGPos.x + 0.05 * wA.g) * 62.0) * 0.5 + 0.5;
/* One pull of the straightedge is ten feet wide, one of the float four. Each leaves a thin line of paste at its edge. */
float pull = vGPos.z / 3.05 + 0.1 * wA.g;
float stroke = (vGPos.z + 0.1 * sin(vGPos.x * 0.7)) / 1.22;
float seam = smoothstep(0.03, 0.008, abs(fract(pull) - 0.5)) * struck * (1.0 - floated) + smoothstep(0.045, 0.012, abs(fract(stroke) - 0.5)) * floated * (1.0 - 0.7 * set);
float tone = (fract(sin(floor(pull + 0.5) * 78.2) * 437.6) - 0.5) * struck * (1.0 - floated) + (fract(sin(floor(stroke + 0.5) * 12.99) * 437.6) - 0.5) * floated;
wetH = 0.016 * raw * wNear + 0.05 * clods * wFar - 0.02 * trodden * wFar + 0.0011 * ridge * (0.3 + 0.9 * wA.r) * struck * (1.0 - floated) * wNear + 0.003 * seam * wFar + 0.0014 * wB.b * struck * wNear;
diffuseColor.rgb *= mix(0.66 + 0.4 * raw + 0.7 * clods, 1.0, struck);
diffuseColor.rgb *= 1.0 - 0.3 * trodden;
diffuseColor.rgb *= mix(1.0, 0.95 + 0.1 * ridge, struck * (1.0 - floated) * wNear);
diffuseColor.rgb *= (1.0 + 0.13 * tone) * (1.0 + 0.1 * seam * wFar);
diffuseColor.rgb = mix(diffuseColor.rgb, diffuseColor.rgb * vec3(1.3, 1.29, 1.27), set * (0.65 + 0.7 * (wA.g - 0.3)));
/* Bleed water stands in patches on the struck face before it dries. */
float bleed = smoothstep(0.44, 0.66, wA.g * 0.8 + wB.g * 0.2) * struck * (1.0 - set);
diffuseColor.rgb *= 1.0 - 0.13 * bleed;
wetR = mix(0.7, 0.56, struck) - 0.08 * floated * (1.0 - set) - 0.24 * bleed + 0.3 * set;
`;
let made: THREE.MeshStandardMaterial | undefined;
/** Fresh concrete. It needs `back`, the metres behind the front of the pour, which say how far it has been worked. */
export function wetMaterial(): THREE.MeshStandardMaterial {
  if (made) return made;
  made = grime(new THREE.MeshStandardMaterial({ name: "wet", color: "#8b8982", roughness: 0.55, envMapIntensity: 0.75 }), { mudAmount: 0, dustAmount: 0, variation: 0.5, scale: 0.3 });
  const dirt = made.onBeforeCompile;
  made.onBeforeCompile = (s, r) => {
    dirt.call(made, s, r);
    s.vertexShader = s.vertexShader
      .replace("#include <common>", "#include <common>\nattribute float back;\nvarying float vBack;")
      .replace("#include <begin_vertex>", "#include <begin_vertex>\nvBack = back;");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", `#include <common>\nvarying float vBack;\nfloat wetH;\nfloat wetR;${PRINT}`)
      .replace("#include <clipping_planes_fragment>", `#include <clipping_planes_fragment>\nif (abs(vGPos.x) < ${FRAME.core.x1.toFixed(3)} && vGPos.z < ${FRAME.core.z1.toFixed(3)}) discard;`)
      .replace("#include <color_fragment>", WET)
      .replace("#include <roughnessmap_fragment>", "#include <roughnessmap_fragment>\nroughnessFactor = clamp(wetR + (gB.r - 0.5) * 0.1, 0.18, 1.0);")
      .replace(
        "#include <normal_fragment_maps>",
        `#include <normal_fragment_maps>
{
  vec3 sx = dFdx(-vViewPosition), sy = dFdy(-vViewPosition);
  vec3 r1 = cross(sy, normal), r2 = cross(normal, sx);
  float det = dot(sx, r1) * faceDirection;
  vec3 grad = sign(det) * (dFdx(wetH) * r1 + dFdy(wetH) * r2);
  normal = normalize(abs(det) * normal - grad);
}`,
      );
  };
  made.customProgramCacheKey = () => "building-wet";
  return made;
}

export interface Pour {
  set(poured: number): void;
}
export function pour(parent: THREE.Object3D, fine: boolean): Pour {
  // Rows across the deck; along each row the points crowd towards the front.
  const rows = fine ? 118 : 24;
  const behind: number[] = [];
  if (fine) {
    for (let d = -0.56; d < 1.4; d += 0.055) behind.push(d);
    for (let d = 1.4; d < 4.2; d += 0.2) behind.push(d);
    for (const d of [4.2, 5, 6.5, 8.5, 11, 14, 18, 26]) behind.push(d);
  } else behind.push(-0.56, -0.2, 0.15, 0.5, 1.2, 4, 26);
  const cols = behind.length;
  const n = (rows + 1) * cols;
  const [pos, nrm, back, index] = [new Float32Array(n * 3), new Float32Array(n * 3), new Float32Array(n), [] as number[]];
  for (let j = 0; j < rows; j++)
    for (let i = 0; i + 1 < cols; i++) {
      const o = j * cols + i;
      index.push(o, o + 1, o + cols, o + 1, o + cols + 1, o + cols);
    }
  const g = new THREE.BufferGeometry();
  const at = (name: string, a: Float32Array, size: number) => {
    const b = new THREE.BufferAttribute(a, size).setUsage(THREE.DynamicDrawUsage);
    g.setAttribute(name, b);
    return b;
  };
  const sent = [at("position", pos, 3), at("normal", nrm, 3), at("back", back, 1)];
  g.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(n * 3), 3));
  g.setIndex(index);
  const m = new THREE.Mesh(g, wetMaterial());
  m.frustumCulled = false;
  m.receiveShadow = true;
  parent.add(m);
  const lumps = new Noise3(29);

  let [hx, hz, over] = [0, 0, 0];
  /** Height of the concrete at a point `d` behind the front. Raw concrete stands in low heaps where the hose dropped it. */
  const height = (x: number, z: number, d: number) => {
    const h = depthAt(d);
    if (h <= 0) return 0;
    const raw = (1 - over) * (1 - smoothstep(POUR.struck - 0.8, POUR.struck, d));
    if (raw <= 0) return h;
    const lump = lumps.fbm(x * 1.7, 0.4, z * 1.7, 3);
    const heap = Math.exp(-((x - hx + 0.35) ** 2 + (z - hz) ** 2) / 0.55);
    return h + raw * smoothstep(0, 0.12, h) * (0.085 * lump + 0.015 + 0.11 * heap);
  };
  return {
    set(poured) {
      m.visible = poured > 0.0005;
      if (!m.visible) return;
      const run = runAt(poured);
      [hx, , hz] = hoseAt(poured).at;
      // The last strip has no strip after it, so it is struck and floated while the last few yards go in.
      over = smoothstep(0.955, 1, poured);
      const near = v3();
      for (let j = 0; j <= rows; j++) {
        const z = lerp(-W, W, j / rows);
        const front = frontAt(run, z);
        for (let i = 0; i < cols; i++) {
          const o = j * cols + i;
          const x = Math.min(L, Math.max(-L, front - behind[i]!));
          const d = front - x;
          pos[o * 3] = x;
          pos[o * 3 + 1] = FORM + 0.0015 + height(x, z, d);
          pos[o * 3 + 2] = z;
          back[o] = d + over * (POUR.floated + 1);
          // Slope along x by difference; across, the front turns slowly enough to use its own slope.
          const e = 0.03;
          near.set(-(height(x + e, z, d - e) - height(x - e, z, d + e)) / (2 * e), 1, 0);
          if (d < POUR.struck) {
            const turn = (frontAt(run, z + e) - front) / e;
            near.z = -((height(x, z + e, d + turn * e) - height(x, z, d)) / e);
          }
          near.normalize();
          nrm[o * 3] = near.x;
          nrm[o * 3 + 1] = near.y;
          nrm[o * 3 + 2] = near.z;
        }
      }
      for (const a of sent) a.needsUpdate = true;
    },
  };
}
