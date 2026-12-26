/**
 * A limestone quarry in a hillside: faces 11 to 16 m high and 75 to 80 degrees steep, as they are drilled and blasted,
 * benches wide enough for a truck to turn between them, broken rock at their feet, and brown soil over the rock at the
 * top. A ramp of one in ten winds up from bench to bench, and the floor opens towards the works. An invented one, at the
 * size such quarries have.
 */
import * as THREE from "three";
import { noiseTexture } from "../../models/kit";
import { Noise3, smoothstep } from "../../models/maths";

type Height = (x: number, z: number) => number;

const AT = { x: -310, z: -537, wide: 190, deep: 140 } as const;
export const FLOOR = 10;
/** Height of each face, from the floor up, m: drilled down to whatever bed parts well. */
const FACE = [14, 12, 16, 13, 11, 15, 14];
const FACES = FACE.length;
const BASE = FACE.map((_, k) => FACE.slice(0, k).reduce((a, b) => a + b, FLOOR));
/** Width of a face from its foot to its crest, as a share of the pit's size. */
const STEEP = 0.02;
/** How far out the pit's own mesh reaches, and out to where the land under it lies deeper. */
const [EDGE, SUNK] = [1.75, 1.55] as const;
const noise = new Noise3(71);

/** Where a face stands, seen from the middle of the pit at angle `a`: blasts never leave a straight line. */
const foot = (k: number, a: number) => {
  const [c, s] = [Math.cos(a), Math.sin(a)];
  // Long bends, corners where one blast met the next, and what broke off.
  const corner = Math.abs(noise.noise(c * 5.5, k * 5.1 + 9, s * 5.5));
  return 0.5 + 0.165 * k + 0.05 * noise.noise(c * 1.7, k * 2.3, s * 1.7) + 0.075 * corner + 0.011 * noise.noise(c * 26, k * 3.7 + 4, s * 26) + 0.005 * noise.noise(c * 70, k * 2.9, s * 70);
};
const polar = (x: number, z: number): [q: number, a: number] => {
  const [u, v] = [(x - AT.x) / AT.wide, (z - AT.z) / AT.deep];
  return [Math.hypot(u, v), Math.atan2(v, u)];
};
/** How high the rock stands at a place if the hill is high enough. */
function level(x: number, z: number): number {
  const [q, a] = polar(x, z);
  if (q > EDGE) return Infinity;
  let y = FLOOR;
  for (let k = 0; k < FACES; k++) {
    const f = foot(k, a);
    if (q < f) break;
    y = BASE[k]! + FACE[k]! * Math.min(1, (q - f) / STEEP);
  }
  return y;
}
/** The ground with the quarry in it. */
export const quarried = (hill: Height): Height => (x, z) => Math.min(hill(x, z), level(x, z));
/** The same for the land's own coarse mesh, which goes under the quarry's. */
export const under = (hill: Height): Height => (x, z) => quarried(hill)(x, z) - (polar(x, z)[0] < SUNK ? 14 : 0);
/** How far a place lies outside the pit, m, near enough. Below zero inside. */
export const outside = (hill: Height, x: number, z: number) => (polar(x, z)[0] > EDGE ? 60 : Math.max(-40, Math.min(60, (level(x, z) - hill(x, z)) / 0.4)));

