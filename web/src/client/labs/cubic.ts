/**
 * One cubic yard, taken apart, in the yard of a batch plant on a late afternoon: the cube, sawn on every side, and beside
 * it all that is in it, in heaps and vessels of their true size. The engine's volumes set them; a heap is larger than its
 * solid by the air between the grains. Metres, the cube over the origin.
 */
import * as THREE from "three";
import type { Scene, View } from "../../figures/cubic";
import { concrete, cubeInSteps, heapInSteps, makeAir, plain, YARD as SIDE, type Amount } from "../../models/cubic";
import { fair } from "../../models/fair-sky";
import { gathering } from "../../models/gather";
import { box, gravelNormal, paint } from "../../models/kit";
import { GOLDEN, type Weather } from "../../models/light";
import { plantInSteps } from "../../models/plant";
import { YARD, yardInSteps } from "../../models/plant-yard";
import { landInSteps, tracks } from "../../models/scenery";
import { slowly } from "../../models/slowly";
import { makeStanding } from "../../models/standing";
import { SHADE, throughInSteps } from "../../models/sun-through";
import { makeWater, VESSEL } from "../../models/vessel";
import { shadeUnder } from "../../models/under";
import { hinterland, type Kinds, orderWoods } from "./hinterland";
import { breathe, clamp, mix, type Lab, type Look, type Pin, room, smooth, V, type Stage } from "./stage";

/** The camera looks east along the stockpiles to the plant, with the sun low behind it on the right. */
const EVENING: Weather = { ...GOLDEN, elevation: 22, azimuth: 226, turbidity: 3.5, exposure: GOLDEN.exposure * 1.12 };
const TURN = -84;
const WOODS: Kinds = { edge: ["whiteoak", "sycamore", "hackberry"], deep: ["whiteoak", "sycamore"], brush: ["hackberry"] };
/** Where the cube stands in the yard's own frame, a few steps in front of the bays. */
const SPOT = [-0.5, -17.6] as const;

type Id = "stone" | "sand" | "cement" | "slag" | "fly-ash" | "added" | "carried" | "air";
const NAMES: Record<Id, string> = { stone: "Stone", sand: "Sand", cement: "Cement", slag: "Slag", "fly-ash": "Fly ash", added: "Water to add", carried: "Water in the piles", air: "Air" };
/** Where each stands as the camera sees it: to the right, and towards it. */
const WIDE: Record<Id, readonly [right: number, near: number]> = {
  stone: [-1.45, -0.75], sand: [1.45, -1], cement: [-1.15, 1.15], slag: [-0.35, 2.35], "fly-ash": [0.22, 1.36], added: [1.44, 1.4], carried: [2.16, 1.02], air: [0.26, -0.12],
};
/** An upright picture has room in front of the heaps instead of beside them. */
const TALL: typeof WIDE = { ...WIDE, added: [0.95, 2.2], carried: [1.32, 1.3] };
/** The slab it all stands on: its size, how far it rises over the yard, and how far its middle lies in front of the cube. */
const SLAB = { wide: 6.6, deep: 6, up: 0.1, near: 0.4 } as const;
/** The heaps in the order the slab knows them, and what each sheds on it: chips, grains, or powder in a color of its own. */
const SHEDS = { stone: "", sand: "", cement: "#80827d", slag: "#dedbd0", "fly-ash": "#727375" } as const;
type Dry = keyof typeof SHEDS;
const DRY = Object.keys(SHEDS) as Dry[];
/** Volumes the heaps are built for, m³. Any other is the same heap to scale. */
const BUILT = { stone: 0.29, sand: 0.21, cement: 0.06, slag: 0.036, "fly-ash": 0.046 } as const;
const CUBIC_YARD = 0.764554857984;
/** Floor of a vessel, m²: volume over this is how high the water stands. */
const WATERLINE = Math.PI * VESSEL.r ** 2;

