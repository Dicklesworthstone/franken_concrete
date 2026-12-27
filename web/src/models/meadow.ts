/**
 * What grows on open land near the camera: tufts of blades, and beside a road the grass and flowers that no mower gets to.
 * Metres, y up.
 *
 * Sizes. Tall fescue: stalks of 0.45 to 1.2 m (Texas A&M), seed heads of 10 to 35 cm (US Forest Service). Oxeye daisy: 0.3 to
 * 1 m high (Tennessee Invasive Plant Council), heads up to 5 cm across (University of Tennessee). Queen Anne's lace: up to
 * 1 m high (Tennessee Invasive Plant Council), umbels of 8 to 15 cm (NC State). Red clover: 30 to 90 cm high (Purdue), heads
 * of 1.3 to 2.5 cm (Missouri Department of Conservation). Common ragweed: up to 3 feet high, its leaves up to 8 inches long
 * and cut into many narrow parts (University of Maine). Curly dock: 2 to 5 feet high (University of California), its leaves 6
 * to 12 inches long and up to 2.5 inches wide (Cornell). Which of them stands where is ours.
 */
import * as THREE from "three";
import { lerp, Noise3, rng, smoothstep } from "./maths";
import { paper } from "./paper";
import type { Tracks } from "./scenery";

export interface Meadow {
  mesh: THREE.Mesh;
  /** Lays the patch round a place, and lets the wind through it for `dt` seconds. The tufts stay where they stand. */
  step(x: number, z: number, dt: number): void;
}
/** One plant: corners, their colors, and triangles. Its root is at 0. */
interface Plant {
  at: number[];
  colors: number[];
  index: number[];
}
export interface Patch {
  /** The patch goes round again after this many metres. */
  side?: number;
  /** One plant at each of these places, and no patch that goes along. It is to be stepped at 0, 0 then. */
  places?: readonly (readonly [x: number, z: number])[];
  y?: number;
  bare?: Tracks;
  wind?: readonly [number, number];
  /** How well a plant does at the place `mP`, 0 to 1. In GLSL. */
  thick?: string;
  /** How high the ground is there over `y`, m. In GLSL. */
  rise?: string;
  /** Where along x a plant stands by `spot.x`, 0 to 1, for a strip along z that the camera doesn't take along. In GLSL. */
  band?: string;
  /** How much smaller and larger than usual the plants get, as a part of their size. */
  differ?: number;
  /** How far the wind bends them, against a tuft of grass. */
  limp?: number;
  name?: string;
}

/**
 * Many copies of one plant on a square patch that goes along with the camera. Every one has its own place in the world: one
 * that falls out behind comes back in front, on the spot that is due there. None grow on `bare` ground.
 */
