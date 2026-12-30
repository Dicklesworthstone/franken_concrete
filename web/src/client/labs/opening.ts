/**
 * The place behind the headline: a ready-mix plant and the three jobs it serves, on the morning of September 8, 2026, with
 * the sun where it stood over Pittsburgh. The engine's own times decide where every truck is. Between them each machine
 * runs at its own true speed, whatever the clock does.
 *
 * Metres, y up, in the plant's frame: trucks load over the origin and leave towards +z.
 */
import * as THREE from "three";
import type { Site, Trip } from "../../scenarios/day";
import { sites } from "../../scenarios/day";
import { fair } from "../../models/fair-sky";
import { fleetInSteps } from "../../models/fleet";
import { FOOTING, footingInSteps, type Footing } from "../../models/footing";
import { EARTH } from "../../models/building-earth";
import { CHUTE_SLOPE, HANDS, jobsiteInSteps, type Jobsite } from "../../models/jobsite";
import { morningLight, sunAt } from "../../models/light";
import { Noise3 } from "../../models/maths";
import type { MixerPose } from "../../models/mixer";
import { batching, plantInSteps, PLANT, type Plant } from "../../models/plant";
import { feeding, yardInSteps, YARD, type Yard } from "../../models/plant-yard";
import { AMONG, APART, DISTANT, landInSteps, road, tracks, wood } from "../../models/scenery";
import { meadow } from "../../models/meadow";
import { gathering } from "../../models/gather";
import { slowly } from "../../models/slowly";
import { crewInSteps, type Crew } from "../../models/standing-crew";
import { makeForest, prepareTrees, type Forest, type Placement, type Species } from "../../models/trees";
import { FLOOR as SLAB, warehouseInSteps, type Warehouse } from "../../models/warehouse";
import { carsInSteps, type Parked } from "../../models/cars";
import { shadeUnder } from "../../models/under";
import { makeSlide, makeStream } from "./pour-flow";
import { breathe, clamp, mix, room, smooth, V, type Lab, type Look, type Pin, type Stage } from "./stage";
import type { Layout } from "../link";
import { direct, firstTrouble, pace, paceAt, shotAt, type Shot } from "../direct";
import { FLOOR, FOOTING_AT, PER_YARD, place, ROAD, TOWER_AT, worn, type Place } from "../routes";

/** What the page may say: a new answer from the engine, or where the clock is and whether it runs. */
export interface Morning {
  trips?: Trip[];
  outage?: number;
  at?: number;
  playing?: boolean;
}
/** What the scene says back: the minute it shows, and the first one at which a new answer differs from the last. */
export interface Moment {
  at?: number;
  trouble?: number;
}
export const END = 130;
/** Seconds the last picture stays before the morning starts again. */
const REST = 4;
const YARDS = 0.764555;
const deg = Math.PI / 180;

/* ---------- The sun ---------- */

/** The scene's north lies this much to the left of its -z. */
const NORTH = -45;
const lightAt = (minute: number) => {
  const { elevation, azimuth } = sunAt(new Date(Date.UTC(2026, 8, 8, 11, minute)), 40.4406, -79.9959);
  const light = morningLight({ elevation, azimuth: azimuth + NORTH });
  return { ...light, exposure: light.exposure * 1.2 };
};

/* ---------- The ground ---------- */

const GROUND = -0.08;
const { slab } = PLANT;
/** Height of whatever a wheel stands on. The plant's slab lies a little over the ground around it, and so does the road. */
function levelAt(x: number, z: number): number {
  const over = (d: number) => smooth(clamp(1 - d / 1.6));
  const onSlab = over(Math.max(slab.x0 - x, x - slab.x1, slab.z0 - z, z - slab.z1));
  const onRoad = over(Math.abs(z - ROAD.z) - ROAD.wide / 2);
  return mix(GROUND, 0, onSlab) + onRoad * 0.055;
}
/** Low hills all round, as along the rivers there. */
const hill = (x: number, z: number) => {
  const far = Math.hypot(x, z);
  return far < 300 ? 0 : smooth(clamp((far - 300) / 900)) * (34 + 46 * hills.fbm(x / 520, 2, z / 520, 4));
};
const hills = new Noise3(61);
/** How deep in the woods a place is, m. They stand back from the sites and the road, and leave a few fields open. */
const inWoods = (x: number, z: number) => {
  const wave = 13 * hills.fbm(x / 46, 7, z / 46, 3);
  const clearing = Math.max(Math.abs(x + 2) - 158, z > 0 ? z - 101 : -z - 84);
  // Meadows lie to the east, so that the sun gets to all four places soon after it is up.
  const [ex, ez] = [x + 150, z + 56];
  const east = clamp((1 - Math.abs(Math.atan2(ex, ez) / deg - 132) / 36) * 7) * clamp((430 - Math.hypot(ex, ez)) / 12);
  const field = 130 * (0.24 - hills.fbm(x / 210 + 3, 5, z / 210, 2)) * smooth(clamp((Math.hypot(x, z) - 260) / 200)) + 400 * (1 - smooth(clamp((Math.hypot(x, z) - 260) / 200)));
  return Math.min(clearing + wave, Math.abs(z - ROAD.z - roadBend(x)) - 15 + wave * 0.4, field, 20 - 60 * east + wave);
};
/** How far the public road has left its straight line, m. */
const roadBend = (x: number) => (x < -260 ? 0.075 * (-260 - x) + 0.00016 * (260 + x) ** 2 : x > 260 ? 0.09 * (x - 260) + 0.00014 * (x - 260) ** 2 : 0);
const paddock = (x0: number, z0: number, x1: number, z1: number) => (c: CanvasRenderingContext2D, grow: number) => c.fillRect(x0 - grow, z0 - grow, x1 - x0 + 2 * grow, z1 - z0 + 2 * grow);

