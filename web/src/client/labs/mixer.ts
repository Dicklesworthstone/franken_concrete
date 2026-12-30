/**
 * A loaded concrete mixer: at the plant, sawn open while it mixes, its gearbox at work, and out on the road. The drum and
 * the concrete in it follow the drum's solver, the truck on its springs follows the truck's (mixer-live.ts), and the gears
 * turn with the drum by their teeth. Metres; the truck stands at the origin and faces +z.
 */
import * as THREE from "three";
import { AGITATING, DENSITY, INCH, MPH, ROUGH, SLOWER, SPEEDS, YARD3, pounds, standing, type Now, type State, type View } from "../../machines/mixer";
import { fair } from "../../models/fair-sky";
import { DRUM, MIXER, mixerParts, onAxis, radiusAt, type MixerPose } from "../../models/mixer";
import { MASS } from "../../models/mixer-size";
import { middleOf } from "../../models/mixer-load";
import { GOLDEN, type Weather } from "../../models/light";
import { slowly } from "../../models/slowly";
import { drive, gaining, ridden, riding, tumbling } from "./mixer-live";
import { makeDrive, type Drive } from "./mixer-road";
import { makeSite, orderTrees } from "./mixer-yard";
import { breathe, clamp, mix, type Lab, type Look, type Pin, room, smooth, V, type Stage } from "./stage";

/** The sun low behind the truck's right shoulder: it rakes the sawn face and lights the side the camera drives along. */
const EVENING: Weather = { ...GOLDEN, azimuth: 292, elevation: 15 };
const [GRAVEL, VERGE] = ["#a89c88", "#6f7056"];
/** A speed hump as the Institute of Transportation Engineers has it is 12 ft long. */
const HUMP = 3.6576;
const WHOLE = DRUM.length;

