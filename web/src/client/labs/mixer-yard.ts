/**
 * The ready-mix plant the truck has just been loaded at: the plant and its stockpile yard at work behind it, the next mixer
 * under the chute, gravel and grass, woods, and the people of the place. The truck of the scene stands at the origin.
 */
import * as THREE from "three";
import { mixerParts } from "../../models/mixer";
import { batching, PLANT, plantInSteps } from "../../models/plant";
import { feeding, yardInSteps } from "../../models/plant-yard";
import { APART, landInSteps, road, tracks } from "../../models/scenery";
import { slowly } from "../../models/slowly";
import { makeStanding, type PoseName } from "../../models/standing";
import { makeForest, prepareTrees, type ForestOptions, type Placement, type Species } from "../../models/trees";
import { shadeUnder } from "../../models/under";
import { hinterland, type Kinds, orderWoods } from "./hinterland";
import { breathe } from "./stage";

/** The chute, on the plant's own ground: the truck pulled out of the lane, turned left by this much, and stopped. */
const CHUTE = { x: -12, z: -34 } as const;
const TURNED = (-55 * Math.PI) / 180;
/** The same trees stand here and along the road, near and far, so that the way there needs no new ones. */
export const WOODS: Species[] = ["whiteoak", "redmaple", "poplar", "sweetgum", "redcedar"];
export const nearTrees = (light: boolean): ForestOptions => ({ ...APART, lod: light ? "far" : "mid", variants: light ? 1 : 2, smooth: true });
const KINDS: Kinds = { edge: WOODS, deep: ["whiteoak", "poplar", "sweetgum"], brush: ["redmaple", "sweetgum"] };
/** To be called first of all: see `orderWoods`. */
export function orderTrees(light: boolean) {
  void prepareTrees(WOODS, nearTrees(light));
  void orderWoods(light, KINDS);
}
/** The way from the chute past the truck and out to the county. */
const WAY = [[CHUTE.x, CHUTE.z + PLANT.slab.z1 - 0.5], [CHUTE.x + 0.4, -10], [-6.6, -5], [0, 0], [12, 9.5], [40, 26], [110, 48], [240, 60], [520, 84], [1100, 70]] as [number, number][];
const COUNTRY = hinterland({ seed: 47, level: -0.1, flat: 210, off: (x, z) => Math.hypot((x + 10) * 0.86, z + 16) - 88, way: WAY });
const NEAR: Placement[] = [
  { species: "redmaple", x: 24, z: -34, height: 9 },
  { species: "whiteoak", x: 33, z: -47, height: 14 },
  { species: "redmaple", x: 21, z: -54, height: 8 },
  { species: "sweetgum", x: 44, z: -30, height: 12 },
  { species: "poplar", x: 6, z: -66, height: 17 },
  { species: "whiteoak", x: 52, z: -8, height: 13 },
];

export interface Site {
  group: THREE.Group;
  /** Over the truck that is being loaded. */
  next: THREE.Vector3;
  /** Moves the plant, the loader and the leaves on by some seconds. */
  step(seconds: number): void;
}
/** Builds a step at a time. Wait between them, and the page goes on breathing. */
export async function makeSite(light: boolean): Promise<Site> {
  const group = new THREE.Group();
  const [ground, site] = [new THREE.Group(), new THREE.Group()];
  ground.rotation.y = TURNED;
  site.position.set(CHUTE.x, 0, CHUTE.z);
  ground.add(site);
  group.add(ground);
  const plant = await slowly(plantInSteps({ detail: "light", noWash: true }));
  plant.lights(true);
  site.add(plant.group);
  await breathe();
  const yard = await slowly(yardInSteps({ detail: "light" }));
  site.add(yard.group, shadeUnder("plant"));
  await breathe();
  const next = await slowly(mixerParts({ detail: light ? "near" : "middle", unit: "31", cab: "#e9e6dd", pose: { ladder: 0 } }));
  next.group.position.z = 4.75;
  site.add(next.group);
  await breathe();

  /* ---------- Ground ---------- */
  const { pit } = PLANT;
  // Gravel that thins out towards the grass, and the ruts of the trucks that came before.
  const gravel = tracks([CHUTE.x - 4, -20], 150, light ? 512 : 1024, (c) => {
    c.fillStyle = "rgb(0 255 0 / 0.13)";
    for (let i = 0; i < 12; i++) c.fillRect(-16 - 24 - i * 2.4, -26 - 22 - i * 2.2, 2 * (24 + i * 2.4), 2 * (22 + i * 2.2));
    c.strokeStyle = "rgb(0 0 255 / 0.3)";
    c.lineWidth = 0.7;
    for (const d of [-1.6, -0.6, 0.5])
      for (const s of [-0.98, 0.98]) {
        c.beginPath();
        for (const [x, z] of WAY.slice(0, 5)) c.lineTo(x + d + s * 0.8, z + d * 0.5 - s * 0.6);
        c.stroke();
      }
  });
  const yardLand = await slowly(landInSteps({
    kind: "grass",
    radius: 1900,
    height: COUNTRY.height,
    cut: [[CHUTE.x - pit.x, CHUTE.z - pit.z, CHUTE.x + pit.x, CHUTE.z + pit.z]],
    worn: { kind: "wood", at: COUNTRY.litter },
    tracks: gravel,
  }));
  (yardLand.material as THREE.MeshStandardMaterial).normalScale.setScalar(0.28);
  ground.add(yardLand);
  ground.add(road(WAY, { lanes: 1, width: 8, concrete: true, strewn: true, marks: false, lift: -0.05 }));
  await breathe();

  /* ---------- Trees ---------- */
  const close = nearTrees(light);
  await prepareTrees(WOODS, close);
  const stand = makeForest(NEAR, { ...close, variants: 1, wind: { speed: 4, toward: [0.8, 0.6] } });
  ground.add(await COUNTRY.grow(light, KINDS), stand.group);
  await breathe();

  /* ---------- People ---------- */
  const people: [x: number, y: number, z: number, yaw: number, pose: PoseName, vest: string, helmet: string][] = [
    // On the concrete way, which slopes to its sides.
    [-2.7, -0.02, -5.4, 0.5, "ease", "#e2e64a", "#f2f2ee"],
    [-3.5, -0.035, -4.5, 2.2, "ease", "#ff7a2a", "#e9b21c"],
    // Beside the road, on the grass.
    [6.2, -0.1, 8.6, -2.2, "ease", "#e2e64a", "#f2f2ee"],
  ];
  for (const [i, [x, y, z, yaw, pose, vest, helmet]] of people.entries()) {
    const p = makeStanding({ who: ([3, 4, 0] as const)[i] ?? 0, pose, vest, helmet, detail: light ? "light" : "full" }).group;
    p.position.set(x, y, z);
    p.rotation.y = yaw;
    group.add(p);
    await breathe();
  }

  let clock = 64;
  const step = (seconds: number) => {
    clock += seconds;
    plant.set(batching(clock));
    yard.set(feeding(clock));
    // It turns fast while it takes on its load: 12 to 18 rpm, says ACI.
    next.set({ drum: (clock * 15 * Math.PI) / 30 });
    stand.step(seconds);
  };
  step(0);
  group.updateMatrixWorld(true);
  return { group, step, next: next.group.localToWorld(new THREE.Vector3(0, 4.6, 2)) };
}
