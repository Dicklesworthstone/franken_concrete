/**
 * The city round the jobsite of jobsite.ts: its block, the street with its trees, cars and lamps, the yard behind the
 * fence, and the town out to the haze. Metres; the building stands over the origin and the street runs along x at +z.
 *
 * Streets follow common American sizes: 44 ft from kerb to kerb, 11 ft sidewalks, 6 in kerbs, blocks 400 ft long. Pavement
 * marks are those of the MUTCD. No real place is shown.
 */
import * as THREE from "three";
import { mergeGeometries } from "three/addons/utils/BufferGeometryUtils.js";
import { breeze } from "../../models/breeze";
import { TOWER } from "../../models/building";
import { rusty } from "../../models/crane-steel";
import { repeat, welding } from "../../models/crane-weld";
import { bar, box, cyl, gravelNormal, grime, mats, node, noiseTexture, paint, rng, tube, v3 } from "../../models/kit";
import { gathering } from "../../models/gather";
import { PICK, PLACES } from "../../models/jobsite";
import { lerp } from "../../models/maths";
import { YARD, makeBarrier, makeCement, makeCone, makeFence, makeRebar, makeToilet, yardPaints } from "../../models/pallet";
import { slowly } from "../../models/slowly";
import { makeStanding, walking, type Standing } from "../../models/standing";
import { makeForest, prepareTrees, type Placement } from "../../models/trees";
import { carsInSteps, type Parked } from "../../models/cars";
import { jobsiteEarth } from "./pour-lot";
import { town, type TownLot } from "./pour-town";
import { Faces, house, skins, type House } from "./pour-walls";
import { Roofs } from "./roofing";
import { breathe } from "./stage";
import { paper } from "../../models/paper";

const TAU = Math.PI * 2;
/** Kerbs of the street in front, and the middle of the cross streets. */
const STREET = { near: 12.6, far: 26.0, mid: 19.3, west: -60, east: 74, walk: 3.4, kerb: 0.15 } as const;
const HALF = (STREET.far - STREET.near) / 2;
/** The jobsite's own ground. */
const LOT = { x0: -17.3, x1: 30.8, z0: -21.5, z1: 12.4 } as const;

const NEAR: House[] = [
  // The block of the jobsite: neighbours on both sides.
  { x: [-34, -17.6], z: [-13, 9.2], front: "s", open: "e", floors: 3, wall: "#8f4f3a", trim: "#d3c8b2", shop: "#24473f", awning: "#2c5a4c", bay: 2.7, cornice: 0.75, tank: true, seed: 4 },
  { x: [-44.4, -34], z: [-10, 9.2], front: "s", floors: 4, wall: "#a7805a", trim: "#e2dac6", shop: "#5a2a24", bay: 2.6, cornice: 0.6, seed: 7 },
  { x: [-53, -44.4], z: [-12, 9.2], front: "s", open: "w", floors: 2, wall: "#c9c2b0", trim: "#6d6a62", brick: false, shop: "#2b3a4d", awning: "#a33b2a", cornice: 0.4, seed: 9 },
  { x: [31.2, 44], z: [-12, 9.2], front: "s", open: "w", floors: 3, wall: "#7b4436", trim: "#cdbfa5", shop: "#3a3f45", awning: "#9c7a2c", bay: 2.5, cornice: 0.7, seed: 12 },
  { x: [44, 57.5], z: [-13, 9.2], front: "s", open: "e", floors: 5, wall: "#b08c64", trim: "#e7dfcc", shop: "#223a55", bay: 3.0, window: [1.7, 1.95], cornice: 0.8, tank: true, seed: 15 },
  { x: [57.5, 67], z: [-9, 9.2], front: "s", open: "e", floors: 2, wall: "#94573f", trim: "#d8ceb8", shop: "#6a2f25", cornice: 0.45, seed: 18 },
  // Backs of the next street's houses, across the alley.
  { x: [-53, -38], z: [-51, -28.5], front: "n", open: "s", floors: 4, wall: "#96604a", trim: "#cfc4ad", bay: 2.9, seed: 21 },
  { x: [-37, -24], z: [-51, -31], front: "n", open: "se", floors: 3, wall: "#b39a78", trim: "#ded5c0", bay: 2.7, tank: true, seed: 24 },
  { x: [-24, -7], z: [-51, -28.5], front: "n", open: "sw", floors: 5, wall: "#824a38", trim: "#c9bea6", bay: 2.8, window: [1.5, 2.0], seed: 27 },
  { x: [-6, 9], z: [-51, -30], front: "n", open: "s", floors: 4, wall: "#a9886a", trim: "#e0d8c4", bay: 3.0, seed: 30 },
  { x: [9, 24.5], z: [-51, -28.5], front: "n", open: "se", floors: 3, wall: "#7e4c3c", trim: "#d2c7b0", bay: 2.6, tank: true, seed: 33 },
  { x: [25.5, 41], z: [-51, -29.5], front: "n", open: "sw", floors: 6, wall: "#bba27e", trim: "#e9e2d0", bay: 3.1, window: [1.8, 1.9], seed: 36 },
  { x: [41, 53], z: [-51, -28.5], front: "n", open: "s", floors: 3, wall: "#8c5743", trim: "#cfc3ac", bay: 2.7, seed: 39 },
  { x: [54, 67], z: [-51, -31], front: "n", open: "s", floors: 4, wall: "#9d7a58", trim: "#dcd2bb", bay: 2.7, seed: 42 },
  // Across the street, low enough to look over.
  { x: [-53, -37], z: [30, 50], front: "n", open: "s", floors: 2, wall: "#9a6248", trim: "#dbd0ba", shop: "#2f3f38", awning: "#7c2f25", seed: 45 },
  { x: [-37, -24], z: [30, 48], front: "n", open: "s", floors: 3, wall: "#b79d7d", trim: "#e8e0cd", shop: "#4a2c22", cornice: 0.6, seed: 48 },
  { x: [-24, -9], z: [30, 50], front: "n", open: "s", floors: 1, ground: 4.8, wall: "#874f3c", trim: "#d0c5ae", shop: "#24354a", awning: "#335c78", seed: 51 },
  { x: [44, 67], z: [30, 50], front: "n", open: "sw", floors: 2, wall: "#8a5340", trim: "#d6cbb5", shop: "#2c3d31", cornice: 0.6, seed: 60 },
];

