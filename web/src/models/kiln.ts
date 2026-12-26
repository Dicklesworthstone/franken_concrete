/**
 * A dry-process cement kiln, 4.8 x 72 m on three supports, with its drive, seals, burner and flame, and the cutaway that
 * shows bricks, coating, bed and fire. kiln-dims.ts holds the sources, dimensions, ratios and masses.
 *
 * `makeKiln` builds the kiln alone, or only its hot end (`from`), whole or sawn open (`open`). `makeKilnLine` adds the
 * preheater tower and the cooler in the frame they share: x = 0 half way along the kiln, ground at y = 0, clinker moving
 * towards +x, the viewer on the +z side.
 */
import * as THREE from "three";
import { paint, rng } from "./kit";
import { MAX_GRAINS, makeBed, type GrainSlice } from "./kiln-bed";
import { makeBurner } from "./kiln-burner";
import { STEPS, makeHeat } from "./kiln-heat";
import { CREEP, CUT, GEAR_R, KILN, KILN_INERTIA, KILN_MASS, RATIO, RING_LIFT, TILT, axisY, bedHalfAngle, insideRadius, lineX } from "./kiln-dims";
import { FAST_Z, GIRTH, PINION, PINION_AT, PINION_Y, PINION_Z, makeDriveStand, makeFastShaft, makeGirthGear, makePinion, toothSteel } from "./kiln-drive";
import { makeFlame } from "./kiln-flame";
import { makeLining } from "./kiln-lining";
import { THRUST_X, makeRings, makeTube } from "./kiln-shell";
import { makeSeals } from "./kiln-seals";
import { PIER_TOP, makeDriveDeck, makePiers, makeRollers, makeStands } from "./kiln-support";
import { planetPhase } from "./gears";
import { coolerAt, makeCooler, type CoolerPose } from "./cooler";
import { flapsAt, makePreheater, makeTertiary, TOWER, type PreheaterPose } from "./preheater";
import { coarse, fromAfar, plain, settle } from "./kiln-parts";
import { atOnce } from "./slowly";

export { CREEP, CUT, GEAR_R, KILN, KILN_INERTIA, KILN_MASS, RATIO, TILT, axisY, bedHalfAngle, insideRadius, lineX };
export { BED_C } from "./kiln-heat";
export { MAX_GRAINS };

export interface KilnPose {
  /** Turn of the shell, radians. The viewer's side goes down. Rings, rollers, pinion and motor follow by RATIO. */
  turn: number;
  /** Turn a ring has slipped behind the shell on top of its steady creep, radians. */
  slip: number;
  /** How far the thrust roller has pushed the kiln uphill, metres, 0 to KILN.thrust.stroke. */
  float: number;
  /** Length of the flame, metres. */
  flame: number;
  /** Brightness of the flame, 0 out to 1 at full fire. */
  fire: number;
  /** How far the flame's gas has travelled, metres. */
  gas: number;
  /** Heat of bed and lining, 0 cold to 1 at the temperatures given. */
  heat: number;
  /** Share of the bore the still bed fills. */
  feed: number;
  /** How far the burner is drawn back on its rails, metres. */
  burner: number;
}
export interface KilnOptions {
  /** Saw away the near side of the hot end. */
  open?: boolean;
  /** Build only from here to the discharge, metres from the feed end. */
  from?: number;
  /** Stand it on stubs of its piers this deep, with the ground at their feet, instead of on the full piers. */
  short?: number;
  detail?: "full" | "light";
  /** The same for what turns and carries it, which a phone can have in full while the bed and the shell are light. */
  machinery?: "full" | "light";
}
export interface Kiln {
  group: THREE.Group;
  /** Moves with the slope: x from the feed end, y square to the axis, z to the viewer. Grain positions are in this frame. */
  frame: THREE.Group;
  set(pose: Partial<KilnPose>): void;
  /** Bed temperature along the kiln, °C, at any number of even steps from the feed end to the discharge. */
  setHeat(celsius: ArrayLike<number>): void;
  /** Strength of all glow: 1 suits daylight. */
  setGlow(strength: number): void;
  /** The shell as a heat camera sees it: how strongly, 0 to 1, and its temperatures as for `setHeat`, 0 where unknown. */
  setScan(strength: number, celsius?: ArrayLike<number>): void;
  /** Shows a slice of the bed as grains, and the still bed where there are none. No arguments bring the still bed back. */
  setGrains(slice?: GrainSlice): void;
}

/** Rolled bright by the contact, with dull bands where graphite sticks. */
const tread = plain(new THREE.MeshStandardMaterial({ color: "#a9a6a0", metalness: 0.72, roughness: 0.36, name: "tread" }));
const forging = plain(paint("#5d534a", { rough: 0.7, coat: 0, metal: 0.45 }));

