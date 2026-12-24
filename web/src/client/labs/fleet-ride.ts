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
import type { Book, Card } from "../../models/tree-cards";
import type { Town } from "../../records";
import { M, type Land } from "./fleet-land";
import { back, type Net } from "./fleet-net";
import { type Gate, setBack, TRACK } from "./fleet-rail";
import { fence, WOODS } from "./fleet-round";
import { DOOR, faces, HOUSE, NOISE, type P, ROOF, SHOP, TONE, WALL } from "./fleet-walls";
import type { Yard } from "./fleet-yards";
import { clamp } from "./stage";

/** Metres to a square, dots of its photograph, and steps of its ground, as `data/make.py` cuts them. */
const [SIDE, DOTS, GRADE] = [1000, 160, 20];
const CELL = SIDE / GRADE;
/** The road lies this high over the ground's own surface, m, or the two would cut through each other on a slope. */
const LIFT = 0.14;
/** Half the width of a freeway's carriageway, a main road, a ramp and any other street, m. */
const HALF = [8.6, 7.4, 3.9, 4.6, 4.6, 2.5, 3.4];
/** The walk beside it, or the shoulder. */
const WALK = 1.6;
/** Squares are fetched when they come this near, and let go when they are this far, m. */
const [NEAR, FAR] = [560, 1000];
/** Units from the camera at which things begin to go into the haze, and at which there is nothing else. */
const HAZE = [2.2, 5.6] as const;

/** Where the squares are, and which there are: a bit to each, row by row from the south-west. */
declare const STREETS: { folder: string; have: string };

/** A site: where its lot opens onto the street, and the size of its slab, m. */
export interface Lot {
  gate: Gate;
  slab: readonly [wide: number, long: number];
}

