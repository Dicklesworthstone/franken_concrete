/**
 * The running gear every truck here shares: 11R22.5 tyres on forged ten-stud wheels, air springs, brake chambers, and the
 * turned, bent and lofted parts trucks are made of.
 *
 * Sources: Alcoa 22.5 x 8.25 hub-pilot wheel (ten studs on 285.75 mm, 220.1 mm bore, 167.64 mm outset); Michelin XDS 2
 * (41.8 in across, 11.0 in wide, 26/32 in tread).
 *
 * Metres. y is up, +z forward, +x to the driver's left.
 */
import * as THREE from "three";
import { toCreasedNormals } from "three/examples/jsm/utils/BufferGeometryUtils.js";
import { bakeFree, bar, box, cyl, grime, mats, node, paint, v3, type Lenses, type Place, type V3, type Wear } from "./kit";

export const sides = [1, -1] as const;
const TAU = Math.PI * 2;
const deg = Math.PI / 180;

export const WHEEL = {
  /** Tread radius and section width of an 11R22.5. */
  r: 0.531,
  w: 0.279,
  /** Height the axles run at: the tyre settles a little under load. */
  axleY: 0.514,
  /** From the middle of the rim to the face that bolts to the hub. Two wheels back to back stand twice this apart. */
  offset: 0.1676,
  bead: 0.28575,
} as const;

export const WEAR: Wear = { mudTop: 1.9, mudBottom: 0.15, mud: 0.55, dust: 0.5 };

/* ---------- Materials ---------- */

export const alu = grime(new THREE.MeshStandardMaterial({ color: "#c2c7ca", metalness: 0.82, roughness: 0.4 }), { mudAmount: 0.75, variation: 0.8 });
export const polished = grime(new THREE.MeshStandardMaterial({ color: "#d9dcde", metalness: 0.96, roughness: 0.17 }), { mudAmount: 0.55, dustAmount: 0.5, variation: 0.35 });
export const chassis = paint("#1c1d1e", { rough: 0.58, coat: 0.15 });
export const bright = new THREE.MeshStandardMaterial({ color: "#d4d7d9", metalness: 0.95, roughness: 0.22 });
/** Retroreflective tape: 11 in of red to 7 in of white, one texel to the inch. */
const tapeStripes = (() => {
  const px = new Uint8Array(18 * 4);
  for (let i = 0; i < 18; i++) px.set(i < 11 ? [186, 18, 12, 255] : [236, 238, 236, 255], i * 4);
  const t = new THREE.DataTexture(px, 18, 1);
  t.colorSpace = THREE.SRGBColorSpace;
  t.wrapS = THREE.RepeatWrapping;
  t.generateMipmaps = true;
  t.minFilter = THREE.LinearMipmapLinearFilter;
  t.anisotropy = 8;
  t.needsUpdate = true;
  return t;
})();
const tapeMat = new THREE.MeshStandardMaterial({ map: tapeStripes, emissiveMap: tapeStripes, emissive: "#ffffff", emissiveIntensity: 0.12, roughness: 0.32 });

/* ---------- Turned, bent and lofted parts ---------- */

/**
 * A turned part: (radius, distance along the axis) pairs, listed so that increasing distance faces outward. Corners
 * sharper than 35° keep a hard edge.
 */
export function turn(parent: THREE.Object3D, mat: THREE.Material, profile: [r: number, h: number][], x: number, y: number, z: number, p: Place & { axis?: "x" | "y" | "z"; seg?: number } = {}) {
  const pts: THREE.Vector2[] = [];
  profile.forEach(([r, h], i) => {
    const point = new THREE.Vector2(r, h);
    pts.push(point);
    const [a, b] = [profile[i - 1], profile[i + 1]];
    if (!a || !b) return;
    const bend = Math.abs(Math.atan2(h - a[1], r - a[0]) - Math.atan2(b[1] - h, b[0] - r)) % TAU;
    if (Math.min(bend, TAU - bend) > 35 * deg) pts.push(point.clone());
  });
  const g = new THREE.LatheGeometry(pts, p.seg ?? 32);
  // Doubled corners and points on the axis leave triangles with no area.
  const [at, all] = [g.getAttribute("position"), g.getIndex()!.array];
  const same = (a: number, b: number) => Math.abs(at.getX(a) - at.getX(b)) + Math.abs(at.getY(a) - at.getY(b)) + Math.abs(at.getZ(a) - at.getZ(b)) < 1e-7;
  const kept: number[] = [];
  for (let i = 0; i < all.length; i += 3) {
    const [a, b, c] = [all[i]!, all[i + 1]!, all[i + 2]!];
    if (!same(a, b) && !same(b, c) && !same(c, a)) kept.push(a, b, c);
  }
  g.setIndex(kept);
  if (p.axis === "x") g.rotateZ(-Math.PI / 2);
  else if (p.axis === "z") g.rotateX(Math.PI / 2);
  const m = new THREE.Mesh(g, mat);
  m.position.set(x, y, z);
  m.rotation.set(p.rx ?? 0, p.ry ?? 0, p.rz ?? 0);
  if (p.wear) m.userData.wear = p.wear;
  parent.add(m);
  return m;
}

