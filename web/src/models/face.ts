/**
 * A head as it shows under a hard hat, sculpted from measured ones: the means of the head-and-face survey of US
 * respirator users, 2,544 men and 1,453 women (Anthrotech for NIOSH, May 2004, table 8). Breadths, lengths, nose and
 * mouth are the survey's. How a cheek or a brow runs between two of its landmarks is ours.
 *
 * The skin is one grid: rings from the underside of the jaw to the crown, tipped forward along the jaw and level over the
 * ears, closer together where nose and mouth need it. Metres. The face looks along +z, with the root of the nose at
 * `ROOT`.
 */
import * as THREE from "three";
import { v3 } from "./kit";

/** Millimetres, table 8. */
const MEN = { jaw: 120.4, cheeks: 143.5, breadth: 153, length: 197.3, lips: 51.1, face: 122.7, root: 16.6, nose: 36.6, tip: 21.1, noseLong: 52, pupils: 64.5 };
const WOMEN: typeof MEN = { jaw: 110.1, cheeks: 135.1, breadth: 146.8, length: 187.5, lips: 48, face: 113.4, root: 16.3, nose: 33.2, tip: 19.8, noseLong: 48.2, pupils: 61.9 };
/** Height of the nose's root over the middle of the head, mm. */
const ROOT = 20;

export interface FaceLook {
  skin: string;
  woman?: boolean;
  hair?: string;
  /** 0 shaven, 1 a short beard. */
  beard?: number;
  /** No hat, so the hair goes over the top. */
  bare?: boolean;
}

const clamp = (x: number, a = 0, b = 1) => Math.min(b, Math.max(a, x));
const step = (a: number, b: number, x: number) => {
  const t = clamp((x - a) / (b - a));
  return t * t * (3 - 2 * t);
};
const bell = (x: number, wide: number) => Math.exp(-((x / wide) ** 2));

/** A ring: height at z = 0, how far it drops per mm forward (behind the ears it runs nearly level), front, back, half-width, where it is widest, and how square. */
type Ring = readonly [y: number, drop: number, front: number, back: number, half: number, widest: number, square: number];
/** For a man of the mean sizes. Others stretch them. */
const RINGS: readonly Ring[] = [
  [-72, 0.22, 46, -76, 40, -8, 2.1],
  [-68, 0.42, 70, -79, 53, -5, 2.05],
  [-61, 0.49, 81, -80, 58.8, -2, 2.05],
  [-53, 0.48, 86, -81, 60.2, 0, 2.1],
  [-43, 0.46, 87, -83, 61.8, 2, 2.15],
  [-33, 0.42, 85.5, -87, 64.5, 5, 2.2],
  [-24, 0.34, 88.5, -89, 67.5, 8, 2.25],
  [-14, 0.22, 89.5, -93, 68.6, 11, 2.3],
  [-4, 0.1, 87.5, -96, 69.6, 13, 2.35],
  [8, 0, 86, -98.5, 70.8, 6, 2.35],
  [20, 0, 89, -100, 74, 0, 2.35],
  [34, 0, 95.6, -100.7, 75.6, -6, 2.35],
  [52, 0, 95.6, -100.7, 76.5, -10, 2.3],
  [80, 0, 88, -96, 73, -10, 2.2],
  [105, 0, 66, -78, 57, -8, 2.1],
  [124, 0, 30, -44, 27, -7, 2],
];

/** The colors a head is painted with. */
type Paints = Record<"skin" | "hair" | "red" | "flush" | "stubble", THREE.Color>;
/** A part of a head before it is painted: its shape, and what gives point `i` its color. */
interface Part {
  shape: THREE.BufferGeometry;
  color(i: number, p: Paints, beard: number, into: THREE.Color): void;
}
/** Heads of one sex have one shape, and sculpting it takes far longer than painting it. */
const sculpted = new Map<string, Part[]>();