function* ground() {
  const lines = worn();
  const picture = tracks([0, 5], 330, 1536, (c) => {
    // Each patch is laid on in passes that grow outward, which leaves the noise something to fray.
    const soft = (color: string, draw: (c: CanvasRenderingContext2D, grow: number) => void) => {
      c.fillStyle = c.strokeStyle = `rgb(${color} / 0.27)`;
      for (const grow of [3.2, 1.6, 0.4, -0.8]) draw(c, grow);
    };
    const along = (path: readonly (readonly [number, number])[], wide: number) => (c: CanvasRenderingContext2D, grow: number) => {
      c.lineWidth = wide + 2 * grow;
      c.beginPath();
      for (const [x, z] of path) c.lineTo(x, z);
      c.stroke();
    };
    const [stone, dirt] = ["0 255 0", "255 0 0"];
    soft(stone, paddock(slab.x0 - 6, slab.z0 - 15, 38, slab.z1 + 12));
    soft(stone, paddock(-68, 25, -4, 36));
    soft(stone, paddock(88, -36, 139, 34));
    soft(stone, (g, grow) => {
      g.save();
      g.translate(YARD.at.x, YARD.at.z);
      g.rotate(-YARD.at.ry);
      const a = YARD.apron;
      paddock(a.x0 - 3, a.z0 - 2, a.x1 + 2, a.z1 + 4)(g, grow);
      g.restore();
    });
    soft(dirt, paddock(TOWER_AT.x - 22, TOWER_AT.z - 26, -73, TOWER_AT.z + 23));
    soft(dirt, paddock(-32, 55, 32, 90));
    for (const l of lines.yard) soft(stone, along(l, 5));
    // Gravel shoulders, and nothing growing through the asphalt or under what brings its own ground.
    soft(stone, along([[-170, ROAD.z], [170, ROAD.z]], ROAD.wide + 0.8));
    soft(dirt, paddock(FOOTING_AT.x - EARTH.halfX, FOOTING_AT.z - EARTH.halfZ, FOOTING_AT.x + EARTH.halfX, FOOTING_AT.z + EARTH.halfZ));
    for (const l of lines.sites) soft(dirt, along(l.filter(([, z]) => Math.abs(z - ROAD.z) > 5), 4.6));
    // Two ruts under every way.
    c.strokeStyle = "rgb(0 0 255 / 0.3)";
    c.lineWidth = 0.75;
    for (const l of [...lines.yard, ...lines.sites])
      for (const s of [-0.98, 0.98]) {
        c.beginPath();
        l.forEach(([x, z], i) => {
          const [a, b] = [l[Math.max(0, i - 1)]!, l[Math.min(l.length - 1, i + 1)]!];
          const n = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
          c.lineTo(x + ((b[1] - a[1]) / n) * s, z - ((b[0] - a[0]) / n) * s);
        });
        c.stroke();
      }
    // They fade before the plant's slab, which has tracks of its own.
    c.globalCompositeOperation = "multiply";
    c.fillStyle = "rgb(255 255 150)";
    for (const grow of [4.6, 3.6, 2.7, 1.9, 1.1]) {
      paddock(slab.x0, slab.z0, slab.x1, 12)(c, grow);
      paddock(-4.6, 11, 4.6, slab.z1)(c, grow);
    }
  });
  const own = 0.4;
  const mesh = yield* landInSteps({
    kind: "grass",
    radius: 2200,
    height: hill,
    worn: { kind: "wood", at: (x, z) => clamp(inWoods(x, z) / 9 + 0.4) },
    tracks: picture,
    cut: [
      [slab.x0 + own, slab.z0 + own, slab.x1 - own, 12 - own],
      [-4.6 + own, 11, 4.6 - own, slab.z1 - own],
      [FOOTING_AT.x - EARTH.halfX + EARTH.rim, FOOTING_AT.z - EARTH.halfZ + EARTH.rim, FOOTING_AT.x + EARTH.halfX - EARTH.rim, FOOTING_AT.z + EARTH.halfZ - EARTH.rim],
    ],
  });
  mesh.position.y = GROUND;
  return { mesh, picture };
}

/* ---------- Woods, and trees near by ---------- */

