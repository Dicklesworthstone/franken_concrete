/**
 * The ground of Pittsburgh from the public record: its relief out to the horizon, the three rivers between their banks,
 * and a painted plan of streets, yards and woods. Everything is in the map's meters: x east, y up from the map's floor,
 * z south.
 */
import * as THREE from "three";
import { POOL } from "../../models/bridge";
import { noiseTexture } from "../../models/kit";
import { rng } from "../../models/maths";
import { still } from "../../models/still";
import { between, bytes, type City, points } from "../../records";
import { MIRRORED, rivers } from "./city-water";
import { clamp, mix, smooth } from "./stage";
import { paper } from "../../models/paper";

export type XY = readonly [x: number, y: number];
export interface Way {
  line: XY[];
  /** Curb to curb, m. */
  wide: number;
  lanes: number;
  /** Vehicles a day, or 0 where nobody counts them. */
  cars: number;
}
/** Rows of the record's smaller buildings. */
export interface House {
  x: number;
  y: number;
  w: number;
  d: number;
  turn: number;
  high: number;
}
export interface Survey {
  city: City;
  /** Height of the dry ground, m, and of the bank where there is water. */
  land(x: number, y: number): number;
  /** The same with the bed of the rivers in it: what a pier stands on. */
  bed(x: number, y: number): number;
  wet(x: number, y: number): boolean;
  /** Share of the ground under trees. */
  cover(x: number, y: number): number;
  ways: Way[];
  houses: House[];
  masks: { near: Mask; far: Mask };
}
type Box = { x: number; y: number; wide: number; tall: number };
interface Mask {
  box: Box;
  texture: THREE.Texture;
  at(x: number, y: number): boolean;
}

/** The banks stand at least this far out of the water. */
const BANK = POOL + 0.9;

