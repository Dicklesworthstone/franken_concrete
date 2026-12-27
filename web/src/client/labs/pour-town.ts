/**
 * The town behind the block of the jobsite, seen from 60 m to half a mile: rows of brick and stone houses back to back in
 * their lots with yards between, shops along the streets, and downtown in the northwest. Walls carry a printed face six
 * bays wide and six storeys high, in which no two windows are alike; parapets, cornices, setbacks and all that stands on
 * the roofs are built. Metres. No real place is shown.
 */
import * as THREE from "three";
import { rng } from "../../models/kit";
import { lerp } from "../../models/maths";
import { Faces, picture } from "./pour-walls";
import type { Cover, Roofs } from "./roofing";

type P = readonly [x: number, y: number, z: number];
export interface TownLot {
  x0: number;
  x1: number;
  z0: number;
  z1: number;
}

/* ---------- Printed faces ---------- */

/** Bays across and storeys up in a printed face, and dots for each. */
const [BAYS, DOTS] = [6, 96];
type Draw = (g: CanvasRenderingContext2D, x: number, y: number, r: () => number) => void;
const face = (seed: number, one: Draw) =>
  picture(BAYS * DOTS, BAYS * DOTS, (g) => {
    const r = rng(seed);
    for (let j = 0; j < BAYS; j++) for (let i = 0; i < BAYS; i++) one(g, i * DOTS, j * DOTS, r);
  });
