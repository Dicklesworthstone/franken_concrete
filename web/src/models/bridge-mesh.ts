/**
 * The bridge shop: puts rolled sections, plates, eyebars, lacing and cut stone straight into one set of buffers, so
 * that a bridge of a thousand members is a handful of draw calls and builds in a fraction of a second.
 *
 * In full detail each vertex also knows which nodes carry it and which member it belongs to. Two small textures hold
 * the movement of every node and the load in every member, so a solver's answer moves and colours the whole bridge
 * without touching the buffers. Rivets are drawn by the shader where a seam has them, at their true pitch.
 */
import * as THREE from "three";
import { grime, noiseTexture } from "./kit";
import type { Plane } from "./bridge-plane";

export type V = readonly [x: number, y: number, z: number];
export type XY = readonly [x: number, y: number];

export interface Seam {
  /** Distance between rivets along the seam, m. */
  pitch: number;
  /** Distance from the edge of the plate to the outer rows, m. */
  edge?: number;
  /** Rows across the face. One runs down the middle. */
  rows?: number;
  /** Faces narrower than this have none, m. */
  least?: number;
}
export interface Wearing {
  /** 0..1 dust on faces that look up. */
  dust?: number;
  /** 0..1 darkening, for parts that sit in shade or soot. */
  shade?: number;
  /** 0..1 rust breaking through the paint. */
  rust?: number;
  /** 0..1 road grime. */
  mud?: number;
}
/** Which nodes carry a point: a to b by `t`, c to d by `t`, then between the two by `s`. */
export interface Grip {
  a: number;
  b: number;
  c: number;
  d: number;
  t: number;
  s: number;
}
export const NOBODY = 65535;
/** Half width that a full byte of `swell` stands for, m. Anything wider never needs thickening. */
export const SWELL = 2.54;

const UP: V = [0, 1, 0];
const sub = (a: V, b: V): V => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const dot = (a: V, b: V) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V, b: V): V => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a: V): V => {
  const l = Math.hypot(a[0], a[1], a[2]) || 1;
  return [a[0] / l, a[1] / l, a[2] / l];
};
/** The point `x` across, `y` up and `z` along from `o`, in the frame of a bar. */
const go = (o: V, s: V, u: V, d: V, x: number, y: number, z = 0): V => [
  o[0] + s[0] * x + u[0] * y + d[0] * z,
  o[1] + s[1] * x + u[1] * y + d[1] * z,
  o[2] + s[2] * x + u[2] * y + d[2] * z,
];
export const along = (a: V, b: V, t: number): V => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
export const far = (a: V, b: V) => Math.hypot(b[0] - a[0], b[1] - a[1], b[2] - a[2]);

/** A bar's own axes: along it, up its web, and across. For a level bar along x these are x, y and z. */
export function axes(a: V, b: V, up: V = UP) {
  const d = unit(sub(b, a));
  let u = sub(up, [d[0] * dot(up, d), d[1] * dot(up, d), d[2] * dot(up, d)]);
  if (Math.hypot(...u) < 1e-4) u = Math.abs(d[0]) < 0.9 ? cross(d, [1, 0, 0]) : cross(d, [0, 0, 1]);
  u = unit(u);
  return { d, u, s: cross(d, u) };
}

// ───────────────────────────── outlines, counter-clockwise, across by up ─────────────────────────────

export const rect = (w: number, h: number, x = 0, y = 0): XY[] => [
  [x - w / 2, y - h / 2],
  [x + w / 2, y - h / 2],
  [x + w / 2, y + h / 2],
  [x - w / 2, y + h / 2],
];
export const ishape = (h: number, w: number, web: number, f: number, x = 0, y = 0): XY[] =>
  (
    [
      [-w / 2, -h / 2],
      [w / 2, -h / 2],
      [w / 2, -h / 2 + f],
      [web / 2, -h / 2 + f],
      [web / 2, h / 2 - f],
      [w / 2, h / 2 - f],
      [w / 2, h / 2],
      [-w / 2, h / 2],
      [-w / 2, h / 2 - f],
      [-web / 2, h / 2 - f],
      [-web / 2, -h / 2 + f],
      [-w / 2, -h / 2 + f],
    ] as XY[]
  ).map(([a, b]) => [a + x, b + y]);
/** An angle with its heel at (x, y) and its legs toward `sx` and `sy`. */
export const angle = (leg: number, t: number, x: number, y: number, sx: number, sy: number): XY[] => {
  const p: XY[] = [
    [0, 0],
    [leg, 0],
    [leg, t],
    [t, t],
    [t, leg],
    [0, leg],
  ];
  const q = p.map(([a, b]): XY => [x + a * sx, y + b * sy]);
  return sx * sy > 0 ? q : q.reverse();
};

// ───────────────────────────── the shop ─────────────────────────────

const srgb = new THREE.Color();

export class Fab {
  /** Vertices and indices so far. */
  n = 0;
  m = 0;
  private room: number;
  private at: Float32Array;
  private nrm: Int8Array;
  private col: Uint8Array;
  private wear: Uint8Array;
  private grips: Uint16Array;
  private part: Uint16Array;
  private seam: Int16Array;
  private index: Uint32Array;
  /** Plain buffers only: which way each vertex goes when a slender part is thickened to be seen, and its half width. */
  private swell: Int8Array;
  /** That way and half width (m) for the next vertices. */
  slender: readonly [x: number, y: number, z: number, half: number] | null = null;

  private r = 200;
  private g = 200;
  private b = 200;
  private worn: Required<Wearing> = { dust: 0, shade: 0, rust: 0, mud: 0 };
  private pu = 0;
  private pv = 0;
  private rivet: Seam | null = null;
  /** The member the next parts belong to. */
  member = NOBODY;
  /** Where lacing bars and batten plates go: a second set of buffers, drawn from both sides, one face to a bar. */
  thin: Fab | null = null;
  /** Says which nodes carry a point. */
  hold: ((x: number, y: number, z: number, g: Grip) => void) | null = null;
  private readonly grip: Grip = { a: 0, b: 0, c: 0, d: 0, t: 0, s: 0 };

  constructor(
    readonly full = true,
    room = 1 << 14,
  ) {
    this.room = room;
    this.at = new Float32Array(room * 3);
    this.nrm = new Int8Array(room * 4);
    this.col = new Uint8Array(room * 4);
    const f = full ? room : 0;
    this.wear = new Uint8Array(f * 4);
    this.grips = new Uint16Array(f * 4);
    this.part = new Uint16Array(f * 4);
    this.seam = new Int16Array(f * 4);
    this.index = new Uint32Array(room * 2);
    this.swell = new Int8Array(full ? 0 : room * 4);
  }

