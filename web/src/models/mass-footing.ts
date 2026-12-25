/**
 * The footing of a bridge pier while it hardens, cut across so that the inside shows: a block of any width and thickness
 * between timber forms, the sawn mats of bars standing out of the cut, the dowels of a round column, insulating blankets
 * over everything, thermometers on a rod, and the pit it was cast in.
 *
 * Width and thickness are given. The rest follows ordinary practice: No. 10 and No. 8 bars at 200 mm with 75 mm of
 * cover, 2x6 studs at 305 mm behind 19 mm plywood, double 2x8 walers every 610 mm with ties through the block, and sides
 * cut back at about 1:1. The column is 5.5 ft across, as those of US 34 over the Missouri are.
 *
 * Metres and radians. The cut is the plane z = 0 and faces +z; y = 0 is the ground outside the pit.
 */
import * as THREE from "three";
import { LIMIT, RAMP } from "../scenarios/heat";
import { bound } from "./bound";
import { Cast, pours } from "./building-cast";
import { HIGH, ply, timber, zinc } from "./building-forms";
import { type Pass, soil } from "./building-earth";
import { Bars, cap } from "./building-steel";
import { concrete, plain } from "./cubic";
import { bar, box, cyl, ladder, mats, node, Noise3, paint, rng, smoothstep, tube, v3, type V3 } from "./kit";
import { member, rect, sides, slab, TAU } from "./crane-steel";
import { repeat, welding } from "./crane-weld";
import { clamp01, lerp } from "./maths";

export const FOOT = 0.3048;
/** The pit: its floor and half width, how far back it goes, the run of its sides for a rise of one, and the ramp out. */
export const PIT = { floor: -2.9, half: 5.9, back: -9.4, slope: 1.05, ramp: 1.7, run: 5.4 } as const;
/** The underside of the footing, on its bed of lean concrete. */
export const BOTTOM = PIT.floor + 0.1;
/** How far the footing goes back from the cut, and where in that its column stands. */
export const BLOCK = { long: 7.5, column: -3.6, across: 5.5 * FOOT } as const;

/* ---------- The pit ---------- */

const coarse = new Noise3(15);
const fine = new Noise3(83);
const HEAP = { x: -14.6, from: -13, to: 1.5, high: 2.5, repose: 0.7 } as const;
const [GAUGE, SHOE] = [2.38, 0.6];
/** The excavator went out by the ramp and along the bank. The same lines are in the shader. */
const WAYS: { off(x: number, z: number): number; on(x: number, z: number): boolean; pass: Pass }[] = [
  { off: (x, z) => x - 2.1 - 0.35 * Math.sin(z * 0.31), on: (_, z) => z > 1.2, pass: { off: "vE.x - 2.1 - 0.35 * sin(vE.z * 0.31)", along: "vE.z", where: "vE.z > 1.2" } },
  { off: (x, z) => x - 12.4 - 0.7 * Math.sin(z * 0.13), on: (_, z) => z < 14, pass: { off: "vE.x - 12.4 - 0.7 * sin(vE.z * 0.13)", along: "vE.z + 0.06", where: "vE.z < 14.0 && vE.x > 6.0" } },
];
export function groundAt(x: number, z: number): number {
  const rough = 0.05 * coarse.fbm(x * 0.35, 0, z * 0.35, 3) + 0.022 * fine.fbm(x * 2.1, 0, z * 2.1, 3);
  const d = Math.hypot(Math.max(0, Math.abs(x) - PIT.half), Math.max(0, PIT.back - z));
  const floor = PIT.floor + Math.max(0, z - PIT.ramp) / PIT.run;
  // Sides slump unevenly, with bucket marks down them.
  const wobble = 0.24 * coarse.fbm(x * 0.6, 4.2, z * 0.6, 3);
  const teeth = 0.035 * Math.sin((Math.abs(x) > PIT.half ? z : x) * 8.3) * smoothstep(0.1, 0.5, d) * smoothstep(3.1, 2.2, d);
  let y = Math.min(0, floor + (d - 0.02 + wobble * smoothstep(0, 0.6, d)) / PIT.slope + teeth);
  y -= 0.14 * smoothstep(0.6, 0, Math.abs(d + PIT.floor * PIT.slope)) * (0.6 + coarse.noise(x * 0.8, 9, z * 0.8)) * (d > 0 ? 1 : 0);
  y += rough;
  const along = Math.max(HEAP.from - z, z - HEAP.to, 0);
  const ridge = HEAP.high * (0.84 + 0.1 * Math.sin(z * 1.7 + 0.7) + 0.12 * Math.sin(z * 0.63 + 2.2));
  const heap = ridge - Math.hypot(along, x - HEAP.x) * HEAP.repose + 0.34 * coarse.fbm(x * 0.7, 2, z * 0.7, 4) + 0.07 * fine.fbm(x * 2.6, 3, z * 2.6, 2);
  y = Math.max(y, heap);
  if (heap < 0)
    for (const way of WAYS) {
      if (!way.on(x, z)) continue;
      const across = Math.abs(Math.abs(way.off(x, z)) - GAUGE / 2) - SHOE / 2;
      y += -0.07 * smoothstep(0.06, -0.06, across) + 0.04 * smoothstep(-0.02, 0.08, across) * smoothstep(0.3, 0.1, across);
    }
  return y;
}
/** What the patch of bare ground covers. It is flat at y = 0 along its edges, and the land beyond leaves this much open. */
export const PATCH = { x: 31, near: 33, back: -31 } as const;

