/**
 * A flat-top tower crane with a 50 m jib that lifts 2.45 t at the tip on two falls. No maker's name or badge.
 *
 * It keeps the published size of a Potain MDT 139 with its 1.6 m mast (Manitowoc data sheet, EN 14439:2025 C50-D50):
 * mast sections of 5.00 and 3.33 m, jib sections of 10, 5, 10 and five of 5 m, chords 2.27 m over the mast, 16.61 m of
 * tail, 12.7 t of ballast in two slabs of 3.6 t and five of 1.1 t, and the masses in CRANE_MASS. As on that machine the
 * hoist winch sits at the foot of the jib and not on the counter-jib. The slewing ring is a Liebherr KUD01255 (module 10,
 * 138 outside teeth, 42 M20 bolts in each ring). The sheets give no rope, drum or reducer sizes: those follow ordinary
 * practice (12 mm rope over sheaves of 27 diameters, a drum that holds the sheet's 305 m, and three planetary stages that
 * bring a 1,400 rpm motor down to the sheet's 0.8 rpm). The sheet lets the hook in to 2.7 m; here the trolley meets the
 * cab at 3.62 m.
 *
 * Metres, kilograms, radians. y is up, the slewing axis stands over the origin on the foundation's face, and the jib
 * points along +z at slew 0, turning towards +x.
 */
import * as THREE from "three";
import { cyl, lenses, node, v3, type Lenses, type V3, type Wear } from "./kit";
import { cabin } from "./crane-cab";
import { counterJib, pivot, reducers, ringSupport } from "./crane-head";
import { HOIST_HALF, LATCH_AT, LUFF_HALF, ROLLERS, blockBody, drumBody, hookBody, latch, sheave, sheaveMat, spokes, trolleyFrame, winches } from "./crane-hoist";
import { jib } from "./crane-jib";
import { makeBucket, makeRebarLoad } from "./crane-load";
import { base, cage, feet, headMast, mastSection, pinSteel, slate } from "./crane-mast";
import { CRANE, CRANE_MASS, LOAD, REEVE, TROLLEY } from "./crane-size";
import { Rope, TAU, between, bolt, drumPlace, drumRadius, drumTurns, ropeMat, round, wound, wrap, type Leg, type Wheel, type XY } from "./crane-steel";
import { welding } from "./crane-weld";
import { atOnce } from "./slowly";

export { CRANE, CRANE_MASS, JIB, LOAD, REEVE, SLEW, TROLLEY } from "./crane-size";

export type Load = "none" | "bucket" | "rebar";
export interface CranePose {
  /** Radians round the mast, from +z towards +x. */
  slew: number;
  /** Metres from the slewing axis to the trolley's middle. */
  reach: number;
  /** Metres of hook below the trolley's sheaves with taut rope and no swing. It sets how much rope is off the drum. */
  hoist: number;
  /** How far the hook hangs from under the trolley, metres: out along the jib, and across it towards the jib's +x. */
  swingOut: number;
  swingSide: number;
  /** Turn of the hook and its load on the swivel, radians. */
  turn: number;
  /** Bucket gate, shut 0 to open 1, and the share of a cubic metre in the bucket. */
  gate: number;
  fill: number;
}

const C = CRANE.chordY;
/** Height of the trolley's sheaves over the top of the mast. */
const SHEAVES = C - REEVE.trolleyDrop;
const G = 9.81;

/** Everything the hoist rope does in one pose. (a, b) are along the jib and above the top of the mast. */
export interface Reeving {
  /** Turns of rope on the drum, and rope off it. */
  turns: number;
  paid: number;
  /** The hook's depth below the trolley's sheaves along the leaning falls, once sag has taken its share of rope. */
  depth: number;
  /** Lean of the falls across the jib, and of the block along it. */
  across: number;
  along: number;
  /** Pull in the rope, newtons. */
  pull: number;
  wheels: Wheel[];
  legs: Leg[];
  /** Rope from each wheel's middle to the rope's end on the jib nose. */
  after: number[];
  /** Droop at the middle of each leg. */
  sag: number[];
}

