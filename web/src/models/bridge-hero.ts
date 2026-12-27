/**
 * The Smithfield Street Bridge, Pittsburgh, over the Monongahela: Gustav Lindenthal's two lenticular truss spans of
 * 1883, 360 ft each, as they stand today with the third truss line of 1891 and the portals of 1915. It carries a truck
 * for the visitor: the three truss lines it is drawn from are the ones a frame solver reads, and the answer moves its
 * nodes and colours its members.
 *
 * x runs along the bridge from the middle pier, y is up from the river's normal pool, and the river flows toward -z.
 * Dimensions and their sources are in `bridge-smithfield.ts`.
 *
 * Sources: HAER PA-2 with Lindenthal's paper (pghbridges.com/articles/PA2-03.htm); the National Historic Landmark
 * nomination; HAER photographs PA,2-PITBU,58; the elevation at pghbridges.com/pittsburghW/0584-4476/smithfield.htm.
 */
import * as THREE from "three";
import { Fab, ishape, live, type LivePose, masonry, type Mirrored, paving, river, steel, type V } from "./bridge-mesh";
import type { Plane } from "./bridge-plane";
import { ABUTMENT, drawApproach, drawMiddle, drawPortal, drawPosts } from "./bridge-portal";
import { MASS, MIXER, makeMixer } from "./mixer";
import { REACH, roadAt, shareAt, SMITHFIELD as S, SPAN, trussLine } from "./bridge-smithfield";
import { Solver } from "./bridge-solve";
import { lay, plainPier, riverPier } from "./bridge-stone";
import { COAT, drawFloor, drawJoints, drawLamps, drawPaving, drawPlain, drawRails, drawTruss, drawWind, EDGE, grips, JOINT } from "./bridge-truss";
import { grime, gravelNormal } from "./kit";
import { atOnce } from "./slowly";

export { SECTIONS, SMITHFIELD, shareAt, trussLine } from "./bridge-smithfield";

export interface BridgePose extends LivePose {
  /** Metres of river that have gone by. */
  flow: number;
}

export interface Hero {
  group: THREE.Group;
  /** The three truss lines, downstream first, each over both spans. */
  planes: Plane[];
  /** Where a truck may drive: x from one end to the other, the height of the road, and the middle of each lane. */
  roadway: { from: number; to: number; height(x: number): number; lanes: readonly number[] };
  /** How a wheel at z is shared between the three planes. */
  share(z: number): [number, number, number];
  /** How far the road at x, z has moved up as drawn, m: what a truck on it rides. */
  dip(x: number, z: number): number;
  set(pose: Partial<BridgePose>): void;
  dispose(): void;
}

/** What lies past the abutments: the road goes on at its grade, over piers, then on a walled ramp to the street. */
export interface Bank {
  /** Piers past the abutment, and the far end of the ramp, as distances from the middle pier. The ramp starts at the last pier. */
  piers: readonly number[];
  end: number;
}
export interface Banks {
  /** At -x and at +x. */
  south: Bank;
  north: Bank;
  /** Height of the ground at x, m above the river's pool. */
  ground(x: number): number;
}

const STONE = "#8b8272";
const bay = (p: 0 | 1, side: number) => (S.lines[p] + S.lines[p + 1]!) / 2 + side * 1.65;