/** The corners that one street or one crossing gives the road's geometry. */
interface Lines {
  at: number[];
  side: number[];
  road: number[];
  ends: number[];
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
  #endif
  vOwn = p;
  vec4 worldPosition = modelMatrix * vec4(p, 1.0);
  vec4 mvPosition = modelViewMatrix * vec4(p, 1.0);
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
uniform vec3 uSun, uBeam, uSky; uniform float uNight, uDim, uIn; uniform sampler2D uTile;
varying vec3 vFace, vOwn; varying vec4 vWall;
#ifdef LAYER
varying vec4 vRoad; varying vec2 vEnds;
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
  // It comes in dot by dot over the map, so that neither has to be seen through.
  if (uIn < 1.0 && hash(floor(gl_FragCoord.xy)) > uIn) discard;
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
  float big = step(kind, 0.5), main_ = step(0.5, kind) * step(kind, 1.5), town = step(2.5, kind) * step(kind, 3.5);
  #if LAYER == 0
  if (kind < 0.5 || (kind > 1.5 && kind < 2.5) || kind > 3.5) {
    // A shoulder of gravel that runs out into the grass.
    if (out_ > 0.35 + 1.1 * noise(p * 0.7) + 0.35 * (noise(p * 3.1) - 0.5)) discard;
    tint = vec3(0.30, 0.27, 0.22) * (0.75 + 0.5 * noise(p * 6.0));
    // A lot is bare caliche, pressed by wheels and tracks.
    if (kind > 5.5) tint = mix(vec3(0.43, 0.36, 0.26), vec3(0.33, 0.265, 0.18), noise(p * 0.4)) * (0.80 + 0.24 * noise(p * 2.7) + 0.16 * noise(p * 13.0));
  } else {
    if (out_ > WALK) discard;
    // Curb, and a walk of slabs.
    tint = vec3(0.43, 0.415, 0.385) * (0.86 + 0.22 * noise(p * 0.6)) * (0.94 + 0.12 * noise(p * 8.0));
    float slab = round_ > 0.5 ? 0.0 : smoothstep(0.03 + px, 0.01, abs(fract(y / 1.5) - 0.5) * 1.5) * step(0.16, out_);
    float curb = smoothstep(0.05 + px, 0.02, abs(out_ - 0.17));
    tint *= 1.0 - 0.4 * max(slab, curb) * smoothstep(0.25, 0.06, px);
  }
  #elif LAYER == 1
  if (out_ > 0.0 || kind > 5.5) discard;
  float worn = noise(p * 0.11) * 0.6 + noise(p * 0.5) * 0.4, grit = noise(p * 31.0);
  tint = mix(vec3(0.115, 0.113, 0.112), vec3(0.20, 0.196, 0.186), worn);
  tint = mix(tint, vec3(0.30, 0.29, 0.27) * (0.85 + 0.3 * worn), big * 0.75);
  tint *= 0.90 + 0.20 * grit * smoothstep(0.12, 0.03, px);
  // Wheels polish two tracks in every lane, and oil drips between them.
  float lane = kind < 0.5 ? abs(fract((vRoad.x + 1.83) / 3.66) - 0.5) * 3.66 : kind < 1.5 ? abs(x - 5.2) : kind < 2.5 ? x : abs(x - 2.2);
  if (round_ < 0.5) tint *= 1.0 - 0.13 * smoothstep(0.45, 0.1, abs(lane - 0.92)) + 0.02 - 0.10 * smoothstep(0.5, 0.0, lane) * noise(vec2(vRoad.x * 2.0, y * 0.06));
  // Cracks sealed with tar.
  float crack = abs(noise(p * 0.23 + 3.0 * noise(p * 0.6)) - 0.5);
  tint *= 1.0 - 0.45 * (1.0 - big) * smoothstep(0.014 + 0.2 * px, 0.004, crack) * step(0.42, noise(p * 0.05 + 9.0));
  // A drive is cast, with a joint every three metres.
  if (kind > 4.5) tint = vec3(0.40, 0.385, 0.355) * (0.84 + 0.26 * noise(p * 0.5)) * (0.94 + 0.12 * grit) * (1.0 - 0.4 * smoothstep(0.03 + px, 0.01, abs(fract(y / 3.0) - 0.5) * 3.0));
  // The gutter.
  tint = mix(tint, vec3(0.38, 0.365, 0.34), (main_ + town) * smoothstep(-0.42 - px, -0.38, out_));
  #else
  if (round_ > 0.5 || out_ > 0.0 || kind > 2.5) discard;
  float far_ = min(vEnds.x, vEnds.y), aa = max(px, 0.012), paint = 0.0; vec3 color = vec3(0.62, 0.61, 0.58);
  float u = vRoad.x;
  #define LINE(at, half_) smoothstep(half_ + aa, half_ - aa * 0.5, abs(at))
  if (kind < 0.5) {
    paint = max(LINE(x - 5.55, 0.07), LINE(x - 1.83, 0.06) * step(fract(y / 12.2), 0.25));
  } else if (kind < 1.5) {
    if (far_ < 13.0) discard;
    float middle = LINE(x - 0.13, 0.055);
    paint = max(middle, max(LINE(x - 3.6, 0.055) * step(fract(y / 12.2), 0.25), LINE(x - 6.85, 0.055)));
    if (middle > 0.0) color = vec3(0.60, 0.40, 0.06);
  } else if (kind < 2.5) {
    if (far_ < 6.0) discard;
    paint = LINE(x - 3.2, 0.06);
  }
  paint *= 0.55 + 0.45 * smoothstep(0.25, 0.6, noise(p * 2.3) * 0.6 + noise(p * 11.0) * 0.4);
  if (paint < 0.02) discard;
  tint = color;
  float cover = paint;
  #endif
  c = daylight(tint, vec3(0.0, 1.0, 0.0), shade);
  // A lamp every sixty metres of a street, on one side of it, and high ones over a freeway.
  vec2 lamp = vec2(vRoad.x - wide * 0.7, (fract(y / 60.0) - 0.5) * 60.0);
  float pool = round_ > 0.5 ? 0.25 : big > 0.5 ? 0.45 + 0.3 * cos(y * 0.105) : exp(-dot(lamp, lamp) * 0.011);
  c += tint * vec3(1.0, 0.62, 0.30) * (0.08 + 1.1 * pool) * uNight;
  #else
  vec3 raw = seen(p);
  c = deepen(raw, 1.0);
  // Turf where the photograph is green, and dry ground where it isn't.
  float lush = smoothstep(-0.015, 0.05, c.g - c.r * 1.02), near = smoothstep(0.35, 0.05, px);
  float broad = noise(p * 0.09) * 0.5 + noise(p * 0.37) * 0.5, tuft = noise(p * 1.9) * 0.5 + noise(p * 5.3) * 0.5, blade = noise(p * vec2(21.0, 17.0));
  c *= 0.80 + 0.40 * broad;
  vec3 turf = c * mix(vec3(1.0), vec3(0.78, 1.02, 0.62), 0.5) * (0.62 + 0.76 * mix(0.5, tuft * 0.6 + blade * 0.4, near));
  vec3 dry = c * (0.80 + 0.40 * mix(0.5, tuft * 0.5 + blade * 0.5, near));
  dry = mix(dry, dry * vec3(0.72, 0.80, 0.52), smoothstep(0.55, 0.75, noise(p * 0.8) * 0.6 + tuft * 0.4) * 0.8 * near);
  c = daylight(mix(dry, turf, lush), normalize(vFace), shade) + c * vec3(1.0, 0.55, 0.22) * 0.10 * uNight;
  #endif
  gl_FragColor = vec4(c, 1.0);
  #if defined(LAYER) && LAYER == 2
  gl_FragColor.a = cover;
  #endif
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
  #include <fog_fragment>
}`;

interface Square {
  group: THREE.Group;
  heights: Float32Array;
  rise: THREE.IUniform<number>;
  /** How far it has come in, 0 to 1. */
  shown: number;
  uIn: THREE.IUniform<number>;
  dispose(): void;
}

export interface Ride {
  readonly group: THREE.Group;
  /** Brings what lies round a place, in metres, and lets go of what doesn't. With no place it lets go of everything. */
  near(x?: number, y?: number): void;
  /** Whether the ground there is up. */
  ready(x: number, y: number): boolean;
  /** Height of the road there in units of the map, or nothing where no square is up. */
  at(X: number, Z: number): number | undefined;
  /** Puts the ground at a place on the height that the map has there. */
  land(x: number, y: number): void;
  /** From 0 to 1, how much of it is to be seen instead of the map, and whether that is all there is to see. */
  shown: number;
  readonly whole: boolean;
  /** Moves its squares on, with the sky and the haze as they are at this hour round the camera. */
  step(s: number, eye: THREE.Vector3, exposure: number): void;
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

export function makeRide(town: Town, net: Net, land: Land, yards: Yard[], lots: () => Lot[], fog: THREE.Fog, book: () => Promise<Book>, prepare: (o: THREE.Object3D) => Promise<unknown>, light: boolean): Ride {
  const [wide, tall] = [town.wide / SIDE, town.tall / SIDE];
  const have = Uint8Array.from(atob(STREETS.have), (c) => c.charCodeAt(0));
  const there = (i: number, j: number) => i >= 0 && j >= 0 && i < wide && j < tall && ((have[(j * wide + i) >> 3]! >> ((j * wide + i) & 7)) & 1) === 1;
  const group = new THREE.Group();
  group.scale.setScalar(M);
  /** The sky, which is all haze from the horizon down. */
  const sky = new THREE.Mesh(
    new THREE.SphereGeometry(HAZE[1], 24, 16),
    new THREE.ShaderMaterial({
      name: "ride sky",
      side: THREE.BackSide,
      depthTest: false,
      depthWrite: false,
      uniforms: { uLow: { value: new THREE.Color() }, uHigh: { value: new THREE.Color() }, uIn: { value: 0 } },
      vertexShader: "varying vec3 vWay; void main() { vWay = position; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }",
      fragmentShader: `uniform vec3 uLow, uHigh; uniform float uIn; varying vec3 vWay;\n${NOISE}\nvoid main() { if (uIn < 1.0 && hash(floor(gl_FragCoord.xy)) > uIn) discard; gl_FragColor = vec4(mix(uLow, uHigh, smoothstep(0.0, 0.5, normalize(vWay).y)), 1.0); }`,
    }),
  );
  sky.renderOrder = -10;
  sky.frustumCulled = false;
  const all = new THREE.Group().add(sky, group);

  /* ---------- Which streets run through each square ---------- */
  let through: Map<number, number[]> | undefined;
  function* sort(): Generator<void, Map<number, number[]>> {
    const map = new Map<number, number[]>();
    for (let i = 0; i < net.from.length; i++) {
      const [a, b] = [net.from[i]!, net.to[i]!];
      let [x0, x1, y0, y1] = [Math.min(net.x[a]!, net.x[b]!), Math.max(net.x[a]!, net.x[b]!), Math.min(net.y[a]!, net.y[b]!), Math.max(net.y[a]!, net.y[b]!)];
      for (let k = net.bend[i]!; k < net.bend[i + 1]!; k += 2) {
        [x0, x1] = [Math.min(x0, net.bends[k]!), Math.max(x1, net.bends[k]!)];
        [y0, y1] = [Math.min(y0, net.bends[k + 1]!), Math.max(y1, net.bends[k + 1]!)];
      }
      for (let j = Math.floor((y0 - town.y - 12) / SIDE); j <= Math.floor((y1 - town.y + 12) / SIDE); j++)
        for (let q = Math.floor((x0 - town.x - 12) / SIDE); q <= Math.floor((x1 - town.x + 12) / SIDE); q++) {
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
  const paint = (name: string, defines: Record<string, string | number>, own: Record<string, THREE.IUniform>, more: THREE.ShaderMaterialParameters = {}) =>
    new THREE.ShaderMaterial({
      name: `ride ${name}`,
      lights: true,
      fog: true,
      defines: { SIDE: SIDE.toFixed(1), STEP: (SIDE / DOTS).toFixed(4), WALK: WALK.toFixed(2), ...defines },
      uniforms: { ...THREE.UniformsUtils.clone(THREE.UniformsLib.lights), ...THREE.UniformsUtils.clone(THREE.UniformsLib.fog), uSun: land.sky.uSun, uBeam: land.sky.uBeam, uSky: land.sky.uSky, uNight: land.sky.uNight, uDim: land.sky.uDim, ...own },
      vertexShader: VERTEX,
      fragmentShader: FRAGMENT,
      ...more,
    });
  const halves = `(k < 0.5 ? ${HALF[0]!.toFixed(1)} : k < 1.5 ? ${HALF[1]!.toFixed(1)} : k < 2.5 ? ${HALF[2]!.toFixed(1)} : k < 4.5 ? ${HALF[3]!.toFixed(1)} : ${HALF[6]!.toFixed(1)})`;
  /** They lie on the ground without hiding one another, whichever is drawn first. */
  const laid = { transparent: false, depthWrite: false, side: THREE.DoubleSide } as const;
  const mixed = { ...laid, blending: THREE.CustomBlending, blendSrc: THREE.SrcAlphaFactor, blendDst: THREE.OneMinusSrcAlphaFactor } as const;
  const layers = (own: Record<string, THREE.IUniform>) => [0, 1, 2].map((n) => paint(`road ${n}`, { LAYER: n, EXTRA: n ? "0.0" : (WALK + 0.1).toFixed(2), "HALF_OF(k)": halves }, own, n === 2 ? mixed : laid));

  /* ---------- One square ---------- */
  const yards_ = town.plants.map(([, , x, y], i) => ({ x: x + yards[i]!.x, y: y + yards[i]!.y, off: fence((yards[i]!.turn * Math.PI) / 180), out: [[x + yards[i]!.x, y + yards[i]!.y], ...yards[i]!.out.map(([a, b]) => [x + a, y + b])] as [number, number][] }));
  /** How far a place is from the line between two others. */
  const from = (x: number, y: number, [ax, ay]: readonly [number, number], [bx, by]: readonly [number, number]) => {
    const f = clamp(((x - ax) * (bx - ax) + (y - ay) * (by - ay)) / ((bx - ax) ** 2 + (by - ay) ** 2 || 1));
    return Math.hypot(ax + (bx - ax) * f - x, ay + (by - ay) * f - y);
  };
  /** Whether a place lies within `room` of a yard or of the way out of it. */
  const taken = (o: (typeof yards_)[number], x: number, y: number, room: number) => o.off(x - o.x, o.y - y) < room || o.out.some((b, k) => k > 0 && from(x, y, o.out[k - 1]!, b) < room + 3);
  /** The middle of a lot's slab. */
  const middle = ({ gate, slab }: Lot): [number, number] => [gate.x + gate.dx * setBack(gate, slab[1]), gate.y + gate.dy * setBack(gate, slab[1])];
  /** The same for a lot and the track that leads to it. */
  const cleared = (o: Lot, x: number, y: number, room: number) => {
    const at = middle(o);
    const { gate, slab } = o;
    return Math.hypot(at[0] - x, at[1] - y) < Math.hypot(...slab) / 2 + 9 + room || from(x, y, [gate.x, gate.y], at) < 13 + room || (gate.track !== undefined && from(x, y, gate.track, [gate.x + gate.dy * 15, gate.y - gate.dx * 15]) < 5 + room);
  };

  function* build(i: number, j: number, bytes: Uint8Array, picture: THREE.Texture, trees: Book): Generator<void, Square> {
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
    const sizes = [next(), next(), next(), next()] as const;
    p += sizes[0];
    let end = p + sizes[1];

    /* Ground. */
    const n = GRADE + 1;
    const heights = new Float32Array(n * n);
    for (let k = 0, h = 0; p < end; k++) heights[k] = (h = k ? h + back(next()) : next()) / 10;
    /** Height at a place of this square, on the very triangles that are drawn. */
    const foot = (x: number, y: number) => {
      const [a, b] = [clamp(x / CELL, 0, GRADE - 1e-4), clamp(y / CELL, 0, GRADE - 1e-4)];
      const [q, r] = [Math.floor(a), Math.floor(b)];
      const [f, g, k] = [a - q, b - r, r * n + q];
      return f + g < 1 ? heights[k]! * (1 - f - g) + heights[k + 1]! * f + heights[k + n]! * g : heights[k + n + 1]! * (f + g - 1) + heights[k + 1]! * (1 - g) + heights[k + n]! * (1 - f);
    };
    const pos = new Float32Array(n * n * 3);
    for (let r = 0; r < n; r++) for (let q = 0; q < n; q++) pos.set([q * CELL, heights[r * n + q]!, -r * CELL], (r * n + q) * 3);
    const index: number[] = [];
    for (let r = 0; r < GRADE; r++) for (let q = 0; q < GRADE; q++) {
      const k = r * n + q;
      index.push(k, k + 1, k + n, k + 1, k + n + 1, k + n);
    }
    const floor = new THREE.BufferGeometry();
    floor.setAttribute("position", new THREE.BufferAttribute(pos, 3));
    floor.setIndex(index);
    floor.computeVertexNormals();
    yield;

    /* Streets. */
    const l: Lines = { at: [], side: [], road: [], ends: [], index: [] };
    const corner = (x: number, y: number, sx: number, sy: number, road: readonly [number, number, number], ends: readonly [number, number], w: number) => {
      l.at.push(x, foot(x + sx * w, y + sy * w) + LIFT, -y);
      l.side.push(sx, -sy);
      l.road.push(...road);
      l.ends.push(...ends);
    };
    /** Where the streets of this square run, every few metres: for the houses to face, and for what must not stand on them. */
    const runs = new Map<number, [x: number, y: number, half: number][]>();
    const cell = (x: number, y: number) => Math.floor(y / 25 + 40) * 1000 + Math.floor(x / 25 + 40);
    /** Ends and crossings with the widest street that meets there. */
    const nodes = new Map<number, number>();
    /** A disc of road, or of whatever lies beside it. */
    const disc = (x: number, y: number, r: number, kind: number) => {
      const at = l.at.length / 3;
      for (const [sx, sy] of [[-1, -1], [1, -1], [1, 1], [-1, 1]] as const) corner(x, y, sx, sy, [0, 0, kind], [-2, -r], r);
      l.index.push(at, at + 1, at + 2, at, at + 2, at + 3);
    };
    /** A strip along a line, which is `first` metres from a crossing where it starts and `last` where it ends. */
    const strip = (line: [number, number][], kind: number, first: number, last: number) => {
      const half = HALF[kind]!;
      const dense: [number, number][] = [line[0]!];
      for (let k = 1; k < line.length; k++) {
        const [[ax, ay], [bx, by]] = [line[k - 1]!, line[k]!];
        const m = Math.ceil(Math.hypot(bx - ax, by - ay) / 11);
        for (let q = 1; q <= m; q++) dense.push([ax + ((bx - ax) * q) / m, ay + ((by - ay) * q) / m]);
      }
      const gone = [0];
      for (let k = 1; k < dense.length; k++) gone.push(gone[k - 1]! + Math.hypot(dense[k]![0] - dense[k - 1]![0], dense[k]![1] - dense[k - 1]![1]));
      const long = gone.at(-1)!;
      const w = half + WALK;
      let was = -1;
      dense.forEach(([x, y], k) => {
        const [a, b] = [dense[Math.max(0, k - 1)]!, dense[Math.min(dense.length - 1, k + 1)]!];
        const [dx, dy] = [b[0] - a[0], b[1] - a[1]];
        const d = Math.hypot(dx, dy) || 1;
        if (x > -30 && x < SIDE + 30 && y > -30 && y < SIDE + 30 && kind !== 0) {
          const key = cell(x, y);
          const list = runs.get(key);
          if (list) list.push([x, y, half]);
          else runs.set(key, [[x, y, half]]);
        }
        // Each stretch belongs to the square that its middle lies in.
        const own = (q: number) => {
          const [e, f] = [dense[q]!, dense[q + 1]];
          if (!f) return false;
          const [mx, my] = [(e[0] + f[0]) / 2, (e[1] + f[1]) / 2];
          return mx >= 0 && mx < SIDE && my >= 0 && my < SIDE;
        };
        const [before, after] = [k > 0 && own(k - 1), own(k)];
        if (!before && !after) return void (was = -1);
        const at = l.at.length / 3;
        for (const e of [-1, 1]) corner(x, y, (-dy / d) * e, (dx / d) * e, [e, gone[k]!, kind], [first + gone[k]!, last + long - gone[k]!], w);
        if (before && was >= 0) l.index.push(was, was + 1, at, at, was + 1, at + 1);
        was = at;
      });
    };
    /** What is drawn later lies on top: small streets, main roads, ramps, and then the freeways that cross over them. */
    const rank = (kind: number) => [3, 1, 2, 0, 0][kind]!;
    const mine = [...(through!.get(j * 1000 + i) ?? [])].sort((a, b) => rank(net.kind[a]!) - rank(net.kind[b]!));
    for (const s of mine)
      for (const a of [net.from[s]!, net.to[s]!]) {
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
      strip(line, kind, meet[net.from[s]!]! > 2 ? 0 : 1e4, meet[net.to[s]!]! > 2 ? 0 : 1e4);
      if (count % 40 === 39) yield;
    }
    close(3);
    /* Lots, and the tracks that lead to them. */
    for (const o of sites) {
      const [mx, my] = middle(o);
      const { gate, slab } = o;
      if (gate.track) strip([[gate.track[0] - west, gate.track[1] - south], [gate.x - west, gate.y - south], [gate.rest[0]![0] - west, gate.rest[0]![1] - south]], TRACK, 1e4, 1e4);
      if (mx < west || mx >= west + SIDE || my < south || my >= south + SIDE) continue;
      const front = setBack(gate, slab[1]) - slab[1] / 2 - 11;
      strip([[gate.x - west, gate.y - south], [mx - west, my - south]], TRACK, 1e4, 1e4);
      disc(gate.x + gate.dx * front - west, gate.y + gate.dy * front - south, 14, TRACK);
      disc(mx - west, my - south, Math.hypot(...slab) / 2 + 3.5, TRACK);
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
      const turn = ((what >> 1) / 64) * Math.PI;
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
      const id = 0.02 + 0.96 * ((((i * 7 + j * 13) % 97) * 0.41421 + count * 0.61803399) % 1);
      /** From the building's own two directions, m from its middle, to the square. */
      const own = (u: number, v: number): [number, number] => [x + u * c - v * s, -(y + u * s + v * c)];
      const base = Math.max(foot(x, y), ...[[-w, -d], [w, -d], [w, d], [-w, d]].map(([u, v]) => foot(x + (u! * c - v! * s) / 2, y + (u! * s + v! * c) / 2) - 0.6));
      for (let u = -w / 2; u <= w / 2; u += 3) for (let v = -d / 2; v <= d / 2; v += 3) {
        const [a, b] = own(u, v);
        const [q, r] = [Math.floor(a / 4), Math.floor(-b / 4)];
        if (q >= 0 && q < 250 && r >= 0 && r < 250) full[r * 250 + q] = 1;
      }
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
      if ((what & 1) === 1 && w * d < 1100 && Math.min(w, d) < 26 && Math.min(w, d) > 5) {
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
          for (let q = 0; q < strips; q++) {
            const at = l.at.length / 3;
            for (const f of [q, q + 1]) for (const g of [d0, d1]) {
              const [m, k] = spot(deep + out + (reachOut * f) / strips, g);
              l.at.push(m, foot(m, -k) + LIFT, k);
              l.side.push(0, 0);
              l.road.push(0, (reachOut * f) / strips, 5);
              l.ends.push(1e4, 1e4);
            }
            l.index.push(...(flip ? [at, at + 2, at + 1, at + 1, at + 2, at + 3] : [at, at + 1, at + 2, at + 1, at + 3, at + 2]));
          }
        }
      } else {
        const tallest = h || (w * d > 1500 ? 7.5 : w * d > 300 ? 5.2 : 3.4);
        const top = base + tallest;
        const [a, b] = [w / 2, d / 2];
        const q = [own(-a, -b), own(a, -b), own(a, b), own(-a, b)] as const;
        const what_ = (w * d > 160 ? SHOP : HOUSE) + id;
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
          const e = [own(u * w - 1.3, v * d - 0.9), own(u * w + 1.3, v * d - 0.9), own(u * w + 1.3, v * d + 0.9), own(u * w - 1.3, v * d + 0.9)] as const;
          e.forEach((m, o) => built.wall(m, e[(o + 1) % 4]!, top, 0, top + 1.3, top + 1.3, -1));
          built.face(e.map(([m, k_]) => [m, top + 1.3, k_] as const), e.map(() => [0, 0, 0, -1] as const));
        }
      }
      if (count % 24 === 23) yield;
    }
    p = end;
    yield;

    /* Trees. */
    const cards: Card[] = [];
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
      if (sites.some((o) => cleared(o, gx, gy, crown - 1)) || own_.some((o) => taken(o, gx, gy, crown + 1.5))) continue;
      const height = Math.min(16, crown * (1.55 + 0.7 * ((count * 0.754878) % 1)) + 1.2);
      const odds = WOODS[zone]![height < 5 ? 0 : height < 10.5 ? 1 : 2]!;
      let left = ((count * 0.618034) % 1) * odds.reduce((v, w) => v + w, 0);
      cards.push({ kind: Math.max(0, odds.findIndex((w) => (left -= w) < 0)), x, y: foot(x, y), z: -y, height, crown, yaw: count * 2.399963 });
      if (count % 1500 === 1499) yield;
    }

    const uIn = { value: 0 };
    const own = { uTile: { value: picture }, uIn };
    const roads = new THREE.BufferGeometry();
    roads.setAttribute("position", new THREE.Float32BufferAttribute(l.at, 3));
    roads.setAttribute("aSide", new THREE.Float32BufferAttribute(l.side, 2));
    roads.setAttribute("aRoad", new THREE.Float32BufferAttribute(l.road, 3));
    roads.setAttribute("aEnds", new THREE.Float32BufferAttribute(l.ends, 2));
    roads.setIndex(l.index);
    yield;
    const blocks = built.done();
    const [ground, stone] = [new THREE.Mesh(floor, paint("ground", {}, own)), new THREE.Mesh(blocks, paint("blocks", { BLOCKS: "" }, own))];
    stone.castShadow = true;
    const strips = layers(own).map((m) => new THREE.Mesh(roads, m));
    const rise = { value: 0 };
    const woods = trees.plant(cards, rise);
    woods.geometry.boundingSphere = new THREE.Sphere(new THREE.Vector3(SIDE / 2, heights[(n * n) >> 1]!, -SIDE / 2), SIDE * 0.76);
    woods.frustumCulled = true;
    const parts = [ground, ...strips, stone];
    parts.forEach((o, k) => {
      o.receiveShadow = true;
      o.renderOrder = k < 4 ? k - 6 : 0;
      o.matrixAutoUpdate = false;
    });
    blocks.computeBoundingSphere();
    const square = new THREE.Group().add(...parts, woods);
    square.position.set(west, 0, -south);
    return {
      group: square,
      heights,
      rise,
      shown: 0,
      uIn,
      dispose() {
        for (const g of [floor, roads, blocks, woods.geometry]) g.dispose();
        for (const o of [...parts, woods]) (o.material as THREE.Material).dispose();
        woods.customDepthMaterial?.dispose();
        picture.dispose();
      },
    };
  }

  /* ---------- Coming and going ---------- */
  const squares = new Map<string, Square | "coming" | "none">();
  let wanted = new Set<string>();
  /** Goes up when all of them are let go of. What was on its way then has come for nothing. */
  let age = 0;
  let [turn, sorted]: [Promise<unknown>, Promise<unknown> | undefined] = [Promise.resolve(), undefined];
  const fetched = async (name: string, born: number) => {
    const [i, j] = name.split("-").map(Number) as [number, number];
    sorted ??= slowly(sort()).then((map) => (through = map));
    const [answer, trees] = await Promise.all([fetch(`${STREETS.folder}/${name}.bin`), book(), sorted]);
    if (!answer.ok) throw Error(`${name}: ${answer.status}`);
    const bytes = new Uint8Array(await answer.arrayBuffer());
    // The photograph comes first, after the four lengths.
    let [p, sizes] = [0, [] as number[]];
    while (sizes.length < 4) {
      let [n, power] = [0, 1];
      for (;;) {
        const b = bytes[p++]!;
        n += (b & 127) * power;
        if (b < 128) break;
        power *= 128;
      }
      sizes = [...sizes, n];
    }
    const picture = new THREE.Texture(await createImageBitmap(new Blob([bytes.slice(p, p + sizes[0]!)], { type: "image/webp" })));
    picture.flipY = false;
    picture.colorSpace = THREE.SRGBColorSpace;
    picture.generateMipmaps = false;
    picture.minFilter = THREE.LinearFilter;
    picture.needsUpdate = true;
    // One after another, so that two don't fight over the time between pictures.
    const mine = turn.then(async () => {
      if (!wanted.has(name) || born !== age) return undefined;
      const square = await slowly(build(i, j, bytes, picture, trees));
      await prepare(square.group);
      return square;
    });
    turn = mine.catch(() => {});
    return mine;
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
  const height = (x: number, y: number) => {
    const s = squareAt(x, y);
    if (!s) return;
    const n = GRADE + 1;
    const [u, v] = [(x - town.x) % SIDE, (y - town.y) % SIDE];
    const [a, b] = [Math.min(u / CELL, GRADE - 1e-4), Math.min(v / CELL, GRADE - 1e-4)];
    const [q, r] = [Math.floor(a), Math.floor(b)];
    const [f, g, k, h] = [a - q, b - r, r * n + q, s.heights];
    return (f + g < 1 ? h[k]! * (1 - f - g) + h[k + 1]! * f + h[k + n]! * g : h[k + n + 1]! * (f + g - 1) + h[k + 1]! * (1 - g) + h[k + n]! * (1 - f)) + LIFT;
  };
  const high = new THREE.Color();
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
        for (const a of [-reach, 0, reach]) for (const b of [-reach, 0, reach]) {
          const [i, j] = [Math.floor((x + a - town.x) / SIDE), Math.floor((y + b - town.y) / SIDE)];
          if (there(i, j)) out.add(`${i}-${j}`);
        }
        return out;
      };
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
    at(X, Z) {
      const h = height(X / M, -Z / M);
      return h === undefined ? undefined : group.position.y + h * M;
    },
    land(x, y) {
      group.position.y = land.at(land.X(x), land.Z(y)) - (height(x, y) ?? 0) * M;
    },
    shown: 0,
    get whole() {
      return ride.shown === 1 && [...wanted].every((name) => {
        const q = squares.get(name);
        return typeof q !== "object" || q.shown === 1;
      });
    },
    step(s, eye, exposure) {
      for (const q of squares.values()) {
        if (typeof q !== "object") continue;
        q.shown = Math.min(1, q.shown + s * 1.4);
        q.uIn.value = q.shown * ride.shown;
        q.rise.value = Math.max(0.001, 1 - (1 - q.uIn.value) ** 3);
      }
      all.visible = ride.shown > 0;
      sky.position.copy(eye);
      const { uLow, uHigh, uIn } = sky.material.uniforms as Record<"uLow" | "uHigh" | "uIn", THREE.IUniform>;
      uIn.value = ride.shown;
      const [blue, beam, night] = [land.sky.uSky.value as THREE.Color, land.beam, land.night];
      fog.color.setRGB(blue.r * 0.55 + beam.r * 0.06 + 0.05 * night, blue.g * 0.55 + beam.g * 0.06 + 0.03 * night, blue.b * 0.55 + beam.b * 0.06 + 0.016 * night);
      filmic(fog.color, exposure).getRGB(uLow.value, THREE.SRGBColorSpace);
      filmic(high.copy(blue).multiplyScalar(0.42), exposure).getRGB(uHigh.value, THREE.SRGBColorSpace);
      // Away from here nothing lies in haze.
      const k = Math.max(1e-5, ride.shown);
      [fog.near, fog.far] = [HAZE[0] / k, HAZE[1] / k];
    },
  };
  return ride;
}