const PLANTED = { lod: "far", variants: 1, smooth: true, small: true, seed: 5 } as const;
/** Has the street trees grown by the helpers. To be called first of all, so that they do it while the rest is built. */
export const orderTrees = () => void prepareTrees(["londonplane", "redmaple", "hackberry"], PLANTED);

export interface City {
  group: THREE.Group;
  /** Sets the street trees swaying in a wind, m/s, that blows to `toward`. */
  blow(speed: number, toward: readonly [x: number, z: number]): void;
  /** Traffic and people on foot move on by `dt` seconds. */
  step(dt: number): void;
}

export async function makeCity({ detail }: { detail: "full" | "light" }): Promise<City> {
  const fine = detail === "full";
  const [group, still] = [new THREE.Group(), new THREE.Group()];
  const r = rng(8);
  group.add(ground(fine));
  await breathe();

  /* Houses, near and far. */
  const skin = skins();
  const [wall, plain, glass, roofs, kit] = [new Faces(), new Faces(), new Faces(), new Roofs(), new THREE.Group()];
  for (const [i, h] of NEAR.entries()) {
    house(h, wall, plain, glass, roofs, kit, fine && h.z[1] < 30);
    if (i % 4 === 3) await breathe();
  }
  wall.mesh(group, skin.brick);
  plain.mesh(group, skin.plain);
  glass.mesh(group, skin.glass, false);
  await breathe();
  const lots: TownLot[] = [];
  // Further out to the northwest, where most views look.
  for (let i = fine ? -5 : -3; i <= 2; i++)
    for (const [z0, z1] of [[-51.9, 9.2], [29.4, 94.9], [-132.9, -72.1], [115.1, 175], [-214, -153], [-295, -235], [-376, -316], [-457, -397]] as const) if (i > -4 || z0 < 0) lots.push({ x0: -53 + 134 * i, x1: 67 + 134 * i, z0, z1 });
  const built = (x: number, z: number) => x > -54 && x < 68 && z > -52 && z < (x > -10 && x < 44 ? 95 : 52);
  await slowly(town(group, lots, built, roofs, fine));
  roofs.mesh(group);
  await breathe();

  /* What stands along the street, and in the yard. */
  furniture(kit, fine, r);
  await breathe();
  await slowly(yardPaints());
  await slowly(yard(kit));
  await breathe();
  const things = await slowly(welding(kit, { mudTop: -1, mudBottom: -2, mud: 0, dust: 0.5 }));
  for (const o of things.children) o.castShadow = fine;
  group.add(things);
  await breathe();
  still.add(await slowly(fences(fine)), signs());
  await breathe();
  still.add(await slowly(helpers(fine)));
  await slowly(gathering(still, { moving: new Set(), bending: new Set() }));
  group.add(still);
  await breathe();

  /* Cars at the kerb, on the lot across the street, and in the lane that stays open. */
  const parked: Parked[] = [];
  const kinds = ["sedan", "wagon", "wagon", "pickup", "sedan", "van"] as const;
  const kind = () => kinds[Math.floor(r() * (fine ? 6 : 4))]!;
  for (let x = -49; x < 64; x += 6.6) if (r() < 0.8) parked.push({ kind: kind(), x: x + r() * 0.5, z: STREET.far - 1.2 - r() * 0.12, yaw: TAU / 4 });
  for (const x of [-47, -40.5, -33.6, -26.4]) parked.push({ kind: kind(), x, z: STREET.near + 1.2, yaw: -TAU / 4 });
  for (const x of [51.5, 58.4]) parked.push({ kind: kind(), x, z: STREET.near + 1.2, yaw: -TAU / 4 });
  // The lot between two houses across the street: two rows, nose in.
  for (let i = 0; i < 18; i++) for (const row of [0, 1]) if (r() < 0.8) parked.push({ kind: kind(), x: -5.6 + i * 2.75, z: row ? 47.6 : 34.4, yaw: row ? 0 : Math.PI });
  // The crew's own trucks, inside the fence.
  parked.push({ kind: "pickup", x: 28.6, z: -8.5, yaw: 0.05, color: "#e9e9e6" }, { kind: "pickup", x: 26.0, z: -8.8, yaw: -0.04, color: "#2a4c70" }, { kind: "van", x: -14.6, z: -3.5, yaw: Math.PI, color: "#e9e9e6" });
  // Eastbound in the open lane, and on both cross streets.
  const lanes = [
    { x: 0, z: 21.4, yaw: TAU / 4, speed: 8.5, long: 300 },
    { x: STREET.west + 1.9, z: 0, yaw: Math.PI, speed: 10, long: 340 },
    { x: STREET.west - 1.9, z: 0, yaw: 0, speed: 10.5, long: 340 },
    { x: STREET.east + 1.9, z: 0, yaw: Math.PI, speed: 9.5, long: 340 },
    { x: STREET.east - 1.9, z: 0, yaw: 0, speed: 10, long: 340 },
  ];
  const first = parked.length;
  const running = lanes.flatMap((l, i) => Array.from({ length: i ? 3 : 4 }, (_, k) => ({ lane: l, at: (l.long / (i ? 3 : 4)) * (k + r() * 0.5) })));
  for (const c of running) parked.push({ kind: kind(), x: c.lane.x, z: c.lane.z, yaw: c.lane.yaw });
  const cars = await slowly(carsInSteps(parked, fine ? "street" : "far"));
  group.add(cars.group);
  const drive = (dt: number) =>
    running.forEach((c, i) => {
      c.at = (c.at + c.lane.speed * dt) % c.lane.long;
      const s = c.at - c.lane.long / 2;
      const { x, z, yaw } = c.lane;
      cars.move(first + i, x + Math.sin(yaw) * s, z + Math.cos(yaw) * s, yaw);
    });
  drive(0);
  await breathe();

  /* People on the far sidewalk. */
  const walkers: { body: Standing; x: number; way: 1 | -1; pace: number; z: number }[] = [];
  const clothes = [["#3b4a63", "#2a1d14", "#3a3f49"], ["#7a3c34", "#4a3524", "#2f3540"], ["#4f5a46", "#1c1512", "#56493a"], ["#8d8272", "#6a4a2c", "#31363f"], ["#29323e", "#2b1f18", "#4b4f58"], ["#5c4a66", "#19130f", "#2c3038"]] as const;
  for (const [i, [coat, hair, legs]] of clothes.slice(0, fine ? 6 : 3).entries()) {
    const body = makeStanding({ who: (i % 6) as 0, detail: "light", street: true, vest: coat, shirt: coat, hair, trousers: legs });
    const way = i % 2 ? 1 : -1;
    walkers.push({ body, x: -46 + i * 17.5, way, pace: 1.25 + (i % 3) * 0.12, z: 28.6 + (i % 2) * 0.7 });
    body.group.rotation.y = (way * TAU) / 4;
    group.add(body.group);
    await breathe();
  }
  const stroll = (dt: number) => {
    for (const w of walkers) {
      w.x += w.way * w.pace * dt;
      if (Math.abs(w.x - 7) > 59) w.x = 7 - w.way * 59;
      w.body.group.position.set(w.x, STREET.kerb, w.z);
      if (fine || !dt) w.body.set(walking(Math.abs(w.x) + 9));
    }
  };
  stroll(0);
  await breathe();

  /* Street trees in their pits. */
  const places: Placement[] = [];
  for (let x = -47.5; x < 66; x += 9.4) {
    // None across from the pump, where the parking lot has its sign and its way out.
    if (x < -12 || x > 37) places.push({ species: Math.abs(x) % 3 < 1.6 ? "londonplane" : "redmaple", x, y: STREET.kerb, z: 27.35, height: 7.4 + r() * 2.6, crown: 2.6 + r() * 0.8 });
    if ((x < -20 || x > 34) && r() < 0.9) places.push({ species: "redmaple", x: x + 2, y: STREET.kerb, z: 11.4, height: 6.6 + r() * 2.2, crown: 2.3 + r() * 0.7 });
  }
  if (fine) for (const [x, z] of [[-14.5, 29.2], [33, 53], [38, 54], [27, 53.4], [22, 54], [2, 53.6], [-4, 54]] as const) places.push({ species: "hackberry", x, y: 0.05, z: z + (z > 40 ? 2 : 0), height: 11, crown: 4 });
  // In the yards behind the houses further off, and along their streets.
  const shade = rng(35);
  for (const l of lots) {
    if (Math.hypot((l.x0 + l.x1) / 2, (l.z0 + l.z1) / 2) > (fine ? 330 : 170)) continue;
    for (const [z, gap] of [[(l.z0 + l.z1) / 2, 13], [l.z0 - 2.2, 17], [l.z1 + 2.2, 17]] as const)
      for (let x = l.x0 + 4; x < l.x1; x += gap * (0.6 + shade() * 0.8) * (fine ? 1 : 2.4)) {
        if (built(x, z) || (Math.abs(z) < 32 && x > -56 && x < 70)) continue;
        const yard = gap === 13;
        places.push({ species: yard ? "hackberry" : shade() < 0.5 ? "londonplane" : "redmaple", x, y: STREET.kerb, z: z + (yard ? shade() * 3 - 1.5 : 0), height: yard ? 9 + shade() * 5 : 7 + shade() * 3, crown: yard ? 3.4 + shade() * 1.4 : 2.6 + shade() * 0.8 });
      }
  }
  await prepareTrees(new Set(places.map((p) => p.species)), PLANTED);
  const trees = makeForest(places, PLANTED);
  group.add(trees.group);
  let air: ReturnType<typeof breeze>;
  return {
    group,
    blow(speed, toward) {
      air?.free();
      air = breeze(trees, { speed, toward });
    },
    step(dt) {
      drive(dt);
      stroll(dt);
      air?.step(dt);
    },
  };
}

