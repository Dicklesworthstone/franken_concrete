/**
 * A compression testing machine for concrete, 400,000 lbf (1,780 kN), with the 4 by 8 in cylinders it breaks, and the
 * curing tank and shelves they come from.
 *
 * It keeps the published size of the 400,000 lbf class: 467 mm vertical and 338 mm horizontal opening, 63.5 mm piston
 * stroke, 165 mm spherically seated upper platen, 318 by 457 mm lower platen, 0.75 hp electric pump on a 2 gal
 * reservoir, 1,013 by 508 by 1,556 mm overall with its console (Test Mark CM-4000 and Humboldt HCM-4000 data sheets),
 * and a 7.75 in ram (Forney FHS-400). Those are welded frames; this one is the pre-stressed four-column kind made for
 * the same load, with columns sized so that they work at 116 MPa. Everything else is ordinary engineering practice.
 *
 * The specimen follows ASTM C39 and C1231: 102 by 203 mm, on neoprene pads in steel retaining rings. A machine that also
 * takes 6 by 12 in cylinders has a 4 in spacer under it. It breaks in one of the six patterns of C39's figure: 1, cones at both ends; 2, a cone at one end and cracks through the other; 3, columns
 * split through both ends; 4, one shear plane; 5, pieces off the side at an end; 6, the same all round, so that the end is
 * left pointed. A broken surface is one surface with a piece either side of it. Its stones are a real packing (see
 * cubic.ts), and each is split across or comes out whole, so what stands proud on one piece is a hollow in the other.
 *
 * Sources: unb.ca civil-testmarkmachine.pdf, humboldtmfg.com 400,000 lb manual machine, forneyonline.com FHS-400-VFD,
 * ASTM C39 fracture types as described in the FSEL (University of Texas) and Minnesota DOT 1407 procedures.
 *
 * Metres. y is up, +z towards the operator, +x to the operator's right.
 */
import * as THREE from "three";
import { SIDE, concrete, darkness, looks, packInSteps, plain, planesOf, stoneShape, type P3, type Stones } from "./cubic";
import { Noise3, bakeFree, baking, bakingFree, bar, clamp01, cyl, mats, node, paint, prism as cut, rng, box as roundedBox, smoothstep, sphere, tube, v3, type V3 } from "./kit";
import { sides, turn } from "./running";
import { atOnce } from "./slowly";
import { still } from "./still";
import { type Block, block, blocksOf, open } from "./hidden";

const TAU = Math.PI * 2;
const deg = Math.PI / 180;
const lerp = (a: number, b: number, t: number) => a + (b - a) * t;

export const PRESS = {
  /** N, and the ram that makes it: oil pressure is load over this area. */
  capacity: 1.779e6,
  ramR: 0.0984,
  stroke: 0.0635,
  /** Clear between the columns, and from the lower platen to the crosshead with the ram down. */
  between: 0.338,
  opening: 0.467,
  columnR: 0.035,
  columnX: 0.204,
  columnZ: 0.12,
  /** Heights: under and over the lower crosshead, the lower platen's top with the ram down, under and over the upper crosshead. */
  base: 0.47,
  bed: 0.6,
  platen: 0.864,
  crosshead: 1.331,
  top: 1.481,
  /** Lower platen, x, y, z, and the round bearing block on it with its 4 in spacer, radius and height. */
  plate: [0.318, 0.038, 0.457],
  block: [0.0762, 0.1356],
  /** Upper bearing block: face radius, ball radius (centred on the face), and how far it all hangs below the crosshead. */
  seat: [0.0825, 0.062, 0.068],
  /** Most the ball seat can tilt, radians. */
  tilt: 4 * deg,
  door: 1.9,
} as const;
export const CYLINDER = {
  r: 0.0508,
  h: 0.2032,
  /** Retaining ring: steel under the pad, the pad, and the ring's depth above the steel; inner and outer radius. */
  cap: { steel: 0.008, pad: 0.013, deep: 0.0254, inner: 0.0539, outer: 0.0665 },
  /** Most a pair of pads gives under full load. */
  give: 0.003,
} as const;
/** Kilograms. The lift is the ram, platen, block and lower ring together, without the specimen. */
export const PRESS_MASS = { lift: 122, seat: 7.1, crosshead: 220, door: 6.4, cylinder: 3.82, cap: 1.1 } as const;
const { r: R, h: H, cap: CAP } = CYLINDER;
const CONCRETE = 2320;

/* ---------- Materials ---------- */

const enamel = () => paint("#c3c6c0", { rough: 0.44, coat: 0.5, dust: "#b9b6ae", dustAmount: 0.35, mudAmount: 0 });
const slate = () => paint("#34434e", { rough: 0.5, coat: 0.35, dust: "#b9b6ae", dustAmount: 0.4, mudAmount: 0 });
const yellow = () => paint("#dda013", { rough: 0.42, coat: 0.5, dust: "#b9b6ae", dustAmount: 0.3, mudAmount: 0 });
const ground = new THREE.MeshStandardMaterial({ name: "ground", color: "#b4b9bc", metalness: 0.95, roughness: 0.27 });
const chrome = new THREE.MeshStandardMaterial({ name: "chrome", color: "#c9ccce", metalness: 1, roughness: 0.24 });
const zinc = new THREE.MeshStandardMaterial({ name: "zinc", color: "#a9adad", metalness: 0.8, roughness: 0.38 });
const oxide = new THREE.MeshStandardMaterial({ name: "oxide", color: "#2b2c2d", metalness: 0.7, roughness: 0.42 });
const plastic = new THREE.MeshStandardMaterial({ name: "plastic", color: "#17191b", roughness: 0.5 });
const neoprene = new THREE.MeshStandardMaterial({ name: "neoprene", color: "#1b1b1a", roughness: 0.82 });
const red = new THREE.MeshStandardMaterial({ name: "red", color: "#b3161b", roughness: 0.35 });
const green = new THREE.MeshStandardMaterial({ name: "green", color: "#1d7a3b", roughness: 0.35 });
const face = new THREE.MeshStandardMaterial({ name: "face", color: "#ecebe4", roughness: 0.55 });
const mould = new THREE.MeshStandardMaterial({ name: "mould", color: "#dfe1de", roughness: 0.46, side: THREE.DoubleSide, vertexColors: true });
const lens = new THREE.MeshPhysicalMaterial({ name: "lens", color: "#ffffff", roughness: 0.03, transparent: true, opacity: 0.1, envMapIntensity: 2.4, depthWrite: false });
const clear = new THREE.MeshPhysicalMaterial({ name: "clear", color: "#dfe9ec", roughness: 0.05, transparent: true, opacity: 0.085, envMapIntensity: 1.6, depthWrite: false, side: THREE.DoubleSide });

/* ---------- Lettering ---------- */

/** Strokes on a grid 4 wide and 6 high, two digits to a point. */
const STROKES: Record<string, string> = {
  0: "103041453616050110", 1: "152620 1030", 2: "05163645440040", 3: "0516364544334241301001 1333", 4: "30360242", 5: "460603334241301001",
  6: "36160501103041423303", 7: "064610", 8: "13040516364544331302011030414233", 9: "10304145361605041343",
  A: "0004264440 0242", B: "00063645443303 3342413000", C: "4536160501103041", D: "00062644422000", E: "46060040 0333", F: "460600 0333",
  G: "45361605011030414323", H: "0006 4046 0343", I: "1030 2026 1636", K: "0006 4602 1340", L: "060040", M: "0006234640", N: "00064046",
  O: "103041453616050110", P: "00063645443303", R: "00063645443303 2340", S: "453616050413334241301001", T: "0646 2620", U: "060110304146",
  V: "062046", W: "0610233046", X: "0046 0640", Y: "062346 2320", Z: "06460040", "-": "1333", "/": "0046", ".": "2021", ",": "2110",
};
const GLYPHS = Object.keys(STROKES);
const CELL = { w: 40, h: 56, across: 12 };
let sheet: THREE.DataTexture | undefined;
/** Every character once, drawn as a pen would. */
function font(): THREE.DataTexture {
  if (sheet) return sheet;
  const [W, HH] = [512, 256];
  const px = new Uint8Array(W * HH * 4).fill(255);
  for (let i = 3; i < px.length; i += 4) px[i] = 0;
  GLYPHS.forEach((g, k) => {
    const lines = STROKES[g]!.split(" ").flatMap((s) => {
      const p = [...s.matchAll(/\d\d/g)].map(([q]) => [Number(q[0]) * 6 + 8, Number(q[1]) * 7 + 7] as const);
      return p.slice(1).map((b, i) => [p[i]!, b] as const);
    });
    const [ox, oy] = [(k % CELL.across) * CELL.w, Math.floor(k / CELL.across) * CELL.h];
    for (let y = 0; y < CELL.h; y++)
      for (let x = 0; x < CELL.w; x++) {
        let d = 99;
        for (const [a, b] of lines) {
          const [dx, dy] = [b[0] - a[0], b[1] - a[1]];
          const t = clamp01(((x - a[0]) * dx + (y - a[1]) * dy) / (dx * dx + dy * dy || 1));
          d = Math.min(d, Math.hypot(x - a[0] - t * dx, y - a[1] - t * dy));
        }
        px[((oy + y) * W + ox + x) * 4 + 3] = clamp01(3.6 - d) * 255;
      }
  });
  sheet = new THREE.DataTexture(px, W, HH);
  sheet.minFilter = THREE.LinearMipmapLinearFilter;
  sheet.magFilter = THREE.LinearFilter;
  sheet.generateMipmaps = true;
  sheet.anisotropy = 8;
  sheet.needsUpdate = true;
  return sheet;
}
const inks = new Map<string, THREE.MeshStandardMaterial>();
export const ink = (colour: string) => {
  let m = inks.get(colour);
  if (!m) {
    m = new THREE.MeshStandardMaterial({ name: `ink:${colour}`, color: colour, map: font(), transparent: true, depthWrite: false, roughness: 0.7, polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -2 });
    inks.set(colour, m);
  }
  return m;
};
/** One line of lettering `size` high, begun at the origin. `lay` says where a point of the flat line goes; `pick` leaves letters out. */
export function letters(text: string, size: number, lay: (x: number, y: number) => V3, o: { centre?: boolean; hand?: () => number; pick?(x: number, y: number): boolean } = {}): THREE.BufferGeometry {
  const pos: number[] = [];
  const uv: number[] = [];
  const s = size / 42;
  const step = 32 * s;
  const from = o.centre ? (-text.length * step) / 2 : 0;
  [...text].forEach((c, i) => {
    const k = GLYPHS.indexOf(c);
    if (k < 0) return;
    const [jx, jy, ja] = o.hand ? [(o.hand() - 0.5) * size * 0.12, (o.hand() - 0.5) * size * 0.2, (o.hand() - 0.5) * 0.24] : [0, 0, 0];
    const x0 = from + i * step + jx;
    if (o.pick && !o.pick(x0 + step / 2, size / 2)) return;
    const at = (x: number, y: number) => lay(x0 + (x - 4) * s - ja * (y - 7) * s, (y - 7) * s + ja * x * s + jy);
    const [u, v] = [(k % CELL.across) * CELL.w, Math.floor(k / CELL.across) * CELL.h];
    const q = [[0, 0], [CELL.w, 0], [CELL.w, CELL.h], [0, CELL.h]] as const;
    // In four upright strips, so that a letter bends round a cylinder.
    for (let strip = 0; strip < 4; strip++)
      for (const j of [0, 1, 2, 0, 2, 3]) {
        const [x, y] = [((strip + q[j]![0] / CELL.w) * CELL.w) / 4, q[j]![1]];
        pos.push(...at(x, y).toArray());
        uv.push((u + x) / 512, (v + y) / 256);
      }
  });
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("uv", new THREE.Float32BufferAttribute(uv, 2));
  g.computeVertexNormals();
  return g;
}
/** The kit's box and prism, without their rounded edges in the light version. */
export const plainer = (fine: boolean) => ({
  box: ((g, m, w, h, d, x, y, z, o) => roundedBox(g, m, w, h, d, x, y, z, fine ? o : { ...o, r: 0 })) as typeof roundedBox,
  prism: ((g, m, p, d, plane, at, o) => cut(g, m, p, d, plane, at, fine ? o : { ...o, bevel: 0 })) as typeof cut,
});
const { box, prism } = plainer(true);
const flatText = (parent: THREE.Object3D, text: string, size: number, x: number, y: number, z: number, colour = "#e8e8e2", centre = true) => {
  const m = new THREE.Mesh(letters(text, size, (a, b) => v3(x + a, y + b, z), { centre }), ink(colour));
  m.userData.noShadow = true;
  parent.add(m);
};

/* ---------- How a cylinder breaks ---------- */

export type Pattern = 1 | 2 | 3 | 4 | 5 | 6;
/** A piece that has come off, for a physics engine: a node at rest in the specimen's frame, its mass and middle. */
export interface Piece {
  node: THREE.Object3D;
  mass: number;
  middle: V3;
  /** Its ends are under the retaining rings, so it can open but not leave. */
  held: boolean;
}
interface Break {
  group: THREE.Group;
  pieces: Piece[];
  skin: THREE.Material;
  /** Opens the break, and returns how much shorter the specimen has become. */
  open(crack: number): number;
}