/** Kilograms on the falls. */
const loadMass = (load: Load, fill: number) =>
  CRANE_MASS.hook + (load === "bucket" ? CRANE_MASS.bucket + fill * CRANE_MASS.concrete : load === "rebar" ? CRANE_MASS.rebar + CRANE_MASS.chains : 0);

/** The rope from drum to nose: drum, load-measuring sheave, foot sheave, trolley, block, block, trolley, end. */
function run(reach: number, depth: number, out: number, drumR: number): { wheels: Wheel[]; legs: Leg[]; along: number } {
  const r = REEVE.sheave;
  const along = -Math.atan2(out, depth);
  const [sa, ca] = [Math.sin(along), Math.cos(along)];
  // The block's axles stand over the hook along the falls' lean.
  const [ba, bb] = [reach + out + sa * CRANE.hookDrop, SHEAVES - depth + ca * CRANE.hookDrop];
  const h = REEVE.blockHalf;
  const w = (a: number, b: number, radius: number, turn: 1 | -1): Wheel => ({ a, b, r: radius, turn });
  const wheels = [
    w(REEVE.drumAt[0], C + REEVE.drumAt[1], drumR, 1),
    w(REEVE.limiter[0], C + REEVE.limiter[1], r, 1),
    w(REEVE.foot[0], C + REEVE.foot[1], r, -1),
    w(reach + REEVE.trolleyHalf, SHEAVES, r, 1),
    w(ba + ca * h, bb - sa * h, r, 1),
    w(ba - ca * h, bb + sa * h, r, 1),
    w(reach - REEVE.trolleyHalf, SHEAVES, r, 1),
    w(REEVE.becket[0], C + REEVE.becket[1], 0, 1),
  ];
  return { wheels, legs: wheels.slice(1).map((q, i) => between(wheels[i]!, q)), along };
}
const lengthOf = ({ wheels, legs }: { wheels: Wheel[]; legs: Leg[] }) =>
  legs.reduce((s, l) => s + l.length, 0) + legs.slice(1).reduce((s, l, i) => s + wrap(wheels[i + 1]!, legs[i]!.angle, l.angle) * wheels[i + 1]!.r, 0);

/** Solves the hoist rope for a pose. The rope off the drum is fixed by `hoist`; swing and sag then find the hook's depth. */
function reeve(p: Pick<CranePose, "reach" | "hoist" | "swingOut" | "swingSide">, mass: number): Reeving {
  let turns = drumTurns(REEVE.drum, 60);
  let paid = 0;
  for (let i = 0; i < 3; i++) {
    paid = lengthOf(run(p.reach, p.hoist, 0, drumRadius(REEVE.drum, turns)));
    turns = drumTurns(REEVE.drum, REEVE.length - paid);
  }
  const drumR = drumRadius(REEVE.drum, turns);
  const pull = ((mass + REEVE.linear * p.hoist) * G) / REEVE.falls;
  let depth = p.hoist;
  let state = run(p.reach, depth, p.swingOut, drumR);
  let sag: number[] = [];
  for (let i = 0; i < 5; i++) {
    // A shallow catenary under its own weight: droop wL²/8T, and w²L³/24T² more rope than the straight line.
    const level = state.legs.map((l) => (Math.abs(Math.cos(l.angle)) > 0.5 ? l.length : 0));
    sag = level.map((L) => (REEVE.linear * G * L * L) / (8 * pull));
    const slack = level.reduce((s, L) => s + ((REEVE.linear * G) ** 2 * L ** 3) / (24 * pull * pull), 0);
    depth += (paid - slack - lengthOf(state)) / REEVE.falls;
    state = run(p.reach, depth, p.swingOut, drumR);
  }
  const after = new Array<number>(state.wheels.length).fill(0);
  for (let i = state.legs.length - 1; i >= 0; i--) {
    const w = state.wheels[i + 1]!;
    const on = i + 1 < state.legs.length ? wrap(w, state.legs[i]!.angle, state.legs[i + 1]!.angle) * w.r : 0;
    after[i] = after[i + 1]! + state.legs[i]!.length + on;
  }
  return { ...state, turns, paid, depth, across: Math.asin(Math.max(-1, Math.min(1, p.swingSide / depth))), pull, after, sag };
}

