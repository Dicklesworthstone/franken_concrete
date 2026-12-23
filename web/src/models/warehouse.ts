/**
 * The floor of a warehouse, cast strip by strip under its steel: a strip 3.5 m wide and 6 in deep between the edge of the
 * last one and a timber form, placed straight from the truck's chute, raked, struck off by two with a 12 ft straightedge,
 * and floated from the finished side.
 *
 * It is no particular building. Sizes follow ordinary practice: bays of 40 by 50 ft, 32 ft clear, tube columns of 10 in,
 * open-web joists 30 in deep at 6 ft 8 in, 3/4 in dowels at 12 in, and saw cuts at 12 ft 6 in, which keeps them under 30
 * slab depths. The strip takes 14 cubic yards.
 *
 * Metres, y up; 0 is the crushed stone under the floor. The pour runs along +x from x = 0, over z = -1.75 to 1.75. Trucks
 * drive beside it on the -z side, with their middle on `LANE`, and head for +x.
 */
import * as THREE from "three";
import { Cast, pours } from "./building-cast";
import { HIGH, alu, timber } from "./building-forms";
import { wetMaterial } from "./building-pour";
import { POUR, type Stand } from "./building-size";
import { Bars } from "./building-steel";
import { angle, bolt, member, rect, sides, slab } from "./crane-steel";
import { repeat, weld, welding } from "./crane-weld";
import { Noise3, bar, box, grime, node, paint, rng, smoothstep, v3 } from "./kit";
import { lerp } from "./maths";
import { atOnce } from "./slowly";
import { SLAB, makeStanding, POSES, type StandingPose } from "./standing";
import { crewInSteps } from "./standing-crew";

const [YARD, FOOT, INCH] = [0.764555, 0.3048, 0.0254];
export const FLOOR = { wide: 3.5, deep: 6 * INCH, long: 20.4, volume: 14 * YARD } as const;
const W = FLOOR.wide / 2;
/** Middle of the lane beside the strip. */
export const LANE = -4.35;
/** How far the pour has come for a volume in place, m³: where the middle of its sloped edge lies. */
export const frontFor = (volume: number) => volume / (FLOOR.wide * FLOOR.deep);
const SLOPE = 0.85;

const FRAME = { x: [-3, 9.192, 21.384, 33.576], z: [-6.6, 8.64, 23.88], clear: 32 * FOOT, tube: 10 * INCH, joist: 30 * INCH, girder: 40 * INCH } as const;
const [X0, X1] = [FRAME.x[0], FRAME.x.at(-1)!];
const SEAT = FRAME.clear + FRAME.girder;

export interface Warehouse {
  group: THREE.Group;
  /** Cubic metres of this strip that are in place. The crew walks along with it if `walk` is set. */
  set(volume: number, walk?: boolean): void;
  step(dt: number): void;
}

export const makeWarehouse = (o?: { detail?: "full" | "light" }): Warehouse => atOnce(warehouseInSteps(o));
/** The same in short steps, for `slowly`. */
export function* warehouseInSteps({ detail = "full" }: { detail?: "full" | "light" } = {}): Generator<void, Warehouse> {
  const fine = detail === "full";
  const group = new THREE.Group();
  group.name = "warehouse";
  yield* floor(group, fine);
  yield;
  yield* steel(group, fine);
  yield;
  wall(group);
  const wet = strip(group, fine);
  let at = 0;
  const stands = (front: number): Stand[] => {
    const list: Stand[] = [];
    const add = (x: number, z: number, y: number, tx: number, tz: number, job: Stand["job"]) => list.push({ at: [x, y, z], face: Math.atan2(tx - x, tz - z), job });
    if (front < FLOOR.long - 1.4) {
      add(front + 1.35, 0.95, 0, front - 0.1, 0.5, "rake");
      add(front + 1.15, -1.15, 0, front, -0.7, "rake");
    }
    const edge = front - POUR.struck;
    if (edge > 0.4) for (const s of [1, -1]) add(edge + 0.34, s * 1.2, FLOOR.deep - SLAB, edge, s * 1.2, "strike");
    return list;
  };
  // All six are at work once the strip is some metres long.
  const crew = yield* crewInSteps({ detail }, stands(5));
  yield;
  const float = floater(fine);
  group.add(crew.group, float.group);
  return {
    group,
    set(volume, walk) {
      at = frontFor(Math.min(FLOOR.volume, volume));
      wet.set(at);
      crew.set(stands(at), !walk);
      float.to(Math.max(0.6, at - POUR.floated + 0.4), !walk);
    },
    step(dt) {
      crew.step(dt);
      float.step(dt);
    },
  };
}