  private grow() {
    this.room *= 2;
    const more = <T extends Float32Array | Int8Array | Uint8Array | Uint16Array | Int16Array>(old: T, k: number): T => {
      const next = new (old.constructor as new (n: number) => T)(this.room * k);
      next.set(old);
      return next;
    };
    this.at = more(this.at, 3);
    this.nrm = more(this.nrm, 4);
    this.col = more(this.col, 4);
    if (!this.full) {
      this.swell = more(this.swell, 4);
      return;
    }
    this.wear = more(this.wear, 4);
    this.grips = more(this.grips, 4);
    this.part = more(this.part, 4);
    this.seam = more(this.seam, 4);
  }

  get triangles() {
    return this.m / 3;
  }

  // ── what the next parts are made of ──

  paint(colour: string, wear: Wearing = {}): this {
    srgb.set(colour).convertLinearToSRGB();
    [this.r, this.g, this.b] = [srgb.r * 255, srgb.g * 255, srgb.b * 255];
    this.worn = { dust: wear.dust ?? 0, shade: wear.shade ?? 0, rust: wear.rust ?? 0, mud: wear.mud ?? 0 };
    return this;
  }
  /** Lightens or darkens the colour in hand, for stone laid from many blocks. */
  tone(k: number): this {
    [this.r, this.g, this.b] = [Math.min(255, this.r * k), Math.min(255, this.g * k), Math.min(255, this.b * k)];
    return this;
  }
  /** The thin shop, carrying on with the paint and grip in hand. */
  private lend(): Fab {
    const f = this.thin!;
    [f.r, f.g, f.b, f.worn, f.member, f.hold] = [this.r, this.g, this.b, this.worn, this.member, this.hold];
    return f;
  }
  rivets(seam: Seam | null): this {
    this.rivet = this.full ? seam : null;
    if (!this.rivet) this.pu = this.pv = 0;
    return this;
  }

  // ── vertices and faces ──

  put(x: number, y: number, z: number, nx: number, ny: number, nz: number, u = 0, v = 0): number {
    if (this.n === this.room) this.grow();
    const i = this.n++;
    this.at[i * 3] = x;
    this.at[i * 3 + 1] = y;
    this.at[i * 3 + 2] = z;
    const k = i * 4;
    this.nrm[k] = Math.round(nx * 127);
    this.nrm[k + 1] = Math.round(ny * 127);
    this.nrm[k + 2] = Math.round(nz * 127);
    this.col[k] = this.r;
    this.col[k + 1] = this.g;
    this.col[k + 2] = this.b;
    this.col[k + 3] = 255;
    if (!this.full) {
      const s = this.slender;
      if (s) this.swell.set([s[0] * 127, s[1] * 127, s[2] * 127, Math.min(127, (s[3] / SWELL) * 127)], k);
      return i;
    }
    const w = this.worn;
    this.wear[k] = w.mud * 255;
    this.wear[k + 1] = w.dust * Math.max(0, ny) * 255;
    this.wear[k + 2] = Math.min(1, w.shade + Math.max(0, -ny) * 0.16) * 255;
    this.wear[k + 3] = w.rust * 255;
    const g = this.grip;
    if (this.hold) this.hold(x, y, z, g);
    else g.a = g.b = g.c = g.d = g.t = g.s = 0;
    this.grips[k] = g.a;
    this.grips[k + 1] = g.b;
    this.grips[k + 2] = g.c;
    this.grips[k + 3] = g.d;
    this.part[k] = Math.max(0, Math.min(1, g.t)) * 65535;
    this.part[k + 1] = Math.max(0, Math.min(1, g.s)) * 65535;
    this.part[k + 2] = this.member;
    if (this.pu) {
      this.seam[k] = u * 256;
      this.seam[k + 1] = v * 256;
      this.seam[k + 2] = this.pu * 1000;
      this.seam[k + 3] = this.pv * 1000;
    }
    return i;
  }
  tri(a: number, b: number, c: number) {
    if (this.m + 3 > this.index.length) {
      const next = new Uint32Array(this.index.length * 2);
      next.set(this.index);
      this.index = next;
    }
    this.index[this.m++] = a;
    this.index[this.m++] = b;
    this.index[this.m++] = c;
  }
  /** Four corners in order, `w` wide from p0 to p1 and `l` long from p1 to p2, with its rivets if it has any. */
  quad(p0: V, p1: V, p2: V, p3: V, n: V) {
    let [u0, u1, v0, v1] = [0, 0, 0, 0];
    const r = this.rivet;
    if (r) {
      const [w, l] = [far(p0, p1), far(p1, p2)];
      const e = r.edge ?? 0.045;
      if (w < (r.least ?? 0.06) || l < r.pitch * 0.8) this.pu = this.pv = 0;
      else {
        const rows = r.rows ?? 2;
        this.pu = rows < 2 ? w : (w - 2 * e) / (rows - 1);
        u0 = rows < 2 ? -0.5 : -e / this.pu;
        u1 = u0 + w / this.pu;
        const run = Math.max(0.01, l - 2 * e);
        this.pv = run / Math.max(1, Math.round(run / r.pitch));
        // Counted from the middle, so that a long seam stays inside sixteen bits.
        v0 = -e / this.pv - Math.round(run / this.pv / 2);
        v1 = v0 + l / this.pv;
      }
    }
    const a = this.put(p0[0], p0[1], p0[2], n[0], n[1], n[2], u0, v0);
    this.put(p1[0], p1[1], p1[2], n[0], n[1], n[2], u1, v0);
    this.put(p2[0], p2[1], p2[2], n[0], n[1], n[2], u1, v1);
    this.put(p3[0], p3[1], p3[2], n[0], n[1], n[2], u0, v1);
    this.tri(a, a + 1, a + 2);
    this.tri(a, a + 2, a + 3);
  }
  /** A quad that works out which way it faces. */
  face(p0: V, p1: V, p2: V, p3: V) {
    this.quad(p0, p1, p2, p3, unit(cross(sub(p2, p0), sub(p3, p1))));
  }
  /** A flat polygon, counter-clockwise from the side it is seen from. */
  polygon(points: V[], n: V) {
    const [rivet, pu] = [this.rivet, this.pu];
    this.rivet = null;
    this.pu = 0;
    const flat = Math.abs(n[1]) > 0.7 ? [0, 2] : Math.abs(n[0]) > 0.7 ? [2, 1] : [0, 1];
    const at = points.map((p) => this.put(p[0], p[1], p[2], n[0], n[1], n[2]));
    if (points.length === 4) {
      this.tri(at[0]!, at[1]!, at[2]!);
      this.tri(at[0]!, at[2]!, at[3]!);
    } else {
      const shape = points.map((p) => new THREE.Vector2(p[flat[0]!]!, p[flat[1]!]!));
      for (const [a, b, c] of THREE.ShapeUtils.triangulateShape(shape, []) as [number, number, number][]) {
        const [pa, pb, pc] = [points[a]!, points[b]!, points[c]!];
        const right = dot(cross(sub(pb, pa), sub(pc, pa)), n) > 0;
        this.tri(at[a]!, at[right ? b : c]!, at[right ? c : b]!);
      }
    }
    [this.rivet, this.pu] = [rivet, pu];
  }