/** The bridge a part at a time, for `slowly`. */
export function* smithfielding(o: { detail?: "full" | "light"; water?: boolean; banks?: Banks } = {}): Generator<void, Hero> {
  const full = o.detail !== "light";
  const lines = S.lines.map((z) => trussLine(z));
  const planes = lines.map((l) => l.plane);
  const l = live(planes);
  const g = grips(lines, l);
  const group = new THREE.Group();
  group.name = "Smithfield Street Bridge";
  const [painted, thin, paved, stone] = [steel(l), steel(l, true), paving(l, [0, 1].map((p) => [S.lines[p]! + S.kerb, S.lines[p + 1]! - S.kerb] as const)), masonry(0)];
  const lamp = l.dress(new THREE.MeshStandardMaterial({ color: "#f4f1e8", roughness: 0.22, emissive: "#fff0cf", emissiveIntensity: 0.12 }));

  const add = (f: Fab, m: THREE.Material, name: string, moves = true) => {
    const mesh = new THREE.Mesh(f.geometry(), m);
    mesh.name = name;
    mesh.castShadow = mesh.receiveShadow = true;
    if (moves) mesh.customDepthMaterial = l.shadow;
    group.add(mesh);
    return mesh;
  };

  const globes = new Fab(true, 1 << 12);
  for (const q of [0, 1]) {
    const f = new Fab(true, full ? 1 << 18 : 1 << 13);
    if (full) {
      f.thin = new Fab(true, 1 << 16);
      for (const p of lines.keys()) {
        drawTruss(f, g, lines, p, q);
        yield;
      }
      for (const p of [0, 1]) drawWind(f, g, lines, p, q);
      yield;
      drawFloor(f, g, q);
      yield;
      drawRails(f, g, (q - 1) * SPAN + JOINT, q * SPAN - JOINT);
      drawLamps(f, globes, g, lines, q);
      yield;
    } else {
      drawPlain(f, g, lines, q);
      plainFloor(f, g, (q - 1) * SPAN, q * SPAN);
    }
    add(f, painted, `span ${q + 1}`);
    yield;
    if (f.thin) add(f.thin, thin, `lacing ${q + 1}`);
    yield;
  }
  const ends = new Fab(true, full ? 1 << 17 : 1 << 12);
  ends.thin = full ? new Fab(true, 1 << 13) : null;
  const paves = new Fab(true, 1 << 14);
  const rock = new Fab(true, full ? 1 << 16 : 1 << 11);
  const [from, to] = [-(o.banks?.south.end ?? REACH), o.banks?.north.end ?? REACH];
  for (const side of [-1, 1] as const) {
    const [a, b] = side < 0 ? [from, -SPAN - JOINT] : [SPAN + JOINT, to];
    if (o.banks) carryOn(ends, rock, g, side, side < 0 ? o.banks.south : o.banks.north, o.banks.ground);
    yield;
    if (full) {
      drawPortal(ends, globes, g, side * SPAN, side);
      drawApproach(ends, g, side);
      drawRails(ends, g, a, b);
    } else {
      plainPortal(ends, g, side * SPAN);
      plainFloor(ends, g, a, b);
    }
    drawPaving(paves, g, a, b);
    yield;
  }
  for (const q of [0, 1]) drawPaving(paves, g, (q - 1) * SPAN + JOINT, q * SPAN - JOINT);
  if (full) {
    drawJoints(ends, g);
    drawMiddle(ends, g, lines.map((line) => line.top[0]!.at(-1)!));
  }
  lines.forEach((line, p) =>
    drawPosts(ends, g, p, line.is.leg, line.plane.members, line.feet, (i) => g.node(p, i), [0, 1, 2].map((k) => g.node(p, k === 0 ? line.floor[0]![0]! : line.floor[k - 1]!.at(-1)!))),
  );
  yield;
  add(ends, painted, "portals and approaches");
  yield;
  if (ends.thin) add(ends.thin, thin, "lacing on the approaches");
  add(paves, paved, "road");
  if (globes.n) {
    const m = add(globes, lamp, "lamps");
    m.castShadow = false;
  }

  // Three river piers and an abutment at each bank.
  const { thick, long, top, batter } = S.pier;
  const base = { bottom: -0.7, top, batter, colour: STONE, coping: [0.1, 0.22] };
  for (const [k, x] of [-SPAN, 0, SPAN].entries()) {
    if (full) lay(rock, { ...base, plan: riverPier(thick, long), x, seed: 11 + k });
    else block(rock, x, thick / 2 + 0.25, long / 2 + 0.6, -1.2, top);
    yield;
  }
  for (const side of [-1, 1]) {
    const x = side * (SPAN + S.approach + S.abutment / 2);
    if (full) {
      lay(rock, { ...base, plan: plainPier(S.abutment, EDGE * 2 + 0.6), x, top: ABUTMENT, seed: 31 + side, courses: [0.78, 0.6], coping: [0.14], buried: [side, 0] });
      // The wall behind the girders' ends, up to the road.
      block(rock, x + side * 0.55, S.abutment / 2 - 0.6, EDGE + 0.2, ABUTMENT - 0.1, roadAt(x) - S.slab);
    } else block(rock, x, S.abutment / 2, EDGE + 0.4, -1.2, roadAt(x) - S.slab);
  }
  yield;
  add(rock, stone, "masonry", false);

  // The river, with its piers in it.
  const boxes: Mirrored[] = [
    ...[-SPAN, 0, SPAN].map((x): Mirrored => ({ low: [x - thick / 2 - 0.4, -1, -long / 2 - 0.5], high: [x + thick / 2 + 0.4, top, long / 2 + 1], colour: "#5d564a" })),
    { low: [-REACH, roadAt(SPAN) - 1.5, -EDGE], high: [REACH, roadAt(0) + 0.4, EDGE], colour: "#37221d" },
  ];
  const water = river(boxes);
  if (o.water !== false) {
    const plane = new THREE.PlaneGeometry(900, 1600, 1, 1).rotateX(-Math.PI / 2);
    const mesh = new THREE.Mesh(plane, water.material);
    mesh.name = "river";
    mesh.receiveShadow = true;
    group.add(mesh);
  }

  const deck = planes[0]!.deck;
  let [seen, scale]: [ArrayLike<number>[], number] = [[], 0];
  return {
    group,
    planes,
    roadway: { from, to, height: roadAt, lanes: [bay(0, -1), bay(0, 1), bay(1, -1), bay(1, 1)] },
    share: shareAt,
    dip(x, z) {
      if (!seen.length || Math.abs(x) >= SPAN) return 0;
      const at = (x + SPAN) / S.panel;
      const k = Math.min(deck.length - 2, Math.floor(at));
      return shareAt(z).reduce((sum, part, p) => sum + part * (seen[p]![deck[k]!]! * (k + 1 - at) + seen[p]![deck[k + 1]!]! * (at - k)), 0) * scale;
    },
    set(pose) {
      l.set(pose);
      if (pose.move) seen = pose.move;
      if (pose.scale !== undefined) scale = pose.scale;
      if (pose.flow !== undefined) water.flow.value = pose.flow;
    },
    dispose() {
      group.traverse((c) => c instanceof THREE.Mesh && c.geometry.dispose());
      for (const m of [painted, thin, paved, stone, lamp, water.material]) m.dispose();
      l.dispose();
    },
  };
}

