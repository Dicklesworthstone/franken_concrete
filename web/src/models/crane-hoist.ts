/**
 * What lifts on the tower crane: the hoist winch at the jib's foot, the sheaves, the trolley with its own winch and
 * maintenance basket, and the hook block with its swivel hook.
 *
 * Winches are drawn in the frame that slews (y = 0 at the top of the mast, the jib along +z). The trolley's origin is on
 * the slewing plane between its sheaves' axles; the block's is midway between its own, with the hook below.
 */
import * as THREE from "three";
import { bar, box, cyl, mats, paint, rail, v3, type V3 } from "./kit";
import { CRANE, REEVE, TROLLEY } from "./crane-size";
import { pinSteel, slate, yellow } from "./crane-mast";
import { TAU, angle, bars, bolt, flat, member, rect, sides, slab, type XY } from "./crane-steel";
import { turn } from "./running";

const C = CRANE.chordY;
const Y = v3(0, 1, 0);
const Z = v3(0, 0, 1);
const X = v3(1, 0, 0);

/** A rope sheave about x: a grooved rim, a dished web with holes, and a hub. `r` is where the rope's middle runs. */
export function sheave(r: number, rope: number, fine: boolean): THREE.BufferGeometry {
  const [w, lip] = [rope * 1.5, rope * 1.6];
  const hub = r * 0.24;
  if (!fine) return new THREE.CylinderGeometry(r + lip, r + lip, 2 * w, 11).rotateZ(Math.PI / 2);
  const pts: XY[] = [];
  const groove = 7;
  // Round the section: outside of the hub, up one side of the web, over the groove, and down the other.
  pts.push([hub * 0.5, -w * 1.25], [hub, -w * 1.25], [hub, -w * 0.35], [r * 0.8, -w * 0.35], [r * 0.84, -w], [r + lip, -w]);
  for (let i = 0; i <= groove; i++) {
    const a = Math.PI * (0.94 - (0.88 * i) / groove);
    pts.push([r + rope * 0.05 - Math.sin(a) * rope * 0.55 + (Math.abs(Math.cos(a)) > 0.9 ? rope * 0.4 : 0), -Math.cos(Math.PI - a) * rope * 0.62]);
  }
  pts.push([r + lip, w], [r * 0.84, w], [r * 0.8, w * 0.35], [hub, w * 0.35], [hub, w * 1.25], [hub * 0.5, w * 1.25]);
  const g = new THREE.LatheGeometry(pts.map(([a, b]) => new THREE.Vector2(a, b)), 36);
  g.rotateZ(-Math.PI / 2);
  const flatShaded = g.toNonIndexed();
  flatShaded.computeVertexNormals();
  g.dispose();
  return flatShaded;
}
export const sheaveMat = () => paint("#4e5356", { rough: 0.5, coat: 0.1, metal: 0.55, dustAmount: 0.4 });

/** Painted marks across a sheave's web, so that its turning shows. */
export function spokes(r: number, w: number): THREE.BufferGeometry {
  const pos: number[] = [];
  for (const s of sides)
    for (let i = 0; i < 5; i++) {
      // Each lightening hole is a dark disc on the web.
      const a = (i / 5) * TAU;
      const [cy, cz, q] = [Math.cos(a) * r * 0.52, Math.sin(a) * r * 0.52, r * 0.15];
      for (let k = 0; k < 10; k++) {
        const [b, c] = [(k / 10) * TAU, ((k + 1) / 10) * TAU];
        const p = [[s * w, cy, cz], [s * w, cy + Math.cos(b) * q, cz + Math.sin(b) * q], [s * w, cy + Math.cos(c) * q, cz + Math.sin(c) * q]];
        pos.push(...p[0]!, ...(s > 0 ? p[1]! : p[2]!), ...(s > 0 ? p[2]! : p[1]!));
      }
    }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.computeVertexNormals();
  return g;
}