/** The dug ground, the lumber and tools on it, and the ladder. */
export function* digging(detail: boolean): Generator<void, THREE.Group> {
  const group = new THREE.Group();
  const [nx, nz] = detail ? [250, 250] : [96, 96];
  const spread = (t: number) => 0.55 * t + 0.45 * t ** 3;
  const [pos, uv, col, damp, index]: number[][] = [[], [], [], [], []];
  const [c, top, clay, sand, dry] = [new THREE.Color(), new THREE.Color("#54412f"), new THREE.Color("#8a6d4b"), new THREE.Color("#a8916c"), new THREE.Color("#a08a69")];
  // What the bare ground of `scenery.ts` comes to under this soil's own shading.
  const beyond = new THREE.Color("#8a775f").multiplyScalar(1.12);
  for (let j = 0; j <= nz; j++) {
    if (j % 10 === 9) yield;
    for (let i = 0; i <= nx; i++) {
      const [s, t] = [(i / nx) * 2 - 1, (j / nz) * 2 - 1];
      const x = PATCH.x * spread(s);
      const z = -2 + (t < 0 ? -2 - PATCH.back : PATCH.near + 2) * spread(t);
      const rim = Math.max(Math.abs(s), Math.abs(t));
      const y = lerp(groundAt(x, z), 0, smoothstep(0.86, 1, rim));
      pos!.push(x, y, z);
      uv!.push((0.86 * x - 0.51 * z) / 1.9, (0.51 * x + 0.86 * z) / 1.9);
      // Dark topsoil over silt over sand, as the river laid them down. The heap is all of them mixed.
      const band = 0.09 * coarse.fbm(x * 0.9, y * 2, z * 0.9, 2);
      const heaped = y > 0.14 && Math.abs(x - HEAP.x) < 4.5;
      if (heaped) c.copy(clay).lerp(top, clamp01(0.4 + 1.1 * coarse.fbm(x * 1.1, y, z * 1.1, 3)));
      else c.copy(top).lerp(clay, smoothstep(-0.28, -0.55, y + band)).lerp(sand, smoothstep(-1.5, -1.9, y + band));
      if (y > -0.2 && !heaped) c.lerp(dry, 0.55).lerp(beyond, smoothstep(0.62, 0.96, rim));
      col!.push(c.r, c.g, c.b);
      const low = z > PIT.ramp ? 0.45 : 0.72 + 0.4 * coarse.fbm(x * 0.5, 7, z * 0.5, 2);
      damp!.push(y < -1.2 ? lerp(0.2, low, smoothstep(-2.3, -2.85, y)) : heaped ? 0.12 : 0.08);
      if (i < nx && j < nz) {
        const o = j * (nx + 1) + i;
        index!.push(o, o + nx + 1, o + 1, o + 1, o + nx + 1, o + nx + 2);
      }
    }
  }
  yield;
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos!, 3));
  g.setAttribute("uv", new THREE.Float32BufferAttribute(uv!, 2));
  g.setAttribute("color", new THREE.Float32BufferAttribute(col!, 3));
  g.setAttribute("damp", new THREE.Float32BufferAttribute(damp!, 1));
  g.setIndex(index!);
  yield;
  g.computeVertexNormals();
  bound(g);
  yield;
  const earth = new THREE.Mesh(g, soil(WAYS.map((w) => w.pass), true));
  earth.castShadow = earth.receiveShadow = true;
  group.add(earth);

  const wood = new THREE.Group();
  const [stick, board, steel] = [timber(), ply(), zinc()];
  const r = rng(29);
  // The ladder lies up the right bank and runs on past the lip.
  const [lx, lz] = [PIT.half - 0.2, -6.2];
  const foot = v3(lx, groundAt(lx, lz) + 0.04, lz);
  let climb = 0;
  for (let d = 0.4; d < 4.4; d += 0.05) for (const s of [-0.21, 0, 0.21]) climb = Math.max(climb, (groundAt(lx + d, lz + s) + 0.04 - foot.y) / d);
  const over = 0.95 - foot.y;
  ladder(wood, paint("#d98a1e", { rough: 0.5, coat: 0.2 }), foot, v3(lx + over / climb, foot.y + over, lz), 0.42, 0.3);
  yield;
  // Lumber left over, on bearers, and a stack of plywood.
  const pile = node(wood, 13.2, groundAt(13.2, -12.5), -12.5, { ry: 0.35 });
  for (const x of [-0.2, 0.2]) slab(pile, stick, 0.09, 0.09, 1.3, x * 5, 0.045, 0);
  for (let k = 0; k < 4; k++) for (let i = 0; i < 9; i++) if (k < 3 || r() > 0.4) slab(pile, stick, 3.4 + r() * 0.3, 0.038, 0.14, (r() - 0.5) * 0.14, 0.11 + k * 0.04, -0.6 + i * 0.15);
  const sheets = node(wood, 10.4, groundAt(10.4, -14.6), -14.6, { ry: -0.15 });
  for (const x of [-0.7, 0.7]) slab(sheets, stick, 0.09, 0.09, 1.2, x, 0.045, 0);
  for (let k = 0; k < 9; k++) slab(sheets, board, 2.44, 0.018, 1.22, (r() - 0.5) * 0.05, 0.1 + k * 0.0195, (r() - 0.5) * 0.05, (r() - 0.5) * 0.02);
  // Bundled bars for the column.
  const long = new Bars();
  for (let k = 0; k < 34; k++) {
    const [y, x] = [0.13 + 0.034 * Math.floor(k / 9), 8.9 + (k % 9) * 0.036 + (Math.floor(k / 9) % 2) * 0.018];
    long.line(x + 5.2, y + groundAt(12, -18), -22 + r() * 0.12, x + 4.1, y + groundAt(12, -18), -13.9 + r() * 0.12, 0.016, detail ? 6 : 3);
  }
  for (const z of [-20.4, -17.6, -15.2]) slab(wood, stick, 1.1, 0.09, 0.09, 13.9 + (z + 20.4) * -0.13, groundAt(13.6, z) + 0.05, z, 0.13);
  long.mesh(group);
  yield;
  // A level on its tripod, set up over the pit.
  const [x, z] = [-9.9, 2.6];
  const hub = v3(x, groundAt(x, z) + 1.4, z);
  for (let i = 0; i < 3; i++) {
    const a = (i * TAU) / 3 + 0.3;
    const at = v3(x + Math.cos(a) * 0.55, 0, z + Math.sin(a) * 0.55);
    at.y = groundAt(at.x, at.z) - 0.03;
    const knee = hub.clone().lerp(at, 0.5);
    member(wood, stick, rect(0.045, 0.025), hub, knee, v3(0, 1, 0));
    member(wood, steel, rect(0.022, 0.022), knee.clone().lerp(hub, 0.12), at, v3(0, 1, 0));
  }
  cyl(wood, steel, 0.07, 0.03, hub.x, hub.y + 0.01, hub.z, { seg: 16 });
  box(wood, mats.yellow(), 0.16, 0.13, 0.16, hub.x, hub.y + 0.1, hub.z, { r: 0.02, seg: 2 });
  cyl(wood, mats.yellow(), 0.055, 0.08, hub.x, hub.y + 0.2, hub.z, { seg: 16 });
  yield;
  group.add(yield* welding(wood, { ...HIGH, dust: 0.45 }));
  yield;
  if (detail) clods(group);
  return group;
}