export interface Make {
  /** `light` keeps the outline and every motion in few triangles, for wide shots. */
  detail?: "full" | "light";
  load?: Load;
  /** Cuts the slewing reducers' housings away. */
  insides?: boolean;
  /** Leaves out the climbing cage. */
  cage?: boolean;
}
export interface Crane {
  group: THREE.Group;
  lights: Lenses;
  set(pose: Partial<CranePose>): void;
  /** Hangs another load on the hook. */
  carry(load: Load): void;
  /** The bucket and the bars, of which `carry` shows one. */
  loads: readonly THREE.Object3D[];
  /** The hook's saddle and the bucket's outlet in the crane's own frame, as last posed. */
  hook(to?: V3): V3;
  outlet(to?: V3): V3;
  /** The rope as last posed. */
  rope(): Reeving;
}

const ALOFT: Wear = { mudTop: -90, mudBottom: -91, mud: 0, dust: 0.55, under: 0.2 };

export const makeCrane = (o?: Make): Crane => atOnce(craneInSteps(o));
/** The same in short steps, for `slowly`. */
export function* craneInSteps({ detail = "full", load = "bucket", insides = false, cage: caged = true }: Make = {}): Generator<void, Crane> {
  const fine = detail === "full";
  const group = new THREE.Group();
  const lights = lenses();

  /* What stands still. */
  const still = new THREE.Group();
  still.add(feet(fine), base(fine));
  yield;
  if (caged) still.add(cage(fine));
  const short = mastSection(CRANE.shortSection, 2, fine);
  short.position.y = CRANE.feet;
  yield;
  const topmost = headMast(fine);
  topmost.position.y = CRANE.mastTop - CRANE.headMast;
  yield;
  const support = ringSupport(fine);
  support.position.y = CRANE.mastTop;
  still.add(short, topmost, support);
  const from = CRANE.feet + CRANE.shortSection;
  group.add(yield* welding(still, { mudTop: 2.4, mudBottom: 0.1, mud: 0.6, dust: 0.55, under: 0.2 }));
  const one = yield* welding(mastSection(CRANE.section, 4, fine), ALOFT);
  for (const part of [...one.children] as THREE.Mesh[]) {
    const m = new THREE.InstancedMesh(part.geometry, part.material, CRANE.sections);
    for (let i = 0; i < CRANE.sections; i++) m.setMatrixAt(i, new THREE.Matrix4().setPosition(0, from + i * CRANE.section, 0));
    m.castShadow = m.receiveShadow = true;
    group.add(m);
  }

  /* What slews. */
  const upper = node(group, 0, CRANE.mastTop, 0);
  const [solid, glass] = [new THREE.Group(), new THREE.Group()];
  yield;
  solid.add(pivot(fine, insides));
  yield;
  solid.add(jib(fine, lights));
  yield;
  solid.add(counterJib(fine, lights));
  yield;
  winches(solid, fine);
  yield;
  const driver = yield* cabin(solid, glass, fine);
  if (driver) upper.add(driver);
  yield;
  upper.add(yield* welding(solid, ALOFT));
  if (fine) {
    const panes = yield* welding(glass, ALOFT);
    panes.traverse((o) => ((o.castShadow = false), (o.renderOrder = 2)));
    upper.add(panes);
  }
  yield;
  const slewing = reducers(upper, fine, insides);
  yield;

  // Drums, with the rope wound on them.
  const hoistDrum = node(upper, 0, C + REEVE.drumAt[1], REEVE.drumAt[0]);
  hoistDrum.add(yield* welding(drumBody(HOIST_HALF, REEVE.drum.r, 0.31, REEVE.rope, fine), ALOFT));
  const [steps, sectors] = fine ? [18, 4] : [6, 1];
  const full = drumTurns(REEVE.drum, REEVE.length);
  const coil = wound(REEVE.drum, full, 0, steps, sectors);
  const onDrum = new THREE.Mesh(coil.geometry, ropeMat());
  onDrum.castShadow = false;
  hoistDrum.add(onDrum);
  const luffDrum = node(upper, 0, C + TROLLEY.drumAt[1], TROLLEY.drumAt[0]);
  luffDrum.add(yield* welding(drumBody(LUFF_HALF, TROLLEY.drum.r, 0.165, TROLLEY.rope, fine), ALOFT));
  yield;
  const lay = wound(TROLLEY.drum, TROLLEY.drum.turns - 0.02, 0, fine ? 14 : 6, fine ? 3 : 1);
  const halves = [0, 1].map(() => {
    const g = new THREE.BufferGeometry();
    for (const [name, a] of Object.entries(lay.geometry.attributes)) g.setAttribute(name, a);
    g.setIndex(lay.geometry.index);
    const m = new THREE.Mesh(g, ropeMat());
    luffDrum.add(m);
    return g;
  });
  // Brake disc on the hoist motor's shaft.
  const disc = node(upper, -(HOIST_HALF + 0.42), C + REEVE.drumAt[1], REEVE.drumAt[0] + 0.34);
  if (fine) {
    const d = new THREE.Group();
    cyl(d, pinSteel, 0.12, 0.014, 0, 0, 0, { axis: "x", seg: 30 });
    for (let i = 0; i < 6; i++) bolt(d, slate(), v3(0, Math.cos((i * TAU) / 6) * 0.05, Math.sin((i * TAU) / 6) * 0.05), v3(1, 0, 0), 0.05, 0.007);
    disc.add(yield* welding(d, ALOFT));
  }

  yield;
  // Sheaves: six for the hoist rope, two for the trolley's.
  const bare = (g: THREE.BufferGeometry) => g.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(g.getAttribute("position").count * 3), 3));
  const wheelsOf = (r: number, rope: number, n: number) => {
    const made: THREE.InstancedMesh[] = [new THREE.InstancedMesh(bare(sheave(r, rope, fine)), sheaveMat(), n)];
    if (fine) made.push(new THREE.InstancedMesh(bare(spokes(r, rope * 0.55)), HOLES, n));
    for (const m of made) {
      m.frustumCulled = false;
      m.castShadow = true;
      upper.add(m);
    }
    return (i: number, at: V3, turnBy: number, lean = 0) => {
      const q = turned.makeRotationZ(lean).multiply(spin.makeRotationX(turnBy)).setPosition(at);
      for (const m of made) {
        m.setMatrixAt(i, q);
        m.instanceMatrix.needsUpdate = true;
      }
    };
  };
  const [turned, spin] = [new THREE.Matrix4(), new THREE.Matrix4()];
  const hoistWheel = wheelsOf(REEVE.sheave, REEVE.rope, 6);
  const luffWheel = wheelsOf(TROLLEY.sheave, TROLLEY.rope, 2);

  yield;
  // Trolley and its rollers.
  const trolley = node(upper, 0, SHEAVES, 20);
  trolley.add(yield* welding(trolleyFrame(fine), ALOFT));
  const roller = new THREE.CylinderGeometry(TROLLEY.roller, TROLLEY.roller, 0.042, fine ? 22 : 6).rotateZ(Math.PI / 2);
  const rollers = new THREE.InstancedMesh(bare(roller), pinSteel, ROLLERS.length);
  rollers.castShadow = true;
  trolley.add(rollers);

  // Ropes.
  const hoistRope = new Rope(upper, REEVE.rope / 2, 170, fine ? 7 : 3);
  const luffRopes = [new Rope(upper, TROLLEY.rope / 2, 24, fine ? 6 : 3), new Rope(upper, TROLLEY.rope / 2, 24, fine ? 6 : 3)];

  // Block, hook and loads.
  const block = node(upper);
  block.add(yield* welding(blockBody(fine), ALOFT));
  const hook = node(block, 0, -0.35, 0);
  hook.add(yield* welding(hookBody(fine), ALOFT));
  const tongue = node(hook, LATCH_AT.x, LATCH_AT.y, LATCH_AT.z);
  if (fine) tongue.add(yield* welding(latch(), ALOFT));
  const saddle = node(hook, 0, -(CRANE.hookDrop - 0.35), 0);
  const bucket = yield* makeBucket(fine);
  yield;
  const steel = yield* makeRebarLoad(fine);
  yield;
  saddle.add(bucket.group, steel);

  const pose: CranePose = { slew: 0, reach: 25, hoist: 8, swingOut: 0, swingSide: 0, turn: 0, gate: 0, fill: 1 };
  let carried = load;
  let state!: Reeving;
  const [q1, q2, m4] = [new THREE.Quaternion(), new THREE.Quaternion(), new THREE.Matrix4()];
  const [axisX, axisZ] = [v3(1, 0, 0), v3(0, 0, 1)];

  /** A point of the rope's plane in the slewing frame. Below the trolley's sheaves the plane leans with the falls. */
  const lift = ([a, b]: XY, x: number): V3 => {
    const under = SHEAVES - b;
    if (under <= 0 || state.across === 0) return v3(x, b, a);
    return v3(x + under * Math.sin(state.across), SHEAVES - under * Math.cos(state.across), a);
  };
  const apply = () => {
    upper.rotation.y = pose.slew;
    slewing.set(pose.slew);
    trolley.position.z = pose.reach;
    state = reeve(pose, loadMass(carried, pose.fill));

    /* Hoist rope. Each wheel's plane stands a little to one side, so that falls and leads pass each other. */
    const { wheels, legs } = state;
    const s = REEVE.trolleySide;
    const side = [drumPlace(REEVE.drum, state.turns), 0, 0, s, 0, 0, -s, -s];
    const path: V3[] = [];
    legs.forEach((l, i) => {
      if (i) for (const p of round(wheels[i]!, legs[i - 1]!.angle, l.angle, fine ? 0.24 : 0.8)) path.push(lift(p, side[i]!));
      const [p, q] = [lift(l.from, side[i]!), lift(l.to, side[i + 1]!)];
      path.push(p);
      const droop = state.sag[i]!;
      const n = droop > 0.004 ? 14 : 0;
      for (let k = 1; k < n; k++) {
        const f = k / n;
        const at = p.clone().lerp(q, f);
        at.y -= 4 * droop * f * (1 - f);
        path.push(at);
      }
      path.push(q);
    });
    hoistRope.lay(path, -state.paid);
    hoistDrum.rotation.x = -state.turns * TAU - legs[0]!.angle;
    disc.rotation.x = state.turns * TAU * REEVE.gear;
    const deep = Math.max(0, Math.floor(state.turns - 2 * REEVE.drum.turns));
    coil.geometry.setDrawRange(deep * coil.perTurn, Math.ceil((state.turns - deep) * steps) * sectors * 6);
    for (let i = 0; i < 6; i++) {
      const w = wheels[i + 1]!;
      hoistWheel(i, lift([w.a, w.b], side[i + 1]!), (w.turn * state.after[i + 1]!) / w.r, i === 3 || i === 4 ? state.across : 0);
    }

    /* Block and hook lean with the falls. */
    const [b1, b2] = [wheels[4]!, wheels[5]!];
    block.position.copy(lift([(b1.a + b2.a) / 2, (b1.b + b2.b) / 2], 0));
    block.quaternion.copy(q1.setFromAxisAngle(axisZ, state.across)).multiply(q2.setFromAxisAngle(axisX, state.along));
    hook.rotation.y = pose.turn;
    bucket.group.visible = carried === "bucket";
    steel.visible = carried === "rebar";
    bucket.set(pose.gate, pose.fill);

    /* Trolley, its rollers and its rope. */
    ROLLERS.forEach(([x, z], i) => {
      m4.makeRotationX(pose.reach / TROLLEY.roller).setPosition(x, REEVE.trolleyDrop + CRANE.chordSize / 2 + TROLLEY.roller, z);
      rollers.setMatrixAt(i, m4);
    });
    rollers.instanceMatrix.needsUpdate = true;
    const drumR = TROLLEY.drum.r;
    const wind = (pose.reach - CRANE.reachMin) / (TAU * drumR);
    const n = 5 + wind;
    luffDrum.rotation.x = -n * TAU;
    const per = lay.perTurn / (fine ? 14 : 6);
    const stepsT = fine ? 14 : 6;
    halves[0]!.setDrawRange(0, Math.ceil(n * stepsT) * per);
    const second = Math.floor((n + 2) * stepsT);
    halves[1]!.setDrawRange(second * per, Infinity);
    const drum = (turn: 1 | -1): Wheel => ({ a: TROLLEY.drumAt[0], b: C + TROLLEY.drumAt[1], r: drumR, turn });
    ([[1, TROLLEY.tip, n], [-1, TROLLEY.foot, n + 2]] as const).forEach(([dir, at, held], i) => {
      const w: Wheel = { a: at[0], b: C + at[1], r: TROLLEY.sheave, turn: dir };
      const lug: Wheel = { a: pose.reach + dir * TROLLEY.lug, b: SHEAVES + REEVE.trolleyDrop - 0.12, r: 0, turn: 1 };
      const [out, back] = [between(drum(dir), w), between(w, lug)];
      const x = TROLLEY.side;
      const line = [v3(drumPlace(TROLLEY.drum, held), out.from[1], out.from[0]), v3(x, out.to[1], out.to[0])];
      for (const p of round(w, out.angle, back.angle, fine ? 0.35 : 1)) line.push(v3(x, p[1], p[0]));
      line.push(v3(x, back.from[1], back.from[0]), v3(x, back.to[1], back.to[0]));
      luffRopes[i]!.lay(line, dir * pose.reach);
      luffWheel(i, v3(x, w.b, w.a), -pose.reach / w.r);
    });
  };
  apply();
  const local = (o: THREE.Object3D, to: V3) => {
    group.updateMatrixWorld(true);
    return group.worldToLocal(o.localToWorld(to));
  };
  return {
    group,
    lights,
    set(p) {
      Object.assign(pose, p);
      pose.reach = Math.min(CRANE.reachMax, Math.max(CRANE.reachMin, pose.reach));
      pose.hoist = Math.min(CRANE.hoistMax, Math.max(CRANE.hoistMin, pose.hoist));
      apply();
    },
    carry(next) {
      carried = next;
      apply();
    },
    loads: [bucket.group, steel],
    hook: (to = v3()) => local(saddle, to.set(0, 0, 0)),
    outlet: (to = v3()) => local(saddle, to.set(0, -LOAD.bucket.height, 0)),
    rope: () => state,
  };
}
const HOLES = new THREE.MeshStandardMaterial({ name: "holes", color: "#16181a", roughness: 0.9 });