/** Collects triangles for the `piece` face of {@link concrete}. */
class Bits {
  readonly at: number[] = [];
  readonly out: number[] = [];
  readonly uv: number[] = [];
  readonly side: number[] = [];
  readonly stone: number[] = [];
  constructor(readonly outside: boolean) {}
  tri(p: P3[], n: P3[], uv: [number, number][], side: number) {
    for (let i = 0; i < 3; i++) {
      this.at.push(...p[i]!);
      this.out.push(...n[i]!);
      this.uv.push(...uv[i]!);
      this.side.push(side);
      this.stone.push(0, 0, 0, this.outside ? -1 : 1);
    }
  }
  quad(p: P3[], n: P3[], uv: [number, number][], side: number) {
    this.tri([p[0]!, p[1]!, p[2]!], [n[0]!, n[1]!, n[2]!], [uv[0]!, uv[1]!, uv[2]!], side);
    this.tri([p[0]!, p[2]!, p[3]!], [n[0]!, n[2]!, n[3]!], [uv[0]!, uv[2]!, uv[3]!], side);
  }
  /** Volume shut in by the triangles, and its middle. */
  solid(): { volume: number; middle: V3 } {
    let volume = 0;
    const m = v3();
    const a = this.at;
    for (let i = 0; i < a.length; i += 9) {
      const [x, y, z, X, Y, Z, u, v, w] = a.slice(i, i + 9) as [number, number, number, number, number, number, number, number, number];
      const q = (x * (Y * w - Z * v) + y * (Z * u - X * w) + z * (X * v - Y * u)) / 6;
      volume += q;
      m.x += (q * (x + X + u)) / 4;
      m.y += (q * (y + Y + v)) / 4;
      m.z += (q * (z + Z + w)) / 4;
    }
    return { volume, middle: volume ? m.divideScalar(volume) : m };
  }
  mesh(mat: THREE.Material): THREE.Mesh {
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.Float32BufferAttribute(this.at, 3));
    g.setAttribute("normal", new THREE.Float32BufferAttribute(this.out, 3));
    g.setAttribute("uv", new THREE.Float32BufferAttribute(this.uv, 2));
    g.setAttribute("stone", new THREE.Float32BufferAttribute(this.stone, 4));
    g.setAttribute("rim", new THREE.Float32BufferAttribute(this.side, 1));
    const m = new THREE.Mesh(still(g), mat);
    m.castShadow = m.receiveShadow = true;
    return m;
  }
}

/**
 * A surface given as a height over a rectangle, with real stones worked into it: where the surface meets a stone it either
 * cuts through it or goes round it on one side. `ray` gives the line along which height is measured.
 */
class Rift {
  readonly rise: Float32Array;
  private readonly map: Uint8Array;
  constructor(readonly w: number, readonly h: number) {
    this.rise = new Float32Array(w * h);
    this.map = new Uint8Array(w * h * 4);
  }
  *lay(base: (u: number, v: number) => number, coarse: [number, number]): Generator<void> {
    const { w, h } = this;
    // The noise is worked out on a coarser grid; what is finer than that is the material's business.
    const [cw, ch] = coarse;
    const grid = new Float32Array((cw + 1) * (ch + 1));
    for (let j = 0; j <= ch; j++) {
      for (let i = 0; i <= cw; i++) grid[j * (cw + 1) + i] = base(i / cw, j / ch);
      yield;
    }
    for (let y = 0; y < h; y++) {
      if (y % 32 === 0) yield;
      const fy = ((y + 0.5) / h) * ch;
      const j = Math.min(ch - 1, Math.floor(fy));
      for (let x = 0; x < w; x++) {
        const fx = ((x + 0.5) / w) * cw;
        const i = Math.min(cw - 1, Math.floor(fx));
        const k = j * (cw + 1) + i;
        const [s, t] = [fx - i, fy - j];
        this.rise[y * w + x] = (grid[k]! * (1 - s) + grid[k + 1]! * s) * (1 - t) + (grid[k + cw + 1]! * (1 - s) + grid[k + cw + 2]! * s) * t;
      }
    }
  }
  /** Works one stone in. `from` and `to` bound it in texels; `ray` gives a line's start and direction. */
  *stone(i: number, stones: Stones, from: [number, number], to: [number, number], ray: (u: number, v: number) => [P3, P3], fate: 1 | 2 | 3, lean: [number, number], most: number): Generator<void> {
    const planes = planesOf(stones, i);
    const [r, g, b, number] = looks(i, 9);
    const { w, h } = this;
    const [mu, mv] = [(from[0] + to[0]) / 2, (from[1] + to[1]) / 2];
    for (let y = Math.max(0, from[1]); y <= Math.min(h - 1, to[1]); y++) {
      if (y % 4 === 0) yield;
      for (let x = from[0]; x <= to[0]; x++) {
        const k = y * w + (((x % w) + w) % w);
        const [o, d] = ray((x + 0.5) / w, (y + 0.5) / h);
        let [a, z] = [-9, 9];
        for (const { n, d: far } of planes) {
          const along = n[0] * d[0] + n[1] * d[1] + n[2] * d[2];
          const room = far - (n[0] * o[0] + n[1] * o[1] + n[2] * o[2]);
          if (along > 1e-9) z = Math.min(z, room / along);
          else if (along < -1e-9) a = Math.max(a, room / along);
          else if (room < 0) z = -9;
        }
        const here = this.rise[k]!;
        if (a >= here || z <= here) continue;
        this.rise[k] = Math.min(most, fate === 1 ? Math.min(z, Math.max(a, here + (x - mu) * lean[0] + (y - mv) * lean[1])) : fate === 2 ? z : a);
        const px = this.map;
        px[k * 4] = Math.min(255, r * 255);
        px[k * 4 + 1] = Math.min(255, g * 255);
        px[k * 4 + 2] = Math.min(255, b * 255);
        px[k * 4 + 3] = fate * 64 + Math.floor((number / 98) * 63);
      }
    }
  }
  at(u: number, v: number, wrap: boolean): number {
    const { w, h } = this;
    const [fx, fy] = [u * w - 0.5, Math.min(h - 1.001, Math.max(0, v * h - 0.5))];
    const [i, j] = [Math.floor(fx), Math.floor(fy)];
    const col = (q: number) => (wrap ? ((q % w) + w) % w : Math.min(w - 1, Math.max(0, q)));
    const [a, b] = [col(i), col(i + 1)];
    const [s, t] = [fx - i, fy - j];
    return (this.rise[j * w + a]! * (1 - s) + this.rise[j * w + b]! * s) * (1 - t) + (this.rise[(j + 1) * w + a]! * (1 - s) + this.rise[(j + 1) * w + b]! * s) * t;
  }
  /** Takes the steps off the edges of stones, which would otherwise show as teeth where they cross the mesh. */
  *soften(wrap: boolean, times = 2): Generator<void> {
    const { w, h, rise } = this;
    for (let k = 0; k < times; k++) {
      const was = rise.slice();
      for (let y = 0; y < h; y++) {
        if (y % 32 === 0) yield;
        const [d, u] = [Math.max(0, y - 1) * w, Math.min(h - 1, y + 1) * w];
        for (let x = 0; x < w; x++) {
          const l = x ? x - 1 : wrap ? w - 1 : 0;
          const r = x < w - 1 ? x + 1 : wrap ? 0 : x;
          rise[y * w + x] = was[y * w + x]! * 0.4 + (was[y * w + l]! + was[y * w + r]! + was[d + x]! + was[u + x]!) * 0.15;
        }
      }
    }
  }
  /** The two pictures the material reads: which stone is where, and which way the surface faces. */
  *material(normal: (u: number, v: number, du: number, dv: number, rise: number) => P3, wrap: boolean): Generator<void, THREE.MeshStandardMaterial> {
    const { w, h, rise } = this;
    const px = new Uint8Array(w * h * 4);
    for (let y = 0; y < h; y++) {
      if (y % 16 === 0) yield;
      const [d, u] = [Math.max(0, y - 1) * w, Math.min(h - 1, y + 1) * w];
      for (let x = 0; x < w; x++) {
        const l = x ? x - 1 : wrap ? w - 1 : 0;
        const r = x < w - 1 ? x + 1 : wrap ? 0 : x;
        const du = ((rise[y * w + r]! - rise[y * w + l]!) * w) / 2;
        const dv = ((rise[u + x]! - rise[d + x]!) * h) / 2;
        const n = normal((x + 0.5) / w, (y + 0.5) / h, du, dv, rise[y * w + x]!);
        const len = Math.hypot(n[0], n[1], n[2]) || 1;
        const k = (y * w + x) * 4;
        for (let c = 0; c < 3; c++) px[k + c] = (n[c]! / len) * 127 + 128;
        px[k + 3] = 255;
      }
    }
    const texture = (data: Uint8Array, soft: boolean) => {
      const t = new THREE.DataTexture(data as Uint8Array<ArrayBuffer>, w, h);
      t.wrapS = wrap ? THREE.RepeatWrapping : THREE.ClampToEdgeWrapping;
      t.magFilter = soft ? THREE.LinearFilter : THREE.NearestFilter;
      t.minFilter = soft ? THREE.LinearMipmapLinearFilter : THREE.NearestFilter;
      t.generateMipmaps = soft;
      t.anisotropy = soft ? 8 : 1;
      t.needsUpdate = true;
      return t;
    };
    return concrete("piece", { map: texture(this.map, false), relief: texture(px, true) });
  }
}

const UP: P3 = [0, 1, 0];
const DOWN: P3 = [0, -1, 0];
/** Specimen's own frame: y from 0 at its foot to H, angles from +z towards +x. */
const polar = (r: number, a: number, y: number): P3 => [r * Math.sin(a), y, r * Math.cos(a)];
/** Depth of the retaining ring over the specimen's end. */
const HELD = CAP.deep - CAP.pad;

/** A place on the skin, and how thick the shell outside the break is there: below nothing where the break never comes out. */
interface Spot {
  a: number;
  y: number;
  thick: number;
}
/** The part of a cell where the shell is there, or where it isn't, cut along the line it runs out at. */
function share(cell: Spot[], there: boolean): Spot[] {
  const out: Spot[] = [];
  const edge = 2e-4;
  for (let i = 0; i < cell.length; i++) {
    const [p, q] = [cell[i]!, cell[(i + 1) % cell.length]!];
    if (p.thick > edge === there) out.push(p);
    if (p.thick > edge !== q.thick > edge) {
      const t = (edge - p.thick) / (q.thick - p.thick);
      out.push({ a: lerp(p.a, q.a, t), y: lerp(p.y, q.y, t), thick: edge });
    }
  }
  return out;
}

/** Stones of a cylinder, all of them clear of its skin as a mould leaves them. */
function* filling(seed: number, least: number): Generator<void, Stones> {
  const s = yield* packInSteps({ half: [R, H / 2, R], share: 0.42, least, seed, keep: (x, y, z, reach) => Math.hypot(x, z) < R - reach * 0.8 && Math.abs(y) < H / 2 - reach * 0.6 });
  for (let i = 0; i < s.count; i++) s.position[i * 3 + 1]! += H / 2;
  return s;
}

/** Radius the break runs at, for an angle and a height, and the angles of the cracks that part what is outside it. */
function lines(type: Exclude<Pattern, 4>, seed: number): { lie(a: number, y: number): number; cracks: number[] } {
  const r = rng(seed * 31 + type);
  const n = new Noise3(seed * 7 + type);
  const roll = (a: number, y: number) => n.fbm(Math.sin(a) * 1.6, y * 22, Math.cos(a) * 1.6, 3);
  const evenly = (count: number) => {
    const from = r() * TAU;
    return Array.from({ length: count }, (_, i) => from + ((i + (r() - 0.5) * 0.45) * TAU) / count);
  };
  if (type === 1 || type === 2) {
    const waist = H * (type === 1 ? 0.49 : 0.53);
    return {
      lie: (a, y) => {
        const k = y < waist ? (waist - y) / (waist - HELD) : type === 1 ? (y - waist) / (H - HELD - waist) : 0;
        if (type === 2 && y >= waist) return 0.003;
        return Math.max(0.003, (type === 1 ? 0.0075 : 0.003) + (R - 0.006) * k ** 1.12 + roll(a, y) * 0.009 * (1 - Math.min(1, k) ** 6));
      },
      cracks: evenly(type === 1 ? 6 : 4),
    };
  }
  if (type === 3) return { lie: (a, y) => 0.02 + 0.009 * roll(a, y * 0.4), cracks: evenly(6) };
  // Flat, steep breaks from the end down to the side: how far from the axis each starts, and how fast it runs out.
  const chips: { at: number; start: number; slope: number; foot?: boolean }[] =
    type === 5
      ? [{ at: 0.45, start: R - 0.025, slope: 0.27 }, { at: 2.7, start: R - 0.014, slope: 0.26 }, { at: 4.6, start: R - 0.02, slope: 0.3, foot: true }]
      : [0.2, 1.7, 3.3, 4.8].map((at) => ({ at: at + r() * 0.2, start: 0.008 + 0.007 * r(), slope: 0.35 + 0.08 * r() }));
  return {
    lie: (a, y) => {
      let m = 1;
      for (const c of chips) {
        const cos = Math.cos(a - c.at);
        if (cos > 0.08) m = Math.min(m, (c.start + c.slope * (c.foot ? y : H - y) + roll(a, y) * 0.0055) / cos);
      }
      return m;
    },
    cracks: chips.map((c, i) => {
      const next = chips[(i + 1) % chips.length]!.at + (i === chips.length - 1 ? TAU : 0);
      return (c.at + next) / 2;
    }),
  };
}

