/**
 * A loaded mixer over the Smithfield Street Bridge, in the real middle of Pittsburgh at true scale. The bridge bends under
 * the trucks as its solver says (crossing-live.ts), drawn larger by as much as the reader asks. The scene's zero is the
 * foot of the middle pier at the rivers' level.
 */
import * as THREE from "three";
import { inches, nameOf, weigh, type Now, type State, type View } from "../../machines/crossing";
import { pounds } from "../../machines/mixer";
import { cityBridges, POOL, UNRATED } from "../../models/bridge";
import { smithfielding } from "../../models/bridge-hero";
import { SPAN } from "../../models/bridge-smithfield";
import { silhouette, understudy, type Shadows } from "../../models/gather";
import type { Weather } from "../../models/light";
import { MIXER, mixerParts, type Mixer, type MixerPose } from "../../models/mixer";
import { slowly } from "../../models/slowly";
import { makeForest, prepareTrees, type Placement, type Species } from "../../models/trees";
import { records } from "../../records";
import { city, openAir } from "./city";
import { fine } from "./city-ground";
import { evening } from "./city-sky";
import { MIRRORED } from "./city-water";
import { traffic, type Lane } from "./city-traffic";
import { crossing, gone, STIR, type Runner } from "./crossing-live";
import { wayOut } from "./crossing-way";
import { ridden } from "./mixer-live";
import { breathe, clamp, mix, room, V, type Lab, type Look, type Pin, type Stage } from "./stage";

const EVENING: Weather = { elevation: 13, azimuth: 246, turbidity: 3.4, rayleigh: 3, mie: 0.004, mieG: 0.82, sun: 7.6, sunColor: "#ffc58c", sky: 0.85, exposure: 0.62, dome: 0.62 };
/** The middle pier on the city's map, and the way the bridge runs from there to downtown, east and north. */
const PIER = [3634.2, 2209.6] as const;
const ALONG = [138 / 305, 272 / 305] as const;
/** Piers that stand clear of the streets below, and where the ramps come down to Carson Street and Smithfield Street. */
const [SOUTH, NORTH] = [{ piers: [168, 194], end: 335 }, { piers: [171.5, 208, 232], end: 262 }];
/** The record's own entries for the bridge and for the two spans that carry it on over the Parkway. They are drawn here. */
const DRAWN = new Set(["1742", "1743", "42018"]);
/** What grows on the Monongahela's banks. */
const BANK: Species[] = ["sycamore", "cottonwood", "greenash", "redmaple", "hackberry"];
const TRUCKS = [{ cab: "#ebe9e1", unit: "27" }, { cab: "#c9d3da", unit: "14", drum: { body: "#e8e6df", band: "#2f6fa8" } }];

