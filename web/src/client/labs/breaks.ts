/**
 * The test lab, on a bright morning with the door up: cylinders broken in a press one after another, a slump test on the
 * floor, and the tank and shelves the cylinders come from. The press follows the stress, which rises at ASTM C39's rate
 * until the cylinder's own strength; the engine judges the tests. The cone plays a recorded run when the site has one.
 * Metres; north is -z.
 */
import * as THREE from "three";
import { num } from "../../figures/lib";
import { FASTER, floor, RATE, WITHIN, type Now, type State, type Test, type View } from "../../machines/breaks";
import { concrete, plain, SLUMP, slumpInSteps } from "../../models/cubic";
import { fair } from "../../models/fair-sky";
import { block, moved } from "../../models/hidden";
import { bakingFree, box, clamp01, gravelNormal, mats, Noise3, rng, v3 } from "../../models/kit";
import { CLEAR, type Weather } from "../../models/light";
import { mixerParts } from "../../models/mixer";
import { makeBarrow } from "../../models/pallet";
import { curingInSteps, ink, letters, PRESS, pressInSteps, type Pattern, type PressPose } from "../../models/press";
import { APART, belt, DISTANT, landInSteps } from "../../models/scenery";
import { slowly } from "../../models/slowly";
import { makeStanding } from "../../models/standing";
import { makeForest, prepareTrees, type Species } from "../../models/trees";
import { ask } from "../engine";
import { RECORDED, slumps, type SlumpRun } from "../physics";
import { BAY, bayInSteps, PLACES } from "./breaks-bay";
import { breathe, clamp, mix, type Lab, type Look, type Pin, room, smooth, V, type Stage } from "./stage";

declare const SLUMPS: string;

/** The sun comes in at the door, from the east and a little south. */
const MORNING: Weather = { ...CLEAR, elevation: 29, azimuth: 98, sun: 5.2, exposure: 0.62 };
const PSI = 6894.757;
const LBF = 4.4482216;
const INCH = 0.0254;
/** On the end of a 4 in cylinder. */
const pounds = (psi: number) => (psi * PSI * Math.PI * (4 * INCH) ** 2) / 4 / LBF;
/** What the press takes for a full load, psi. */
const FULL = 9000;
/** Tests shown, and those before them that the first averages need. */
const [SHOWN, EARLIER] = [10, 2];
/** ASTM C143 has the mould 12 in up in 3 to 7 s. The concrete starts to move a moment after it does. */
const [LIFT, LAG] = [SLUMP.h / 3.2, 0.25];
const LIFTED = 0.42;

/* ---------- The tests ---------- */
/** Two numbers from a normal distribution. */
const normal = (r: () => number) => {
  const [a, b] = [Math.sqrt(-2 * Math.log(1 - r())), 2 * Math.PI * r()];
  return [a * Math.cos(b), a * Math.sin(b)] as const;
};
/** Pads without glue leave side breaks at an end, types 5 and 6, more often than cones. */
const TYPES: Pattern[] = [5, 1, 6, 3, 5, 2, 1, 5, 4, 6];
interface Set3 {
  psi: [number, number, number];
  types: [Pattern, Pattern, Pattern];
}
/** The three cylinders of test `n`: always the same draw, laid out around the reader's average and scatter. */
function drawn(n: number, s: State): Set3 {
  const r = rng(7100 + n * 13);
  const [test, one] = normal(r);
  const [two, three] = normal(r);
  const mean = Math.max(800, s.mean + s.scatter * test);
  // Strength is reported to the nearest 10 psi.
  return {
    psi: [one, two, three].map((z) => Math.round((mean * (1 + WITHIN * z)) / 10) * 10) as Set3["psi"],
    types: [0, 1, 2].map(() => TYPES[Math.floor(r() * TYPES.length)]!) as Set3["types"],
  };
}
const average = (list: readonly number[]) => list.reduce((a, b) => a + b, 0) / list.length;

