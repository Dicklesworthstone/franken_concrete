/**
 * A rear-discharge ready-mix truck of 11 cubic yards. The sizes, the weights and where they were published are in
 * mixer-size.ts. The drum with its fins is in mixer-drum.ts, the concrete in it in mixer-load.ts, what turns it in
 * mixer-drive.ts, the back end in mixer-rear.ts, and the truck under it in chassis.ts and cab.ts.
 *
 * Every joint is a plain node or an InstancedMesh, and what changes its shape is marked DynamicDrawUsage, so that a truck
 * without `cut` can be cloned and its pose copied over (fleet.ts).
 *
 * Metres, kilograms, radians. y is up, +z the front of the truck, +x its left. The origin is on the road, 1.1 m behind
 * the back of the cab.
 */
import * as THREE from "three";
import { mergeGeometries } from "three/addons/utils/BufferGeometryUtils.js";
import { bar, box, cyl, lenses, mats, node, paint, prism, beacon, v3, type V3 } from "./kit";
import { arch, cabinParts, channel, engine, fuelTank, hangers, rails, runningParts, treads } from "./chassis";
import { boosterParts } from "./booster";
import { BOOSTER, DRUM, MIXER } from "./mixer-size";
import { drumParts, LIP, type DrumPaint } from "./mixer-drum";
import { driveParts } from "./mixer-drive";
import { makeLoad, middleOf, resting, type Filled, type Load } from "./mixer-load";
import { makeRollers, rearParts } from "./mixer-rear";
import { FULL, LIGHT, MIDDLE, NEAR, pipe, weld, type Detail } from "./pump-parts";
import { WEAR, WHEEL, bright, chassis, sides, turn } from "./running";
import { atOnce } from "./slowly";
import { still } from "./still";
import { shadeUnder } from "./under";

export { DRUM, MASS, MIXER, VOLUME, CHUTE, DRIVE, levelOf, onAxis, radiusAt } from "./mixer-size";
export { RATIO } from "./mixer-drive";
export { LIP } from "./mixer-drum";

const deg = Math.PI / 180;
const { axleY } = WHEEL;

export interface MixerPose {
  /** Turn of the drum. Growing means mixing: clockwise from behind. Falling brings the load out. */
  drum: number;
  /**
   * Where the drum is sawn through, m from its head. The back end is off then, and the concrete shows. Its own length or
   * more leaves the drum whole. Takes a mixer made with `cut`.
   */
  cut: number;
  /** Concrete in the drum, m³, and how it lies. Without `lies` it is level. */
  load: number;
  lies?: Filled;
  steer: number;
  /** Metres rolled forward. The group itself is not moved. */
  distance: number;
  /** Lifting axle: 0 down, 1 up. */
  pusher: number;
  /** The axle behind the frame of a mixer made with `booster`: 0 up, 1 on the road, and the height of the road under it. */
  booster: number;
  bump: number;
  /** The body on its springs: height over rest, nose down, and left side up. */
  heave: number;
  pitch: number;
  roll: number;
  /** Height of each axle over its place at rest, from the front. */
  hubs: readonly [number, number, number, number];
  swing: number;
  slope: number;
  fold: number;
  extensions: number;
  hopper: number;
  ladder: number;
  driver: boolean;
  lights: boolean;
}
export const TRAVEL: MixerPose = {
  drum: 0, cut: Infinity, load: 0, steer: 0, distance: 0, pusher: 0, booster: 0, bump: 0, heave: 0, pitch: 0, roll: 0, hubs: [0, 0, 0, 0],
  swing: 0, slope: 2 * deg, fold: 0, extensions: 0, hopper: 0, ladder: 0, driver: true, lights: false,
};
/** Backed up and pouring to the left with one loose length hung on. */
const POURING: MixerPose = { ...TRAVEL, swing: 28 * deg, slope: 21 * deg, fold: 1, extensions: 1, ladder: 1, pusher: 1 };

export interface MixerOptions {
  detail?: "full" | "middle" | "near" | "light";
  cab?: string;
  drum?: DrumPaint;
  /** The number its owner has painted on it, for a truck of which there is one in the scene. */
  unit?: string;
  /** Saws a window in the gearbox. */
  gears?: boolean;
  /** Makes the drum so that it can be sawn through. */
  cut?: boolean;
  /** The truck built for a booster axle: a longer frame, the whole body further back, and the axle on its arms behind it. */
  booster?: boolean;
  pose?: Partial<MixerPose>;
}
export interface Mixer {
  group: THREE.Group;
  set(pose: Partial<MixerPose>): void;
  /** Drum, gearbox and rollers alone, in the truck's frame. */
  body: THREE.Group;
  /** The concrete, for a mixer made with `cut`. */
  load?: Load;
  where: {
    /** The end of the chute and the way it points, in the group's frame. */
    mouth: V3;
    along: V3;
    /** The lowest point of the drum's lip, and the middle of the hopper. */
    lip: V3;
    hopper: V3;
  };
}