/* ---------- Ground ---------- */

/** How far the asphalt's middle lies north of the building's, m. */
const NORTH = 40;
/**
 * Traffic on every street: two paths that wheels have polished in each lane, oil dripped between them, and more of it where
 * engines stand at the kerb. Three streets run along x, and the others along z from corner to corner.
 */
function driven(m: THREE.MeshStandardMaterial): THREE.MeshStandardMaterial {
  const before = m.onBeforeCompile;
  m.customProgramCacheKey = () => "town-asphalt-1";
  m.onBeforeCompile = (s, r) => {
    before.call(m, s, r);
    s.fragmentShader = s.fragmentShader
      .replace(
        "float gDirt = max(gMud, gDust);",
        `float gDirt = max(gMud, gDust);
float rWheel = 0.0;
// The stones of the top layer, close to.
float stones = 1.0 - smoothstep(0.004, 0.03, length(fwidth(vGPos.xz)));
diffuseColor.rgb *= 1.0 + stones * ((texture2D(gNoise, vGPos.xz * 3.1).b - 0.5) * 0.7 + (texture2D(gNoise, vGPos.zx * 7.3).r - 0.5) * 0.5);
{
  float z = vGPos.z - ${NORTH.toFixed(1)}, off = z - ${STREET.mid.toFixed(2)}, half_ = ${HALF.toFixed(2)};
  if (abs(z + 62.0) < abs(off)) off = z + 62.0;
  if (abs(z - 105.0) < abs(off)) off = z - 105.0;
  float cross_ = mod(vGPos.x - ${STREET.west.toFixed(1)} + 67.0, 134.0) - 67.0;
  bool east = abs(off) < half_ && abs(cross_) > half_;
  float run = east ? vGPos.x : z;
  if (!east) off = cross_;
  float near = 1.0 - smoothstep(0.12, 0.55, length(fwidth(vGPos.xz)));
  if (abs(off) < half_ && near > 0.0) {
    float side = off > 0.0 ? 1.0 : -1.0;
    float lane = abs(off) - 2.25 + (texture2D(gNoise, vec2(run * 0.0051, side * 0.21)).r - 0.5) * 0.6;
    rWheel = near * exp(-pow((abs(lane) - 0.84) / 0.3, 2.0)) * (0.5 + texture2D(gNoise, vec2(run * 0.027, off * 0.17)).g);
    float drops = 0.45 + 1.1 * texture2D(gNoise, vec2(run * 0.21, off * 0.8)).g;
    float oil = exp(-pow(lane / 0.3, 2.0)) * (0.3 + 1.1 * texture2D(gNoise, vec2(run * 0.015, side * 0.37)).r) * drops;
    float kerb = smoothstep(${(HALF - 2.4).toFixed(2)}, ${(HALF - 1.9).toFixed(2)}, abs(off)) * smoothstep(0.5, 0.68, texture2D(gNoise, vec2(run * 0.043, side * 0.11 + off * 0.05)).b) * drops;
    diffuseColor.rgb *= (1.0 + 0.2 * rWheel) * (1.0 - near * (0.34 * min(1.0, oil) + 0.3 * min(1.0, kerb)));
  }
}`,
      )
      .replace("roughnessFactor = mix(roughnessFactor, 0.96, gDirt);", "roughnessFactor = mix(roughnessFactor, 0.96, gDirt) - 0.17 * rWheel;");
  };
  return m;
}