/** A drum about x with flanges, and its grooved barrel between them. */
export function drumBody(half: number, r: number, flange: number, rope: number, fine: boolean): THREE.Group {
  const g = new THREE.Group();
  const steel = slate();
  cyl(g, steel, r - rope / 2 - 0.001, 2 * half, 0, 0, 0, { axis: "x", seg: fine ? 40 : 12 });
  for (const s of sides) {
    turn(g, steel, s > 0 ? [[r - rope, 0], [flange, 0.0], [flange, 0.012], [r, 0.03], [0.05, 0.03]] : [[0.05, -0.03], [r, -0.03], [flange, -0.012], [flange, 0], [r - rope, 0]], s * half, 0, 0, { axis: "x", seg: fine ? 44 : 14 });
    if (!fine) continue;
    for (let i = 0; i < 8; i++) {
      const a = (i / 8) * TAU;
      cyl(g, pinSteel, 0.009, 0.016, s * (half + 0.034), Math.cos(a) * r * 0.62, Math.sin(a) * r * 0.62, { axis: "x", seg: 6 });
    }
    cyl(g, pinSteel, 0.045, 0.12, s * (half + 0.07), 0, 0, { axis: "x", seg: 20 });
  }
  if (fine) {
    // The rope's end is held by three clamps on the flange.
    for (let i = 0; i < 3; i++) slab(g, pinSteel, 0.02, 0.05, 0.035, -half - 0.02, Math.cos(i * 0.35) * r * 0.85, Math.sin(i * 0.35) * r * 0.85, 0, i * 0.35);
  }
  return g;
}

/** A finned motor lying along x, its shaft towards -x when `s` is 1. */
function motor(g: THREE.Object3D, mat: THREE.Material, x: number, y: number, z: number, r: number, len: number, s: number) {
  cyl(g, mat, r * 0.92, len, x + (s * len) / 2, y, z, { axis: "x", seg: 24 });
  const n = 26;
  for (let i = 0; i < n; i++) {
    const a = (i / n) * TAU;
    slab(g, mat, len * 0.86, 0.004, r * 0.22, x + (s * len) / 2, y + Math.sin(a) * r, z + Math.cos(a) * r, 0, -a);
  }
  cyl(g, mat, r * 1.12, 0.022, x + s * 0.011, y, z, { axis: "x", seg: 24 });
  cyl(g, mats.dark(), r * 1.08, len * 0.26, x + s * len * 1.1, y, z, { axis: "x", seg: 24 });
  box(g, mat, len * 0.42, r * 0.5, r * 0.9, x + s * len * 0.42, y + r * 1.25, z, { r: 0.01 });
  for (const q of [0.2, 0.8]) for (const o of sides) slab(g, mat, 0.05, r * 0.4, r * 0.3, x + s * len * q, y - r * 1.05, z + o * r * 0.7);
}

export const [HOIST_HALF, LUFF_HALF] = [((REEVE.drum.turns + 0.6) * REEVE.drum.pitch) / 2, ((TROLLEY.drum.turns + 1) * TROLLEY.drum.pitch) / 2];

