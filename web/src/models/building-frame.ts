/**
 * The finished part of the building: slabs, columns and core walls with their doors and stairs, all cast in place and
 * drawn as one mesh. Metres; see building-size.ts for the layout.
 */
import * as THREE from "three";
import { Cast, pours } from "./building-cast";
import { COLUMNS, FORM, FRAME } from "./building-size";

const { length, width, core, decks, slab, ground } = FRAME;
const [L, W] = [length / 2, width / 2];
/** The plan without the core, as rectangles, with the sides that lie on an outer edge or a wall. */
export const PLATE: [x0: number, z0: number, x1: number, z1: number, skip: string][] = [
  [-L, -W, core.x0, W, "e"],
  [core.x1, -W, L, W, "w"],
  [core.x0, core.z1, core.x1, W, "ews"],
];
/** Door openings in the core's wall that faces the floor, as [from, to, height]. */
export const DOORS: [number, number, number][] = [[-3.05, -1.95, 2.2], [-1.4, -0.3, 2.2], [1.25, 2.3, 2.15]];
/** The wall between the lift shafts and the stair. */
const SPLIT = 0.1;

export function frame(parent: THREE.Object3D, fine: boolean): THREE.Mesh {
  const c = new Cast();
  const pour = pours(7);
  const t = core.wall;

  // Ground slab, on its bed.
  c.tone("#a19d94").mud(0.5);
  c.block(-L - 0.3, -0.3, -W - 0.3, L + 0.3, ground, W + 0.3, "edge", "top");
  c.mud(0);

  decks.slice(0, -1).forEach((y, i) => {
    PLATE.forEach(([x0, z0, x1, z1, skip], k) => {
      // Each floor went in as two pours, with a construction joint between them.
      c.tone(...pour(i * 2 + (k === 0 ? 0 : 1)));
      c.block(x0, y - slab, z0, x1, y, z1, "edge", "top", "soffit", skip);
    });
  });
  for (const [k, [x, z]] of COLUMNS.entries())
    decks.forEach((y, i) => {
      const from = i ? decks[i - 1]! : ground;
      c.tone(...pour(11 + i * 5 + (k % 5)));
      if (i === 0) c.mud(1.1);
      if (fine) c.column(x, z, FRAME.column / 2, from, i === decks.length - 1 ? FORM : y - slab, 0.02);
      else c.block(x - 0.25, from, z - 0.25, x + 0.25, y - slab, z + 0.25, "column");
      c.mud(0);
    });

  /* Core. One lift is as high as a storey, and the last of them stands clear above the deck. */
  const lifts = [ground, ...decks, core.top];
  for (let i = 0; i + 1 < lifts.length; i++) {
    const [y0, y1] = [lifts[i]!, lifts[i + 1]!];
    c.tone(...pour(30 + i)).mud(i ? 0 : 0.9);
    const { x0, x1, z0, z1 } = core;
    const last = i + 2 === lifts.length;
    const lid = last ? "top" : null;
    // Outer faces and inner faces are cast against the same panels.
    c.block(x0, y0, z0, x1, y1, z0 + t, "wall", lid);
    c.block(x0, y0, z0 + t, x0 + t, y1, z1, "wall", lid);
    c.block(x1 - t, y0, z0 + t, x1, y1, z1, "wall", lid);
    c.block(SPLIT, y0, z0 + t, SPLIT + t, y1, z1 - t, "wall", lid);
    // The front wall is pierced for doors at every floor.
    let x = x0 + t;
    const open = last ? [] : DOORS;
    for (const [a, b, h] of open) {
      c.block(x, y0, z1 - t, a, y1, z1, "wall");
      c.block(a, y0 + h, z1 - t, b, y1, z1, "wall", null, "plain");
      x = b;
    }
    c.block(x, y0, z1 - t, x1 - t, y1, z1, "wall", lid);
    if (last) c.mud(0).block(x0 + t, y0 - slab, z1 - 1.4, x1 - t, y0 - slab + 0.02, z1 - t, null, "top", "soffit");
  }
  c.mud(0);
  // Landings behind the doors, and two flights of stairs a storey.
  const [sx, sw] = [SPLIT + t, core.x1 - t - SPLIT - t];
  const back = core.z0 + t;
  for (let i = 0; i + 1 < lifts.length - 1; i++) {
    const [y0, y1] = [lifts[i]!, lifts[i + 1]!];
    c.tone("#a8a49b", 0.95);
    const n = Math.round((y1 - y0) / 0.178 / 2);
    const [rise, going] = [(y1 - y0) / (2 * n), 0.27];
    const near = core.z1 - t - 1.25;
    const far = near - (n - 1) * going;
    if (i) c.block(sx, y0 - 0.18, near, sx + sw, y0, core.z1 - t, "plain", "top", "plain");
    c.block(sx, y0 + n * rise - 0.18, back, sx + sw, y0 + n * rise, far, "plain", "top", "plain");
    if (!fine) continue;
    for (const second of [false, true])
      for (let k = 1; k < n; k++) {
        const y = y0 + (second ? n + k : k) * rise;
        const z = second ? far + (k - 1) * going : near - (k - 1) * going;
        const [a, b] = second ? [sx + sw - 1.25, sx + sw] : [sx, sx + 1.25];
        c.block(a, y - rise - 0.12, second ? z : z - going, b, y, second ? z + going : z, "plain", "top", "plain");
      }
  }
  return c.mesh(parent);
}

/** The faces of the forms that the top deck is cast on, for the same material: ply in metal frames. */
export function formFace(c: Cast, fine: boolean) {
  // From afar the few bars drawn cannot darken the deck as the whole mat does.
  c.tone(fine ? "#7d6a4e" : "#5f4736");
  for (const [x0, z0, x1, z1] of PLATE) c.block(x0, FORM - 0.01, z0, x1, FORM, z1, null, "ply");
}