/** The body leans about this point. */
const ROLL = v3(0, 0.95, -0.6);

export const makeMixer = (options: MixerOptions = {}): Mixer => atOnce(mixerParts(options));
/** The same truck a part at a time, for `slowly`. */
export function* mixerParts(options: MixerOptions = {}): Generator<void, Mixer> {
  const d: Detail = { light: LIGHT, near: NEAR, middle: MIDDLE, full: FULL }[options.detail ?? "full"];
  const look: DrumPaint = options.drum ?? { body: "#ebe9e1", band: "#f0ae14" };
  // Splashes from the wheels dry on the lower half of the cab.
  const cab = paint(options.cab ?? "#ebe9e1", { rough: 0.35, coat: 1, mudAmount: 1.75 });
  const says = { plate: `4${options.unit ?? "08"} FRC`, unit: options.unit };
  const lens = lenses();
  const [group, body, ground] = [new THREE.Group(), new THREE.Group(), new THREE.Group()];
  group.add(ground, body);
  ground.add(shadeUnder(options.booster ? "booster" : "mixer"));
  body.matrixAutoUpdate = false;

  /* Everything that is one with the frame. */
  const [front, parts, panes, works] = [new THREE.Group(), new THREE.Group(), new THREE.Group(), new THREE.Group()];
  yield* cabinParts(front, panes, cab, d, lens, MIXER.cabZ, says);
  yield;
  // What stands on the frame from the front pedestal to the chute keeps its own places, in a frame that lies further back.
  const aft = options.booster ? BOOSTER.back : 0;
  const upper = aft ? node(body, 0, 0, -aft) : body;
  works.position.z = -aft;
  underframe(parts, d, cab, aft);
  yield;
  // Whoever looks at the gears looks closely, however coarse the rest is.
  const near = options.gears ? FULL : d;
  const drive = yield* driveParts(works, upper, near, options.gears ?? false);
  yield;
  front.updateMatrixWorld(true);
  // Whoever drives is colored by the point and comes and goes, so stays a mesh of their own.
  const driver = front.getObjectByName("person");
  if (driver) body.attach(driver);
  body.add(yield* welding([[d, front], [d, parts], [near, works], [d, panes]]));
  yield;
  body.traverse((o) => {
    if (o instanceof THREE.Mesh && (o.material as THREE.Material).transparent) o.castShadow = false;
  });
  const tail = new THREE.Group();
  upper.add(tail);
  const rear = yield* rearParts(tail, d, lens, { frame: "#3c4146", hopper: look.band }, aft ? undefined : says.plate);
  yield;
  const rollers = makeRollers(tail, d);
  yield;

  /* The drum on its axis, and what it holds. */
  const axis = node(upper, 0, DRUM.head[0], DRUM.head[1], { rx: DRUM.tilt });
  const saw = new THREE.Plane();
  const drum = yield* drumParts(d, look, options.cut ? saw : undefined);
  axis.add(drum);
  yield;
  const load = options.cut ? makeLoad(d) : undefined;
  if (load) axis.add(load.group, load.turning);
  yield;

  const [za, zb] = MIXER.driveZ;
  const roll = yield* runningParts(body, ground, d, MIXER, [
    { from: v3(0, 0.88, 1.28), to: v3(0, 0.82, -0.42), axle: [] },
    { from: v3(0, 0.82, -0.5), to: v3(0, axleY + 0.045, za + 0.44), axle: [undefined, 0] },
    { from: v3(0, axleY + 0.02, za - 0.32), to: v3(0, axleY + 0.045, zb + 0.42), axle: [0, 1] },
  ]);
  yield;
  const arms = aft ? yield* boosterParts(body, d, lens, look.band, says.plate) : undefined;
  yield;

  const pose: MixerPose = { ...TRAVEL };
  const where: Mixer["where"] = { mouth: v3(), along: v3(), lip: v3(), hopper: v3() };
  const [lean, back, hold] = [new THREE.Matrix4(), new THREE.Matrix4().makeTranslation(-ROLL.x, -ROLL.y, -ROLL.z), new THREE.Matrix4()];
  const tilt = new THREE.Euler();
  const ride = (x: number, z: number) => pose.heave - (z - ROLL.z) * Math.sin(pose.pitch) + (x - ROLL.x) * Math.sin(pose.roll);
  const run = { steer: 0, distance: 0, pto: 0, pusher: 0, ride, hubs: pose.hubs };
  const set = (change: Partial<MixerPose>) => {
    Object.assign(pose, change);
    lens.set(pose.lights);
    if (driver) driver.visible = pose.driver;
    lean.makeRotationFromEuler(tilt.set(pose.pitch, 0, pose.roll));
    body.matrix.makeTranslation(ROLL.x, ROLL.y + pose.heave, ROLL.z).multiply(lean).multiply(back);
    body.matrixWorldNeedsUpdate = true;
    [run.steer, run.distance, run.pusher, run.hubs] = [pose.steer, pose.distance, pose.pusher, pose.hubs];
    roll(run);
    arms?.({ down: pose.booster, ride, pitch: pose.pitch, bump: pose.bump, distance: pose.distance, swing: 0 });
    drum.rotation.z = pose.drum;
    drive.set(pose.drum);
    rollers(pose.drum);
    if (load) {
      const open = pose.cut < DRUM.length;
      tail.visible = !open;
      load.group.visible = load.turning.visible = open && pose.load > 0.05;
      // Far behind the drum the plane leaves all of it.
      const s = open ? pose.cut : 1e4;
      group.updateWorldMatrix(true, false);
      saw.setFromNormalAndCoplanarPoint(where.lip.set(0, -Math.sin(DRUM.tilt), Math.cos(DRUM.tilt)), where.hopper.set(0, DRUM.head[0] + s * Math.sin(DRUM.tilt), DRUM.head[1] - aft - s * Math.cos(DRUM.tilt)));
      saw.applyMatrix4(hold.multiplyMatrices(group.matrixWorld, body.matrix));
      if (load.group.visible) load.set(pose.load, pose.cut, pose.drum, pose.lies ?? resting(pose.load));
    }
    rear.set(pose);
    const { at, along } = rear.mouth();
    where.mouth.copy(at).setZ(at.z - aft).applyMatrix4(body.matrix);
    where.along.copy(along).transformDirection(body.matrix);
    where.lip.copy(LIP).setZ(LIP.z - aft).applyMatrix4(body.matrix);
    where.hopper.set(0, 3.93, -4.75 - aft).applyMatrix4(body.matrix);
  };
  set(options.pose ?? {});
  return { group, set, body, load, where };
}

