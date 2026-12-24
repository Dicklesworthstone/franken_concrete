/**
 * Cement that went by rail from region to region (`twin rail`), on the country's main lines. A train on the map is
 * 2,500 tonnes, which is about 26 cars, and all run at one speed. A line is as wide as what it carried.
 *
 * The Surface Transportation Board names regions, not stations or routes. So a load runs from the city that a region is
 * called by to the other one, the shortest way over the tracks. `data/make.py` found those ways.
 */
import * as THREE from "three";
import type { Tracks } from "../../records";
import type { Ground } from "./country-land";

/** Thousands of tonnes by way, such as `134>131`. A load that stays in its region has the same code twice. */
export type Moves = [way: string, kt: number][];

export interface Rails {
  group: THREE.Group;
  /** How much of it is seen, how far the last change of year has come, and the clock of the trains, all 0 to 1. */
  shown: THREE.IUniform<number>;
  turn: THREE.IUniform<number>;
  city(code: string): THREE.Vector3 | undefined;
  /** What runs from now on. `turn` leads from what ran before to it. */
  send(moves: Moves): void;
}

/** Tonnes to a train, the length it is drawn with, in units of 10 km, and places kept along a way. */
const [LOAD, TRAIN, HOLD] = [2500, 1.7, 512];
const TINTS = ["#ffb24a", "#ff8a4f", "#ffd98a", "#ff9fa6", "#8fe0ff", "#9db8ff"];

