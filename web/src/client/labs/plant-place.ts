/**
 * The country round the batch plant: gravel and grass, the county road in front with its traffic, the way the trucks take,
 * mixers and cars that are parked, a hedgerow, woods out to the haze, and the people of the place. An ordinary Missouri
 * yard, not a real one. The chute is over the origin; metres.
 */
import * as THREE from "three";
import { breeze } from "../../models/breeze";
import { gathering } from "../../models/gather";
import { rng } from "../../models/kit";
import { fringe, meadow, stalks } from "../../models/meadow";
import { PLANT } from "../../models/plant-size";
import { YARD } from "../../models/plant-yard";
import { APART, landInSteps, road, tracks } from "../../models/scenery";
import { slowly } from "../../models/slowly";
import { makeStanding } from "../../models/standing";
import { type ForestOptions, makeForest, prepareTrees, type Placement } from "../../models/trees";
import { carsInSteps, type Parked } from "../../models/cars";
import { beyond, hayfield } from "./hayfield";
import { hinterland, type Kinds, orderWoods } from "./hinterland";
import { ROAD, ROUTE, type Spot } from "./plant-trucks";
import { breathe } from "./stage";

const WOODS: Kinds = { edge: ["whiteoak", "shagbark", "redoak", "hackberry", "sycamore"], deep: ["whiteoak", "redoak", "shagbark"], brush: ["hackberry", "whiteoak"] };
/** The county road. */
const COUNTY = [[-900, 118], [-420, 74], [-260, ROAD.z], [-100, ROAD.z], [100, ROAD.z], [300, ROAD.z], [460, 70], [900, 40]] as [number, number][];
/** Trees that stand alone: along the fence, by the office, and behind the stockpiles. */
const NEAR: Placement[] = [
  { species: "whiteoak", x: 41, z: -33, height: 15 },
  { species: "shagbark", x: 52, z: -45, height: 17 },
  { species: "sycamore", x: 33, z: -52, height: 19 },
  { species: "hackberry", x: 12, z: -58, height: 13 },
  { species: "whiteoak", x: -12, z: -62, height: 16 },
  { species: "redoak", x: -88, z: 6, height: 15 },
  { species: "sycamore", x: -80, z: 34, height: 18 },
  { species: "hackberry", x: -62, z: 48, height: 11 },
  { species: "redoak", x: 74, z: 14, height: 14 },
  { species: "shagbark", x: 82, z: -12, height: 16 },
  { species: "whiteoak", x: 92, z: 40, height: 14 },
];
/** Eastbound traffic: the trucks come and go on the other side. */
const TRAFFIC = { count: 5, long: 760, speed: 20 } as const;

/** Mixers that wait for a driver, in a row beside the way in. */
export const WAITING: Spot[] = Array.from({ length: 5 }, (_, i) => ({ x: 40 + i * 4.4, z: 3, yaw: 0 }));

