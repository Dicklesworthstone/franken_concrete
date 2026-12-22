/**
 * What a crew has round a building it is putting up: the scaffold stair tower, stacks of material on the floors, lamps
 * strung through them, and on the top deck the cast-in sleeves, boxes and conduit and the tools for the pour. Metres.
 */
import * as THREE from "three";
import { bar, box, cyl, mats, node, paint, rng, tube, v3, type Lenses, type V3 } from "./kit";
import { COLUMNS, DECK, FORM, FORMS, FRAME, POUR, STEEL, TOWER, WALK, frontAt, hoseAt, inCore, runAt } from "./building-size";
import { EDGES, net, netMat } from "./building-edge";
import { HIGH, alu, at, faces, ply, timber, zinc } from "./building-forms";
import { Bars } from "./building-steel";
import { TAU, bars, member, rect, sides, slab } from "./crane-steel";
import { mergeGeometries } from "three/addons/utils/BufferGeometryUtils.js";
import { repeat, weld } from "./crane-weld";

const [L, W] = [FRAME.length / 2, FRAME.width / 2];

/** A ring-lock scaffold tower with two flights a storey, and a bridge to each floor. */
export function stairTower(parent: THREE.Object3D, fine: boolean) {
  const g = new THREE.Group();
  const [steel, tread] = [zinc(), alu()];
  const { x0, x1, z0, z1 } = TOWER;
  const levels = [FRAME.ground, ...FRAME.decks.slice(0, -1), WALK];
  const top = WALK + 2.3;
  const pole = (a: V3, b: V3, r = 0.024) => bar(g, steel, a, b, r, fine ? 7 : 3);
  const bays = [z0, z0 + 0.72, z1 - 0.72, z1];
  const legs: [number, number][] = [];
  for (const x of [x0, x1]) for (const z of bays) legs.push([x, z]);
  for (const [x, z] of legs) {
    pole(v3(x, 0.12, z), v3(x, top, z));
    slab(g, steel, 0.15, 0.008, 0.15, x, 0.024, z);
    if (!fine) continue;
    slab(g, timber(), 0.25, 0.04, 0.5, x, 0.0, z);
    cyl(g, steel, 0.018, 0.2, x, 0.12, z, { seg: 6 });
    cyl(g, steel, 0.04, 0.02, x, 0.15, z, { seg: 8 });
  }
  // A rosette every half metre takes the wedges of the ledgers.
  if (fine) {
    const spots: THREE.Matrix4[] = [];
    for (const [x, z] of legs) for (let y = 0.5; y < top; y += 0.5) spots.push(at(x, y, z));
    const rose = new THREE.Group();
    cyl(rose, steel, 0.06, 0.009, 0, 0, 0, { seg: 6 });
    repeat(weld(rose, HIGH), spots, parent);
  }
  const mid = (x0 + x1) / 2;
  for (let i = 0; i + 1 < levels.length; i++) {
    const [y0, y1] = [levels[i]!, levels[i + 1]!];
    const half = (y0 + y1) / 2;
    for (const [y, z, w] of [[y0, z0 + 0.36, 0.72], [half, z1 - 0.36, 0.72]] as const) {
      // Landing: a steel plank deck between ledgers.
      if (fine) bars(g, tread, x1 - x0 - 0.06, w - 0.05, mid, y, z, "x", 0.05, 0.3);
      else slab(g, tread, x1 - x0, 0.04, w, mid, y - 0.02, z);
    }
    for (const y of [y0, half]) {
      for (const z of bays) pole(v3(x0, y - 0.06, z), v3(x1, y - 0.06, z), 0.022);
      for (const x of [x0, x1]) pole(v3(x, y - 0.06, z0), v3(x, y - 0.06, z1), 0.022);
      if (fine) for (const h of [0.5, 1.0]) for (const x of [x0, x1]) if (!(x === x0 && y === y0)) pole(v3(x, y + h, z0), v3(x, y + h, z1), 0.021);
      if (fine) for (const h of [0.5, 1.0]) pole(v3(x0, y + h, y === y0 ? z0 : z1), v3(x1, y + h, y === y0 ? z0 : z1), 0.021);
    }
    if (fine) for (const s of [0, 1]) pole(v3(x1 + 0.03, y0 + 0.05, s ? z0 : z1), v3(x1 + 0.03, y1 - 0.1, s ? z1 : z0), 0.02);
    // Flights: up along the outer half to the landing between floors, and back along the inner half.
    for (const second of [false, true]) {
      const [a, b] = second ? [v3(mid - 0.38, half, z1 - 0.72), v3(mid - 0.38, y1, z0 + 0.72)] : [v3(mid + 0.38, y0, z0 + 0.72), v3(mid + 0.38, half, z1 - 0.72)];
      for (const s of sides) {
        const o = v3(s * 0.31, 0, 0);
        member(g, tread, rect(0.03, 0.13), a.clone().add(o).add(v3(0, -0.06, 0)), b.clone().add(o).add(v3(0, -0.06, 0)), v3(0, 1, 0));
        if (fine) for (const h of [0.5, 0.95]) bar(g, tread, a.clone().add(o).add(v3(s * 0.035, h, 0)), b.clone().add(o).add(v3(s * 0.035, h, 0)), 0.017, 6);
        if (fine) for (const f of [0.08, 0.5, 0.92]) bar(g, tread, a.clone().lerp(b, f).add(o).add(v3(s * 0.035, 0, 0)), a.clone().lerp(b, f).add(o).add(v3(s * 0.035, 0.95, 0)), 0.015, 6);
      }
      const n = Math.max(6, Math.round((b.y - a.y) / 0.2));
      for (let k = 1; k < n; k++) slab(g, tread, 0.6, 0.03, 0.2, a.x, a.y + ((b.y - a.y) * k) / n, a.z + ((b.z - a.z) * k) / n);
    }
    // Bridge from the landing to the floor.
    if (i) {
      const reach = x0 - L + 0.25;
      slab(g, timber(), reach, 0.045, 0.62, x0 - reach / 2 + 0.03, y0 + 0.026, z0 + 0.36);
      if (fine)
        for (const s of sides)
          for (const h of [0.55, 1.08]) pole(v3(x0, y0 + h, z0 + 0.36 + s * 0.36), v3(L - 0.1, y0 + h, z0 + 0.36 + s * 0.36), 0.021);
    }
  }
  const last = levels.at(-1)!;
  if (fine) bars(g, tread, x1 - x0 - 0.06, 0.67, mid, last, z0 + 0.36, "x", 0.05, 0.3);
  else slab(g, tread, x1 - x0, 0.04, 0.7, mid, last - 0.02, z0 + 0.36);
  for (const h of [0.5, 1.0]) for (const [a, b] of [[v3(x1, last + h, z0), v3(x1, last + h, z1)], [v3(x0, last + h, z0), v3(x1, last + h, z0)]] as const) pole(a, b, 0.021);
  // Ties to the slab edges on every second floor.
  for (const y of [FRAME.decks[1], FRAME.decks[3]]) for (const z of [z0 + 0.72, z1 - 0.72]) pole(v3(L - 0.02, y - 0.11, z), v3(x1, y - 0.11, z), 0.022);
  parent.add(weld(g, { ...HIGH, mudTop: 1.2, mudBottom: 0, mud: 0.6 }));
}

