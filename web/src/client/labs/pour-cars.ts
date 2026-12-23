/**
 * Cars, pickups and vans for the kerb and the lane that stays open. Each is a lofted shell with its glass, wheels and
 * lamps, at the outside sizes of common American models: a sedan of 4.9 m, a crossover of 4.7, a crew-cab pickup of 5.9, a
 * cargo van of 6.0. No maker's shape is copied. +z is forward; metres.
 */
import * as THREE from "three";
import { rng } from "../../models/kit";
import { lerp } from "../../models/maths";
import { Faces } from "./pour-walls";

export type CarKind = "sedan" | "wagon" | "pickup" | "van";
interface Shape {
  long: number;
  /** Half the width at the belt, and at the roof. */
  half: number;
  roofHalf: number;
  /** Upper edge of the lower body along the length: [share from the back, height]. */
  belt: [number, number][];
  /** Glasshouse: where it meets the body at the back and front, and where the roof begins and ends. */
  house: [back: number, roofBack: number, roofFront: number, front: number];
  roof: number;
  wheel: number;
  axles: [number, number];
  /** Solid sides behind the front doors. */
  blind?: boolean;
  bed?: [from: number, to: number];
}
const SHAPES: Record<CarKind, Shape> = {
  sedan: { long: 4.9, half: 0.92, roofHalf: 0.6, belt: [[0, 0.86], [0.03, 0.98], [0.2, 1.02], [0.7, 0.98], [0.93, 0.8], [1, 0.66]], house: [0.13, 0.3, 0.52, 0.72], roof: 1.45, wheel: 0.335, axles: [0.2, 0.795] },
  wagon: { long: 4.7, half: 0.93, roofHalf: 0.68, belt: [[0, 0.95], [0.02, 1.05], [0.7, 1.06], [0.94, 0.94], [1, 0.76]], house: [0.02, 0.09, 0.55, 0.74], roof: 1.69, wheel: 0.355, axles: [0.19, 0.79] },
  pickup: { long: 5.9, half: 1.0, roofHalf: 0.72, belt: [[0, 1.24], [0.02, 1.27], [0.68, 1.24], [0.93, 1.16], [1, 0.98]], house: [0.335, 0.365, 0.6, 0.71], roof: 1.94, wheel: 0.41, axles: [0.2, 0.815], bed: [0.015, 0.325] },
  van: { long: 6.0, half: 1.02, roofHalf: 0.86, belt: [[0, 1.3], [0.75, 1.3], [0.93, 1.12], [1, 0.82]], house: [0.0, 0.01, 0.73, 0.88], roof: 2.55, wheel: 0.36, axles: [0.2, 0.81], blind: true },
};
const DARK = new THREE.Color("#15181a");
const TYRE = new THREE.Color("#1c1c1b");
const RIM = new THREE.Color("#a9adb0");
const GLASS = new THREE.Color("#10181d");
const WHITE = new THREE.Color("#ffffff");

