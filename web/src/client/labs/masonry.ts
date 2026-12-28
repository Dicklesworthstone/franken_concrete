/**
 * Painted block walls: units of 16 by 8 in laid half over half, joints of 3/8 in tooled hollow, and many coats of paint
 * that have nearly filled the pores of the concrete. No two blocks lie quite in one plane or took the paint alike, so
 * light that grazes the wall shows every one. All of it is worked out where it is seen, so nothing repeats and nothing
 * has to be loaded. The wall's `uv` are meters along it and up from the floor.
 */
import * as THREE from "three";
import { noiseTexture } from "../../models/kit";

export interface Masonry {
  /** The room: half its width along x and its height, m. Corners see less of the light. */
  half: number;
  high: number;
  /** Where cement dust flies, as x and z on the floor. */
  dusty: readonly [x: number, z: number];
  /** Without the pores, which a small screen can't show. */
  light: boolean;
  /** How open the wall behind and, over it, the one on the left are to the light, and where the first of them stands. */
  open: { value: THREE.Texture };
  back: number;
}

const WALL = /* glsl */ `
{
  const vec2 UNIT = vec2(0.4064, 0.2032);
  vec2 wide = fwidth(vWall);
  float pixel = max(wide.x, wide.y);
  vec4 broad = texture2D(uNoise, vWall * 0.37), near = texture2D(uNoise, vWall * vec2(1.7, 1.9) + 0.4);
  float row = floor(vWall.y / UNIT.y);
  vec2 at = vec2(vWall.x / UNIT.x + 0.5 * mod(row, 2.0), vWall.y / UNIT.y);
  vec2 block = floor(at);
  vec3 own = fract(sin(vec3(dot(block, vec2(127.1, 311.7)), dot(block, vec2(269.5, 183.3)), dot(block, vec2(419.2, 371.9)))) * 43758.5453);
  // Meters from the middle of the nearest joints, the upright one and the level one.
  vec2 off = (fract(at) - step(0.5, fract(at))) * UNIT + 0.0022 * (near.rg - 0.5);
  // A joint thinner than a pixel is drawn as wide as one, and as much shallower.
  float broadest = max(0.0052, 0.6 * pixel);
  vec2 dip = exp(-(off * off) / (broadest * broadest)) * (0.0052 / broadest);
  float joint = max(dip.x, dip.y);
  vec2 slope = 2.0 * off / (broadest * broadest) * 0.0034 * dip;
  slope += (own.xy - 0.5) * 0.03 * (1.0 - joint);
  // The coats are thickest in the joints, where a brush leaves more than a roller.
  slope += (near.gb - 0.5) * 0.035;
  float pore = 0.0;
#ifdef PORES
  // Each block has pores of its own, askew to the wall, so that the rows of the picture never show.
  const mat2 ASKEW = 8.6 * mat2(0.829, 0.559, -0.559, 0.829);
  vec2 skin = ASKEW * vWall + own.xy * 9.0;
  vec2 dx = ASKEW * dFdx(vWall), dy = ASKEW * dFdy(vWall);
  float p = textureGrad(uNoise, skin, dx, dy).b;
  float px = textureGrad(uNoise, skin + vec2(0.0045, 0.0), dx, dy).b, py = textureGrad(uNoise, skin + vec2(0.0, 0.0045), dx, dy).b;
  float seen = smoothstep(0.004, 0.001, pixel) * (1.0 - joint);
  pore = smoothstep(0.43, 0.29, p) * seen;
  slope += (vec2(px - p, py - p) * ASKEW / 8.6) * (0.9 + 1.7 * pore) * seen;
#endif
  wSlope = slope;
  vec3 coat = diffuseColor.rgb * (1.0 + 0.07 * (own.z - 0.5) + 0.07 * (broad.r - 0.5));
  coat *= (1.0 - 0.2 * joint) * (1.0 - 0.18 * pore);
  // What a mop splashes, a broom raises and a cart rubs off.
  float low = smoothstep(0.62, 0.0, vWall.y + 0.5 * (broad.g - 0.5) + 0.2 * (near.r - 0.5));
  float cement = smoothstep(2.4, 0.3, distance(vPlace.xz, uDusty)) * smoothstep(1.9, 0.2, vWall.y);
  float specks = smoothstep(0.66, 0.74, texture2D(uNoise, vWall * 3.1 + 0.7).b) * cement;
  coat = mix(coat, vec3(0.36, 0.345, 0.32), clamp(0.3 * low + 0.2 * cement * near.r + 0.55 * specks, 0.0, 0.8));
  float rub = smoothstep(0.71, 0.77, texture2D(uNoise, vWall * vec2(0.8, 8.5) + 0.2).r) * smoothstep(0.5, 0.66, broad.b) * smoothstep(0.12, 0.3, vWall.y) * smoothstep(1.05, 0.7, vWall.y);
  coat *= 1.0 - 0.26 * rub;
  // Corners see less of the room's light: by the floor, by the roof, and where two walls meet.
  float shut = 0.34 * exp(-vWall.y / 0.16) + 0.26 * exp(-(HIGH - vWall.y) / 0.34) + 0.22 * exp(-(HALF - abs(vPlace.x)) / 0.4) * step(abs(vPlace.x), HALF - 0.001);
  // And so does what stands behind something.
  bool behind = abs(vPlace.z - BACK) < 0.01;
  if (behind || vPlace.x < 0.01 - HALF)
    shut = 1.0 - (1.0 - min(shut, 0.6)) * texture2D(uOpen, vec2((behind ? vPlace.x + HALF : vPlace.z - BACK) / (2.0 * HALF), 0.5 * clamp(vPlace.y / HIGH, 0.01, 0.99) + (behind ? 0.0 : 0.5))).r;
  else shut = min(shut, 0.6);
  diffuseColor.rgb = coat * (1.0 - shut);
  wRough = clamp(0.4 + 0.24 * (broad.b - 0.4) + 0.22 * low + 0.3 * specks + 0.16 * pore + 0.1 * (own.x - 0.5), 0.3, 0.95);
}`;