/** Debris nets over the outside of two reshored floors, open where the stair tower comes in, and round the tower. */
export function nets(parent: THREE.Object3D, fine: boolean) {
  const list: THREE.BufferGeometry[] = [];
  let seed = 3;
  for (const floor of [2, 3])
    for (const [e, { a, b, lay, flat }] of EDGES.entries()) {
      const n = Math.max(1, Math.round((b - a) / 4));
      for (let i = 0; i < n; i++) {
        const [p, q] = [a + ((b - a) * i) / n + 0.03, a + ((b - a) * (i + 1)) / n - 0.03];
        seed++;
        if (e === 3 && p < TOWER.z1 && q > TOWER.z0) continue;
        // A few bays stand open, with the net drawn aside.
        const open = seed % 7 === 3;
        const [s, t] = open ? [p, p + 0.55] : [p, q];
        const [u, v] = [lay(s, 0.06), lay(t, 0.06)];
        const y = FRAME.decks[floor]! - 0.12;
        const out = v3(...((o) => [o[0] - u[0], 0, o[1] - u[1]] as const)(lay(s, 1.06)));
        const low = v3(u[0], y, u[1]);
        const far = v3(v[0], y, v[1]);
        if (fine) net(list, low, far, FRAME.storey - 0.05, out, seed);
        else list.push(flatNet(low, far, FRAME.storey - 0.05));
        void flat;
      }
    }
  const g = mergeGeometries(list);
  for (const k of list) k.dispose();
  const m = new THREE.Mesh(g, netMat());
  m.castShadow = true;
  m.receiveShadow = true;
  m.renderOrder = 1;
  parent.add(m);
}
function flatNet(a: V3, b: V3, h: number): THREE.BufferGeometry {
  const g = new THREE.PlaneGeometry(1, 1);
  const [p, uv] = [g.getAttribute("position"), g.getAttribute("uv")];
  for (let i = 0; i < 4; i++) {
    const [s, t] = [p.getX(i) + 0.5, p.getY(i) + 0.5];
    p.setXYZ(i, a.x + (b.x - a.x) * s, a.y + t * h, a.z + (b.z - a.z) * s);
    uv.setXY(i, (s * a.distanceTo(b)) / 0.05, (t * h) / 0.05);
  }
  g.computeVertexNormals();
  g.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(12), 3));
  return g;
}