/** The still parts of both winches: frames, gearboxes, motors, guards, and the brackets of the fixed sheaves. */
export function winches(g: THREE.Object3D, fine: boolean) {
  const steel = yellow();
  const blue = paint("#4c6272", { rough: 0.5, dustAmount: 0.5 });
  const zinc = mats.galv();
  const [dz, dy] = [REEVE.drumAt[0], C + REEVE.drumAt[1]];
  // Hoist: the drum lies across the jib's foot; gearbox and motor stand outside the lattice on its own platform.
  for (const s of sides) {
    const x = s * (HOIST_HALF + 0.09);
    flat(g, steel, [[-0.34, -0.56], [0.34, -0.56], [0.13, 0.08], [0.06, 0.13], [-0.06, 0.13], [-0.13, 0.08]], 0.02, v3(x, dy, dz), Z, Y);
    if (!fine) continue;
    cyl(g, blue, 0.085, 0.05, x + s * 0.03, dy, dz, { axis: "x", seg: 20 });
    for (let i = 0; i < 4; i++) cyl(g, pinSteel, 0.009, 0.02, x + s * 0.055, dy + Math.cos(i * 1.571 + 0.785) * 0.068, dz + Math.sin(i * 1.571 + 0.785) * 0.068, { axis: "x", seg: 6 });
  }
  for (const z of [dz - 0.32, dz + 0.32]) member(g, steel, rect(0.1, 0.08), v3(-0.95, C + 0.09, z), v3(1.42, C + 0.09, z), Y);
  const gx = -(HOIST_HALF + 0.13);
  if (fine) {
    // The gearbox stands on the left of the drum and hands the motor's shaft back over to a line beside it.
    const case_: XY[] = [[-0.2, -0.2], [0.42, -0.22], [0.5, -0.12], [0.5, 0.1], [0.4, 0.2], [0.1, 0.26], [-0.16, 0.24], [-0.24, 0.1], [-0.24, -0.12]];
    flat(g, blue, case_, 0.2, v3(gx - 0.12, dy - 0.03, dz), Z, Y);
    flat(g, blue, case_.map(([a, b]) => [a * 1.05, b * 1.07]), 0.018, v3(gx - 0.12, dy - 0.03, dz), Z, Y);
    for (const [a, b] of case_) bolt(g, pinSteel, v3(gx - 0.12, dy - 0.03 + b * 1.02, dz + a * 1.01), X, 0.05, 0.007);
    for (const a of [0, 0.34]) cyl(g, blue, 0.07, 0.03, gx - 0.235, dy, dz + a, { axis: "x", seg: 20 });
    motor(g, blue, gx - 0.34, dy, dz + 0.34, 0.15, 0.42, -1);
    cyl(g, mats.black(), 0.012, 0.04, gx - 0.12, dy + 0.26, dz + 0.05, { seg: 10 });
    slab(g, steel, 0.6, 0.36, 0.02, gx - 0.42, C + 0.31, dz + 0.34);
    slab(g, steel, 0.5, 0.02, 0.34, gx - 0.55, dy - 0.18, dz + 0.34);
    slab(g, steel, 0.24, 0.02, 0.6, gx - 0.12, dy - 0.27, dz + 0.1);
    // Spring brake on the high-speed shaft.
    for (const s of sides) flat(g, slate(), [[-0.03, -0.16], [0.03, -0.16], [0.05, 0.1], [-0.05, 0.1]], 0.05, v3(gx - 0.29, dy, dz + 0.34 + s * 0.14), Z, Y);
    member(g, slate(), rect(0.05, 0.04), v3(gx - 0.29, dy + 0.12, dz + 0.2), v3(gx - 0.29, dy + 0.12, dz + 0.48), Y);
    // Platforms on both sides, with rails.
    bars(g, zinc, 0.75, 1.25, 1.0, C + 0.15, dz + 0.12, "z", 0.05, 0.14);
    bars(g, zinc, 0.62, 1.25, -1.32, C + 0.15, dz + 0.12, "z", 0.05, 0.14);
    for (const z of [dz - 0.32, dz + 0.32]) member(g, steel, rect(0.08, 0.08), v3(-1.62, C + 0.09, z), v3(-0.95, C + 0.09, z), Y);
    rail(g, zinc, [v3(0.63, C + 0.15, dz - 0.5), v3(1.37, C + 0.15, dz - 0.5), v3(1.37, C + 0.15, dz + 0.74), v3(0.63, C + 0.15, dz + 0.74)], { h: 1.08, r: 0.016, posts: 0.8, toe: zinc });
    rail(g, zinc, [v3(-1.02, C + 0.15, dz + 0.74), v3(-1.62, C + 0.15, dz + 0.74), v3(-1.62, C + 0.15, dz - 0.5), v3(-1.02, C + 0.15, dz - 0.5)], { h: 1.08, r: 0.016, posts: 0.8, toe: zinc });
    // Guard over the drum, open towards the rope.
    const hood = new THREE.Mesh(new THREE.CylinderGeometry(0.345, 0.345, 2 * HOIST_HALF + 0.1, 20, 1, true, -0.5, 1.9).rotateZ(-Math.PI / 2), steelMesh());
    hood.position.set(0, dy, dz);
    hood.rotation.x = 1.9;
    g.add(hood);
  } else {
    slab(g, blue, 0.8, 0.36, 0.5, gx - 0.4, dy, dz + 0.2);
    slab(g, zinc, 3.0, 0.03, 1.2, 0, C + 0.14, dz + 0.1);
  }

  // The load-measuring sheave: hung on a pivoted plate at the head of the end post, held by a dynamometer.
  const [lz, ly] = [REEVE.limiter[0], C + REEVE.limiter[1]];
  for (const s of sides) {
    flat(g, steel, [[-0.05, -0.12], [0.1, -0.12], [0.3, 0.05], [0.42, 0.42], [0.32, 0.46], [0.04, 0.3], [-0.06, 0.08]], 0.014, v3(s * 0.045, ly, lz), Z, Y);
    if (fine) member(g, steel, angle(0.06, 0.007), v3(s * 0.34, C + 0.05, lz + 0.46), v3(s * 0.1, ly + 0.5, lz + 0.46), Z);
  }
  bolt(g, pinSteel, v3(0, ly, lz), X, 0.15, 0.02, 10);
  if (fine) {
    member(g, steel, rect(0.28, 0.1), v3(0, ly + 0.42, lz + 0.34), v3(0, ly + 0.42, lz + 0.52), Y);
    cyl(g, mats.chrome(), 0.028, 0.16, 0, ly + 0.02, lz + 0.38, { axis: "z", seg: 14 });
  }
  const [fz, fy] = [REEVE.foot[0], C + REEVE.foot[1]];
  for (const s of sides) flat(g, steel, [[-0.1, -0.1], [0.1, -0.1], [0.12, 0.05], [-0.4, 0.1], [-0.4, 0]], 0.014, v3(s * 0.05, fy, fz), Z, Y);
  bolt(g, pinSteel, v3(0, fy, fz), X, 0.17, 0.02, 10);
  member(g, steel, rect(0.09, 0.07), v3(-0.44, C + 0.01, fz - 0.36), v3(0.44, C + 0.01, fz - 0.36), Y);

  /* Trolley winch, across the jib at the end of its first section. */
  const [tz, ty] = [TROLLEY.drumAt[0], C + TROLLEY.drumAt[1]];
  for (const s of sides) flat(g, steel, [[-0.2, -0.27], [0.2, -0.27], [0.08, 0.08], [-0.08, 0.08]], 0.014, v3(s * (LUFF_HALF + 0.05), ty, tz), Z, Y);
  for (const z of [tz - 0.18, tz + 0.18]) member(g, steel, rect(0.07, 0.06), v3(-0.45, C + 0.06, z), v3(1.3, C + 0.06, z), Y);
  if (!fine) {
    slab(g, blue, 0.6, 0.24, 0.26, 0.8, ty, tz);
    return;
  }
  cyl(g, blue, 0.13, 0.22, LUFF_HALF + 0.19, ty, tz, { axis: "x", seg: 24 });
  cyl(g, blue, 0.145, 0.02, LUFF_HALF + 0.24, ty, tz, { axis: "x", seg: 24 });
  motor(g, blue, LUFF_HALF + 0.3, ty, tz, 0.095, 0.3, 1);
  bars(g, zinc, 0.75, 1.3, 0.98, C + 0.1, tz + 0.35, "z", 0.05, 0.14);
  for (const z of [tz + 0.8]) member(g, steel, rect(0.07, 0.06), v3(0.4, C + 0.06, z), v3(1.36, C + 0.06, z), Y);
  rail(g, zinc, [v3(0.62, C + 0.1, tz - 0.3), v3(1.35, C + 0.1, tz - 0.3), v3(1.35, C + 0.1, tz + 1.0), v3(0.62, C + 0.1, tz + 1.0)], { h: 1.08, r: 0.016, posts: 0.8, toe: zinc });
  // Foot sheave of the trolley's rope.
  const p = v3(TROLLEY.side, C + TROLLEY.foot[1], TROLLEY.foot[0]);
  for (const s of sides) flat(g, steel, [[-0.3, 0.06], [-0.3, -0.01], [0.02, -0.04], [0.13, -0.03], [0.13, 0.05]], 0.012, p.clone().add(v3(s * 0.03, 0, 0)), Z, Y);
  bolt(g, pinSteel, p, X, 0.1, 0.014, 8);
}
let hoodMat: THREE.Material | undefined;
const steelMesh = () => (hoodMat ??= Object.assign(yellow().clone(), { side: THREE.DoubleSide, userData: {}, onBeforeCompile: yellow().onBeforeCompile, customProgramCacheKey: yellow().customProgramCacheKey }));

