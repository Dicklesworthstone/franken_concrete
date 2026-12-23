/**
 * Reinforcement: straight and bent bars gathered into one mesh, and the top deck's two mats with their laps, edge
 * hairpins, chairs, ties, column starters and caps. Metres.
 */
import * as THREE from "three";
import { cyl, paint, rng, v3, type V3 } from "./kit";
import { COLUMNS, DECK, FORM, FRAME, STEEL, inCore } from "./building-size";
import { rebarMat } from "./crane-load";
import { TAU, sides } from "./crane-steel";

/** Bars as one mesh. Each is a prism of `seg` sides through its points, with mitred bends. */
export class Bars {
  private readonly pos: number[] = [];
  private readonly nrm: number[] = [];
  private readonly uv: number[] = [];
  private readonly index: number[] = [];
  add(pts: V3[], r: number, seg = 5): this {
    const [t, x, y, last] = [v3(), v3(), v3(), v3(0.31, 0.9, 0.31)];
    let s = 0;
    const base = this.pos.length / 3;
    pts.forEach((p, i) => {
      const [a, b] = [pts[Math.max(0, i - 1)]!, pts[Math.min(pts.length - 1, i + 1)]!];
      t.subVectors(b, a).normalize();
      x.copy(last).addScaledVector(t, -last.dot(t));
      if (x.lengthSq() < 1e-3) x.set(1, 0, 0).addScaledVector(t, -t.x);
      x.normalize();
      last.copy(x);
      y.crossVectors(t, x);
      if (i) s += p.distanceTo(pts[i - 1]!);
      for (let k = 0; k <= seg; k++) {
        const q = (k / seg) * TAU;
        const [c, d] = [Math.cos(q), Math.sin(q)];
        const n = [x.x * c + y.x * d, x.y * c + y.y * d, x.z * c + y.z * d] as const;
        this.pos.push(p.x + n[0] * r, p.y + n[1] * r, p.z + n[2] * r);
        this.nrm.push(...n);
        this.uv.push(k / seg, s / (r * 1.3));
        if (i && k < seg) {
          const o = base + (i - 1) * (seg + 1) + k;
          this.index.push(o, o + 1, o + seg + 1, o + 1, o + seg + 2, o + seg + 1);
        }
      }
    });
    return this;
  }
  line(ax: number, ay: number, az: number, bx: number, by: number, bz: number, r: number, seg = 5): this {
    return this.add([v3(ax, ay, az), v3(bx, by, bz)], r, seg);
  }
  mesh(parent: THREE.Object3D, mat: THREE.Material = rebarMat()): THREE.Mesh {
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.Float32BufferAttribute(this.pos, 3));
    g.setAttribute("normal", new THREE.Float32BufferAttribute(this.nrm, 3));
    g.setAttribute("uv", new THREE.Float32BufferAttribute(this.uv, 2));
    g.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(this.pos.length), 3));
    g.setIndex(this.index);
    const m = new THREE.Mesh(g, mat);
    m.castShadow = m.receiveShadow = true;
    parent.add(m);
    return m;
  }
}

const [L, W] = [FRAME.length / 2, FRAME.width / 2];
const { bar: D, pitch, cover, stock, lap } = STEEL;
/** Heights of the bars' middles: bottom mat along z then x, top mat along x then z. */
export const LAYERS = { low: FORM + cover + D / 2, second: FORM + cover + D * 1.5, third: DECK - cover - D * 1.5, top: DECK - cover - D / 2 } as const;

/** A run of bars end to end from `a` to `b` in stock lengths, lapped side by side; `shift` staggers where the laps fall. */
function pieces(a: number, b: number, shift: number): [number, number, number][] {
  const out: [number, number, number][] = [];
  let [at, side] = [a, 0];
  let first = stock * shift;
  while (at < b - 0.05) {
    let end = Math.min(b, at + first);
    if (b - end < 1.2 && end < b) end = b - 2.4;
    out.push([at, end, side]);
    if (end >= b) break;
    at = end - lap;
    side = 1 - side;
    first = stock;
  }
  return out;
}

