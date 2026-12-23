/**
 * Governing dimensions of the cast-in-place building, and where the concrete of its top deck has got to.
 *
 * Metres and kilograms; y = 0 is the ground and the origin is the middle of the plan. x runs along the 24 m side, and
 * the core stands against the edge at -z. No three.js in here, so a physics engine's tables can be written from it.
 */
import { Noise3, clamp01, smoothstep } from "./maths";

export const FRAME = {
  length: 24,
  width: 18,
  /** Flat plate and its soffit forms' depth. */
  slab: 0.22,
  column: 0.5,
  columnsX: [-11.25, -3.75, 3.75, 11.25],
  columnsZ: [-7.5, 0, 7.5],
  /** Tops of the slabs, the last of them being poured. */
  decks: [4.0, 7.2, 10.4, 13.6],
  storey: 3.2,
  ground: 0.1,
  /** Core walls: outer faces, thickness, and the height they have reached, one lift ahead of the deck. */
  core: { x0: -3.75, x1: 3.75, z0: -9, z1: -3.4, wall: 0.25, top: 16.8 },
  /** Bars stand this far out of the deck at the columns, and out of the core. */
  lap: 0.95,
} as const;

/** Panel formwork under the top deck: 1.50 by 0.75 m aluminium panels on 2.25 m main beams, on props with drop heads. */
export const FORMS = {
  panel: { long: 1.5, wide: 0.75, deep: 0.12, ply: 0.009, mass: 15.5 },
  beam: { long: 2.25, deep: 0.24, wide: 0.08, mass: 15.6 },
  /** Prop spacing along the beams and across them. */
  prop: { z: 2.3, x: 1.5, mass: 15.0, tube: 0.0602, inner: 0.0483 },
  head: { high: 0.39, drop: 0.06, mass: 6.1 },
  /** The platform outside the edge form. */
  walk: 1.2,
} as const;

/** The stair tower's plan, clear of the platform on the +x side. People come across from the end of it at `z0`. */
export const TOWER = { x0: FRAME.length / 2 + FORMS.walk + 0.16, x1: FRAME.length / 2 + FORMS.walk + 1.72, z0: 1.9, z1: 5.7, gate: 0.72 } as const;

/** Reinforcement of the top deck: bar diameter, spacing and cover to each face. */
export const STEEL = { bar: 0.012, pitch: 0.2, cover: 0.03, stock: 12, lap: 0.6, starter: 0.025, perColumn: 8 } as const;

export const DECK = FRAME.decks[3];
/** Upper face of the forms. */
export const FORM = DECK - FRAME.slab;
/** Upper face of the working platform outside the edge form. It is laid over the ends of beams that pass below the forms. */
export const WALK = FORM - 0.205;

export const inCore = (x: number, z: number, grow = 0) => x > FRAME.core.x0 - grow && x < FRAME.core.x1 + grow && z < FRAME.core.z1 + grow;
/** Columns that stand clear of the core. */
export const COLUMNS = FRAME.columnsX.flatMap((x) => FRAME.columnsZ.map((z): [number, number] => [x, z])).filter(([x, z]) => !inCore(x, z, 0.3));

/* ---------- The pour ---------- */

/**
 * The deck is placed in strips three metres wide that run the way of z, turn about, from -x towards +x. `run` is how far
 * along the strips the end of the hose has got, in strips; it is found from the share of the volume that is in place.
 */
export const POUR = {
  strips: 8,
  /** Length of the sloped edge from the forms up to full depth, at a slump of 125 mm. */
  slope: 0.95,
  /** Length along a strip over which its front comes up to the full three metres. */
  blend: 2.6,
  /** How far behind the edge the concrete is struck off, and floated. */
  struck: 2.6,
  floated: 6.2,
  density: 2400,
  volume: (24 * 18 - 7.5 * 5.6) * 0.22,
} as const;
const [L, W] = [FRAME.length / 2, FRAME.width / 2];
const START = -L - POUR.slope * 0.5;
const STRIP = (2 * L + POUR.slope) / POUR.strips;
const lump = new Noise3(17);

/** Where the middle of the sloped edge lies at `z`, for a place in the strips. */
export function frontAt(run: number, z: number): number {
  const k = Math.min(POUR.strips - 1, Math.floor(run));
  const f = clamp01(run - k);
  const along = k % 2 ? W - z : z + W;
  const reach = f * (2 * W + 2 * POUR.blend) - POUR.blend;
  const share = 1 - smoothstep(reach - POUR.blend * 0.5, reach + POUR.blend * 0.5, along);
  const rough = Math.sin(Math.PI * clamp01(run / POUR.strips)) ** 0.25 * 0.16 * lump.fbm(run * 0.35, 3.1, z * 0.75, 3);
  return START + STRIP * (k + share) + rough;
}
/** Depth of concrete over the forms, `d` metres behind the middle of the sloped edge. */
export const depthAt = (d: number) => FRAME.slab * smoothstep(-0.5, 0.5, d / POUR.slope) ** 0.8;

