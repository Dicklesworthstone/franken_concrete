/**
 * IH 35 over SH 71 in Austin, Texas, round the column of `models/bridge-column.ts`: the ground, thirteen bridges, buildings,
 * trees and lighting masts, each where the laser survey of 2017 measured it, under the aerial photographs of 2010. Nine of
 * the bridges stood when the column was cast. The other four came with it, and `later` shows them.
 *
 * Ours: the railings' profile, the beams and columns under the decks where the survey did not see them, the lanes of the
 * ramps, the species of the trees, and the traffic.
 *
 * Metres, as `models/bridge-column.ts` counts them: y = 0 is the top of its footing, +z bears 241.2° and +x 151.2°.
 */
import * as THREE from "three";
import { carsInSteps, type CarKind, type Cars, PAINTS, type Parked } from "../../models/cars";
import { type Book, type Card, pictureBook } from "../../models/tree-cards";
import { cells, type Interchange, type Surroundings } from "../../records";
import { OUTLINE } from "../../models/bridge-column";
import { HIGH } from "../../scenarios/column";
import { back, numbers } from "./fleet-net";
import { type ForestOptions, makeForest, prepareTrees, type Placement, type Species } from "../../models/trees";
import { CONCRETE, faces, HOUSE, NOISE, SHOP, WALL } from "./fleet-walls";
import { photo } from "./photo";
import { clamp, mix, smooth } from "./stage";

/** The trees of its picture book. */
const KINDS: { species: Species; seed: number }[] = [
  { species: "plateauoak", seed: 1 },
  { species: "plateauoak", seed: 2 },
  { species: "ashejuniper", seed: 1 },
  { species: "ashejuniper", seed: 2 },
];

const TURN = (241.2 * Math.PI) / 180;
const [SIN, COS] = [Math.sin(TURN), Math.cos(TURN)];
/** What is subtracted from a compass bearing to have the scene's, in which −z counts as north. */
export const BEARING = 61.2;
/** Half the widths of the three pieces of ground, and how much higher the wide one's zero lies than the footing. */
const [NEAR, ROUND, FAR] = [200, 800, 3200];
const LIFT = -5.1;
/** How near the camera a car gets its finer model, m. */
const FINE = 62;
/** East and north of the column to the scene's x and z. */
const here = (e: number, n: number): [number, number] => [-e * COS + n * SIN, e * SIN + n * COS];

/* ---------- What it is drawn with ---------- */