export const makeKiln = (options: KilnOptions = {}): Kiln => atOnce(kilnInSteps(options));
/** The same kiln a part at a time, for `slowly`. */
export function* kilnInSteps(options: KilnOptions): Generator<void, Kiln> {
  const parts = build(options);
  for (;;) {
    // Something else may be built between two parts, so the setting for detail holds for one part only.
    const part = coarse(options.detail === "light", () => parts.next());
    if (part.done) return part.value;
    yield;
  }
}
function* build(options: KilnOptions): Generator<void, Kiln> {
  const open = options.open ?? false;
  const from = options.from ?? 0;
  const light = options.detail === "light";
  const plainly = (options.machinery ?? options.detail) === "light";
  const machine = <T>(make: () => T) => coarse(plainly, make);
  const short = options.short;
  const group = new THREE.Group();
  const frame = new THREE.Group();
  const heat = makeHeat();
  group.add(frame);

  const spinning = new THREE.Group();
  const tube = makeTube(heat, { open, from, light });
  spinning.add(tube.turning);
  yield;
  if (open || from > 0) {
    const lining = makeLining(heat, { open, from, light });
    spinning.add(lining.turning);
    frame.add(lining.still);
    yield;
  }
  frame.add(spinning, tube.still);

  const rings = machine(() => makeRings(tread, forging, from, plainly));
  rings.position.y = RING_LIFT;
  frame.add(rings);
  yield;
  const rollers = machine(() => makeRollers(tread, forging, from, plainly));
  frame.add(rollers.near, rollers.far, rollers.thrust, rollers.carriage);
  yield;
  // All that stands still is baked together, the sloping and the plumb parts alike.
  const [still, sloping] = [new THREE.Group(), new THREE.Group()];
  sloping.rotation.z = -TILT;
  sloping.position.set(KILN.feedX, axisY(0), 0);
  const stands = { from, light: plainly, short, fans: open ? -1 : 1 } as const;
  sloping.add(machine(() => makeStands(stands)));
  yield;
  still.add(sloping, machine(() => makePiers(stands)));
  yield;

  const drive = from < KILN.gear.x - 2;
  const [pinion, fast] = [new THREE.Group(), new THREE.Group()];
  if (drive) {
    const gear = machine(() => makeGirthGear(toothSteel, plainly));
    spinning.add(gear);
    yield;
    pinion.add(machine(() => makePinion(toothSteel, plainly)));
    pinion.position.set(KILN.gear.x, PINION_Y, PINION_Z);
    fast.add(machine(() => makeFastShaft(plainly)));
    fast.position.set(KILN.gear.x, PINION_Y, FAST_Z);
    frame.add(pinion, fast);
    yield;
    sloping.add(machine(() => makeDriveStand(plainly)));
    if (short === undefined) still.add(machine(() => makeDriveDeck(plainly)));
    yield;
  }
  sloping.add(machine(() => makeSeals({ from, open, light: plainly, hood: short === undefined })));
  yield;

  const bed = makeBed(heat, { open, from, light });
  if (open || from > 0) frame.add(bed.group);
  yield;
  const burner = makeBurner(heat, { open, light });
  frame.add(burner.group, burner.hose);
  sloping.add(burner.still);
  yield;
  group.add(settle(still, { mudTop: 1.6, mudBottom: 0, mud: 0.5, dust: 0.7 }));
  const flame = makeFlame(light);
  if (open || from > 0) frame.add(flame.mesh);

  // Put the frame on the slope. A short stand brings the ground up to the stubs.
  frame.rotation.z = -TILT;
  frame.position.set(KILN.feedX, axisY(0), 0);
  if (short !== undefined) {
    const x = KILN.rings[2];
    const y = axisY(x) + PIER_TOP * Math.cos(TILT) - short;
    group.children.forEach((c) => (c.position.y -= y));
  }

  const pose: KilnPose = { turn: 0, slip: 0, float: 0, flame: KILN.flame.length, fire: 1, gas: 0, heat: 1, feed: KILN.fill, burner: 0 };
  const floats = [spinning, rings, tube.still, bed.group];
  const mesh0 = planetPhase(GIRTH.teeth, PINION.teeth, PINION_AT, 0);
  const set = (next: Partial<KilnPose>) => {
    Object.assign(pose, next);
    const { turn } = pose;
    spinning.rotation.x = turn;
    heat.uSpin.value = turn;
    const ring = turn * RATIO.ring - pose.slip;
    rings.rotation.x = ring;
    const roll = ring * (RATIO.roller / RATIO.ring);
    rollers.near.rotation.x = roll;
    rollers.far.rotation.x = roll;
    rollers.thrust.rotation.y = ring * (RATIO.thrust / RATIO.ring);
    pinion.rotation.x = mesh0 + turn * RATIO.pinion;
    fast.rotation.x = turn * RATIO.motor;
    for (const f of floats) f.position.x = -pose.float;
    rollers.thrust.position.x = rollers.carriage.position.x = KILN.rings[KILN.thrust.ring] + THRUST_X - pose.float;
    heat.uHeat.value = pose.heat;
    heat.uFlame.value.set(KILN.burner.tip + pose.burner, Math.max(0.5, pose.flame), pose.fire * Math.min(1, pose.flame / 6), pose.gas);
    flame.set({ tip: KILN.burner.tip + pose.burner - 0.02, length: pose.flame, strength: pose.fire, gas: pose.gas });
    bed.setFill(pose.feed);
    burner.draw(pose.burner);
  };
  set({});

  return {
    group,
    frame,
    set,
    setHeat(celsius) {
      const n = celsius.length - 1;
      for (let i = 0; i < STEPS; i++) {
        const t = (i / (STEPS - 1)) * n;
        const k = Math.min(n - 1, Math.floor(t));
        heat.uT.value[i] = n < 1 ? celsius[0]! : celsius[k]! + (celsius[k + 1]! - celsius[k]!) * (t - k);
      }
    },
    setGlow(strength) {
      heat.uGlow.value = strength;
    },
    setScan(strength, celsius) {
      heat.uScan.value = strength;
      if (celsius) for (let i = 0; i < STEPS; i++) heat.uShell.value[i] = celsius[Math.round((i / (STEPS - 1)) * (celsius.length - 1))]!;
    },
    setGrains: bed.setGrains,
  };
}