export function away(p: XY, a: XY, b: XY) {
  const [dx, dy] = [b[0] - a[0], b[1] - a[1]];
  const t = clamp(((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy || 1));
  return Math.hypot(a[0] + dx * t - p[0], a[1] + dy * t - p[1]);
}
/** Points no more than `step` apart, so that a line follows the ground. */
export function fine(v: readonly XY[], step: number): XY[] {
  const out: XY[] = [v[0]!];
  for (let i = 1; i < v.length; i++) {
    const [a, b] = [v[i - 1]!, v[i]!];
    const n = Math.max(1, Math.ceil(Math.hypot(b[0] - a[0], b[1] - a[1]) / step));
    for (let k = 1; k <= n; k++) out.push([mix(a[0], b[0], k / n), mix(a[1], b[1], k / n)]);
  }
  return out;
}

/** `read` keeps it off the graphics card, for one whose dots are looked up. */
const sheet = (wide: number, tall: number, read = false) => {
  const canvas = paper(1, 1);
  [canvas.width, canvas.height] = [wide, tall];
  return canvas.getContext("2d", { willReadFrequently: read })!;
};
/** Sets a brush to work in the map's meters over a box. */
const onto = (g: CanvasRenderingContext2D, b: Box) => {
  const { width, height } = g.canvas;
  g.setTransform(width / b.wide, 0, 0, -height / b.tall, (-b.x * width) / b.wide, height + (b.y * height) / b.tall);
};
const trace = (g: CanvasRenderingContext2D, v: readonly XY[]) => v.forEach(([x, y], i) => (i ? g.lineTo(x, y) : g.moveTo(x, y)));

/** Where there is water, as a picture. */
function mask(rings: XY[][], box: Box, dots: number): Mask {
  const g = sheet(dots, Math.round((dots * box.tall) / box.wide), true);
  const { width, height } = g.canvas;
  g.fillStyle = "#000";
  g.fillRect(0, 0, width, height);
  onto(g, box);
  g.fillStyle = g.strokeStyle = "#fff";
  g.beginPath();
  for (const r of rings) {
    trace(g, r);
    g.closePath();
  }
  g.fill("evenodd");
  // Two reaches of one river share an edge, which would stay as a hair of land across it.
  g.lineWidth = box.wide / dots;
  g.stroke();
  const px = g.getImageData(0, 0, width, height).data;
  const on = new Uint8Array(width * height);
  for (let i = 0; i < on.length; i++) on[i] = px[i * 4]! > 127 ? 1 : 0;
  const texture = new THREE.CanvasTexture(g.canvas);
  texture.generateMipmaps = false;
  texture.minFilter = THREE.LinearFilter;
  return {
    box,
    texture,
    at(x, y) {
      const [c, r] = [Math.floor(((x - box.x) / box.wide) * width), Math.floor((1 - (y - box.y) / box.tall) * height)];
      return c >= 0 && r >= 0 && c < width && r < height && on[r * width + c] === 1;
    },
  };
}

export function* survey(city: City): Generator<void, Survey> {
  const { near, far } = city;
  const rings = city.water.map((w) => points(w));
  yield;
  const inner = mask(rings, near, 2048);
  yield;
  const masks = { near: inner, far: mask(rings, far, 2048) };
  yield;
  const [close, wide] = [between(near), between(far)];
  const [trees, woods] = [between(city.trees), between(city.woods)];
  yield;
  /** 0 at the map's edge and beyond, 1 well inside it. */
  const within = (x: number, y: number) => clamp(Math.min(x, y, city.wide - x, city.tall - y) / 420);
  const blend = (x: number, y: number, a: (u: number, v: number) => number, b: (u: number, v: number) => number) => {
    const k = smooth(within(x, y));
    const inside = k ? a(x / city.wide, y / city.tall) : 0;
    return k === 1 ? inside : mix(b((x - far.x) / far.wide, (y - far.y) / far.tall), inside, k);
  };
  const land = (x: number, y: number) => Math.max(BANK, blend(x, y, (u, v) => close(u, v) * near.step, wide));
  const wet = (x: number, y: number) => (within(x, y) > 0 ? masks.near : masks.far).at(x, y);

  // Streets that the record also draws over the bridges come off the ground there. What passes beneath a bridge stays.
  const decks = new Map<string, [XY, XY][]>();
  const key = (x: number, y: number) => `${Math.floor(x / 60)},${Math.floor(y / 60)}`;
  for (const b of city.bridges) {
    const v = fine(points(b.deck), 30);
    for (let i = 1; i < v.length; i++) {
      const [a, c] = [v[i - 1]!, v[i]!];
      const k = key((a[0] + c[0]) / 2, (a[1] + c[1]) / 2);
      decks.set(k, [...(decks.get(k) ?? []), [a, c]]);
    }
  }
  yield;
  const aloft = (a: XY, b: XY) => {
    const m: XY = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
    const [dx, dy] = [b[0] - a[0], b[1] - a[1]];
    for (let i = -1; i < 2; i++)
      for (let j = -1; j < 2; j++)
        for (const [p, q] of decks.get(key(m[0] + i * 60, m[1] + j * 60)) ?? []) {
          const [ex, ey] = [q[0] - p[0], q[1] - p[1]];
          if (Math.abs(dx * ex + dy * ey) > 0.8 * Math.hypot(dx, dy) * Math.hypot(ex, ey) && away(m, p, q) < 16) return true;
        }
    return wet(...m);
  };
  const ways: Way[] = [];
  let n = 0;
  for (const s of city.streets) {
    let part: XY[] = [];
    const end = () => {
      if (part.length > 1) ways.push({ line: part, wide: 7.4, lanes: 2, cars: 0 });
      part = [];
    };
    const v = fine(points(s), 25);
    for (let i = 1; i < v.length; i++) {
      if (aloft(v[i - 1]!, v[i]!)) end();
      else part.push(...(part.length ? [v[i]!] : [v[i - 1]!, v[i]!]));
    }
    end();
    if (++n % 40 === 0) yield;
  }
  yield;
  for (const r of city.roads) {
    if (++n % 40 === 0) yield;
    // Some cross a river on a bridge that has no rating, and so no entry here.
    const v = fine(points(r, 3), 20);
    for (let i = 0, from = 0; i <= v.length; i++) {
      if (i < v.length && !wet(...v[i]!)) continue;
      if (i - from > 1) ways.push({ line: v.slice(from, i), lanes: r[1]!, wide: Math.max(r[0]! * 0.3048, r[1]! * 3.4), cars: r[2]! });
      from = i + 1;
    }
  }
  // A bridge ends where its record does. The street it lands on is carried on a little, so that the two meet.
  for (const b of city.bridges) {
    const v = points(b.deck);
    for (const [end, before] of [[v[0]!, v[1]!], [v.at(-1)!, v.at(-2)!]] as const) {
      const l = Math.hypot(end[0] - before[0], end[1] - before[1]) || 1;
      const on = (d: number): XY => [end[0] + ((end[0] - before[0]) / l) * d, end[1] + ((end[1] - before[1]) / l) * d];
      ways.push({ line: [on(-6), on(34)], wide: b.cars > 24_000 ? 13 : 9, lanes: 2, cars: 0 });
    }
  }
  yield;

  const raw = bytes(city.houses);
  const count = raw.length / 6;
  const houses: House[] = [];
  const across = Math.ceil(city.wide / city.tile);
  for (const [t, many] of bytes(city.counts).entries()) {
    if (t % 200 === 0) yield;
    for (let k = 0; k < many; k++) {
      const i = houses.length;
      const at = (row: number) => raw[row * count + i]!;
      houses.push({ x: (t % across) * city.tile + at(0) / 2, y: Math.floor(t / across) * city.tile + at(1) / 2, w: at(2) / 4, d: at(3) / 4, turn: (at(4) / 256) * Math.PI, high: at(5) / 8 });
    }
  }
  return { city, land, wet, bed: (x, y) => (wet(x, y) ? POOL - 5 : land(x, y)), cover: (x, y) => blend(x, y, trees, woods) / 100, ways, houses: houses.filter((h) => !wet(h.x, h.y)), masks };
}

// ───────────────────────────── the painted plan ─────────────────────────────

const [GRASS, YARD, PAVED, FLOOR] = ["#6d7443", "#807b62", "#84807a", "#3c4727"].map((c) => new THREE.Color(c).convertLinearToSRGB()) as [THREE.Color, THREE.Color, THREE.Color, THREE.Color];
const ASPHALT = "#565557";
/** The color of the ground between the streets, a dot for each cell of a coarse grid. */
function tones(box: Box, cols: number, color: (x: number, y: number, into: THREE.Color) => void) {
  const g = sheet(cols, Math.round((cols * box.tall) / box.wide));
  const { width, height } = g.canvas;
  const px = g.createImageData(width, height);
  const c = new THREE.Color();
  const r = rng(12);
  for (let j = 0, i = 0; j < height; j++)
    for (let k = 0; k < width; k++, i += 4) {
      color(box.x + ((k + 0.5) / width) * box.wide, box.y + (1 - (j + 0.5) / height) * box.tall, c);
      const v = 236 + r() * 38;
      px.data.set([c.r * v, c.g * v, c.b * v, 255], i);
    }
  g.putImageData(px, 0, 0);
  return g.canvas;
}

function finish(canvas: HTMLCanvasElement) {
  const t = new THREE.CanvasTexture(canvas);
  t.colorSpace = THREE.SRGBColorSpace;
  t.anisotropy = 8;
  return t;
}
/** Streets over the ground, and their markings where a dot is small enough to show them. */
function* plan(g: CanvasRenderingContext2D, s: Survey, under: HTMLCanvasElement, box: Box): Generator<void, void> {
  const whole = s.masks.near.box;
  const dot = box.wide / g.canvas.width;
  g.imageSmoothingQuality = "high";
  g.setTransform(1, 0, 0, 1, 0, 0);
  const [kx, ky] = [under.width / whole.wide, under.height / whole.tall];
  g.fillStyle = "#6f6d5c";
  g.fillRect(0, 0, g.canvas.width, g.canvas.height);
  g.drawImage(under, (box.x - whole.x) * kx, under.height - (box.y + box.tall - whole.y) * ky, box.wide * kx, box.tall * ky, 0, 0, g.canvas.width, g.canvas.height);
  yield;
  onto(g, box);
  g.lineCap = g.lineJoin = "round";
  const seen = s.ways.filter((w) => w.line.some(([x, y]) => x > box.x - 90 && x < box.x + box.wide + 90 && y > box.y - 90 && y < box.y + box.tall + 90));
  const stroke = (some: Way[], color: string, wide: (w: Way) => number) => {
    g.strokeStyle = color;
    const by = new Map<number, Way[]>();
    for (const w of some) by.set(wide(w), [...(by.get(wide(w)) ?? []), w]);
    for (const [size, ways] of by) {
      g.lineWidth = size;
      g.beginPath();
      for (const w of ways) trace(g, w.line);
      g.stroke();
    }
  };
  const [small, main] = [seen.filter((w) => !w.cars), seen.filter((w) => w.cars)];
  stroke(small, "#918c80", (w) => w.wide + 4);
  stroke(main, "#8f8b82", (w) => Math.round(w.wide) + 3.4);
  yield;
  stroke(small, "#6b6966", (w) => w.wide);
  stroke(main, ASPHALT, (w) => Math.round(w.wide));
  yield;
  if (dot > 0.8) return;
  g.lineCap = "butt";
  g.setLineDash([3, 9.2]);
  stroke(main.filter((w) => w.lanes > 2), "#bdbab0", (w) => (w.lanes > 3 ? 7.4 : 3.8));
  // What is left of a wide stroke once its middle is painted over is a dash to each side.
  g.setLineDash([]);
  stroke(main.filter((w) => w.lanes > 2), ASPHALT, (w) => (w.lanes > 3 ? 6.8 : 3.2));
  stroke(main.filter((w) => w.lanes > 1), "#a98a3c", () => 0.45);
}

// ───────────────────────────── the meshes ─────────────────────────────

const LAND = /* glsl */ `
varying vec3 vMap;
varying float vFar;
`;
/** A finer painting of the ground round one place: the place, and half its side, m. */
interface Sheet {
  paint: { value: THREE.Texture };
  rect: { value: THREE.Vector3 };
}
/** Reads the plan by place, leaves the rivers open, and breaks the paint up with noise. */
function earth(plan: THREE.Texture, wet: Mask, close?: readonly Sheet[]) {
  const m = new THREE.MeshStandardMaterial({ roughness: 0.96, metalness: 0, envMapIntensity: 0.8 });
  const { box } = wet;
  m.customProgramCacheKey = () => `city-land:${!!close}`;
  m.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, { uPlan: { value: plan }, uWet: { value: wet.texture }, uNoise: { value: noiseTexture() }, uBox: { value: new THREE.Vector4(box.x, box.y, box.wide, box.tall) }, uCloseA: close?.[0]!.paint, uRectA: close?.[0]!.rect, uCloseB: close?.[1]!.paint, uRectB: close?.[1]!.rect });
    s.vertexShader = s.vertexShader.replace("#include <common>", `#include <common>${LAND}`).replace("#include <begin_vertex>", "#include <begin_vertex>\nvMap = position;");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", `#include <common>\n${LAND}uniform sampler2D uPlan, uWet, uNoise, uCloseA, uCloseB;\nuniform vec4 uBox;\nuniform vec3 uRectA, uRectB;\nfloat inside(vec2 f) { vec2 rim = abs(f - .5); return 1. - smoothstep(.44, .5, max(rim.x, rim.y)); }`)
      .replace(
        "#include <color_fragment>",
        `#include <color_fragment>
{
  vec2 at = vec2(vMap.x, -vMap.z);
  vec2 u = (at - uBox.xy) / uBox.zw;
  if (texture2D(uWet, u).r > .5) discard;
  vec3 c = texture2D(uPlan, u).rgb;
  ${
    close
      ? `vec2 f = (at - uRectA.xy) / uRectA.z * .5 + .5, h = (at - uRectB.xy) / uRectB.z * .5 + .5;
  c = mix(c, texture2D(uCloseA, f).rgb, inside(f));
  c = mix(c, texture2D(uCloseB, h).rgb, inside(h));`
      : `// Out to the horizon: woods with an edge to them, open slopes, and suburbs with their roofs.
  float n1 = texture2D(uNoise, at / 1700.).r, n2 = texture2D(uNoise, at / 330.).g, n3 = texture2D(uNoise, at / 41.).b;
  float wood = smoothstep(.4, .56, clamp((.19 - c.g) / .127, 0., 1.) + (n1 - .5) * .8 + (n2 - .5) * .7);
  vec2 plot = at / vec2(27., 21.), spot = fract(plot);
  float who = fract(sin(dot(floor(plot), vec2(127.1, 311.7))) * 43758.5453);
  float homes = smoothstep(.42, .62, texture2D(uNoise, at / 2300. + .37).g + (n2 - .5) * .4);
  float roof = step(.45, who) * step(.2, spot.x) * step(spot.x, .72) * step(.25, spot.y) * step(spot.y, .7);
  vec3 open = mix(vec3(.15, .17, .068), vec3(.21, .2, .115), n2);
  vec3 tile = who > .82 ? vec3(.3, .13, .085) : who > .64 ? vec3(.46, .44, .4) : vec3(.2, .19, .18);
  float sharp = 1. - smoothstep(.35, 1.1, length(fwidth(plot)));
  open = mix(open, mix(vec3(.24, .205, .16), tile, sharp * roof), homes * mix(.55, max(.25, roof), sharp));
  c = mix(open, vec3(.05, .068, .026) * (.55 + 1.1 * n3), wood);`
  }
  float n = texture2D(uNoise, at / 610.).r * .5 + texture2D(uNoise, at / 143.).g * .3 + texture2D(uNoise, at / 23.).b * .2;
  diffuseColor.rgb = c * (.62 + .76 * n);
}`,
      );
  };
  return m;
}

