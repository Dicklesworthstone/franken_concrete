/**
 * Formwork of the top deck and what holds the floors below it: aluminium panels on main beams, steel props with drop
 * heads, reshores, the edge form, and the working platform with its guard rail outside it.
 *
 * Panel, beam and prop sizes follow the published PERI SKYDECK and PEP Ergo figures, without their marks. Metres.
 */
import * as THREE from "three";
import { cyl, paint, rng, v3 } from "./kit";
import { COLUMNS, FORM, FORMS, FRAME, inCore } from "./building-size";
import { TAU, member, sides, slab, type XY } from "./crane-steel";
import { repeat, welding } from "./crane-weld";

const [L, W] = [FRAME.length / 2, FRAME.width / 2];
export const at = (x: number, y: number, z: number, ry = 0) => new THREE.Matrix4().makeRotationY(ry).setPosition(x, y, z);
export const HIGH = { mudTop: -90, mudBottom: -91, mud: 0, dust: 0.4, under: 0.12 };
export const alu = () => paint("#b4b8b6", { rough: 0.42, coat: 0, metal: 0.72, dustAmount: 0.6 });
export const zinc = () => paint("#a3a8a8", { rough: 0.48, coat: 0, metal: 0.65, dustAmount: 0.5 });
export const ply = () => paint("#8a6a45", { rough: 0.62, coat: 0.12, dustAmount: 0.5 });
export const timber = () => paint("#b08d5c", { rough: 0.82, coat: 0, dustAmount: 0.5 });

/** A box with only the faces named, of e, w (x), t, b (y), n, s (z). */
export function faces(parent: THREE.Object3D, mat: THREE.Material, keep: string, w: number, h: number, d: number, x: number, y: number, z: number): THREE.Mesh {
  const g = new THREE.BoxGeometry(w, h, d);
  const index = Array.from(g.index!.array);
  g.setIndex([..."ewtbns"].flatMap((f, i) => (keep.includes(f) ? index.slice(i * 6, i * 6 + 6) : [])));
  g.clearGroups();
  const m = new THREE.Mesh(g, mat);
  m.position.set(x, y, z);
  parent.add(m);
  return m;
}

/**
 * An adjustable steel prop `h` tall under its head. The outer tube stands on a plate and ends in a thread, whose nut
 * carries the pin through the inner tube.
 */
function prop(h: number, head: "drop" | "plate", fine: boolean): THREE.Group {
  const g = new THREE.Group();
  const [steel, red] = [zinc(), paint("#b5301f", { rough: 0.55, coat: 0.2 })];
  const [R, r] = [FORMS.prop.tube / 2, FORMS.prop.inner / 2];
  const nut = h > 2.7 ? 1.86 : 1.62;
  const seg = fine ? 8 : 3;
  if (!fine) {
    cyl(g, steel, R * 1.1, h + (head === "drop" ? FORMS.head.high : 0), 0, (h + (head === "drop" ? FORMS.head.high : 0)) / 2, 0, { seg, open: true });
    return g;
  }
  slab(g, steel, 0.14, 0.008, 0.14, 0, 0.004, 0);
  cyl(g, steel, R, nut, 0, 0.008 + nut / 2, 0, { seg, open: true });
  cyl(g, steel, r, h - nut, 0, nut + (h - nut) / 2, 0, { seg, open: true });
  if (head === "plate") slab(g, steel, 0.14, 0.008, 0.14, 0, h - 0.004, 0);
  cyl(g, steel, R + 0.002, 0.2, 0, nut - 0.12, 0, { seg, open: true });
  cyl(g, red, 0.048, 0.034, 0, nut - 0.02, 0, { seg: 7 });
  if (head === "drop") for (const s of sides) slab(g, red, 0.05, 0.016, 0.022, s * 0.066, nut - 0.02, 0);
  slab(g, steel, 0.14, 0.012, 0.012, 0.01, nut + 0.006, 0);
  slab(g, steel, 0.01, 0.09, 0.01, 0.076, nut - 0.03, 0.0);
  if (head === "drop") {
    // Drop head: the plate at the top stays under the slab while the ring below lets go of the beams.
    slab(g, steel, 0.12, 0.008, 0.12, 0, h + 0.004, 0);
    cyl(g, steel, 0.026, FORMS.head.high, 0, h + FORMS.head.high / 2, 0, { seg: 8, open: true });
    slab(g, red, 0.11, 0.022, 0.05, 0.012, h + 0.085, 0);
    slab(g, steel, 0.17, 0.012, 0.17, 0, h + FORMS.head.high - 0.25, 0);
    for (const s of sides) {
      faces(g, steel, "ntsb", 0.17, 0.035, 0.01, 0, h + FORMS.head.high - 0.23, s * 0.08);
      faces(g, steel, "ewtb", 0.01, 0.035, 0.17, s * 0.08, h + FORMS.head.high - 0.23, 0);
    }
    slab(g, steel, 0.09, 0.012, 0.05, 0, h + FORMS.head.high - 0.006, 0);
  }
  return g;
}