/* ---------- Trolley ---------- */

/** Where the running rollers stand, (x, z) from the trolley's middle, and the side rollers' centres. */
export const ROLLERS = sides.flatMap((x) => [-0.69, -0.55, 0.55, 0.69].map((z) => [x * 0.5025, z] as const));

/** Where the posts and end beams stand: far enough out that a leaning fall of rope does not touch them. */
const END = 0.62;

/** The trolley's frame: four posts that hang from rollers on the lower chords, cross beams, and the cheeks of its sheaves. */
export function trolleyFrame(fine: boolean): THREE.Group {
  const g = new THREE.Group();
  const steel = yellow();
  const drop = REEVE.trolleyDrop;
  // Heights here are from the sheaves' axles, so the chords' middle is at +drop.
  const top = drop + 0.17;
  const low = -0.36;
  const px = 0.64;
  for (const s of sides) {
    for (const t of sides) {
      const z = t * END;
      member(g, steel, rect(0.08, 0.13), v3(s * px, low, z), v3(s * px, top, z), Z, true);
      if (fine) {
        slab(g, steel, 0.15, 0.014, 0.2, s * px, top + 0.007, z);
        slab(g, steel, 0.13, 0.014, 0.18, s * px, low - 0.007, z);
        // Bogie plate for two rollers, a guide roller against the chord's side, and a catch under it.
        flat(g, steel, [[-0.13, -0.05], [0.13, -0.05], [0.13, 0.03], [0.04, 0.06], [-0.04, 0.06], [-0.13, 0.03]], 0.02, v3(s * 0.565, drop + 0.115, z), Z, Y);
        for (const o of [-0.07, 0.07]) bolt(g, pinSteel, v3(s * 0.55, drop + 0.115, z + o), X, 0.1, 0.011, 8);
        cyl(g, pinSteel, 0.032, 0.05, s * (0.525 + 0.034), drop, z, { seg: 14 });
        slab(g, steel, 0.06, 0.012, 0.09, s * 0.58, drop + 0.031, z);
        slab(g, steel, 0.06, 0.012, 0.09, s * 0.58, drop - 0.031, z);
        slab(g, steel, 0.11, 0.02, 0.1, s * 0.56, drop - 0.085, z);
        member(g, steel, rect(0.05, 0.05), v3(s * px, 0.22, z), v3(s * 0.32, low + 0.12, z), Y);
      }
    }
    member(g, steel, rect(0.07, 0.09), v3(s * px, 0.02, -END), v3(s * px, 0.02, END), Y);
    // Cheeks between the cross beams, outside the sheaves.
    flat(g, steel, [[-END, -0.08], [-0.5, -0.13], [0.5, -0.13], [END, -0.08], [END, 0.06], [-END, 0.06]], 0.014, v3(s * 0.085, 0, 0), Z, Y);
    if (fine) {
      for (const t of sides) {
        cyl(g, mats.black(), 0.04, 0.06, s * px, 0.02, t * (END + 0.095), { axis: "z", seg: 12 });
        bolt(g, pinSteel, v3(s * 0.085, 0, t * REEVE.trolleyHalf), X, 0.05, 0.022, 10);
      }
      slab(g, steel, 0.11, 0.09, 0.02, s * TROLLEY.side, drop - 0.115, s > 0 ? TROLLEY.lug - 0.13 : -0.52);
    }
  }
  for (const t of sides) member(g, steel, rect(0.08, 0.12), v3(-px, low + 0.09, t * END), v3(px, low + 0.09, t * END), Y);
  for (const t of sides) {
    flat(g, steel, [[-0.1, low + 0.12], [0.1, low + 0.12], [0.1, 0.05], [-0.1, 0.05]], 0.016, v3(0, 0, t * END), X, Y);
    // The trolley rope is made fast here on both ends, one through a tensioning screw.
    member(g, steel, rect(0.05, 0.05), v3(TROLLEY.side, drop - 0.11, t * (END - 0.08)), v3(TROLLEY.side, drop - 0.11, t * TROLLEY.lug), Y);
    member(g, steel, rect(0.06, 0.06), v3(TROLLEY.side, drop - 0.11, t * END), v3(px, 0.1, t * END), Y);
    if (fine) cyl(g, pinSteel, 0.014, 0.12, TROLLEY.side, drop - 0.12, t * (TROLLEY.lug - 0.02), { axis: "z", seg: 10 });
  }
  if (!fine) return g;
  slab(g, steel, 0.2, 0.06, 0.26, 0, -0.24, 0);
  slab(g, mats.black(), 0.12, 0.05, 0.16, 0, -0.29, 0);

  /* Basket beside the trolley, for whoever greases the sheaves. */
  const zinc = mats.galv();
  const [x0, x1, y0, z0, z1] = [0.72, 1.36, -0.72, -0.42, 0.48];
  bars(g, zinc, x1 - x0, z1 - z0, (x0 + x1) / 2, y0, (z0 + z1) / 2, "z", 0.045, 0.12);
  for (const [x, z] of [[x0, z0], [x1, z0], [x1, z1], [x0, z1]] as const) {
    member(g, zinc, rect(0.035, 0.035), v3(x, y0 - 0.03, z), v3(x, y0 + 1.1, z), X);
  }
  for (const h of [0.55, 1.1]) {
    bar(g, zinc, v3(x0, y0 + h, z0), v3(x1, y0 + h, z0), 0.015, 6);
    bar(g, zinc, v3(x1, y0 + h, z0), v3(x1, y0 + h, z1), 0.015, 6);
    bar(g, zinc, v3(x1, y0 + h, z1), v3(x0, y0 + h, z1), 0.015, 6);
  }
  member(g, zinc, rect(0.006, 0.12), v3(x1, y0 + 0.05, z0), v3(x1, y0 + 0.05, z1), Y);
  for (const z of [z0, z1]) member(g, zinc, rect(0.006, 0.12), v3(x0, y0 + 0.05, z), v3(x1, y0 + 0.05, z), Y);
  for (const z of [z0 + 0.02, z1 - 0.02]) {
    member(g, steel, rect(0.04, 0.05), v3(px, 0.0, z), v3(x0, 0.0, z), Y);
    member(g, steel, rect(0.04, 0.05), v3(px, -0.3, Math.sign(z) * END), v3(x0, -0.3, z), Y);
  }
  return g;
}