/* ---------- The floor so far ---------- */

function* floor(group: THREE.Object3D, fine: boolean) {
  const cast = new Cast();
  const grey = pours(41);
  const far = FRAME.z[2] - 0.3;
  const strips = Math.round((far - W) / FLOOR.wide);
  const wide = (far - W) / strips;
  // A sawn joint every 3.8 m, and a formed one between strips.
  const cuts = Math.round((X1 - X0) / 3.81);
  for (let i = 0; i < strips; i++) {
    cast.tone(...grey(i * 5));
    for (let k = 0; k < cuts; k++) {
      const [a, b] = [lerp(X0, X1, k / cuts), lerp(X0, X1, (k + 1) / cuts)];
      cast.block(a + (k ? 0.0025 : 0), 0, W + i * wide + (i ? 0.002 : 0), b, FLOOR.deep - (k % 2) * 0.0004, W + (i + 1) * wide, i && k && k < cuts - 1 ? null : "edge", "top");
    }
  }
  // Square pads round the columns are left out of the strips and cast after them.
  for (const x of FRAME.x) cast.tone(...grey(3)).block(x - 0.4, 0, FRAME.z[1] - 0.4, x + 0.4, FLOOR.deep + 0.0012, FRAME.z[1] + 0.4, "edge", "top");
  // Column footings show at the stone on the side that has no floor yet.
  for (const x of FRAME.x) cast.tone(...grey(7)).block(x - 0.35, -0.3, FRAME.z[0] - 0.35, x + 0.35, 0.03, FRAME.z[0] + 0.35, "edge", "top");
  cast.mesh(group);
  yield;

  // The form along the truck's side and across the end, staked every 1.2 m.
  const wood = new THREE.Group();
  const board = timber();
  const end = FLOOR.long + 0.35;
  for (let x = 0; x < end; x += 4.88) slab(wood, board, Math.min(4.87, end - x), FLOOR.deep, 0.038, x + Math.min(4.87, end - x) / 2, FLOOR.deep / 2, -W - 0.019);
  slab(wood, board, 0.038, FLOOR.deep, FLOOR.wide, end + 0.019, FLOOR.deep / 2, 0);
  const stake = paint("#7c4a30", { rough: 0.8, coat: 0 });
  for (let x = 0.3; x < end; x += 1.2) bar(wood, stake, v3(x, -0.3, -W - 0.052), v3(x, FLOOR.deep + 0.02, -W - 0.052), 0.0095, fine ? 8 : 4);
  for (const z of [-1.2, 0, 1.2]) bar(wood, stake, v3(end + 0.052, -0.3, z), v3(end + 0.052, FLOOR.deep + 0.02, z), 0.0095, fine ? 8 : 4);
  group.add(yield* welding(wood, HIGH));

  yield;
  // Dowels across the joint: greased bars out of the last strip, and through the form for the next one.
  const dowels = new Bars();
  const mid = FLOOR.deep / 2;
  for (let x = 0.15; x < FLOOR.long; x += fine ? 0.305 : 0.61) {
    dowels.line(x, mid, W, x, mid, W - 0.23, 0.0095, fine ? 7 : 4);
    dowels.line(x, mid, -W - 0.2, x, mid, -W + 0.23, 0.0095, fine ? 7 : 4);
  }
  dowels.mesh(group);
}

/* ---------- Steel overhead ---------- */

