/**
 * The kiln line at dusk. The nodules come from the grain solver and carry the shell round with them; all else that moves is
 * geared to the kiln's speed and to what it makes. Metres, clinker moving to +x.
 */
import * as THREE from "three";
import { bedC, FOOT, gasC, pace, shellC, type Now, type State, type View } from "../../machines/kiln";
import { COOLER, coolerAt, coolerInSteps } from "../../models/cooler";
import { CUT, KILN, axisY, insideRadius, kilnInSteps, lineX } from "../../models/kiln";
import { FEET } from "../../models/kiln-dims";
import { coarse, fromAfar, settle } from "../../models/kiln-parts";
import { STEPS } from "../../models/kiln-heat";
import type { Weather } from "../../models/light";
import { flapsAt, makePreheater, makeTertiary, TOWER } from "../../models/preheater";
import { haze } from "../../models/scenery";
import { slowly } from "../../models/slowly";
import { makeStanding, type PoseName } from "../../models/standing";
import { away, type Away, type Slice } from "../physics";
import { clouds, glows, makeWorks, orderTrees, pools } from "./kiln-works";
import { breathe, clamp, type Lab, type Look, type Pin, room, V, type Stage } from "./stage";

const DUSK: Weather = { elevation: 5, azimuth: 303, turbidity: 8, rayleigh: 3.8, mie: 0.005, mieG: 0.8, sun: 6, sunColor: "#ff9450", sky: 1.05, exposure: 0.6, dome: 0.34 };

/** Metres from the feed end of a place given in feet from the outlet. */
const down = (feet: number) => KILN.length * (1 - feet / FEET);
/** A slice of the bed, and the stretch its copies fill. Finer where the camera comes close, coarser on a phone. */
interface Stretch {
  long: number;
  grains: [least: number, most: number];
  from: number;
}
const SLICES: Record<"full" | "light", Record<"fire" | "nodules", Stretch>> = {
  full: { fire: { long: 1.53, grains: [0.04, 0.066], from: CUT.from }, nodules: { long: 1.1, grains: [0.03, 0.05], from: KILN.length - 6.6 } },
  light: { fire: { long: 1.53, grains: [0.055, 0.08], from: KILN.length - 9.2 }, nodules: { long: 1.1, grains: [0.044, 0.07], from: KILN.length - 5.5 } },
};
const BORE = insideRadius(64);