  // ── rolled and built-up steel ──

  /** An outline drawn from a to b. `skip` leaves out edges by number; `ends` closes it. */
  bar(outline: readonly XY[], a: V, b: V, up: V = UP, o: { ends?: boolean; open?: boolean; skip?: readonly number[] } = {}) {
    const { d, u, s } = axes(a, b, up);
    const n = outline.length;
    for (let k = 0; k < (o.open ? n - 1 : n); k++) {
      if (o.skip?.includes(k)) continue;
      const [p, q] = [outline[k]!, outline[(k + 1) % n]!];
      const [ex, ey] = [q[0] - p[0], q[1] - p[1]];
      const l = Math.hypot(ex, ey);
      if (l < 1e-6) continue;
      const out = go([0, 0, 0], s, u, d, ey / l, -ex / l);
      this.quad(go(a, s, u, d, q[0], q[1]), go(a, s, u, d, p[0], p[1]), go(b, s, u, d, p[0], p[1]), go(b, s, u, d, q[0], q[1]), out);
    }
    if (o.ends) {
      this.polygon(
        outline.map(([x, y]) => go(b, s, u, d, x, y)).reverse(),
        d,
      );
      this.polygon(
        outline.map(([x, y]) => go(a, s, u, d, x, y)),
        [-d[0], -d[1], -d[2]],
      );
    }
  }
  /** A plain rectangular bar, `w` across and `h` up. */
  beam(a: V, b: V, w: number, h: number, up: V = UP, ends = false) {
    this.bar(rect(w, h), a, b, up, { ends });
  }
  /** A block standing square to the axes. */
  block(x0: number, x1: number, y0: number, y1: number, z0: number, z1: number, o: { bottom?: boolean; top?: boolean } = {}) {
    const p = (x: number, y: number, z: number): V => [x, y, z];
    this.quad(p(x0, y0, z1), p(x1, y0, z1), p(x1, y1, z1), p(x0, y1, z1), [0, 0, 1]);
    this.quad(p(x1, y0, z0), p(x0, y0, z0), p(x0, y1, z0), p(x1, y1, z0), [0, 0, -1]);
    this.quad(p(x1, y0, z1), p(x1, y0, z0), p(x1, y1, z0), p(x1, y1, z1), [1, 0, 0]);
    this.quad(p(x0, y0, z0), p(x0, y0, z1), p(x0, y1, z1), p(x0, y1, z0), [-1, 0, 0]);
    if (o.top !== false) this.quad(p(x0, y1, z1), p(x1, y1, z1), p(x1, y1, z0), p(x0, y1, z0), [0, 1, 0]);
    if (o.bottom) this.quad(p(x0, y0, z0), p(x1, y0, z0), p(x1, y0, z1), p(x0, y0, z1), [0, -1, 0]);
  }
  /** Four corner angles, `deep` up by `wide` across, without the thin edges of their legs. */
  corners(a: V, b: V, up: V, deep: number, wide: number, leg: number, t = leg * 0.12) {
    for (const x of [-1, 1]) for (const y of [-1, 1]) this.bar(angle(leg, t, (x * wide) / 2, (y * deep) / 2, -x, -y), a, b, up, { skip: x * y > 0 ? [1, 4] : [0, 3] });
  }
  /**
   * Lacing bars zigzag over one face from a to b. `out` is the way the face looks; the bars run between lines `half`
   * either side of it. `twice` crosses them.
   */
  lace(a: V, b: V, out: V, half: number, pitch: number, o: { w?: number; t?: number; twice?: boolean; off?: number } = {}): void {
    if (this.thin) return this.lend().lace(a, b, out, half, pitch, o);
    const { d, u, s } = axes(a, b, out);
    const l = far(a, b);
    const n = Math.max(1, Math.round(l / pitch));
    const [w, t, off] = [o.w ?? 0.06, o.t ?? 0.01, o.off ?? 0];
    const rivet = this.rivet;
    for (let k = 0; k < n; k++) {
      const [z0, z1] = [(l * k) / n, (l * (k + 1)) / n];
      for (const flip of o.twice ? [1, -1] : [k % 2 ? 1 : -1]) {
        const y = off + (flip < 0 && o.twice ? t : 0);
        const p = go(a, s, u, d, -half * flip, y, z0);
        const q = go(a, s, u, d, half * flip, y, z1);
        const e = axes(p, q, out);
        const long = far(p, q) + w * 0.6;
        const mid = along(p, q, 0.5);
        const [p0, q0] = [go(mid, e.s, e.u, e.d, 0, 0, -long / 2), go(mid, e.s, e.u, e.d, 0, 0, long / 2)];
        if (this.full) this.rivets({ pitch: long, edge: w * 0.42, rows: 1, least: 0.02 });
        const c = (o0: V, x: number, h: number) => go(o0, e.s, e.u, e.d, x, h);
        this.quad(c(p0, -w / 2, t), c(p0, w / 2, t), c(q0, w / 2, t), c(q0, -w / 2, t), e.u);
      }
    }
    this.rivets(rivet);
  }
  /** A plate riveted flat on a face, seen from both sides: `w` along `x`, `h` along `y`. */
  batten(o: V, x: V, y: V, w: number, h: number, seam: Seam): void {
    if (this.thin) return this.lend().batten(o, x, y, w, h, seam);
    this.rivets(seam);
    const at = (a: number, b: number): V => go(o, x, y, [0, 0, 0], a, b);
    this.quad(at(-w / 2, -h / 2), at(w / 2, -h / 2), at(w / 2, h / 2), at(-w / 2, h / 2), cross(x, y));
    this.rivets(null);
  }
  /** A slender upright bar as two crossed strips `w` wide, for railings. */
  picket(a: V, b: V, w: number): void {
    if (this.thin) return this.lend().picket(a, b, w);
    this.rivets(null);
    for (const [x, z] of [
      [w / 2, 0],
      [0, w / 2],
    ] as const)
      this.quad([a[0] - x, a[1], a[2] - z], [a[0] + x, a[1], a[2] + z], [b[0] + x, b[1], b[2] + z], [b[0] - x, b[1], b[2] - z], [z ? -1 : 0, 0, x ? 1 : 0]);
  }
  /** A round bar, its sides shaded smooth. */
  rod(a: V, b: V, r: number, seg = 6, o: { r2?: number; ends?: boolean } = {}) {
    const { d, u, s } = axes(a, b, Math.abs(b[1] - a[1]) > 0.98 * far(a, b) ? [1, 0, 0] : UP);
    const r2 = o.r2 ?? r;
    const rivet = this.rivet;
    this.rivets(null);
    const first = this.n;
    for (let k = 0; k <= seg; k++) {
      const [x, y] = [Math.cos((k / seg) * Math.PI * 2), Math.sin((k / seg) * Math.PI * 2)];
      const out = go([0, 0, 0], s, u, d, x, y);
      for (const [o0, q] of [
        [a, r],
        [b, r2],
      ] as const) {
        const p = go(o0, s, u, d, x * q, y * q);
        this.put(p[0], p[1], p[2], out[0], out[1], out[2]);
      }
    }
    for (let k = 0; k < seg; k++) {
      const i = first + k * 2;
      this.tri(i, i + 1, i + 3);
      this.tri(i, i + 3, i + 2);
    }
    if (o.ends) {
      const ring = Array.from({ length: seg }, (_, k): XY => [Math.cos((k / seg) * Math.PI * 2), Math.sin((k / seg) * Math.PI * 2)]);
      this.polygon(
        ring.map(([x, y]) => go(b, s, u, d, x * r2, y * r2)).reverse(),
        d,
      );
      this.polygon(
        ring.map(([x, y]) => go(a, s, u, d, x * r, y * r)),
        [-d[0], -d[1], -d[2]],
      );
    }
    this.rivets(rivet);
  }
  /** A turned part: radius by distance along `axis` from `o`. Repeat a point for a hard edge. */
  turned(profile: readonly XY[], o: V, axis: V, seg = 12) {
    const { d, u, s } = axes(o, [o[0] + axis[0], o[1] + axis[1], o[2] + axis[2]], Math.abs(axis[1]) > 0.9 ? [1, 0, 0] : UP);
    const rivet = this.rivet;
    this.rivets(null);
    for (let i = 1; i < profile.length; i++) {
      const [[r0, h0], [r1, h1]] = [profile[i - 1]!, profile[i]!];
      const l = Math.hypot(r1 - r0, h1 - h0);
      if (l < 1e-6) continue;
      const [nr, nh] = [(h1 - h0) / l, (r0 - r1) / l];
      const first = this.n;
      for (let k = 0; k <= seg; k++) {
        const [x, y] = [Math.cos((k / seg) * Math.PI * 2), Math.sin((k / seg) * Math.PI * 2)];
        const out = go([0, 0, 0], s, u, d, x * nr, y * nr, nh);
        const [p, q] = [go(o, s, u, d, x * r0, y * r0, h0), go(o, s, u, d, x * r1, y * r1, h1)];
        this.put(p[0], p[1], p[2], out[0], out[1], out[2]);
        this.put(q[0], q[1], q[2], out[0], out[1], out[2]);
      }
      for (let k = 0; k < seg; k++) {
        const j = first + k * 2;
        if (r1 > 1e-6) this.tri(j, j + 1, j + 3);
        if (r0 > 1e-6) this.tri(j, j + 3, j + 2);
      }
    }
    this.rivets(rivet);
  }
  /** A flat plate `t` thick: its outline lies across `x` and `y` from `o`, and it is thick both ways from there. */
  plate(outline: readonly XY[], o: V, x: V, y: V, t: number, edges = true) {
    const n = cross(x, y);
    const at = (p: XY, h: number): V => go(o, x, y, n, p[0], p[1], h);
    const rivet = this.rivet;
    if (outline.length === 4 && rivet) {
      const [a, b, c, d] = outline as [XY, XY, XY, XY];
      this.quad(at(a, t / 2), at(b, t / 2), at(c, t / 2), at(d, t / 2), n);
      this.quad(at(b, -t / 2), at(a, -t / 2), at(d, -t / 2), at(c, -t / 2), [-n[0], -n[1], -n[2]]);
    } else {
      this.polygon(outline.map((p) => at(p, t / 2)), n);
      this.polygon(outline.map((p) => at(p, -t / 2)).reverse(), [-n[0], -n[1], -n[2]]);
    }
    this.rivets(null);
    if (edges)
      outline.forEach((p, k) => {
        const q = outline[(k + 1) % outline.length]!;
        const l = Math.hypot(q[0] - p[0], q[1] - p[1]);
        if (l < 1e-6) return;
        const out = go([0, 0, 0], x, y, n, (q[1] - p[1]) / l, -(q[0] - p[0]) / l);
        this.quad(at(p, -t / 2), at(q, -t / 2), at(q, t / 2), at(p, t / 2), out);
      });
    this.rivets(rivet);
  }
  /** A forged eyebar between two pins: `deep` in the plane of the truss and `t` thick, with round heads of radius `head`. */
  eyebar(a: V, b: V, deep: number, t: number, head: number, seg = 12, up: V = UP) {
    const { d, u, s } = axes(a, b, up);
    const l = far(a, b);
    const from = Math.asin(deep / 2 / head);
    const rivet = this.rivet;
    this.rivets(null);
    for (const [o, way] of [
      [a, 1],
      [b, -1],
    ] as const) {
      const ring: XY[] = Array.from({ length: seg + 1 }, (_, k) => {
        const q = from + ((Math.PI * 2 - 2 * from) * k) / seg;
        return [Math.cos(q) * head * way, Math.sin(q) * head * way];
      });
      for (const side of [1, -1] as const) {
        const n: V = [s[0] * side, s[1] * side, s[2] * side];
        const c = go(o, s, u, d, (side * t) / 2, 0);
        const i = this.put(c[0], c[1], c[2], n[0], n[1], n[2]);
        for (const [z, y] of ring) {
          const p = go(o, s, u, d, (side * t) / 2, y, z);
          this.put(p[0], p[1], p[2], n[0], n[1], n[2]);
        }
        for (let k = 0; k <= seg; k++) {
          const [p, q] = [i + 1 + k, i + 1 + ((k + 1) % (seg + 1))];
          if (side > 0) this.tri(i, p, q);
          else this.tri(i, q, p);
        }
      }
      const i = this.n;
      for (const [z, y] of ring) {
        const n = go([0, 0, 0], s, u, d, 0, y / head, z / head);
        for (const x of [t / 2, -t / 2]) {
          const p = go(o, s, u, d, x, y, z);
          this.put(p[0], p[1], p[2], n[0], n[1], n[2]);
        }
      }
      for (let k = 0; k < seg; k++) {
        const j = i + k * 2;
        this.tri(j, j + 3, j + 2);
        this.tri(j, j + 1, j + 3);
      }
    }
    const neck = Math.sqrt(head * head - (deep * deep) / 4) * 0.98;
    this.bar(rect(t, deep), go(a, s, u, d, 0, 0, neck), go(b, s, u, d, 0, 0, -neck), up);
    if (l < neck * 2) throw Error("An eyebar shorter than its heads");
    this.rivets(rivet);
  }
  /** An outline swept through stations, each with a place and an across direction: decks, kerbs, parapets, ribs. */
  sweep(outline: readonly XY[], stations: { o: V; s: V; u: V }[], o: { open?: boolean; ends?: boolean } = {}) {
    const n = outline.length;
    const rivet = this.rivet;
    const place = (k: number, p: XY): V => go(stations[k]!.o, stations[k]!.s, stations[k]!.u, [0, 0, 0], p[0], p[1]);
    for (let k = 1; k < stations.length; k++)
      for (let e = 0; e < (o.open ? n - 1 : n); e++) {
        const [p, q] = [outline[e]!, outline[(e + 1) % n]!];
        this.face(place(k - 1, q), place(k - 1, p), place(k, p), place(k, q));
      }
    if (o.ends) {
      const last = stations.length - 1;
      const way = (k: number) => unit(cross(stations[k]!.u, stations[k]!.s));
      this.polygon(outline.map((p) => place(last, p)).reverse(), way(last));
      const back = way(0);
      this.polygon(
        outline.map((p) => place(0, p)),
        [-back[0], -back[1], -back[2]],
      );
    }
    this.rivets(rivet);
  }