/** Pallets, bundles and stillages on the floors and the ground. */
export function stacks(parent: THREE.Object3D) {
  const g = new THREE.Group();
  const [wood, board, steel] = [timber(), ply(), zinc()];
  const steelBars = new Bars();
  const r = rng(8);
  const pallet = (x: number, y: number, z: number, ry = 0) => {
    const n = node(g, x, y, z, { ry });
    for (let i = 0; i < 6; i++) slab(n, wood, 1.2, 0.022, 0.1, 0, 0.133, -0.45 + i * 0.18);
    for (const o of [-0.45, 0, 0.45]) {
      for (const s of [-0.53, 0, 0.53]) slab(n, wood, 0.12, 0.08, 0.1, s, 0.062, o);
      slab(n, wood, 1.2, 0.022, 0.1, 0, 0.011, o);
    }
    return n;
  };
  const grey = paint("#8f8c86", { rough: 0.95, coat: 0, dustAmount: 0.6 });
  const blocks = (x: number, y: number, z: number, ry: number, rows: number) => {
    const n = pallet(x, y, z, ry);
    for (let k = 0; k < rows; k++) for (let i = 0; i < 3; i++) for (let j = 0; j < 5; j++) if (k < rows - 1 || r() > 0.35) slab(n, grey, 0.39, 0.19, 0.19, (i - 1) * 0.4, 0.24 + k * 0.195, (j - 2) * 0.2);
  };
  const [g0, f1, f2, f3] = [FRAME.ground, FRAME.decks[0], FRAME.decks[1], FRAME.decks[2]];
  blocks(7.6, g0, 5.2, 0.05, 5);
  blocks(9.1, g0, 5.1, -0.08, 5);
  blocks(7.8, g0, 3.7, 0.02, 3);
  blocks(-7.5, f1, 6.9, 0.06, 4);
  blocks(-5.9, f1, 6.8, 0.0, 4);
  // Stacked forms, waiting to go up.
  const sheets = (x: number, y: number, z: number, ry: number, k: number, deep: number, w: number, d: number, m: THREE.Material) => {
    const n = node(g, x, y, z, { ry });
    for (const s of [-0.5, 0.5]) slab(n, wood, 0.09, 0.09, d, s * w * 0.7, 0.045, 0);
    for (let i = 0; i < k; i++) slab(n, i % 2 ? board : m, w - r() * 0.02, deep * 0.92, d - r() * 0.02, (r() - 0.5) * 0.03, 0.09 + deep * (i + 0.5), (r() - 0.5) * 0.03);
  };
  sheets(-9.2, f2, 6.9, 0.04, 8, 0.12, 1.5, 0.75, alu());
  sheets(-7.4, f2, 6.8, -0.05, 6, 0.12, 1.5, 0.75, alu());
  sheets(6.4, f1, 7.2, 0.02, 22, 0.021, 2.44, 1.22, board);
  sheets(9.4, f3, -5.4, 0.3, 12, 0.021, 2.44, 1.22, board);
  // Prop stillages.
  const cage = (x: number, y: number, z: number, ry: number, n: number) => {
    const c = node(g, x, y, z, { ry });
    for (const a of sides) for (const b of sides) slab(c, steel, 0.05, 0.75, 0.05, a * 0.75, 0.42, b * 0.42);
    for (const h of [0.12, 0.76]) for (const a of sides) slab(c, steel, 0.05, 0.05, 0.84, a * 0.75, h, 0);
    for (const b of sides) slab(c, steel, 1.5, 0.05, 0.05, 0, 0.12, b * 0.42);
    for (let i = 0; i < n; i++) cyl(c, steel, 0.03, 2.1 + r() * 0.2, (r() - 0.5) * 0.1, 0.19 + Math.floor(i / 11) * 0.062, -0.34 + (i % 11) * 0.066, { axis: "x", seg: 7 });
  };
  cage(9.2, f2, 6.6, 0.1, 44);
  cage(-9.6, f3, -6.8, 0.0, 30);
  // Bundles of bar on dunnage.
  for (const [x, y, z, k] of [[2.0, g0, 7.2, 16], [2.0, g0, 6.7, 14], [0.4, f1, 7.3, 10]] as const) {
    for (const s of [-4, -1.4, 1.4, 4]) slab(g, wood, 0.1, 0.1, 0.5, x + s, y + 0.05, z);
    for (let i = 0; i < k; i++) steelBars.line(x - 5 + r() * 0.1, y + 0.112 + Math.floor(i / 6) * 0.022, z - 0.07 + (i % 6) * 0.026, x + 5 + r() * 0.1, y + 0.112 + Math.floor(i / 6) * 0.022, z - 0.07 + (i % 6) * 0.026, 0.0125, 5);
  }
  // Gang box, skip and water barrel on the ground floor.
  const blue = paint("#2c5877", { rough: 0.5, coat: 0.3 });
  const chest = node(g, -8.4, g0, 6.6, { ry: 0.12 });
  box(chest, blue, 1.5, 0.62, 0.7, 0, 0.42, 0, { r: 0.012 });
  box(chest, blue, 1.54, 0.12, 0.74, 0, 0.79, 0, { r: 0.012 });
  for (const s of sides) for (const t of sides) cyl(chest, mats.black(), 0.055, 0.04, s * 0.62, 0.055, t * 0.25, { axis: "x", seg: 12 });
  cyl(g, paint("#2a5f9a", { rough: 0.5, coat: 0.2 }), 0.29, 0.88, -6.7, g0 + 0.44, 6.9, { seg: 20 });
  parent.add(weld(g, { mudTop: 1, mudBottom: -0.4, mud: 0.5, dust: 0.8 }));
  steelBars.mesh(parent);
}

