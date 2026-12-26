/**
 * The buildings of the blocks round the jobsite. Near ones have real windows: openings with reveals, sashes, sills and
 * lintels, shopfronts, cornices and what stands on their roofs. Far ones are blocks with a printed face. Metres.
 *
 * Bricks are US modular: 8 in by 2 2/3 in with their joints. Storeys, bays and sashes are ordinary for the low commercial
 * streets of American cities. No real building is copied.
 */
import * as THREE from "three";
import { box, cyl, grime, mats, node, paint, rng } from "../../models/kit";
import { lerp } from "../../models/maths";
import { paper } from "../../models/paper";
import { still } from "../../models/still";

type P = readonly [x: number, y: number, z: number];

/** Gathers four-sided faces into one mesh. */
export class Faces {
  private readonly pos: number[] = [];
  private readonly nrm: number[] = [];
  private readonly uv: number[] = [];
  private readonly col: number[] = [];
  private readonly index: number[] = [];
  /** Corners anticlockwise from outside; `uv` runs in metres from the first corner unless given. */
  quad(a: P, b: P, c: P, d: P, color: THREE.Color, uv?: [number, number, number, number]) {
    const [ux, uy, uz] = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    const [wx, wy, wz] = [d[0] - a[0], d[1] - a[1], d[2] - a[2]];
    let [nx, ny, nz] = [uy * wz - uz * wy, uz * wx - ux * wz, ux * wy - uy * wx];
    const l = Math.hypot(nx, ny, nz) || 1;
    [nx, ny, nz] = [nx / l, ny / l, nz / l];
    const o = this.pos.length / 3;
    const [u0, v0, u1, v1] = uv ?? [0, 0, Math.hypot(ux, uy, uz), Math.hypot(wx, wy, wz)];
    this.pos.push(...a, ...b, ...c, ...d);
    this.uv.push(u0, v0, u1, v0, u1, v1, u0, v1);
    for (let i = 0; i < 4; i++) {
      this.nrm.push(nx, ny, nz);
      this.col.push(color.r, color.g, color.b);
    }
    this.index.push(o, o + 1, o + 2, o, o + 2, o + 3);
  }
  /** A block between two corners. `skip` names faces to leave out, of e, w (x), t, b (y), s, n (z). */
  block(x0: number, y0: number, z0: number, x1: number, y1: number, z1: number, color: THREE.Color, skip = "b") {
    const has = (f: string) => !skip.includes(f);
    if (has("s")) this.quad([x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1], color);
    if (has("n")) this.quad([x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0], color);
    if (has("e")) this.quad([x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1], color);
    if (has("w")) this.quad([x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0], color);
    if (has("t")) this.quad([x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0], color);
    if (has("b")) this.quad([x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1], color);
  }
  mesh(parent: THREE.Object3D, m: THREE.Material, cast = true) {
    if (!this.index.length) return;
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.Float32BufferAttribute(this.pos, 3));
    g.setAttribute("normal", new THREE.Float32BufferAttribute(this.nrm, 3));
    g.setAttribute("uv", new THREE.Float32BufferAttribute(this.uv, 2));
    g.setAttribute("color", new THREE.Float32BufferAttribute(this.col, 3));
    g.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(this.pos.length), 3));
    g.setIndex(this.index);
    const mesh = new THREE.Mesh(still(g), m);
    mesh.castShadow = cast;
    mesh.receiveShadow = true;
    parent.add(mesh);
    return mesh;
  }
}

/* ---------- Materials ---------- */