/** The painted shell, and everything on it that is not painted. */
function build(kind: CarKind, fine: boolean): [paint: THREE.BufferGeometry, rest: THREE.BufferGeometry] {
  const s = SHAPES[kind];
  const [paint, rest] = [new Faces(), new Faces()];
  const z = (share: number) => (share - 0.5) * s.long;
  const beltAt = (share: number) => {
    const i = Math.max(1, s.belt.findIndex(([a]) => a >= share));
    const [p, q] = [s.belt[i - 1]!, s.belt[i]!];
    return lerp(p[1], q[1], (share - p[0]) / (q[0] - p[0]));
  };
  /** Half outline of the lower body, from the sill up over the shoulder to the middle of its top. */
  const outline = (share: number): [number, number][] => {
    const end = Math.min(1, share / 0.035, (1 - share) / 0.06);
    const h = s.half * lerp(0.84, 1, Math.sqrt(end));
    const y = beltAt(share);
    return [[h * 0.93, 0.27], [h * 0.99, 0.5], [h, 0.68], [h * 0.985, y - 0.1], [h * 0.93, y - 0.015], [h * 0.5, y + 0.025], [0, y + 0.035]];
  };
  const n = fine ? 26 : 9;
  const at = Array.from({ length: n + 1 }, (_, i) => i / n);
  for (let i = 0; i < n; i++) {
    const [a, b] = [outline(at[i]!), outline(at[i + 1]!)];
    const [za, zb] = [z(at[i]!), z(at[i + 1]!)];
    const open = s.bed && at[i + 1]! > s.bed[0] && at[i]! < s.bed[1];
    for (let k = 0; k + 1 < a.length; k++) {
      if (open && k > 3) continue;
      const [[x0, y0], [x1, y1], [x2, y2], [x3, y3]] = [a[k]!, b[k]!, b[k + 1]!, a[k + 1]!];
      paint.quad([x1, y1, zb], [x0, y0, za], [x3, y3, za], [x2, y2, zb], WHITE);
      paint.quad([-x0, y0, za], [-x1, y1, zb], [-x2, y2, zb], [-x3, y3, za], WHITE);
    }
  }
  for (const [share, dir] of [[0, -1], [1, 1]] as const) {
    const o = outline(share);
    for (let k = 0; k + 1 < o.length; k++) {
      const [[x0, y0], [x1, y1]] = [o[k]!, o[k + 1]!];
      if (dir > 0) paint.quad([-x0, y0, z(1)], [x0, y0, z(1)], [x1, y1, z(1)], [-x1, y1, z(1)], WHITE);
      else paint.quad([x0, y0, z(0)], [-x0, y0, z(0)], [-x1, y1, z(0)], [x1, y1, z(0)], WHITE);
    }
  }
  rest.block(-s.half * 0.9, 0.2, z(0.03), s.half * 0.9, 0.3, z(0.97), DARK, "t");

  /* Glasshouse: two screens, the sides and the roof. */
  const [h0, h1, h2, h3] = s.house;
  const foot = (share: number): [number, number, number] => [s.half * 0.9, beltAt(share) + 0.01, z(share)];
  const head = (share: number): [number, number, number] => [s.roofHalf, s.roof - 0.05, z(share)];
  const mirror = ([x, y, q]: readonly [number, number, number]): [number, number, number] => [-x, y, q];
  const [A, B, C, D] = [foot(h0), head(h1), head(h2), foot(h3)];
  const wall = s.blind ? paint : rest;
  const tone = s.blind ? WHITE : GLASS;
  const door = s.blind ? 0.62 : h1;
  rest.quad(mirror(D), D, C, mirror(C), GLASS);
  wall.quad(A, mirror(A), mirror(B), B, tone);
  if (s.blind) {
    const [p, q] = [foot(door), head(door)];
    paint.quad(p, A, B, q, WHITE);
    paint.quad(mirror(A), mirror(p), mirror(q), mirror(B), WHITE);
    rest.quad(D, p, q, C, GLASS);
    rest.quad(mirror(p), mirror(D), mirror(C), mirror(q), GLASS);
  } else {
    rest.quad(D, A, B, C, GLASS);
    rest.quad(mirror(A), mirror(D), mirror(C), mirror(B), GLASS);
  }
  // The roof is domed a little, with its rails.
  const crown = s.roof;
  const [rx, r0, r1] = [s.roofHalf, z(h1), z(h2)];
  for (const k of [1, -1]) {
    const [i, o] = k > 0 ? [0, rx] : [-rx, 0];
    paint.quad([i, k > 0 ? crown : crown - 0.05, r1], [o, k > 0 ? crown - 0.05 : crown, r1], [o, k > 0 ? crown - 0.05 : crown, r0], [i, k > 0 ? crown : crown - 0.05, r0], WHITE);
  }
  // Pillars stand out by a finger from the glass.
  const strip = (a: readonly number[], b: readonly number[], w: number) => {
    for (const k of [1, -1]) {
      const p = (v: readonly number[], d: number): [number, number, number] => [k * (v[0]! + 0.012), v[1]!, v[2]! + d];
      if (k > 0) paint.quad(p(a, w), p(a, -w), p(b, -w), p(b, w), WHITE);
      else paint.quad(p(a, -w), p(a, w), p(b, w), p(b, -w), WHITE);
    }
  };
  if (!s.blind) {
    const mid = (h1 + h2) / 2;
    strip(foot(mid), head(mid + 0.01), 0.045);
    strip(foot(h3 - 0.01), head(h2 - 0.004), 0.05);
    strip(foot(h0 + 0.02), head(h1 + 0.012), kind === "sedan" ? 0.13 : 0.09);
  } else strip(foot(h3 - 0.01), head(h2 - 0.004), 0.05);

  /* The open bed of a pickup, with its floor and inner sides. */
  if (s.bed) {
    const [b0, b1] = [z(s.bed[0]) + 0.05, z(s.bed[1])];
    const w = s.half * 0.86;
    const [lo, hi] = [0.72, beltAt(0.1)];
    rest.quad([-w, lo, b1], [w, lo, b1], [w, lo, b0], [-w, lo, b0], DARK);
    rest.quad([w, lo, b1], [w, lo, b0], [w, hi, b0], [w, hi, b1], DARK);
    rest.quad([w, hi, b1], [w, hi, b0], [w, lo, b0], [w, lo, b1], DARK);
    rest.quad([-w, lo, b1], [-w, lo, b0], [-w, hi, b0], [-w, hi, b1], DARK);
    rest.quad([-w, lo, b0], [w, lo, b0], [w, hi, b0], [-w, hi, b0], DARK);
    rest.quad([w, lo, b1], [-w, lo, b1], [-w, hi + 0.02, b1], [w, hi + 0.02, b1], DARK);
  }

  /* Lamps, grille, plates, handles, mirrors. */
  const y = beltAt(1);
  const face = (x0: number, y0: number, x1: number, y1: number, front: boolean, c: THREE.Color) => {
    const q = front ? z(1) + 0.006 : z(0) - 0.006;
    if (front) rest.quad([x0, y0, q], [x1, y0, q], [x1, y1, q], [x0, y1, q], c);
    else rest.quad([x1, y0, q], [x0, y0, q], [x0, y1, q], [x1, y1, q], c);
  };
  const [lamp, tail, plate] = [new THREE.Color("#e8ebec"), new THREE.Color("#8d1512"), new THREE.Color("#d9dad6")];
  face(-s.half * 0.5, 0.4, s.half * 0.5, y - 0.1, true, DARK);
  for (const k of [1, -1]) {
    face(Math.min(k * 0.52, k * 0.76) * (s.half / 0.92), y - 0.22, Math.max(k * 0.52, k * 0.76) * (s.half / 0.92), y - 0.07, true, lamp);
    const t = beltAt(0);
    face(Math.min(k * 0.54, k * 0.76) * (s.half / 0.92), t - 0.24, Math.max(k * 0.54, k * 0.76) * (s.half / 0.92), t - 0.06, false, tail);
    const m = z(h3) - 0.12;
    rest.block(k > 0 ? s.half * 0.95 : -s.half * 0.95 - 0.2, beltAt(h3) + 0.05, m - 0.05, k > 0 ? s.half * 0.95 + 0.2 : -s.half * 0.95, beltAt(h3) + 0.21, m + 0.05, DARK, "");
  }
  face(-0.16, 0.5, 0.16, 0.62, false, plate);
  if (kind === "van" || kind === "pickup") rest.block(-s.half * 0.93, 0.38, z(0) - 0.1, s.half * 0.93, 0.55, z(0) + 0.02, RIM, "");

  /* Wheels in dark arches. */
  const spokes = fine ? 18 : 8;
  for (const a of s.axles)
    for (const k of [1, -1]) {
      const [cz, r] = [z(a), s.wheel];
      const disc = (radius: number, x: number, c: THREE.Color, upper = false) => {
        for (let i = 0; i < spokes; i += 2) {
          const p = (j: number): [number, number, number] => {
            const t = (j / spokes) * (upper ? Math.PI : 2 * Math.PI);
            return [k * x, r + Math.sin(t) * radius, cz + Math.cos(t) * radius];
          };
          const o: [number, number, number] = [k * x, r, cz];
          if (k < 0) rest.quad(o, p(i), p(i + 1), p(i + 2), c);
          else rest.quad(o, p(i + 2), p(i + 1), p(i), c);
        }
      };
      disc(r + 0.075, s.half + 0.004, DARK, true);
      for (let i = 0; i < spokes; i++) {
        const [t, u] = [(i / spokes) * 2 * Math.PI, ((i + 1) / spokes) * 2 * Math.PI];
        const p = (q: number, x: number): [number, number, number] => [k * x, r + Math.sin(q) * r, cz + Math.cos(q) * r];
        const [x0, x1] = [s.half - 0.2, s.half + 0.012];
        if (k > 0) rest.quad(p(t, x1), p(u, x1), p(u, x0), p(t, x0), TYRE);
        else rest.quad(p(u, x1), p(t, x1), p(t, x0), p(u, x0), TYRE);
      }
      disc(r, s.half + 0.012, TYRE);
      disc(r * 0.66, s.half + 0.02, RIM);
      disc(r * 0.2, s.half + 0.026, DARK);
    }
  const shape = (f: Faces) => {
    const g = f.mesh(new THREE.Group(), WALLET)!.geometry;
    g.deleteAttribute("wear");
    return g;
  };
  return [shape(paint), shape(rest)];
}
const WALLET = new THREE.MeshBasicMaterial();