/** Festoon lamps along the column lines of every floor. Their glow follows `lens.white`. */
export function lamps(parent: THREE.Object3D, lens: Lenses, fine: boolean) {
  const cord = new Bars();
  const bulbs: THREE.Matrix4[] = [];
  for (const [i, deck] of FRAME.decks.entries()) {
    const y = (i === FRAME.decks.length - 1 ? FORM - FORMS.beam.deep : deck - FRAME.slab) - 0.12;
    for (const [x0, x1, z] of [[-L + 1.2, L - 1.2, 3.72], [-L + 1.2, FRAME.core.x0 - 0.6, -5.2], [FRAME.core.x1 + 0.6, L - 1.2, -5.2]] as const) {
      const n = Math.round((x1 - x0) / 2.6);
      const pts: V3[] = [];
      for (let k = 0; k <= n; k++) {
        const x = x0 + ((x1 - x0) * k) / n;
        pts.push(v3(x, y, z));
        if (k === n) break;
        const next = (x1 - x0) / n;
        for (const f of [0.25, 0.5, 0.75]) pts.push(v3(x + next * f, y - 0.22 * 4 * f * (1 - f), z));
        bulbs.push(at(x + next * 0.5, y - 0.22, z));
      }
      cord.add(pts, 0.006, fine ? 4 : 3);
    }
  }
  if (fine) cord.mesh(parent, mats.hose());
  const bulb = new THREE.Mesh(new THREE.SphereGeometry(0.036, fine ? 8 : 4, fine ? 5 : 3), lens.white);
  bulb.position.y = -0.1;
  const lit = new THREE.Group();
  lit.add(bulb);
  repeat(weld(lit), bulbs, parent);
  if (!fine) return;
  const guard = new THREE.Group();
  const amber = paint("#d9a320", { rough: 0.5 });
  cyl(guard, mats.black(), 0.019, 0.07, 0, -0.035, 0, { seg: 8 });
  for (const y of [-0.095]) for (let i = 0; i < 6; i++) bar(guard, amber, v3(Math.cos((i * TAU) / 6) * 0.045, y, Math.sin((i * TAU) / 6) * 0.045), v3(Math.cos(((i + 1) * TAU) / 6) * 0.045, y, Math.sin(((i + 1) * TAU) / 6) * 0.045), 0.002, 3);
  for (let i = 0; i < 4; i++) bar(guard, amber, v3(Math.cos((i * TAU) / 4) * 0.045, -0.07, Math.sin((i * TAU) / 4) * 0.045), v3(0, -0.165, 0), 0.002, 3);
  repeat(weld(guard), bulbs, parent);
}