  // ── finished buffers ──

  geometry(): THREE.BufferGeometry {
    const g = new THREE.BufferGeometry();
    const { n } = this;
    g.setAttribute("position", new THREE.BufferAttribute(this.at.slice(0, n * 3), 3));
    if (this.full) {
      g.setAttribute("normal", new THREE.BufferAttribute(this.nrm.slice(0, n * 4), 4, true));
      g.setAttribute("color", new THREE.BufferAttribute(this.col.slice(0, n * 4), 4, true));
      g.setAttribute("wear", new THREE.BufferAttribute(this.wear.slice(0, n * 4), 4, true));
      g.setAttribute("grip", new THREE.BufferAttribute(this.grips.slice(0, n * 4), 4));
      g.setAttribute("part", new THREE.BufferAttribute(this.part.slice(0, n * 4), 4));
      g.setAttribute("seam", new THREE.BufferAttribute(this.seam.slice(0, n * 4), 4));
    } else {
      // Plain three.js attributes, with colours already linear, so that any material can draw them. Four numbers to a point,
      // since graphics drivers copy rows of three into rows of four.
      const [normal, color] = [new Int8Array(n * 4), new Uint16Array(n * 4).fill(65535)];
      const linear = Array.from({ length: 256 }, (_, v) => Math.round(srgb.setRGB(v / 255, 0, 0, THREE.SRGBColorSpace).r * 65535));
      for (let i = 0; i < n; i++)
        for (let k = 0; k < 3; k++) {
          normal[i * 4 + k] = this.nrm[i * 4 + k]!;
          color[i * 4 + k] = linear[this.col[i * 4 + k]!]!;
        }
      g.setAttribute("normal", new THREE.BufferAttribute(normal, 4, true));
      g.setAttribute("color", new THREE.BufferAttribute(color, 4, true));
      g.setAttribute("swell", new THREE.BufferAttribute(this.swell.slice(0, n * 4), 4, true));
    }
    const index = this.index.subarray(0, this.m);
    g.setIndex(new THREE.BufferAttribute(n < 65536 ? Uint16Array.from(index) : index.slice(), 1));
    return g;
  }
}