/* ---------- Hook block ---------- */

/** The block's cheeks and guards. Its origin is midway between the two axles. */
export function blockBody(fine: boolean): THREE.Group {
  const g = new THREE.Group();
  const steel = yellow();
  const black = mats.black();
  const plan: XY[] = [[-0.39, 0.1], [-0.36, 0.17], [-0.12, 0.17], [-0.12, 0.27], [-0.09, 0.3], [0.09, 0.3], [0.12, 0.27], [0.12, 0.17], [0.36, 0.17], [0.39, 0.1], [0.39, -0.11], [0.2, -0.24], [-0.2, -0.24], [-0.39, -0.11]];
  // The windows near the lower corners let a rigger see the rope in its groove.
  const slot = (s: number): XY[] => [[s * 0.21, -0.185], [s * 0.32, -0.115], [s * 0.35, -0.07], [s * 0.32, -0.05], [s * 0.21, -0.12]];
  for (const s of sides) {
    flat(g, steel, plan, 0.012, v3(s * 0.045, 0, 0), Z, Y, fine ? [slot(1), slot(-1)] : []);
    flat(g, steel, [[-0.2, -0.05], [0.2, -0.05], [0.2, -0.2], [0.075, -0.4], [-0.075, -0.4], [-0.2, -0.2]], 0.018, v3(s * 0.062, 0, 0), Z, Y);
    for (const t of sides) {
      if (fine) for (const k of [0, 1, 2]) {
        // Black and yellow warning bands across each cheek.
        const o = t * 0.3 + k * 0.05 - 0.05;
        flat(g, black, [[o - 0.02, 0.05], [o + 0.004, 0.05], [o + 0.034, 0.16], [o + 0.01, 0.16]], 0.002, v3(s * 0.0522, 0, 0), Z, Y);
      }
      if (fine) bolt(g, pinSteel, v3(s * 0.055, 0, t * REEVE.blockHalf), X, 0.07, 0.022, 10);
    }
  }
  bolt(g, pinSteel, v3(0, -0.11, 0), X, 0.19, 0.03, 12);
  bolt(g, pinSteel, v3(0, -0.35, 0), X, 0.18, 0.027, 12);
  if (fine) {
    slab(g, steel, 0.2, 0.014, 0.18, 0, 0.3, 0);
    for (const t of sides) {
      cyl(g, pinSteel, 0.008, 0.1, 0, 0.112, t * 0.379, { axis: "x", seg: 8 });
      cyl(g, pinSteel, 0.011, 0.1, 0, -0.2, t * 0.22, { axis: "x", seg: 8 });
      slab(g, slate(), 0.026, 0.16, 0.1, t * 0.085, -0.02, 0);
    }
  }
  return g;
}

