/**
 * The physics behind everything that moves on the site: FrankenSim's solvers, compiled to WebAssembly from web/physics.
 * It is fetched once per thread, by the first scene that needs it. A page without it (a dropped connection) gets
 * `undefined`, and its machines stand still.
 */
import type { PlaneArrays } from "../models/bridge-plane";
import type { RunPose } from "../models/chassis";
import { DRUM, MASS, MIXER, depthAt, heldBelow, levelOf, radiusAt } from "../models/mixer-size";
import { onHidden, page } from "./page";

interface RawTrees {
  hertz(tree: number): number;
  step(dt: number): number;
  free(): void;
}
interface RawDrum {
  side(): number;
  cell(): number;
  stages(): Float64Array;
  turn(rpm: number): void;
  step(seconds: number): number;
  fills(): number;
  flows(): number;
  free(): void;
}
interface RawTruck {
  step(seconds: number, drive: Float64Array): number;
  bump(ahead: number, length: number, height: number, side: number): number;
  free(): void;
}
interface RawBridge {
  mass(): number;
  hertz(): Float64Array;
  settled(): Float64Array;
  step(seconds: number, axles: Float64Array): number;
  rest(axles: Float64Array): number;
  free(): void;
}
interface RawCrane {
  carry(load: number): void;
  send(slew: number, reach: number, hoist: number): void;
  around(windX: number, windZ: number, ground: number): void;
  step(seconds: number, levers: Float64Array): number;
  free(): void;
}
interface RawBoom {
  step(seconds: number, hands: Float64Array): number;
  free(): void;
}
interface RawCone {
  side(): number;
  cell(): number;
  time(): number;
  sunk(): number;
  run(until: number): boolean;
  heights(): number;
  free(): void;
}
interface RawGrains {
  radii(): Float32Array;
  gauges(): Float64Array;
  step(seconds: number, rpm: number): number;
  free(): void;
}
interface Glue {
  default(input: { module_or_path: string | Uint8Array | WebAssembly.Module }): Promise<{ memory: WebAssembly.Memory }>;
  Trees: new (trees: Float64Array, speed10m: number, seed: number) => RawTrees;
  Drum: new (cut: Float64Array) => RawDrum;
  Truck: new (roughness: number, seed: number, start: Float64Array) => RawTruck;
  Bridge: new (nodes: Float64Array, ends: Uint32Array, sections: Float64Array, supports: Uint32Array, deck: Uint32Array, hung: Float64Array, modulus: number, damping: number) => RawBridge;
  Crane: new (slew: number, reach: number, hoist: number, load: number) => RawCrane;
  Boom: new (spec: Float64Array, start: Float64Array) => RawBoom;
  Cone: new (slump: number, viscosity: number, up: number) => RawCone;
  Grains: new (radius: number, length: number, fill: number, smallest: number, largest: number, slope: number, seed: number) => RawGrains;
  flank(teeth: number, module: number, pressure: number, internal: boolean, steps: number): Float64Array;
}

/** Trees swaying in a gusty wind that blows along +x. */
export interface Trees {
  hertz(tree: number): number;
  /** Each tree's tip, along and across the wind, in metres. Read it at once: the next call moves it. */
  step(dt: number): Float32Array;
  free(): void;
}

/** A mixer drum cut square to its axis, and the load in it. SI units, except the slump in millimetres. */
export interface Cut {
  radius: number;
  blade: number;
  lean: number;
  blades: number;
  fill: number;
  slump: number;
  viscosity: number;
  cells: number;
  volume: number;
  tilt: number;
  inertia: number;
}
/** About the drum's axis, kg·m²: its 2,050 kg at 1 m from it, and the motor's rotor through the gears. An assumption. */
const DRUM_INERTIA = 2300;
/** Plastic viscosity of concrete without superplasticizer, Pa·s: `VISCOSITY` in drum.rs, from NISTIR 6094. */
const VISCOSITY = 88.7;
/**
 * The mixer of mixer-size.ts, cut where the middle of its load lies: `slump` in mm, `volume` in m³ (11 cu yd if not said),
 * and cells across, 16 to 72. More cells look better and take longer: the time goes with their square.
 */