const picture = (w: number, h: number, draw: (g: CanvasRenderingContext2D) => void, color = true) => {
  const c = paper(1, 1);
  [c.width, c.height] = [w, h];
  draw(c.getContext("2d")!);
  const t = new THREE.CanvasTexture(c);
  t.wrapS = t.wrapT = THREE.RepeatWrapping;
  t.anisotropy = 8;
  if (color) t.colorSpace = THREE.SRGBColorSpace;
  return t;
};
/** Eight bricks by 24 courses in running bond: 1.625 m each way. */
const TILE = 1.6256;
function bricks() {
  const [n, m, px] = [8, 24, 1024];
  const r = rng(41);
  const map = picture(px, px, (g) => {
    g.fillStyle = "#c3bbae";
    g.fillRect(0, 0, px, px);
    const [w, h] = [px / n, px / m];
    for (let j = 0; j < m; j++)
      for (let i = -1; i < n; i++) {
        const k = 0.8 + r() * 0.26;
        const warm = (r() - 0.5) * 0.09;
        const s = (v: number) => Math.round(Math.min(255, 238 * v));
        // One brick over the seam is drawn at both ends, in one tone.
        const x = (i + (j % 2) / 2) * w;
        g.fillStyle = i < 0 ? "#cbc4ba" : `rgb(${s(k * (1 + warm))},${s(k)},${s(k * (1 - warm))})`;
        g.fillRect(x + 2.6, j * h + 2.6, w - 5.2, h - 5.2);
        g.fillStyle = "rgba(0,0,0,.18)";
        g.fillRect(x + 2.6, j * h + h - 4.4, w - 5.2, 2);
        for (let q = 0; q < 14; q++) {
          g.fillStyle = `rgba(${r() < 0.5 ? "0,0,0" : "255,255,255"},${r() * 0.1})`;
          g.fillRect(x + 4 + r() * (w - 20), j * h + 4 + r() * (h - 14), 3 + r() * 12, 2 + r() * 5);
        }
      }
  });
  map.repeat.set(1 / TILE, 1 / TILE);
  return map;
}
export interface Skins {
  brick: THREE.Material;
  plain: THREE.Material;
  glass: THREE.Material;
}
export function skins(): Skins {
  const worn = { mudAmount: 0, dustAmount: 0, variation: 1, scale: 0.12 };
  return {
    brick: grime(new THREE.MeshStandardMaterial({ name: "brick", vertexColors: true, map: bricks(), roughness: 0.92 }), worn),
    plain: grime(new THREE.MeshStandardMaterial({ name: "render", vertexColors: true, roughness: 0.88 }), worn),
    glass: new THREE.MeshPhysicalMaterial({ name: "panes", vertexColors: true, roughness: 0.06, metalness: 0, clearcoat: 1, clearcoatRoughness: 0.03, envMapIntensity: 1.5 }),
  };
}

/* ---------- A near building ---------- */

export interface House {
  /** Its plan and the side that faces the street: +z, -z, +x or -x. Windows also go on the sides named in `open`. */
  x: [number, number];
  z: [number, number];
  front: "s" | "n" | "e" | "w";
  open?: string;
  floors: number;
  ground?: number;
  storey?: number;
  bay?: number;
  window?: [w: number, h: number];
  /** Wall and trim. Without `brick` the wall is rendered smooth. */
  wall: string;
  trim: string;
  brick?: boolean;
  shop?: string;
  awning?: string;
  cornice?: number;
  /** What the roof is covered with, and whether a water tank stands on it. */
  roof?: string;
  tank?: boolean;
  seed?: number;
}
const PANES = ["#1b242b", "#212c33", "#18212a", "#2b343a", "#3a3f40", "#6f6a5e"].map((c) => new THREE.Color(c));

