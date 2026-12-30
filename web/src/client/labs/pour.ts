/**
 * Placing concrete in the city: a boom pump on the street feeds the deck of a building, and a tower crane feeds its core.
 * The boom, the crane's load, the mixer's drum and the trees move as the physics says. The crane's clock waits for the
 * hook to arrive before anyone opens a gate. People, cars and the boom's slewing are kinematics at ordinary speeds.
 */
import * as THREE from "three";
import { DECK_YARDS, INCH, MPH, YARD3, type Now, type State, type View } from "../../machines/pour";
import { LIFT } from "../../models/building-lift";
import { DECK, FRAME, POUR, depthAt, frontAt, hoseAt, runAt } from "../../models/building-size";
import { BUCKET } from "../../models/crane-load";
import { CRANE } from "../../models/crane-size";
import { gathering, restless } from "../../models/gather";
import { BOOM_MAKE, CHUTE_SLOPE, FEEDER, HANDS, PICK, PLACES, START, hookAt, jobsiteInSteps, liftAt, reachFor, type JobsitePose, type Lift } from "../../models/jobsite";
import { fair } from "../../models/fair-sky";
import { CLEAR, type Weather } from "../../models/light";
import { mixerParts, type Mixer } from "../../models/mixer";
import { BOOM, RATES, STROKE } from "../../models/pump";
import { slowly } from "../../models/slowly";
import { away, mixerCut, type Hook } from "../physics";
import { makeCity, orderTrees } from "./pour-city";
import { makeSlide, makeStream, type Fall } from "./pour-flow";
import { breathe, clamp, mix, smooth, type Lab, type Look, type Pin, room, V, type Stage } from "./stage";

const MORNING: Weather = { ...CLEAR, elevation: 36, azimuth: 146 };
/** The wind comes from the west, down the street. */
const TOWARD = [0.94, 0.34] as const;
/** Where the hook is when the scene opens: on its way over with a full bucket. */
const ALOFT = hookAt(9.5, 24.5, -4);
/** A mixer's drum turns at this while it unloads, rpm. */
const UNLOADING = 3;
/** Section of the boom's line, m². */
const LINE = Math.PI * (BOOM.pipe.bore / 2) ** 2;
const POUND = 4.4482216;
const PSI = 6894.757;
/** When each part of a lift is over, s. */
const ENDS = Object.values(START);