let table: number[] | undefined;
const STEPS = 160;
/** Volume in place for each step of the run, as a share of the whole. */
function shares(): number[] {
  if (table) return table;
  const [nx, nz] = [72, 30];
  const sums = Array.from({ length: STEPS + 1 }, (_, i) => {
    let v = 0;
    for (let b = 0; b < nz; b++) {
      const z = -W + ((b + 0.5) * 2 * W) / nz;
      const front = frontAt((i / STEPS) * POUR.strips, z);
      for (let a = 0; a < nx; a++) {
        const x = -L + ((a + 0.5) * 2 * L) / nx;
        if (!inCore(x, z)) v += depthAt(front - x);
      }
    }
    return v;
  });
  const [first, last] = [sums[0]!, sums[STEPS]!];
  return (table = sums.map((v) => (v - first) / (last - first)));
}
/** The place in the strips at which the share `poured` of the deck's volume is in. */
export function runAt(poured: number): number {
  const t = shares();
  const p = clamp01(poured);
  let i = 1;
  while (i < STEPS && t[i]! < p) i++;
  const [a, b] = [t[i - 1]!, t[i]!];
  return ((i - 1 + (b > a ? clamp01((p - a) / (b - a)) : 1)) / STEPS) * POUR.strips;
}

export type Spot = [x: number, y: number, z: number];
/** Where the hose's end hangs for a share of the pour, and the way the strip runs: 1 towards +z, -1 towards -z. */
export function hoseAt(poured: number): { at: Spot; along: 1 | -1 } {
  const run = Math.min(POUR.strips - 1e-6, runAt(poured));
  const k = Math.floor(run);
  const along = k % 2 ? -1 : 1;
  const reach = (run - k) * (2 * W + 2 * POUR.blend) - POUR.blend;
  let z = along * (Math.min(2 * W - 0.6, Math.max(0.6, reach)) - W);
  let x = Math.min(L - 0.5, Math.max(-L + 0.5, START + STRIP * (k + 0.55)));
  // The hose keeps clear of the platform that hangs round the core's top: in front of it the strips are shorter, and beside it they give way.
  const { x1, z1 } = FRAME.core;
  if (Math.abs(x) < x1) z = Math.max(z1 + 1.5, z);
  else if (Math.abs(x) < x1 + 2.15) {
    x = Math.sign(x) * (Math.abs(x) + (x1 + 2.15 - Math.abs(x)) * smoothstep(z1 + 3.4, z1 + 0.6, z));
    z = Math.max(-W + 2.2, z);
  }
  return { at: [x, DECK + 0.35, z], along };
}

export type Job = "hose" | "rake" | "vibrate" | "strike" | "float" | "watch" | "tie" | "signal";
export interface Stand {
  at: Spot;
  /** Which way to face, radians from +z towards +x. */
  face: number;
  job: Job;
}
/** Places on and round the deck where people can stand for a share of the pour, clear of columns, core and concrete depth. */
export function standsAt(poured: number): Stand[] {
  const { at, along } = hoseAt(poured);
  const run = runAt(poured);
  const [hx, , hz] = at;
  const top = DECK;
  const list: Stand[] = [];
  const keep = (x: number, z: number, y: number, tx: number, tz: number, job: Job) => {
    if (Math.abs(x) > L - 0.25 || Math.abs(z) > W - 0.25 || inCore(x, z, 0.35)) return;
    if (COLUMNS.some(([cx, cz]) => Math.hypot(cx - x, cz - z) < 0.6)) return;
    list.push({ at: [x, y, z], face: Math.atan2(tx - x, tz - z), job });
  };
  // Boots stand on the top bars ahead of the pour, and sink to the bars within it.
  const bars = top - STEEL.cover;
  keep(hx + 0.39, hz + along * 0.09, bars, hx, hz, "hose");
  keep(hx + 0.75, hz + along * 1.7, bars, hx - 0.1, hz + along * 0.5, "rake");
  keep(hx + 0.95, hz - along * 1.5, bars, hx, hz - along * 1.5, "vibrate");
  // Two people draw the straightedge towards them, over concrete they still stand in.
  // They go round the bars that stand out over the columns.
  const wants = hz - along * 4.2;
  const sz = (wants < 0 ? -1 : 1) * Math.max(2.2, Math.min(5.3, Math.abs(wants)));
  const sx = frontAt(run, sz) - POUR.struck;
  if (sx > -L + 0.6) for (const s of [1, -1]) keep(sx + 0.34, sz + s * 1.2, top - 0.1, sx, sz + s * 1.2, "strike");
  // The bull float is worked from the platform outside the edge form.
  const fx = frontAt(run, W - 3) - POUR.floated;
  if (fx > -L + 0.8) list.push({ at: [Math.min(fx, L - 1), WALK, W + 0.55], face: Math.PI, job: "float" });
  const ahead = Math.min(L - 1, hx + 5.2);
  if (ahead > hx + 2.5) {
    keep(ahead, 4.4, bars, ahead - 1, 3.9, "tie");
    keep(ahead + 0.4, -1.6, bars, hx, hz, "signal");
  }
  list.push({ at: [Math.min(L - 1, hx + 2.2), WALK, W + 0.7], face: Math.PI + 0.35, job: "watch" });
  return list;
}
