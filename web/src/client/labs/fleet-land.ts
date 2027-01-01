/**
 * The ground of San Antonio: an aerial photograph laid over the relief, from the plain in the south-east to the Hill
 * Country in the north-west, and every street of the net that the trucks drive on. The light is the sun's for the minute
 * of the day, and after dark the ground glows where the streets are dense. Round a plant `fleet-round.ts` takes over, at
 * true height, with a second photograph and the neighbours' buildings in the same light.
 *
 * A hundred metres to a unit, north to −z.
 */
import * as THREE from "three";
import { cells, type Town } from "../../records";
import type { Net } from "./fleet-net";
import { NOISE, TONE, WALL } from "./fleet-walls";
import { clamp, INK, mix } from "./stage";

/** Units to a metre, and to a metre of height: the hills stand four times as high as they are. */
export const M = 0.01;
const UP = 0.04;
/** Height that is drawn at 0. */
const FOOT = 100;

export interface Land {
  group: THREE.Group;
  X(x: number): number;
  Z(y: number): number;
  /** Height of the ground at a place in map units. */
  at(X: number, Z: number): number;
  /** Puts the sun where it stands, in degrees above the horizon and clockwise from north. */
  light(elevation: number, azimuth: number): void;
  /** Roads keep their width on the screen as the camera comes and goes, up to a point. */
  from(distance: number): void;
  /** Lays the photograph of a plant's surroundings round a place, and how far it has come in. The ground there is then drawn by whoever has asked. */
  near(picture: THREE.Texture, x: number, z: number, under: THREE.Texture): void;
  fade(shown: number): void;
  readonly shown: number;
  /** Lays a picture finer than the whole map's round a place, `half` units to each side, and how plainly it shows. */
  middle(picture: THREE.Texture, x: number, z: number, half: number): void;
  spread(shown: number): void;
  /** What such surroundings are drawn with: ground, roofs and walls under this sky. Geometry takes an `aWall`, as `fleet-walls.ts` makes it. */
  readonly round: THREE.ShaderMaterial;
  /** The light, for whoever draws ground of their own: `uSun`, `uBeam`, `uSky`, `uNight` and `uDim`. */
  readonly sky: Record<"uSun" | "uBeam" | "uSky" | "uNight" | "uDim", THREE.IUniform>;
  /** From 0 by day to 1 at night. */
  readonly night: number;
  /** Of the sun as it stands, for the lamps of the scene. */
  readonly sunward: THREE.Vector3;
  readonly beam: THREE.Color;
  /** How much stronger the sun shines on what faces it than on level ground, over what that comes to in mid-morning. */
  readonly raise: number;
  /** The light of the sky, over what it is in mid-morning. */
  readonly air: number;
}
/** The sine of the height of the sun in mid-morning, 38 degrees, for which the lamps of the scene are set. */
const MORNING = 0.62;
const bump = (from: number, to: number, v: number) => {
  const t = clamp((v - from) / (to - from));
  return t * t * (3 - 2 * t);
};

/**
 * Daylight under a clear sky, in thousands of lux on level ground: from the sun, and from the sky. These are the formulas
 * of the Illuminating Engineering Society of North America (RP-21), with the air that the light crosses after Kasten and
 * Young (1989). Before sunrise the sky loses a decade with every two and a half degrees, as it does in twilight.
 */
export function daylight(elevation: number): [sun: number, sky: number] {
  const up = Math.sin((Math.max(0, elevation) * Math.PI) / 180);
  const air = 1 / (up + 0.50572 * (Math.max(0, elevation) + 6.07995) ** -1.6364);
  const straight = 127.5 * Math.exp(-0.21 * air) * bump(-0.8, 0.6, elevation);
  // The disc is half a degree wide, so on the horizon it still gives a little.
  return [straight * Math.max(up, 0.004), elevation > 0 ? 0.8 + 15.5 * Math.sqrt(up) : 0.8 * 10 ** (elevation / 2.5)];
}

/** Shared by everything that lies on the ground: it ends in the dark of the page. `close` is the share of the photograph round a plant, `spread` that of the one in between. */
const EDGE = `
uniform vec4 uBox, uNear, uMid;
float spread(vec2 p) { vec2 e = smoothstep(vec2(1.0), vec2(0.7), abs(p - uMid.xy) / uMid.z); return e.x * e.y * uMid.w; }
float close(vec2 p) { vec2 e = smoothstep(vec2(1.0), vec2(0.72), abs(p - uNear.xy) / uNear.z); return e.x * e.y * uNear.w; }
float inside(vec2 p) { vec2 uv = (p - uBox.xy) / uBox.zw; vec2 e = smoothstep(vec2(0.0), vec2(0.14), uv) * smoothstep(vec2(0.0), vec2(0.14), 1.0 - uv); return e.x * e.y; }`;