/** Paint on asphalt, which shows through where tires have worn it. Tar and patches are darker than any paint, and stay whole. */
function wornPaint(m: THREE.MeshStandardMaterial): THREE.MeshStandardMaterial {
  m.customProgramCacheKey = () => "town-paint-1";
  m.onBeforeCompile = (s) => {
    s.uniforms.gNoise = { value: noiseTexture() };
    s.vertexShader = s.vertexShader
      .replace("#include <common>", "#include <common>\nvarying vec2 vRoad;")
      .replace("#include <begin_vertex>", "#include <begin_vertex>\nvRoad = (modelMatrix * vec4(position, 1.0)).xz;");
    s.fragmentShader = s.fragmentShader.replace("#include <common>", "#include <common>\nvarying vec2 vRoad;\nuniform sampler2D gNoise;").replace(
      "#include <color_fragment>",
      `#include <color_fragment>
if (diffuseColor.r > 0.3) {
  float grit = texture2D(gNoise, vRoad * 2.3).r * 0.5 + texture2D(gNoise, vRoad * 0.37).g * 0.5;
  float close_ = 1.0 - smoothstep(0.02, 0.2, length(fwidth(vRoad)));
  float gone = mix(0.16, smoothstep(0.5, 0.62, grit), close_) * (0.55 + 0.9 * texture2D(gNoise, vRoad * 0.031).b);
  diffuseColor.rgb = mix(diffuseColor.rgb, vec3(0.1), min(0.9, gone));
}`,
    );
  };
  return m;
}

