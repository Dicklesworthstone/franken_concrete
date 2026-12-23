/**
 * A stationary dry-batch concrete plant: overhead aggregate bins filled by a belt through a turnhead, an aggregate scale
 * and a belt from it to the truck, two cement silos with screw conveyors, a cement scale over the boot, and all that
 * stands round it. It loads a 12 yd³ transit mixer in one drop, or about 140 yd³ an hour at five minutes a truck.
 *
 * The arrangement and sizes follow the published drawings and data of low-profile plants of this class: 30 in charging
 * belt, 12 yd³ scales on load cells, 9 in feeder screws, 3 in water meter.
 *   CON-E-CO LO-PRO 12: https://storage.googleapis.com/static.dhenoble.com/8091/lo-pro-12-7-28-20.pdf
 *   CON-E-CO LO-PRO 327: https://storage.googleapis.com/static.dhenoble.com/8095/lo-pro-327-7-28-20(1pdf
 *   BMH dry batch plants: https://astecindustries.com/wp-content/uploads/bmh-dry-batch-plants.pdf
 *   CEMA C5 idlers: https://www.applied.com/c-precision-pulley-idler-c5-35te-30sb/p/102085726
 *   Silo-top filters: https://acc.making.com/wp-content/uploads/2024/09/WAMGROUP_10608_brochure.pdf
 *   Truck height, 13 ft 6 in: https://cemstone.com/wp-content/uploads/2023/12/Truck-Dimensions.pdf
 * Silo sizes, steel sections, gears, gate linkages and masses are ordinary engineering practice, worked out to suit.
 *
 * Metres, radians. y is up. The truck lane runs along z, a truck faces +z, and concrete enters it over the origin.
 */
import * as THREE from "three";
import { clamp01, bakingFree, lenses, node, stats, texturesInSteps, v3 } from "./kit";
import { box, coarselyInSteps, gathering, rail, stairs } from "./plant-draw";
import { BELT_LOAD, RIDE, batchOf, read as readBatch, share, type Batch } from "./plant-batch";
import { aggregateScale, aimOf, overheadBin, turnhead } from "./plant-bins";
import { conveyor, trestle } from "./plant-belt";
import { COAT, TAU, channel, gratingDeck, member, pipe, rigging, tubing } from "./plant-kit";
import { AGGREGATE, BATCH, BELT, BINS, CHARGE, DENSITY, DRIVE, FULL_SECTION, MASS, PLANT, VOLUME } from "./plant-size";
import { admixtures, bollard, compressor, ground, office, pit, pole, slab, spill, washRack, water } from "./plant-site";
import { stoneInSteps } from "./plant-stone";
import { tower } from "./plant-tower";
import { cementScale, collector, screw, silo } from "./plant-vessels";
import { atOnce } from "./slowly";

export { AGGREGATE, BATCH, BELT, BINS, CHARGE, DENSITY, DRIVE, FULL_SECTION, MASS, PLANT, VOLUME, aimOf };

export interface BeltState {
  /** How far the belt has run, m. */
  travel: number;
  /** Belt speed, m/s. */
  speed: number;
  /** Load as a share of the full section, one number or a profile from the loading point to the head. */
  load: number | ArrayLike<number>;
}
/** Where everything on the plant stands. Compartments are in the order of {@link BINS}. */
export interface PlantPose {
  /** How full each compartment of the overhead bin is, 0 to 1. */
  bins: number[];
  /** How far each clamshell gate stands open, 0 shut to 1 open. */
  gates: number[];
  /** Length of stone that has run out of each gate, m. */
  drawn: number[];
  /** Load on the aggregate scale, 0 to 1 of a full batch, its gate's opening, and the stone that has run out of it, m. */
  aggregate: number;
  aggregateGate: number;
  aggregateDrawn: number;
  /** The belt from the scale to the truck, and the belt that fills the bins. */
  charge: BeltState;
  feed: BeltState;
  /** Direction of the turnhead's spout about y, from +x. {@link aimOf} gives it for each compartment. */
  turnhead: number;
  /** Turn of each cement screw, rad. */
  screws: [number, number];
  /** Butterfly valves under the two silos and under the cement scale, 0 shut to 1 open. */
  valves: [number, number];
  cementValve: number;
  /** Load on the cement scale, 0 to 1 of a full batch, and how full each silo is. */
  cement: number;
  silos: [number, number];
  /** Height of the lower edge of the dust sleeve, m, from PLANT.sleeve.low to PLANT.sleeve.high. */
  sleeve: number;
  /** Water that has gone through the meter, m³: its hand goes round once for each. */
  water: number;
}
export const REST: PlantPose = {
  bins: [0.86, 0.7, 0.62, 0.78],
  gates: [0, 0, 0, 0],
  drawn: [0, 0, 0, 0],
  aggregate: 0,
  aggregateGate: 0,
  aggregateDrawn: 0,
  charge: { travel: 0, speed: 0, load: 0 },
  feed: { travel: 0, speed: 0, load: 0 },
  turnhead: aimOf(0),
  screws: [0, 0],
  valves: [0, 0],
  cementValve: 0,
  cement: 0,
  silos: [0.72, 0.55],
  sleeve: PLANT.sleeve.high,
  water: 0,
};