export function* makeLand(town: Town, net: Net, picture: THREE.Texture, light: boolean): Generator<void, Land> {
  const { cols, rows } = town.high;
  const X = (x: number) => x * M;
  const Z = (y: number) => -y * M;
  const [west, north, wide, tall] = [X(town.x), Z(town.y + town.tall), town.wide * M, town.tall * M];

  /* ---------- Heights and slopes ---------- */
  const raw = Float32Array.from(cells(town.high), (v) => v * 2);
  yield;
  // The record's steps of two metres would show as terraces, so each cell takes the mean of its neighbours.
  const high = raw.slice();
  for (let r = 1; r < rows - 1; r++) {
    for (let i = r * cols + 1; i < (r + 1) * cols - 1; i++) {
      let sum = 0;
      for (const j of [i - cols - 1, i - cols, i - cols + 1, i - 1, i, i + 1, i + cols - 1, i + cols, i + cols + 1]) sum += raw[j]!;
      high[i] = sum / 9;
    }
    if (r % 80 === 0) yield;
  }
  const lift = (h: number) => (h - FOOT) * UP;
  const read = (u: number, v: number) => {
    const [a, b] = [clamp(u * cols - 0.5, 0, cols - 1.001), clamp(v * rows - 0.5, 0, rows - 1.001)];
    const [i, j] = [Math.floor(a), Math.floor(b)];
    const [f, g] = [a - i, b - j];
    const k = j * cols + i;
    return (high[k]! * (1 - f) + high[k + 1]! * f) * (1 - g) + (high[k + cols]! * (1 - f) + high[k + cols + 1]! * f) * g;
  };
  const at = (px: number, pz: number) => lift(read((px - west) / wide, (pz - north) / tall));
  const half = THREE.DataUtils.toHalfFloat;
  const slopes = new Uint16Array(cols * rows * 4);
  const [dx, dz] = [(wide / cols) * 2, (tall / rows) * 2];
  for (let r = 0; r < rows; r++) {
    for (let q = 0; q < cols; q++) {
      const i = r * cols + q;
      slopes[i * 4] = half(((high[i + (q < cols - 1 ? 1 : 0)]! - high[i - (q ? 1 : 0)]!) * UP) / dx);
      slopes[i * 4 + 1] = half(((high[i + (r < rows - 1 ? cols : 0)]! - high[i - (r ? cols : 0)]!) * UP) / dz);
      slopes[i * 4 + 2] = half(high[i]! / 1000);
    }
    if (r % 60 === 0) yield;
  }
  const smoothly = (t: THREE.DataTexture) => {
    t.magFilter = t.minFilter = THREE.LinearFilter;
    t.needsUpdate = true;
    return t;
  };
  const relief = smoothly(new THREE.DataTexture(slopes, cols, rows, THREE.RGBAFormat, THREE.HalfFloatType));

  /* ---------- How dense the streets are, for the glow after dark ---------- */
  const [wc, wr] = [264, 277];
  let dense = new Float32Array(wc * wr);
  for (let i = 0; i < net.from.length; i++) {
    const [a, b] = [net.from[i]!, net.to[i]!];
    const q = Math.floor((((net.x[a]! + net.x[b]!) / 2 - town.x) / town.wide) * wc);
    const r = Math.floor((1 - ((net.y[a]! + net.y[b]!) / 2 - town.y) / town.tall) * wr);
    if (q >= 0 && r >= 0 && q < wc && r < wr) dense[r * wc + q]! += net.long[i]!;
  }
  for (const step of [1, wc, 1, wc]) {
    const was = dense;
    dense = was.map((v, i) => (v * 2 + (was[i - step] ?? 0) + (was[i + step] ?? 0)) / 4);
  }
  // Two and a half kilometres of street to a cell of 300 m by 300 m is as dense as the city gets.
  const lamps = smoothly(new THREE.DataTexture(Uint8Array.from(dense, (v) => clamp(v / 2500) * 255), wc, wr, THREE.RedFormat));
  yield;

  /* ---------- The ground ---------- */
  const shared = {
    uBox: { value: new THREE.Vector4(west, north, wide, tall) },
    uSun: { value: new THREE.Vector3(0, 1, 0) },
    uBeam: { value: new THREE.Color() },
    uSky: { value: new THREE.Color() },
    uNight: { value: 0 },
    uInk: { value: new THREE.Color(INK) },
    uShown: { value: new THREE.Color().setHex(INK, THREE.LinearSRGBColorSpace) },
    /** The middle and half the size of the fine photograph, and how far it has faded in. */
    uNear: { value: new THREE.Vector4(0, 0, town.near * M, 0) },
    uMid: { value: new THREE.Vector4(0, 0, 1, 0) },
    /** How much of the daylight the map keeps: from far off it is dim, so that the trucks' light shows. */
    uDim: { value: 1 },
    /** Half the width of a freeway, a main road and a ramp, and how plainly the small streets show. */
    uWide: { value: new THREE.Vector3() },
    uFine: { value: 1 },
  };
  const pictures = { uRelief: { value: relief }, uLamps: { value: lamps }, uPhoto: { value: picture }, uMiddle: { value: picture }, uClose: { value: picture }, uUnder: { value: picture } };
  const lights = () => THREE.UniformsUtils.clone(THREE.UniformsLib.lights);
  const VERTEX = `
#include <common>
#include <shadowmap_pars_vertex>
uniform vec4 uBox; varying vec2 vUv; varying vec3 vAt; varying vec3 vFace; varying vec4 vWall;
#ifdef ROUND
attribute vec4 aWall; attribute float aFar;
#endif
void main() {
  vec3 p = position; vFace = vec3(0.0, 1.0, 0.0); vWall = vec4(0.0);
  #ifdef ROUND
  p.y = mix(aFar, p.y, uNear.w); vFace = normal; vWall = aWall;
  #endif
  vec4 worldPosition = modelMatrix * vec4(p, 1.0);
  vAt = worldPosition.xyz; vUv = (vAt.xz - uBox.xy) / uBox.zw;
  vec4 mvPosition = viewMatrix * worldPosition;
  vec3 transformedNormal = normalMatrix * vFace;
  #include <shadowmap_vertex>
  gl_Position = projectionMatrix * mvPosition;
}`.replace("uniform vec4 uBox;", "uniform vec4 uBox, uNear;");
  const FRAGMENT = `
#include <common>
#include <packing>
#include <lights_pars_begin>
#include <shadowmap_pars_fragment>
#include <shadowmask_pars_fragment>
${EDGE}
uniform sampler2D uRelief, uLamps, uPhoto, uMiddle, uClose, uUnder; uniform vec3 uSun, uBeam, uSky, uInk, uShown; uniform float uNight, uDim;
varying vec2 vUv; varying vec3 vAt; varying vec3 vFace; varying vec4 vWall;
${NOISE}
${TONE}
#ifdef ROUND
${WALL}
float grey(vec3 c) { return dot(c, vec3(0.3, 0.6, 0.1)); }
float tufts(vec2 m) { return 0.55 * noise(m * 1.7) + 0.45 * noise(mat2(0.8, 0.6, -0.6, 0.8) * m * 2.9); }
/** How much of what is wide metres across can be seen where a dot of the screen covers dot_ of them. */
float seen(float wide, float dot_) { return smoothstep(0.95 * wide, 0.3 * wide, dot_); }
/**
 * The photograph nearer than its own dots, m in metres. An edge in it is a slope some three dots wide. Each side of
 * that is fetched from further out, which leaves the edge as sharp as it is in the field. What grows or lies there is
 * read from the colour: turf stands in tufts that the sun lights from one side, soil has dry grass on it, and what is
 * grey has been paved.
 */
vec3 upClose(vec2 at, vec2 m, float dot_) {
  vec2 e = vec2(1.0) / vec2(textureSize(uClose, 0));
  vec3 c = textureLod(uClose, at, 0.0).rgb;
  float o = grey(c);
  float l = grey(textureLod(uClose, at - vec2(e.x, 0.0), 0.0).rgb), r = grey(textureLod(uClose, at + vec2(e.x, 0.0), 0.0).rgb);
  float d = grey(textureLod(uClose, at - vec2(0.0, e.y), 0.0).rgb), u = grey(textureLod(uClose, at + vec2(0.0, e.y), 0.0).rgb);
  vec2 slope = vec2(r - l, u - d) * 0.5;
  float steep = length(slope);
  float bent = l + r + u + d - 4.0 * o;
  // All the way where the edge runs on to both sides, as a road's or a roof's does, and hardly at all round a bush or a stone.
  vec3 soft = textureLod(uClose, at, 2.0).rgb;
  float hard = 1.0 - smoothstep(0.10, 0.36, (soft.r - soft.b) / max(grey(soft), 0.02));
  vec2 over = slope / (steep + 1e-4), by = vec2(-over.y, over.x) * 2.5;
  float line = 0.0;
  if (steep > 0.012 && hard > 0.0) {
    float one = grey(textureLod(uClose, at + (by + over) * e, 0.0).rgb) - grey(textureLod(uClose, at + (by - over) * e, 0.0).rgb);
    float two = grey(textureLod(uClose, at + (over - by) * e, 0.0).rgb) - grey(textureLod(uClose, at - (by + over) * e, 0.0).rgb);
    line = smoothstep(0.3, 0.65, min(one, two) / (2.0 * steep));
  }
  float out_ = clamp(-bent / (steep + 0.012) * 0.9, -1.0, 1.0) * smoothstep(0.012, 0.05, steep) * (0.1 + 0.9 * hard * line);
  c = textureLod(uClose, at + over * out_ * e, 0.0).rgb;
  // What is dark on open ground is a bush and its shade, and those stand there by themselves.
  c = mix(max(c + (c - soft) * 0.35, 0.0), soft, 0.5 * (1.0 - hard) * smoothstep(0.95, 0.6, grey(c) / max(grey(soft), 0.02)));
  float bright = max(grey(c), 0.02);
  float turf = smoothstep(0.0, 0.10, (c.g * 1.045 - c.r) / bright);
  float soil = smoothstep(0.10, 0.26, (c.r - c.b) / bright) * (1.0 - turf);
  float paved = (1.0 - turf) * (1.0 - soil);
  // Lit from the sun's side and dark on the other, by how the ground rises towards it.
  vec2 way = normalize(uSun.xz + 1e-4);
  float clump = noise(mat2(0.9, -0.436, 0.436, 0.9) * m * 0.95) - 0.5, far = seen(1.5, dot_);
  float big = noise(m * 0.42), tuft = tufts(m), blade = noise(mat2(0.6, 0.8, -0.8, 0.6) * m * 5.3);
  float lit = tuft - tufts(m + way * 0.28);
  float grass = 0.34 * (big - 0.5) * seen(2.4, dot_) + 0.5 * clump * far + 0.9 * (tuft - 0.5) * seen(0.6, dot_) + 0.35 * (blade - 0.5) * seen(0.26, dot_) - 0.8 * lit * seen(0.6, dot_);
  float dry = smoothstep(0.56, 0.74, tuft * 0.75 + big * 0.25);
  float ground = 0.26 * (big - 0.5) * seen(2.4, dot_) + 0.34 * clump * far + 0.5 * (tuft - 0.5) * seen(0.6, dot_) + 0.24 * (blade - 0.5) * seen(0.26, dot_) - 0.5 * lit * seen(0.6, dot_) - 0.16 * dry * seen(0.6, dot_);
  float tar = 0.10 * (big - 0.5) * seen(2.4, dot_) + 0.07 * clump * far + 0.16 * (noise(m * 7.0) - 0.5) * seen(0.14, dot_) + 0.06 * (tuft - 0.5) * seen(0.6, dot_);
  c *= max(1.0 + grass * (0.35 + 0.65 * turf) * turf + ground * soil + tar * paved, 0.2);
  c = mix(c, c * vec3(1.10, 1.02, 0.80), 0.5 * dry * soil * seen(0.6, dot_));
  // The camera gave what is grey a tinge of violet.
  return mix(c, vec3(grey(c)) * vec3(1.055, 0.985, 0.955), 0.7 * paved);
}
/** A roof from as near: sheets three metres wide side by side along it, no two quite alike, with a lap between them, and dust where water has stood. */
vec3 roofing(vec2 at, vec2 m, float dot_, float turn) {
  vec3 c = textureLod(uClose, at, 1.3).rgb;
  c = mix(c, vec3(grey(c)) * vec3(1.02, 1.0, 0.97), 0.6);
  float over = dot(m, vec2(sin(turn), cos(turn))) / 3.0;
  float lap = (0.5 - abs(fract(over) - 0.5)) * 3.0;
  float sheet = hash(vec2(floor(over), floor(turn * 40.0))) - 0.5;
  return c * (1.0 + 0.07 * sheet * seen(3.0, dot_) + 0.12 * (noise(m * 0.31) - 0.5) * seen(3.2, dot_) + 0.07 * (noise(m * 1.9) - 0.5) * seen(0.5, dot_) - 0.20 * smoothstep(0.05 + dot_, 0.02, lap) * seen(0.7, dot_));
}
/** A raised road without the cars that the photograph has on it: of five places nine metres apart the middle value, which is the road wherever three of them are. */
vec3 driven(vec2 at, vec2 m, float dot_) {
  float e = 0.045 / uNear.z;
  vec3 a = textureLod(uClose, at + vec2(e, 0.0), 1.0).rgb, b = textureLod(uClose, at - vec2(e, 0.0), 1.0).rgb;
  vec3 c = textureLod(uClose, at + vec2(0.0, e), 1.0).rgb, d = textureLod(uClose, at - vec2(0.0, e), 1.0).rgb;
  vec3 low = max(min(a, b), min(c, d)), high = min(max(a, b), max(c, d)), o = textureLod(uClose, at, 1.0).rgb;
  c = max(min(low, high), min(max(low, high), o));
  c = mix(c, vec3(grey(c)) * vec3(1.03, 0.985, 0.985), 0.85);
  return c * (1.0 + 0.10 * (noise(m * 0.42) - 0.5) * seen(2.4, dot_) + 0.16 * (noise(m * 7.0) - 0.5) * seen(0.14, dot_));
}
/** The ground below a raised road, which no photograph shows: trodden gravel. */
vec3 below(vec2 m, float dot_) {
  float big = noise(m * 0.11) * 0.6 + noise(m * 0.37) * 0.4, stones = noise(m * 2.3) * 0.6 + noise(m * 5.1) * 0.4;
  return mix(vec3(0.43, 0.385, 0.35), vec3(0.58, 0.535, 0.495), big) * (1.0 + 0.3 * (stones - 0.5) * seen(0.5, dot_));
}
#endif
void main() {
  float shade = getShadowMask(), under = 0.0, lamp = 0.0;
  #ifdef ROUND
  vec3 face = normalize(vFace);
  bool lane = vWall.w > 2.999 && vWall.w < 3.5;
  if (vWall.w != 0.0 && !lane) {
    vec3 glow; vec3 stone = wall(vWall, glow);
    // What a wall gets is measured against the ground beside it, like everything here.
    float own = max(dot(face, uSun), 0.0) / max(uSun.y, 0.18);
    vec3 c = stone * (uBeam * min(own, 1.7) * shade * 0.62 + shaded(0.0, 1.0)) * uDim * 1.7;
    c += stone * vec3(1.0, 0.5, 0.17) * 0.06 * uNight + glow * uNight * 1.1;
    gl_FragColor = vec4(c, 1.0);
    #include <tonemapping_fragment>
    #include <colorspace_fragment>
    return;
  }
  #else
  // Here the surroundings of the plant are drawn instead.
  if (uNear.w > 0.0 && max(abs(vAt.x - uNear.x), abs(vAt.z - uNear.y)) < 0.992 * uNear.z) discard;
  #endif
  vec4 slope = texture2D(uRelief, vUv);
  vec3 n = normalize(vec3(-slope.x * 1.7, 1.0, -slope.y * 1.7));
  float fine = close(vAt.xz);
  #ifdef ROUND
  n = normalize(mix(n, face, fine));
  #endif
  vec3 tint = texture2D(uPhoto, vUv).rgb;
  float mid = spread(vAt.xz);
  if (mid > 0.0) tint = mix(tint, texture2D(uMiddle, (vAt.xz - uMid.xy) / uMid.z * 0.5 + 0.5).rgb, mid);
  // Closer than the photograph is sharp, scrub and grass carry it on: clumps of ten metres, of three, and of one.
  float px = fwidth(vAt.x) + fwidth(vAt.z);
  float scrub = smoothstep(0.52, 0.72, noise(vAt.xz * 7.0) * 0.45 + noise(vAt.xz * 23.0) * 0.55);
  float grain = noise(vAt.xz * 61.0) * 0.5 + noise(vAt.xz * 173.0) * 0.5;
  vec3 near = tint * (0.74 + 0.52 * grain) * mix(vec3(1.0), vec3(0.50, 0.56, 0.42), scrub * 0.85);
  tint = mix(tint, near, smoothstep(mix(0.09, 0.022, mid), mix(0.014, 0.004, mid), px) * (1.0 - fine));
  tint = deepen(tint, 0.0);
  if (fine > 0.0) {
    vec2 at = (vAt.xz - uNear.xy) / uNear.z * 0.5 + 0.5;
    #ifdef ROUND
    // A roof has its colour from further in, as fleet-walls.ts says.
    bool roof = vWall.w == 0.0 && vWall.z > 0.5;
    if (roof) at += vWall.xy * 0.01 / uNear.z * 0.5;
    #endif
    vec3 c = texture2D(uClose, at).rgb;
    // The photograph has 78 cm to a dot. Nearer than that its edges are drawn harder, and turf, soil and tar carry it on.
    float nearer = smoothstep(0.014, 0.004, px);
    #ifdef ROUND
    if (lane) c = driven(at, vAt.xz * 100.0, px * 100.0);
    else if (nearer > 0.0) c = mix(c, roof ? roofing(at, vAt.xz * 100.0, px * 100.0, (vWall.z - 1.0) * PI) : upClose(at, vAt.xz * 100.0, px * 100.0), nearer);
    vec2 road = texture2D(uUnder, at).rg;
    lamp = road.g * 1.34 * fine;
    if (!lane && !roof) under = road.r * fine;
    if (under > 0.0) c = mix(c, below(vAt.xz * 100.0, px * 100.0), under);
    #endif
    tint = mix(tint, deepen(c, 1.0), fine);
  }
  // The sun counts by the slope it falls on. Flat ground gets what its height in the sky gives.
  float sun = min(max(dot(n, uSun), 0.0) / max(uSun.y, 0.09), 2.6);
  vec3 open = shaded(n.y, fine);
  // Below a road there is less sky, and light from the sunny ground at its sides, which is not blue.
  if (under > 0.0) open = mix(open, 0.45 * open + 0.19 * uBeam, under);
  vec3 lit = tint * (uBeam * sun * shade + open) * uDim;
  float town = smoothstep(0.05, 0.75, texture2D(uLamps, vUv).r);
  lit += vec3(1.0, 0.50, 0.17) * (0.3 + tint) * (0.10 * town + 0.17 * town * town) * uNight * mix(1.0, 0.35, fine);
  #ifdef ROUND
  // The raised road has lamps of its own. What falls over its edge has further to go, and below it there is none.
  lit += vec3(1.0, 0.60, 0.27) * (0.2 + tint) * (lane ? 0.05 * fine + 0.55 * lamp : 0.13 * lamp * (1.0 - under)) * uNight;
  #endif
  float edge = inside(vAt.xz);
  gl_FragColor = vec4(mix(uInk, lit, edge), 1.0);
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
  gl_FragColor.rgb = mix(uShown, gl_FragColor.rgb, smoothstep(0.0, 0.08, edge));
}`;
  const paint = (name: string, defines = {}) =>
    new THREE.ShaderMaterial({ name, defines, lights: true, uniforms: { ...lights(), ...shared, ...pictures }, vertexShader: VERTEX, fragmentShader: FRAGMENT });
  const material = paint("town ground");
  const round = paint("town round", { ROUND: "" });
  const every = light ? 4 : 2;
  const [nx, nz] = [Math.floor((cols - 1) / every) + 1, Math.floor((rows - 1) / every) + 1];
  const pos = new Float32Array(nx * nz * 3);
  const uv = new Float32Array(nx * nz * 2);
  for (let r = 0; r < nz; r++) {
    for (let q = 0; q < nx; q++) {
      const [u, v] = [q / (nx - 1), r / (nz - 1)];
      pos.set([west + u * wide, lift(read(u, v)), north + v * tall], (r * nx + q) * 3);
      uv.set([u, v], (r * nx + q) * 2);
    }
    if (r % 40 === 0) yield;
  }
  /** Height of the mesh itself, which what lies on it has to follow. */
  const flatAt = (px: number, pz: number) => {
    const [a, b] = [clamp(((px - west) / wide) * (nx - 1), 0, nx - 1.001), clamp(((pz - north) / tall) * (nz - 1), 0, nz - 1.001)];
    const [i, j] = [Math.floor(a), Math.floor(b)];
    const [f, h] = [a - i, b - j];
    const y = (q: number, r: number) => pos[(r * nx + q) * 3 + 1]!;
    // Each cell is two triangles, split from its south-west to its north-east corner.
    const [ne, sw] = [y(i + 1, j), y(i, j + 1)];
    return f + h < 1 ? y(i, j) * (1 - f - h) + ne * f + sw * h : y(i + 1, j + 1) * (f + h - 1) + ne * (1 - h) + sw * (1 - f);
  };
  const idx = new Uint32Array((nx - 1) * (nz - 1) * 6);
  for (let r = 0, i = 0; r < nz - 1; r++) for (let q = 0; q < nx - 1; q++, i += 6) idx.set([r * nx + q, (r + 1) * nx + q, r * nx + q + 1, r * nx + q + 1, (r + 1) * nx + q, (r + 1) * nx + q + 1], i);
  const body = new THREE.BufferGeometry();
  body.setAttribute("position", new THREE.BufferAttribute(pos, 3));
  body.setAttribute("uv", new THREE.BufferAttribute(uv, 2));
  body.setIndex(new THREE.BufferAttribute(idx, 1));
  yield;

  /* ---------- Streets ---------- */
  /** The bends of a street in map units, with more of them where a long stretch has to follow the ground. */
  const line: number[] = [];
  const bendsOf = (i: number, longest: number) => {
    line.length = 0;
    let [px, pz] = [X(net.x[net.from[i]!]!), Z(net.y[net.from[i]!]!)];
    line.push(px, pz);
    const to = (qx: number, qz: number) => {
      const n = Math.ceil(Math.hypot(qx - px, qz - pz) / longest);
      for (let j = 1; j <= n; j++) line.push(px + ((qx - px) * j) / n, pz + ((qz - pz) * j) / n);
      [px, pz] = [qx, qz];
    };
    for (let b = net.bend[i]!; b < net.bend[i + 1]!; b += 2) to(X(net.bends[b]!), Z(net.bends[b + 1]!));
    to(X(net.x[net.to[i]!]!), Z(net.y[net.to[i]!]!));
    return line;
  };
  const [small, pairs]: [number[], number[]] = [[], []];
  const [strip, side, kind, faces]: [number[], number[], number[], number[]] = [[], [], [], []];
  for (let i = 0; i < net.from.length; i++) {
    const what = net.kind[i]!;
    const own = bendsOf(i, light ? 6 : 3);
    const n = own.length / 2;
    if (what > 2) {
      const first = small.length / 3;
      for (let j = 0; j < n; j++) small.push(own[j * 2]!, flatAt(own[j * 2]!, own[j * 2 + 1]!) + 0.012, own[j * 2 + 1]!);
      for (let j = 1; j < n; j++) pairs.push(first + j - 1, first + j);
    } else {
      const first = strip.length / 3;
      for (let j = 0; j < n; j++) {
        const [a, b] = [Math.max(0, j - 1) * 2, Math.min(n - 1, j + 1) * 2];
        const [ex, ez] = [own[b]! - own[a]!, own[b + 1]! - own[a + 1]!];
        const d = Math.hypot(ex, ez) || 1;
        const y = flatAt(own[j * 2]!, own[j * 2 + 1]!) + 0.02;
        for (const s of [-1, 1]) {
          strip.push(own[j * 2]!, y, own[j * 2 + 1]!);
          side.push((-ez / d) * s, (ex / d) * s);
          kind.push(what * 2 + (s > 0 ? 1 : 0));
        }
        if (j) faces.push(first + j * 2 - 2, first + j * 2 - 1, first + j * 2, first + j * 2, first + j * 2 - 1, first + j * 2 + 1);
      }
    }
    if (i % 5000 === 4999) yield;
  }
  // They let the ground through, and yet count as solid, so that they are drawn before what stands on them.
  const sheer = { transparent: false, depthWrite: false, blending: THREE.CustomBlending, blendSrc: THREE.SrcAlphaFactor, blendDst: THREE.OneMinusSrcAlphaFactor } as const;
  // Drawn a hair nearer than they are, so that the ground never cuts through them.
  const NEARER = "gl_Position.z -= 0.0005 * gl_Position.w;";
  const streets = new THREE.LineSegments(
    new THREE.BufferGeometry(),
    new THREE.ShaderMaterial({
      name: "town streets",
      ...sheer,
      uniforms: shared,
      vertexShader: `varying vec2 vAt; void main() { vAt = position.xz; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); ${NEARER} }`,
      fragmentShader: `${EDGE}
uniform vec3 uBeam, uSky; uniform float uNight, uFine, uDim; varying vec2 vAt;
void main() {
  vec3 c = vec3(0.42, 0.39, 0.34) * (uBeam + uSky) * uDim + vec3(1.0, 0.52, 0.20) * 0.62 * uNight;
  gl_FragColor = vec4(c, max(uFine, 0.2 * uNight) * inside(vAt) * (1.0 - close(vAt)));
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}`,
    }),
  );
  streets.geometry.setAttribute("position", new THREE.Float32BufferAttribute(small, 3));
  streets.geometry.setIndex(new THREE.Uint32BufferAttribute(pairs, 1));
  yield;
  const roads = new THREE.Mesh(
    new THREE.BufferGeometry(),
    new THREE.ShaderMaterial({
      name: "town roads",
      ...sheer,
      side: THREE.DoubleSide,
      uniforms: shared,
      vertexShader: `
attribute vec2 aSide; attribute float aKind; uniform vec3 uWide; varying vec2 vAt; varying float vAcross, vKind;
void main() {
  vKind = floor(aKind / 2.0); vAcross = mod(aKind, 2.0) * 2.0 - 1.0;
  float w = vKind < 0.5 ? uWide.x : vKind < 1.5 ? uWide.y : uWide.z;
  vec3 p = position + vec3(aSide.x, 0.0, aSide.y) * w;
  vAt = p.xz; gl_Position = projectionMatrix * modelViewMatrix * vec4(p, 1.0); ${NEARER.replace("0.0005", "0.0007")}
}`,
      fragmentShader: `${EDGE}
uniform vec3 uBeam, uSky; uniform float uNight, uDim; varying vec2 vAt; varying float vAcross, vKind;
void main() {
  float x = abs(vAcross), w = fwidth(vAcross);
  float big = vKind < 0.5 ? 1.0 : 0.0;
  // Pale concrete, a darker shoulder, and on a freeway the divide down its middle.
  float shoulder = smoothstep(0.80 - w, 0.80 + w, x);
  float divide = big * (1.0 - smoothstep(0.05, 0.05 + w * 1.5, x)) * smoothstep(0.5, 0.12, w);
  vec3 c = mix(vec3(0.50, 0.47, 0.42), vec3(0.19, 0.18, 0.165), max(shoulder, divide * 0.8)) * mix(0.74, 1.0, big);
  // After dark it lies under its lamps, and what is brighter on it are the cars.
  c = c * (uBeam + uSky) * 0.86 * uDim + mix(vec3(1.0, 0.50, 0.18), vec3(1.0, 0.58, 0.25), big) * (0.62 + 0.16 * big) * uNight * (1.0 - 0.6 * x * x);
  float a = (1.0 - smoothstep(1.0 - 1.4 * w, 1.0, x)) * mix(0.72, 0.95, big);
  // The fine photograph has the roads themselves in it.
  gl_FragColor = vec4(c, a * inside(vAt) * (1.0 - close(vAt)));
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}`,
    }),
  );
  roads.geometry.setAttribute("position", new THREE.Float32BufferAttribute(strip, 3));
  roads.geometry.setAttribute("aSide", new THREE.Float32BufferAttribute(side, 2));
  roads.geometry.setAttribute("aKind", new THREE.Float32BufferAttribute(kind, 1));
  roads.geometry.setIndex(new THREE.Uint32BufferAttribute(faces, 1));
  const mesh = new THREE.Mesh(body, material);
  mesh.receiveShadow = true;
  const group = new THREE.Group().add(mesh, streets, roads);
  [mesh, streets, roads].forEach((o, i) => {
    o.frustumCulled = false;
    o.renderOrder = i;
  });

  const [dawn, low, noon] = ["#ff8a4a", "#ffc184", "#fff1dd"].map((c) => new THREE.Color(c)) as [THREE.Color, THREE.Color, THREE.Color];
  const [dark, day] = [new THREE.Color("#5f74ae"), new THREE.Color("#a9c3e6")];
  const sunward = shared.uSun.value;
  const beam = shared.uBeam.value;
  /** The eye opens as the light goes, though not all the way: a street at sunrise looks half as bright as at noon. */
  const seen = (elevation: number): [sun: number, sky: number] => {
    const [direct, sky] = daylight(elevation);
    const bright = 0.5 * bump(-8, 3, elevation) + 0.5 * bump(-2, 22, elevation);
    return [(bright * direct) / (direct + sky), (bright * sky) / (direct + sky)];
  };
  const [, usual] = seen(38);
  let air = 1;
  return {
    group,
    round,
    sky: shared,
    X,
    Z,
    at: flatAt,
    sunward,
    beam,
    get raise() {
      return MORNING / Math.max(sunward.y, 0.045);
    },
    get air() {
      return air;
    },
    get night() {
      return shared.uNight.value;
    },
    light(elevation, azimuth) {
      const [e, a] = [(Math.max(elevation, 2) * Math.PI) / 180, (azimuth * Math.PI) / 180];
      sunward.set(Math.sin(a) * Math.cos(e), Math.sin(e), -Math.cos(a) * Math.cos(e));
      const [direct, sky] = seen(elevation);
      air = sky / usual;
      // It comes up out of the haze red, and by mid-morning it is white.
      beam.copy(dawn).lerp(low, bump(0, 9, elevation)).lerp(noon, bump(8, 30, elevation)).multiplyScalar(3.7 * direct);
      // By night there is the glow of the city, which no formula for daylight has.
      shared.uSky.value.copy(dark).lerp(day, bump(-6, 7, elevation)).multiplyScalar(Math.max(0.2, 0.95 * air));
      shared.uNight.value = 1 - bump(-6, 1.5, elevation);
    },
    from(distance) {
      const k = (distance / 640) ** 0.72;
      shared.uWide.value.set(Math.max(0.24, 1.25 * k), Math.max(0.1, 0.62 * k), Math.max(0.055, 0.4 * k));
      shared.uFine.value = mix(0.55, 0.03, bump(12, 320, distance));
      shared.uDim.value = mix(0.265, 0.21, bump(8, 260, distance));
    },
    near(close, x, z, under) {
      shared.uNear.value.x = x;
      shared.uNear.value.y = z;
      pictures.uClose.value = close;
      pictures.uUnder.value = under;
    },
    fade: (shown) => void (shared.uNear.value.w = shown),
    middle(picture, x, z, half) {
      pictures.uMiddle.value = picture;
      shared.uMid.value.set(x, z, half, 0);
    },
    spread: (shown) => void (shared.uMid.value.w = shown),
    get shown() {
      return shared.uNear.value.w;
    },
  };
}
