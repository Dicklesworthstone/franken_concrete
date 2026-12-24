/**
 * One jobsite for every scene that shows it: a building going up, the pump that places its fourth deck, the tower crane
 * that feeds the core's next lift, and the crew.
 *
 * Metres, y up, the ground at y = 0 and the building's middle over the origin, its 24 m along x. The STREET lies on the +z
 * side and runs along x. The pump stands in its near lane at z = 14.4 with its nose to -x, so its legs need z = 10.3 to
 * 18.5 and x = -4.2 to 9. Its hopper opens to +x: a mixer drives in from there and backs up along the same lane, towards -x,
 * until its own origin is at `PLACES.truck`. Keep x = 9 to 45, z = 12.5 to 16.5 clear for that. The crane stands behind the
 * core at z = -14. Its bucket is filled on the ground at `PICK.bucket`, east of the building, and bars are taken from
 * `PICK.rebar`.
 *
 * Motion belongs to whoever has the physics: hand `set` what the workers report. Without that everything stands at a
 * plain pose. What steers the workers is here too, as plain functions: `reachFor`, `HANDS` and `liftAt`.
 */
import * as THREE from "three";
import type { BoomGauges, BoomHands, CraneGauges, CraneLoad, Hook } from "../client/physics";
import { DECK, WALK, buildingInSteps, frontAt, hoseAt, runAt, type Building } from "./building";
import { LIFT } from "./building-lift";
import { mats } from "./building-steel";
import { CRANE, LOAD, REEVE, craneInSteps, type Crane } from "./crane";
import { fusing } from "./fuse";
import { restless, type Restless, shadowOnly } from "./gather";
import { texturesInSteps, v3, type V3 } from "./kit";
import { BOOM, CELL, RATES, WORKING, boomShape, pumpInSteps, pumping, raised, toSlopes, type BoomAngles, type Pump, type PumpPose } from "./pump";
import { atOnce } from "./slowly";
import { crewInSteps, type Crew } from "./standing-crew";

const TAU = Math.PI * 2;
const deg = Math.PI / 180;

export interface Place {
  x: number;
  z: number;
  /** Turn about y: 0 faces +z. */
  yaw: number;
}
export const PLACES = {
  pump: { x: 0, z: 14.4, yaw: -TAU / 4 },
  crane: { x: 0, z: -14, yaw: 0 },
  /** A mixer backed up to the pump, its chute straight back at `CHUTE_SLOPE` with nothing folded out. */
  truck: { x: 14.75, z: 14.4, yaw: TAU / 4 },
} as const satisfies Record<string, Place>;
/** Shallow, for a chute that has to clear the hopper's lip. */
export const CHUTE_SLOPE = 11 * deg;
/** The crane's foundation stands a little proud of the ground. */
const FOOT = 0.12;

/* ---------- The pump ---------- */

/** What the boom's worker is made from, next to pump-boom.ts. The line from the rams to the first pin is measured on the model. */
export const BOOM_MAKE = { rates: RATES.joints, ram: CELL.bore, stroke: CELL.stroke, before: 12 } as const;
/** Fresh pump mix in the line. Strokes a minute and slump, mm, are the operator's and the mix's. */
export const HANDS: Omit<BoomHands, "joints"> = { strokes: 11, full: true, density: 2350, slump: 125 };

export interface Reach {
  /** How the loaded boom stands. */
  boom: BoomAngles;
  /** What its joints are set to for that, higher by what its load bends it. */
  joints: BoomAngles;
  slew: number;
  /** Where the hose passes through someone's hands, in the pump's frame, and in the building's. */
  held: V3;
  hands: V3;
}
/** Hands over the deck, and the tip of the boom over the hands: a 3 m hose with 0.65 m of it hanging below them. */
const [HELD, TIP] = [1.0, 2.62];
/** The guard rail that the boom reaches over, and how far to stay above it. */
const RAIL = { z: 10.25, y: WALK + 1.6, clear: 0.9 } as const;
const to = new THREE.Matrix4().makeRotationY(-PLACES.pump.yaw).multiply(new THREE.Matrix4().makeTranslation(-PLACES.pump.x, 0, -PLACES.pump.z));
const RISE = 0.04;
/** Concrete in the line, kg/m. */
const INSIDE = HANDS.density * Math.PI * (BOOM.pipe.bore / 2) ** 2;

