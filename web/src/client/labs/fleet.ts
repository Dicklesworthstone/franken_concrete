/**
 * A day of dispatch over San Antonio (`gym play --ground san-antonio`), from the first truck out at half past five until
 * the last one is home. Where a truck is follows from the times in the engine's log and from the streets it takes; the
 * sun stands where it would on a day in October.
 *
 * The scene has a clock of its own, and tells the page what it says. A minute that it has told ends in a half, so that a
 * whole one is always the reader's.
 */
import * as THREE from "three";
import type { Data, State } from "../../figures/fleet";
import { sunAt } from "../../models/light";
import { MIXER } from "../../models/mixer-size";
import { mixerParts } from "../../models/mixer";
import type { MixerPose } from "../../models/mixer";
import { plantInSteps } from "../../models/plant";
import { feeding, type Yard as Stock, yardInSteps } from "../../models/plant-yard";
import { type Book, pictureBook } from "../../models/tree-cards";
import { type Forest, type ForestOptions, makeForest, prepareTrees } from "../../models/trees";
import { slowly } from "../../models/slowly";
import { bytes, records, ROUNDS } from "../../records";
import { DAWN, DUSK, ends, type Fleet } from "../../scenarios/fleet";
import { columns } from "./country-marks";
import { poursOf, siteAt, stayAt, staysOf, type Site, type Stay } from "./fleet-day";
import { BACK, LEG, type Mixer, PLACES } from "./fleet-cars";
import { type Flow, flowInSteps } from "./fleet-flow";
import { M, makeLand } from "./fleet-land";
import { makeMiddle } from "./fleet-middle";
import { EMPTY, frame, FULL, herd, paving, pools, route, slabOf, smallMixer, stamps, trails, YARD, yard } from "./fleet-marks";
import { along, gateway, meets, shortest, unpack, way, type Tree, type Way } from "./fleet-net";
import { gatesOf, onwards, parked, type Rail, rail, ridden, type Ridden, setBack, standing } from "./fleet-rail";
import { type Others, othersInSteps } from "./fleet-others";
import { climbs, heightOn } from "./fleet-rise";
import { type Lot, makeRide, type Ride } from "./fleet-ride";
import { type Around, KINDS, makeRound } from "./fleet-round";
import { CHUTE_AT, type SiteWorks, siteInSteps, TRUCK_AT } from "./fleet-site";
import { YARDS } from "./fleet-yards";
import { photo } from "./photo";
import { type Convoy, convoy, UNDER } from "./plant-trucks";
import { clamp, type Lab, type Look, mix, type Pin, room, smooth, V, type Stage } from "./stage";

/** `game` names the day that was played, and by whom. */
type Scene = State & Data & { game: string };
/** How far the camera is from what it looks at, how many times their size trucks and buildings are drawn, how many
 * seconds of the day pass in one, and how far round it things throw shadows. A plant and a truck are seen at their true size. */
const LOOKS = {
  city: { from: 640, truck: 62, place: 19, pace: 480, shade: 0 },
  plant: { from: 3.3, truck: 1, place: 1, pace: 40, shade: 4.2 },
  truck: { from: 0.56, truck: 1, place: 1, pace: 3, shade: 1.1 },
} as const;
/** From this near on, the surroundings of a plant or of a truck are drawn at true size, and they with them. */
const TRUE = { plant: 6, truck: 1.5 };
/** Between these distances the fine photograph round a plant gives way to the one of the whole city. */
const SHARP = [14, 40] as const;
const HALF_YARD = 0.5 * 0.7646;
const deg = Math.PI / 180;

/** Where a truck is and which way it faces, in map units, and how many times its size it is drawn. */
interface Pose {
  x: number;
  y: number;
  z: number;
  dx: number;
  dz: number;
  k: number;
  /** How many metres up its road lies, where that isn't the ground. */
  deck?: number | undefined;
}
const pose = (): Pose => ({ x: 0, y: 0, z: 0, dx: 0, dz: 1, k: 1 });
const driving = (s: Stay) => s.phase === "out" || s.phase === "home";

/** An address as people write it. */
const street = (all: string) => all.split(" ").map((w) => (/^(ST|HWY)$/.test(w) || w.length > 2 ? w[0] + w.slice(1).toLowerCase() : w)).join(" ");
const time = (second: number) => `${String(Math.floor(second / 3600)).padStart(2, "0")}:${String(Math.floor(second / 60) % 60).padStart(2, "0")}`;
const yards = (halves: number) => (halves / 2).toFixed(1).replace(".0", "");