const WOODS: Species[] = ["redoak", "sugarmaple", "redmaple", "poplar", "blackcherry", "whiteash", "hemlock"];
/** What grows up at their edge. */
const BRUSH: Species[] = ["redmaple", "blackcherry", "whiteash"];
const NEAR: Placement[] = (
  [
    ["redmaple", 58, 8, 11], ["sugarmaple", 72, 16, 14], ["redmaple", 66, -2, 10], ["redoak", 150, -120, 19], ["whiteash", 96, -170, 18], ["sugarmaple", 210, -90, 17],
    ["poplar", -10, -78, 25], ["hemlock", -16, -84, 19], ["redoak", -20, -72, 18], ["redmaple", -38, -74, 13], ["sugarmaple", -56, -72, 16], ["hemlock", -66, -66, 17],
    ["sugarmaple", 52, 60, 15], ["redoak", 66, 66, 18], ["redmaple", 43, 66, 12], ["blackcherry", 84, 62, 14], ["whiteash", 100, 70, 17], ["redmaple", 118, 64, 13], ["poplar", 132, 72, 23],
    ["redoak", -46, 66, 17], ["sugarmaple", -60, 60, 14], ["redmaple", -74, 68, 12], ["whiteash", -92, 62, 18], ["poplar", -110, 70, 24], ["redoak", -128, 60, 17], ["blackcherry", -56, 14, 12], ["redmaple", -62, 6, 11],
    ["redoak", 76, 30, 16], ["sugarmaple", 70, 24, 13], ["redmaple", -100, 24, 12], ["sugarmaple", -114, 16, 15], ["redoak", -130, 6, 18], ["hemlock", -138, -12, 17],
  ] as [Species, number, number, number][]
).map(([species, x, z, height]) => ({ species, x, z, height, y: GROUND }));

const CARS: Parked[] = [
  { kind: "pickup", x: 13.2, z: -16.4, yaw: 0.02 }, { kind: "sedan", x: 10.2, z: -16.3, yaw: Math.PI }, { kind: "pickup", x: 7.4, z: -16.5, yaw: -0.03, color: "#e9e9e6" },
  { kind: "pickup", x: -90, z: -66, yaw: 1.55 }, { kind: "van", x: -90, z: -62.6, yaw: 1.6, color: "#e9e9e6" }, { kind: "pickup", x: -90.4, z: -69.6, yaw: 1.5 },
  { kind: "pickup", x: -25, z: 90, yaw: 0.6 }, { kind: "wagon", x: -21.4, z: 91, yaw: 0.55 },
  { kind: "pickup", x: 128, z: 26, yaw: 0.1, color: "#e9e9e6" }, { kind: "pickup", x: 131.5, z: 26.4, yaw: 0.05 },
];

/* ---------- A place that is built twice ---------- */

/** What stands somewhere, as it is drawn from afar and, once there was time to build it, from near by. */
class Stand<T extends { group: THREE.Group }> {
  now: T;
  private full?: T;
  constructor(readonly at: THREE.Vector3, private readonly near: number, private readonly far: T, private readonly parent: THREE.Object3D, private readonly put: (g: THREE.Group) => void) {
    this.now = far;
    this.add(far);
  }
  private add(t: T) {
    this.put(t.group);
    this.parent.add(t.group);
  }
  better(t: T) {
    this.full = t;
    this.add(t);
    t.group.visible = false;
  }
  /** Shows the finer one when the camera is near. Says whether that changed. */
  look(eye: THREE.Vector3): boolean {
    const want = this.full && eye.distanceTo(this.at) < (this.now === this.full ? this.near * 1.12 : this.near) ? this.full : this.far;
    if (want === this.now) return false;
    this.now.group.visible = false;
    want.group.visible = true;
    this.now = want;
    return true;
  }
}

/** Metres from which the simpler model is drawn. A truck is then a hundred pixels long, and the plant a hundred and fifty high. */
const PLAIN_FROM = { truck: 110, plant: 170 };

/* ---------- The scene ---------- */

/**
 * The middle of what the headline and the console leave free, as shares of the stage from its own middle. Up to 960 pixels
 * they stand above and below the stage and cover nothing.
 */
export function free({ width, height, covers }: Layout): [x: number, y: number] {
  let [left, bottom] = [0, height];
  for (const c of covers) {
    if (c.side === "below") bottom = c.top;
    else if (!c.side) left = Math.max(left, c.right);
  }
  // Never so far that the picture shows mostly what it is not about.
  return [clamp(left / width / 2, 0, 0.23), -clamp((height - bottom - 64) / height / 2, 0, 0.14)];
}

interface Truck {
  at: Place;
  rolled: number;
  drum: number;
  /** How far the chute is out, 0 to 1. */
  out: number;
  level: number;
  /** Which of the fleets it is drawn from. */
  form: number;
}

