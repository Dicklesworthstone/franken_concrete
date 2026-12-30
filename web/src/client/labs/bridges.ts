/**
 * The middle of Pittsburgh from the public record, at true scale and near sunset. Every bridge that the engine refuses for
 * the truck turns red, with a shaft of light over it. Pressing one flies there: the truck crosses it, or stands still.
 */
import * as THREE from "three";
import { cityBridges, UNRATED } from "../../models/bridge";
import type { Weather } from "../../models/light";
import { mixerParts } from "../../models/mixer";
import { slowly } from "../../models/slowly";
import { records, type Bridge } from "../../records";
import { city, mirrored, openAir } from "./city";
import { fine } from "./city-ground";
import { evening } from "./city-sky";
import { traffic, type Lane } from "./city-traffic";
import { beam, clamp, mix, room, smooth, V, type Lab, type Look, type Pin, type Stage } from "./stage";

const EVENING: Weather = { elevation: 10, azimuth: 236, turbidity: 3.4, rayleigh: 3, mie: 0.004, mieG: 0.82, sun: 7.6, sunColor: "#ffbd7c", sky: 0.82, exposure: 0.62, dome: 0.62 };
const STOP = new THREE.Color("#ff2a12");
/** Meters a second: 25 mph over a bridge. */
const PACE = 11.2;
const DEG = Math.PI / 180;

interface Scene {
  at: string;
  over: Record<string, number>;
}
/** The stretch of a bridge that the truck drives, or stands on. */
interface Route {
  at: THREE.Vector3[];
  far: number[];
  long: number;
  waits: boolean;
  /** Whether that is against the way the record draws the bridge. */
  back: boolean;
}

