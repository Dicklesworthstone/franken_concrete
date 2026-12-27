/**
 * The footing of a bridge pier hardening in its pit by the Missouri, cut across, with the engine's temperatures on the
 * cut. The scene has a clock of its own, which runs from the pour until a day after the peak. Metres, the cut in the
 * plane z = 0, and behind it the finished piers in a row to the river.
 */
import * as THREE from "three";
import type { Scene, State } from "../../figures/heat";
import { LIMIT } from "../../scenarios/heat";
import { fair } from "../../models/fair-sky";
import { gravelNormal } from "../../models/kit";
import { loaderInSteps, STANDING } from "../../models/plant-loader";
import { makeCone, makeToilet } from "../../models/pallet";
import type { Weather } from "../../models/light";
import { BLOCK, BOTTOM, digging, FOOT, footingInSteps, groundAt, Warmth, type Footing } from "../../models/mass-footing";
import { HIGH, onBridge, seasonAt, valley } from "../../models/missouri";
import { slowly } from "../../models/slowly";
import { makeStanding } from "../../models/standing";
import { carsInSteps } from "../../models/cars";
import { breathe, clamp, mix, room, smooth, V, type Lab, type Look, type Pin, type Stage } from "./stage";

const AFTERNOON: Weather = { elevation: 25, azimuth: 236, turbidity: 3.2, rayleigh: 1.5, mie: 0.004, mieG: 0.8, sun: 4.4, sunColor: "#ffdcae", sky: 0.68, exposure: 0.56, dome: 0.9 };
/** Hours of the footing's life in a second of ours, and seconds that the end stands before it starts again. */
const [PACE, REST] = [5, 2.6];
const quarters = ["", "¼", "½", "¾"];
const feet = (v: number) => `${Math.floor(v)}${quarters[Math.round((v % 1) * 4)]} ft`;

/** What stands about on a building site: the loader that dug the ramp, two pickups, a fence round the lumber and a cabin nobody misses. */
function* yard(): Generator<void, THREE.Group> {
  const group = new THREE.Group();
  const loader = yield* loaderInSteps({ detail: "light" });
  loader.set({ ...STANDING, x: 24, z: -27, heading: -0.7, steer: 0.18 });
  group.add(loader.group);
  yield;
  group.add((yield* carsInSteps([{ kind: "pickup", x: 29.5, z: -15, yaw: 2.5, color: "#e4e4e0" }, { kind: "pickup", x: 34.5, z: -17.6, yaw: 2.42, color: "#28415c" }], "street")).group);
  yield;
  const toilet = makeToilet({ detail: "light" });
  toilet.set({ door: 0 });
  toilet.group.position.set(37, 0, -40);
  toilet.group.rotation.y = -0.5;
  group.add(toilet.group);
  yield;
  for (const [x, z] of [[8.7, 6.4], [9.1, 2.6], [9.6, -10.9]] as const) {
    const cone = makeCone({ detail: "light" });
    cone.group.position.set(x, groundAt(x, z), z);
    group.add(cone.group);
  }
  return group;
}