export function sown({ at, colors, index }: Plant, many: number, { places, side = places ? 3.2 * Math.max(1, ...places.map(([x, z]) => Math.hypot(x, z))) : 64, y = 0, bare, wind = [0.8, 0.6], thick, rise, band, differ = 0.45, limp = 1, name = "meadow" }: Patch, r: () => number): Meadow {
  const count = places?.length ?? many;
  const g = new THREE.InstancedBufferGeometry();
  const n = at.length / 3;
  g.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute(Array.from({ length: n * 3 }, (_, i) => (i % 3 === 1 ? 1 : 0)), 3));
  g.setAttribute("color", new THREE.Float32BufferAttribute(colors, 3));
  g.setIndex(index);
  g.setAttribute("spot", new THREE.InstancedBufferAttribute(Float32Array.from({ length: count * 4 }, (_, i) => (places && i % 4 < 2 ? (places[i >> 2]![i % 4]! / side + 1) % 1 : r())), 4));
  g.instanceCount = count;
  const uniforms = {
    mAt: { value: new THREE.Vector4(0, 0, side, 0) },
    mWind: { value: new THREE.Vector2(...wind) },
    mPlan: { value: bare?.picture ?? null },
    mArea: { value: new THREE.Vector3(bare?.at[0], bare?.at[1], bare?.side) },
  };
  const m = new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.85, side: THREE.DoubleSide });
  const off = band ? "vec2(0.0, (fract(spot.y - mAt.y / mAt.z + 0.5) - 0.5) * mAt.z)" : "(fract(spot.xy - mAt.xy / mAt.z + 0.5) - 0.5) * mAt.z";
  m.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, uniforms);
    s.vertexShader = s.vertexShader
      .replace("#include <common>", "#include <common>\nattribute vec4 spot;\nuniform vec4 mAt;\nuniform vec2 mWind;\nuniform vec3 mArea;\nuniform sampler2D mPlan;")
      .replace(
        "#include <begin_vertex>",
        `vec2 mOff = ${off};
vec2 mP = ${band ? `vec2(${band}, mAt.y + mOff.y)` : "mAt.xy + mOff"};
float mSize = (${(1 - differ).toFixed(3)} + ${(2 * differ).toFixed(3)} * spot.w) * (1.0 - smoothstep(0.34, 0.5, length(mOff) / mAt.z));
${bare ? "vec4 mGone = texture2D(mPlan, (mP - mArea.xy) / mArea.z + 0.5);\nmSize *= 1.0 - smoothstep(0.12, 0.4, max(mGone.r, mGone.g));" : ""}
${thick ? `mSize *= ${thick};` : ""}
float mTurn = spot.z * 6.2832;
vec3 transformed = position * mSize;
transformed.xz = mat2(cos(mTurn), sin(mTurn), -sin(mTurn), cos(mTurn)) * transformed.xz;
float mGust = 0.5 + 0.5 * sin(mAt.w * 1.9 - dot(mP, mWind) * 0.42 + spot.z * 1.3) + 0.35 * sin(mAt.w * 5.1 + spot.w * 6.0);
transformed.xz += mWind * mGust * transformed.y * transformed.y * ${(1.6 * limp).toFixed(3)};
transformed.xz += mP;
${rise ? `transformed.y += ${rise};` : ""}`,
      )
      .replace("#include <color_vertex>", "#include <color_vertex>\nvColor.rgb *= mix(vec3(0.82, 0.92, 0.8), vec3(1.22, 1.1, 0.92), spot.w);");
    // Lit from above on both sides, like the lawn it stands on.
    s.fragmentShader = s.fragmentShader.replace("#include <normal_fragment_begin>", THREE.ShaderChunk.normal_fragment_begin.replace("normal *= faceDirection;", ""));
  };
  m.customProgramCacheKey = () => `meadow ${!!bare} ${thick} ${rise} ${band} ${differ} ${limp}`;
  const mesh = new THREE.Mesh(g, m);
  mesh.name = name;
  mesh.position.y = y;
  mesh.frustumCulled = false;
  mesh.receiveShadow = true;
  return {
    mesh,
    step(x, z, dt) {
      const v = uniforms.mAt.value;
      v.set(x, z, side, v.w + dt);
    },
  };
}

/**
 * Has patches lie `ahead` metres before the camera, wherever it goes. They are laid there as the first of them is drawn, so
 * they are right in a single picture too. What comes back moves the wind on by some seconds.
 */
export function underfoot(grown: Meadow[], ahead: number): (seconds: number) => void {
  let blown = 0;
  const [to, at] = [new THREE.Vector3(), new THREE.Vector3()];
  const { mesh } = grown[0]!;
  mesh.renderOrder = -1;
  mesh.onBeforeRender = (_, __, camera) => {
    camera.getWorldDirection(to);
    at.setFromMatrixPosition(mesh.matrixWorld);
    const flat = Math.hypot(to.x, to.z) || 1;
    for (const g of grown) g.step(camera.position.x + (to.x / flat) * ahead - at.x, camera.position.z + (to.z / flat) * ahead - at.z, blown);
    blown = 0;
  };
  return (seconds) => void (blown += seconds);
}

