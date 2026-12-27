/**
 * What the flat roofs of the town are covered with: felt in rolls about a meter wide, sheet in strips of ten feet, or
 * gravel in tar. Rain stands in the low places and leaves its dirt there. All roofs are one shape. Meters.
 */
import * as THREE from "three";
import { noiseTexture } from "../../models/kit";
import { still } from "../../models/still";

export const COVER = { felt: 0, sheet: 1, gravel: 2 } as const;
export type Cover = keyof typeof COVER;

export class Roofs {
  private readonly pos: number[] = [];
  private readonly col: number[] = [];
  private readonly spot: number[] = [];
  private readonly cover: number[] = [];
  /** A level roof between two corners, `y` up. */
  add(x0: number, z0: number, x1: number, z1: number, y: number, color: THREE.Color, cover: Cover) {
    const [w, d] = [x1 - x0, z1 - z0];
    // Where it stands decides where its puddles are.
    const seed = Math.abs(x0 * 0.137 + z0 * 0.311) % 7;
    for (const [i, k] of [[0, 1], [1, 1], [1, 0], [0, 0]] as const) {
      this.pos.push(x0 + i * w, y, z0 + k * d);
      this.col.push(color.r, color.g, color.b);
      this.spot.push(i * w, k * d);
      this.cover.push(w, d, COVER[cover], seed);
    }
  }
  mesh(parent: THREE.Object3D) {
    const n = this.pos.length / 3;
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.Float32BufferAttribute(this.pos, 3));
    g.setAttribute("normal", new THREE.Float32BufferAttribute(Array.from({ length: n * 3 }, (_, i) => (i % 3 === 1 ? 1 : 0)), 3));
    g.setAttribute("color", new THREE.Float32BufferAttribute(this.col, 3));
    g.setAttribute("spot", new THREE.Float32BufferAttribute(this.spot, 2));
    g.setAttribute("cover", new THREE.Float32BufferAttribute(this.cover, 4));
    g.setIndex(Array.from({ length: n / 4 }, (_, i) => [0, 1, 2, 0, 2, 3].map((k) => i * 4 + k)).flat());
    const mesh = new THREE.Mesh(still(g), roofing());
    mesh.name = "roofs";
    mesh.receiveShadow = true;
    parent.add(mesh);
    return mesh;
  }
}

function roofing() {
  const m = new THREE.MeshStandardMaterial({ name: "roofing", vertexColors: true, roughness: 0.93 });
  m.customProgramCacheKey = () => "roofing";
  m.onBeforeCompile = (s) => {
    s.uniforms.uNoise = { value: noiseTexture() };
    s.vertexShader = s.vertexShader
      .replace("#include <common>", "#include <common>\nattribute vec2 spot;\nattribute vec4 cover;\nvarying vec2 vSpot;\nvarying vec4 vCover;")
      .replace("#include <begin_vertex>", "#include <begin_vertex>\nvSpot = spot;\nvCover = cover;");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", `#include <common>
varying vec2 vSpot;
varying vec4 vCover;
uniform sampler2D uNoise;
// How much of a pixel px wide a line covers that is 2 * thin wide and runs off m from its middle.
float line(float off, float thin, float px) {
  float h = max(thin, .5 * px);
  return thin / h * (1. - smoothstep(h - .5 * px, h + .5 * px, off));
}
float dice(vec2 p) { return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453); }`)
      .replace("#include <color_fragment>", `#include <color_fragment>
{
  vec2 p = vSpot;
  bool felt = vCover.z < .5, gravel = vCover.z > 1.5;
  float seed = vCover.w;
  // The rolls run the long way.
  vec2 q = vCover.x > vCover.y ? p.yx : p;
  vec2 px = max(fwidth(q), vec2(1e-4));
  vec2 at = p + seed * vec2(17.3, 41.7);
  vec4 broad = texture2D(uNoise, at * .019), near = texture2D(uNoise, at * .083), grain = texture2D(uNoise, p * .9);
  vec3 c = diffuseColor.rgb * (.88 + .24 * near.r) * (1. + (gravel ? .7 : .28) * (grain.b - .5));
  if (!gravel) {
    vec2 roll = felt ? vec2(.98, 10.) : vec2(3.05, 30.);
    float row = floor(q.x / roll.x);
    c *= 1. + (felt ? .2 : .05) * (dice(vec2(row, seed)) - .5) * (1. - smoothstep(.3, 1.2, px.x / roll.x));
    float side = abs(fract(q.x / roll.x + .5) - .5) * roll.x;
    float end = abs(fract(q.y / roll.y + row * .37) - .5) * roll.y;
    // Tar squeezed out along the laps of felt; a welded edge on sheet.
    float laps = max(line(side, felt ? .04 : .025, px.x), line(end, felt ? .04 : .025, px.y));
    c *= 1. - (felt ? .5 : .24) * laps;
    // Mended places.
    vec2 cell = floor(p / 5.5) + seed;
    vec2 mid = 1.4 + 2.7 * vec2(dice(cell), dice(cell + 3.1));
    vec2 out2 = abs(p - (floor(p / 5.5) * 5.5) - mid) - (.35 + .7 * vec2(dice(cell + 5.7), dice(cell + 9.2)));
    float soft = max(px.x, px.y);
    float mend = step(dice(cell + 1.7), felt ? .3 : .16) * (1. - smoothstep(-.5 * soft, .5 * soft, max(out2.x, out2.y)));
    c = mix(c, felt ? c * .55 : c * .86, mend);
  }
  // Puddles dry from their edge inward and leave rings.
  float low = .6 * broad.r + .4 * near.g;
  float pond = smoothstep(.53, .57, low), ring = pond * (1. - smoothstep(.57, .61, low));
  c = mix(c, c * vec3(.74, .7, .62), .7 * pond + .3 * ring);
  // Dirt gathers along the parapet, over the strip that seals it.
  float edge = min(min(p.x, vCover.x - p.x), min(p.y, vCover.y - p.y));
  c *= 1. - .3 * exp(-max(edge, 0.) / .8);
  c *= 1. - .3 * line(abs(edge - .3), .025, max(px.x, px.y));
  diffuseColor.rgb = c;
}`);
  };
  return m;
}
