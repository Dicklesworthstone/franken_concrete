/**
 * A mixer built for a booster axle, stopped by weight inspectors in a lay-by of a country road, a portable scale under
 * every wheel. Pressing or lifting its two lifting axles moves the load from axle to axle, and the truck settles on its
 * springs as it does. Metres; the truck stands at the origin and faces +z, its right side to the camera.
 *
 * What the axles carry at rest is the balance in scenarios/axles.ts. On the way from one load to the next the body rides
 * its front leaves and the tandem's saddles, with the rates and dampers that physics/src/truck.rs has from the literature.
 * This is worked out here in steps of 1/240 s, and not by FrankenSim.
 */
import * as THREE from "three";
import type { Scene } from "../../figures/bridge";
import { TOUCH, weigh, type Name } from "../../scenarios/axles";
import { fair } from "../../models/fair-sky";
import { BOOSTER, MASS, MIXER } from "../../models/mixer-size";
import { mixerParts } from "../../models/mixer";
import { makeCone } from "../../models/pallet";
import { FULL as FINE, NEAR } from "../../models/pump-parts";
import type { Weather } from "../../models/light";
import { road, tracks } from "../../models/scenery";
import { slowly } from "../../models/slowly";
import { makeStanding } from "../../models/standing";
import { makeScales, SCALE } from "../../models/wheel-scale";
import { box, cyl, mats, paint } from "../../models/kit";
import { carsInSteps } from "../../models/cars";
import { makeDrive } from "./mixer-road";
import { breathe, clamp, mix, room, smooth, V, type Lab, type Look, type Pin, type Stage } from "./stage";

/** The sun stands high on the side the camera looks from, and lights the wheels. */
const MORNING: Weather = { elevation: 34, azimuth: 262, turbidity: 3, rayleigh: 1.25, mie: 0.004, mieG: 0.8, sun: 4.3, sunColor: "#ffeed2", sky: 0.7, exposure: 0.55, dome: 0.95 };
/** The middle of the road lies this far to the truck's left, 1.8 m of it already in `makeDrive`. */
const ASIDE = 6.9;
const KG = 1 / 2.20462262;
const NEWTON = 4.4482216;

/* ---------- The springs ---------- */
/** Front leaves and the tandem's saddles, both sides together: N/m and N s/m. */
const FRONT = { rate: 2 * 252_604, loss: 2 * 12_000 };
const REAR = { rate: 2 * 4.0e6, loss: 2 * 8.0e4 };
/** Where the body leans about, along the truck, and half the length it is as hard to tip as (ours). */
const [MID, GYRATION] = [-0.6, 2.7];
const TANDEM = (MIXER.driveZ[0] + MIXER.driveZ[1]) / 2;
const [AHEAD, BEHIND] = [MIXER.steerZ - MID, TANDEM - MID];
/** The loads at which the model's springs stand as they are drawn. */
const DRAWN = { steer: 17_000, tandem: 22_000 };

/** The body on its springs, driven from one balance to the next. */
function springs() {
  let [y, nose, up, tip] = [0, 0, 0, 0];
  let left = 0;
  const STEP = 1 / 240;
  const rest = (steer: number, tandem: number) => {
    const [f, b] = [((DRAWN.steer - steer) * NEWTON) / FRONT.rate, ((DRAWN.tandem - tandem) * NEWTON) / REAR.rate];
    const n = (b - f) / (AHEAD - BEHIND);
    return [f + AHEAD * n, n] as const;
  };
  return {
    get heave() { return y; },
    get pitch() { return nose; },
    settle(steer: number, tandem: number) {
      [y, nose] = rest(steer, tandem);
      [up, tip] = [0, 0];
    },
    /** Moves on towards the balance of these loads, and gives what the springs press on the two axles meanwhile, lb. */
    step(seconds: number, steer: number, tandem: number, kg: number): [steer: number, tandem: number] {
      const [y0, n0] = rest(steer, tandem);
      const turning = kg * GYRATION ** 2;
      let [f, b] = [0, 0];
      for (left = Math.min(left + seconds, 0.1); left >= STEP; left -= STEP) {
        f = -FRONT.rate * (y - y0 - AHEAD * (nose - n0)) - FRONT.loss * (up - AHEAD * tip);
        b = -REAR.rate * (y - y0 - BEHIND * (nose - n0)) - REAR.loss * (up - BEHIND * tip);
        up += ((f + b) / kg) * STEP;
        tip += ((-AHEAD * f - BEHIND * b) / turning) * STEP;
        y += up * STEP;
        nose += tip * STEP;
      }
      return [steer + f / NEWTON, tandem + b / NEWTON];
    },
    get still() { return Math.abs(up) + Math.abs(tip) < 2e-4; },
  };
}