// ───────────────────────────── the answer from the solver, on the drawing ─────────────────────────────

/** Compression, none, tension. */
export const LOADS = ["#1f6fe0", "#a9b0b3", "#ee5a1c"] as const;

export interface LivePose {
  /** How far each node has moved up (m, so down is negative), plane by plane. */
  move: ArrayLike<number>[];
  /** What `move` is multiplied by to be seen. */
  scale: number;
  /** Load in each member from -1 (compression) to 1 (tension), plane by plane. */
  load: ArrayLike<number>[];
  /** 0 paint, 1 load colours. */
  show: number;
}

/** Puts a solver's answer for some planes into every material it dresses. */
export function live(planes: readonly Plane[]) {
  const nodes: number[] = [];
  const members: number[] = [];
  let [n, m] = [1, 0];
  for (const p of planes) {
    nodes.push(n);
    members.push(m);
    n += p.nodes.length;
    m += p.members.length;
  }
  // Node 0 is the ground, which never moves.
  const grid = (count: number) => {
    const t = new THREE.DataTexture(new Float32Array(count), count, 1, THREE.RedFormat, THREE.FloatType);
    t.needsUpdate = true;
    return t;
  };
  const [moves, loads] = [grid(n), grid(Math.max(1, m))];
  const uniforms = { bMoves: { value: moves }, bLoads: { value: loads }, bScale: { value: 0 }, bShow: { value: 0 } };

  const dress = <M extends THREE.Material>(mat: M): M => {
    const before = mat.onBeforeCompile;
    const key = mat.customProgramCacheKey();
    const depth = mat instanceof THREE.MeshDepthMaterial;
    mat.customProgramCacheKey = () => `bridge-live:${depth ? "shadow" : key}`;
    mat.onBeforeCompile = (s, r) => {
      if (!depth) before.call(mat, s, r);
      Object.assign(s.uniforms, uniforms);
      s.vertexShader = s.vertexShader
        .replace(
          "#include <common>",
          `#include <common>
attribute vec4 grip;
attribute vec4 part;
uniform sampler2D bMoves;
uniform sampler2D bLoads;
uniform float bScale;
varying vec2 vLoad;
float bAt(float k) { return texelFetch(bMoves, ivec2(int(k + .5), 0), 0).r; }`,
        )
        .replace(
          "#include <begin_vertex>",
          `#include <begin_vertex>
vec2 bMix = part.xy / 65535.0;
transformed.y += bScale * mix(mix(bAt(grip.x), bAt(grip.y), bMix.x), mix(bAt(grip.z), bAt(grip.w), bMix.x), bMix.y);
vLoad = part.z > 65534.0 ? vec2(0.0) : vec2(texelFetch(bLoads, ivec2(int(part.z + .5), 0), 0).r, 1.0);`,
        );
      if (depth) return;
      s.fragmentShader = s.fragmentShader.replace("#include <common>", "#include <common>\nuniform float bShow;\nvarying vec2 vLoad;");
    };
    return mat;
  };
  const shadow = dress(new THREE.MeshDepthMaterial({ depthPacking: THREE.RGBADepthPacking }));

  return {
    /** The number of the first node and first member of each plane. */
    nodes,
    members,
    dress,
    /** The depth material that lets shadows follow the movement. */
    shadow,
    set(p: Partial<LivePose>) {
      if (p.scale !== undefined) uniforms.bScale.value = p.scale;
      if (p.show !== undefined) uniforms.bShow.value = p.show;
      p.move?.forEach((v, k) => (moves.image.data as unknown as Float32Array).set(v, nodes[k]!));
      if (p.move) moves.needsUpdate = true;
      p.load?.forEach((v, k) => (loads.image.data as unknown as Float32Array).set(v, members[k]!));
      if (p.load) loads.needsUpdate = true;
    },
    dispose() {
      moves.dispose();
      loads.dispose();
      shadow.dispose();
    },
  };
}
export type Live = ReturnType<typeof live>;