/** Blades of grass in tufts, `tall` metres long. Seen from afar, `broad` ones stand for the many that a tuft really has. */
export function meadow({ tufts = 20000, tall = 0.17, blades = 8, broad = 1, ...patch }: Patch & { tufts?: number; tall?: number; blades?: number; broad?: number } = {}): Meadow {
  const r = rng(83);
  const [at, colors, index]: [number[], number[], number[]] = [[], [], []];
  const [root, tip, straw, c] = [new THREE.Color("#3d4622"), new THREE.Color("#7f8c43"), new THREE.Color("#a99c5a"), new THREE.Color()];
  for (let i = 0; i < blades; i++) {
    const [a, from, long, lean, half] = [r() * Math.PI * 2, 0.09 * Math.sqrt(r() * (blades / 8)), lerp(0.55, 1.2, r()), lerp(0.2, 0.9, r()), broad * lerp(0.004, 0.0075, r())];
    const [dx, dz] = [Math.cos(a), Math.sin(a)];
    const dry = r() < 0.2 ? 0.8 : 0.2 * r();
    const start = at.length / 3;
    for (const [t, w] of [[0, 1], [0.55, 0.8], [1, 0]] as const) {
      const out = from + long * lean * t * t * tall;
      c.copy(root).lerp(tip, smoothstep(0, 0.6, t)).lerp(straw, dry * t);
      for (const q of w ? [-1, 1] : [0]) {
        at.push(dx * out - dz * half * w * q, long * tall * t * (1 - 0.3 * lean * t), dz * out + dx * half * w * q);
        colors.push(c.r, c.g, c.b);
      }
    }
    index.push(start, start + 1, start + 3, start, start + 3, start + 2, start + 2, start + 3, start + 4);
  }
  return sown({ at, colors, index }, tufts, patch, r);
}

/**
 * Places along the frayed edge of worn ground, where no wheel goes and no mower gets to, `apart` metres from one another in
 * the clumps that they stand in.
 */
export function fringe({ picture, at, side }: Tracks, apart: number, seed: number): [x: number, z: number][] {
  const n = 384;
  const brush = paper(n, n).getContext("2d", { willReadFrequently: true }) as CanvasRenderingContext2D;
  brush.drawImage(picture.image as CanvasImageSource, 0, 0, n, n);
  const { data } = brush.getImageData(0, 0, n, n);
  const [r, noise, cell] = [rng(seed), new Noise3(seed), side / n];
  const out: [number, number][] = [];
  for (let i = 0; i < n * n; i++) {
    const [worn, ruts] = [Math.max(data[i * 4]!, data[i * 4 + 1]!) / 255, data[i * 4 + 2]! / 255];
    if (worn < 0.06 || worn > 0.5 || ruts > 0.08) continue;
    const [x, z] = [at[0] + ((i % n) + r()) * cell - side / 2, at[1] + (Math.floor(i / n) + r()) * cell - side / 2];
    if (r() < (cell / apart) ** 2 * smoothstep(-0.2, 0.16, noise.noise(x / 6, 3, z / 6))) out.push([x, z]);
  }
  return out;
}