export interface PlantOptions {
  /** "light" is the same plant for views from a distance. */
  detail?: "full" | "light";
  /** Cuts windows in silo 1, its screw and the cement scale, and takes covers off, to show what works inside. */
  open?: boolean;
  /** Leaves out the slab and the pit. */
  bare?: boolean;
  /** Leaves out the wash-down rack, which stands across the way a truck takes out. */
  noWash?: boolean;
}

/** Builds the plant. `group` holds it, and `set` moves its joints. */
export const makePlant = (options?: PlantOptions) => atOnce(plantInSteps(options));
/** The same in short steps, for `slowly`. */
export const plantInSteps = (options: PlantOptions = {}) => coarselyInSteps(options.detail === "light", assemble(options));
function* assemble(options: PlantOptions) {
  yield* texturesInSteps();
  yield* stoneInSteps();
  const fine = options.detail !== "light";
  const open = !!options.open && fine;
  const group = new THREE.Group();
  group.name = "plant";
  const still = new THREE.Group();
  const glass = new THREE.Group();
  const moving: THREE.Object3D[] = [];
  const lens = lenses();
  const room = {
    walls: new THREE.MeshStandardMaterial({ color: "#c9c2b0", roughness: 0.9, emissive: "#ffe2b0", emissiveIntensity: 0 }),
    screens: new THREE.MeshStandardMaterial({ color: "#0c1a20", roughness: 0.3, emissive: "#6fc3d8", emissiveIntensity: 0.9 }),
  };

  /* Stone. */
  const bin = yield* overheadBin(still, group, moving, { fine });
  yield;
  const scale = aggregateScale(still, group, moving, { fine });
  yield;
  const head = yield* turnhead(still, group, moving, { fine });
  const { chargeBelt: C, feedBelt: F } = PLANT;
  yield;
  const charge = yield* conveyor(still, group, moving, { tail: [...C.tail], head: [...C.head], loadAt: C.loadAt, drop: 1.45, kind: "gravel", frame: "channel", drive: -1, open, light: !fine, seed: 4 });
  const [fixed, turning] = [still, group].map((g) => node(g, PLANT.bin.x, 0, 0, { ry: -F.yaw })) as [THREE.Group, THREE.Group];
  yield;
  const feed = yield* conveyor(fixed, turning, moving, { tail: [...F.tail], head: [...F.head], loadAt: F.loadAt, drop: 1.5, kind: "stone", frame: "truss", skirt: 0.14, weight: F.weight, drive: 1, open, light: !fine, seed: 9 });
  yield;
  // The belt under the scale rests on short posts, and further up on trestles.
  const seat = (c: typeof charge, u: number, below: number) => c.P(u, -below);
  for (const u of [0.9, 3.6]) {
    const p = seat(charge, u, BELT.stand + 0.2);
    for (const s of [1, -1]) {
      member(still, COAT.frame, tubing(0.1), v3(p.x, 0.02, s * 0.5), v3(p.x, p.y, s * 0.5));
      box(still, COAT.frame, 0.24, 0.02, 0.24, p.x, 0.012, s * 0.5, { r: 0 });
    }
    member(still, COAT.frame, channel(0.12, 0.05), v3(p.x, p.y - 0.06, -0.56), v3(p.x, p.y - 0.06, 0.56));
  }
  for (const u of [7.4, 11.4]) {
    const p = seat(charge, u, BELT.stand + 0.2);
    trestle(still, p.x, p.y, 0.52, 0.1, !fine);
  }
  // Its tail stands on two posts. Trestles stay clear of the weight and of the bin.
  const foot = seat(feed, 1.2, BELT.stand - BELT.pulley);
  for (const s of [1, -1]) {
    member(fixed, COAT.frame, tubing(0.1), v3(foot.x, 0.02, s * 0.53), v3(foot.x, foot.y, s * 0.53));
    box(fixed, COAT.concrete, 0.4, 0.14, 0.4, foot.x, -0.02, s * 0.53, { r: 0.02 });
  }
  for (const u of [5.8, 12.8, 27.2]) {
    const p = seat(feed, u, BELT.stand + 0.86);
    trestle(fixed, p.x, p.y, 0.62, 0.35 + p.y * 0.07, !fine);
  }

  /* Cement. */
  const [A, B] = PLANT.silos;
  yield;
  const silos = [
    yield* silo(still, group, moving, { x: A.x, z: A.z, label: "CEMENT", number: "1", screw: 0.89, fillPipe: 2.36, ladder: 1.66, bridge: Math.PI, words: 0.26, open, fine, seed: 3, color: "#a5a39b" }),
    yield* silo(still, group, moving, { x: B.x, z: B.z, label: "FLY ASH", number: "2", screw: 0.61, fillPipe: 1.92, bridge: 0, words: 1.31, fine, seed: 8, color: "#c9c5ba" }),
  ] as const;
  yield;
  const screws = [
    yield* screw(still, group, moving, v3(A.x, PLANT.screw.inlet, A.z), v3(0.1, 10.2, -0.4), { open, fine, spout: 0.4 }),
    yield* screw(still, group, moving, v3(B.x, PLANT.screw.inlet, B.z), v3(0.75, 10.2, -0.45), { fine, spout: 0.4 }),
  ] as const;
  yield;
  const cement = cementScale(still, group, moving, 8.4, { fine, open });
  yield;
  const duct = collector(still, PLANT.collector.x, PLANT.collector.z, 0, fine);
  yield;
  const load = yield* tower(still, group, moving, lens, { fine, open: options.open, duct });

  /* Ways up and across. */
  yield;
  const toe = fine ? COAT.safety : undefined;
  const bridge = node(still, A.x, PLANT.silo.top + 0.05, (A.z + B.z) / 2);
  const gap = (A.z - B.z) / 2 - PLANT.silo.r + 0.12;
  gratingDeck(bridge, COAT.galv, 0.76, 2 * gap, v3(), 0, fine);
  for (const s of [1, -1]) {
    member(bridge, COAT.frame, channel(0.15, 0.05, -s), v3(s * 0.4, -0.12, -gap), v3(s * 0.4, -0.12, gap));
    rail(bridge, COAT.safety, [v3(s * 0.4, 0, -gap), v3(s * 0.4, 0, gap)], { h: 1.067, r: 0.021, posts: 2, toe });
  }
  const deck = PLANT.tower.deck;
  stairs(still, COAT.frame, COAT.galv, COAT.safety, v3(-9.0, 0.02, -1.47), v3(-2.62, deck, -1.47), 0.72, { rise: 0.2 });
  for (const [x, y] of [[-5.9, 2.0], [-3.0, 4.05]] as const) {
    for (const s of [1, -1]) member(still, COAT.frame, tubing(0.076), v3(x, 0.02, -1.47 + s * 0.36), v3(x, y, -1.47 + s * 0.36));
    member(still, COAT.frame, tubing(0.05), v3(x, y - 0.03, -1.83), v3(x, y - 0.03, -1.11));
  }

  /* What stands round it. */
  yield;
  const meter = water(still, group, moving, fine);
  yield;
  admixtures(still, lens, fine);
  yield;
  compressor(still, fine);
  yield;
  yield* office(still, glass, lens, room, fine);
  yield;
  if (!options.noWash) washRack(still, lens, fine);
  pole(still, lens, -3.4, 12.6, 8.5, 2.2, fine);
  pole(still, lens, 6.6, -10.6, 8.5, -0.6, fine);
  for (const x of [2.45, -2.45]) for (const z of [2.75, -2.75]) bollard(still, x, z, fine);
  for (const [x, z] of [[-4.6, 5.6], [-4.6, 3.1], [3.1, -6.4], [3.1, -4.1], [7.0, -5.4], [7.0, -9.2]] as const) bollard(still, x, z, fine);
  yield;
  if (fine) {
    // Admixture tubes and the plant's cables in a tray up the belt and the tower.
    const { x, z, w } = PLANT.admix;
    const end = x + w / 2 - 0.12;
    for (let i = 0; i < 4; i++) pipe(still, COAT.sheet, [v3(end, 2.08 + i * 0.028, z + 0.98), v3(end + 0.12 + i * 0.03, 2.08, z + 0.98), v3(end + 0.12 + i * 0.03, 0.04, z + 0.98), v3(end + 0.12 + i * 0.03, 0.04, 2.2), v3(-2.62 - i * 0.03, 0.04, 2.2), v3(-2.62 - i * 0.03, 5.2, 2.2), v3(-2.62, 5.2 + i * 0.03, 0.95), v3(-0.9, 5.5, 0.9 - i * 0.05)], 0.009, { seg: 6, bend: 0.12 });
    const tray = charge.P(2.4, -0.18, 0.72);
    const top = charge.P(13.2, -0.18, 0.72);
    for (const s of [0.06, -0.06]) member(still, COAT.galv, channel(0.06, 0.02, s > 0 ? -1 : 1, 0.003), tray.clone().add(v3(0, 0, s)), top.clone().add(v3(0, 0, s)));
    for (let i = 0; i < 5; i++) pipe(still, COAT.rubber, [tray.clone().add(v3(0, 0.0, -0.04 + i * 0.02)), top.clone().add(v3(0, 0.0, -0.04 + i * 0.02))], 0.008 + (i % 3) * 0.002, { seg: 6 });
    // Control panel at the foot of the tower.
    const panel = node(still, -2.55, 0, -2.45, { ry: -Math.PI / 2 });
    box(panel, COAT.sheet, 0.8, 1.2, 0.3, 0, 1.25, 0, { r: 0.012 });
    for (const s of [1, -1]) member(panel, COAT.galv, tubing(0.05), v3(s * 0.32, 0.02, -0.1), v3(s * 0.32, 1.9, -0.1));
    for (let i = 0; i < 4; i++) pipe(panel, COAT.galv, [v3(-0.24 + i * 0.16, 0.66, 0), v3(-0.24 + i * 0.16, -0.05, 0)], 0.021, { seg: 8 });
  }
  if (!options.bare) {
    yield;
    pit(still, fine);
    yield;
    slab(still);
  }
  yield;

  const baked = yield* bakingFree(still, { mudTop: 2.4, mudBottom: 0.1 });
  yield;
  yield* gathering(baked, !fine);
  yield;
  const panes = yield* bakingFree(glass);
  if (!fine) yield* gathering(panes, true);
  group.add(baked, panes);
  if (fine) {
    if (!options.bare) spill(group, [{ x: -13.2, z: 0.6, r: 2.6, n: 300 }, { x: 0, z: 1.2, r: 3.6, n: 190 }, { x: -16.8, z: 0.4, r: 2.0, n: 220 }, { x: -8, z: 0, r: 3.4, n: 120 }]);
  }
  yield* rigging(group, moving, {}, !fine);
  yield;

  const pose: PlantPose = { ...REST };
  let lit = false;
  const run = (b: BeltState, c: typeof charge) => c.set({ travel: b.travel, speed: Math.max(0.01, b.speed), load: b.load });
  const apply = () => {
    BINS.forEach((_, i) => {
      const level = pose.bins[i] ?? 0;
      bin.fills[i]!(level, (pose.gates[i] ?? 0) > 0 ? 0.55 : 0.25);
      bin.gates[i]!(pose.gates[i] ?? 0);
      bin.pours[i]!(level > 0 ? (pose.gates[i] ?? 0) : 0, pose.drawn[i] ?? 0);
    });
    scale.level(pose.aggregate, pose.aggregateGate > 0 ? 0.6 : 0);
    scale.gate(pose.aggregateGate);
    scale.stream(pose.aggregate > 0.003 ? pose.aggregateGate : 0, pose.aggregateDrawn);
    run(pose.charge, charge);
    run(pose.feed, feed);
    const { load: f } = pose.feed;
    const over = typeof f === "number" ? f : (f[f.length - 1] ?? 0);
    head(pose.turnhead, pose.feed.speed > 0 && over > 0.02 ? 0.4 + 0.6 * Math.sqrt(over) : 0, pose.feed.travel);
    pose.screws.forEach((a, i) => screws[i]!(a));
    pose.valves.forEach((v, i) => silos[i]!.valve(v));
    pose.silos.forEach((v, i) => silos[i]!.level(v));
    cement.valve(pose.cementValve);
    cement.level(pose.cement);
    const { load: l } = pose.charge;
    const last = typeof l === "number" ? l : (l[l.length - 1] ?? 0);
    load.set(pose.sleeve, pose.charge.speed > 0 ? Math.sqrt(Math.max(0, last)) : 0, pose.charge.travel * 1.6);
    meter(pose.water);
  };
  apply();
  return {
    group,
    pose,
    /** Moves the plant's joints. What is left out stays where it was. */
    set(next: Partial<PlantPose>) {
      Object.assign(pose, next);
      apply();
    },
    /** Yard, office and tower lights. */
    lights(on: boolean) {
      if (on === lit) return;
      lit = on;
      lens.set(on, 5);
      room.walls.emissiveIntensity = on ? 0.95 : 0.1;
      room.screens.emissiveIntensity = on ? 1.8 : 0.9;
    },
  };
}
export type Plant = ReturnType<typeof makePlant>;