export default async function (stage: Stage): Promise<Lab> {
  const r = room(stage, { fov: 28, sway: 1.6, rise: [2, 62], depth: 1400, weather: EVENING, zoom: [0.35, 1.2], turn: [-26, 150], offset: (narrow) => (narrow ? [0, 0] : [0, 0.02]) });
  const air = r.air!;
  const light = r.detail === "light";
  void orderWoods(light, WOODS);
  const PLACES = r.narrow() ? TALL : WIDE;
  /** To the right and towards the camera, as a place on the ground. */
  const [sin, cos] = [Math.sin((TURN * Math.PI) / 180), Math.cos((TURN * Math.PI) / 180)];
  const at = (right: number, near: number, up = 0) => V(right * cos + near * sin, up, near * cos - right * sin);

  /* ---------- The yard, taken apart ---------- */
  const cube = await slowly(cubeInSteps({ detail: r.detail }));
  const TIMBER = 0.0889;
  const BLOCK = ((TURN + 33) * Math.PI) / 180;
  cube.group.position.y += TIMBER;
  const block = new THREE.Group().add(cube.group);
  // On two timbers, as a fork sets it down.
  const dunnage = paint("#7d6a50", { rough: 0.9, coat: 0, dustAmount: 0.8 });
  for (const x of [-0.27, 0.27]) box(block, dunnage, TIMBER, TIMBER, 1.1, x, TIMBER / 2, 0, { r: 0.004 });
  block.rotation.y = BLOCK;
  r.scene.add(block);
  await breathe();
  const parts = {} as Record<Id, Amount>;
  let damp: THREE.MeshStandardMaterial | undefined;
  for (const id of ["stone", "sand", "cement", "slag", "fly-ash"] as const) {
    const heap = await slowly(heapInSteps(id === "fly-ash" ? "ash" : id, BUILT[id], { detail: r.detail }));
    parts[id] = heap;
    if (id === "sand") damp = heap.stuff;
    await breathe();
  }
  // What the water bends into sight, and what the slab is told of the things on it.
  const middle = at(0, SLAB.near);
  const heaps = DRY.map(() => new THREE.Vector4());
  const around = {
    sun: air.sunward,
    beam: new THREE.Color().copy(air.sun.color).multiplyScalar(air.sun.intensity),
    slab: { at: [middle.x, middle.z], half: [SLAB.wide / 2, SLAB.deep / 2], turn: (TURN * Math.PI) / 180 },
    block: { at: [0, 0], half: SIDE / 2, turn: BLOCK, up: TIMBER },
    heaps,
    tones: DRY.map((id) => new THREE.Color(SHEDS[id] || (id === "sand" ? "#a3967c" : "#8d8b85"))),
  } as const;
  parts.added = makeWater(0.1, { detail: r.detail, around });
  parts.carried = makeWater(0.03, { detail: r.detail, around });
  // The scale faces the reader.
  parts.added.group.rotation.y = parts.carried.group.rotation.y = (TURN * Math.PI) / 180;
  parts.air = makeAir(0.042);
  for (const [id, part] of Object.entries(parts) as [Id, Amount][]) {
    part.group.position.copy(at(...PLACES[id]));
    // The air stands on the cube, where its outline shows.
    if (id === "air") [part.group.position.y, part.group.rotation.y] = [SIDE + TIMBER, block.rotation.y];
    r.scene.add(part.group);
  }
  await breathe();

  /* ---------- Where it stands ---------- */
  /** Patches the light behind each vessel is worked out for: along it, and across. */
  const GRID = light ? ([180, 84] as const) : ([336, 156] as const);
  const through = new THREE.DataTexture(new Uint16Array(GRID[0] * GRID[1] * 2).fill(THREE.DataUtils.toHalfFloat(1)), GRID[0], GRID[1] * 2, THREE.RedFormat, THREE.HalfFloatType);
  through.minFilter = through.magFilter = THREE.LinearFilter;
  through.needsUpdate = true;
  const lies = DRY.map(() => new THREE.Vector4());
  const stand = (id: Id) => [PLACES[id][0], PLACES[id][1] - SLAB.near] as const;
  const [right, front] = [V(cos, 0, -sin), V(sin, 0, cos)];
  const slab = concrete("slab", {
    own: true,
    told: {
      cHeap: { value: lies },
      cShed: { value: around.tones },
      cBlock: { value: new THREE.Vector4(0, -SLAB.near, Math.cos(BLOCK - (TURN * Math.PI) / 180), Math.sin(BLOCK - (TURN * Math.PI) / 180)) },
      cStands: { value: new THREE.Vector4(...stand("added"), ...stand("carried")) },
      cAway: { value: new THREE.Vector2(-air.sunward.dot(right), -air.sunward.dot(front)).normalize() },
      cShade: { value: new THREE.Vector3(SHADE.from, SHADE.long, SHADE.wide) },
      cThrough: { value: through },
    },
  });
  const lit = [-1, -1];
  /** Sends the sun through both vessels again where the water stands at another height. */
  const shine = async () => {
    for (const [i, id] of (["added", "carried"] as const).entries()) {
      const level = VESSEL.base + clamp(now[id] / WATERLINE, 0.001, VESSEL.h - 0.01);
      if (Math.abs(level - lit[i]!) < 0.002) continue;
      lit[i] = level;
      const share = await slowly(throughInSteps(level, Math.asin(air.sunward.y), GRID, light ? 2 : 3));
      // The water may have moved on meanwhile, and then the next one is on its way.
      if (lit[i] !== level) continue;
      const half = through.image.data as unknown as Uint16Array;
      for (let k = 0; k < share.length; k++) half[i * share.length + k] = THREE.DataUtils.toHalfFloat(share[k]!);
      through.needsUpdate = true;
    }
  };
  for (const x of [-1, 1])
    for (const z of [-1, 1]) {
      const [wide, deep] = [SLAB.wide / 2 - 0.008, SLAB.deep / 2 - 0.008];
      const cast = new THREE.Mesh(plain(new THREE.BoxGeometry(wide, 0.3, deep), [(x * SLAB.wide) / 4, (z * SLAB.deep) / 4, wide / 2, deep / 2]), slab);
      cast.position.copy(at((x * SLAB.wide) / 4, SLAB.near + (z * SLAB.deep) / 4, -0.15));
      cast.rotation.y = (TURN * Math.PI) / 180;
      cast.castShadow = cast.receiveShadow = true;
      r.scene.add(cast);
    }
  const works = new THREE.Group();
  // In an upright picture the loader stands further to the left, where it can be seen.
  const parked = { x: 21, z: r.narrow() ? -17.6 : -13.5, heading: 2.2 };
  const yard = await slowly(yardInSteps({ detail: "full", parked, dots: light ? 1024 : 2048 }));
  yard.set({ loader: { ...parked, steer: 0.25 } });
  works.add(yard.group);
  await breathe();
  const plant = await slowly(plantInSteps({ detail: "light", noWash: true }));
  works.add(plant.group, shadeUnder("plant"));
  // The yard's frame becomes the scene's, moved so that the cube is over the origin.
  works.rotation.y = -YARD.at.ry;
  works.position.set(-YARD.at.x, 0, -YARD.at.z).applyAxisAngle(V(0, 1, 0), -YARD.at.ry).add(V(-SPOT[0], -SLAB.up, -SPOT[1]));
  await breathe();
  // Everything stands still. Meshes on bones have to keep them, or they fall back to where they were built.
  const bending = new Set<THREE.Object3D>();
  works.traverse((o) => void (o instanceof THREE.SkinnedMesh && bending.add(o)));
  await slowly(gathering(works, { moving: new Set(), bending }));
  r.scene.add(works);
  gravelNormal();
  await breathe();
  const country = hinterland({ seed: 29, level: -SLAB.up - 0.03, flat: 200, off: (x, z) => Math.hypot((x - 26) * 0.8, z - 8) - 92 });
  // Gravel that thins out towards the grass.
  const gravel = tracks([26, 8], 240, light ? 512 : 1024, (c) => {
    c.fillStyle = "rgb(0 255 0 / 0.14)";
    for (let i = 0; i < 11; i++) {
      c.beginPath();
      c.ellipse(26, 8, (64 + i * 1.7) / 0.8, 64 + i * 1.7, 0, 0, Math.PI * 2);
      c.fill();
    }
  });
  r.scene.add(await slowly(landInSteps({ kind: "grass", radius: 1500, height: country.height, worn: { kind: "wood", at: country.litter }, tracks: gravel })));
  await breathe();
  // Someone looks the block over.
  const person = makeStanding({ who: 5, pose: { look: [0.5, 0.12], bend: 0.1 }, vest: "#e2e64a", detail: r.detail }).group;
  const facing = at(-1, 0.35);
  person.position.copy(at(1.02, -1.95, 0));
  person.rotation.y = Math.atan2(facing.x, facing.z);
  r.scene.add(person);
  await breathe();
  r.scene.add(await country.grow(light, WOODS));
  const sky = fair(r.scene, air, 900, { seed: 6 });

  /* ---------- How much of each ---------- */
  let shown: Scene | undefined;
  const now = Object.fromEntries(Object.keys(NAMES).map((id) => [id, 0])) as Record<Id, number>;
  const amounts = (s: Scene) => ({ ...s.fill, added: s.water[0], carried: s.water[1] }) as Record<Id, number>;
  /** Dry sand is pale, and at ten percent water it is dark. */
  const [pale, dark] = [new THREE.Color("#ffffff"), new THREE.Color("#979086")];
  let wet = 0.05;
  const lay = () => {
    for (const id in parts) {
      parts[id as Id].set(now[id as Id]);
      if (id === "added" || id === "carried") parts[id].group.visible = true;
    }
    DRY.forEach((id, i) => {
      const [{ radius, height }, there] = [parts[id], now[id] > 1e-5];
      const { x, z } = parts[id].group.position;
      heaps[i]!.set(x, z, there ? radius : 0, height);
      lies[i]!.set(PLACES[id][0], PLACES[id][1] - SLAB.near, there ? radius : 0, i + 1);
    });
    damp!.color.copy(pale).lerp(dark, smooth(clamp(wet / 0.09)));
    air.sun.shadow.needsUpdate = true;
  };

  /* ---------- Labels ---------- */
  const share = (id: Id) => ((now[id] / CUBIC_YARD) * 100).toFixed(1) + "%";
  const pins = () => {
    if (!shown) return;
    const out: Pin[] = [];
    const add = (id: Id, up: number, before = 0) => {
      const [right, near] = PLACES[id];
      if (now[id] > 0.0005) out.push({ at: at(right, near + before, up), html: `<b>${NAMES[id]}</b><i>${share(id)}</i>`, cls: `m-${id}` });
    };
    if (shown.view === "cube") out.push({ at: V(0, SIDE + 0.2, 0), html: `<b>One cubic yard</b><i>${shown.pounds.toLocaleString("en-US")} lb</i>` });
    else {
      if (shown.view === "all") {
        out.push({ at: at(-0.36, 0, SIDE + 0.17), html: "<b>Poured and sawn</b>" });
        for (const id of ["stone", "sand"] as const) add(id, parts[id].height + 0.1);
      }
      if (shown.view === "water") add("sand", parts.sand.height + 0.06);
      else for (const id of ["cement", "slag", "fly-ash"] as const) add(id, parts[id].height + 0.08);
      if (shown.view !== "powder") {
        add("added", 0, VESSEL.r + 0.22);
        // In an upright picture the one stands behind the other.
        if (PLACES === TALL) add("carried", VESSEL.h + 0.14);
        else add("carried", 0, VESSEL.r + 0.22);
      }
      if (shown.view === "all") add("air", SIDE + 0.09 + parts.air.height + 0.05);
    }
    r.pins(out);
  };

  /* ---------- Where to look from ---------- */
  const look = (view: View): Look => {
    const n = r.narrow();
    if (view === "cube") return { at: V(0, 0.56, 0), distance: n ? 4 : 3.1, turn: TURN + 6, rise: 12 };
    if (view === "powder") return { at: at(-0.42, 1.55, n ? 0.4 : 0.22), distance: n ? 7.8 : 5.2, turn: TURN, rise: 19 };
    if (view === "water") return n ? { at: at(1.02, 0.7, 0.36), distance: 6.6, turn: TURN, rise: 17 } : { at: at(1.5, 0.4, 0.4), distance: 5.2, turn: TURN, rise: 16 };
    return { at: at(n ? 0 : 0.05, 0.1, n ? 1 : 0.78), distance: n ? 11.2 : 8.6, turn: TURN, rise: n ? 11 : 9 };
  };
  /** The square the sun's shadows are drawn for goes along with the camera. */
  const boxes: Record<View, readonly [x: number, y: number, z: number, half: number, high: number]> = { all: [9, 1, -1, 14, 5], cube: [0, 0.5, 0, 2.2, 3], powder: [...at(0, 0.9).toArray(), 3.4, 3], water: [...at(0.8, 0.2).toArray(), 3.2, 3] };
  const [from, square]: [number[], [number, number, number, number, number]] = [[...boxes.all], [...boxes.all]];
  let cast = false;
  /** How far the cube's loose stones stand out of it, now and where the camera is going. */
  let [out, outFrom] = [0, 0];
  r.always((s) => {
    sky.drift(s);
    if (cast) return;
    const [k, view] = [r.gliding(), shown?.view ?? "all"];
    for (let i = 0; i < 5; i++) square[i] = mix(from[i]!, boxes[view][i]!, k);
    out = mix(outFrom, view === "cube" ? 0.055 : 0, smooth(k));
    cube.pull(out);
    air.shadowAt(...square);
    air.sun.shadow.needsUpdate = true;
    cast = k === 1;
  });
  const show = (view: View, jump: boolean) => {
    for (let i = 0; i < 5; i++) from[i] = square[i]!;
    [outFrom, cast] = [out, false];
    r.go(look(view), jump, 1800);
  };

  Object.assign(now, { stone: 0.29, sand: 0.208, cement: 0.053, "fly-ash": 0.046, added: 0.1, carried: 0.024, air: 0.042 });
  air.sun.shadow.autoUpdate = false;
  lay();
  await shine();
  show("all", true);
  air.shadowAt(...boxes.all);
  await r.start();

  return {
    update(next: Scene) {
      const was = shown;
      shown = next;
      if (was && was.view !== next.view) show(next.view, false);
      if (!was && next.view !== "all") show(next.view, true);
      const [start, to, dry] = [{ ...now }, amounts(next), wet];
      if (was && dry === next.wet && Object.keys(to).every((id) => to[id as Id] === start[id as Id])) return pins();
      const fill = (t: number) => {
        const k = smooth(t);
        for (const id in to) now[id as Id] = mix(start[id as Id], to[id as Id], k);
        wet = mix(dry, next.wet, k);
        lay();
        pins();
        if (t === 1) void shine();
      };
      if (was) r.move("fill", 900, fill);
      else fill(1);
    },
  };
}