export function mixerCut(slump: number, volume = MASS.load / 2350, cells = 64): Cut {
  const level = levelOf(volume);
  const at = heldBelow(level).along;
  const radius = radiusAt(at);
  const up = Math.max(-1, Math.min(1, (level - DRUM.head[0] - at * Math.sin(DRUM.tilt)) / Math.cos(DRUM.tilt) / radius));
  const fill = (Math.acos(-up) + up * Math.sqrt(1 - up * up)) / Math.PI;
  return { radius, blade: depthAt(at), lean: DRUM.fins.lean, blades: DRUM.fins.n, fill, slump, viscosity: VISCOSITY, cells, volume, tilt: DRUM.tilt, inertia: DRUM_INERTIA };
}
export interface DrumGauges {
  /** Turned so far, radians, and how fast now, rad/s. */
  angle: number;
  speed: number;
  /** Torque of the concrete on the drum, N·m, and the oil that answers it, Pa. */
  torque: number;
  pressure: number;
  seconds: number;
  /**
   * How far the middle of the load hangs out to the drum's rising side, m. When the drum mixes that is the driver's left,
   * so a truck's `loadX` is this. When it runs backwards to discharge, `rpm` stays positive and `loadX` is minus this.
   */
  offset: number;
}
export interface Drum {
  /** Cells along a side of the grid, and the side of a cell in metres. */
  readonly side: number;
  readonly cell: number;
  /** Turns of each stage's sun for one turn of its carrier. */
  readonly stages: readonly [number, number, number];
  /** Sets the pump to turn the drum at this many revolutions a minute. */
  turn(rpm: number): void;
  step(seconds: number): DrumGauges;
  /** Share of every cell that concrete fills, row by row from the lowest, in the drum's own frame. Walls read -1. */
  fills(): Float32Array;
  /**
   * Velocity of the concrete against the drum, m/s, along the axes of the drum's own frame: x then y for each cell, in the
   * order of `fills`, and 0 where there is no concrete.
   */
  flows(): Float32Array;
  free(): void;
}

/** What a truck does next. SI units. */
export interface TruckDrive {
  /** Speed to reach by the end of the step. The truck gets there as fast as its tyres allow, 0.6 g at most. */
  speed: number;
  /** Angle of the front wheels, positive to the driver's left, radians. */
  steer: number;
  /** Share of any slowing that the wheel brakes do, 0 to 1. The engine does the rest through the drive axles. */
  braking: number;
  /** Concrete in the drum, kg, and how far to the driver's left of the middle it hangs, m. */
  load: number;
  loadX: number;
  /** The lifting axle: 0 on the road, 1 up. It takes a few seconds to follow. */
  lift: number;
}
/** The road under a truck: ISO 8608 roughness in 1e-6 m³ at 0.1 cycles a metre. 64 is mid class B, 0 a flat floor. */
export interface Road {
  roughness: number;
  seed: number;
}
/** Metres, +y up, +z forward, +x to the driver's left. Poses are measured from the empty truck standing level. */
export interface TruckGauges {
  /** How far the body has moved from where it is drawn. `y` is its heave. */
  x: number;
  y: number;
  z: number;
  /** Turn about +x (nose down) and +z (left side up), radians, about the point at x = y = z = 0. */
  pitch: number;
  roll: number;
  /** Steer, lifting, front drive and rear drive axle: how far the hubs' middle stands above its place at rest, m, and turn about +z. */
  hubs: number[];
  turns: number[];
  /** Load on the road in newtons: left then right end of each axle, in the same order. */
  loads: number[];
  speed: number;
  /** Along the road since the start, m. */
  distance: number;
  seconds: number;
}
/** How far the frame stands above its place at rest over a point, m. `z` is ahead of the truck's origin, `x` to the driver's left. */
export const rideOf = (g: TruckGauges) => (x: number, z: number) => g.y + x * Math.sin(g.roll) - z * Math.sin(g.pitch);
/** What `running` in chassis.ts draws, from a truck and the angle its front wheels are at. */
export function runPose(g: TruckGauges, steer: number, pto = 0): RunPose {
  // `hubs` has the lifting axle's height already. A trace of `pusher` only tells the drawing that its wheels stand still.
  const up = g.loads[2]! + g.loads[3]! === 0 && g.hubs[1]! > 0.25 * MIXER.pusherLift;
  return { steer, distance: g.distance, pto, pusher: up ? 0.021 : 0, ride: rideOf(g), hubs: g.hubs as [number, number, number, number] };
}
/** A smooth hump across the road (or a hole, below zero), m. */
export interface Bump {
  /** How far ahead of the steer axle its middle is. */
  ahead: number;
  length: number;
  height: number;
  under?: "both" | "left" | "right";
}
/** A four-axle mixer on its springs (FrankenSim's `fs-mbd`), over a road that is our own. */
export interface Truck {
  step(seconds: number, drive: TruckDrive): TruckGauges;
  /** Returns where along the road the bump is, on the scale of `distance`. */
  bump(bump: Bump): number;
  free(): void;
}