export function* layRails(ground: Ground, tracks: Tracks, clock: THREE.IUniform<number>, cycle: number, speed: number, dots: THREE.IUniform<number>): Generator<void, Rails> {
  const group = new THREE.Group();
  const [shown, turn] = [{ value: 0 }, { value: 1 }];
  const line = (steps: number[]) => {
    const out: [number, number][] = [];
    for (let i = 0, x = 0, y = 0; i < steps.length; i += 2) out.push([ground.X((x += steps[i]!)), ground.Z((y += steps[i + 1]!))]);
    return out;
  };
  /** The same line with a point at least every `most` units, so that it follows the hills. */
  const fine = (points: [number, number][], most: number) => {
    const out = [points[0]!];
    for (let i = 1; i < points.length; i++) {
      const [a, b] = [points[i - 1]!, points[i]!];
      const n = Math.max(1, Math.ceil(Math.hypot(b[0] - a[0], b[1] - a[1]) / most));
      for (let j = 1; j <= n; j++) out.push([a[0] + ((b[0] - a[0]) * j) / n, a[1] + ((b[1] - a[1]) * j) / n]);
    }
    return out;
  };

  /* ---------- Every other main line, faint ---------- */
  const faint: number[] = [];
  for (const [i, steps] of tracks.rest.entries()) {
    const points = fine(line(steps), 1.2);
    for (let k = 1; k < points.length; k++) for (const [x, z] of [points[k - 1]!, points[k]!]) faint.push(x, ground.at(x, z) + 0.12, z);
    if (i % 200 === 199) yield;
  }
  const tracksOnly = new THREE.LineSegments(
    new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(faint, 3)),
    new THREE.LineBasicMaterial({ color: "#a9bdd8", transparent: true, depthWrite: false }),
  );
  tracksOnly.onBeforeRender = () => void ((tracksOnly.material as THREE.LineBasicMaterial).opacity = 0.34 * shown.value);

  /* ---------- The lines in use, as wide as their load ---------- */
  const used = tracks.used.map(line);
  yield;
  // Where just two lines meet, both take the direction across the joint, so that a wide ribbon runs on without a notch.
  const joints = new Map<string, [number, number][]>();
  const joint = ([x, z]: [number, number]) => `${x.toFixed(4)} ${z.toFixed(4)}`;
  for (const own of used)
    for (const [end, next] of [[own[0]!, own[1]!], [own.at(-1)!, own.at(-2)!]]) joints.set(joint(end!), [...(joints.get(joint(end!)) ?? []), next!]);
  const across = (own: [number, number][], first: boolean) => {
    const met = joints.get(joint(first ? own[0]! : own.at(-1)!))!;
    const mine = first ? own[1]! : own.at(-2)!;
    return met.length === 2 ? met.find((p) => p !== mine) : undefined;
  };
  const [at, aside, index, owner]: [number[], number[], number[], number[]] = [[], [], [], []];
  for (const [i, own] of used.entries()) {
    const points = fine(own, 0.8);
    const unit = (a: [number, number], b: [number, number]) => {
      const d = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
      return [(b[0] - a[0]) / d, (b[1] - a[1]) / d] as const;
    };
    points.forEach(([x, z], k) => {
      const [a, b] = [points[k - 1] ?? across(own, true), points[k + 1] ?? across(own, false)];
      const come = a ? unit(a, [x, z]) : unit([x, z], b!);
      const go = b ? unit([x, z], b) : come;
      // Wider at a bend, so that the ribbon keeps its width on both sides of it, but never more than half as wide again.
      const [sx, sz] = [come[0] + go[0], come[1] + go[1]];
      const s = Math.hypot(sx, sz) || 1;
      const bend = Math.min(1.5, 2 / s);
      const [nx, nz] = [(-sz / s) * bend, (sx / s) * bend];
      const v = at.length / 3;
      const y = ground.at(x, z) + 0.2;
      for (const side of [-1, 1]) {
        at.push(x, y, z);
        aside.push(nx, nz, side);
        owner.push(i);
      }
      if (k) index.push(v - 2, v - 1, v, v, v - 1, v + 1);
    });
    if (i % 200 === 199) yield;
  }
  const loads = new THREE.Float32BufferAttribute(new Float32Array(owner.length * 2), 2);
  const bed = new THREE.BufferGeometry();
  bed.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
  bed.setAttribute("aAside", new THREE.Float32BufferAttribute(aside, 3));
  bed.setAttribute("aLoad", loads);
  bed.setIndex(index);
  const sheer = { transparent: true, depthWrite: false, blending: THREE.AdditiveBlending, side: THREE.DoubleSide };
  const uniforms = { uShown: shown, uTurn: turn, uClock: clock, uDots: dots };
  const ribbons = new THREE.Mesh(
    bed,
    new THREE.ShaderMaterial({
      name: "rail loads",
      ...sheer,
      uniforms,
      vertexShader: `
uniform float uTurn, uDots; attribute vec3 aAside; attribute vec2 aLoad; varying float vAcross, vLight;
void main() {
  float kt = mix(aLoad.x, aLoad.y, uTurn);
  vec4 eye = viewMatrix * vec4(position, 1.0);
  // Never thinner than a pixel and a half; a line that thin gives less light instead.
  float wide = 0.12 + 0.026 * sqrt(kt), least = 0.75 * -eye.z / uDots;
  vLight = kt > 0.0 ? smoothstep(0.0, 4.0, kt) * min(1.0, 0.35 + wide / least * 0.4) * (0.45 + 0.55 * min(1.0, sqrt(kt) / 28.0)) : 0.0;
  vAcross = aAside.z;
  gl_Position = projectionMatrix * viewMatrix * vec4(position + vec3(aAside.x, 0.0, aAside.y) * aAside.z * max(wide, least), 1.0);
}`,
      fragmentShader: `
uniform float uShown; varying float vAcross, vLight;
void main() {
  float a = 1.0 - abs(vAcross);
  gl_FragColor = vec4(vec3(1.0, 0.36, 0.05) * smoothstep(0.0, 0.7, a) * 0.42 * vLight * uShown, 1.0);
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}`,
    }),
  );

  /* ---------- The ways, as the trains read them ---------- */
  const names = Object.keys(tracks.routes);
  const ways = new Float32Array(HOLD * names.length * 4);
  const long = new Float32Array(names.length);
  for (const [row, name] of names.entries()) {
    const points: [number, number][] = [];
    for (const n of tracks.routes[name]!) {
      const own = used[Math.abs(n) - 1]!;
      for (let k = 0; k < own.length; k++) {
        const p = own[n > 0 ? k : own.length - 1 - k]!;
        const last = points.at(-1);
        if (!last || last[0] !== p[0] || last[1] !== p[1]) points.push(p);
      }
    }
    const gone = [0];
    for (let k = 1; k < points.length; k++) gone.push(gone[k - 1]! + Math.hypot(points[k]![0] - points[k - 1]![0], points[k]![1] - points[k - 1]![1]));
    const all = (long[row] = gone.at(-1)!);
    for (let i = 0, k = 1; i < HOLD; i++) {
      const s = (all * i) / (HOLD - 1);
      while (k < points.length - 1 && gone[k]! < s) k++;
      const [a, b] = [points[k - 1]!, points[k]!];
      const f = (s - gone[k - 1]!) / (gone[k]! - gone[k - 1]! || 1);
      const [x, z] = [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f];
      ways.set([x, ground.at(x, z) + 0.35, z, 0], (row * HOLD + i) * 4);
    }
    if (row % 12 === 11) yield;
  }
  const map = new THREE.DataTexture(ways, HOLD, names.length, THREE.RGBAFormat, THREE.FloatType);
  map.needsUpdate = true;
  const rows = new Map(names.map((name, row) => [name, row]));

  /* ---------- Trains ---------- */
  const parts = 5;
  const body = new THREE.InstancedBufferGeometry();
  body.setAttribute("position", new THREE.Float32BufferAttribute(Array.from({ length: parts + 1 }, (_, i) => [i / parts, -1, 0, i / parts, 1, 0]).flat(), 3));
  body.setIndex(Array.from({ length: parts }, (_, i) => [0, 1, 2, 2, 1, 3].map((k) => i * 2 + k)).flat());
  body.instanceCount = 0;
  const trains = new THREE.Mesh(
    body,
    new THREE.ShaderMaterial({
      name: "trains",
      ...sheer,
      uniforms: { ...uniforms, uWays: { value: map } },
      vertexShader: `
uniform highp sampler2D uWays; uniform float uClock, uTurn, uDots;
// aTrain: its way, when in the cycle it leaves, how long the way is, and whether it stays (0), comes (1) or goes (2) with the year.
attribute vec4 aTrain; attribute vec3 aTint; varying vec3 vTint; varying vec2 vAt; varying float vLight;
vec3 spot(float s) {
  float u = clamp(s, 0.0, 1.0) * ${(HOLD - 1).toFixed(1)};
  int i = int(u), row = int(aTrain.x + 0.5);
  return mix(texelFetch(uWays, ivec2(i, row), 0).xyz, texelFetch(uWays, ivec2(min(i + 1, ${HOLD - 1}), row), 0).xyz, fract(u));
}
void main() {
  float own = ${TRAIN.toFixed(2)} / aTrain.z, head = fract(uClock - aTrain.y) * ${(cycle * speed).toFixed(1)} / aTrain.z;
  float here = aTrain.w < 0.5 ? 1.0 : aTrain.w < 1.5 ? uTurn : 1.0 - uTurn;
  vAt = position.xy; vTint = aTint;
  if (head > 1.0 + own || here <= 0.0) { gl_Position = vec4(0.0, 0.0, 2.0, 1.0); vLight = 0.0; return; }
  float s = head - (1.0 - position.x) * own;
  vec3 p = spot(s);
  vec2 d = spot(s + 0.004).xz - spot(s - 0.004).xz;
  d /= max(length(d), 1e-4);
  vec4 eye = viewMatrix * vec4(p, 1.0);
  float pixel = -eye.z / uDots, wide = max(0.13, 0.8 * pixel);
  // Trains keep to the right, so that those that meet pass side by side.
  p.xz += vec2(-d.y, d.x) * (wide * 1.1 + position.y * wide);
  gl_Position = projectionMatrix * viewMatrix * vec4(p, 1.0);
  vLight = here * smoothstep(1.0 + own, 1.0, head);
}`,
      fragmentShader: `
uniform float uShown; varying vec3 vTint; varying vec2 vAt; varying float vLight;
void main() {
  float a = 1.0 - vAt.y * vAt.y;
  gl_FragColor = vec4((vTint * (0.25 + 0.95 * vAt.x) + vec3(1.0, 0.94, 0.82) * 2.2 * pow(vAt.x, 5.0)) * a * vLight * uShown, 1.0);
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}`,
    }),
  );

  /* ---------- Cities, with a glow for what reaches them ---------- */
  const cities = new Map(
    Object.entries(tracks.cities).map(([code, [x, y]]) => {
      const [X, Z] = [ground.X(x), ground.Z(y)];
      return [code, new THREE.Vector3(X, ground.at(X, Z), Z)] as const;
    }),
  );
  const codes = [...cities.keys()];
  const disc = new THREE.PlaneGeometry(2, 2).rotateX(-Math.PI / 2);
  const pool = new THREE.InstancedBufferGeometry();
  pool.setAttribute("position", disc.getAttribute("position"));
  pool.setIndex(disc.index);
  pool.setAttribute("aCity", new THREE.InstancedBufferAttribute(Float32Array.from(codes.flatMap((code) => cities.get(code)!.toArray())), 3));
  const taken = new THREE.InstancedBufferAttribute(new Float32Array(codes.length * 2), 2);
  pool.setAttribute("aLoad", taken);
  pool.instanceCount = codes.length;
  const towns = new THREE.Mesh(
    pool,
    new THREE.ShaderMaterial({
      name: "rail cities",
      ...sheer,
      depthTest: false,
      uniforms,
      vertexShader: `
uniform float uTurn; attribute vec3 aCity; attribute vec2 aLoad; varying vec2 vAt; varying float vLight;
void main() {
  float kt = mix(aLoad.x, aLoad.y, uTurn), wide = 1.6 + 0.16 * sqrt(kt);
  vAt = position.xz; vLight = kt > 0.0 ? clamp(0.4 + kt / 700.0, 0.0, 1.0) : 0.0;
  gl_Position = projectionMatrix * viewMatrix * vec4(aCity + vec3(position.x, 0.02, position.z) * wide, 1.0);
}`,
      fragmentShader: `
uniform float uShown; varying vec2 vAt; varying float vLight;
void main() {
  float d = length(vAt), a = max(0.0, 1.0 - d);
  gl_FragColor = vec4((vec3(0.28, 0.9, 0.82) * (0.45 * a * a + 0.5 * smoothstep(0.06, 0.0, abs(d - 0.62))) + vec3(1.0) * 0.55 * exp(-d * d * 40.0)) * vLight * uShown, 1.0);
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}`,
    }),
  );
  for (const [k, o] of [tracksOnly, towns, ribbons, trains].entries()) {
    o.frustumCulled = false;
    o.renderOrder = 2 + k;
    group.add(o);
  }

  const settle = (a: THREE.BufferAttribute, now: (i: number) => number) => {
    for (let i = 0; i < a.count; i++) a.setXY(i, a.getX(i) + (a.getY(i) - a.getX(i)) * turn.value, now(i));
    a.needsUpdate = true;
  };
  let before = new Map<string, number>();
  return {
    group,
    shown,
    turn,
    city: (code) => cities.get(code),
    send(moves) {
      const lines = new Float32Array(used.length);
      const got = new Map<string, number>();
      for (const [way, kt] of moves) {
        for (const n of tracks.routes[way] ?? []) lines[Math.abs(n) - 1]! += kt;
        const to = way.split(">")[1]!;
        got.set(to, (got.get(to) ?? 0) + kt);
      }
      settle(loads, (i) => lines[owner[i]!]!);
      settle(taken, (i) => got.get(codes[i]!) ?? 0);
      // Whole trains to every way, and what is left over goes on to the next, so that they add up to all that was named.
      const now = new Map<string, number>();
      let over = 0;
      for (const [way, kt] of moves) {
        if (!rows.has(way)) continue;
        over += (kt * 1000) / LOAD;
        now.set(way, Math.floor(over));
        over -= Math.floor(over);
      }
      const [train, tint]: [number[], number[]] = [[], []];
      const colour = new THREE.Color();
      for (const [way, row] of rows) {
        const [was, is] = [before.get(way) ?? 0, now.get(way) ?? 0];
        colour.set(TINTS[Number(way.slice(0, 3)) % TINTS.length]!);
        for (let k = 0; k < Math.max(was, is); k++) {
          train.push(row, (row * 0.381966 + k * 0.618034) % 1, long[row]!, k < Math.min(was, is) ? 0 : k < is ? 1 : 2);
          tint.push(colour.r, colour.g, colour.b);
        }
      }
      for (const name of ["aTrain", "aTint"]) body.deleteAttribute(name);
      body.dispose();
      body.setAttribute("aTrain", new THREE.InstancedBufferAttribute(Float32Array.from(train), 4));
      body.setAttribute("aTint", new THREE.InstancedBufferAttribute(Float32Array.from(tint), 3));
      body.instanceCount = train.length / 4;
      before = now;
    },
  };
}