/** Pieces round a core: every pattern but the shear plane. */
function* radialBreak(type: Exclude<Pattern, 4>, seed: number, fine: boolean, caps: boolean): Generator<void, Break> {
  const { lie, cracks } = lines(type, seed);
  const grit = new Noise3(seed + 90);
  const [w, h] = fine ? [1024, 640] : [256, 160];
  const rough = (a: number, y: number, q: number) => {
    const [x, , z] = polar(q, a, y);
    return grit.fbm(x * 130, y * 130, z * 130, 3) * 0.0026;
  };
  const rift = new Rift(w, h);
  yield* rift.lay((u, v) => {
    const q = lie(u * TAU, v * H);
    return q >= R ? q : Math.max(0.002, q + rough(u * TAU, v * H, q));
  }, fine ? [176, 112] : [48, 32]);
  const stones = yield* filling(seed, fine ? 0.0075 : 0.0125);
  const pick = rng(seed + 5);
  for (let i = 0; i < stones.count; i++) {
    const [x, y, z] = [0, 1, 2].map((k) => stones.position[i * 3 + k]!) as P3;
    const reach = stones.reach[i]!;
    const q = Math.hypot(x, z);
    const a = Math.atan2(x, z);
    const here = rift.at(a / TAU + 1, y / H, true);
    const lean: [number, number] = [(pick() - 0.5) * 1.6e-4 * (1024 / w), (pick() - 0.5) * 1.6e-4 * (640 / h)];
    const whole = pick() > 0.52;
    if (Math.abs(q - here) > reach + 0.02 && q > reach) continue;
    const span = q > reach * 1.05 ? Math.asin(reach / q) : Math.PI;
    const inside = q < here;
    const fate = !whole || reach - Math.abs(here - q) > 0.0125 ? 1 : inside ? 2 : 3;
    yield* rift.stone(i, stones, [Math.floor(((a - span) / TAU) * w), Math.floor(((y - reach) / H) * h)], [Math.ceil(((a + span) / TAU) * w), Math.ceil(((y + reach) / H) * h)],
      (u, v) => [[0, v * H, 0], polar(1, u * TAU, 0)], fate, lean, 1);
  }
  // Above the cone of type 2 there is no core: the cracks meet on the axis.
  if (type === 2) for (let y = Math.floor(0.535 * h); y < h; y++) rift.rise.fill(0.002, y * w, (y + 1) * w);
  yield* rift.soften(true);
  const mat = yield* rift.material((u, _v, du, dv, q) => {
    const a = u * TAU;
    const slope = du / TAU / Math.max(0.012, q);
    return [Math.sin(a) - Math.cos(a) * slope, -dv / H, Math.cos(a) + Math.sin(a) * slope];
  }, true);
  const [na, ny] = fine ? [176, 116] : [44, 26];
  const bore = (a: number, y: number) => rift.at(a / TAU, y / H, true);
  /** Lays a cut cell as a fan, at the radius the break has there or at the skin. */
  const lay = (bits: Bits, cell: Spot[], side: number, skin: boolean, inward: boolean) => {
    if (cell.length < 3) return;
    const order = inward ? [...cell].reverse() : cell;
    const p = order.map(({ a, y, thick }) => polar(skin ? R : R - Math.max(0, thick), a, y));
    const n = order.map(({ a }) => polar(inward ? -1 : 1, a, 0));
    const uv = order.map(({ a, y }): [number, number] => [a / TAU, y / H]);
    for (let i = 2; i < p.length; i++) bits.tri([p[0]!, p[i - 1]!, p[i]!], [n[0]!, n[i - 1]!, n[i]!], [uv[0]!, uv[i - 1]!, uv[i]!], side);
  };
  const group = new THREE.Group();

  // The core: skin where nothing came off, broken surface where it did.
  const core = new Bits(false);
  const ys = Array.from({ length: ny + 1 }, (_, j) => (H * j) / ny);
  const core1 = ys.map((y) => Array.from({ length: na + 1 }, (_, i) => bore((i / na) * TAU, y)));
  for (let j = 0; j < ny; j++) {
    if (j % 4 === 0) yield;
    for (let i = 0; i < na; i++) {
      const at = [[i, j], [i + 1, j], [i + 1, j + 1], [i, j + 1]] as const;
      const cell = at.map(([a, b]): Spot => ({ a: (a / na) * TAU, y: ys[b]!, thick: R - core1[b]![a]! }));
      if (cell.every((c) => R - c.thick < 0.0045)) continue;
      lay(core, share(cell, false), SIDE.cast, true, false);
      lay(core, share(cell, true), SIDE.mapped, false, false);
    }
  }
  for (let i = 0; i < na; i++) {
    const [a, b] = [(i / na) * TAU, ((i + 1) / na) * TAU];
    const uv: [number, number][] = [[0, 0], [0, 0], [0, 0]];
    if (core1[ny]![i]! > 0.0045) core.tri([[0, H, 0], polar(Math.min(R, core1[ny]![i]!), a, H), polar(Math.min(R, core1[ny]![i + 1]!), b, H)], [UP, UP, UP], uv, SIDE.trowelled);
    core.tri([[0, 0, 0], polar(Math.min(R, core1[0]![i + 1]!), b, 0), polar(Math.min(R, core1[0]![i]!), a, 0)], [DOWN, DOWN, DOWN], uv, SIDE.cast);
  }
  yield;
  group.add(core.mesh(mat));
  yield;

  const wander = (k: number, y: number) => cracks[k % cracks.length]! + (k >= cracks.length ? TAU : 0) + 0.2 * grit.fbm((k % cracks.length) * 7.7, y * 11, 0.5, 3);
  const pieces: (Piece & { way: V3; foot: number })[] = [];
  for (let k = 0; k < cracks.length; k++) {
    yield;
    const bits = new Bits(true);
    const nu = Math.max(4, Math.round(((wander(k + 1, H / 2) - wander(k, H / 2)) / TAU) * na));
    const ang = ys.map((y) => {
      const [a, b] = [wander(k, y), wander(k + 1, y)];
      return Array.from({ length: nu + 1 }, (_, i) => lerp(a, b, i / nu));
    });
    const raw = ang.map((row, j) => row.map((a) => bore(a, ys[j]!)));
    const q = raw.map((row) => row.map((v) => Math.min(R, v)));
    const thick = (i: number, j: number) => R - raw[j]![i]!;
    let [least, most]: [number, number] = [H, 0];
    for (let j = 0; j < ny; j++) {
      if (j % 16 === 0) yield;
      for (let i = 0; i < nu; i++) {
        const at = [[i, j], [i + 1, j], [i + 1, j + 1], [i, j + 1]] as const;
        const cell = share(at.map(([a, b]): Spot => ({ a: ang[b]![a]!, y: ys[b]!, thick: thick(a, b) })), true);
        if (cell.length < 3) continue;
        least = Math.min(least, ...cell.map((c) => c.y));
        most = Math.max(most, ...cell.map((c) => c.y));
        lay(bits, cell, SIDE.cast, true, false);
        lay(bits, cell, SIDE.mapped, false, true);
      }
    }
    // The two cracks it parted along. Both neighbours draw the same wall.
    const nm = fine ? 14 : 4;
    for (const s of sides) {
      const end = s > 0 ? nu : 0;
      const wall = (j: number, m: number): P3 => {
        const a = ang[j]![end]!;
        const [from, t] = [q[j]![end]!, m / nm];
        const c = (s > 0 ? k + 1 : k) % cracks.length;
        const bend = grit.fbm(c * 5.1 + t * 3.5, ys[j]! * 34, 7.7, 3) * 0.005 * Math.sin(Math.PI * t) * smoothstep(0, 0.008, R - from);
        const rad = lerp(from, R, t);
        return polar(rad, a + bend / Math.max(0.01, rad), ys[j]!);
      };
      for (let j = 0; j < ny; j++) {
        if (j % 16 === 0) yield;
        if (Math.max(thick(end, j), thick(end, j + 1)) < 4e-4) continue;
        for (let m = 0; m < nm; m++) {
          const p = [wall(j, m + 1), wall(j, m), wall(j + 1, m), wall(j + 1, m + 1)];
          const u = v3(...p[1]!).sub(v3(...p[0]!));
          const v = v3(...p[3]!).sub(v3(...p[0]!));
          const n = u.cross(v).normalize().multiplyScalar(s).toArray() as P3;
          const order = s > 0 ? p : [...p].reverse();
          bits.quad(order, [n, n, n, n], [[0, 0], [0, 0], [0, 0], [0, 0]], SIDE.broken);
        }
      }
    }
    for (const [j, y, n, side] of [[ny, H, UP, SIDE.trowelled], [0, 0, DOWN, SIDE.cast]] as const)
      for (let i = 0; i < nu; i++) {
        if (Math.max(thick(i, j), thick(i + 1, j)) < 4e-4) continue;
        const p = [polar(R, ang[j]![i]!, y), polar(R, ang[j]![i + 1]!, y), polar(q[j]![i + 1]!, ang[j]![i + 1]!, y), polar(q[j]![i]!, ang[j]![i]!, y)];
        bits.quad(n === UP ? p : p.reverse(), [n, n, n, n], [[0, 0], [0, 0], [0, 0], [0, 0]], side);
      }
    if (!bits.at.length) continue;
    yield;
    const { volume, middle } = bits.solid();
    if (volume < 1e-6) continue;
    yield;
    const holder = new THREE.Group();
    holder.add(bits.mesh(mat));
    group.add(holder);
    const flat = v3(middle.x, 0, middle.z).normalize();
    pieces.push({ node: holder, mass: volume * CONCRETE, middle, held: caps && (least < HELD * 0.5 || most > H - HELD * 0.5), way: flat, foot: least });
  }
  // A free piece moves out until it is clear of the ring under it, then drops to the platen and leans.
  const floor = -(caps ? CAP.steel + CAP.pad : 0) - PRESS.block[1];
  const [turnTo, axis, hinge, shift] = [new THREE.Quaternion(), v3(), v3(), v3()];
  return {
    group, pieces, skin: mat,
    open(crack) {
      const slit = 0.0011 * smoothstep(0, 0.3, crack);
      const go = clamp01((crack - 0.3) / 0.7);
      for (let i = 0; i < pieces.length; i++) {
        const { node: n, held, way, foot } = pieces[i]!;
        const late = clamp01(go * 1.15 - 0.15 * ((i * 0.618) % 1));
        const standing = !caps && foot < 0.01;
        const out = slit + (held ? 0.0013 : standing ? 0.016 : 0.032) * smoothstep(0, held ? 1 : 0.62, late);
        const fall = held || standing ? 0 : (foot - floor) * smoothstep(0.35, 1, late) ** 2;
        const lean = (held ? 0 : standing ? 0.075 : 0.13) * smoothstep(0.1, 1, late);
        axis.set(way.z, 0, -way.x);
        hinge.copy(way).multiplyScalar(R).setY(foot);
        n.quaternion.copy(turnTo.setFromAxisAngle(axis, lean));
        shift.copy(hinge).applyQuaternion(n.quaternion);
        n.position.copy(hinge).sub(shift).addScaledVector(way, out).setY(hinge.y - shift.y - fall);
      }
      return 0;
    },
  };
}

/** Pattern 4: one plane from side to side that misses both ends. The upper half slides down it. */
function* shearBreak(seed: number, fine: boolean, caps: boolean): Generator<void, Break> {
  const grit = new Noise3(seed + 40);
  const slope = 1.66;
  const [w, h] = fine ? [1024, 512] : [192, 96];
  const [lo, hi] = [HELD + 0.002, H - HELD - 0.002];
  const across = (u: number) => (u - 0.5) * 2.04 * R;
  const uvOf = (x: number, z: number): [number, number] => [x / (2.04 * R) + 0.5, z / (2.04 * R) + 0.5];
  const rift = new Rift(w, h);
  yield* rift.lay((u, v) => {
    const [x, z] = [across(u), across(v)];
    return Math.min(hi, Math.max(lo, H / 2 + slope * x + grit.fbm(x * 21, 0, z * 21, 3) * 0.015 + grit.fbm(x * 120, 3, z * 120, 3) * 0.005));
  }, fine ? [150, 80] : [40, 24]);
  const stones = yield* filling(seed, fine ? 0.0075 : 0.0125);
  const pick = rng(seed + 5);
  for (let i = 0; i < stones.count; i++) {
    const [x, y, z] = [0, 1, 2].map((k) => stones.position[i * 3 + k]!) as P3;
    const reach = stones.reach[i]!;
    const here = rift.at(...uvOf(x, z), false);
    const lean: [number, number] = [(pick() - 0.5) * 1.2e-4, (pick() - 0.5) * 1.2e-4];
    const whole = pick() > 0.55;
    // Distance to the plane itself, which is steeper than the line heights are taken along.
    const off = (y - here) / Math.hypot(1, slope);
    if (Math.abs(off) > reach) continue;
    const fate = !whole || reach - Math.abs(off) > 0.01 ? 1 : off < 0 ? 2 : 3;
    const [a, b] = [uvOf(x - reach, z - reach), uvOf(x + reach, z + reach)];
    yield* rift.stone(i, stones, [Math.max(0, Math.floor(a[0] * w)), Math.floor(a[1] * h)], [Math.min(w - 1, Math.ceil(b[0] * w)), Math.ceil(b[1] * h)], (u, v) => [[across(u), 0, across(v)], UP], fate, lean, hi);
  }
  yield* rift.soften(false);
  const mat = yield* rift.material((_u, _v, du, dv) => [-du / (2.04 * R), 1, -dv / (2.04 * R)], false);
  const [na, nr, ny] = fine ? [132, 34, 60] : [40, 8, 12];
  const group = new THREE.Group();
  const halves: Piece[] = [];
  for (const upper of [false, true]) {
    const bits = new Bits(upper);
    const top = (r: number, a: number): P3 => {
      const [x, , z] = polar(r, a, 0);
      return [x, Math.min(hi, Math.max(lo, rift.at(...uvOf(x, z), false))), z];
    };
    for (let i = 0; i < na; i++) {
      if (i % 8 === 0) yield;
      const [a, b] = [(i / na) * TAU, ((i + 1) / na) * TAU];
      for (let j = 0; j < nr; j++) {
        const [q, s] = [(R * j) / nr, (R * (j + 1)) / nr];
        const p = [top(q, a), top(s, a), top(s, b), top(q, b)];
        const order = upper ? [3, 2, 1, 0] : [0, 1, 2, 3];
        const n = upper ? DOWN : UP;
        bits.quad(order.map((k) => p[k]!), [n, n, n, n], order.map((k) => uvOf(p[k]![0], p[k]![2])), SIDE.mapped);
      }
      const [ya, yb] = [top(R, a)[1], top(R, b)[1]];
      const [na_, nb] = [polar(1, a, 0), polar(1, b, 0)];
      for (let j = 0; j < ny; j++) {
        const y = (from: number, k: number) => (upper ? lerp(from, H, k / ny) : lerp(0, from, k / ny));
        bits.quad([polar(R, a, y(ya, j)), polar(R, b, y(yb, j)), polar(R, b, y(yb, j + 1)), polar(R, a, y(ya, j + 1))], [na_, nb, nb, na_], [[0, 0], [0, 0], [0, 0], [0, 0]], SIDE.cast);
      }
      const uv: [number, number][] = [[0, 0], [0, 0], [0, 0]];
      if (upper) bits.tri([[0, H, 0], polar(R, a, H), polar(R, b, H)], [UP, UP, UP], uv, SIDE.trowelled);
      else bits.tri([[0, 0, 0], polar(R, b, 0), polar(R, a, 0)], [DOWN, DOWN, DOWN], uv, SIDE.cast);
    }
    yield;
    const holder = new THREE.Group();
    holder.add(bits.mesh(mat));
    group.add(holder);
    yield;
    const { volume, middle } = bits.solid();
    halves.push({ node: holder, mass: volume * CONCRETE, middle, held: caps });
  }
  const upper = halves[1]!.node;
  return {
    group, pieces: halves, skin: mat,
    open(crack) {
      // It parts by a hair, then slides as far as the rings let it.
      const slide = (caps ? 0.0052 : 0.017) * smoothstep(0.25, 1, crack);
      const part = 0.0012 * smoothstep(0, 0.3, crack);
      upper.position.set(-slide - part * 0.86, -slide * slope + part * 0.5, 0);
      return slide * slope - part * 0.5;
    },
  };
}

