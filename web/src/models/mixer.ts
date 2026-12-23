/**
 * A rear-discharge ready-mix truck of 11 cubic yards. The sizes, the weights and where they were published are in
 * mixer-size.ts. The drum with its fins is in mixer-drum.ts, what turns it in mixer-drive.ts, the back end in
 * mixer-rear.ts, and the truck under it in chassis.ts and cab.ts.
 *
 * Metres, kilograms, radians. y is up, +z the front of the truck, +x its left. The origin is on the road, 1.1 m behind
 * the back of the cab.
 */
import * as THREE from "three";
import { bar, box, cyl, lenses, mats, node, paint, prism, beacon, v3, type V3 } from "./kit";
import { arch, cabin, channel, engine, fuelTank, hangers, rails, running, treads } from "./chassis";
import { DRUM, MIXER } from "./mixer-size";
import { LIP, makeDrum, makeLoad, sawnShell, type DrumCut, type DrumPaint } from "./mixer-drum";
import { makeDrive } from "./mixer-drive";
import { makeRear, makeRollers } from "./mixer-rear";
import { FULL, LIGHT, pipe, weld, type Detail } from "./pump-parts";
import { WEAR, WHEEL, bright, chassis, sides, turn } from "./running";

export { DRUM, MASS, MIXER, VOLUME, CHUTE, DRIVE, levelOf, onAxis, radiusAt } from "./mixer-size";
export { RATIO } from "./mixer-drive";
export { LIP } from "./mixer-drum";

const deg = Math.PI / 180;
const { axleY } = WHEEL;

export interface MixerPose {
  /** Turn of the drum. Growing means mixing: clockwise from behind. Falling brings the load out. */
  drum: number;
  /** Concrete in the drum, m³, and how far its surface leans up towards the driver's left. */
  load: number;
  climb: number;
  steer: number;
  /** Metres rolled forward. The group itself is not moved. */
  distance: number;
  /** Lifting axle: 0 down, 1 up. */
  pusher: number;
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
  drum: 0, load: 0, climb: 0, steer: 0, distance: 0, pusher: 0, heave: 0, pitch: 0, roll: 0, hubs: [0, 0, 0, 0],
  swing: 0, slope: 2 * deg, fold: 0, extensions: 0, hopper: 0, ladder: 0, driver: true, lights: false,
};
/** Backed up and pouring to the left with one loose length hung on. */
export const POURING: MixerPose = { ...TRAVEL, load: 6, climb: -0.35, swing: 28 * deg, slope: 21 * deg, fold: 1, extensions: 1, ladder: 1, pusher: 1 };