// ───────────────────────────── materials ─────────────────────────────

const ramp = LOADS.map((c) => {
  const { r, g, b } = new THREE.Color(c);
  return `vec3(${r.toFixed(4)}, ${g.toFixed(4)}, ${b.toFixed(4)})`;
});

/** Adds to what a material already does to its shader. */
function also<M extends THREE.Material>(mat: M, key: string, patch: (s: THREE.WebGLProgramParametersWithUniforms) => void): M {
  const before = mat.onBeforeCompile;
  mat.customProgramCacheKey = () => key;
  mat.onBeforeCompile = (s, r) => {
    before.call(mat, s, r);
    patch(s);
  };
  return mat;
}
/** Vertex colours are kept as sRGB bytes, which hold dark paint better than linear ones, and four bytes of wear. */
const bytes = (s: THREE.WebGLProgramParametersWithUniforms) => {
  s.vertexShader = s.vertexShader
    .replace("attribute vec3 wear;", "attribute vec4 wear;\nvarying float vRust;")
    .replace("vWear = wear;", "vWear = wear.xyz;\nvRust = wear.w;")
    .replace("#include <color_vertex>", "#include <color_vertex>\nvColor.rgb = pow(vColor.rgb, vec3(2.2));");
  s.fragmentShader = s.fragmentShader.replace("varying vec3 vWear;", "varying vec3 vWear;\nvarying float vRust;");
};

/** Painted steel in the colours of the buffer: rivets along the seams, rust where the paint has let go. */
export function steel(l: Live, thin = false) {
  const m = grime(new THREE.MeshStandardMaterial({ color: "#ffffff", vertexColors: true, roughness: 0.46, metalness: 0.05, side: thin ? THREE.DoubleSide : THREE.FrontSide }), {
    scale: 0.21,
    mudAmount: 0.7,
    dustAmount: 0.5,
    dust: "#a79c8a",
    mud: "#57504a",
  });
  also(m, "bridge-steel", (s) => {
    bytes(s);
    s.vertexShader = s.vertexShader
      .replace("#include <common>", "#include <common>\nattribute vec4 seam;\nvarying vec4 vSeam;")
      .replace("#include <begin_vertex>", "#include <begin_vertex>\nvSeam = vec4(seam.xy / 256.0, seam.zw / 1000.0);");
    s.fragmentShader = s.fragmentShader
      .replace(
        "#include <common>",
        `#include <common>
varying vec4 vSeam;
// Rivet heads one and a half inches across. x and y: from the middle of the nearest; z: how much of it to draw.
const float bHead = .019;
vec3 bRivet() {
  if (vSeam.z <= 0.0) return vec3(1.0, 1.0, 0.0);
  vec2 at = vSeam.xy * vSeam.zw;
  vec2 c = (vSeam.xy - floor(vSeam.xy + .5)) * vSeam.zw;
  float px = max(length(vec2(dFdx(at.x), dFdy(at.x))), length(vec2(dFdx(at.y), dFdy(at.y))));
  return vec3(c / bHead, 1.0 - smoothstep(.3, 1.1, px / bHead));
}`,
      )
      .replace(
        "float gDirt = max(gMud, gDust);",
        `float gDirt = max(gMud, gDust);
vec3 bHeadAt = bRivet();
float bOut = length(bHeadAt.xy);
diffuseColor.rgb *= 1.0 - .5 * bHeadAt.z * smoothstep(1.55, 1.05, bOut) * smoothstep(.8, 1.0, bOut);
float bRust = vRust * (.35 + .9 * gDrip * gVert) + .16 * bHeadAt.z * vRust * smoothstep(2.6, 1.0, bOut);
bRust = smoothstep(.5, .72, bRust + (gA.r - .5) * .75 + (gB.b - .5) * .35 - .12) * step(.01, vRust);
diffuseColor.rgb = mix(diffuseColor.rgb, mix(vec3(.105, .036, .014), vec3(.24, .095, .035), gB.r), bRust * .85);
gDirt = max(gDirt, bRust);
vec3 bRamp = vLoad.x < 0.0 ? mix(${ramp[1]}, ${ramp[0]}, min(1.0, -vLoad.x)) : mix(${ramp[1]}, ${ramp[2]}, min(1.0, vLoad.x));
// Pins, floor and railings carry no number of their own, and fade to grey behind the members that do.
float bGrey = dot(diffuseColor.rgb, vec3(.3, .55, .15));
diffuseColor.rgb = mix(diffuseColor.rgb, mix(vec3(.09 + bGrey * .5), bRamp, vLoad.y), bShow * mix(.8, 1., vLoad.y));`,
      )
      .replace(
        "#include <normal_fragment_maps>",
        `#include <normal_fragment_maps>
if (bHeadAt.z > 0.0 && bOut < 1.0) {
  vec2 bAtM = vSeam.xy * vSeam.zw;
  vec3 bX = dFdx(-vViewPosition), bY = dFdy(-vViewPosition);
  vec2 bU = dFdx(bAtM), bV = dFdy(bAtM);
  vec3 bP = cross(bY, normal), bQ = cross(normal, bX);
  vec3 bT = bP * bU.x + bQ * bV.x, bB = bP * bU.y + bQ * bV.y;
  float bK = inversesqrt(max(max(dot(bT, bT), dot(bB, bB)), 1e-20));
  vec2 bTilt = bHeadAt.xy * .82;
  normal = normalize(mix(normal, bT * bK * bTilt.x + bB * bK * bTilt.y + normal * sqrt(1.0 - min(.96, dot(bTilt, bTilt))), bHeadAt.z));
}`,
      )
      .replace(
        "#include <emissivemap_fragment>",
        `#include <emissivemap_fragment>
totalEmissiveRadiance += bRamp * .1 * bShow * vLoad.y;`,
      );
  });
  m.name = "bridge steel";
  return l.dress(m);
}

/** Road, kerbs, sidewalks and paint lines. */
/**
 * What years of traffic leave on a road, laid out in metres. Wheels polish two paths in each lane, and oil drips between
 * them. Frost cracks the asphalt across and along the seam where two lanes were laid, and crews seal that with tar and cut
 * out what broke. Where each crack and patch lies is made up. `rOff` is the way from the middle of the carriageway.
 */