export default async function (stage: Stage, choose: (values: Record<string, unknown>) => void, tell: (now: Now) => void): Promise<Lab> {
  const r = room(stage, { fov: 24, sway: 1.6, rise: [1.5, 60], weather: DUSK, zoom: [0.35, 1.4], offset: (narrow) => (narrow ? [0, 0] : [0, 0.02]) });
  const air = r.air!;
  const light = r.detail === "light";
  orderTrees(light);
  const ahead = new THREE.Vector3();
  let toward = NaN;
  r.scene.onBeforeRender = (_, __, camera) => {
    // Close views would lose the country behind them.
    const eye = camera as THREE.PerspectiveCamera;
    eye.far = 4200;
    eye.updateProjectionMatrix();
    // The haze has the color of the sky it stands in front of: that of lit cloud near the sun, and dark away from it.
    eye.getWorldDirection(ahead).setY(0).normalize();
    const now = THREE.MathUtils.radToDeg(Math.atan2(ahead.x, -ahead.z));
    if (Math.abs(now - toward) < 0.5) return;
    toward = now;
    const sunny = ahead.dot(air.sunward) / Math.hypot(air.sunward.x, air.sunward.z);
    haze(r.scene, air, 2300, now, THREE.MathUtils.lerp(DUSK.dome, 1, THREE.MathUtils.smoothstep(sunny, 0, 0.85)));
  };

  /* ---------- The line ---------- */
  const options = { open: true, detail: r.detail };
  const kiln = await slowly(kilnInSteps({ ...options, machinery: "full" }));
  await breathe();
  const tower = fromAfar(() => makePreheater(options));
  await breathe();
  const cooler = await slowly(coolerInSteps(options));
  await breathe();
  const air3 = coarse(light, () => settle(makeTertiary(), { mudTop: 1.4, mudBottom: 0, mud: 0.5, dust: 0.8 }));
  r.scene.add(kiln.group, tower.group, cooler.group, air3);
  await breathe();
  const from = (of: (share: number) => number | undefined) => Array.from({ length: STEPS }, (_, i) => of(1 - i / (STEPS - 1)) ?? 0);
  kiln.setHeat(from(bedC));
  kiln.setScan(0, from(shellC));
  let scanned = 0;
  const works = await makeWorks(light, air.sunward, breathe);
  r.scene.add(works.group, glows(works.lamps, "#ffce8a", 1900), glows(works.beacons, "#ff2412", 3400));

  /* ---------- People ---------- */
  const people: [x: number, y: number, z: number, yaw: number, pose: PoseName, vest: string][] = [
    [44.2, COOLER.floor.y, 4.2, -1.9, "ease", "#e2e64a"],
    [45.3, COOLER.floor.y, 4.9, -2.3, "ease", "#ff7a2a"],
    [24, 0, 13, 2.8, "ease", "#e2e64a"],
  ];
  for (const [i, [x, y, z, yaw, pose, vest]] of people.entries()) {
    const p = makeStanding({ who: ([4, 5, 0] as const)[i] ?? 0, pose, vest, detail: r.detail }).group;
    p.position.set(x, y, z);
    p.rotation.y = yaw;
    r.scene.add(p);
    await breathe();
  }

  /* ---------- Lamps that light what is near them ---------- */
  const fireglow = new THREE.PointLight("#ff8a3a", 170, 40, 1.5);
  fireglow.position.set(lineX(62), axisY(62) + 0.6, 5.5);
  const deck = new THREE.PointLight("#ffd7a0", 260, 34, 1.7);
  deck.position.set(3, 17.5, 9);
  const grate = new THREE.PointLight("#ffe2b8", 420, 44, 1.6);
  grate.position.set(55, 13, 9);
  r.scene.add(fireglow, deck, grate);
  // The gravel, lit by the low sun, the sky and the yard's lamps, lights what looks down on it. Under the lamp at the
  // cooler it gets some 4.5 more than elsewhere, and gives that back from around there: a light below the ground does it.
  const gravel = new THREE.Color("#a58f76");
  r.scene.add(new THREE.HemisphereLight("#000000", gravel, 2.2));
  const back = new THREE.PointLight(gravel.clone().multiply(grate.color), 325, 34, 2);
  back.position.set(55, -6, 2);
  r.scene.add(back);
  haze(r.scene, air, 2300, 330);
  const sky = clouds(air.sunward);
  r.scene.add(sky.mesh, pools(works.low));

  /* ---------- Where to look from ---------- */
  const state: State = { view: "line", rpm: 3.6, fill: 6, at: 26, scan: false };
  let shown: View | undefined;
  const look = (view: View): Look => {
    const n = r.narrow();
    if (view === "fire") {
      const x = clamp(down(state.at), n ? 40 : 36, 67);
      return { at: V(lineX(x), axisY(x) - 0.2, 0), distance: n ? 44 : 38, turn: 22, rise: 13 };
    }
    if (view === "nodules") return { at: V(lineX(68.4), axisY(68.4) - 0.5, -0.2), distance: n ? 21 : 13.5, turn: 64, rise: 21 };
    if (view === "drive") return { at: V(-0.6, 11.2, 1.6), distance: n ? 34 : 24, turn: 30, rise: 11 };
    if (view === "cooler") return { at: V(n ? 46 : 50, 7, 0), distance: n ? 62 : 52, turn: 24, rise: 11 };
    return n ? { at: V(-1, 56, 0), distance: 445, turn: 38, rise: 2.4 } : { at: V(-3, 41, 0), distance: 296, turn: 36, rise: 1.6 };
  };
  const reach: Record<View, [x: number, y: number, half: number]> = { line: [-10, 20, 180], fire: [22, 10, 26], nodules: [32, 11, 12], drive: [0, 10, 17], cooler: [52, 6, 28] };

  /* ---------- Labels ---------- */
  const F = (c: number) => `${Math.round((c * 9) / 5 + 32).toLocaleString("en-US")} °F`;
  const pins = () => {
    const share = state.at / FEET;
    const x = down(state.at);
    const over = (up: number, z = 0) => V(lineX(x), axisY(x) + up, z);
    const lists: Record<View, () => Pin[]> = {
      line: () => [
        { at: V(TOWER.x[1], 104, 8), html: "<b>Preheater tower</b>" },
        { at: over(3.2), html: `<b>${F(bedC(share))}</b><i>${state.at} ft up</i>`, cls: "go" },
        { at: V(55, 13, 4), html: "<b>Cooler</b>" },
      ],
      fire: () => {
        const shell = shellC(share);
        return [
          { at: over(1.1), html: `<b>Gas</b><i>${F(gasC(share))}</i>`, cls: "go" },
          { at: over(-1.5, -0.6), html: `<b>Bed</b><i>${F(bedC(share))}</i>`, cls: "go" },
          ...(shell === undefined ? [] : [{ at: over(3), html: `<b>Shell</b><i>${F(shell)}</i>` }]),
        ];
      },
      nodules: () => [
        { at: V(lineX(71.3), axisY(71.3) + 0.55, 0), html: "<b>Burner</b>" },
        { at: V(lineX(64), axisY(64) + 1.95, -0.8), html: "<b>Clinker crust</b>" },
      ],
      drive: () => [
        { at: V(lineX(35.1), axisY(35.1) + 1.4, 3), html: "<b>Girth gear</b><i>172 teeth</i>" },
        { at: V(lineX(35.1), axisY(35.1) - 2.4, 3.4), html: "<b>Pinion</b><i>21 teeth</i>" },
        { at: V(lineX(38.5), axisY(38.5) - 0.4, 2.7), html: "<b>Riding ring</b>" },
      ],
      cooler: () => [
        { at: V(37, 9.2, 1), html: `<b>Clinker</b><i>${F(bedC(0))}</i>`, cls: "go" },
        { at: V(55, 5.2, 2), html: "<b>Moving rows</b>" },
        { at: V(COOLER.crusher.x, 6, 2), html: "<b>Hammer crusher</b>" },
      ],
    };
    r.pins(lists[state.view]());
  };

  /* ---------- The bed ---------- */
  let sim: Away<"grains"> | undefined;
  let slice: Slice | undefined;
  const stretches = SLICES[r.detail];
  let place = stretches.fire;
  let due: ReturnType<typeof setTimeout> | undefined;
  /** Kiln's turn when this slice began, and now. */
  let [begun, turn] = [0, 0];
  const inside = () => state.view === "fire" || state.view === "nodules";
  /** Shows the newest grains, and turns the shell with them. */
  const take = () => {
    const now = sim?.read();
    if (!now) return false;
    turn = begun + now.turn;
    kiln.setGrains({ places: now.places, radii: now.radii, radius: BORE, long: place.long, from: place.from, to: KILN.length });
    tell({ lean: now.lean, nodules: now.radii.length, pace: sim!.pace });
    return true;
  };
  /** For a reader who wants no motion: one bed of grains, at rest. */
  const once = async () => {
    for (let i = 0; i < 40 && !take(); i++) await new Promise((go) => setTimeout(go, 250));
    sim?.run(false);
    pose();
    r.poke();
  };
  const roll = () => {
    const wanted = stretches[state.view === "nodules" ? "nodules" : "fire"];
    const next: Slice = { radius: BORE, length: wanted.long, fill: state.fill / 100, grains: wanted.grains, slope: KILN.slope, seed: 7 };
    clearTimeout(due);
    if (slice && slice.fill === next.fill && slice.length === next.length) return;
    due = setTimeout(
      () => {
        sim?.free();
        kiln.setGrains();
        slice = next;
        place = wanted;
        begun = turn;
        sim = away("grains", next, { rpm: state.rpm });
        sim?.run(inside());
        if (sim && r.still) void once();
      },
      slice ? 250 : 0,
    );
  };

  /* ---------- Turning ---------- */
  let [clock, made] = [0, 0];
  const pose = () => {
    kiln.set({ turn, gas: clock * 12, feed: state.fill / 100, fire: 1 });
    tower.set({ flaps: flapsAt(clock), fan: (clock * TOWER.fan.rpm * Math.PI) / 30 });
    cooler.set(coolerAt(made));
  };
  /** Brings the heat camera's colours in or out, by at most `step`. */
  const scan = (step: number) => {
    const to = state.scan && state.view !== "nodules" && state.view !== "cooler" ? 1 : 0;
    if (scanned !== to) kiln.setScan((scanned = to > scanned ? Math.min(to, scanned + step) : Math.max(to, scanned - step)));
  };
  r.always((s) => {
    clock += s;
    made += s * pace(state);
    sky.drift(clock);
    works.drive(clock);
    scan(s * 2.5);
    if (inside()) take();
    else {
      // Out of the fire nothing reads the grains, so the shell keeps its own time.
      begun += (s * state.rpm * Math.PI) / 30;
      turn += (s * state.rpm * Math.PI) / 30;
    }
    pose();
  });

  r.pick(
    () => [V(TOWER.x[1], 60, 5), V(lineX(62), axisY(62), 0), V(0, 11, 2), V(54, 6, 0)],
    70,
    (i) => state.view === "line" && choose({ view: (["line", "fire", "drive", "cooler"] as const)[i] }),
  );
  kiln.setGlow(0.8);
  cooler.setGlow(0.8);
  air.shadowAt(...([reach.line[0], reach.line[1], 0, reach.line[2]] as const));
  r.go(look("line"), true);
  pose();
  await r.start();

  return {
    update(next: State) {
      const was = { ...state };
      Object.assign(state, next);
      const moved = shown !== state.view;
      if (moved || (state.view === "fire" && was.at !== state.at)) {
        r.go(look(state.view), !shown);
        if (moved) {
          const [x, y, half] = reach[state.view];
          air.shadowAt(x, y, 0, half);
        }
        shown = state.view;
      }
      if (inside()) roll();
      if (!r.still) sim?.run(inside());
      else scan(1);
      sim?.steer({ rpm: state.rpm });
      pose();
      pins();
      r.poke();
    },
  };
}