/** Lumps that rolled off the heap and down the banks. */
function clods(parent: THREE.Object3D) {
  const r = rng(52);
  const g = new THREE.IcosahedronGeometry(1, 1);
  const p = g.getAttribute("position");
  const n = new Noise3(4);
  for (let i = 0; i < p.count; i++) {
    const k = 0.8 + 0.45 * n.noise(p.getX(i) * 1.6, p.getY(i) * 1.6, p.getZ(i) * 1.6);
    p.setXYZ(i, p.getX(i) * k, p.getY(i) * k * 0.75, p.getZ(i) * k);
  }
  g.computeVertexNormals();
  const [spots, e]: [THREE.Matrix4[], THREE.Euler] = [[], new THREE.Euler()];
  for (let i = 0; i < 420; i++) {
    const heap = i < 190;
    const x = heap ? HEAP.x + (r() - 0.45) * 9.5 : (r() < 0.5 ? 1 : -1) * (PIT.half - 0.8 + r() ** 1.5 * 3.6);
    const z = heap ? lerp(HEAP.from - 2, HEAP.to + 2, r()) : lerp(PIT.back, 9, r());
    const s = 0.018 + r() ** 3 * (heap ? 0.13 : 0.075);
    spots.push(new THREE.Matrix4().makeRotationFromEuler(e.set(r() * 6, r() * 6, r() * 6)).scale(v3(s, s, s)).setPosition(x, groundAt(x, z) + s * 0.3, z));
  }
  const m = new THREE.InstancedMesh(g, new THREE.MeshStandardMaterial({ name: "clod", color: "#76593b", roughness: 1 }), spots.length);
  const c = new THREE.Color();
  spots.forEach((s, i) => {
    m.setMatrixAt(i, s);
    m.setColorAt(i, c.setScalar(0.75 + r() * 0.5));
  });
  m.castShadow = m.receiveShadow = true;
  m.computeBoundingSphere();
  parent.add(m);
}

/* ---------- The heat on the cut ---------- */

const [ACROSS, DOWN] = [160, 96];
/** Weights that lay a smooth curve through `n` values standing in the middles of as many cells, read at `size` places. */
function weights(n: number, size: number) {
  return Array.from({ length: size }, (_, i) => {
    const at = ((i + 0.5) / size) * n - 0.5;
    const k = Math.floor(at);
    const t = at - k;
    const w = [((2 - t) * t - 1) * t * 0.5, ((3 * t - 5) * t * t + 2) * 0.5, ((4 - 3 * t) * t + 1) * t * 0.5, (t - 1) * t * t * 0.5];
    return w.map((v, j) => [k - 1 + j, v] as const);
  });
}
/** A row of values, carried on in a straight line past its two ends. */
const past = (v: (i: number) => number, n: number, i: number) => (i < 0 ? v(0) + (v(0) - v(1)) * -i : i >= n ? v(n - 1) + (v(n - 1) - v(n - 2)) * (i - n + 1) : v(i));