/**
 * A curved panel of thickness `t` whose outer face runs through a grid of points. `inside` is any point behind it, which
 * says which way is out. Bends sharper than `crease` degrees keep a hard edge.
 */
export function panel(parent: THREE.Object3D, mat: THREE.Material, rows: V3[][], t: number, inside: V3, crease = 32): THREE.Mesh {
  const [nr, nc] = [rows.length, rows[0]!.length];
  const at = (i: number, j: number) => rows[Math.min(nr - 1, Math.max(0, i))]![Math.min(nc - 1, Math.max(0, j))]!;
  const [du, dv, look] = [v3(), v3(), v3()];
  let sense = 0;
  const normals = rows.map((row, i) =>
    row.map((_, j) => {
      const n = v3().crossVectors(du.subVectors(at(i, j + 1), at(i, j - 1)), dv.subVectors(at(i + 1, j), at(i - 1, j))).normalize();
      sense += n.dot(look.subVectors(at(i, j), inside).normalize());
      return n;
    }),
  );
  const flip = sense < 0;
  const back = rows.map((row, i) => row.map((p, j) => p.clone().addScaledVector(normals[i]![j]!, flip ? t : -t)));
  const pos: number[] = [];
  const tri = (a: V3, b: V3, c: V3) => pos.push(a.x, a.y, a.z, b.x, b.y, b.z, c.x, c.y, c.z);
  // `quad` runs a → b along a row and d → c along the next, facing out before `flip`.
  const quad = (a: V3, b: V3, c: V3, d: V3, turned: boolean) => {
    if (turned !== flip) {
      tri(a, c, b);
      tri(a, d, c);
    } else {
      tri(a, b, c);
      tri(a, c, d);
    }
  };
  for (let i = 0; i < nr - 1; i++)
    for (let j = 0; j < nc - 1; j++) {
      quad(rows[i]![j]!, rows[i]![j + 1]!, rows[i + 1]![j + 1]!, rows[i + 1]![j]!, false);
      quad(back[i]![j]!, back[i]![j + 1]!, back[i + 1]![j + 1]!, back[i + 1]![j]!, true);
    }
  for (let j = 0; j < nc - 1; j++) {
    quad(rows[0]![j]!, rows[0]![j + 1]!, back[0]![j + 1]!, back[0]![j]!, true);
    quad(rows[nr - 1]![j]!, rows[nr - 1]![j + 1]!, back[nr - 1]![j + 1]!, back[nr - 1]![j]!, false);
  }
  for (let i = 0; i < nr - 1; i++) {
    quad(rows[i]![0]!, rows[i + 1]![0]!, back[i + 1]![0]!, back[i]![0]!, false);
    quad(rows[i]![nc - 1]!, rows[i + 1]![nc - 1]!, back[i + 1]![nc - 1]!, back[i]![nc - 1]!, true);
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  const m = new THREE.Mesh(toCreasedNormals(g, crease * deg), mat);
  parent.add(m);
  return m;
}

/* ---------- Road wheels ---------- */

/** An 11R22.5 round the x axis. Steer and trailer tyres run on ribs; drive tyres bite with blocks 26/32 in deep. */
function tyre(parent: THREE.Object3D, x: number, drive: boolean, seg: number) {
  const rubber = mats.rubber();
  const { r } = WHEEL;
  const half: [r: number, a: number][] = [
    [0.284, 0.1], [0.292, 0.112], [0.302, 0.1135], [0.31, 0.118], [0.345, 0.1315], [0.352, 0.1345], [0.358, 0.1345],
    [0.405, 0.1395], [0.445, 0.138], [0.452, 0.1395], [0.462, 0.1375], [0.49, 0.129],
  ];
  const depth = drive ? 0.0206 : 0.0145;
  const crown: [number, number][] = drive
    ? [[r - depth - 0.002, 0.111], [r - depth, 0.06], [r - depth, 0]]
    : [[r - 0.012, 0.115], [r - 0.004, 0.1075], [r - 0.003, 0.074], [r - depth, 0.072], [r - depth, 0.063], [r - 0.001, 0.061], [r, 0.034], [r - depth, 0.032], [r - depth, 0.023], [r, 0.021], [r, 0]];
  const outer = [...half, ...crown];
  const profile = [...outer.map(([a, b]): [number, number] => [a, -b]), ...outer.slice(0, -1).reverse()];
  turn(parent, rubber, profile, x, 0, 0, { axis: "x", seg, wear: { mud: 0.4, dust: 0.6 } });
  if (!drive) return;
  // Four rows of blocks, each a frustum standing on the casing.
  const pos: number[] = [];
  const n = 46;
  const p = (a: number, th: number, rad: number) => v3(x + a, rad * Math.cos(th), rad * Math.sin(th));
  const quad = (a: V3, b: V3, c: V3, d: V3) => {
    for (const q of [a, b, c, a, c, d]) pos.push(q.x, q.y, q.z);
  };
  for (const [a0, a1, skew, phase] of [[-0.116, -0.064, 0.3, 0], [-0.055, -0.006, -0.35, 0.5], [0.006, 0.055, 0.35, 0], [0.064, 0.116, -0.3, 0.5]] as const)
    for (let k = 0; k < n; k++) {
      const c = ((k + phase) * TAU) / n;
      const h = (0.39 * TAU) / n;
      const lean = (skew * TAU) / n / 2;
      const [f, g] = [r - depth - 0.004, 0.86];
      const top = (a: number) => r - 0.0015 - Math.max(0, Math.abs(a) - 0.1) * 0.6;
      const [am, wa] = [(a0 + a1) / 2, (a1 - a0) / 2];
      const corner = (s: number, t: number, up: boolean) => {
        const k2 = up ? g : 1;
        return p(am + s * wa * (up ? 0.95 : 1), c + s * lean + t * h * k2, up ? top(am + s * wa) : f);
      };
      const [A, B, C, D] = [corner(-1, -1, true), corner(1, -1, true), corner(1, 1, true), corner(-1, 1, true)];
      const [E, F, G, H] = [corner(-1, -1, false), corner(1, -1, false), corner(1, 1, false), corner(-1, 1, false)];
      quad(A, D, C, B);
      quad(E, A, B, F);
      quad(F, B, C, G);
      quad(G, C, D, H);
      quad(H, D, A, E);
    }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.computeVertexNormals();
  const m = new THREE.Mesh(g, rubber);
  m.userData.wear = { mud: 0.5, dust: 0.8 };
  parent.add(m);
}

const [DISH0, DISH1] = [0.176, 0.2585];
/** How far the dished part of the disc stands from the middle of the rim at radius `r`, and its slope. */
function dish(r: number): [x: number, slope: number] {
  const t = (r - DISH0) / (DISH1 - DISH0);
  const k = 0.052 - WHEEL.offset;
  return [WHEEL.offset + k * t * t * (1.6 - 0.6 * t), (k * t * (3.2 - 1.8 * t)) / (DISH1 - DISH0)];
}
/** The dish with its ten hand holes, drawn sector by sector from each hole's edge out to the sector's. */
function dishGeometry(front: boolean): THREE.BufferGeometry {
  const [pos, nrm, idx]: [number[], number[], number[]] = [[], [], []];
  const [rh, hole, half, thick] = [0.2175, 0.0285, Math.PI / 10, 0.015];
  const edge: [number, number][] = [];
  const walk = (a: [number, number], b: [number, number], n: number) => {
    for (let i = 0; i < n; i++) edge.push([a[0] + ((b[0] - a[0]) * i) / n, a[1] + ((b[1] - a[1]) * i) / n]);
  };
  walk([DISH0, -half], [DISH1, -half], 4);
  walk([DISH1, -half], [DISH1, half], 8);
  walk([DISH1, half], [DISH0, half], 4);
  walk([DISH0, half], [DISH0, -half], 6);
  const n = edge.length;
  const put = (x: number, r: number, th: number, nx: number, nr: number, nt: number) => {
    const [c, s] = [Math.cos(th), Math.sin(th)];
    pos.push(x, r * c, r * s);
    nrm.push(nx, nr * c - nt * s, nr * s + nt * c);
  };
  for (let k = 0; k < 10; k++) {
    const mid = (2 * k + 1) * half;
    for (const side of front ? [1, -1] : [-1]) {
      const start = pos.length / 3;
      const rings = side > 0 || !front ? [0, 0.14, 0.5, 1] : [0, 1];
      for (const t of rings)
        for (const [r1, th1] of edge) {
          const a = Math.atan2(th1 * rh, r1 - rh);
          const [px, py] = [rh + hole * Math.cos(a), hole * Math.sin(a)];
          const r = Math.hypot(px, py) * (1 - t) + r1 * t;
          const [x, slope] = dish(r);
          const l = Math.hypot(1, slope);
          put(x - (side > 0 ? 0 : thick) - (t ? 0 : side * 0.003), r, mid + Math.atan2(py, px) * (1 - t) + th1 * t, side / l, (-side * slope) / l, 0);
        }
      for (let i = 0; i < rings.length - 1; i++)
        for (let j = 0; j < n; j++) {
          const [a, b] = [start + i * n + j, start + i * n + ((j + 1) % n)];
          if (side > 0) idx.push(a, a + n, b, b, a + n, b + n);
          else idx.push(a, b, a + n, b, b + n, a + n);
        }
    }
    // The wall of the hole.
    const start = pos.length / 3;
    for (const depth of [0.003, thick - 0.003])
      for (let j = 0; j < 20; j++) {
        const a = (j * TAU) / 20;
        const [px, py] = [rh + hole * Math.cos(a), hole * Math.sin(a)];
        const r = Math.hypot(px, py);
        put(dish(r)[0] - depth, r, mid + Math.atan2(py, px), 0, -Math.cos(a), -Math.sin(a));
      }
    for (let j = 0; j < 20; j++) {
      const [a, b] = [start + j, start + ((j + 1) % 20)];
      idx.push(a, b, a + 20, b, b + 20, a + 20);
    }
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("normal", new THREE.Float32BufferAttribute(nrm, 3));
  g.setIndex(idx);
  return g;
}
/** A forged 22.5 x 8.25 wheel about the x axis, dished towards `face`. Bolted back to back in a pair it shows only its back. */
function disc(parent: THREE.Object3D, x: number, face: 1 | -1, seg: number, front: boolean) {
  const g = node(parent, x, 0, 0, face < 0 ? { ry: Math.PI } : undefined);
  const metal = polished;
  const o = WHEEL.offset;
  // Rim: flanges, bead seats and the drop centre, inside and out.
  turn(g, metal, [[0.284, -0.118], [0.298, -0.118], [0.3, -0.112], [0.298, -0.106], [0.286, -0.104], [0.268, -0.03], [0.268, 0.03], [0.286, 0.104], [0.298, 0.106], [0.3, 0.112], [0.298, 0.118], [0.284, 0.118]], 0, 0, 0, { axis: "x", seg });
  turn(g, metal, [[0.284, 0.118], [0.272, 0.1], [0.2585, 0.052], [0.256, -0.03], [0.272, -0.1], [0.284, -0.118]], 0, 0, 0, { axis: "x", seg });
  g.add(new THREE.Mesh(dishGeometry(front), metal));
  if (front) turn(g, metal, [[0.176, o], [0.108, o], [0.108, o - 0.016]], 0, 0, 0, { axis: "x", seg });
  turn(g, metal, [[0.108, o - 0.0155], [0.176, o - 0.015]], 0, 0, 0, { axis: "x", seg });
}
/** Ten flanged nuts on the 285.75 mm circle, outer ends at `x`. */
function nuts(parent: THREE.Object3D, x: number) {
  for (let i = 0; i < 10; i++) {
    const a = (i * TAU) / 10;
    const [y, z] = [Math.cos(a) * 0.142875, Math.sin(a) * 0.142875];
    cyl(parent, chassis, 0.023, 0.006, x + 0.003, y, z, { axis: "x", seg: 14 });
    cyl(parent, chassis, 0.0188, 0.024, x + 0.017, y, z, { axis: "x", seg: 6 });
    cyl(parent, polished, 0.011, 0.02, x + 0.036, y, z, { axis: "x", seg: 8 });
  }
}

/** A steer wheel for the left side: outer face to +x, tyre centred on x = 0. */
export function steerWheel(seg = 56): THREE.Group {
  const g = new THREE.Group();
  tyre(g, 0, false, seg);
  disc(g, 0, 1, seg, true);
  const o = WHEEL.offset;
  nuts(g, o + 0.002);
  turn(g, chassis, [[0.108, o - 0.02], [0.108, o + 0.03], [0.096, o + 0.04], [0.09, o + 0.075]], 0, 0, 0, { axis: "x", seg: 32 });
  turn(g, polished, [[0.09, o + 0.07], [0.088, o + 0.1], [0.07, o + 0.112], [0, o + 0.114]], 0, 0, 0, { axis: "x", seg: 32 });
  turn(g, chassis, [[0.21, -0.1], [0.215, 0.09], [0.12, 0.14]], 0, 0, 0, { axis: "x", seg: 32 });
  return bakeFree(g, { mudTop: 5, mudBottom: -1, mud: 0.35, dust: 0.3 });
}

/** Both pairs of wheels on one axle, turning together. `drive` axles show the bolted shaft flange, others an oil cap. */
export function dualAxle(trackX: number, drive: boolean, seg = 48): THREE.Group {
  const g = new THREE.Group();
  const o = WHEEL.offset;
  for (const s of sides) {
    const w = node(g, s * trackX, 0, 0, s < 0 ? { ry: Math.PI } : undefined);
    for (const [x, face] of [[-o, 1], [o, -1]] as const) {
      tyre(w, x, drive, seg);
      disc(w, x, face, seg, false);
    }
    nuts(w, 0.022);
    turn(w, chassis, [[0.21, -o - 0.1], [0.215, -o + 0.09], [0.12, -0.02]], 0, 0, 0, { axis: "x", seg: 32 });
    if (drive) {
      turn(w, chassis, [[0.108, -0.02], [0.108, 0.05], [0.094, 0.07], [0.09, 0.13], [0.112, 0.14], [0.112, 0.157], [0.05, 0.16], [0.046, 0.176], [0, 0.178]], 0, 0, 0, { axis: "x", seg: 32 });
      for (let i = 0; i < 8; i++) cyl(w, polished, 0.0125, 0.022, 0.168, Math.cos((i * TAU) / 8) * 0.088, Math.sin((i * TAU) / 8) * 0.088, { axis: "x", seg: 6 });
    } else {
      turn(w, chassis, [[0.108, -0.02], [0.108, 0.05], [0.09, 0.07], [0.086, 0.115]], 0, 0, 0, { axis: "x", seg: 32 });
      turn(w, polished, [[0.086, 0.112], [0.094, 0.116], [0.094, 0.126], [0.07, 0.13], [0.066, 0.158], [0, 0.162]], 0, 0, 0, { axis: "x", seg: 28 });
      for (let i = 0; i < 6; i++) cyl(w, polished, 0.008, 0.012, 0.13, Math.cos((i * TAU) / 6) * 0.082, Math.sin((i * TAU) / 6) * 0.082, { axis: "x", seg: 6 });
    }
  }
  return bakeFree(g, { mudTop: 5, mudBottom: -1, mud: 0.35, dust: 0.3 });
}

/* ---------- Parts trucks share ---------- */

/** A convoluted air spring between two plates. */
export function airSpring(parent: THREE.Object3D, x: number, y0: number, y1: number, z: number, r = 0.125) {
  const h = y1 - y0;
  const rubber = mats.hose();
  turn(parent, rubber, [[r * 0.62, 0], [r * 0.95, h * 0.1], [r, h * 0.25], [r * 0.93, h * 0.42], [r * 0.86, h * 0.5], [r * 0.93, h * 0.58], [r, h * 0.75], [r * 0.95, h * 0.9], [r * 0.62, h]], x, y0, z, { seg: 26 });
  cyl(parent, chassis, r * 0.72, 0.012, x, y0, z, { seg: 22 });
  cyl(parent, chassis, r * 0.72, 0.012, x, y1, z, { seg: 22 });
}
/** A spring brake chamber lying along z. */
export function brakeChamber(parent: THREE.Object3D, x: number, y: number, z: number, dir = 1) {
  turn(parent, chassis, [[0.03, -0.14], [0.07, -0.13], [0.08, -0.06], [0.086, -0.055], [0.086, -0.035], [0.08, -0.03], [0.08, 0.03], [0.086, 0.035], [0.086, 0.055], [0.076, 0.06], [0.05, 0.09], [0.02, 0.095]], x, y, z, { axis: "z", seg: 24 });
  bar(parent, bright, v3(x, y, z + dir * 0.09), v3(x, y, z + dir * 0.2), 0.011, 8);
}
/** A run of 2 in reflective tape from `a` to `b` on a surface facing `out`; `white` for a plain strip. */
export function tape(g: THREE.Object3D, a: V3, b: V3, out: V3, white = false, w = 0.05) {
  const d = b.clone().sub(a);
  const len = d.length();
  d.normalize();
  const strip = new THREE.PlaneGeometry(len, w);
  const uv = strip.getAttribute("uv");
  for (let i = 0; i < uv.count; i++) uv.setX(i, white ? 0.8 : (uv.getX(i) * len) / 0.457);
  const m = new THREE.Mesh(strip, tapeMat);
  m.quaternion.setFromRotationMatrix(new THREE.Matrix4().makeBasis(d, v3().crossVectors(out, d), out));
  m.position.copy(a).add(b).multiplyScalar(0.5).addScaledVector(out, 0.0015);
  g.add(m);
}
/** Open grating: bearing bars along z and cross rods. */
export function grating(g: THREE.Object3D, mat: THREE.Material, w: number, d: number, x: number, y: number, z: number, ry = 0) {
  const n = node(g, x, y, z, { ry });
  const [bars, rods] = [Math.round(w / 0.036), Math.round(d / 0.1)];
  for (let i = 0; i <= bars; i++) box(n, mat, 0.005, 0.03, d, -w / 2 + (i * w) / bars, 0, 0, { r: 0 });
  for (let i = 0; i <= rods; i++) box(n, mat, w, i % rods ? 0.008 : 0.03, 0.006, 0, i % rods ? 0.01 : 0, -d / 2 + (i * d) / rods, { r: 0 });
}
/** A small sealed marker lamp facing `yaw`. */
function marker(g: THREE.Object3D, lens: THREE.Material, x: number, y: number, z: number, yaw: number) {
  const n = node(g, x, y, z, { ry: yaw });
  box(n, chassis, 0.1, 0.05, 0.014, 0, 0, 0.004, { r: 0.006 });
  box(n, lens, 0.082, 0.034, 0.016, 0, 0, 0.014, { r: 0.008 });
}
/** The round stop, tail and turn lamps, three a side, in a steel light box. */
function tailLamps(g: THREE.Object3D, lens: Lenses, y: number, z: number, x: number) {
  for (const s of sides) {
    box(g, chassis, 0.5, 0.15, 0.05, s * x, y, z + 0.025, { r: 0.012 });
    [lens.red, lens.red, lens.amber].forEach((m, i) => {
      const lx = s * (x - 0.16 + i * 0.16);
      cyl(g, chassis, 0.062, 0.02, lx, y, z - 0.004, { axis: "z", seg: 24 });
      cyl(g, m, 0.052, 0.022, lx, y, z - 0.012, { axis: "z", seg: 24 });
    });
  }
}
/** The same wheels with a tenth of the triangles, for wide shots: one steer wheel, or both pairs on an axle. */
export function lightWheels(trackX?: number): THREE.Group {
  const g = new THREE.Group();
  const seg = 16;
  const o = WHEEL.offset;
  const rubber: [number, number][] = [[0.29, -0.118], [0.42, -0.14], [0.531, -0.1], [0.531, 0.1], [0.42, 0.14], [0.29, 0.118]];
  const out: [number, number][] = [[0.3, 0.115], [0.262, 0.05], [0.18, o], [0.11, o], [0.095, o + 0.09], [0, o + 0.1]];
  const deep: [number, number][] = [[0.3, 0.115], [0.256, -0.03], [0.18, -o + 0.02], [0.1, -o + 0.02], [0.1, 0], [0, 0.01]];
  for (const s of trackX ? sides : [1]) {
    const w = node(g, trackX ? s * trackX : 0, 0, 0, s < 0 ? { ry: Math.PI } : undefined);
    for (const x of trackX ? [-o, o] : [0]) turn(w, mats.rubber(), rubber, x, 0, 0, { axis: "x", seg });
    turn(w, polished, trackX ? deep : out, trackX ? o : 0, 0, 0, { axis: "x", seg });
    turn(w, polished, [[0, -0.12], [0.285, -0.115]], trackX ? -o : 0, 0, 0, { axis: "x", seg });
  }
  return bakeFree(g, { mudTop: 5, mudBottom: -1, mud: 0.35, dust: 0.3 });
}