/** Welds part trees a few thousand points at a time and joins what is made of the same stuff, so that they are drawn like a single one. */
function* welding(trees: [Detail, THREE.Group][]): Generator<void, THREE.Group> {
  const alike = new Map<THREE.Material, THREE.Mesh[]>();
  for (const [d, tree] of trees) {
    const left: THREE.Mesh[] = [];
    tree.traverse((o) => void (o instanceof THREE.Mesh && left.push(o)));
    while (left.length) {
      const some = new THREE.Group();
      for (let n = 0; left.length && n < 9000; ) {
        const o = left.pop()!;
        n += o.geometry.getAttribute("position").count;
        some.attach(o);
      }
      for (const o of weld(d, some, WEAR).children as THREE.Mesh[]) alike.set(o.material as THREE.Material, [...(alike.get(o.material as THREE.Material) ?? []), o]);
      yield;
    }
  }
  const out = new THREE.Group();
  for (const [first, ...more] of alike.values()) {
    if (more.length) {
      const all = [first!, ...more].map((o) => o.geometry);
      first!.geometry = still(mergeGeometries(all));
      for (const g of all) g.dispose();
      yield;
    }
    out.add(first!);
  }
  return out;
}

/** Frame, subframe, tanks, fenders and the small things along the sides. */
function underframe(g: THREE.Object3D, d: Detail, cab: THREE.Material, aft: number) {
  const at = { ...MIXER, frameEnd: MIXER.frameEnd - aft };
  rails(g, d, at, [[0.35, 0.9, 0.99], [-1.75, 0.83, 0.98], [-3.1, 0.74, 0.92], [-4.6, 0.74, 0.92]]);
  hangers(g, d, at);
  engine(g, d, at, cab);
  const mat = paint("#3c4146", { rough: 0.5, coat: 0.35 });
  const { frameTop: top, frameX: fx, frameEnd } = at;
  // Subframe on a hardwood sill, held down by shear plates and U-bolts.
  for (const s of sides) {
    channel(g, mat, s, fx - 0.005, top + 0.15, 0.13, 0.08, frameEnd + 0.03, 0.95 - aft, 0.008);
    box(g, paint("#6d5437", { rough: 0.9, coat: 0 }), 0.08, 0.02, frameEnd * -1 + 0.9 - aft, s * (fx - 0.045), top + 0.01, (frameEnd + 0.98 - aft) / 2, { r: 0 });
    if (!d.fine) continue;
    for (let z = 0.6 - aft; z > frameEnd + 0.3; z -= 0.92) {
      box(g, mat, 0.012, 0.22, 0.16, s * (fx + 0.012), top - 0.01, z, { r: 0 });
      for (const [dy, dz] of [[0.06, 0.05], [0.06, -0.05], [-0.08, 0.05], [-0.08, -0.05]] as const) cyl(g, bright, 0.012, 0.02, s * (fx + 0.024), top + dy, z + dz, { axis: "x", seg: 6 });
    }
  }
  // Bearing in the middle of the drive line.
  box(g, chassis, 0.5, 0.05, 0.08, 0, 0.93, -0.46, { r: 0 });
  turn(g, chassis, [[0.06, -0.5], [0.085, -0.5], [0.085, -0.42], [0.06, -0.42]], 0, 0.82, 0, { axis: "z", seg: d.seg(24) });
  for (const s of sides) bar(g, chassis, v3(s * 0.08, 0.84, -0.46), v3(s * 0.12, 0.92, -0.46), 0.014, d.seg(8));

  if (aft) {
    // The drum's oil lines and the water line reach along the frame to a body that stands further back.
    for (const s of sides) pipe(g, mats.hose(), d, [v3(s * 0.16, 0.95, 1.2), v3(s * 0.16, 0.96, 0.9), v3(s * 0.16, 0.96, 1.25 - aft), v3(s * 0.16, 0.95, 1.2 - aft)], 0.019, 0, 10);
    pipe(g, paint("#2d5f8d", { rough: 0.45 }), d, [v3(-0.62, 1.1, -0.45), v3(-0.62, 1.16, -0.55), v3(-0.62, 1.16, -0.35 - aft), v3(-0.62, 1.1, -0.45 - aft)], 0.0168, 0.05, 10);
  }
  fuelTank(g, d, -0.5, 0.72);
  waterTank(g, d);

  for (const s of sides) {
    for (const [i, z] of MIXER.driveZ.entries()) arch(g, d, s, z, 0.62, i ? 28 : 18, i ? 168 : 152);
    // Flaps behind the last wheels, with a weight along the bottom.
    box(g, mats.hose(), 0.58, 0.62, 0.012, s * 0.91, 0.62, -4.34, { r: 0 });
    box(g, chassis, 0.62, 0.03, 0.03, s * 0.88, 0.94, -4.33, { r: 0 });
    bar(g, chassis, v3(s * 0.43, 0.9, -4.33), v3(s * 1.18, 0.94, -4.33), 0.018, d.seg(8));
    if (!d.fine) continue;
    box(g, mats.chrome(), 0.57, 0.07, 0.004, s * 0.91, 0.35, -4.349, { r: 0 });
    // Amber marker lamps along the sides, and the fender stays.
    for (const z of [-1.95, -3.12]) bar(g, chassis, v3(s * 0.44, 0.95, z), v3(s * 1.12, 1.1, z), 0.014, 8);
  }
  if (d.fine) beacon(g, chassis, lampAmber, 0.42, 3.03, 1.5, 0.8);
  // Tread plate over the tank, on three brackets, to reach the front of the drum from.
  box(g, bright, 0.4, 0.006, 1.24, -0.88, 1.122, 0.04, { r: 0 });
  if (d.fine) treads(g, -0.69, -1.07, 1.125, -0.56, 0.64);
  for (const z of [-0.5, 0.04, 0.58]) bar(g, chassis, v3(-0.43, 1.05, z), v3(-1.02, 1.105, z), 0.014, d.seg(8));
}
const lampAmber = new THREE.MeshStandardMaterial({ color: "#d88a1a", roughness: 0.15, metalness: 0.2, emissive: "#ffa21a", emissiveIntensity: 0.12 });