/* ---------- The place ---------- */
const BAY = { from: -44, to: 26, x0: -4.4, x1: ASIDE + 1.8 - 4.5 } as const;
/** The place along the road, m. */
const WENT = 140;
/** How far the crushed stone reaches past the slab on its open side, m. */
const VERGE = 1.15;
/** What trucks have made of the grass there: crushed stone along the edge, trodden earth behind it, and ruts where one side ran off the slab. */
function verge(dots: number) {
  // In the country's own measure, which has gone on by WENT.
  const [x, from, to] = [BAY.x0 - ASIDE, BAY.from + WENT, BAY.to + WENT];
  return tracks([x, (from + to) / 2], to - from + 14, dots, (c) => {
    // Laid on in passes that grow outward, so that the noise has something to fray.
    const soft = (color: string, draw: (grow: number) => void, by: readonly number[]) => {
      c.fillStyle = `rgb(${color} / 0.27)`;
      for (const g of by) draw(g);
    };
    const bay = (a: number, b: number, out: number) => (g: number) => {
      c.beginPath();
      c.ellipse(x, (a + b) / 2, out + g, (b - a) / 2 + 3 * g, 0, 0, Math.PI * 2);
      c.fill();
    };
    const by = [0.45, 0.2, 0, -0.2];
    soft("0 255 0", (g) => c.fillRect(x - VERGE - g, from - 1.4 - g, VERGE + g + 0.5, to - from + 2.8 + 2 * g), by);
    // Where they pull in and out again they cut the corner.
    soft("0 255 0", bay(from - 5, from + 17, 1.9), by);
    soft("0 255 0", bay(to - 15, to + 5, 1.7), by);
    soft("255 0 0", bay(WENT - 13, WENT - 5, 1.75), by);
    soft("255 0 0", bay(WENT - 1.5, WENT + 6.5, 1.55), by);
    c.strokeStyle = "rgb(0 0 255 / 0.4)";
    for (const [out, wide, a, b] of [[0.42, 0.34, from + 1, WENT + 9], [0.6, 0.3, WENT - 11, to - 2], [1.05, 0.3, from - 2, from + 13]] as const) {
      c.lineWidth = wide;
      c.beginPath();
      c.moveTo(x + 0.2, a - 5);
      c.bezierCurveTo(x - out, a, x - out, a + 2, x - out, a + 5);
      c.lineTo(x - out, b - 5);
      c.bezierCurveTo(x - out, b - 2, x - out, b, x + 0.2, b + 5);
      c.stroke();
    }
  });
}
/** A lay-by of level concrete with its culvert over the ditch, cones, and the inspectors' pickup. */
function* layby(light: boolean): Generator<void, THREE.Group> {
  const g = new THREE.Group();
  const { from, to, x0, x1 } = BAY;
  const mid = (x0 + x1) / 2;
  // The road's own crown taken out again: a scale has to lie level.
  g.add(road([[mid, from], [mid, to]], { lanes: 1, width: x1 - x0, concrete: true, marks: false, lift: 0, fall: 0 }));
  yield;
  const wall = paint("#a8a49a", { rough: 0.95, coat: 0 });
  box(g, wall, x1 - x0, 0.7, to - from, mid, -0.36, (from + to) / 2, { r: 0 });
  for (const z of [from, to]) cyl(g, mats.black(), 0.2, 0.02, ASIDE + 1.8 - 6.5, -0.36, z, { axis: "z", seg: 20 });
  for (const m of g.children) m.receiveShadow = true;
  yield;
  for (const [x, z] of [[3.6, 9.5], [3.6, 3.2], [3.6, -3.4], [3.6, -10], [2.2, 13.5]] as const) {
    const cone = makeCone({ detail: "light" });
    cone.group.position.set(x, 0, z);
    g.add(cone.group);
  }
  yield;
  g.add((yield* carsInSteps([{ kind: "pickup", x: 0.6, z: -36, yaw: 0.05, color: "#e9e9e4" }], light ? "street" : "near")).group);
  return g;
}

