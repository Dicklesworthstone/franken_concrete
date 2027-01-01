/**
 * San Antonio at true size, for riding along with a truck: the squares of a kilometre round it, each with its own ground,
 * photograph, buildings and trees from `media/streets`, and the streets of the net that the trucks drive on. Buildings
 * stand on their federal outlines and trees where the near infrared shows them. What a survey doesn't say is ours: the
 * shape of a roof, which side a garage is on, and how a street is marked.
 *
 * A square counts in metres from its south-west corner, east to +x and north to −z.
 */
import * as THREE from "three";
import { slowly } from "../../models/slowly";
import { type Book, type Card, tintOf } from "../../models/tree-cards";
import { type Grove, makeGrove, prepareTrees } from "../../models/trees";
import type { Counts, Town } from "../../records";
import { bring } from "../sure";
import { type Home, type Homes, carsOf, homesInSteps, kindOf, longOf } from "./fleet-homes";
import { M, type Land } from "./fleet-land";
import { OVER } from "./fleet-marks";
import { back, type Net, type Spot, TRACK } from "./fleet-net";
import { type Gate, HALF, setBack, WALK } from "./fleet-rail";
import { abutment, bridgeAt, grade, type Graded, landings, levelAt, type Piece as Bed, pier, readRises, type Rises, span, type Station } from "./fleet-rise";
import { fence, KINDS, WOODS } from "./fleet-round";
import { dyer, makeSward, type Soil } from "./fleet-sward";
import { DOOR, faces, front, HOUSE, NOISE, type P, ROOF, SHOP, TONE, WALL } from "./fleet-walls";
import type { Yard } from "./fleet-yards";
import { clamp, smooth } from "./stage";

/** Metres to a square, dots of its photograph, and steps of its ground, as `data/make.py` cuts them. */
const [SIDE, DOTS, GRADE] = [1000, 160, 20];
const CELL = SIDE / GRADE;
/** So many places to a side say whether it is paved there. */
const PLACES = 250;
/** The road lies this high over the ground's own surface, m, or the two would cut through each other on a slope. */
const LIFT = 0.14;
/** How long the banks round a levelled lot are, m, and how much the way up to it may climb. */
const [BANK, CLIMB] = [9, 0.7];
/** Steps of the ground across one of its cells where a lot is levelled. */
const FINE = 25;
/** Squares are fetched when they come this near, and let go when they are this far, m. */
const [NEAR, FAR] = [560, 1000];
/** Units from the camera at which things begin to go into the haze, and at which there is nothing else. */
const HAZE = [2.2, 5.6] as const;

/** Up to here from the camera trees are modelled in full, and up to there with fewer leaves, m. Beyond they are cards. */
const LEAVES = { mid: 85, far: 175 } as const;

/** Where the squares are, which there are, a bit to each, row by row from the south-west, and where the heights of the roads are. */
declare const STREETS: { folder: string; have: string; rises: string };

/** A site: where its lot opens onto the street, and the size of its slab, m. */
export interface Lot {
  gate: Gate;
  slab: readonly [wide: number, long: number];
}

const PAINTED = [0, 0, 0, 0] as const;
/** How far from the middle of a freeway, a main road and a ramp its outer line runs, m, and its inner one. */
const LINES = [
  [5.55, 1.83],
  [6.85, 3.6],
  [3.2, 1.6],
] as const;
/**
 * Which lines of a road of one kind end where another roadway lies, 0 none, 1 the outer ones and 2 all. `along`: the two
 * run together, as at a ramp, and don't cross. `over`: of two alike this one goes through.
 */
function bared(own: number, other: number, along: boolean, over: boolean): 0 | 1 | 2 {
  if (own === 0) return other === 0 ? (over ? (along ? 1 : 0) : 2) : other === 2 && along ? 1 : 0;
  if (other === 0) return 2;
  if (own === 1) return along ? 1 : 0;
  return along ? (other === 1 ? 2 : 1) : other === 1 || over ? 0 : 2;
}

/** Throws the shadow of what is only partly there: as many of its dots as the share that is. */
function thinned(uIn: THREE.IUniform<number>) {
  const m = new THREE.MeshDepthMaterial({ depthPacking: THREE.RGBADepthPacking });
  const dots = "  if (fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715)))) >= uIn) discard;";
  m.onBeforeCompile = (s) => {
    s.uniforms.uIn = uIn;
    s.fragmentShader = `uniform float uIn;\n${s.fragmentShader.replace("#include <clipping_planes_fragment>", `#include <clipping_planes_fragment>\n${dots}`)}`;
  };
  m.customProgramCacheKey = () => "thinned";
  return m;
}

/** The corners that one street or one crossing gives the road's geometry. */
interface Lines {
  at: number[];
  side: number[];
  road: number[];
  ends: number[];
  /** Which of its painted lines end here: the outer and the inner one on its right, the inner and the outer one on its left. */
  bare: number[];
  index: number[];
}