/** The skin and what is on it, as shapes with a color at every point. They share the points of all heads alike, so nobody may move them. */
export function sculptFace(o: FaceLook, fine: boolean): THREE.BufferGeometry[] {
  const [woman, bare] = [!!o.woman, !!o.bare];
  const key = `${woman} ${bare} ${fine}`;
  const parts = sculpted.get(key) ?? sculpt(woman, bare, fine);
  sculpted.set(key, parts);
  const skin = new THREE.Color(o.skin);
  const hair = new THREE.Color(o.hair ?? "#241a14");
  const paints: Paints = {
    skin,
    hair,
    red: skin.clone().multiply(new THREE.Color(0.86, 0.42, 0.4)),
    flush: skin.clone().multiply(new THREE.Color(1.1, 0.82, 0.78)),
    stubble: skin.clone().lerp(hair, 0.72),
  };
  const c = new THREE.Color();
  return parts.map(({ shape, color }) => {
    const n = shape.getAttribute("position").count;
    const tint = new Float32Array(n * 3);
    for (let i = 0; i < n; i++) {
      color(i, paints, o.beard ?? 0, c);
      c.toArray(tint, i * 3);
    }
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", shape.getAttribute("position"));
    g.setAttribute("normal", shape.getAttribute("normal"));
    g.setAttribute("color", new THREE.BufferAttribute(tint, 3));
    g.setIndex(shape.index);
    return g;
  });
}