/** The line on the ground beside the axles that a check is about, with a tick at each end. */
function bracket() {
  const group = new THREE.Group();
  const paintOf = new THREE.MeshStandardMaterial({ color: "#0b0c0e", roughness: 0.9, emissive: "#ffffff", emissiveIntensity: 1 });
  const bars = [0, 1, 2].map((i) => {
    const m = new THREE.Mesh(new THREE.BoxGeometry(i ? 0.42 : 0.07, 0.012, i ? 0.07 : 1), paintOf);
    group.add(m);
    return m;
  });
  group.position.set(-1.98, 0.007, 0);
  return {
    group,
    set(front: number, back: number, color: THREE.Color) {
      bars[0]!.position.z = (front + back) / 2;
      bars[0]!.scale.z = Math.max(0.07, front - back);
      bars[1]!.position.set(0.16, 0, front);
      bars[2]!.position.set(0.16, 0, back);
      paintOf.emissive.copy(color);
    },
  };
}
const [GO, NO] = [new THREE.Color("#35c26b"), new THREE.Color("#ff4b33")];
const TITLES: Record<Name, string> = { steer: "Steer", pusher: "Pusher", drive: "Drive", drive2: "Drive", booster: "Booster" };
const lb = (v: number) => `${(Math.round(v / 50) * 50).toLocaleString("en-US")} lb`;