const VERTEX = `
#include <common>
#include <shadowmap_pars_vertex>
#include <fog_pars_vertex>
varying vec3 vFace, vOwn; varying vec4 vWall;
#ifdef BLOCKS
attribute vec4 aWall;
#endif
#ifdef LAYER
attribute vec2 aSide, aEnds; attribute vec3 aRoad; varying vec4 vRoad; varying vec2 vEnds;
#if LAYER == 2
attribute vec4 aBare; varying vec4 vBare;
#endif
#endif
#ifdef OPENS
varying vec4 vSeen;
#endif
void main() {
  vec3 p = position; vFace = vec3(0.0, 1.0, 0.0); vWall = vec4(0.0);
  #ifdef BLOCKS
  vWall = aWall; vFace = normal;
  #else
  #ifndef LAYER
  vFace = normal;
  #endif
  #endif
  #ifdef LAYER
  // aRoad: across or not, metres along, and the kind of street. aSide: which way its edge lies.
  float wide = aEnds.x < -1.5 ? -aEnds.y : HALF_OF(aRoad.z);
  float w = wide + EXTRA;
  p.xz += aSide * w;
  vRoad = aEnds.x < -1.5 ? vec4(aSide * w, wide, aRoad.z + 10.0) : vec4(aRoad.x * w, aRoad.y, wide, aRoad.z);
  vEnds = aEnds;
  #if LAYER == 2
  vBare = aBare;
  #endif
  #endif
  vOwn = p;
  vec4 worldPosition = modelMatrix * vec4(p, 1.0);
  vec4 mvPosition = modelViewMatrix * vec4(p, 1.0);
  #ifdef OPENS
  vSeen = vec4(mvPosition.xyz, worldPosition.y);
  #endif
  vec3 transformedNormal = normalMatrix * vFace;
  #include <shadowmap_vertex>
  #include <fog_vertex>
  gl_Position = projectionMatrix * mvPosition;
  #ifdef LAYER
  // Only the ground has been drawn before it, and never hides it on a crest.
  gl_Position.z -= 0.0004 * gl_Position.w;
  #endif
}`;
const FRAGMENT = `
#include <common>
#include <packing>
#include <lights_pars_begin>
#include <shadowmap_pars_fragment>
#include <shadowmask_pars_fragment>
#include <fog_pars_fragment>
uniform vec3 uSun, uBeam, uSky; uniform float uNight, uDim, uIn; uniform sampler2D uTile, uPaved;
varying vec3 vFace, vOwn; varying vec4 vWall;
#ifdef LAYER
varying vec4 vRoad; varying vec2 vEnds;
#if LAYER == 2
varying vec4 vBare;
#endif
#endif
#ifdef OPENS
// Where the truck is, seen from the camera, and how high its roof is. What stands before it opens round it.
uniform vec4 uTruck; varying vec4 vSeen;
void open_() {
  if (vSeen.w < uTruck.w) return;
  float t = dot(vSeen.xyz, uTruck.xyz) / dot(uTruck.xyz, uTruck.xyz);
  if (t < 0.0 || t > 1.0) return;
  float off = length(vSeen.xyz - t * uTruck.xyz) / (t * OPEN);
  if (off < 0.82 + 0.18 * fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))))) discard;
}
#endif
${NOISE}
${TONE}
#ifdef BLOCKS
${WALL}
#endif
/** The photograph at a place of this square. */
vec3 seen(vec2 p) { return texture2D(uTile, vec2(p.x + STEP, SIDE + p.y + STEP) / (SIDE + 2.0 * STEP)).rgb; }
vec3 daylight(vec3 tint, vec3 n, float shade) {
  float sun = min(max(dot(n, uSun), 0.0) / max(uSun.y, 0.09), 2.6);
  return tint * (uBeam * sun * shade + shaded(n.y, 1.0)) * uDim;
}
void main() {
  #ifdef OPENS
  open_();
  #endif
  float shade = getShadowMask();
  vec2 p = vOwn.xz;
  float px = max(length(dFdx(p)), length(dFdy(p)));
  vec3 c;
  #if defined(BLOCKS)
  vec3 face = normalize(vFace);
  if (vWall.w >= 4.0 && vWall.w < 5.0) {
    // A roof: metres along the eaves and up from them, and where in the photograph its colour is.
    float id = fract(vWall.w);
    vec2 middle = vec2(floor(vWall.z), -fract(vWall.z) * 1024.0);
    vec3 tint = deepen(seen(middle), 1.0);
    tint = mix(vec3(dot(tint, vec3(0.33))), tint, 0.75) * 0.82;
    float near = smoothstep(0.11, 0.03, px);
    float flat_ = step(0.995, face.y);
    vec2 tab = vec2(vWall.x / 0.32 + 0.5 * mod(floor(vWall.y / 0.143), 2.0), vWall.y / 0.143);
    vec3 shingle = tint * (0.86 + 0.28 * mix(0.5, hash(floor(tab) + id * 50.0), near)) * (1.0 - 0.22 * near * smoothstep(0.24, 0.0, fract(tab.y)));
    vec3 sheet = tint * (0.90 + 0.18 * noise(p * 0.35)) * (1.0 - 0.10 * smoothstep(0.3, 0.1, px) * step(0.95, fract(vWall.x / 3.0)));
    c = daylight(mix(shingle, sheet, flat_), face, shade) + tint * vec3(1.0, 0.5, 0.17) * 0.05 * uNight;
  } else {
    vec3 glow; vec3 stone = wall(vWall, glow);
    float own = max(dot(face, uSun), 0.0) / max(uSun.y, 0.18);
    c = stone * (uBeam * min(own, 1.7) * shade * 0.62 + shaded(0.0, 1.0)) * uDim * 1.7;
    c += stone * vec3(1.0, 0.5, 0.17) * 0.06 * uNight + glow * uNight * 1.1;
  }
  #elif defined(LAYER)
  float kind = mod(vRoad.w, 10.0), round_ = step(9.5, vRoad.w), wide = vRoad.z;
  float x = round_ > 0.5 ? length(vRoad.xy) : abs(vRoad.x), y = vRoad.y;
  float out_ = x - wide;
  vec3 tint = vec3(0.0);
  /** How much of the dot it covers, so that no edge is a staircase. */
  float cover = 1.0;
  float big = step(kind, 0.5), main_ = step(0.5, kind) * step(kind, 1.5), town = step(2.5, kind) * step(kind, 3.5);
  #if LAYER == 0
  if (kind < 0.5 || (kind > 1.5 && kind < 2.5) || kind > 3.5) {
    // A shoulder of gravel that runs out into the grass.
    float soft = max(px, kind > 5.5 ? 0.30 : 0.14);
    cover = smoothstep(soft, -soft, out_ - 0.30 - noise(p * 0.7) - 0.35 * (noise(p * 3.1) - 0.5) + 0.5 * (noise(p * 9.0) - 0.5) * smoothstep(0.2, 0.06, px));
    tint = vec3(0.30, 0.27, 0.22) * (0.75 + 0.5 * noise(p * 6.0));
    // A lot is bare caliche, pressed by wheels and tracks.
    if (kind > 5.5) tint = mix(vec3(0.43, 0.36, 0.26), vec3(0.33, 0.265, 0.18), noise(p * 0.4)) * (0.80 + 0.24 * noise(p * 2.7) + 0.16 * noise(p * 13.0));
  } else {
    cover = clamp((WALK - out_) / max(px, 0.002) + 0.5, 0.0, 1.0);
    // Curb, and a walk of slabs.
    tint = vec3(0.43, 0.415, 0.385) * (0.86 + 0.22 * noise(p * 0.6)) * (0.94 + 0.12 * noise(p * 8.0));
    float slab = round_ > 0.5 ? 0.0 : smoothstep(0.03 + px, 0.01, abs(fract(y / 1.5) - 0.5) * 1.5) * step(0.16, out_);
    float curb = smoothstep(0.05 + px, 0.02, abs(out_ - 0.17));
    tint *= 1.0 - 0.4 * max(slab, curb) * smoothstep(0.25, 0.06, px);
  }
  if (cover < 0.004) discard;
  #elif LAYER == 1
  cover = clamp(0.5 - out_ / max(px, 0.002), 0.0, 1.0);
  if (cover < 0.004 || kind > 5.5) discard;
  float worn = noise(p * 0.11) * 0.6 + noise(p * 0.5) * 0.4, grit = noise(p * 31.0);
  tint = mix(vec3(0.115, 0.113, 0.112), vec3(0.20, 0.196, 0.186), worn);
  tint = mix(tint, vec3(0.30, 0.29, 0.27) * (0.85 + 0.3 * worn), big * 0.75);
  tint *= 0.90 + 0.20 * grit * smoothstep(0.12, 0.03, px);
  // Wheels polish two tracks in every lane, and oil drips between them.
  float lane = kind < 0.5 ? abs(fract((vRoad.x + 1.83) / 3.66) - 0.5) * 3.66 : kind < 1.5 ? abs(x - 5.2) : kind < 2.5 ? x : abs(x - 2.2);
  if (round_ < 0.5) tint *= 1.0 - 0.13 * smoothstep(0.45, 0.1, abs(lane - 0.92)) + 0.02 - 0.10 * smoothstep(0.5, 0.0, lane) * noise(vec2(vRoad.x * 2.0, y * 0.06));
  if (round_ < 0.5) {
    // Cracks go across the road every so often, and along the joints between lanes. A crew has run tar over them.
    float cell = floor(y / 9.0), a = hash(vec2(cell, wide * 7.0)), b = hash(vec2(cell + 31.0, 3.0));
    float over = y - (cell + 0.25 + 0.5 * a) * 9.0 - 0.7 * (noise(vec2(vRoad.x * 0.9, cell * 7.0)) - 0.5) - 0.12 * (noise(vec2(vRoad.x * 5.0, cell)) - 0.5);
    float ends = step(vRoad.x * (a > 0.5 ? 1.0 : -1.0), wide * (b * 2.2 - 0.6));
    float band = 0.045, soft = max(px, 0.02);
    float tar = smoothstep(band + soft, band, abs(over)) * step(0.52, b) * ends;
    float side = vRoad.x - 0.22 * (noise(vec2(y * 0.35, 5.0)) - 0.5) - (main_ > 0.5 ? 3.5 * sign(vRoad.x) : 0.25);
    tar = max(tar, smoothstep(band + soft, band, abs(side)) * step(0.55, noise(vec2(y * 0.045, wide))));
    tint *= 1.0 - 0.42 * (1.0 - big) * tar * min(1.0, 0.09 / soft);
    // A trench that was cut for a pipe and paved again.
    float cut = floor(y / 47.0), at = (cut + 0.2 + 0.6 * hash(vec2(cut, 11.0))) * 47.0;
    vec2 from = vec2(vRoad.x - wide * 0.45 * (hash(vec2(cut, 5.0)) > 0.5 ? 1.0 : -1.0), y - at);
    float patch_ = step(abs(from.x), wide * 0.5) * step(abs(from.y), 0.55 + 1.4 * hash(vec2(cut, 2.0))) * step(0.66, hash(vec2(cut, 23.0)));
    tint = mix(tint, vec3(0.098, 0.097, 0.097) * (0.9 + 0.2 * grit), patch_ * 0.8 * (1.0 - big));
  }
  // A drive is cast, with a joint every three metres.
  if (kind > 4.5) tint = vec3(0.40, 0.385, 0.355) * (0.84 + 0.26 * noise(p * 0.5)) * (0.94 + 0.12 * grit) * (1.0 - 0.4 * smoothstep(0.03 + px, 0.01, abs(fract(y / 3.0) - 0.5) * 3.0));
  // The gutter, which nowhere runs across a street.
  tint = mix(tint, vec3(0.38, 0.365, 0.34), (main_ + town) * (1.0 - round_) * smoothstep(-0.42 - px, -0.38, out_));
  #else
  if (round_ > 0.5 || out_ > 0.0 || kind > 2.5) discard;
  float far_ = min(vEnds.x, vEnds.y), aa = max(px, 0.012), paint = 0.0; vec3 color = vec3(0.62, 0.61, 0.58);
  // Where another roadway lies, the line on this side of the middle ends.
  float outer = step(vRoad.x < 0.0 ? vBare.x : vBare.w, 0.5), inner = step(vRoad.x < 0.0 ? vBare.y : vBare.z, 0.5);
  #define LINE(at, half_) smoothstep(half_ + aa, half_ - aa * 0.5, abs(at))
  if (kind < 0.5) {
    paint = max(LINE(x - 5.55, 0.07) * outer, LINE(x - 1.83, 0.06) * step(fract(y / 12.2), 0.25) * inner);
  } else if (kind < 1.5) {
    if (far_ < 13.0) discard;
    float middle = LINE(x - 0.13, 0.055) * inner;
    paint = max(middle, max(LINE(x - 3.6, 0.055) * step(fract(y / 12.2), 0.25) * inner, LINE(x - 6.85, 0.055) * outer));
    if (middle > 0.0) color = vec3(0.60, 0.40, 0.06);
  } else if (kind < 2.5) {
    if (far_ < 6.0) discard;
    paint = LINE(x - 3.2, 0.06) * outer;
  }
  paint *= 0.55 + 0.45 * smoothstep(0.25, 0.6, noise(p * 2.3) * 0.6 + noise(p * 11.0) * 0.4);
  if (paint < 0.02) discard;
  tint = color;
  cover = paint;
  #endif
  c = daylight(tint, vec3(0.0, 1.0, 0.0), shade);
  // A lamp every sixty metres of a street, on one side of it, and high ones over a freeway.
  vec2 lamp = vec2(vRoad.x - wide * 0.7, (fract(y / 60.0) - 0.5) * 60.0);
  float pool = round_ > 0.5 ? 0.25 : big > 0.5 ? 0.45 + 0.3 * cos(y * 0.105) : exp(-dot(lamp, lamp) * 0.011);
  c += tint * vec3(1.0, 0.62, 0.30) * (0.08 + 1.1 * pool) * uNight;
  #else
  vec3 raw = seen(p);
  c = deepen(raw, 1.0);
  // What is dark in it are the trees and their shade, and what is white the roofs. Both stand here themselves, so of the
  // ground's own light and dark only some is left.
  float lum = max(dot(c, vec3(0.2126, 0.7152, 0.0722)), 0.004);
  c *= pow(0.15 / lum, 0.68);
  // Turf where the photograph is green, and dry ground where it isn't.
  float lush = smoothstep(-0.03, 0.045, c.g - c.r * 1.02);
  // Each grain fades as soon as it is too small to be seen, so that nothing shimmers.
  float g1 = mix(0.5, noise(p * 0.55) * 0.6 + noise(p.yx * 0.93 + 3.0) * 0.4, smoothstep(1.6, 0.4, px));
  float g2 = mix(0.5, noise(p * 2.1 + 7.0), smoothstep(0.42, 0.12, px));
  float g3 = mix(0.5, noise(p * 6.7), smoothstep(0.14, 0.05, px));
  float g4 = mix(0.5, noise(p * vec2(23.0, 19.0)), smoothstep(0.055, 0.018, px));
  float tuft = g1 * 0.22 + g2 * 0.28 + g3 * 0.27 + g4 * 0.23, broad = noise(p * 0.045) * 0.6 + noise(p * 0.13) * 0.4;
  // Lawn: deep between the blades, pale at their tips, with thin places that the summer has burnt.
  vec3 turf = mix(c, vec3(0.105, 0.150, 0.048), 0.55) * mix(vec3(0.42, 0.52, 0.40), vec3(1.62, 1.50, 1.42), smoothstep(0.22, 0.78, tuft));
  float burnt = smoothstep(0.50, 0.72, broad * 0.6 + g1 * 0.4);
  turf = mix(turf, vec3(0.27, 0.22, 0.115) * (0.62 + 0.8 * tuft), burnt * 0.6);
  // Open ground: straw over soil, with weeds in it.
  vec3 straw = mix(c, vec3(0.255, 0.205, 0.120), 0.45), soil = mix(c, vec3(0.205, 0.150, 0.095), 0.45);
  vec3 dry = mix(soil * (0.70 + 0.6 * g3), straw * (0.55 + 0.9 * tuft), smoothstep(0.34, 0.58, tuft * 0.6 + broad * 0.4));
  float weeds = noise(p * 0.21 + 9.0) * 0.45 + noise(p * 0.8) * 0.30 + noise(p * 3.3) * 0.15 + g3 * 0.10;
  dry = mix(dry, vec3(0.135, 0.132, 0.062) * (0.6 + 0.8 * tuft), smoothstep(0.46, 0.80, weeds) * 0.62);
  c = mix(dry, turf, lush) * (0.86 + 0.28 * broad);
  // A car park or a yard is as light as the photograph has it: asphalt where it is dark, and concrete where it isn't.
  float there = texture2D(uPaved, vec2(p.x, SIDE + p.y) / SIDE).r;
  float slope = max(length(vec2(dFdx(there), dFdy(there))), 1e-4);
  if (there > 0.02) {
    float in_ = (there - 0.5) / slope, hard = clamp(in_ + 0.5, 0.0, 1.0);
    // Half of all paved ground is darker than 0.40 in it, and a twentieth each darker than 0.21 and lighter than 0.62.
    float light = dot(raw, vec3(0.2126, 0.7152, 0.0722)), pale = smoothstep(0.38, 0.56, light);
    float grit = mix(0.5, noise(p * 31.0), smoothstep(0.05, 0.02, px));
    vec3 tar = mix(vec3(0.088, 0.088, 0.089), vec3(0.215, 0.210, 0.199), smoothstep(0.16, 0.44, light)) * (0.86 + 0.28 * (broad * 0.6 + g1 * 0.4));
    vec3 cast_ = vec3(0.40, 0.385, 0.355) * (0.82 + 0.28 * broad) * (0.94 + 0.12 * g2);
    vec3 pave = mix(tar, cast_, pale) * (0.90 + 0.20 * grit);
    // Concrete has joints, and asphalt cracks where it was laid in strips. Both are older in some places than in others.
    vec2 slab = abs(fract(p / 4.5) - 0.5) * 4.5;
    pave *= 1.0 - 0.34 * pale * smoothstep(0.02 + px, 0.005, min(slab.x, slab.y)) * smoothstep(0.16, 0.05, px);
    float strip = abs(fract((p.x * 0.8 + p.y * 0.6 + 0.5 * (g1 - 0.5)) / 7.0) - 0.5) * 7.0;
    pave *= 1.0 - 0.30 * (1.0 - pale) * smoothstep(0.03 + px, 0.01, strip) * smoothstep(0.46, 0.56, broad) * smoothstep(0.16, 0.05, px);
    pave *= 1.0 - 0.11 * smoothstep(0.66, 0.90, g2) * smoothstep(0.55, 0.75, g1);
    // A curb runs round it.
    float edge = abs(in_ * px);
    pave = mix(pave, vec3(0.43, 0.415, 0.385), smoothstep(0.15 + px, 0.11, edge) * smoothstep(0.3, 0.08, px));
    c = mix(c, pave, hard);
  }
  c = daylight(c, normalize(vFace), shade) + c * vec3(1.0, 0.55, 0.22) * 0.10 * uNight;
  #endif
  gl_FragColor = vec4(c, uIn);
  #ifdef LAYER
  gl_FragColor.a *= cover;
  #endif
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
  #include <fog_fragment>
}`;

