/**
 * The part of the tower crane that stands still: cast-in feet, pinned mast sections with their ladders and platforms, the
 * climbing cage parked at the bottom, and the head mast that carries the slewing ring.
 *
 * Metres. y is up and the mast stands over the origin.
 */
import * as THREE from "three";
import { bar, box, cyl, mats, node, paint, rail, tube, v3, type V3 } from "./kit";
import { CRANE } from "./crane-size";
import { angle, bars, bolt, flat, member, rect, rusty, sides, slab, wide, type XY } from "./crane-steel";

export const yellow = () => paint("#e6a70f", { rough: 0.5, coat: 0.3, dustAmount: 0.45, mudAmount: 0.6, scale: 0.22 });
export const slate = () => paint("#3b4247", { rough: 0.55, coat: 0.2, dustAmount: 0.6 });
export const pinSteel = rusty("#8b8883", 0.8, 0.45);

const HALF = CRANE.mastSide / 2;
const [LEG, T] = [0.15, 0.016];
const corners = [[1, 1], [1, -1], [-1, -1], [-1, 1]] as const;
const Y = v3(0, 1, 0);

/** An upright angle at a corner, heel outwards. */
function post(g: THREE.Object3D, mat: THREE.Material, half: number, leg: number, t: number, sx: number, sz: number, y0: number, y1: number, fine: boolean) {
  const [a, b] = [v3(sx * half, y0, sz * half), v3(sx * half, y1, sz * half)];
  if (!fine) {
    const c = (leg * 0.4) * -1;
    member(g, mat, rect(leg * 0.8, leg * 0.8), a.clone().add(v3(sx * c, 0, sz * c)), b.clone().add(v3(sx * c, 0, sz * c)), v3(1, 0, 0), false);
    return;
  }
  member(g, mat, angle(leg, t), a, b, sx === sz ? v3(-sx, 0, 0) : v3(0, 0, -sz));
}
/** Turns a drawing on the +z face to each of the four faces. */
const face = (k: number) => (x: number, y: number, z: number): V3 => {
  const [c, s] = [[1, 0], [0, 1], [-1, 0], [0, -1]][k] as [number, number];
  return v3(x * c + z * s, y, -x * s + z * c);
};

/** The pinned joint on one leg: two cheek plates from the section above over the leg below, and two pins with keepers. */
function joint(g: THREE.Object3D, mat: THREE.Material, sx: number, sz: number, y: number) {
  const at = HALF - 0.075;
  for (const s of sides) {
    const out = s > 0 ? v3(sx * (HALF + 0.011), y, sz * at) : v3(sx * at, y, sz * (HALF + 0.011));
    const u = s > 0 ? v3(0, 0, 1) : v3(1, 0, 0);
    flat(g, mat, [[-0.06, -0.2], [0.06, -0.2], [0.066, 0.16], [0.03, 0.23], [-0.03, 0.23], [-0.066, 0.16]], 0.022, out, u, Y);
  }
  for (const [k, dy] of [[1, -0.1], [-1, 0.09]] as const) {
    const axis = k > 0 ? v3(sx, 0, 0) : v3(0, 0, sz);
    const c = v3(sx * (HALF - 0.03), y + dy, sz * (HALF - 0.03));
    if (k > 0) c.z = sz * at;
    else c.x = sx * at;
    bolt(g, pinSteel, c, axis, 0.15, 0.021, 10);
    // The spring keeper through the pin's end.
    const e = c.clone().addScaledVector(axis, 0.078);
    tube(g, pinSteel, [e.clone().add(v3(0, 0.035, 0)), e.clone().add(v3(0, -0.02, 0)), e.clone().addScaledVector(axis, 0.012).add(v3(0, -0.035, 0)), e.clone().addScaledVector(axis, 0.02).add(v3(0, 0.02, 0))], 0.003, { radial: 4, seg: 8 });
  }
}