function rock(): THREE.MeshStandardMaterial {
  const m = new THREE.MeshStandardMaterial({ name: "quarry", color: "#fff", roughness: 0.96, metalness: 0 });
  m.customProgramCacheKey = () => "quarry";
  m.onBeforeCompile = (s) => {
    s.uniforms.uNoise = { value: noiseTexture() };
    s.vertexShader = s.vertexShader
      .replace("#include <common>", "#include <common>\nattribute vec4 rock;\nattribute vec2 bed;\nvarying vec4 vRock;\nvarying vec2 vBed;\nvarying vec3 vAt;")
      .replace("#include <begin_vertex>", "#include <begin_vertex>\nvRock = rock;\nvBed = bed;\nvAt = position;");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", "#include <common>\nvarying vec4 vRock;\nvarying vec2 vBed;\nvarying vec3 vAt;\nuniform sampler2D uNoise;")
      .replace(
        "#include <color_fragment>",
        `#include <color_fragment>
{
  // vRock: metres along the face, metres below the old ground, whether this is a face, and how much of the sky it sees.
  // vBed: how high up its face, 0 to 1, and which shade its beds have.
  float along = vRock.x, up = vAt.y + 0.02 * along;
  // Beds of the limestone, metres and decimetres thick, nearly level.
  float thick = texture2D(uNoise, vec2(along * 0.0011, up * 0.047)).g;
  float thin = texture2D(uNoise, vec2(along * 0.006, up * 0.19)).b;
  // Joints and the marks of the drill run down the face, and water has stained it below the crest.
  float joint = smoothstep(0.5, 0.36, texture2D(uNoise, vec2(along * 0.034, vAt.y * 0.021)).a);
  // Each bench was opened in its own year, in its own bed.
  float stain = texture2D(uNoise, vec2(along * 0.031, vAt.y * 0.011 + 0.4)).r;
  vec3 wall = mix(vec3(0.21, 0.18, 0.145), vec3(0.62, 0.55, 0.44), smoothstep(0.32, 0.66, thick * 0.65 + thin * 0.35));
  wall *= (0.72 + 0.5 * thin) * mix(1.0, 0.7, joint) * mix(vec3(0.84, 0.86, 0.9), vec3(1.16, 1.08, 0.96), vBed.y);
  // Dust and small rock lie on the foot of a face, and its crest is broken.
  float high = vBed.x;
  wall = mix(wall, vec3(0.5, 0.45, 0.365), 0.55 * smoothstep(0.3, 0.02, high + (thin - 0.5) * 0.3));
  wall *= mix(1.0, 0.66, smoothstep(0.9, 0.99, high + (thin - 0.5) * 0.08));
  wall = mix(wall, vec3(0.3, 0.19, 0.1), 0.45 * smoothstep(0.5, 0.75, stain));
  vec2 at = vAt.xz;
  float broad = texture2D(uNoise, at * 0.011).r, grain = texture2D(uNoise, at * 0.13).b, lumps = texture2D(uNoise, vec2(along, vAt.y * 2.0 + at.y) * 0.043).a;
  vec3 dust = vec3(0.5, 0.45, 0.365) * (0.42 + 0.35 * broad + 0.5 * grain + 0.4 * lumps);
  vec3 soil = vec3(0.2, 0.115, 0.06) * (0.7 + 0.6 * thin);
  vec3 turf = mix(vec3(0.05, 0.062, 0.022), vec3(0.1, 0.105, 0.036), broad * grain * 2.0);
  vec3 cut = mix(dust, wall, vRock.z);
  float ragged = (texture2D(uNoise, vec2(along * 0.023, 0.7)).r - 0.5) * 3.0;
  cut = mix(soil, cut * vRock.w, smoothstep(1.6, 2.6, vRock.y + ragged));
  diffuseColor.rgb = mix(turf, cut, smoothstep(0.25, 0.6, vRock.y));
}`,
      );
  };
  return m;
}