const [LOW, TOP] = [RAMP[0]![0], RAMP.at(-1)![0]];
const linear = (hex: string) => {
  const c = new THREE.Color(hex);
  return `vec3(${c.r.toFixed(4)}, ${c.g.toFixed(4)}, ${c.b.toFixed(4)})`;
};
/** The temperature inside the footing, drawn on the concrete of the cut as a color with a line every 10 °F. */
export class Warmth {
  readonly material: THREE.MeshStandardMaterial;
  /** Degrees above the limit. Half floats are fine near zero, but go by eighths at 160, and a line drawn along those is ragged. */
  private readonly map = new THREE.DataTexture(new Uint16Array(ACROSS * DOWN), ACROSS, DOWN, THREE.RedFormat, THREE.HalfFloatType);
  private steps: Float32Array[] = [];
  constructor() {
    this.map.minFilter = this.map.magFilter = THREE.LinearFilter;
    this.map.generateMipmaps = false;
    const m = concrete("sawn", { coarse: true, own: true });
    const sawn = m.onBeforeCompile;
    m.name = "warm concrete";
    m.onBeforeCompile = (s, r) => {
      sawn.call(m, s, r);
      s.uniforms.hMap = { value: this.map };
      s.fragmentShader = s.fragmentShader
        .replace("#include <common>", `#include <common>\nuniform sampler2D hMap;`)
        // The color says the temperature, so the light of the day may shade it a little and not change it.
        .replace(
          "#include <tonemapping_fragment>",
          `#include <tonemapping_fragment>
{
  float over = texture2D(hMap, vAt).r, warm = over + ${LIMIT.toFixed(1)};
  vec3 tone = ${linear(RAMP[0]![1])};
  ${RAMP.slice(1).map(([f, hex], i) => `tone = mix(tone, ${linear(hex)}, clamp((warm - ${RAMP[i]![0].toFixed(1)}) / ${(f - RAMP[i]![0]).toFixed(1)}, 0.0, 1.0));`).join("\n  ")}
  float lit = dot(gl_FragColor.rgb, vec3(0.2126, 0.7152, 0.0722));
  vec3 shown = tone * clamp(0.4 + 1.45 * lit, 0.0, 1.35);
  float step10 = over / 10.0, wide = fwidth(step10);
  float line = (1.0 - smoothstep(0.3, 1.3, abs(fract(step10 - 0.5) - 0.5) / wide)) * (1.0 - smoothstep(0.25, 0.5, wide));
  shown = mix(shown, shown * 0.62, line * 0.75);
  // The limit has a line of its own.
  shown = mix(shown, vec3(1.0), 0.95 * (1.0 - smoothstep(1.0, 2.2, abs(over) / (fwidth(over) + 1e-4))));
  gl_FragColor.rgb = shown;
}`,
        );
    };
    m.customProgramCacheKey = () => "warm concrete";
    this.material = m;
  }
  /** Takes an answer: for every six hours the cells from the side to the middle, row after row from the top, tenths of °F. */
  set(cells: number[][], across: number) {
    const rows = cells[0]!.length / across;
    const [wx, wy] = [weights(across * 2, ACROSS), weights(rows, DOWN)];
    const wide = new Float32Array(ACROSS * rows);
    this.steps = cells.map((all) => {
      const at = (j: number) => (i: number) => all[j * across + (i < across ? i : 2 * across - 1 - i)]! / 10;
      for (let j = 0; j < rows; j++) for (let i = 0; i < ACROSS; i++) wide[j * ACROSS + i] = wx[i]!.reduce((sum, [k, w]) => sum + w * past(at(j), across * 2, k), 0);
      const out = new Float32Array(ACROSS * DOWN);
      // A picture's rows start at the bottom.
      for (let j = 0; j < DOWN; j++) for (let i = 0; i < ACROSS; i++) out[(DOWN - 1 - j) * ACROSS + i] = wy[j]!.reduce((sum, [k, w]) => sum + w * past((q) => wide[q * ACROSS + i]!, rows, k), 0);
      return out;
    });
  }
  /** Shows it so many hours after the pour. */
  at(hour: number) {
    const k = Math.min(this.steps.length - 2, Math.max(0, Math.floor(hour / 6)));
    const [a, b, t] = [this.steps[k]!, this.steps[k + 1]!, clamp01(hour / 6 - k)];
    const to = this.map.image.data as Uint16Array;
    for (let i = 0; i < a.length; i++) to[i] = THREE.DataUtils.toHalfFloat(Math.min(TOP + 40, Math.max(LOW - 60, a[i]! + (b[i]! - a[i]!) * t)) - LIMIT);
    this.map.needsUpdate = true;
  }
  /** How far from the middle toward the side the line of a temperature runs at half height, as a share of the half width, or null where it's nowhere that warm. */
  reach(hour: number, f: number): number | null {
    const k = Math.min(this.steps.length - 2, Math.max(0, Math.floor(hour / 6)));
    const [a, b, t] = [this.steps[k]!, this.steps[k + 1]!, clamp01(hour / 6 - k)];
    const at = (i: number) => {
      const j = (DOWN / 2) * ACROSS + i;
      return a[j]! + (b[j]! - a[j]!) * t;
    };
    for (let i = ACROSS - 1; i >= ACROSS / 2; i--) if (at(i) >= f) return (i + 0.5) / (ACROSS / 2) - 1;
    return null;
  }
}

/* ---------- The footing ---------- */

let tarp: THREE.MeshStandardMaterial | undefined;
/** Woven plastic over foam, quilted, with the dust of the job on it. Its uv is in metres. */
function blanketing(): THREE.MeshStandardMaterial {
  if (tarp) return tarp;
  tarp = new THREE.MeshStandardMaterial({ name: "blanket", vertexColors: true, roughness: 0.62, side: THREE.DoubleSide });
  tarp.onBeforeCompile = (s) => {
    s.vertexShader = s.vertexShader.replace("#include <common>", "#include <common>\nvarying vec2 bAt;").replace("#include <begin_vertex>", "#include <begin_vertex>\nbAt = uv;");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", "#include <common>\nvarying vec2 bAt;\nvec2 bPuff;")
      .replace(
        "#include <color_fragment>",
        `#include <color_fragment>
{
  vec2 q = bAt / vec2(0.30, 0.30);
  vec2 f = fract(q) - 0.5;
  vec2 e = 0.5 - abs(f);
  float w = max(length(fwidth(bAt)), 1e-4);
  float seam = min(e.x, e.y) * 0.30;
  float near = 1.0 - smoothstep(0.004, 0.03, w);
  diffuseColor.rgb *= 1.0 - 0.34 * (1.0 - smoothstep(0.002, 0.007 + w, seam)) * (0.35 + 0.65 * near);
  // Between the seams it stands up.
  bPuff = f * smoothstep(0.055, 0.0, seam) * near;
}`,
      )
      .replace("#include <normal_fragment_maps>", "#include <normal_fragment_maps>\n{ vec3 bx = normalize(dFdx(-vViewPosition)), by = normalize(dFdy(-vViewPosition)); normal = normalize(normal + (bx * bPuff.x + by * bPuff.y) * 0.75); }");
  };
  tarp.customProgramCacheKey = () => "blanket";
  return tarp;
}