/** One axle on one plane of a bridge. */
export interface Axle {
  /** Where it stands along the bridge, m, and how fast it goes towards larger x, m/s. */
  x: number;
  speed: number;
  /** How hard it presses on this plane, N. */
  load: number;
}
/** Where a mixer's axles are ahead of its origin, m, in the order of `TruckGauges.loads`. truck.rs has the same as `STEER_Z`, `LIFT_Z` and `DRIVE_Z`. */
export const AXLES = [MIXER.steerZ, MIXER.pusherZ, ...MIXER.driveZ] as const;
/** A mixer's axles on a plane that takes `share` of its weight. `x` is the truck's middle, and it faces +x when `heading` is 1. */
export const axlesOf = (truck: Pick<TruckGauges, "loads" | "speed">, x: number, heading: 1 | -1, share: number): Axle[] =>
  AXLES.map((z, i) => ({ x: x + heading * z, speed: heading * truck.speed, load: share * (truck.loads[2 * i]! + truck.loads[2 * i + 1]!) }));

/** Along (m), up (m) and turn (rad) of each node, and the pull (N, tension positive) and two end moments (N·m) of each member. */
export interface BridgeState<A = Float32Array> {
  moves: A;
  forces: A;
}
/**
 * One plane of a bridge under moving loads. FrankenSim's `fs-solid` settles it under its own weight and finds its modes,
 * and `fs-modal` steps every one of them. The loads are forces: a truck's own mass does not swing with the bridge.
 */
export interface Bridge {
  /** Of this plane, kg. */
  readonly mass: number;
  /** Natural frequencies, rising. */
  readonly hertz: Float64Array;
  /** Under its own weight. What `step` and `rest` give comes on top. */
  readonly settled: BridgeState<Float64Array>;
  /** Rolls the axles on from where they are for `seconds`. Read the answer at once: the next call moves it. */
  step(seconds: number, axles: Axle[]): BridgeState;
  /** At rest under axles that stand still. */
  rest(axles: Axle[]): BridgeState;
  free(): void;
}
/** Damping of steel and composite bridges, prestressed and reinforced concrete: EN 1991-2:2003, table 6.6, 20 m and more. */
export const DAMPING = { steel: 0.005, prestressed: 0.01, reinforced: 0.015 } as const;

/** Slew in radians, reach along the jib and rope below the trolley's sheaves in metres, as in crane.ts. */
export interface Hook {
  slew: number;
  reach: number;
  hoist: number;
}
/** The bare hook, the bundle of bars, or the bucket with this share of its cubic metre. */
export type CraneLoad = "nothing" | "rebar" | number;
export interface CraneHands {
  /** Where the operator is to bring the hook. A new place starts a new move. */
  goal?: Hook;
  /** Or the speeds asked of the three drives: rad/s, and m/s outwards and down. They overrule the goal. */
  levers?: Hook;
  load: CraneLoad;
  /** Wind along +x and +z, m/s. */
  wind: readonly [x: number, z: number];
  /** Height of whatever is under the load, m. */
  ground: number;
}
export interface CraneGauges extends Hook {
  /** Hook below the sheaves along the falls, with their stretch, m. */
  hang: number;
  /** How far the hook hangs from under the trolley, along the jib and across it, m. */
  swingOut: number;
  swingSide: number;
  /** Turn of the load on its swivel, radians. */
  turn: number;
  /** Pull in the rope, and load on the ground under the bucket, N. */
  pull: number;
  footing: number;
  arrived: boolean;
  /** Seconds the load takes to swing there and back at this hoist. */
  period: number;
}
/** A load on the hook of a tower crane (`fs-mbd`). The drives, the operator, the rope's spring and the wind's push are our own. */
export interface Crane {
  step(seconds: number, hands: CraneHands): CraneGauges;
  free(): void;
}