/** A whole cylinder: cast skin, trowelled top, edges a little rounded. */
function wholeCylinder(seg: number): THREE.BufferGeometry {
  const bits = new Bits(false);
  const e = 0.0014;
  const uv: [number, number][] = [[0, 0], [0, 0], [0, 0], [0, 0]];
  for (let i = 0; i < seg; i++) {
    const [a, b] = [(i / seg) * TAU, ((i + 1) / seg) * TAU];
    const [p, q] = [polar(1, a, 0), polar(1, b, 0)];
    bits.quad([polar(R, a, e), polar(R, b, e), polar(R, b, H - e), polar(R, a, H - e)], [p, q, q, p], uv, SIDE.cast);
    for (const [y, s] of [[0, -1], [H, 1]] as const) {
      const n = (k: P3): P3 => [k[0] * 0.7, s * 0.7, k[2] * 0.7];
      const ring = [polar(R, a, y - s * e), polar(R, b, y - s * e), polar(R - e, b, y), polar(R - e, a, y)];
      const nn = [p, q, n(q), n(p)];
      bits.quad(s > 0 ? ring : ring.reverse(), s > 0 ? nn : nn.reverse(), uv, SIDE.cast);
      const f = s > 0 ? UP : DOWN;
      const fan = [[0, y, 0] as P3, polar(R - e, a, y), polar(R - e, b, y)];
      bits.tri(s > 0 ? fan : [fan[0]!, fan[2]!, fan[1]!], [f, f, f], [uv[0]!, uv[0]!, uv[0]!], s > 0 ? SIDE.trowelled : SIDE.cast);
    }
  }
  return bits.mesh(new THREE.Material()).geometry;
}
/** Marker lettering on a cylinder's side, its middle at angle `a`. */
const mark = (text: string, size: number, a: number, y: number, seed: number, pick?: (a: number, y: number) => boolean) =>
  letters(text, size, (x, v) => v3(...polar(R + 0.00025, a + x / R, y + v)), { centre: true, hand: rng(seed), pick: pick && ((x, v) => pick(a + x / R, y + v)) });

export interface Specimen {
  group: THREE.Group;
  /** Breaks it: 0 whole, up to 0.3 hairlines, then the pieces part. Returns how much shorter it is, in metres. */
  set(type: Pattern, crack: number): number;
  /** The loose pieces of the pattern last set. */
  pieces(): Piece[];
  fade(there: number): void;
  /** Works a break out ahead of time in short steps, for `slowly`: a second or two, which the first crack would otherwise take. Gives the broken cylinder. */
  ready(type: Pattern): Generator<void, THREE.Group>;
}
/** One 4 by 8 in cylinder standing on the origin. `caps` says that its ends are in retaining rings. */
export function makeSpecimen(o: { seed?: number; caps?: boolean; detail?: "full" | "light"; label?: [string, string] } = {}): Specimen {
  const fine = o.detail !== "light";
  const seed = o.seed ?? 3;
  const caps = o.caps ?? true;
  const [top, foot] = o.label ?? ["C-14 B", "28D"];
  const group = new THREE.Group();
  const whole = new THREE.Group();
  // Transparent from the start: a material that becomes so later has to be built again.
  const [skin, black] = [concrete("piece", { own: true }), ink("#23211f").clone()];
  const skins: THREE.Material[] = [skin, black];
  skin.transparent = true;
  const body = new THREE.Mesh(wholeCylinder(fine ? 96 : 32), skin);
  body.castShadow = body.receiveShadow = true;
  whole.add(body);
  const [first, second] = [0.14, 0.116];
  const write = (g: THREE.BufferGeometry) => {
    const m = new THREE.Mesh(g, black);
    // After the skin it is written on.
    m.renderOrder = 1;
    return m;
  };
  whole.add(write(mark(top, 0.0145, 0.3, first, seed)), write(mark(foot, 0.0145, 0.3, second, seed + 1)));
  group.add(whole);
  const made = new Map<Pattern, Break>();
  let now: Break | undefined;
  function* ready(type: Pattern): Generator<void, Break> {
    const old = made.get(type);
    if (old) return old;
    const b = yield* type === 4 ? shearBreak(seed, fine, caps) : radialBreak(type, seed, fine, caps);
    // The marker went with whichever piece it was written on.
    const written: [holder: THREE.Object3D, g: THREE.BufferGeometry][] = [];
    for (const [text, y, hand] of [[top, first, seed], [foot, second, seed + 1]] as const) {
      const whose: number[] = [];
      for (const at of placesOf(text, 0.0145, hand)) {
        yield;
        whose.push(owner(b, 0.3 + at[0] / R, y + at[1]));
      }
      for (const i of new Set(whose)) {
        let k = 0;
        written.push([i < 0 ? b.group : b.pieces[i]!.node, mark(text, 0.0145, 0.3, y, hand, () => whose[k++] === i)]);
      }
    }
    for (const [holder, g] of written) holder.add(write(g));
    b.skin.transparent = true;
    b.skin.opacity = skin.opacity;
    skins.push(b.skin);
    made.set(type, b);
    group.add(b.group);
    b.group.visible = false;
    return b;
  }
  return {
    group,
    pieces: () => now?.pieces ?? [],
    fade(there) {
      if (skin.opacity !== there) for (let i = 0; i < skins.length; i++) skins[i]!.opacity = there;
    },
    *ready(type) {
      return (yield* ready(type)).group;
    },
    set(type, crack) {
      const broken = crack > 0.002;
      whole.visible = !broken;
      const next = broken ? (made.get(type) ?? atOnce(ready(type))) : undefined;
      if (now) now.group.visible = false;
      now = next;
      if (!now) return 0;
      now.group.visible = true;
      return now.open(crack);
    },
  };
}
/** Where the letters of a mark stand, which `letters` asks about one after the other. */
function placesOf(text: string, size: number, seed: number): [x: number, y: number][] {
  const at: [number, number][] = [];
  letters(text, size, () => v3(), { centre: true, hand: rng(seed), pick: (x, y) => (at.push([x, y]), false) });
  return at;
}
const caster = new THREE.Raycaster();
/** Which piece shows at a place on the skin; -1 for the core. */
function owner(b: Break, a: number, y: number): number {
  caster.set(v3(...polar(R * 1.5, a, y)), v3(...polar(-1, a, 0)));
  caster.far = R * 0.52;
  b.group.updateMatrixWorld(true);
  const hit = caster.intersectObject(b.group, true)[0]?.object;
  return hit ? b.pieces.findIndex((p) => p.node === hit.parent) : -1;
}

/* ---------- Parts of the machine ---------- */

const hexagon = (r: number): [number, number][] => Array.from({ length: 6 }, (_, i) => [r * Math.cos((i * TAU) / 6), r * Math.sin((i * TAU) / 6)]);
/** A plain nut, flat on y = `y`, by its width across flats. */
function nut(g: THREE.Object3D, mat: THREE.Material, flats: number, h: number, x: number, y: number, z: number, ry = 0) {
  const n = node(g, x, y, z, { ry });
  prism(n, mat, hexagon(flats / Math.sqrt(3)), h, "xz", h / 2, { bevel: h > 0.02 ? h * 0.06 : 0 });
}
/** A socket-head cap screw, head up along `axis`. */
function screw(g: THREE.Object3D, x: number, y: number, z: number, r = 0.006, out: V3 = v3(0, 1, 0)) {
  const n = node(g, x, y, z);
  n.quaternion.setFromUnitVectors(v3(0, 1, 0), out);
  cyl(n, oxide, r, r * 1.3, 0, r * 0.65, 0, { seg: 14 });
  cyl(n, plastic, r * 0.5, r * 0.1, 0, r * 1.32, 0, { seg: 6 });
}
/** Hydraulic hose with crimped ends and swivel nuts, square to the ports it leaves. */
function hose(g: THREE.Object3D, points: V3[], r = 0.0085, fine = true) {
  tube(g, mats.hose(), points, r, fine ? { radial: 10, seg: points.length * 12 } : { radial: 6, seg: points.length * 4 });
  for (const [a, b] of [[points[0]!, points[1]!], [points.at(-1)!, points.at(-2)!]] as const) {
    const d = b.clone().sub(a).normalize();
    bar(g, zinc, a, a.clone().addScaledVector(d, 0.04), r * 1.32, fine ? 14 : 6, undefined, false);
    bar(g, zinc, a.clone().addScaledVector(d, -0.012), a.clone().addScaledVector(d, 0.006), r * 1.75, 6, undefined, false);
  }
}
/** Rings scribed in a platen to centre a specimen by, as a turned profile from the edge in. */
function scribed(outer: number, y: number): [number, number][] {
  const p: [number, number][] = [];
  for (const d of [0.0762, 0.0635, 0.0508, 0.0381, 0.0254]) if (d < outer - 0.004) p.push([d + 0.0006, y], [d + 0.0004, y - 0.0007], [d - 0.0004, y - 0.0007], [d - 0.0006, y]);
  return [...p, [0, y]];
}
/** Steel cup and neoprene pad, open end up, foot on y = 0. Returns the pad so that it can give. */
function retainer(g: THREE.Object3D, seg: number): THREE.Mesh {
  const { steel, pad, deep, inner, outer } = CAP;
  turn(g, ground, [[0, 0], [outer - 0.002, 0], [outer, 0.002], [outer, steel + deep - 0.0015], [outer - 0.0015, steel + deep], [inner + 0.001, steel + deep], [inner, steel + deep - 0.001], [inner, steel], [0, steel]], 0, 0, 0, { seg });
  return turn(g, neoprene, [[inner - 0.0006, 0], [inner - 0.0006, pad - 0.001], [inner - 0.0016, pad], [0, pad]], 0, steel, 0, { seg });
}

/** Seven-segment figures drawn as lit or dark bars. */
function figures(parent: THREE.Object3D, rows: { digits: number; h: number; x: number; y: number }[], z: number): (row: number, value: number) => void {
  const long = new THREE.Shape([[-0.5, 0], [-0.4, 0.1], [0.4, 0.1], [0.5, 0], [0.4, -0.1], [-0.4, -0.1]].map(([x, y]) => new THREE.Vector2(x, y)));
  const g = new THREE.ShapeGeometry(long);
  const total = rows.reduce((s, r) => s + r.digits * 7, 0);
  const m = new THREE.InstancedMesh(g, new THREE.MeshBasicMaterial({ color: "#ffffff", toneMapped: false }), total);
  m.name = "figures";
  m.frustumCulled = false;
  const at = new THREE.Matrix4();
  const [lit, dark] = [new THREE.Color("#ff9a2e"), new THREE.Color("#1c1208")];
  // Top, upper left, upper right, middle, lower left, lower right, foot.
  const SEG = [[0, 1, 0], [-0.5, 0.5, 1], [0.5, 0.5, 1], [0, 0, 0], [-0.5, -0.5, 1], [0.5, -0.5, 1], [0, -1, 0]] as const;
  const ON = [[0, 1, 2, 4, 5, 6], [2, 5], [0, 2, 3, 4, 6], [0, 2, 3, 5, 6], [1, 2, 3, 5], [0, 1, 3, 5, 6], [0, 1, 3, 4, 5, 6], [0, 2, 5], [0, 1, 2, 3, 4, 5, 6], [0, 1, 2, 3, 5, 6]];
  let k = 0;
  const starts = rows.map(({ digits, h, x, y }) => {
    const from = k;
    const w = h * 0.5;
    for (let d = 0; d < digits; d++)
      for (const [sx, sy, up] of SEG) {
        const slant = 0.1 * sy * h * 0.5;
        at.makeRotationZ(up ? Math.PI / 2 - 0.1 : 0).scale(v3((up ? h / 2 : w) * 0.93, h * 0.75, 1)).setPosition(x + d * w * 1.52 + sx * w + slant, y + (sy * h) / 2, z);
        m.setMatrixAt(k++, at);
      }
    return from;
  });
  for (let i = 0; i < total; i++) m.setColorAt(i, dark);
  parent.add(m);
  const shown = rows.map(() => NaN);
  return (row, value) => {
    if (shown[row] === value) return;
    shown[row] = value;
    let left = value;
    for (let d = rows[row]!.digits - 1; d >= 0; d--) {
      // Nothing is lit in front of the first figure.
      const on = left || d === rows[row]!.digits - 1 ? ON[left % 10]! : undefined;
      for (let s = 0; s < 7; s++) m.setColorAt(starts[row]! + d * 7 + s, on?.includes(s) ? lit : dark);
      left = Math.floor(left / 10);
    }
    m.instanceColor!.needsUpdate = true;
  };
}