function ground(fine: boolean): THREE.Group {
  const group = new THREE.Group();
  const bare = (m: THREE.Mesh) => {
    m.receiveShadow = true;
    group.add(m);
    return m;
  };
  const stone = { normalMap: gravelNormal(), vertexColors: true };
  /* Asphalt everywhere, and the blocks of concrete walks on it. */
  const plan = new THREE.PlaneGeometry(1500, 1300, 1, 1).rotateX(-Math.PI / 2);
  plan.setAttribute("wear", new THREE.BufferAttribute(new Float32Array(12), 3));
  plan.setAttribute("color", new THREE.BufferAttribute(new Float32Array(12).fill(1), 3));
  const uv = plan.getAttribute("uv");
  for (let i = 0; i < 4; i++) uv.setXY(i, uv.getX(i) * 6000, uv.getY(i) * 5200);
  bare(new THREE.Mesh(plan, driven(grime(new THREE.MeshStandardMaterial({ name: "asphalt", color: "#57575a", roughness: 0.93, ...stone, normalScale: new THREE.Vector2(0.16, 0.16) }), { scale: 0.05, variation: 2.2, mudAmount: 0, dustAmount: 0 })))).position.z = -NORTH;

  const [walk, marks] = [new Faces(), new Faces()];
  const tone = (hex: string, k = 1) => new THREE.Color(hex).multiplyScalar(k);
  const r = rng(61);
  const [concrete, joint, kerb] = [tone("#b7b1a5"), tone("#8a857b"), tone("#a39e94")];
  const H = STREET.kerb;
  /** A block of the city, with its kerb. */
  const lot = (x0: number, z0: number, x1: number, z1: number, inside = "#8f8b82") => {
    walk.block(x0, 0, z0, x1, H, z1, kerb, "tb");
    const w = STREET.walk;
    for (const [a, b, c, d, m] of [[x0, z0, x1, z0 + w, 0], [x0, z1 - w, x1, z1, 0], [x0, z0 + w, x0 + w, z1 - w, 0], [x1 - w, z0 + w, x1, z1 - w, 0], [x0 + w, z0 + w, x1 - w, z1 - w, 1]] as const) walk.quad([a, H, d], [c, H, d], [c, H, b], [a, H, b], m ? tone(inside) : concrete);
  };
  const reach = fine ? 3 : 2;
  for (let i = -reach; i <= reach; i++)
    for (const [z0, z1] of [[-55.3, STREET.near], [STREET.far, 98.3], [-136.3, -68.7], [111.7, 179], [-217.4, -149.7], [-298, -231]] as const) {
      const [x0, x1] = [-53.3 + 134 * i, 67.3 + 134 * i];
      if (i || z1 !== STREET.near) lot(x0, z0, x1, z1);
      else {
        // The jobsite is cut out of its block, down to the earth.
        for (const [a, b, c, d] of [[x0, LOT.z1, x1, z1], [x0, z0, LOT.x0, LOT.z1], [LOT.x1, z0, x1, LOT.z1], [LOT.x0, z0, LOT.x1, LOT.z0]] as const) {
          walk.quad([a, H, d], [c, H, d], [c, H, b], [a, H, b], d - b < 1 || d === LOT.z1 ? concrete : tone("#8f8b82"));
          walk.block(a, 0, b, c, H, d, kerb, "tb");
        }
      }
    }
  /* Joints of the walks near the site, tree pits, an alley, and the parking lot across the street. */
  for (let x = -52; x < 67; x += 1.5) {
    if (x < LOT.x0 || x > LOT.x1) walk.quad([x - 0.012, H + 0.004, STREET.near - 0.18], [x + 0.012, H + 0.004, STREET.near - 0.18], [x + 0.012, H + 0.004, 9.2], [x - 0.012, H + 0.004, 9.2], joint);
    walk.quad([x - 0.012, H + 0.004, 30], [x + 0.012, H + 0.004, 30], [x + 0.012, H + 0.004, 26.18], [x - 0.012, H + 0.004, 26.18], joint);
  }
  for (const z of [26.18, 28.1]) walk.quad([-52, H + 0.004, z + 0.012], [67, H + 0.004, z + 0.012], [67, H + 0.004, z - 0.012], [-52, H + 0.004, z - 0.012], joint);
  for (let x = -47.5; x < 66; x += 9.4) {
    if (x < -12 || x > 37) walk.block(x - 0.75, H, 26.65, x + 0.75, H + 0.012, 28.05, tone("#4a3d30"));
    if (x < -20 || x > 34) walk.block(x + 1.3, H, 10.75, x + 2.7, H + 0.012, 12.05, tone("#4a3d30"));
  }
  const black = tone("#4c4c4d");
  walk.quad([-53, H + 0.01, -22.2], [67, H + 0.01, -22.2], [67, H + 0.01, -27.4], [-53, H + 0.01, -27.4], black);
  walk.quad([-8.6, H + 0.01, 52], [43.6, H + 0.01, 52], [43.6, H + 0.01, 30.2], [-8.6, H + 0.01, 30.2], black);
  walk.quad([28, H + 0.012, 30.2], [35, H + 0.012, 30.2], [35, H + 0.012, 26.1], [28, H + 0.012, 26.1], black);
  walk.mesh(group, grime(new THREE.MeshStandardMaterial({ name: "walks", roughness: 0.92, ...stone, normalScale: new THREE.Vector2(0.12, 0.12) }), { scale: 0.09, variation: 1.6, mudAmount: 0, dustAmount: 0 }), false);

  /* Marks: edge lines of the parking lanes, a double yellow, crossings, stop lines, stalls; and seams of tar. */
  const [white, yellow, tar, patch] = [tone("#d6d4ca"), tone("#cf9a20"), tone("#29292a"), tone("#3f3f41")];
  const flat = (x0: number, z0: number, x1: number, z1: number, c: THREE.Color, y = 0.006) => marks.quad([x0, y, z1], [x1, y, z1], [x1, y, z0], [x0, y, z0], c);
  for (const [z, long] of [[STREET.mid, 330], [-62, 330], [105, 330]] as const) {
    for (const s of [-1, 1]) {
      flat(-long, z + s * 0.11 - 0.05, long, z + s * 0.11 + 0.05, yellow);
      flat(-long, z + s * (HALF - 2.45) - 0.05, long, z + s * (HALF - 2.45) + 0.05, white);
    }
  }
  for (const x of [STREET.west, STREET.east, STREET.west - 134, STREET.east + 134]) {
    for (const s of [-1, 1]) flat(x + s * 0.11 - 0.05, -300, x + s * 0.11 + 0.05, 180, yellow);
    for (const z of [STREET.mid, -62, 105]) {
      // The crossing is worn asphalt without lines, with ladder bars on its four sides.
      flat(x - HALF, z - HALF, x + HALF, z + HALF, tone("#5b5b5d"), 0.008);
      for (let k = -HALF + 0.5; k < HALF - 0.3; k += 1.22)
        for (const s of [-1, 1]) {
          flat(x + k, z + s * (HALF + 2) - 1.5, x + k + 0.61, z + s * (HALF + 2) + 1.5, white, 0.01);
          flat(x + s * (HALF + 2) - 1.5, z + k, x + s * (HALF + 2) + 1.5, z + k + 0.61, white, 0.01);
        }
    }
  }
  for (let x = -48; x < 66; x += 6.7) {
    flat(x, STREET.far - 2.4, x + 0.1, STREET.far - 0.6, white, 0.007);
    if (x < -24 || x > 47) flat(x, STREET.near + 0.6, x + 0.1, STREET.near + 2.4, white, 0.007);
  }
  for (let i = 0; i <= 18; i++) for (const [a, b] of [[31.6, 37], [45, 50.4]] as const) flat(-7 + i * 2.75, a, -6.9 + i * 2.75, b, white, H + 0.016);
  if (fine) {
    for (let i = 0; i < 46; i++) {
      // Sealed cracks wander across the lanes and along them.
      let [x, z] = [-55 + r() * 125, STREET.near + 0.5 + r() * 12];
      const across = r() < 0.6;
      for (let k = 0, n = 4 + Math.floor(r() * 7); k < n; k++) {
        const [dx, dz] = across ? [(r() - 0.5) * 0.5, 0.7 + r() * 0.5] : [0.8 + r() * 0.8, (r() - 0.5) * 0.35];
        const [nx, nz] = [x + dx, Math.min(STREET.far - 0.2, z + dz)];
        const l = Math.hypot(nx - x, nz - z);
        if (l < 0.05) break;
        const [ox, oz] = [(-(nz - z) / l) * 0.035, ((nx - x) / l) * 0.035];
        marks.quad([x + ox, 0.004, z + oz], [nx + ox, 0.004, nz + oz], [nx - ox, 0.004, nz - oz], [x - ox, 0.004, z - oz], tar);
        [x, z] = [nx, nz];
      }
    }
    for (let i = 0; i < 9; i++) {
      const [x, z, w, d] = [-50 + r() * 112, STREET.near + 1 + r() * 9, 1 + r() * 3.5, 0.9 + r() * 1.6];
      flat(x, z, x + w, z + d, patch, 0.003);
    }
  }
  marks.mesh(group, wornPaint(new THREE.MeshStandardMaterial({ name: "marks", vertexColors: true, roughness: 0.75, side: THREE.DoubleSide, polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -2 })), false);

  group.add(...jobsiteEarth(LOT, STREET.near, fine));
  return group;
}

/* ---------- Along the street ---------- */