/** The numbers of a pump boom, as `boom::Spec` in web/physics/src/boom.rs. */
export type BoomSpec = Float64Array;
export interface BoomHands {
  /** The joint angles to go to, as in pump-boom.ts, at the hydraulics' own rates. */
  joints: readonly number[];
  /** Strokes in a minute, 0 to stop. */
  strokes: number;
  /** Whether the line is full of concrete, how dense it is, kg/m³, and its slump, mm. */
  full: boolean;
  density: number;
  slump: number;
}
export interface BoomGauges {
  /** r and y of the joint pins and of the tip, droop and ringing included, m. */
  pins: [r: number, y: number][];
  /** From each pin to the next, radians. */
  slopes: number[];
  /** Joint angles as the cylinders have set them. */
  joints: number[];
  /** The tip against a stiff boom with the same joint angles, m. */
  tip: [r: number, y: number];
  /** For `pumping` in pump.ts: one turn is a stroke of each ram. */
  turns: number;
  /** Speed in the line, m/s, and pressure at the rams, Pa. */
  flow: number;
  pressure: number;
  /** The boom's lowest frequency in this pose. */
  hertz: number;
}
/** The boom of a concrete pump in its upright plane (`fs-solid` and `fs-modal`). The column of concrete that shakes it is our own. */
export interface Boom {
  step(seconds: number, hands: BoomHands): BoomGauges;
  free(): void;
}
/** Oil under pressure: the stiffness of a locked cylinder. An assumption, as for the drum's drive, Pa. */
const OIL = 1.4e9;
/** Oil left behind the piston of a closed cylinder, as a length of its bore, m. An assumption. */
const DEAD = 0.05;
/** Lists the pump boom of pump-boom.ts for the engine. The arguments are that file, then what pump.ts and pump-kit.ts say of the pump. */
export function boomSpec(
  b: typeof import("../models/pump-boom"),
  pump: { rates: readonly number[]; ram: number; stroke: number; /** Line from the rams to the first pin, m. */ before: number },
): BoomSpec {
  const list = [...b.BOOM.pivot, b.BOOM.pipe.bore, pump.before, b.BOOM.hose.length, b.LINE_MASS.hosePerMetre, pump.ram, pump.stroke, 4];
  for (const i of [0, 1, 2, 3] as const) {
    const [s, m, c] = [b.SECTIONS[i], b.BOOM_MASS[i], b.BOOM_CYLINDERS[i]];
    const [least, most] = [b.BOOM.min[i], b.BOOM.max[i]];
    list.push(b.BOOM.length[i], s.width, s.web, s.cover, m.mass, m.centre[0], m.inertia, least, most, pump.rates[i]!, i ? b.LINKAGES[i - 1]!.sense : 1);
    list.push(s.box.length, ...s.box.flat());
    // The oil under the piston is a spring, and the cylinder's arm about the joint makes it a torsion spring.
    const steps = 25;
    const area = (c.count * Math.PI * c.bore ** 2) / 4;
    list.push(steps);
    for (let k = 0; k < steps; k++) {
      const q = least + ((most - least) * k) / (steps - 1);
      const column = Math.max(0, b.cylinderLength(i, q) - b.STROKES[i][0]) + DEAD;
      list.push((OIL * area * b.cylinderArm(i, q) ** 2) / column);
    }
  }
  return Float64Array.from(list);
}

export interface ConeState {
  /** Height of the concrete over each cell of the plate, m, row by row. The cone stands in the middle. */
  heights: Float32Array;
  /** How far its middle has sunk, m. */
  sunk: number;
  seconds: number;
  /** At rest: from here on nothing changes. */
  still: boolean;
}
/** A slump test in three dimensions from the moment the mould is gone (`fs-lbm`). It runs slower than the clock. */
export interface Cone {
  /** Cells along a side of the plate, and the side of a cell in metres. */
  readonly side: number;
  readonly cell: number;
  /** Runs until this time or until the cone is at rest. Read the heights at once: the next call moves them. */
  run(until: number): ConeState;
  free(): void;
}

/** What a page that plays a record must say beside it. */
export const RECORDED = "A recorded run: FrankenSim's solver is slower than the clock here, so it ran when the site was built.";
/** One slump test that `src/physics-build.ts` ran, from the moment the mould was gone until the concrete lay still. */
export interface SlumpRun {
  /** Slump in mm and plastic viscosity in Pa·s that the concrete was given. */
  slump: number;
  viscosity: number;
  /** Cells along a side of the plate, and the side of a cell in metres. */
  side: number;
  cell: number;
  /** Pictures a second. The last one shows the concrete at rest. */
  rate: number;
  /** How far the middle sank, m, and when it lay still, s. */
  sunk: number;
  seconds: number;
  /** Height of the concrete over each cell of the plate, m, row by row, one array a picture. */
  frames: Float32Array[];
}