interface Sun {
  /** What the sky gives, for windows. */
  sky: THREE.Color;
}
function materials(near: THREE.Texture, round: THREE.Texture, far: THREE.Texture, { sky }: Sun) {
  far.wrapS = far.wrapT = THREE.MirroredRepeatWrapping;
  const land = new THREE.MeshStandardMaterial({ name: "austin land", roughness: 0.96, metalness: 0 });
  land.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, { uNear: { value: near }, uRound: { value: round }, uFar: { value: far }, uSky: { value: sky }, uNight: { value: 0 } });
    s.vertexShader = s.vertexShader
      .replace("#include <common>", "#include <common>\nattribute vec4 aWall;\nattribute vec2 aLie;\nvarying vec4 vWall;\nvarying vec2 vLie;\nvarying vec3 vSpot;\nvarying float vUp;")
      .replace("#include <begin_vertex>", "#include <begin_vertex>\nvWall = aWall; vLie = aLie; vSpot = position; vUp = normal.y;");
    s.fragmentShader = s.fragmentShader
      .replace(
        "#include <common>",
        `#include <common>
uniform sampler2D uNear, uRound, uFar; uniform vec3 uSky; uniform float uNight;
varying vec4 vWall; varying vec2 vLie; varying vec3 vSpot; varying float vUp;
${NOISE}
${WALL}
// The photographs were taken in haze under a high sun. This gives them back their depth.
vec3 deep(vec3 c) { c.b = min(c.b, 0.49 * (c.r + c.g)); c = pow(c * vec3(0.95, 1.0, 0.98), vec3(1.42)) * 0.84; c = max(mix(vec3(dot(c, vec3(0.3, 0.6, 0.1))), c, 1.2), 0.0); return c * mix(vec3(1.0), vec3(0.86, 0.80, 0.70), smoothstep(0.22, 0.52, c.g)); }
float skyShare;`,
      )
      .replace(
        "#include <color_fragment>",
        `#include <color_fragment>
{
  skyShare = 1.0;
  vec3 c;
  if (vWall.w != 0.0) { vec3 glow; c = wall(vWall, glow); }
  else {
    vec2 p = vSpot.xz;
    float out_ = max(abs(p.x), abs(p.y));
    vec2 en = vec2(-p.x * ${COS.toFixed(6)} + p.y * ${SIN.toFixed(6)}, p.x * ${SIN.toFixed(6)} + p.y * ${COS.toFixed(6)});
    float wide = max(abs(en.x), abs(en.y));
    // Each piece of ground stops where the finer one begins.
    if (vLie.y > 0.5 && out_ < ${(NEAR - 0.6).toFixed(1)}) discard;
    if (vLie.y > 1.5 && wide < ${(ROUND - 4).toFixed(1)}) discard;
    c = texture2D(uFar, vec2(en.x, -en.y) / ${(2 * FAR).toFixed(1)} + 0.5).rgb;
    if (vLie.y < 1.5) c = mix(texture2D(uRound, vec2(en.x, -en.y) / ${(2 * ROUND).toFixed(1)} + 0.5).rgb, c, smoothstep(700.0, 798.0, wide));
    float px = max(length(dFdx(p)), length(dFdy(p)));
    if (vLie.y < 0.5) c = mix(texture2D(uNear, p / ${(2 * NEAR).toFixed(1)} + 0.5).rgb, c, smoothstep(178.0, 198.0, out_));
    // Nearer than the photograph is sharp, turf, gravel and tar carry it on.
    float turf = smoothstep(-0.005, 0.04, c.g - max(c.r, c.b * 1.08));
    float close = smoothstep(0.9, 0.12, px);
    float fine = noise(p * 1.7) * 0.4 + noise(p * 5.3) * 0.35 + noise(p * 17.0) * 0.25;
    float patchy = noise(p * 0.23) * 0.45 + noise(p * 0.71) * 0.55;
    c = deep(c) * (1.0 + close * mix(0.18, 0.75, turf) * (fine - 0.5)) * (1.0 + smoothstep(3.0, 0.6, px) * mix(0.12, 0.34, turf) * (patchy - 0.5));
    c = mix(c, c * vec3(1.12, 1.0, 0.72), turf * close * smoothstep(0.5, 0.75, noise(p * 0.31) * 0.6 + noise(p * 0.9) * 0.4) * 0.6);
    // What is steep in the cut is no turf: walls between ledges, and paved banks under the bridges.
    float steep = vLie.y < 0.5 ? smoothstep(0.94, 0.80, vUp) * smoothstep(196.0, 184.0, out_) : 0.0;
    vec3 paved = mix(vec3(0.30, 0.285, 0.26), vec3(0.43, 0.41, 0.375), noise(vec2(p.x + p.y, vSpot.y * 0.6) * 0.45) * 0.6 + noise(p * 3.1) * 0.4);
    paved *= 1.0 - 0.3 * smoothstep(0.55, 0.85, noise(vec2((p.x - p.y) * 1.9, vSpot.y * 0.16)));
    float course = abs(fract(vSpot.y / 1.2) - 0.5) * 1.2, cw = fwidth(vSpot.y);
    paved *= 1.0 - 0.35 * smoothstep(0.03 + cw, 0.0, 0.6 - course) * smoothstep(0.5, 0.15, cw);
    c = mix(c, paved, steep);
    skyShare = vLie.x;
  }
  diffuseColor.rgb = c;
}`,
      )
      .replace("#include <aomap_fragment>", "reflectedLight.indirectDiffuse *= skyShare;\nreflectedLight.indirectSpecular *= skyShare * 0.4;");
  };
  land.customProgramCacheKey = () => "austin land";

  const road = new THREE.MeshStandardMaterial({ name: "austin decks", roughness: 0.92, metalness: 0 });
  const joints = { value: Array.from({ length: JOINTS }, () => new THREE.Vector4()) };
  road.onBeforeCompile = (s) => {
    s.uniforms.uJoint = joints;
    s.vertexShader = s.vertexShader
      .replace("#include <common>", "#include <common>\nattribute vec4 aLane;\nattribute float aOpen;\nattribute vec2 aJoints;\nflat varying vec2 vJoints;\nvarying vec4 vLane;\nvarying vec3 vSpot;\nvarying float vOpen;")
      .replace("#include <begin_vertex>", "#include <begin_vertex>\nvLane = aLane; vSpot = position; vOpen = aOpen; vJoints = aJoints;");
    s.fragmentShader = s.fragmentShader
      .replace(
        "#include <common>",
        `#include <common>
varying vec4 vLane; varying vec3 vSpot; varying float vOpen;
// Which of the joints are this deck's: the first one, and how many. Each is a place and the way it runs.
flat varying vec2 vJoints;
uniform vec4 uJoint[${JOINTS}];
// What drips from engines darkens the middle of a lane, by its number from the median: measured on the photographs.
float oil(float k, float n) {
  if (n > 4.5) return k < 1.5 ? 0.04 : k < 2.5 ? 0.14 : k < 3.5 ? 0.30 : 0.24;
  if (n > 2.5) return k < 0.5 ? 0.07 : k < 1.5 ? 0.34 : k < 2.5 ? 0.17 : 0.09;
  return 0.16;
}
${NOISE}
// A painted line of this half width at a distance, and never thinner than a dot shows it.
float stripe(float d, float wide, float px) { return smoothstep(wide + px * 0.6, wide - px * 0.4, abs(d)) * min(1.0, wide * 2.0 / max(px, 1e-4)); }`,
      )
      .replace(
        "#include <color_fragment>",
        `#include <color_fragment>
{
  // Metres along the way and to the right of its yellow line, how many lanes it has, and how wide each is.
  float s = vLane.x, u = vLane.y, n = vLane.z, w = vLane.w;
  float cloud = noise(vec2(s * 0.11, u * 0.5)) * 0.5 + noise(vec2(s * 0.7, u * 1.7)) * 0.3 + noise(vec2(s * 3.1, u * 5.0)) * 0.2;
  vec3 c = mix(vec3(0.36, 0.345, 0.32), vec3(0.50, 0.48, 0.445), cloud);
  // How far the nearest joint is.
  float gap = 1e3;
  for (int i = int(vJoints.x + 0.5); i < int(vJoints.x + vJoints.y + 0.5); i++) {
    vec2 off = vSpot.xz - uJoint[i].xy;
    if (abs(dot(off, uJoint[i].zw)) < 17.0) gap = min(gap, abs(off.x * uJoint[i].w - off.y * uJoint[i].z));
  }
  if (n > 0.5) {
    float px = fwidth(u), ps = fwidth(s);
    float near = smoothstep(0.05, 0.012, max(px, ps));
    c *= 1.0 + near * 0.22 * (noise(vec2(s * 41.0, u * 60.0)) - 0.5);
    if (u > 0.0 && u < n * w) {
      float k = floor(u / w), f = (fract(u / w) - 0.5) * w, worn = 0.75 + 0.5 * noise(vec2(s * 0.23, k * 7.0));
      c *= 1.0 - oil(k, n) * worn * exp(-pow(f / 0.60, 2.0));
    } else c *= vec3(1.08, 1.055, 1.0);
    // Transverse grooves, and a sealed crack here and there.
    c *= 1.0 - near * 0.10 * smoothstep(0.35, 0.5, abs(fract(s / 0.025) - 0.5)) * smoothstep(0.02, 0.006, ps);
    float grain = 0.86 + 0.14 * noise(vec2(s * 9.0, u * 30.0));
    c = mix(c, vec3(0.62, 0.40, 0.045) * grain, stripe(u, 0.055, px));
    c = mix(c, vec3(0.74, 0.74, 0.71) * grain, stripe(u - n * w, 0.055, px));
    float k = floor(u / w + 0.5);
    // Ten feet of line and thirty without.
    if (k > 0.5 && k < n - 0.5) c = mix(c, vec3(0.74, 0.74, 0.71) * grain, stripe(u - k * w, 0.055, px) * step(fract(s / 12.192), 0.25));
    // Where two decks meet: dirt that collects along the edge, two rails of steel, and the dark strip of rubber between them.
    c *= 1.0 - 0.30 * exp(-pow(gap / 0.22, 2.0)) * (0.5 + noise(vec2(u * 1.9, s * 0.7)));
    c = mix(c, vec3(0.17, 0.145, 0.125), stripe(gap - 0.055, 0.018, ps) * near);
    c = mix(c, vec3(0.045, 0.043, 0.041), stripe(gap, 0.036, ps));
  } else if (n > -0.5) {
    // The rail: rain has run down it.
    c *= 0.96 + 0.14 * noise(vec2(s * 2.6, 1.0)) - 0.16 * smoothstep(0.45, 0.8, noise(vec2(s * 6.0, 3.0))) * (0.4 + 0.6 * w);
    c *= 1.0 - 0.35 * stripe(fract(s / 9.144) * 9.144 - 4.572, 0.012, fwidth(s));
    c = mix(c, vec3(0.05), 0.9 * stripe(gap, 0.034, fwidth(s)));
  } else c *= vec3(0.80, 0.80, 0.82);
  diffuseColor.rgb = c;
}`,
      )
      .replace("#include <aomap_fragment>", "reflectedLight.indirectDiffuse *= vOpen;\nreflectedLight.indirectSpecular *= vOpen;\nif (vLane.z < -0.5) { reflectedLight.indirectDiffuse *= 0.62; reflectedLight.indirectSpecular *= 0.2; }");
  };
  road.customProgramCacheKey = () => "austin decks";
  return { land, road, joints };
}

/* ---------- The bridges ---------- */