/** A sheet of ground over a box, with its normals. Cells for which `skip` holds are left out. */
function* relief(box: Box, cols: number, rows: number, h: (x: number, y: number) => number, skip?: (x: number, y: number) => boolean): Generator<void, THREE.BufferGeometry> {
  const [nx, ny] = [cols + 1, rows + 1];
  const [dx, dy] = [box.wide / cols, box.tall / rows];
  const at = new Float32Array(nx * ny * 3);
  for (let j = 0, i = 0; j < ny; j++) {
    for (let k = 0; k < nx; k++, i += 3) {
      const [x, y] = [box.x + k * dx, box.y + j * dy];
      at[i] = x;
      at[i + 1] = h(x, y);
      at[i + 2] = -y;
    }
    if (j % 24 === 0) yield;
  }
  const up = new Float32Array(at.length);
  const high = (k: number, j: number) => at[(clamp(j, 0, rows) * nx + clamp(k, 0, cols)) * 3 + 1]!;
  const n = new THREE.Vector3();
  for (let j = 0, i = 0; j < ny; j++) {
    for (let k = 0; k < nx; k++, i += 3) n.set((high(k - 1, j) - high(k + 1, j)) / (2 * dx), 1, (high(k, j + 1) - high(k, j - 1)) / (2 * dy)).normalize().toArray(up, i);
    if (j % 24 === 0) yield;
  }
  const index: number[] = [];
  for (let j = 0; j < rows; j++)
    for (let k = 0; k < cols; k++) {
      if (skip?.(box.x + (k + 0.5) * dx, box.y + (j + 0.5) * dy)) continue;
      const a = j * nx + k;
      index.push(a, a + 1, a + nx, a + 1, a + nx + 1, a + nx);
    }
  yield;
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.BufferAttribute(at, 3));
  g.setAttribute("normal", new THREE.BufferAttribute(up, 3));
  g.setIndex(index);
  return g;
}