/** 127 US gallons for washing down and for the mix, under air pressure, with a sight tube on the end. */
function waterTank(g: THREE.Object3D, d: Detail) {
  const skin = paint("#dcdad2", { rough: 0.4, coat: 0.5 });
  const [x, y, r, a, b] = [-0.86, 0.74, 0.35, -0.6, 0.68];
  turn(g, skin, [[0, a], [r * 0.5, a + 0.012], [r * 0.85, a + 0.045], [r, a + 0.1], [r, b - 0.1], [r * 0.85, b - 0.045], [r * 0.5, b - 0.012], [0, b]], x, y, 0, { axis: "z", seg: d.seg(48), wear: { mud: 0.4, dust: 0.4 } });
  for (const z of [a + 0.25, b - 0.25]) {
    if (d.fine) turn(g, bright, [[r, z - 0.022], [r + 0.005, z - 0.02], [r + 0.005, z + 0.02], [r, z + 0.022]], x, y, 0, { axis: "z", seg: 48 });
    prism(g, chassis, [[-0.44, 0.98], [-0.44, 0.4], [-0.6, 0.37], [-0.545, 0.7], [-0.6, 0.98]], 0.06, "xy", z, { bevel: 0.004 });
  }
  if (!d.fine) return;
  // Sight tube with its two cocks, relief valve, gauge, filler and drain.
  bar(g, new THREE.MeshStandardMaterial({ color: "#9fc3d6", roughness: 0.1, metalness: 0.1 }), v3(-1.02, 0.5, b + 0.02), v3(-1.02, 0.98, b + 0.02), 0.009, 12);
  for (const yy of [0.5, 0.98]) {
    cyl(g, bright, 0.014, 0.05, -1.02, yy, b - 0.005, { axis: "z", seg: 10 });
    box(g, bright, 0.03, 0.03, 0.03, -1.02, yy, b + 0.02, { r: 0.003 });
  }
  turn(g, bright, [[0.016, 0], [0.016, 0.04], [0.024, 0.05], [0.024, 0.08], [0.01, 0.1], [0, 0.1]], -0.72, 1.07, 0.3, { seg: 16 });
  cyl(g, chassis, 0.032, 0.02, -0.86, 0.9, b + 0.008, { axis: "z", seg: 24 });
  cyl(g, paint("#f2f2ee"), 0.028, 0.004, -0.86, 0.9, b + 0.02, { axis: "z", seg: 24 });
  cyl(g, bright, 0.055, 0.05, -0.98, 1.075, -0.1, { seg: 24, rz: 0.36 });
  pipe(g, paint("#2d5f8d", { rough: 0.45 }), d, [v3(-0.72, 0.42, a + 0.05), v3(-0.62, 0.42, a - 0.02), v3(-0.62, 1.1, a - 0.02), v3(-0.62, 1.1, -0.45)], 0.0168, 0.05, 10);
}