/** A pane: sky at its top, dark below, and often a blind or a curtain behind it. */
function pane(g: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, r: () => number) {
  const deep = r();
  const glass = g.createLinearGradient(0, y, 0, y + h);
  glass.addColorStop(0, deep < 0.3 ? "#5f7484" : "#3b4b57");
  glass.addColorStop(1, deep < 0.3 ? "#33424d" : "#1c262d");
  g.fillStyle = glass;
  g.fillRect(x, y, w, h);
  const k = r();
  if (k < 0.42) {
    g.fillStyle = ["#cfc6b2", "#b9b3a4", "#ddd8cb", "#a59a84"][Math.floor(r() * 4)]!;
    g.fillRect(x, y, w, h * (0.15 + r() * 0.75));
  } else if (k < 0.56) {
    g.fillStyle = ["#a99b86", "#8f9a9c", "#b7a7a0"][Math.floor(r() * 3)]!;
    g.fillRect(x, y, w * 0.24, h), g.fillRect(x + w * 0.76, y, w * 0.24, h);
  }
}
const wallOf = (g: CanvasRenderingContext2D, x: number, y: number, r: () => number) => {
  const v = Math.round(228 + r() * 14);
  g.fillStyle = `rgb(${v},${v - 3},${v - 8})`;
  g.fillRect(x, y, DOTS, DOTS);
};
const FACES: { name: string; bay: number; draw: Draw; seed: number }[] = [
  // Sash windows, one to a bay, with sill and lintel; here and there an air conditioner.
  {
    name: "sashes", bay: 2.8, seed: 3,
    draw(g, x, y, r) {
      wallOf(g, x, y, r);
      g.fillStyle = "#d8d2c4";
      g.fillRect(x + 25, y + 15, 46, 8), g.fillRect(x + 23, y + 74, 50, 6);
      g.fillStyle = "#8d867a";
      g.fillRect(x + 23, y + 80, 50, 2);
      pane(g, x + 29, y + 23, 38, 51, r);
      g.fillStyle = "#e4dfd3";
      g.fillRect(x + 29, y + 47, 38, 3), g.fillRect(x + 29, y + 23, 2, 51), g.fillRect(x + 65, y + 23, 2, 51);
      if (r() < 0.12) (g.fillStyle = "#c9cac7"), g.fillRect(x + 37, y + 61, 22, 13), (g.fillStyle = "#6c6f70"), g.fillRect(x + 39, y + 64, 18, 8);
    },
  },
  // Pairs under a shared band of stone.
  {
    name: "pairs", bay: 3.4, seed: 5,
    draw(g, x, y, r) {
      wallOf(g, x, y, r);
      g.fillStyle = "#cdc6b6";
      g.fillRect(x, y + 82, DOTS, 5), g.fillRect(x + 11, y + 17, 74, 6);
      for (const s of [14, 51]) {
        pane(g, x + s, y + 23, 31, 54, r);
        g.fillStyle = "#4b4f4e";
        g.fillRect(x + s, y + 48, 31, 3), g.fillRect(x + s + 14, y + 23, 2, 54);
      }
    },
  },
  // Steel sashes of a loft building, filling the bay between its piers.
  {
    name: "lofts", bay: 4.6, seed: 7,
    draw(g, x, y, r) {
      wallOf(g, x, y, r);
      g.fillStyle = "#b9b2a4";
      g.fillRect(x + 9, y + 76, 78, 14);
      pane(g, x + 9, y + 14, 78, 62, () => 0.56 + r() * 0.44);
      g.fillStyle = "#5c645f";
      for (let i = 0; i <= 6; i++) g.fillRect(x + 8 + i * 13, y + 14, 2, 62);
      for (let i = 0; i <= 4; i++) g.fillRect(x + 9, y + 13 + i * 15.5, 78, 2);
      if (r() < 0.5) (g.fillStyle = "rgba(170,190,196,.55)"), g.fillRect(x + 10 + Math.floor(r() * 4) * 13, y + 15 + Math.floor(r() * 3) * 15.5, 24, 14);
    },
  },
  // Ribbons of windows between bands, as offices were built after the war.
  {
    name: "ribbons", bay: 3, seed: 9,
    draw(g, x, y, r) {
      wallOf(g, x, y, r);
      pane(g, x, y + 24, DOTS, 45, r);
      g.fillStyle = "#c7c9c6";
      for (const s of [0, 47]) g.fillRect(x + s, y + 24, 3, 45);
      g.fillStyle = "#8f8a80";
      g.fillRect(x, y + 69, DOTS, 3);
    },
  },
  // Curtain wall: vision glass over a dark spandrel, mullions every 5 ft.
  {
    name: "glass", bay: 3, seed: 11,
    draw(g, x, y, r) {
      const k = r();
      const v = (n: number) => Math.round(n * (0.86 + k * 0.3));
      g.fillStyle = `rgb(${v(98)},${v(120)},${v(136)})`;
      g.fillRect(x, y, DOTS, DOTS);
      if (r() < 0.3) (g.fillStyle = "rgba(214,212,200,.5)"), g.fillRect(x + (r() < 0.5 ? 0 : 48), y, 48, 12 + r() * 40);
      g.fillStyle = "#3a4751";
      g.fillRect(x, y + 70, DOTS, 26);
      g.fillStyle = "#a4adb1";
      g.fillRect(x, y + 69, DOTS, 2);
      for (const s of [0, 48]) g.fillRect(x + s, y, 3, DOTS);
    },
  },
  // Piers of pale stone from the street to the top, windows and dark panels between them.
  {
    name: "piers", bay: 3, seed: 13,
    draw(g, x, y, r) {
      wallOf(g, x, y, r);
      g.fillStyle = "#59605f";
      g.fillRect(x + 26, y, 44, DOTS);
      pane(g, x + 26, y + 10, 44, 56, r);
      g.fillStyle = "#83857f";
      g.fillRect(x + 47, y, 2, DOTS), g.fillRect(x + 26, y + 38, 44, 2);
    },
  },
];
/** Shops along a street: six fronts of 5 m, each with a board, a door, big panes and sometimes an awning. */
const shops = () =>
  picture(1024, 160, (g) => {
    const r = rng(23);
    const boards = ["#24473f", "#5a2a24", "#2b3a4d", "#3a3f45", "#6a2f25", "#8a6b2a"];
    for (let i = 0; i < 6; i++) {
      const [x, w] = [(i * 1024) / 6, 1024 / 6];
      g.fillStyle = "#b6ad9c";
      g.fillRect(x, 0, w, 160);
      g.fillStyle = boards[i]!;
      g.fillRect(x + 4, 6, w - 8, 30);
      g.fillStyle = "rgba(240,232,210,.85)";
      g.fillRect(x + 30 + r() * 20, 17, 50 + r() * 30, 7);
      g.fillStyle = "#1c252b";
      g.fillRect(x + 12, 42, w - 24, 96);
      g.fillStyle = "rgba(196,170,120,.35)";
      g.fillRect(x + 16, 50 + r() * 20, w * 0.5, 60);
      g.fillStyle = boards[i]!;
      g.fillRect(x + 12, 138, w - 24, 22);
      for (const s of [0.3, 0.56, 0.8]) g.fillRect(x + w * s, 42, 4, 96);
      if (r() < 0.6) for (let k = 0; k < 10; k++) (g.fillStyle = k % 2 ? "#e6dfcd" : boards[(i + 2) % 6]!), g.fillRect(x + 12 + (k * (w - 24)) / 10, 38, (w - 24) / 10 + 1, 26);
    }
  });