/** Rubble that a break throws off, already in its places on the platen. */
function rubble(count: number): { mesh: THREE.InstancedMesh; fall(t: number): void; fade(there: number): void } {
  const r = rng(77);
  const material = concrete("broken", { own: true });
  // Transparent from the start: a material that becomes so later has to be built again.
  material.transparent = true;
  const mesh = new THREE.InstancedMesh(plain(stoneShape(4)), material, count);
  mesh.castShadow = mesh.receiveShadow = true;
  mesh.frustumCulled = false;
  const bits = Array.from({ length: count }, () => {
    const a = r() * TAU;
    const size = 0.0022 + 0.009 * r() ** 3;
    const out = PRESS.block[0] + 0.006 + 0.075 * r() ** 1.4;
    const to = v3(Math.sin(a) * Math.min(out, 0.15), size * 0.3, Math.cos(a) * out);
    return { from: v3(Math.sin(a) * R * 0.8, 0.17 + 0.16 * r(), Math.cos(a) * R * 0.8), to, size, turn: new THREE.Quaternion().setFromEuler(new THREE.Euler(r() * 6, r() * 6, r() * 6)), late: r() * 0.3 };
  });
  const [m, p, s] = [new THREE.Matrix4(), v3(), v3()];
  let fallen = -1;
  return {
    mesh,
    fade: (there) => void (material.opacity = there),
    fall(t) {
      if (t === fallen) return;
      fallen = t;
      mesh.visible = t > 0;
      for (let i = 0; i < count; i++) {
        const b = bits[i]!;
        const k = clamp01((t - b.late) / (1 - b.late));
        p.lerpVectors(b.from, b.to, k).setY(lerp(b.from.y, b.to.y, k * k));
        mesh.setMatrixAt(i, m.compose(p, b.turn, s.setScalar(k > 0 ? b.size : 1e-6)));
      }
      mesh.instanceMatrix.needsUpdate = true;
    },
  };
}

/* ---------- The machine ---------- */

export interface PressPose {
  /** Ram travel, millimetres, 0 to 63.5. With a cylinder in, it stops where the upper platen does. */
  ram: number;
  /** Load as a share of the cylinder's strength, 0 to 1. Moves the gauge, the figures and the pads. */
  load: number;
  /** The break: 0 whole, up to 0.3 hairlines, up to 1 with the pieces off. */
  crack: number;
  type: Pattern;
  /** Front door, radians open, 0 to 1.9. */
  door: number;
  /** Tilt of the ball seat while it hangs free, radians. */
  tilt: number;
  /** Lever: 0 retract, 1 hold, 2 metered advance, 3 full advance. */
  valve: number;
  /** Rate knob and pump shaft, radians. */
  rate: number;
  pump: number;
  /** What the upper figures show, lbf. Worked out from the load if left alone. */
  show?: number;
  /** How much of the cylinder and its crumbs is there: it can fade out and another in its place fade in. */
  there: number;
}
export interface Press {
  group: THREE.Group;
  specimen: Specimen;
  /** Ram travel at which the cylinder meets the upper platen, mm. */
  contact: number;
  /** What of it stands still, for the light it takes from its surroundings. */
  blocks: Block[];
  set(pose: Partial<PressPose>): void;
}