/** The swivel and the hook, from the crosshead at the origin down. Its saddle is `REEVE`'s hook drop below the axles. */
export function hookBody(fine: boolean): THREE.Group {
  const g = new THREE.Group();
  const forged = mats.dark();
  const red = paint("#b3261b", { rough: 0.5, coat: 0.4 });
  box(g, forged, 0.09, 0.1, 0.12, 0, -0.03, 0, { r: fine ? 0.012 : 0 });
  cyl(g, forged, 0.042, 0.05, 0, -0.105, 0, { seg: fine ? 24 : 6 });
  cyl(g, pinSteel, 0.05, 0.035, 0, -0.14, 0, { seg: fine ? 24 : 6 });
  cyl(g, forged, 0.026, 0.12, 0, -0.2, 0, { seg: fine ? 16 : 5 });
  // The hook's centre line, thickest at the back where it bends hardest.
  const saddle = -(CRANE.hookDrop - 0.35);
  const R = 0.052;
  const cy = saddle + R;
  const line: [y: number, z: number, r: number][] = [
    [-0.25, 0, 0.026], [-0.34, 0.004, 0.028], [cy + 0.075, 0.018, 0.031],
  ];
  const path: V3[] = line.map(([y, z]) => v3(0, y, z));
  const radius = line.map((p) => p[2]);
  for (let i = 0; i <= 12; i++) {
    const a = Math.PI * 0.5 - 0.35 + (i / 12) * (Math.PI * 1.32);
    const thick = [0.034, 0.04, 0.043, 0.042, 0.037, 0.03, 0.021][Math.min(6, Math.floor(i / 2))]!;
    path.push(v3(0, cy + Math.cos(a) * (R + thick) * 1.0, Math.sin(a) * (R + thick)));
    radius.push(thick);
  }
  path.push(v3(0, cy + 0.036, -0.108));
  radius.push(0.012);
  sweep(g, red, path, radius, fine ? 14 : 5, fine ? 3 : 1);
  if (fine) cyl(g, forged, 0.036, 0.03, 0, -0.262, 0, { seg: 18 });
  return g;
}
/** The spring latch across the hook's mouth, hinged at the origin and closed as drawn. */
export function latch(): THREE.Group {
  const g = new THREE.Group();
  const zinc = mats.galv();
  for (const s of sides) flat(g, zinc, [[0.014, 0.012], [0.014, -0.014], [-0.125, -0.078], [-0.135, -0.058]], 0.004, v3(s * 0.024, 0, 0), Z, Y);
  flat(g, zinc, [[-0.03, -0.026], [-0.03, 0.026], [0.12, 0.026], [0.12, -0.026]].map(([a, b]): XY => [b!, a!]), 0.004, v3(0, -0.02, -0.03), X, v3(0, -0.46, -0.888).normalize());
  cyl(g, pinSteel, 0.007, 0.075, 0, 0, 0, { axis: "x", seg: 10 });
  return g;
}
export const LATCH_AT = v3(0, -(CRANE.hookDrop - 0.35) + 0.052 + 0.088, 0.0);