/** Strips laid across the footing from one side of the pit to the other, lapped over each other, open round the dowels. */
function blankets(W: number, top: number, fine: boolean): THREE.Mesh {
  const out = W / 2 + 0.31;
  const crest = top + 0.13;
  const hem = Math.min(BOTTOM + 0.42, crest - 0.5);
  // The way of a strip, from one hem over the forms and the concrete to the other.
  const way: [number, number][] = [[-out - 0.05, hem], [-out, crest - 0.12], [-out + 0.08, crest], [-W / 2 + 0.02, crest - 0.005], [-W / 2 + 0.16, top + 0.03], [W / 2 - 0.16, top + 0.03], [W / 2 - 0.02, crest - 0.005], [out - 0.08, crest], [out, crest - 0.12], [out + 0.05, hem]];
  const pts: { x: number; y: number; nx: number; ny: number; s: number }[] = [];
  let run = 0;
  way.forEach(([x, y], i) => {
    const next = way[i + 1];
    if (!next) return void pts.push({ x, y, nx: 1, ny: 0, s: run });
    const [dx, dy] = [next[0] - x, next[1] - y];
    const long = Math.hypot(dx, dy);
    const n = Math.max(1, Math.round(long / (fine ? 0.09 : 0.3)));
    for (let k = 0; k < n; k++) pts.push({ x: x + (dx * k) / n, y: y + (dy * k) / n, nx: -dy / long, ny: dx / long, s: run + (long * k) / n });
    run += long;
  });
  const [pos, uv, col, index]: number[][] = [[], [], [], []];
  const lumps = new Noise3(7);
  const [c, cloth, dust, foam] = [new THREE.Color(), new THREE.Color("#33506a"), new THREE.Color("#8f8069"), new THREE.Color("#d8d5cb")];
  const strip = (z0: number, z1: number, lift: number, keep: (x: number) => boolean) => {
    const rows = Math.max(2, Math.round((z0 - z1) / (fine ? 0.1 : 0.35)));
    const skew = 0.035 * lumps.noise(z0 * 3, 1, 2);
    const base = pos!.length / 3;
    for (let j = 0; j <= rows; j++)
      for (const p of pts) {
        const z = lerp(z0, z1, j / rows) + skew * (p.x / out);
        const side = Math.abs(p.nx);
        // Folds hang down the sides. On top it wrinkles, and its edges lie over the strip behind.
        const fold = side * 0.045 * Math.sin(z * 9 + 2.2 * lumps.noise(z * 2, p.x > 0 ? 3 : 8, 1)) * smoothstep(crest, hem, p.y);
        const wrinkle = 0.016 * lumps.fbm(p.x * 2.4, 5 + p.y * 1.5, z * 2.4, 3) + 0.006 * lumps.noise(p.x * 9, 1, z * 11);
        const h = lift * smoothstep(1, 0.7, j / rows) + 0.012 + fold + wrinkle;
        pos!.push(p.x + p.nx * h, p.y + p.ny * h, z);
        uv!.push(p.s, z);
        c.copy(cloth).multiplyScalar(0.86 + 0.26 * lumps.fbm(p.x, 3, z, 2));
        c.lerp(dust, clamp01(0.16 + 0.5 * lumps.fbm(p.x * 0.8 + 4, p.y, z * 0.8, 3)) * (1 - 0.5 * side));
        col!.push(c.r, c.g, c.b);
      }
    const n = pts.length;
    for (let j = 0; j < rows; j++)
      for (let i = 0; i + 1 < n; i++) {
        if (!keep((pts[i]!.x + pts[i + 1]!.x) / 2)) continue;
        const o = base + j * n + i;
        index!.push(o, o + n, o + 1, o + 1, o + n, o + n + 1);
      }
    // The foam shows along the edge that faces the cut.
    for (let i = 0; i + 1 < n; i++) {
      if (!keep((pts[i]!.x + pts[i + 1]!.x) / 2)) continue;
      const o = pos!.length / 3;
      for (const k of [i, i + 1]) {
        const [q, at] = [pts[k]!, (base + k) * 3];
        for (const t of [0, 0.026]) {
          pos!.push(pos![at]! - q.nx * t, pos![at + 1]! - q.ny * t, pos![at + 2]! + 0.002);
          uv!.push(0.15, 0.15);
          col!.push(foam.r, foam.g, foam.b);
        }
      }
      index!.push(o, o + 2, o + 1, o + 1, o + 2, o + 3);
    }
  };
  const [near, far, hole] = [BLOCK.column + 0.96, BLOCK.column - 0.96, 0.94];
  const everywhere = () => true;
  const round = (x: number) => Math.abs(x) > hole;
  strip(-0.03, near / 2 - 0.08, 0.026, everywhere);
  strip(near / 2 + 0.06, near - 0.02, 0.026, everywhere);
  strip(near + 0.1, far - 0.08, 0.026, round);
  strip(far + 0.05, (far - BLOCK.long) / 2 - 0.1, 0.026, everywhere);
  strip((far - BLOCK.long) / 2 + 0.04, -BLOCK.long - 0.3, 0, everywhere);
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos!, 3));
  g.setAttribute("uv", new THREE.Float32BufferAttribute(uv!, 2));
  g.setAttribute("color", new THREE.Float32BufferAttribute(col!, 3));
  g.setIndex(index!);
  g.computeVertexNormals();
  bound(g);
  const m = new THREE.Mesh(g, blanketing());
  m.castShadow = m.receiveShadow = true;
  return m;
}