/** Draws a house into the shared faces, and what stands on its roof into `kit`. */
export function house(o: House, wall: Faces, plain: Faces, glass: Faces, kit: THREE.Object3D, fine: boolean) {
  const r = rng(o.seed ?? 1);
  const ground = o.ground ?? 4.3;
  const storey = o.storey ?? 3.5;
  const top = ground + (o.floors - 1) * storey + 0.35;
  const [wallC, trimC] = [new THREE.Color(o.wall), new THREE.Color(o.trim)];
  const darker = wallC.clone().multiplyScalar(0.86);
  const skin = o.brick === false ? plain : wall;
  const [x0, x1] = o.x;
  const [z0, z1] = o.z;
  const sidesOf: Record<string, { long: number; at(s: number, y: number, out: number): P }> = {
    s: { long: x1 - x0, at: (s, y, q) => [x0 + s, y, z1 + q] },
    n: { long: x1 - x0, at: (s, y, q) => [x1 - s, y, z0 - q] },
    e: { long: z1 - z0, at: (s, y, q) => [x1 + q, y, z1 - s] },
    w: { long: z1 - z0, at: (s, y, q) => [x0 - q, y, z0 + s] },
  };
  /** A flat piece of a face. Its texture stays on one grid, so courses meet round windows. */
  const piece = (to: Faces, f: (typeof sidesOf)[string], s0: number, y0: number, s1: number, y1: number, out: number, c: THREE.Color) => {
    if (s1 - s0 < 1e-3 || y1 - y0 < 1e-3) return;
    to.quad(f.at(s0, y0, out), f.at(s1, y0, out), f.at(s1, y1, out), f.at(s0, y1, out), c, [s0, y0, s1, y1]);
  };
  /** A bar that stands out from the face: front, upper and under side, and its ends. */
  const bar = (to: Faces, f: (typeof sidesOf)[string], s0: number, y0: number, s1: number, y1: number, from: number, out: number, c: THREE.Color) => {
    piece(to, f, s0, y0, s1, y1, out, c);
    to.quad(f.at(s0, y1, out), f.at(s1, y1, out), f.at(s1, y1, from), f.at(s0, y1, from), c);
    to.quad(f.at(s0, y0, from), f.at(s1, y0, from), f.at(s1, y0, out), f.at(s0, y0, out), c);
    to.quad(f.at(s1, y0, out), f.at(s1, y0, from), f.at(s1, y1, from), f.at(s1, y1, out), c);
    to.quad(f.at(s0, y0, from), f.at(s0, y0, out), f.at(s0, y1, out), f.at(s0, y1, from), c);
  };
  /** An opening with its reveals, two sashes and a pane that is dark or has a blind down. */
  const opening = (f: (typeof sidesOf)[string], s0: number, y0: number, s1: number, y1: number, sashes: number) => {
    const deep = -0.14;
    if (fine) {
      const c = darker;
      skin.quad(f.at(s0, y0, 0), f.at(s0, y0, deep), f.at(s0, y1, deep), f.at(s0, y1, 0), c);
      skin.quad(f.at(s1, y0, deep), f.at(s1, y0, 0), f.at(s1, y1, 0), f.at(s1, y1, deep), c);
      skin.quad(f.at(s0, y1, deep), f.at(s1, y1, deep), f.at(s1, y1, 0), f.at(s0, y1, 0), c);
    }
    const q = fine ? deep : 0.01;
    const pane = PANES[Math.floor(r() ** 1.4 * PANES.length)]!;
    piece(glass, f, s0, y0, s1, y1, q, pane);
    if (r() < 0.3) piece(plain, f, s0 + 0.05, lerp(y0, y1, 0.35 + r() * 0.5), s1 - 0.05, y1, q + 0.004, BLIND);
    const w = 0.055;
    const frame = (a: number, b: number, c: number, d: number) => piece(plain, f, a, b, c, d, q + 0.03, trimC);
    frame(s0, y0, s0 + w, y1);
    frame(s1 - w, y0, s1, y1);
    frame(s0, y0, s1, y0 + w);
    frame(s0, y1 - w, s1, y1);
    for (let i = 1; i < sashes; i++) frame(s0, lerp(y0, y1, i / sashes) - w / 2, s1, lerp(y0, y1, i / sashes) + w / 2);
  };
  for (const side of ["s", "n", "e", "w"]) {
    const f = sidesOf[side]!;
    const isFront = side === o.front;
    if (!isFront && !o.open?.includes(side)) {
      piece(skin, f, 0, 0, f.long, top + 0.9, 0, wallC);
      continue;
    }
    const n = Math.max(1, Math.round(f.long / (o.bay ?? 2.7)));
    const step = f.long / n;
    const [w, h] = o.window ?? [1.15, 1.95];
    /* Upper floors: bands under and over the windows, and piers between. */
    let below = isFront && o.shop ? ground : 0;
    for (let k = isFront && o.shop ? 1 : 0; k < o.floors; k++) {
      const base = k ? ground + (k - 1) * storey : 0;
      const sill = base + (k ? 0.85 : 1.1);
      piece(skin, f, 0, below, f.long, sill, 0, wallC);
      for (let i = 0; i < n; i++) {
        const mid = (i + 0.5) * step;
        piece(skin, f, i * step, sill, mid - w / 2, sill + h, 0, wallC);
        piece(skin, f, mid + w / 2, sill, (i + 1) * step, sill + h, 0, wallC);
        opening(f, mid - w / 2, sill, mid + w / 2, sill + h, 2);
        if (!fine) continue;
        bar(plain, f, mid - w / 2 - 0.09, sill - 0.13, mid + w / 2 + 0.09, sill, -0.1, 0.05, trimC);
        bar(plain, f, mid - w / 2 - 0.12, sill + h, mid + w / 2 + 0.12, sill + h + 0.24, 0, 0.025, trimC);
      }
      below = sill + h;
    }
    piece(skin, f, 0, below, f.long, top + 0.9, 0, wallC);
    if (!isFront) continue;
    /* Shopfront: piers, a low panel, big panes, and a board with an awning under it. */
    if (o.shop) {
      const board = new THREE.Color(o.shop);
      const m = Math.max(1, Math.round(f.long / 5));
      const wide = f.long / m;
      for (let i = 0; i < m; i++) {
        const [a, b] = [i * wide + 0.28, (i + 1) * wide - 0.28];
        for (const [s, t] of [[i * wide, a], [b, (i + 1) * wide]] as const) bar(plain, f, s, 0, t, ground - 0.95, 0, 0.06, trimC);
        const door = a + (b - a) * (r() < 0.5 ? 0.04 : 0.72);
        bar(plain, f, a, 0, b, 0.5, -0.2, -0.02, board);
        piece(glass, f, a, 0.5, b, ground - 0.95, -0.1, PANES[Math.floor(r() * 3)]!);
        for (let k = 0; k <= 4; k++) piece(plain, f, lerp(a, b, k / 4) - 0.035, 0.5, lerp(a, b, k / 4) + 0.035, ground - 0.95, -0.06, board);
        piece(plain, f, a, 2.55, b, 2.63, -0.06, board);
        piece(glass, f, door, 0.05, door + 1, 2.5, -0.015, PANES[3]!);
        if (o.awning && r() < 0.8) {
          const c = new THREE.Color(o.awning);
          const [y1, y0, out] = [ground - 0.95, ground - 1.75, 1.25];
          const stripes = Math.round((b - a) / 0.42);
          for (let k = 0; k < stripes; k++) {
            const [s, t] = [lerp(a, b, k / stripes), lerp(a, b, (k + 1) / stripes)];
            const tone = k % 2 ? c : CANVAS;
            plain.quad(f.at(s, y0, out), f.at(t, y0, out), f.at(t, y1, 0.05), f.at(s, y1, 0.05), tone);
            plain.quad(f.at(t, y0 - 0.01, out), f.at(s, y0 - 0.01, out), f.at(s, y1 - 0.01, 0.05), f.at(t, y1 - 0.01, 0.05), tone.clone().multiplyScalar(0.7));
            piece(plain, f, s, y0 - 0.22, t, y0, out, tone);
          }
        }
      }
      bar(plain, f, 0, ground - 0.95, f.long, ground - 0.2, 0, 0.14, board);
      bar(plain, f, 0, ground - 0.2, f.long, ground, 0, 0.24, trimC);
    } else bar(plain, f, 0, ground - 0.24, f.long, ground, 0, 0.08, trimC);
    /* Cornice: a stack of mouldings on brackets. */
    const c = o.cornice ?? 0.5;
    if (c > 0) {
      bar(plain, f, -0.02, top - 0.45, f.long + 0.02, top - 0.25, 0, 0.07, trimC);
      bar(plain, f, -0.06, top + 0.1, f.long + 0.06, top + 0.28, 0, c * 0.7, trimC);
      bar(plain, f, -0.1, top + 0.28, f.long + 0.1, top + 0.5, 0, c, trimC);
      if (fine) for (let s = 0.3; s < f.long; s += 0.68) bar(plain, f, s, top - 0.25, s + 0.16, top + 0.1, 0, c * 0.6, trimC);
    }
  }
  /* Coping, the parapet's inner faces and the roof. */
  const [t, high] = [0.3, top + 0.9];
  const roof = new THREE.Color(o.roof ?? "#8b8983");
  plain.block(x0 - 0.04, high, z0 - 0.04, x1 + 0.04, high + 0.09, z0 + t, trimC, "");
  plain.block(x0 - 0.04, high, z1 - t, x1 + 0.04, high + 0.09, z1 + 0.04, trimC, "");
  plain.block(x0 - 0.04, high, z0 + t, x0 + t, high + 0.09, z1 - t, trimC, "ns");
  plain.block(x1 - t, high, z0 + t, x1 + 0.04, high + 0.09, z1 - t, trimC, "ns");
  const inner = (a: P, b: P) => skin.quad([a[0], top, a[2]], [b[0], top, b[2]], [b[0], high, b[2]], [a[0], high, a[2]], darker);
  inner([x0 + t, 0, z0 + t], [x1 - t, 0, z0 + t]);
  inner([x1 - t, 0, z1 - t], [x0 + t, 0, z1 - t]);
  inner([x0 + t, 0, z1 - t], [x0 + t, 0, z0 + t]);
  inner([x1 - t, 0, z0 + t], [x1 - t, 0, z1 - t]);
  plain.quad([x0 + t, top, z1 - t], [x1 - t, top, z1 - t], [x1 - t, top, z0 + t], [x0 + t, top, z0 + t], roof);
  roofscape(o, plain, wall, kit, top, r, fine, wallC, roof);
}
const BLIND = new THREE.Color("#b9b2a1");
const CANVAS = new THREE.Color("#ded8c8");