export default async function (stage: Stage, _choose: unknown, tell: (now: Partial<State>) => void): Promise<Lab> {
  const r = room(stage, { fov: 27, sway: 1.8, rise: [5, 60], depth: 6000, weather: AFTERNOON, zoom: [0.3, 1.5], turn: [-52, 74], offset: (narrow) => (narrow ? [0, 0.02] : [0, 0.02]) });
  const air = r.air!;
  const light = r.detail === "light";
  air.sun.shadow.autoUpdate = false;

  /* ---------- The site ---------- */
  gravelNormal();
  await breathe();
  r.scene.add(await slowly(digging(!light)));
  const country = await valley(r.detail, AFTERNOON, slowly);
  r.scene.add(country.group);
  const sky = fair(r.scene, air, 2600, { seed: 5 });
  await breathe();

  /* ---------- Who is there ---------- */
  const reader = makeStanding({ who: 4, pose: { look: [0.42, 0.05], bend: 0.12 }, vest: "#d8e24a", helmet: "#f2f2ee", rubberBoots: true, detail: r.detail }).group;
  const watcher = makeStanding({ who: 2, pose: { look: [0.45, -0.1], bend: 0.05 }, vest: "#f0752e", helmet: "#f4d13c", detail: r.detail }).group;
  watcher.position.set(9.7, groundAt(9.7, -4.4), -4.4);
  watcher.rotation.y = -Math.PI / 2 + 0.25;
  r.scene.add(reader, watcher);
  await breathe();
  const things = await slowly(yard());
  r.scene.add(things);
  await breathe();

  /* ---------- The footing ---------- */
  const warmth = new Warmth();
  let scene: Scene | undefined;
  let made: Footing | undefined;
  let raised = "";
  let raising: Promise<void> | undefined;
  const sizeOf = (s: Scene) => `${s.wide} ${s.thick}`;
  /** Builds it anew for another size. While it is being built the one before stands. */
  const raise = () =>
    (raising ??= (async () => {
      while (raised !== sizeOf(scene!)) {
        const s = scene!;
        const next = await slowly(footingInSteps({ wide: s.wide * FOOT, thick: s.thick * FOOT, warmth, detail: r.detail }));
        next.cover.visible = scene!.blanket;
        if (made) {
          next.group.visible = false;
          r.scene.add(next.group);
          await r.prepare(next.group);
          made.group.removeFromParent();
          made.dispose();
          next.group.visible = true;
          next.cover.visible = scene!.blanket;
        } else r.scene.add(next.group);
        made = next;
        raised = sizeOf(s);
        reader.position.copy(next.logger).add(V(0.36, 0, 0.62));
        reader.position.y = groundAt(reader.position.x, reader.position.z);
        reader.rotation.y = Math.atan2(-0.36, -0.62);
        air.sun.shadow.needsUpdate = true;
        pins();
      }
      raising = undefined;
      r.poke();
    })());

  /* ---------- The clock ---------- */
  let [hour, playing, rested, told] = [0, false, 0, -1];
  const end = () => ((scene?.curve.length ?? 2) - 1) * 6;
  const warm = () => {
    const c = scene!.curve;
    const k = Math.min(c.length - 2, Math.floor(hour / 6));
    return c[k]! + (c[k + 1]! - c[k]!) * (hour / 6 - k);
  };
  const pins = () => {
    if (!scene || !made) return;
    const { middle } = made.sensors;
    const out: Pin[] = [{ at: V(middle.x, middle.y, 0.06), html: `<b>Middle</b><i>${Math.round(warm())} °F</i>`, cls: "warm" }];
    if (scene.look === "cut") {
      const limit = warmth.reach(hour, LIMIT);
      if (limit !== null && limit > 0.25) out.push({ at: V((limit * scene.wide * FOOT) / 2, middle.y + 0.04, 0.04), html: `<i>${LIMIT} °F</i>`, cls: "limit" });
      out.push({ at: V((scene.wide * FOOT) / 2 - 0.9, BOTTOM - 0.1, 0.5), html: `<b>${feet(scene.wide)} wide, ${feet(scene.thick)} thick</b>`, cls: "size" });
    } else out.push({ at: V(0, BOTTOM + scene.thick * FOOT + 2.9, BLOCK.column), html: "<b>The column goes here</b>" }, { at: V(onBridge(48).x, HIGH + 2.4, onBridge(48).z), html: "<b>Finished piers</b>" });
    r.pins(out);
  };
  const show = () => {
    warmth.at(hour);
    pins();
  };
  r.always((s) => {
    sky.drift(s);
    if (!scene) return;
    country.flow(s * 1.4);
    if (!playing) return;
    if (hour < end()) hour = Math.min(end(), hour + s * PACE);
    else if ((rested += s) > REST) [hour, rested] = [0, 0];
    show();
    const whole = Math.floor(hour);
    if (whole !== told) tell({ hour: (told = whole) + 0.5 });
  });

  /* ---------- Where to look from ---------- */
  const look = (s: Scene): Look => {
    const n = r.narrow();
    const [wide, thick] = [s.wide * FOOT, s.thick * FOOT];
    if (s.look === "site") return { at: V(n ? 5 : 8, -1.2, n ? -9 : -13), distance: n ? 56 : 50, turn: n ? -28 : -33, rise: 12 };
    // The panels stand to the left and right of the middle, and both halves of the cut are alike.
    const across = n ? wide * 0.68 + 1.6 : wide * 0.7 + 2.3;
    return { at: V(wide * (n ? 0.1 : 0.17) + (n ? 0.5 : 1.15), BOTTOM + thick + 0.9, 0), distance: Math.max(across * (n ? 3.1 : 2.75), thick * 3.6 + 6), turn: -20, rise: 9 };
  };
  const HALF = { cut: [0, -1.5, -2, 9], site: [2, 0, -6, 30] } as const;
  const from = [...HALF.cut] as number[];
  const square = [...HALF.cut] as number[];
  let cast = false;
  r.always(() => {
    if (cast || !scene) return;
    const k = r.gliding();
    HALF[scene.look].forEach((v, i) => (square[i] = mix(from[i]!, v, k)));
    air.shadowAt(square[0]!, square[1]!, square[2]!, square[3]!, 12, 0.08);
    air.sun.shadow.needsUpdate = true;
    cast = k === 1;
  });

  air.shadowAt(0, -1.5, -2, 9, 12, 0.08);
  let ready: () => void;
  const first = new Promise<void>((go) => (ready = go));
  const update = (next: Scene) => {
    const was = scene;
    scene = next;
    if (!was || was.cells !== next.cells) warmth.set(next.cells, next.across);
    // Only a whole hour comes from the reader.
    if (!was || (Number.isInteger(next.hour) && next.hour !== was.hour)) [hour, rested] = [next.hour, 0];
    hour = clamp(hour, 0, end());
    playing = next.play && !r.still;
    if (r.still && next.play) tell({ play: false });
    if (!was || seasonAt(was.air) !== seasonAt(next.air)) country.dress(seasonAt(next.air));
    if (made && made.cover.visible !== next.blanket) {
      made.cover.visible = next.blanket;
      air.sun.shadow.needsUpdate = true;
    }
    if (!was) ready();
    if (raised !== sizeOf(next)) void raise();
    const view = (s: Scene) => `${s.look} ${s.wide} ${s.thick}`;
    if (!was || view(was) !== view(next)) {
      for (let i = 0; i < 4; i++) from[i] = square[i]!;
      cast = false;
      r.go(look(next), !was, was?.look === next.look ? 700 : 1900);
    }
    show();
    r.poke();
  };
  return {
    update(next: Scene) {
      const opening = !scene;
      update(next);
      if (opening) void first.then(() => raise()).then(() => r.start());
    },
  };
}