export default async function (stage: Stage): Promise<Lab> {
  const r = room(stage, { fov: 26, sway: 1.4, rise: [2, 65], weather: MORNING, depth: 2600, zoom: [0.3, 1.5], offset: (narrow) => (narrow ? [0, 0] : [0, 0.03]) });
  const air = r.air!;
  const light = r.detail === "light";
  const { shadow } = air.sun;
  shadow.autoUpdate = false;

  /* ---------- What there is ---------- */
  const mixer = await slowly(mixerParts({ detail: light ? "middle" : "full", unit: "52", booster: true }));
  // The wheels stand on the scales, and the ladder and the frame with them.
  mixer.group.position.y = SCALE.high;
  r.scene.add(mixer.group);
  await breathe();
  const scales = makeScales(r.scene, light ? NEAR : FINE, 10);
  const wheels: [z: number, x: number][] = [[MIXER.steerZ, MIXER.steerX], [MIXER.pusherZ, 1], [MIXER.driveZ[0], MIXER.driveX], [MIXER.driveZ[1], MIXER.driveX], [BOOSTER.axleZ, BOOSTER.axleX]];
  wheels.forEach(([z, x], i) => ([1, -1] as const).forEach((s, k) => scales.lay(2 * i + k, s * x, z, s)));
  await breathe();
  r.scene.add(await slowly(layby(light)));
  await breathe();
  const country = await makeDrive(light, air.sunward, { at: [BAY.x0 - ASIDE, BAY.from + WENT, BAY.x1 - ASIDE, BAY.to + WENT], bare: verge(light ? 512 : 1024), verge: VERGE });
  country.group.position.x = ASIDE;
  country.at(WENT);
  r.scene.add(country.group);
  await breathe();
  const reader = makeStanding({ who: 1, pose: { look: [0.5, 0.1], bend: 0.16 }, vest: "#d8e24a", helmet: "#f2f2ee", detail: r.detail }).group;
  // On a phone the camera looks past the booster's wheel from behind, so there the inspector reads the far one.
  const far = r.narrow();
  reader.position.set(far ? 3.2 : -2.55, 0, BOOSTER.axleZ + (far ? 1.3 : -1.5));
  reader.rotation.y = far ? -2.25 : 0.75;
  const other = makeStanding({ who: 3, pose: { look: [0.35, -0.2], bend: 0.05 }, vest: "#d8e24a", helmet: "#28415c", detail: r.detail }).group;
  other.position.set(-3.05, 0, MIXER.steerZ - 1.55);
  other.rotation.y = 0.75;
  r.scene.add(reader, other);
  const line = bracket();
  r.scene.add(line.group);
  r.scene.add(new THREE.HemisphereLight("#000000", "#9c968a", 1.5));
  const sky = fair(r.scene, air, 1500, { seed: 4 });

  /* ---------- What moves it ---------- */
  let scene: Scene | undefined;
  const body = springs();
  /** Turn of the drum, how far the arms are down, how hard each lifting axle presses, and what is set of each just now. */
  const now = { drum: 0, arms: 1, press: 1, pusher: 1, yards: 9, set: { pusher: 17_000, booster: 12_500 } };
  let loads: { name: Name; z: number; pounds: number }[] = [];
  const toward = (v: number, goal: number, most: number) => v + clamp(goal - v, -most, most);
  const live = () => ({ yards: now.yards, pusher: now.set.pusher * now.pusher, booster: now.set.booster * now.press });
  const read = (name: Name) => loads.find((a) => a.name === name)?.pounds ?? 0;
  const point = () =>
    (["steer", "pusher", "drive", "drive2", "booster"] as const).forEach((name, i) => {
      for (const k of [0, 1]) scales.read(2 * i + k, (read(name) / 2) * KG);
    });
  const show = () => {
    mixer.set({ drum: now.drum, heave: body.heave, pitch: body.pitch, pusher: 1 - smooth(clamp(now.pusher * 4)), booster: smooth(now.arms) });
  };
  /** Moves the axles and the body on by some seconds, and says whether anything but the drum has moved. */
  const advance = (seconds: number): boolean => {
    if (!scene) return false;
    const state = () => [now.arms, now.press, now.pusher, now.yards, now.set.pusher, now.set.booster];
    const was = state();
    const [down, held] = [scene.booster >= TOUCH, scene.pusher >= TOUCH];
    // The arms swing down before the cylinders press, and are let go before they swing up.
    if (down) now.arms = toward(now.arms, 1, seconds / 5);
    else if (now.press === 0) now.arms = toward(now.arms, 0, seconds / 5);
    now.press = toward(now.press, down && now.arms === 1 ? 1 : 0, seconds / 1.3);
    now.pusher = toward(now.pusher, held ? 1 : 0, seconds / 1.6);
    now.yards = toward(now.yards, scene.yards, seconds * 8);
    if (down) now.set.booster = toward(now.set.booster, scene.booster, seconds * 14_000);
    if (held) now.set.pusher = toward(now.set.pusher, scene.pusher, seconds * 14_000);
    const at = weigh(live());
    const of = (name: Name) => at.find((a) => a.name === name)!.pounds;
    const kg = MASS.empty + now.yards * 1797 - 3000;
    const [steer, tandem] = body.step(seconds, of("steer"), of("drive") + of("drive2"), kg);
    loads = at.map((a) => ({ ...a, pounds: a.name === "steer" ? steer : a.name.startsWith("drive") ? tandem / 2 : a.pounds }));
    return state().some((v, i) => v !== was[i]) || !body.still;
  };
  /** Everything where it comes to rest. */
  const arrive = () => {
    const s = scene!;
    [now.arms, now.press, now.pusher, now.yards] = [s.booster >= TOUCH ? 1 : 0, s.booster >= TOUCH ? 1 : 0, s.pusher >= TOUCH ? 1 : 0, s.yards];
    if (s.booster >= TOUCH) now.set.booster = s.booster;
    if (s.pusher >= TOUCH) now.set.pusher = s.pusher;
    loads = weigh(live());
    body.settle(read("steer"), read("drive") + read("drive2"));
  };

  /* ---------- Labels, and the line on the ground ---------- */
  const span = { front: 0, back: 0 };
  const tone = new THREE.Color();
  const pins = () => {
    if (!scene) return;
    const { tight, ok, axles, look } = scene;
    const n = r.narrow();
    const list: Pin[] = [];
    const failing = new Set(ok ? [] : axles.slice(tight.from, tight.to + 1).map((a) => a.name));
    for (const a of loads) {
      if (n && a.name === "drive2") continue;
      const both = n && a.name === "drive";
      list.push({ at: V(-1.32, 1.24, both ? TANDEM : a.z), html: `<b>${both ? "Tandem" : TITLES[a.name]}</b><i>${lb(both ? 2 * a.pounds : a.pounds)}</i>`, cls: failing.has(a.name) ? "no" : "go" });
    }
    if (tight.to > tight.from) list.push({ at: V(-3.3, 0.02, (span.front + span.back) / 2), html: `<b>${tight.feet.toFixed(1)} ft</b><i>${tight.limit.toLocaleString("en-US")} lb allowed</i>`, cls: ok ? "span" : "span no" });
    if (look === "booster" && scene.psi) list.push({ at: V(-BOOSTER.armX, 1.16, -5.65), html: `<b>Cylinders</b><i>${scene.psi.toLocaleString("en-US")} psi</i>`, cls: "go" });
    r.pins(list);
  };
  const mark = (jump: boolean) => {
    const { tight, axles, ok } = scene!;
    const [f0, b0, c0] = [span.front, span.back, tone.clone()];
    // A single axle gets a short line of its own.
    const [f1, b1] = [axles[tight.from]!.z + (tight.from === tight.to ? 0.35 : 0), axles[tight.to]!.z - (tight.from === tight.to ? 0.35 : 0)];
    r.move("mark", jump ? 1 : 600, (t) => {
      [span.front, span.back] = [mix(f0, f1, t), mix(b0, b1, t)];
      line.set(span.front, span.back, tone.lerpColors(c0, ok ? GO : NO, t));
      pins();
    });
  };

  let [since, shaded] = [0, 0];
  r.always((s) => {
    sky.drift(s);
    if (!scene) return;
    // Slow turning keeps the concrete from setting on the way: 2 to 6 rpm (ASTM C94).
    now.drum += (3 * Math.PI * s) / 30;
    country.blow(s);
    const moved = advance(s);
    if (moved) point();
    show();
    if (moved || (shaded += s) > 1) [shadow.needsUpdate, shaded] = [true, 0];
    if (moved && (since += s) > 0.15) {
      since = 0;
      pins();
    }
    if (!moved && since) {
      since = 0;
      pins();
    }
  });

  /* ---------- Where to look from ---------- */
  const look = (view: Scene["look"]): Look => {
    const n = r.narrow();
    if (view === "booster") return n ? { at: V(-0.3, 1.5, -7), distance: 14.5, turn: -122, rise: 11 } : { at: V(-0.3, 1.25, -7.1), distance: 12.8, turn: -112, rise: 11 };
    // Upright on a phone the truck is seen from behind its booster, so that its length runs up the picture.
    return n ? { at: V(-0.7, 2.3, -3.2), distance: 36.5, turn: -139, rise: 8 } : { at: V(0, 1.75, -2.35), distance: 32.5, turn: -72, rise: 9 };
  };
  air.shadowAt(-0.5, 0, -3, 12, 5, 0.1);

  return {
    update(next: Scene) {
      const was = scene;
      scene = next;
      if (!was || r.still) arrive();
      if (was?.look !== next.look) r.go(look(next.look), !was, 1700);
      point();
      show();
      const key = (s: Scene) => [s.tight.from, s.tight.to, s.ok, s.axles.length].join();
      if (!was || key(was) !== key(next)) mark(!was || r.still);
      shadow.needsUpdate = true;
      pins();
      r.poke();
      if (!was) void r.start();
    },
  };
}