/** One side of the forms, seen in section at the cut: sheets, studs, double walers, ties and the feet of the braces. */
function side(g: THREE.Object3D, s: 1 | -1, W: number, top: number, fine: boolean, ties: V3[]) {
  const [board, stick, steel] = [ply(), timber(), zinc()];
  const r = rng(s > 0 ? 3 : 8);
  const [low, high, t] = [BOTTOM, top + 0.08, 0.019];
  const block = (m: THREE.Material, o0: number, o1: number, y0: number, y1: number, z0: number, z1: number) => slab(g, m, o1 - o0, y1 - y0, z1 - z0, s * (W / 2 + (o0 + o1) / 2), (y0 + y1) / 2, (z0 + z1) / 2);
  const back = -BLOCK.long - 0.02;
  for (let z = 0.02; z > back; z -= 2.44) block(board, 0, t, low, high, Math.max(back, z - 2.437), z);
  const deep = t + 0.14;
  block(stick, t, deep, low, low + 0.038, back, 0.05);
  block(stick, t, deep, high - 0.038, high, back, 0.08);
  for (let z = -0.03; z > back; z -= fine ? 0.305 : 0.61) block(stick, t, deep, low + 0.038, high - 0.038, z - 0.038, z);
  const levels: number[] = [];
  for (let y = low + 0.3; y < high - 0.22; y += 0.61) levels.push(y);
  for (const y of levels) {
    const end = 0.12 + r() * 0.16;
    for (const k of [0, 1]) block(stick, deep, deep + 0.076, y - 0.03 + k * 0.112, y + 0.06 + k * 0.112, back - 0.3, end + (r() - 0.5) * 0.06);
    // The rod goes between the two, through the block and out at the other side.
    for (let z = -0.42; z > back; z -= fine ? 0.915 : 1.83) ties.push(v3(s * (W / 2 + deep + 0.076), y + 0.071, z));
  }
  for (let z = -0.25; z > back; z -= 1.22) {
    const x = s * (W / 2 + 0.98 + r() * 0.08);
    const y = groundAt(x, z);
    member(g, stick, rect(0.038, 0.089), v3(x, y + 0.09, z), v3(s * (W / 2 + deep + 0.08), low + 0.32, z), v3(0, 1, 0));
    const lean = (r() - 0.5) * 0.05;
    member(g, stick, rect(0.05, 0.05), v3(x + s * 0.03, y - 0.4, z - 0.045), v3(x + s * 0.03, y + 0.34 + r() * 0.1, z - 0.045 + lean), v3(1, 0, 0));
    if (fine) for (const h of [0.08, 0.13]) bar(g, steel, v3(x, y + h, z + 0.025), v3(x, y + h, z - 0.075), 0.004, 5);
  }
}

