/**
 * The traffic that San Antonio's mixers share the roads with. The state counts the vehicles a day on every stretch, and its
 * counting stations say how a weekday's traffic is spread over the hours. Divided by the speed of a road that gives the
 * cars on each kilometre of it, which go by on the scene's own clock, like the trucks. From the height that shows the
 * whole city a freeway has more than one car to each dot of the screen, so a mark stands for some twenty.
 */
import * as THREE from "three";
import { rng } from "../../models/maths";
import { bytes, type Counts } from "../../records";
import { M } from "./fleet-land";
import type { meets, Net } from "./fleet-net";
import { clamp, mix, smooth } from "./stage";

/** How many cars a mark stands for. */
export const CARS = 20;
/** Metres a second on a freeway, a main road, a ramp and any other street. */
export const FAST = [27, 18.5, 13, 11.5];
/** Streets with fewer vehicles a day than this have less than one mark to some ten kilometres, and go without. */
const LEAST = 1500;
/** How large a mark is on each of them, against one on a freeway. */
const SIZE = [1, 0.84, 0.7, 0.66];
/** Metres between two places of a course. */
const STEP = 90;
/** Places to a row of the picture that holds them. */
const ROW = 1024;

/** Vehicles a day, as `data/traffic.py` packs them: a fifth of a doubling to a step, from 50. On a street driven one way all go that way. */
export const daily = (packed: number) => (packed & 63 ? 50 * 2 ** (((packed & 63) - 1) / 5) : 0);
/** Share of the day's traffic that an hour at this time has, as a part of the busiest one's. */
export function busy(hours: readonly number[], second: number): number {
  const h = second / 3600 - 0.5;
  const [a, b] = [Math.floor(h), Math.floor(h) + 1].map((k) => hours[((k % 24) + 24) % 24]!) as [number, number];
  return mix(a, b, h - Math.floor(h)) / Math.max(...hours);
}

/** One way along one street: twice its number, and one more against the order of its points. */
type Run = number;
const ends = (net: Net, q: Run): [from: number, to: number] => (q & 1 ? [net.to[q >> 1]!, net.from[q >> 1]!] : [net.from[q >> 1]!, net.to[q >> 1]!]);
/** Every point of a run, in metres east and north, in the order that it is driven. */
function line(net: Net, q: Run): number[] {
  const [i, out] = [q >> 1, [] as number[]];
  const [a, b] = ends(net, q);
  out.push(net.x[a]!, net.y[a]!);
  const [first, last] = [net.bend[i]!, net.bend[i + 1]!];
  if (q & 1) for (let k = last - 2; k >= first; k -= 2) out.push(net.bends[k]!, net.bends[k + 1]!);
  else for (let k = first; k < last; k += 2) out.push(net.bends[k]!, net.bends[k + 1]!);
  out.push(net.x[b]!, net.y[b]!);
  return out;
}

/**
 * Streets strung together into the courses that cars follow: at each crossing straight on, on a road of the same kind if
 * there is one. Each way of each street belongs to one course.
 */
export function* courses(net: Net, { start, list }: ReturnType<typeof meets>, flow: Uint8Array, least = LEAST): Generator<void, Run[][]> {
  const n = net.from.length;
  // Which way a ramp goes isn't known.
  const may = (q: Run) => {
    const i = q >> 1;
    return net.kind[i] !== 2 && net.kind[i]! < 4 && daily(flow[i]!) >= least && flow[i]! >> 6 !== (q & 1 ? 1 : 2);
  };
  // The direction at each end of a run, from where a car is to where it goes.
  const [sets, leaves] = [new Float32Array(n * 4), new Float32Array(n * 4)];
  const runs: Run[] = [];
  for (let q = 0; q < 2 * n; q++) {
    if (q % 12_000 === 11_999) yield;
    if (!may(q)) continue;
    runs.push(q);
    const p = line(net, q);
    const e = p.length;
    for (const [to, x, y] of [[sets, p[2]! - p[0]!, p[3]! - p[1]!], [leaves, p[e - 2]! - p[e - 4]!, p[e - 1]! - p[e - 3]!]] as const) {
      const d = Math.hypot(x, y) || 1;
      to[q * 2] = x / d;
      to[q * 2 + 1] = y / d;
    }
  }
  yield;
  const taken = new Uint8Array(2 * n);
  /** The best way on from a run, or back to where its cars come from. */
  const next = (q: Run, back: boolean): Run | undefined => {
    const node = ends(net, q)[back ? 0 : 1];
    const [mine, its] = back ? [sets, leaves] : [leaves, sets];
    let [best, most]: [Run | undefined, number] = [undefined, 0.6];
    for (let k = start[node]!; k < start[node + 1]!; k++) {
      const i = list[k]!;
      const o = 2 * i + (ends(net, 2 * i)[back ? 1 : 0] === node ? 0 : 1);
      if (i === q >> 1 || taken[o] || !may(o)) continue;
      const straight = mine[q * 2]! * its[o * 2]! + mine[q * 2 + 1]! * its[o * 2 + 1]!;
      if (straight < 0.6) continue;
      const fits = straight + (net.kind[i] === net.kind[q >> 1] ? 0.3 : 0) - 0.03 * Math.abs((flow[i]! & 63) - (flow[q >> 1]! & 63));
      if (fits > most) [best, most] = [o, fits];
    }
    return best;
  };
  // The busiest first, so that a freeway's course isn't cut by a street's.
  runs.sort((a, b) => net.kind[a >> 1]! - net.kind[b >> 1]! || (flow[b >> 1]! & 63) - (flow[a >> 1]! & 63) || a - b);
  const out: Run[][] = [];
  for (const [k, q] of runs.entries()) {
    if (k % 1000 === 999) yield;
    if (taken[q]) continue;
    taken[q] = 1;
    const [on, from]: [Run[], Run[]] = [[q], []];
    for (let o = next(q, false); o !== undefined; o = next(o, false)) {
      taken[o] = 1;
      on.push(o);
    }
    for (let o = next(q, true); o !== undefined; o = next(o, true)) {
      taken[o] = 1;
      from.push(o);
    }
    out.push([...from.reverse(), ...on]);
  }
  return out;
}