interface Square {
  group: THREE.Group;
  soil: Soil;
  foot(x: number, y: number): number;
  deck: Graded["deck"];
  rise: THREE.IUniform<number>;
  /** Its trees, the mesh of their cards once that is made, and which of these the grove stands in for. */
  cards: Card[];
  /** Where the cars of its houses stand. */
  homes: Home[];
  woods?: THREE.Mesh;
  plant(book: Book): THREE.Mesh;
  out: Set<number>;
  /** How far the trees have grown since they came, 0 to 1, and how much of their height they have. */
  grown: number;
  tall: THREE.IUniform<number>;
  /** How far it has come in, 0 to 1. */
  shown: number;
  uIn: THREE.IUniform<number>;
  /** Has its buildings throw as much of a shadow as there is of them. */
  cast(): void;
  dispose(): void;
}

/** How far round the truck what stands before it opens or, if it is a tree, goes thin, and how high over its wheels, m. It is 4 m high itself. */
const [OPEN, ABOVE] = [7.5, 4.3];

export interface Ride {
  readonly group: THREE.Group;
  /** Brings what lies round a place, in metres, and lets go of what doesn't. With no place it lets go of everything. */
  near(x?: number, y?: number): void;
  /** Whether the ground there is up. */
  ready(x: number, y: number): boolean;
  /** Height of the road there in units of the map, or nothing where no square is up. Where a bridge crosses, of what is nearer to the height `near`. */
  at(X: number, Z: number, near?: number): number | undefined;
  /** The height in units of the map of a road that lies so many metres up. */
  level(z: number): number;
  /** How high the roads run, once that is known. */
  readonly rises: Rises;
  /** Puts the ground at a place, or the road there that lies `z` metres up, at a height in units of the map. */
  land(x: number, y: number, top: number, z?: number): void;
  /** From 0 to 1, how much of it is to be seen instead of the map, and whether that is all there is to see. */
  shown: number;
  readonly alone: boolean;
  /**
   * Moves its squares on, with the sky and the haze as they are at this hour round the camera, and opens what stands before
   * the truck. `aloft` says how many times as far off as here the haze lies: it goes up with a camera that leaves for the city.
   */
  step(s: number, camera: THREE.PerspectiveCamera, exposure: number, truck: { x: number; y: number; z: number }, aloft: number): void;
  /** Called when a square has come up. */
  onUp?: () => void;
}

/** What the renderer makes of a light, so that the haze is of one colour with what goes into it. */
const filmic = (c: THREE.Color, exposure: number) => {
  const [r, g, b] = [c.r, c.g, c.b].map((v) => (v * exposure) / 0.6) as [number, number, number];
  const fit = (v: number) => (v * (v + 0.0245786) - 0.000090537) / (v * (0.983729 * v + 0.432951) + 0.238081);
  const [x, y, z] = [fit(0.59719 * r + 0.35458 * g + 0.04823 * b), fit(0.076 * r + 0.90834 * g + 0.01566 * b), fit(0.0284 * r + 0.13383 * g + 0.83777 * b)];
  return c.setRGB(clamp(1.60475 * x - 0.53108 * y - 0.07367 * z), clamp(-0.10208 * x + 1.10813 * y - 0.00605 * z), clamp(-0.00327 * x - 0.07276 * y + 1.07602 * z));
};