function furniture(kit: THREE.Object3D, fine: boolean, r: () => number) {
  const H = STREET.kerb;
  const post = paint("#4b5450", { rough: 0.5, coat: 0.3 });
  const lamp = (x: number, z: number, ry: number) => {
    // A 28 ft pole with a davit arm.
    const n = node(kit, x, H, z, { ry });
    cyl(n, post, 0.16, 0.5, 0, 0.25, 0, { seg: 10 });
    cyl(n, post, 0.1, 7.6, 0, 3.8, 0, { seg: fine ? 10 : 5, r2: 0.065 });
    tube(n, post, [v3(0, 7.5, 0), v3(0, 8.1, 0.25), v3(0, 8.45, 1.0), v3(0, 8.5, 2.1)], 0.045, { seg: 10, radial: 6 });
    box(n, mats.galv(), 0.32, 0.12, 0.75, 0, 8.48, 2.35, { r: 0.03 });
  };
  for (let x = -43; x < 66; x += 28) {
    if (x !== 13) lamp(x, 26.5, Math.PI);
    if (x < LOT.x0 || x > LOT.x1) lamp(x + 6, 12.1, 0);
  }
  /* Signals on mast arms at both ends of the block. */
  const signal = (x: number, z: number, ry: number) => {
    const n = node(kit, x, H, z, { ry });
    cyl(n, post, 0.17, 6.2, 0, 3.1, 0, { seg: 10, r2: 0.13 });
    bar(n, post, v3(0, 5.6, 0), v3(0, 6.1, 8.4), 0.1, 8, 0.05);
    for (const s of [4.4, 8.1]) {
      box(n, mats.black(), 0.36, 1.05, 0.22, -0.18, 5.75, s, { r: 0.02 });
      for (const [i, c] of (["#7a1512", "#6b5312", "#2fd07a"] as const).entries()) cyl(n, paint(c, { rough: 0.3 }), 0.12, 0.04, -0.38, 6.07 - i * 0.33, s, { axis: "x", seg: 12 });
    }
  };
  signal(STREET.west + HALF + 0.9, STREET.near - 0.9, 0);
  signal(STREET.east - HALF - 0.9, STREET.far + 0.9, Math.PI);
  /* Utility poles down the alley with their wires. */
  const wood = paint("#5d4a37", { rough: 0.95, coat: 0 });
  const poles = [-50, -14.5, 21, 56];
  for (const x of poles) {
    cyl(kit, wood, 0.16, 10.6, x, 5.3, -21.9, { seg: 9, r2: 0.11 });
    box(kit, wood, 0.11, 0.13, 2.4, x, 9.8, -21.9, { r: 0 });
    if (fine) for (const s of [-1.05, 0.55, 1.05]) cyl(kit, paint("#6f7f86", { rough: 0.3 }), 0.05, 0.16, x, 9.95, -21.9 + s, { seg: 8 });
    if (x === 21) cyl(kit, mats.galv(), 0.27, 0.95, x + 0.1, 8.3, -21.45, { seg: 14 });
  }
  if (fine)
    for (let i = 0; i + 1 < poles.length; i++)
      for (const [s, y] of [[-1.05, 10.03], [0.55, 10.03], [1.05, 10.03], [0, 7.9]] as const) {
        const pts = Array.from({ length: 9 }, (_, k) => v3(lerp(poles[i]!, poles[i + 1]!, k / 8), y - 0.85 * 4 * (k / 8) * (1 - k / 8), -21.9 + s));
        tube(kit, mats.black(), pts, y < 9 ? 0.028 : 0.012, { seg: 16, radial: 4 });
      }
  if (!fine) return;
  /* Hydrants, litter bins, meters. */
  const red = paint("#b3261b", { rough: 0.5 });
  for (const [x, z] of [[-21.5, 12.15], [48.5, 12.15], [10.5, 26.5]] as const) {
    const n = node(kit, x, H, z);
    cyl(n, red, 0.13, 0.55, 0, 0.3, 0, { seg: 12 });
    cyl(n, red, 0.17, 0.05, 0, 0.56, 0, { seg: 12 });
    cyl(n, red, 0.12, 0.16, 0, 0.65, 0, { seg: 12, r2: 0.05 });
    cyl(n, red, 0.07, 0.42, 0, 0.42, 0, { axis: "x", seg: 10 });
  }
  for (const x of [-38, -2, 33.5, 60]) cyl(kit, paint("#2e4238", { rough: 0.6 }), 0.28, 0.95, x, H + 0.48, 26.7, { seg: 14 });
  for (let x = -46; x < 64; x += 6.7) {
    cyl(kit, post, 0.03, 1.1, x + 0.4, H + 0.55, 26.35, { seg: 6 });
    box(kit, mats.dark(), 0.12, 0.26, 0.1, x + 0.4, H + 1.2, 26.35, { r: 0.03 });
  }
  for (let i = 0; i < 6; i++) {
    const [x, z] = [-46 + i * 19 + r() * 6, i % 2 ? 22.4 : 17.2];
    cyl(kit, mats.dark(), 0.39, 0.008, x, 0.005, z, { seg: 28 });
    cyl(kit, rusty("#5a544c"), 0.31, 0.013, x, 0.006, z, { seg: 28 });
  }
}

/* ---------- The jobsite's yard ---------- */