export interface Footing {
  group: THREE.Group;
  /** The blankets, which can be taken off. */
  cover: THREE.Object3D;
  /** Where the thermometers sit on the cut: in the middle, just under the top, and beside the form. */
  sensors: { middle: V3; top: V3; side: V3 };
  /** Where its reader is, on the floor of the pit. */
  logger: V3;
  dispose(): void;
}
/** The footing, `wide` and `thick` in metres, with the heat of `warmth` on its cut. */
export function* footingInSteps({ wide: W, thick: T, warmth, detail }: { wide: number; thick: number; warmth: Warmth; detail: "full" | "light" }): Generator<void, Footing> {
  const fine = detail === "full";
  const group = new THREE.Group();
  const top = BOTTOM + T;
  const { long, column } = BLOCK;
  const own: THREE.BufferGeometry[] = [];
  const add = (geometry: THREE.BufferGeometry, material: THREE.Material, x: number, y: number, z: number) => {
    const m = new THREE.Mesh(geometry, material);
    m.position.set(x, y, z);
    m.castShadow = m.receiveShadow = true;
    own.push(geometry);
    group.add(m);
    return m;
  };
  // The block: the cut, its top, and the lean concrete that it was cast on.
  const cut = add(plain(new THREE.PlaneGeometry(W, T)), warmth.material, 0, BOTTOM + T / 2, 0);
  cut.castShadow = false;
  const cast = new Cast().tone("#a7a39a").quad("top", [-W / 2, top, 0], [W / 2, top, 0], [W / 2, top, -long], [-W / 2, top, -long]);
  cast.tone("#8f8a7f").block(-W / 2 - 0.37, BOTTOM - 0.16, -long - 0.17, W / 2 + 0.37, BOTTOM, 0.78, "edge", "top");
  own.push(cast.mesh(group, true).geometry);
  yield;

  /* The bars. Only what stands out of the cut can be seen, and the dowels. */
  const steel = new Bars();
  const r = rng(14);
  const [d, seg] = [0.0323, fine ? 8 : 4];
  const ends: { at: V3; r: number }[] = [];
  const sawn = (x: number, y: number, thick: number) => {
    const z = 0.34 + r() * 0.12;
    steel.line(x, y, -0.03, x, y, z, thick / 2, seg);
    ends.push({ at: v3(x, y, z + 0.0005), r: thick / 2 });
  };
  const cover = 0.075;
  const [low, high] = [BOTTOM + cover + d / 2, top - cover - 0.0254 / 2];
  const reach = W / 2 - cover - d;
  const n = Math.round((2 * reach) / 0.2);
  for (let i = 0; i <= n; i++) {
    const x = -reach + (2 * reach * i) / n + (r() - 0.5) * 0.012;
    sawn(x, low, d);
    sawn(x + 0.004, high, 0.0254);
  }
  const rows = Math.max(1, Math.round((high - low) / 0.3) - 1);
  for (let k = 1; k <= rows; k++) for (const s of sides) sawn(s * (reach + 0.004), low + ((high - low) * k) / (rows + 1), 0.0254);
  for (const z of [0.1, 0.27]) {
    const [a, b] = [low + d, high - 0.0254];
    const turned = (y: number, up: number, t: number) => steel.add([v3(-reach - 0.02, y + up * 0.3, z), v3(-reach - 0.02, y + up * 0.05, z), v3(-reach + 0.03, y, z), v3(reach - 0.03, y, z), v3(reach + 0.02, y + up * 0.05, z), v3(reach + 0.02, y + up * 0.3, z)], t / 2, seg);
    turned(a, 1, d);
    turned(b, -1, 0.0254);
    // The bars of the sides are tied to uprights.
    for (const s of sides) steel.line(s * (reach - 0.018), low + d, z + 0.03, s * (reach - 0.018), high - 0.02, z + 0.03, 0.0095, seg);
  }
  yield;
  const [round, dowels] = [BLOCK.across / 2 - 0.11, 22];
  const tips: V3[] = [];
  for (let i = 0; i < dowels; i++) {
    const a = (i / dowels) * TAU;
    const [x, z] = [Math.sin(a) * round, column + Math.cos(a) * round];
    const h = top + (i % 2 ? 1.9 : 2.65) + (r() - 0.5) * 0.05;
    const lean = [(r() - 0.5) * 0.03, (r() - 0.5) * 0.03] as const;
    steel.add([v3(x, top - 0.03, z), v3(x + lean[0], h, z + lean[1])], 0.018, seg);
    tips.push(v3(x + lean[0], h, z + lean[1]));
  }
  // One bar wound round them all the way up.
  const coil: V3[] = [];
  const [turns, points] = [Math.floor(1.75 / 0.1), fine ? 26 : 12];
  for (let k = 0; k <= turns * points; k++) coil.push(v3(Math.sin((k / points) * TAU) * (round + 0.026), top + 0.05 + (k / points) * 0.1, column + Math.cos((k / points) * TAU) * (round + 0.026)));
  steel.add(coil, 0.008, fine ? 5 : 3);
  yield;
  own.push(steel.mesh(group).geometry);
  const bright = new THREE.InstancedMesh(new THREE.CircleGeometry(1, fine ? 12 : 6), zinc(), ends.length);
  bright.geometry.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(bright.geometry.getAttribute("position").count * 3), 3));
  const m4 = new THREE.Matrix4();
  ends.forEach((e, i) => bright.setMatrixAt(i, m4.makeScale(e.r, e.r, 1).setPosition(e.at)));
  bright.receiveShadow = true;
  own.push(bright.geometry);
  group.add(bright);
  yield;
  for (const m of repeat(yield* welding(cap(fine)), tips.map((p) => new THREE.Matrix4().setPosition(p)), group)) own.push(m.geometry);
  yield;

  /* Forms */
  const wood = new THREE.Group();
  const ties: V3[] = [];
  for (const s of sides) {
    side(wood, s, W, top, fine, ties);
    yield;
  }
  // The far end.
  slab(wood, ply(), W, T + 0.08, 0.019, 0, BOTTOM + (T + 0.08) / 2, -long - 0.01);
  for (let y = BOTTOM + 0.3; y < top - 0.14; y += 0.61) slab(wood, timber(), W + 0.9, 0.2, 0.076, 0, y + 0.07, -long - 0.2);
  // The rod that carries the thermometers, up the cut and over the edge.
  const logger = v3(W / 2 + 1.55, groundAt(W / 2 + 1.55, 0.55), 0.55);
  const post = node(wood, logger.x, logger.y, logger.z, { ry: -0.5 });
  slab(post, timber(), 0.089, 1.6, 0.038, 0, 0.7, 0);
  box(post, mats.yellow(), 0.34, 0.27, 0.15, 0, 1.28, 0.095, { r: 0.018, seg: 2 });
  box(post, mats.black(), 0.13, 0.06, 0.01, -0.05, 1.32, 0.172, { r: 0.004 });
  for (const x of [-0.09, -0.03, 0.03, 0.09]) cyl(post, mats.black(), 0.012, 0.03, x, 1.135, 0.095, { seg: 8 });
  yield;
  const sensors = { middle: v3(0, BOTTOM + T / 2, 0.03), top: v3(0, top - 0.06, 0.03), side: v3(W / 2 - 0.06, BOTTOM + T / 2, 0.03) };
  const [wire, tape] = [paint("#e8b81c", { rough: 0.5, dustAmount: 0.1 }), paint("#e9e6dc", { rough: 0.7, dustAmount: 0.1 })];
  bar(wood, zinc(), v3(0, BOTTOM + 0.02, 0.022), v3(0, top + 0.2, 0.022), 0.0065, 8);
  bar(wood, zinc(), v3(0, sensors.side.y, 0.022), v3(W / 2 - 0.02, sensors.side.y, 0.022), 0.0065, 8);
  Object.values(sensors).forEach((at, i) => {
    cyl(wood, tape, 0.017, 0.055, at.x, at.y, at.z, { axis: i === 2 ? "x" : "y", seg: 10 });
    const off = 0.012 * i;
    const climb = i === 2 ? [v3(at.x - 0.1, at.y + 0.02, 0.042), v3(0.05, at.y + 0.025, 0.042), v3(0.028, at.y + 0.16, 0.042)] : [v3(0.016 + off, at.y + 0.08, 0.042)];
    tube(wood, wire, [at, ...climb, v3(0.018 + off, top - 0.1, 0.044), v3(0.03 + off, top + 0.1, 0.075), v3(0.3, top + 0.07 + off, 0.07 + off), v3(W / 4, top + 0.06 + off, 0.1 + off), v3(W / 2 - 0.1, top + 0.1 + off, 0.06 + off), v3(W / 2 + 0.33, top + 0.13 + off, 0.12), v3(W / 2 + 0.7, lerp(top, logger.y + 1.1, 0.75) - 0.22, 0.3 + off), v3(logger.x - 0.08 + off * 4, logger.y + 1.02, logger.z + 0.05), v3(logger.x - 0.06 + off * 4, logger.y + 1.13, logger.z + 0.08)], 0.0042, { seg: fine ? 90 : 40, radial: 5 });
  });
  yield;
  const made = yield* welding(wood, { ...HIGH, mudTop: BOTTOM + 0.6, mudBottom: BOTTOM - 0.1, mud: 0.65, dust: 0.4 });
  made.traverse((o) => void (o instanceof THREE.Mesh && own.push(o.geometry)));
  group.add(made);
  yield;
  if (fine) {
    const plate = new THREE.Group();
    slab(plate, zinc(), 0.008, 0.1, 0.1, 0.004, 0, 0);
    bar(plate, zinc(), v3(0, 0, 0), v3(0.1, 0, 0), 0.0085, 7);
    cyl(plate, zinc(), 0.019, 0.03, 0.026, 0, 0, { axis: "x", seg: 6 });
    slab(plate, zinc(), 0.012, 0.024, 0.09, 0.034, 0, 0);
    const places = ties.map((p) => new THREE.Matrix4().makeRotationY(p.x > 0 ? 0 : Math.PI).setPosition(p));
    for (const m of repeat(yield* welding(plate), places, group)) own.push(m.geometry);
  }
  yield;

  /* Blankets, with lumber on them against the wind */
  const over = new THREE.Group();
  const cloth = blankets(W, top, fine);
  own.push(cloth.geometry);
  over.add(cloth);
  yield;
  const weights = new THREE.Group();
  const [near, far] = [column + 0.96, column - 0.96];
  for (const [z, x, w, turn] of [[near / 2, -W * 0.2, 0.42, 0.03], [near / 2 + 0.1, W * 0.24, 0.36, -0.04], [near + 0.02, 0.1, 0.5, 0.02], [far - 0.05, -0.2, 0.55, -0.02], [(far - long) / 2, W * 0.12, 0.6, 0.03]] as const)
    slab(weights, timber(), W * w, 0.038, 0.089, x, top + 0.1, z, turn);
  const held = yield* welding(weights, { ...HIGH, dust: 0.5 });
  held.traverse((o) => void (o instanceof THREE.Mesh && own.push(o.geometry)));
  over.add(held);
  group.add(over);
  return { group, cover: over, sensors, logger, dispose: () => own.forEach((g) => g.dispose()) };
}