/** River walls and banks, from the water up to the land's edge. */
function* banks(s: Survey): Generator<void, THREE.Mesh> {
  const [at, color, index]: [number[], number[], number[]] = [[], [], []];
  const [stone, soil, c] = [new THREE.Color("#a39c8c"), new THREE.Color("#5c5a3c"), new THREE.Color()];
  for (const ring of s.city.water) {
    const v = points(ring);
    if (Math.hypot(v[0]![0] - v.at(-1)![0], v[0]![1] - v.at(-1)![1]) > 1) v.push(v[0]!);
    const line = fine(v, 18).filter(([x, y]) => x > -400 && y > -400 && x < s.city.wide + 400 && y < s.city.tall + 400);
    for (let i = 1; i < line.length; i++) {
      const [a, b] = [line[i - 1]!, line[i]!];
      const l = Math.hypot(b[0] - a[0], b[1] - a[1]);
      if (!l || l > 19) continue;
      const [nx, ny] = [((b[1] - a[1]) / l) * 9, ((a[0] - b[0]) / l) * 9];
      const m: XY = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
      const [one, two] = [s.wet(m[0] + nx, m[1] + ny), s.wet(m[0] - nx, m[1] - ny)];
      if (one === two) continue;
      c.copy(stone).lerp(soil, clamp(s.cover(...m) * 2.4));
      const k = at.length / 3;
      // Its foot stands a little out in the river.
      const [fx, fy] = one ? [nx * 0.3, ny * 0.3] : [-nx * 0.3, -ny * 0.3];
      for (const p of [a, b]) {
        at.push(p[0] + fx, POOL - 2, -(p[1] + fy), p[0] - fx * 0.7, s.land(p[0], p[1]) + 0.15, -(p[1] - fy * 0.7));
        color.push(c.r * 0.5, c.g * 0.5, c.b * 0.5, c.r, c.g, c.b);
      }
      index.push(k, k + 2, k + 1, k + 1, k + 2, k + 3);
    }
    yield;
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
  g.setAttribute("color", new THREE.Float32BufferAttribute(color, 3));
  g.setIndex(index);
  g.computeVertexNormals();
  const mesh = new THREE.Mesh(g, new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.95, side: THREE.DoubleSide }));
  mesh.receiveShadow = true;
  return mesh;
}