interface Station {
  x: number;
  z: number;
  y: number;
  half: number;
  fall: number;
}
/** Room for the joints of all decks together. */
const JOINTS = 24;
interface Way {
  name: string;
  /** Which joint of the list is its first. */
  first?: number;
  later: boolean;
  at: Station[];
  /** Metres from the first station to each. */
  long: number[];
  /** Whether its traffic runs from the last station to the first. */
  turned: boolean;
  /** Where the yellow line lies from the left edge of its traffic, the lanes, and how wide each is. */
  lanes: [yellow: number, count: number, wide: number];
  /** The stretch that is a bridge, by its stations' own metres. */
  bridge?: [number, number];
  marks?: number[];
  /** It lies on the ground, with the median on its left. */
  road?: boolean;
  /** Its joints: metres along, and how much further for each metre to the right of the way the stations go. */
  joints: [at: number, slant: number][];
}
const OPPOSITE = new Set(["71-west", "35-south-to-71-west", "71-west-to-35-south-2", "ih35-north", "street-west-1", "street-east-2"]);
function waysOf(rec: Interchange): Way[] {
  return rec.bands.map((b) => {
    const at: Station[] = [];
    for (let i = 0; i < b.line.length; i += 5) at.push({ x: b.line[i]! / 100, z: b.line[i + 1]! / 100, y: b.line[i + 2]! / 100, half: b.line[i + 3]! / 100, fall: b.line[i + 4]! / 1000 });
    const long = [0];
    for (let i = 1; i < at.length; i++) long.push(long[i - 1]! + Math.hypot(at[i]!.x - at[i - 1]!.x, at[i]!.z - at[i - 1]!.z));
    const wide = 2 * [...at].sort((p, q) => p.half - q.half)[at.length >> 1]!.half;
    // The interstate's lanes as the photograph shows them. A ramp has one or two, with the wide shoulder on the right.
    const lanes: Way["lanes"] = b.name === "ih35-south" ? [27.2 - 19.5, 5, 3.66] : b.name === "ih35-north" ? [6.45, 4, 3.66] : b.name === "71-west" ? [4.6, 5, 3.66] : b.road ? [2.2, 5, 3.66] : wide < 9 ? [1.5, 1, 4.27] : wide < 12 ? [1.4, 2, 3.66] : [1.6, Math.floor((wide - 3.6) / 3.66), 3.66];
    const cuts = rec.joints[b.name] ?? [];
    const joints = cuts.flatMap((v, i): Way["joints"] => (i % 2 ? [] : [[v / 10, cuts[i + 1]! / 100]]));
    return { name: b.name, later: !b.stood, at, long, turned: OPPOSITE.has(b.name), lanes, bridge: b.bridge, marks: b.at, road: b.road, joints };
  });
}
/** Where a way is so many metres along it, and which way it goes there. */
function along(w: Way, s: number): Station & { dx: number; dz: number; climb: number } {
  const n = w.at.length;
  const t = clamp(s, 0, w.long[n - 1]!);
  let [a, b] = [0, n - 1];
  while (b - a > 1) {
    const m = (a + b) >> 1;
    if (w.long[m]! > t) b = m;
    else a = m;
  }
  const [p, q] = [w.at[a]!, w.at[b]!];
  const long = w.long[b]! - w.long[a]!;
  const f = (s - w.long[a]!) / long;
  return { x: mix(p.x, q.x, f), z: mix(p.z, q.z, f), y: mix(p.y, q.y, f), half: mix(p.half, q.half, clamp(f, 0, 1)), fall: mix(p.fall, q.fall, clamp(f, 0, 1)), dx: (q.x - p.x) / long, dz: (q.z - p.z) / long, climb: (q.y - p.y) / long };
}

/** Depth of the slab at its edge and of the beams under it, m: the state's I-beams and U-beams are 54 in deep. */
const [EDGE, BEAM] = [0.24, 1.37];
/** What is drawn of a deck across the way, from place to place: out from the middle, up from the road, and what it is. */
type Piece = [v0: number, y0: number, v1: number, y1: number, kind: number];
/** `sky` says how much of the sky the ground sees at a place, and with it a road that lies there. */
function* decksOf(ways: Way[], fine: boolean, sky: (x: number, z: number) => number): Generator<void, THREE.BufferGeometry> {
  const [at, normal, lane, open, index]: [number[], number[], number[], number[], number[]] = [[], [], [], [], []];
  const joints: number[] = [];
  for (const w of ways) {
    const last = w.at.length - 1;
    const wayOf = (i: number) => {
      const [p, q] = [w.at[Math.max(0, i - 1)]!, w.at[Math.min(last, i + 1)]!];
      const long = Math.hypot(q.x - p.x, q.z - p.z);
      return [(q.x - p.x) / long, (q.z - p.z) / long] as const;
    };
    const ground = (i: number) => !!w.bridge && !!w.marks && (w.marks[i]! < w.bridge[0] || w.marks[i]! > w.bridge[1]);
    const many = w.at[0]!.half * 2 > 20 ? Math.round((w.at[0]!.half * 2) / 2.7) : Math.max(2, Math.round((w.at[last >> 1]!.half * 2) / 4.4));
    const beam = many > 5 ? 0.28 : 1.0;
    const pieces = (h: number): Piece[] => {
      const out: Piece[] = [[-h + 0.42, 0, h - 0.42, 0, 1]];
      if (w.road) {
        // The barrier along the median holds the step between the two roadways, and a curb the planted ledge outside.
        const line: [number, number][] = [[h - 0.42, 0], [h - 0.42, 0.08], [h - 0.28, 0.33], [h - 0.22, 1.05], [h - 0.02, 1.05], [h + 0.12, -0.9]];
        const curb: [number, number][] = [[h - 0.42, 0], [h - 0.36, 0.15], [h + 0.1, 0.17], [h + 0.1, -0.6]];
        for (const [s, l] of [[w.turned ? 1 : -1, line], [w.turned ? -1 : 1, curb]] as const)
          for (let k = 0; k + 1 < l.length; k++) {
            const [a, b] = s > 0 ? [l[k]!, l[k + 1]!] : [l[k + 1]!, l[k]!];
            out.push([s * a[0], a[1], s * b[0], b[1], 0]);
          }
        return out;
      }
      for (const s of [-1, 1]) {
        // The rail: a wall 32 inches high whose foot is broader than its top.
        const line: [number, number][] = [[h - 0.42, 0], [h - 0.42, 0.08], [h - 0.28, 0.33], [h - 0.22, 0.82], [h - 0.02, 0.82], [h, -EDGE]];
        for (let k = 0; k + 1 < line.length; k++) {
          const [a, b] = s > 0 ? [line[k]!, line[k + 1]!] : [line[k + 1]!, line[k]!];
          out.push([s * a[0], a[1], s * b[0], b[1], 0]);
        }
      }
      out.push([h, -EDGE, -h, -EDGE, -1]);
      if (fine || many <= 5)
        for (let k = 0; k < many; k++) {
          const m = -h + ((k + 0.5) * 2 * h) / many;
          const foot = beam * 0.62;
          out.push([m + beam, -EDGE, m + foot, -EDGE - BEAM, -1], [m + foot, -EDGE - BEAM, m - foot, -EDGE - BEAM, -1], [m - foot, -EDGE - BEAM, m - beam, -EDGE, -1]);
        }
      return out;
    };
    const count = pieces(1).length;
    for (let j = 0; j < count; j++) {
      const base = at.length / 3;
      for (let i = 0; i <= last; i++) {
        const p = w.at[i]!;
        const [dx, dz] = wayOf(i);
        // Right of the way the stations go.
        const [rx, rz] = [-dz, dx];
        const [v0, y0, v1, y1, kind] = pieces(p.half)[j]!;
        const [nv, ny] = [-(y1 - y0), v1 - v0];
        const size = Math.hypot(nv, ny) || 1;
        for (const [v, y] of [[v0, y0], [v1, y1]] as const) {
          at.push(p.x + rx * v, p.y + y + v * p.fall, p.z + rz * v);
          open.push(w.road ? sky(p.x + rx * v, p.z + rz * v) : 1);
          normal.push((rx * nv) / size, ny / size, (rz * nv) / size);
          if (kind === 1) {
            const right = w.turned ? -v : v;
            lane.push(w.turned ? w.long[last]! - w.long[i]! : w.long[i]!, right + p.half - w.lanes[0], w.lanes[1], w.lanes[2]);
          } else lane.push(w.long[i]!, v, kind, y > 0.5 ? 0 : 1);
        }
        if (!i || (kind < 0 && ground(i) && ground(i - 1))) continue;
        const q = base + i * 2;
        index.push(q - 2, q - 1, q, q, q - 1, q + 1);
      }
    }
    // What closes a deck at its two ends: the slab with its beams, and each rail.
    if (!w.road)
      for (const i of [0, last]) {
        const p = w.at[i]!;
        const [dx, dz] = wayOf(i);
        const out = i ? 1 : -1;
        const cap = (ring: [v: number, y: number][], kind: number) => {
          const base = at.length / 3;
          for (const [v, y] of ring) {
            at.push(p.x - dz * v, p.y + y + v * p.fall, p.z + dx * v);
            open.push(1);
            normal.push(dx * out, 0, dz * out);
            lane.push(w.long[i]!, v, kind, 1);
          }
          for (let k = 1; k + 1 < ring.length; k++) index.push(base, ...(out > 0 ? [base + k, base + k + 1] : [base + k + 1, base + k]));
        };
        const h = p.half;
        cap([[-h, 0], [-h, -EDGE - BEAM], [h, -EDGE - BEAM], [h, 0]], -1);
        cap([[h - 0.42, 0], [h, -EDGE], [h - 0.02, 0.82], [h - 0.22, 0.82], [h - 0.28, 0.33], [h - 0.42, 0.08]], 0);
        cap([[-h + 0.42, 0], [-h + 0.42, 0.08], [-h + 0.28, 0.33], [-h + 0.22, 0.82], [-h + 0.02, 0.82], [-h, -EDGE]], 0);
      }
    while (joints.length < (at.length / 3) * 2) joints.push(w.first ?? 0, w.joints.length);
    yield;
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute(normal, 3));
  g.setAttribute("aLane", new THREE.Float32BufferAttribute(lane, 4));
  g.setAttribute("aOpen", new THREE.Float32BufferAttribute(open, 1));
  g.setAttribute("aJoints", new THREE.Float32BufferAttribute(joints, 2));
  g.setIndex(index);
  return g;
}