export interface PressOptions {
  detail?: "full" | "light";
  caps?: boolean;
  /** Pa: what a `load` of 1 stands for. */
  strength?: number;
  seed?: number;
  empty?: boolean;
  label?: [string, string];
}
export const makePress = (o?: PressOptions): Press => atOnce(pressInSteps(o));
/** The same in short steps, for `slowly`. */
export function* pressInSteps(o: PressOptions = {}): Generator<void, Press> {
  const fine = o.detail !== "light";
  const seg = fine ? 48 : 16;
  const caps = o.caps ?? true;
  /** Pa. */
  const strength = o.strength ?? 38.6e6;
  const P = PRESS;
  const { box, prism } = plainer(fine);
  const group = new THREE.Group();
  const fixed = new THREE.Group();
  const glass = new THREE.Group();
  const paintwork = enamel();
  const frame = slate();

  // Stand: two side plates that carry the lower crosshead by its ends.
  const wide = 0.52;
  const deep = 0.36;
  for (const s of sides) {
    const x = s * (wide / 2 + 0.0065);
    prism(fixed, frame, [[-0.17, 0.03], [0.17, 0.03], [0.17, 0.12], [0.15, 0.2], [0.15, 0.6], [-0.15, 0.6], [-0.15, 0.2], [-0.17, 0.12]], 0.013, "zy", x, { bevel: 0.0015 });
    box(fixed, frame, 0.07, 0.012, 0.4, x + s * 0.028, 0.036, 0, { r: 0.002 });
    for (const z of [-0.17, 0.17]) {
      cyl(fixed, neoprene, 0.028, 0.014, x + s * 0.034, 0.007, z, { seg: fine ? 20 : 8 });
      cyl(fixed, zinc, 0.0065, 0.05, x + s * 0.034, 0.04, z, { seg: 8 });
      if (fine) nut(fixed, zinc, 0.019, 0.009, x + s * 0.034, 0.042, z);
    }
    if (fine) for (const [y, z] of [[0.5, -0.1], [0.5, 0], [0.5, 0.1], [0.565, -0.1], [0.565, 0], [0.565, 0.1]] as const) screw(fixed, x + s * 0.0065, y, z, 0.011, v3(s, 0, 0));
  }
  box(fixed, frame, wide, 0.05, 0.006, 0, 0.42, -0.148, { r: 0.001 });
  box(fixed, frame, wide, 0.022, 0.3, 0, 0.17, 0, { r: 0.003 });

  yield;
  // Two crossheads, four columns between them, pulled up tight with nuts.
  box(fixed, paintwork, wide, P.bed - P.base, deep, 0, (P.base + P.bed) / 2, 0, { r: 0.007, seg: 2 });
  box(fixed, paintwork, wide, P.top - P.crosshead, deep, 0, (P.crosshead + P.top) / 2, 0, { r: 0.007, seg: 2 });
  // What it can do, painted on, and the plate with its figures.
  const front = deep / 2;
  const middle = (P.crosshead + P.top) / 2;
  flatText(fixed, "400,000 LBF", 0.032, -0.06, middle - 0.002, front + 0.0006, "#2f4250");
  flatText(fixed, "COMPRESSION", 0.0125, -0.06, middle - 0.032, front + 0.0006, "#2f4250");
  box(fixed, zinc, 0.098, 0.058, 0.0012, 0.17, middle, front + 0.0006, { r: 0 });
  if (fine) {
    for (const [x, y] of [[-0.043, -0.023], [0.043, -0.023], [-0.043, 0.023], [0.043, 0.023]] as const) cyl(fixed, zinc, 0.0024, 0.0016, 0.17 + x, middle + y, front + 0.0018, { axis: "z", seg: 10 });
    ["1,780 KN", "PLATEN GAP 467 MM", "PISTON STROKE 63.5 MM"].forEach((line, i) => flatText(fixed, line, 0.0052, 0.17, middle + 0.011 - i * 0.0125, front + 0.0014, "#17181a"));
  }
  for (const sx of sides)
    for (const sz of sides) {
      const [x, z] = [sx * P.columnX, sz * P.columnZ];
      const r = P.columnR;
      yield;
      cyl(fixed, chrome, r, P.crosshead - P.bed, x, (P.bed + P.crosshead) / 2, z, { seg });
      for (const [y, up] of [[P.top, 1], [P.base, -1]] as const) {
        cyl(fixed, oxide, 0.055, 0.006, x, y + up * 0.003, z, { seg });
        nut(fixed, oxide, 0.095, 0.05, x, up > 0 ? y + 0.006 : y - 0.056, z, 0.3 * sx + 0.2 * sz);
        // Thread standing out of the nut.
        const thread: [number, number][] = [];
        if (fine) for (let k = 0; k < 5; k++) thread.push([r - 0.0022, k * 0.003], [r - 0.0002, k * 0.003 + 0.0015]);
        else thread.push([r - 0.001, 0], [r - 0.001, 0.015]);
        thread.push([r - 0.003, 0.0155], [r - 0.006, 0.017], [0, 0.017]);
        turn(fixed, oxide, thread, x, y + up * 0.055, z, { seg, rx: up > 0 ? 0 : Math.PI });
      }
      // Collars where the columns meet the crossheads.
      for (const [y, up] of [[P.bed, 1], [P.crosshead, -1]] as const) turn(fixed, ground, [[r + 0.011, 0], [r + 0.011, 0.012], [r + 0.009, 0.014], [r, 0.014]], x, y, z, { seg, rx: up > 0 ? 0 : Math.PI });
    }

  yield;
  // Hydraulic cylinder on the lower crosshead, its gland, and the tray that catches the rubble.
  const bed = P.bed;
  const gland = P.platen - P.plate[1] - 0.006;
  turn(fixed, frame, [[0.158, 0], [0.158, 0.022], [0.146, 0.026], [0.143, 0.03], [0.143, gland - bed - 0.022], [0.14, gland - bed - 0.018], [0.128, gland - bed - 0.018]], 0, bed, 0, { seg });
  turn(fixed, ground, [[0.131, 0], [0.131, 0.014], [0.129, 0.016], [P.ramR + 0.004, 0.016], [P.ramR + 0.001, 0.012]], 0, gland - 0.018, 0, { seg });
  turn(fixed, neoprene, [[P.ramR + 0.004, 0], [P.ramR + 0.0002, 0.003]], 0, gland - 0.003, 0, { seg });
  if (fine) {
    for (let i = 0; i < 12; i++) screw(fixed, Math.sin((i * TAU) / 12) * 0.119, gland - 0.002, Math.cos((i * TAU) / 12) * 0.119, 0.0048);
    for (let i = 0; i < 8; i++) screw(fixed, Math.sin(((i + 0.5) * TAU) / 8) * 0.151, bed + 0.022, Math.cos(((i + 0.5) * TAU) / 8) * 0.151, 0.0055);
  }
  const port = v3(0.143, bed + 0.055, 0.02);
  cyl(fixed, oxide, 0.019, 0.022, port.x + 0.006, port.y, port.z, { axis: "x", seg: 6 });

  yield;
  // Ball seat: a socket bolted under the crosshead, and three springs that carry the block in it.
  const [seatR, ballR, hang] = P.seat;
  const lip = 0.038;
  const socket: [number, number][] = [[0.079, hang], [0.079, lip + 0.006], [0.074, lip]];
  for (let i = 0; i <= 6; i++) {
    const y = lerp(lip, ballR, i / 6);
    socket.push([Math.sqrt(Math.max(0, ballR ** 2 - y * y)) + 0.0004, y]);
  }
  const faceY = P.crosshead - hang;
  // Drawn from the crosshead down, so that it faces outward.
  turn(fixed, ground, [...socket].reverse().slice(0), 0, faceY, 0, { seg });
  turn(fixed, ground, [[0.074, lip], [0.079, lip + 0.006], [0.079, hang]], 0, faceY, 0, { seg });
  for (let i = 0; i < 3; i++) {
    const a = ((i + 0.5) * TAU) / 3;
    const [x, z] = [Math.sin(a) * 0.0945, Math.cos(a) * 0.0945];
    if (fine) {
      box(fixed, oxide, 0.022, 0.012, 0.022, x, P.crosshead - 0.006, z, { ry: a, r: 0.002 });
      cyl(fixed, zinc, 0.003, 0.046, x, P.crosshead - 0.031, z, { seg: 10 });
      const wire = Array.from({ length: 41 }, (_, k) => v3(x + Math.cos(k * 1.1) * 0.0058, P.crosshead - 0.013 - k * 0.00062, z + Math.sin(k * 1.1) * 0.0058));
      tube(fixed, zinc, wire, 0.0011, { seg: 120, radial: 5 });
      nut(fixed, zinc, 0.01, 0.005, x, P.crosshead - 0.055, z);
    }
  }

  yield;
  // Guards: polycarbonate in steel frames front and back, welded mesh at the sides.
  const [gy0, gy1] = [0.612, 1.326];
  const gm = (gy0 + gy1) / 2;
  const pane = (g: THREE.Object3D, clearIn: THREE.Object3D, x: number, w: number, z: number) => {
    const t = 0.02;
    for (const s of sides) {
      box(g, yellow(), t, gy1 - gy0, 0.012, x + (s * (w - t)) / 2, gm, z, { r: 0.002 });
      box(g, yellow(), w, t, 0.012, x, s > 0 ? gy1 - t / 2 : gy0 + t / 2, z, { r: 0.002 });
    }
    box(clearIn, clear, w - 0.012, gy1 - gy0 - 0.012, 0.006, x, gm, z - 0.007, { r: 0 });
    if (fine) for (let i = 0; i < 5; i++) for (const s of sides) screw(g, x + s * (w / 2 - t / 2), lerp(gy0 + 0.03, gy1 - 0.03, i / 4), z + 0.006, 0.0035, v3(0, 0, 1));
  };
  const doorW = 0.52;
  const doorZ = 0.246;
  const axisX = -0.274;
  pane(fixed, glass, 0, doorW, -doorZ);
  for (const s of sides) {
    const x = s * 0.268;
    for (const z of [-0.236, 0.232]) box(fixed, frame, 0.014, gy1 - gy0, 0.014, x, gm, z, { r: 0.002 });
    for (const y of [gy0 + 0.007, gy1 - 0.007]) box(fixed, frame, 0.014, 0.014, 0.48, x, y, 0, { r: 0.002 });
    if (fine) {
      // Welded wire, 19 mm openings.
      for (let i = 1; i < 25; i++) cyl(fixed, zinc, 0.0011, gy1 - gy0 - 0.02, x, gm, -0.236 + i * 0.0187, { seg: 4, open: true });
      for (let i = 1; i < 37; i++) cyl(fixed, zinc, 0.0011, 0.465, x + 0.002, gy0 + 0.012 + i * 0.0187, 0, { seg: 4, open: true, axis: "z" });
    } else box(glass, clear, 0.002, gy1 - gy0, 0.46, x, gm, 0, { r: 0 });
    // Arms from the crossheads out to the guards.
    for (const y of [bed - 0.03, P.crosshead + 0.03]) for (const z of sides) box(fixed, frame, 0.03, 0.05, 0.066, s * 0.24, y, z * 0.206, { r: 0.002 });
    for (const [y, h] of [[bed - 0.005, 0.05], [P.crosshead + 0.01, 0.05]] as const) for (const z of sides) box(fixed, frame, 0.03, h, 0.012, s * 0.262, y, z * 0.236, { r: 0.002 });
  }
  yield;
  const hinges = [gy0 + 0.09, gy1 - 0.09];
  for (const y of hinges) {
    cyl(fixed, zinc, 0.0065, 0.03, axisX, y - 0.031, doorZ, { seg: 12 });
    cyl(fixed, zinc, 0.0065, 0.03, axisX, y + 0.031, doorZ, { seg: 12 });
    cyl(fixed, zinc, 0.0035, 0.1, axisX, y, doorZ, { seg: 8 });
    for (const s of sides) box(fixed, zinc, 0.012, 0.028, 0.012, axisX + 0.004, y + s * 0.031, doorZ - 0.01, { r: 0.001 });
  }
  box(fixed, zinc, 0.02, 0.06, 0.016, 0.272, gm, doorZ - 0.004, { r: 0.002 });

  yield;
  // Shelf under the bed: spare rings and a brush.
  if (fine) {
    for (const [x, y] of [[-0.13, 0.181], [-0.13, 0.217], [0.06, 0.181]] as const) {
      const n = node(fixed, x, y, 0.02);
      retainer(n, 40);
    }
    box(fixed, new THREE.MeshStandardMaterial({ name: "beech", color: "#b08a57", roughness: 0.7 }), 0.028, 0.02, 0.24, 0.2, 0.215, 0.02, { r: 0.006, ry: 0.2 });
    box(fixed, plastic, 0.022, 0.03, 0.15, 0.194, 0.194, -0.01, { r: 0.003, ry: 0.2 });
  }

  yield;
  // Console: cabinet, power unit, sloping panel.
  const con = node(fixed, 0.545, 0, 0);
  const cw = 0.457;
  for (const s of sides) {
    box(con, frame, 0.004, 0.72, 0.42, (s * cw) / 2, 0.4, 0, { r: 0 });
    for (const z of sides) box(con, frame, 0.025, 0.74, 0.025, s * (cw / 2 - 0.013), 0.41, z * 0.21, { r: 0.002 });
    if (fine) for (let i = 0; i < 9; i++) box(con, frame, 0.008, 0.005, 0.26, s * (cw / 2 + 0.003), 0.3 + i * 0.026, 0, { r: 0.001, rz: s * 0.5 });
    for (const z of [-0.18, 0.18]) cyl(con, neoprene, 0.022, 0.04, s * 0.19, 0.02, z, { seg: fine ? 18 : 8 });
  }
  box(con, frame, cw, 0.02, 0.44, 0, 0.05, 0, { r: 0.002 });
  box(con, frame, cw, 0.02, 0.44, 0, 0.77, 0, { r: 0.002 });
  box(con, frame, cw - 0.01, 0.7, 0.003, 0, 0.41, -0.215, { r: 0 });
  // Two gallons of oil, with a filler cap and a sight glass.
  const tank = { w: 0.32, h: 0.13, d: 0.2, y: 0.06 };
  box(con, paintwork, tank.w, tank.h, tank.d, -0.03, tank.y + tank.h / 2, 0.02, { r: 0.006, seg: 2 });
  box(con, paintwork, tank.w + 0.02, 0.008, tank.d + 0.02, -0.03, tank.y + tank.h + 0.004, 0.02, { r: 0.001 });
  const deckY = tank.y + tank.h + 0.008;
  cyl(con, oxide, 0.02, 0.028, 0.1, deckY + 0.014, 0.085, { seg: 20 });
  cyl(con, oxide, 0.024, 0.01, 0.1, deckY + 0.03, 0.085, { seg: 20 });
  box(con, ground, 0.03, 0.09, 0.006, 0.08, tank.y + 0.066, 0.122, { r: 0.002 });
  box(con, new THREE.MeshStandardMaterial({ name: "oil", color: "#a96f16", roughness: 0.1 }), 0.012, 0.062, 0.004, 0.08, tank.y + 0.062, 0.1245, { r: 0.001 });
  yield;
  // Motor, three quarters of a horsepower, coupled to the pump by a bell housing with a window in it.
  const my = deckY + 0.095;
  const mz = 0;
  turn(con, frame, [[0.03, -0.19], [0.07, -0.19], [0.079, -0.18], [0.079, -0.145], [0.075, -0.143], [0.075, 0.03], [0.079, 0.032], [0.079, 0.05], [0.06, 0.06], [0.02, 0.06]], -0.05, my, mz, { axis: "x", seg });
  if (fine) {
    for (let i = 0; i < 26; i++) {
      const a = (i * TAU) / 26;
      box(con, frame, 0.165, 0.012, 0.0028, -0.106, my + Math.cos(a) * 0.079, mz + Math.sin(a) * 0.079, { rx: a, r: 0 });
    }
    for (let i = 0; i < 4; i++) cyl(con, plastic, lerp(0.014, 0.058, i / 3), 0.0012, -0.2412, my, mz, { axis: "x", seg: 28 });
  }
  box(con, frame, 0.085, 0.045, 0.06, -0.11, my + 0.1, mz, { r: 0.004 });
  for (const x of [-0.165, -0.045]) box(con, frame, 0.03, 0.03, 0.16, x, deckY + 0.012, mz, { r: 0.003 });
  turn(con, zinc, [[0.06, 0], [0.06, 0.006], [0.046, 0.012]], 0.01, my, mz, { axis: "x", seg });
  for (let i = 0; i < 4; i++) {
    const a = ((i + 0.5) * TAU) / 4;
    box(con, zinc, 0.052, 0.012, 0.03, 0.046, my + Math.cos(a) * 0.042, mz + Math.sin(a) * 0.042, { rx: a, r: 0.002 });
  }
  turn(con, zinc, [[0.046, 0], [0.052, 0.004], [0.052, 0.012], [0, 0.012]], 0.072, my, mz, { axis: "x", seg });
  box(con, zinc, 0.085, 0.075, 0.07, 0.127, my, mz, { r: 0.006, seg: 2 });
  if (fine) for (const [y, z] of [[-1, -1], [-1, 1], [1, -1], [1, 1]] as const) screw(con, 0.1695, my + y * 0.028, mz + z * 0.025, 0.0045, v3(1, 0, 0));
  bar(con, zinc, v3(0.11, my - 0.036, mz), v3(0.11, deckY, mz), 0.013, 12);
  yield;
  // Manifold on the back of the panel, joined to the pump, the tank and the ram.
  const block = v3(0.03, 0.655, -0.02);
  box(con, zinc, 0.15, 0.085, 0.08, block.x, block.y, block.z, { r: 0.003 });
  box(con, frame, 0.13, 0.025, 0.06, block.x, block.y + 0.055, block.z, { r: 0.002 });
  hose(con, [v3(0.127, my + 0.05, mz), v3(0.127, my + 0.11, mz), v3(0.1, 0.5, 0.01), v3(0.07, 0.56, block.z), v3(0.07, 0.602, block.z)], 0.0085, fine);
  hose(con, [v3(-0.01, 0.602, block.z), v3(-0.01, 0.56, block.z), v3(-0.03, 0.48, -0.09), v3(0.02, 0.36, -0.12), v3(0.07, deckY + 0.05, -0.06), v3(0.07, deckY + 0.012, -0.06)], 0.0075, fine);
// The line to the ram goes through a plate in the side guard and a grommet in the cabinet.
  const wall = v3(0.268, port.y, port.z);
  box(fixed, frame, 0.005, 0.075, 0.09, wall.x, wall.y + 0.002, wall.z, { r: 0.001 });
  cyl(fixed, zinc, 0.015, 0.03, wall.x, wall.y, wall.z, { axis: "x", seg: 6 });
  hose(fixed, [port.clone().add(v3(0.014, 0, 0)), port.clone().add(v3(0.05, 0, 0)), wall.clone().add(v3(-0.05, 0, 0)), wall.clone().add(v3(-0.014, 0, 0))], 0.0095, fine);
  const enter = v3(0.545 - cw / 2, block.y, block.z);
  turn(fixed, neoprene, [[0.0105, -0.006], [0.021, -0.006], [0.021, 0.006], [0.0105, 0.006]], enter.x, enter.y, enter.z, { axis: "x", seg: fine ? 24 : 10 });
  hose(fixed, [wall.clone().add(v3(0.014, 0, 0)), wall.clone().add(v3(0.03, 0, -0.002)), enter.clone(), v3(0.42, block.y, block.z), v3(0.545 + block.x - 0.075, block.y, block.z)], 0.0095, fine);

  yield;
  const slope = 32 * deg;
  prism(con, paintwork, [[-0.2, 0.78], [0.215, 0.78], [0.215, 0.815], [0.07, 1.047], [-0.2, 1.047]], cw, "zy", 0, { bevel: 0.004 });
  const panel = node(con, 0, 0.931, 0.1425, { rx: -slope });
  box(panel, plastic, cw - 0.03, 0.235, 0.003, 0, 0, 0.003, { r: 0 });
  // Pressure gauge.
  const dialAt = v3(-0.128, 0.03, 0.0045);
  turn(panel, oxide, [[0.057, 0], [0.057, 0.014], [0.053, 0.016], [0.051, 0.016], [0.051, 0.008]], dialAt.x, dialAt.y, dialAt.z, { axis: "z", seg });
  cyl(panel, face, 0.0512, 0.004, dialAt.x, dialAt.y, dialAt.z + 0.005, { axis: "z", seg });
  const sweep = (t: number) => (225 - 270 * t) * deg;
  if (fine) {
    for (let i = 0; i <= 50; i++) {
      const a = sweep(i / 50);
      const l = i % 5 ? 0.0035 : 0.0065;
      box(panel, plastic, l, i % 5 ? 0.0005 : 0.001, 0.0004, dialAt.x + Math.cos(a) * (0.0475 - l / 2), dialAt.y + Math.sin(a) * (0.0475 - l / 2), dialAt.z + 0.0072, { rz: a, r: 0 });
    }
    for (let i = 0; i <= 10; i += 2) {
      const a = sweep(i / 10);
      flatText(panel, `${i}`, 0.0062, dialAt.x + Math.cos(a) * 0.0355, dialAt.y + Math.sin(a) * 0.0355 - 0.003, dialAt.z + 0.0073, "#17181a");
    }
    flatText(panel, "1000 PSI", 0.0045, dialAt.x, dialAt.y - 0.028, dialAt.z + 0.0073, "#17181a");
    flatText(panel, "RAM OIL", 0.0062, dialAt.x, dialAt.y - 0.071, 0.0047);
  }
  yield;
  // Lever plate, rate knob, start and stop.
  const leverAt = v3(0.035, 0.028, 0.0045);
  cyl(panel, ground, 0.03, 0.006, leverAt.x, leverAt.y, leverAt.z + 0.003, { axis: "z", seg });
  const notch = (k: number) => (120 - 60 * k) * deg;
  const knobAt = v3(0.035, -0.068, 0.0045);
  if (fine) {
    ["RETRACT", "HOLD", "METER", "FULL"].forEach((t, k) => {
      const a = notch(k) * 0.62 + 34 * deg;
      flatText(panel, t, 0.0058, leverAt.x + Math.cos(a) * 0.092, leverAt.y + Math.sin(a) * 0.066 - 0.003, 0.0047);
      box(panel, ground, 0.007, 0.0012, 0.0006, leverAt.x + Math.cos(a) * 0.043, leverAt.y + Math.sin(a) * 0.043, 0.0047, { rz: a, r: 0 });
    });
    flatText(panel, "RATE", 0.0062, knobAt.x - 0.052, knobAt.y - 0.003, 0.0047);
    flatText(panel, "PUMP", 0.0062, 0.158, 0.062, 0.0047);
  }
  for (const [y, m] of [[0.035, green], [-0.002, red]] as const) {
    turn(panel, zinc, [[0.0145, 0], [0.0145, 0.004], [0.0125, 0.006], [0.0115, 0.006]], 0.158, y, 0.0045, { axis: "z", seg: fine ? 24 : 10 });
    cyl(panel, m, 0.011, 0.007, 0.158, y, 0.0095, { axis: "z", seg: fine ? 24 : 10 });
  }
  box(panel, yellow(), 0.06, 0.06, 0.002, 0.158, -0.064, 0.005, { r: 0 });
  turn(panel, red, [[0.012, 0], [0.012, 0.014], [0.02, 0.016], [0.0215, 0.022], [0.019, 0.028], [0.01, 0.031], [0, 0.0315]], 0.158, -0.064, 0.006, { axis: "z", seg: fine ? 28 : 12 });

  yield;
  // Digital head on a yoke.
  const head = node(con, 0.02, 1.047, -0.075);
  cyl(head, oxide, 0.032, 0.008, 0, 0.004, 0, { seg: fine ? 28 : 12 });
  cyl(head, oxide, 0.012, 0.03, 0, 0.02, 0, { seg: 16 });
  box(head, oxide, 0.27, 0.005, 0.045, 0, 0.034, 0, { r: 0.001 });
  for (const s of sides) {
    box(head, oxide, 0.005, 0.085, 0.045, s * 0.134, 0.075, 0, { r: 0.001 });
    cyl(head, plastic, 0.013, 0.014, s * 0.143, 0.098, 0, { axis: "x", seg: fine ? 18 : 8 });
  }
  const readout = node(head, 0, 0.1, 0, { rx: -14 * deg });
  box(readout, plastic, 0.258, 0.152, 0.062, 0, 0.012, -0.004, { r: 0.008, seg: 2 });
  box(readout, oxide, 0.234, 0.128, 0.002, 0, 0.012, 0.0272, { r: 0 });
  if (fine) {
    flatText(readout, "LOAD LBF", 0.0062, -0.109, 0.063, 0.0285, "#c9cbc6", false);
    flatText(readout, "STRESS PSI", 0.0062, -0.109, 0.0015, 0.0285, "#c9cbc6", false);
    for (let i = 0; i < 4; i++) cyl(readout, zinc, 0.0062, 0.004, -0.004 + i * 0.027, -0.034, 0.029, { axis: "z", seg: 16 });
  }
  tube(con, plastic, [v3(0.075, 1.115, -0.11), v3(0.085, 1.1, -0.15), v3(0.09, 1.065, -0.15), v3(0.09, 1.045, -0.135)], 0.0035, { radial: 8, seg: 24 });
  const write = figures(readout, [{ digits: 6, h: 0.036, x: -0.092, y: 0.037 }, { digits: 5, h: 0.021, x: -0.1, y: -0.019 }], 0.0288);
  const figuresMesh = readout.getObjectByName("figures")!;
  // The figures change colour one by one, so they stay out of the bake.
  const keepFigures = new THREE.Group();
  keepFigures.position.set(0.545 + 0.02, 1.047 + 0.1, -0.075);
  keepFigures.rotation.x = -14 * deg;
  keepFigures.add(figuresMesh);

  const blocks = blocksOf(fixed);
  group.add(yield* bakingFree(fixed, { mudTop: 0.1, mudBottom: 0, mud: 0, dust: 0.6 }), keepFigures);
  const panes = yield* bakingFree(glass);
  panes.traverse((q) => {
    q.castShadow = false;
    q.renderOrder = 3;
  });
  group.add(panes);

  yield;
  // What the ram lifts.
  const lift = new THREE.Group();
  const lifted = new THREE.Group();
  cyl(lifted, chrome, P.ramR, 0.2, 0, P.platen - P.plate[1] - 0.1, 0, { seg: fine ? 64 : 20 });
  box(lifted, ground, P.plate[0], P.plate[1], P.plate[2], 0, P.platen - P.plate[1] / 2, 0, { r: 0.003, seg: 2 });
  const [br, bh] = P.block;
  turn(lifted, ground, [[br, 0], [br, bh - 0.0025], [br - 0.0025, bh], ...scribed(br, bh)], 0, P.platen, 0, { seg: fine ? 72 : 20 });
  if (fine) for (const s of sides) for (const z of sides) screw(lifted, s * 0.13, P.platen - 0.001, z * 0.2, 0.006);
  const seatY = P.platen + bh;
  lift.add(lifted);
  const specimen = makeSpecimen({ seed: o.seed, caps, detail: o.detail, label: o.label });
  const lowerCap = new THREE.Group();
  const upperCap = new THREE.Group();
  const pads: THREE.Mesh[] = [];
  const padOf = (g: THREE.Group) => {
    const pad = retainer(g, fine ? 64 : 20);
    pads.push(pad);
    return g;
  };
  const stand = caps ? CAP.steel + CAP.pad : 0;
  if (caps && !o.empty) {
    padOf(lowerCap).position.y = seatY;
    padOf(upperCap).rotation.x = Math.PI;
    for (const g of [lowerCap, upperCap]) {
      g.traverse((q) => ((q as THREE.Mesh).isMesh ? (q.castShadow = q.receiveShadow = true) : 0));
      lift.add(g);
    }
  }
  if (!o.empty) lift.add(specimen.group);
  yield;
  const crumbs = rubble(fine ? 90 : 12);
  crumbs.mesh.position.y = P.platen;
  if (!o.empty) lift.add(crumbs.mesh);
  const solidLift = yield* baking(lifted, { mud: 0, dust: 0 });
  lift.remove(lifted);
  lift.add(solidLift);
  group.add(lift);

  yield;
  // Upper bearing block, swinging about the middle of its own face.
  const seat = new THREE.Group();
  seat.position.y = faceY;
  const seatParts = new THREE.Group();
  const ball: [number, number][] = [];
  for (let i = 0; i <= 10; i++) {
    const y = lerp(0.0285, ballR, i / 10);
    ball.push([Math.sqrt(Math.max(0, ballR ** 2 - y * y)), y]);
  }
  turn(seatParts, ground, [[seatR - 0.0015, 0], [seatR, 0.0015], [seatR, 0.0265], [seatR - 0.002, 0.0285], ...ball], 0, 0, 0, { seg: fine ? 72 : 20 });
  turn(seatParts, ground, [[seatR - 0.0015, 0], ...scribed(seatR, 0).map(([r, y]): [number, number] => [r, -y])], 0, 0, 0, { seg: fine ? 72 : 20 });
  if (fine) for (let i = 0; i < 3; i++) {
    const a = ((i + 0.5) * TAU) / 3;
    box(seatParts, oxide, 0.02, 0.007, 0.026, Math.sin(a) * 0.09, 0.0215, Math.cos(a) * 0.09, { ry: a, r: 0.001 });
  }
  seat.add(yield* bakingFree(seatParts, { mud: 0, dust: 0 }));
  group.add(seat);

  yield;
  const door = new THREE.Group();
  door.position.set(axisX, 0, doorZ);
  const [leaf, leafGlass] = [new THREE.Group(), new THREE.Group()];
  pane(leaf, leafGlass, -axisX, doorW, 0);
  for (const y of hinges) {
    cyl(leaf, zinc, 0.0065, 0.03, 0, y, 0, { seg: 12 });
    box(leaf, zinc, 0.03, 0.026, 0.004, 0.016, y, 0.007, { r: 0.001 });
  }
  // Pull handle and turn latch.
  tube(leaf, chrome, [v3(0.505, gm - 0.06, 0.006), v3(0.505, gm - 0.06, 0.036), v3(0.505, gm + 0.06, 0.036), v3(0.505, gm + 0.06, 0.006)], 0.0055, { radial: 10, seg: 30 });
  cyl(leaf, oxide, 0.011, 0.012, 0.516, gm - 0.12, 0.01, { axis: "z", seg: fine ? 18 : 8 });
  box(leaf, oxide, 0.012, 0.044, 0.008, 0.516, gm - 0.12, 0.02, { r: 0.003 });
  if (fine) {
    box(leaf, yellow(), 0.13, 0.07, 0.0012, 0.095, gy0 + 0.062, -0.0032, { r: 0 });
    flatText(leaf, "CLOSE DOOR", 0.0105, 0.095, gy0 + 0.068, -0.0022, "#17181a");
    flatText(leaf, "BEFORE LOADING", 0.0082, 0.095, gy0 + 0.049, -0.0022, "#17181a");
  }
  const leafPane = yield* bakingFree(leafGlass);
  leafPane.traverse((q) => {
    q.castShadow = false;
    q.renderOrder = 3;
  });
  door.add(yield* bakingFree(leaf, { mud: 0, dust: 0.3 }), leafPane);
  group.add(door);

  yield;
  // Lever, knob, needle and pump coupling, each on its own axis.
  const inPanel = (at: V3, build: (g: THREE.Group) => void) => {
    const holder = new THREE.Group();
    holder.position.set(0.545, 0.931, 0.1425);
    holder.rotation.x = -slope;
    const arm = new THREE.Group();
    arm.position.copy(at);
    const parts = new THREE.Group();
    build(parts);
    arm.add(bakeFree(parts, { mud: 0, dust: 0 }));
    holder.add(arm);
    group.add(holder);
    return arm;
  };
  const lever = inPanel(leverAt, (g) => {
    cyl(g, oxide, 0.016, 0.016, 0, 0, 0.014, { axis: "z", seg: fine ? 24 : 10 });
    bar(g, chrome, v3(0.008, 0, 0.018), v3(0.062, 0, 0.034), 0.0042, 12);
    sphere(g, red, 0.0125, 0.068, 0, 0.036, { seg: fine ? 20 : 10 });
  });
  yield;
  const knob = inPanel(knobAt, (g) => {
    turn(g, plastic, [[0.02, 0], [0.02, 0.004], [0.0165, 0.006], [0.0158, 0.022], [0.0145, 0.024], [0, 0.024]], 0, 0, 0, { axis: "z", seg: fine ? 30 : 12 });
    if (fine) for (let i = 0; i < 18; i++) box(g, plastic, 0.0016, 0.0024, 0.016, Math.cos((i * TAU) / 18) * 0.0165, Math.sin((i * TAU) / 18) * 0.0165, 0.013, { rz: (i * TAU) / 18, r: 0 });
    box(g, face, 0.0016, 0.012, 0.0006, 0, 0.0085, 0.0242, { r: 0 });
  });
  yield;
  const needle = inPanel(v3(dialAt.x, dialAt.y, dialAt.z + 0.009), (g) => {
    box(g, plastic, 0.052, 0.0013, 0.0008, 0.016, 0, 0, { r: 0 });
    cyl(g, plastic, 0.0045, 0.003, 0, 0, 0, { axis: "z", seg: 16 });
  });
  if (fine) {
    const g = new THREE.Mesh(new THREE.CircleGeometry(0.0512, 40), lens);
    const holder = new THREE.Group();
    holder.position.set(0.545, 0.931, 0.1425);
    holder.rotation.x = -slope;
    g.position.set(dialAt.x, dialAt.y, dialAt.z + 0.0145);
    holder.add(g);
    group.add(holder);
  }
  const shaft = new THREE.Group();
  shaft.position.set(0.545 + 0.045, my, mz);
  {
    const g = new THREE.Group();
    cyl(g, ground, 0.009, 0.07, 0, 0, 0, { axis: "x", seg: 14 });
    for (const x of [-0.011, 0.011]) {
      cyl(g, oxide, 0.024, 0.014, x, 0, 0, { axis: "x", seg: fine ? 24 : 10 });
      for (let i = 0; i < 3; i++) box(g, oxide, 0.012, 0.01, 0.01, x * 0.4, Math.cos((i * TAU) / 3 + (x > 0 ? 1 : 0)) * 0.017, Math.sin((i * TAU) / 3 + (x > 0 ? 1 : 0)) * 0.017, { rx: (i * TAU) / 3, r: 0.001 });
    }
    shaft.add(bakeFree(g, { mud: 0, dust: 0 }));
  }
  group.add(shaft);

  const contact = P.crosshead - hang - (seatY + 2 * stand + H);
  const pose: PressPose = { ram: 0, load: 0, crack: 0, type: 1, door: 0, tilt: 0, valve: 1, rate: 0, pump: 0, there: 1 };
  const areaIn = (Math.PI * (R / 0.0254) ** 2);
  const api: Press = {
    group, specimen,
    contact: contact * 1000,
    blocks,
    set(next) {
      Object.assign(pose, next);
      const shrink = o.empty ? 0 : specimen.set(pose.type, clamp01(pose.crack));
      // The ram goes no further than the specimen lets it: what is left is the give of the two pads.
      const free = o.empty ? P.stroke : contact + shrink;
      const give = caps ? CYLINDER.give * Math.sqrt(clamp01(pose.load)) : 0;
      const ram = Math.min(P.stroke, Math.max(0, Math.min(pose.ram / 1000, free + give)));
      const squeeze = Math.max(0, ram - free);
      lift.position.y = ram;
      if (!o.empty) {
        specimen.group.position.y = seatY + stand - squeeze / 2;
        upperCap.position.y = seatY + 2 * stand + H - shrink - squeeze;
        // The upper half of a sheared cylinder takes its ring along.
        upperCap.position.x = pose.type === 4 && pose.crack > 0.002 ? specimen.pieces()[1]?.node.position.x ?? 0 : 0;
        for (const p of pads) p.scale.y = 1 - squeeze / 2 / CAP.pad;
        crumbs.fall(clamp01((pose.crack - 0.35) / 0.65));
        specimen.fade(pose.there);
        crumbs.fade(pose.there);
      }
      const gap = Math.max(0, free - ram);
      seat.rotation.z = Math.max(-P.tilt, Math.min(P.tilt, pose.tilt)) * smoothstep(0, 0.006, gap);
      door.rotation.y = -Math.max(0, Math.min(P.door, pose.door));
      lever.rotation.z = notch(pose.valve) * 0.62 + 34 * deg;
      knob.rotation.z = -pose.rate;
      shaft.rotation.x = pose.pump;
      const force = clamp01(pose.load) * strength * Math.PI * R * R;
      // Gauge: oil pressure over the ram, of 10,000 psi full scale.
      needle.rotation.z = sweep(clamp01(force / (Math.PI * P.ramR ** 2) / 6894.76 / 10000));
      const lbf = pose.show ?? force / 4.44822;
      write(0, Math.round(lbf / 10) * 10);
      write(1, Math.round(lbf / areaIn / 10) * 10);
    },
  };
  api.set({});
  return api;
}