/** A mast section `L` long, standing on y = 0. Lattice of rolled angles welded to gussets, one ladder and one platform. */
export function mastSection(L: number, panels: number, fine: boolean): THREE.Group {
  const g = new THREE.Group();
  const steel = yellow();
  for (const [sx, sz] of corners) {
    post(g, steel, HALF, LEG, T, sx, sz, 0, L, fine);
    if (fine) joint(g, steel, sx, sz, 0);
  }
  const rise = (L - 0.3) / panels;
  const inset = HALF - 0.03;
  for (let k = 0; k < 4; k++) {
    const p = face(k);
    const out = p(0, 0, 1);
    const reach = HALF - 0.1;
    for (let i = 0; i < panels; i++) {
      const s = (i + k) % 2 ? 1 : -1;
      const [a, b] = [p(s * reach, 0.15 + i * rise + 0.05, inset), p(-s * reach, 0.15 + (i + 1) * rise - 0.05, inset)];
      if (fine) member(g, steel, angle(0.075, 0.008), a, b, out.clone().negate());
      else member(g, steel, rect(0.07, 0.05), a, b, out, false);
    }
    if (fine)
      for (let i = 0; i <= panels; i++) {
        // Where two braces meet, a gusset laps the chord's leg.
        const s = (i + k) % 2 ? 1 : -1;
        const h = i === 0 || i === panels ? 0.13 : 0.2;
        const y = 0.15 + i * rise;
        const edge = HALF - 0.02;
        const low = i === 0 ? -0.06 : -h;
        const high = i === panels ? 0.06 : h;
        flat(g, steel, [[0, low], [0, high], [-0.13, high * 0.85], [-0.24, high * 0.45], [-0.24, low * 0.45], [-0.13, low * 0.85]].map(([u, w]): XY => [s * u!, w!]), 0.012, p(s * edge, y, inset + 0.006), p(1, 0, 0), Y);
      }
    member(g, steel, fine ? angle(0.08, 0.008) : rect(0.07, 0.07), p(-HALF + 0.05, 0.1, inset), p(HALF - 0.05, 0.1, inset), out.clone().negate(), fine);
  }
  if (!fine) return g;

  /* Ladder, guard and rest platform. */
  const zinc = mats.galv();
  const [foot, head] = [v3(-0.3, 0.16, 0.42), v3(-0.3, L + 0.95, -0.24)];
  const lean = head.clone().sub(foot);
  const stile = (s: number) => v3(s * 0.2, 0, 0);
  for (const s of sides) member(g, zinc, rect(0.02, 0.05), foot.clone().add(stile(s)), head.clone().add(stile(s)), v3(1, 0, 0));
  const rungs = Math.floor(lean.length() / 0.28);
  for (let i = 1; i <= rungs; i++) {
    const c = foot.clone().addScaledVector(lean, i / (rungs + 0.4));
    bar(g, zinc, c.clone().add(stile(1)), c.clone().add(stile(-1)), 0.013, 6);
  }
  // The guard behind the climber: hoops joined by straps.
  const back = v3(0, lean.z, -lean.y).normalize().negate();
  const hoops = Math.floor((L - 2.6) / 0.75);
  const ring = (t: number, a: number) => foot.clone().addScaledVector(lean, t).add(v3(Math.cos(a) * 0.31, 0, 0)).addScaledVector(back, 0.08 + Math.sin(a) * 0.55);
  if (L > 3)
    for (let i = 0; i <= hoops; i++) {
      const t = (2.4 + i * 0.75) / lean.length();
      tube(g, zinc, [0, 0.5, 1, Math.PI / 2, Math.PI - 1, Math.PI - 0.5, Math.PI].map((a) => ring(t, a)), 0.008, { radial: 4, seg: 12 });
      if (i < hoops) for (const a of [0.35, 1.05, Math.PI / 2, Math.PI - 1.05, Math.PI - 0.35]) bar(g, zinc, ring(t, a), ring(t + 0.75 / lean.length(), a), 0.006, 4);
    }
  // The platform lies over half the mast; the ladder from below comes up through the other half.
  bars(g, zinc, 1.36, 0.72, 0, 0.12, 0.4);
  for (const z of [0.05, 0.75]) member(g, zinc, angle(0.05, 0.005), v3(-0.69, 0.07, z), v3(0.69, 0.07, z), Y);
  bars(g, zinc, 0.6, 0.66, 0.38, 0.12, -0.34);
  rail(g, zinc, [v3(0.08, 0.12, -0.66), v3(0.08, 0.12, 0.02)], { h: 1.1, r: 0.016, posts: 0.7 });
  // The supply cable, tied to a leg.
  for (let i = 0; i < 5; i++) {
    const y = ((i + 0.5) * L) / 5;
    slab(g, mats.black(), 0.06, 0.02, 0.05, 0.62, y, 0.72);
  }
  bar(g, mats.hose(), v3(0.62, 0, 0.72), v3(0.62, L, 0.72), 0.017, 7);
  return g;
}