function* steel(group: THREE.Object3D, fine: boolean): Generator<void> {
  const primer = paint("#8d3b2c", { rough: 0.7, coat: 0.1, dustAmount: 0.7 });
  const grey = paint("#8a8f92", { rough: 0.6, coat: 0.15, dustAmount: 0.7 });
  const parts = new THREE.Group();
  const tube = FRAME.tube;
  for (const x of FRAME.x)
    for (const z of FRAME.z) {
      slab(parts, primer, tube, SEAT, tube, x, SEAT / 2 + 0.05, z);
      slab(parts, primer, 0.46, 0.025, 0.46, x, 0.045, z);
      slab(parts, primer, 0.34, 0.02, 0.34, x, SEAT + 0.05, z);
      if (fine) for (const a of sides) for (const b of sides) bolt(parts, grey, v3(x + a * 0.18, 0.03, z + b * 0.18), v3(0, 1, 0), 0.1, 0.0125);
    }
  // Girders along the lines of columns: two angles back to back above and below, and a zigzag of angles between.
  const seg = fine ? 6 : 3;
  const truss = function* (long: number, deep: number, panels: number, leg: number, web: number) {
    const g = new THREE.Group();
    for (const s of sides) {
      const top = angle(leg, leg * 0.12).map(([a, b]): [number, number] => [s * (a + 0.012), -b]);
      const low = angle(leg, leg * 0.12).map(([a, b]): [number, number] => [s * (a + 0.012), b]);
      member(g, grey, s > 0 ? [...top].reverse() : top, v3(0, 0, 0), v3(0, 0, long));
      member(g, grey, s > 0 ? low : [...low].reverse(), v3(0, -deep, long * 0.045), v3(0, -deep, long * 0.955));
    }
    const at = (i: number) => (i <= 0 ? 0.05 : i >= panels ? long - 0.05 : (long * i) / panels);
    for (let i = 0; i < panels; i++) {
      const [a, b] = [v3(0, i % 2 ? -deep + 0.03 : -0.03, at(i)), v3(0, i % 2 ? -0.03 : -deep + 0.03, at(i + 1))];
      bar(g, grey, a, b, web, seg);
    }
    return yield* welding(g, { ...HIGH, dust: 0.5 });
  };
  const bay = FRAME.x[1] - FRAME.x[0];
  const span = FRAME.z[1] - FRAME.z[0];
  const top = SEAT + 0.06;
  const lay = (part: THREE.Group, places: THREE.Matrix4[]) => repeat(part, places, group);
  const along = new THREE.Matrix4().makeRotationY(Math.PI / 2);
  yield;
  lay(yield* truss(bay, FRAME.girder, 12, 0.1, 0.022), FRAME.z.flatMap((z) => FRAME.x.slice(0, -1).map((x) => along.clone().setPosition(x, top, z))));
  // Joists sit on the girders, six to a bay. The last bay of the far side is still open to the sky.
  const joists: THREE.Matrix4[] = [];
  FRAME.z.slice(0, -1).forEach((z, side) =>
    FRAME.x.slice(0, -1).forEach((x, i) => {
      if (side === 0 && i === 2) return;
      for (let k = 0; k < 6; k++) joists.push(new THREE.Matrix4().setPosition(x + (k * bay) / 6, top + 0.13, z));
    }),
  );
  lay(yield* truss(span, FRAME.joist, 26, 0.051, 0.0095), joists);
  yield;
  // Rows of bridging keep the joists upright.
  for (const [side, z] of FRAME.z.slice(0, -1).entries())
    for (const f of [0.25, 0.5, 0.75])
      for (const y of [top + 0.1, top + 0.13 - FRAME.joist + 0.02]) member(parts, grey, rect(0.032, 0.032), v3(X0, y, z + span * f), v3(side ? X1 : FRAME.x[2] - bay / 6, y, z + span * f));
  // Cross bracing in the first bay of the outer line.
  const [a, b] = [FRAME.x[2], FRAME.x[3]];
  bar(parts, primer, v3(a, 0.35, FRAME.z[2] + 0.16), v3(b, SEAT - 0.3, FRAME.z[2] + 0.16), 0.022, seg);
  bar(parts, primer, v3(b, 0.35, FRAME.z[2] + 0.2), v3(a, SEAT - 0.3, FRAME.z[2] + 0.2), 0.022, seg);
  // Two lengths of guard cable round the open edge of the roof.
  for (const y of [0.55, 1.07]) for (const x of [X0, X1]) bar(parts, grey, v3(x, top + 0.13 + y, FRAME.z[1]), v3(x, top + 0.13 + y, FRAME.z[2]), 0.005, 4);
  group.add(yield* welding(parts, { ...HIGH, dust: 0.5 }));

  // Roof deck: 1 1/2 in ribs at 6 in, laid over the far side first.
  const sheet = grime(new THREE.MeshStandardMaterial({ name: "deck", color: "#a7adae", metalness: 0.6, roughness: 0.42, side: THREE.DoubleSide }), { mudAmount: 0, dustAmount: 0.4, scale: 0.2 });
  const ribs: XYs = [];
  const n = Math.round((X1 - X0) / 0.1524);
  for (let i = 0; i < n; i++) {
    const x = X0 + i * 0.1524;
    ribs.push([x, 0.038], [x + 0.088, 0.038], [x + 0.1, 0], [x + 0.14, 0]);
  }
  ribs.push([X1, 0.038]);
  const pos: number[] = [];
  const index: number[] = [];
  const [z0, z1] = [FRAME.z[1] - 0.15, FRAME.z[2] + 0.25];
  ribs.forEach(([x, y], i) => {
    pos.push(x, top + 0.135 + y, z0, x, top + 0.135 + y, z1);
    if (i) index.push(i * 2 - 2, i * 2 - 1, i * 2, i * 2, i * 2 - 1, i * 2 + 1);
  });
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(pos.length), 3));
  g.setIndex(index);
  const flat = g.toNonIndexed();
  flat.computeVertexNormals();
  const roof = new THREE.Mesh(flat, sheet);
  roof.castShadow = roof.receiveShadow = true;
  group.add(roof);
}
type XYs = [number, number][];