function* yard(kit: THREE.Object3D): Generator<void> {
  const put = (o: THREE.Object3D, x: number, y: number, z: number, ry = 0) => {
    o.position.set(x, y, z);
    o.rotation.y = ry;
    kit.add(o);
  };
  const detail = "light";
  const [white, wood, blue, dark, steel] = [paint("#dfdfd9", { rough: 0.5 }), paint("#b08d5c", { rough: 0.85, coat: 0 }), paint("#2f5f86", { rough: 0.55, coat: 0.2 }), mats.dark(), mats.galv()];
  /* An office trailer: 40 by 10 ft, on blocks, with steps. */
  const t = node(kit, 21.5, 0.05, -18.6);
  box(t, white, 12.2, 2.75, 3.05, 0, 2.0, 0, { r: 0.03 });
  box(t, dark, 12.3, 0.1, 3.15, 0, 3.42, 0, { r: 0 });
  for (let x = -5.9; x < 6; x += 0.4) box(t, paint("#cfcfc8", { rough: 0.5 }), 0.05, 2.6, 0.02, x, 2.0, 1.535, { r: 0 });
  for (const x of [-4.3, -1.6, 4.4]) {
    box(t, mats.glass(), 1.0, 0.8, 0.04, x, 2.3, 1.55, { r: 0 });
    box(t, dark, 1.12, 0.92, 0.03, x, 2.3, 1.54, { r: 0 });
  }
  box(t, blue, 0.95, 2.05, 0.05, 1.5, 1.75, 1.56, { r: 0 });
  for (let i = 0; i < 4; i++) box(t, steel, 1.2, 0.04, 0.3, 1.5, 0.18 + i * 0.17, 2.75 - i * 0.3, { r: 0 });
  for (const x of [-5, -1.7, 1.7, 5]) box(t, mats.concrete(), 0.4, 0.62, 2.4, x, 0.31, 0, { r: 0 });
  box(t, steel, 0.9, 0.6, 0.35, -5.6, 2.2, 1.72, { r: 0.02 });
  yield;
  /* Two 20 ft containers, ribbed. */
  for (const [x, z, ry, c] of [[-13.6, -17.4, 0.03, "#8a3b28"], [-13.4, -14.4, 0.02, "#2f5f86"]] as const) {
    const n = node(kit, x, 0.05, z, { ry });
    const coat = paint(c, { rough: 0.6, coat: 0.1 });
    box(n, coat, 6.06, 2.45, 2.36, 0, 1.33, 0, { r: 0 });
    for (const y of [0.1, 2.54]) for (const s of [-1, 1]) box(n, coat, 6.1, 0.14, 0.1, 0, y, s * 1.17, { r: 0 });
    for (const a of [-1, 1]) for (const s of [-1, 1]) box(n, coat, 0.14, 2.59, 0.14, a * 2.98, 1.3, s * 1.15, { r: 0 });
    for (let k = -2.75; k < 2.8; k += 0.28) for (const s of [-1, 1]) box(n, coat, 0.13, 2.3, 0.05, k, 1.33, s * 1.2, { r: 0 });
    for (const s of [-0.55, 0.55]) box(n, coat, 0.04, 2.25, 1.05, 3.05, 1.33, s, { r: 0 });
    for (const s of [-0.85, -0.25, 0.25, 0.85]) cyl(n, steel, 0.022, 2.3, 3.1, 1.33, s, { seg: 6 });
  }
  yield;
  /* A 20 yd roll-off with offcuts in it. */
  const skip = node(kit, 28.6, 0.05, 1.8);
  const green = paint("#3d5a3b", { rough: 0.65, coat: 0.05 });
  for (const s of [-1, 1]) {
    box(skip, green, 0.07, 1.35, 6.4, s * 1.18, 0.85, 0, { r: 0 });
    box(skip, green, 2.4, 1.35, 0.07, 0, 0.85, s * 3.2, { r: 0 });
    for (let z = -3; z < 3.1; z += 0.75) box(skip, green, 0.1, 1.3, 0.09, s * 1.25, 0.85, z, { r: 0 });
    box(skip, green, 0.14, 0.12, 6.5, s * 1.19, 1.55, 0, { r: 0 });
  }
  box(skip, green, 2.4, 0.08, 6.4, 0, 0.2, 0, { r: 0 });
  const r = rng(71);
  for (let i = 0; i < 34; i++) box(skip, wood, 0.09, 0.05, 0.8 + r() * 1.7, (r() - 0.5) * 1.8, 0.7 + r() * 0.75, (r() - 0.5) * 4.6, { ry: r() * 6.3, rx: (r() - 0.5) * 0.7, r: 0 });
  /* Toilets, bars, cement, forms, lumber. */
  yield;
  put(makeToilet({ detail }).group, 29.6, 0.05, -3.6, -TAU / 4);
  yield;
  put(makeToilet({ detail }).group, 29.6, 0.05, -5.0, -TAU / 4);
  for (const [x, z, ry] of [[PICK.rebar.x, PICK.rebar.z - 1.5, TAU / 4], [PICK.rebar.x + 0.2, PICK.rebar.z - 2.6, TAU / 4 + 0.02], [-9.5, -12.3, 0.02], [-9.2, -13.3, 0]] as const) {
    yield;
    put(makeRebar({ detail, bundles: 3, seed: 3 + Math.round(x) }).group, x, 0.05, z, ry);
  }
  yield;
  put(makeCement({ detail: "light", seed: 5 }).group, 25.3, 0.05, -13.7, 0.2);
  yield;
  put(makeCement({ detail: "light", seed: 6, bags: 20 }).group, 26.9, 0.05, -13.6, -0.1);
  yield;
  const stack = (x: number, z: number, ry: number, n: number, w: number, d: number, h: number, m: THREE.Material) => {
    const g = node(kit, x, 0.05, z, { ry });
    for (const s of [-0.36, 0.36]) box(g, wood, 0.1, 0.1, d, w * s, 0.05, 0, { r: 0 });
    for (let i = 0; i < n; i++) box(g, m, w - r() * 0.03, h * 0.92, d - r() * 0.03, (r() - 0.5) * 0.04, 0.1 + h * (i + 0.5), (r() - 0.5) * 0.04, { r: 0 });
  };
  const ply = paint("#8a6a45", { rough: 0.7, coat: 0.1 });
  stack(16.6, -13.6, 0.05, 26, 2.44, 1.22, 0.021, ply);
  stack(16.5, -15.4, -0.04, 18, 2.44, 1.22, 0.021, ply);
  stack(-15.2, 4.2, TAU / 4, 9, 4.8, 1.1, 0.09, wood);
  stack(-15.3, 7.6, TAU / 4 + 0.04, 7, 3.6, 1.0, 0.09, wood);
  stack(8.6, -14.2, 0.1, 8, 1.5, 0.75, 0.13, mats.steel());
  stack(6.6, -14.3, 0.0, 6, 1.5, 0.75, 0.13, mats.steel());
  // Mats that the pump's inner feet and the walkway to the stairs stand on.
  for (let i = 0; i < 6; i++) box(kit, wood, 0.28, 0.05, 1.5, TOWER.x0 + 0.1 + i * 0.3, 0.06, 7.2 + (i % 2) * 0.05, { r: 0 });
}
/** Those who work down here. */
function* helpers(fine: boolean): Generator<void, THREE.Group> {
  const group = new THREE.Group();
  for (const [x, z, ry, vest] of [[PICK.bucket.x + 1.6, PICK.bucket.z + 0.9, -2.0, "#f2561d"], [PICK.bucket.x - 1.7, PICK.bucket.z + 1.5, 2.2, "#d9ee2c"], [PLACES.truck.x - 4.9, PLACES.truck.z - 2.3, -0.9, "#d9ee2c"], [38, 17.6, 1.4, "#f2561d"], [17.4, -9.2, 1.7, "#f2561d"]] as const) {
    // The one at the hopper is seen from nearby.
    const body = makeStanding({ who: (group.children.length % 6) as 0, detail: fine && x < PLACES.truck.x ? "full" : "light", vest, pose: x > 30 ? "ease" : "remote" }).group;
    body.position.set(x, z > STREET.near ? 0 : z > LOT.z1 - 0.5 ? STREET.kerb : 0.05, z);
    body.rotation.y = ry;
    group.add(body);
    yield;
  }
  return group;
}