/** Both mats, their edge hairpins, chairs and ties, and the dowels into the core. `bare` lays every bar, and nothing else. */
export function* mats(parent: THREE.Object3D, fine: boolean, bare = false): Generator<void> {
  const g = new Bars();
  const r = rng(23);
  const seg = fine ? 5 : 3;
  const step = fine || bare ? pitch : pitch * 6;
  const end = 0.04;
  const wander = () => (r() - 0.5) * 0.012;
  const each = (span: number, f: (at: number, i: number) => void) => {
    const n = Math.round((2 * span) / step);
    for (let i = 0; i < n; i++) f(-span + step / 2 + i * step, i);
  };
  for (const [across, along, round] of [[LAYERS.second, LAYERS.low, Math.min(seg, 4)], [LAYERS.top, LAYERS.third, seg]] as const) {
    each(W, (z, i) => {
      const spans: [number, number][] = z < FRAME.core.z1 + 0.05 ? [[-L + end, FRAME.core.x0 - 0.02], [FRAME.core.x1 + 0.02, L - end]] : [[-L + end, L - end]];
      for (const [a, b] of spans)
        for (const [p, q, s] of pieces(a, b, i % 2 ? 1 : 0.55)) g.line(p, across, z + s * D + wander(), q, across, z + s * D + wander(), D / 2, round);
    });
    yield;
    each(L, (x, i) => {
      const from = x > FRAME.core.x0 - 0.05 && x < FRAME.core.x1 + 0.05 ? FRAME.core.z1 + 0.02 : -W + end;
      for (const [p, q, s] of pieces(from, W - end, i % 2 ? 1 : 0.6)) g.line(x + s * D + wander(), along, p, x + s * D + wander(), along, q, D / 2, round);
    });
  }
  yield;
  if (!fine) {
    g.mesh(parent);
    return;
  }
  // Hairpins close the free edges, one beside each bar.
  const pin = (x: number, z: number, dx: number, dz: number) => {
    const [a, b] = [LAYERS.second + D, LAYERS.third - D];
    const at = (d: number, y: number) => v3(x - dx * d, y, z - dz * d);
    g.add([at(0.55, a), at(0.035, a), at(0.035, b), at(0.55, b)], 0.005, 3);
  };
  each(W, (z) => {
    for (const s of sides) pin(s * L, z + 0.03, s, 0);
  });
  each(L, (x) => {
    pin(x + 0.03, W, 0, 1);
    if (!inCore(x, -W, 0.1)) pin(x + 0.03, -W, 0, -1);
  });
  yield;
  // Chairs of bent wire carry the top mat; they stand in the open cells of the bottom one.
  const seatY = LAYERS.third - D / 2 - 0.004;
  for (let x = -L + 0.6; x < L; x += 1.2)
    for (let z = -W + 0.6; z < W; z += 1.2) {
      if (inCore(x, z, 0.3) || COLUMNS.some(([cx, cz]) => Math.abs(cx - x) < 0.4 && Math.abs(cz - z) < 0.4)) continue;
      for (const s of sides) g.add([v3(x - 0.07, FORM + 0.002, z + s * 0.06), v3(x - 0.045, seatY, z + s * 0.035), v3(x + 0.045, seatY, z + s * 0.035), v3(x + 0.07, FORM + 0.002, z + s * 0.06)], 0.0035, 3);
    }
  yield;
  g.mesh(parent);
  yield;

  // Tie wire on every other crossing of the top mat: two loops over the upper bar, twisted off to one side.
  const tie = new THREE.BufferGeometry();
  const [w, h, o] = [0.0022, D / 2 + 0.0018, 0.011];
  const quads: number[] = [];
  for (const [u, v] of [[1, 1], [1, -1]] as const) {
    const [nx, nz] = [(-v * w) / Math.SQRT2, (u * w) / Math.SQRT2];
    const line = [[-o, -h], [0, h * 1.35], [o, -h]] as const;
    for (let i = 0; i < 2; i++) {
      const [[a, b], [c, d]] = [line[i]!, line[i + 1]!];
      const p = [[a * u - nx, b, a * v - nz], [c * u - nx, d, c * v - nz], [c * u + nx, d, c * v + nz], [a * u + nx, b, a * v + nz]];
      quads.push(...p[0]!, ...p[2]!, ...p[1]!, ...p[0]!, ...p[3]!, ...p[2]!);
    }
  }
  tie.setAttribute("position", new THREE.Float32BufferAttribute(quads, 3));
  tie.computeVertexNormals();
  const places: THREE.Matrix4[] = [];
  for (let x = -L + 0.1; x < L; x += 0.4) for (let z = -W + 0.1 + (Math.round((x + L) / 0.4) % 2) * 0.2; z < W; z += 0.4) if (!inCore(x, z, 0.1)) places.push(new THREE.Matrix4().makeTranslation(x, LAYERS.top, z));
  const ties = new THREE.InstancedMesh(tie, new THREE.MeshStandardMaterial({ name: "wire", color: "#8d8a86", metalness: 0.6, roughness: 0.5, side: THREE.DoubleSide }), places.length);
  places.forEach((p, i) => ties.setMatrixAt(i, p));
  ties.receiveShadow = true;
  ties.computeBoundingSphere();
  parent.add(ties);
}

