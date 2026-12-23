/**
 * The load tower of the batch plant: a steel frame that straddles the truck lane, the boot that stone, cement and water
 * meet in, the bellows and dust ring that come down over the truck's hopper, and the duct to the dust collector.
 *
 * Metres. y is up, the lane runs along z, and the concrete falls at the origin.
 */
import * as THREE from "three";
import { node, smoothstep, v3, type Lenses, type V3 } from "./kit";
import { bar, box, cyl, lamp, plate, rail, turn } from "./plant-draw";
import { COAT, DEG, PLAIN, TAU, angle, basePlate, bolt, boltRing, cageLadder, channel, gratingDeck, gusset, member, pipe, stain, strap, tubing, wide } from "./plant-kit";
import { PLANT } from "./plant-size";
import { pour } from "./plant-stone";

const UP = v3(0, 1, 0);
const { tower: T, boot: B, sleeve: S } = PLANT;
/** Where the bellows are clamped to the boot, and the height of the dust ring. */
const CLAMP = { outer: 4.52, inner: 4.66, rOuter: 0.53, rInner: 0.4, ring: 0.17 } as const;

export function* tower(still: THREE.Object3D, live: THREE.Object3D, moving: THREE.Object3D[], lens: Lenses, o: { fine: boolean; open?: boolean; duct: V3 }) {
  const { fine } = o;
  const g = node(still);
  const beamTop = 8.4;

  yield;
  /* Frame. */
  const W = wide(T.column, 0.254);
  for (const x of [T.x, -T.x])
    for (const z of [T.z, -T.z]) {
      member(g, COAT.frame, W, v3(x, 0.185, z), v3(x, beamTop, z), v3(0, 0, 1));
      basePlate(g, COAT.frame, x, z, 0.32);
    }
  const deckBeam = wide(0.2, 0.134);
  const topBeam = wide(0.254, 0.146);
  for (const s of [1, -1]) {
    member(g, COAT.frame, deckBeam, v3(-T.x, 4.32, s * T.z), v3(T.x, 4.32, s * T.z));
    member(g, COAT.frame, deckBeam, v3(s * T.x, 4.32, -T.z), v3(s * T.x, 4.32, T.z));
    member(g, COAT.frame, deckBeam, v3(-T.x, 4.32, s * 0.86), v3(T.x, 4.32, s * 0.86));
    member(g, COAT.frame, channel(0.2, 0.06, s), v3(s * 0.86, 4.32, -0.86), v3(s * 0.86, 4.32, 0.86));
    member(g, COAT.frame, topBeam, v3(-T.x, beamTop - 0.127, s * T.z), v3(T.x, beamTop - 0.127, s * T.z));
    member(g, COAT.frame, topBeam, v3(s * T.x, beamTop - 0.127, -T.z), v3(s * T.x, beamTop - 0.127, T.z));
    // The cement scale stands on these.
    member(g, COAT.frame, topBeam, v3(-T.x, beamTop - 0.127, s * 1.0), v3(T.x, beamTop - 0.127, s * 1.0));
  }
  member(g, COAT.frame, topBeam, v3(1.65, beamTop - 0.127, -1.0), v3(1.65, beamTop - 0.127, 1.0));
  const L = angle(0.09, 1, 1, 0.009);
  const cross = (a: V3, b: V3, y0: number, y1: number, out: V3) => {
    member(g, COAT.frame, L, a.clone().setY(y0), b.clone().setY(y1), out);
    member(g, COAT.frame, L, b.clone().setY(y0), a.clone().setY(y1), out);
    if (!fine) return;
    const along = v3().subVectors(b, a).normalize();
    for (const [p, d] of [[a, along], [b, along.clone().negate()]] as const) {
      gusset(g, COAT.frame, p.clone().setY(y0 - 0.12), d, UP, 0.34);
      gusset(g, COAT.frame, p.clone().setY(y1 + 0.12), d, UP.clone().negate(), 0.34);
    }
    bolt(g, a.clone().lerp(b, 0.5).setY((y0 + y1) / 2).addScaledVector(out, 0.012), out, 0.015);
  };
  const [x, z] = [T.x - 0.1, T.z - 0.1];
  cross(v3(-T.x - 0.02, 0, -z), v3(-T.x - 0.02, 0, z), 0.55, 4.0, v3(-1, 0, 0));
  cross(v3(-x, 0, -T.z - 0.02), v3(x, 0, -T.z - 0.02), 4.7, 7.95, v3(0, 0, -1));
  cross(v3(T.x + 0.02, 0, -z), v3(T.x + 0.02, 0, z), 4.7, 7.95, v3(1, 0, 0));
  if (fine) {
    for (const sx of [1, -1])
      for (const sz of [1, -1]) {
        gusset(g, COAT.frame, v3(sx * (T.x - 0.127), beamTop - 0.26, sz * T.z), v3(-sx, 0, 0), v3(0, -1, 0), 0.42);
        gusset(g, COAT.frame, v3(sx * (T.x - 0.127), 4.43, sz * T.z), v3(-sx, 0, 0), UP, 0.3);
        // End plates and their bolts where the beams meet the columns.
        for (const [y, h] of [[4.32, 0.24], [beamTop - 0.127, 0.3]] as const) {
          box(g, COAT.frame, 0.016, h, 0.16, sx * (T.x - 0.135), y, sz * T.z, { r: 0 });
          for (const dy of [-0.07, 0.07]) for (const dz of [-0.055, 0.055]) bolt(g, v3(sx * (T.x - 0.143), y + dy, sz * T.z + dz), v3(-sx, 0, 0), 0.014);
        }
      }
  }

  yield;
  /* Lower deck round the boot, with a landing on the driver's side for the ladder. */
  const d = T.deck;
  const [ex, ez] = [T.x + 0.12, T.z + 0.12];
  for (const s of [1, -1]) gratingDeck(g, COAT.galv, 2 * ex, ez - 0.8, v3(0, d, (s * (ez + 0.8)) / 2), 0, fine);
  gratingDeck(g, COAT.galv, ex - 0.8, 1.6, v3((ex + 0.8) / 2, d, 0), 0, fine);
  gratingDeck(g, COAT.galv, ex - 0.8, 1.6, v3(-(ex + 0.8) / 2, d, 0), 0, fine);
  const [lx, l0, l1] = [3.42, -1.95, 0.1];
  gratingDeck(g, COAT.galv, lx - ex, l1 - l0, v3((lx + ex) / 2, d, (l0 + l1) / 2), 0, fine);
  for (const lz of [l0 + 0.06, l1 - 0.06]) {
    member(g, COAT.frame, channel(0.15, 0.05, lz > -1 ? -1 : 1), v3(T.x, d - 0.12, lz), v3(lx, d - 0.12, lz));
    member(g, COAT.frame, angle(0.064), v3(T.x + 0.1, d - 0.95, lz), v3(lx - 0.1, d - 0.17, lz), v3(0, 0, 1));
  }
  const toe = fine ? COAT.safety : undefined;
  const R = { h: 1.067, r: 0.021, posts: 1.4, toe };
  // Open where the stairs come up on the plant side.
  rail(g, COAT.safety, [v3(-ex, d, -1.03), v3(-ex, d, -0.75)], R);
  rail(g, COAT.safety, [v3(-ex, d, 0.75), v3(-ex, d, ez), v3(ex, d, ez), v3(ex, d, l1), v3(lx, d, l1), v3(lx, d, l0), v3(ex, d, l0), v3(ex, d, -ez), v3(-ex, d, -ez), v3(-ex, d, -1.9)], R);

  yield;
  /* Upper deck round the cement scale. */
  const u = T.scaleDeck;
  gratingDeck(g, COAT.galv, 1.72, 2 * ez, v3(-1.61, u, 0), 0, fine);
  gratingDeck(g, COAT.galv, 0.6, 2 * ez, v3(2.17, u, 0), 0, fine);
  for (const s of [1, -1]) gratingDeck(g, COAT.galv, 2.62, ez - 1.28, v3(0.56, u, (s * (ez + 1.28)) / 2), 0, fine);
  rail(g, COAT.safety, [v3(ex, u, -0.62), v3(ex, u, ez), v3(-ex, u, ez), v3(-ex, u, -ez), v3(ex, u, -ez), v3(ex, u, -1.3)], R);
  cageLadder(g, ex + 0.17, -0.96, d, u, Math.PI / 2, { standoff: 0.18 });

  yield;
  /* Boot: square at the rim, round at the outlet. */
  const [rows, around] = fine ? [10, 48] : [3, 12];
  const wall = (t: number, a: number, out: number) => {
    // From a rounded square to a circle, by the power in |x|ⁿ + |z|ⁿ = 1.
    const n = 2 + 14 * smoothstep(0.1, 1, t) ** 2;
    const [c, s] = [Math.cos(a), Math.sin(a)];
    const k = (Math.abs(c) ** n + Math.abs(s) ** n) ** (-1 / n);
    const hx = B.r + (B.hx - B.r) * t + out;
    const hz = B.r + (B.hz - B.r) * t + out;
    return v3(c * k * hx, B.outlet + (B.rim - B.outlet) * t, s * k * hz);
  };
  for (const [mat, out] of [[COAT.vessel, 0], [COAT.worn, -0.012]] as const) {
    const [pos, index]: [number[], number[]] = [[], []];
    for (let i = 0; i <= rows; i++)
      for (let j = 0; j <= around; j++) {
        const p = wall(i / rows, (j / around) * TAU, out);
        pos.push(p.x, p.y, p.z);
        if (i === rows || j === around) continue;
        const k = i * (around + 1) + j;
        const q = [k, k + around + 1, k + 1, k + 1, k + around + 1, k + around + 2];
        index.push(...(out < 0 ? q.reverse() : q));
      }
    const geo = new THREE.BufferGeometry();
    geo.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
    geo.setIndex(index);
    geo.computeVertexNormals();
    g.add(new THREE.Mesh(geo, mat));
  }
  // Rim of angle on four posts, and the wear bars bolted on where the stone lands.
  const [rx, rz] = [B.hx + 0.07, B.hz + 0.07];
  for (const s of [1, -1]) {
    member(g, COAT.frame, angle(0.076), v3(-rx, B.rim, s * rz), v3(rx, B.rim, s * rz), v3(0, 0, s));
    member(g, COAT.frame, angle(0.076), v3(s * rx, B.rim, -rz), v3(s * rx, B.rim, rz), v3(s, 0, 0));
    plate(g, COAT.vessel, [v3(-rx, B.rim, s * rz), v3(rx, B.rim, s * rz), v3(B.hx - 0.02, B.rim, s * (B.hz - 0.02)), v3(-B.hx + 0.02, B.rim, s * (B.hz - 0.02))], 0.006, { out: UP });
    plate(g, COAT.vessel, [v3(s * rx, B.rim, -rz), v3(s * rx, B.rim, rz), v3(s * (B.hx - 0.02), B.rim, B.hz - 0.02), v3(s * (B.hx - 0.02), B.rim, -B.hz + 0.02)], 0.006, { out: UP });
    for (const e of [1, -1]) {
      member(g, COAT.frame, tubing(0.076), v3(s * rx, 4.42, e * rz), v3(s * rx, B.rim - 0.08, e * rz));
      if (fine) {
        box(g, COAT.frame, 0.16, 0.012, 0.16, s * rx, 4.47, e * rz, { r: 0 });
        gusset(g, COAT.frame, v3(s * rx, B.rim - 0.08, e * rz), v3(-s, 0, 0), v3(0, -1, 0), 0.2, 0.01, 1);
      }
    }
  }
  if (fine) {
    for (let i = 0; i < 5; i++) {
      const y = 5.05 + i * 0.13;
      const t = (y - B.outlet) / (B.rim - B.outlet);
      const hx = B.r + (B.hx - B.r) * t;
      box(g, COAT.worn, 0.03, 0.05, 0.6, hx - 0.03, y, 0, { r: 0.004 });
    }
    // Water ring under the rim with its spray nozzles.
    const at = (a: number) => wall(0.9, a, -0.075);
    pipe(g, COAT.galv, Array.from({ length: 25 }, (_, i) => at((i / 24) * TAU)), 0.024, { seg: 8 });
    for (let i = 0; i < 10; i++) {
      const p = at((i / 10) * TAU + 0.2);
      bar(g, PLAIN.brass, p, p.clone().add(v3(-p.x * 0.09, -0.05, -p.z * 0.09)), 0.013, 8, 0.008, false);
    }
    for (let i = 0; i < 6; i++) {
      const a = i * 1.1 + 0.3;
      const p = wall(0.86, a, 0.004);
      stain(g, i % 2 ? "rust" : "cement", p, v3(p.x, -0.42 * Math.hypot(p.x, p.z), p.z).normalize(), 0.2, 0.55, i + 140);
    }
  }

  yield;
  /* Hood over the falling stone. The door on the driver's side is latched up. */
  if (!o.open) {
    const [h0, h1, top] = [-0.76, 0.93, 7.02];
    const z1 = rz;
    const skin = (a: V3, b: V3, y0: number, y1: number, out: V3) => {
      plate(g, COAT.vessel, [a.clone().setY(y0), b.clone().setY(y0), b.clone().setY(y1), a.clone().setY(y1)], 0.005, { out });
      if (fine) for (const y of [y0 + 0.03, y1 - 0.03]) member(g, COAT.vessel, angle(0.05, 1, 1, 0.005), a.clone().setY(y), b.clone().setY(y), out);
    };
    skin(v3(h0, 0, -z1), v3(h1, 0, -z1), B.rim, top, v3(0, 0, -1));
    skin(v3(h1, 0, -z1), v3(h1, 0, z1), B.rim, top, v3(1, 0, 0));
    skin(v3(h0, 0, z1), v3(h1, 0, z1), 6.86, top, v3(0, 0, 1));
    plate(g, COAT.vessel, [v3(h0, top, -z1), v3(h1, top, -z1), v3(h1, top, z1), v3(h0, top, z1)], 0.005, { out: UP });
    for (const xx of [h0, h1]) member(g, COAT.vessel, angle(0.05, xx < 0 ? 1 : -1, -1, 0.006), v3(xx, B.rim, z1), v3(xx, top, z1), v3(0, 0, 1));
    // Door, on hinges along the top edge, propped by two struts.
    const door = node(g, 0, 6.88, z1 + 0.012, { rx: -1.35 });
    box(door, COAT.vessel, h1 - h0 - 0.04, 1.1, 0.006, (h0 + h1) / 2, -0.56, 0, { r: 0 });
    if (fine) {
      for (const e of [-0.03, -1.08]) box(door, COAT.vessel, h1 - h0 - 0.04, 0.05, 0.03, (h0 + h1) / 2, e, 0.018, { r: 0 });
      for (const e of [h0 + 0.05, h1 - 0.05]) box(door, COAT.vessel, 0.05, 1.05, 0.03, e, -0.56, 0.018, { r: 0 });
      for (const e of [h0 + 0.03, h1 - 0.03]) {
        cyl(door, COAT.steel, 0.012, 0.14, e, 0, 0.006, { axis: "x", seg: 8 });
        bar(g, PLAIN.chrome, v3(e, 6.2, z1 + 0.02), v3(e, 6.7, z1 + 0.82), 0.007, 8);
        bar(g, PLAIN.ink, v3(e, 6.2, z1 + 0.02), v3(e, 6.47, z1 + 0.45), 0.013, 8);
      }
      box(door, COAT.dark, 0.16, 0.02, 0.05, 0.08, -0.98, 0.04, { r: 0.004 });
    }
    // Rubber curtain above the belt's load.
    for (let i = 0; i < 9; i++) box(g, COAT.rubber, 0.006, 0.26, 0.125, h0, top - 0.14, -0.56 + i * 0.14, { r: 0 });
    // Boot seal where the cement pipe goes through the roof.
    turn(g, COAT.rubber, [[0.24, top], [0.24, top + 0.02], [0.17, top + 0.08], [0.15, top + 0.16]], PLANT.cement.x, 0, 0, { seg: fine ? 24 : 8 });
    if (fine) boltRing(g, v3(PLANT.cement.x, top + 0.02, 0), UP, 0.215, 10, 0.009);
  }

  yield;
  /* Dust collar on the boot, with its port. */
  // Whoever looks in through the sleeve stands close to it.
  const seg = fine ? 40 : o.open ? 24 : 10;
  turn(g, COAT.vessel, [[CLAMP.rOuter, 4.44], [CLAMP.rOuter, 4.78], [0.43, 4.8]], 0, 0, 0, { seg });
  turn(g, COAT.dark, [[CLAMP.rOuter, 4.5], [CLAMP.rOuter + 0.03, 4.5], [CLAMP.rOuter + 0.03, 4.55], [CLAMP.rOuter, 4.55]], 0, 0, 0, { seg });
  const port = v3(Math.sin(130 * DEG), 0, Math.cos(130 * DEG));
  const p0 = port.clone().multiplyScalar(0.45).setY(4.66);
  const rise = port.clone().multiplyScalar(1.62).setY(4.66);
  const bend = v3(rise.x, 7.62, rise.z);
  bar(g, COAT.vessel, p0, port.clone().multiplyScalar(0.72).setY(4.66), 0.13, fine ? 22 : 8);
  pipe(g, COAT.rubber, [port.clone().multiplyScalar(0.7).setY(4.66), port.clone().multiplyScalar(1.15).setY(4.66)], 0.145, { seg: fine ? 20 : 8, ribs: fine ? 0.045 : undefined });
  const end = o.duct;
  pipe(g, COAT.sheet, [port.clone().multiplyScalar(1.12).setY(4.66), rise, bend, v3(end.x - 0.62, 7.62, end.z), v3(end.x - 0.62, end.y, end.z), end], 0.13, { bend: 0.3, seg: fine ? 22 : 8, flanges: fine ? COAT.galv : undefined });
  if (fine) {
    for (const s of [0.79, 1.13]) {
      const q = port.clone().multiplyScalar(s).setY(4.66);
      bar(g, COAT.steel, q, q.clone().addScaledVector(port, 0.016), 0.152, 22, undefined, false);
    }
    // Hangers and a blast gate.
    member(g, COAT.frame, tubing(0.05), v3(rise.x, 7.45, rise.z), v3(rise.x, 7.45, -T.z));
    const m = bend.clone().lerp(v3(end.x - 0.62, 7.62, end.z), 0.55);
    box(g, COAT.dark, 0.32, 0.36, 0.03, m.x, m.y + 0.03, m.z, { ry: Math.atan2(end.x - 0.62 - bend.x, end.z - bend.z), r: 0.004 });
  }

  yield;
  /* The sleeve: a steel ring with a rubber skirt, two bellows, and the air cylinders that raise it. */
  const ring = node(live, 0, 0, 0);
  const h = CLAMP.ring;
  turn(ring, COAT.vessel, [[0.36, h], [0.36, h - 0.012], [S.r, h - 0.012], [S.r, h - 0.09], [S.r + 0.014, h - 0.09], [S.r + 0.014, h], [0.36, h]].reverse() as [number, number][], 0, 0, 0, { seg });
  turn(ring, COAT.rubber, [[S.r + 0.05, 0], [S.r + 0.016, 0.1], [S.r + 0.016, h - 0.02]], 0, 0, 0, { seg });
  turn(ring, COAT.steel, [[S.r + 0.02, h - 0.075], [S.r + 0.026, h - 0.075], [S.r + 0.026, h - 0.035], [S.r + 0.02, h - 0.035]], 0, 0, 0, { seg });
  // Slits let the skirt settle over the hopper's edge and the ladder on it.
  if (fine) for (let i = 0; i < 16; i++) box(ring, PLAIN.ink, 0.006, 0.1, 0.004, Math.sin((i / 16) * TAU) * (S.r + 0.036), 0.05, Math.cos((i / 16) * TAU) * (S.r + 0.036), { ry: (i / 16) * TAU, r: 0, rx: -0.3 });
  const cylZ = 0.79;
  for (const s of [1, -1]) {
    box(ring, COAT.frame, 0.07, 0.014, 0.22, 0, h - 0.02, s * (cylZ - 0.08), { r: 0 });
    for (const e of [1, -1]) gusset(ring, COAT.frame, v3(e * 0.03, h - 0.027, s * S.r), v3(0, 0, s), v3(0, -1, 0), 0.15, 0.008, 0);
    box(ring, COAT.steel, 0.04, 0.06, 0.04, 0, h + 0.018, s * cylZ, { r: 0.006 });
    // The rod is as long as the stroke and slides up into the cylinder.
    cyl(ring, PLAIN.chrome, 0.0125, 0.98, 0, h + 0.5, s * cylZ, { seg: 12 });
    const base = S.high + h + 0.12;
    cyl(g, PLAIN.alu, 0.04, 0.98, 0, base + 0.49, s * cylZ, { seg: fine ? 20 : 8 });
    if (fine) {
      for (const y of [base + 0.02, base + 0.96]) box(g, COAT.dark, 0.096, 0.045, 0.096, 0, y, s * cylZ, { r: 0.006 });
      for (const [cx, cz] of [[1, 1], [1, -1], [-1, 1], [-1, -1]] as const) cyl(g, COAT.steel, 0.006, 0.94, cx * 0.038, base + 0.49, s * cylZ + cz * 0.038, { seg: 6 });
      box(g, COAT.frame, 0.3, 0.014, 0.16, 0, base - 0.01, s * cylZ, { r: 0 });
      pipe(g, PLAIN.hose, [v3(0.05, base + 0.96, s * cylZ), v3(0.2, base + 0.96, s * cylZ), v3(0.3, base + 0.3, s * 0.95), v3(0.9, 4.6, s * 1.2)], 0.007, { seg: 6, bend: 0.12 });
    }
  }
  moving.push(ring);
  const fold = (r: number, deep: number, n: number, clamp: number) => {
    const b = node(live, 0, clamp, 0);
    const pts: [number, number][] = [];
    for (let i = n; i >= 0; i--) {
      pts.push([r, -i / n]);
      if (i > 0) pts.push([r + deep, -(i - 0.5) / n]);
    }
    if (o.open) {
      const cut = new THREE.LatheGeometry(pts.map(([a, y]) => new THREE.Vector2(a, y)), seg, 2.5, TAU - 2.0);
      b.add(new THREE.Mesh(cut, COAT.rubber));
    } else {
      const m = new THREE.Mesh(new THREE.LatheGeometry(pts.map(([a, y]) => new THREE.Vector2(a, y)), seg), COAT.rubber);
      b.add(m);
    }
    moving.push(b);
    return b;
  };
  const [outer, inner] = [fold(CLAMP.rOuter, 0.05, fine ? 11 : o.open ? 9 : 2, CLAMP.outer), fold(CLAMP.rInner - 0.02, 0.035, fine ? 12 : o.open ? 9 : 2, CLAMP.inner)];
  const flow = pour(live, "gravel", v3(0, B.outlet + 0.02, 0), [B.r - 0.03, B.r - 0.03], 2.2, 0.75, fine ? 26 : o.open ? 16 : 6);

  yield;
  /* Lights, the driver's button box and the slump hose. */
  for (const [lx1, lz1, yaw] of [[-1.7, 1.2, 0], [1.7, 1.2, 0], [-1.7, -1.2, Math.PI], [1.7, -1.2, Math.PI]] as const) {
    const n = node(g, lx1, 4.2, lz1, { ry: yaw });
    // Flat fittings bolted under the deck, clear of the lane.
    box(n, COAT.dark, 0.34, 0.05, 0.2, 0, 0.02, 0, { r: 0.01 });
    box(n, lens.white, 0.28, 0.012, 0.14, 0, -0.008, 0, { r: 0 });
  }
  for (const s of [1, -1]) lamp(g, COAT.dark, lens.white, T.x + 0.2, 8.05, s * (T.z + 0.05), { w: 0.34, h: 0.24, yaw: Math.PI / 2, pitch: 0.7 });
  if (fine) {
    const px = T.x + 0.13;
    const n = node(g, px, 0, T.z, { ry: Math.PI / 2 });
    box(n, PLAIN.white, 0.3, 0.4, 0.14, 0, 1.62, 0.08, { r: 0.01 });
    for (const [bx, by, m] of [[-0.07, 1.72, PLAIN.red], [0.07, 1.72, lens.amber], [-0.07, 1.56, PLAIN.ink], [0.07, 1.56, lens.white]] as const) cyl(n, m, 0.022, 0.03, bx, by, 0.16, { axis: "z", seg: 14 });
    pipe(n, COAT.galv, [v3(0, 1.82, 0.08), v3(0, 4.2, 0.08)], 0.0135, { seg: 8 });
    // Slump hose on its hook, fed by a pipe up the column with a ball valve.
    const w = node(g, T.x + 0.13, 0, -T.z, { ry: Math.PI / 2 });
    pipe(w, COAT.galv, [v3(0.06, 0.15, 0.05), v3(0.06, 1.75, 0.05), v3(-0.12, 1.75, 0.05), v3(-0.12, 1.5, 0.05)], 0.021, { seg: 8, bend: 0.05 });
    box(w, PLAIN.red, 0.13, 0.014, 0.022, 0.12, 1.22, 0.09, { r: 0.003 });
    cyl(w, PLAIN.brass, 0.03, 0.06, 0.06, 1.22, 0.05, { seg: 10 });
    for (let i = 0; i < 4; i++) {
      const pts = Array.from({ length: 17 }, (_, k) => v3(-0.12 + Math.sin((k / 16) * TAU) * (0.19 + i * 0.012), 1.18 - Math.cos((k / 16) * TAU) * (0.32 + i * 0.022), 0.09 + i * 0.028));
      pipe(w, PLAIN.hose, pts, 0.014, { seg: 6 });
    }
    strap(w, COAT.steel, v3(-0.12, 1.5, 0), v3(-0.12, 1.5, 0.24), 0.06, 0.01, UP);
    // Cement and rust on what stands beside the lane.
    for (const sz of [1, -1]) for (let i = 0; i < 3; i++) stain(g, i === 1 ? "cement" : "rust", v3(T.x + 0.131, 7.2 - i * 2.3, sz * T.z + 0.05 * (i - 1)), v3(1, 0, 0), 0.16, 0.9, i + 150);
  }

  return {
    /** `height` is that of the skirt's lower edge; `flowing` how much of a full stream runs through, `fallen` metres of it so far. */
    set(height: number, flowing: number, fallen: number) {
      const y = Math.min(S.high, Math.max(S.low, height));
      ring.position.y = y;
      outer.scale.y = CLAMP.outer - (y + h);
      inner.scale.y = CLAMP.inner - (y + h);
      flow(flowing, fallen);
    },
  };
}