/** Plate girders from pier to pier past the abutment, and the ramp. */
function carryOn(f: Fab, rock: Fab, g: ReturnType<typeof grips>, side: 1 | -1, bank: Bank, ground: (x: number) => number) {
  g.still(f);
  const deep = 1.42;
  const under = (x: number) => roadAt(x) - S.slab;
  let last = side * REACH;
  for (const p of bank.piers) {
    const x = side * p;
    const [a, b] = [last + side * 0.1, x - side * 0.1];
    f.paint(COAT.floor, { rust: 0.45, dust: 0.15 }).rivets(null);
    for (const z of [-EDGE + 0.12, -7.6, -5.2, -2.4, 0.2, 2.8, 5.4, 7.7, EDGE - 0.12]) f.bar(ishape(deep, 0.36, 0.014, 0.03), [a, under(a) - deep / 2, z], [b, under(b) - deep / 2, z], [0, 1, 0], { ends: true });
    for (let k = 1; k < 6; k++) f.beam([a + ((b - a) * k) / 6, under(a + ((b - a) * k) / 6) - deep / 2, -EDGE + 0.2], [a + ((b - a) * k) / 6, under(a + ((b - a) * k) / 6) - deep / 2, EDGE - 0.2], 0.2, 0.7);
    block(rock, x, 0.95, EDGE - 1, ground(x) - 1.5, under(x) - deep - 0.03);
    last = x;
  }
  // The ramp: a wall on either side and one across its foot, a course of stone wider under the sidewalk.
  rock.rivets(null).paint(STONE, { rust: 0.5, dust: 0.3 });
  rock.hold = null;
  const n = Math.max(2, Math.ceil(Math.abs(side * bank.end - last) / 8));
  const at = (k: number) => last + ((side * bank.end - last) * k) / n;
  rock.block(last - 0.3, last + 0.3, ground(last) - 1.5, under(last), -EDGE + 0.1, EDGE - 0.1);
  for (let k = 0; k < n; k++) for (const z of [-1, 1]) {
    const [p, q] = z * side > 0 ? [at(k), at(k + 1)] : [at(k + 1), at(k)];
    const w = z * (EDGE - 0.1);
    rock.quad([p, ground(p) - 1.5, w], [q, ground(q) - 1.5, w], [q, under(q) + 0.12, w], [p, under(p) + 0.12, w], [0, 0, z]);
  }
}