export default async function (stage: Stage, choose: (values: Record<string, unknown>) => void): Promise<Lab> {
  const record = await records.load("pittsburgh");
  const r = room(stage, { fov: 26, sway: 2.5, rise: [4, 75], weather: EVENING, zoom: [0.25, 1.6], offset: (narrow) => (narrow ? [0, -0.04] : [0.01, 0]) });
  const light = r.detail === "light";
  const air = r.air!;
  openAir(r);
  const pgh = await city(record, { light, origin: [record.wide / 2, record.tall / 2], visits: true });
  const { position: zero } = pgh.group;
  r.scene.add(pgh.group);
  const sky = evening(r, 24_000);

  /* ---------- Bridges ---------- */
  const all: Bridge[] = [...record.bridges, ...UNRATED];
  const index = new Map(all.map((b, i) => [b.id, i]));
  const spans = await cityBridges(all, { ground: pgh.survey.bed });
  const paintwork = spans.dress(new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.62, metalness: 0.15 }), light ? 1.3 : 1);
  const view = new THREE.Vector4();
  for (const some of spans.squares(1700)) {
    const steel = new THREE.Mesh(some, paintwork);
    steel.castShadow = steel.receiveShadow = true;
    steel.onBeforeRender = (renderer) => spans.resize(renderer.getViewport(view).w);
    mirrored(steel);
    pgh.group.add(steel);
  }
  const tops = spans.tops.map(([x, y, z]) => V(x, y, z).add(zero));

  /* ---------- Traffic ---------- */
  const lanes: Lane[] = pgh.survey.ways.filter((w) => w.cars).map((w) => ({ line: fine(w.line, 20).map(([x, y]) => [x, pgh.survey.land(x, y) + 0.12, -y] as const), cars: w.cars, lanes: w.lanes }));
  const first = lanes.length;
  all.forEach((b, k) => lanes.push({ line: spans.roads[k]!.map(([x, y, z]) => [x, y + 0.05, z] as const), cars: b.cars, lanes: b.cars > 24_000 ? 4 : 2 }));
  const flow = traffic(lanes, light ? 700 : 2600);
  pgh.group.add(...flow.parts);

  /* ---------- A shaft of light over each refused bridge ---------- */
  const n = record.bridges.length;
  const shafts = new THREE.InstancedMesh(
    new THREE.CylinderGeometry(1, 1, 1, 12, 1, true).translate(0, 0.5, 0),
    new THREE.MeshBasicMaterial({ map: beam(), color: "#ff3a1c", transparent: true, opacity: 0.75, blending: THREE.AdditiveBlending, depthWrite: false, side: THREE.DoubleSide, fog: false }),
    n,
  );
  shafts.frustumCulled = false;
  shafts.renderOrder = 4;
  r.scene.add(shafts);

  /* ---------- The truck ---------- */
  const mixer = await slowly(mixerParts({ detail: light ? "near" : "middle", unit: "27", pose: { lights: true } }));
  mixer.group.visible = false;
  r.scene.add(mixer.group);
  let route: Route | undefined;
  let gone = 0;
  const way = V(0, 0, 0);
  const rolling = { distance: 0, drum: 0 };
  const drive = (seconds: number) => {
    if (!route) return;
    if (!route.waits) gone = (gone + PACE * seconds) % route.long;
    let k = 1;
    while (k < route.far.length - 1 && route.far[k]! < gone) k++;
    const a = route.at[k - 1]!;
    way.copy(route.at[k]!).sub(a).normalize();
    const { position, rotation } = mixer.group;
    position.copy(a).addScaledVector(way, gone - route.far[k - 1]!);
    // In the right lane.
    position.x -= way.z * 2;
    position.z += way.x * 2;
    rotation.set(-Math.asin(clamp(way.y, -1, 1)), Math.atan2(way.x, way.z), 0, "YXZ");
    rolling.distance = gone;
    rolling.drum = gone * 0.09;
    mixer.set(rolling);
  };

  /* ---------- Where to look from ---------- */
  const home = (): Look => (r.narrow() ? { at: pgh.at(3750, 2850, 40), distance: 6900, turn: -86, rise: 22 } : { at: pgh.at(3800, 2900, 60), distance: 4300, turn: -86, rise: 9.5 });
  const spot = (l: Look) => l.at.clone().add(V(Math.sin(l.turn * DEG) * Math.cos(l.rise * DEG), Math.sin(l.rise * DEG), Math.cos(l.turn * DEG) * Math.cos(l.rise * DEG)).multiplyScalar(l.distance));
  /** How much of the way from the camera to its subject lies in a hill or a building. */
  const hidden = (l: Look) => {
    const eye = spot(l);
    let hits = 0;
    for (let k = 0; k < 24; k++) {
      const p = eye.clone().lerp(l.at, k / 26);
      if (pgh.roof(p.x - zero.x, zero.z - p.z) + 3 > p.y - zero.y) hits++;
    }
    return hits;
  };
  const sunny = (turn: number) => Math.sin(turn * DEG) * air.sunward.x + Math.cos(turn * DEG) * air.sunward.z;
  /** The first of some views that nothing stands in, or the clearest. */
  const best = (views: Look[]) => views.map((l, i) => [l, hidden(l) * 3 + i * 0.5 - sunny(l.turn) * 2] as const).sort((a, b) => a[1] - b[1])[0]![0];
  const visitOf = (i: number): { route: Route; look: Look } => {
    const line = spans.roads[i]!.map(([x, y, z]) => V(x, y, z).add(zero));
    const waits = !!scene.over[all[i]!.id];
    // It drives with the sun behind it, so that what lies ahead is lit.
    const back = line.at(-1)!.clone().sub(line[0]!).dot(air.sunward) > 0;
    if (back) line.reverse();
    const lengths = (v: THREE.Vector3[]) => v.reduce<number[]>((far, p, k) => [...far, k ? far[k - 1]! + p.distanceTo(v[k - 1]!) : 0], []);
    const far = lengths(line);
    const long = far.at(-1)!;
    // Only the stretch in view, so that it is never long until the truck comes by again.
    const mid = far[line.reduce((near, p, k) => (p.distanceTo(tops[i]!) < line[near]!.distanceTo(tops[i]!) ? k : near), 0)]!;
    const distance = clamp(long * 0.5, 120, 250);
    const some = line.filter((_, k) => Math.abs(far[k]! - mid) <= distance * 0.62);
    const at = some.length > 1 ? some : line;
    const along = Math.atan2(at.at(-1)!.x - at[0]!.x, at.at(-1)!.z - at[0]!.z) / DEG;
    const own = lengths(at);
    return {
      route: { at, far: own, long: own.at(-1)!, waits, back },
      look: best(
        [62, -62, 118, -118, 40, -40].flatMap((off) => [10, 20].map((rise) => ({ at: tops[i]!.clone().add(V(0, distance * 0.02, 0)), distance: distance * (r.narrow() ? 1.3 : 1), turn: along + off, rise }))),
      ),
    };
  };
  const cast = (at: THREE.Vector3, half: number) => {
    air.sun.shadow.normalBias = half / 900;
    air.shadowAt(at.x, at.y, at.z, half);
    // From afar nothing that moves is large enough for its shadow to show.
    air.sun.shadow.autoUpdate = half < 1000;
    air.sun.shadow.needsUpdate = true;
  };
  /** Shadows fade out, and in again over another part of the city. */
  const shade = (at: THREE.Vector3, half: number) => {
    let moved = false;
    r.move("shade", 800, (t) => {
      if (!moved && t >= 0.5) {
        moved = true;
        cast(at, half);
      }
      air.sun.shadow.intensity = Math.abs(1 - 2 * t);
    });
  };

  /* ---------- What the engine said ---------- */
  const [now, high] = [new Float32Array(n), new Float32Array(n)];
  /** 0 over the city, 1 beside a bridge, where the shafts would only stand in the way. */
  let beside = 0;
  const m = new THREE.Matrix4();
  let scene: Scene = { at: "", over: {} };
  let hovered = -1;
  const paint = () => {
    const wide = 8 * Math.max(1 - beside, 1e-3);
    for (let i = 0; i < n; i++) {
      spans.mark(i, STOP, now[i]! * mix(0.85, 0.5, beside), now[i]! * mix(0.75, 0.07, beside));
      const t = tops[i]!;
      shafts.setMatrixAt(i, m.makeScale(wide, Math.max(0.01, high[i]! * (1 - beside)), wide).setPosition(t.x, t.y, t.z));
    }
    shafts.instanceMatrix.needsUpdate = true;
  };
  const label = (i: number, cls = ""): Pin => {
    const b = all[i]!;
    const over = scene.over[b.id];
    const near = scene.at === b.id;
    const at = tops[i]!.clone();
    at.y += near ? (b.long > 200 ? 46 : 14) : over ? high[i]! * 0.7 : 40;
    return {
      at,
      html: `<b>${b.name.replaceAll("&", "&amp;")}</b><i>${over ? `${over.toLocaleString("en-US")} lb over` : "clear"}</i>`,
      cls: `${over ? "no" : "go"} ${cls}`,
    };
  };
  const plain = (i: number) => /[a-z]/.test(all[i]!.name) && !/^(Ramp|Route|I-|Hov)/.test(all[i]!.name);
  const pins = () => {
    const chosen = scene.at ? [index.get(scene.at)!] : [];
    if (hovered >= 0 && !chosen.includes(hovered)) chosen.push(hovered);
    if (!scene.at) {
      const long = Object.keys(scene.over).map((id) => index.get(id)!).filter(plain).sort((a, b) => all[b]!.long - all[a]!.long);
      // Two decks of one crossing share a label.
      const names = new Set(chosen.map((i) => all[i]!.name));
      for (const i of long.slice(0, 6)) if (!names.has(all[i]!.name) && names.add(all[i]!.name)) chosen.push(i);
    }
    r.pins(chosen.map((i) => label(i, scene.at === all[i]!.id || i === hovered ? "at" : "")));
  };
  const rated = tops.slice(0, n);
  r.pick(() => rated, 26, (i) => choose({ at: scene.at === all[i]!.id ? "" : all[i]!.id }), (i) => {
    hovered = i;
    pins();
  });

  r.always((s) => {
    pgh.flow(s);
    sky.drift(s);
    flow.step(s);
    drive(s);
  });
  const whole = pgh.at(4200, 2900);
  r.go(home(), true);
  cast(whole, 2700);
  paint();
  await r.start();

  const FLIGHT = 2600;
  /** Lets go of what was made finer round the last place. */
  let leave: (() => void) | undefined;
  let trip = 0;
  const visit = async (from: string) => {
    // One that a newer trip cuts short is finished first, so that nothing is left half done.
    unfinished();
    const mine = ++trip;
    const i = index.get(scene.at);
    const to = i === undefined ? undefined : visitOf(i);
    const view = to && { eye: spot(to.look).sub(zero), at: to.look.at.clone().sub(zero) };
    const was = beside;
    r.move("beside", 600, (t) => {
      beside = mix(was, to ? 1 : 0, smooth(t));
      paint();
    });
    /** Puts the truck and the cars where the camera goes. */
    const settle = () => {
      mixer.group.visible = !!to;
      route = to?.route;
      if (!to) {
        flow.hold(-1, false);
        return flow.near(0, 0, 0, r.still);
      }
      gone = to.route.long * (to.route.waits || r.still ? 0.4 : 0.3);
      flow.hold(first + i!, to.route.back);
      flow.near(to.look.at.x - zero.x, zero.z - to.look.at.z, 1100, r.still);
      drive(0);
      undo.push(pgh.open(view!));
    };
    // Seen from over the city a truck is less than a dot, so it can be there at once. From beside another bridge it waits
    // until that one is out of view.
    const at = { settle: !from ? 0 : to ? 0.45 : 0.6, shade: to ? 0.45 : 0.3, leave: 0.7 };
    const old = leave;
    const undo: (() => void)[] = [];
    leave = () => {
      for (const back of undo.splice(0)) back();
    };
    const jobs: [number, () => void][] = [
      [at.settle, settle],
      [at.shade, () => (to ? shade(to.look.at, clamp(all[i!]!.long * 0.6, 170, 340)) : shade(whole, 2700))],
      [at.leave, () => old?.()],
    ];
    r.go(to?.look ?? home(), false, FLIGHT);
    unfinished = () => {
      for (const [, job] of jobs.splice(0)) job();
    };
    r.move("trip", FLIGHT, (t) => {
      for (let k = 0; k < jobs.length; k++) if (t >= jobs[k]![0]) jobs.splice(k--, 1)[0]![1]();
    });
    if (!to) return;
    // A phone's painting of the ground has half the dots to a side, so it covers half as much.
    const done = await pgh.close(to.look.at.x - zero.x, zero.z - to.look.at.z, light ? 330 : 620, view);
    if (mine !== trip) return done();
    undo.push(done);
    r.poke();
  };
  let unfinished = () => {};

  return {
    update(next: Scene) {
      const held = !!scene.over[next.at] !== !!next.over[next.at];
      const moved = next.at !== scene.at || (held && !!next.at);
      const was = scene.at;
      scene = next;
      if (moved) void visit(was);
      const from = [now.slice(), high.slice()];
      const to = record.bridges.map((b) => (scene.over[b.id] ? 1 : 0));
      const tall = record.bridges.map((b) => (scene.over[b.id] ? 90 + Math.min(300, scene.over[b.id]! / 110) : 0));
      r.move("verdicts", 520, (t) => {
        for (let k = 0; k < n; k++) {
          now[k] = mix(from[0]![k]!, to[k]!, smooth(t));
          high[k] = mix(from[1]![k]!, tall[k]!, 1 - (1 - t) ** 3);
        }
        paint();
        if (t === 1) pins();
      });
    },
  };
}