/* ---------- The whole line ---------- */

/** Every part of the line in one pose: see KilnPose, PreheaterPose and CoolerPose for the fields. */
export type LinePose = KilnPose & PreheaterPose & CoolerPose;
export interface KilnLine extends Omit<Kiln, "set"> {
  set(pose: Partial<LinePose>): void;
}
/** Preheater, kiln and cooler in one frame. `open` takes the near side off all three. */
export function makeKilnLine(options: Pick<KilnOptions, "open" | "detail"> = {}): KilnLine {
  const [kiln, tower, cooler] = fromAfar(() => [makeKiln(options), makePreheater(options), makeCooler(options)] as const);
  const air = coarse(options.detail === "light", () => settle(makeTertiary(), { mudTop: 1.4, mudBottom: 0, mud: 0.5, dust: 0.8 }));
  const group = new THREE.Group();
  group.add(kiln.group, tower.group, cooler.group, air);
  return {
    ...kiln,
    group,
    set(pose) {
      kiln.set(pose);
      tower.set(pose);
      cooler.set(pose);
    },
    setGlow(strength) {
      kiln.setGlow(strength);
      cooler.setGlow(strength);
    },
  };
}
/** The line `t` seconds in at full output: 3.6 turns a minute, and flame gas at 12 m/s. */
export const lineAt = (t: number): Partial<LinePose> => ({ turn: (t * 3.6 * Math.PI) / 30, gas: t * 12, flaps: flapsAt(t), fan: (t * TOWER.fan.rpm * Math.PI) / 30, ...coolerAt(t) });

/** A made-up packing of nodules at rest in the last metres of the bed, to look at `setGrains` without the engine. */
function trialGrains(): GrainSlice {
  const r = rng(31);
  const [at, size]: [number[], number[]] = [[], []];
  const [half, lean] = [bedHalfAngle(KILN.fill), Math.PI + KILN.repose];
  const step = 0.105;
  const [radius, long] = [2.05, 1.5];
  for (let x = 0.05; x < long; x += step * 0.87)
    for (let y = -2.1; y < 0.5; y += step) for (let z = -2.1; z < 1; z += step) {
      const s = 0.036 + 0.024 * r();
      const [py, pz] = [y + (r() - 0.5) * 0.07, z + (r() - 0.5) * 0.07];
      if (Math.hypot(py, pz) > radius - s || py * Math.cos(lean) + pz * Math.sin(lean) < radius * Math.cos(half) || size.length >= MAX_GRAINS) continue;
      at.push(x + (r() - 0.5) * 0.05, py, pz);
      size.push(s);
    }
  return { places: new Float32Array(at), radii: new Float32Array(size), radius, long, from: CUT.from, to: KILN.length };
}

/** The studio's ways of looking: "line" for the whole plant, "open", "hot" for the discharge end alone, "grains", "light". */
export function exhibit(option: string) {
  const has = (word: string) => option.includes(word);
  const share = (name: string, other: number) => Number(new RegExp(`${name}=(-?[\\d.]+)`).exec(option)?.[1] ?? other);
  const hot = has("hot");
  if (has("line")) {
    const line = makeKilnLine({ open: has("open"), detail: has("light") ? "light" : "full" });
    line.setGlow(share("glow", 1));
    return { object: line.group, reach: 92, at: (t: number) => line.set(lineAt(t)) };
  }
  const k = makeKiln({ open: has("open"), from: hot ? 46 : 0, short: hot ? 1.2 : undefined, detail: has("light") ? "light" : "full" });
  if (hot) k.group.position.x = -lineX(60);
  if (has("grains")) k.setGrains(trialGrains());
  k.setGlow(share("glow", 1));
  return {
    object: k.group,
    reach: hot ? 16 : 44,
    at: (t: number) => k.set({ ...lineAt(t), fire: share("fire", 1), heat: share("heat", 1), burner: share("burner", 0), feed: share("feed", KILN.fill) }),
  };
}