/** A round bar of changing thickness along a smoothed line, closed at its ends. */
export function sweep(parent: THREE.Object3D, mat: THREE.Material, pts: V3[], r: number[], seg: number, steps: number): THREE.Mesh {
  const curve = new THREE.CatmullRomCurve3(pts, false, "centripetal");
  const n = (pts.length - 1) * steps;
  const [pos, index]: [number[], number[]] = [[], []];
  const [p, t, a, b, last] = [v3(), v3(), v3(), v3(), v3(1, 0, 0)];
  for (let i = 0; i <= n; i++) {
    const f = i / n;
    curve.getPoint(f, p);
    curve.getTangent(f, t);
    a.copy(last).addScaledVector(t, -last.dot(t)).normalize();
    last.copy(a);
    b.crossVectors(t, a);
    const q = f * (pts.length - 1);
    const k = Math.min(pts.length - 2, Math.floor(q));
    const w = r[k]! + (r[k + 1]! - r[k]!) * (q - k);
    for (let s = 0; s < seg; s++) {
      const u = (s / seg) * TAU;
      const [c, d] = [Math.cos(u) * w * 0.86, Math.sin(u) * w];
      pos.push(p.x + a.x * c + b.x * d, p.y + a.y * c + b.y * d, p.z + a.z * c + b.z * d);
      if (i < n) {
        const [e, h] = [i * seg + s, i * seg + ((s + 1) % seg)];
        index.push(e, h, e + seg, h, h + seg, e + seg);
      }
    }
  }
  for (const [ring, tip, turned] of [[0, pts[0]!, true], [n, pts.at(-1)!, false]] as const) {
    const c = pos.length / 3;
    pos.push(tip.x, tip.y, tip.z);
    for (let s = 0; s < seg; s++) {
      const [e, h] = [ring * seg + s, ring * seg + ((s + 1) % seg)];
      index.push(...(turned ? [h, e, c] : [e, h, c]));
    }
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setIndex(index);
  g.computeVertexNormals();
  const m = new THREE.Mesh(g, mat);
  parent.add(m);
  return m;
}