export interface MixerOptions {
  detail?: "full" | "light";
  cab?: string;
  drum?: DrumPaint;
  /** Saws a window in the gearbox. */
  gears?: boolean;
  /** Leaves out what lies on the far side of these planes of the drum. */
  cut?: DrumCut;
  /** Draws only the left half of the load, with a sawn face down the middle. */
  half?: boolean;
  pose?: Partial<MixerPose>;
}
export interface Mixer {
  group: THREE.Group;
  set(pose: Partial<MixerPose>): void;
  /** Drum, gearbox and rollers alone, in the truck's frame. */
  body: THREE.Group;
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

export function makeMixer(options: MixerOptions = {}): Mixer {
  const d: Detail = options.detail === "light" ? LIGHT : FULL;
  const look: DrumPaint = options.drum ?? { body: "#ebe9e1", band: "#f0ae14" };
  const cab = paint(options.cab ?? "#ebe9e1", { rough: 0.35, coat: 1 });
  const lens = lenses();
  const [group, body, ground] = [new THREE.Group(), new THREE.Group(), new THREE.Group()];
  group.add(ground, body);
  body.matrixAutoUpdate = false;

  /* Everything that is one with the frame. */
  const [parts, panes] = [new THREE.Group(), new THREE.Group()];
  cabin(parts, panes, cab, d, lens, MIXER.cabZ);
  underframe(parts, d, cab);
  const drive = makeDrive(parts, body, d, options.gears ?? false);
  parts.updateMatrixWorld(true);
  // Whoever drives is colored by the point and comes and goes, so stays a mesh of their own.
  const driver = parts.getObjectByName("person");
  if (driver) body.attach(driver);
  body.add(weld(d, parts, WEAR));
  if (d.fine) body.add(weld(d, panes, WEAR));
  body.traverse((o) => {
    if (o instanceof THREE.Mesh && (o.material as THREE.Material).transparent) o.castShadow = false;
  });
  const rear = makeRear(body, d, lens, { frame: "#3c4146", hopper: look.band });
  const rollers = makeRollers(body, d);

  /* The drum on its axis, and what it holds. */
  const axis = node(body, 0, DRUM.head[0], DRUM.head[1], { rx: DRUM.tilt });
  const drum = makeDrum(d, look, options.cut);
  axis.add(drum);
  const load = makeLoad(d, options.half);
  axis.add(load.mesh);
  if (options.half) axis.add(sawnShell());

  const [za, zb] = MIXER.driveZ;
  const roll = running(body, ground, d, MIXER, [
    { from: v3(0, 0.88, 1.28), to: v3(0, 0.82, -0.42), axle: [] },
    { from: v3(0, 0.82, -0.5), to: v3(0, axleY + 0.045, za + 0.44), axle: [undefined, 0] },
    { from: v3(0, axleY + 0.02, za - 0.32), to: v3(0, axleY + 0.045, zb + 0.42), axle: [0, 1] },
  ]);

  const pose: MixerPose = { ...TRAVEL };
  const where: Mixer["where"] = { mouth: v3(), along: v3(), lip: v3(), hopper: v3() };
  const lean = new THREE.Matrix4();
  const set = (change: Partial<MixerPose>) => {
    Object.assign(pose, change);
    lens.set(pose.lights);
    if (driver) driver.visible = pose.driver;
    lean.makeRotationFromEuler(new THREE.Euler(pose.pitch, 0, pose.roll));
    body.matrix.makeTranslation(ROLL.x, ROLL.y + pose.heave, ROLL.z).multiply(lean).multiply(new THREE.Matrix4().makeTranslation(-ROLL.x, -ROLL.y, -ROLL.z));
    body.matrixWorldNeedsUpdate = true;
    const ride = (x: number, z: number) => pose.heave - (z - ROLL.z) * Math.sin(pose.pitch) + (x - ROLL.x) * Math.sin(pose.roll);
    roll({ steer: pose.steer, distance: pose.distance, pto: 0, pusher: pose.pusher, ride, hubs: pose.hubs });
    drum.rotation.z = pose.drum;
    drive.set(pose.drum);
    rollers(pose.drum);
    load.set(pose.load, pose.climb);
    rear.set(pose);
    const { at, along } = rear.mouth();
    where.mouth.copy(at).applyMatrix4(body.matrix);
    where.along.copy(along).transformDirection(body.matrix);
    where.lip.copy(LIP).applyMatrix4(body.matrix);
    where.hopper.set(0, 3.93, -4.75).applyMatrix4(body.matrix);
  };
  set(options.pose ?? {});
  return { group, set, body, where };
}

/** Frame, subframe, tanks, fenders and the small things along the sides. */
function underframe(g: THREE.Object3D, d: Detail, cab: THREE.Material) {
  rails(g, d, MIXER, [[0.35, 0.9, 0.99], [-1.75, 0.83, 0.98], [-3.1, 0.74, 0.92], [-4.6, 0.74, 0.92]]);
  hangers(g, d, MIXER);
  engine(g, d, MIXER, cab);
  const mat = paint("#3c4146", { rough: 0.5, coat: 0.35 });
  const { frameTop: top, frameX: fx, frameEnd } = MIXER;
  // Subframe on a hardwood sill, held down by shear plates and U-bolts.
  for (const s of sides) {
    channel(g, mat, s, fx - 0.005, top + 0.15, 0.13, 0.08, frameEnd + 0.03, 0.95, 0.008);
    box(g, paint("#6d5437", { rough: 0.9, coat: 0 }), 0.08, 0.02, frameEnd * -1 + 0.9, s * (fx - 0.045), top + 0.01, (frameEnd + 0.98) / 2, { r: 0 });
    if (!d.fine) continue;
    for (let z = 0.6; z > frameEnd + 0.3; z -= 0.92) {
      box(g, mat, 0.012, 0.22, 0.16, s * (fx + 0.012), top - 0.01, z, { r: 0 });
      for (const [dy, dz] of [[0.06, 0.05], [0.06, -0.05], [-0.08, 0.05], [-0.08, -0.05]] as const) cyl(g, bright, 0.012, 0.02, s * (fx + 0.024), top + dy, z + dz, { axis: "x", seg: 6 });
    }
  }
  // Bearing in the middle of the drive line.
  box(g, chassis, 0.5, 0.05, 0.08, 0, 0.93, -0.46, { r: 0 });
  turn(g, chassis, [[0.06, -0.5], [0.085, -0.5], [0.085, -0.42], [0.06, -0.42]], 0, 0.82, 0, { axis: "z", seg: d.seg(24) });
  for (const s of sides) bar(g, chassis, v3(s * 0.08, 0.84, -0.46), v3(s * 0.12, 0.92, -0.46), 0.014, d.seg(8));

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
  // A cut down the middle of the drum, seen from the right.
  const cut = has("cut") ? { planes: [new THREE.Plane(v3(1, 0, 0), 0)] } : undefined;
  const mixer = makeMixer({ detail: has("light") ? "light" : "full", gears: has("gears"), cut, half: has("cut"), pose: has("pour") ? POURING : TRAVEL });
  if (has("loaded")) mixer.set({ load: 8.41 });
  if (has("tip")) mixer.set({ hopper: 1 });
  if (has("night")) mixer.set({ lights: true });
  if (has("drum")) for (const o of [...mixer.group.children]) if (o !== mixer.body) o.removeFromParent();
  return {
    object: mixer.group,
    reach: 8,
    at(t: number) {
      const turnOf = ((has("pour") ? -8 : 4) / 60) * 2 * Math.PI * t;
      mixer.set({ drum: turnOf, climb: has("still") ? 0 : has("pour") ? -0.35 : 0.3 });
      if (has("drive")) mixer.set({ distance: 3 * t, steer: 0.4 * Math.sin(t * 0.5) });
      if (has("bump")) mixer.set({ hubs: [0.05, 0, 0.06, -0.02], pitch: 0.02, roll: 0.02, heave: -0.02 });
    },
  };
}