/* ---------- A batch, for the studio ---------- */

const feedRun = Math.hypot(PLANT.feedBelt.head[0] - PLANT.feedBelt.tail[0], PLANT.feedBelt.head[1] - PLANT.feedBelt.tail[1]) - PLANT.feedBelt.loadAt;
/** Once a minute the feed belt runs empty while the loader is on its way back, seconds. */
export const FILLING = { period: 60, from: 7, to: 59, load: 0.5, lag: feedRun / PLANT.feedBelt.speed } as const;
/** Whether stone lies on the feed belt that comes to its head at a time, and how long the feeder has run by a time. */
const comes = (t: number) => {
  const s = ((t % FILLING.period) + FILLING.period) % FILLING.period;
  return s >= FILLING.from && s < FILLING.to;
};
export const feederRuns = (t: number) => comes(t + FILLING.lag);
export function feederTime(t: number) {
  const s = t + FILLING.lag;
  const n = Math.floor(s / FILLING.period);
  return n * (FILLING.to - FILLING.from) + Math.min(FILLING.to - FILLING.from, Math.max(0, s - n * FILLING.period - FILLING.from));
}

/** A full truck, for scenes that only need a plant at work. */
const FULL = batchOf({ yards: 11, moisture: 5 });
/** The stone starts to run this many seconds into {@link batching}. */
const BEFORE = 60;
const PARTS = 48;
const pose = {
  gates: [0, 0, 0, 0],
  drawn: [0, 0, 0, 0],
  bins: [...REST.bins],
  aggregate: 0,
  aggregateGate: 0,
  aggregateDrawn: 0,
  charge: { travel: 0, speed: 0, load: new Float32Array(PARTS + 1) },
  feed: { travel: 0, speed: 0, load: new Float32Array(73) },
  screws: [0, 0] as [number, number],
  valves: [0, 0] as [number, number],
  cement: 0,
  cementValve: 0,
  sleeve: 0,
  water: 0,
};
const reading = readBatch(FULL, 0);
const RUN = 1.3;
/** Open over a span, taking half a second to move each way. */
const gate = (s: number, from: number, to: number) => Math.min(1, clamp01((s - from) / 0.5), clamp01((to - s) / 0.5));
/**
 * The plant `s` seconds after the gate over the belt opened, for a batch from plant-batch.ts. `clock` keeps the belts
 * running from one batch to the next. The next call writes over what this one returns.
 */