const known = new Map<number, Reach>();
/** The pose that brings the hose to `building.hose()` at a share of the pour. */
export function reachFor(poured: number): Reach {
  const key = Math.round(poured * 4000);
  const was = known.get(key);
  if (was) return was;
  const [x, , z] = hoseAt(key / 4000).at;
  const hands = v3(x, DECK + HELD, z);
  const reach = reachTo(hands);
  if (known.size > 500) known.clear();
  known.set(key, reach);
  return reach;
}
/** The same for hands anywhere on the deck. */
function reachTo(hands: V3): Reach {
  const held = hands.clone().applyMatrix4(to);
  const away = Math.hypot(held.x, held.z);
  // At the end of its reach the hose is drawn out by hand, a little lower and up to 1.2 m.
  const drawn = THREE.MathUtils.smoothstep(away, 21, 25.5);
  const slopes = arch(away - 1.2 * drawn, hands.y + TIP - 0.32 * drawn - RISE, (away * (PLACES.pump.z - RAIL.z)) / (PLACES.pump.z - hands.z));
  return { boom: toSlopes(slopes), joints: raised(slopes, INSIDE), slew: Math.atan2(-held.x, -held.z), held, hands };
}

const [px, py] = BOOM.pivot;
const L = BOOM.length;
/**
 * Slopes of the four sections that put the tip at (r, y), over a rail at `edge`. Two are searched for and the other two
 * follow, elbow up. Of all that fit, an operator likes an even arch with the last section hanging steeply.
 */
function arch(r: number, y: number, edge: number): [number, number, number, number] {
  const last = L[2] + L[3] - 0.02;
  const over = RAIL.y + RAIL.clear;
  const shape = (a1: number, a2: number) => {
    const [x2, y2] = [px + L[0] * Math.cos(a1) + L[1] * Math.cos(a2), py + L[0] * Math.sin(a1) + L[1] * Math.sin(a2)];
    const [dx, dy] = [r - x2, y - y2];
    const d = Math.hypot(dx, dy);
    const c = Math.min(last, Math.max(1, d));
    const a3 = Math.atan2(dy, dx) + Math.acos((L[2] ** 2 + c * c - L[3] ** 2) / (2 * L[2] * c));
    const a4 = Math.atan2(y - y2 - L[2] * Math.sin(a3), r - x2 - L[2] * Math.cos(a3));
    return { a: [a1, a2, a3, a4] as [number, number, number, number], off: Math.abs(d - c) };
  };
  const cost = (a1: number, a2: number) => {
    const { a, off } = shape(a1, a2);
    let bad = 60 * off * off;
    // The height at which the boom passes the rail.
    let [x, h] = [px, py];
    a.forEach((s, i) => {
      const [nx, nh] = [x + L[i]! * Math.cos(s), h + L[i]! * Math.sin(s)];
      if ((x - edge) * (nx - edge) <= 0 && nx !== x) bad += 6 * Math.max(0, over - (h + ((nh - h) * (edge - x)) / (nx - x))) ** 2;
      [x, h] = [nx, nh];
    });
    toSlopes(a).forEach((q, i) => (bad += 40 * (Math.max(0, BOOM.min[i]! + 0.05 - q) + Math.max(0, q - BOOM.max[i]! + 0.02)) ** 2));
    return bad + (a[0] - 80 * deg) ** 2 + (a[0] - a[1] - 34 * deg) ** 2 + (a[1] - a[2] - 42 * deg) ** 2 + 0.7 * (a[3] + 64 * deg) ** 2;
  };
  let [p, q] = [84 * deg, 58 * deg];
  let best = cost(p, q);
  for (let step = 8 * deg; step > 2e-5; step *= 0.5)
    for (let tries = 0, moved = true; moved && tries < 12; tries++) {
      moved = false;
      for (const [i, j] of [[1, 0], [-1, 0], [0, 1], [0, -1], [0.7, 0.7], [-0.7, -0.7], [0.7, -0.7], [-0.7, 0.7]] as const) {
        const c = cost(p + i * step, q + j * step);
        if (c >= best) continue;
        [best, p, q, moved] = [c, p + i * step, q + j * step, true];
      }
    }
  return shape(p, q).a;
}