const PAINTS = ["#e9e9e6", "#1b1d1f", "#8b8f92", "#c4c7c8", "#5a1a1a", "#1f2f45", "#3d4a3f", "#b9b3a4", "#7a2420", "#2a4c70"];

export interface Parked {
  kind: CarKind;
  x: number;
  z: number;
  /** Turn about y: 0 faces +z. */
  yaw: number;
  color?: string;
}
/** Many cars in two draw calls for each kind. */
export function makeCars(list: Parked[], fine: boolean) {
  const group = new THREE.Group();
  const lacquer = new THREE.MeshPhysicalMaterial({ name: "lacquer", roughness: 0.32, metalness: 0.15, clearcoat: 1, clearcoatRoughness: 0.06, side: THREE.DoubleSide });
  const trim = new THREE.MeshStandardMaterial({ name: "trim", vertexColors: true, roughness: 0.24, metalness: 0.1, envMapIntensity: 1.2 });
  const r = rng(19);
  const slots = list.map((car) => {
    const color = car.color ?? PAINTS[Math.floor(r() * PAINTS.length)]!;
    return { car, color, i: 0, meshes: [] as THREE.InstancedMesh[] };
  });
  for (const kind of ["sedan", "wagon", "pickup", "van"] as const) {
    const mine = slots.filter((s) => s.car.kind === kind);
    if (!mine.length) continue;
    const [shell, rest] = build(kind, fine);
    shell.deleteAttribute("color");
    const meshes = [new THREE.InstancedMesh(shell, lacquer, mine.length), new THREE.InstancedMesh(rest, trim, mine.length)];
    mine.forEach((s, i) => {
      s.i = i;
      s.meshes = meshes;
      meshes[0]!.setColorAt(i, new THREE.Color(s.color));
    });
    for (const m of meshes) {
      m.castShadow = m === meshes[0];
      m.receiveShadow = true;
      m.frustumCulled = false;
      group.add(m);
    }
  }
  const m = new THREE.Matrix4();
  const move = (i: number, x: number, z: number, yaw: number) => {
    const s = slots[i]!;
    m.makeRotationY(yaw).setPosition(x, 0, z);
    for (const mesh of s.meshes) {
      mesh.setMatrixAt(s.i, m);
      mesh.instanceMatrix.needsUpdate = true;
    }
  };
  slots.forEach((s, i) => move(i, s.car.x, s.car.z, s.car.yaw));
  return { group, move };
}