/** Things cast into the top deck: pipe sleeves, electrical boxes and the conduit between them. */
export function embeds(parent: THREE.Object3D) {
  const g = new THREE.Group();
  const r = rng(61);
  const grey = paint("#6d7378", { rough: 0.55, coat: 0.1 });
  const [blue, orange, black] = [paint("#2766a8", { rough: 0.5, coat: 0.15 }), paint("#d9661f", { rough: 0.55, coat: 0.1 }), mats.black()];
  // Bars run every 200 mm, so anything that stands in the slab goes in the middle of a cell.
  const cell = (v: number, half: number) => Math.round((v + half) / 0.2) * 0.2 - half;
  const free = (x: number, z: number) => Math.abs(x) < L - 0.4 && Math.abs(z) < W - 0.4 && !inCore(x, z, 0.4) && !COLUMNS.some(([a, b]) => Math.hypot(a - x, b - z) < 0.6);
  for (const [cx, cz] of [[-8, 5.4], [-1, 4.8], [6.4, 5.6], [8.2, -2.2], [-7.2, -3.2], [0.4, 1.8]] as const)
    for (let i = 0; i < 4; i++) {
      const [x, z] = [cell(cx + i * 0.4, L), cell(cz + (i % 2) * 0.4, W)];
      if (!free(x, z)) continue;
      const [rad, colour] = i % 3 === 2 ? [0.045, orange] : [0.075, grey];
      cyl(g, colour, rad, FRAME.slab + 0.05, x, FORM + FRAME.slab / 2 + 0.025, z, { seg: 18 });
      cyl(g, i % 3 === 2 ? orange : black, rad + 0.006, 0.02, x, DECK + 0.05, z, { seg: 18 });
      cyl(g, colour, rad + 0.018, 0.006, x, FORM + 0.004, z, { seg: 18 });
    }
  const boxes: V3[] = [];
  for (let i = 0; i < 16; i++) {
    const [x, z] = [cell(-L + 1.6 + (i % 8) * 2.9 + r() * 0.6, L), cell(i < 8 ? 2.6 + r() * 4 : -2.8 + r() * 2.4, W)];
    if (!free(x, z)) continue;
    cyl(g, blue, 0.052, 0.09, x, FORM + 0.046, z, { seg: 8 });
    boxes.push(v3(x, FORM + 0.105, z));
  }
  // Conduit lies between the mats and turns up at a column or the core.
  const cable = new Bars();
  boxes.forEach((p, i) => {
    const q = boxes[(i + 1) % boxes.length]!;
    if (p.distanceTo(q) > 6) return;
    const bow = (r() - 0.5) * 1.2;
    const line = Array.from({ length: 13 }, (_, k) => {
      const f = k / 12;
      return p.clone().lerp(q, f).add(v3(0, 0.004, bow * 4 * f * (1 - f) + 0.08 * Math.sin(f * 9 + i)));
    });
    if (line.some((s) => inCore(s.x, s.z, 0.1))) return;
    cable.add(line, 0.0125, 6);
  });
  parent.add(weld(g, HIGH));
  cable.mesh(parent, blue);
}