/** Heights are kept in steps of a tenth of a millimetre, after a line of JSON that says what they are. */
const FINE = 1e4;
export function packSlumps(runs: readonly SlumpRun[]): Uint8Array<ArrayBuffer> {
  const head = JSON.stringify(runs.map(({ frames, ...said }) => ({ ...said, frames: frames.length })));
  const said = new TextEncoder().encode(`${head}\n`);
  const tall = Uint16Array.from(runs.flatMap((r) => r.frames.flatMap((f) => Array.from(f, (h) => Math.round(h * FINE)))));
  const all = new Uint8Array(said.length + tall.byteLength);
  all.set(said);
  all.set(new Uint8Array(tall.buffer), said.length);
  return all;
}
export function unpackSlumps(bytes: Uint8Array): SlumpRun[] {
  const end = bytes.indexOf(10) + 1;
  const said = JSON.parse(new TextDecoder().decode(bytes.subarray(0, end))) as (Omit<SlumpRun, "frames"> & { frames: number })[];
  const tall = new Uint16Array(bytes.slice(end).buffer);
  let from = 0;
  return said.map(({ frames, ...run }) => ({
    ...run,
    frames: Array.from({ length: frames }, () => Float32Array.from(tall.subarray(from, (from += run.side ** 2)), (h) => h / FINE)),
  }));
}
/** The recorded slump tests, from where the page keeps `slump.bin`. */
export const slumps = async (url: string): Promise<SlumpRun[]> => unpackSlumps(new Uint8Array(await (await fetch(url)).arrayBuffer()));
/** The heights this long after the mould was gone, blended between two pictures. */
export function slumpAt(run: SlumpRun, seconds: number, into = new Float32Array(run.side ** 2)): Float32Array {
  const at = Math.min(Math.max(0, seconds) * run.rate, run.frames.length - 1);
  const [a, b] = [run.frames[Math.floor(at)]!, run.frames[Math.ceil(at)]!];
  for (let i = 0; i < into.length; i++) into[i] = a[i]! + (b[i]! - a[i]!) * (at % 1);
  return into;
}

/** A slice of the kiln and its nodules, m. */
export interface Slice {
  radius: number;
  length: number;
  /** Share of the bore that the bed fills. */
  fill: number;
  /** Radius of the smallest and the largest nodule. */
  grains: readonly [number, number];
  slope: number;
  seed: number;
}
export interface GrainState {
  /** x, y, z of each nodule in the kiln's frame, x from 0 to the slice's length. */
  places: Float32Array;
  /** How far the middle of the bed has climbed the shell, and how far the shell has turned, radians. */
  lean: number;
  turn: number;
  seconds: number;
}
/** Clinker rolling in a slice of the kiln that runs on into itself. Our own soft-sphere solver: FrankenSim has none. */
export interface Grains {
  readonly radii: Float32Array;
  /** Read the places at once: the next call moves them. */
  step(seconds: number, rpm: number): GrainState;
  free(): void;
}

export interface Physics {
  /** Thirteen numbers a tree: x, y, then its make, as `inWind` lists them. */
  trees(list: number[][], speed10m: number, seed: number): Trees;
  drum(cut: Cut): Drum;
  truck(road: Road, start: TruckDrive): Truck;
  bridge(plane: PlaneArrays, damping?: number): Bridge;
  crane(at: Hook, load: CraneLoad): Crane;
  boom(spec: BoomSpec, start: BoomHands): Boom;
  grains(slice: Slice): Grains;
  /** Slump in mm, plastic viscosity in Pa·s, and how many cells the cone is high. */
  cone(slump: number, viscosity: number, up: number): Cone;
  /** One flank of a gear tooth from the root up, as x, y pairs. */
  flank(teeth: number, module: number, pressure: number, internal: boolean, steps: number): Float64Array;
}

/** Where the page says the engine is: its script, its module, and the worker that runs whole jobs on it. */
export const addresses = () => {
  return page.physics;
};