/* ---------- Fences, barriers and signs ---------- */

function* fences(fine: boolean): Generator<void, THREE.Group> {
  const group = new THREE.Group();
  const row = (to: THREE.Matrix4[], ax: number, az: number, bx: number, bz: number, y = 0.05) => {
    const long = Math.hypot(bx - ax, bz - az);
    const n = Math.max(1, Math.round(long / YARD.fence.pitch));
    const turn = Math.atan2(-(bz - az), bx - ax);
    for (let i = 0; i < n; i++) to.push(new THREE.Matrix4().makeRotationY(turn).setPosition(lerp(ax, bx, (i + 0.5) / n), y, lerp(az, bz, (i + 0.5) / n)));
  };
  const panels: THREE.Matrix4[] = [];
  row(panels, -17, 9.4, -17, -21.2);
  row(panels, -17, -21.2, 30.5, -21.2);
  row(panels, 30.5, -21.2, 30.5, 9.6);
  row(panels, 25.4, 9.8, 30.5, 9.8);
  row(panels, 13.8, 9.8, 17.6, 9.8);
  // The models come baked, one group inside the other.
  const many = (o: { group: THREE.Group }, places: THREE.Matrix4[]) => repeat(o.group.children[0] as THREE.Group, places, group);
  many(makeFence({ detail: "light", feet: 1 }), panels);
  yield;
  /* Concrete barriers shut the lane; cones lead up to them. */
  const walls: THREE.Matrix4[] = [];
  const pitch = YARD.barrier.long + YARD.barrier.gap;
  for (let x = -14.5; x < 38; x += pitch) walls.push(new THREE.Matrix4().setPosition(x, 0, 19.05));
  many(makeBarrier({ detail: fine ? "full" : "light" }), walls);
  yield;
  const cones: THREE.Matrix4[] = [];
  for (let i = 0; i < 8; i++) cones.push(new THREE.Matrix4().setPosition(lerp(-16.5, -30, i / 7), 0, lerp(18.6, 13.4, i / 7)), new THREE.Matrix4().setPosition(lerp(40, 62, i / 7), 0, lerp(19.2, 19.0, i / 7)));
  for (const [x, z] of [[-5.2, 12.9], [-5.4, 16.4], [9.8, 17.2]] as const) cones.push(new THREE.Matrix4().setPosition(x, 0, z));
  many(makeCone({ detail: "light" }), cones);
  for (const o of group.children) o.castShadow = true;
  return group;
}

/** Temporary signs, in the colors and words of the MUTCD. */
function signs(): THREE.Group {
  const group = new THREE.Group();
  const c = paper(1, 1);
  [c.width, c.height] = [512, 512];
  const g = c.getContext("2d")!;
  const board = (x: number, y: number, back: string, ink: string, lines: string[], diamond: boolean) => {
    g.save();
    g.translate(x + 128, y + 128);
    g.fillStyle = back;
    if (diamond) g.rotate(Math.PI / 4);
    const h = diamond ? 88 : 124;
    g.fillRect(-h, -h, 2 * h, 2 * h);
    g.strokeStyle = ink;
    g.lineWidth = 5;
    g.strokeRect(-h + 9, -h + 9, 2 * h - 18, 2 * h - 18);
    if (diamond) g.rotate(-Math.PI / 4);
    g.fillStyle = ink;
    g.textAlign = "center";
    g.textBaseline = "middle";
    g.font = `700 ${diamond ? 38 : 44}px "Arial Narrow", Arial, sans-serif`;
    lines.forEach((l, i) => g.fillText(l, 0, (i - (lines.length - 1) / 2) * (diamond ? 42 : 54)));
    g.restore();
  };
  board(0, 0, "#e8731a", "#151515", ["ROAD", "WORK", "AHEAD"], true);
  board(256, 0, "#f1f1ec", "#151515", ["SIDEWALK", "CLOSED", "USE OTHER", "SIDE"], false);
  // Their backs are bare aluminum.
  board(0, 256, "#8d9093", "#7c7f82", [], true);
  board(256, 256, "#8d9093", "#7c7f82", [], false);
  const map = new THREE.CanvasTexture(c);
  map.colorSpace = THREE.SRGBColorSpace;
  map.anisotropy = 8;
  const m = new THREE.MeshStandardMaterial({ name: "signs", map, alphaTest: 0.5, roughness: 0.5 });
  const post = new THREE.MeshStandardMaterial({ name: "stands", color: "#8d9093", metalness: 0.6, roughness: 0.5 });
  for (const [x, z, y, size, ry, which] of [[-33, 14.6, 1.75, 1.7, -TAU / 4, 0], [66, 18.2, 1.75, 1.7, TAU / 4, 0], [-18.6, 11, 1.1, 1.0, -TAU / 4, 1], [32.2, 11, 1.1, 1.0, TAU / 4, 1]] as const) {
    const side = (back: number) => {
      const p = new THREE.PlaneGeometry(size, size).rotateY(back * Math.PI);
      const uv = p.getAttribute("uv");
      for (let i = 0; i < 4; i++) uv.setXY(i, (uv.getX(i) + which) / 2, (uv.getY(i) + 1 - back) / 2);
      return p;
    };
    const s = new THREE.Mesh(mergeGeometries([side(0), side(1)]), m);
    s.position.set(x, y, z);
    s.rotation.y = ry;
    s.castShadow = true;
    const leg = new THREE.Mesh(new THREE.CylinderGeometry(0.025, 0.025, y), post);
    leg.position.set(x - Math.sin(ry) * 0.03, y / 2, z);
    group.add(s, leg);
  }
  return group;
}