/* ---------- All of it ---------- */

export interface Place {
  group: THREE.Group;
  /** The bridges that came with the column. */
  later(on: boolean): void;
  /** Lets the traffic run on, seconds. */
  drive(s: number, eye?: THREE.Vector3): void;
  /** Draws the far trees' cards again, after the browser took the graphics card away. */
  again(): void | Promise<void>;
  /** The ground's height. */
  ground(x: number, z: number): number;
  dispose(): void;
}

export async function place(o: {
  rec: Interchange;
  wide: Surroundings;
  light: boolean;
  sky: THREE.Color;
  renderer: THREE.WebGLRenderer;
  draft: Parameters<typeof pictureBook>[3];
  slowly: <T>(steps: Generator<void, T>) => Promise<T>;
  /** Where the camera stands to look out over the place, x and z. */
  eyes: [x: number, z: number][];
}): Promise<Place> {
  const { rec, wide, light, slowly } = o;
  const [a, b, c] = await Promise.all([photo("austin-2010"), photo("austin-2010-round"), photo("austin-2010-far")]);
  const { land, road, joints } = materials(a, b, c, { sky: o.sky });
  const group = new THREE.Group();
  const own: THREE.BufferGeometry[] = [];
  const show = (g: THREE.BufferGeometry, m: THREE.Material, parent: THREE.Object3D, cast: boolean) => {
    own.push(g);
    const mesh = new THREE.Mesh(g, m);
    mesh.castShadow = cast;
    mesh.receiveShadow = true;
    parent.add(mesh);
    return mesh;
  };
  const ways = waysOf(rec);
  const [first, second] = [ways.filter((w) => !w.later), ways.filter((w) => w.later)];
  const then = new THREE.Group();
  then.visible = false;
  group.add(then);

  /* ---------- The ground: the square of the survey, the half mile round it, and the country beyond ---------- */
  const n = rec.ground.cols;
  const size = (2 * NEAR) / n;
  const low = Float32Array.from(cells(rec.ground), (v) => v / 10);
  const reader = (grid: Float32Array, cols: number, half: number) => (x: number, z: number) => {
    const [u, v] = [clamp(((x + half) / (2 * half)) * cols - 0.5, 0, cols - 1.001), clamp(((z + half) / (2 * half)) * cols - 0.5, 0, cols - 1.001)];
    const [i, j] = [Math.floor(u), Math.floor(v)];
    const k = j * cols + i;
    return (grid[k]! * (1 - u + i) + grid[k + 1]! * (u - i)) * (1 - v + j) + (grid[k + cols]! * (1 - u + i) + grid[k + cols + 1]! * (u - i)) * (v - j);
  };
  const near = reader(low, n, NEAR);
  const about = reader(Float32Array.from(cells(wide.high), (v) => v / 10 + LIFT), wide.high.cols, ROUND);
  /** By metres east and north of the column. */
  const outer = (e: number, north: number) => about(e, -north);
  const ground = (x: number, z: number) => {
    const wideAt = () => outer(-x * COS + z * SIN, x * SIN + z * COS);
    const rim = smooth(clamp((Math.max(Math.abs(x), Math.abs(z)) - 170) / 28, 0, 1));
    return rim <= 0 ? near(x, z) : rim >= 1 ? wideAt() : mix(near(x, z), wideAt(), rim);
  };
  /** Drawn as a square of `side` by `side` cells. `spot` says where its corners are, and `lie` which piece it is. */
  const sheet = function* (side: number, spot: (u: number, v: number) => [number, number, number], lie: number, flip: boolean): Generator<void, THREE.BufferGeometry> {
    const m = side + 1;
    const [pos, more] = [new Float32Array(m * m * 3), new Float32Array(m * m * 2)];
    for (let j = 0; j < m; j++) {
      for (let i = 0; i < m; i++) {
        pos.set(spot(i / side, j / side), (j * m + i) * 3);
        more.set([1, lie], (j * m + i) * 2);
      }
      if (j % 40 === 39) yield;
    }
    const idx = new Uint32Array(side * side * 6);
    for (let j = 0, q = 0; j < side; j++) for (let i = 0; i < side; i++, q += 6) {
      const k = j * m + i;
      idx.set(flip ? [k, k + 1, k + m, k + 1, k + m + 1, k + m] : [k, k + m, k + 1, k + 1, k + m, k + m + 1], q);
    }
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.BufferAttribute(pos, 3));
    g.setAttribute("aLie", new THREE.BufferAttribute(more, 2));
    g.setAttribute("aWall", new THREE.BufferAttribute(new Float32Array(m * m * 4), 4));
    g.setIndex(new THREE.BufferAttribute(idx, 1));
    g.computeVertexNormals();
    return g;
  };
  // The survey's streets end where their bridges do. On both sides they run on until they meet the ground.
  for (const w of ways.filter((v) => v.name.startsWith("street"))) {
    for (const end of [0, 1]) {
      const [p, q] = end ? [w.at.at(-1)!, w.at.at(-2)!] : [w.at[0]!, w.at[1]!];
      const long = Math.hypot(p.x - q.x, p.z - q.z);
      const [ux, uz] = [(p.x - q.x) / long, (p.z - q.z) / long];
      const top = (s: number, by: (...v: number[]) => number) => by(...[-1, 0, 1].map((k) => ground(p.x + ux * s - uz * p.half * k, p.z + uz * s + ux * p.half * k)));
      let s = 1;
      while (s < 18 && top(s, Math.min) < p.y - 0.4) s++;
      const more = [{ ...p, x: p.x + ux * s, z: p.z + uz * s }, { ...p, x: p.x + ux * (s + 7), z: p.z + uz * (s + 7), y: top(s + 7, Math.max) + 0.05 }];
      w.at = end ? [...w.at, ...more] : [...more.reverse(), ...w.at];
    }
    w.long = w.at.reduce<number[]>((sum, v, i) => [...sum, i ? sum[i - 1]! + Math.hypot(v.x - w.at[i - 1]!.x, v.z - w.at[i - 1]!.z) : 0], []);
  }
  // Where a road lies on the ground, the ground stays under it: a cell of some meters would otherwise stick out here and there.
  const lying = new Map<number, [Way, number][]>();
  const cell = (v: number) => Math.floor((v + 1000) / 40);
  for (const w of first)
    w.at.forEach((q, i) => {
      const end = w.name.startsWith("street") && (i < 3 || i > w.at.length - 3);
      if (!i || !(end || w.road || (w.bridge && w.marks && (w.marks[i]! < w.bridge[0] || w.marks[i - 1]! > w.bridge[1])))) return;
      const p = w.at[i - 1]!;
      const [mx, mz, far] = [(p.x + q.x) / 2, (p.z + q.z) / 2, Math.hypot(q.x - p.x, q.z - p.z) / 2 + q.half + 12];
      for (let a = cell(mx - far); a <= cell(mx + far); a++)
        for (let b = cell(mz - far); b <= cell(mz + far); b++) lying.set(a * 100 + b, [...(lying.get(a * 100 + b) ?? []), [w, i]]);
    });
  const pressed = (x: number, z: number, y: number, more: number, roads: boolean) => {
    for (const [w, i] of lying.get(cell(x) * 100 + cell(z)) ?? []) {
      if (w.road && !roads) continue;
      const [p, q] = [w.at[i - 1]!, w.at[i]!];
      const long = w.long[i]! - w.long[i - 1]!;
      const [dx, dz] = [(q.x - p.x) / long, (q.z - p.z) / long];
      const t = ((x - p.x) * dx + (z - p.z) * dz) / long;
      if (t < -more / long || t > 1 + more / long) continue;
      const k = clamp(t, 0, 1);
      const right = (z - p.z) * dx - (x - p.x) * dz;
      const half = mix(p.half, q.half, k);
      if (Math.abs(right) < half + more) y = Math.min(y, mix(p.y, q.y, k) - clamp(right, -half, half) * mix(p.fall, q.fall, k) - 0.22);
    }
    return y;
  };
  const squares = light ? 100 : n;
  const floor = await slowly(sheet(squares, (u, v) => {
    const [x, z] = [(u * 2 - 1) * NEAR, (v * 2 - 1) * NEAR];
    return [x, pressed(x, z, ground(x, z), (2 * NEAR) / squares, false), z];
  }, 0, false));
  const round = await slowly(sheet(light ? 80 : 160, (u, v) => {
    const [e, north] = [(u * 2 - 1) * ROUND, (1 - v * 2) * ROUND];
    const [x, z] = here(e, north);
    // Under the finer piece it hangs down a little, so that no gap shows at the seam.
    return [x, pressed(x, z, outer(e, north), 12, true) - 0.05 - 1.2 * smooth(clamp((206 - Math.max(Math.abs(x), Math.abs(z))) / 8, 0, 1)), z];
  }, 1, false));
  const middle = 0.25 * (outer(-790, 0) + outer(790, 0) + outer(0, 790) + outer(0, -790));
  const beyond = await slowly(sheet(48, (u, v) => {
    // Finer in the middle than at the rim.
    const bent = (t: number) => Math.sign(t) * (Math.abs(t) * 0.14 + 0.86 * Math.abs(t) ** 3) * 9000;
    const [e, north] = [bent(u * 2 - 1), bent(1 - v * 2)];
    const out = Math.max(Math.abs(e), Math.abs(north));
    const [x, z] = here(e, north);
    return [x, mix(outer(clamp(e, -795, 795), clamp(north, -795, 795)), middle, smooth(clamp((out - 800) / 900, 0, 1))) - 0.5, z];
  }, 2, false));
  // Under a deck the sky is hidden: for each deck the share that a long strip of its breadth and height takes from the ground.
  const [spots, lies] = [floor.getAttribute("position"), floor.getAttribute("aLie") as THREE.BufferAttribute];
  const [step, m] = [(2 * NEAR) / squares, squares + 1];
  const hidden = new Float32Array(m * m);
  for (const w of first) {
    if (w.road) continue;
    const [far, over] = [new Float32Array(m * m).fill(Infinity), new Float32Array(m * m)];
    w.at.forEach((p, i) => {
      if (w.bridge && w.marks && (w.marks[i]! < w.bridge[0] || w.marks[i]! > w.bridge[1])) return;
      const reach = p.half + 24;
      for (let j = Math.max(0, Math.ceil((p.z - reach + NEAR) / step)); j <= Math.min(squares, (p.z + reach + NEAR) / step); j++)
        for (let q = Math.max(0, Math.ceil((p.x - reach + NEAR) / step)); q <= Math.min(squares, (p.x + reach + NEAR) / step); q++) {
          const d = Math.hypot(q * step - NEAR - p.x, j * step - NEAR - p.z);
          if (d < far[j * m + q]!) [far[j * m + q], over[j * m + q]] = [d, i];
        }
    });
    for (let k = 0; k < far.length; k++) {
      if (far[k] === Infinity) continue;
      const p = w.at[over[k]!]!;
      const high = Math.max(2, p.y - EDGE - spots.getY(k));
      const side = (v: number) => v / Math.hypot(v, high);
      hidden[k]! += 0.5 * (side(far[k]! + p.half) - side(far[k]! - p.half));
    }
  }
  // What the sunlit ground beside a deck throws under it comes back from its beams.
  for (let k = 0; k < hidden.length; k++) lies.setX(k, 1 - 0.78 * Math.min(1, hidden[k]!));
  const skyAt = (x: number, z: number) => lies.getX(clamp(Math.round((z + NEAR) / step), 0, squares) * m + clamp(Math.round((x + NEAR) / step), 0, squares));
  show(floor, land, group, false);
  show(round, land, group, false);
  show(beyond, land, group, false).receiveShadow = false;

  /* ---------- The decks ---------- */
  let joint = 0;
  for (const w of ways) {
    w.first = joint;
    for (const [m, slant] of w.joints) {
      const p = along(w, m);
      const long = Math.hypot(1, slant);
      joints.value[joint++]!.set(p.x, p.z, (-p.dz + p.dx * slant) / long, (p.dx + p.dz * slant) / long);
    }
  }
  show(await slowly(decksOf(first, !light, skyAt)), road, group, true);
  show(await slowly(decksOf(second, !light, skyAt)), road, then, true);

  /* ---------- What carries them, and the buildings ---------- */
  const cast = (parent: THREE.Object3D, build: (f: ReturnType<typeof faces>) => void) => {
    const f = faces();
    build(f);
    const g = f.done();
    g.setAttribute("aLie", new THREE.BufferAttribute(new Float32Array(g.getAttribute("position").count * 2), 2));
    return show(g, land, parent, true);
  };
  /** A shaft of four sides and more, seen from the way's direction: `u` along it and `v` across. */
  const block = (f: ReturnType<typeof faces>, x: number, z: number, [dx, dz]: readonly [number, number], ring: [u: number, v: number][], y0: number, y1: number, top = false) => {
    const p = ring.map(([u, v]) => [x + dx * u - dz * v, z + dz * u + dx * v] as const);
    p.forEach((q, i) => f.wall(p[(i + 1) % p.length]!, q, y0, 0, y1, y1, CONCRETE));
    if (top) f.lid(p.map(([a, b]) => [a, y1, b] as const), CONCRETE);
    f.lid(p.map(([a, b]) => [a, y0, b] as const), CONCRETE, false);
  };
  const box = (u: number, v: number): [number, number][] => [[-u, -v], [-u, v], [u, v], [u, -v]];
  const tube = (r: number): [number, number][] => Array.from({ length: 10 }, (_, k) => [r * Math.cos((k / 10) * 2 * Math.PI), -r * Math.sin((k / 10) * 2 * Math.PI)]);
  const nearest = (w: Way, x: number, z: number) => {
    let best = 0;
    w.at.forEach((p, i) => {
      if (Math.hypot(p.x - x, p.z - z) < Math.hypot(w.at[best]!.x - x, w.at[best]!.z - z)) best = i;
    });
    return along(w, w.long[best]!);
  };
  /** How far to the right of SH 71's median a place lies, m, and which way that road runs there, eastwards. */
  const south = ways.find((w) => w.name === "71-east")!;
  const beside = (x: number, z: number) => {
    const s = nearest(south, x, z);
    return { off: (x - s.x) * -s.dz + (z - s.z) * s.dx + 12.45, dx: s.dx, dz: s.dz };
  };
  const piers = (list: Way[], parent: THREE.Object3D) =>
    cast(parent, (f) => {
      for (const w of list) {
        const flat = rec.columns[w.name];
        if (flat) {
          for (let i = 0; i < flat.length; i += 2) {
            const [x, z] = [flat[i]! / 10, flat[i + 1]! / 10];
            const s = nearest(w, x, z);
            const way = [s.dx, s.dz] as const;
            const under = s.y - EDGE - BEAM - 0.12;
            // The one that this is all about keeps the plan's own outline.
            const mine = !x && !z;
            const [cap, reach] = [mine ? under - HIGH.top : 1.7, Math.max(1.9, s.half - 1.1)];
            if (mine) block(f, 0, 0, [1, 0], OUTLINE, ground(0, 0) - 1.5, HIGH.top);
            else block(f, x, z, way, box(0.95, 1.5), ground(x, z) - 1.5, under - cap);
            for (let k = 0; k < 4; k++) {
              const [t0, t1] = [k / 4, (k + 1) / 4];
              const wideAt = (t: number) => (mine ? 1.8 : 1.5) + (reach - 1.5) * t * t;
              block(f, x, z, way, box(mine ? 1.14 : 0.95, wideAt((t0 + t1) / 2)), under - cap * (1 - t0), under - cap * (1 - t1), k === 3);
            }
          }
          continue;
        }
        if (w.road) continue;
        // The interstate and the streets stand on bents: round columns with a beam across them.
        const total = w.long.at(-1)!;
        const [from, to] = w.bridge && w.marks ? [w.bridge[0] - w.marks[0]!, w.bridge[1] - w.marks[0]!] : [0, total];
        const lines: [at: number, dx: number, dz: number][] = [];
        const slanted = w.joints.filter(([, slant]) => slant > 0.1);
        if (slanted.length) {
          // The joints say where the interstate's stand: under the slanted ones, and between two of those at equal spans of some
          // 36 m. That puts one line into the median of SH 71 on both of its roadways.
          const ends = [from, to].map((e) => slanted.find(([m]) => Math.abs(m - e) < 6)?.[0] ?? e) as [number, number];
          const stops = [ends[0], ...slanted.map(([m]) => m).filter((m) => m > ends[0] + 9 && m < ends[1] - 9), ends[1]];
          stops.slice(1).forEach((b, i) => {
            const a = stops[i]!;
            const spans = Math.max(1, Math.round((b - a) / 36.3));
            for (let k = i ? 0 : 1; k < spans; k++) {
              const m = a + ((b - a) * k) / spans;
              const p = along(w, m);
              const slant = slanted[0]![1];
              const long = Math.hypot(1, slant);
              lines.push([m, (-p.dz + p.dx * slant) / long, (p.dx + p.dz * slant) / long]);
            }
          });
        } else {
          // The streets' run along SH 71: in its median, on the ledges beside it, and on from there.
          let was = NaN;
          for (let m = from + 9; m <= to - 9; m += 0.5) {
            const s = along(w, m);
            const { off, dx, dz } = beside(s.x, s.z);
            const bay = Math.floor((off - 0.5) / 28.5);
            if (!Number.isNaN(was) && bay !== was) lines.push([m, dx, dz]);
            was = bay;
          }
        }
        for (const [m, dx, dz] of lines) {
          const s = along(w, m);
          // How much longer a line at this angle is than one straight across.
          const skew = 1 / Math.max(0.5, Math.abs(s.dx * -dz + s.dz * dx));
          const way = [-dz, dx] as const;
          const reach = (s.half - 0.5) * skew;
          const under = Math.min(s.y - s.half * Math.abs(s.fall), s.y) - EDGE - BEAM - 0.3;
          block(f, s.x, s.z, way, box(0.6, reach), under - 1.15, under, true);
          const shafts = Math.max(2, Math.round((reach * 2) / 6));
          for (let q = 0; q < shafts; q++) {
            const v = -reach + 1.4 + ((reach * 2 - 2.8) * q) / (shafts - 1);
            const [x, z] = [s.x - dx * v, s.z - dz * v];
            block(f, x, z, way, tube(0.53), ground(x, z) - 1.5, under - 1.15);
          }
        }
      }
    });
  piers(first, group);
  piers(second, then);

  const built = faces();
  for (const [tall, ...line] of rec.buildings) {
    let ring = Array.from({ length: line.length / 2 }, (_, i) => [line[i * 2]! / 10, line[i * 2 + 1]! / 10] as const);
    const turned = ring.reduce((sum, [x, z], i) => sum + x * ring[(i + 1) % ring.length]![1] - ring[(i + 1) % ring.length]![0] * z, 0);
    if (turned > 0) ring = [...ring].reverse();
    const [mx, mz] = [ring.reduce((v, q) => v + q[0], 0) / ring.length, ring.reduce((v, q) => v + q[1], 0) / ring.length];
    const base = ground(mx, mz);
    const top = base + tall! / 10;
    ring.forEach((q, i) => built.wall(q, ring[(i + 1) % ring.length]!, base, 2, top, top, SHOP + 0.7));
    for (const t of THREE.ShapeUtils.triangulateShape(ring.map(([x, z]) => new THREE.Vector2(x, z)), [])) built.lid(t.map((k) => [ring[k]![0], top, ring[k]![1]] as const));
  }
  /* ---------- The half mile: `data/make.py` packs it as it packs San Antonio's ---------- */
  let read = numbers(wide.buildings);
  const next = () => {
    const v = read.next();
    return v.done ? NaN : v.value;
  };
  let [qx, qy] = [0, 0];
  const spot = () => {
    qx += back(next());
    qy += back(next());
    return here(qx / 4 - ROUND, qy / 4 - ROUND);
  };
  for (let count = 0; ; count++) {
    const kind = next();
    if (Number.isNaN(kind)) break;
    const id = 0.02 + 0.96 * ((count * 0.61803399) % 1);
    let ring: (readonly [number, number])[];
    let [eave, rise] = [0, 0];
    if (kind) {
      qx += back(next());
      qy += back(next());
      const [w, d] = [next() / 4, next() / 4];
      const turn = (next() / 256) * Math.PI;
      [eave, rise] = [next() / 10, next() / 10];
      const [co, si] = [Math.cos(turn), Math.sin(turn)];
      ring = [[-w / 2, -d / 2], [w / 2, -d / 2], [w / 2, d / 2], [-w / 2, d / 2]].map(([u, v]) => here(qx / 4 - ROUND + u! * co - v! * si, qy / 4 - ROUND + u! * si + v! * co));
    } else {
      const many = next();
      eave = next() / 10;
      ring = Array.from({ length: many }, spot);
      if (many < 3) continue;
    }
    const area = ring.reduce((sum, [x, z], i) => sum + x * ring[(i + 1) % ring.length]![1] - ring[(i + 1) % ring.length]![0] * z, 0) / 2;
    if (area > 0) ring = ring.reverse();
    const [mx, mz] = [ring.reduce((v, q) => v + q[0], 0) / ring.length, ring.reduce((v, q) => v + q[1], 0) / ring.length];
    const base = ground(mx, mz);
    const what = (Math.abs(area) > 420 || eave > 5.5 ? SHOP : HOUSE) + id;
    const top = base + eave;
    const gabled = kind > 0 && kind < 4 && rise > 0.4;
    ring.forEach((q, i) => built.wall(q, ring[(i + 1) % ring.length]!, base, 1.5, top, top, what));
    if (gabled) {
      const peak: readonly [number, number, number] = [mx, top + rise, mz];
      // From this far a roof is what its ridge line makes of it.
      const [p, q] = Math.hypot(ring[1]![0] - ring[0]![0], ring[1]![1] - ring[0]![1]) > Math.hypot(ring[2]![0] - ring[1]![0], ring[2]![1] - ring[1]![1]) ? [0, 1] : [1, 2];
      const [ux, uz] = [(ring[q]![0] - ring[p]![0]) * 0.32, (ring[q]![1] - ring[p]![1]) * 0.32];
      const ends = [[peak[0] - ux, peak[1], peak[2] - uz], [peak[0] + ux, peak[1], peak[2] + uz]] as const;
      const at = (i: number) => [ring[i % 4]![0], top, ring[i % 4]![1]] as const;
      built.lid([at(p), at(p + 1), ends[1], ends[0]]);
      built.lid([at(p + 2), at(p + 3), ends[0], ends[1]]);
      built.lid([at(p + 1), at(p + 2), ends[1]]);
      built.lid([at(p + 3), at(p), ends[0]]);
    } else for (const t of THREE.ShapeUtils.triangulateShape(ring.map(([x, z]) => new THREE.Vector2(x, z)), [])) built.lid(t.map((k) => [ring[k]![0], top, ring[k]![1]] as const));
  }
  await slowly((function* () {})());
  read = numbers(wide.decks);
  let q = [0, 0, 0];
  for (;;) {
    const rings = next();
    if (Number.isNaN(rings)) break;
    const all = Array.from({ length: rings }, () =>
      Array.from({ length: next() }, () => {
        q = q.map((v) => v + back(next()));
        const [x, z] = here(q[0]! / 4 - ROUND, q[1]! / 4 - ROUND);
        return [x, q[2]! / 10 + LIFT, z] as const;
      }),
    );
    // Within the square its own bridges stand.
    if (all[0]!.every(([x, , z]) => Math.max(Math.abs(x), Math.abs(z)) < NEAR)) continue;
    const flat = all.map((ring) => ring.map(([x, , z]) => new THREE.Vector2(x, z)));
    const list = all.flat();
    for (const t of THREE.ShapeUtils.triangulateShape(flat[0]!, flat.slice(1))) {
      built.lid(t.map((i) => [list[i]![0], list[i]![1] - 0.1, list[i]![2]] as const), CONCRETE);
      built.lid(t.map((i) => [list[i]![0], list[i]![1] - 1.6, list[i]![2]] as const), CONCRETE, false);
    }
    all.forEach((ring, which) => {
      const line = THREE.ShapeUtils.area(flat[which]!) > 0 === (which === 0) ? [...ring].reverse() : ring;
      line.forEach((a, i) => {
        const b = line[(i + 1) % line.length]!;
        // Where it comes down to the ground its road goes on, and no rail stands across.
        const rail = Math.min(a[1] - ground(a[0], a[2]), b[1] - ground(b[0], b[2])) < 2.6 ? -0.1 : 0.8;
        built.face([[a[0], a[1] - 1.6, a[2]], [b[0], b[1] - 1.6, b[2]], [b[0], b[1] + rail, b[2]], [a[0], a[1] + rail, a[2]]], [0, 1, 2, 3].map(() => [0, 0, 0, -1] as const));
      });
    });
  }
  const blocks = built.done();
  blocks.setAttribute("aLie", new THREE.BufferAttribute(new Float32Array(blocks.getAttribute("position").count * 2), 2));
  show(blocks, land, group, true);
  await slowly((function* () {})());

  /* ---------- Lighting masts: a tapered pole with a ring of lamps ---------- */
  const steel = new THREE.MeshStandardMaterial({ name: "mast", color: "#8f9597", metalness: 0.55, roughness: 0.55 });
  const [pole, ringOf, lamp] = [new THREE.CylinderGeometry(0.14, 0.36, 1, 10, 1, true).translate(0, 0.5, 0), new THREE.TorusGeometry(1.15, 0.05, 5, 20).rotateX(Math.PI / 2), new THREE.CylinderGeometry(0.16, 0.3, 0.42, 8)];
  own.push(pole, ringOf, lamp);
  const masts = rec.masts.map(([x, z, y]) => {
    const foot = ground(x / 10, z / 10);
    return { x: x / 10, z: z / 10, foot, tall: y / 10 - foot };
  });
  const [poles, rings, lamps] = [new THREE.InstancedMesh(pole, steel, masts.length), new THREE.InstancedMesh(ringOf, steel, masts.length), new THREE.InstancedMesh(lamp, steel, masts.length * 8)];
  masts.forEach((m, i) => {
    poles.setMatrixAt(i, new THREE.Matrix4().makeScale(1, m.tall, 1).setPosition(m.x, m.foot, m.z));
    rings.setMatrixAt(i, new THREE.Matrix4().setPosition(m.x, m.foot + m.tall - 0.7, m.z));
    for (let k = 0; k < 8; k++) lamps.setMatrixAt(i * 8 + k, new THREE.Matrix4().setPosition(m.x + 1.35 * Math.cos((k * Math.PI) / 4), m.foot + m.tall - 0.95, m.z + 1.35 * Math.sin((k * Math.PI) / 4)));
  });
  for (const m of [poles, rings, lamps]) {
    m.castShadow = true;
    m.frustumCulled = false;
    group.add(m);
  }

  /* ---------- Trees ---------- */
  const trees: Card[] = [];
  /** The nearer ones, modelled leaf by leaf. */
  const leafed: Placement[] = [];
  // The survey has the size of every tree and not its species. These two keep their leaves through December.
  const kindOf = (count: number, height: number) => {
    const odds = height < 5 ? [1, 1, 3, 3] : height < 9 ? [4, 4, 1, 1] : [1, 1, 0, 0];
    let left = ((count * 0.7548777) % 1) * odds.reduce((v, w) => v + w, 0);
    return Math.max(0, odds.findIndex((w) => (left -= w) < 0));
  };
  const tree = (x: number, z: number, height: number, crown: number, whole = false) => {
    const count = trees.length + leafed.length;
    const kind = kindOf(count, height);
    const at = { x, y: ground(x, z) - 0.05, z, height, crown: Math.max(crown * 1.12, height * 0.16), yaw: count * 2.399963 };
    if (whole) leafed.push({ species: KINDS[kind]!.species, ...at });
    else trees.push({ kind, ...at });
  };
  // On a phone only those nearest to the column: a card seen from close by shows that it is one.
  for (let i = 0; i < rec.trees.length; i += 4) {
    const [x, z, height, crown] = rec.trees.slice(i, i + 4).map((v) => v / 10) as [number, number, number, number];
    tree(x, z, height, crown, !light || Math.hypot(x, z) < 130);
  }
  read = numbers(wide.trees);
  [qx, qy] = [0, 0];
  for (;;) {
    const first = next();
    if (Number.isNaN(first)) break;
    qx += back(first);
    qy += back(next());
    const [height, crown] = [next() / 4, next() / 8];
    const [x, z] = here(qx / 2 - ROUND, qy / 2 - ROUND);
    if (light && crown < 1.7) continue;
    tree(x, z, height, crown);
  }
  const book: Book = await pictureBook(o.renderer, KINDS, light ? 96 : 192, o.draft);
  group.add(book.plant(trees));
  if (leafed.length) {
    // The few beside the places that one looks from have leaves of a leaf's size.
    const beside = (t: Placement) => !light && o.eyes.some(([x, z]) => Math.hypot(t.x - x, t.z - z) < 66);
    for (const [list, lod] of [[leafed.filter((t) => !beside(t)), "far"], [leafed.filter(beside), "mid"]] as const) {
      if (!list.length) continue;
      const how: ForestOptions = { variants: 2, lod, seed: 5, open: true, smooth: true };
      await prepareTrees(KINDS.map((k) => k.species), how);
      group.add(makeForest(list, how).group);
    }
  }

  /* ---------- Traffic ---------- */
  const KIND: CarKind[] = ["sedan", "wagon", "pickup", "sedan", "van", "wagon", "sedan", "pickup"];
  const runs: { way: Way; s: number; u: number; speed: number }[] = [];
  const fill = (name: string, gap: number, speed: number) => {
    const way = ways.find((w) => w.name === name)!;
    const total = way.long.at(-1)!;
    for (let k = 0; k < way.lanes[1]; k++)
      for (let s = (k * 17.3) % gap; s < total; s += gap * (0.6 + 0.8 * (((runs.length + 1) * 0.618034) % 1))) runs.push({ way, s, u: (k + 0.5) * way.lanes[2], speed: speed * (1.06 - 0.03 * k) });
  };
  const gap = light ? 110 : 58;
  fill("ih35-south", gap, 27);
  fill("ih35-north", gap, 27);
  fill("71-east", gap * 1.2, 27);
  fill("71-west", gap * 1.2, 27);
  fill("71-east-to-35-north", gap * 1.3, 19);
  fill("35-south-to-71-east", gap * 1.3, 19);
  const parked: Parked[] = runs.map((_, i) => ({ kind: KIND[(i * 5) % 8]!, x: 0, z: 0, yaw: 0, color: PAINTS[Math.floor(((i * 0.618034) % 1) * PAINTS.length)]! }));
  const cars: Cars = await slowly(carsInSteps(parked, "far"));
  // Whoever comes near the camera changes over to one of a few finer models.
  const seats: CarKind[] = light ? [] : (["sedan", "sedan", "sedan", "wagon", "wagon", "pickup", "pickup", "van"] as const).flatMap((k) => [k, k, k]);
  const finer: Cars | undefined = seats.length ? await slowly(carsInSteps(seats.map((kind) => ({ kind, x: 0, z: 0, yaw: 0 })), "street")) : undefined;
  if (finer) group.add(finer.group);
  const taken: (number | undefined)[] = seats.map(() => undefined);
  const seatOf = new Map<number, number>();
  const AWAY = -900;
  seats.forEach((_, k) => finer!.move(k, 0, 0, 0, AWAY));
  if (light) cars.group.traverse((c) => void (c.castShadow = false));
  // Their shells throw the shadow. What hangs on them is finer than its dots.
  for (const c of [cars, finer]) c?.group.traverse((m) => void (((m as THREE.Mesh).material as THREE.Material | undefined)?.name !== "lacquer" && (m.castShadow = false)));
  group.add(cars.group);
  const put = (eye?: THREE.Vector3) =>
    runs.forEach((r, i) => {
      const { way } = r;
      const total = way.long.at(-1)!;
      const p = along(way, way.turned ? total - r.s : r.s);
      const v = way.lanes[0] + r.u - p.half;
      const right = way.turned ? -v : v;
      const back_ = way.turned ? -1 : 1;
      const at = [p.x - p.dz * right, p.z + p.dx * right, Math.atan2(p.dx * back_, p.dz * back_), p.y + right * p.fall, Math.atan(p.climb) * back_] as const;
      if (finer && eye) {
        const off = Math.hypot(at[0] - eye.x, at[3] - eye.y, at[1] - eye.z);
        let seat = seatOf.get(i);
        if (seat !== undefined && off > FINE + 9) {
          finer.move(seat, 0, 0, 0, AWAY);
          seatOf.delete(i);
          taken[seat] = seat = undefined;
        } else if (seat === undefined && off < FINE) {
          const free = seats.findIndex((kind, k) => kind === parked[i]!.kind && taken[k] === undefined);
          if (free >= 0) {
            seatOf.set(i, (seat = free));
            taken[free] = i;
            finer.paint(free, parked[i]!.color!);
            cars.move(i, 0, 0, 0, AWAY);
          }
        }
        if (seat !== undefined) return finer.move(seat, ...at);
      }
      cars.move(i, ...at);
    });
  put();

  return {
    group,
    ground,
    later: (on) => void (then.visible = on),
    drive(s, eye) {
      for (const r of runs) r.s = (r.s + r.speed * s) % r.way.long.at(-1)!;
      put(eye);
    },
    again: () => book.draw(),
    dispose() {
      for (const g of own) g.dispose();
      book.dispose();
      land.dispose();
      road.dispose();
      steel.dispose();
    },
  };
}