export interface Flow {
  mesh: THREE.Mesh;
  /** Cars that the marks stand for at the busiest hour, and how many marks there are. */
  cars: number;
  marks: number;
  /** The time of day, map units to a dot of the screen where the camera looks, and how plainly they show, 0 to 1. */
  set(second: number, dot: number, shown: number): void;
}
/** `at` is the height of the ground and `sky` the light on it, as `fleet-land.ts` has them. */
export function* flowInSteps(net: Net, joints: ReturnType<typeof meets>, counts: Counts, land: { X(x: number): number; Z(y: number): number; at(X: number, Z: number): number; sky: Record<string, THREE.IUniform> }): Generator<void, Flow> {
  const flow = bytes(counts.flow);
  if (flow.length !== net.from.length) throw Error(`${flow.length} counts for ${net.from.length} streets`);
  const all = yield* courses(net, joints, flow);
  const peak = Math.max(...counts.hours);
  const random = rng(29);
  const [places, runs, sorts]: [number[], number[], number[]] = [[], [], []];
  let [owed, cars, due_] = [0, 0, 24_000];
  for (const course of all) {
    if (places.length > due_) {
      yield;
      due_ = places.length + 24_000;
    }
    // Where the course goes, every so many metres, with the cars to a metre of it in the busiest hour.
    const [first, own]: [number, number[]] = [places.length / 4, []];
    let [along, due, px, py, most, time] = [0, 0, NaN, NaN, 0, 0];
    for (const q of course) {
      const i = q >> 1;
      const fast = FAST[net.kind[i]!]!;
      const here = (daily(flow[i]!) * (flow[i]! >> 6 ? 1 : 0.5) * peak) / (3600 * fast);
      const p = line(net, q);
      for (let k = 0; k < p.length; k += 2) {
        const [x, y] = [p[k]!, p[k + 1]!];
        const d = Number.isNaN(px) ? 0 : Math.hypot(x - px, y - py);
        for (; due <= along + d; due += STEP) {
          const f = d ? (due - along) / d : 0;
          const [X, Z] = [land.X(d ? mix(px, x, f) : x), land.Z(d ? mix(py, y, f) : y)];
          own.push(X, land.at(X, Z) + 0.05, Z, here);
        }
        along += d;
        time += d / fast;
        [px, py] = [x, y];
      }
      most = Math.max(most, here);
    }
    const n = own.length / 4;
    if (n < 4) continue;
    let sum = 0;
    for (let k = 3; k < own.length; k += 4) {
      sum += own[k]! * STEP;
      own[k]! /= most;
    }
    for (const v of own) places.push(v);
    cars += sum;
    // As many marks as the busiest stretch needs. Where there are fewer cars, those above its share aren't shown.
    owed += (most * n * STEP) / CARS;
    for (; owed >= 1; owed--) {
      runs.push(first, n - 1, random(), 1 / time);
      sorts.push(random(), random(), SIZE[net.kind[course[0]! >> 1]!]!);
    }
  }
  yield;
  const rows = Math.ceil(places.length / 4 / ROW);
  const data = new Float32Array(rows * ROW * 4);
  data.set(places);
  const ways = new THREE.DataTexture(data, ROW, rows, THREE.RGBAFormat, THREE.FloatType);
  ways.needsUpdate = true;
  const shape = new THREE.InstancedBufferGeometry();
  shape.setAttribute("position", new THREE.Float32BufferAttribute([-1, -1, 0, 1, -1, 0, 1, 1, 0, -1, 1, 0], 3));
  shape.setIndex([0, 1, 2, 0, 2, 3]);
  shape.setAttribute("aRun", new THREE.InstancedBufferAttribute(Float32Array.from(runs), 4));
  shape.setAttribute("aSort", new THREE.InstancedBufferAttribute(Float32Array.from(sorts), 3));
  shape.instanceCount = sorts.length / 3;
  const own = { uWays: { value: ways }, uSecond: { value: 0 }, uShare: { value: 1 }, uDot: { value: 0.5 }, uIn: { value: 0 } };
  const mesh = new THREE.Mesh(
    shape,
    new THREE.ShaderMaterial({
      name: "town traffic",
      transparent: false,
      depthWrite: false,
      side: THREE.DoubleSide,
      blending: THREE.CustomBlending,
      blendSrc: THREE.SrcAlphaFactor,
      blendDst: THREE.OneMinusSrcAlphaFactor,
      uniforms: { ...own, uWide: land.sky.uWide!, uBeam: land.sky.uBeam!, uSky: land.sky.uSky!, uNight: land.sky.uNight!, uDim: land.sky.uDim! },
      vertexShader: `
uniform highp sampler2D uWays; uniform vec3 uWide; uniform float uSecond, uShare, uDot;
attribute vec4 aRun; attribute vec3 aSort;
varying vec2 vAt; varying float vSeen, vSort;
vec4 place(float k) { int i = int(k); return texelFetch(uWays, ivec2(i % ${ROW}, i / ${ROW}), 0); }
void main() {
  float s = fract(aRun.z + uSecond * aRun.w) * aRun.y;
  float k = min(floor(s), aRun.y - 1.0);
  vec4 a = place(aRun.x + k), b = place(aRun.x + k + 1.0);
  vec4 p = mix(a, b, s - k);
  vec2 way = normalize(b.xz - a.xz + 1e-6);
  // As many as the hour has here, and none that springs up out of nothing where a course begins.
  vSeen = smoothstep(0.0, 0.06, p.w * uShare - aSort.x * 0.94) * smoothstep(0.0, 2.0, min(s, aRun.y - s));
  vAt = position.xy; vSort = aSort.y;
  // They keep to the right of the road as it is drawn.
  float beside = max(0.48 * (aSort.z > 0.99 ? uWide.x : uWide.y), 0.9 * uDot);
  float size = vSeen > 0.0 ? aSort.z : 0.0;
  p.xz += vec2(-way.y, way.x) * (beside + position.x * 1.05 * uDot * size) + way * position.y * 3.4 * uDot * size;
  gl_Position = projectionMatrix * modelViewMatrix * vec4(p.xyz, 1.0);
  gl_Position.z -= 0.0009 * gl_Position.w;
}`,
      fragmentShader: `
uniform vec3 uBeam, uSky; uniform float uNight, uDim, uIn; varying vec2 vAt; varying float vSeen, vSort;
void main() {
  float d = length(vec2(vAt.x, max(0.0, abs(vAt.y) - 0.55) / 0.45));
  float a = smoothstep(1.0, 0.45, d) * vSeen * uIn;
  if (a < 0.01) discard;
  // By day a roof in its paint, and after dark white ahead and red behind.
  vec3 paint = vSort < 0.4 ? vec3(0.95) : vSort < 0.58 ? vec3(0.5, 0.53, 0.56) : vSort < 0.84 ? vec3(0.075, 0.08, 0.095) : vSort < 0.92 ? vec3(0.05, 0.11, 0.26) : vec3(0.4, 0.06, 0.05);
  vec3 c = paint * (uBeam + uSky) * uDim;
  c = mix(c, mix(vec3(1.5, 0.10, 0.05), vec3(1.9, 1.65, 1.25), smoothstep(-0.35, 0.25, vAt.y)), smoothstep(0.15, 0.6, uNight));
  gl_FragColor = vec4(c, a);
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}`,
    }),
  );
  mesh.name = "traffic";
  mesh.frustumCulled = false;
  mesh.renderOrder = 3;
  mesh.visible = false;
  return {
    mesh,
    cars: Math.round(cars),
    marks: sorts.length / 3,
    set(second, dot, shown) {
      mesh.visible = shown > 0;
      own.uSecond.value = second;
      own.uShare.value = busy(counts.hours, second);
      own.uDot.value = dot;
      own.uIn.value = smooth(clamp(shown));
    },
  };
}