export interface Ground {
  parts: THREE.Mesh[];
  /** Paints the ground round a place finely, `half` meters to each side. The place before last goes back to how it was. */
  close(x: number, y: number, half: number): Generator<void, void>;
  /** Moves the rivers on by some seconds. */
  flow(seconds: number): void;
}
export function* ground(s: Survey, light: boolean): Generator<void, Ground> {
  const { city } = s;
  const box = s.masks.near.box;
  // How much of each cell is built on, from the record's own footprints.
  const [bc, br] = [160, 105];
  const built = new Float32Array(bc * br);
  const add = (x: number, y: number, area: number) => {
    const [c, r] = [Math.floor((x / city.wide) * bc), Math.floor((y / city.tall) * br)];
    if (c >= 0 && r >= 0 && c < bc && r < br) built[r * bc + c]! += area;
  };
  for (const h of s.houses) add(h.x, h.y, h.w * h.d);
  for (const t of city.towers) {
    const v = points(t, 1);
    const area = Math.abs(v.reduce((sum, [x, y], i) => sum + x * v[(i + 1) % v.length]![1] - v[(i + 1) % v.length]![0] * y, 0)) / 2;
    add(v[0]![0], v[0]![1], area);
  }
  const cell = (city.wide / bc) * (city.tall / br);
  // What lies between buildings is paved or trodden, for a block round about.
  const town = built.map((_, i) => {
    let [sum, n] = [0, 0];
    for (let r = -2; r < 3; r++)
      for (let c = -2; c < 3; c++) {
        const [q, p] = [(i % bc) + c, Math.floor(i / bc) + r];
        if (q < 0 || p < 0 || q >= bc || p >= br) continue;
        sum += built[p * bc + q]!;
        n++;
      }
    return sum / n / cell;
  });
  yield;
  const under = tones(box, 466, (x, y, c) => {
    const k = town[Math.min(br - 1, Math.floor((y / city.tall) * br)) * bc + Math.min(bc - 1, Math.floor((x / city.wide) * bc))]!;
    const trees = s.cover(x, y);
    c.copy(GRASS).lerp(YARD, clamp(k * 6)).lerp(PAVED, clamp((k - 0.1) * 7) * clamp(1 - trees * 5)).lerp(FLOOR, smooth(clamp((trees - 0.25) / 0.4)));
  });
  yield;
  const dots = light ? 2048 : 4096;
  const wide = sheet(dots, Math.round((dots * box.tall) / box.wide));
  yield* plan(wide, s, under, box);
  const fineness = light ? 1024 : 2048;
  const brushes = [sheet(fineness, fineness), sheet(fineness, fineness)];
  const sheets: Sheet[] = brushes.map((b) => ({ paint: { value: finish(b.canvas) }, rect: { value: new THREE.Vector3(-1e6, -1e6, 1) } }));
  const step = light ? 3 : 1.25;
  const parts: THREE.Mesh[] = [];
  const put = (g: THREE.BufferGeometry, m: THREE.Material, name: string) => {
    const mesh = new THREE.Mesh(still(g), m);
    mesh.receiveShadow = true;
    mesh.name = name;
    if (name === "land") mesh.layers.enable(MIRRORED);
    parts.push(mesh);
  };
  put(yield* relief(box, Math.round(city.near.cols / step), Math.round(city.near.rows / step), s.land), earth(finish(wide.canvas), s.masks.near, sheets), "land");
  const round = s.masks.far.box;
  const beyond = tones(round, 456, (x, y, c) => c.copy(GRASS).lerp(YARD, 0.55).lerp(FLOOR, smooth(clamp((s.cover(x, y) - 0.12) / 0.3))));
  const inside = (x: number, y: number) => x > 260 && y > 260 && x < city.wide - 260 && y < city.tall - 260;
  put(yield* relief(round, light ? 114 : 228, light ? 88 : 176, (x, y) => s.land(x, y) - 2, inside), earth(finish(beyond), s.masks.far), "country");
  parts.push(yield* banks(s));
  const water = rivers(round, !light);
  parts.push(water.mesh);

  let turn = 0;
  return {
    parts,
    *close(x, y, half) {
      const area = { x: x - half, y: y - half, wide: half * 2, tall: half * 2 };
      const k = (turn = 1 - turn);
      yield* plan(brushes[k]!, s, under, area);
      sheets[k]!.paint.value.needsUpdate = true;
      sheets[k]!.rect.value.set(x, y, half);
    },
    flow: (seconds) => void (water.flow.value += seconds),
  };
}
