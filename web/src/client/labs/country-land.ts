/**
 * The ground of the cement map: the country's real relief and color under a low sun, its coasts, lakes, rivers and
 * state lines, and the sea floor around it. Ten kilometres to a unit, north to −z. Round that lie the rest of the
 * continent and two oceans, coarser and flat, whose light is already in their picture.
 */
import * as THREE from "three";
import { cells, points, type Country } from "../../records";
import type { Layout } from "../link";
import { clamp, INK, type Look, smooth, V } from "./stage";
import { paper } from "../../models/paper";

const S = 0.1;
/** Land is drawn 25 times as high as it is, and the sea floor 6 times as deep. */
const [UP, DOWN] = [0.0025, 0.0006];

/** The edges of `media/air/country-around.webp`, km, as `data/make.py` cut it. */
const AROUND = { west: -6400, south: -1900, east: 5200, north: 5400 };
/** Shares of the map, from its rim, over which it goes over into that. */
const RIM = [0.045, 0.06] as const;
/** What lies far off fades into the dusk, which the sky over the horizon begins with. */
const DUSK = `
const vec3 HAZE = vec3(0.029, 0.043, 0.072);
vec3 dusk(vec3 color, float far) { return mix(color, HAZE, 1.0 - exp(-pow(far / 1050.0, 4.0))); }`;

/**
 * How much of the map is seen: its middle stands in the middle of what the controls leave free, and as wide a piece of it
 * fills that at every size of the window. `4-labs.css` puts the still picture where this puts the scene.
 */
export const framed = ({ width, height, covers }: Layout): [x: number, y: number, more: number] => {
  const left = Math.max(0, ...covers.map((c) => c.right));
  return [left / 2 / width, 0, (SEEN * height) / (width - left)];
};
const SEEN = 1.6;
/** From where all of it is seen. */
export const whole = (narrow: boolean): Look => (narrow ? { at: V(0, 0, 8), distance: 740, turn: 0, rise: 64 } : { at: V(0, 0, 4), distance: 620, turn: 0, rise: 50 });

export interface Ground {
  group: THREE.Group;
  X(x: number): number;
  Z(y: number): number;
  /** Height of the land at a place in map units. */
  at(X: number, Z: number): number;
  /** Where a longitude and a latitude, in degrees, lie on it. */
  on(lon: number, lat: number): THREE.Vector3;
  /** Its outlines as pairs of points on the ground, for all states or those of one district. */
  borders(district?: number): Float32Array;
  /** Lights a district up, and marks those whose records clash. */
  mark(district: number, clash: number[]): void;
  /** 0 to 1: how far the last mark has faded in. */
  fade(t: number): void;
  /** Lays a finer picture over a square of the land: its north-west corner and its side, km. It shows once `sharp` lets it. */
  near(sheet: THREE.Texture, west: number, north: number, side: number): void;
  /** 0 to 1: how far the finer picture has come out. */
  sharp(t: number): void;
}

/**
 * Colour that a view lays over the land. `body` is GLSL that may change `lit`, the lit colour of the ground, where `tint` is
 * that colour without the light and `home` says how much of it is the country's own. `vUv` runs over the map from its north-west corner.
 */
export interface Dye {
  uniforms: Record<string, THREE.IUniform>;
  head: string;
  body: string;
}