/** Column and wall starters with their caps. Bars go into `g`, caps into `parts`. */
export function starters(g: Bars, parts: THREE.Object3D, fine: boolean): V3[] {
  const caps: V3[] = [];
  const seg = fine ? 7 : 3;
  const r = rng(5);
  const [d, o] = [STEEL.starter, 0.17];
  for (const [x, z] of COLUMNS) {
    for (const [p, q] of [[-o, -o], [0, -o], [o, -o], [o, 0], [o, o], [0, o], [-o, o], [-o, 0]] as const) {
      const top = DECK + FRAME.lap + (r() - 0.5) * 0.05;
      const lean = [(r() - 0.5) * 0.014, (r() - 0.5) * 0.014] as const;
      g.line(x + p, FORM + 0.001, z + q, x + p + lean[0], top, z + q + lean[1], d / 2, seg);
      caps.push(v3(x + p + lean[0], top, z + q + lean[1]));
    }
    if (!fine) continue;
    const k = o + d / 2 + 0.006;
    for (const y of [DECK + 0.08, DECK + 0.32, DECK + 0.62]) {
      const y1 = y + (r() - 0.5) * 0.02;
      g.add([v3(x - k + 0.07, y1, z - k), v3(x + k, y1, z - k), v3(x + k, y1, z + k), v3(x - k, y1, z + k), v3(x - k, y1, z - k), v3(x - k, y1 + 0.012, z - k + 0.09)], 0.005, 4);
    }
  }
  // Two curtains of wall bars out of the top of the core.
  const { x0, x1, z0, z1, wall, top } = FRAME.core;
  const gap = fine ? 0.25 : 1;
  const row = (ax: number, az: number, bx: number, bz: number) => {
    const len = Math.hypot(bx - ax, bz - az);
    const n = Math.round(len / gap);
    for (let i = 0; i <= n; i++) {
      const [x, z] = [ax + ((bx - ax) * i) / n, az + ((bz - az) * i) / n];
      const h = top + 0.75 + (i % 2) * 0.05;
      g.line(x, top - 0.02, z, x + (r() - 0.5) * 0.02, h, z + (r() - 0.5) * 0.02, 0.008, fine ? 5 : 3);
      if (fine) caps.push(v3(x, h, z));
    }
  };
  for (const c of [0.05, wall - 0.05]) {
    row(x0 + c, z0 + c, x1 - c, z0 + c);
    row(x0 + c, z1 - c, x1 - c, z1 - c);
    row(x0 + c, z0 + c, x0 + c, z1 - c);
    row(x1 - c, z0 + c, x1 - c, z1 - c);
  }
  void parts;
  return caps;
}
/** A plastic mushroom cap for the end of a bar. */
export function cap(fine: boolean): THREE.Group {
  const g = new THREE.Group();
  const orange = paint("#e4571b", { rough: 0.55, coat: 0.1, dustAmount: 0.4 });
  if (fine) cyl(g, orange, 0.02, 0.05, 0, -0.018, 0, { seg: 6, open: true });
  cyl(g, orange, 0.037, 0.013, 0, 0.012, 0, { seg: fine ? 8 : 4 });
  return g;
}