/** One panel, seen from below: an edge frame, cross ribs and the ply. Its face is at y = 0. */
function panel(): THREE.Group {
  const g = new THREE.Group();
  const [metal, face] = [alu(), ply()];
  const { long, wide, deep } = FORMS.panel;
  const [a, b] = [long / 2 - 0.004, wide / 2 - 0.004];
  for (const s of sides) {
    faces(g, metal, "bns", 2 * a, deep, 0.022, 0, -deep / 2, s * (b - 0.011));
    faces(g, metal, "bew", 0.022, deep, 2 * b - 0.044, s * (a - 0.011), -deep / 2, 0);
    faces(g, metal, "bns", 0.05, 0.02, 0.1, s * 0.3, -deep, s * (b - 0.05));
  }
  for (const x of [-0.45, -0.15, 0.15, 0.45]) faces(g, metal, "bew", 0.028, 0.08, 2 * b - 0.044, x, -0.049, 0);
  faces(g, face, "b", 2 * a - 0.04, 0.009, 2 * b - 0.04, 0, -0.005, 0);
  return g;
}
/** A main beam along z: a hollow web with a ledge on each side for the panels, and its hooked ends. */
function mainBeam(long: number, fine: boolean): THREE.Group {
  const g = new THREE.Group();
  const { deep } = FORMS.beam;
  if (!fine) {
    faces(g, alu(), "bew", 0.06, deep, long, 0, -deep / 2, 0);
    return g;
  }
  const half: XY[] = [[0.024, 0], [0.024, -0.02], [0.012, -0.03], [0.012, -0.118], [0.042, -0.122], [0.042, -0.14], [0.022, -0.15], [0.018, -deep + 0.022], [0.04, -deep + 0.014], [0.04, -deep]];
  const outline = [...half, ...half.map(([x, y]): XY => [-x, y]).reverse()];
  member(g, alu(), outline, v3(0, 0, -long / 2), v3(0, 0, long / 2), v3(0, 1, 0), true);
  for (const s of sides) slab(g, zinc(), 0.05, 0.05, 0.05, 0, -deep + 0.05, s * (long / 2 + 0.012));
  return g;
}

/** Prop rows, and whether a prop stands at each crossing. */
const ROWS_Z = Array.from({ length: 8 }, (_, i) => -8.05 + 2.3 * i);
const ROWS_X = Array.from({ length: 17 }, (_, i) => Math.max(-L + 0.18, Math.min(L - 0.18, -L + 1.5 * i)));
const clear = (x: number, z: number, grow: number) => !inCore(x, z, grow) && !COLUMNS.some(([a, b]) => Math.abs(a - x) < 0.25 + grow && Math.abs(b - z) < 0.25 + grow);