/* ---------- The crane ---------- */

const SHEAVES = CRANE.jibY - REEVE.trolleyDrop + FOOT;
/** Where the hook has to be for its saddle to hang at a point of the site. */
export function hookAt(x: number, y: number, z: number): Hook {
  const [dx, dz] = [x - PLACES.crane.x, z - PLACES.crane.z];
  return { slew: Math.atan2(dx, dz), reach: Math.max(CRANE.reachMin, Math.hypot(dx, dz)), hoist: Math.min(CRANE.hoistMax, Math.max(CRANE.hoistMin, SHEAVES - y)) };
}
/** Where loads are taken up: the bucket behind the mixer that fills it, and the bars in the yard. */
export const PICK = { bucket: { x: 21.5, z: -3.2 }, rebar: { x: 19.5, z: -9.5 } } as const;
/** The mixer that fills the bucket stands with its rear to it. */
export const FEEDER: Place = { x: PICK.bucket.x, z: PICK.bucket.z + 6.25, yaw: 0 };
/** Saddle height while travelling: loads pass over everything but the crane itself. */
const TRAVEL = 27.4;

export type Hung = "bucket" | "rebar";
/** Where the load is set down for a share of the pour: at the core wall away from the boom, or on the bars ahead of the pour. */
function dropFor(hung: Hung, poured: number): V3 {
  if (hung === "bucket") {
    const [x, z] = LIFT.hoppers[hoseAt(poured).at[0] > 0 ? 0 : 1]!;
    return v3(x, LIFT.rim + 0.5 + LOAD.bucket.height, z);
  }
  const free = frontAt(runAt(poured), 6) < 1.5;
  return free ? v3(7.6, DECK + 0.1 + LOAD.rebar.drop, 4.6) : v3(9.4, DECK + 3, -6.4);
}

export interface Lift {
  /** What the crane's worker is told. */
  goal: Hook;
  load: CraneLoad;
  /** Height of what is under the load. */
  ground: number;
  /** For the drawing: how far the bucket's gate is open, and how full it is. */
  gate: number;
  fill: number;
  /** Seconds since concrete began to run into the bucket, or out of it, while it does. */
  filling: boolean;
  step: "pick" | "carry" | "lower" | "place" | "return" | "down";
}
/** Seconds for each part of a lift. They leave the crane's own speeds (hoist 0.6 to 1.6 m/s, 0.8 rpm of slew) some time to settle. */
const STEPS = { pick: 26, carry: 78, lower: 16, place: 18, return: 50, down: 30 } as const;
export const CYCLE = Object.values(STEPS).reduce((a, b) => a + b, 0);
/** When each part begins. */
export const START = Object.fromEntries(Object.keys(STEPS).map((k, i) => [k, Object.values(STEPS).slice(0, i).reduce((a, b) => a + b, 0)])) as Record<Lift["step"], number>;
/** One lift after another, `t` seconds in. */
export function liftAt(t: number, hung: Hung, poured: number): Lift {
  const s = ((t % CYCLE) + CYCLE) % CYCLE;
  const step = (Object.keys(STEPS) as Lift["step"][]).findLast((k) => s >= START[k])!;
  const into = (s - START[step]) / STEPS[step];
  const drop = dropFor(hung, poured);
  const pick = PICK[hung];
  const rest = hung === "bucket" ? LOAD.bucket.height - 0.06 : LOAD.rebar.drop + 0.15;
  const goal =
    step === "carry" ? hookAt(drop.x, TRAVEL, drop.z)
    : step === "lower" || step === "place" ? hookAt(drop.x, drop.y, drop.z)
    : step === "return" ? hookAt(pick.x, TRAVEL, pick.z)
    : hookAt(pick.x, rest, pick.z);
  // The bucket takes a cubic yard, 0.76 of its cubic metre.
  const YARD = 0.765;
  const fill = step === "pick" ? YARD * THREE.MathUtils.clamp((into - 0.15) / 0.7, 0, 1) : step === "carry" || step === "lower" ? YARD : step === "place" ? YARD * (1 - THREE.MathUtils.clamp((into - 0.08) / 0.8, 0, 1)) : 0;
  const gate = step === "place" ? Math.min(1, into / 0.06, (1 - into) / 0.06) : 0;
  const full = step === "pick" || step === "carry" || step === "lower" || (step === "place" && into < 0.4);
  return {
    goal, gate, fill, step,
    load: hung === "bucket" ? fill : full ? "rebar" : "nothing",
    ground: step === "pick" || step === "down" ? 0 : hung === "bucket" ? LIFT.rim : DECK,
    filling: hung === "bucket" && step === "pick" && into > 0.13 && into < 0.87,
  };
}