/** Floor, kerbs and railings from far off. */
function plainFloor(f: Fab, g: ReturnType<typeof grips>, a: number, b: number) {
  g.floor(f);
  f.rivets(null);
  const n = Math.max(1, Math.round((b - a) / (S.panel * 2)));
  for (let k = 0; k < n; k++) {
    const [x0, x1] = [a + ((b - a) * k) / n, a + ((b - a) * (k + 1)) / n];
    const at = (x: number, h: number, z: number): V => [x, roadAt(x) + h, z];
    f.paint(COAT.floor, { rust: 0.4 });
    for (const z of [-EDGE, EDGE]) f.beam(at(x0, -0.35, z), at(x1, -0.35, z), 0.12, 0.62);
    for (const z of S.lines) f.beam(at(x0, -0.8, z), at(x1, -0.8, z), 0.3, 1.0);
    f.paint(COAT.rail);
    for (const z of S.lines) {
      f.beam(at(x0, 0.03, z), at(x1, 0.03, z), S.kerb * 2, 0.06);
      for (const side of [-1, 1]) f.beam(at(x0, 0.4, z + side * (S.kerb - 0.06)), at(x1, 0.4, z + side * (S.kerb - 0.06)), 0.12, 0.8);
    }
    for (const z of [-EDGE + 0.12, EDGE - 0.12]) for (const h of [0.35, 1.25]) f.beam(at(x0, h, z), at(x1, h, z), 0.06, 0.09);
  }
}
/** The same gateway in plain blocks. */
function plainPortal(f: Fab, g: ReturnType<typeof grips>, x: number) {
  g.still(f);
  f.rivets(null).paint(COAT.portal, { rust: 0.2 });
  const y = roadAt(x);
  for (const z of S.lines) {
    f.block(x - 0.55, x + 0.55, y, y + 9.8, z - 0.55, z + 0.55);
    f.turned([[0.5, 0], [0.36, 1.4], [0.1, 3.4], [0, 4.3]], [x, y + 9.8, z], [0, 1, 0], 6);
  }
  for (const p of [0, 1]) f.block(x - 0.4, x + 0.4, y + 7.3, y + 9.7, S.lines[p]!, S.lines[p + 1]!, { bottom: true });
}
function block(f: Fab, x: number, hx: number, hz: number, y0: number, y1: number) {
  f.rivets(null).paint(STONE, { rust: 0.5, dust: 0.3 });
  f.hold = null;
  f.block(x - hx, x + hx, y0, y1, -hz, hz);
}

// ───────────────────────────── for the studio ─────────────────────────────

/**
 * `option`: words from `light`, `loads` (members in their load colours), `bend` (deflection drawn large), `dry` (no
 * river), `made` (made-up numbers in place of the solver's, to try every node and member), `near` (sharp shadows by the
 * middle pier). A 32-tonne truck crosses one lane in twenty seconds.
 */