/** Opens the engine from its script and module. */
export async function open(script: string, wasm: string | Uint8Array | WebAssembly.Module): Promise<Physics> {
  const glue = (await import(script)) as Glue;
  const { memory } = await glue.default({ module_or_path: wasm });
  const floats = (at: number, n: number) => new Float32Array(memory.buffer, at, n);
  return {
    trees(list, speed, seed) {
      const raw = new glue.Trees(Float64Array.from(list.flat()), speed, seed);
      return {
        hertz: (i) => raw.hertz(i),
        step: (dt) => floats(raw.step(dt), list.length * 2),
        free: () => raw.free(),
      };
    },
    drum(c) {
      const raw = new glue.Drum(Float64Array.of(c.radius, c.blade, c.lean, c.blades, c.fill, c.slump, c.viscosity, c.cells, c.volume, c.tilt, c.inertia));
      const side = raw.side();
      return {
        side,
        cell: raw.cell(),
        stages: [...raw.stages()] as [number, number, number],
        turn: (rpm) => raw.turn(rpm),
        step(seconds) {
          const [angle, speed, torque, pressure, at, offset] = [...floats(raw.step(seconds), 6)] as [number, number, number, number, number, number];
          return { angle, speed, torque, pressure, seconds: at, offset };
        },
        fills: () => floats(raw.fills(), side * side),
        flows: () => floats(raw.flows(), 2 * side * side),
        free: () => raw.free(),
      };
    },
    truck(road, start) {
      const row = (d: TruckDrive) => Float64Array.of(d.speed, d.steer, d.braking, d.load, d.loadX, d.lift);
      const raw = new glue.Truck(road.roughness, road.seed, row(start));
      return {
        step(seconds, drive) {
          const out = [...floats(raw.step(seconds, row(drive)), 24)];
          const [x, y, z, pitch, roll] = out as [number, number, number, number, number];
          const [speed, distance, at] = out.slice(21) as [number, number, number];
          return { x, y, z, pitch, roll, hubs: out.slice(5, 9), turns: out.slice(9, 13), loads: out.slice(13, 21), speed, distance, seconds: at };
        },
        bump: (b) => raw.bump(b.ahead, b.length, b.height, { both: 0, left: 1, right: -1 }[b.under ?? "both"]),
        free: () => raw.free(),
      };
    },
    bridge(p, damping = DAMPING.steel) {
      const raw = new glue.Bridge(p.nodes, p.ends, p.sections, p.supports, p.deck, p.hung, p.modulus, damping);
      const [free, all] = [(p.nodes.length / 2) * 3, (p.nodes.length / 2 + p.ends.length / 2) * 3];
      const row = (axles: Axle[]) => Float64Array.from(axles.flatMap((a) => [a.x, a.load, a.speed]));
      const told = (at: number): BridgeState => {
        const out = floats(at, all);
        return { moves: out.subarray(0, free), forces: out.subarray(free) };
      };
      const settled = raw.settled();
      return {
        mass: raw.mass(),
        hertz: raw.hertz(),
        settled: { moves: settled.slice(0, free), forces: settled.slice(free) },
        step: (seconds, axles) => told(raw.step(seconds, row(axles))),
        rest: (axles) => told(raw.rest(row(axles))),
        free: () => raw.free(),
      };
    },
    crane(at, load) {
      const code = (l: CraneLoad) => (l === "nothing" ? -1 : l === "rebar" ? -2 : Math.min(1, Math.max(0, l)));
      const raw = new glue.Crane(at.slew, at.reach, at.hoist, code(load));
      let sent: Hook | undefined;
      return {
        step(seconds, h) {
          raw.carry(code(h.load));
          raw.around(h.wind[0], h.wind[1], h.ground);
          const g = h.goal;
          if (h.levers) sent = undefined;
          else if (g && (g.slew !== sent?.slew || g.reach !== sent.reach || g.hoist !== sent.hoist)) {
            raw.send(g.slew, g.reach, g.hoist);
            sent = { ...g };
          }
          const levers = h.levers ? Float64Array.of(h.levers.slew, h.levers.reach, h.levers.hoist) : new Float64Array();
          const [slew, reach, hoist, hang, swingOut, swingSide, turn, pull, footing, arrived, period] = [...floats(raw.step(seconds, levers), 11)] as [number, number, number, number, number, number, number, number, number, number, number];
          return { slew, reach, hoist, hang, swingOut, swingSide, turn, pull, footing, arrived: arrived === 1, period };
        },
        free: () => raw.free(),
      };
    },
    boom(spec, start) {
      const row = (h: BoomHands) => Float64Array.of(h.strokes, h.full ? 1 : 0, h.density, h.slump, ...h.joints);
      const raw = new glue.Boom(spec, row(start));
      const n = start.joints.length;
      return {
        step(seconds, hands) {
          const out = [...floats(raw.step(seconds, row(hands)), 4 * n + 8)];
          const pins = Array.from({ length: n + 1 }, (_, i): [number, number] => [out[2 * i]!, out[2 * i + 1]!]);
          const [slopes, joints] = [out.slice(2 * n + 2, 3 * n + 2), out.slice(3 * n + 2, 4 * n + 2)];
          const [r, y, turns, flow, pressure, hertz] = out.slice(4 * n + 2) as [number, number, number, number, number, number];
          return { pins, slopes, joints, tip: [r, y], turns, flow, pressure, hertz };
        },
        free: () => raw.free(),
      };
    },
    grains(s) {
      const raw = new glue.Grains(s.radius, s.length, s.fill, s.grains[0], s.grains[1], s.slope, s.seed);
      const radii = raw.radii();
      return {
        radii,
        step(seconds, rpm) {
          const at = raw.step(seconds, rpm);
          const [lean, turn, time] = raw.gauges() as unknown as [number, number, number];
          return { places: floats(at, radii.length * 3), lean, turn, seconds: time };
        },
        free: () => raw.free(),
      };
    },
    cone(slump, viscosity, up) {
      const raw = new glue.Cone(slump, viscosity, up);
      const side = raw.side();
      return {
        side,
        cell: raw.cell(),
        run(until) {
          const still = raw.run(until);
          return { heights: floats(raw.heights(), side * side), sunk: raw.sunk(), seconds: raw.time(), still };
        },
        free: () => raw.free(),
      };
    },
    flank: (...of) => glue.flank(...of),
  };
}