/** `seen` is the land's color from space, over the whole map, and `beyond` is all that lies round it. */
export function* makeGround(c: Country, seen: THREE.Texture, beyond: THREE.Texture, light: boolean, dye?: Dye): Generator<void, Ground> {
  const { cols, rows } = c.high;
  const [cx, cy] = [-49, 1720];
  const [wide, tall] = [c.east - c.west, c.north - c.south];
  const X = (x: number) => (x - cx) * S;
  const Z = (y: number) => (cy - y) * S;

  /* ---------- Heights ---------- */
  const code = cells(c.high);
  yield;
  const raw = Float32Array.from(code, (v) => (v > 0 ? (v / 8) ** 2 : -((v / 3) ** 2)));
  yield;
  // The record's steps would show as terraces on the plains, so low ground takes the mean of its neighbours.
  const high = raw.slice();
  for (let r = 1; r < rows - 1; r++) {
    for (let q = 1; q < cols - 1; q++) {
      const i = r * cols + q;
      const v = raw[i]!;
      if (v <= 0 || v > 1500) continue;
      let sum = 0;
      for (const j of [i - cols - 1, i - cols, i - cols + 1, i - 1, i, i + 1, i + cols - 1, i + cols, i + cols + 1]) sum += Math.max(raw[j]!, 0);
      high[i] = v + (sum / 9 - v) * (1 - clamp((v - 500) / 1000));
    }
    if (r % 60 === 0) yield;
  }
  const lift = (h: number) => (h > 0 ? h * UP : h * DOWN);
  const read = (u: number, v: number) => {
    const [a, b] = [clamp(u * cols - 0.5, 0, cols - 1.001), clamp(v * rows - 0.5, 0, rows - 1.001)];
    const [i, j] = [Math.floor(a), Math.floor(b)];
    const [f, g] = [a - i, b - j];
    const k = j * cols + i;
    return (high[k]! * (1 - f) + high[k + 1]! * f) * (1 - g) + (high[k + cols]! * (1 - f) + high[k + cols + 1]! * f) * g;
  };
  /** The map is flat at its rim, as what lies round it is. */
  const inner = (u: number, v: number) => smooth(clamp(Math.min(u, 1 - u) / RIM[0])) * smooth(clamp(Math.min(v, 1 - v) / RIM[1]));
  const height = (u: number, v: number) => lift(read(u, v)) * inner(u, v);
  const at = (px: number, pz: number) => Math.max(0, height((px / S + cx - c.west) / wide, (c.north - cy + pz / S) / tall));

  /* ---------- Slopes, for the light ---------- */
  const half = THREE.DataUtils.toHalfFloat;
  const slopes = new Uint16Array(cols * rows * 4);
  const [dx, dz] = [((wide / cols) * S) * 2, ((tall / rows) * S) * 2];
  /** The land about each cell, to tell a ridge from a valley. */
  const around = Float32Array.from(high, (h) => Math.max(h, 0));
  for (const step of [1, cols])
    for (let pass = 0; pass < 2; pass++) {
      const was = around.slice();
      for (let i = 4 * step; i < was.length - 4 * step; i++) around[i] = (was[i - 4 * step]! + was[i - 2 * step]! + was[i]! + was[i + 2 * step]! + was[i + 4 * step]!) / 5;
      yield;
    }
  for (let r = 0; r < rows; r++) {
    for (let q = 0; q < cols; q++) {
      const i = r * cols + q;
      const [w, e] = [high[i - (q ? 1 : 0)]!, high[i + (q < cols - 1 ? 1 : 0)]!];
      const [n, s] = [high[i - (r ? cols : 0)]!, high[i + (r < rows - 1 ? cols : 0)]!];
      // The sea floor's slopes are drawn as steep as the land's.
      const k = high[i]! > 0 ? UP : UP * 0.35;
      slopes[i * 4] = half(((e - w) * k) / dx);
      slopes[i * 4 + 1] = half(((s - n) * k) / dz);
      slopes[i * 4 + 2] = half(high[i]! / 1000);
      slopes[i * 4 + 3] = half(high[i]! > 0 ? clamp((high[i]! - around[i]!) / 420, -1, 1) : 0);
    }
    if (r % 40 === 0) yield;
  }
  const relief = new THREE.DataTexture(slopes, cols, rows, THREE.RGBAFormat, THREE.HalfFloatType);
  relief.magFilter = relief.minFilter = THREE.LinearFilter;
  relief.flipY = false;
  relief.needsUpdate = true;

  /* ---------- Coasts, water and state lines ---------- */
  const sheet = (width: number) => {
    const canvas = paper(1, 1);
    [canvas.width, canvas.height] = [width, Math.round((width * tall) / wide)];
    const g = canvas.getContext("2d")!;
    g.fillStyle = "#000";
    g.fillRect(0, 0, canvas.width, canvas.height);
    // Each colour is a chart of its own.
    g.globalCompositeOperation = "lighter";
    g.lineJoin = g.lineCap = "round";
    const texture = new THREE.CanvasTexture(canvas);
    texture.flipY = false;
    texture.anisotropy = 8;
    return { canvas, g, texture, k: width / wide };
  };
  const trace = (lists: number[][], k: number, from = 0) => {
    const path = new Path2D();
    for (const flat of lists) points(flat, from).forEach(([x, y], i) => path[i ? "lineTo" : "moveTo"]((x - c.west) * k, (c.north - y) * k));
    return path;
  };
  const chart = sheet(light ? 2048 : 4096);
  const { g, k } = chart;
  const states = trace(c.states, k, 1);
  yield;
  // Red is land: full at home, a third abroad. Green is lakes on it, and blue the rivers, which a finer picture has too.
  g.fillStyle = "#500000";
  g.fill(trace(c.abroad, k), "evenodd");
  g.fillStyle = "#ff0000";
  g.fill(states);
  g.strokeStyle = "#200000";
  g.lineWidth = 3 * k;
  g.stroke(states);
  yield;
  g.strokeStyle = "#0000ff";
  g.lineWidth = Math.max(1.1, 3.2 * k);
  g.stroke(trace(c.rivers, k));
  g.fillStyle = "#00ff00";
  g.fill(trace(c.lakes, k), "evenodd");
  yield;
  const marks = sheet(1024);
  const homes = c.districts.map((_, d) => trace(c.states.filter(([own]) => own === d), marks.k, 1));
  const before = sheet(1024);

  /* ---------- The ground itself ---------- */
  const none = new THREE.DataTexture(new Uint8Array(4), 1, 1);
  none.needsUpdate = true;
  const uniforms = {
    uNear: { value: none as THREE.Texture },
    uNearAt: { value: new THREE.Vector3(0, 0, 1) },
    uSharp: { value: 0 },
    uRelief: { value: relief },
    uSeen: { value: seen },
    uBeyond: { value: beyond },
    uSpan: { value: new THREE.Vector4(X(AROUND.west), Z(AROUND.north), (AROUND.east - AROUND.west) * S, (AROUND.north - AROUND.south) * S) },
    uChart: { value: chart.texture },
    uMarks: { value: marks.texture },
    uBefore: { value: before.texture },
    uFade: { value: 1 },
    uSun: { value: new THREE.Vector3(-0.84, 0.42, -0.34).normalize() },
    uCell: { value: new THREE.Vector2(1 / chart.canvas.width, 1 / chart.canvas.height) },
    ...dye?.uniforms,
  };
  const material = new THREE.ShaderMaterial({
    name: "country",
    uniforms,
    vertexShader: "varying vec2 vUv; varying vec3 vAt; void main() { vUv = uv; vec4 w = modelMatrix * vec4(position, 1.0); vAt = w.xyz; gl_Position = projectionMatrix * viewMatrix * w; }",
    fragmentShader: `
uniform sampler2D uRelief, uSeen, uBeyond, uChart, uMarks, uBefore, uNear; uniform vec3 uNearAt; uniform float uFade, uSharp; uniform vec3 uSun; uniform vec2 uCell; uniform vec4 uSpan;
varying vec2 vUv; varying vec3 vAt;
${DUSK}
${dye?.head ?? ""}
void main() {
  vec4 g = texture2D(uRelief, vUv);
  vec4 c = texture2D(uChart, vUv);
  vec3 n = normalize(vec3(-g.x * 1.2, 1.0, -g.y * 1.2));
  float home = smoothstep(0.4, 0.75, c.r);
  float land = smoothstep(0.1, 0.24, c.r);
  // The finer picture ends softly, and is empty where it has no land.
  vec2 k = (vAt.xz - uNearAt.xy) * uNearAt.z;
  vec4 near = texture2D(uNear, k);
  vec2 lap = smoothstep(vec2(0.0), vec2(0.12), min(k, 1.0 - k));
  float fine = near.a * lap.x * lap.y * uSharp;
  // It has the country's own waters. Beside it the rivers step back, so that they don't end in a stump.
  float water = max(c.g * (1.0 - fine * home), c.b * (1.0 - max(fine, 0.55 * uSharp)));
  float sun = max(dot(n, uSun), 0.0) / uSun.y;
  // Its color as a satellite saw it. Forest and field are dark from up there, and are brought nearer to the desert.
  vec3 tint = pow(mix(texture2D(uSeen, vUv).rgb, near.rgb / max(near.a, 0.01), fine), vec3(0.78));
  tint /= 1.0 + 1.1 * dot(tint, vec3(0.3, 0.6, 0.1));
  vec3 warm = vec3(1.95, 1.10, 0.58), cool = vec3(0.30, 0.42, 0.74);
  float open = 1.0 + 0.5 * g.w;
  // Level ground gets the sun in full. A steep slope gets little more, and one turned away still has some of the haze's light.
  float day = pow(sun, 1.2);
  day = 0.1 + 1.26 * day / (1.0 + 0.4 * day);
  vec3 lit = tint * (warm * day * 0.72 + cool * (0.55 + 0.45 * n.y)) * open;
  lit = mix(lit * vec3(0.36, 0.42, 0.52), lit, home);
  // The chosen district in green, and those whose records clash in red.
  vec4 now = mix(texture2D(uBefore, vUv), texture2D(uMarks, vUv), uFade);
  float light = dot(lit, vec3(0.3, 0.6, 0.1));
  lit = mix(lit, light * vec3(0.30, 1.05, 0.88) + vec3(0.0, 0.020, 0.018), now.r * home * 0.4);
  lit = mix(lit, light * vec3(1.75, 0.34, 0.22) + vec3(0.035, 0.002, 0.0), now.g * home * 0.72);
${dye?.body ?? ""}
  // Rivers and lakes hold the sky.
  lit = mix(lit, vec3(0.12, 0.23, 0.34) * (0.75 + 0.5 * home), water * 0.85 * mix(0.35, 1.0, home));
  // Sea: the shelf shows through, and the coast catches the light.
  float deep = clamp(-g.z / 4.2, 0.0, 1.0);
  vec3 sea = mix(vec3(0.016, 0.062, 0.086), vec3(0.004, 0.011, 0.024), pow(deep, 0.42));
  sea *= 0.55 + 0.62 * sun;
  float shore = 0.0;
  for (int i = 0; i < 8; i++) { float a = float(i) * 0.7854; shore += smoothstep(0.1, 0.3, texture2D(uChart, vUv + vec2(cos(a), sin(a)) * uCell * 7.0).r); }
  sea += vec3(0.03, 0.11, 0.14) * shore / 8.0;
  vec3 color = mix(sea, lit, land);
  vec2 rim = smoothstep(vec2(0.0), vec2(${RIM.join()}), min(vUv, 1.0 - vUv));
  color = mix(texture2D(uBeyond, (vAt.xz - uSpan.xy) / uSpan.zw).rgb, color, rim.x * rim.y);
  gl_FragColor = vec4(dusk(color, distance(cameraPosition, vAt)), 1.0);
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}`,
  });
  const outside = new THREE.ShaderMaterial({
    name: "country-around",
    uniforms: { uBeyond: uniforms.uBeyond },
    vertexShader: "varying vec2 vUv; varying vec3 vAt; void main() { vUv = uv; vec4 w = modelMatrix * vec4(position, 1.0); vAt = w.xyz; gl_Position = projectionMatrix * viewMatrix * w; }",
    fragmentShader: `
uniform sampler2D uBeyond;
varying vec2 vUv; varying vec3 vAt;
${DUSK}
void main() {
  // The picture ends in the haze, near the pole and far out at sea.
  vec2 rim = smoothstep(vec2(0.0), vec2(0.1, 0.16), min(vUv, 1.0 - vUv));
  gl_FragColor = vec4(mix(HAZE, dusk(texture2D(uBeyond, vUv).rgb, distance(cameraPosition, vAt)), rim.x * rim.y), 1.0);
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}`,
  });
  const sky = new THREE.Mesh(
    new THREE.SphereGeometry(1, 24, 16),
    new THREE.ShaderMaterial({
      name: "country-sky",
      side: THREE.BackSide,
      depthTest: false,
      depthWrite: false,
      uniforms: { uSun: uniforms.uSun, uInk: { value: new THREE.Color(INK) } },
      // It goes with the camera, behind everything.
      vertexShader: "varying vec3 vWay; void main() { vWay = position; gl_Position = projectionMatrix * vec4(mat3(viewMatrix) * position * 100.0, 1.0); }",
      fragmentShader: `
uniform vec3 uSun, uInk; varying vec3 vWay;
${DUSK}
void main() {
  vec3 way = normalize(vWay);
  float west = 0.5 + 0.5 * dot(normalize(way.xz + 1e-5), normalize(uSun.xz));
  vec3 low = HAZE * mix(vec3(1.0), vec3(2.4, 1.6, 1.0), west * west * exp(-abs(way.y) * 14.0));
  gl_FragColor = vec4(mix(low, uInk, smoothstep(0.0, 0.42, way.y)), 1.0);
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}`,
    }),
  );
  sky.renderOrder = -1;
  sky.frustumCulled = false;
  /** It has a hole where the map is, whose rim lies on it. */
  const ring = () => {
    const { x, y, z, w } = uniforms.uSpan.value;
    const lap = 0.6;
    const [us, vs] = [[x, X(c.west) + lap, X(c.east) - lap, x + z], [y, Z(c.north) + lap, Z(c.south) - lap, y + w]];
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.Float32BufferAttribute(vs.flatMap((b) => us.flatMap((a) => [a, -0.02, b])), 3));
    g.setAttribute("uv", new THREE.Float32BufferAttribute(vs.flatMap((b) => us.flatMap((a) => [(a - x) / z, (b - y) / w])), 2));
    g.setIndex([0, 1, 2, 4, 6, 8, 9, 10].flatMap((i) => [i, i + 4, i + 1, i + 1, i + 4, i + 5]));
    return g;
  };
  const every = light ? 2 : 1;
  const [nx, nz] = [Math.floor(cols / every), Math.floor(rows / every)];
  const pos = new Float32Array(nx * nz * 3);
  const uv = new Float32Array(nx * nz * 2);
  for (let r = 0; r < nz; r++) {
    for (let q = 0; q < nx; q++) {
      const i = r * nx + q;
      const [u, v] = [q / (nx - 1), r / (nz - 1)];
      pos.set([X(c.west + u * wide), height(u, v), Z(c.north - v * tall)], i * 3);
      uv.set([u, v], i * 2);
    }
    if (r % 40 === 0) yield;
  }
  const idx = new Uint32Array((nx - 1) * (nz - 1) * 6);
  for (let r = 0, i = 0; r < nz - 1; r++) for (let q = 0; q < nx - 1; q++, i += 6) idx.set([r * nx + q, (r + 1) * nx + q, r * nx + q + 1, r * nx + q + 1, (r + 1) * nx + q, (r + 1) * nx + q + 1], i);
  yield;
  const body = new THREE.BufferGeometry();
  body.setAttribute("position", new THREE.BufferAttribute(pos, 3));
  body.setAttribute("uv", new THREE.BufferAttribute(uv, 2));
  body.setIndex(new THREE.BufferAttribute(idx, 1));
  const mesh = new THREE.Mesh(body, material);
  mesh.frustumCulled = false;
  const group = new THREE.Group().add(sky, mesh, new THREE.Mesh(ring(), outside));

  return {
    group,
    X,
    Z,
    at,
    // The projection that `data/make.py` drew the map with: Albers, true along 29.5° and 45.5° north.
    on(lon, lat) {
      const rad = Math.PI / 180;
      const [s1, s2] = [Math.sin(29.5 * rad), Math.sin(45.5 * rad)];
      const n = (s1 + s2) / 2;
      const k = Math.cos(29.5 * rad) ** 2 + 2 * n * s1;
      const rho = (p: number) => (6371 * Math.sqrt(k - 2 * n * Math.sin(p * rad))) / n;
      const t = n * (lon + 96) * rad;
      const [x, z] = [X(rho(lat) * Math.sin(t)), Z(rho(23) - rho(lat) * Math.cos(t))];
      return new THREE.Vector3(x, at(x, z), z);
    },
    borders(district) {
      const out: number[] = [];
      for (const [own, ...flat] of c.states) {
        if (district !== undefined && own !== district) continue;
        const line = points(flat).map(([x, y]) => [X(x), Z(y)] as const);
        for (let i = 1; i < line.length; i++) {
          const [a, b] = [line[i - 1]!, line[i]!];
          const n = Math.max(1, Math.ceil(Math.hypot(b[0] - a[0], b[1] - a[1]) / 0.9));
          for (let j = 0; j < n; j++)
            for (const t of [j / n, (j + 1) / n]) {
              const [px, pz] = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
              out.push(px, at(px, pz) + 0.12, pz);
            }
        }
      }
      return new Float32Array(out);
    },
    mark(district, clash) {
      const old = before.g;
      old.globalCompositeOperation = "copy";
      old.drawImage(marks.canvas, 0, 0);
      before.texture.needsUpdate = true;
      const m = marks.g;
      m.globalCompositeOperation = "source-over";
      m.fillStyle = "#000";
      m.fillRect(0, 0, marks.canvas.width, marks.canvas.height);
      m.globalCompositeOperation = "lighter";
      m.fillStyle = "#00ff00";
      for (const d of clash) m.fill(homes[d]!);
      if (!clash.includes(district)) {
        m.fillStyle = "#ff0000";
        m.fill(homes[district]!);
      }
      marks.texture.needsUpdate = true;
    },
    fade: (t) => void (uniforms.uFade.value = t),
    near(sheet, west, north, side) {
      uniforms.uNear.value = sheet;
      uniforms.uNearAt.value.set(X(west), Z(north), 1 / (side * S));
    },
    sharp: (t) => void (uniforms.uSharp.value = t),
  };
}