export default async function (stage: Stage): Promise<Lab> {
  let weather = lightAt(0);
  const r = room(stage, { fov: 30, narrow: (l) => !l.covers.length, offset: (n, l) => (n ? [0, -0.1] : free(l)), sway: 1.6, rise: [2.5, 60], zoom: [0.45, 1.7], weather, depth: 2400 });
  const { scene, camera } = r;
  const air = r.air!;
  const light = r.detail === "light";
  const wind = { speed: 3.2, toward: [0.8, 0.6] as const };

  /* The trees take longest, and grow beside everything else. */
  // At the woods' edge they are drawn as trees; behind it, and on the hills, they make up the canopy.
  const edge = { ...DISTANT, ...APART, variants: light ? 1 : 2 };
  const deep = { ...DISTANT, ...AMONG, lod: "speck" as const, variants: 1, shadows: false };
  const brush = { ...DISTANT, ...APART, lod: "speck" as const, variants: 1 };
  const roadside = { ...APART, variants: 1, smooth: true, wind, ...(light ? { lod: "far" as const, late: true } : {}) };
  const grown = Promise.all([prepareTrees(WOODS, roadside), prepareTrees(WOODS, edge), prepareTrees(WOODS, deep), prepareTrees(BRUSH, brush), light || prepareTrees(WOODS, { ...roadside, lod: "mid" })]);
  /** The graphics card gets ready for each thing while the next is built. */
  const early = (o: THREE.Object3D) => void r.prepare(o).catch((error) => console.warn(error));

  const lawn = await slowly(ground());
  scene.add(lawn.mesh);
  scene.add(road([-1500, -1100, -800, -600, -440, -340, -260, 0, 260, 340, 440, 600, 800, 1100, 1500].map((x) => [x, ROAD.z + roadBend(x)] as const), { width: ROAD.wide, lift: 0.007, height: (x, z) => GROUND + hill(x, z) }));
  const grass = light ? undefined : meadow({ y: GROUND, bare: lawn.picture, wind: wind.toward });
  if (grass) scene.add(grass.mesh);
  // The yard's two lamp posts really light it.
  const posts = [[-3.4, 12.6, 1.4, 5.2], [6.6, -10.6, 1.2, -1.5]].map(([x, z, tx, tz]) => {
    const l = new THREE.SpotLight("#ffe9c9", 0, 46, 1.05, 0.7, 1.7);
    l.position.set(x!, 8.75, z!);
    l.target.position.set(tx!, 0, tz!);
    scene.add(l, l.target);
    l.target.updateMatrixWorld();
    return l;
  });
  await breathe();

  // Shaders differ with and without fog.
  const sky = fair(scene, air, 1500, { seed: 9 });
  early(scene);

  /* What the first picture shows: the plant, its yard, and the trucks. */
  const none = () => {};
  const plantAt = V(0, 4, 0);
  const plants = new Stand<Plant>(plantAt, PLAIN_FROM.plant, await slowly(plantInSteps({ detail: "light", noWash: true })), scene, none);
  early(plants.now.group);
  if (!light) {
    const full = await slowly(plantInSteps({ detail: "full", noWash: true }));
    plants.better(full);
    early(full.group);
  }
  await breathe();
  const yard: Yard = await slowly(yardInSteps({ detail: "light" }));
  scene.add(yard.group, shadeUnder("plant"));
  early(yard.group);
  await breathe();
  /** The trucks as they are seen from far away and, on a large screen, from near by. */
  const fleets = [await slowly(fleetInSteps(4, { detail: light ? "near" : "light" }))];
  if (!light) fleets.push(await slowly(fleetInSteps(4, { detail: "middle" })));
  for (const f of fleets) {
    for (const t of f.trucks) scene.add(t);
    early(f.trucks[0]!);
  }
  await breathe();

  const tower = new Stand<Jobsite>(V(TOWER_AT.x, 6, TOWER_AT.z), 105, await slowly(jobsiteInSteps({ detail: "light" })), scene, (g) => g.position.set(TOWER_AT.x, GROUND, TOWER_AT.z));
  await breathe();
  const footings = new Stand<Footing & { crew: Crew }>(V(FOOTING_AT.x, 0, FOOTING_AT.z), 70, await slowly(manned("light")), scene, (g) => {
    g.position.set(FOOTING_AT.x, GROUND, FOOTING_AT.z);
    g.rotation.y = FOOTING_AT.yaw;
  });
  await breathe();
  // Mirrored, which puts its finished side and its wall away from the morning sun.
  const floors = new Stand<Warehouse>(V(FLOOR.strip, 1, FLOOR.from - 12), 80, await slowly(warehouseInSteps({ detail: "light" })), scene, (g) => {
    g.position.set(FLOOR.strip, GROUND, FLOOR.from);
    g.rotation.y = Math.PI / 2;
    g.scale.z = -1;
  });
  for (const s of [tower, footings, floors]) early(s.now.group);
  const parked = (await slowly(carsInSteps(CARS, "far"))).group;
  parked.position.y = GROUND;
  scene.add(parked);
  await breathe();

  const stream = makeStream(true);
  const slide = makeSlide(1.5, 0.2, 0.07);
  scene.add(stream.group, slide.mesh);

  /* Trees come when they are ready. */
  let woods: Forest | undefined;
  /** The trees at the woods' edge. Their shadows only show from high up. */
  const rim: THREE.Group[] = [];
  const plantTrees = async () => {
    const height = (x: number, z: number) => GROUND + hill(x, z);
    await grown;
    const [first, last] = [10, 900];
    for (const [options, trees] of [
      [edge, wood({ apart: light ? 11 : 8, reach: 330, mix: WOODS, seed: 5, height, where: (x, z) => inWoods(x, z) > 2 && inWoods(x, z) < first, inside: inWoods })],
      [deep, wood({ apart: light ? 22 : 16.5, reach: last, mix: WOODS, seed: 6, height, size: [0.95, 1.3], where: (x, z) => inWoods(x, z) >= (Math.hypot(x, z) < 330 ? first : 4), inside: inWoods })],
      // Bushes: many stems from the ground, which a sapling sunk to its lowest limbs looks like.
      [brush, wood({ apart: light ? 6 : 3.4, reach: 300, mix: BRUSH, seed: 7, height, size: [0.13, 0.3], where: (x, z) => Math.abs(inWoods(x, z) - 1.5) < 4 }).map((t) => ({ ...t, y: t.y! - t.height! * 0.16, crown: t.height! * 0.44 }))],
    ] as const)
      {
        const { group } = makeForest(trees, options);
        scene.add(group);
        if (options === edge) rim.push(group);
        await breathe();
      }
    woods = makeForest(light ? NEAR.filter((_, i) => i % 2 === 0) : NEAR, roadside);
    // Where the camera is going to stand first.
    const { at, distance, turn, rise } = lookAt(shotAt(shots, minute))();
    await woods.settle(V(at.x + Math.sin(turn * deg) * distance, at.y + distance * Math.sin(rise * deg), at.z + Math.cos(turn * deg) * distance));
    scene.add(woods.group);
  };

  /* ---------- What the engine said ---------- */
  let trips: Trip[] = [];
  let shots: Shot[] = [];
  let rate: Float32Array | undefined;
  let running = false;
  let [outage, minute, seconds] = [0, 0, 0];
  const fleetNow: Truck[] = fleets[0]!.trucks.map(() => ({ at: undefined as unknown as Place, rolled: 0, drum: 0, out: 0, level: 0, form: 0 }));

  /** Yards in place on each job at this minute. */
  const placed = (): Record<Site, number> => {
    const sum = { tower: 0, footing: 0, slab: 0 };
    for (const t of trips) if (t.actual.finish != null && minute >= t.actual.finish) sum[t.pour] += t.yards;
    for (const { at } of fleetNow) if (at?.doing === "pouring" && at.trip) sum[at.trip.pour] += at.trip.yards - at.yards;
    return sum;
  };
  const ordered = (s: Site) => trips.reduce((n, t) => n + (t.pour === s ? t.yards : 0), 0);

  /* ---------- Trucks ---------- */
  const chuteOf: Record<Site, Partial<MixerPose>> = {
    tower: { swing: 0, slope: CHUTE_SLOPE, fold: 0, extensions: 0 },
    footing: { swing: 0, slope: 23 * deg, fold: 1, extensions: 2 },
    slab: { swing: 88 * deg, slope: 19 * deg, fold: 1, extensions: 1 },
  };
  const drawTrucks = (dt: number, jumped: boolean) => {
    fleetNow.forEach((t, i) => {
      const was = t.at;
      const p = (t.at = place(trips, i, minute));
      const away = Math.hypot(camera.position.x - p.x, camera.position.y, camera.position.z - p.z);
      t.form = away < PLAIN_FROM.truck * (t.form ? 1.08 : 1) ? fleets.length - 1 : 0;
      fleets.forEach((f, k) => (f.trucks[i]!.visible = k === t.form));
      const fleet = fleets[t.form]!;
      const group = fleet.trucks[i]!;
      const [sx, sz] = [Math.sin(p.heading), Math.cos(p.heading)];
      if (was && !jumped) t.rolled += (p.x - was.x) * sx + (p.z - was.z) * sz;
      t.drum += (p.rpm / 60) * 2 * Math.PI * dt;
      const pours = p.doing === "pouring";
      t.out = jumped ? Number(pours) : clamp(t.out + (pours ? dt / 1.6 : -dt / 1.1));
      const chute = p.trip ? chuteOf[p.trip.pour] : undefined;
      const out = smooth(t.out);
      const [front, back] = [levelAt(p.x + sx * 2.7, p.z + sz * 2.7), levelAt(p.x - sx * 3.1, p.z - sz * 3.1)];
      group.position.set(p.x, back + ((front - back) * 3.1) / 5.8, p.z);
      group.rotation.set(-Math.atan((front - back) / 5.8), p.heading, 0, "YXZ");
      fleet.set(i, {
        drum: t.drum,
        load: p.yards * YARDS,
        steer: p.steer,
        distance: t.rolled,
        pusher: p.yards > 4 && (p.doing === "driving" || p.doing === "held") ? 0 : 1,
        lights: weather.elevation < 9,
        ladder: pours ? 1 : 0,
        ...(chute && out > 0 ? { swing: chute.swing! * out, slope: mix(2 * deg, chute.slope!, out), fold: chute.fold! * clamp(t.out * 1.6), extensions: t.out > 0.7 ? chute.extensions! : 0 } : {}),
      });
      group.updateMatrixWorld();
    });
  };

  /* ---------- Concrete on its way out ---------- */
  const [mouth, along, speed] = [V(0, 0, 0), V(0, 0, 0), V(0, 0, 0)];
  const drawFlow = (dt: number) => {
    seconds += dt;
    const near = fleetNow.map((t, i) => ({ t, i, d: Math.hypot(camera.position.x - t.at.x, camera.position.z - t.at.z) })).filter(({ t }) => t.at.doing === "pouring" && t.out > 0.97 && t.at.yards > 0.05).sort((a, b) => a.d - b.d)[0];
    slide.mesh.visible = !!near;
    if (!near) return stream.set(seconds);
    const m = fleets[near.t.form]!.mouth(near.i);
    const world = fleets[near.t.form]!.trucks[near.i]!.matrixWorld;
    mouth.copy(m.at).applyMatrix4(world);
    along.copy(m.along).transformDirection(world);
    const site = near.t.at.trip!.pour;
    const floor = site === "tower" ? 1.25 : site === "footing" ? GROUND + FOOTING.bottom + 0.8 * footingLevel() : GROUND + SLAB.deep - 0.03;
    slide.set(seconds, 1.1, mouth, along);
    stream.set(seconds, { from: mouth.clone().add(V(0, 0.04, 0)), speed: speed.copy(along).multiplyScalar(1.1), radius: 0.12, floor });
  };

  /* ---------- The plant and its yard ---------- */
  /** Seconds into a batch. Stone runs while a truck stands under the plant, and the next batch is weighed when it has gone. */
  let batch = 62;
  const drawPlant = (dt: number) => {
    const down = outage > 0 && minute >= 14 && minute < 14 + outage;
    const loads = fleetNow.some((t) => t.at.doing === "loading" && t.at.trip && minute < (t.at.trip.actual.depart ?? Infinity) - 0.4);
    if (loads) {
      if (batch < 60) batch = 60;
      batch = batch > 150 ? 60 : Math.min(146, batch + dt);
    } else if (!down) {
      if (batch >= 60 && batch < 150) batch = 150;
      batch += dt;
      if (batch > 297) batch = 0.01;
      if (batch < 60) batch = Math.min(batch, 58);
    }
    const pose = batching(batch);
    sleeve += clamp((loads ? 1 : 0) - sleeve, -dt / 1.5, dt / 1.5);
    pose.sleeve = mix(PLANT.sleeve.high, PLANT.sleeve.low, smooth(sleeve));
    if (down) for (const b of [pose.charge!, pose.feed!]) b.speed = 0;
    plants.now.set(pose);
    if (!down) yard.set(feeding(seconds + 4));
  };
  let sleeve = 1;

  /* ---------- The three jobs ---------- */
  const footingLevel = () => 0.8 + (0.178 * placed().footing) / 7;
  let turns = 0;
  const drawJobs = (dt: number, jumped: boolean) => {
    const yds = placed();
    const at = (s: Site) => fleetNow.some((t) => t.at.doing === "pouring" && t.at.trip?.pour === s);
    if (at("tower")) turns += (HANDS.strokes / 60) * dt;
    tower.now.set({ poured: 0.42 + (0.214 * yds.tower) / 24, turns, walk: !jumped });
    footings.now.set({ level: footingLevel() });
    floors.now.set(yds.slab * YARDS, !jumped);
    if (jumped || !dt) return;
    for (const s of [tower.now, footings.now.crew, floors.now]) s.step(dt);
  };

  /* ---------- The camera ---------- */
  let shot: Shot | undefined;
  /** The way the camera sees a truck that turns: it comes round after it, and is never quite there. */
  let round = 0;
  const near = (a: number, b: number) => a - b - 360 * Math.round((a - b) / 360);
  const lookAt = (s: Shot): (() => Look) => {
    const n = r.narrow();
    // A phone's stage is nearly square, and its foot fades into the console. So the camera stands further off there, and
    // looks over its subject, which would else stand above an empty yard.
    const [far, up] = n ? [1.38, 1.3] : [1, 0];
    if (s.kind === "road") {
      // From the side that the sun shines on, if not straight along its rays.
      const sun = Math.atan2(air.sunward.x, air.sunward.z) / deg;
      const lit = (side: number) => Math.abs(Math.abs(near(fleetNow[s.truck!]!.at.heading / deg + side, sun)) - 75);
      const side = lit(40) < lit(-40) ? 40 : -40;
      const want = () => fleetNow[s.truck!]!.at.heading / deg + side;
      round = want();
      return () => {
        const p = fleetNow[s.truck!]!.at;
        round += near(want(), round) * 0.02;
        return { at: V(p.x - Math.sin(p.heading) * 0.8, 1.75 + up, p.z - Math.cos(p.heading) * 0.8), distance: 21 * far, turn: round, rise: 6 };
      };
    }
    if (s.kind === "held") {
      const p = () => fleetNow[s.truck!]!.at;
      const home = p().doing === "held" && p().yards === 0;
      return () => ({ at: V(p().x, 1.9 + up, p().z), distance: 19 * far, turn: home ? 152 : 28, rise: 8 });
    }
    if (s.kind === "site" && s.site === "tower") return () => ({ at: V(TOWER_AT.x + 9, n ? 10 : 5.3, TOWER_AT.z + 8), distance: n ? 72 : 58, turn: 38, rise: 7 });
    if (s.kind === "site" && s.site === "footing") return () => ({ at: V(FOOTING_AT.x + (n ? 4 : 5.5), 0.9, FOOTING_AT.z + 1), distance: n ? 31 : 29, turn: 24, rise: 17 }); // The woods begin right behind.
    if (s.kind === "site") return () => ({ at: V(FLOOR.strip + 2.4, 1 + up, FLOOR.from + 0.5 - placed().slab * PER_YARD), distance: 25 * far, turn: n ? 2 : 14, rise: 12 }); // Further round, a phone has one column after the other in front of the crew.
    if (s.kind === "plant") return () => ({ at: V(n ? -1.4 : -1.2, n ? 5 : 3.1, 2.4), distance: n ? 41 : 32, turn: 21, rise: 4.8 });
    return () => ({ at: V(0, 4, 6), distance: 225 * (n ? 1.3 : 1), turn: 34, rise: 21 });
  };
  /** Where shadows are drawn: round which place, how far, and up to what height. */
  const shade = (s: Shot): [x: number, y: number, z: number, half: number, high: number] => {
    if (s.truck != null && (s.kind === "road" || s.kind === "held")) {
      const p = fleetNow[s.truck]!.at;
      return [p.x, 1, p.z, 24, 9];
    }
    if (s.kind === "plant") return [-6, 0, 2, 30, 19];
    if (s.kind === "site") return s.site === "tower" ? [TOWER_AT.x + 2, 0, TOWER_AT.z + 4, 40, 34] : s.site === "footing" ? [FOOTING_AT.x + 3, 0, FOOTING_AT.z, 20, 5] : [FLOOR.strip - 4, 0, FLOOR.from - 12, 32, 13];
    return [0, 0, 0, 160, 40];
  };
  const watch = (jumped: boolean) => {
    const next = shotAt(shots, minute);
    if (next !== shot) {
      shot = next;
      before = lit;
      r.go(lookAt(next), jumped, 2800);
    }
    // The part of the scene with shadows glides along with the camera, so that none comes or goes at once.
    const wanted = shade(next);
    const k = jumped ? 1 : r.gliding();
    lit = lit && k < 1 ? (wanted.map((v, i) => mix(before![i]!, v, k)) as typeof wanted) : (before = wanted);
    const [x, y, z, half, high] = lit;
    air.shadowAt(x, y, z, half, high);
    const far = half > 70;
    if (far !== rimmed) for (const g of rim) for (const m of g.children) m.castShadow = far;
    rimmed = far;
  };
  type Lit = ReturnType<typeof shade>;
  let lit: Lit | undefined;
  let before: Lit | undefined;
  let rimmed: boolean | undefined;

  /* ---------- The sky ---------- */
  let [baked, risen] = [-9, -9];
  let lamps: boolean | undefined;
  const drawSky = () => {
    if (Math.abs(minute - risen) < 0.01) return;
    risen = minute;
    weather = lightAt(minute);
    // Sun, sky and fog move on with every frame. The light from the whole sky follows in steps too small to see.
    const again = Math.abs(weather.elevation - baked) > 0.4;
    if (again) baked = weather.elevation;
    air.set(weather, again);
    sky.dim(weather.dome * 1.3);
    const dusk = smooth(clamp((8 - weather.elevation) / 3));
    for (const l of posts) l.intensity = 130 * dusk;
    if (dusk > 0 === lamps) return;
    lamps = dusk > 0;
    plants.now.lights(lamps);
    yard.lights(lamps);
  };

  /* ---------- Labels ---------- */
  const names: Record<Site, string> = { tower: sites.tower.name, footing: sites.footing.name, slab: sites.slab.name };
  const above = V(0, 0, 0);
  const labels = () => {
    if (!shot) return;
    const list: Pin[] = [];
    const yds = placed();
    fleetNow.forEach((t, i) => {
      const p = t.at;
      const watched = shot!.kind === "all" || shot!.truck === i || (shot!.kind === "plant" && (p.doing === "loading" || p.doing === "queue")) || (shot!.kind === "site" && p.trip?.pour === shot!.site);
      if (!watched || p.doing === "parked") return;
      const batched = p.trip?.actual.batch;
      const age = batched != null && p.yards > 0.05 && p.doing !== "loading" ? `<i>${Math.floor(minute - batched)} min</i>` : "";
      const load = p.yards > 0.05 ? `<span>${p.yards.toFixed(p.doing === "loading" || p.doing === "pouring" ? 1 : 0)} yd³</span>` : "";
      list.push({ at: () => above.set(t.at.x, 4.4, t.at.z), html: `<b>Truck ${i + 1}</b>${p.note ? `<em>${p.note}</em>` : `${load}${age}`}`, cls: p.note ? "no" : "go" });
    });
    const sign = (s: Site, at: THREE.Vector3) => list.push({ at, html: `<b>${names[s]}</b><i>${Math.round(yds[s])}/${ordered(s)} yd³</i>`, cls: yds[s] > ordered(s) - 0.01 ? "go" : "" });
    if (shot.kind === "all" || shot.site === "tower") sign("tower", V(TOWER_AT.x, 17, TOWER_AT.z));
    if (shot.kind === "all" || shot.site === "footing") sign("footing", V(FOOTING_AT.x - 3, 1.6, FOOTING_AT.z));
    if (shot.kind === "all" || shot.site === "slab") sign("slab", V(FLOOR.strip - 6, shot.kind === "all" ? 12 : 2.4, FLOOR.from - 12));
    if (outage && minute >= 14 && minute < 14 + outage && shot.kind === "plant") list.push({ at: V(0, 10.6, 0), html: "<b>Plant down</b>", cls: "no" });
    r.pins(list);
  };

  /* ---------- Every frame ---------- */
  let [told, sinceLabels] = [-1, 0];
  const step = (dt: number) => {
    if (!trips.length) return;
    const jumped = told < 0 || Math.abs(minute - told) > 1.5;
    told = minute;
    drawSky();
    drawTrucks(dt, jumped);
    watch(jumped && !live);
    let swapped = false;
    for (const s of [plants, tower, footings, floors]) swapped = s.look(camera.position) || swapped;
    drawPlant(dt);
    drawJobs(dt, jumped || swapped);
    drawFlow(dt);
    sinceLabels += dt;
    if (sinceLabels > 0.2 || jumped) {
      sinceLabels = 0;
      labels();
      woods?.look(camera.position);
    }
    woods?.step(dt);
    if (grass) {
      // The patch lies between the camera and what it looks at, where blades are big enough to see.
      const to = r.camera.getWorldDirection(ahead);
      const flat = Math.hypot(to.x, to.z) || 1;
      grass.step(camera.position.x + (to.x / flat) * 26, camera.position.z + (to.z / flat) * 26, dt);
      grass.mesh.visible = camera.position.y < 24;
    }
  };
  const ahead = V(0, 0, 0);
  let live = false;
  let rested = 0;
  const say = (m: Moment) => stage.say({ tell: m });
  r.always((dt) => {
    sky.drift(dt);
    if (running && live && rate) {
      if (minute < END) minute = Math.min(END, minute + dt / paceAt(rate, minute));
      else if ((rested += dt) > REST) minute = rested = 0;
      say({ at: minute });
    }
    step(running ? dt : 0);
  });

  const load = (next: Trip[], down: number) => {
    const first = !trips.length;
    const trouble = first ? 0 : firstTrouble(trips, next);
    [trips, outage] = [next, down];
    shots = direct(trips, outage, END);
    rate = pace(trips, shots, END);
    shot = undefined;
    told = -1;
    if (!first) minute = trouble;
    step(0);
    r.poke();
    say({ trouble });
    if (first) void open();
  };
  /** Opens the scene, then builds what the camera comes close to later while the first truck loads. */
  const open = async () => {
    await plantTrees();
    await r.start();
    live = true;
    void woods?.ahead();
    if (light) return;
    const site = await slowly(jobsiteInSteps({ detail: "full" }));
    await slowly(gathering(site.group, site.restless()));
    const pit = await slowly(manned("full"));
    await breathe();
    const hall = await slowly(warehouseInSteps({ detail: "full" }));
    await breathe();
    for (const [stand, model] of [[tower, site], [footings, pit], [floors, hall]] as const) {
      await r.prepare(model.group);
      stand.better(model as never);
      await breathe();
    }
  };
  return {
    update(m: Morning) {
      if (m.trips) load(m.trips, m.outage ?? 0);
      if (m.playing !== undefined) running = m.playing;
      if (m.at !== undefined) minute = m.at;
      if (r.still || !running) step(0);
      r.poke();
    },
  };
}

/** The footing with its people: two vibrate and spread what the chute lets go, one watches the forms. */
function* manned(detail: "full" | "light"): Generator<void, Footing & { crew: Crew }> {
  const footing = yield* footingInSteps({ detail });
  const people = footing.stands().filter((s) => s.job !== "hose" && s.job !== "signal");
  const crew = yield* crewInSteps({ detail }, people);
  crew.set(people, true);
  footing.group.add(crew.group);
  return Object.assign(footing, { crew });
}
