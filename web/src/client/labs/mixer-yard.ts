/**
 * The ready-mix plant the truck has just been loaded at: the plant and its stockpile yard at work behind it, the next mixer
 * under the chute, gravel and grass, woods, and the people of the place. The truck of the scene stands at the origin.
 */
import * as THREE from "three";
import { mixerParts } from "../../models/mixer";
import { batching, PLANT, plantInSteps } from "../../models/plant";
import { feeding, yardInSteps } from "../../models/plant-yard";
import { belt, DISTANT, land, road } from "../../models/scenery";
import { slowly } from "../../models/slowly";
import { makeStanding, type PoseName } from "../../models/standing";
import { makeForest, prepareTrees, type ForestOptions, type Placement, type Species } from "../../models/trees";
import { breathe, clamp } from "./stage";

/** The chute, on the plant's own ground: the truck pulled out of the lane, turned left by this much, and stopped. */
const CHUTE = { x: -12, z: -34 } as const;
const TURNED = (-55 * Math.PI) / 180;
/** The same trees stand here and along the road, near and far, so that the way there needs no new ones. */
export const WOODS: Species[] = ["whiteoak", "redmaple", "poplar", "sweetgum", "redcedar"];
export const woodland = (light: boolean): { far: ForestOptions; close: ForestOptions } => ({
  far: { ...DISTANT, variants: light ? 1 : 2, seed: 6 },
  close: { lod: light ? "far" : "mid", variants: light ? 1 : 2, smooth: true, seed: 3 },
});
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
  site.add(yard.group);
  await breathe();
  const next = await slowly(mixerParts({ detail: light ? "light" : "middle", cab: "#e9e6dd", pose: { ladder: 0 } }));
  next.group.position.z = 4.75;
  site.add(next.group);
  await breathe();

  /* ---------- Ground ---------- */
  const { slab, pit } = PLANT;
  const worn = (x: number, z: number) => clamp(1.7 - Math.max(Math.abs(x + 16) / 32, Math.abs(z + 26) / 30), 0, 1) ** 0.7;
  const yardLand = land({ kind: "grass", radius: 1500, height: () => -0.1, cut: [[CHUTE.x - pit.x, CHUTE.z - pit.z, CHUTE.x + pit.x, CHUTE.z + pit.z]], worn: { kind: "gravel", at: worn } });
  (yardLand.material as THREE.MeshStandardMaterial).normalScale.setScalar(0.28);
  ground.add(yardLand);
  ground.add(road([[CHUTE.x, CHUTE.z + slab.z1 - 0.5], [CHUTE.x + 0.4, -10], [-6.6, -5], [0, 0], [12, 9.5], [40, 26], [110, 48], [240, 60]], { lanes: 1, width: 8, concrete: true, marks: false, lift: 0.03 }));
  await breathe();

  /* ---------- Trees ---------- */
  const { far, close } = woodland(light);
  await Promise.all([prepareTrees(WOODS, far), prepareTrees(WOODS, close)]);
  const woods = makeForest(belt({ near: 105, far: 420, count: light ? 110 : 400, mix: WOODS, seed: 12, where: (x, z) => x < 90 || Math.abs(z - 45) > 16 }), far);
  const stand = makeForest(NEAR, { ...close, variants: 1, wind: { speed: 4, toward: [0.8, 0.6] } });
  ground.add(woods.group, stand.group);
  await breathe();

  /* ---------- People ---------- */
  const people: [x: number, z: number, yaw: number, pose: PoseName, vest: string, helmet: string][] = [
    [-2.7, -5.4, 0.5, "ease", "#e2e64a", "#f2f2ee"],
    [-3.5, -4.5, 2.2, "ease", "#ff7a2a", "#e9b21c"],
    [6.2, 8.6, -2.2, "ease", "#e2e64a", "#f2f2ee"],
  ];
  for (const [x, z, yaw, pose, vest, helmet] of people) {
    const p = makeStanding({ pose, vest, helmet, detail: light ? "light" : "full" }).group;
    p.position.set(x, 0, z);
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