export function exhibit(option: string) {
  const has = (w: string) => option.split(/[ ,]+/).includes(w);
  const t0 = performance.now();
  const hero = atOnce(smithfielding({ detail: has("light") ? "light" : "full", water: !has("dry") }));
  console.log(`studio: built in ${(performance.now() - t0).toFixed(0)} ms`);
  const object = new THREE.Group();
  object.add(hero.group);
  // Banks, for the bridge to end on.
  for (const side of [-1, 1]) {
    const shape = new THREE.PlaneGeometry(220, 1600, 40, 120).rotateX(-Math.PI / 2);
    const p = shape.getAttribute("position");
    for (let i = 0; i < p.count; i++) {
      const d = side * p.getX(i) + 110;
      p.setY(i, d < 6 ? -3 + d * 0.5 : Math.min(9.5, (d - 6) * 0.42) + Math.sin(p.getZ(i) * 0.05 + d * 0.11) * 0.5);
    }
    shape.computeVertexNormals();
    shape.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(p.count * 3), 3));
    const normal = gravelNormal().clone();
    normal.repeat.set(60, 400);
    normal.needsUpdate = true;
    const bank = new THREE.Mesh(shape, grime(new THREE.MeshStandardMaterial({ color: "#5f6242", roughness: 1, normalMap: normal }), { scale: 0.03 }));
    bank.position.x = side * (SPAN + S.approach + 98);
    bank.receiveShadow = true;
    object.add(bank);
  }
  const truck = makeMixer({ detail: has("near") ? "full" : "light", unit: "27" });
  truck.set({ load: 8.4 });
  object.add(truck.group);
  // Ahead of the truck's origin, m, and what each axle carries, kg: a loaded mixer standing level.
  const gross = MASS.empty + MASS.load;
  const axles = [[MIXER.steerZ, 0.25], [MIXER.pusherZ, 0.175], [MIXER.driveZ[0], 0.2875], [MIXER.driveZ[1], 0.2875]].map(([z, share]) => [z!, share! * gross] as const);
  const solver = new Solver(hero.planes[0]!);
  const lane = hero.roadway.lanes[1]!;
  const share = hero.share(lane);
  return {
    object,
    reach: has("near") ? 34 : 150,
    grounded: true,
    at(t: number) {
      const x = -SPAN + (t / 10) * SPAN;
      const move: Float64Array[] = [];
      const load: Float64Array[] = [];
      for (const k of share) {
        if (has("made")) {
          const { nodes, members } = hero.planes[0]!;
          move.push(Float64Array.from(nodes, ([nx]) => -0.012 * Math.sin((nx / SPAN) * Math.PI) ** 2));
          load.push(Float64Array.from(members, (_, e) => Math.sin(e * 0.7 + t)));
          continue;
        }
        const a = solver.solve(solver.live(axles.map(([dx, kg]) => [x + dx, kg * k])));
        move.push(Float64Array.from(hero.planes[0]!.nodes, (_, i) => a.move[i * 3 + 1]!));
        load.push(Float64Array.from(hero.planes[0]!.members, (m, e) => Math.max(-1, Math.min(1, a.force[e]! / m.area / 12e6))));
      }
      hero.set({ move, load, scale: has("bend") ? 90 : 1, show: has("loads") ? 1 : 0, flow: t * 0.7 });
      const road = (d: number) => hero.roadway.height(d) + hero.dip(d, lane);
      const [front, back] = [road(x + MIXER.steerZ), road(x + MIXER.driveZ[1])];
      const slope = (front - back) / (MIXER.steerZ - MIXER.driveZ[1]);
      truck.group.position.set(x, back - MIXER.driveZ[1] * slope, lane);
      truck.group.rotation.set(-Math.atan(slope), Math.PI / 2, 0, "YXZ");
      truck.set({ distance: x, drum: t * 0.4 });
    },
  };
}