/** What the paint of one point is made of: shares of the colors, and light. */
const LAYERS = 6;
function sculpt(woman: boolean, bare: boolean, fine: boolean): Part[] {
  const size = woman ? WOMEN : MEN;
  const [wideBy, longBy, faceBy] = [size.breadth / MEN.breadth, size.length / MEN.length, size.face / MEN.face];
  // Heights under the root of the nose go with the length of the face, breadths with what was measured at that height.
  const high = (y: number) => (y < ROOT ? ROOT + (y - ROOT) * faceBy : y);
  const broad = (y: number) => {
    const [jaw, cheeks] = [size.jaw / MEN.jaw, size.cheeks / MEN.cheeks];
    return y < -52 ? jaw : y < -4 ? jaw + ((cheeks - jaw) * (y + 52)) / 48 : y < 34 ? cheeks + ((wideBy - cheeks) * (y + 4)) / 38 : wideBy;
  };
  const ringAt = (t: number): number[] => {
    // A smooth run through the rings.
    const i = Math.min(RINGS.length - 2, Math.floor(t));
    const f = t - i;
    const pick = (k: number) => RINGS[Math.min(RINGS.length - 1, Math.max(0, k))]!;
    return RINGS[0]!.map((_, q) => {
      const [a, b, c, d] = [pick(i - 1)[q]!, pick(i)[q]!, pick(i + 1)[q]!, pick(i + 2)[q]!];
      return 0.5 * (2 * b + (c - a) * f + (2 * a - 5 * b + 4 * c - d) * f * f + (3 * b - a - 3 * c + d) * f ** 3);
    });
  };
  const mouth = -53.5;
  const under = ROOT - size.noseLong / faceBy;
  const tipAt = under + 8.5;

  /** What stands out from the plain head at a place of the front, mm, by its distance from the middle and its height. */
  const relief = (x: number, y: number): number => {
    const s = Math.abs(x);
    let h = 0;
    // The bridge rises from the root to the tip, and turns back under it.
    if (y < ROOT + 6 && y > under - 4) {
      const t = clamp((ROOT - y) / (ROOT - tipAt));
      const rise = size.tip * (0.1 + 0.9 * t ** 1.25) * step(under - 1.5, tipAt + 0.5, y) * step(ROOT + 7, ROOT - 4, y);
      const w = size.root * 0.52 + (size.nose * 0.3 - size.root * 0.52) * t ** 2;
      h += rise * Math.exp(-(Math.abs(x / w) ** 2.3));
      // Wings.
      h += 9.5 * bell(s - size.nose * 0.34, 5.2) * bell(y - under - 6, 5.4) * (1 - 0.5 * bell(x, 5));
    }
    h += 3.2 * bell(s - 22, 17) * bell(y - 32, 6.5);
    h -= 8.5 * bell(s - size.pupils / 2, 14) * bell(y - 13, 8.5);
    h += 4.5 * bell(s - size.pupils / 2, 9) * bell(y - 12, 5);
    h += 3.6 * bell(s - 49, 14) * bell(y + 9, 10);
    h -= 3.4 * bell(s - 47, 13) * bell(y + 44, 15);
    // The fold from the nose's wing to the corner of the mouth, and the groove over the lip.
    h -= 1.5 * bell(s - (21 + (under - y) * 0.45), 3.6) * step(mouth - 6, mouth + 8, y) * step(under + 9, under - 2, y);
    h -= 1.1 * bell(x, 3.2) * bell(y - (under - 8), 5);
    const lip = (half: number) => Math.sqrt(Math.max(0, 1 - (x / half) ** 2));
    const half = size.lips / 2;
    const bow = 0.9 * bell(s - 5, 4) - 0.6 * bell(x, 3);
    h += (woman ? 4.6 : 3.7) * lip(half) * bell(y - (mouth + 3.7 + bow), 3.4);
    h += (woman ? 5.4 : 4.6) * lip(half * 0.9) * bell(y - (mouth - 4.8), 4);
    h -= 3.6 * lip(half * 1.04) ** 0.5 * bell(y - mouth, 1.7);
    h -= 2.2 * bell(x, 21) * bell(y + 70, 6);
    h += (woman ? 1.8 : 3) * bell(x, 17) * bell(y + 88, 11);
    return h;
  };

  /* The grid: heights as places between the rings, closer round nose and mouth; and angles, closer in front. */
  const places: number[] = [];
  const spacing = (t: number) => (t < 2 ? 0.34 : t < 8.3 ? 0.17 : t < 11 ? 0.26 : 0.6) * (fine ? 1 : 2.6);
  for (let t = 0; t < RINGS.length - 1; t += spacing(t)) places.push(t);
  places.push(RINGS.length - 1);
  const across = fine ? 56 : 22;
  const angles = Array.from({ length: across }, (_, k) => {
    const u = (k / across) * 2 - 1;
    return Math.PI * (0.42 * u + 0.58 * u * u * u);
  });

  const pos: number[] = [];
  const layers: number[] = [];
  // Left and right are alike, so half of each ring is worked out, from behind round to the nose, and the rest mirrored.
  const half = across / 2;
  for (const t of places) {
    const from = pos.length;
    const [y0, drop, front, back, broadest, widest, square] = ringAt(t) as [number, number, number, number, number, number, number];
    for (const a of angles.slice(0, half + 1)) {
      const [c, s] = [Math.cos(a), Math.sin(a)];
      const e = 2 / square;
      const deep = widest + (c > 0 ? front - widest : widest - back) * Math.sign(c) * Math.abs(c) ** e;
      const y = y0 - drop * (deep > 0 ? deep : 0.18 * deep);
      let x = broadest * Math.sign(s) * Math.abs(s) ** e * broad(y);
      let z = deep * longBy;
      // What stands out lies on the front of the head only.
      const facing = step(1.45, 1.05, Math.abs(a));
      const h = facing ? relief(x, y) * facing : 0;
      z += h * (0.35 + 0.65 * c);
      x += h * 0.45 * s;

      // Hair: from the temple down before the ear, and down the nape.
      const side = Math.abs(a);
      const growth = step(1.24, 1.3, side) * step(side > 1.8 ? -58 : -10, side > 1.8 ? -46 : -3, y) + (bare ? step(70 + 5 * Math.cos(a * 2.5), 77 + 5 * Math.cos(a * 2.5), y) : step(56, 64, y) * step(0.9, 1.1, side));
      const mane = clamp(growth);
      const thick = mane * (bare && y > 30 ? 2.5 + 5 * step(30, 90, y) : y > 40 ? 1 : 2.4 * step(-58, -30, y) + 0.6 * Math.sin(a * 31 + y * 0.4) * Math.sin(a * 13 - y * 0.23));
      x += thick * s;
      z += thick * c;

      const S = Math.abs(x);
      const flushed = 0.5 * facing * (bell(S - 40, 16) * bell(y + 18, 14) + bell(x, 13) * bell(y - tipAt, 9));
      const jaw = step(-34, -46, y + 0.24 * Math.max(0, S - 28)) + 0.85 * bell(x, 22) * bell(y - (under - 9), 5);
      const bearded = clamp(jaw) * step(1.62, 1.4, side);
      // Red to where the lips turn over, and nothing at the corners.
      const full = Math.sqrt(Math.max(0, 1 - (S / (size.lips / 2)) ** 2));
      const lips = facing * step(0.05, 0.3, full) * step(mouth - 2 - 8.6 * full, mouth - 8 * full, y) * step(mouth + 2 + 6.6 * full, mouth + 5.4 * full, y);
      const brow = 0.8 * facing * bell(y - (30 + 2.4 * Math.sin(clamp((S - 12) / 36) * Math.PI)), woman ? 2.1 : 3.1) * step(9, 15, S) * step(50, 42, S);
      // Light that hollows keep out.
      let shade = 1;
      shade *= 1 - 0.34 * facing * bell(S - size.pupils / 2, 15) * bell(y - 14, 9);
      shade *= 1 - 0.6 * facing * bell(y - mouth, 1.6) * step(1.04, 0.94, S / (size.lips / 2));
      shade *= 1 - 0.45 * facing * bell(y - (under - 1), 3.4) * bell(x, 15);
      shade *= 1 - 0.55 * facing * bell(S - 6.4, 2.6) * bell(y - (under + 1.2), 2.4);
      shade *= 1 - 0.2 * facing * bell(y + 70, 5) * bell(x, 18);
      shade *= 1 - 0.45 * step(2.2, 0.4, t);
      if (!bare) shade *= 1 - 0.3 * step(38, 52, y);

      pos.push(x / 1000, high(y) / 1000, z / 1000);
      layers.push(flushed, bearded, (woman ? 0.85 : 0.6) * lips, brow, shade, mane);
    }
    for (let k = half - 1; k > 0; k--) {
      const i = from + k * 3;
      pos.push(-pos[i]!, pos[i + 1]!, pos[i + 2]!);
      for (let n = 0; n < LAYERS; n++) layers.push(layers[(i / 3) * LAYERS + n]!);
    }
  }
  const rows = places.length;
  const index: number[] = [];
  const at = (r: number, k: number) => r * across + ((k + across) % across);
  for (let r = 0; r + 1 < rows; r++) for (let k = 0; k < across; k++) index.push(at(r, k), at(r, k + 1), at(r + 1, k + 1), at(r, k), at(r + 1, k + 1), at(r + 1, k));
  // Closed inside the neck and at the crown.
  for (const [r, up] of [[0, false], [rows - 1, true]] as const) {
    const n = pos.length / 3;
    const sum = v3();
    for (let k = 0; k < across; k++) sum.add(v3().fromArray(pos, at(r, k) * 3));
    sum.divideScalar(across);
    pos.push(sum.x, sum.y + (up ? 0.006 : 0), sum.z);
    layers.push(...layers.slice(at(r, 0) * LAYERS, (at(r, 0) + 1) * LAYERS));
    for (let k = 0; k < across; k++) index.push(n, ...(up ? [at(r, k), at(r, k + 1)] : [at(r, k + 1), at(r, k)]));
  }
  const out: Part[] = [{
    shape: shapeOf(pos, index),
    color(i, p, beard, into) {
      const o = i * LAYERS;
      into.copy(p.skin).lerp(p.flush, layers[o]!).lerp(p.stubble, layers[o + 1]! * beard).lerp(p.red, layers[o + 2]!).lerp(p.hair, layers[o + 3]!);
      into.multiplyScalar(layers[o + 4]!).lerp(p.hair, layers[o + 5]!);
    },
  }];
  for (const s of [1, -1] as const) out.push(ear(s, (size.cheeks / 2 + 6.5) / 1000, fine));
  if (woman) out.push(knot());
  return out;
}
function shapeOf(p: number[], i: number[]) {
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(p, 3));
  g.setIndex(i);
  g.computeVertexNormals();
  return g;
}
/** A part in one of the paints, with light of its own at every point. */
const lit = (paint: keyof Paints, p: number[], light: number[], i: number[]): Part => ({ shape: shapeOf(p, i), color: (k, paints, _, into) => void into.copy(paints[paint]).multiplyScalar(light[k]!) });