/* ---------- Where the cylinders come from ---------- */

/** Limed water: green-grey, with a thin skin of carbonate that breaks up into rafts. */
function limeWater(w: number, d: number): THREE.Mesh {
  const S = 128;
  const n = new Noise3(12);
  const px = new Uint8Array(S * S * 4);
  for (let y = 0; y < S; y++)
    for (let x = 0; x < S; x++) {
      const raft = smoothstep(0.02, 0.16, n.fbm(x / 17, y / 17, 1, 4)) * (0.55 + 0.45 * smoothstep(0.02, 0.1, Math.abs(n.fbm(x / 9, y / 9, 5, 3))));
      px.set([lerp(96, 214, raft), lerp(116, 214, raft), lerp(108, 206, raft), lerp(120, 205, raft)], (y * S + x) * 4);
    }
  const t = new THREE.DataTexture(px, S, S);
  t.colorSpace = THREE.SRGBColorSpace;
  t.magFilter = THREE.LinearFilter;
  t.needsUpdate = true;
  const m = new THREE.Mesh(new THREE.PlaneGeometry(w, d).rotateX(-Math.PI / 2), new THREE.MeshPhysicalMaterial({ map: t, transparent: true, roughness: 0.08, envMapIntensity: 1.5, depthWrite: false }));
  m.renderOrder = 2;
  return m;
}
export const CURING = { tank: [1.22, 0.56, 0.62], water: 0.49, shelf: [1.22, 1.62, 0.46] } as const;