/** The paint of a wall. Two walls of different colors share one program. */
export function blockWall(color: string, o: Masonry): THREE.MeshStandardMaterial {
  const m = new THREE.MeshStandardMaterial({ name: "block wall", color, roughness: 0.5, metalness: 0 });
  const given = `#define HALF ${o.half.toFixed(3)}\n#define HIGH ${o.high.toFixed(3)}\n#define BACK ${o.back.toFixed(3)}\n${o.light ? "" : "#define PORES\n"}`;
  m.customProgramCacheKey = () => `block-wall ${given}`;
  m.onBeforeCompile = (s) => {
    s.uniforms.uNoise = { value: noiseTexture() };
    s.uniforms.uOpen = o.open;
    s.uniforms.uDusty = { value: new THREE.Vector2(...o.dusty) };
    const between = "varying vec2 vWall;\nvarying vec3 vPlace, vAlong, vRise;";
    s.vertexShader = s.vertexShader
      .replace("#include <common>", `#include <common>\n${between}`)
      .replace("#include <begin_vertex>", "#include <begin_vertex>\nvWall = uv;\nvPlace = (modelMatrix * vec4(position, 1.0)).xyz;\nvAlong = normalMatrix * vec3(1.0, 0.0, 0.0);\nvRise = normalMatrix * vec3(0.0, 1.0, 0.0);");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", `#include <common>\n${given}${between}\nuniform sampler2D uNoise, uOpen;\nuniform vec2 uDusty;\nvec2 wSlope;\nfloat wRough;`)
      .replace("#include <color_fragment>", `#include <color_fragment>\n${WALL}`)
      .replace("#include <roughnessmap_fragment>", "float roughnessFactor = wRough;")
      .replace("#include <normal_fragment_maps>", "normal = normalize(normal - wSlope.x * normalize(vAlong) - wSlope.y * normalize(vRise));");
  };
  return m;
}