/** Air handlers, a stair head, vents, drains and sometimes a water tank. */
function roofscape(o: House, plain: Faces, wall: Faces, kit: THREE.Object3D, top: number, r: () => number, fine: boolean, wallC: THREE.Color, roof: THREE.Color) {
  const [x0, x1, z0, z1] = [o.x[0] + 1.6, o.x[1] - 1.6, o.z[0] + 1.6, o.z[1] - 1.6];
  const [w, d] = [x1 - x0, z1 - z0];
  if (w < 3 || d < 3) return;
  const pick = (m: number): [number, number] => [x0 + m + r() * Math.max(0, w - 2 * m), z0 + m + r() * Math.max(0, d - 2 * m)];
  // Seams of the roofing, a little lighter and darker.
  for (let s = o.z[0] + 0.9; s < o.z[1] - 1; s += 1.9) plain.block(o.x[0] + 0.32, top, s, o.x[1] - 0.32, top + 0.006, s + 0.09, roof.clone().multiplyScalar(0.8), "bnsew");
  const [hx, hz] = pick(1.8);
  if (w > 7) (o.brick === false ? plain : wall).block(hx - 1.4, top, hz - 1.8, hx + 1.4, top + 2.5, hz + 1.8, wallC), plain.block(hx - 1.5, top + 2.5, hz - 1.9, hx + 1.5, top + 2.62, hz + 1.9, roof, "");
  const metal = new THREE.Color("#a7aaa6");
  const dark = new THREE.Color("#4a4c4b");
  const units = Math.min(5, Math.round((w * d) / 55));
  for (let i = 0; i < units; i++) {
    const [x, z] = pick(1.2);
    if (Math.abs(x - hx) < 3 && Math.abs(z - hz) < 3.4) continue;
    const [a, b, h] = [0.7 + r() * 0.7, 0.6 + r() * 0.4, 0.95 + r() * 0.5];
    plain.block(x - a, top + 0.2, z - b, x + a, top + 0.2 + h, z + b, metal);
    plain.block(x - a + 0.08, top, z - b + 0.08, x + a - 0.08, top + 0.2, z + b - 0.08, dark, "tb");
    plain.block(x - a * 0.9, top + 0.35, z + b, x + a * 0.9, top + h, z + b + 0.012, dark, "bn");
    if (fine) for (const s of a > 1.05 ? [-0.5, 0.5] : [0]) cyl(kit, mats.black(), 0.34, 0.05, x + s * a, top + h + 0.225, z, { seg: 14 });
  }
  for (let i = 0; i < 4; i++) {
    const [x, z] = pick(0.4);
    if (fine) cyl(kit, mats.galv(), 0.06, 0.6, x, top + 0.3, z, { seg: 8 });
  }
  if (!o.tank) return;
  // A cedar tank on a steel stand: 12 ft across.
  const [x, z] = [x0 + w * 0.72, z0 + d * 0.36];
  const n = node(kit, x, top, z);
  const cedar = paint("#7a6248", { rough: 0.95, coat: 0 });
  for (const a of [-1, 1]) for (const b of [-1, 1]) box(n, mats.dark(), 0.16, 3.2, 0.16, a * 1.25, 1.6, b * 1.25, { r: 0 });
  for (const y of [1.3, 2.9]) for (const s of [-1, 1]) {
    box(n, mats.dark(), 2.6, 0.14, 0.1, 0, y, s * 1.25, { r: 0 });
    box(n, mats.dark(), 0.1, 0.14, 2.6, s * 1.25, y, 0, { r: 0 });
  }
  cyl(n, cedar, 1.83, 3.4, 0, 4.95, 0, { seg: fine ? 28 : 10 });
  if (fine) for (let i = 0; i < 7; i++) cyl(n, mats.dark(), 1.845, 0.03, 0, 3.4 + i * 0.5, 0, { seg: 28, open: true });
  const cap = new THREE.Mesh(new THREE.ConeGeometry(1.98, 0.95, fine ? 28 : 10), paint("#5b5a55", { rough: 0.9, coat: 0 }));
  cap.position.y = 7.1;
  n.add(cap);
}