/** For src/studio.ts. `option` may hold `light`, `inside`, `rebar`, `none`, and numbers as `slew=`, `reach=`, `hoist=`, `out=`, `side=`, `gate=` or `fill=`. */
export function exhibit(option: string) {
  const c = makeCrane({ detail: option.includes("light") ? "light" : "full", insides: option.includes("inside"), load: option.includes("rebar") ? "rebar" : option.includes("none") ? "none" : "bucket" });
  const given = (name: string, or: number) => Number(new RegExp(`${name}=(-?[\\d.]+)`).exec(option)?.[1] ?? or);
  const still = { slew: given("slew", 0), reach: given("reach", 22), hoist: given("hoist", 12), swingOut: given("out", 0), swingSide: given("side", 0), gate: given("gate", 0), fill: given("fill", 1) };
  // The foundation stands a little proud of the ground.
  const site = new THREE.Group();
  c.group.position.y = 0.12;
  site.add(c.group);
  return {
    object: site,
    reach: 34,
    at(t: number) {
      const swing = Math.sqrt(G / still.hoist);
      c.set({
        ...still,
        slew: still.slew + 0.06 * t,
        reach: still.reach + 0.5 * t,
        hoist: still.hoist + 0.6 * t,
        ...(t ? { swingOut: 0.35 * Math.sin(swing * t), swingSide: 0.25 * Math.cos(swing * t) } : {}),
        turn: 0.05 * t,
      });
    },
  };
}