export default async function (stage: Stage, choose: (values: Record<string, unknown>) => void, tell: (now: Record<string, unknown>) => void): Promise<Lab> {
  const r = room(stage, { fov: 28, sway: 1.2, rise: [12, 84], offset: (narrow) => (narrow ? [0, 0.02] : [0.004, 0.03]), exposure: 1.12, zoom: [0.22, 1.25], depth: 1600 });
  const light = r.detail === "light";
  const [town, counts, above_] = await Promise.all([records.load("san-antonio"), records.load("traffic"), photo(light ? "san-antonio-small" : "san-antonio")]);
  const net = await slowly(unpack(town));
  const land = await slowly(makeLand(town, net, above_, light));
  const between = makeMiddle(town, land, above_, r, light);
  const joints = meets(net);
  const gates = town.plants.map(([, , x, y], i) => gateway(net, YARDS[i]!.out.map(([dx, dy]) => [x + dx, y + dy] as const)));
  /** From each plant to everywhere, and back to it: a freeway has a side for each. */
  const trees: [out: Tree, home: Tree][] = [];
  const driven = bytes(counts.flow);
  for (const { starts } of gates) trees.push([await slowly(shortest(net, joints, starts, driven)), await slowly(shortest(net, joints, starts, driven, true))]);
  const sun = new THREE.DirectionalLight("#fff", 1);
  const air = new THREE.HemisphereLight("#b3c4e0", "#6a5a46", 1);
  const [blue, sodium] = [air.color.clone(), new THREE.Color("#a08262")];
  /** The floodlight on the mast of the plant that the camera is at, which starts its day before the sun does. */
  const flood = new THREE.PointLight("#ffe3bd", 0, 1.6);
  r.scene.add(land.group, sun, sun.target, air, flood);
  // It lies beyond everything, except while the camera rides along with a truck.
  const fog = (r.scene.fog = new THREE.Fog("#000", 1e5, 2e5));
  sun.castShadow = true;
  sun.shadow.mapSize.setScalar(light ? 2048 : 4096);
  sun.shadow.autoUpdate = false;
  sun.shadow.bias = -0.0002;
  /** Shadows fall within `half` of a place, from things up to `high`. With no `half` there are none. */
  const shade = (at: THREE.Vector3, half: number, high: number) => {
    const way = land.sunward;
    sun.shadow.intensity = half ? 1 : 0;
    if (!half) {
      sun.target.position.set(0, 0, 0);
      sun.position.copy(way).multiplyScalar(100);
      return;
    }
    const c = sun.shadow.camera;
    const flat = half * Math.SQRT2 * way.y;
    const up = Math.sqrt(1 - way.y ** 2);
    [c.left, c.right, c.bottom, c.top] = [-half, half, -flat - high * up, flat + high * up];
    [c.near, c.far] = [0.01, half * 6];
    c.updateProjectionMatrix();
    // By whole dots of its picture only, or every edge would crawl.
    const size = sun.shadow.mapSize.x;
    sun.shadow.normalBias = (1.6 * (c.right - c.left)) / size;
    across.set(way.z, 0, -way.x).normalize();
    upward.crossVectors(way, across);
    sun.target.position.copy(at);
    for (const [axis, wide] of [[across, c.right - c.left], [upward, c.top - c.bottom]] as const) {
      const dot = wide / size;
      const off = at.dot(axis);
      sun.target.position.addScaledVector(axis, Math.round(off / dot) * dot - off);
    }
    sun.position.copy(sun.target.position).addScaledVector(way, half * 3);
    sun.shadow.needsUpdate = true;
  };
  const [across, upward] = [V(1, 0, 0), V(0, 1, 0)];

  /* ---------- Ways ---------- */
  const doors = new Map(town.homes.map((h) => [`${h[2]},${h[3]}`, h]));
  const ways = new Map<string, Way>();
  let day: Fleet;
  const wayOf = ({ plant, order, phase }: Stay): Way => {
    const home = phase === "home" ? 1 : 0;
    const [x, y] = day.orders[order]!;
    const name = `${plant} ${home} ${x},${y}`;
    let w = ways.get(name);
    if (!w) {
      ways.set(name, (w = way(net, trees[plant]![home], gates[plant]!.starts, doors.get(`${x},${y}`)!)));
    }
    return w;
  };

  /* ---------- Places ---------- */
  /** A plant or a site: its middle, the height it stands on, and which way it faces: to the street. */
  interface Place {
    x: number;
    y: number;
    z: number;
    turn: number;
  }
  const place = ({ gate, slab }: Lot): Place => {
    const far = setBack(gate, slab[1]);
    const [px, pz] = [land.X(gate.x + gate.dx * far), land.Z(gate.y + gate.dy * far)];
    return { x: px, y: land.at(px, pz), z: pz, turn: Math.atan2(-gate.dx, gate.dy) };
  };
  const plants = town.plants.map(([, , x, y], i): Place => {
    const yard = YARDS[i]!;
    const [px, pz] = [land.X(x + yard.x), land.Z(y + yard.y)];
    return { x: px, y: land.at(px, pz), z: pz, turn: yard.turn * deg };
  });
  /** What the camera's plant has round it, once that is there. */
  let around: Around | undefined;
  /** What a truck that the camera rides along with has round it. */
  let ride: Ride | undefined;
  /** The ground there as the map or the camera's plant has it. */
  const charted = (x: number, z: number) => (around && land.shown > 0 ? around.at(x, z) : undefined) ?? land.at(x, z);
  /** The ground there, or the road nearest to the height `near` where one crosses another. */
  const ground = (x: number, z: number, near?: number) => {
    const map = charted(x, z);
    const own = ride?.shown ? ride.at(x, z, near) : undefined;
    return own === undefined ? map : mix(map, own, smooth(ride!.shown));
  };
  const tops = plants.map((p) => p.y);
  let sites: Place[] = [];
  /** The first site of each one's neighbourhood, and how far from there it lies. On the map that is drawn larger, as they are. */
  let lone: { x: number; z: number; dx: number; dz: number }[] = [];
  let slabs: [number, number][] = [];
  let lots: Lot[] = [];
  /** How many times their size trucks on the road and what stands still are drawn now. */
  const size = { truck: 0, place: 0 };
  const put = (p: Place, top: number, x: number, z: number, turn: number, out: Pose) => {
    const [s, c, u] = [Math.sin(p.turn), Math.cos(p.turn), size.place * M];
    out.x = p.x + (x * c + z * s) * u;
    out.z = p.z + (z * c - x * s) * u;
    out.y = top;
    out.dx = Math.sin(p.turn + turn);
    out.dz = Math.cos(p.turn + turn);
    out.k = size.place;
    return out;
  };
  const stand = (s: Stay, out: Pose): Pose => {
    if (s.phase === "wait" || s.phase === "pour" || s.phase === "wash") {
      const [p, [, long]] = [sites[s.order]!, slabs[s.order]!];
      const x = s.phase === "pour" ? 0 : (s.phase === "wait" ? 1 : -1) * 6 * (s.slot + 1);
      put(p, p.y + 0.0008 * size.place, x, long / 2 + (s.phase === "pour" ? mix(7, TRUCK_AT, truth) : 12), 0, out);
      if (truth) out.y = mix(out.y, ground(out.x, out.z), truth);
      return out;
    }
    const [p, top] = [plants[s.plant]!, tops[s.plant]!];
    if (s.phase === "chute") return put(p, top, 0, UNDER, 0, out);
    if (s.phase === "line") return put(p, top, 0, UNDER - 13 * (s.slot + 1), 0, out);
    if (s.phase === "rack") return put(p, top, 7 - 5 * (s.slot % 6), 23 + 11 * Math.floor(s.slot / 6), 0, out);
    const i = s.slot % (YARD.bays * YARD.rows.length);
    return put(p, top, YARD.first + (i % YARD.bays) * YARD.bay, YARD.rows[Math.floor(i / YARD.bays)]!, Math.PI, out);
  };
  /** Turn of the front wheels in the last pose that was worked out, to the left. */
  let wheel = 0;
  /** From one pose to another along a curve that starts and ends the way the truck faces, or the other way if it backs up. */
  const swing = (a: Pose, b: Pose, t: number, out: Pose, back = false) => {
    const pull = back ? -Math.hypot(b.x - a.x, b.z - a.z) : Math.max(Math.hypot(b.x - a.x, b.z - a.z), 12 * size.place * M) * 1.15;
    const [t2, t3] = [t * t, t * t * t];
    const [h0, h1, h2, h3] = [2 * t3 - 3 * t2 + 1, t3 - 2 * t2 + t, 3 * t2 - 2 * t3, t3 - t2];
    const [g0, g1, g2, g3] = [6 * t2 - 6 * t, 3 * t2 - 4 * t + 1, 6 * t - 6 * t2, 3 * t2 - 2 * t];
    const [vx, vz] = [g0 * a.x + g1 * a.dx * pull + g2 * b.x + g3 * b.dx * pull, g0 * a.z + g1 * a.dz * pull + g2 * b.z + g3 * b.dz * pull];
    const v = Math.hypot(vx, vz);
    const [x, z] = [h0 * a.x + h1 * a.dx * pull + h2 * b.x + h3 * b.dx * pull, h0 * a.z + h1 * a.dz * pull + h2 * b.z + h3 * b.dz * pull];
    const way = back ? -1 : 1;
    const [dx, dz] = v > 1e-6 ? [(way * vx) / v, (way * vz) / v] : [b.dx, b.dz];
    const [ax, az] = [a, b].reduce(([x, z], p, i) => {
      const [at, step] = i ? [6 - 12 * t, 6 * t - 2] : [12 * t - 6, 6 * t - 4];
      return [x + at * p.x + step * p.dx * pull, z + at * p.z + step * p.dz * pull];
    }, [0, 0] as [number, number]);
    wheel = v > 1e-6 ? clamp(Math.atan((way * 5.87 * size.truck * M * (ax * vz - az * vx)) / v ** 3), -MIXER.steerMax, MIXER.steerMax) : 0;
    out.y = mix(a.y, b.y, t);
    out.k = mix(a.k, b.k, t);
    [out.x, out.z, out.dx, out.dz] = [x, z, dx, dz];
    return out;
  };
  const spot = { x: 0, y: 0, dx: 0, dy: 0 };
  /** On the road, `share` of the drive's time in, on the right-hand side. */
  const onRoad = (w: Way, share: number, home: boolean, out: Pose) => {
    along(w, home ? 1 - share : share, spot);
    const s = home ? -1 : 1;
    [out.dx, out.dz] = [spot.dx * s, -spot.dy * s];
    const aside = 1.9 * size.truck * M;
    [out.x, out.z] = [land.X(spot.x) - out.dz * aside, land.Z(spot.y) + out.dx * aside];
    out.y = ground(out.x, out.z) + 0.0004 * size.truck;
    out.k = size.truck;
    return out;
  };
  const [a, b] = [pose(), pose()];
  /** How far trucks are at their true size, on the way that they really take, 0 to 1. */
  let truth = 0;
  /** The same for the way that they take. They change over to it while the camera is still high up, where nobody sees it. */
  let railed = 0;
  const rails = new Map<string, Rail>();
  const [rolled, spare] = [parked(), parked()];
  /** The rail of the truck that was placed last. */
  let under: Rail | undefined;
  const onRail = (m: Ridden, out: Pose) => {
    [out.x, out.z, out.dx, out.dz, out.k] = [land.X(m.x), land.Z(m.y), m.dx, -m.dy, size.truck];
    out.deck = Number.isNaN(m.z) ? undefined : m.z;
    out.y = ground(out.x, out.z, ride && out.deck !== undefined ? ride.level(out.deck) : undefined);
    return out;
  };
  /** The same drive at true size: in its lane, round the corners, and backwards into the lot at its end. */
  const drive = (s: Stay, before: Stay | undefined, after: Stay | undefined, share: number, out: Pose): Pose => {
    const home = s.phase === "home";
    const name = `${s.phase} ${s.plant} ${s.order}`;
    let own = rails.get(name);
    if (!own) rails.set(name, (own = rail(wayOf(s), lots[s.order]!.gate, home)));
    if (!own.z && ride?.rises.size) {
      const { roads } = wayOf(s);
      own.z = climbs(own.at, home ? [...roads].reverse() : roads, net, ride.rises);
    }
    const rear = home || !after ? 0 : Math.min(0.2, 30 / (s.to - s.from));
    const run = share / (1 - rear);
    if (run >= 1) {
      const f = smooth(clamp((run - 1) * ((1 - rear) / rear)));
      swing(onRail(standing(own, own.long, rolled), a), stand(after!, b), f, out, true);
      rolled.gone -= 26 * f;
      rolled.steer = wheel;
      return out;
    }
    ridden(own, run, rolled);
    // The drive takes as long as the engine says, which is often less than these streets would have it, and the cars must know how fast a mixer comes.
    rolled.v *= own.took / ((s.to - s.from) * (1 - rear));
    under = own;
    // The curves between the drive and a place in the yard, where a truck comes onto it and where it leaves it.
    const [out_, in_] = YARDS[s.plant]!.turns;
    const lead = Math.min(home ? 24 : out_, own.long * 0.4);
    const last = Math.min(in_, own.long * 0.4);
    const left = own.long - rolled.gone;
    if (before && rolled.gone < lead) swing(stand(before, a), onRail(standing(own, lead, spare), b), rolled.gone / lead, out);
    else if (home && after && left < last) swing(onRail(standing(own, own.long - last, spare), a), stand(after, b), 1 - left / last, out);
    else return onRail(rolled, out);
    rolled.steer = wheel;
    rolled.pull = 0;
    return out;
  };
  const other = pose();
  const locate = (stays: Stay[], i: number, second: number, out: Pose, near = false): Pose => {
    out.deck = undefined;
    const s = stays[i]!;
    if (near && railed > 0 && driving(s)) {
      other.deck = undefined;
      const q = drive(s, stays[i - 1], stays[i + 1], clamp((second - s.from) / (s.to - s.from)), other);
      if (railed === 1) return Object.assign(out, q);
      locate(stays, i, second, out);
      // Between the two it stands as far over the ground below it as it does over the ground at either.
      const level = ride && q.deck !== undefined ? ride.level(q.deck) : undefined;
      const over = mix(out.y - ground(out.x, out.z), q.y - ground(q.x, q.z, level), railed);
      for (const k of ["x", "z", "dx", "dz", "k"] as const) out[k] = mix(out[k], q[k], railed);
      out.y = ground(out.x, out.z, level) + over;
      out.deck = q.deck;
      const d = Math.hypot(out.dx, out.dz) || 1;
      [out.dx, out.dz] = [out.dx / d, out.dz / d];
      return out;
    }
    const [before, after] = [stays[i - 1], stays[i + 1]];
    if (driving(s)) {
      const w = wayOf(s);
      const share = clamp((second - s.from) / (s.to - s.from));
      // Out of the yard and in at the gate, over the size that these are drawn.
      const reach = Math.min(0.42, (75 * size.place) / w.long);
      if (share < reach && before) return swing(stand(before, a), onRoad(w, reach, s.phase === "home", b), share / reach, out);
      if (share > 1 - reach && after) return swing(onRoad(w, 1 - reach, s.phase === "home", a), stand(after, b), (share - 1 + reach) / reach, out);
      return onRoad(w, share, s.phase === "home", out);
    }
    const over = (second - s.from) / Math.min(70, (s.to - s.from) * 0.4);
    // From where it waited on the site a truck backs up to the forms.
    if (before && !driving(before) && over < 1) return swing(stand(before, a), stand(s, b), smooth(clamp(over)), out, s.phase === "pour");
    return stand(s, out);
  };

  /* ---------- What is drawn ---------- */
  const metal = new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.6, metalness: 0.05 });
  const stone = new THREE.MeshStandardMaterial({ roughness: 0.92 });
  const trucks = town.plants.length * 12;
  const small = herd(smallMixer(), metal, trucks);
  const paved = paving();
  const yards_ = herd(yard(), paved.material, plants.length);
  yards_.mesh.geometry.setAttribute("aCut", new THREE.InstancedBufferAttribute(Float32Array.from(plants.flatMap((_, i) => YARDS[i]!.cut ?? [0, 0, 0])), 3));
  const model = await slowly(plantInSteps({ detail: "light", bare: true, noWash: true }));
  const works = stamps(model.group, plants.length);
  const most = 48;
  const forms = herd(new THREE.BoxGeometry(1, 1, 1).translate(0, -0.5, 0), new THREE.MeshStandardMaterial({ color: "#6d5636", roughness: 0.95 }), most);
  const poured = herd(new THREE.BoxGeometry(1, 1, 1).translate(0, -0.5, 0), stone, most, true);
  const edges = herd(frame(0.055), new THREE.MeshBasicMaterial({ transparent: true, opacity: 0.95, depthWrite: false }), most + plants.length, true);
  edges.mesh.renderOrder = 3;
  yards_.mesh.renderOrder = 2.5;
  const lamps = pools(trucks * 2 + most + plants.length + 6 * (light ? 26 : 90));
  const tails = trails(trucks, light ? 12 : 20);
  const road = route(1600);
  r.scene.add(yards_.mesh, works.group, small.mesh, forms.mesh, poured.mesh, edges.mesh, lamps.mesh, tails.mesh, road.mesh);
  const solid = (o: THREE.Object3D) => o.traverse((m) => void (m instanceof THREE.Mesh && (m.castShadow = m.receiveShadow = true)));
  for (const o of [yards_.mesh, works.group, small.mesh, forms.mesh, poured.mesh]) solid(o);
  let bars: ReturnType<typeof columns> | undefined;
  /** Mixers with all their parts, for the few that are near enough to see them. */
  let real: Convoy | undefined;
  let plain: Convoy | undefined;
  const [REAL, PLAIN] = light ? [4, 0] : [7, 18];
  /** Sites at their true size, with their forms, their pump and their crew: the one that the truck goes to, and the nearest of the others. */
  const grounds: { made: SiteWorks; at: number }[] = [];
  /** The cars round the truck that the camera rides along with, once they are built, and the mixers that they make way for. */
  let others: Others | undefined;
  const mixers: Mixer[] = [];
  /** The trucks on the road near the one that the camera rides with, and the second that the cars have got to. */
  const company: number[] = [];
  let carried = NaN;
  const mixersAt = (second: number) => {
    mixers.length = 0;
    for (const i of company) {
      under = undefined;
      locate(all[i]!, now[i]!, second, past, true);
      const on = under as Rail | undefined;
      if (on) mixers.push({ x: past.x / M, y: -past.z / M, dx: past.dx, dy: -past.dz, v: rolled.v, apart: rolled.kind % 2 === 0, way: onwards(on, rolled.gone, LEG, BACK, new Float32Array(PLACES * 2)) });
    }
  };
  const heightAt = (x: number, y: number, street: number, share: number) => {
    const z = ride && heightOn(ride.rises, street, share);
    return ground(land.X(x), land.Z(y), z === undefined ? undefined : ride!.level(z));
  };
  /** The city's other traffic, once it has come, and how far it has come in. */
  let [flow, flows]: [Flow | undefined, number] = [undefined, 0];
  /** The stone of the plant that the camera is at: its bays, the hopper, and the loader at work between them. */
  let stock: { made: Stock; group: THREE.Group; clock: number; lit: boolean } | undefined;

  /* ---------- The day ---------- */
  let scene: Scene | undefined;
  let all: Stay[][] = [];
  let pours: ReturnType<typeof poursOf> = [];
  let state: Site[] = [];
  let [second, playing, end] = [DAWN * 60, false, DUSK * 60];
  /** The plant or the truck that the camera is at, and the one under the pointer: plants first, then sites, then trucks. */
  let [subject, pointed] = [0, -1];
  const poses = Array.from({ length: trucks }, pose);
  /** The truck that the ground has come up round, and whether it lies as high as the map there. */
  let [riding, landed] = [-1, false];
  const now: number[] = [];
  const open = (next: Fleet) => {
    day = next;
    all = staysOf(day);
    pours = poursOf(day);
    end = ends(day) + 600;
    slabs = day.orders.map(([, , v]) => slabOf(v));
    lots = gatesOf(net, joints, day.orders.map(([x, y]) => doors.get(`${x},${y}`)!)).map((gate, i) => ({ gate, slab: slabs[i]! }));
    sites = lots.map(place);
    const first = new Map<string, number>();
    lone = day.orders.map(([x, y], i) => {
      const k = first.get(`${x},${y}`) ?? i;
      first.set(`${x},${y}`, k);
      return { x: sites[k]!.x, z: sites[k]!.z, dx: sites[i]!.x - sites[k]!.x, dz: sites[i]!.z - sites[k]!.z };
    });
    rails.clear();
    // Other sites, so other buildings stand along the way.
    ride?.near();
    landed = false;
    if (bars) {
      r.scene.remove(bars.mesh);
      bars.mesh.geometry.dispose();
      bars.mesh.dispose();
    }
    bars = columns(sites.map((s) => V(s.x, s.y, s.z)));
    r.scene.add(bars.mesh);
    road.uniforms.uShow.value = 0;
    laid = "";
  };
  let laid = "";

  const [matrix, turn, scale, at] = [new THREE.Matrix4(), new THREE.Quaternion(), V(1, 1, 1), V(0, 0, 0)];
  const [forward, side, up] = [V(0, 0, 1), V(1, 0, 0), V(0, 1, 0)];
  const upright = V(0, 1, 0);
  const tone = new THREE.Color();
  const [go, wait, done, faint, white, wet, dry] = ["#2ee6c0", "#ff4a2e", "#8fb7b0", "#4d5a66", "#ffe9c8", "#7c817f", "#c4c6c1"].map((c) => new THREE.Color(c)) as [THREE.Color, THREE.Color, THREE.Color, THREE.Color, THREE.Color, THREE.Color, THREE.Color];
  const rear = new THREE.Color("#ff2a14");
  const line = new Float32Array(tails.steps * 3);
  const past = pose();
  const eye = V(0, 0, 0);
  const near: [number, number][] = [];
  let [drum, pulse, drawnAt, course] = [0, 0, 0, 0];
  /** Puts a truck's own axes in the world: along where it faces, tipped with the ground under it. */
  const stood = (p: Pose, onRoads: boolean) => {
    const u = p.k * M;
    const half = 3.2 * u;
    const rise = onRoads ? (ground(p.x + p.dx * half, p.z + p.dz * half, p.y) - ground(p.x - p.dx * half, p.z - p.dz * half, p.y)) / (2 * half) : 0;
    forward.set(p.dx, rise, p.dz).normalize();
    side.set(p.dz, 0, -p.dx);
    up.crossVectors(forward, side);
    return matrix.makeBasis(side.multiplyScalar(u), up.multiplyScalar(u), forward.multiplyScalar(u)).setPosition(p.x, p.y, p.z);
  };
  const spun = (p: Place, y: number, x: number, z: number, w: number, h: number, l: number) => {
    const [s, c, u] = [Math.sin(p.turn), Math.cos(p.turn), size.place * M];
    turn.setFromAxisAngle(upright, p.turn);
    return matrix.compose(at.set(p.x + (x * c + z * s) * u, y, p.z + (z * c - x * s) * u), turn, scale.set(w * u, h * u, l * u));
  };

  /** Everything as it is at this second. */
  /** Whether the camera flies to a place far off. In the first half of such a flight it climbs, and in the second it comes down. */
  let afar = false;
  /** Whether it is just about to. */
  let ready = false;
  /** Whether it is on its way up. What stands where it was stays until it is high enough for the map. */
  const leaves = () => !r.still && (scene?.look === "city" || (afar && (ready || r.gliding() < 0.5)));
  const show = (s: number) => {
    if (!scene || !bars) return;
    const { look } = scene;
    const up = leaves();
    // Sizes follow the camera, and glide when it goes from one look to another.
    const want = LOOKS[look];
    const usual = want.from * (r.narrow() ? 1.4 : 1);
    const from = drawnAt || usual;
    const k = look === "city" ? (from / want.from) ** 0.72 : Math.max(1, from / TRUE[look]) ** 0.72;
    // From no height does a look draw anything larger than the city does, or every plant would swell up as the camera leaves for a truck.
    const high = (from / LOOKS.city.from) ** 0.72;
    const soft = size.truck && s ? 1 - Math.exp(-s * 4.5) : 1;
    // The camera flies in faster than they glide. On the way nothing looks larger than it does there, or the camera would end up
    // inside a truck. And nothing is ever smaller than it is.
    const most = look === "city" ? Infinity : Math.max(1, from / usual);
    const glide = (was: number, to: number) => clamp(was ? was * (Math.max(1, to) / was) ** soft : to, 1, most);
    size.truck = glide(size.truck, Math.min(want.truck * k, LOOKS.city.truck * high));
    size.place = glide(size.place, Math.min(want.place * k, LOOKS.city.place * high));
    // On the way up from a truck it is the same, the other way round.
    const down = look === "truck" || up;
    truth = look === "truck" || (down && truth) ? smooth(clamp((2.6 - size.truck) / 1.5)) : 0;
    railed = look === "truck" || (down && railed) ? smooth(clamp(Math.log(40 / size.truck) / Math.log(40 / 14))) : r.still ? 0 : Math.max(0, railed - s * 1.5);
    land.from(from);
    const sky = sunAt(new Date(Date.UTC(2026, 9, 15, 5) + second * 1000), 29.45, -98.5);
    land.light(sky.elevation, sky.azimuth);
    const { night } = land;
    sun.color.copy(land.beam);
    sun.intensity = 1.05 * land.raise;
    air.intensity = Math.max(1.35 * land.air, 0.85 * night);
    // After dark the haze over a city has the colour of its lamps.
    air.color.lerpColors(blue, sodium, night);
    paved.uRaise.value = mix(1.6, 1.25, smooth(clamp(night * 3)));
    pulse += s;
    const beat = 0.5 + 0.5 * Math.sin(pulse * 5);

    const apart = 1 + (size.place - 1) * 0.42;
    lone.forEach((o, i) => {
      sites[i]!.x = o.x + o.dx * apart;
      sites[i]!.z = o.z + o.dz * apart;
    });

    /* Plants. */
    const loading = new Set<number>();
    all.forEach((stays, i) => {
      const n = (now[i] = stayAt(stays, second));
      if (stays[n]!.phase === "chute") loading.add(stays[n]!.plant);
    });
    if (flow) {
      flows = Math.min(1, flows + (r.still ? 1 : s * 1.2));
      // Lower down the photograph has cars of its own, and a mark for twenty would be as long as a street.
      flow.set(second, from / (r.camera.projectionMatrix.elements[5]! * r.tall() * 0.5), flows * clamp((from - 24) / 70));
    }

    const u = size.place * M;
    // At its true size a yard lies in the ground, and no frame marks it.
    const real_ = (paved.uTrue.value = look === "city" ? 0 : clamp((2 - size.place) / 0.8));
    plants.forEach((p, i) => {
      // Its concrete lies level, as high as the highest ground under it.
      let top = truth ? ground(p.x, p.z) : p.y;
      for (const [x, z] of [[YARD.west, YARD.south], [YARD.east, YARD.south], [YARD.west, YARD.north], [YARD.east, YARD.north], [6, YARD.north], [6, YARD.south]] as const) {
        put(p, 0, x, z, 0, past);
        top = Math.max(top, ground(past.x, past.z));
      }
      tops[i] = top + mix(0.3, 0.07, real_) * u;
      yards_.put(spun(p, tops[i]!, 0, 0, 1, 1, 1));
      works.set(i, matrix);
      const [mx, mz] = [(YARD.west + YARD.east) / 2, (YARD.south + YARD.north) / 2];
      const down = day.stops.some(([plant, a, b]) => plant === i && second >= a && second < b);
      tone.copy(down ? wait : loading.has(i) ? go : faint).multiplyScalar(down ? 0.6 + 0.8 * beat : loading.has(i) ? 1.1 : 0.8);
      if (real_ < 1) edges.put(spun(p, tops[i]! + 0.1 * u, mx, mz, (YARD.east - YARD.west) / 2 + 2, 1, (YARD.north - YARD.south) / 2 + 2), tone);
      put(p, tops[i]!, 0, 6, 0, past);
      lamps.put(past.x, past.y + 0.15 * u, past.z, 0, 58 * u, 58 * u, false, white, 0.55 * night * (1 - real_));
    });

    if (stock) {
      // It comes up as the camera comes down, and stays with the plant that the camera leaves until that is small.
      const near = there >= 0 ? there : look === "truck" ? all[subject]![now[subject]!]!.plant : look === "plant" ? subject : -1;
      const grown = smooth(clamp((2.4 - size.place) / 1.2));
      if (stock.lit !== night > 0.25) stock.made.lights((stock.lit = night > 0.25));
      if ((stock.group.visible = near >= 0 && grown > 0)) stock.group.matrix.copy(spun(plants[near]!, tops[near]! + 0.07 * u, 0, 0, 1, Math.max(0.01, grown), 1));
    }

    /* Sites. */
    state = day.orders.map((_, i) => siteAt(day, pours, i, second));
    bars.scale(0.0056 * size.place);
    // At their true size the camera would stand inside of them.
    bars.mesh.visible = truth < 1;
    (bars.mesh.material as THREE.ShaderMaterial).uniforms.uWide!.value = 0.042 * size.place * (1 - truth);
    const own_ = look === "truck" ? all[subject]?.[now[subject]!] : undefined;
    const open = (i: number) => state[i]?.known === true && !state[i]!.off;
    const goal = own_ && !/yard|line|chute|rack|dump/.test(own_.phase) && open(own_.order) ? own_.order : -1;
    let [other, least] = [-1, 230 * M];
    if (truth > 0 && grounds[1]) {
      const from = poses[subject]!;
      sites.forEach((p, i) => {
        // The one that is up stays a little longer, so that two never take turns.
        const d = Math.hypot(p.x - from.x, p.z - from.z) - (i === grounds[1]!.at ? 20 * M : 0);
        if (i !== goal && open(i) && d < least) [other, least] = [i, d];
      });
    }
    grounds.forEach((w, k) => {
      w.at = truth > 0 ? [goal, other][k]! : -1;
      w.made.group.visible = w.at >= 0;
    });
    state.forEach((s, i) => {
      const p = sites[i]!;
      p.y = ground(p.x, p.z);
      const works_ = grounds.find((w) => w.at === i)?.made;
      if (works_) {
        spun(p, p.y, 0, 0, 1, 1, 1);
        works_.group.matrix.copy(matrix);
        works_.show(i, slabs[i]!, clamp(s.poured / s.ordered), s.poured >= s.ordered ? "over" : s.pouring ? "pouring" : s.poured > 0 || s.idle > 0 ? "idle" : "before");
      }
      const [w, l] = slabs[i]!;
      const low = mix(1, 0.5, real_);
      const shown = s.known && !s.off;
      const full = s.poured >= s.ordered;
      const started = second >= day.orders[i]![3];
      bars!.high[i] = shown ? s.ordered / 2 : 0;
      bars!.low[i] = shown ? s.poured / 2 : 0;
      bars!.lit[i] = shown ? (full ? 0.45 : started ? 1 : 0.18) : 0;
      bars!.bad[i] = clamp(s.idle / 900);
      put(p, p.y, -(w / 2 + 5), 0, 0, past);
      bars!.mesh.setMatrixAt(i, matrix.makeTranslation(past.x, p.y, past.z));
      if (!shown) return;
      const share = clamp(s.poured / s.ordered);
      const plain_ = !works_;
      if (plain_) forms.put(spun(p, p.y + 0.5 * low * u, 0, 0, w + 1.4, 12, l + 1.4));
      // Placed from the far end back towards the truck.
      if (share > 0 && plain_) poured.put(spun(p, p.y + 0.62 * low * u, 0, (-l * (1 - share)) / 2, w, 2, l * share), tone.lerpColors(wet, dry, full ? 1 : 0.25));
      tone.copy(s.idle ? wait : s.pouring ? go : full ? done : faint).multiplyScalar(s.idle ? 0.5 + beat : s.pouring ? 1.2 : 0.7);
      if (real_ < 1) edges.put(spun(p, p.y + 0.66 * u, 0, 0, w / 2 + 2.4, 1, l / 2 + 2.4), tone.multiplyScalar(1 - real_));
      if (s.pouring || s.idle) lamps.put(p.x, p.y + 0.2 * u, p.z, 0, 45 * u, 45 * u, false, s.idle ? wait : go, (s.idle ? 0.3 + 0.35 * beat : 0.34) * (1 - real_));
    });
    bars.mesh.instanceMatrix.needsUpdate = true;
    bars.changed();

    /* Trucks. */
    eye.copy(r.camera.position);
    const tall = r.camera.projectionMatrix.elements[5]! * r.tall() * 0.5;
    near.length = company.length = 0;
    // From up close a truck is seen by its own paint. On the way up its light and its trail come on as it gets small.
    const lit = look === "city" ? smooth(clamp(Math.log(from / 4) / Math.log(15))) : 0;
    const step = 20 * (size.truck / 62) * (20 / tails.steps);
    all.forEach((stays, i) => {
      const [n, p] = [now[i]!, poses[i]!];
      const s = stays[n]!;
      // True to size and in their lanes are the trucks round this one, and round the one that the camera is just leaving.
      const close = railed > 0 && [subject, riding].some((k) => i === k || (k >= 0 && Math.hypot(p.x - poses[k]!.x, p.z - poses[k]!.z) < 14));
      locate(stays, n, second, p, close);
      if (close) {
        if (driving(s)) {
          Object.assign((moving[i] ??= parked()), rolled);
          company.push(i);
        }
        else if (moving[i]) moving[i]!.v = moving[i]!.gain = moving[i]!.pull = 0;
        // Where the ground hasn't come up yet the road goes on as it was.
        if (i === subject && landed && !ride!.ready(p.x / M, -p.z / M)) p.y = held;
        else if (i === subject) held = p.y;
      }
      if (real && lit < 1) {
        const px = (8.4 * p.k * M * tall) / Math.max(0.01, Math.hypot(p.x - eye.x, p.y - eye.y, p.z - eye.z));
        if (px > 34) near.push([-px, i]);
      }
      if (!driving(s)) return;
      const color = s.load[0] ? FULL : EMPTY;
      const [t, ku] = [Math.atan2(p.dx, p.dz), p.k * M];
      // Its light lies on the road, which climbs or falls ahead of it.
      let climb = 0;
      if (close && night > 0.02 && moving[i] && moving[i]!.v > 2) {
        locate(stays, n, Math.min(s.to, second + 16 / moving[i]!.v), past, true);
        const far = Math.hypot(past.x - p.x, past.z - p.z);
        if (far > 4 * M) climb = clamp((past.y - p.y) / far + 0.12, 0, 0.24) - 0.12;
      }
      lamps.put(p.x + p.dx * 14 * ku, p.y + Math.min(0.02, 0.3 * ku) + climb * 14 * ku, p.z + p.dz * 14 * ku, t, 6 * ku, 11 * ku, true, white, mix(1.1, 0.6, close ? railed : 0) * night, climb);
      if (!lit) return;
      for (let j = 0; j < tails.steps; j++) {
        locate(stays, n, Math.max(s.from, second - j * step), past);
        line[j * 3] = past.x;
        line[j * 3 + 1] = past.y + 0.35 * past.k * M;
        line[j * 3 + 2] = past.z;
      }
      tails.put(line, 1.25 * ku, color, 1.15 * lit);
      lamps.put(p.x, p.y + 0.02, p.z, t, 8 * ku, 8 * ku, false, color, 0.5 * lit);
    });
    /* Everybody else on the road. */
    if (others) {
      const around_ = riding >= 0 ? poses[riding]! : undefined;
      others.group.visible = !!around_ && !!ride && ride.shown > 0.5;
      if (others.group.visible) {
        // Where pictures come seldom the cars catch up in small steps, each with the mixers where they were then.
        const late = second - carried;
        carried = second;
        const steps = late > 0 && late < 4 ? Math.ceil(late / 0.25) : 1;
        for (let k = steps - 1; k >= 0; k--) {
          const then = k ? second - (late * k) / steps : second;
          mixersAt(then);
          others.step(then, around_!.x / M, -around_!.z / M, mixers);
        }
        others.show(heightAt);
        if (night > 0.02)
          others.each((x, y, z, t, climb, long, half) => {
            const [dx, dz] = [Math.sin(t), Math.cos(t)];
            const put_ = (ahead: number, aside: number, up: number, wide: number, reach: number, beam: boolean, color: THREE.Color, strength: number) =>
              lamps.put(x + (dx * ahead + dz * aside) * M, y + (up + climb * ahead) * M, z + (dz * ahead - dx * aside) * M, t, wide * M, reach * M, beam, color, strength * night, climb);
            put_(long / 2 + 9, 0, 0.03, 4.2, 9.4, true, white, 0.34);
            put_(-long / 2 - 0.5, 0, 0.03, 1.5, 1.3, false, rear, 0.3);
            // The lamps themselves, which are what one sees of a car in the dark.
            for (const side of [-1, 1]) {
              put_(long / 2 + 0.04, side * (half - 0.24), 0.7, 0.42, 0.42, false, white, 1.6);
              put_(-long / 2 - 0.02, side * (half - 0.2), 0.86, 0.34, 0.3, false, rear, 1.5);
            }
          });
      }
    }
    near.sort((x, y) => x[0] - y[0]);
    const close = new Set(near.slice(0, REAL).map(([, i]) => i));
    // Those behind them are of a plainer build.
    const some = new Set(plain ? near.slice(REAL, REAL + PLAIN).map(([, i]) => i) : []);
    drum += s * 0.9;
    all.forEach((stays, i) => {
      const [p, s] = [poses[i]!, stays[now[i]!]!];
      const m = stood(p, driving(s) || (truth > 0 && /wait|pour|wash/.test(s.phase)));
      if (close.has(i)) real!.put(m, poseOf(s, i));
      else if (some.has(i)) plain!.put(m, poseOf(s, i));
      else small.put(m);
    });
    real?.shown();
    plain?.shown();
    flood.intensity = 0.075 * night * real_;
    // Riding along, it is the plant that the truck comes from.
    const its = look === "truck" ? all[subject]![now[subject]!]!.plant : subject;
    if (flood.intensity) flood.position.set(put(plants[its]!, 0, 12, 14, 0, past).x, tops[its]! + 17 * u, past.z);
    // What the camera leaves keeps its shadow until it goes.
    const kept = up && ride?.shown && riding >= 0 ? ([poses[riding]!, "truck"] as const) : up && shown && there >= 0 ? ([plants[there]!, "plant"] as const) : undefined;
    const [seen, whose] = kept ?? (look === "plant" ? ([plants[subject], look] as const) : ([truth ? poses[subject] : undefined, "truck"] as const));
    shade(seen ? at.set(seen.x, seen.y, seen.z) : at, seen && night < 0.98 ? LOOKS[whose].shade : 0, 0.3 * size.place);
    for (const layer of [small, yards_, forms, poured, edges, lamps, tails]) layer.shown();

    /* The way of the truck that the camera follows. */
    const own = look === "truck" ? all[subject]?.[now[subject]!] : undefined;
    // It lies over the ground, and further down it would cross the truck's wheels.
    road.uniforms.uShow.value = own && driving(own) ? Math.min(1 - truth, smooth(clamp((drawnAt - 5) / 8))) : 0;
    if (own && driving(own)) {
      const w = wayOf(own);
      const home = own.phase === "home";
      const name = `${own.phase} ${own.plant} ${own.order}`;
      if (name !== laid) {
        laid = name;
        const bends = Array.from(w.x, (x, q) => ({ x: land.X(x), z: land.Z(w.y[q]!), y: 0, share: home ? 1 - w.t[q]! : w.t[q]! }));
        for (const q of bends) q.y = land.at(q.x, q.z) + 0.03;
        road.lay(bends);
      }
      road.uniforms.uTint.value.copy(own.load[0] ? FULL : EMPTY);
      road.uniforms.uWide.value = 0.55 * size.truck * M;
      road.uniforms.uDone.value = clamp((second - own.from) / (own.to - own.from));
    }
  };
  /** How each truck near the camera moves, and the lean of the one that it follows: angles and how fast they change. */
  const moving: Ridden[] = [];
  const lean = { roll: 0, pitch: 0, rolls: 0, pitches: 0 };
  let held = 0;
  /**
   * The body on its springs, by the truck's own clock. A loaded mixer leans some seven degrees to a g sideways and dips
   * one and a half when it brakes, and swings at a little over one beat a second.
   */
  const sprung = (s: number) => {
    const m = moving[subject];
    if (!m || !truth) return void (lean.roll = lean.pitch = lean.rolls = lean.pitches = 0);
    const [roll, pitch] = [clamp((m.pull / 9.81) * 7, -3, 3) * deg, clamp((-m.gain / 9.81) * 1.5, -1, 1) * deg];
    const n = Math.max(1, Math.ceil(s / 0.01));
    for (let i = 0; i < n; i++) {
      const dt = s / n;
      lean.rolls += ((roll - lean.roll) * 50 - lean.rolls * 4.6) * dt;
      lean.pitches += ((pitch - lean.pitch) * 80 - lean.pitches * 6.5) * dt;
      lean.roll += lean.rolls * dt;
      lean.pitch += lean.pitches * dt;
    }
  };
  const shape: Partial<MixerPose> = {};
  /** What a mixer's own parts do in each phase. */
  const poseOf = (s: Stay, i: number): Partial<MixerPose> => {
    const share = clamp((second - s.from) / (s.to - s.from || 1));
    const load = mix(s.load[0], s.load[1], share) * HALF_YARD;
    const pouring = s.phase === "pour";
    // A loaded drum turns slowly to keep the concrete alive, faster while it is filled, and backwards to let it out.
    shape.drum = (pouring ? -2.2 : s.phase === "chute" ? 2.6 : load > 0 ? 1 : 0) * drum + i;
    shape.load = load;
    const m = truth ? moving[i] : undefined;
    shape.distance = m ? m.gone : driving(s) ? (wayOf(s).long * share) / Math.max(1, size.truck) : 0;
    shape.steer = m ? m.steer : 0;
    shape.roll = m && i === subject ? lean.roll : 0;
    shape.pitch = m && i === subject ? lean.pitch : 0;
    // The lifting axle comes down to carry the load.
    shape.pusher = load > 4 ? 0 : 1;
    shape.lights = land.night > 0.25;
    // It hangs over the hopper of the pump, and over the bin that it is washed out into. In the forms of the map it swings.
    const hung = truth > 0.5 && (pouring || s.phase === "wash");
    if (hung) return Object.assign(shape, CHUTE_AT);
    shape.swing = pouring ? 0.42 * Math.sin(drum * 0.7) : 0;
    shape.slope = (pouring ? 21 : 2) * deg;
    shape.fold = shape.extensions = pouring ? 1 : 0;
    return shape;
  };

  /* ---------- Where to look from ---------- */
  const middle = V(land.X(-2600), land.at(land.X(-2600), land.Z(-1200)), land.Z(-1200));
  /** What a truck may be doing when it is worth a look, the best last. */
  const order: readonly Stay["phase"][] = ["home", "wash", "wait", "pour", "out"];
  const atWork = (i: number) => order.includes(all[i]![stayAt(all[i]!, second)]!.phase);
  /** The plant with most going on, or the loaded truck that has farthest to go. With none of those out it is one at work on a site, and then one on its way home. */
  const best = (look: Scene["look"]) => {
    const busy = all.map((stays) => stays[stayAt(stays, second)]!);
    if (look === "plant") {
      const count = plants.map((_, p) => busy.filter((s) => s.plant === p && /line|chute|rack/.test(s.phase)).length);
      return count.indexOf(Math.max(...count));
    }
    const left = busy.map((s) => (order.includes(s.phase) ? order.indexOf(s.phase) * 1e6 + s.to - second : -1));
    return left.indexOf(Math.max(...left));
  };
  const viewOf = (s: Scene): Look | (() => Look) => {
    const wide = r.narrow() ? 1.42 : 1;
    if (s.look === "city") return { at: middle, distance: LOOKS.city.from * wide, turn: -8, rise: r.narrow() ? 58 : 47 };
    if (s.look === "plant") {
      const p = plants[subject]!;
      const u = LOOKS.plant.place * M;
      const [sin, cos] = [Math.sin(p.turn), Math.cos(p.turn)];
      return { at: V(p.x + 6 * cos * u, p.y + 3 * u, p.z - 6 * sin * u), distance: LOOKS.plant.from * (r.narrow() ? 1.25 : 1), turn: p.turn / deg + 38, rise: 27 };
    }
    return () => {
      const p = poses[subject]!;
      const u = p.k * M;
      const at = V(p.x + p.dx * 3 * u, p.y + 1.6 * u, p.z + p.dz * 3 * u);
      let far = 1;
      const site = sites[working];
      if (arrived && site) {
        // On a site it looks at the work: between the truck, wherever it stands there, and the middle of the slab.
        const [k, long] = [smooth(arrived), slabs[working]![1]];
        put(site, site.y + 0.01, beside, long * 0.26 + 3, 0, spare_);
        at.lerp(over.set(spare_.x, spare_.y, spare_.z), k);
        far = mix(1, clamp(0.76 + long / 52, 1.05, 1.55), k);
      }
      return { at, distance: LOOKS.truck.from * (r.narrow() ? 1.15 : 1) * far, turn: course / deg, rise: mix(23, 27, smooth(arrived)) };
    };
  };
  /* ---------- Round a plant ---------- */
  let book: Promise<Book> | undefined;
  const pictured = () => (book ??= pictureBook(r.renderer, KINDS, light ? 64 : 128, r.draft));
  r.regained(async () => (await book)?.draw());
  /** The trees round a plant, and how far they have grown since they came, 0 to 1. */
  interface Wood {
    group: THREE.Group;
    forest?: Forest;
    up: number;
  }
  const wood = async (round: Around): Promise<Wood> => {
    const group = new THREE.Group().add((await pictured()).plant(round.woods));
    let forest: Forest | undefined;
    if (round.near.length) {
      const o: ForestOptions = { variants: 1, lod: "far", seed: 3, open: true, wind: { speed: 4, toward: [0.8, 0.6] } };
      await prepareTrees(round.near.map((t) => t.species), o);
      forest = makeForest(round.near, o);
      group.add(forest.group);
    }
    await r.prepare(group);
    return { group, forest, up: 0 };
  };
  /**
   * What stands round each plant that somebody has been to. It is fetched when they go there, and grows out of the map.
   * The ground and its buildings don't wait for the trees, whose pictures take a second or two to draw the first time.
   */
  const rounds = new Map<number, Promise<{ picture: THREE.Texture; round: Around; trees: Promise<Wood | void> }>>();
  const survey = async (i: number) => {
    void pictured();
    const [picture, record] = await Promise.all([photo(`san-antonio-${i}`, light ? 2048 : undefined), records.load(ROUNDS[i]!)]);
    const round = await slowly(makeRound(record, i, YARDS[i]!, plants[i]!, land, light));
    await r.send(picture);
    await r.send(round.under);
    await r.prepare(round.group);
    return { picture, round, trees: wood(round).catch((e) => console.warn(`Trees round ${ROUNDS[i]}: ${e}`)) };
  };
  let [there, shown] = [-1, 0];
  let trees_: Wood | undefined;
  /** Builds the stone yard, once, when the camera first comes down to where one could be seen. */
  let fetched = false;
  const pile = async () => {
    fetched = true;
    const made = await slowly(yardInSteps({ detail: "light" }));
    const group = new THREE.Group().add(made.group);
    group.visible = group.matrixAutoUpdate = false;
    solid(group);
    await r.prepare(group);
    r.scene.add(group);
    stock = { made, group, clock: 0, lit: false };
    settle();
  };
  const visit = (s: number) => {
    if (!fetched && scene && scene.look !== "city") void pile().catch((e) => console.warn(`Stone yard: ${e}`));
    const at = scene?.look === "plant" ? subject : -1;
    if (at >= 0 && !rounds.has(at)) {
      const got = survey(at);
      rounds.set(at, got);
      // Without it the map's own photograph stays.
      got.then(() => settle(), (e) => (rounds.delete(at), console.warn(`${ROUNDS[at]}: ${e}`)));
    }
    // Nowhere is no place to arrive at: the map would open where nothing stands to fill it.
    const leaving = at < 0 || there !== at;
    // Its photograph is thirty times as sharp as the map's. On the way up it goes as the camera rises.
    if (!leaving || !leaves()) shown = clamp(shown + (r.still ? 1 : leaving ? s * 2.2 : s * 1.1) * (leaving ? -1 : 1));
    shown = Math.min(shown, clamp(Math.log(SHARP[1] / Math.max(1, drawnAt)) / Math.log(SHARP[1] / SHARP[0])));
    if (there !== at && shown === 0) {
      if (around) r.scene.remove(around.group);
      [around, trees_, there] = [undefined, undefined, -1];
      if (at >= 0)
        void rounds.get(at)?.then(({ picture, round, trees }) => {
          if (subject !== at || scene?.look !== "plant" || around) return;
          land.near(picture, land.X(town.plants[at]![2]), land.Z(town.plants[at]![3]), round.under);
          [around, there] = [round, at];
          r.scene.add(round.group);
          settle();
          void trees.then((own) => {
            if (!own || around !== round) return;
            trees_ = own;
            round.group.add(own.group);
            settle();
          });
        }, () => {});
    }
    land.fade(smooth(shown));
    if (around?.cars) around.cars.scale.y = Math.max(0.001, land.shown);
    if (!trees_) return;
    trees_.forest?.step(s);
    trees_.up = clamp(trees_.up + (r.still ? 1 : s * 1.1));
    trees_.group.scale.y = Math.max(0.001, land.shown * smooth(trees_.up));
  };
  /* ---------- Along with a truck ---------- */
  const before = V(0, 0, 0);
  /**
   * Down with a truck the map lies behind everything that stands on it and comes up out of it. Its hills are drawn four
   * times as high as they are, and would hide the truck.
   */
  let behind = false;
  const back = (to: boolean) => {
    if (to === behind) return;
    behind = to;
    land.group.children.forEach((o, i, list) => {
      o.renderOrder = behind ? i - 20 : i;
      o.onAfterRender = () => {
        if (!behind || i < list.length - 1) return;
        // What was drawn last may have left the depth shut, and then nothing would be cleared.
        r.renderer.state.buffers.depth.setMask(true);
        r.renderer.clearDepth();
      };
    });
  };
  const follow = (s: number) => {
    const p = poses[subject]!;
    const on = scene?.look === "truck";
    if (on && !ride) {
      ride = makeRide(town, net, land, YARDS, gates.map((g) => g.drive), () => lots, fog, pictured, r.prepare, light, counts, () => second / 60);
      ride.onUp = () => settle();
      r.scene.add(ride.group);
      void slowly(othersInSteps(net, joints, counts, { uSky: land.sky.uSky, uDim: land.sky.uDim }, light)).then(async (made) => {
        await r.prepare(made.group);
        made.group.visible = false;
        r.scene.add(made.group);
        others = made;
        settle();
      }).catch((e) => console.warn(`Cars: ${e}`));
      void (async () => {
        for (const coarse of [light, true]) {
          const made = await slowly(siteInSteps(coarse));
          made.group.visible = made.group.matrixAutoUpdate = false;
          await r.prepare(made.group);
          r.scene.add(made.group);
          grounds.push({ made, at: -1 });
          settle();
        }
      })();
    }
    if (!ride) return;
    const [x, y] = [p.x / M, -p.z / M];
    if (on && riding !== subject) {
      if (!ride.shown) [riding, landed] = [subject, false];
      // Another truck near by stands on the same ground, and that stays.
      else if (ride.ready(x, y) && before.distanceTo(at.set(p.x, 0, p.z)) < 4) [riding] = [subject, before.copy(at)];
    }
    if (on && riding === subject) {
      ride.near(x, y);
      // Somebody has moved the clock, and the truck is somewhere else.
      if (landed && before.distanceTo(at.set(p.x, 0, p.z)) > 1.5) [landed, ride.shown] = [false, 0];
      // Until it is all there it comes up under the truck's wheels, wherever those are: a truck still goes from its place
      // on the map to the one in its lane, and the map's hills are higher than they are.
      if (ride.ready(x, y) && (!landed || ride.shown < 1)) {
        ride.land(x, y, charted(p.x, p.z), p.deck);
        landed = true;
      }
    } else if (!ride.shown && riding >= 0) {
      ride.near();
      riding = -1;
    }
    if (riding === subject || riding < 0) before.set(p.x, 0, p.z);
    // The street that the camera leaves goes once that is on its way.
    const stays = on && !r.still && landed && riding !== subject && Math.hypot(r.camera.position.x - before.x, r.camera.position.z - before.z) < 1.4 && drawnAt < TRUE.truck;
    // On the way up to somewhere far off it stays until the camera is high enough for the map.
    const rises = !(on && riding === subject) && leaves() && drawnAt < 2.4;
    if (!stays && !rises) ride.shown = clamp(ride.shown + (on && riding === subject && landed && drawnAt < 4 ? (r.still ? 1 : s * 1.6) : -(s * 3 + (r.still ? 1 : 0))));
    back(ride.shown > 0 || railed === 1);
    ride.step(r.still ? 1 : s, r.camera, 1.12, poses[riding] ?? p, on && !rises ? 1 : Math.max(1, drawnAt));
    land.group.visible = !ride.alone;
  };
  /** The site that the truck works at, and how far the camera has turned to it, 0 to 1. */
  let [working, arrived, beside] = [-1, 0, 0];
  const spare_ = pose();
  /** Behind the truck and to one side. It comes round after it when the truck turns. */
  const steer = (s: number) => {
    const p = poses[subject];
    if (scene?.look !== "truck" || !p) return void (arrived = 0);
    const own = all[subject]?.[now[subject]!];
    const here = own !== undefined && /wait|pour|wash/.test(own.phase);
    // Another truck, or another hour, and it is a site somewhere else.
    if (here ? working !== own.order : !sites[working] || Math.hypot(sites[working]!.x - p.x, sites[working]!.z - p.z) > 1.4) [working, arrived] = [here ? own.order : -1, 0];
    if (here) beside += ((own.phase === "pour" ? 0 : (own.phase === "wait" ? 2.6 : -2.6) * Math.min(3, own.slot + 1)) - beside) * (s && arrived ? 1 - Math.exp(-s * 1.4) : 1);
    arrived = clamp(arrived + (here ? 1 : -1) * (s ? s / 1.6 : 1));
    const wanted = Math.atan2(p.dx, p.dz) + Math.PI - 0.7;
    const off = Math.atan2(Math.sin(wanted - course), Math.cos(wanted - course));
    course += off * (s ? 1 - Math.exp(-s * 0.7) : 1);
  };

  /* ---------- Labels ---------- */
  const over = V(0, 0, 0);
  const above = V(0, 0, 0);
  const names = town.roads.map(([name, x, y]) => ({ at: V(land.X(x), land.at(land.X(x), land.Z(y)) + 1, land.Z(y)), html: name, cls: "road" }));
  const said = (i: number): Pin | undefined => {
    if (i < plants.length) {
      const p = plants[i]!;
      const here = all.map((stays, t) => stays[now[t]!]!).filter((s) => s.plant === i && !driving(s) && !/wait|pour|wash/.test(s.phase));
      const under = here.find((s) => s.phase === "chute");
      const what = under ? `loading ${yards(under.load[1])} yd³` : `${here.length || "no"} truck${here.length === 1 ? "" : "s"} in`;
      return { at: over.set(p.x, tops[i]! + mix(17, 27, paved.uTrue.value) * size.place * M, p.z).clone(), html: `<b>${street(town.names[i]!)}</b><i>${what}</i>`, cls: under ? "go" : "" };
    }
    if (i < plants.length + sites.length) {
      const [q, s] = [i - plants.length, state[i - plants.length]!];
      if (!s.known || s.off) return;
      const p = sites[q]!;
      const what = s.idle ? `crew waiting ${Math.round(s.idle / 60)} min` : s.poured >= s.ordered ? `${yards(s.ordered)} yd³ placed` : s.poured ? `${yards(Math.floor(s.poured))} of ${yards(s.ordered)} yd³` : `${yards(s.ordered)} yd³ from ${time(day.orders[q]![3])}`;
      return { at: V(p.x, p.y + (s.ordered / 2) * 0.0056 * size.place + 0.4 * size.place * M, p.z), html: `<b>Site ${q + 1}</b><i>${what}</i>`, cls: s.idle ? "no" : s.pouring ? "go" : "" };
    }
    const q = i - plants.length - sites.length;
    const s = all[q]?.[now[q]!];
    if (!s) return;
    const p = poses[q]!;
    const min = (v: number) => `${Math.max(1, Math.round(v / 60))} min`;
    const load = `${yards(s.load[0])} yd³`;
    const what = {
      yard: "in the yard",
      dump: "emptying its drum",
      line: "waiting for the chute",
      chute: `loading ${yards(s.load[1])} yd³`,
      rack: `${load}, slump check`,
      out: `${load} to site ${s.order + 1}, there in ${min(s.to - second)}`,
      wait: `${load}, waiting to pour`,
      pour: `pouring ${load}`,
      wash: "washing out",
      home: s.load[0] ? `${load} refused, going back` : `empty, back in ${min(s.to - second)}`,
    }[s.phase];
    return { at: () => above.set(p.x, p.y + 4.6 * p.k * M, p.z), html: `<b>Truck ${q + 1}</b><i>${what}</i>`, cls: s.load[0] ? "go" : "" };
  };
  const pins = () => {
    if (!scene) return;
    const list: Pin[] = [];
    if (pointed >= 0) {
      const p = said(pointed);
      if (p) list.push({ ...p, cls: `${p.cls} at` });
    }
    if (scene.look === "city") {
      const worst = state.reduce((m, s, i) => (s.idle > (state[m]?.idle ?? 240) ? i : m), -1);
      if (worst >= 0) list.push(said(plants.length + worst)!);
      if (!r.narrow()) plants.forEach((_, i) => pointed !== i && list.push(said(i)!));
      list.push(...names.slice(0, r.narrow() ? 5 : 8));
    } else list.push(...[said(scene.look === "plant" ? subject : plants.length + sites.length + subject)].filter((p) => p !== undefined));
    r.pins(list);
  };

  /* ---------- Hands ---------- */
  const spots: THREE.Vector3[] = [];
  const none = V(0, 1e6, 0);
  r.pick(
    () => {
      spots.length = 0;
      plants.forEach((p, i) => spots.push(V(p.x, tops[i]! + 4 * size.place * M, p.z)));
      sites.forEach((p, i) => spots.push(state[i]?.known && !state[i]!.off ? V(p.x, p.y, p.z) : none));
      // Trucks that stand in a yard don't get in the way of picking the plant.
      poses.forEach((p, i) => spots.push(all[i] && (driving(all[i]![now[i]!]!) || scene?.look !== "city") ? V(p.x, p.y, p.z) : none));
      return spots;
    },
    24,
    (i) => {
      const t = i - plants.length - sites.length;
      if (i < plants.length) choose({ look: "plant", pick: `plant ${i}` });
      else if (t >= 0) choose({ look: "truck", pick: `truck ${t}` });
    },
    (i) => {
      pointed = i;
      pins();
    },
  );

  /** The ground round what the camera flies to, or away from, as it is seen from the air. */
  const lay = (s: number) => {
    const p = scene?.look === "truck" ? poses[subject] : scene?.look === "plant" ? plants[subject] : undefined;
    if (p) between.round(p.x / M, -p.z / M);
    between.step(r.still ? 1 : s, drawnAt, leaves());
  };

  /** Nothing moves by itself with reduced motion, so whatever has come up is put in place at once. */
  const settle = () => {
    if (r.still && scene) {
      for (let i = 0; i < 2; i++) {
        visit(0);
        lay(0);
        follow(0);
        show(0);
        steer(0);
      }
      for (const w of grounds) if (w.made.group.visible) w.made.step(0.01);
      pins();
    }
    r.poke();
  };
  let [since, told] = [0, -1];
  r.always((s) => {
    if (!scene) return;
    // On the way up the day goes faster the higher the camera is, or the truck would be gone with the first picture.
    const rises = leaves() && r.gliding() < 1;
    const usual = rises ? LOOKS.city.pace * clamp(r.distance() / (LOOKS.city.from * (r.narrow() ? 1.4 : 1))) ** 0.72 : LOOKS[scene.look].pace;
    if (playing) {
      const own = scene.look === "truck" && !rises ? all[subject]?.[now[subject]!] : undefined;
      // Following a truck, the time it stands still goes by faster.
      const pace = usual * (own && !driving(own) ? 12 : 1);
      second = Math.min(end, second + s * pace);
      if (second >= end) playing = false;
      const minute = Math.floor(second / 60);
      if (minute !== told || !playing) tell({ at: (told = minute) + 0.5, play: playing });
    }
    steer(s);
    drawnAt = r.distance();
    visit(s);
    lay(s);
    follow(s);
    sprung(playing ? s * usual : s);
    show(s);
    for (const w of grounds) if (w.made.group.visible) w.made.step(s);
    if (stock?.group.visible) stock.made.set(feeding((stock.clock += s)));
    since += s;
    if (since > 0.2) {
      since = 0;
      pins();
    }
  });

  const update = (next: Scene) => {
    const was = scene;
    scene = next;
    if (was?.game !== next.game) open(next.day);
    // Only a whole minute comes from the reader.
    if (!was || (Number.isInteger(next.at) && next.at !== was.at)) second = clamp(next.at, DAWN, DUSK) * 60;
    if (next.play && !playing && second >= end) second = DAWN * 60;
    playing = next.play && !r.still;
    if (r.still && next.play) tell({ play: false });
    // By the other plan the truck may stand in its yard by now. Then one that is at work comes instead.
    const idle = !!was && was.by !== next.by && next.look === "truck" && !atWork(subject) && atWork(Math.max(0, best("truck")));
    const moved = idle || !was || was.look !== next.look || was.pick !== next.pick;
    const [kind, number] = next.pick.split(" ");
    if (moved && next.look !== "city") subject = kind === next.look && !idle ? Number(number) : Math.max(0, best(next.look));
    if (moved) arrived = 0;
    if (moved && was) {
      const view = viewOf(next);
      const { at: goal, distance } = typeof view === "function" ? view() : view;
      afar = ready = Math.hypot(goal.x - r.camera.position.x, goal.z - r.camera.position.z) > 8 * Math.max(distance, drawnAt);
    }
    // Twice, since the camera wants to know where the truck is before there is a picture.
    show(0);
    if (moved) {
      steer(0);
      r.go(viewOf(next), !was, next.look === "city" || was?.look === "city" ? 2600 : 1600);
      ready = false;
    }
    pins();
    settle();
  };

  r.go(viewOf({ look: "city" } as Scene), true);
  land.light(40, 140);
  land.from(LOOKS.city.from);
  bars = columns([V(0, -90, 0)]);
  r.scene.add(bars.mesh);
  await r.start();
  void Promise.resolve().then(async () => {
    const made = await slowly(flowInSteps(net, joints, counts, land));
    await r.prepare(made.mesh);
    r.scene.add(made.mesh);
    flow = made;
    settle();
  }).catch((e) => console.warn(`Traffic: ${e}`));
  // The large mixers are only seen up close, so they are built once the map is up.
  void slowly(mixerParts({ detail: light ? "light" : "near" })).then(async (mixer) => {
    const made = convoy(mixer, REAL);
    solid(made.group);
    await r.prepare(made.group);
    r.scene.add(made.group);
    real = made;
    if (!PLAIN) return;
    const more = convoy(await slowly(mixerParts({ detail: "light" })), PLAIN);
    solid(more.group);
    await r.prepare(more.group);
    r.scene.add(more.group);
    plain = more;
  });
  return { update };
}