export type Herb = "fescue" | "daisy" | "lace" | "clover" | "ragweed" | "dock";
/** One plant in full height, a few stalks from one root. */
function herb(kind: Herb, r: () => number): Plant {
  const [at, colors, index]: [number[], number[], number[]] = [[], [], []];
  const paint = (color: string) => new THREE.Color(color);
  const corner = (x: number, y: number, z: number, c: THREE.Color, k = 1) => {
    at.push(x, y, z);
    colors.push(c.r * k, c.g * k, c.b * k);
    return at.length / 3 - 1;
  };
  /** A stalk as a strip of leaf that leans over: how wide at its foot, and the point it ends in with its heading there. */
  const stalk = (x: number, z: number, a: number, high: number, lean: number, half: number, foot: THREE.Color, head: THREE.Color, from = 0) => {
    const [dx, dz] = [Math.cos(a), Math.sin(a)];
    const end = (t: number): [number, number, number] => [x + dx * lean * high * t * t, from + high * t, z + dz * lean * high * t * t];
    let last: [number, number] | undefined;
    for (const t of [0, 0.5, 1]) {
      const [px, py, pz] = end(t);
      const w = half * (1 - 0.45 * t);
      const c = foot.clone().lerp(head, t);
      if (t === 1) {
        index.push(...last!, corner(px, py, pz, c));
        break;
      }
      const now: [number, number] = [corner(px - dz * w, py, pz + dx * w, c), corner(px + dz * w, py, pz - dx * w, c)];
      if (last) index.push(last[0], last[1], now[1], last[0], now[1], now[0]);
      last = now;
    }
    return { tip: end(1), dx, dz, end };
  };
  /** A round flower that looks up, tilted a little: `rim` metres from its middle, whose color can be another. */
  const disc = ([x, y, z]: readonly [number, number, number], rim: number, n: number, edge: THREE.Color, middle: THREE.Color, up: number, a: number, tilt: number) => {
    const centre = corner(x, y + up, z, middle);
    const first = at.length / 3;
    for (let i = 0; i < n; i++) {
      const b = (i / n) * Math.PI * 2;
      const [u, v] = [Math.cos(b) * rim, Math.sin(b) * rim];
      corner(x + u, y + Math.cos(b - a) * rim * tilt, z + v, edge, i % 2 ? 0.86 : 1);
    }
    for (let i = 0; i < n; i++) index.push(centre, first + i, first + ((i + 1) % n));
  };
  /** A leaf from one point outwards, that rises a little and then hangs: its outline as shares of its length and half its width. */
  const leaf = ([x, y, z]: readonly [number, number, number], a: number, long: number, half: number, rise: number, green: THREE.Color, outline: readonly (readonly [t: number, w: number])[]) => {
    const [dx, dz] = [Math.cos(a), Math.sin(a)];
    const point = (t: number): [number, number, number] => [x + dx * long * t, y + long * (rise * t - 0.75 * t * t), z + dz * long * t];
    let last = corner(x, y, z, green, 0.7);
    for (const [t, w] of outline) {
      const [px, py, pz] = point(t);
      const mid = corner(px, py, pz, green, 0.8 + 0.3 * t);
      // Its two halves stand up from the rib between them, so they never catch the same light.
      const [p, q] = [-1, 1].map((s) => corner(px - dx * long * 0.06 - dz * half * w * s, py + half * w * 0.3, pz - dz * long * 0.06 + dx * half * w * s, green, s < 0 ? 1.12 : 0.9)) as [number, number];
      index.push(last, mid, p, last, q, mid);
      last = mid;
    }
  };
  const [stem, pale] = [paint("#4a5a2a"), paint("#8b8f4e")];
  if (kind === "ragweed") {
    const [green, young] = [paint("#566a30"), paint("#788b48")];
    // Lobes on both sides of the rib, each narrower than the gap to the next.
    const lobes = [[0.36, 0.85], [0.68, 1], [1, 0.14]] as const;
    for (const [foot, a, high, lean] of [[0, 0.4, 0.74, 0.06], [0.16, 2.6, 0.46, 0.5], [0.22, 4.9, 0.4, 0.55]] as const) {
      const { end } = stalk(0, 0, a, high, lean, 0.004, stem, green, foot);
      for (let i = 0; i < 4; i++) {
        const t = 0.26 + 0.24 * i;
        const long = lerp(0.2, 0.08, t) * lerp(0.85, 1.15, r());
        for (const s of [0, Math.PI]) leaf(end(t), a + i * 1.57 + s + 0.5 * (r() - 0.5), long, long * 0.42, lerp(0.35, 0.8, r()), green.clone().lerp(young, t), lobes);
      }
    }
  } else if (kind === "dock") {
    const [green, rust, brown] = [paint("#50693a"), paint("#75523a"), paint("#54402c")];
    const blade = [[0.25, 0.8], [0.6, 1], [1, 0.1]] as const;
    for (let i = 0; i < 7; i++) leaf([0, 0.02, 0], i * 0.9 + 0.5 * r(), lerp(0.18, 0.3, r()), lerp(0.022, 0.031, r()), lerp(0.6, 1.3, r()), green, blade);
    for (let i = 0; i < 2; i++) {
      const [a, high] = [r() * 6.28, lerp(0.7, 1.05, r())];
      const { end } = stalk(0, 0, a, high, lerp(0.05, 0.16, r()), 0.0045, stem, brown);
      for (const t of [0.2, 0.34]) leaf(end(t), a + 9 * t, 0.15, 0.018, 0.7, green, blade);
      // Seeds stand in whorls close round the upper half of the stalk and round a few short branches.
      for (const [from, to, w] of [[0.5, 0.78, 0.021], [0.7, 1.02, 0.017]] as const) {
        const [low, middle, top] = [end(from), end((from + to) / 2), end(to)];
        for (const b of [0, 1.05, 2.09]) {
          const [ux, uz] = [Math.cos(b) * w, Math.sin(b) * w];
          const [p, q, s, u] = [corner(...low, brown), corner(middle[0] - ux, middle[1], middle[2] - uz, rust), corner(middle[0] + ux, middle[1], middle[2] + uz, rust, 0.82), corner(...top, brown, 1.2)];
          index.push(p, q, s, q, u, s);
        }
      }
    }
  } else if (kind === "fescue") {
    const [ripe, dull] = [paint("#b7a06a"), paint("#8f8455")];
    for (let i = 0; i < 4; i++) {
      const [a, high, lean] = [r() * 6.28, lerp(0.62, 1.05, r()), lerp(0.08, 0.3, r())];
      const { end, dx, dz } = stalk(0.07 * (r() - 0.5), 0.07 * (r() - 0.5), a, high, lean, 0.0024, stem, pale);
      // The seed head: a narrow kite in the plane of the stalk's lean and one across it, nodding at its tip.
      const long = lerp(0.14, 0.26, r());
      const [foot, wide, tip] = [end(1 - (0.5 * long) / high), end(1), end(1 + (0.5 * long) / high)];
      for (const [ux, uz] of [[dx, dz], [-dz, dx]] as const) {
        const w = 0.0075;
        const [p, q, s, t] = [corner(...foot, dull), corner(wide[0] - ux * w, wide[1], wide[2] - uz * w, ripe), corner(wide[0] + ux * w, wide[1], wide[2] + uz * w, ripe, 0.85), corner(tip[0] + dx * 0.02, tip[1] - 0.02, tip[2] + dz * 0.02, ripe)];
        index.push(p, q, s, q, t, s);
      }
    }
  } else if (kind === "daisy") {
    const [white, cream, yolk] = [paint("#f1efe6"), paint("#e6e2cf"), paint("#d9a21c")];
    for (let i = 0; i < 3; i++) {
      const a = r() * 6.28;
      const { tip } = stalk(0.09 * (r() - 0.5), 0.09 * (r() - 0.5), a, lerp(0.36, 0.66, r()), lerp(0.05, 0.28, r()), 0.0022, stem, stem);
      const tilt = lerp(0.1, 0.5, r());
      disc(tip, lerp(0.017, 0.0205, r()), 8, white, cream, 0.001, a, tilt);
      disc([tip[0], tip[1] + 0.004, tip[2]], 0.0075, 4, yolk, yolk, 0.003, a, tilt);
    }
  } else if (kind === "lace") {
    const [white, green] = [paint("#ecebe0"), paint("#c9d0b2")];
    const { end } = stalk(0, 0, 0, 0.88, 0.05, 0.0034, stem, stem);
    disc(end(1), 0.056, 10, white, green, -0.004, 1, 0.12);
    for (const [t, a, high] of [[0.45, 1.4, 0.32], [0.6, 3.9, 0.25]] as const) {
      const [x, y, z] = end(t);
      const side = stalk(x, z, a, high, 0.55, 0.0024, stem, stem, y);
      disc(side.tip, lerp(0.034, 0.046, r()), 8, white, green, -0.003, a, 0.25);
    }
  } else {
    const [rose, deep, leaf] = [paint("#b0608f"), paint("#8c4470"), paint("#4f6b33")];
    for (let i = 0; i < 4; i++) {
      const a = r() * 6.28;
      const { tip: [x, y, z], end } = stalk(0.12 * (r() - 0.5), 0.12 * (r() - 0.5), a, lerp(0.4, 0.62, r()), lerp(0.1, 0.4, r()), 0.002, stem, stem);
      const w = 0.0102;
      const [low, top] = [corner(x, y - 0.9 * w, z, deep), corner(x, y + 1.1 * w, z, rose, 1.15)];
      const ring = [0, 1, 2, 3, 4].map((k) => corner(x + Math.cos(k * 1.257) * w, y, z + Math.sin(k * 1.257) * w, rose, k % 2 ? 0.85 : 1));
      ring.forEach((p, k) => index.push(low, p, ring[(k + 1) % 5]!, top, ring[(k + 1) % 5]!, p));
      // Three leaflets halfway up.
      const [lx, ly, lz] = end(0.55);
      for (let k = 0; k < 3; k++) {
        const b = a + k * 2.09;
        const [c, s] = [Math.cos(b), Math.sin(b)];
        index.push(corner(lx, ly, lz, leaf), corner(lx + c * 0.03 - s * 0.012, ly + 0.004, lz + s * 0.03 + c * 0.012, leaf, 1.15), corner(lx + c * 0.03 + s * 0.012, ly + 0.004, lz + s * 0.03 - c * 0.012, leaf));
      }
    }
  }
  return { at, colors, index };
}
/** Stalks of one kind, `count` plants to a patch. */
export const stalks = (kind: Herb, count: number, patch: Patch): Meadow => {
  const r = rng(97 + kind.length);
  return sown(herb(kind, r), count, { differ: 0.22, limp: 0.16, name: kind, ...patch }, r);
};