export interface Tools {
  set(poured: number): void;
}
/** The straightedge, the poker vibrator and the bull float, each where the pour needs it, and bars laid out ahead. */
export function tools(parent: THREE.Object3D): Tools {
  const g = node(parent);
  const [bright, red, black, yellow] = [alu(), paint("#b3261b", { rough: 0.5 }), mats.black(), mats.yellow()];
  const edge = new THREE.Group();
  slab(edge, bright, 0.05, 0.1, 3.6, 0, 0.05, 0);
  slab(edge, bright, 0.1, 0.006, 3.6, 0.02, 0.003, 0);
  const strike = node(g);
  strike.add(weld(edge, HIGH));

  const drive = new THREE.Group();
  const motor = node(drive, 0, 0.0, 0);
  box(motor, red, 0.2, 0.2, 0.34, 0, 0.17, 0, { r: 0.03, seg: 2 });
  box(motor, black, 0.24, 0.03, 0.4, 0, 0.03, 0, { r: 0.01 });
  tube(motor, black, [v3(-0.08, 0.05, -0.17), v3(-0.08, 0.36, -0.12), v3(-0.08, 0.36, 0.12), v3(-0.08, 0.05, 0.17)], 0.011, { radial: 6, seg: 20 });
  tube(motor, black, [v3(0.08, 0.05, -0.17), v3(0.08, 0.36, -0.12), v3(0.08, 0.36, 0.12), v3(0.08, 0.05, 0.17)], 0.011, { radial: 6, seg: 20 });
  cyl(motor, yellow, 0.035, 0.07, 0, 0.17, 0.2, { axis: "z", seg: 12 });
  tube(drive, black, [v3(0, 0.17, 0.22), v3(0, 0.16, 0.5), v3(-0.35, 0.03, 1.1), v3(-0.95, 0.03, 1.2), v3(-1.45, 0.05, 0.75), v3(-1.75, 0.035, 0.1), v3(-1.95, 0.03, -0.45)], 0.017, { radial: 7, seg: 60 });
  cyl(drive, bright, 0.024, 0.4, -2.02, 0.028, -0.64, { axis: "z", seg: 12 });
  const poker = node(g);
  poker.add(weld(drive, HIGH));

  const blade = new THREE.Group();
  box(blade, bright, 0.2, 0.02, 1.2, 0, 0.012, 0, { r: 0.008 });
  slab(blade, bright, 0.05, 0.03, 0.3, 0, 0.035, 0);
  bar(blade, bright, v3(0, 0.05, 0), v3(-4.6, 0.09, 0.3), 0.021, 8);
  const float = node(g);
  float.add(weld(blade, HIGH));

  // Bundles of top bars waiting on the mat, with two trestles. They are used up before the pour comes near.
  const spare = node(g);
  const more = new Bars();
  const r = rng(90);
  for (let i = 0; i < 14; i++) more.line(9.2 + (i % 7) * 0.024, DECK + 0.02 + Math.floor(i / 7) * 0.022, 1.0 + r() * 0.1, 9.2 + (i % 7) * 0.024, DECK + 0.02 + Math.floor(i / 7) * 0.022, 7.1 + r() * 0.1, 0.008, 5);
  more.mesh(spare);
  const bits = new THREE.Group();
  for (const z of [1.6, 4.0, 6.4]) slab(bits, timber(), 0.5, 0.045, 0.09, 9.28, DECK - STEEL.cover + 0.022, z);
  const pail = node(bits, 8.4, DECK - STEEL.cover, 6.1);
  cyl(pail, yellow, 0.14, 0.34, 0, 0.17, 0, { seg: 18, r2: 0.15 });
  cyl(pail, black, 0.138, 0.004, 0, 0.341, 0, { seg: 18 });
  for (let i = 0; i < 3; i++) faces(bits, ply(), "etbwns", 0.6, 0.018, 2.44, 6.2 + i * 0.62, DECK - STEEL.cover + 0.01, -5.4);
  spare.add(weld(bits, HIGH));

  return {
    set(poured) {
      const run = runAt(poured);
      const { at: h, along } = hoseAt(poured);
      const working = poured > 0.04 && poured < 0.995;
      const z = Math.max(-W + 2, Math.min(W - 2, h[2] - along * 4.2));
      const x = frontAt(run, z) - POUR.struck;
      strike.visible = working && x > -L + 0.6 && !inCore(x, z - 1.9, 0.3) && !inCore(x, z, 0.3);
      strike.position.set(x, DECK + 0.001, z);
      strike.rotation.y = 0.06 * Math.sin(run * 5);
      const [px, pz] = [h[0] + 2.4, h[2] - along * 0.6];
      poker.visible = working && px < L - 0.4 && !inCore(px - 1, pz, 1.4);
      poker.position.set(px, DECK - STEEL.cover, Math.max(-W + 1.2, Math.min(W - 1.6, pz)));
      const fz = Math.max(-W + 1.2, Math.min(W - 1.2, -h[2] * 0.6 + 2));
      const fx = frontAt(run, fz) - POUR.floated;
      float.visible = working && fx > -L + 5 && !inCore(fx - 2, fz, 0.8) && !COLUMNS.some(([a, b]) => Math.abs(b - fz) < 0.9 && a < fx + 0.3 && a > fx - 5);
      float.position.set(fx, DECK + 0.001, fz);
      spare.visible = h[0] < 4.6;
    },
  };
}
