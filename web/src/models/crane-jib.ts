/**
 * The tower crane's jib: eight pinned sections of triangular lattice on two square lower chords that the trolley runs
 * on, with the walkway and lifeline inside it and the nose where both ropes turn or end.
 *
 * Metres, in the frame that slews: y = 0 is the top of the mast and the jib points along +z.
 */
import * as THREE from "three";
import { bar, beacon, cyl, mats, node, tube, v3, type Lenses, type V3 } from "./kit";
import { CRANE, JIB, REEVE, TROLLEY } from "./crane-size";
import { pinSteel, yellow } from "./crane-mast";
import { angle, bars, bolt, flat, member, rect, sides, slab, type XY } from "./crane-steel";

const C = CRANE.chordY;
const HALF = (CRANE.jibWidth - CRANE.chordSize) / 2;
const S = CRANE.chordSize;
const Y = v3(0, 1, 0);
const Z = v3(0, 0, 1);

/** Height of the upper chord over the lower ones at `z`. */
export function depthAt(z: number): number {
  let at = CRANE.jibFoot as number;
  for (const s of JIB) {
    if (z <= at + s.length) return s.h0 + ((s.h1 - s.h0) * Math.max(0, z - at)) / s.length;
    at += s.length;
  }
  return JIB.at(-1)!.h1;
}
/** A fork and its pin where two sections of an upper chord meet: a pair of plates that swallow the next section's eye. */
function fork(g: THREE.Object3D, mat: THREE.Material, y: number, z: number) {
  const outline: XY[] = [[-0.42, -0.045], [-0.42, 0.045], [-0.2, 0.09], [0.16, 0.09], [0.2, 0.05], [0.2, -0.05], [0.16, -0.09], [-0.2, -0.09]];
  for (const s of sides) flat(g, mat, outline, 0.02, v3(s * 0.045, y, z), Z, Y);
  slab(g, mat, 0.062, 0.12, 0.34, 0, y, z + 0.12);
  bolt(g, pinSteel, v3(0, y, z + 0.06), v3(1, 0, 0), 0.19, 0.031, 12);
  bolt(g, pinSteel, v3(0, y, z - 0.12), v3(1, 0, 0), 0.13, 0.014, 6);
}