/** An ear 63 mm high: a rim rolled over, a bowl inside it, and a lobe, standing off the head by 22 degrees. */
function ear(s: 1 | -1, off: number, fine: boolean): Part {
  const round = fine ? 20 : 8;
  // Distance from the middle, height over the ear's plane in mm, and light, from the bowl over the rim to behind.
  const profile = [[0, -5, 0.45], [0.36, -4, 0.55], [0.56, 1, 0.8], [0.7, 0.4, 0.72], [0.86, 3.4, 1.02], [1, 2.2, 1.05], [0.98, -1.5, 0.8], [0.6, -9, 0.6]] as const;
  const turn = new THREE.Matrix4().compose(v3(s * off, -0.004, -0.014), new THREE.Quaternion().setFromEuler(new THREE.Euler(-0.18, s * (Math.PI / 2 - 0.38), 0, "YXZ")), v3(1, 1, 1));
  const [p, c, i]: [number[], number[], number[]] = [[], [], []];
  for (const [r, h, light] of profile)
    for (let k = 0; k < round; k++) {
      const a = (k / round) * Math.PI * 2;
      const [x, y] = [Math.cos(a), Math.sin(a)];
      // Broad above, narrow at the lobe.
      const wide = 16.5 * (0.78 + 0.3 * y);
      const rim = y < -0.55 ? 0.4 : 1;
      p.push(...v3((x * r * wide) / 1000, (y * r * 31.5) / 1000, (h > 0 ? h * rim : h) / 1000).applyMatrix4(turn).toArray());
      c.push(light);
    }
  for (let r = 0; r + 1 < profile.length; r++) for (let k = 0; k < round; k++) {
    const [a, b, d, e] = [r * round + k, r * round + ((k + 1) % round), (r + 1) * round + ((k + 1) % round), (r + 1) * round + k];
    i.push(a, e, d, a, d, b);
  }
  return lit("flush", p, c, i);
}