export function atWork(s: number, b: Batch, clock: number): typeof pose {
  readBatch(b, s, reading);
  for (let i = 0; i < 2; i++) {
    const span = i ? b.weigh.sand : b.weigh.stone;
    pose.gates[i] = gate(s, span[0], span[1]);
    pose.drawn[i] = RUN * Math.min(span[1] - span[0], Math.max(0, s - span[0]));
    // The feed belt brings back over the whole round what the gate lets go in some seconds.
    const taken = (i ? b.sand / DENSITY.sand : b.stone / DENSITY.stone) / (VOLUME.bin / 4);
    pose.bins[i] = REST.bins[i]! + taken * (s / b.cycle - share(s, span));
  }
  pose.aggregate = (reading.stone + reading.sand) / BATCH.aggregate;
  pose.aggregateGate = 0.5 * gate(s, b.belt[0], b.belt[1] + 0.5);
  pose.aggregateDrawn = 1.4 * Math.min(s, b.belt[1] + 1);
  const { charge, feed } = pose;
  charge.speed = PLANT.chargeBelt.speed;
  charge.travel = clock * charge.speed;
  // A slug of stone runs up the belt behind the gate and ends when the scale is empty.
  for (let i = 0; i <= PARTS; i++) {
    const left = s - (i / PARTS) * RIDE;
    charge.load[i] = Math.min(1, Math.max(0, left / 0.6)) * Math.min(1, Math.max(0, (b.belt[1] + 0.4 - left) / 1.4)) * BELT_LOAD;
  }
  feed.speed = PLANT.feedBelt.speed;
  feed.travel = clock * feed.speed;
  for (let i = 0; i < 73; i++) feed.load[i] = comes(clock + (1 - i / 72) * FILLING.lag) ? FILLING.load : 0;
  for (let i = 0; i < 2; i++) {
    const span = i ? b.weigh.ash : b.weigh.cement;
    // Whole turns, so that it lies in the next round as it did in this one.
    pose.screws[i] = TAU * Math.round((DRIVE.screw.rpm / 60) * (span[1] - span[0])) * share(s, span);
    pose.valves[i] = gate(s, span[0], span[1]);
  }
  pose.cement = (reading.cement + reading.ash) / BATCH.cement;
  pose.cementValve = 0.4 * gate(s, b.powder[0], b.powder[1]);
  const down = Math.max(1 - clamp01((s - b.done - 0.5) / 4), clamp01((s - b.cycle + 5) / 4));
  pose.sleeve = PLANT.sleeve.high - (PLANT.sleeve.high - PLANT.sleeve.low) * down;
  pose.water = reading.water / 1000;
  return pose;
}
/** Truckload after truckload. The stone runs from second 60, and all of it is in the truck by second 144. */
export function batching(t: number): Partial<PlantPose> {
  const s = t - BEFORE;
  return atWork(s - Math.floor(s / FULL.cycle) * FULL.cycle, FULL, t);
}

export function exhibit(option: string) {
  const t0 = performance.now();
  const plant = makePlant({ detail: option.includes("light") ? "light" : "full", open: option.includes("open"), noWash: option.includes("nowash") });
  console.log("studio: plant built in", Math.round(performance.now() - t0), "ms", JSON.stringify(stats(plant.group)));
  const object = new THREE.Group();
  object.add(plant.group, gravel());
  plant.lights(!option.includes("dark"));
  return { object, at: (t: number) => plant.set(batching(t)), reach: 34, grounded: true };
}
/** Gravel round the slab, for photographs, with a hole where the slab lies. */
export function gravel() {
  const { x0, x1, z0, z1 } = PLANT.slab;
  const s = new THREE.Shape(Array.from({ length: 48 }, (_, i) => new THREE.Vector2(Math.cos((i / 48) * TAU) * 160, Math.sin((i / 48) * TAU) * 160)));
  s.holes.push(new THREE.Path([[x0, -z0], [x0, -12], [-4.6, -12], [-4.6, -z1], [4.6, -z1], [4.6, -12], [x1, -12], [x1, -z0]].map(([x, z]) => new THREE.Vector2(x, z))));
  return ground(s);
}