/* ---------- The piers that stand already ---------- */

/** Finished piers: a round column 5.5 ft across, and on it a cap along x that narrows toward its ends, with four bearings. */
export function* piersInSteps(at: { x: number; z: number; ground: number; high: number }[], fine: boolean): Generator<void, THREE.Mesh> {
  const cast = new Cast();
  const tones = pours(6);
  const [half, reach, tall] = [BLOCK.across / 2, 5.7, 5.75 * FOOT];
  at.forEach(({ x, z, ground, high }, i) => {
    cast.mud(0).tone(...tones(i * 2)).round(x, z, half, ground - 1, high, fine ? 40 : 18);
    const [a, b, top, tip] = [z - half, z + half, high + tall, high + 0.85];
    cast.tone(...tones(i * 2 + 1));
    // Front and back in three pieces, as the underside slopes up to both ends.
    for (const [x0, x1, y0, y1] of [[-reach, -1.2, tip, high], [-1.2, 1.2, high, high], [1.2, reach, high, tip]] as const) {
      cast.quad("wall", [x + x0, y0, b], [x + x1, y1, b], [x + x1, top, b], [x + x0, top, b]);
      cast.quad("wall", [x + x1, y1, a], [x + x0, y0, a], [x + x0, top, a], [x + x1, top, a]);
      cast.quad("soffit", [x + x0, y0, a], [x + x1, y1, a], [x + x1, y1, b], [x + x0, y0, b]);
    }
    cast.quad("wall", [x + reach, tip, b], [x + reach, tip, a], [x + reach, top, a], [x + reach, top, b]);
    cast.quad("wall", [x - reach, tip, a], [x - reach, tip, b], [x - reach, top, b], [x - reach, top, a]);
    cast.quad("top", [x - reach, top, b], [x + reach, top, b], [x + reach, top, a], [x - reach, top, a]);
    for (let k = 0; k < 4; k++) cast.block(x - 4.6 + k * 2.8, top, z - 0.36, x - 3.8 + k * 2.8, top + 0.16, z + 0.36, "edge", "plain");
  });
  yield;
  // Their shade on the plain is worked out in `missouri.ts`, which reaches farther than the sun's shadow map does.
  const mesh = cast.mesh(new THREE.Group(), true);
  mesh.castShadow = false;
  return mesh;
}