/* ---------- Building it ---------- */

const HUES = ["#94604a", "#a5735a", "#83503f", "#ab9172", "#b9ac95", "#968c7f", "#775b4d", "#9c7860", "#c4b8a2", "#8a4e3b"].map((c) => new THREE.Color(c));
const TRIMS = ["#d9d0bc", "#b7ab95", "#8c8375", "#e4dccb", "#6f675c"].map((c) => new THREE.Color(c));
/** Tar, gravel, white sheet and silver paint. */
const ROOFS = ([["gravel", "#6a665f"], ["gravel", "#8b8880"], ["sheet", "#c3c4bf"], ["felt", "#77756f"], ["felt", "#a3a5a3"], ["felt", "#64625d"]] as const).map(([cover, c]): [Cover, THREE.Color] => [cover, new THREE.Color(c)]);
const GLASS = ["#ffffff", "#c9dcf0", "#cfe3da", "#e6d3bd", "#b9c6d2"].map((c) => new THREE.Color(c));
const [METAL, DARK, CEDAR, CAP] = ["#a9aca8", "#4b4e4e", "#7d654b", "#5f5d57"].map((c) => new THREE.Color(c)) as [THREE.Color, THREE.Color, THREE.Color, THREE.Color];
const STOREY = 3.7;
const STREET = 4.4;