/* ---------- All of it ---------- */

export interface JobsitePose {
  /** Share of the deck's concrete that is in place, 0 to 1. */
  poured: number;
  /** What the boom's worker reports. Without it the boom stands stiff at `reachFor(poured)`. */
  boom?: BoomGauges;
  /** Which way the boom points, for a scene that turns it at the hydraulics' own rate. */
  slew?: number;
  /** Turns of the pump, for a scene without the boom's worker. */
  turns?: number;
  /** What the crane's worker reports, with the bucket's gate and fill from `liftAt`. */
  crane?: Pick<CraneGauges, "slew" | "reach" | "hoist" | "swingOut" | "swingSide" | "turn">;
  hung?: Hung | "none";
  gate?: number;
  fill?: number;
  /** Lets the crew walk to their new places, for a scene that calls `step`. */
  walk?: boolean;
}
export interface Jobsite {
  group: THREE.Group;
  building: Building;
  crane: Crane;
  pump: Pump;
  places: typeof PLACES;
  /** On a site made with `closer`: shows the finer crew and bars on the deck, and the finer pump. */
  near(deck: boolean, pump: boolean): void;
  set(pose: Partial<JobsitePose>): void;
  /** The crew goes on working for `dt` seconds. */
  step(dt: number): void;
  /** What moves and bends in all of it, for `gathering`. */
  restless(): Restless;
  /** Where concrete leaves the end hose, and where the bucket's gate is, in the site's frame. The next call writes over them. */
  outlets(): { hose: V3; bucket: V3 };
}

/** Swaps a coarse machine's parts for one mesh to each part that `shake` moves. What bends keeps its own mesh, and so does all of `whole`. */
function* lighten(root: THREE.Object3D, shake: () => void, rest: () => void, least: number, grain: number, whole: readonly THREE.Object3D[] = []): Generator<void> {
  const { moving, bending } = restless(root, shake, rest);
  const size = (o: THREE.Object3D) => new THREE.Box3().setFromObject(o).getSize(v3());
  for (const o of [...moving]) if (size(o).length() < 2 * least) moving.delete(o);
  // Small things that bend or spin, such as sheaves and hydraulic hoses, are left out from this far away.
  for (const o of [...bending]) {
    const { x, y, z } = size(o);
    if (Math.max(x, y, z) > 1.8) continue;
    o.removeFromParent();
    bending.delete(o);
  }
  for (const w of whole) w.traverse((o) => void bending.add(o));
  yield* fusing(root, moving, grain, { keep: bending });
}