/** Curing tank of limed water, and moist-room shelves with moulds, stripped cylinders and spare rings. */
export interface Curing {
  group: THREE.Group;
  /** The tank, the shelf and what is on it, for the light they take from their surroundings. */
  blocks: Block[];
  /** Water level, metres above the tank's floor. */
  set(p: { level?: number }): void;
}
export const makeCuring = (o?: { detail?: "full" | "light" }): Curing => atOnce(curingInSteps(o));
/** The same in short steps, for `slowly`. */
export function* curingInSteps(o: { detail?: "full" | "light" } = {}): Generator<void, Curing> {
  const fine = o.detail !== "light";
  const seg = fine ? 48 : 16;
  const group = new THREE.Group();
  const parts = new THREE.Group();
  const [w, h, d] = CURING.tank;
  const steel = mats.galv();
  /** A thin sheet, fine enough to be darker in some places than in others. */
  const sheet = (parent: THREE.Object3D, w: number, h: number, d: number, x: number, y: number, z: number) => {
    const [i, j, k] = [w, h, d].map((q) => Math.max(1, Math.round(q / 0.07))) as [number, number, number];
    const m = new THREE.Mesh(new THREE.BoxGeometry(w, h, d, i, j, k), steel);
    m.position.set(x, y, z);
    parent.add(m);
  };
  const tank = node(parts, 0, 0.09, 0);
  // Sheet walls with a rolled rim and swaged ribs, on timbers.
  for (const s of sides) {
    sheet(tank, 0.004, h, d, (s * w) / 2, h / 2, 0);
    sheet(tank, w, h, 0.004, 0, h / 2, (s * d) / 2);
    bar(tank, steel, v3((s * w) / 2, h, -d / 2), v3((s * w) / 2, h, d / 2), 0.011, 10);
    bar(tank, steel, v3(-w / 2, h, (s * d) / 2), v3(w / 2, h, (s * d) / 2), 0.011, 10);
    for (const y of [0.17, 0.37]) {
      bar(tank, steel, v3(-w / 2, y, (s * d) / 2), v3(w / 2, y, (s * d) / 2), 0.009, 8);
      bar(tank, steel, v3((s * w) / 2, y, -d / 2), v3((s * w) / 2, y, d / 2), 0.009, 8);
    }
    for (const z of sides) sphere(tank, steel, 0.0115, (s * w) / 2, h, (z * d) / 2, { seg: 10 });
  }
  box(tank, steel, w, 0.004, d, 0, 0.002, 0, { r: 0 });
  for (const x of [-0.42, 0, 0.42]) box(parts, new THREE.MeshStandardMaterial({ name: "timber", color: "#8d7351", roughness: 0.9 }), 0.09, 0.088, d + 0.06, x, 0.044, 0, { r: 0.004 });
  cyl(tank, mats.steel(), 0.016, 0.05, w / 2 + 0.02, 0.05, 0.2, { axis: "x", seg: 14 });
  cyl(tank, mats.steel(), 0.011, 0.05, w / 2 + 0.035, 0.05, 0.2, { seg: 12 });
  box(tank, red, 0.008, 0.012, 0.075, w / 2 + 0.035, 0.082, 0.225, { r: 0.002 });
  yield;
  // Shelves: slotted angle posts and pressed trays.
  const [sw, sh, sd] = CURING.shelf;
  const rack = node(parts, 1.5, 0, 0);
  const levels = [0.12, 0.62, 1.12];
  for (const s of sides)
    for (const z of sides) {
      box(rack, steel, 0.036, sh, 0.003, s * (sw / 2 - 0.018), sh / 2, (z * sd) / 2, { r: 0 });
      box(rack, steel, 0.003, sh, 0.036, (s * sw) / 2, sh / 2, z * (sd / 2 - 0.018), { r: 0 });
      cyl(rack, neoprene, 0.022, 0.012, s * (sw / 2 - 0.016), 0.006, z * (sd / 2 - 0.016), { seg: 12 });
      if (fine) for (let i = 0; i < 40; i++) cyl(rack, plastic, 0.0042, 0.0008, s * (sw / 2 - 0.018), 0.05 + i * 0.039, z * (sd / 2 + 0.0016), { axis: "z", seg: 8 });
    }
  for (const y of [...levels, sh - 0.03]) {
    sheet(rack, sw - 0.008, 0.003, sd - 0.008, 0, y, 0);
    for (const z of sides) box(rack, steel, sw - 0.008, 0.034, 0.003, 0, y - 0.016, z * (sd / 2 - 0.005), { r: 0 });
    for (const x of sides) box(rack, steel, 0.003, 0.034, sd - 0.008, x * (sw / 2 - 0.005), y - 0.016, 0, { r: 0 });
  }
  yield;
  const near = blocksOf(parts);
  // The rows of moulds and cylinders count as one box each.
  for (const y of [levels[0]!, levels[1]!]) for (const z of [0.12, -0.1]) near.push(block(1.5, y + H / 2, z, 9 * 0.126, H, 2 * R * 0.8));
  for (const x of [-0.5, -0.36]) near.push(block(1.5 + x, levels[2]! + H / 2, 0.1, 1.77 * R, H, 1.77 * R));
  // Single-use plastic moulds: a thin cup with a beaded rim, and a domed lid with a grip ring.
  const cup = (x: number, y: number, z: number, lid: boolean, from = rack) => {
    const t = 0.0011;
    turn(from, mould, [[0, 0], [R + t - 0.003, 0], [R + t, 0.003], [R + t + 0.0007, H - 0.008], [R + 0.0044, H - 0.007], [R + 0.0044, H + 0.001], [R + 0.0002, H + 0.0015], [R, H - 0.01], [R, 0.002], [0, 0.002]], x, y, z, { seg });
    if (lid) turn(from, mould, [[R + 0.0062, H - 0.007], [R + 0.0066, H + 0.003], [R + 0.004, H + 0.0052], [R - 0.002, H + 0.0045], [R - 0.004, H + 0.0022], [0.05, H + 0.005], [0, H + 0.0068]], x, y, z, { seg });
  };
  const place = (i: number, z: number) => -0.51 + i * 0.126 + (z > 0 ? 0 : 0.02);
  for (let i = 0; i < 9; i++) {
    yield;
    for (const z of [0.12, -0.1]) cup(place(i, z), levels[0]! + 0.002, z, true);
  }
  for (let i = 0; i < 2; i++) for (let k = 0; k < 4; k++) cup(-0.5 + i * 0.14, levels[2]! + 0.002 + k * 0.014, 0.1, false);
  if (fine) {
    for (let k = 0; k < 6; k++) turn(rack, mould, [[R + 0.0062, 0], [R + 0.0066, 0.01], [R + 0.004, 0.0122], [R - 0.002, 0.0115], [R - 0.004, 0.0092], [0.05, 0.012], [0, 0.0138]], -0.1 + (k % 2) * 0.004, levels[2]! + 0.002 + k * 0.0098, 0.1, { seg });
    for (const [x, z, k] of [[0.12, 0.1, 0], [0.12, 0.1, 1], [0.33, 0.09, 0], [0.33, 0.09, 1], [0.33, 0.09, 2]] as const) retainer(node(rack, x, levels[2]! + 0.002 + k * 0.0338, z), 40);
    for (let k = 0; k < 5; k++) cyl(rack, neoprene, CAP.inner - 0.001, CAP.pad - 0.0006, 0.5, levels[2]! + 0.0085 + k * CAP.pad, 0.1, { seg: 40 });
    flatText(rack, "MOIST ROOM - 95 RH - 23 C", 0.016, 0, sh - 0.054, sd / 2 - 0.0028, "#2a2c2d");
  }
  group.add(yield* bakingFree(parts, { mudTop: 0.3, mudBottom: 0, mud: 0.15, dust: 0.35, near }));

  yield;
  // Stripped cylinders: some under water, some on the middle shelf, all marked.
  const spots: P3[] = [];
  for (let i = 0; i < 9; i++) for (const z of [-0.18, 0, 0.18]) if (i !== 6 || z < 0) spots.push([-0.52 + i * 0.128 + (z ? 0 : 0.02), 0.096, z]);
  const dry = spots.length;
  for (let i = 0; i < 9; i++) for (const z of [0.12, -0.1]) if (i !== 3 || z < 0) spots.push([1.5 + place(i, z), levels[1]! + 0.002, z]);
  const all = new THREE.InstancedMesh(wholeCylinder(fine ? 64 : 20), concrete("piece"), spots.length);
  all.castShadow = all.receiveShadow = true;
  const r = rng(5);
  const [m, q] = [new THREE.Matrix4(), new THREE.Quaternion()];
  const marks = new THREE.Group();
  for (const [i, p] of spots.entries()) {
    if (i % 4 === 0) yield;
    const a = (r() - 0.5) * 0.7;
    all.setMatrixAt(i, m.compose(v3(...p), q.setFromAxisAngle(v3(0, 1, 0), a), v3(1, 1, 1)));
    // Cylinders under water are darker, and so are damp ones.
    const [x, y, z] = [p[0], p[1] + H / 2, p[2]];
    let light = 1;
    if (i >= dry) {
      light = 0;
      for (let k = 0; k < 8; k++) {
        const [c, s] = [Math.cos((k * Math.PI) / 4), Math.sin((k * Math.PI) / 4)];
        light += open(near, x + R * c, y, z + R * s, c, 0, s, 0) / 8;
      }
    }
    all.setColorAt(i, new THREE.Color().setScalar((i < dry ? 0.5 : 0.72 + 0.2 * r()) * light));
    const g = node(marks, ...p, { ry: a });
    const set = 4100 + Math.floor(i / 3);
    g.add(new THREE.Mesh(mark(`${set}-${"ABC"[i % 3]}`, 0.0145, 0, 0.14, i), ink("#23211f")), new THREE.Mesh(mark("28D", 0.0145, 0, 0.116, i + 40), ink("#23211f")));
  }
  all.computeBoundingSphere();
  group.add(all, yield* bakingFree(marks));
  yield;
  const water = limeWater(w - 0.006, d - 0.006);
  group.add(water);
  const set = ({ level = CURING.water }: { level?: number }) => {
    water.position.y = 0.09 + Math.max(0.01, Math.min(h - 0.02, level));
  };
  set({});
  return { group, blocks: near, set };
}

/* ---------- For the studio ---------- */

/** `type2`, `specimen4`, `ground3` (no rings), `curing`, `light`, or nothing for the machine through one test. */
export function exhibit(option: string) {
  const object = new THREE.Group();
  object.add(darkness());
  const floor = new THREE.Mesh(new THREE.CircleGeometry(6, 64).rotateX(-Math.PI / 2), new THREE.MeshStandardMaterial({ color: "#23262a", roughness: 0.7 }));
  floor.receiveShadow = true;
  object.add(floor);
  const type = (Number(/\d/.exec(option)?.[0] ?? 1) || 1) as Pattern;
  if (option.startsWith("curing")) {
    object.add(makeCuring({ detail: option.includes("light") ? "light" : "full" }).group);
    return { object, grounded: true, reach: 2.4 };
  }
  if (option.startsWith("specimen") || option.startsWith("ground")) {
    const s = makeSpecimen({ caps: option.startsWith("specimen") });
    const high = PRESS.block[1] + (option.startsWith("specimen") ? CAP.steel + CAP.pad : 0);
    s.group.position.y = high;
    atOnce(s.ready(type));
    const slab = new THREE.Mesh(new THREE.CylinderGeometry(0.0945, 0.0945, high, 64), ground);
    slab.position.y = high / 2;
    slab.receiveShadow = true;
    object.add(s.group, slab);
    return { object, grounded: true, reach: 0.4, at: (t: number) => void s.set(type, t) };
  }
  const press = makePress({ detail: option.includes("light") ? "light" : "full" });
  object.add(press.group);
  atOnce(press.specimen.ready(type));
  return {
    object, grounded: true, reach: 1.2,
    // Close up in 2 s, load for 6, break at 8, down and open by 13.
    at(t: number) {
      const up = smoothstep(0, 2, t);
      const load = clamp01((t - 2) / 6);
      const gone = clamp01((t - 8) / 0.7);
      const down = smoothstep(9.5, 11, t);
      press.set({
        ram: (press.contact + 4) * up * (1 - down), load: load * (1 - 0.92 * smoothstep(0, 0.25, gone)) * (1 - down), crack: gone, type,
        door: 1.7 * smoothstep(11, 13, t), valve: t < 1.6 ? 3 : t < 8.4 ? 2 : t < 9.3 ? 1 : 0, rate: load * 0.8, pump: t * 25, tilt: 0.02,
      });
    },
  };
}