let loaded: Promise<Physics | undefined> | undefined;
/** The engine on this thread. */
export const physics = () => {
  const at = addresses();
  if (!at) return Promise.resolve(undefined);
  return (loaded ??= open(at[0], at[1]).catch((error) => {
    console.warn("The physics did not load.", error);
    loaded = undefined;
    return undefined;
  }));
};

/* ---------- Simulations in a worker ---------- */

/** What each kind of simulation is made from, what steers it, what can be done to it once, and what it reports. */
export interface Jobs {
  drum: { make: Cut; hands: { rpm: number }; once: never; state: DrumGauges & { fills: Float32Array; flows: Float32Array } };
  truck: { make: { road: Road; start: TruckDrive }; hands: TruckDrive; once: { bump: Bump }; state: TruckGauges };
  /** The worker rolls the axles on between orders. */
  bridge: { make: { plane: PlaneArrays; damping?: number }; hands: { axles: Axle[] }; once: never; state: BridgeState & Pick<Bridge, "settled" | "hertz"> };
  crane: { make: { at: Hook; load: CraneLoad }; hands: CraneHands; once: never; state: CraneGauges };
  /** `RATES.joints` of pump.ts, `CELL` of pump-kit.ts, and the line from the rams to the first pin, m. */
  boom: { make: { rates: readonly number[]; ram: number; stroke: number; before: number; start: BoomHands }; hands: BoomHands; once: never; state: BoomGauges };
  /** `round` is the slice's length: what leaves one end comes in at the other. */
  grains: { make: Slice; hands: { rpm: number }; once: never; state: GrainState & { radii: Float32Array; round: number } };
}
export type Kind = keyof Jobs;
/** From the page to `physics-worker.ts`. The first message names the engine and the simulation. */
export interface Order<K extends Kind = Kind> {
  script?: string;
  wasm?: string | WebAssembly.Module;
  job?: K;
  make?: Jobs[K]["make"];
  /** Reports a second. */
  rate?: number;
  hands?: Jobs[K]["hands"];
  once?: Jobs[K]["once"];
  running?: boolean;
  /** The page has taken one report. */
  seen?: true;
}
/**
 * And back. `at` is how long the simulation has run in its own time, s. `pace` is how fast that goes against the clock:
 * 1 keeps up, less is slow motion.
 */
export type Report<K extends Kind = Kind> = { state: Jobs[K]["state"]; at: number; pace: number } | { error: string };

export interface Away<K extends Kind> {
  /** The state for this moment, blended between two reports. Nothing until two have come. */
  read(): Jobs[K]["state"] | undefined;
  /** How far the state last read is behind the newest report, s. */
  readonly behind: number;
  readonly pace: number;
  /** The engine has refused to go on, and nothing more will come. */
  readonly stopped: boolean;
  steer(hands: Jobs[K]["hands"]): void;
  once(what: Jobs[K]["once"]): void;
  /** Stops the clock and starts it again. A hidden page stops it by itself. */
  run(on: boolean): void;
  free(): void;
}

/** One state between two. What has leapt from one end of a slice to the other is not blended. */
export function mix<S extends object>(a: S, b: S, k: number): S {
  const leap = "round" in b && typeof b.round === "number" ? b.round / 2 : Infinity;
  const blend = (p: unknown, q: unknown): unknown => {
    if (typeof q === "number") return Math.abs(q - (p as number)) > leap ? q : (p as number) + (q - (p as number)) * k;
    if (Array.isArray(q)) return q.map((v, i) => blend((p as unknown[])[i], v));
    if (!(q instanceof Float32Array)) return q;
    const out = new Float32Array(q.length);
    for (let i = 0; i < out.length; i++) {
      const by = q[i]! - (p as Float32Array)[i]!;
      out[i] = Math.abs(by) > leap ? q[i]! : q[i]! - by * (1 - k);
    }
    return out;
  };
  return Object.fromEntries(Object.entries(b).map(([name, q]) => [name, blend(a[name as keyof S], q)])) as S;
}

