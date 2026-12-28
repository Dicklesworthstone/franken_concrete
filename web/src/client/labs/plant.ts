/**
 * The batch plant loading trucks. The batch keeps the timetable of models/plant-batch.ts, whose rates are published ones,
 * and the loader and the trucks drive at ordinary speeds. The drum that is being charged turns as FrankenSim's drum does
 * with the concrete that is in it so far.
 */
import * as THREE from "three";
import { CHARGING, type Now, type State, type View } from "../../machines/plant";
import { fair } from "../../models/fair-sky";
import { gathering, restless, type Restless } from "../../models/gather";
import { CLEAR, type Weather } from "../../models/light";
import type { MixerPose } from "../../models/mixer";
import { atWork, PLANT, plantInSteps } from "../../models/plant";
import { batchOf, carry, read, volumeOf, type Batch, type Load } from "../../models/plant-batch";
import { feeding, yardInSteps } from "../../models/plant-yard";
import { slowly } from "../../models/slowly";
import { shadeUnder } from "../../models/under";
import { tumbling } from "./mixer-live";
import { WAITING, makePlace, orderTrees } from "./plant-place";
import { makeTrucks, placeOf } from "./plant-trucks";
import { breathe, clamp, mix, type Lab, type Look, type Pin, room, smooth, V, type Stage } from "./stage";

const MORNING: Weather = { ...CLEAR, elevation: 33, azimuth: 140 };
/** Slump of the mix, mm, and the drum's speed on the road, rpm. */
const SLUMP = 127;
const AGITATING = 3;
const KG = 2.20462262;
const GALLON = 3.785411784;
/** The scene opens with the stone running. */
const OPENING = 14;
/** How many times faster than life the plant works when the reader calls for the next truck: loading, changing trucks, weighing. */
const RUSH = { load: 16, change: 9, weigh: 30 } as const;
const TRUCKS = 4;