export function makeRide(town: Town, net: Net, land: Land, yards: Yard[], ways: Spot[][], lots: () => Lot[], fog: THREE.Fog, book: () => Promise<Book>, prepare: (o: THREE.Object3D) => Promise<unknown>, light: boolean, counts: Counts, minute: () => number): Ride {
  const [wide, tall] = [town.wide / SIDE, town.tall / SIDE];
  const have = Uint8Array.from(atob(STREETS.have), (c) => c.charCodeAt(0));
  const there = (i: number, j: number) => i >= 0 && j >= 0 && i < wide && j < tall && ((have[(j * wide + i) >> 3]! >> ((j * wide + i) & 7)) & 1) === 1;
  const group = new THREE.Group();
  group.scale.setScalar(M);
  /**
   * The sky, which is all haze from the horizon down. It stands behind the map, so that this is what shows wherever a
   * square isn't up yet. Once all of them are, a veil of the same haze is drawn over the map, and takes its place.
   */
  const dome = (order: number) => {
    const m = new THREE.Mesh(
      new THREE.SphereGeometry(HAZE[1], 24, 16),
      new THREE.ShaderMaterial({
        ...OVER,
        name: "ride sky",
        side: THREE.BackSide,
        depthTest: false,
        depthWrite: false,
        uniforms: { uLow, uHigh, uIn: { value: 0 } },
        vertexShader: "varying vec3 vWay; void main() { vWay = position; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }",
        fragmentShader: "uniform vec3 uLow, uHigh; uniform float uIn; varying vec3 vWay;\nvoid main() { gl_FragColor = vec4(mix(uLow, uHigh, smoothstep(0.0, 0.5, normalize(vWay).y)), uIn); }",
      }),
    );
    m.renderOrder = order;
    m.frustumCulled = false;
    return m;
  };
  const [uLow, uHigh] = [{ value: new THREE.Color() }, { value: new THREE.Color() }];
  const [sky, veil] = [dome(-30), dome(-10)];
  const all = new THREE.Group().add(sky, veil, group);

  /* ---------- Which streets run through each square ---------- */
  let through: Map<number, number[]> | undefined;
  /** How high the roads run that leave the ground. */
  let heights_: Rises = new Map();
  function* sort(): Generator<void, Map<number, number[]>> {
    const map = new Map<number, number[]>();
    for (let i = 0; i < net.from.length; i++) {
      const [a, b] = [net.from[i]!, net.to[i]!];
      let [x0, x1, y0, y1] = [Math.min(net.x[a]!, net.x[b]!), Math.max(net.x[a]!, net.x[b]!), Math.min(net.y[a]!, net.y[b]!), Math.max(net.y[a]!, net.y[b]!)];
      for (let k = net.bend[i]!; k < net.bend[i + 1]!; k += 2) {
        [x0, x1] = [Math.min(x0, net.bends[k]!), Math.max(x1, net.bends[k]!)];
        [y0, y1] = [Math.min(y0, net.bends[k + 1]!), Math.max(y1, net.bends[k + 1]!)];
      }
      for (let j = Math.floor((y0 - town.y - 45) / SIDE); j <= Math.floor((y1 - town.y + 45) / SIDE); j++)
        for (let q = Math.floor((x0 - town.x - 45) / SIDE); q <= Math.floor((x1 - town.x + 45) / SIDE); q++) {
          const key = j * 1000 + q;
          const list = map.get(key);
          if (list) list.push(i);
          else map.set(key, [i]);
        }
      if (i % 6000 === 0) yield;
    }
    return map;
  }
  /** How many streets meet at each place. */
  const meet = new Uint8Array(net.x.length);
  for (const end of [net.from, net.to]) for (const a of end) meet[a]!++;

  /* ---------- What it is drawn with ---------- */
  /** The truck as the camera sees it, and in the last number how high things must be to stand before it. */
  const at_ = new THREE.Vector3();
  const uTruck = { value: new THREE.Vector4(0, 0, -1, 1e9) };
  const paint = (name: string, defines: Record<string, string | number>, own: Record<string, THREE.IUniform>, more: THREE.ShaderMaterialParameters = {}) =>
    new THREE.ShaderMaterial({
      name: `ride ${name}`,
      lights: true,
      fog: true,
      defines: { SIDE: SIDE.toFixed(1), STEP: (SIDE / DOTS).toFixed(4), WALK: WALK.toFixed(2), OPEN: (OPEN * M).toFixed(4), ...("BLOCKS" in defines || defines.LAYER ? { OPENS: 1 } : {}), ...defines },
      uniforms: { ...THREE.UniformsUtils.clone(THREE.UniformsLib.lights), ...THREE.UniformsUtils.clone(THREE.UniformsLib.fog), uSun: land.sky.uSun, uBeam: land.sky.uBeam, uSky: land.sky.uSky, uNight: land.sky.uNight, uDim: land.sky.uDim, uTruck, ...own },
      vertexShader: VERTEX,
      fragmentShader: FRAGMENT,
      ...more,
    });
  const halves = `(k < 0.5 ? ${HALF[0]!.toFixed(1)} : k < 1.5 ? ${HALF[1]!.toFixed(1)} : k < 2.5 ? ${HALF[2]!.toFixed(1)} : k < 4.5 ? ${HALF[3]!.toFixed(1)} : ${HALF[6]!.toFixed(1)})`;
  /** They lie on the ground without hiding one another, whichever is drawn first. */
  // With a blend of its own a layer goes over the one below and still keeps its turn among what is opaque.
  const laid = { ...OVER, depthWrite: false, side: THREE.DoubleSide } as const;
  const layers = (own: Record<string, THREE.IUniform>) => [0, 1, 2].map((n) => paint(`road ${n}`, { LAYER: n, EXTRA: n ? "0.0" : (WALK + 0.1).toFixed(2), "HALF_OF(k)": halves }, own, laid));

  /* ---------- One square ---------- */
  const yards_ = town.plants.map(([, , x, y], i) => ({ x: x + yards[i]!.x, y: y + yards[i]!.y, off: fence((yards[i]!.turn * Math.PI) / 180), out: [[x + yards[i]!.x, y + yards[i]!.y], ...ways[i]!] as [number, number][], bare: (yards[i]!.bare ?? []).map(([dx, dy, r]) => [x + dx, y + dy, r] as const) }));
  /** How far a place is from the line between two others. */
  const from = (x: number, y: number, [ax, ay]: readonly [number, number], [bx, by]: readonly [number, number]) => {
    const f = clamp(((x - ax) * (bx - ax) + (y - ay) * (by - ay)) / ((bx - ax) ** 2 + (by - ay) ** 2 || 1));
    return Math.hypot(ax + (bx - ax) * f - x, ay + (by - ay) * f - y);
  };
  /** Whether a place lies within `room` of a yard, of the bare ground before it or of the way out of it. */
  const taken = (o: (typeof yards_)[number], x: number, y: number, room: number) => o.off(x - o.x, o.y - y) < room || o.bare.some(([bx, by, r]) => Math.hypot(x - bx, y - by) < r + room) || o.out.some((b, k) => k > 0 && from(x, y, o.out[k - 1]!, b) < room + 3);
  /** The middle of a lot's slab. */
  const middle = ({ gate, slab }: Lot): [number, number] => [gate.x + gate.dx * setBack(gate, slab[1]), gate.y + gate.dy * setBack(gate, slab[1])];
  /** The same for a lot and the track that leads to it. */
  const cleared = (o: Lot, x: number, y: number, room: number) => {
    const at = middle(o);
    const { gate, slab } = o;
    return Math.hypot(at[0] - x, at[1] - y) < Math.hypot(...slab) / 2 + 9 + room || from(x, y, [gate.x, gate.y], at) < 13 + room || (gate.track !== undefined && from(x, y, gate.track, gate.rest[0]!) < 5 + room);
  };

  function* build(i: number, j: number, bytes: Uint8Array, picture: THREE.Texture, dots: ImageData | undefined): Generator<void, Square> {
    const [west, south] = [town.x + i * SIDE, town.y + j * SIDE];
    const inside = (x: number, y: number) => x > west - 80 && x < west + SIDE + 80 && y > south - 80 && y < south + SIDE + 80;
    const own_ = yards_.filter((o) => Math.abs(o.x - west - 500) < 800 && Math.abs(o.y - south - 500) < 800);
    // A track can be long, and come from squares away.
    const sites = lots().filter((o) => inside(...middle(o)) || (o.gate.track && inside(...o.gate.track)));
    let p = 0;
    const next = () => {
      let [n, power] = [0, 1];
      for (;;) {
        const b = bytes[p++]!;
        n += (b & 127) * power;
        if (b < 128) return n;
        power *= 128;
      }
    };
    const sizes = [next(), next(), next(), next(), next()] as const;
    p += sizes[0];
    let end = p + sizes[1];

    /* Ground. */
    const n = GRADE + 1;
    const heights = new Float32Array(n * n);
    for (let k = 0, h = 0; p < end; k++) heights[k] = (h = k ? h + back(next()) : next()) / 10;
    /** Height of the ground as it was surveyed, on the triangles that are drawn. */
    const raw = (x: number, y: number) => {
      const [a, b] = [clamp(x / CELL, 0, GRADE - 1e-4), clamp(y / CELL, 0, GRADE - 1e-4)];
      const [q, r] = [Math.floor(a), Math.floor(b)];
      const [f, g, k] = [a - q, b - r, r * n + q];
      return f + g < 1 ? heights[k]! * (1 - f - g) + heights[k + 1]! * f + heights[k + n]! * g : heights[k + n + 1]! * (f + g - 1) + heights[k + 1]! * (1 - g) + heights[k + n]! * (1 - f);
    };
    /* The roads: their lines, their heights, and the ground that is graded to them. */
    /** What is drawn later lies on top: small streets, main roads, ramps, and then the freeways that cross over them. */
    const rank = (kind: number) => [3, 1, 2, 0, 0][kind]!;
    const mine = [...(through!.get(j * 1000 + i) ?? [])].sort((a, b) => rank(net.kind[a]!) - rank(net.kind[b]!));
    const lines = mine.map((s) => {
      let line: [number, number][] = [[net.x[net.from[s]!]! - west, net.y[net.from[s]!]! - south]];
      for (let k = net.bend[s]!; k < net.bend[s + 1]!; k += 2) line.push([net.bends[k]! - west, net.bends[k + 1]! - south]);
      line.push([net.x[net.to[s]!]! - west, net.y[net.to[s]!]! - south]);
      // The record's bends are corners. Cut twice they are curves.
      for (let turn = 0; turn < 2 && line.length > 2; turn++) {
        const soft: [number, number][] = [line[0]!];
        for (let k = 0; k < line.length - 1; k++) {
          const [[ax, ay], [bx, by]] = [line[k]!, line[k + 1]!];
          if (k) soft.push([ax * 0.75 + bx * 0.25, ay * 0.75 + by * 0.25]);
          if (k < line.length - 2) soft.push([ax * 0.25 + bx * 0.75, ay * 0.25 + by * 0.75]);
        }
        soft.push(line.at(-1)!);
        line = soft;
      }
      return line;
    });
    const beds: Bed[] = [];
    mine.forEach((s, m) => {
      if (net.kind[s] === 4) return;
      const own = heights_.get(s);
      const line = lines[m]!;
      const gone = [0];
      for (let k = 1; k < line.length; k++) gone.push(gone[k - 1]! + Math.hypot(line[k]![0] - line[k - 1]![0], line[k]![1] - line[k - 1]![1]));
      const long = gone.at(-1)!;
      const n = own ? own.z.length - 1 : Math.max(1, Math.ceil(long / 25));
      let [was, k] = [line[0]!, 1];
      for (let q = 1; q <= n; q++) {
        while (k < line.length - 1 && gone[k]! < (long * q) / n) k++;
        const f = clamp(((long * q) / n - gone[k - 1]!) / (gone[k]! - gone[k - 1]! || 1));
        const now: [number, number] = [line[k - 1]![0] + (line[k]![0] - line[k - 1]![0]) * f, line[k - 1]![1] + (line[k]![1] - line[k - 1]![1]) * f];
        const d = Math.hypot(now[0] - was[0], now[1] - was[1]);
        if (d > 0.01 && Math.max(was[0], now[0]) > -60 && Math.min(was[0], now[0]) < SIDE + 60 && Math.max(was[1], now[1]) > -60 && Math.min(was[1], now[1]) < SIDE + 60)
          beds.push({ road: s, x: was[0], y: was[1], dx: (now[0] - was[0]) / d, dy: (now[1] - was[1]) / d, long: d, za: own ? own.z[q - 1]! : raw(...was), zb: own ? own.z[q]! : raw(...now), half: HALF[net.kind[s]!]!, bridge: own ? (own.bridge[q - 1]! | own.bridge[q]!) === 1 : false, known: own !== undefined });
        was = now;
      }
    });
    const graded = grade(beds, raw, CELL);
    yield;
    /* A builder levels the lot first: the ground under the slab, and before it where the trucks stand. Banks run out round it. */
    const levels = sites.flatMap((o) => {
      const [x, y] = [middle(o)[0] - west, middle(o)[1] - south];
      if (x < 0 || x >= SIDE || y < 0 || y >= SIDE) return [];
      const { gate, slab } = o;
      const street = raw(gate.x - west, gate.y - south);
      const long = slab[1] / 2;
      return [{ x, y, dx: gate.dx, dy: gate.dy, a: Math.max(slab[0] / 2 + 6, 13), b: long + 3, front: Math.min(long + 19, setBack(gate, slab[1]) - HALF[gate.kind]! - WALK - BANK / 1.6), top: clamp(raw(x, y), street - CLIMB, street + CLIMB) }];
    });
    /** Height at a place of this square. */
    const foot = (x: number, y: number) => {
      let h = raw(x, y);
      for (const o of levels) {
        const [u, v] = [x - o.x, y - o.y];
        const z = -(u * o.dx + v * o.dy);
        const off = Math.hypot(Math.max(0, Math.abs(u * o.dy - v * o.dx) - o.a), z > o.front ? (z - o.front) * 1.6 : Math.max(0, -z - o.b));
        // The next square knows nothing of it, so it ends before that.
        if (off < BANK) h += (o.top - h) * smooth(1 - off / BANK) * smooth(clamp(Math.min(x, y, SIDE - x, SIDE - y) / 8));
      }
      return graded.foot(x, y, h);
    };
    const pos: number[] = [];
    for (let r = 0; r < n; r++) for (let q = 0; q < n; q++) pos.push(q * CELL, heights[r * n + q]!, -r * CELL);
    const index: number[] = [];
    const cell_ = (k: number, up: number) => index.push(k, k + 1, k + up, k + 1, k + up + 1, k + up);
    const moved: [q: number, r: number][] = [];
    for (let r = 0; r < GRADE; r++) for (let q = 0; q < GRADE; q++) {
      const near = graded.moved(q, r) || levels.some((o) => Math.max(Math.abs(o.x - (q + 0.5) * CELL), Math.abs(o.y - (r + 0.5) * CELL)) < CELL / 2 + Math.hypot(o.a, o.front) + BANK);
      if (near) moved.push([q, r]);
      else cell_(r * n + q, n);
    }
    const floor = new THREE.BufferGeometry();
    {
      const whole = new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
      const all: number[] = [];
      for (let r = 0; r < GRADE; r++) for (let q = 0; q < GRADE; q++) {
        const k = r * n + q;
        all.push(k, k + 1, k + n, k + 1, k + n + 1, k + n);
      }
      whole.setIndex(all);
      whole.computeVertexNormals();
      const nrm = Array.from(whole.getAttribute("normal").array);
      // Levelled and graded cells have a finer mesh of their own, whose edges lie on those of their neighbours.
      const [feet, lifts, span_] = [new Float32Array((FINE + 3) ** 2), new Float32Array((FINE + 3) ** 2), (2 * CELL) / FINE];
      for (const [count, [q, r]] of moved.entries()) {
        if (count % 3 === 2) yield;
        const first = pos.length / 3;
        const corner = [r * n + q, r * n + q + 1, (r + 1) * n + q, (r + 1) * n + q + 1].map((k) => [nrm[k * 3]!, nrm[k * 3 + 1]!, nrm[k * 3 + 2]!] as const);
        // One step over on every side, since a place leans the way that its neighbours lie.
        const wide = FINE + 3;
        for (let j = -1; j <= FINE + 1; j++) for (let i = -1; i <= FINE + 1; i++) {
          const [x, y] = [(q + i / FINE) * CELL, (r + j / FINE) * CELL];
          const [k, own] = [(j + 1) * wide + i + 1, raw(x, y)];
          lifts[k] = (feet[k] = foot(x, y)) - own;
        }
        for (let j = 0; j <= FINE; j++) for (let i = 0; i <= FINE; i++) {
          const [f, g, k] = [i / FINE, j / FINE, (j + 1) * wide + i + 1];
          const [x, y] = [(q + f) * CELL, (r + g) * CELL];
          pos.push(x, feet[k]!, -y);
          const [ex, ey] = [(lifts[k + 1]! - lifts[k - 1]!) / span_, (lifts[k + wide]! - lifts[k - wide]!) / span_];
          const m = [0, 1, 2].map((k) => (corner[0]![k]! * (1 - f) + corner[1]![k]! * f) * (1 - g) + (corner[2]![k]! * (1 - f) + corner[3]![k]! * f) * g) as [number, number, number];
          const [nx, nz] = [m[0] / m[1] - ex, m[2] / m[1] + ey];
          const long = Math.hypot(nx, 1, nz);
          nrm.push(nx / long, 1 / long, nz / long);
        }
        for (let j = 0; j < FINE; j++) for (let i = 0; i < FINE; i++) cell_(first + j * (FINE + 1) + i, FINE + 1);
      }
      floor.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
      floor.setAttribute("normal", new THREE.Float32BufferAttribute(nrm, 3));
      floor.setIndex(index);
    }
    yield;

    /* Streets. */
    const [roads_, high_]: [Lines, Lines] = [{ at: [], side: [], road: [], ends: [], bare: [], index: [] }, { at: [], side: [], road: [], ends: [], bare: [], index: [] }];
    /** `z` is the road's own height, if it has one. On a bridge there is nothing else. */
    const corner = (x: number, y: number, sx: number, sy: number, road: readonly [number, number, number], ends: readonly [number, number], w: number, bare: readonly number[] = PAINTED, z?: number, l = roads_) => {
      l.at.push(x, (z !== undefined && l === high_ ? z : Math.max(z ?? -1e9, foot(x + sx * w, y + sy * w))) + LIFT, -y);
      l.side.push(sx, -sy);
      l.road.push(...road);
      l.ends.push(...ends);
      l.bare.push(...bare);
    };
    /** Where the streets of this square run, every few metres: for the houses to face, and for what must not stand on them. */
    const runs = new Map<number, [x: number, y: number, half: number, toX: number, toY: number][]>();
    /** Points down the middle of the drives, every 2 m, by the same cells. */
    const drives = new Map<number, [x: number, y: number][]>();
    const homes: Home[] = [];
    const cell = (x: number, y: number) => Math.floor(y / 25 + 40) * 1000 + Math.floor(x / 25 + 40);
    /** Ends and crossings with the widest street that meets there. */
    const nodes = new Map<number, number>();
    /** A disc of road, or of whatever lies beside it, that follows the ground in `n` steps. */
    const disc = (x: number, y: number, r: number, kind: number, n = 1, z?: number) => {
      const l = z === undefined ? roads_ : high_;
      const at = l.at.length / 3;
      for (let j = 0; j <= n; j++) for (let i = 0; i <= n; i++) corner(x, y, (2 * i) / n - 1, (2 * j) / n - 1, [0, 0, kind], [-2, -r], r, PAINTED, z, l);
      for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) {
        const k = at + j * (n + 1) + i;
        l.index.push(k, k + 1, k + n + 2, k, k + n + 2, k + n + 1);
      }
    };
    /** The roadways of freeways, main roads and ramps in pieces of up to 25 m, by where their middles are. */
    interface Piece {
      road: number;
      x: number;
      y: number;
      dx: number;
      dy: number;
      long: number;
      /** How high it lies. */
      z: number;
      /** How far past its two ends it still counts: a little at a bend, and not at all where the road ends. */
      slack: [number, number];
    }
    const pieces = new Map<number, Piece[]>();
    /** The way each of them leaves its two ends. */
    const leaves = new Map<number, [from: [number, number], to: [number, number]]>();
    const lay = (road: number, line: [number, number][]) => {
      const way = ([ax, ay]: [number, number], [bx, by]: [number, number]): [number, number, number] => {
        const d = Math.hypot(bx - ax, by - ay) || 1;
        return [(bx - ax) / d, (by - ay) / d, d];
      };
      const [a, b] = [way(line[0]!, line[1]!), way(line.at(-1)!, line.at(-2)!)];
      leaves.set(road, [[a[0], a[1]], [b[0], b[1]]]);
      const own = heights_.get(road);
      const long = line.reduce((all, p, k) => all + (k ? Math.hypot(p[0] - line[k - 1]![0], p[1] - line[k - 1]![1]) : 0), 0);
      let gone = 0;
      for (let k = 1; k < line.length; k++) {
        const [dx, dy, d] = way(line[k - 1]!, line[k]!);
        const n = Math.ceil(d / 25);
        for (let q = 0; q < n; q++) {
          const [x, y] = [line[k - 1]![0] + (dx * d * q) / n, line[k - 1]![1] + (dy * d * q) / n];
          const key = cell(x + (dx * d) / n / 2, y + (dy * d) / n / 2);
          const piece: Piece = { road, x, y, dx, dy, long: d / n, z: own ? levelAt(own, (gone + (d * (q + 0.5)) / n) / long) : raw(x, y), slack: [k === 1 && !q ? 0 : 0.6, k === line.length - 1 && q === n - 1 ? 0 : 0.6] };
          const list = pieces.get(key);
          if (list) list.push(piece);
          else pieces.set(key, [piece]);
        }
        gone += d;
      }
    };
    /** Whether a road goes on in the other one where it ends. */
    const goesOn = (a: number, b: number) =>
      [net.from[a]!, net.to[a]!].some((n, i) => [net.from[b]!, net.to[b]!].some((m, j) => {
        const [p, q] = [leaves.get(a)![i]!, leaves.get(b)![j]!];
        return n === m && p[0] * q[0] + p[1] * q[1] < -0.8;
      }));
    /** Of two freeways that cross, the one that lies further round goes through, and so all of its stretches do. */
    const turned = (dx: number, dy: number) => (Math.atan2(dy, dx) + 2 * Math.PI + 0.3) % Math.PI;
    /** Which lines of a road end at a place of it, where it runs this way. */
    const bareAt = (road: number, x: number, y: number, dx: number, dy: number, z = raw(x, y)): readonly number[] => {
      const kind = net.kind[road]!;
      const near: Piece[] = [];
      for (let a = -1; a <= 1; a++) for (let b = -1; b <= 1; b++) for (const o of pieces.get(cell(x + a * 25, y + b * 25)) ?? []) if (o.road !== road && Math.abs(o.z - z) < 2.5 && !goesOn(road, o.road)) near.push(o);
      if (!near.length) return PAINTED;
      const [outer, inner] = LINES[kind]!;
      return [-outer, -inner, inner, outer].map((u, i) => {
        const [px, py] = [x - dy * u, y + dx * u];
        return near.some((o) => {
          const other = net.kind[o.road]!;
          const along = Math.abs(o.dx * dx + o.dy * dy) > 0.75;
          const what = bared(kind, other, along, along ? road > o.road : turned(dx, dy) > turned(o.dx, o.dy));
          if (!what || (what === 1 && (i === 1 || i === 2))) return false;
          const [ex, ey] = [px - o.x, py - o.y];
          const t = ex * o.dx + ey * o.dy;
          return t > 0.01 - o.slack[0] && t < o.long + o.slack[1] - 0.01 && Math.abs(ey * o.dx - ex * o.dy) < (along ? LINES[other]![0] : HALF[other]! + 0.3);
        }) ? 1 : 0;
      });
    };
    /** The bridges: what carries the road. */
    const carried = faces();
    /** A strip along a line, which is `first` metres from a crossing where it starts and `last` where it ends. */
    const strip = (line: [number, number][], kind: number, first: number, last: number, road = -1) => {
      const half = HALF[kind]!;
      const dense: [number, number][] = [line[0]!];
      for (let k = 1; k < line.length; k++) {
        const [[ax, ay], [bx, by]] = [line[k - 1]!, line[k]!];
        const m = Math.ceil(Math.hypot(bx - ax, by - ay) / (kind === TRACK ? 3 : kind < 3 ? 4 : 11));
        for (let q = 1; q <= m; q++) dense.push([ax + ((bx - ax) * q) / m, ay + ((by - ay) * q) / m]);
      }
      const gone = [0];
      for (let k = 1; k < dense.length; k++) gone.push(gone[k - 1]! + Math.hypot(dense[k]![0] - dense[k - 1]![0], dense[k]![1] - dense[k - 1]![1]));
      const long = gone.at(-1)!;
      const own_ = heights_.get(road);
      // A bridge begins and ends at a place of its own.
      for (const share of own_ ? landings(own_) : []) {
        const k = gone.findIndex((v) => v >= share * long);
        const f = (share * long - gone[k - 1]!) / (gone[k]! - gone[k - 1]! || 1);
        if (f < 0.02 || f > 0.98) continue;
        const [a, b] = [dense[k - 1]!, dense[k]!];
        dense.splice(k, 0, [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f]);
        gone.splice(k, 0, share * long);
      }
      const held = (q: number) => own_ !== undefined && q >= 0 && q < dense.length - 1 && bridgeAt(own_, (gone[q]! + gone[q + 1]!) / 2 / long);
      const w = half + WALK;
      let [was, wasHigh]: [number, Station | undefined] = [-1, undefined];
      let wasAt = -1;
      dense.forEach(([x, y], k) => {
        const [a, b] = [dense[Math.max(0, k - 1)]!, dense[Math.min(dense.length - 1, k + 1)]!];
        const [dx, dy] = [b[0] - a[0], b[1] - a[1]];
        const d = Math.hypot(dx, dy) || 1;
        // No house faces a freeway, or a builder's track.
        if (x > -30 && x < SIDE + 30 && y > -30 && y < SIDE + 30 && kind !== 0 && kind !== TRACK) {
          const key = cell(x, y);
          const list = runs.get(key);
          const to = dense[k + 1] ?? dense[k]!;
          if (list) list.push([x, y, half, ...to]);
          else runs.set(key, [[x, y, half, ...to]]);
        }
        // Each stretch belongs to the square that its middle lies in.
        const own = (q: number) => {
          const [e, f] = [dense[q]!, dense[q + 1]];
          if (!f) return false;
          const [mx, my] = [(e[0] + f[0]) / 2, (e[1] + f[1]) / 2];
          return mx >= 0 && mx < SIDE && my >= 0 && my < SIDE;
        };
        const [before, after] = [k > 0 && own(k - 1), own(k)];
        const [up, upNext] = [before && held(k - 1), after && held(k)];
        const [down, downNext] = [before && !up, after && !upNext];
        const z = own_ && levelAt(own_, gone[k]! / long);
        const bare = (before || after) && road >= 0 && kind < 3 ? bareAt(road, x, y, dx / d, dy / d, z) : PAINTED;
        const row = (l: Lines) => {
          for (const e of [-1, 1]) corner(x, y, (-dy / d) * e, (dx / d) * e, [e, gone[k]!, kind], [first + gone[k]!, last + long - gone[k]!], w, bare, z, l);
          return l.at.length / 3 - 2;
        };
        if (down || downNext) {
          const at = row(roads_);
          if (down && was >= 0) roads_.index.push(was, was + 1, at, at, was + 1, at + 1);
          was = at;
        } else was = -1;
        if (up || upNext) {
          const at = row(high_);
          const here: Station = { x, y, dx: dx / d, dy: dy / d, z: z! + LIFT - 0.03, s: gone[k]! };
          if (up && wasAt >= 0) {
            high_.index.push(wasAt, wasAt + 1, at, at, wasAt + 1, at + 1);
            span(carried, wasHigh!, here, half, (a, b, h) => graded.joined(a, b, h, road, 0.3));
          }
          if (upNext && !held(k - 1) && k > 0) abutment(carried, here, half, 1, foot);
          if (up && !held(k) && k < dense.length - 1) abutment(carried, here, half, -1, foot);
          [wasAt, wasHigh] = [at, here];
        } else wasAt = -1;
      });
    };
    mine.forEach((s, k) => net.kind[s]! < 3 && lay(s, lines[k]!));
    for (const s of mine)
      for (const [end, a] of [net.from[s]!, net.to[s]!].entries()) {
        const own = heights_.get(s);
        if (own && bridgeAt(own, end)) {
          const [x, y] = [net.x[a]! - west, net.y[a]! - south];
          if (x >= 0 && x < SIDE && y >= 0 && y < SIDE) disc(x, y, HALF[net.kind[s]!]!, net.kind[s]!, 1, levelAt(own, end));
          continue;
        }
        const was = nodes.get(a);
        if (was === undefined || rank(was) < rank(net.kind[s]!)) nodes.set(a, net.kind[s]!);
      }
    const ends = [...nodes].sort((a, b) => rank(a[1]) - rank(b[1]));
    /** The discs of the streets of one rank, once those are laid. */
    const close = (upTo: number) => {
      while (ends[0] && rank(ends[0][1]) <= upTo) {
        const [a, kind] = ends.shift()!;
        const [x, y] = [net.x[a]! - west, net.y[a]! - south];
        if (x < 0 || x >= SIDE || y < 0 || y >= SIDE) continue;
        // A street that ends has room to turn there, and at a crossing the curb goes round the corner.
        disc(x, y, kind !== 3 && kind !== 1 ? HALF[kind]! : meet[a] === 1 && kind === 3 ? 10.5 : meet[a]! > 2 ? HALF[kind]! + 3 : HALF[kind]!, kind);
      }
    };
    for (const [count, s] of mine.entries()) {
      const kind = net.kind[s]!;
      if (count && rank(net.kind[mine[count - 1]!]!) < rank(kind)) close(rank(kind) - 1);
      strip(lines[count]!, kind, meet[net.from[s]!]! > 2 ? 0 : 1e4, meet[net.to[s]!]! > 2 ? 0 : 1e4, s);
      if (count % 40 === 39) yield;
    }
    close(3);
    /* What the bridges stand on, about every thirty metres, moved along a little where a road runs below. */
    for (const [count, s] of mine.entries()) {
      const own = heights_.get(s);
      if (!own) continue;
      const [line, half] = [lines[count]!, HALF[net.kind[s]!]!];
      const gone = [0];
      for (let k = 1; k < line.length; k++) gone.push(gone[k - 1]! + Math.hypot(line[k]![0] - line[k - 1]![0], line[k]![1] - line[k - 1]![1]));
      const long = gone.at(-1)!;
      const station = (v: number): Station => {
        let k = 1;
        while (k < line.length - 1 && gone[k]! < v) k++;
        const [[ax, ay], [bx, by]] = [line[k - 1]!, line[k]!];
        const d = Math.hypot(bx - ax, by - ay) || 1;
        const f = clamp((v - gone[k - 1]!) / d);
        return { x: ax + (bx - ax) * f, y: ay + (by - ay) * f, dx: (bx - ax) / d, dy: (by - ay) / d, z: levelAt(own, v / long), s: v };
      };
      const below = (o: Station) => (x: number, y: number) =>
        (graded.near(x, y) ?? []).some((p) => {
          if (p.road === s) return false;
          const [ex, ey] = [x - p.x, y - p.y];
          const t = ex * p.dx + ey * p.dy;
          return t > -1 && t < p.long + 1 && p.za < o.z - 3 && Math.abs(ey * p.dx - ex * p.dy) < p.half + 1.2;
        });
      const stops = [...(bridgeAt(own, 0) ? [0] : []), ...landings(own), ...(bridgeAt(own, 1) ? [1] : [])];
      for (let k = 0; k + 1 < stops.length; k += 2) {
        const [a, b] = [stops[k]! * long, stops[k + 1]! * long];
        const n = Math.round((b - a) / 30);
        for (let q = 1; q < n; q++) {
          const at = a + ((b - a) * q) / n;
          const middle = station(at);
          if (middle.x < 0 || middle.x >= SIDE || middle.y < 0 || middle.y >= SIDE) continue;
          [0, 3, -3, 6, -6, 9, -9, 12, -12].map((off) => station(at + off)).sort((u, v) => free(v) - free(u) || Math.abs(u.s - at) - Math.abs(v.s - at)).some((o) => pier(carried, o, half, foot, below(o)));
          function free(o: Station) {
            return [-1, 0, 1].filter((e) => !below(o)(o.x - o.dy * e * (half - 2.4), o.y + o.dx * e * (half - 2.4))).length;
          }
        }
      }
      if (count % 40 === 39) yield;
    }
    /* The drives of the plants. */
    for (const { out, bare } of own_) {
      for (const [x, y, r] of bare) if (x >= west && x < west + SIDE && y >= south && y < south + SIDE) disc(x - west, y - south, r, TRACK, Math.ceil(r));
      const line = out.slice(1).map(([x, y]): [number, number] => [x - west, y - south]);
      strip(line, TRACK, 1e4, 1e4);
      for (const [x, y] of line.slice(1, -1)) if (x >= 0 && x < SIDE && y >= 0 && y < SIDE) disc(x, y, HALF[TRACK]!, TRACK, 3);
    }
    /* Lots, and the tracks that lead to them. */
    for (const o of sites) {
      const [mx, my] = middle(o);
      const { gate, slab } = o;
      if (gate.track) strip([[gate.track[0] - west, gate.track[1] - south], [gate.x - west, gate.y - south], [gate.rest[0]![0] - west, gate.rest[0]![1] - south]], TRACK, 1e4, 1e4);
      if (gate.track) for (const [x, y] of [[gate.x, gate.y], gate.rest[0]!] as const) if (x >= west && x < west + SIDE && y >= south && y < south + SIDE) disc(x - west, y - south, HALF[TRACK]!, TRACK, 3);
      if (mx < west || mx >= west + SIDE || my < south || my >= south + SIDE) continue;
      const front = setBack(gate, slab[1]) - slab[1] / 2 - 11;
      strip([[gate.x - west, gate.y - south], [mx - west, my - south]], TRACK, 1e4, 1e4);
      disc(gate.x + gate.dx * front - west, gate.y + gate.dy * front - south, 14, TRACK, 12);
      disc(mx - west, my - south, Math.hypot(...slab) / 2 + 3.5, TRACK, 16);
    }
    yield;

    /* Buildings. */
    const built = faces();
    /** Four metres to a cell: where a building stands. */
    const full = new Uint8Array(250 * 250);
    end = p + sizes[2];
    let [qx, qy] = [0, 0];
    for (let count = 0; p < end; count++) {
      qx += back(next());
      qy += back(next());
      let [x, y] = [qx / 2, qy / 2];
      const [w, d] = [next() / 2, next() / 2];
      const what = next();
      const h = next() / 2;
      const turn = ((what >> 2) / 64) * Math.PI;
      const near = [];
      for (let a = -2; a <= 2; a++) for (let b = -2; b <= 2; b++) near.push(...(runs.get(cell(x + a * 25, y + b * 25)) ?? []));
      let [gate, best] = [undefined as (typeof near)[number] | undefined, 1e9];
      for (const q of near) {
        const e = Math.hypot(q[0] - x, q[1] - y) - q[2];
        if (e < best) [gate, best] = [q, e];
      }
      if (best < Math.min(w, d) * 0.45) continue;
      const [c, s] = [Math.cos(turn), Math.sin(turn)];
      if (gate) {
        // Outlines and streets come from two surveys, which differ by some metres. A house keeps clear of the walk.
        const [tx, ty] = [gate[0] - x, gate[1] - y];
        const far = Math.hypot(tx, ty) || 1;
        const clear = best - (Math.abs(tx * c + ty * s) * w + Math.abs(ty * c - tx * s) * d) / 2 / far - WALK - 1;
        if (clear < 0) {
          [x, y] = [x + (tx / far) * clear, y + (ty / far) * clear];
          best -= clear;
        }
      }
      const [gx, gy] = [x + west, y + south];
      const reach = Math.max(w, d) / 2;
      if (sites.some((o) => cleared(o, gx, gy, reach)) || own_.some((o) => taken(o, gx, gy, reach + 2))) continue;
      // Some buildings are in the record twice.
      const stands: number[] = [];
      let twice = 0;
      for (let u = -w / 2; u <= w / 2; u += 3) for (let v = -d / 2; v <= d / 2; v += 3) {
        const [q, r] = [Math.floor((x + u * c - v * s) / 4), Math.floor((y + u * s + v * c) / 4)];
        if (q < 0 || q >= 250 || r < 0 || r >= 250) continue;
        stands.push(r * 250 + q);
        twice += full[r * 250 + q]!;
      }
      if (twice > stands.length * 0.3) continue;
      for (const at of stands) full[at] = 1;
      const id = 0.02 + 0.96 * ((((i * 7 + j * 13) % 97) * 0.41421 + count * 0.61803399) % 1);
      /** From the building's own two directions, m from its middle, to the square. */
      const own = (u: number, v: number): [number, number] => [x + u * c - v * s, -(y + u * s + v * c)];
      const base = Math.max(foot(x, y), ...[[-w, -d], [w, -d], [w, d], [-w, d]].map(([u, v]) => foot(x + (u! * c - v! * s) / 2, y + (u! * s + v! * c) / 2) - 0.6));
      const tint = Math.floor(clamp(x, 1, SIDE - 1)) + clamp(y, 1, SIDE - 1) / 1024;
      const roof = ROOF + id * 0.9;
      /** A roof's face: its eaves from a to b, then the rest of it. */
      const slope = (q: readonly P[]) => {
        const [a, b] = [q[0]!, q[1]!];
        const long = Math.hypot(b[0] - a[0], b[2] - a[2]) || 1;
        const [ex, ez] = [(b[0] - a[0]) / long, (b[2] - a[2]) / long];
        built.face(q, q.map((o) => {
          const along = (o[0] - a[0]) * ex + (o[2] - a[2]) * ez;
          return [along, Math.hypot(o[0] - a[0] - ex * along, o[1] - a[1], o[2] - a[2] - ez * along), tint, roof] as const;
        }));
      };
      /** A box with a roof of two or four slopes, its ridge along u, or a gable's front if `open`. */
      const house = (u0: number, u1: number, v0: number, v1: number, eave: number, rise: number, hip: boolean, across: boolean) => {
        const put = (a: number, b: number) => (across ? own(b, -a) : own(a, b));
        const q = [put(u0, v0), put(u1, v0), put(u1, v1), put(u0, v1)] as const;
        const low = base + eave;
        const top = low + rise;
        const what_ = HOUSE + id;
        q.forEach((a, k) => built.wall(a, q[(k + 1) % 4]!, base, 1.2, low, low, what_, !hip && k % 2 === 1 ? top : undefined));
        // The roof reaches over the walls, and ends in a board.
        const over = 0.45;
        const drop = (rise / ((v1 - v0) / 2)) * over;
        const [a0, a1, b0, b1] = [u0 - over, u1 + over, v0 - over, v1 + over];
        const inset = hip ? (v1 - v0) / 2 + over : 0;
        const at = (a: number, b: number, h_: number): P => {
          const [m, k] = put(a, b);
          return [m, h_, k];
        };
        const [eaves, ridge] = [low - drop, [at(a0 + inset, (v0 + v1) / 2, top), at(a1 - inset, (v0 + v1) / 2, top)] as const];
        const e = [at(a0, b0, eaves), at(a1, b0, eaves), at(a1, b1, eaves), at(a0, b1, eaves)] as const;
        slope([e[0], e[1], ridge[1], ridge[0]]);
        slope([e[2], e[3], ridge[0], ridge[1]]);
        if (hip) {
          slope([e[1], e[2], ridge[1]]);
          slope([e[3], e[0], ridge[0]]);
        }
        const board = [0, 0, 0, SHOP + 0.9] as const;
        for (const [a, b] of hip ? ([[0, 1], [1, 2], [2, 3], [3, 0]] as const) : ([[0, 1], [2, 3]] as const)) {
          const [m, k] = [e[a]!, e[b]!];
          built.face([[m[0], m[1] - 0.2, m[2]], [k[0], k[1] - 0.2, k[2]], k, m], [board, board, board, board]);
        }
      };
      // The record calls many small buildings on side streets something else than homes, which most of them are.
      const lived = (what & 3) === 1 || (gate !== undefined && gate[2] === HALF[3] && best < 60 && w * d < 350);
      if (lived && w * d < 1100 && Math.min(w, d) < 26 && Math.min(w, d) > 5) {
        const pick = (count * 0.7548777) % 1;
        const two = h ? h > 6.6 : pick > 0.72;
        const eave = two ? 5.4 : 2.75;
        const longWay = w >= d;
        const [a, b] = longWay ? [w / 2, d / 2] : [d / 2, w / 2];
        const rise = Math.min(4.2, b * (0.42 + 0.2 * ((count * 0.569) % 1)));
        house(-a, a, -b, b, eave, rise, pick % 0.1 < 0.066, !longWay);
        // The garage looks out at the street from a wing of its own, and the drive runs down to it.
        if (gate && best < 32 && w * d > 95 && Math.min(w, d) > 8) {
          const [tx, ty] = [gate[0] - x, gate[1] - y];
          const [tu, tv] = [tx * c + ty * s, -tx * s + ty * c];
          const alongU = Math.abs(tu) / w > Math.abs(tv) / d;
          const [deep, side] = alongU ? [w / 2, d / 2] : [d / 2, w / 2];
          const sign = Math.sign(alongU ? tu : tv) || 1;
          const slide = (side - 3.4) * (pick > 0.5 ? 1 : -1);
          const out = 1.6;
          // In the frame of that side: `f` forward to the street, `g` along the wall.
          const spot = (f: number, g: number): [number, number] => (alongU ? own(f * sign, g) : own(g, f * sign));
          const [g0, g1] = [slide - 3.2, slide + 3.2];
          const flip = alongU ? sign > 0 : sign < 0;
          const [ga, gb] = flip ? [g0, g1] : [g1, g0];
          const low = base + 2.75;
          const top = low + 1.75;
          const front = [spot(deep + out, ga), spot(deep + out, gb)] as const;
          const rear = [spot(deep - 4.5, ga), spot(deep - 4.5, gb)] as const;
          built.wall(front[0], front[1], base, 1.2, low, low, HOUSE + id, top);
          built.wall(rear[0], front[0], base, 1.2, low, low, HOUSE + id);
          built.wall(front[1], rear[1], base, 1.2, low, low, HOUSE + id);
          const peak = (f: number): P => {
            const [m, k] = spot(f, slide);
            return [m, top, k];
          };
          const lip = (f: number, g: number): P => {
            const [m, k] = spot(f, g + Math.sign(g - slide) * 0.45);
            return [m, low - 0.24, k];
          };
          slope([lip(deep - 4.5, ga), lip(deep + out + 0.4, ga), peak(deep + out + 0.4), peak(deep - 4.5)]);
          slope([lip(deep + out + 0.4, gb), lip(deep - 4.5, gb), peak(deep - 4.5), peak(deep + out + 0.4)]);
          const [d0, d1] = flip ? [slide - 2.44, slide + 2.44] : [slide + 2.44, slide - 2.44];
          const [m0, m1] = [spot(deep + out + 0.05, d0), spot(deep + out + 0.05, d1)];
          built.wall(m0, m1, base + 0.05, 0, base + 2.2, base + 2.2, DOOR + id * 0.9);
          // The drive, in strips that follow the ground, down to the curb.
          const reachOut = Math.min(26, Math.max(4, (alongU ? Math.abs(tu) : Math.abs(tv)) - deep - out - gate[2] + 0.3));
          const strips = Math.ceil(reachOut / 6);
          // The cars that the garage has no room for, side by side and then behind each other, as far as they leave the walk free.
          const ends = [1, 1];
          carsOf(counts, i, j, count).forEach(({ look, leave }, q) => {
            const kind = kindOf(look);
            const mid = ends[q % 2]! + longOf(kind) / 2 + 0.5 * ((look * 37) % 1);
            if (mid + longOf(kind) / 2 > reachOut - WALK - 0.2) return;
            ends[q % 2] = mid + longOf(kind) / 2 + 0.9;
            // Most stand with their nose to the garage.
            const way = (look * 91) % 1 < 0.78 ? -1 : 1;
            const at = (f: number) => spot(deep + out + f, slide + (q % 2 === (pick > 0.5 ? 0 : 1) ? 1.2 : -1.2));
            const [a, b, c_] = [at(mid + 1.4 * way), at(mid - 1.4 * way), at(mid)];
            const [front, back_] = [foot(a[0], -a[1]), foot(b[0], -b[1])];
            homes.push({ x: west + c_[0], y: (front + back_) / 2 + LIFT, z: c_[1] - south, yaw: Math.atan2(a[0] - b[0], a[1] - b[1]), climb: Math.atan2(front - back_, 2.8), kind, look, leave });
          });
          for (let f = 0; f <= reachOut; f += 2) {
            const [m, k] = spot(deep + out + f, slide);
            const key = cell(m, -k);
            drives.set(key, [...(drives.get(key) ?? []), [m, -k]]);
          }
          for (let q = 0; q < strips; q++) {
            const at = roads_.at.length / 3;
            for (const f of [q, q + 1]) for (const g of [d0, d1]) {
              const [m, k] = spot(deep + out + (reachOut * f) / strips, g);
              roads_.at.push(m, foot(m, -k) + LIFT, k);
              roads_.side.push(0, 0);
              roads_.road.push(0, (reachOut * f) / strips, 5);
              roads_.ends.push(1e4, 1e4);
              roads_.bare.push(...PAINTED);
            }
            roads_.index.push(...(flip ? [at, at + 2, at + 1, at + 1, at + 2, at + 3] : [at, at + 1, at + 2, at + 1, at + 3, at + 2]));
          }
        }
      } else {
        const tallest = h || (w * d > 1500 ? 7.5 : w * d > 300 ? 5.2 : 3.4);
        const top = base + tallest;
        const [a, b] = [w / 2, d / 2];
        const q = [own(-a, -b), own(a, -b), own(a, b), own(-a, b)] as const;
        const look = front(what & 3, w * d, tallest);
        const what_ = (look === HOUSE && w * d > 160 ? SHOP : look) + id;
        const rim = w * d > 160 ? 0.7 : 0;
        q.forEach((m, k) => built.wall(m, q[(k + 1) % 4]!, base, 1.5, top + rim, top + rim, what_));
        if (rim) {
          const thick = 0.35;
          const inner = [own(-a + thick, -b + thick), own(a - thick, -b + thick), own(a - thick, b - thick), own(-a + thick, b - thick)] as const;
          q.forEach((m, k) => {
            const o = (k + 1) % 4;
            built.face([[m[0], top + rim, m[1]], [q[o]![0], top + rim, q[o]![1]], [inner[o]![0], top + rim, inner[o]![1]], [inner[k]![0], top + rim, inner[k]![1]]], [0, 1, 2, 3].map(() => [0, 0, 0, -1] as const));
            built.wall(inner[o]!, inner[k]!, top, 0, top + rim, top + rim, -1);
          });
        }
        slope(q.map(([m, k]) => [m, top, k] as const));
        // Air conditioners.
        for (let k = 0; k < Math.min(7, Math.floor((w * d) / 420)); k++) {
          const [u, v] = [(((count + k) * 0.618034) % 1) * 0.7 - 0.35, (((count + k * 3) * 0.754878) % 1) * 0.7 - 0.35];
          built.cooler(own(u * w, v * d), 2.6, 1.8, turn, top, 1.3, 0.02 + 0.96 * ((id + k * 0.38) % 1));
        }
      }
      if (count % 24 === 23) yield;
    }
    p = end;
    yield;

    /* Trees. */
    const cards: Card[] = [];
    const near_ = (x: number, y: number, reach: number) => {
      for (let a = -1; a <= 1; a++) for (let b = -1; b <= 1; b++) if (drives.get(cell(x + a * 25, y + b * 25))?.some((q) => Math.hypot(q[0] - x, q[1] - y) < reach)) return true;
      return false;
    };
    [qx, qy] = [0, 0];
    end = p + sizes[3];
    // The nearest plant says which woods these are.
    const zone = town.plants.map(([, , a, b], k) => [Math.hypot(a - west - 500, b - south - 500), k] as const).sort((a, b) => a[0] - b[0])[0]![1];
    for (let count = 0; p < end; count++) {
      const a = next();
      qx += back(a >> 3);
      qy += back(next());
      const crown = 1.9 + (a & 7) * 0.65;
      const [x, y] = [qx + 0.8 * Math.sin(count * 2.4), qy + 0.8 * Math.cos(count * 3.1)];
      if (full[Math.floor(clamp(y / 4, 0, 249)) * 250 + Math.floor(clamp(x / 4, 0, 249))] || (light && count % 2)) continue;
      const [gx, gy] = [x + west, y + south];
      if (sites.some((o) => cleared(o, gx, gy, crown - 1)) || own_.some((o) => taken(o, gx, gy, crown + 1.5)) || graded.taken(x, y, crown * 0.7)) continue;
      // The drives are ours, and no trunk stands on one.
      if (near_(x, y, 3.4)) continue;
      const height = Math.min(16, crown * (1.55 + 0.7 * ((count * 0.754878) % 1)) + 1.2);
      const odds = WOODS[zone]![height < 5 ? 0 : height < 10.5 ? 1 : 2]!;
      let left = ((count * 0.618034) % 1) * odds.reduce((v, w) => v + w, 0);
      cards.push({ kind: Math.max(0, odds.findIndex((w) => (left -= w) < 0)), x, y: foot(x, y), z: -y, height, crown, yaw: count * 2.399963 });
      if (count % 1500 === 1499) yield;
    }

    /* Where it is paved: from the north-west, row by row, how many places are bare, how many are paved, and so on. */
    const hard = new Uint8Array(PLACES * PLACES);
    end = p + sizes[4];
    for (let [at, on] = [0, false]; p < end; on = !on) {
      const n = next();
      if (on) hard.fill(255, at, at + n);
      at += n;
    }
    const pavement = new THREE.DataTexture(hard, PLACES, PLACES, THREE.RedFormat);
    pavement.minFilter = pavement.magFilter = THREE.LinearFilter;
    pavement.unpackAlignment = 1;
    pavement.needsUpdate = true;

    const uIn = { value: 0 };
    const own = { uTile: { value: picture }, uPaved: { value: pavement }, uIn };
    const [roads, decks] = [roads_, high_].map((l) => {
      const g = new THREE.BufferGeometry();
      g.setAttribute("position", new THREE.Float32BufferAttribute(l.at, 3));
      g.setAttribute("aSide", new THREE.Float32BufferAttribute(l.side, 2));
      g.setAttribute("aRoad", new THREE.Float32BufferAttribute(l.road, 3));
      g.setAttribute("aEnds", new THREE.Float32BufferAttribute(l.ends, 2));
      g.setAttribute("aBare", new THREE.Uint8BufferAttribute(l.bare, 4));
      g.setIndex(l.index);
      return g;
    }) as [THREE.BufferGeometry, THREE.BufferGeometry];
    yield;
    const blocks = built.done();
    const [ground, stone] = [new THREE.Mesh(floor, paint("ground", {}, own, OVER)), new THREE.Mesh(blocks, paint("blocks", { BLOCKS: "" }, own, OVER))];
    stone.castShadow = true;
    const thin = thinned(uIn);
    const layers_ = layers(own);
    const strips = layers_.map((m) => new THREE.Mesh(roads, m));
    const bearing = carried.done();
    // A bridge hides what lies below it, so it is drawn before its road and after the others.
    const bridges = high_.index.length ? [new THREE.Mesh(bearing, stone.material), new THREE.Mesh(decks, layers_[1]), new THREE.Mesh(decks, layers_[2])] : [];
    bridges.forEach((o, k) => (o.renderOrder = k - 2.5));
    if (bridges[0]) bridges[0].castShadow = true;
    const cast = () => {
      for (const o of [stone, bridges[0]]) if (o) o.customDepthMaterial = uIn.value < 1 ? thin : undefined;
    };
    cast();
    const tall = { value: 0.001 };
    const parts = [ground, ...strips, stone, ...bridges];
    parts.forEach((o, k) => {
      o.receiveShadow = true;
      if (k < 5) o.renderOrder = k < 4 ? k - 6 : 0;
      o.matrixAutoUpdate = false;
    });
    blocks.computeBoundingSphere();
    if (bridges.length) bearing.computeBoundingSphere();
    const square = new THREE.Group().add(...parts);
    square.position.set(west, 0, -south);
    /* What grass finds there. */
    const stands = (x: number, y: number) => full[Math.floor(clamp(y / 4, 0, 249)) * 250 + Math.floor(clamp(x / 4, 0, 249))] === 1;
    const paved = (x: number, y: number) => hard[Math.floor(clamp((SIDE - y) / 4, 0, PLACES - 1)) * PLACES + Math.floor(clamp(x / 4, 0, PLACES - 1))]! > 0;
    const soil: Soil = {
      foot,
      room(x, y) {
        if (stands(x, y) || paved(x, y) || graded.taken(x, y, 1.5)) return 0;
        const [gx, gy] = [x + west, y + south];
        if (sites.some((o) => cleared(o, gx, gy, 0.5)) || own_.some((o) => taken(o, gx, gy, 1))) return 0;
        // Round a house it is a garden.
        for (const far of [7, 14]) for (let k = 0; k < 8; k++) if (stands(x + far * Math.cos((k * Math.PI) / 4), y + far * Math.sin((k * Math.PI) / 4))) return 0;
        let free = 1e9;
        for (let a = -1; a <= 1; a++) for (let b = -1; b <= 1; b++) {
          const key = cell(x + a * 25, y + b * 25);
          if (drives.get(key)?.some((q) => Math.hypot(q[0] - x, q[1] - y) < 3)) return 0;
          for (const [ax, ay, half, bx, by] of runs.get(key) ?? []) {
            const [ex, ey] = [bx - ax, by - ay];
            const t = clamp(((x - ax) * ex + (y - ay) * ey) / (ex * ex + ey * ey || 1));
            free = Math.min(free, Math.hypot(ax + ex * t - x, ay + ey * t - y) - half);
          }
        }
        return smooth(clamp((free - WALK - 0.6) / 9));
      },
      dye: dyer(dots, SIDE, SIDE / DOTS),
    };
    return {
      group: square,
      soil,
      foot,
      deck: graded.deck,
      rise: { value: 0 },
      cards,
      homes,
      plant(book) {
        const woods = book.plant(cards, tall);
        woods.geometry.boundingSphere = new THREE.Sphere(new THREE.Vector3(SIDE / 2, heights[(n * n) >> 1]!, -SIDE / 2), SIDE * 0.76);
        woods.frustumCulled = true;
        return (this.woods = woods);
      },
      out: new Set(),
      grown: 0,
      tall,
      shown: 0,
      uIn,
      cast,
      dispose() {
        thin.dispose();
        const { woods } = this;
        for (const g of [floor, roads, decks, bearing, blocks, woods?.geometry]) g?.dispose();
        for (const o of [...parts, woods]) (o?.material as THREE.Material | undefined)?.dispose();
        woods?.customDepthMaterial?.dispose();
        picture.dispose();
        pavement.dispose();
      },
    };
  }

  /* ---------- Coming and going ---------- */
  const squares = new Map<string, Square | "coming" | "none">();
  let wanted = new Set<string>();
  /** Goes up when all of them are let go of. What was on its way then has come for nothing. */
  let age = 0;
  let sorted: Promise<unknown> | undefined;
  /** The pictures of the trees. They take a second or two to draw the first time, and no street waits for them. */
  let pages: Book | undefined;
  void book().then((b) => (pages = b));
  /** Where the truck is. */
  let here: readonly [number, number] = [0, 0];
  /** The squares that have come and are to be built: one after another, or two would fight over the time between pictures. */
  const jobs: { i: number; j: number; run(): Promise<void> }[] = [];
  let building = false;
  const work = async () => {
    if (building) return;
    building = true;
    const far = ({ i, j }: { i: number; j: number }) => Math.max(Math.abs(town.x + (i + 0.5) * SIDE - here[0]), Math.abs(town.y + (j + 0.5) * SIDE - here[1]));
    // The one under the truck comes first, wherever that has got to.
    while (jobs.length) await jobs.splice(jobs.reduce((best, job, k) => (far(job) < far(jobs[best]!) ? k : best), 0), 1)[0]!.run();
    building = false;
  };
  /** Trees that come later than their square grow on it all the same. */
  const wood = async (q: Square) => {
    const woods = q.plant(await book());
    await prepare(woods);
    // By now the truck may be somewhere else.
    if (!q.group.parent) return q.dispose();
    q.group.add(woods);
    ride.onUp?.();
  };
  const fetched = async (name: string, born: number) => {
    const [i, j] = name.split("-").map(Number) as [number, number];
    sorted ??= Promise.all([slowly(sort()), bring(STREETS.rises, async (r) => readRises(new Uint8Array(await r.arrayBuffer()))).catch((): Rises => new Map())]).then(([map, rises]) => ([through, heights_] = [map, rises]));
    const [bytes] = await Promise.all([bring(`${STREETS.folder}/${name}.bin`, async (r) => new Uint8Array(await r.arrayBuffer())), sorted]);
    // The photograph comes first, after the five lengths.
    let [p, sizes] = [0, [] as number[]];
    while (sizes.length < 5) {
      let [n, power] = [0, 1];
      for (;;) {
        const b = bytes[p++]!;
        n += (b & 127) * power;
        if (b < 128) break;
        power *= 128;
      }
      sizes = [...sizes, n];
    }
    const photo = await createImageBitmap(new Blob([bytes.slice(p, p + sizes[0]!)], { type: "image/webp" }));
    // The grass takes its colour from it, clump by clump.
    let dots: ImageData | undefined;
    if (sward) {
      const paper = new OffscreenCanvas(photo.width, photo.height).getContext("2d", { willReadFrequently: true })!;
      paper.drawImage(photo, 0, 0);
      dots = paper.getImageData(0, 0, photo.width, photo.height);
    }
    const picture = new THREE.Texture(photo);
    picture.flipY = false;
    picture.colorSpace = THREE.SRGBColorSpace;
    picture.generateMipmaps = false;
    picture.minFilter = THREE.LinearFilter;
    picture.needsUpdate = true;
    const made = async () => {
      if (!wanted.has(name) || born !== age) return undefined;
      const square = await slowly(build(i, j, bytes, picture, dots));
      if (pages) square.group.add(square.plant(pages));
      await prepare(square.group);
      return square;
    };
    return new Promise<Square | undefined>((done, failed) => {
      jobs.push({ i, j, run: () => made().then(done, failed) });
      void work();
    });
  };
  const drop = (name: string) => {
    const s = squares.get(name);
    squares.delete(name);
    if (typeof s !== "object") return;
    group.remove(s.group);
    s.dispose();
  };
  const squareAt = (x: number, y: number) => {
    const s = squares.get(`${Math.floor((x - town.x) / SIDE)}-${Math.floor((y - town.y) / SIDE)}`);
    return typeof s === "object" && s.group.parent ? s : undefined;
  };
  const height = (x: number, y: number, z?: number) => {
    const s = squareAt(x, y);
    if (!s) return;
    const [u, v] = [(x - town.x) % SIDE, (y - town.y) % SIDE];
    const low = s.foot(u, v);
    const high = z === undefined ? undefined : s.deck(u, v, z);
    const own = high !== undefined && Math.abs(high - z!) < Math.abs(low - z!) ? high : low;
    // On the way up to a road that lies far off, there is neither ground nor bridge.
    return (z !== undefined && Math.abs(own - z) > 0.8 ? z : own) + LIFT;
  };
  /* ---------- Grass near the truck ---------- */
  const sward = light ? undefined : makeSward((own, vertexShader, fragmentShader) => paint("sward", {}, own, { vertexShader, fragmentShader }));
  if (sward) void prepare(sward.mesh).then(() => group.add(sward.mesh));
  const soilAt = (x: number, y: number) => {
    const s = squareAt(x, y);
    return s && ([s.soil, s.group.position.x, -s.group.position.z] as const);
  };
  /* ---------- Trees near the camera ---------- */
  let [grove, planted, since]: [Grove | undefined, Book | undefined, number] = [undefined, undefined, 0];
  void book().then(async (b) => {
    const lods = light ? (["far"] as const) : (["mid", "far"] as const);
    await Promise.all(KINDS.flatMap(({ species, seed }) => lods.map((lod) => prepareTrees([species], { variants: 1, seed, lod, late: true }))));
    const made = makeGrove(KINDS, [...lods], light ? 24 : 48, { speed: 4, toward: [0.8, 0.6] }, { at: uTruck, reach: OPEN * M });
    await prepare(made.group);
    group.add(made.group);
    [grove, planted] = [made, b];
  });
  const [ahead, matrix, turned, upright, size, tint] = [new THREE.Vector3(), new THREE.Matrix4(), new THREE.Quaternion(), new THREE.Vector3(0, 1, 0), new THREE.Vector3(), new THREE.Color()];
  const foot = new THREE.Vector3();
  /** Puts down the trees that the camera is near enough to see leaf by leaf, and takes their cards away. */
  const thicket = (camera: THREE.PerspectiveCamera) => {
    if (!grove || !planted) return;
    camera.getWorldDirection(ahead);
    const [ex, ey, ez] = [camera.position.x / M, (camera.position.y - group.position.y) / M, camera.position.z / M];
    // Everything counts from here, since a single number can't tell a centimetre from the next over a whole city.
    const [ox, oz] = [Math.round(ex / 100) * 100, Math.round(ez / 100) * 100];
    grove.group.position.set(ox, 0, oz);
    const slope = Math.tan((camera.fov * Math.PI) / 360);
    const cone = Math.atan(slope * Math.hypot(1, camera.aspect)) + 0.1;
    const last = light ? LEAVES.mid : LEAVES.far;
    for (const q of squares.values()) {
      if (typeof q !== "object") continue;
      const [sx, sz] = [q.group.position.x, q.group.position.z];
      if (!q.woods) continue;
      const ripe = ride.shown === 1 && q.tall.value === 1;
      const clear = ex > sx - last && ex < sx + SIDE + last && ez < sz + last && ez > sz - SIDE - last;
      if (!ripe || !clear) {
        for (const i of q.out) planted.hide(q.woods, i, false);
        q.out.clear();
        continue;
      }
      q.cards.forEach((t, i) => {
        const [x, y, z] = [t.x + sx - ex, t.y + t.height / 2 - ey, t.z + sz - ez];
        const d = Math.hypot(x, y, z);
        const was = q.out.has(i);
        let in_ = d < last * (was ? 1.05 : 1);
        if (in_ && d > 16) in_ = Math.acos(clamp((x * ahead.x + y * ahead.y + z * ahead.z) / d, -1, 1)) < cone + Math.min(1, t.height / d) + (was ? 0.08 : 0);
        if (in_) {
          const own = planted!.sizes[t.kind]!;
          matrix.compose(foot.set(t.x + sx - ox, t.y, t.z + sz - oz), turned.setFromAxisAngle(upright, t.yaw), size.set(t.crown / own.crown, t.height / own.height, t.crown / own.crown));
          in_ = grove!.put(t.kind, light || d > LEAVES.mid ? "far" : "mid", matrix, tintOf(i, tint), t.height);
        }
        if (in_ === was) return;
        planted!.hide(q.woods!, i, in_);
        if (in_) q.out.add(i);
        else q.out.delete(i);
      });
    }
    grove.shown();
  };
  /* ---------- Cars at home ---------- */
  let homes: Homes | undefined;
  let settled = NaN;
  void slowly(homesInSteps(counts, { uSky: land.sky.uSky!, uDim: land.sky.uDim! }, light))
    .then(async (made) => {
      await prepare(made.group);
      group.add(made.group);
      homes = made;
      ride.onUp?.();
    })
    .catch((e) => console.warn(`Cars at home: ${e}`));
  const lot = function* () {
    for (const q of squares.values()) if (typeof q === "object" && q.shown === 1) yield q.homes;
  };
  const high = new THREE.Color();
  /** Whether all that lies round the truck is up, and how far the haze has taken the place of the map since. */
  const whole = () =>
    ride.shown === 1 &&
    [...wanted].every((name) => {
      const q = squares.get(name);
      return q === "none" || (typeof q === "object" && q.shown === 1);
    });
  let veiled = 0;
  const ride: Ride = {
    group: all,
    near(x, y) {
      if (x === undefined || y === undefined) {
        wanted = new Set();
        for (const name of [...squares.keys()]) drop(name);
        age++;
        return;
      }
      const round = (reach: number) => {
        const out = new Set<string>();
        for (const a of [0, -reach, reach]) for (const b of [0, -reach, reach]) {
          const [i, j] = [Math.floor((x + a - town.x) / SIDE), Math.floor((y + b - town.y) / SIDE)];
          if (there(i, j)) out.add(`${i}-${j}`);
        }
        return out;
      };
      here = [x, y];
      wanted = round(NEAR);
      const kept = round(FAR);
      for (const name of [...squares.keys()]) if (!kept.has(name) && squares.get(name) !== "coming") drop(name);
      for (const name of wanted) {
        if (squares.has(name)) continue;
        squares.set(name, "coming");
        const born = age;
        fetched(name, born).then(
          (s) => {
            if (born !== age) return s?.dispose();
            if (!s) return void squares.delete(name);
            squares.set(name, s);
            if (!wanted.has(name)) return drop(name);
            group.add(s.group);
            if (!s.woods) wood(s).catch((e) => console.warn(`Trees of square ${name}: ${e}`));
            ride.onUp?.();
          },
          (e) => {
            // It isn't asked for again, and the haze lies where it would be.
            if (born === age) squares.set(name, "none");
            console.warn(`Square ${name}: ${e}`);
          },
        );
      }
    },
    ready: (x, y) => squareAt(x, y) !== undefined,
    at(X, Z, near) {
      const h = height(X / M, -Z / M, near === undefined ? undefined : (near - group.position.y) / M);
      return h === undefined ? undefined : group.position.y + h * M;
    },
    level: (z) => group.position.y + z * M,
    get rises() {
      return heights_;
    },
    land(x, y, top, z) {
      group.position.y = top - (height(x, y, z) ?? 0) * M;
    },
    shown: 0,
    get alone() {
      return veiled === 1;
    },
    step(s, camera, exposure, truck, aloft) {
      camera.updateMatrixWorld();
      const eye = at_.set(truck.x, truck.y + 1.8 * M, truck.z).applyMatrix4(camera.matrixWorldInverse);
      uTruck.value.set(eye.x, eye.y, eye.z, ride.shown > 0 ? truck.y + ABOVE * M : 1e9);
      for (const q of squares.values()) {
        if (typeof q !== "object") continue;
        q.shown = Math.min(1, q.shown + s * 1.4);
        q.uIn.value = q.shown * ride.shown;
        q.rise.value = Math.max(0.001, 1 - (1 - q.uIn.value) ** 3);
        if (q.woods?.parent) q.grown = Math.min(1, q.grown + s * 1.4);
        q.tall.value = Math.max(0.001, 1 - (1 - q.grown * ride.shown) ** 3);
        q.cast();
      }
      all.visible = ride.shown > 0;
      if (all.visible) grove?.step(s);
      const [tx, ty] = [truck.x / M, -truck.z / M];
      sward?.step(s, tx, ty, squareAt(tx, ty)?.rise.value ?? 0, camera, soilAt);
      since += s;
      if (all.visible && (since > 0.12 || !s)) {
        since = 0;
        thicket(camera);
        if (homes) {
          homes.group.visible = ride.shown > 0.5;
          const now = minute();
          homes.show(lot(), now, tx, -ty, foot.set(camera.position.x / M, (camera.position.y - group.position.y) / M, camera.position.z / M), !(Math.abs(now - settled) < 3));
          settled = now;
        }
      }
      // Squares that come up later, far ahead of the truck, come up out of the haze.
      // On the way out the haze goes with the street, and the map is there under both.
      veiled = aloft > 1 || ride.shown < 1 ? Math.max(0, Math.min(aloft > 1 ? veiled - s * 4 : 1, veiled, ride.shown)) : veiled || whole() ? Math.min(1, veiled + s * 1.6) : 0;
      for (const [o, share] of [[sky, ride.shown], [veil, veiled]] as const) {
        o.position.copy(camera.position);
        o.material.uniforms.uIn!.value = share;
      }
      // Behind the map there is no more to see once that is gone.
      veil.visible = veiled > 0 && veiled < 1;
      const [blue, beam, night] = [land.sky.uSky.value as THREE.Color, land.beam, land.night];
      fog.color.setRGB(blue.r * 0.55 + beam.r * 0.06 + 0.05 * night, blue.g * 0.55 + beam.g * 0.06 + 0.03 * night, blue.b * 0.55 + beam.b * 0.06 + 0.016 * night);
      filmic(fog.color, exposure).getRGB(uLow.value, THREE.SRGBColorSpace);
      filmic(high.copy(blue).multiplyScalar(0.42), exposure).getRGB(uHigh.value, THREE.SRGBColorSpace);
      // Away from here nothing lies in haze.
      const k = Math.max(1e-5, ride.shown);
      [fog.near, fog.far] = [(HAZE[0] * aloft) / k, (HAZE[1] * aloft) / k];
    },
  };
  return ride;
}