/** Feet cast into the foundation, seen above its face: a post on a stiffened plate, bored for the mast's pins. */
export function feet(fine: boolean): THREE.Group {
  const g = new THREE.Group();
  const dark = slate();
  for (const [sx, sz] of corners) {
    const [x, z] = [sx * (HALF - 0.055), sz * (HALF - 0.055)];
    const h = CRANE.feet;
    slab(g, dark, 0.12, h + 0.32, 0.12, x, h / 2, z);
    if (!fine) continue;
    slab(g, dark, 0.4, 0.03, 0.4, x, 0.016, z);
    for (const [u, w] of [[1, 0], [0, 1], [-1, 0], [0, -1]] as const)
      flat(g, dark, [[0.05, 0], [0.19, 0], [0.19, 0.03], [0.08, 0.24], [0.05, 0.24]], 0.014, v3(x, 0.03, z), v3(u, 0, w), Y);
    for (const [u, w] of corners) bolt(g, pinSteel, v3(x + u * 0.155, 0.05, z + w * 0.155), Y, 0.09, 0.014);
    joint(g, dark, sx, sz, h);
  }
  return g;
}

/** The head mast: a short section stiffened by a deep belt, with the four hooks the climbing cage lifts it by. */
export function headMast(fine: boolean): THREE.Group {
  const g = new THREE.Group();
  const steel = yellow();
  const H = CRANE.headMast;
  for (const [sx, sz] of corners) {
    post(g, steel, HALF, LEG, T * 1.3, sx, sz, 0, H, fine);
    if (!fine) continue;
    joint(g, steel, sx, sz, 0);
    // The hooks fold out on the diagonal.
    const d = v3(sx, 0, sz).normalize();
    const at = v3(sx * (HALF + 0.02), 0.5, sz * (HALF + 0.02));
    flat(g, steel, [[-0.05, -0.12], [0.1, -0.2], [0.24, -0.16], [0.27, 0.05], [0.2, 0.05], [0.18, -0.08], [0.1, -0.08], [0.05, 0.28], [-0.05, 0.3]], 0.03, at, d, Y);
    bolt(g, pinSteel, at.clone().addScaledVector(d, 0.05), v3(-d.z, 0, d.x), 0.12, 0.018);
  }
  for (let k = 0; k < 4; k++) {
    const p = face(k);
    const z = HALF - 0.012;
    // The belt is waisted between the legs.
    flat(g, steel, [[-HALF + 0.02, 0.32], [-0.5, 0.52], [0.5, 0.52], [HALF - 0.02, 0.32], [HALF - 0.02, 1.05], [0.5, 0.86], [-0.5, 0.86], [-HALF + 0.02, 1.05]], 0.016, p(0, 0, z), p(1, 0, 0), Y);
    for (const y of [0.53, 0.85]) member(g, steel, rect(0.09, 0.02), p(-0.52, y, z + 0.03), p(0.52, y, z + 0.03), Y);
    for (const s of sides) member(g, steel, fine ? angle(0.09, 0.01) : rect(0.08, 0.06), p(s * 0.55, 0.92, z - 0.03), p(s * 0.06, H - 0.14, z - 0.03), p(0, 0, -1), fine);
    member(g, steel, fine ? angle(0.1, 0.01) : rect(0.09, 0.09), p(-HALF + 0.03, H - 0.06, z - 0.02), p(HALF - 0.03, H - 0.06, z - 0.02), p(0, 0, -1), fine);
    if (fine) flat(g, steel, [[-0.2, -0.24], [0.2, -0.24], [0.14, 0.03], [-0.14, 0.03]], 0.014, p(0, H - 0.09, z - 0.02), p(1, 0, 0), Y);
  }
  if (fine) {
    const zinc = mats.galv();
    bars(g, zinc, 1.36, 0.72, 0, 0.12, 0.4);
    // The last ladder stands upright, up through the middle of the ring.
    for (const s of sides) member(g, zinc, rect(0.02, 0.05), v3(s * 0.2, 0.12, -0.1), v3(s * 0.2, H + 1.0, -0.1), v3(1, 0, 0));
    for (let i = 0; i < 10; i++) bar(g, zinc, v3(-0.2, 0.4 + i * 0.28, -0.1), v3(0.2, 0.4 + i * 0.28, -0.1), 0.013, 6);
  }
  return g;
}

/**
 * The climbing cage, parked round the bottom of the mast between two raisings. It is open on the side new sections come
 * in from (+z), and its ram steps up the mast on the far side.
 */