export default async function (stage: Stage, _choose: (values: Record<string, unknown>) => void, tell: (now: Now) => void): Promise<Lab> {
  const r = room(stage, { fov: 30, sway: 1.4, rise: [1.5, 65], depth: 3000, weather: MORNING, zoom: [0.35, 1.4], offset: (narrow) => (narrow ? [0, 0] : [0, 0.02]) });
  const air = r.air!;
  const light = r.detail === "light";
  orderTrees(light);

  /* ---------- What stands there ---------- */
  const plant = await slowly(plantInSteps({ detail: r.detail, open: true, noWash: true }));
  plant.lights(true);
  await breathe();
  const yard = await slowly(yardInSteps({ detail: r.detail }));
  await breathe();
  // What never moves is drawn together, the plant's with the yard's. Some moments of a round tell what does move.
  const works = new THREE.Group().add(plant.group, yard.group, shadeUnder("plant"));
  const kept: Restless = { moving: new Set(), bending: new Set() };
  const usual = batchOf({ yards: 9, moisture: 5 });
  const pose = (s: number, t: number) => {
    plant.set(atWork(s, usual, t));
    yard.set(feeding(t));
  };
  for (const [s, t] of [[70, 9], [90, 25], [200, 33.3], [238, 47]] as const) {
    const found = restless(works, () => pose(s, t), () => pose(OPENING, 2));
    for (const o of found.moving) kept.moving.add(o);
    for (const o of found.bending) kept.bending.add(o);
    await breathe();
  }
  await slowly(gathering(works, kept));
  r.scene.add(works);
  const trucks = await makeTrucks(TRUCKS, r.detail, WAITING);
  r.scene.add(trucks.group);
  await breathe();
  const place = await makePlace(r.detail);
  r.scene.add(place.group);
  const sky = fair(r.scene, air, 1000, { seed: 2 });
  // Sunlit concrete and gravel light what looks down on them.
  r.scene.add(new THREE.HemisphereLight("#000000", "#b3ab9c", 3.3));

  /* ---------- The batch ---------- */
  const state: State = { view: "yard", yards: 9, moisture: 5, next: false };
  let view: View = "yard";
  let opened = false;
  /** The load as drawn, which glides to what the reader asks for. */
  const load: Load = { yards: state.yards, moisture: state.moisture };
  let batch: Batch = batchOf(load);
  /** Seconds since the gate over the belt opened, trucks loaded so far, and seconds the yard and the belts have run. */
  let [s, round, clock, belts] = [OPENING, 0, 41, 90];
  /** Set while the plant hurries on to the next truck. */
  let [hurry, pace] = [false, 1];
  const now = read(batch, s);

  /* ---------- The drum ---------- */
  const drum = tumbling(light ? 24 : 36);
  const angles = [0.4, 1.7, 2.9, 0.9];
  /** The solver takes the load a yard at a time as it comes in. */
  const charge = () => {
    const loading = s < batch.done;
    drum.want(volumeOf(Math.max(1, Math.min(load.yards, Math.ceil(now.volume / volumeOf(1))))), SLUMP, loading ? CHARGING : AGITATING);
  };

  /* ---------- One moment ---------- */
  const truck: Partial<MixerPose> = { lights: true, drum: 0, pusher: 0, ladder: 0 };
  let spoken = 0;
  const spots = { truck: V(0, 4.7, 3.4) };
  const draw = (dt: number) => {
    read(batch, s, now);
    plant.set(atWork(s, batch, belts));
    yard.set(feeding(clock));
    const since = s - batch.done;
    for (let role = 0; role < TRUCKS; role++) {
      truck.drum = angles[(role + round) % TRUCKS];
      // The third axle comes down for a heavy load.
      truck.pusher = role ? 1 : 1 - smooth(clamp((since + 9) / 4));
      trucks.drive(placeOf(role, since), truck);
    }
    trucks.shown();
    if ((spoken += dt) < 0.2 && dt) return;
    spoken = 0;
    label();
    const live = drum.now;
    tell({
      seconds: s, loading: s < batch.done, aggregate: now.stone + now.sand, powder: now.cement + now.ash, water: now.water, yards: now.volume / volumeOf(1), aboard: now.aboard,
      drum: live && s < batch.done + 20 ? { torque: live.torque, pressure: live.pressure } : undefined,
    });
  };
  const work = (dt: number) => {
    if (load.yards !== state.yards || load.moisture !== state.moisture) {
      const near = (a: number, b: number, by: number) => a + clamp(b - a, -by, by);
      [load.yards, load.moisture] = [near(load.yards, state.yards, dt * 14), near(load.moisture, state.moisture, dt * 12)];
      const next = batchOf(load);
      s = carry(s, batch, next);
      batch = next;
    }
    const want = hurry ? (s < batch.done ? RUSH.load : s < batch.done + 60 ? RUSH.change : RUSH.weigh) : 1;
    pace += (want - pace) * Math.min(1, dt * (want < pace ? 9 : 4));
    s += dt * pace;
    clock += dt;
    belts += dt * Math.min(pace, 2);
    if (s >= batch.cycle) {
      s -= batch.cycle;
      round++;
      [hurry, pace] = [false, 1];
    }
    charge();
    drum.step(dt);
    const i = round % TRUCKS;
    const turned = drum.turn - before;
    before = drum.turn;
    angles[i] = angles[i]! + turned;
  };
  let before = 0;

  /* ---------- Where to look from ---------- */
  const look = (): Look => {
    const n = r.narrow();
    if (view === "scales") return n ? { at: V(-7.4, 5.4, 0.4), distance: 57, turn: -51, rise: 11 } : { at: V(-8.7, 5.4, 0.4), distance: 42, turn: -40, rise: 11 };
    // From behind the drum, between two legs of the tower: the hopper, what falls into it, and the drum's mouth.
    if (view === "truck") return { at: V(0, 3.5, 0.6), distance: n ? 11.5 : 8.2, turn: n ? 114 : 112, rise: 5 };
    return n ? { at: V(-4.5, 5.5, 3), distance: 78, turn: 30, rise: 9 } : { at: V(-5.5, 5.2, 4), distance: 56, turn: 27, rise: 7.5 };
  };
  const squares: Record<View, readonly [x: number, y: number, z: number, half: number]> = { yard: [-6, 4, -12, 80], scales: [-7, 4, 0, 22], truck: [0, 3, 1, 12] };
  const [square, left]: [number[], number[]] = [[...squares.yard], [...squares.yard]];
  let going = true;
  /** The square the shadows are drawn for goes along with the camera. */
  const shade = () => {
    const k = r.gliding();
    for (let i = 0; i < 4; i++) square[i] = mix(left[i]!, squares[view][i]!, k);
    air.shadowAt(square[0]!, square[1]!, square[2]!, square[3]!, 0, 0.1);
    going = k < 1;
  };

  /* ---------- Labels ---------- */
  const pounds = (kg: number) => `${(Math.round((kg * KG) / 10) * 10).toLocaleString("en-US")} lb`;
  const at = { stone: V(PLANT.bin.x, 3.9, 1.3), powder: V(PLANT.cement.x, 9.3, 0.9), meter: V(PLANT.water.x, 3.4, PLANT.water.z), drum: V(1.1, 3.1, 1.3) };
  const label = () => {
    const stone: Pin = { at: at.stone, html: `<b>Stone and sand</b><i>${pounds(now.stone + now.sand)}</i>`, cls: "go" };
    const powder: Pin = { at: at.powder, html: `<b>Cement and ash</b><i>${pounds(now.cement + now.ash)}</i>`, cls: "go" };
    const water: Pin = { at: at.meter, html: `<b>Water</b><i>${Math.round(now.water / GALLON)} gal</i>`, cls: "go" };
    const mixer: Pin = { at: spots.truck, html: `<b>Truck</b><i>${(now.volume / volumeOf(1)).toFixed(1)} yd</i>` };
    const lists: Record<View, Pin[]> = {
      yard: s < batch.done + 8 ? [stone, mixer] : [stone, powder],
      scales: [stone, powder, water],
      truck: s < batch.done + 6 ? [{ at: at.drum, html: `<b>In the drum</b><i>${pounds(now.aboard)}</i>`, cls: "go" }] : [],
    };
    r.pins(lists[view]);
  };

  r.always((dt) => {
    sky.drift(dt);
    if (going) shade();
    work(dt);
    place.step(dt);
    draw(dt);
  });

  work(0);
  draw(0);
  shade();
  going = true;
  r.go(look(), true);
  await r.start();

  return {
    update(next: State) {
      const called = opened && next.next !== state.next;
      Object.assign(state, next);
      if (called) hurry = true;
      if (state.view !== view || !opened) {
        view = state.view;
        square.forEach((v, i) => (left[i] = v));
        going = true;
        r.go(look(), !opened);
        if (r.still || !opened) shade();
      }
      if (r.still) {
        // Nothing moves by itself, so a call for the next truck shows the next moment worth seeing.
        if (called) s = s < batch.done ? batch.weigh.cement[0] + 30 : OPENING;
        hurry = false;
        const was = batch;
        [load.yards, load.moisture] = [state.yards, state.moisture];
        batch = batchOf(load);
        s = carry(s, was, batch);
        draw(0);
      }
      opened = true;
      label();
      r.poke();
    },
  };
}