/* ---------- The town further off ---------- */

const HUES = ["#8a5a45", "#9a6b52", "#7c4a3a", "#a38a6e", "#b1a48e", "#8d8478", "#6f5548", "#94715a"];
/** Of curtain walls: clear, blue, green and bronze glass. */
const TINTS = ["#ffffff", "#c9dcf0", "#cfe3da", "#e6d3bd", "#f4f1ea"];
/** Blocks of buildings between two distances from the site, on the same grid of streets. */
export function town(parent: THREE.Object3D, lots: { x0: number; x1: number; z0: number; z1: number }[], skip: (x: number, z: number) => boolean, fine: boolean) {
  const r = rng(77);
  // One bay and one storey: a window in a wall, and a bay of curtain wall.
  const punched = picture(128, 128, (g) => {
    g.fillStyle = "#e9e6e0";
    g.fillRect(0, 0, 128, 128);
    g.fillStyle = "#c9c4ba";
    g.fillRect(0, 122, 128, 6);
    g.fillStyle = "#26313a";
    g.fillRect(38, 30, 52, 70);
    g.fillStyle = "#cfcabf";
    g.fillRect(38, 63, 52, 4);
    g.fillRect(32, 100, 64, 7);
    g.fillRect(32, 21, 64, 9);
  });
  const curtain = picture(128, 128, (g) => {
    g.fillStyle = "#42525e";
    g.fillRect(0, 0, 128, 128);
    g.fillStyle = "#5f7382";
    g.fillRect(4, 6, 120, 86);
    g.fillStyle = "#33404a";
    g.fillRect(0, 92, 128, 36);
    g.fillStyle = "#9aa3a8";
    for (const x of [0, 62]) g.fillRect(x, 0, 4, 128);
  });
  const [low, high, tops] = [new Faces(), new Faces(), new Faces()];
  const grey = ["#8f8d87", "#7b7a75", "#a19e96", "#69675f"].map((c) => new THREE.Color(c));
  for (const lot of lots) {
    // Two rows of buildings stand back to back in a lot.
    for (const row of [0, 1]) {
      let x = lot.x0;
      while (x < lot.x1 - 6) {
        const w = Math.min(lot.x1 - x, 9 + r() * 17);
        const deep = (lot.z1 - lot.z0) / 2 - 3;
        const [z0, z1] = row ? [lot.z1 - deep * lerp(0.75, 1, r()), lot.z1] : [lot.z0, lot.z0 + deep * lerp(0.75, 1, r())];
        const [cx, cz] = [x + w / 2, (z0 + z1) / 2];
        const from = x;
        x += w + (r() < 0.25 ? 6 + r() * 9 : 0);
        if (w < 6 || skip(cx, cz) || r() < 0.06) continue;
        // Taller towards the northwest, where downtown stands.
        const down = Math.exp(-(((cx + 300) / 120) ** 2 + ((cz + 230) / 120) ** 2));
        const tower = r() < down * 0.55;
        const storeys = tower ? 10 + Math.floor(r() * 17) : 2 + Math.floor(r() * (2.6 + down * 5));
        const h = storeys * 3.7 + 0.9;
        const hue = new THREE.Color(tower ? TINTS[Math.floor(r() * TINTS.length)]! : HUES[Math.floor(r() * HUES.length)]!).multiplyScalar(tower ? 0.8 + r() * 0.35 : 0.85 + r() * 0.35);
        const f = tower ? high : low;
        const face = (a: P, b: P) => {
          const long = Math.hypot(b[0] - a[0], b[2] - a[2]);
          f.quad([a[0], 0, a[2]], [b[0], 0, b[2]], [b[0], h, b[2]], [a[0], h, a[2]], hue, [0, 0, Math.max(1, Math.round(long / 3)), h / 3.7]);
        };
        face([from, 0, z1], [from + w, 0, z1]);
        face([from + w, 0, z0], [from, 0, z0]);
        face([from + w, 0, z1], [from + w, 0, z0]);
        face([from, 0, z0], [from, 0, z1]);
        const c = grey[Math.floor(r() * 4)]!;
        tops.quad([from, h, z1], [from + w, h, z1], [from + w, h, z0], [from, h, z0], c);
        if (fine) for (let i = 0; i < 2 + (w > 14 ? 2 : 0); i++) {
          const [ux, uz, a] = [from + 1.5 + r() * (w - 3), lerp(z0, z1, 0.15 + r() * 0.7), 0.7 + r() * 1.3];
          tops.block(ux - a, h, uz - a * 0.8, ux + a, h + 1 + r() * 1.6, uz + a * 0.8, grey[Math.floor(r() * 4)]!);
        }
      }
    }
  }
  const wall = (map: THREE.Texture, rough: number, name: string) => new THREE.MeshStandardMaterial({ name, map, vertexColors: true, roughness: rough });
  low.mesh(parent, wall(punched, 0.9, "town"), false);
  high.mesh(parent, wall(curtain, 0.25, "towers"), false);
  tops.mesh(parent, new THREE.MeshStandardMaterial({ name: "tops", vertexColors: true, roughness: 0.95 }), false);
}