export function cage(fine: boolean): THREE.Group {
  const g = new THREE.Group();
  const dark = slate();
  const [y0, y1, R] = [0.95, 10.75, 1.02];
  for (const [sx, sz] of corners) member(g, dark, rect(0.12, 0.12), v3(sx * R, y0, sz * R), v3(sx * R, y1, sz * R), v3(1, 0, 0), fine);
  const levels = [y0 + 0.15, 2.7, 4.35, 6.1, 7.7, 9.45, y1 - 0.08];
  for (let k = 0; k < 4; k++) {
    const p = face(k);
    const open = k === 0;
    levels.forEach((y, i) => {
      if (open && i > 2 && i < 6) return;
      const deep = i === 0 ? 0.26 : i === 2 ? 0.16 : 0.1;
      member(g, dark, rect(0.08, deep), p(-R, y, R), p(R, y, R), Y, false);
      const up = levels[i + 1];
      if (up === undefined || (open && i >= 2)) return;
      for (const s of sides) member(g, dark, fine ? angle(0.09, 0.01) : rect(0.08, 0.05), p(s * (R - 0.05), y + deep / 2, R), p(s * 0.08, up - 0.12, R), p(0, 0, -1), fine);
      if (fine) flat(g, dark, [[-0.18, -0.2], [0.18, -0.2], [0.18, 0.04], [-0.18, 0.04]], 0.012, p(0, up - 0.07, R + 0.01), p(1, 0, 0), Y);
    });
  }
  const zinc = mats.galv();
  const deckAt = (y: number, wide: readonly number[]) => {
    // Four gangways on brackets round the cage.
    for (let k = 0; k < 4; k++) {
      const p = face(k);
      const w = wide[k]!;
      if (!w) continue;
      const mid = p(0, y, R + 0.06 + w / 2);
      if (fine) bars(g, zinc, k % 2 ? w : 2 * R + 0.1, k % 2 ? 2 * R + 0.1 : w, mid.x, y, mid.z, k % 2 ? "x" : "z", 0.05, 0.2);
      else slab(g, zinc, k % 2 ? w : 2 * R, 0.04, k % 2 ? 2 * R : w, mid.x, y, mid.z);
      const o = R + 0.06 + w;
      const [l, r] = [wide[(k + 3) % 4]!, wide[(k + 1) % 4]!];
      const [xl, xr] = [-R - (l ? l + 0.06 : 0.05), R + (r ? r + 0.06 : 0.05)];
      rail(g, zinc, [p(xl, y, o), p(xr, y, o)], { h: 1.1, r: 0.019, posts: 1.3, toe: fine ? zinc : undefined });
      if (!l) rail(g, zinc, [p(xl, y, R + 0.1), p(xl, y, o)], { h: 1.1, r: 0.019 });
      if (!r) rail(g, zinc, [p(xr, y, R + 0.1), p(xr, y, o)], { h: 1.1, r: 0.019 });
      if (fine) {
        if (l) bars(g, zinc, w, w, ...(p(-R - 0.06 - l / 2, y, R + 0.06 + w / 2).toArray() as [number, number, number]), "z", 0.05, 0.2);
        for (const s of sides) {
          member(g, dark, rect(0.05, 0.05), p(s * R, y - 0.06, R), p(s * R, y - 0.06, o), Y);
          member(g, dark, rect(0.04, 0.04), p(s * R, y - 0.8, R + 0.05), p(s * R, y - 0.08, o - 0.08), Y);
        }
      }
    }
  };
  deckAt(3.72, [0.7, 0.7, 0.7, 0.7]);
  deckAt(9.0, [0, 0, 1.0, 0.0]);
  if (!fine) return g;

  // Guide rollers that hold the cage off the legs of the mast.
  for (const y of [1.35, 4.35, 7.7, 10.45])
    for (const [sx, sz] of corners)
      for (const s of sides) {
        const c = s > 0 ? v3(sx * (HALF + 0.055), y, sz * (HALF - 0.08)) : v3(sx * (HALF - 0.08), y, sz * (HALF + 0.055));
        cyl(g, pinSteel, 0.05, 0.07, c.x, c.y, c.z, { axis: s > 0 ? "z" : "x", seg: 14 });
        const out = s > 0 ? v3(sx, 0, 0) : v3(0, 0, sz);
        slab(g, dark, s > 0 ? 0.12 : 0.1, 0.13, s > 0 ? 0.1 : 0.12, c.x + out.x * 0.09, c.y, c.z + out.z * 0.09);
      }
  // Ram, its yoke and the power pack, on the closed side.
  const z = -(HALF + 0.17);
  cyl(g, dark, 0.085, 1.5, 0, 2.1, z, { seg: 20 });
  cyl(g, mats.chrome(), 0.055, 0.5, 0, 1.15, z, { seg: 18 });
  cyl(g, dark, 0.1, 0.07, 0, 1.36, z, { seg: 20 });
  member(g, dark, wide(0.28, 0.16, 0.018, 0.012), v3(-0.78, 0.82, z + 0.02), v3(0.78, 0.82, z + 0.02), Y);
  member(g, dark, wide(0.3, 0.16, 0.018, 0.012), v3(-R, 2.95, z), v3(R, 2.95, z), Y);
  const pack = node(g, 0.75, 3.74, -(R + 0.36));
  box(pack, paint("#2f5f86", { rough: 0.5 }), 0.62, 0.34, 0.4, 0, 0.2, 0, { r: 0.02 });
  cyl(pack, paint("#5b6468"), 0.1, 0.3, -0.1, 0.5, 0, { seg: 18 });
  cyl(pack, mats.black(), 0.035, 0.05, 0.2, 0.39, 0.08, { seg: 12 });
  for (const s of sides) tube(g, mats.hose(), [v3(0.6 + s * 0.05, 4.1, -(R + 0.3)), v3(0.4, 4.3, -R - 0.1), v3(0.12, 3.4, z - 0.04), v3(s * 0.06, 2.82 - (s > 0 ? 0 : 1.3), z - 0.09)], 0.011, { radial: 7, seg: 22 });
  // The beam a new section hangs from while it is run in.
  for (const s of sides) member(g, dark, wide(0.16, 0.09, 0.01, 0.007), v3(s * 0.62, y1 - 0.12, -R), v3(s * 0.62, y1 - 0.12, R + 1.1), Y);
  return g;
}