export function* forms(parent: THREE.Object3D, fine: boolean) {
  const under = FRAME.decks[2];
  const h = FORM - under - FORMS.head.high;
  const props = ROWS_X.flatMap((x) => ROWS_Z.filter((z) => clear(x, z, 0.02)).map((z) => at(x, under, z, Math.round(x * 7 + z * 3) % 4 ? 0 : Math.PI / 2)));
  repeat(yield* welding(prop(h, "drop", fine), HIGH), props, parent);

  yield;
  // Beams between the heads, and short ones out to the edge at both ends.
  const beams: THREE.Matrix4[] = [];
  for (const x of ROWS_X) for (let i = 0; i + 1 < ROWS_Z.length; i++) if (!inCore(x, ROWS_Z[i]! + 1.15, 0.2)) beams.push(at(x, FORM - 0.001, ROWS_Z[i]! + 1.15));
  repeat(yield* welding(mainBeam(FORMS.beam.long - 0.08, fine), HIGH), beams, parent);

  if (fine) {
    const spots: THREE.Matrix4[] = [];
    const loose = new THREE.Group();
    const [board, stick] = [ply(), timber()];
    const { long, wide } = FORMS.panel;
    for (let i = 0; i < 16; i++) {
      yield;
      const x = -L + 0.75 + 1.5 * i;
      const cells = [...ROWS_Z.slice(0, -1).flatMap((z) => [0, 1, 2].map((k) => z + 0.4 + k * 0.75)), -8.05 - 0.4, 8.05 + 0.4];
      for (const z of cells) {
        const hit = COLUMNS.find(([a, b]) => Math.abs(a - x) < long / 2 + 0.25 && Math.abs(b - z) < wide / 2 + 0.25);
        const wall = inCore(x, z, 0) ? "in" : inCore(x - 0.74, z - 0.37) || inCore(x + 0.74, z - 0.37) ? "part" : "out";
        if (wall === "in") continue;
        if (!hit && wall === "out") {
          spots.push(at(x, FORM - 0.002, z));
          continue;
        }
        // Where a column or the core comes through, loose ply on battens fills what the panels cannot.
        const parts: [number, number, number, number][] = [];
        const [x0, x1, z0, z1] = [x - long / 2, x + long / 2, z - wide / 2, z + wide / 2];
        if (hit) {
          const [a, b] = hit;
          parts.push([x0, a - 0.25, z0, z1], [a + 0.25, x1, z0, z1], [Math.max(x0, a - 0.25), Math.min(x1, a + 0.25), z0, b - 0.25], [Math.max(x0, a - 0.25), Math.min(x1, a + 0.25), b + 0.25, z1]);
        } else parts.push([x0, Math.min(x1, x < 0 ? FRAME.core.x0 : x1), z0, z1], [Math.max(x0, x > 0 ? FRAME.core.x1 : x1), x1, z0, z1], [Math.max(x0, FRAME.core.x0), Math.min(x1, FRAME.core.x1), Math.max(z0, FRAME.core.z1), z1]);
        for (const [a, b, c, d] of parts) {
          if (b - a < 0.02 || d - c < 0.02) continue;
          faces(loose, board, "bewns", b - a, 0.018, d - c, (a + b) / 2, FORM - 0.011, (c + d) / 2);
          for (const s of sides) if (d - c > 0.2) faces(loose, stick, "bewns", b - a, 0.09, 0.045, (a + b) / 2, FORM - 0.066, (c + d) / 2 + s * ((d - c) / 2 - 0.05));
        }
      }
    }
    repeat(yield* welding(panel(), HIGH), spots, parent);
    // Ledger along the core, and timbers under the loose ends at both long edges.
    const { x0, x1, z1 } = FRAME.core;
    slab(loose, stick, x1 - x0, 0.2, 0.08, 0, FORM - 0.22, z1 + 0.045);
    for (let x = x0 + 0.4; x < x1; x += 1.1) cyl(loose, zinc(), 0.014, 0.06, x, FORM - 0.22, z1 + 0.1, { axis: "z", seg: 6 });
    parent.add(yield* welding(loose, HIGH));
  } else {
    // From afar the panels are one sheet with the beams under it.
    const sheet = new THREE.Group();
    faces(sheet, alu(), "b", 2 * L, 0.02, W - FRAME.core.z1, 0, FORM - 0.12, (W + FRAME.core.z1) / 2);
    for (const s of sides) faces(sheet, alu(), "b", L - FRAME.core.x1, 0.02, FRAME.core.z1 + W, s * ((L + FRAME.core.x1) / 2), FORM - 0.12, (FRAME.core.z1 - W) / 2);
    parent.add(yield* welding(sheet, HIGH));
  }

  yield;
  /* Reshores: the two floors below stay propped until the deck above has its strength. */
  const r = rng(12);
  const places: THREE.Matrix4[] = [];
  const back = FRAME.storey - FRAME.slab - 0.06;
  for (const floor of [0, 1])
    for (let x = -10.6; x < L; x += fine ? 2.12 : 4.24)
      for (let z = -7.9; z < W; z += 2.25) {
        const [a, b] = [x + (r() - 0.5) * 0.12, z + (r() - 0.5) * 0.12];
        if (clear(a, b, 0.2)) places.push(at(a, FRAME.decks[floor]!, b, r() * TAU));
      }
  const shore = prop(back, "plate", fine);
  slab(shore, timber(), 0.5, 0.055, 0.1, 0, back + 0.0275, 0);
  repeat(yield* welding(shore, HIGH), places, parent);
}