/** What happens to one cylinder, and for how many seconds. Loading lasts until it breaks. */
const STEPS = ["close", "meet", "load", "break", "look", "part", "open", "take", "bring"] as const;
type Step = (typeof STEPS)[number];
const LASTS: Record<Step, number> = { close: 0.8, meet: 0.9, load: Infinity, break: 0.6, look: 1.6, part: 0.9, open: 0.8, take: 0.45, bring: 0.45 };
/** After the third cylinder the broken one stays in sight for longer. */
const REST = 5;

export default async function (stage: Stage, _choose: unknown, tell: (now: Now) => void): Promise<Lab> {
  const r = room(stage, { fov: 30, sway: 1.5, rise: [1, 55], weather: MORNING, zoom: [0.4, 1.4], turn: [-55, 45], depth: 700, offset: (narrow) => (narrow ? [0, -0.02] : [0, 0.01]) });
  const air = r.air!;
  const light = r.detail === "light";
  const state: State = { view: "press", slump: 4, fc: 4000, mean: 4700, scatter: 500, again: false };

  // The helpers grow these while the hall is built.
  const kinds: Species[] = ["whiteoak", "redmaple", "poplar"];
  const far = { ...DISTANT, ...APART, variants: 1 };
  void prepareTrees(kinds, far);

  /* ---------- What there is ---------- */
  const bay = await slowly(bayInSteps(light));
  r.scene.add(bay.group);
  // Indoors the light from all around is the room's, and not the sky's.
  const shine = () => {
    const pmrem = new THREE.PMREMGenerator(r.renderer);
    r.scene.environment = pmrem.fromScene(bay.glow, 0.02, 0.05, 30, { position: v3(0.4, 1.4, -0.4) }).texture;
    pmrem.dispose();
  };
  shine();
  r.regained(shine);
  r.scene.environmentIntensity = 0.92;
  await breathe();

  const [px, pz] = PLACES.press;
  const press = await slowly(pressInSteps({ detail: r.detail, strength: FULL * PSI, label: ["GRID B4", "28D"] }));
  press.group.position.set(px, 0, pz);
  r.scene.add(press.group);
  await breathe();
  const curing = await slowly(curingInSteps({ detail: r.detail }));
  curing.group.position.set(PLACES.curing[0], 0, PLACES.curing[1]);
  r.scene.add(curing.group);
  await breathe();
  const [sx, sz] = PLACES.slump;
  const cone = await slowly(slumpInSteps({ detail: r.detail }));
  cone.group.position.set(sx, 0, sz);
  r.scene.add(cone.group);
  const rule = await slowly(ruleInSteps(light));
  cone.group.add(rule);
  const things = [...moved(press.blocks, px, 0, pz), ...moved(curing.blocks, PLACES.curing[0], 0, PLACES.curing[1])];
  const barrow = makeBarrow({ detail: r.detail }).group;
  barrow.position.set(sx + 1.62, 0, sz - 1.2);
  barrow.rotation.y = 2.75;
  barrow.add(freshLoad(light));
  r.scene.add(barrow);
  await breathe();
  for (const [x, z, yaw, vest, who] of [[1.66, -2.2, -1.3, "#e2e64a", 1], [6.3, -3.5, 2.6, "#ff7a2a", 2]] as const) {
    const p = makeStanding({ who, pose: "ease", vest, detail: r.detail }).group;
    p.position.set(x, 0, z);
    p.rotation.y = yaw;
    r.scene.add(p);
    // Shoes, legs and trunk.
    const [c, s] = [Math.cos(yaw), Math.sin(yaw)];
    for (const foot of [-0.13, 0.13]) things.push(block(x + foot * c + 0.05 * s, 0.05, z - foot * s + 0.05 * c, 0.1, 0.1, 0.29, yaw), block(x + foot * c, 0.5, z - foot * s, 0.14, 0.8, 0.16, yaw));
    things.push(block(x, 1.2, z, 0.44, 0.6, 0.26, yaw));
    await breathe();
  }
  // The barrow: its tray, its wheel and its feet.
  {
    const [c, s] = [Math.cos(barrow.rotation.y), Math.sin(barrow.rotation.y)];
    const part = (along: number, y: number, w: number, h: number, d: number) => things.push(block(barrow.position.x + along * c, y, barrow.position.z - along * s, w, h, d, barrow.rotation.y));
    part(0.12, 0.5, 0.8, 0.22, 0.58);
    part(0.57, 0.2, 0.36, 0.36, 0.09);
    part(-0.2, 0.15, 0.2, 0.3, 0.4);
  }
  await slowly(bay.shade(things));
  // The yard outside the door, and the truck the sample came from. Its stones are worked out first, by themselves.
  gravelNormal();
  await breathe();
  const yard = await slowly(landInSteps({ kind: "grass", radius: 600, worn: { kind: "gravel", at: (x, z) => clamp((46 - Math.hypot(x - 10, z)) / 8) } }));
  yard.position.y = -0.02;
  r.scene.add(yard);
  await breathe();
  const truck = await slowly(mixerParts({ detail: light ? "near" : "middle", unit: "27" }));
  truck.group.position.set(13.4, 0, -7.6);
  truck.group.rotation.y = -2.3;
  r.scene.add(truck.group);
  await breathe();
  await prepareTrees(kinds, far);
  // Young trees close the edge of the wood. Under the door one sees below the crowns of the old ones, between their trunks.
  const outside = { mix: kinds, where: (x: number, z: number) => x > 20 && z < 60 };
  const young = belt({ ...outside, near: 76, far: 92, count: light ? 34 : 90, seed: 31 }).map((tree) => ({ ...tree, height: tree.height! * 0.3 }));
  r.scene.add(makeForest([...young, ...belt({ ...outside, near: 85, far: 230, count: light ? 70 : 170, seed: 8 })], far).group);
  const sky = fair(r.scene, air, 900, { seed: 3 });

  /** One lamp over the press, whose shadows give the machine its depth. The strips' light is in the room's. */
  const key = new THREE.SpotLight("#fff3e2", 40, 9, 0.62, 0.9, 1.7);
  key.position.set(px + 1.1, BAY.high - 0.35, pz + 1.9);
  key.target.position.set(px + 0.15, 0.95, pz);
  key.castShadow = true;
  key.shadow.mapSize.setScalar(light ? 1024 : 2048);
  key.shadow.bias = -0.0004;
  key.shadow.normalBias = 0.006;
  key.shadow.radius = 3;
  key.shadow.camera.near = 0.8;
  key.shadow.autoUpdate = air.sun.shadow.autoUpdate = false;
  r.scene.add(key, key.target);
  // The strips over the shelves and the bench, on the wall under them.
  for (const x of [-2.6, 2.7]) {
    const strip = new THREE.SpotLight("#fff3e2", 20, 8, 0.85, 1, 1.7);
    strip.position.set(x, BAY.high - 0.4, -0.9);
    strip.target.position.set(x, 0.7, -2.6);
    r.scene.add(strip, strip.target);
  }

  /* ---------- Breaking ---------- */
  /** The test in the press (the first is an ordinary one, after ten that scatter as the sliders say), which of its cylinders, what is happening to that one, and for how long it has. */
  let [test, cylinder] = [363, 0];
  let step: Step = "load";
  let since = 0;
  let set = drawn(test, state);
  let stress = 0;
  /** Broken in this test so far, and what the engine says of each test by its number. */
  let breaks: number[] = [];
  /** The reader has asked for the next test: this one is wound up without waiting. */
  let quick = false;
  const said = new Map<number, Test>();
  let target: number | undefined;
  const pose: PressPose = { ram: press.contact + 4, load: 0, crack: 0, type: 1, door: 0, tilt: 0.02, valve: 2, rate: 0, pump: 0, show: undefined, there: 1 };

  /** Breaks that are worked out. The next ones are made while a cylinder is loaded. */
  const ready = new Set<Pattern>();
  let making = Promise.resolve();
  const make = (type: Pattern) => {
    if (ready.has(type)) return;
    making = making.then(async () => {
      if (ready.has(type)) return;
      await r.prepare(await slowly(press.specimen.ready(type)));
      ready.add(type);
    });
  };
  const patternOf = (wanted: Pattern) => (ready.has(wanted) ? wanted : ([...ready][0] ?? wanted));
  await slowly(press.specimen.ready(set.types[0]));
  ready.add(set.types[0]);

  /** The last tests that are done, newest last. */
  const done = () => Array.from({ length: SHOWN }, (_, i) => test - SHOWN + i + (breaks.length === 3 ? 1 : 0));
  let list: Test[] = [];
  const relist = () => {
    list = done().map((id) => ({ ...said.get(id), id, psi: average(drawn(id, state).psi) }));
    paint();
  };
  /** Asks the engine about every test up to the one in the press, so that its word is there when the last cylinder goes. */
  let asked = 0;
  const judge = async () => {
    const mine = ++asked;
    const ids = Array.from({ length: SHOWN + EARLIER + 1 }, (_, i) => test - SHOWN - EARLIER + i);
    const cylinders = ids.map((id) => drawn(id, state).psi.join(",")).join(";");
    const fc = String(state.fc);
    try {
      const [found, aim] = await Promise.all([
        ask(["quality", "evaluate", "--fc-psi", fc, "--tests", cylinders, "--specimen", "4x8", "--age-days", "28", "--protocol-age-days", "28"]),
        ask(["quality", "fcr", "--fc-psi", fc, "--sd-psi", String(state.scatter), "--tests", "30"]),
      ]);
      if (mine !== asked) return;
      said.clear();
      (found.data.tests as any[]).forEach((t, i) => said.set(ids[i]!, { id: ids[i]!, psi: num(t.test_mean), single: t.single_ok, average: t.avg_ok ?? undefined }));
      target = num(aim.data.required_strength);
      relist();
      report();
    } catch (error) {
      console.warn("The engine did not answer the lab", error);
    }
  };
  let wait: ReturnType<typeof setTimeout> | undefined;
  /** The reader is moving a slider: the dots follow at once, the engine as soon as it rests. */
  const rejudge = () => {
    set = drawn(test, state);
    breaks = breaks.map((_, i) => set.psi[i]!);
    said.clear();
    relist();
    clearTimeout(wait);
    wait = setTimeout(judge, 90);
  };

  const strength = () => set.psi[cylinder]!;
  const begin = (next: Step) => {
    [step, since] = [next, 0];
    if (next === "break") {
      pose.type = patternOf(set.types[cylinder]!);
      stress = strength();
      breaks.push(stress);
      if (breaks.length === 3) relist();
    }
    if (next === "bring") {
      pose.crack = stress = 0;
      if (++cylinder > 2) {
        [cylinder, breaks, quick] = [0, [], false];
        set = drawn(++test, state);
        void judge();
      }
    }
    if (next === "load") for (const t of [...set.types.slice(cylinder), ...drawn(test + 1, state).types]) make(t);
    pins();
  };
  const NEXT: Record<Step, Step> = { close: "meet", meet: "load", load: "break", break: "look", look: "part", part: "open", open: "take", take: "bring", bring: "close" };
  const advance = (s: number) => {
    since += s;
    const lasts = step === "open" && breaks.length === 3 && !quick ? REST : step === "look" && quick ? 0.7 : LASTS[step];
    const t = clamp01(since / (step === "open" ? LASTS.open : LASTS[step]));
    const k = smooth(t);
    if (step === "load" && since > 0) {
      stress += RATE * FASTER * s;
      if (stress >= strength()) return begin("break");
    }
    if (step === "close") pose.door = 1.7 * (1 - k);
    if (step === "meet") pose.ram = (press.contact + 4) * k;
    if (step === "break") pose.crack = t;
    if (step === "part") pose.ram = (press.contact + 4) * (1 - k);
    if (step === "open") pose.door = 1.7 * k;
    if (step === "take") pose.there = 1 - t;
    if (step === "bring") pose.there = t;
    // The load drops as the cylinder gives, and the readout holds the most it saw until the next one is in.
    const left = step === "load" ? 1 : step === "break" ? 1 - 0.93 * smooth(clamp01(t / 0.4)) : step === "look" ? 0.07 : step === "part" ? 0.07 * (1 - k) : 0;
    pose.load = (stress / FULL) * left;
    pose.show = step === "load" ? undefined : pounds(stress);
    pose.valve = step === "load" || step === "break" ? 2 : step === "meet" ? 3 : step === "part" ? 0 : 1;
    pose.rate = 0.9;
    if (since > 0) pose.pump += step === "open" || step === "take" || step === "bring" || step === "close" ? 0 : s * 25;
    if (since >= lasts) begin(NEXT[step]);
  };

  /* ---------- The cone ---------- */
  /** Runs recorded when the site was built. Without them the cone is shown at rest, as it is measured. */
  let runs: SlumpRun[] = [];
  let film: ((seconds: number) => void) | undefined;
  /** Seconds since the mould began to rise. */
  let raised = Infinity;
  const ASIDE = LIFTED / LIFT + 0.35;
  const OVER = 1.7;
  const lay = async () => {
    const run = runs.length ? runs.reduce((a, b) => (Math.abs(b.slump - state.slump * 25.4) < Math.abs(a.slump - state.slump * 25.4) ? b : a)) : undefined;
    const wanted = state.slump;
    const next = run && (await slowly(cone.film(run, (s) => (s + LAG) * LIFT)));
    if (wanted !== state.slump) return;
    cut(() => {
      film = next;
      raised = film ? -0.8 : Infinity;
      if (!film) cone.set({ slump: state.slump * 25.4, lift: LIFTED, aside: 1 });
      settle(0);
      pins();
      report();
    });
  };
  /** Through black, as a film goes from one shot to the next. */
  const cut = (f: () => void) => {
    if (r.still || state.view !== "slump") return f();
    stage.classList.add("cut");
    setTimeout(() => {
      f();
      r.poke();
      setTimeout(() => stage.classList.remove("cut"), 60);
    }, 220);
  };
  const settle = (s: number) => {
    const was = raised;
    raised += s;
    if (raised === was && s) return false;
    if (film) film(raised - LAG);
    const aside = clamp01((raised - ASIDE) / OVER);
    if (film) cone.place(clamp(raised * LIFT, 0, LIFTED), aside);
    // The rule comes down on the middle once the rod lies across.
    const down = smooth(clamp01((raised - ASIDE - OVER) / 0.7));
    rule.visible = down > 0;
    rule.position.y = cone.top + 0.5 * (1 - down);
    return raised < ASIDE + OVER + 1;
  };
  const slump = () => clamp(SLUMP.h + 0.006 - cone.top, 0, SLUMP.h) / INCH;

  /* ---------- What the panel hears ---------- */
  const report = () =>
    tell({
      cylinder, psi: stress, broken: pose.crack > 0, strength: strength(), breaks: [...breaks], tests: list, slump: slump(),
      ...(target ? { target } : {}), ...(film ? { recorded: RECORDED } : {}),
    });

  /** The board on the wall: the last ten tests against the two lines they are judged by. */
  const paint = () =>
    bay.screen((g) => {
      const [W, H] = [1024, 576];
      g.fillStyle = "#0d1218";
      g.fillRect(0, 0, W, H);
      const [lo, hi] = [state.fc * 0.6, state.fc * 1.6];
      const y = (v: number) => 500 - ((clamp(v, lo, hi) - lo) / (hi - lo)) * 380;
      g.font = "600 40px Helvetica, Arial, sans-serif";
      g.fillStyle = "#e8edf3";
      g.textAlign = "left";
      g.fillText("28-DAY TESTS, PSI", 48, 70);
      for (const [v, color, dash] of [[state.fc, "#e8edf3", []], [floor(state.fc), "#ff6b4f", [14, 12]]] as const) {
        g.strokeStyle = g.fillStyle = color;
        g.lineWidth = 4;
        g.setLineDash(dash as unknown as number[]);
        g.beginPath();
        g.moveTo(190, y(v));
        g.lineTo(W - 40, y(v));
        g.stroke();
        g.setLineDash([]);
        g.font = "600 34px Helvetica, Arial, sans-serif";
        g.fillText(v.toLocaleString("en-US"), 48, y(v) + 12);
      }
      list.forEach((t, i) => {
        g.fillStyle = t.single === false || t.average === false ? "#ff6b4f" : "#b9a2ff";
        g.beginPath();
        g.arc(240 + i * 80, y(t.psi), 17, 0, 2 * Math.PI);
        g.fill();
      });
    });

  /* ---------- Where to look from ---------- */
  const look = (view: View): Look => {
    const n = r.narrow();
    if (view === "slump") return { at: V(sx + 0.13, n ? 0.12 : 0.16, sz), distance: n ? 2.1 : 1.75, turn: -24, rise: n ? 24 : 15 };
    if (view === "curing") return { at: V(-2.5, n ? 0.85 : 0.72, -2.4), distance: n ? 8 : 4.6, turn: 14, rise: 17 };
    if (view === "room") return { at: V(n ? 1.15 : 0.95, n ? 1.3 : 1.2, -1.2), distance: n ? 11 : 8.8, turn: n ? -26 : -21, rise: 9 };
    return { at: V(px + (n ? 0.1 : 0.18), n ? 1.1 : 1.07, pz), distance: n ? 3.25 : 2.5, turn: 15, rise: 6 };
  };
  /** The square the sun's shadows are drawn for goes along with the camera. */
  const boxes: Record<View, readonly [x: number, y: number, z: number, half: number, high: number]> = { press: [0.6, 0.9, -1.2, 3.4, 3], slump: [sx, 0.2, sz, 1.6, 3], curing: [-1.6, 0.8, -1.6, 4, 3], room: [0.4, 1, -0.4, 6.4, 3] };
  const [boxed, square]: [number[], [number, number, number, number, number]] = [[...boxes.press], [...boxes.press]];
  let cast = false;
  let shown: View | undefined;
  const shade = () => {
    const k = r.gliding();
    for (let i = 0; i < 5; i++) square[i] = mix(boxed[i]!, boxes[shown ?? "press"][i]!, k);
    air.shadowAt(...square);
    air.sun.shadow.needsUpdate = true;
    cast = k === 1;
  };

  /* ---------- Labels ---------- */
  let [text, held] = ["", 0];
  const pins = () => {
    const out: Pin[] = [];
    if (state.view === "press") {
      const name = `Cylinder ${"ABC"[cylinder]}`;
      const now = Math.round(stress / 10) * 10;
      if (step === "load") out.push({ at: V(px - 0.02, 1.62, pz + 0.18), html: `<b>${now.toLocaleString("en-US")} psi</b><i>${name}</i>` });
      else if (breaks.length && step !== "bring" && step !== "close" && step !== "meet") {
        const v = breaks[breaks.length - 1]!;
        out.push({ at: V(px - 0.02, 1.62, pz + 0.18), html: `<b>${v.toLocaleString("en-US")} psi</b><i>${name}, type ${pose.type} break</i>`, cls: v >= state.fc ? "go" : "no" });
      }
    }
    if (state.view === "slump" && rule.visible) out.push({ at: V(sx + 0.02, SLUMP.h + 0.2, sz), html: `<b>${(Math.round(slump() * 4) / 4).toLocaleString("en-US")} in</b><i>slump</i>` });
    if (state.view === "curing") out.push({ at: V(PLACES.curing[0], 0.86, PLACES.curing[1]), html: "<b>73 °F</b><i>limewater</i>" }, { at: V(PLACES.curing[0] + 1.5, 1.72, PLACES.curing[1]), html: "<b>28 days</b><i>moist shelves</i>" });
    const next = out.map((p) => p.html).join();
    if (next === text) return;
    text = next;
    r.pins(out);
  };

  r.always((s) => {
    sky.drift(s);
    const near = shown === "press" || shown === "room";
    const falls = shown === "slump" && settle(s);
    if (near) advance(s);
    press.set(pose);
    // From across the room a phone does without the small shadows that move.
    if (near && (!light || shown === "press")) key.shadow.needsUpdate = true;
    if (!cast) shade();
    else if (falls) air.sun.shadow.needsUpdate = true;
    held += s;
    if (held > 0.2) {
      held = 0;
      pins();
      report();
    }
  });

  const show = (jump: boolean) => {
    for (let i = 0; i < 5; i++) boxed[i] = square[i]!;
    [shown, cast] = [state.view, false];
    r.go(look(state.view), jump, 1900);
  };
  /** The reader wants the next three: whatever is left of this test is done at once. */
  const hurry = () => {
    if (state.view === "slump") return void (film ? cut(() => (raised = -0.5)) : r.poke());
    quick = true;
    // A cylinder that is already broken only has to make room.
    if (pose.crack) breaks = [...set.psi];
    else [cylinder, breaks] = [2, set.psi.slice(0, 2)];
    if (!pose.crack) begin("break");
    cylinder = 2;
    relist();
    report();
  };

  key.shadow.needsUpdate = true;
  cone.set({ slump: state.slump * 25.4, lift: LIFTED, aside: 1 });
  settle(0);
  // It opens on a cylinder that is about to go, or, where nothing may move, on one that has.
  stress = strength() - RATE * FASTER * 2.6;
  if (r.still) {
    breaks = [...set.psi];
    [cylinder, stress, step] = [2, set.psi[2], "look"];
    pose.type = patternOf(set.types[2]);
    pose.crack = 1;
  }
  advance(0);
  press.set(pose);
  relist();
  show(true);
  shade();
  await r.start();
  begin(r.still ? "look" : "load");
  // The scene fades in over a picture of this moment, which holds until that is done.
  since = -1.2;
  void judge();
  if (SLUMPS)
    slumps(SLUMPS)
      .then((found) => {
        runs = found;
        void lay();
      })
      .catch(() => {});

  return {
    update(next: State) {
      const was = { ...state };
      Object.assign(state, next);
      if (state.view !== was.view) {
        show(false);
        pins();
      }
      if (state.fc !== was.fc || state.mean !== was.mean || state.scatter !== was.scatter) rejudge();
      if (state.slump !== was.slump) void lay();
      if (state.again !== was.again) hurry();
      r.poke();
    },
  };
}