/** Long hair, tied low so that the hat sits. */
function knot(): Part {
  const ball = new THREE.SphereGeometry(1, 18, 12);
  const at = ball.getAttribute("position");
  const [p, c]: [number[], number[]] = [[], []];
  for (let k = 0; k < at.count; k++) {
    const [x, y, z] = [at.getX(k), at.getY(k), at.getZ(k)];
    // Strands wound round it.
    const a = Math.atan2(y, x);
    const strand = 1 + 0.05 * Math.sin(a * 5 + z * 7);
    p.push(x * 0.03 * strand, -0.036 + y * 0.027 * strand, -0.099 + z * 0.021);
    c.push(0.8 + 0.5 * (strand - 0.95) * 10 * 0.5);
  }
  return lit("hair", p, c, [...ball.index!.array]);
}

/** Safety glasses: one lens wrapped round the face, cut out for the nose, and two temples to the ears. */
export function safetyGlasses(fine: boolean, woman = false): { lens: THREE.BufferGeometry; frame: THREE.BufferGeometry[] } {
  const [n, rows] = fine ? [28, 7] : [8, 2];
  const half = woman ? 0.069 : 0.0735;
  const pos: number[] = [];
  const index: number[] = [];
  const at = (u: number, v: number, lift: number) => {
    const a = u * 1.22;
    const [top, low] = [0.0325 - 0.007 * u ** 4, -0.0095 + 0.0135 * Math.exp(-((u / 0.115) ** 2)) + 0.012 * Math.abs(u) ** 3];
    const y = low + (top - low) * v;
    // Curved across, and a little from top to bottom.
    const bulge = 0.0035 * (1 - (2 * v - 1) ** 2);
    return v3((half + bulge * 0.4 + lift) * (Math.sin(a) / Math.sin(1.22)), y, 0.041 + (0.0635 + bulge + lift) * ((Math.cos(a) - Math.cos(1.22)) / (1 - Math.cos(1.22))) + 0.004 * (v - 0.5));
  };
  const sides = [0.0012, -0.0006];
  sides.forEach((lift) => {
    for (let r = 0; r <= rows; r++) for (let k = 0; k <= n; k++) pos.push(...at((k / n) * 2 - 1, r / rows, lift).toArray());
  });
  const one = (n + 1) * (rows + 1);
  const id = (side: number, r: number, k: number) => side * one + r * (n + 1) + k;
  for (let r = 0; r < rows; r++) for (let k = 0; k < n; k++) {
    index.push(id(0, r, k), id(0, r, k + 1), id(0, r + 1, k + 1), id(0, r, k), id(0, r + 1, k + 1), id(0, r + 1, k));
    index.push(id(1, r, k), id(1, r + 1, k + 1), id(1, r, k + 1), id(1, r, k), id(1, r + 1, k), id(1, r + 1, k + 1));
  }
  for (let k = 0; k < n; k++) for (const [r, f] of [[0, 1], [rows, -1]] as const) {
    const [a, b, c, d] = [id(0, r, k), id(0, r, k + 1), id(1, r, k + 1), id(1, r, k)];
    index.push(...(f > 0 ? [a, d, c, a, c, b] : [a, c, d, a, b, c]));
  }
  const lens = new THREE.BufferGeometry();
  lens.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  lens.setIndex(index);
  lens.computeVertexNormals();
  const frame = [1, -1].map((s) => {
    const g = new THREE.BoxGeometry(0.0026, 0.0085, 0.058, 1, 1, 3);
    const p = g.getAttribute("position");
    // From the lens's end back to the ear, and down behind it.
    for (let k = 0; k < p.count; k++) {
      const t = 0.5 - p.getZ(k) / 0.058;
      p.setXYZ(k, s * (half + 0.0012 + 0.003 * t) + p.getX(k), 0.0155 + p.getY(k) * (1 - 0.35 * t) - 0.005 * t * t, 0.044 - t * 0.054);
    }
    g.computeVertexNormals();
    return g;
  });
  return { lens, frame };
}