export default async function (stage: Stage, _choose: unknown, tell: (now: Now) => void): Promise<Lab> {
  const r = room(stage, { fov: 26, sway: 1.4, rise: [2, 70], weather: EVENING, depth: 2600, zoom: [0.35, 1.5], offset: (narrow) => (narrow ? [0, 0] : [0, 0.03]) });
  const air = r.air!;
  const light = r.detail === "light";
  orderTrees(light);
  const state: State = { view: "work", yards: 10, slump: 4, rpm: 12, slow: true, mph: 35, surface: "county", bump: 2, thrown: false, third: true };

  /* ---------- What there is ---------- */
  const mixer = await slowly(mixerParts({ detail: light ? "middle" : "full", unit: "27", gears: true, cut: true }));
  r.scene.add(mixer.group);
  await breathe();
  const site = await makeSite(light);
  r.scene.add(site.group);
  let track: Drive | undefined;
  /** The road is built once the page is quiet, or when it is asked for. */
  let laying: Promise<Drive> | undefined;
  const lay = () =>
    (laying ??= makeDrive(light, air.sunward).then(async (made) => {
      made.group.visible = false;
      r.scene.add(made.group);
      await r.prepare(made.group);
      return (track = made);
    }));
  // Work lamps: one on the sawn face, one over the gearbox. They stay in the scene, dark, so that no shader is built anew.
  const lamp = new THREE.SpotLight("#fff4e6", 0, 16, 0.34, 0.6, 1.8);
  lamp.position.set(-4.2, 5.2, -8);
  lamp.target.position.set(0, 2.2, -1.5);
  const bulb = new THREE.PointLight("#fff0dc", 0, 5, 1.8);
  bulb.position.set(1.25, 3.0, 0.9);
  r.scene.add(lamp, lamp.target, bulb);
  // What the ground gives back to the undersides: gravel in the yard, grass and asphalt on the road.
  const back = new THREE.HemisphereLight("#000000", GRAVEL, 1.9);
  r.scene.add(back);
  const sky = fair(r.scene, air, 1500, { seed: 6 });

  // In the yard hardly a shadow moves, so a phone draws them twice a second.
  const { shadow } = air.sun;
  let shaded = 0;

  /* ---------- What moves it ---------- */
  /** Out on the road, and not in the yard. */
  let away = false;
  const drum = tumbling(light ? 36 : 44);
  const truck = riding(true);
  /** Turn of the drum as drawn, how far it is sawn open, and the lamps. */
  let [turn, open, lit, glow] = [0, 0, 0, 0];
  // Asked for before the road is built, the truck waits in the yard.
  const speed = () => (away ? state.mph * MPH : 0);
  /** How fast the driver goes, on the way to the speed asked for. */
  let pace = 0;
  const orders = () => drive(pace, drum.volume, drum.hangs, state.third);
  const usual = standing(state.yards, state.third);
  let [peak, held] = [usual[2], 0];

  const change: Partial<MixerPose> = {};
  const pose = () => {
    change.drum = turn;
    change.load = drum.volume;
    change.lies = drum.lies;
    // The saw comes in from the back.
    change.cut = open > 0 ? mix(WHOLE - 0.02, middleOf(drum.volume).at, smooth(open)) : Infinity;
    change.lights = away;
    change.distance = truck.went;
    if (truck.now) ridden(truck.now, change);
    else change.pusher = state.third ? 0 : 1;
    mixer.set(change);
    track?.at(truck.went);
    lamp.intensity = 280 * lit;
    bulb.intensity = 9 * glow;
  };
  const report = (seconds: number) => {
    const [d, g] = [drum.now, truck.now];
    if (!d || !g) return;
    const axles = [g.loads[0]! + g.loads[1]!, g.loads[2]! + g.loads[3]!, g.loads.slice(4).reduce((a, b) => a + b, 0)] as Now["axles"];
    axles.forEach((n, i) => (usual[i]! += (n - usual[i]!) * Math.min(1, seconds / 1.5)));
    held += seconds;
    if (axles[2] > peak || held > 4) [peak, held] = [axles[2], 0];
    tell({ torque: d.torque, pressure: d.pressure, speed: d.speed, turns: drum.since / (2 * Math.PI), mph: g.speed / MPH, axles, usual: [...usual], peak });
  };
  let since = 0;
  const advance = (seconds: number) => {
    const before = drum.turn;
    drum.step(seconds);
    turn += (drum.turn - before) / (state.view === "gears" && state.slow ? SLOWER : 1);
    pace = r.still ? speed() : gaining(pace, speed(), MASS.empty + drum.volume * DENSITY, seconds);
    truck.steer(orders());
    truck.step(seconds);
    report(seconds);
  };
  r.always((s) => {
    sky.drift(s);
    advance(s);
    if (!away) site.step(s);
    if (light && !away && (shaded += s) > 0.5) [shaded, shadow.needsUpdate] = [0, true];
    if (!cast) shade();
    pose();
    track?.blow(s);
    if (open > 0) mixer.load!.drift(s);
    since += s;
    if (since > 0.2) {
      since = 0;
      pins();
    }
  });

  /* ---------- Where to look from ---------- */
  const look = (view: View): Look => {
    const n = r.narrow();
    if (view === "drum") return { at: V(0, 2.22, -1.4), distance: n ? 10.5 : 7.2, turn: n ? 196 : 204, rise: 13 };
    if (view === "gears") return { at: V(0.02, 1.95, 0.4), distance: n ? 3 : 2.15, turn: 56, rise: 60 };
    if (view === "road") return { at: V(0, n ? 3.6 : 1.7, n ? -0.6 : -0.4), distance: n ? 32 : 24, turn: -62, rise: 6.5 };
    return { at: V(n ? 0 : -0.4, n ? 4.6 : 2.5, -1.4), distance: n ? 34 : 25, turn: -43, rise: 4.5 };
  };
  /** The square the shadows are drawn for goes along with the camera. */
  const boxes: Record<View, readonly [x: number, y: number, z: number, half: number]> = { work: [-3, 3, -13, 30], drum: [0, 2, -1, 6], gears: [0, 2, 0, 4], road: [2, 2, -7, 28] };
  const [boxed, box]: [number[], [number, number, number, number]] = [[...boxes.work], [...boxes.work]];
  let cast = false;
  const shade = () => {
    const k = r.gliding();
    for (let i = 0; i < 4; i++) box[i] = mix(boxed[i]!, boxes[shown ?? "work"][i]!, k);
    air.shadowAt(...box, 0, 0.1);
    shadow.needsUpdate = true;
    cast = k === 1;
  };

  /* ---------- Labels ---------- */
  const pins = () => {
    const list: Pin[] = [];
    const n = r.narrow();
    // On the way to the road or back they belong to the place that is still in sight.
    const view = (state.view === "road") === away ? state.view : shown;
    if (view === "work") {
      list.push({ at: V(0, onAxis(1.4)[0] + 1.3, onAxis(1.4)[1]), html: `<b>${state.yards} cu yd</b><i>${drum.now ? ((drum.now.speed * 30) / Math.PI).toFixed(1) : state.rpm} rpm</i>`, cls: "go" });
      if (!n) list.push({ at: site.next, html: "<b>Next truck, loading</b>" });
    }
    if (view === "drum" && open > 0.98) {
      const at = middleOf(drum.volume).at;
      const [y, z] = onAxis(at);
      const rad = radiusAt(at);
      list.push({ at: V(rad * 0.92, y + 0.62, z), html: "<b>Rising side</b>" });
      if (drum.now) list.push({ at: V(0, y - rad * 0.45, z - 0.35), html: `<b>Load hangs</b><i>${(drum.now.offset / INCH).toFixed(0)} in off center</i>`, cls: "go" });
    }
    if (view === "gears") {
      const rpm = drum.now ? (drum.now.speed * 30) / Math.PI : state.rpm;
      const stages: [name: string, z: number, up: number, k: number][] = [["Oil motor", 0.6, 0.1, SPEEDS[0]!], ["Stage 1", 0.36, 0.3, SPEEDS[1]!], ["Stage 2", 0.24, -0.3, SPEEDS[2]!], ["Drum", 0.0, 0.42, 1]];
      const [s, c] = [Math.sin(DRUM.tilt), Math.cos(DRUM.tilt)];
      for (const [name, along, up, k] of stages) {
        // Four would cover the gears on a phone.
        if (n && name.startsWith("Stage")) continue;
        list.push({ at: V(0.12, DRUM.head[0] - along * s + up * c, DRUM.head[1] + along * c + up * s), html: `<b>${name}</b><i>${(rpm * k).toFixed(rpm * k < 100 ? 1 : 0)} rpm</i>`, cls: "go" });
      }
    }
    if (view === "road") {
      const still = standing(state.yards, state.third);
      const g = truck.now;
      const now = g ? [g.loads[0]! + g.loads[1]!, g.loads[2]! + g.loads[3]!, g.loads.slice(4).reduce((a, b) => a + b, 0)] : still;
      const [za, zb] = MIXER.driveZ;
      const axle = (name: string, z: number, i: number, limit: number) => list.push({ at: V(-1.25, 1.25, z), html: `<b>${name}</b><i>${pounds(now[i]!)}</i>`, cls: usual[i]! / 4.4482216 > limit * 1.005 ? "no" : "go" });
      axle("Steer", MIXER.steerZ, 0, 20_000);
      if (state.third) axle("Third", MIXER.pusherZ, 1, 20_000);
      axle("Tandem", (za + zb) / 2, 2, 34_000);
    }
    r.pins(list);
  };

  /* ---------- From one place to another ---------- */
  let shown: View | undefined;
  const place = (view: View, jump: boolean) => {
    const out = view === "road";
    if (out !== away || !shown) {
      away = out;
      site.group.visible = !out;
      if (track) track.group.visible = out;
      back.groundColor.set(out ? VERGE : GRAVEL);
      pace = speed();
      truck.onto({ roughness: out ? ROUGH[state.surface] : 0, seed: 5 }, orders());
      jump = true;
    }
    shadow.autoUpdate = out || !light;
    box.forEach((v, i) => (boxed[i] = v));
    r.go(look(view), jump);
    const [o0, l0, g0] = [open, lit, glow];
    const [o1, l1, g1] = [view === "drum" ? 1 : 0, view === "drum" ? 1 : 0, view === "gears" ? 1 : 0];
    r.move("open", shown ? 1500 : 1, (t) => ([open, lit, glow] = [mix(o0, o1, clamp(t * 1.3 - 0.15)), mix(l0, l1, t), mix(g0, g1, t)]));
    shown = view;
    shade();
    pins();
  };
  /** Over to the road or back, behind a short black. Until the road is built the yard stays in sight. */
  let going = 0;
  const cross = async (view: View) => {
    const mine = ++going;
    if (view === "road") await lay();
    // Somebody may have chosen the place they came from again by now.
    if (mine !== going || state.view !== view) return;
    if (!r.still) {
      stage.classList.add("cut");
      await new Promise((go) => setTimeout(go, 240));
    }
    if (mine !== going) return;
    if (state.view !== view) return void stage.classList.remove("cut");
    place(view, true);
    dress();
    pose();
    r.poke();
    stage.classList.remove("cut");
  };
  const dress = () => track?.surface(state.surface);

  /** With no motion asked for: the machine runs unseen for some seconds, then one moment of it is shown. */
  let posing: ReturnType<typeof setInterval> | undefined;
  const settle = () => {
    clearInterval(posing);
    drum.run(true);
    truck.run(true);
    const from = performance.now();
    posing = setInterval(() => {
      advance(1 / 30);
      if (performance.now() - from < 6000) return;
      clearInterval(posing);
      drum.run(false);
      truck.run(false);
      pose();
      if (open > 0) mixer.load!.drift(0);
      pins();
      r.poke();
    }, 33);
  };

  drum.want(state.yards * YARD3, state.slump * INCH * 1000, state.rpm);
  turn = drum.turn;
  await breathe();
  // The saw goes through a few times unseen, so that it runs smoothly when a reader first asks for it.
  for (open of [0.2, 0.4, 0.6, 0.8, 1, 1]) {
    pose();
    mixer.load!.drift(1 / 60);
    await breathe();
  }
  open = 0;
  place("work", true);
  pose();
  await r.start();
  if (!r.still) setTimeout(() => void lay(), 4000);

  return {
    update(next: State) {
      const was = { ...state };
      Object.assign(state, next);
      const out = state.view === "road";
      drum.want(state.yards * YARD3, state.slump * INCH * 1000, out ? AGITATING : state.rpm);
      if (state.yards !== was.yards || state.third !== was.third) standing(state.yards, state.third).forEach((v, i) => (usual[i] = truck.now ? usual[i]! : v));
      if (state.view !== shown) {
        if (out !== away) void cross(state.view);
        else {
          going++;
          stage.classList.remove("cut");
          place(state.view, false);
        }
      } else if (out && state.surface !== was.surface) {
        dress();
        truck.onto({ roughness: ROUGH[state.surface], seed: 5 }, orders());
      }
      if (out && away && state.thrown !== was.thrown && track) {
        const ahead = clamp(speed() * 0.9, 7, 20);
        track.bump(truck.bump({ ahead, length: HUMP, height: state.bump * INCH }), HUMP, state.bump * INCH);
        peak = 0;
      }
      if (r.still) settle();
      pose();
      pins();
      r.poke();
    },
  };
}