/** What is left of the sample in the barrow's tray. */
function freshLoad(light: boolean): THREE.Mesh {
  const [na, nr] = light ? [28, 8] : [72, 22];
  const g = new THREE.RingGeometry(0, 1, na, nr).rotateX(-Math.PI / 2);
  const [p, n] = [g.getAttribute("position"), new Noise3(4)];
  for (let i = 0; i < p.count; i++) {
    const [x, z] = [p.getX(i), p.getZ(i)];
    const q = Math.hypot(x, z);
    // The tray leans far out to the front.
    const [X, Z] = [0.05 + x * 0.36, z * 0.235];
    p.setXYZ(i, X, 0.553 + 0.075 * (1 - q ** 2.2) + 0.02 * n.fbm(X * 9, 0, Z * 9, 3) + 0.006 * n.fbm(X * 60, 2, Z * 60, 2), Z);
  }
  g.computeVertexNormals();
  g.setAttribute("rest", p.clone());
  const m = new THREE.Mesh(plain(g), concrete("fresh"));
  m.castShadow = m.receiveShadow = true;
  return m;
}
/** A 12 in steel rule on its zero end, its marks towards the south; the rod across the mould cuts it at the slump. */
function* ruleInSteps(light: boolean) {
  const parts = new THREE.Group();
  const z = -SLUMP.rod[0] - 0.0012;
  box(parts, mats.chrome(), INCH, 0.3066, 0.0009, 0, 0.1533, z, { r: 0 });
  const black = new THREE.MeshBasicMaterial({ name: "rule marks", color: "#101214" });
  for (let i = 0; i <= 48; i++) {
    if (light && i % 4) continue;
    const long = i % 4 ? (i % 2 ? 0.005 : 0.0075) : 0.012;
    box(parts, black, long, 0.0006, 0.0002, -INCH / 2 + long / 2, (i * INCH) / 4, z + 0.0006, { r: 0 }).userData.noShadow = true;
  }
  yield;
  const rule = yield* bakingFree(parts, { mud: 0, dust: 0 });
  for (let i = 1; i < 12; i++) rule.add(new THREE.Mesh(letters(String(i), 0.0085, (x, y) => v3(0.006 + x, i * INCH - 0.0042 + y, z + 0.0007), { centre: true }), ink("#17181a")));
  return rule;
}