/** Precast panels along the far side, each with the reveals of its form. */
function wall(group: THREE.Object3D) {
  const cast = new Cast();
  const grey = pours(77);
  const [z0, high, n] = [FRAME.z[2] + 0.32, SEAT + 0.9, 5];
  const wide = (X1 - X0 + 0.6) / n;
  for (let i = 0; i < n; i++) {
    const [a, b] = [X0 - 0.3 + i * wide + 0.01, X0 - 0.3 + (i + 1) * wide - 0.01];
    cast.tone(...grey(i * 3));
    // Doors for trailers are 9 ft wide and stand at dock height.
    const [d0, d1, y0, y1] = [(a + b) / 2 - 1.37, (a + b) / 2 + 1.37, 1.35, 4.4];
    if (i % 2) cast.block(a, -0.2, z0, b, high, z0 + 0.184, "wall", "top");
    else
      cast
        .block(a, -0.2, z0, d0, high, z0 + 0.184, "wall", "top")
        .block(d1, -0.2, z0, b, high, z0 + 0.184, "wall", "top")
        .block(d0, -0.2, z0, d1, y0, z0 + 0.184, "wall", "top", null, "ew")
        .block(d0, y1, z0, d1, high, z0 + 0.184, "wall", "top", "soffit", "ew");
  }
  cast.mesh(group);
}

/* ---------- The strip that is being poured ---------- */

function strip(group: THREE.Object3D, fine: boolean) {
  const rows = fine ? 46 : 10;
  const behind: number[] = [];
  for (let d = -0.5; d < 1.4; d += fine ? 0.05 : 0.24) behind.push(d);
  for (let d = 1.4; d < 4.2; d += fine ? 0.16 : 0.7) behind.push(d);
  for (const d of [4.2, 5, 6, 7, 9, 12, 16, 21]) behind.push(d);
  const cols = behind.length;
  const n = (rows + 1) * cols;
  const [pos, nrm, back, index] = [new Float32Array(n * 3), new Float32Array(n * 3), new Float32Array(n), [] as number[]];
  for (let j = 0; j < rows; j++)
    for (let i = 0; i + 1 < cols; i++) {
      const o = j * cols + i;
      index.push(o, o + 1, o + cols, o + 1, o + cols + 1, o + cols);
    }
  const g = new THREE.BufferGeometry();
  for (const [name, a, size] of [["position", pos, 3], ["normal", nrm, 3], ["back", back, 1]] as const) g.setAttribute(name, new THREE.BufferAttribute(a, size).setUsage(THREE.DynamicDrawUsage));
  g.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(n * 3), 3));
  g.setIndex(index);
  const m = new THREE.Mesh(g, wetMaterial());
  m.frustumCulled = false;
  m.receiveShadow = true;
  group.add(m);
  const lumps = new Noise3(83);
  const height = (x: number, z: number, d: number, front: number) => {
    const h = FLOOR.deep * smoothstep(-0.5, 0.5, d / SLOPE) ** 0.8;
    if (h <= 0) return 0;
    const raw = 1 - smoothstep(POUR.struck - 0.7, POUR.struck, d);
    if (raw <= 0) return h;
    // It stands highest under the chute, on the truck's side of the middle.
    const heap = Math.exp(-((x - front + 0.5) ** 2 + (z + 0.25) ** 2) / 0.5);
    return h + raw * smoothstep(0, 0.1, h) * (0.07 * lumps.fbm(x * 1.7, 0.4, z * 1.7, 3) + 0.012 + 0.1 * heap);
  };
  const near = v3();
  return {
    set(front: number) {
      m.visible = front > 0.05;
      if (!m.visible) return;
      const edge = (z: number) => front + 0.22 * lumps.fbm(front * 0.3, 2.2, z * 0.8, 3) - 0.28 * (Math.abs(z) / W) ** 3;
      for (let j = 0; j <= rows; j++) {
        const z = lerp(-W, W, j / rows);
        const f = edge(z);
        for (let i = 0; i < cols; i++) {
          const o = j * cols + i;
          const x = Math.min(FLOOR.long + 0.35, Math.max(0, f - behind[i]!));
          const d = f - x;
          pos.set([x, 0.002 + height(x, z, d, front), z], o * 3);
          back[o] = d;
          const e = 0.03;
          near.set(-(height(x + e, z, d - e, front) - height(x - e, z, d + e, front)) / (2 * e), 1, 0);
          if (d < POUR.struck) near.z = -(height(x, z + e, edge(z + e) - x, front) - height(x, z, d, front)) / e;
          near.normalize();
          nrm.set([near.x, near.y, near.z], o * 3);
        }
      }
      for (const name of ["position", "normal", "back"]) g.getAttribute(name).needsUpdate = true;
    },
  };
}