export interface JobsiteOptions {
  detail?: "full" | "light";
  crew?: boolean;
  /** For a scene with near and far views: a coarse crew where the site is fine, and what `near` asks for where it is coarse. */
  closer?: boolean;
  /** Saws the pump's hopper open. */
  open?: boolean;
}
export const makeJobsite = (o?: JobsiteOptions): Jobsite => atOnce(jobsiteInSteps(o));
/** The same in short steps, for `slowly`. */
export function* jobsiteInSteps({ detail = "full", crew: staffed = true, closer = false, open = false }: JobsiteOptions = {}): Generator<void, Jobsite> {
  yield* texturesInSteps();
  const light = detail === "light";
  const group = new THREE.Group();
  const building = yield* buildingInSteps({ detail });
  yield;
  const pumpOf = function* (d: "full" | "light") {
    const made = yield* pumpInSteps({ detail: d, open, pose: { ...WORKING, jacks: [0.2, 0.2, 0.2, 0.2] } });
    made.group.position.set(PLACES.pump.x, 0, PLACES.pump.z);
    made.group.rotation.y = PLACES.pump.yaw;
    return made;
  };
  const usual = yield* pumpOf(detail);
  yield;
  let pump = usual;
  /** The pump and the mats of a coarse site as they look from near by. */
  const close: { pump?: Pump; mats?: THREE.Group } = {};
  const skins = new Map<THREE.Mesh, THREE.Material>();
  const crane = yield* craneInSteps({ detail });
  const crews: Crew[] = [];
  if (staffed) for (const d of closer && !light ? (["full", "light"] as const) : [detail]) crews.push(yield* crewInSteps({ detail: d }, building.stands()));
  let crew = crews.at(-1);
  yield;
  crane.group.position.set(PLACES.crane.x, FOOT, PLACES.crane.z);
  if (light) {
    const mid = { ...WORKING, jacks: [0.2, 0.2, 0.2, 0.2] } as Partial<PumpPose>;
    yield* lighten(pump.group, () => pump.set({ boom: toSlopes([60 * deg, 30 * deg, 5 * deg, -40 * deg]), slew: 1, held: v3(6, 2, -14) }), () => pump.set({ ...mid, held: null }), 1.2, 0.03);
    // What hangs on the hook takes turns, and the bucket opens and empties, so it must not become part of the hook.
    yield* lighten(crane.group, () => crane.set(SHAKEN), () => crane.set(PLAIN), 0.6, 0.03, crane.loads);
    yield* fusing(building.group, new Set(), 0.02, { keep: new Set(building.live) });
  }
  group.add(building.group, pump.group, crane.group);
  if (closer && light) {
    const fine = (close.pump = yield* pumpOf("full"));
    yield;
    const bars = (close.mats = new THREE.Group());
    yield* mats(bars, false, true);
    yield;
    // The coarse pump goes on throwing the shadow for it, at a twentieth of the cost.
    fine.group.traverse((o) => void (o.castShadow = false));
    usual.group.traverse((o) => void (o instanceof THREE.Mesh && skins.set(o, o.material)));
    fine.group.visible = bars.visible = false;
    group.add(fine.group, bars);
  }
  for (const c of crews) {
    c.group.visible = c === crew;
    group.add(c.group);
  }
  group.updateMatrixWorld(true);

  const pose: JobsitePose = { poured: 0.62 };
  const inPump = to;
  let drawn = -1;
  const set = (change: Partial<JobsitePose>) => {
    Object.assign(pose, change);
    // Half a litre in a thousand is less than anyone can see, and the slab takes some milliseconds to lay.
    if (Math.abs(pose.poured - drawn) > 0.0004 || (pose.poured !== drawn && (pose.poured === 1 || !pose.poured))) {
      drawn = pose.poured;
      building.set({ poured: drawn });
      crew?.set(building.stands(), !pose.walk);
    }
    const reach = reachFor(pose.poured);
    const angles = pose.boom ? toSlopes(pose.boom.slopes as unknown as BoomAngles) : reach.boom;
    const slew = pose.slew ?? reach.slew;
    const hands = (crew?.hands() ?? reach.hands).clone().applyMatrix4(inPump);
    // The hose is let go when the boom has carried its upper end out of reach.
    const [r, y] = boomShape(angles).pins[4]!;
    const tip = v3(-Math.sin(slew) * r, y + RISE, -Math.cos(slew) * r);
    const near = tip.distanceTo(hands) < 2.93 && tip.y > hands.y + 1;
    const stance = { boom: angles, slew, held: near ? hands : null, ...pumping(pose.boom?.turns ?? pose.turns ?? 0.3) };
    usual.set(stance);
    if (pump !== usual) pump.set(stance);
    if (pose.hung) crane.carry(pose.hung);
    crane.set({ ...(pose.crane ?? PLAIN), gate: pose.gate ?? 0, fill: pose.fill ?? 0.765 });
  };
  set({});
  const out = { hose: v3(), bucket: v3() };
  return {
    group, building, crane, places: PLACES, set,
    get pump() {
      return pump;
    },
    near(deck, hopper) {
      const next = deck ? crews[0] : crews.at(-1);
      if (next !== crew) {
        crew = next;
        for (const c of crews) c.group.visible = c === crew;
        crew?.set(building.stands(), true);
      }
      pump = (hopper && close.pump) || usual;
      for (const [mesh, skin] of skins) shadowOnly(mesh, pump === usual ? skin : undefined);
      if (close.pump) close.pump.group.visible = pump !== usual;
      if (close.mats) close.mats.visible = deck;
      set({});
    },
    step: (dt) => crew?.step(dt),
    restless() {
      const found = [
        restless(pump.group, () => pump.set({ boom: toSlopes([60 * deg, 30 * deg, 5 * deg, -40 * deg]), slew: 1, held: v3(6, 2, -14), ...pumping(0.7) }), () => set({})),
        restless(crane.group, () => {
          crane.carry("rebar");
          crane.set({ ...SHAKEN, gate: 0.7, fill: 0.4 });
        }, () => {
          crane.carry("bucket");
          set({});
        }),
      ];
      const [moving, bending] = [new Set(found.flatMap((f) => [...f.moving])), new Set(found.flatMap((f) => [...f.bending]))];
      for (const o of [...building.live, ...crews.map((c) => c.group)]) o.traverse((part) => void bending.add(part));
      // It has to be able to go out of sight as a whole.
      if (closer && light) moving.add(usual.group);
      return { moving, bending };
    },
    outlets() {
      out.hose.copy(pump.where.hose.at(-1)!).applyAxisAngle(UP, PLACES.pump.yaw).add(pump.group.position);
      crane.outlet(out.bucket).add(crane.group.position);
      return out;
    },
  };
}
const UP = v3(0, 1, 0);
/** The crane when nothing moves it: a full bucket on its way over the deck. */
const PLAIN = { ...hookAt(9.5, 24.5, -4), swingOut: 0, swingSide: 0, turn: 0.4 };
const SHAKEN = { slew: 1, reach: 31, hoist: 14, swingOut: 0.4, swingSide: 0.3, turn: 2 };

/** For src/studio.ts. `option` may hold `light`, `empty` (no crew), `rebar` and `poured=`. */
export function exhibit(option: string) {
  const site = makeJobsite({ detail: option.includes("light") ? "light" : "full", crew: !option.includes("empty") });
  const poured = Number(/poured=([\d.]+)/.exec(option)?.[1] ?? 0.62);
  const hung: Hung = option.includes("rebar") ? "rebar" : "bucket";
  site.set({ poured, hung });
  let was = 0;
  return {
    object: site.group,
    reach: 26,
    at(t: number) {
      site.set({ poured: poured + t * 1e-4, turns: (t * HANDS.strokes) / 60 / 2, walk: true });
      site.step(t - was);
      was = t;
    },
  };
}