/** Blocks of buildings on the grid of streets. `skip` leaves room for what is built in full; `fine` adds what small screens can't show. */
export function* town(parent: THREE.Object3D, lots: TownLot[], skip: (x: number, z: number) => boolean, roofs: Roofs, fine: boolean): Generator<void> {
  const r = rng(77);
  const pick = <T>(list: readonly T[]) => list[Math.floor(r() * list.length)]!;
  const walls = FACES.map(() => new Faces());
  const [fronts, rest] = [new Faces(), new Faces()];
  /** The four sides of a volume with a printed face on them. */
  const sides = (k: number, x0: number, y0: number, z0: number, x1: number, y1: number, z1: number, hue: THREE.Color) => {
    // Each building starts at another place in the print.
    const [su, sv] = [Math.floor(r() * BAYS), Math.floor(r() * BAYS)];
    const { bay } = FACES[k]!;
    const side = (a: P, b: P) => {
      const n = Math.max(1, Math.round(Math.hypot(b[0] - a[0], b[2] - a[2]) / bay));
      walls[k]!.quad([a[0], y0, a[2]], [b[0], y0, b[2]], [b[0], y1, b[2]], [a[0], y1, a[2]], hue, [su / BAYS, sv / BAYS, (su + n) / BAYS, sv / BAYS + (y1 - y0) / STOREY / BAYS]);
    };
    side([x0, 0, z1], [x1, 0, z1]), side([x1, 0, z0], [x0, 0, z0]), side([x1, 0, z1], [x1, 0, z0]), side([x0, 0, z0], [x0, 0, z1]);
  };
  /** A flat roof behind its parapet, `h` up. */
  const roof = (x0: number, z0: number, x1: number, z1: number, h: number, wall: THREE.Color, trim: THREE.Color, [cover, tone]: [Cover, THREE.Color]) => {
    const [t, up] = [0.35, h + 0.95];
    if (!fine) {
      rest.block(x0, h, z0, x1, up, z1, tone, "tb");
      return roofs.add(x0, z0, x1, z1, up, tone, cover);
    }
    const inside = wall.clone().multiplyScalar(0.72);
    roofs.add(x0 + t, z0 + t, x1 - t, z1 - t, h, tone, cover);
    rest.block(x0, h, z0, x1, up, z0 + t, wall, "tb"), rest.block(x0, h, z1 - t, x1, up, z1, wall, "tb");
    rest.block(x0, h, z0 + t, x0 + t, up, z1 - t, inside, "tbns"), rest.block(x1 - t, h, z0 + t, x1, up, z1 - t, inside, "tbns");
    const c = 0.06;
    rest.block(x0 - c, up, z0 - c, x1 + c, up + 0.12, z0 + t, trim), rest.block(x0 - c, up, z1 - t, x1 + c, up + 0.12, z1 + c, trim);
    rest.block(x0 - c, up, z0 + t, x0 + t, up + 0.12, z1 - t, trim, "bns"), rest.block(x1 - t, up, z0 + t, x1 + c, up + 0.12, z1 - t, trim, "bns");
  };
  /** An upright of eight sides, or a cone where it ends in a point. */
  const post = (x: number, z: number, y0: number, y1: number, r0: number, r1: number, color: THREE.Color) => {
    for (let i = 0; i < 8; i++) {
      const [a, b] = [(i * Math.PI) / 4, ((i + 1) * Math.PI) / 4];
      const at = (t: number, y: number, q: number): P => [x + q * Math.sin(t), y, z + q * Math.cos(t)];
      rest.quad(at(a, y0, r0), at(b, y0, r0), at(b, y1, r1), at(a, y1, r1), color);
    }
  };
  /** Stair head, air handlers, skylights, chimneys, and a cedar tank on some. */
  const clutter = (x0: number, z0: number, x1: number, z1: number, h: number, wall: THREE.Color, tank: boolean) => {
    const [w, d] = [x1 - x0, z1 - z0];
    if (w < 5 || d < 5) return;
    const spot = (m: number): [number, number] => [x0 + m + r() * Math.max(0, w - 2 * m), z0 + m + r() * Math.max(0, d - 2 * m)];
    const [sx, sz] = spot(2.2);
    rest.block(sx - 1.4, h, sz - 1.9, sx + 1.4, h + 2.6, sz + 1.9, wall), rest.block(sx - 1.55, h + 2.6, sz - 2.05, sx + 1.55, h + 2.75, sz + 2.05, CAP);
    if (!fine) return;
    for (let i = Math.min(4, Math.round((w * d) / 85)); i > 0; i--) {
      const [x, z] = spot(1.6);
      const [a, b, up] = [0.8 + r() * 0.8, 0.6 + r() * 0.4, 1 + r() * 0.6];
      rest.block(x - a, h + 0.25, z - b, x + a, h + 0.25 + up, z + b, METAL);
      rest.block(x - a * 0.86, h + 0.45, z + b, x + a * 0.86, h + 0.05 + up, z + b + 0.02, DARK, "bnew");
      rest.block(x - a * 0.7, h + 0.25 + up, z - b * 0.7, x + a * 0.7, h + 0.29 + up, z + b * 0.7, DARK);
    }
    if (r() < 0.4) {
      const [x, z] = spot(2);
      rest.block(x - 1.1, h, z - 0.7, x + 1.1, h + 0.45, z + 0.7, METAL), rest.block(x - 0.95, h + 0.45, z - 0.55, x + 0.95, h + 0.5, z + 0.55, GLASS[1]!);
    }
    if (r() < 0.5) rest.block(x0 + 0.1, h, z0 + d * 0.3, x0 + 0.75, h + 2.3, z0 + d * 0.3 + 1.3, wall);
    if (!tank) return;
    const [x, z] = spot(2.6);
    for (const a of [-1, 1]) for (const b of [-1, 1]) rest.block(x + a * 1.2 - 0.1, h, z + b * 1.2 - 0.1, x + a * 1.2 + 0.1, h + 3.2, z + b * 1.2 + 0.1, DARK, "tb");
    rest.block(x - 1.6, h + 3.1, z - 1.6, x + 1.6, h + 3.3, z + 1.6, DARK, "");
    post(x, z, h + 3.3, h + 6.7, 1.8, 1.75, CEDAR), post(x, z, h + 6.7, h + 7.7, 1.95, 0, CAP);
  };

  for (const lot of lots) for (const row of [0, 1]) {
    yield;
    let x = lot.x0;
    while (x < lot.x1 - 6) {
      const w = Math.min(lot.x1 - x, 9 + r() * 17);
      const deep = ((lot.z1 - lot.z0) / 2 - 3) * lerp(0.7, 1, r());
      const [z0, z1] = row ? [lot.z1 - deep, lot.z1] : [lot.z0, lot.z0 + deep];
      const [cx, cz] = [x + w / 2, (z0 + z1) / 2];
      const from = x;
      x += w + (r() < 0.2 ? 5 + r() * 9 : 0);
      if (w < 6 || skip(cx, cz) || r() < 0.05) continue;
      const to = from + w;
      // Taller towards the northwest, where downtown stands.
      const down = Math.exp(-(((cx + 300) / 125) ** 2 + ((cz + 250) / 130) ** 2));
      if (r() < down * 0.62) tower(from, z0, to, z1, down);
      else {
        const storeys = 2 + Math.floor(r() * (2.6 + down * 6));
        const kind = storeys > 4 && r() < 0.4 ? 3 : r() < 0.5 ? 0 : r() < 0.6 ? 1 : 2;
        const hue = pick(HUES).clone().multiplyScalar(0.88 + r() * 0.3);
        const trim = pick(TRIMS);
        const h = STREET + (storeys - 1) * STOREY + 0.5;
        const y = r() < 0.7 ? STREET : 0;
        sides(kind, from, y, z0, to, h, z1, hue);
        if (y) {
          // Shops face the street; the other sides of that storey are plain wall.
          const n = Math.max(1, Math.round(w / 5));
          const s = Math.floor(r() * 6) / 6;
          const front: [P, P] = row ? [[from, 0, z1], [to, 0, z1]] : [[to, 0, z0], [from, 0, z0]];
          fronts.quad(front[0], front[1], [front[1][0], y, front[1][2]], [front[0][0], y, front[0][2]], WHITE, [s, 0, s + n / 6, 1]);
          rest.block(from, 0, z0, to, y, z1, hue, row ? "tbs" : "tbn");
        }
        // Cornice over the street, with a shadow under it.
        const out = 0.25 + r() * 0.45;
        const [c0, c1] = row ? [z1, z1 + out] : [z0 - out, z0];
        rest.block(from - 0.05, h + 0.15, c0, to + 0.05, h + 0.75, c1, trim, row ? "n" : "s");
        if (fine) rest.block(from, h - 0.35, row ? z1 : z0 - 0.12, to, h + 0.15, row ? z1 + 0.12 : z0, trim.clone().multiplyScalar(0.8), row ? "nt" : "st");
        roof(from, z0, to, z1, h, hue, trim, pick(ROOFS));
        clutter(from + 0.5, z0 + 0.5, to - 0.5, z1 - 0.5, h, hue, storeys > 3 && r() < 0.3);
      }
    }
  }
  /** An office tower: a base out to the street, a shaft set back from it, a stepped head, and the plant room on top. */
  function tower(x0: number, z0: number, x1: number, z1: number, down: number) {
    const kind = r() < 0.6 ? 4 : 5;
    const hue = pick(kind === 4 ? GLASS : TRIMS).clone().multiplyScalar(0.85 + r() * 0.3);
    const trim = pick(TRIMS);
    const base = 3 + Math.floor(r() * 4);
    const storeys = 11 + Math.floor(r() * 14 + down * 16);
    let y = base * STOREY + 0.8;
    sides(kind, x0, 0, z0, x1, y, z1, hue);
    roof(x0, z0, x1, z1, y, hue, trim, pick(ROOFS));
    const steps = r() < 0.55 ? 2 : 1;
    let [a, b, c, d] = [x0, z0, x1, z1];
    for (let s = 0; s < steps; s++) {
      const [ix, iz] = [(c - a) * (0.05 + r() * 0.08), (d - b) * (0.05 + r() * 0.08)];
      [a, b, c, d] = [a + ix, b + iz, c - ix, d - iz];
      const top = y + Math.round(((storeys - base) * (s ? 0.35 : steps > 1 ? 0.65 : 1))) * STOREY;
      sides(kind, a, y, b, c, top, d, hue);
      roof(a, b, c, d, top, hue, trim, pick(ROOFS));
      y = top;
    }
    const [mx, mz] = [(c - a) * 0.2, (d - b) * 0.2];
    rest.block(a + mx, y, b + mz, c - mx, y + 5.2, d - mz, hue.clone().multiplyScalar(0.55));
    rest.block(a + mx - 0.2, y + 5.2, b + mz - 0.2, c - mx + 0.2, y + 5.6, d - mz + 0.2, METAL);
    if (r() < 0.4) post((a + c) / 2, (b + d) / 2, y + 5.6, y + 5.6 + 8 + r() * 14, 0.22, 0.06, METAL);
  }

  FACES.forEach((f, i) => walls[i]!.mesh(parent, new THREE.MeshStandardMaterial({ name: `town: ${f.name}`, map: face(f.seed, f.draw), vertexColors: true, roughness: i === 4 ? 0.22 : 0.85 }), false));
  fronts.mesh(parent, new THREE.MeshStandardMaterial({ name: "town: shops", map: shops(), vertexColors: true, roughness: 0.7 }), false);
  rest.mesh(parent, new THREE.MeshStandardMaterial({ name: "town: roofs", vertexColors: true, roughness: 0.92 }), false);
}
const WHITE = new THREE.Color("#ffffff");