/** What stands round the foot: the foundation's face, the switch cabinet, the slack in the supply cable and a fence. */
export function base(fine: boolean): THREE.Group {
  const g = new THREE.Group();
  const cast = mats.concrete();
  box(g, cast, 5.6, 0.5, 5.6, 0, -0.25, 0, { r: fine ? 0.03 : 0 });
  if (!fine) return g;
  const cab = node(g, 2.35, 0, 1.7, { ry: -Math.PI / 2 });
  box(cab, paint("#d8d6cd", { rough: 0.45 }), 0.8, 1.25, 0.42, 0, 0.8, 0, { r: 0.015 });
  slab(cab, mats.dark(), 0.86, 0.05, 0.5, 0, 1.46, 0.02);
  for (const s of sides) {
    slab(cab, mats.dark(), 0.05, 0.18, 0.4, s * 0.34, 0.09, 0);
    slab(cab, paint("#cbc9c0", { rough: 0.45 }), 0.375, 1.14, 0.012, s * 0.194, 0.8, 0.214);
    slab(cab, mats.black(), 0.02, 0.12, 0.03, s * 0.03, 0.85, 0.226);
  }
  cyl(cab, mats.red(), 0.028, 0.03, 0.22, 1.2, 0.23, { axis: "z", seg: 16 });
  // Cable: out of the cabinet, two loops on the slab, and up the inside of the mast.
  const loop = Array.from({ length: 17 }, (_, i) => {
    const a = (i / 8) * Math.PI * 2 + 0.6;
    return v3(1.55 + Math.cos(a) * (0.4 + i * 0.006), 0.02 + (i > 8 ? 0.03 : 0), -0.35 + Math.sin(a) * (0.4 + i * 0.006));
  });
  tube(g, mats.hose(), [v3(2.3, 0.3, 1.7), v3(2.05, 0.05, 1.6), v3(1.95, 0.02, 0.6), ...loop, v3(1.2, 0.03, 0.4), v3(0.75, 0.05, 0.7), v3(0.62, 0.4, 0.72)], 0.017, { radial: 7, seg: 150 });
  // Earth strap.
  tube(g, paint("#7a4a2a", { metal: 0.6, rough: 0.5 }), [v3(-0.9, 0.12, -0.8), v3(-1.15, 0.03, -0.95), v3(-2.2, 0.012, -1.5), v3(-2.9, -0.05, -1.8)], 0.008, { radial: 5, seg: 20 });
  return g;
}