const wornRoad = (ways: readonly (readonly [number, number])[]) => `
float rWheel = 0.0, rTar = 0.0, rPatch = 0.0;
{
  float rMid = 0.0, rHalf = 0.0;
  ${ways.map(([a, b]) => `if (vGPos.z > ${a.toFixed(3)} && vGPos.z < ${b.toFixed(3)}) { rMid = ${((a + b) / 2).toFixed(4)}; rHalf = ${((b - a) / 2).toFixed(4)}; }`).join("\n  ")}
  if (rHalf > 0.0 && gN.y > 0.5 && vRust < 0.1) {
    float x = vGPos.x, rOff = vGPos.z - rMid, side = rOff > 0.0 ? 1.0 : -1.0, way = side * 3.0 + rMid;
    float px = length(vec2(dFdx(x), dFdy(x))), pz = length(vec2(dFdx(rOff), dFdy(rOff)));
    float lane = abs(rOff) - (rHalf * 0.5 - 0.16) + (textureLod(gNoise, vec2(x * 0.0041, way * 0.13), 0.0).r - 0.5) * 0.5;
    float patchy = texture2D(gNoise, vec2(x * 0.031, vGPos.z * 0.19)).g;
    rWheel = exp(-pow((abs(lane) - 0.92) / 0.3, 2.0)) * (0.55 + 0.9 * patchy);
    float oil = exp(-pow(lane / 0.27, 2.0)) * (0.35 + 1.1 * texture2D(gNoise, vec2(x * 0.017, way * 0.31)).r) * (0.45 + 1.1 * texture2D(gNoise, vec2(x * 0.23, vGPos.z * 0.9)).g);
    // Patches first, since the cracks beside them stop at their edge.
    float at = x / 21.0 + way * 0.173, cell = floor(at);
    vec4 r = vec4(rHash(vec2(cell, way)), rHash(vec2(cell, way + 7.0)), rHash(vec2(cell, way + 13.0)), rHash(vec2(cell, way + 29.0)));
    vec2 big = vec2(0.55 + 1.9 * r.y * r.y, 0.45 + 0.75 * r.z);
    vec2 box = abs(vec2((at - cell - 0.25 - 0.5 * r.w) * 21.0, lane - (r.y - 0.5) * 0.9)) - big;
    float rim = max(box.x, box.y), pp = max(px, pz);
    if (r.x < 0.42) {
      rPatch = 1.0 - smoothstep(-pp, pp, rim);
      rTar = (1.0 - smoothstep(0.02, 0.02 + pp, abs(rim))) * min(1.0, 0.03 / pp);
    }
    // Cracks across: some over both lanes, some over one.
    float across = x / 9.5 + rMid * 0.31, no = floor(across);
    float both = rHash(vec2(no, rMid)), one = rHash(vec2(no, way + 3.0));
    float bend = (textureLod(gNoise, vec2(vGPos.z * 0.045, no * 0.37), 0.0).r - 0.5) * 1.5 + (textureLod(gNoise, vec2(vGPos.z * 0.33, no * 0.61), 0.0).g - 0.5) * 0.22;
    float gap = abs((across - no - 0.3 - 0.4 * both) * 9.5 + bend);
    float seal = both < 0.3 || one < 0.28 ? (1.0 - smoothstep(0.022, 0.022 + px, gap)) * min(1.0, 0.04 / px) : 0.0;
    // Along the seam, where it has opened.
    float run = rOff - 0.24 + (textureLod(gNoise, vec2(x * 0.013, rMid), 0.0).r - 0.5) * 0.3 + (textureLod(gNoise, vec2(x * 0.17, rMid), 0.0).g - 0.5) * 0.09;
    seal = max(seal, (1.0 - smoothstep(0.018, 0.018 + pz, abs(run))) * min(1.0, 0.034 / pz) * smoothstep(0.44, 0.5, texture2D(gNoise, vec2(x * 0.0093, rMid * 0.7)).b));
    rTar = max(rTar, seal * (1.0 - rPatch));
    diffuseColor.rgb *= (1.0 + 0.2 * rWheel) * (1.0 - 0.34 * min(1.0, oil));
    diffuseColor.rgb = mix(diffuseColor.rgb, diffuseColor.rgb * (0.56 + 0.62 * r.w), rPatch);
    diffuseColor.rgb = mix(diffuseColor.rgb, vec3(0.022, 0.022, 0.024), rTar * 0.92);
  }
}`;
/** `ways` are the carriageways: from which z to which, m. */
export function paving(l: Live, ways: readonly (readonly [number, number])[]) {
  const m = grime(new THREE.MeshStandardMaterial({ color: "#ffffff", vertexColors: true, roughness: 0.93 }), { scale: 0.33, mudAmount: 0.9, dustAmount: 0.45, variation: 1 });
  also(m, "bridge-paving-2", (s) => {
    bytes(s);
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", "#include <common>\nfloat rHash(vec2 p) { return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453); }")
      .replace("roughnessFactor = mix(roughnessFactor, 0.96, gDirt);", "roughnessFactor = mix(roughnessFactor, 0.96, gDirt) - 0.2 * rWheel;\nroughnessFactor = mix(roughnessFactor, 0.5, rTar);")
      .replace(
        "float gDirt = max(gMud, gDust);",
        `float gDirt = max(gMud, gDust);
// Aggregate close to, and darker bands where wheels run and oil drips.
vec4 pG = gTri(vGPos * 2.9, gN);
float pNear = 1.0 - smoothstep(.004, .05, length(fwidth(vGPos)));
diffuseColor.rgb *= 1.0 + (pG.b - .5) * .55 * pNear + (texture2D(gNoise, vGPos.xz * vec2(.021, .19)).r - .5) * .28;
// Worn paint lines show the road through them.
diffuseColor.rgb = mix(diffuseColor.rgb, vec3(.09), vRust * smoothstep(.5, .62, pG.r * .5 + gA.g * .5));
${wornRoad(ways)}`,
      )
      .replace(
        "#include <normal_fragment_maps>",
        `#include <normal_fragment_maps>
{
  float h = pG.b * .003 * pNear;
  vec3 pX = dFdx(-vViewPosition), pY = dFdy(-vViewPosition);
  vec3 pA = cross(pY, normal), pB = cross(normal, pX);
  float pD = dot(pX, pA);
  normal = normalize(abs(pD) * normal - sign(pD) * (dFdx(h) * pA + dFdy(h) * pB));
}`,
      );
  });
  m.name = "bridge paving";
  return l.dress(m);
}