export default async function (stage: Stage, _choose: unknown, tell: (now: Now) => void): Promise<Lab> {
  const record = await records.load("pittsburgh");
  const r = room(stage, { fov: 26, sway: 1.6, rise: [1.5, 70], weather: EVENING, depth: 45_000, zoom: [0.3, 1.5], offset: (narrow) => (narrow ? [0, 0] : [0, 0.02]) });
  const light = r.detail === "light";
  const air = r.air!;
  openAir(r);
  // The helpers grow the trees on the south bank while the city is built.
  const kinds = light ? BANK.slice(0, 3) : BANK;
  const near = { lod: light ? "far" : "mid", variants: 1, smooth: true, seed: 8, wind: { speed: 3.5, toward: [0.9, -0.4] } } as const;
  void prepareTrees(kinds, near);
  const state: State = { view: "bridge", yards: 10, mph: 25, lane: "right", two: false, colors: false, scale: 100 };

  /* ---------- The city, and the other bridges ---------- */
  const pgh = await city(record, { light, origin: PIER });
  r.scene.add(pgh.group);
  // What the road, the river and the walls give back to the undersides of the steel.
  r.scene.add(new THREE.HemisphereLight("#000000", "#a89c88", 2.4));
  const sky = evening(r, 24_000);
  const others = [...record.bridges, ...UNRATED].filter((b) => !DRAWN.has(b.id));
  const spans = await cityBridges(others, { ground: pgh.survey.bed });
  const steel = new THREE.Mesh(spans.geometry, spans.dress(new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.62, metalness: 0.15 }), light ? 1.3 : 1));
  steel.onBeforeRender = (renderer) => spans.resize(renderer.domElement.height);
  pgh.group.add(steel);
  await breathe();

  /* ---------- The bridge ---------- */
  const { survey } = pgh;
  /** Height of the ground and of the river's bed by the bridge's own measure. */
  const landAt = (x: number, z: number, of = survey.land) => of(PIER[0] + ALONG[0] * x + ALONG[1] * z, PIER[1] + ALONG[1] * x - ALONG[0] * z) - POOL;
  const banks = { south: SOUTH, north: NORTH, ground: (x: number) => landAt(x, 0, survey.bed) };
  const hero = await slowly(smithfielding({ water: false, banks }));
  const frame = hero.group;
  frame.rotation.y = Math.atan2(ALONG[1], ALONG[0]);
  r.scene.add(frame);
  const rivets = [...frame.children];
  // The river mirrors a plainer bridge, which only it sees. The ripples would hide the rest. A phone has no such mirror and
  // shows the plain one only if the other is too much for it.
  const image = await slowly(smithfielding({ detail: "light", water: false, banks }));
  if (light) image.group.visible = false;
  else image.group.traverse((o) => o.layers.set(MIRRORED));
  frame.add(image.group);
  const bend = () => {
    hero.set(bent);
    if (image.group.visible) image.set(bent);
  };
  let eased = !light;
  const ease = async () => {
    eased = true;
    await r.prepare(image.group);
    for (const o of rivets) o.visible = false;
    image.group.visible = true;
  };
  frame.updateMatrixWorld(true);
  const { from, to, height } = hero.roadway;
  const world = (x: number, y: number, z: number) => frame.localToWorld(V(x, y, z));
  /** What a wheel stands on: the road of the bridge, wherever it has gone down to, or the street. */
  const ground = (x: number, z: number) => {
    const land = landAt(x, z) + 0.05;
    return x > from && x < to && Math.abs(z) < 11 ? Math.max(land, height(x) + hero.dip(x, z)) : land;
  };

  /* ---------- The town's traffic. The bridge is left to the mixers, which are all the solver is told of. ---------- */
  const lanes: Lane[] = [];
  for (const w of survey.ways) {
    if (!w.cars) continue;
    let line: [number, number, number][] = [];
    for (const [x, y] of [...fine(w.line, 20), undefined].map((p) => p ?? [])) {
      const [e, n] = [x! - PIER[0], y! - PIER[1]];
      const [along, across] = [e * ALONG[0] + n * ALONG[1], e * ALONG[1] - n * ALONG[0]];
      if (x === undefined || (Math.abs(across) < 13 && along > -330 && along < 420)) {
        if (line.length > 1) lanes.push({ line, cars: w.cars, lanes: w.lanes });
        line = [];
      } else line.push([x, survey.land(x, y!) + 0.12, -y!]);
    }
  }
  others.forEach((b, k) => lanes.push({ line: spans.roads[k]!.map(([x, y, z]) => [x, y + 0.05, z] as const), cars: b.cars, lanes: b.cars > 24_000 ? 4 : 2 }));
  const cars = traffic(lanes, light ? 300 : 1500);
  cars.near(...PIER, 900, true);
  pgh.group.add(...cars.parts);
  await breathe();

  /* ---------- Trees on the south bank ---------- */
  const rows: Placement[] = [];
  for (let k = 0; k < 7; k++) {
    // Five upstream, where the camera stands, and two below.
    const side = k % 4 === 1 ? -1 : 1;
    const [x, z] = [-151 - ((k * 7) % 11), side * (24 + Math.floor(k / 2) * 21 + ((k * 5) % 9))];
    const p = world(x, 0, z);
    rows.push({ species: kinds[(k * 2) % kinds.length]!, x: p.x, y: landAt(x, z) - 0.1, z: p.z, height: 11 + ((k * 13) % 9), yaw: k });
  }
  await prepareTrees(kinds, near);
  const trees = makeForest(rows, near);
  r.scene.add(trees.group);
  await breathe();

  /* ---------- The trucks ---------- */
  const view = new THREE.Frustum();
  const lens = new THREE.Matrix4();
  // With the length of its shadow.
  const round = new THREE.Sphere(V(0, 0, 0), 24);
  const seen = (x: number, z: number) => {
    view.setFromProjectionMatrix(lens.multiplyMatrices(r.camera.projectionMatrix, r.camera.matrixWorldInverse));
    frame.localToWorld(round.center.set(x, height(clamp(x, from, to)), z));
    return view.intersectsSphere(round);
  };
  const live = crossing(hero, seen);
  const mixers: Mixer[] = [];
  /** From across the river a dot of the shadows is as wide as anything a plain body leaves out. */
  const plain = await slowly(silhouette((await slowly(mixerParts({ detail: "near", pose: { lights: true } }))).group));
  const throwers: ((who: Shadows) => void)[] = [];
  for (const look of TRUCKS) {
    const m = await slowly(mixerParts({ ...look, detail: light ? "near" : "middle", pose: { lights: true } }));
    throwers.push(understudy(m.group, plain));
    frame.add(m.group);
    mixers.push(m);
  }
  const poses: Partial<MixerPose>[] = [{}, {}];
  const [front, rear] = [MIXER.steerZ, MIXER.driveZ[1]];
  const ahead = { x: 0, z: 0, yaw: 0, bend: 0 };
  let drum = 0;
  const heightOf = (t: Runner, d: number) => {
    t.route.at(t.s + d, ahead);
    return ground(ahead.x, ahead.z);
  };
  const drive = () => {
    for (let i = 0; i < 2; i++) {
      const t = live.trucks[i]!;
      const m = mixers[i]!;
      const pose = poses[i]!;
      m.group.visible = t.on;
      if (!t.on) continue;
      const back = heightOf(t, rear);
      const slope = (heightOf(t, front) - back) / (front - rear);
      m.group.position.set(t.place.x, back - rear * slope, t.place.z);
      m.group.rotation.set(-Math.atan(slope), t.place.yaw, 0, "YXZ");
      pose.drum = drum;
      pose.steer = t.steer;
      pose.distance = t.ride.went;
      if (t.ride.now) ridden(t.ride.now, pose);
      m.set(pose);
    }
  };

  /* ---------- Where to look from ---------- */
  /** The truck that is on the bridge, or the next one to come. */
  let subject: Runner = live.trucks[0];
  const eyed = V(0, 0, 0);
  const spot = () => {
    const x = clamp(subject.place.x, -SPAN - 40, SPAN + 40);
    return frame.localToWorld(eyed.set(x, ground(x, subject.place.z) + 2.4, subject.place.z));
  };
  /** The turn of a camera that stands this many degrees round from the way to downtown, towards upstream. */
  const around = (degrees: number) => 90 + THREE.MathUtils.radToDeg(frame.rotation.y) - degrees;
  /** From the middle truss to the middle of a roadway. */
  const MIDDLE = (hero.roadway.lanes[2]! + hero.roadway.lanes[3]!) / 2;
  const ride: Look = { at: V(0, 0, 0), distance: 0, turn: 0, rise: 4.5 };
  /** Behind the truck, over the other lane of its roadway, between the trusses and under the lamps. */
  const riding = () => {
    ride.at.copy(spot());
    ride.distance = r.narrow() ? 38 : 27;
    const { z } = subject.place;
    const aside = THREE.MathUtils.radToDeg(clamp(((Math.sign(z) * MIDDLE - z) * 1.7) / ride.distance, -0.12, 0.12));
    ride.turn = around(subject.north ? 180 - aside : aside);
    return ride;
  };
  /** From the river below, along with the truck from span to span. */
  const track: Look = { at: V(0, 0, 0), distance: 0, turn: around(253), rise: 6 };
  const tracking = () => {
    const n = r.narrow();
    frame.localToWorld(track.at.set(clamp(subject.place.x, -SPAN / 2, SPAN / 2), n ? 34 : 21, 0));
    track.distance = n ? 260 : 205;
    return track;
  };
  const look = (view: View): Look | (() => Look) => {
    const n = r.narrow();
    if (view === "truck") return riding;
    if (view === "truss") return tracking;
    if (view === "walk") return { at: world(-6, height(-6) + 2.6, 6.6), distance: 34, turn: around(175), rise: 1.5 };
    return n ? { at: world(20, 42, 0), distance: 420, turn: around(160), rise: 3.4 } : { at: world(8, 21, 0), distance: 290, turn: around(139), rise: 4.6 };
  };
  /** Behind the truck the camera sees 26 m of road, and ahead of it all there is. */
  const AHEAD = 28;
  /** The square the shadows are drawn for, in the bridge's frame. It goes along with the camera. */
  const boxes: Record<View, readonly [x: number, half: number]> = { bridge: [0, 170], truck: [0, 54], truss: [SPAN / 2, 90], walk: [10, 80] };
  const [boxed, box]: [number[], number[]] = [[...boxes.bridge], [...boxes.bridge]];
  let shown: View = "bridge";
  const shade = () => {
    const k = r.gliding();
    const to = boxes[shown];
    box[0] = mix(boxed[0]!, shown === "truck" ? clamp(subject.place.x, -SPAN - 40, SPAN + 40) + (subject.north ? AHEAD : -AHEAD) : to[0], k);
    box[1] = mix(boxed[1]!, to[1], k);
    frame.localToWorld(eyed.set(box[0]!, 12, 0));
    air.shadowAt(eyed.x, eyed.y, eyed.z, box[1]!, 26, 0.12);
    // On a phone the trucks are specks from there, and their shadows less than that.
    const who = light && shown === "bridge" ? "none" : box[1]! > 85 ? "plain" : "own";
    for (const by of throwers) by(who);
  };

  /* ---------- Labels ---------- */
  const above = V(0, 0, 0);
  const pins = () => {
    const now = live.now();
    const list: Pin[] = [];
    const g = subject.ride.now;
    const rise = V(0, state.view === "bridge" ? 5 : 2.6, 0);
    if (subject.on && state.view !== "truss") list.push({ at: () => above.copy(spot()).add(rise), html: `<b>${state.yards} cu yd</b><i>${pounds(g ? g.loads.reduce((a, b) => a + b, 0) : weigh(state.yards))}</i>`, cls: "go" });
    const side = Math.sign(subject.place.x) || 1;
    if (now && (state.view === "bridge" || state.view === "truss")) {
      list.push({ at: world((side * SPAN) / 2, 7, state.view === "truss" ? -10.8 : 10.8), html: `<b>Midspan</b><i>${inches(now.sag)} in down</i>` });
    }
    // The panel names it too, and a phone has no room for both.
    if (now && state.view === "truss" && !r.narrow()) {
      const plane = hero.planes[now.worst.plane]!;
      const m = plane.members[now.worst.member]!;
      const [a, b] = [plane.nodes[m.i]!, plane.nodes[m.j]!];
      list.push({ at: world((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, a[2]), html: `<b>Works hardest</b><i>${nameOf(now.worst.member).split(",")[0]}</i>`, cls: "go" });
    }
    if (state.view === "truss") list.push({ at: world(side * SPAN * 0.68, 31.5, -7.6), html: "<b>Pushed together</b>", cls: "push" }, { at: world(side * SPAN * 0.3, 14, -7.6), html: "<b>Pulled apart</b>", cls: "pull" });
    r.pins(list);
    if (now) tell(now);
  };

  /* ---------- Every picture ---------- */
  const bent = { move: live.move, load: live.load, scale: state.scale, show: 0 };
  /** Once a truck has left the trusses, the camera turns to the one that comes. */
  const turnTo = () => {
    const next = live.trucks[subject === live.trucks[0] ? 1 : 0];
    if (turning || !gone(subject)) return;
    if (state.view === "truck")
      void cut(() => {
        live.call(next);
        subject = next;
      });
    else if (!gone(next)) {
      subject = next;
      if (state.view === "truss") place("truss", false);
    }
  };
  const { shadow } = air.sun;
  let [since, rounds] = [0, 0];
  r.always((s) => {
    pgh.flow(s);
    sky.drift(s);
    trees.step(s);
    cars.step(s);
    live.step(s);
    drum += STIR * s;
    bend();
    drive();
    turnTo();
    shade();
    if (r.gliding() < 1) shadow.needsUpdate = true;
    since += s;
    if (since < 0.2) return;
    since = 0;
    pins();
    if (!eased && r.strained()) void ease();
    // From across the river nothing on a phone throws a shadow that moves, except as the bridge bends.
    if (!shadow.autoUpdate && ++rounds % 3 === 0) shadow.needsUpdate = true;
  });

  const lacing = frame.children.filter((o) => o.name.startsWith("lacing"));
  const place = (view: View, jump: boolean) => {
    // From across the river the shadows of its bars are finer than a dot.
    for (const o of lacing) o.castShadow = view === "truck" || view === "walk";
    shadow.autoUpdate = !light || view !== "bridge";
    shadow.needsUpdate = true;
    [boxed[0], boxed[1]] = [box[0]!, box[1]!];
    const out = view === "bridge" && shown === "truck";
    const gated = subject.north && (out || (view === "truck" && shown === "bridge"));
    if (gated) gate.z = Math.sign(subject.place.z) * MIDDLE;
    shown = view;
    r.go(look(view), jump, gated ? 2800 : 2200, gated ? (from) => ({ least: 0, look: (k, to) => (out ? wayOut(frame, gate, k, from, to) : wayOut(frame, gate, 1 - k, to, from)) }) : undefined);
    bend();
    drive();
    shade();
    pins();
    r.poke();
  };
  /** The arch over the lane at the south end, as high as a camera flies through it. */
  const gate = V(-SPAN - 2, height(-SPAN) + 4.7, 0);
  /** Whether there is steel between two views, and no way round it. A truck that comes from downtown has its back to the far end. */
  const barred = (a: View, b: View) => a !== b && [a, b].some((v) => v === "truck" || v === "walk") && !(subject.north && [a, b].includes("bridge") && [a, b].includes("truck"));
  /** Whether something is about to change behind a short black. */
  let turning = false;
  const cut = (change: () => void) => {
    turning = true;
    return r.cut(() => {
      change();
      place(state.view, true);
      turning = false;
    });
  };
  const open = () => {
    live.open();
    subject = live.trucks[0];
  };
  /** With no motion asked for: the crossing runs unseen for a few seconds, then the moment worth seeing is shown. */
  const MOMENT: Record<View, number> = { bridge: SPAN * 0.3, truck: -SPAN * 0.2, truss: SPAN / 2, walk: 5 };
  let posing: ReturnType<typeof setInterval> | undefined;
  const settle = () => {
    clearInterval(posing);
    const x = MOMENT[state.view];
    live.open(x);
    live.run(true);
    subject = live.trucks[0];
    const start = performance.now();
    posing = setInterval(() => {
      live.step(1 / 30);
      const late = performance.now() - start > 12_000;
      if (!late && !(live.now() && subject.place.x >= x)) return;
      clearInterval(posing);
      live.run(false);
      place(state.view, true);
    }, 33);
  };

  live.wish(state);
  open();
  await pgh.close(...PIER, 420);
  // And the foot of Mount Washington, which a truck on its way south drives up to. Nearer than this, more trees would be grown by both.
  await pgh.close(PIER[0] - ALONG[0] * 600, PIER[1] - ALONG[1] * 600, 160);
  // Shadows are drawn for the bridge and the banks beside it, where nothing of the town's reaches.
  pgh.group.traverse((o) => void (o.castShadow = false));
  place("bridge", true);
  await r.start();

  return {
    update(next: State) {
      const was = { ...state };
      Object.assign(state, next);
      live.wish(state);
      if (!r.still && (state.lane !== was.lane || state.two !== was.two)) void cut(open);
      else if (state.view !== was.view) barred(was.view, state.view) ? void cut(() => {}) : place(state.view, false);
      const { show, scale } = bent;
      r.move("steel", 500, (t) => {
        bent.show = mix(show, +(state.colors || state.view === "truss"), t);
        bent.scale = mix(scale, state.scale, t);
      });
      if (r.still) settle();
      else pins();
      r.poke();
    },
  };
}