/* ---------- For the studio ---------- */

export function exhibit(option: string, renderer?: THREE.WebGLRenderer) {
  const has = (word: string) => option.includes(word);
  if (renderer) renderer.localClippingEnabled = true;
  const mixer = makeMixer({ unit: "27", detail: has("light") ? "light" : has("near") ? "near" : has("middle") ? "middle" : "full", gears: has("gears"), cut: has("cut"), booster: has("booster"), pose: has("pour") ? POURING : TRAVEL });
  if (has("down")) mixer.set({ booster: 1 });
  if (has("cut")) mixer.set({ cut: middleOf(8.41).at });
  if (has("loaded")) mixer.set({ load: 8.41, lies: resting(8.41, 0.3) });
  if (has("tip")) mixer.set({ hopper: 1 });
  if (has("night")) mixer.set({ lights: true });
  if (has("drum")) for (const o of [...mixer.group.children]) if (o !== mixer.body) o.removeFromParent();
  return {
    object: mixer.group,
    reach: 8,
    at(t: number) {
      const turnOf = ((has("pour") ? -8 : 4) / 60) * 2 * Math.PI * t;
      mixer.set({ drum: turnOf });
      if (has("drive")) mixer.set({ distance: 3 * t, steer: 0.4 * Math.sin(t * 0.5) });
      if (has("bump")) mixer.set({ hubs: [0.05, 0, 0.06, -0.02], pitch: 0.02, roll: 0.02, heave: -0.02 });
      if (has("swing")) mixer.set({ booster: 0.5 - 0.5 * Math.cos(t) });
    },
  };
}