export default async function (stage: Stage, choose: (values: Record<string, unknown>) => void, tell: (now: Now) => void): Promise<Lab> {
  const r = room(stage, { fov: 30, sway: 1.4, rise: [2, 75], depth: 3000, weather: MORNING, zoom: [0.3, 1.5], offset: (narrow) => (narrow ? [0, 0] : [0, 0.02]) });
  const air = r.air!;
  const light = r.detail === "light";
  orderTrees();

  /* ---------- What stands there ---------- */
  const site = await slowly(jobsiteInSteps({ detail: r.detail, closer: true, open: true }));
  const backed = { slope: CHUTE_SLOPE, pusher: 1, driver: false } as const;
  const truck = await slowly(mixerParts({ detail: light ? "near" : "middle", unit: "27", pose: backed }));
  truck.group.position.set(PLACES.truck.x, 0, PLACES.truck.z);
  truck.group.rotation.y = PLACES.truck.yaw;
  const feeder = await slowly(mixerParts({ detail: "near", drum: { body: "#ebe9e1", band: "#2f6fb0" }, pose: { ...backed, slope: 0.3 } }));
  feeder.group.position.set(FEEDER.x, 0.03, FEEDER.z);
  feeder.group.rotation.y = FEEDER.yaw;
  await breathe();
  // The trucks stand; only their drums turn. Everything that never moves is drawn together.
  const works = new THREE.Group().add(site.group, truck.group, feeder.group);
  const kept = site.restless();
  for (const m of [truck, feeder])
    for (const [k, set] of Object.entries(restless(m.group, () => m.set({ drum: 1 }), () => m.set({ drum: 0 })))) for (const o of set) kept[k as keyof typeof kept].add(o);
  await breathe();
  await slowly(gathering(works, kept));
  r.scene.add(works);
  const city = await makeCity({ detail: r.detail });
  r.scene.add(city.group);
  // Streets and roofs, some of them in shade, light what looks down on them.
  r.scene.add(new THREE.HemisphereLight("#000000", "#a39c90", 2.6));
  const sky = fair(r.scene, air, 760);

  /* ---------- Concrete on its way ---------- */
  const [fromHose, fromBucket, fromTruck, fromFeeder] = [makeStream(true), makeStream(false), makeStream(false), makeStream(false)];
  const slide = makeSlide(1.72, 0.17, 0.05);
  r.scene.add(fromHose.group, fromBucket.group, fromTruck.group, fromFeeder.group, slide.mesh);
  const spoutOf = (m: Mixer) => {
    m.group.updateMatrixWorld(true);
    return { at: m.group.localToWorld(m.where.mouth.clone()), along: m.where.along.clone().transformDirection(m.group.matrixWorld) };
  };
  const [chute, spout] = [spoutOf(truck), spoutOf(feeder)];

  /* ---------- What the reader has asked for, and where things are ---------- */
  const state: State = { view: "site", strokes: 11, slump: 5, wind: 12, load: "bucket", hook: "up", poured: 62 };
  let view: View = "site";
  let opened = false;
  /** Share of the deck that is in place, as drawn, and as asked. */
  let [poured, wanted] = [0.62, 0.62];
  let [slew, turning] = [reachFor(poured).slew, 0];
  /** Seconds into the crane's round, and of concrete running, and since the panel heard of the deck. */
  let [clock, running, since] = [START.carry + 34, 3, 0];
  let lift: Lift = liftAt(clock, "bucket", poured);

  /* ---------- The physics ---------- */
  /** Where the operator has the boom's joints, and at what share of their full speed they go. */
  const levers = { at: [...reachFor(poured).joints], pace: 0 };
  const hands = () => ({ joints: levers.at, ...HANDS, strokes: poured < 1 ? state.strokes : 0, slump: state.slump * INCH * 1000 });
  const told = () => ({ goal: lift.goal, load: lift.load, ground: lift.ground, wind: [state.wind * MPH * TOWARD[0], state.wind * MPH * TOWARD[1]] as const });
  const boomFrom = () => away("boom", { ...BOOM_MAKE, start: hands() }, hands());
  const craneFrom = (at: Hook) => away("crane", { at, load: lift.load }, told());
  // With no motion asked for, they are set up where the reader has sent them: see settle.
  let boom = r.still ? undefined : boomFrom();
  let crane = r.still ? undefined : craneFrom(ALOFT);
  const drum = away("drum", mixerCut(state.slump * INCH * 1000, 6 * YARD3, 20), { rpm: UNLOADING }, 20);
  /** Widest swing of the last seconds, m. */
  let swing = 0;
  /** Height of the boom's tip, five times a second while it is not on its way elsewhere, and how far it went up and down in the last eight seconds, m. */
  const heights: number[] = [];
  let bounce: number | undefined;
  let noted = 0;
  let [spoken, steered] = [0, 0];
  let blown: ReturnType<typeof setTimeout> | undefined;

  /* ---------- One moment ---------- */
  // What is handed on in every frame is written into the same few objects, so that no litter is left to collect.
  const pose: Partial<JobsitePose> = {};
  const spin = { drum: 0 };
  const parked = { ...ALOFT, swingOut: 0, swingSide: 0, turn: 0.4 };
  const falling = (radius: number): Fall => ({ from: V(0, 0, 0), speed: V(0, 0, 0), radius, floor: 0 });
  const falls = { hose: falling(BOOM.pipe.bore / 2), truck: falling(0.1), bucket: falling(0), feeder: falling(0.12) };
  falls.truck.from.copy(chute.at).y += 0.045;
  falls.truck.floor = 1.08;
  falls.bucket.speed.y = -1.4;
  falls.bucket.floor = LIFT.rim - 0.35;
  falls.feeder.from.copy(spout.at).y += 0.05;
  falls.feeder.speed.copy(spout.along).multiplyScalar(1.1);
  /** What the workers have last said, read once a frame. */
  let [b, c]: [ReturnType<NonNullable<typeof boom>["read"]>, ReturnType<NonNullable<typeof crane>["read"]>] = [undefined, undefined];
  const spots = { tip: V(0, 0, 0), hook: V(0, 0, 0), deck: V(-6, DECK + 0.4, 5), hands: reachFor(poured).hands.clone() };
  const draw = (dt: number) => {
    const d = drum?.read();
    pose.poured = poured;
    pose.slew = slew;
    pose.boom = b;
    pose.walk = dt > 0;
    pose.hung = state.load;
    pose.gate = lift.gate;
    pose.fill = lift.fill;
    pose.crane = c ?? parked;
    site.set(pose);
    if (d) {
      spin.drum = -d.angle;
      truck.set(spin);
      feeder.set(spin);
    }

    // Concrete runs while the pump does.
    const speed = b ? b.flow : (state.strokes * STROKE) / 60 / LINE;
    if (b && speed > 0.05) running += dt;
    const { hose, bucket } = site.outlets();
    const over = Math.abs(hose.x) < FRAME.length / 2 && Math.abs(hose.z) < FRAME.width / 2;
    const laid = depthAt(frontAt(runAt(poured), hose.z) - hose.x);
    falls.hose.from.copy(hose);
    falls.hose.speed.y = -speed;
    falls.hose.floor = over ? DECK - FRAME.slab + laid : 0;
    fromHose.set(running, speed > 0.05 && poured < 1 ? falls.hose : undefined);
    const pace = 0.35 + state.strokes / 24;
    slide.set(running, pace, chute.at, chute.along);
    falls.truck.speed.copy(chute.along).multiplyScalar(pace);
    fromTruck.set(running, falls.truck);
    falls.bucket.from.copy(bucket).y += BUCKET.outlet - BUCKET.stand;
    falls.bucket.radius = 0.19 * Math.sqrt(lift.gate);
    fromBucket.set(clock, state.load === "bucket" && lift.gate > 0.05 && lift.fill > 0.01 ? falls.bucket : undefined);
    falls.feeder.floor = 0.62 + lift.fill * 0.75;
    fromFeeder.set(clock, lift.filling ? falls.feeder : undefined);

    spots.tip.copy(hose).setY(hose.y + 3.4);
    site.crane.hook(spots.hook).add(site.crane.group.position);
    spots.hands.lerp(reachFor(poured).hands, dt ? 1 - Math.exp(-dt * 2.2) : 1);
    if ((!b && !c) || (spoken += dt) < 0.2) return;
    spoken = 0;
    report();
  };
  /** Takes in what the workers say. */
  const hear = (dt: number) => {
    [b, c] = [boom?.read(), crane?.read()];
    if (c) swing = Math.max(Math.hypot(c.swingOut, c.swingSide), swing * Math.exp(-dt / 7));
    if (!b || (noted += dt) < 0.2) return;
    noted = 0;
    const { joints } = reachFor(poured);
    if (b.joints.some((q, i) => Math.abs(q - joints[i]!) > 0.02)) heights.length = 0;
    else if (heights.push(b.tip[1]) > 40) heights.shift();
    // Once up and down takes it some four seconds.
    if (heights.length > 20) bounce = Math.max(...heights) - Math.min(...heights);
  };
  const report = () => {
    label();
    tell({
      boom: b && { flow: b.flow, pressure: b.pressure, bounce, hertz: b.hertz },
      crane: c && { pull: c.pull, swing, height: CRANE.jibY - c.hang, period: c.period, reach: c.reach },
    });
  };

  /** What the operators decide between two frames. */
  const work = (dt: number) => {
    // The deck goes where the reader sends it, and otherwise fills at the pump's own rate.
    if (poured !== wanted) poured += clamp(wanted - poured, -0.5 * dt, 0.5 * dt);
    else if (b && poured < 1) {
      poured = wanted = Math.min(1, poured + (state.strokes * STROKE * dt) / 60 / POUR.volume);
      const percent = Math.round(poured * 100);
      if ((since += dt) > 1 && percent !== state.poured) {
        since = 0;
        choose({ poured: percent });
      }
    }
    // The slewing gear speeds up and slows down as an operator would let it.
    const gap = reachFor(poured).slew - slew;
    const pull = 0.05;
    const best = Math.sign(gap) * Math.min(RATES.slew, Math.sqrt(2 * pull * Math.abs(gap)));
    turning += clamp(best - turning, -2 * pull * dt, 2 * pull * dt);
    slew += Math.abs(gap) < 1e-4 ? gap : turning * dt;
    // The joints arrive together. Speeding up and slowing down takes one swing of the boom each, or it would ring on for half a minute.
    const { joints } = reachFor(poured);
    const left = Math.max(...levers.at.map((q, i) => Math.abs(joints[i]! - q) / RATES.joints[i]!));
    const gain = b?.hertz ?? 0.28;
    levers.pace += clamp(Math.min(1, Math.sqrt(2 * gain * left)) - levers.pace, -2 * gain * dt, 2 * gain * dt);
    const share = left ? Math.min(1, (levers.pace * dt) / left) : 1;
    levers.at = levers.at.map((q, i) => q + (joints[i]! - q) * share);

    // The next step of the lift begins once the hook is there and hangs still.
    if (crane) {
      const end = ENDS.find((t) => t > clock) ?? Infinity;
      const travels = lift.step !== "pick" && lift.step !== "place";
      clock = travels && !c?.arrived ? Math.min(clock + dt, Math.max(clock, end - 0.05)) : clock + dt;
      const was = lift.step;
      lift = liftAt(clock, state.load, poured);
      const hook = lift.step === "return" || lift.step === "down" || lift.step === "pick" ? "down" : "up";
      if (lift.step !== was && hook !== state.hook) {
        state.hook = hook;
        choose({ hook });
      }
    }
    boom?.steer(hands());
    if ((steered += dt) > 0.1) {
      steered = 0;
      crane?.steer(told());
    }
  };

  /* ---------- Where to look from ---------- */
  /** The deck is seen over the finished slab where there is one, and else over the bars. */
  let from = -50;
  const gaze: Look = { at: V(0, 0, 0), distance: 0, turn: 0, rise: 0 };
  const gazeAt = (x: number, y: number, z: number, distance: number, turn: number, rise: number) => {
    gaze.at.set(x, y, z);
    [gaze.distance, gaze.turn, gaze.rise] = [distance, turn, rise];
    return gaze;
  };
  /** Writes over what it returned last, since the camera asks for every frame when it follows something. */
  const look = (): Look => {
    const n = r.narrow();
    if (view === "deck") return gazeAt(clamp(spots.hands.x, -9, 9) - 0.6, DECK + 1.1, clamp(spots.hands.z, -5, 7), n ? 18 : 13.5, from, n ? 22 : 13);
    if (view === "pump") return n ? gazeAt(8.45, 2.0, 14.2, 7.7, 8, 13.5) : gazeAt(8.35, 1.15, 14.4, 6.2, 8, 27);
    if (view === "crane") {
      const h = spots.hook;
      // Down in the yard it is seen from behind the bucket, past the truck and out to the street.
      const up = smooth(clamp((h.y - 5) / 17));
      return gazeAt(h.x * 0.92, Math.max(2, h.y - 2.6), h.z * 0.92, mix(n ? 21 : 16, n ? 38 : 29, up), mix(152, 40, up), mix(33, 10, up));
    }
    return n ? gazeAt(2, 15, 2, 112, 34, 17) : gazeAt(4, 13.5, 2, 88, 33, 15);
  };
  /** The square the shadows are drawn for goes along with the camera. */
  const squares: Record<View, readonly [x: number, y: number, z: number, half: number]> = { site: [5, 6, 6, 58], deck: [0, DECK, 1, 19], pump: [9, 1, 14, 11], crane: [5, 8, 0, 40] };
  const [square, left]: [number[], number[]] = [[...squares.site], [...squares.site]];
  /** Which of the finer models are out, and whether the camera is still on its way. */
  let [byDeck, byPump, going] = [false, false, true];
  /** Finer models come out before the camera leaves for them and go once it is away, so nobody sees them change. */
  const arrive = () => {
    const k = r.gliding();
    for (let i = 0; i < 4; i++) square[i] = mix(left[i]!, squares[view][i]!, k);
    air.shadowAt(square[0]!, square[1]!, square[2]!, square[3]!);
    if (k < 1) return;
    going = false;
    [byDeck, byPump] = [view === "deck", view === "pump"];
    site.near(byDeck, byPump);
    crane?.run(!r.still && view !== "pump");
    drum?.run(!r.still && view !== "deck");
  };
  const leave = () => {
    square.forEach((v, i) => (left[i] = v));
    going = true;
    byDeck ||= view === "deck";
    byPump ||= view === "pump";
    site.near(byDeck, byPump);
    for (const w of [boom, crane, drum]) w?.run(!r.still);
  };

  /* ---------- Labels ---------- */
  const above = V(0, 0, 0);
  const lifted = V(0, 1.2, 0);
  const label = () => {
    const tip: Pin = { at: spots.tip, html: `<b>Boom tip</b>${bounce === undefined ? "" : `<i>bounces ${(bounce / INCH).toFixed(1)} in</i>`}` };
    // Two falls: the hook carries twice the pull in the rope.
    const hook: Pin = { at: () => above.copy(spots.hook).add(lifted), html: `<b>${state.load === "bucket" ? "Bucket" : "Rebar"}</b>${c ? `<i>${(Math.round((c.pull * 2) / POUND / 50) * 50).toLocaleString("en-US")} lb</i>` : ""}`, cls: "go" };
    const lists: Record<View, Pin[]> = {
      site: [tip, hook, { at: spots.deck, html: `<b>Deck</b><i>${Math.round(poured * DECK_YARDS)} of ${Math.round(DECK_YARDS)} yd</i>`, cls: "go" }],
      deck: [tip],
      pump: [
        { at: V(7.75, 1.6, 13.9), html: "<b>Hopper</b><i>145 gal</i>" },
        { at: V(8.3, 1.0, 14.75), html: "<b>S-tube</b>" },
        { at: V(5.9, 1.3, 14.9), html: `<b>Rams</b>${b ? `<i>${(Math.round(b.pressure / PSI / 10) * 10).toLocaleString("en-US")} psi</i>` : ""}`, cls: "go" },
      ],
      crane: [hook, { at: V(0, LIFT.rim + 1, -6), html: "<b>Core forms</b>" }],
    };
    r.pins(lists[view]);
  };

  /** With no motion asked for: the boom and the crane work unseen for some seconds from where they were sent, then one moment is shown. */
  let posing: ReturnType<typeof setInterval> | undefined;
  const settle = () => {
    clearInterval(posing);
    boom?.free();
    crane?.free();
    [boom, crane, b, c, swing, heights.length] = [undefined, undefined, undefined, undefined, 0, 0];
    const from = performance.now();
    posing = setInterval(() => {
      const passed = performance.now() - from;
      // A slider on its way sends many orders. Only the last one counts.
      if (passed < 300) return;
      boom ??= boomFrom();
      crane ??= craneFrom(parked);
      hear(1 / 30);
      if (passed < 6500) return;
      clearInterval(posing);
      boom?.run(false);
      crane?.run(false);
      draw(0);
      report();
      r.poke();
    }, 33);
  };

  r.always((dt) => {
    hear(dt);
    if (going) arrive();
    work(dt);
    city.step(dt);
    sky.drift(dt);
    site.step(dt);
    draw(dt);
  });

  /* ---------- Pressing the deck sends the hose there ---------- */
  const targets = Array.from({ length: 97 }, (_, i) => i + 2);
  const marks = targets.map((p) => V(...hoseAt(p / 100).at).setY(DECK));
  const ends = [V(PICK.bucket.x, 1.5, PICK.bucket.z), V(0, LIFT.rim, -5)];
  r.pick(
    () => (view === "crane" ? ends : view === "pump" ? [] : marks),
    40,
    (i) => choose(view === "crane" ? { hook: i ? "up" : "down" } : { poured: targets[i] }),
  );

  arrive();
  going = true;
  draw(0);
  r.go(look(), true);
  await r.start();

  return {
    update(next: State) {
      const was = { ...state };
      Object.assign(state, next);
      if (state.view !== view || !opened) {
        view = state.view;
        from = poured > 0.45 ? -50 : 62;
        leave();
        r.go(view === "site" || view === "pump" ? look() : look, !opened);
        if (r.still || !opened) arrive();
      }
      if (Math.abs(state.poured / 100 - poured) > 0.006) wanted = state.poured / 100;
      const sent = state.hook !== was.hook || state.load !== was.load;
      const up = state.hook === "up";
      if (sent) clock = up ? START.carry : state.load === was.load ? START.return : START.pick;
      // Where nothing moves, the load is shown at the end of its trip.
      if (sent && r.still) clock = up ? START.lower : START.pick;
      lift = liftAt(clock, state.load, poured);
      if (sent && r.still) Object.assign(parked, lift.goal);
      if ((state.wind !== was.wind || !opened) && !r.still) {
        clearTimeout(blown);
        blown = setTimeout(() => city.blow(state.wind * MPH, TOWARD), 300);
      }
      boom?.steer(hands());
      crane?.steer(told());
      if (r.still) {
        poured = wanted;
        slew = reachFor(poured).slew;
        levers.at = [...reachFor(poured).joints];
        settle();
        draw(0);
      }
      opened = true;
      label();
      r.poke();
    },
  };
}