/** Rock-faced sandstone. `water` is the river level, m, where it turns dark and green. */
export function masonry(water = 0) {
  const m = grime(new THREE.MeshStandardMaterial({ color: "#ffffff", vertexColors: true, roughness: 0.95 }), { scale: 0.11, mudAmount: 0.9, dustAmount: 0.4, mud: "#3b362f" });
  also(m, "bridge-masonry", (s) => {
    bytes(s);
    s.uniforms.mWater = { value: water };
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", "#include <common>\nuniform float mWater;")
      .replace(
        "float gDirt = max(gMud, gDust);",
        `float gDirt = max(gMud, gDust);
vec4 mNear = gTri(vGPos * 1.35, gN);
diffuseColor.rgb *= .8 + .4 * mNear.r;
diffuseColor.rgb *= 1.0 - .38 * smoothstep(.52, .8, gDrip) * gVert * vRust;
float mHigh = vGPos.y - mWater + (gA.r - .5) * .7;
diffuseColor.rgb = mix(diffuseColor.rgb * vec3(.34, .37, .27), diffuseColor.rgb, smoothstep(.1, .75, mHigh));
diffuseColor.rgb *= mix(.72, 1.0, smoothstep(.6, 2.6, mHigh));`,
      )
      .replace(
        "#include <roughnessmap_fragment>",
        `#include <roughnessmap_fragment>
roughnessFactor = mix(.42, roughnessFactor, smoothstep(.0, .5, mHigh));`,
      )
      .replace(
        "#include <normal_fragment_maps>",
        `#include <normal_fragment_maps>
{
  // Broken faces: hollows a hand wide, then the grain. vWear.z is dark in the joints, which are flat.
  float h = (gTri(vGPos * .9, gN).r * .055 + mNear.b * .02 + gTri(vGPos * 4.1, gN).b * .006) * (1.0 - min(1.0, vWear.z * 2.0));
  vec3 mX = dFdx(-vViewPosition), mY = dFdy(-vViewPosition);
  vec3 mA = cross(mY, normal), mB = cross(normal, mX);
  float mD = dot(mX, mA);
  normal = normalize(abs(mD) * normal - sign(mD) * (dFdx(h) * mA + dFdy(h) * mB));
}`,
      );
  });
  m.name = "bridge masonry";
  return m;
}

/** A pier or the deck as the river mirrors it: a box, and its colour. */
export interface Mirrored {
  low: V;
  high: V;
  colour: string;
}
/**
 * A river in the plane y = 0 of its object. The ripple is sampled where `flow` metres of water have carried it, along
 * -z. Piers and deck are mirrored by tracing the reflected ray to their boxes.
 */
export function river(boxes: Mirrored[], colour = "#2f3a2c") {
  const uniforms = {
    wNoise: { value: noiseTexture() },
    wFlow: { value: 0 },
    wLow: { value: boxes.map((b) => new THREE.Vector3(...b.low)) },
    wHigh: { value: boxes.map((b) => new THREE.Vector3(...b.high)) },
    wColour: { value: boxes.map((b) => new THREE.Color(b.colour)) },
  };
  const m = new THREE.MeshStandardMaterial({ color: colour, roughness: 0.09, metalness: 0, envMapIntensity: 1.1 });
  const n = boxes.length;
  m.customProgramCacheKey = () => `bridge-river:${n}`;
  m.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, uniforms);
    s.vertexShader = s.vertexShader
      .replace("#include <common>", "#include <common>\nvarying vec3 wAt;\nvarying vec3 wEye;")
      .replace("#include <begin_vertex>", "#include <begin_vertex>\nwAt = position;\nwEye = (inverse(modelViewMatrix) * vec4(0., 0., 0., 1.)).xyz;");
    s.fragmentShader = s.fragmentShader
      .replace(
        "#include <common>",
        `#include <common>
uniform sampler2D wNoise;
uniform float wFlow;
uniform vec3 wLow[${n}];
uniform vec3 wHigh[${n}];
uniform vec3 wColour[${n}];
varying vec3 wAt;
varying vec3 wEye;
uniform mat3 normalMatrix;
float wHeight(vec2 p) {
  float h = texture2D(wNoise, vec2(p.x * .021, (p.y + wFlow) * .034)).r * .34;
  h += texture2D(wNoise, vec2(p.x * .083 + .3, (p.y + wFlow * 1.18) * .127)).g * .1;
  h += texture2D(wNoise, vec2(p.x * .19, (p.y + wFlow * .87) * .27 + .6)).a * .034;
  return h + texture2D(wNoise, p * .055 + vec2(wFlow * .02, wFlow * .061)).b * .03;
}
vec3 wNormal;
float wFade;`,
      )
      .replace(
        "#include <color_fragment>",
        `#include <color_fragment>
{
  float e = clamp(length(fwidth(wAt.xz)) * .7, .05, 3.0);
  float h = wHeight(wAt.xz);
  wNormal = vec3(h - wHeight(wAt.xz + vec2(e, 0.)), 0., h - wHeight(wAt.xz + vec2(0., e))) / e;
  wFade = 1.0 - smoothstep(60., 420., length(wEye - wAt));
  // Far off, only the long slopes are left to see.
  wNormal = normalize(vec3(wNormal.x * .55, 1. / mix(.3, 1., wFade), wNormal.z * .55));
  // Silt: paler where the current stirs it up.
  diffuseColor.rgb *= .8 + .5 * texture2D(wNoise, vec2(wAt.x * .006, (wAt.z + wFlow) * .0021)).g;
}`,
      )
      .replace("#include <normal_fragment_maps>", "#include <normal_fragment_maps>\nnormal = normalize(normalMatrix * wNormal);")
      .replace(
        "#include <opaque_fragment>",
        `{
  vec3 I = normalize(wAt - wEye);
  vec3 N = wNormal;
  // Six rays across the slopes of the ripples too small to draw, which softens the edge of what is mirrored.
  float wide = .03 + .05 * (1.0 - wFade);
  vec4 seen = vec4(0.);
  for (int k = 0; k < 6; k++) {
    float q = (float(k) - 2.5) * wide * .4;
    vec3 R = reflect(I, normalize(N + vec3(q * .6, 0., k % 2 == 0 ? q : -q)));
    R.y = max(R.y, .012);
    float best = 1e9;
    vec3 tint = vec3(0.);
    for (int i = 0; i < ${n}; i++) {
      vec3 a = (wLow[i] - wAt) / R, b = (wHigh[i] - wAt) / R;
      vec3 lo = min(a, b), hi = max(a, b);
      float t0 = max(max(lo.x, lo.y), lo.z), t1 = min(min(hi.x, hi.y), hi.z);
      if (t1 > max(t0, 0.) && t0 < best) { best = t0; tint = wColour[i]; }
    }
    if (best < 1e8) seen += vec4(tint, 1.) / 6.;
  }
  float mirror = .02 + .98 * pow(1.0 - max(0., dot(-I, N)), 5.0);
  // What the sky would have put there gives way to the pier in front of it.
  if (seen.a > 0.) outgoingLight = mix(outgoingLight, seen.rgb / seen.a * .55 + diffuseColor.rgb * .22, seen.a * min(1., mirror * 1.6 + .3));
}
#include <opaque_fragment>`,
      );
  };
  m.name = "bridge river";
  return { material: m, flow: uniforms.wFlow };
}