export interface Place {
  group: THREE.Group;
  /** Cars and leaves move on by some seconds. */
  step(seconds: number): void;
}
const close = (light: boolean): ForestOptions => ({ ...APART, lod: light ? "far" : "mid", variants: 1, smooth: true });
/** To be called first of all: see `orderWoods`. */
export function orderTrees(light: boolean) {
  void prepareTrees(NEAR.map((t) => t.species), close(light));
  void orderWoods(light, WOODS);
}
/** The fence round the neighbor's hay, behind the plant. The woods keep off it. */
const FIELD: [x: number, z: number][] = [[-238, -104], [-150, -70], [-46, -84], [-28, -228], [-206, -236]];
const COUNTRY = hinterland({ seed: 162, level: -0.1, flat: 260, off: (x, z) => Math.min(Math.hypot(x + 4, z - 3) - 124, beyond(FIELD, x, z) - 7), way: COUNTY });
/** Gravel where wheels go, dirt where only some do, and ruts under every way, fraying out into the grass. */
function worn(dots: number) {
  const { slab } = PLANT;
  type Way = readonly (readonly [x: number, z: number, ...rest: number[]])[];
  // The loader's rounds between the heaps and the hopper, in the yard's own frame.
  const { first, back, mouth, pitch } = YARD.bays;
  const rounds = [0, 1, 2, 3].map((i): Way => [[first + (i + 0.5) * pitch, back + 8], [first + (i + 0.5) * pitch, mouth + 7], [YARD.hopper.x + 9, mouth + 12], [YARD.hopper.x, -4]]);
  const lot: Way = [[ROAD.drive, 24], [44, 24], [66, 24]];
  const row: Way = [[ROAD.drive, 15], [44, 14], [62, 13]];
  return tracks([0, 6], 250, dots, (c) => {
    const stroke = (way: Way, wide: number) => {
      c.lineWidth = wide;
      c.beginPath();
      for (const [x, z] of way) c.lineTo(x, z);
      c.stroke();
    };
    // Each patch is laid on in passes that grow outward, which leaves the noise something to fray.
    const soft = (color: string, draw: (grow: number) => void) => {
      c.fillStyle = c.strokeStyle = `rgb(${color} / 0.27)`;
      for (const grow of [3.4, 1.7, 0.4, -0.9]) draw(grow);
    };
    const patch = (x0: number, z0: number, x1: number, z1: number) => (g: number) => c.fillRect(x0 - g, z0 - g, x1 - x0 + 2 * g, z1 - z0 + 2 * g);
    const inYard = (draw: () => void) => {
      c.save();
      c.translate(YARD.at.x, YARD.at.z);
      c.rotate(-YARD.at.ry);
      draw();
      c.restore();
    };
    const [stone, dirt] = ["0 255 0", "255 0 0"];
    const near = ROUTE.filter(([x]) => Math.abs(x) < 120);
    soft(stone, patch(slab.x0 - 9, slab.z0 - 8, slab.x1 + 6, slab.z1 + 5));
    soft(stone, patch(33, -5, 64, 11));
    soft(stone, patch(34, 20, 68, 36));
    for (const way of [near, lot, row]) soft(stone, (g) => stroke(way, 5.6 + 2 * g));
    soft(stone, (g) => stroke([[-125, ROAD.z], [125, ROAD.z]], 9.4 + 2 * g));
    inYard(() => {
      const a = YARD.apron;
      soft(stone, patch(a.x0 - 4, a.z0 - 2, a.x1 + 3, a.z1 + 5));
      soft(dirt, patch(a.x0 - 1, a.z0 + 12, a.x1 - 6, a.z1 - 4));
    });
    // Two ruts under every way, and more of them where the loader goes back and forth.
    c.strokeStyle = "rgb(0 0 255 / 0.34)";
    const ruts = (way: Way, half: number, wide: number) => {
      for (const s of [-half, half])
        stroke(way.map(([x, z], i) => {
          const [a, b] = [way[Math.max(0, i - 1)]!, way[Math.min(way.length - 1, i + 1)]!];
          const n = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
          return [x + ((b[1] - a[1]) / n) * s, z - ((b[0] - a[0]) / n) * s] as const;
        }), wide);
    };
    for (const d of [-0.5, 0, 0.6]) ruts(near.map(([x, z]) => [x + d, z + d * 0.6] as const), 0.98, 0.62);
    ruts(lot, 0.8, 0.4);
    ruts(row, 0.98, 0.62);
    inYard(() => rounds.forEach((way) => ruts(way, 1.02, 0.85)));
  });
}
export async function makePlace(detail: "full" | "light"): Promise<Place> {
  const light = detail === "light";
  const group = new THREE.Group();

  /* ---------- Ground ---------- */
  const { pit } = PLANT;
  const wear = worn(light ? 768 : 1536);
  await breathe();
  const hay = await slowly(hayfield({ outline: FIELD, way: 0.16, height: COUNTRY.height, fenced: [0, 3], seed: 9, light }));
  group.add(
    hay.group,
    await slowly(landInSteps({
      kind: "grass",
      radius: 1900,
      height: COUNTRY.height,
      worn: { kind: "wood", at: COUNTRY.litter },
      cut: [[-pit.x, -pit.z, pit.x, pit.z]],
      tracks: wear,
      hay: hay.picture,
    })),
  );
  await breathe();
  // Weeds where the gravel frays out: no wheel goes there, and no mower gets to them.
  const weeds = [
    meadow({ places: fringe(wear, light ? 0.55 : 0.3, 31), tall: 0.5, blades: 11, broad: 2, limp: 0.35, name: "weeds" }),
    stalks("ragweed", 0, { places: fringe(wear, light ? 1 : 0.6, 35), differ: 0.35 }),
    stalks("dock", 0, { places: fringe(wear, light ? 2.2 : 1.4, 36), differ: 0.3 }),
    ...(light ? [] : [stalks("fescue", 0, { places: fringe(wear, 0.9, 32) }), stalks("lace", 0, { places: fringe(wear, 1.9, 33) })]),
  ];
  for (const w of weeds) {
    w.mesh.position.y = COUNTRY.height(0, 0);
    group.add(w.mesh);
  }
  await breathe();
  const { lane } = ROAD;
  // The middle of a lane lies at 0, where the wheels are.
  group.add(road(COUNTY, { lanes: 2, width: 9.8, lift: -0.062 }));
  await breathe();

  /* ---------- Cars ---------- */
  const r = rng(12);
  const parked: Parked[] = [];
  for (let i = 0; i < 9; i++) if (i !== 3 && i !== 6) parked.push({ kind: (["pickup", "pickup", "wagon", "sedan", "pickup"] as const)[i % 5]!, x: 38 + i * 3.1 + r() * 0.3, z: 31 + r() * 0.5, yaw: i % 4 === 1 ? 0 : Math.PI });
  parked.push({ kind: "pickup", x: 13.6, z: -2.6, yaw: 0.1, color: "#e9e9e6" });
  const still = parked.length;
  for (let i = 0; i < TRAFFIC.count; i++) parked.push({ kind: (["wagon", "pickup", "sedan", "van", "pickup"] as const)[i]!, x: 0, z: ROAD.z + lane, yaw: Math.PI / 2 });
  // Fewer kinds are fewer draw calls.
  if (light) for (const c of parked) c.kind = c.kind === "van" ? "pickup" : c.kind === "wagon" ? "sedan" : c.kind;
  const cars = await slowly(carsInSteps(parked, light ? "far" : "street"));
  group.add(cars.group);
  await breathe();

  /* ---------- People ---------- */
  const people = new THREE.Group();
  for (const [x, z, yaw, pose, vest, helmet, who] of [
    [3.7, 5.8, -2.1, "remote", "#e2e64a", "#f2f2ee", 5],
    [8.4, -3.7, 0.7, "ease", "#ff7a2a", "#e9b21c", 2],
    [9.5, -3.0, -2.2, "ease", "#e2e64a", "#f2f2ee", 1],
    [36.5, 7.5, 1.2, "ease", "#e2e64a", "#2f5f86", 3],
  ] as const) {
    const p = makeStanding({ who, pose, vest, helmet, detail: light || x > 20 ? "light" : "full" }).group;
    p.position.set(x, 0, z);
    p.rotation.y = yaw;
    people.add(p);
    await breathe();
  }
  await slowly(gathering(people, { moving: new Set(), bending: new Set() }));
  group.add(people);
  await breathe();

  /* ---------- Trees ---------- */
  await prepareTrees(NEAR.map((t) => t.species), close(light));
  const stand = makeForest(light ? NEAR.slice(0, 8) : NEAR, close(light));
  group.add(await COUNTRY.grow(light, WOODS), stand.group);
  const wind = breeze(stand, { speed: 4, toward: [0.8, 0.6] });

  let gone = 130;
  const step = (seconds: number) => {
    gone += seconds * TRAFFIC.speed;
    for (let i = 0; i < TRAFFIC.count; i++) cars.move(still + i, ((gone + (i * TRAFFIC.long) / TRAFFIC.count + (i % 2) * 34) % TRAFFIC.long) - TRAFFIC.long / 2, ROAD.z + lane, Math.PI / 2);
    wind?.step(seconds);
    for (const w of weeds) w.step(0, 0, seconds);
  };
  step(0);
  return { group, step };
}