const within = (v: number, low: number, high: number) => Math.min(high, Math.max(low, v));

/**
 * Shows reports at an even pace. A worker sends them when it gets round to it, each for as much time as has passed since
 * the one before. So what is shown keeps a clock of its own, which trails the simulation by a little more than the widest
 * gap between reports of late, and runs at most a fifth faster or slower to stay there. `now` is in ms, all else in s.
 */
export class Playback<S extends object> {
  behind = 0;
  private readonly kept: { state: S; at: number }[] = [];
  private view?: S;
  private came = 0;
  private pace = 1;
  private shown = 0;
  private last = 0;
  constructor(private gap: number) {}

  /** A report that has just come. */
  take(state: S, at: number, pace: number, now: number) {
    const newest = this.kept.at(-1);
    if (newest) this.gap = Math.max(at - newest.at, this.gap * 0.97);
    this.kept.push({ state, at });
    // Nobody may be looking.
    if (this.kept.length > 8) this.kept.shift();
    [this.came, this.pace] = [now, pace];
  }

  read(now: number): S | undefined {
    const { kept, gap, pace } = this;
    if (kept.length < 2) return;
    // Everything drawn in one frame shows the same moment.
    if (this.view && now - this.last < 2) return this.view;
    const newest = kept.at(-1)!.at;
    const live = newest + Math.min(((now - this.came) / 1000) * pace, 2 * gap);
    const passed = (Math.min(now - this.last, 250) / 1000) * pace;
    const off = live - 1.2 * gap - (this.shown + passed);
    const jump = !this.view || Math.abs(off) > 0.5;
    this.shown = within(this.shown + passed + (jump ? off : passed * within(off / 0.3, -0.2, 0.2)), kept[0]!.at, newest);
    while (kept.length > 2 && kept[1]!.at <= this.shown) kept.shift();
    const [a, b] = kept as [(typeof kept)[0], (typeof kept)[0]];
    [this.last, this.behind] = [now, newest - this.shown];
    return (this.view = mix(a.state, b.state, within((this.shown - a.at) / (b.at - a.at || 1), 0, 1)));
  }
}

let compiled: Promise<WebAssembly.Module | string> | undefined;
/** The module, compiled once for all workers. Where that fails, each worker gets the address and tries for itself. */
export const moduleAt = (path: string) => {
  const { href } = new URL(path, location.href);
  return (compiled ??= WebAssembly.compileStreaming(fetch(href)).catch(() => href));
};

/** Runs a simulation in a worker of its own, so that a heavy one never holds up drawing. */
export function away<K extends Kind>(job: K, make: Jobs[K]["make"], hands: Jobs[K]["hands"], rate = 30): Away<K> | undefined {
  const at = addresses();
  if (!at) return;
  const worker = new Worker(at[2], { type: "module", name: `fconc-${job}` });
  const wasm = moduleAt(at[1]);
  // Every order waits for the module, so they arrive in the order they were given.
  const send = (order: Order<K>) => void wasm.then((it) => worker.postMessage(order.job ? { ...order, wasm: it } : order));
  const play = new Playback<Jobs[K]["state"]>(1 / rate);
  let [pace, on, stopped] = [1, true, false];
  const stop = (why: string) => {
    stopped = true;
    // The smoke test looks for these words.
    console.warn(`The ${job} stopped.`, why);
  };
  worker.onmessage = ({ data }: MessageEvent<Report<K>>) => {
    if ("error" in data) return stop(data.error);
    pace = data.pace;
    play.take(data.state, data.at, pace, performance.now());
    send({ seen: true });
  };
  worker.onerror = (e) => stop(e.message);
  const clock = () => send({ running: on && !page.hidden });
  const deaf = onHidden(clock);
  send({ script: new URL(at[0], location.href).href, job, make, hands, rate });
  clock();
  return {
    read: () => play.read(performance.now()),
    get behind() {
      return play.behind;
    },
    get pace() {
      return pace;
    },
    get stopped() {
      return stopped;
    },
    steer: (next) => send({ hands: next }),
    once: (what) => send({ once: what }),
    run(next) {
      on = next;
      clock();
    },
    free() {
      deaf();
      worker.terminate();
    },
  };
}