interface Row {
  /** At an angle: how far out it lies, how high its rock stands, and how much of the sky it sees. */
  out(a: number): number;
  y(a: number): number;
  sky(a: number): number;
  /** How far up its face, 0 to 1. */
  high?: number;
}
/** Builds the pit in the hill `hill`, in rows round its middle: every face and every bench has points of its own, so their edges stay sharp. */
export function* quarryInSteps(hill: Height, light: boolean): Generator<void, THREE.Mesh> {
  const around = light ? 200 : 460;
  const [at, info, bed, index]: [number[], number[], number[], number[]] = [[], [], [], []];
  /** The strip between some rows, on a bench or up the face over it. */
  const strip = (k: number, rows: Row[], face: 0 | 1) => {
    const own = (k * 0.618 + 0.2) % 1;
    const first = at.length / 3;
    for (const row of rows)
      for (let i = 0; i <= around; i++) {
        // It begins where the pit is open, so that no seam shows.
        const a = 0.9 + (i / around) * Math.PI * 2;
        const q = row.out(a);
        const [x, z] = [AT.x + Math.cos(a) * q * AT.wide, AT.z + Math.sin(a) * q * AT.deep];
        const old = hill(x, z);
        const y = Math.min(old, row.y(a));
        at.push(x, y, z);
        info.push(((a * (AT.wide + AT.deep)) / 2) * 1.05, old - y, face, row.sky(a));
        bed.push(row.high ?? 0, own);
      }
    const n = around + 1;
    for (let j = 0; j + 1 < rows.length; j++)
      for (let i = 0; i < around; i++) {
        const p = first + j * n + i;
        index.push(p, p + 1, p + n, p + 1, p + n + 1, p + n);
      }
  };
  const round = (a: number, often: number, k: number) => noise.noise(Math.cos(a) * often, k * 4.4 + 2, Math.sin(a) * often);
  /** Rubble at the foot of a face, m high, and here and there what the last blast brought down. */
  const heap = (k: number, a: number) => 0.6 + 3.2 * Math.max(0, round(a, 19, k) + 0.25) + 26 * Math.max(0, round(a, 4.5, k + 9) - 0.32);
  /** A crest is never quite level. */
  const crest = (k: number, a: number) => (k ? 1.1 * round(a, 8, k + 20) + 0.6 * round(a, 31, k + 30) : 0);
  /** How far up the ramp from bench `k` to the next has come at an angle, 0 to 1. It climbs one in ten, about a radian a bench. */
  const ramp = (k: number, a: number) => {
    const t = (((a - 1 - k * 1.04) % (Math.PI * 2)) + Math.PI * 2) % (Math.PI * 2);
    return k < FACES - 1 ? Math.max(0, Math.min(t, (1.09 - t) * 11)) : 0;
  };
  /** Rock that stands out sees more of the sky than a recess does. */
  const open = (k: number, a: number) => {
    const bend = ((foot(k, a - 0.07) + foot(k, a + 0.07)) / 2 - foot(k, a)) * 165;
    return Math.min(1.25, Math.max(0.5, 0.92 + bend * 0.09));
  };
  for (let k = 0; k <= FACES; k++) {
    const last = k === FACES;
    const [base, tall] = last ? [Infinity, 0] : [BASE[k]!, FACE[k]!];
    const from = (a: number) => (k ? foot(k - 1, a) + STEEP : 0);
    const to = (a: number) => (last ? EDGE : foot(k, a));
    const floor = (a: number) => base + crest(k, a);
    /** Along the foot of the face, over the ramp where that runs. */
    const beside = (a: number) => floor(a) + tall * ramp(k, a);
    const flat = (t: number): Row => ({ out: (a) => from(a) + (to(a) - from(a)) * t, y: t > 0.45 && k ? beside : floor, sky: () => 1.05 - 0.3 * t ** 3 });
    const rows = (last ? [0, 0.35, 0.7, 1] : k ? [0, 0.2, 0.38, 0.47, 0.8] : [0, 0.3, 0.6, 0.85, 0.94]).map(flat);
    /** Where the face comes out of the rubble. */
    const toe = (a: number) => Math.min(beside(a) + heap(k, a), base + tall);
    if (!last) rows.push({ out: to, y: toe, sky: () => 0.75 });
    strip(k, rows, 0);
    yield;
    if (last) break;
    const top = (a: number) => base + tall + crest(k + 1, a);
    const face = [0, 0.4, 0.8, 1].map((t): Row => ({ out: (a) => foot(k, a) + STEEP * t, y: (a) => toe(a) + (top(a) - toe(a)) * t, sky: (a) => open(k, a) * (0.8 + 0.25 * t), high: t }));
    strip(k, face, 1);
    yield;
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
  g.setAttribute("rock", new THREE.Float32BufferAttribute(info, 4));
  g.setAttribute("bed", new THREE.Float32BufferAttribute(bed, 2));
  g.setIndex(index);
  g.computeVertexNormals();
  yield;
  const mesh = new THREE.Mesh(g, rock());
  mesh.name = "quarry";
  mesh.receiveShadow = true;
  return mesh;
}

/** The haul road from the pit's floor down to the works, and how much of the hill gives way to it, 0 to 1. */
export const HAUL: [x: number, z: number][] = [[-300, -500], [-248, -372], [-196, -238], [-166, -150], [-158, -60]];
/** How high the road lies at a place, by how far down it that is. */
export const hauled = (z: number) => FLOOR * smoothstep(-90, -372, z);