export function jib(fine: boolean, lens: Lenses): THREE.Group {
  const g = new THREE.Group();
  const steel = yellow();
  const zinc = mats.galv();
  const seg = fine ? 9 : 4;
  const tie = (a: V3, b: V3, r: number, n = seg) => (fine ? bar(g, steel, a, b, r, n) : member(g, steel, rect(r * 1.8, r * 1.8), a, b, Y, false));
  let z0 = CRANE.jibFoot as number;
  JIB.forEach((s, i) => {
    const z1 = z0 + s.length;
    const top = (z: number) => C + s.h0 + ((s.h1 - s.h0) * (z - z0)) / s.length;
    const thick = 0.1 - i * 0.004;
    for (const x of sides) {
      member(g, steel, rect(S, S), v3(x * HALF, C, z0 + 0.004), v3(x * HALF, C, z1 - 0.004), Y, fine);
      // Lugs under the chord, clear of the trolley's rollers, take the pin between two sections.
      if (fine) {
        for (const o of [-0.035, 0.035]) flat(g, steel, [[-0.2, 0], [-0.14, -0.09], [0.14, -0.09], [0.2, 0]], 0.018, v3(x * HALF + o, C - S / 2, z0), Z, Y);
        bolt(g, pinSteel, v3(x * HALF, C - S / 2 - 0.045, z0 + 0.06), v3(1, 0, 0), 0.13, 0.02, 10);
        bolt(g, pinSteel, v3(x * HALF, C - S / 2 - 0.045, z0 - 0.07), v3(1, 0, 0), 0.13, 0.02, 10);
      }
    }
    const gap = fine ? 0.1 : 0;
    member(g, steel, rect(thick, thick), v3(0, top(z0), z0 + gap), v3(0, top(z1), z1 - gap), Y, fine);
    if (fine) fork(g, steel, top(z0), z0);

    // Sides: posts and diagonals from the upper chord to the lower ones.
    const low = (x: number, z: number) => v3(x * (HALF - 0.03), C + S / 2 - 0.01, z);
    const high = (x: number, z: number) => v3(x * 0.035, top(z) - thick / 2 + 0.01, z);
    const w = s.length / s.panels;
    const [heavy, slim] = [0.034 - i * 0.0012, 0.027 - i * 0.0008];
    const gusset = (x: number, z: number, y: number, long: number) => {
      if (!fine) return;
      const u = Z;
      const lean = v3(-x * HALF, s.h0, 0).normalize();
      flat(g, steel, [[-long, 0], [long, 0], [long * 0.55, 0.13], [-long * 0.55, 0.13]], 0.01, v3(x * (HALF - 0.012), y, z), u, lean);
    };
    for (const x of sides) {
      if (s.pattern === "N") {
        for (let p = 0; p < s.panels; p++) {
          const a = z0 + p * w + (p ? 0 : 0.09);
          const peak = z0 + p * w + 0.06 * w + 0.04;
          tie(low(x, a), high(x, peak), heavy);
          tie(high(x, peak + 0.09), low(x, z0 + (p + 0.49) * w), slim);
          tie(high(x, peak + 0.16), low(x, z0 + (p + 1) * w - 0.1), heavy);
          gusset(x, z0 + (p + 0.49) * w, C + S / 2, 0.12);
          if (p) gusset(x, a - 0.02, C + S / 2, 0.2);
        }
      } else {
        for (let p = 0; p < s.panels; p++) {
          const [a, m, b] = [z0 + p * w, z0 + (p + 0.5) * w, z0 + (p + 1) * w];
          tie(low(x, a + (p ? 0.05 : 0.12)), high(x, m - 0.05), heavy);
          tie(high(x, m + 0.05), low(x, b - (p < s.panels - 1 ? 0.05 : 0.12)), heavy);
          tie(low(x, m), high(x, m), slim * 0.8);
          if (p) gusset(x, a, C + S / 2, 0.17);
          gusset(x, m, C + S / 2, 0.08);
        }
        tie(low(x, z0 + 0.06), high(x, z0 + 0.14), slim);
      }
      tie(low(x, z1 - 0.06), high(x, z1 - 0.14), slim);
    }
    // Between the lower chords: a cross member at each node and one diagonal in each bay.
    const bays = Math.round(s.length / (fine ? 1.25 : 2.5));
    for (let k = 0; k <= bays; k++) {
      const z = z0 + 0.07 + ((s.length - 0.14) * k) / bays;
      const c = HALF - S / 2;
      if (fine) member(g, steel, angle(0.05, 0.006), v3(-c, C, z), v3(c, C, z), Y);
      else tie(v3(-c, C, z), v3(c, C, z), 0.022);
      if (k === bays) break;
      const next = z + (s.length - 0.14) / bays;
      const flip = k % 2 ? 1 : -1;
      tie(v3(flip * c, C, z + 0.05), v3(-flip * c, C, next - 0.05), 0.019, 7);
    }
    if (fine) {
      // Lifting eyes on the upper chord.
      for (const f of [0.25, 0.72]) {
        const z = z0 + f * s.length;
        flat(g, steel, [[-0.05, 0], [0.05, 0], [0.03, 0.08], [-0.03, 0.08]], 0.014, v3(0, top(z) + thick / 2, z), Z, Y);
      }
    }
    z0 = z1;
  });

  /* Nose: two beams drawn together round the trolley rope's sheave and the hoist rope's end. */
  const end = CRANE.jibEnd;
  const h = JIB.at(-1)!.h1;
  for (const x of sides) {
    member(g, steel, rect(0.08, 0.09), v3(x * HALF, C, end), v3(x * 0.36, C, CRANE.jibNose), Y, fine);
    tie(v3(x * 0.04, C + h - 0.04, end - 0.02), v3(x * 0.34, C + 0.05, CRANE.jibNose - 0.1), 0.026);
    tie(low2(x), v3(x * 0.03, C + h - 0.04, end - 0.08), 0.026);
    if (fine) cyl(g, mats.black(), 0.045, 0.14, x * 0.62, C - 0.3, end + 0.1, { axis: "z", seg: 14 });
    member(g, steel, rect(0.06, 0.3), v3(x * 0.54, C - 0.14, end + 0.04), v3(x * 0.68, C - 0.3, end + 0.04), Y);
  }
  function low2(x: number) {
    return v3(x * (HALF - 0.03), C + S / 2 - 0.01, end - 0.05);
  }
  member(g, steel, rect(0.1, 0.09), v3(-0.38, C, CRANE.jibNose), v3(0.38, C, CRANE.jibNose), Y, fine);
  member(g, steel, rect(0.09, 0.08), v3(-0.43, C, end + 0.3), v3(0.43, C, end + 0.3), Y, fine);
  if (fine) fork(g, steel, C + h, end - 0.02);
  if (!fine) {
    // The walkway, as one strip on each side of the trolley winch.
    slab(g, zinc, 0.36, 0.02, 6.2, 0, C + 0.06, 5.7);
    slab(g, zinc, 0.36, 0.02, 40, 0, C + 0.06, 30.5);
    return g;
  }

  // The rope's end: a wedge socket on a swivel.
  const [bz, by] = [REEVE.becket[0], C + REEVE.becket[1]];
  for (const s of sides) flat(g, steel, [[-0.09, -0.1], [0.07, -0.1], [0.07, 0.16], [-0.05, 0.16]], 0.016, v3(-REEVE.trolleySide + s * 0.032, by + 0.02, bz + 0.12), Z, Y);
  bolt(g, pinSteel, v3(-REEVE.trolleySide, by, bz + 0.11), v3(1, 0, 0), 0.11, 0.016, 8);
  cyl(g, pinSteel, 0.03, 0.16, -REEVE.trolleySide, by, bz + 0.03, { axis: "z", seg: 14, r2: 0.021 });
  const tip = v3(TROLLEY.side, C + TROLLEY.tip[1], TROLLEY.tip[0]);
  for (const s of sides) flat(g, steel, [[-0.17, -0.05], [0.12, -0.05], [0.4, 0.02], [0.4, 0.07], [-0.17, 0.07]], 0.012, tip.clone().add(v3(s * 0.03, 0, 0)), Z, Y);
  // Obstruction lamp and the wind gauge's mate on the nose.
  beacon(g, mats.dark(), lens.red, 0, C + h + 0.05, end - 0.4, 0.9);

  /* Walkway between the lower chords, broken where the trolley winch stands, and the lifeline over it. */
  const walk = (from: number, to: number) => {
    const n = Math.max(1, Math.round((to - from) / 2.5));
    for (let i = 0; i < n; i++) {
      const [a, b] = [from + ((to - from) * i) / n, from + ((to - from) * (i + 1)) / n - 0.02];
      bars(g, zinc, 0.36, b - a, 0, C + 0.075, (a + b) / 2, "z", 0.045, 0.125);
    }
  };
  walk(2.6, 8.85);
  walk(10.5, 50.5);
  let z = CRANE.jibFoot as number;
  for (const s of JIB) {
    const [a, b] = [C + s.h0 - 0.12, C + s.h1 - 0.12];
    const line = Array.from({ length: 15 }, (_, i) => {
      const f = i / 14;
      return v3(0.0, a + (b - a) * f - 0.3 * 4 * f * (1 - f), z + 0.25 + (s.length - 0.5) * f);
    });
    tube(g, pinSteel, line, 0.006, { radial: 5, seg: 14 });
    for (const [q, y] of [[z + 0.25, a], [z + s.length - 0.25, b]] as const) bar(g, steel, v3(0, y, q), v3(0, y + 0.09, q), 0.012, 6);
    z += s.length;
  }
  // The supply cable to the trolley winch and lamps, clipped to the inside of a chord.
  tube(g, mats.hose(), [v3(-HALF + 0.075, C + 0.09, 1.2), v3(-HALF + 0.075, C + 0.09, 8.8), v3(-0.25, C + 0.12, 9.1)], 0.012, { radial: 6, seg: 20 });
  bar(g, mats.hose(), v3(-HALF + 0.07, C + 0.085, 9.2), v3(-HALF + 0.07, C + 0.085, end - 0.3), 0.009, 6);
  // Two floodlights that look down on the site.
  for (const q of [16.2, 31.5]) {
    const f = node(g, 0.5, C + 0.24, q, { ry: Math.PI / 2, rx: 0 });
    slab(f, mats.black(), 0.34, 0.26, 0.09, 0, 0, 0, 0, 0.9);
    slab(f, lens.white, 0.3, 0.22, 0.01, 0, -0.036, 0.029, 0, 0.9);
    bar(g, steel, v3(0.42, C + 0.06, q), v3(0.5, C + 0.24, q), 0.015, 6);
  }
  return g;
}

/** The upper chord's first pin and the lower chords' first pins, as the head and the winch see them. */
export const JIB_ROOT = { top: v3(0, C + JIB[0]!.h0, CRANE.jibFoot), low: v3(HALF, C, CRANE.jibFoot) };