/* ---------- Whoever works the bull float ---------- */

/** Stands on the finished floor and reaches over the whole strip, 5 ft of blade on 14 ft of handle. */
function floater(fine: boolean) {
  const group = new THREE.Group();
  const person = makeStanding({ detail: fine ? "full" : "light", vest: "#f2561d", helmet: "#f3f1ea", shirt: "#3c4a5c", trousers: "#5a5242", skin: "#b57d58" });
  const tool = new THREE.Group();
  const [x, long] = [-0.2, 4.3];
  bar(tool, alu(), v3(x, 1.06, -0.25), v3(x, 0.09, long), 0.02, fine ? 10 : 4);
  box(tool, alu(), 1.52, 0.018, 0.2, x, 0.012, long, { r: fine ? 0.007 : 0 });
  slab(tool, alu(), 0.24, 0.06, 0.06, x, 0.045, long);
  const blade = node(group);
  blade.add(weld(tool, HIGH));
  group.add(person.group);
  group.rotation.y = Math.PI;
  const r = rng(5)() * 3;
  let [at, to, t, due] = [0, 0, r, 0];
  const pose = (out: number): StandingPose => {
    const z = out * 0.34;
    return {
      ...POSES.ease, hips: [0, 0.9, -0.04 + out * 0.08], turn: -0.25, lean: 0.06 + out * 0.12, bend: 0.1 + out * 0.08, twist: -0.1, look: [0.22, 0.15],
      hands: [
        { at: [x + 0.03, 0.935, 0.38 + z], fingers: [-1, -0.05, 0.15], palm: [0, -1, -0.1], grip: 0.9, out: 0.45 },
        { at: [x - 0.02, 1.0, 0.08 + z], fingers: [1, -0.05, 0.15], palm: [0, -1, -0.1], grip: 0.9, out: 0.7 },
      ],
      feet: [{ at: [0.13, 0, 0.2], yaw: 0.1, pitch: 0 }, { at: [-0.14, 0, -0.22], yaw: -0.45, pitch: 0.06 }],
    };
  };
  const work = () => {
    const out = 0.5 - 0.5 * Math.cos((t / 4.6) * Math.PI * 2);
    person.set(pose(out));
    blade.position.z = out * 0.34;
    // A pass over the strip takes several strokes, each of them a step further along.
    group.position.set(at, FLOOR.deep, W + 1.35);
  };
  work();
  return {
    group,
    to(x: number, jump: boolean) {
      to = x;
      if (jump || Math.abs(to - at) > 3) at = to;
      work();
    },
    step(dt: number) {
      t += dt;
      due += dt;
      at += Math.max(-1, Math.min(1, to - at)) * Math.min(1, dt * 0.5);
      if (due < 0.03) return;
      due = 0;
      work();
    },
  };
}

/** For src/studio.ts. `option` may hold `light` and `yards=`. */
export function exhibit(option: string) {
  const w = makeWarehouse({ detail: option.includes("light") ? "light" : "full" });
  const yards = Number(/yards=([\d.]+)/.exec(option)?.[1] ?? 9);
  w.set(yards * YARD);
  let was = 0;
  return {
    object: w.group,
    reach: 24,
    at(t: number) {
      for (; was + 0.04 <= t; was += 0.04) w.step(0.04);
    },
  };
}
