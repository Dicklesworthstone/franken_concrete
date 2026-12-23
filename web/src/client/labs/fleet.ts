/**
 * A day of dispatch over San Antonio (`gym play --ground san-antonio`), from the first truck out at half past five until
 * the last one is home. Where a truck is follows from the times in the engine's log and from the streets it takes; the
 * sun stands where it would on a day in October.
 *
 * The scene has a clock of its own, and tells the page what it says. A minute that it has told ends in a half, so that a
 * whole one is always the reader's.
 */
import * as THREE from "three";
import type { Data, State } from "../../figures/fleet";
import { sunAt } from "../../models/light";
import { mixerParts } from "../../models/mixer";
import type { MixerPose } from "../../models/mixer";
import { plantInSteps } from "../../models/plant";
import { slowly } from "../../models/slowly";
import { records } from "../../records";
import { DAWN, DUSK, ends, type Fleet } from "../../scenarios/fleet";
import { columns } from "./country-marks";
import { poursOf, siteAt, stayAt, staysOf, type Site, type Stay } from "./fleet-day";
import { M, makeLand, photo } from "./fleet-land";
import { EMPTY, frame, FULL, herd, pools, route, slabOf, smallMixer, stamps, trails, YARD, yard } from "./fleet-marks";
import { along, meets, shortest, unpack, way, type Tree, type Way } from "./fleet-net";
import { type Convoy, convoy, UNDER } from "./plant-trucks";
import { clamp, type Lab, type Look, mix, type Pin, room, smooth, V, type Stage } from "./stage";

type Scene = State & Data;
/** How far the camera is from what it looks at, how many times their size trucks and buildings are drawn, and how many
 * seconds of the day pass in one. */
const LOOKS = {
  city: { from: 640, truck: 62, place: 19, pace: 480 },
  plant: { from: 3.3, truck: 1, place: 1, pace: 40 },
  truck: { from: 5.2, truck: 6.5, place: 6.5, pace: 24 },
} as const;
const HALF_YARD = 0.5 * 0.7646;
const deg = Math.PI / 180;

/** Where a truck is and which way it faces, in map units, and how many times its size it is drawn. */
interface Pose {
  x: number;
  y: number;
  z: number;
  dx: number;
  dz: number;
  k: number;
}
const pose = (): Pose => ({ x: 0, y: 0, z: 0, dx: 0, dz: 1, k: 1 });
const driving = (s: Stay) => s.phase === "out" || s.phase === "home";

/** An address as people write it. */
const street = (all: string) => all.split(" ").map((w) => (/^(ST|HWY)$/.test(w) || w.length > 2 ? w[0] + w.slice(1).toLowerCase() : w)).join(" ");
const time = (second: number) => `${String(Math.floor(second / 3600)).padStart(2, "0")}:${String(Math.floor(second / 60) % 60).padStart(2, "0")}`;
const yards = (halves: number) => (halves / 2).toFixed(1).replace(".0", "");

export default async function (stage: Stage, choose: (values: Record<string, unknown>) => void, tell: (now: Record<string, unknown>) => void): Promise<Lab> {
  const r = room(stage, { fov: 28, sway: 1.2, rise: [12, 84], offset: (narrow) => (narrow ? [0, 0.02] : [0.004, 0.03]), exposure: 1.12, zoom: [0.22, 1.25], depth: 1600 });
  const light = r.detail === "light";
  const [town, above_] = await Promise.all([records.load("san-antonio"), photo(light ? "san-antonio-small" : "san-antonio")]);
  const net = await slowly(unpack(town));
  const land = await slowly(makeLand(town, net, above_, light));
  const joints = meets(net);
  const trees: Tree[] = [];
  for (const [node] of town.plants) trees.push(await slowly(shortest(net, joints, node)));
  const sun = new THREE.DirectionalLight("#fff", 1);
  const air = new THREE.HemisphereLight("#9db8e6", "#4a3c2c", 1);
  r.scene.add(land.group, sun, air);

  /* ---------- Ways ---------- */
  const doors = new Map(town.homes.map((h) => [`${h[2]},${h[3]}`, h]));
  const ways = new Map<string, Way>();
  let day: Fleet;
  const wayOf = (plant: number, order: number): Way => {
    const [x, y] = day.orders[order]!;
    const name = `${plant} ${x},${y}`;
    let w = ways.get(name);
    if (!w) ways.set(name, (w = way(net, trees[plant]!, town.plants[plant]!, doors.get(`${x},${y}`)!)));
    return w;
  };

  /* ---------- Places ---------- */
  /** A plant or a site: its middle, the height it stands on, and which way it faces: to the street. */
  interface Place {
    x: number;
    y: number;
    z: number;
    turn: number;
  }
  const place = ([node, , x, y]: (typeof town.plants)[number]): Place => {
    const [px, pz] = [land.X(x), land.Z(y)];
    return { x: px, y: land.at(px, pz), z: pz, turn: Math.atan2(land.X(net.x[node]!) - px, land.Z(net.y[node]!) - pz) };
  };
  const plants = town.plants.map(place);
  const tops = plants.map((p) => p.y);
  let sites: Place[] = [];
  let slabs: [number, number][] = [];
  /** How many times their size trucks on the road and what stands still are drawn now. */
  const size = { truck: 0, place: 0 };
  const put = (p: Place, top: number, x: number, z: number, turn: number, out: Pose) => {
    const [s, c, u] = [Math.sin(p.turn), Math.cos(p.turn), size.place * M];
    out.x = p.x + (x * c + z * s) * u;
    out.z = p.z + (z * c - x * s) * u;
    out.y = top;
    out.dx = Math.sin(p.turn + turn);
    out.dz = Math.cos(p.turn + turn);
    out.k = size.place;
    return out;
  };
  const stand = (s: Stay, out: Pose): Pose => {
    if (s.phase === "wait" || s.phase === "pour" || s.phase === "wash") {
      const [p, [, long]] = [sites[s.order]!, slabs[s.order]!];
      const x = s.phase === "pour" ? 0 : (s.phase === "wait" ? 1 : -1) * 6 * (s.slot + 1);
      return put(p, p.y + 0.004 * size.place, x, long / 2 + (s.phase === "pour" ? 7 : 12), 0, out);
    }
    const [p, top] = [plants[s.plant]!, tops[s.plant]!];
    if (s.phase === "chute") return put(p, top, 0, UNDER, 0, out);
    if (s.phase === "line") return put(p, top, 0, UNDER - 13 * (s.slot + 1), 0, out);
    if (s.phase === "rack") return put(p, top, 7 - 5 * (s.slot % 6), 23 + 11 * Math.floor(s.slot / 6), 0, out);
    const i = s.slot % (YARD.bays * YARD.rows.length);
    return put(p, top, YARD.first + (i % YARD.bays) * YARD.bay, YARD.rows[Math.floor(i / YARD.bays)]!, Math.PI, out);
  };
  /** From one pose to another along a curve that starts and ends the way the truck faces. */
  const swing = (a: Pose, b: Pose, t: number, out: Pose) => {
    const pull = Math.max(Math.hypot(b.x - a.x, b.z - a.z), 12 * size.place * M) * 1.15;
    const [t2, t3] = [t * t, t * t * t];
    const [h0, h1, h2, h3] = [2 * t3 - 3 * t2 + 1, t3 - 2 * t2 + t, 3 * t2 - 2 * t3, t3 - t2];
    const [g0, g1, g2, g3] = [6 * t2 - 6 * t, 3 * t2 - 4 * t + 1, 6 * t - 6 * t2, 3 * t2 - 2 * t];
    const [vx, vz] = [g0 * a.x + g1 * a.dx * pull + g2 * b.x + g3 * b.dx * pull, g0 * a.z + g1 * a.dz * pull + g2 * b.z + g3 * b.dz * pull];
    const v = Math.hypot(vx, vz);
    const [x, z] = [h0 * a.x + h1 * a.dx * pull + h2 * b.x + h3 * b.dx * pull, h0 * a.z + h1 * a.dz * pull + h2 * b.z + h3 * b.dz * pull];
    const [dx, dz] = v > 1e-6 ? [vx / v, vz / v] : [b.dx, b.dz];
    out.y = mix(a.y, b.y, t);
    out.k = mix(a.k, b.k, t);
    [out.x, out.z, out.dx, out.dz] = [x, z, dx, dz];
    return out;
  };
  const spot = { x: 0, y: 0, dx: 0, dy: 0 };
  /** On the road, `share` of the drive's time in, on the right-hand side. */
  const onRoad = (w: Way, share: number, home: boolean, out: Pose) => {
    along(w, home ? 1 - share : share, spot);
    const s = home ? -1 : 1;
    [out.dx, out.dz] = [spot.dx * s, -spot.dy * s];
    const aside = 1.9 * size.truck * M;
    [out.x, out.z] = [land.X(spot.x) - out.dz * aside, land.Z(spot.y) + out.dx * aside];
    out.y = land.at(out.x, out.z) + 0.02;
    out.k = size.truck;
    return out;
  };
  const [a, b] = [pose(), pose()];
  const locate = (stays: Stay[], i: number, second: number, out: Pose): Pose => {
    const s = stays[i]!;
    const [before, after] = [stays[i - 1], stays[i + 1]];
    if (driving(s)) {
      const w = wayOf(s.plant, s.order);
      const share = clamp((second - s.from) / (s.to - s.from));
      // Out of the yard and in at the gate, over the size that these are drawn.
      const reach = Math.min(0.42, (75 * size.place) / w.long);
      if (share < reach && before) return swing(stand(before, a), onRoad(w, reach, s.phase === "home", b), share / reach, out);
      if (share > 1 - reach && after) return swing(onRoad(w, 1 - reach, s.phase === "home", a), stand(after, b), (share - 1 + reach) / reach, out);
      return onRoad(w, share, s.phase === "home", out);
    }
    const over = (second - s.from) / Math.min(70, (s.to - s.from) * 0.4);
    if (before && !driving(before) && over < 1) return swing(stand(before, a), stand(s, b), smooth(clamp(over)), out);
    return stand(s, out);
  };

  /* ---------- What is drawn ---------- */
  const metal = new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.6, metalness: 0.05 });
  const stone = new THREE.MeshStandardMaterial({ roughness: 0.92 });
  const trucks = town.plants.length * 12;
  const small = herd(smallMixer(), metal, trucks);
  const yards_ = herd(yard(), new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.95 }), plants.length);
  const model = await slowly(plantInSteps({ detail: "light", bare: true, noWash: true }));
  const works = stamps(model.group, plants.length);
  const most = 48;
  const forms = herd(new THREE.BoxGeometry(1, 1, 1).translate(0, -0.5, 0), new THREE.MeshStandardMaterial({ color: "#6d5636", roughness: 0.95 }), most);
  const poured = herd(new THREE.BoxGeometry(1, 1, 1).translate(0, -0.5, 0), stone, most, true);
  const edges = herd(frame(0.055), new THREE.MeshBasicMaterial({ transparent: true, opacity: 0.95, depthWrite: false }), most + plants.length, true);
  edges.mesh.renderOrder = 3;
  const lamps = pools(trucks * 2 + most + plants.length);
  const tails = trails(trucks, light ? 12 : 20);
  const road = route(1600);
  r.scene.add(yards_.mesh, works.group, small.mesh, forms.mesh, poured.mesh, edges.mesh, lamps.mesh, tails.mesh, road.mesh);
  let bars: ReturnType<typeof columns> | undefined;
  /** Mixers with all their parts, for the few that are near enough to see them. */
  let real: Convoy | undefined;
  const REAL = light ? 3 : 8;

  /* ---------- The day ---------- */
  let scene: Scene | undefined;
  let all: Stay[][] = [];
  let pours: ReturnType<typeof poursOf> = [];
  let state: Site[] = [];
  let [second, playing, end] = [DAWN * 60, false, DUSK * 60];
  /** The plant or the truck that the camera is at, and the one under the pointer: plants first, then sites, then trucks. */
  let [subject, pointed] = [0, -1];
  const poses = Array.from({ length: trucks }, pose);
  const now: number[] = [];
  const open = (next: Fleet) => {
    day = next;
    all = staysOf(day);
    pours = poursOf(day);
    end = ends(day) + 600;
    sites = day.orders.map(([x, y]) => place(doors.get(`${x},${y}`)!));
    slabs = day.orders.map(([, , v]) => slabOf(v));
    if (bars) {
      r.scene.remove(bars.mesh);
      bars.mesh.geometry.dispose();
      bars.mesh.dispose();
    }
    bars = columns(sites.map((s) => V(s.x, s.y, s.z)));
    r.scene.add(bars.mesh);
    road.uniforms.uShow.value = 0;
    laid = "";
  };
  let laid = "";

  const [matrix, turn, scale, at] = [new THREE.Matrix4(), new THREE.Quaternion(), V(1, 1, 1), V(0, 0, 0)];
  const [forward, side, up] = [V(0, 0, 1), V(1, 0, 0), V(0, 1, 0)];
  const upright = V(0, 1, 0);
  const tone = new THREE.Color();
  const [go, wait, done, faint, white, wet, dry] = ["#2ee6c0", "#ff4a2e", "#8fb7b0", "#4d5a66", "#ffe9c8", "#7c817f", "#c4c6c1"].map((c) => new THREE.Color(c)) as [THREE.Color, THREE.Color, THREE.Color, THREE.Color, THREE.Color, THREE.Color, THREE.Color];
  const line = new Float32Array(tails.steps * 3);
  const past = pose();
  const eye = V(0, 0, 0);
  const near: [number, number][] = [];
  let [drum, pulse, drawnAt, course] = [0, 0, 0, 0];
  /** Puts a truck's own axes in the world: along where it faces, tipped with the ground under it. */
  const stood = (p: Pose, onRoads: boolean) => {
    const u = p.k * M;
    const half = 3.2 * u;
    const rise = onRoads ? (land.at(p.x + p.dx * half, p.z + p.dz * half) - land.at(p.x - p.dx * half, p.z - p.dz * half)) / (2 * half) : 0;
    forward.set(p.dx, rise, p.dz).normalize();
    side.set(p.dz, 0, -p.dx);
    up.crossVectors(forward, side);
    return matrix.makeBasis(side.multiplyScalar(u), up.multiplyScalar(u), forward.multiplyScalar(u)).setPosition(p.x, p.y, p.z);
  };
  const spun = (p: Place, y: number, x: number, z: number, w: number, h: number, l: number) => {
    const [s, c, u] = [Math.sin(p.turn), Math.cos(p.turn), size.place * M];
    turn.setFromAxisAngle(upright, p.turn);
    return matrix.compose(at.set(p.x + (x * c + z * s) * u, y, p.z + (z * c - x * s) * u), turn, scale.set(w * u, h * u, l * u));
  };

  /** Everything as it is at this second. */
  const show = (s: number) => {
    if (!scene || !bars) return;
    const { look } = scene;
    // Sizes follow the camera, and glide when it goes from one look to another.
    const from = drawnAt || LOOKS[look].from * (r.narrow() ? 1.4 : 1);
    const want = LOOKS[look];
    const k = (from / want.from) ** (look === "city" ? 0.72 : 0.6);
    const soft = size.truck && s ? 1 - Math.exp(-s * 4.5) : 1;
    size.truck = size.truck ? size.truck * ((want.truck * k) / size.truck) ** soft : want.truck * k;
    size.place = size.place ? size.place * ((want.place * k) / size.place) ** soft : want.place * k;
    land.from(from);
    const sky = sunAt(new Date(Date.UTC(2026, 9, 15, 5) + second * 1000), 29.45, -98.5);
    land.light(sky.elevation, sky.azimuth);
    const { night } = land;
    sun.position.copy(land.sunward).multiplyScalar(100);
    sun.color.copy(land.beam);
    sun.intensity = 1.05;
    air.intensity = mix(1.5, 0.5, night);
    pulse += s;
    const beat = 0.5 + 0.5 * Math.sin(pulse * 5);

    /* Plants. */
    const loading = new Set<number>();
    all.forEach((stays, i) => {
      const n = (now[i] = stayAt(stays, second));
      if (stays[n]!.phase === "chute") loading.add(stays[n]!.plant);
    });
    const u = size.place * M;
    plants.forEach((p, i) => {
      // Its concrete lies level, as high as the highest ground under it.
      let top = p.y;
      for (const [x, z] of [[YARD.west, YARD.south], [YARD.east, YARD.south], [YARD.west, YARD.north], [YARD.east, YARD.north], [6, YARD.north], [6, YARD.south]] as const) {
        put(p, 0, x, z, 0, past);
        top = Math.max(top, land.at(past.x, past.z));
      }
      tops[i] = top + 0.3 * u;
      yards_.put(spun(p, tops[i]!, 0, 0, 1, 1, 1));
      works.set(i, matrix);
      const [mx, mz] = [(YARD.west + YARD.east) / 2, (YARD.south + YARD.north) / 2];
      const down = day.stops.some(([plant, a, b]) => plant === i && second >= a && second < b);
      tone.copy(down ? wait : loading.has(i) ? go : faint).multiplyScalar(down ? 0.6 + 0.8 * beat : loading.has(i) ? 1.1 : 0.8);
      edges.put(spun(p, tops[i]! + 0.1 * u, mx, mz, (YARD.east - YARD.west) / 2 + 2, 1, (YARD.north - YARD.south) / 2 + 2), tone);
      put(p, tops[i]!, 0, 6, 0, past);
      lamps.put(past.x, past.y + 0.15 * u, past.z, 0, 58 * u, 58 * u, false, white, 0.55 * night);
    });

    /* Sites. */
    state = day.orders.map((_, i) => siteAt(day, pours, i, second));
    bars.scale(0.0056 * size.place);
    (bars.mesh.material as THREE.ShaderMaterial).uniforms.uWide!.value = 0.042 * size.place;
    state.forEach((s, i) => {
      const p = sites[i]!;
      const [w, l] = slabs[i]!;
      const shown = s.known && !s.off;
      const full = s.poured >= s.ordered;
      const started = second >= day.orders[i]![3];
      bars!.high[i] = shown ? s.ordered / 2 : 0;
      bars!.low[i] = shown ? s.poured / 2 : 0;
      bars!.lit[i] = shown ? (full ? 0.45 : started ? 1 : 0.18) : 0;
      bars!.bad[i] = clamp(s.idle / 900);
      put(p, p.y, -(w / 2 + 5), 0, 0, past);
      bars!.mesh.setMatrixAt(i, matrix.makeTranslation(past.x, p.y, past.z));
      if (!shown) return;
      const share = clamp(s.poured / s.ordered);
      forms.put(spun(p, p.y + 0.5 * u, 0, 0, w + 1.4, 12, l + 1.4));
      // Placed from the far end back towards the truck.
      if (share > 0) poured.put(spun(p, p.y + 0.62 * u, 0, (-l * (1 - share)) / 2, w, 2, l * share), tone.lerpColors(wet, dry, full ? 1 : 0.25));
      tone.copy(s.idle ? wait : s.pouring ? go : full ? done : faint).multiplyScalar(s.idle ? 0.5 + beat : s.pouring ? 1.2 : 0.7);
      edges.put(spun(p, p.y + 0.66 * u, 0, 0, w / 2 + 2.4, 1, l / 2 + 2.4), tone);
      if (s.pouring || s.idle) lamps.put(p.x, p.y + 0.2 * u, p.z, 0, 45 * u, 45 * u, false, s.idle ? wait : go, s.idle ? 0.3 + 0.35 * beat : 0.34);
    });
    bars.mesh.instanceMatrix.needsUpdate = true;
    bars.changed();

    /* Trucks. */
    eye.copy(r.camera.position);
    const tall = r.camera.projectionMatrix.elements[5]! * stage.canvas.height * 0.5;
    near.length = 0;
    const step = 20 * (size.truck / 62) * (20 / tails.steps);
    all.forEach((stays, i) => {
      const [n, p] = [now[i]!, poses[i]!];
      const s = stays[n]!;
      locate(stays, n, second, p);
      if (real && look !== "city") {
        const px = (8.4 * p.k * M * tall) / Math.max(0.01, Math.hypot(p.x - eye.x, p.y - eye.y, p.z - eye.z));
        if (px > 34) near.push([-px, i]);
      }
      if (!driving(s)) return;
      const color = s.load[0] ? FULL : EMPTY;
      const [t, ku] = [Math.atan2(p.dx, p.dz), p.k * M];
      lamps.put(p.x + p.dx * 14 * ku, p.y + 0.02, p.z + p.dz * 14 * ku, t, 6 * ku, 11 * ku, true, white, 1.1 * night);
      // From up close a truck is seen by its own paint.
      if (look !== "city") return;
      for (let j = 0; j < tails.steps; j++) {
        locate(stays, n, Math.max(s.from, second - j * step), past);
        line[j * 3] = past.x;
        line[j * 3 + 1] = past.y + 0.35 * past.k * M;
        line[j * 3 + 2] = past.z;
      }
      tails.put(line, 1.25 * ku, color, 1.15);
      lamps.put(p.x, p.y + 0.02, p.z, t, 8 * ku, 8 * ku, false, color, 0.5);
    });
    near.sort((x, y) => x[0] - y[0]).splice(REAL);
    const close = new Set(near.map(([, i]) => i));
    drum += s * 0.9;
    all.forEach((stays, i) => {
      const [p, s] = [poses[i]!, stays[now[i]!]!];
      const m = stood(p, driving(s));
      if (close.has(i)) real!.put(m, poseOf(s, i));
      else small.put(m);
    });
    real?.shown();
    for (const layer of [small, yards_, forms, poured, edges, lamps, tails]) layer.shown();

    /* The way of the truck that the camera follows. */
    const own = look === "truck" ? all[subject]?.[now[subject]!] : undefined;
    road.uniforms.uShow.value = own && driving(own) ? 1 : 0;
    if (own && driving(own)) {
      const w = wayOf(own.plant, own.order);
      const home = own.phase === "home";
      const name = `${own.phase} ${own.plant} ${own.order}`;
      if (name !== laid) {
        laid = name;
        const bends = Array.from(w.x, (x, q) => ({ x: land.X(x), z: land.Z(w.y[q]!), y: 0, share: home ? 1 - w.t[q]! : w.t[q]! }));
        for (const q of bends) q.y = land.at(q.x, q.z) + 0.03;
        road.lay(bends);
      }
      road.uniforms.uTint.value.copy(own.load[0] ? FULL : EMPTY);
      road.uniforms.uWide.value = 0.55 * size.truck * M;
      road.uniforms.uDone.value = clamp((second - own.from) / (own.to - own.from));
    }
  };
  const shape: Partial<MixerPose> = {};
  /** What a mixer's own parts do in each phase. */
  const poseOf = (s: Stay, i: number): Partial<MixerPose> => {
    const share = clamp((second - s.from) / (s.to - s.from || 1));
    const load = mix(s.load[0], s.load[1], share) * HALF_YARD;
    const pouring = s.phase === "pour";
    // A loaded drum turns slowly to keep the concrete alive, faster while it is filled, and backwards to let it out.
    shape.drum = (pouring ? -2.2 : s.phase === "chute" ? 2.6 : load > 0 ? 1 : 0) * drum + i;
    shape.load = load;
    shape.distance = driving(s) ? (wayOf(s.plant, s.order).long * share) / Math.max(1, size.truck) : 0;
    // The lifting axle comes down to carry the load.
    shape.pusher = load > 4 ? 0 : 1;
    shape.lights = land.night > 0.25;
    shape.swing = pouring ? 0.42 * Math.sin(drum * 0.7) : 0;
    shape.slope = (pouring ? 21 : 2) * deg;
    shape.fold = shape.extensions = pouring ? 1 : 0;
    return shape;
  };

  /* ---------- Where to look from ---------- */
  const middle = V(land.X(-2600), land.at(land.X(-2600), land.Z(-1200)), land.Z(-1200));
  /** The plant with most going on, or the loaded truck that has farthest to go. */
  const best = (look: Scene["look"]) => {
    const busy = all.map((stays) => stays[stayAt(stays, second)]!);
    if (look === "plant") {
      const count = plants.map((_, p) => busy.filter((s) => s.plant === p && /line|chute|rack/.test(s.phase)).length);
      return count.indexOf(Math.max(...count));
    }
    const left = busy.map((s) => (s.phase === "out" ? s.to - second : -1));
    return left.indexOf(Math.max(...left));
  };
  const viewOf = (s: Scene): Look | (() => Look) => {
    const wide = r.narrow() ? 1.42 : 1;
    if (s.look === "city") return { at: middle, distance: LOOKS.city.from * wide, turn: -8, rise: r.narrow() ? 58 : 47 };
    if (s.look === "plant") {
      const p = plants[subject]!;
      const u = LOOKS.plant.place * M;
      const [sin, cos] = [Math.sin(p.turn), Math.cos(p.turn)];
      return { at: V(p.x + (6 * cos) * u, tops[subject]! + 3 * u, p.z - (6 * sin) * u), distance: LOOKS.plant.from * (r.narrow() ? 1.25 : 1), turn: p.turn / deg + 38, rise: 27 };
    }
    return () => {
      const p = poses[subject]!;
      const u = p.k * M;
      return { at: V(p.x + p.dx * 4 * u, p.y + 1.6 * u, p.z + p.dz * 4 * u), distance: LOOKS.truck.from * (r.narrow() ? 1.3 : 1), turn: course / deg, rise: 24 };
    };
  };
  /** The photograph round the plant that the camera is at. It is fetched when somebody goes there, and fades in. */
  const rounds = new Map<number, Promise<THREE.Texture>>();
  let [there, shown] = [-1, 0];
  const visit = (s: number) => {
    const at = scene?.look === "plant" ? subject : -1;
    if (at >= 0 && !rounds.has(at)) {
      const got = photo(`san-antonio-${at}`);
      rounds.set(at, got);
      // Without it the map's own photograph stays.
      got.then((picture) => r.renderer.initTexture(picture)).then(() => r.poke(), () => rounds.delete(at));
    }
    const leaving = there !== at || drawnAt > 40;
    shown = clamp(shown + (leaving ? -s * 1.6 : s * 1.1));
    if (there !== at && shown === 0 && at >= 0) {
      void rounds.get(at)?.then((picture) => {
        if (subject !== at || shown > 0) return;
        land.near(picture, plants[at]!.x, plants[at]!.z);
        there = at;
      }, () => {});
    }
    land.fade(smooth(shown));
  };
  /** Behind the truck and to one side. It comes round after it when the truck turns. */
  const steer = (s: number) => {
    const p = poses[subject];
    if (scene?.look !== "truck" || !p) return;
    const wanted = Math.atan2(p.dx, p.dz) + Math.PI - 0.95;
    const off = Math.atan2(Math.sin(wanted - course), Math.cos(wanted - course));
    course += off * (s ? 1 - Math.exp(-s * 0.7) : 1);
  };

  /* ---------- Labels ---------- */
  const over = V(0, 0, 0);
  const above = V(0, 0, 0);
  const names = town.roads.map(([name, x, y]) => ({ at: V(land.X(x), land.at(land.X(x), land.Z(y)) + 1, land.Z(y)), html: name, cls: "road" }));
  const said = (i: number): Pin | undefined => {
    if (i < plants.length) {
      const p = plants[i]!;
      const here = all.map((stays, t) => stays[now[t]!]!).filter((s) => s.plant === i && !driving(s) && !/wait|pour|wash/.test(s.phase));
      const under = here.find((s) => s.phase === "chute");
      const what = under ? `loading ${yards(under.load[1])} yd³` : `${here.length} trucks in`;
      return { at: over.set(p.x, tops[i]! + 17 * size.place * M, p.z).clone(), html: `<b>${street(town.names[i]!)}</b><i>${what}</i>`, cls: under ? "go" : "" };
    }
    if (i < plants.length + sites.length) {
      const [q, s] = [i - plants.length, state[i - plants.length]!];
      if (!s.known || s.off) return;
      const p = sites[q]!;
      const what = s.idle ? `crew waiting ${Math.round(s.idle / 60)} min` : s.poured >= s.ordered ? `${yards(s.ordered)} yd³ placed` : s.poured ? `${yards(Math.floor(s.poured))} of ${yards(s.ordered)} yd³` : `${yards(s.ordered)} yd³ from ${time(day.orders[q]![3])}`;
      return { at: V(p.x, p.y + (s.ordered / 2) * 0.0056 * size.place + 0.4 * size.place * M, p.z), html: `<b>Site ${q + 1}</b><i>${what}</i>`, cls: s.idle ? "no" : s.pouring ? "go" : "" };
    }
    const q = i - plants.length - sites.length;
    const s = all[q]?.[now[q]!];
    if (!s) return;
    const p = poses[q]!;
    const min = (v: number) => `${Math.max(1, Math.round(v / 60))} min`;
    const load = `${yards(s.load[0])} yd³`;
    const what = {
      yard: "in the yard",
      dump: "emptying its drum",
      line: "waiting for the chute",
      chute: `loading ${yards(s.load[1])} yd³`,
      rack: `${load}, slump check`,
      out: `${load} to site ${s.order + 1}, there in ${min(s.to - second)}`,
      wait: `${load}, waiting to pour`,
      pour: `pouring ${load}`,
      wash: "washing out",
      home: s.load[0] ? `${load} refused, going back` : `empty, back in ${min(s.to - second)}`,
    }[s.phase];
    return { at: above.set(p.x, p.y + 4.6 * p.k * M, p.z), html: `<b>Truck ${q + 1}</b><i>${what}</i>`, cls: s.load[0] ? "go" : "" };
  };
  const pins = () => {
    if (!scene) return;
    const list: Pin[] = [];
    if (pointed >= 0) {
      const p = said(pointed);
      if (p) list.push({ ...p, cls: `${p.cls} at` });
    }
    if (scene.look === "city") {
      const worst = state.reduce((m, s, i) => (s.idle > (state[m]?.idle ?? 240) ? i : m), -1);
      if (worst >= 0) list.push(said(plants.length + worst)!);
      if (!r.narrow()) plants.forEach((_, i) => pointed !== i && list.push(said(i)!));
      list.push(...names.slice(0, r.narrow() ? 5 : 8));
    } else list.push(...[said(scene.look === "plant" ? subject : plants.length + sites.length + subject)].filter((p) => p !== undefined));
    r.pins(list);
  };

  /* ---------- Hands ---------- */
  const spots: THREE.Vector3[] = [];
  const none = V(0, 1e6, 0);
  r.pick(
    () => {
      spots.length = 0;
      plants.forEach((p, i) => spots.push(V(p.x, tops[i]! + 4 * size.place * M, p.z)));
      sites.forEach((p, i) => spots.push(state[i]?.known && !state[i]!.off ? V(p.x, p.y, p.z) : none));
      // Trucks that stand in a yard don't get in the way of picking the plant.
      poses.forEach((p, i) => spots.push(all[i] && (driving(all[i]![now[i]!]!) || scene?.look !== "city") ? V(p.x, p.y, p.z) : none));
      return spots;
    },
    24,
    (i) => {
      const t = i - plants.length - sites.length;
      if (i < plants.length) choose({ look: "plant", pick: `plant ${i}` });
      else if (t >= 0) choose({ look: "truck", pick: `truck ${t}` });
    },
    (i) => {
      pointed = i;
      pins();
    },
  );

  let [since, told] = [0, -1];
  r.always((s) => {
    if (!scene) return;
    if (playing) {
      const own = scene.look === "truck" ? all[subject]?.[now[subject]!] : undefined;
      // Following a truck, the time it stands still goes by faster.
      const pace = LOOKS[scene.look].pace * (own && !driving(own) ? 5 : 1);
      second = Math.min(end, second + s * pace);
      if (second >= end) playing = false;
      const minute = Math.floor(second / 60);
      if (minute !== told || !playing) tell({ at: (told = minute) + 0.5, play: playing });
    }
    steer(s);
    drawnAt = r.camera.near * 40;
    visit(s);
    show(s);
    since += s;
    if (since > 0.2) {
      since = 0;
      pins();
    }
  });

  const update = (next: Scene) => {
    const was = scene;
    scene = next;
    if (!was || was.day !== next.day) open(next.day);
    // Only a whole minute comes from the reader.
    if (!was || (Number.isInteger(next.at) && next.at !== was.at)) second = clamp(next.at, DAWN, DUSK) * 60;
    if (next.play && !playing && second >= end) second = DAWN * 60;
    playing = next.play && !r.still;
    if (r.still && next.play) tell({ play: false });
    const moved = !was || was.look !== next.look || was.pick !== next.pick;
    const [kind, number] = next.pick.split(" ");
    if (moved && next.look !== "city") subject = kind === next.look ? Number(number) : Math.max(0, best(next.look));
    // Twice, since the camera wants to know where the truck is before there is a picture.
    show(0);
    if (moved) {
      if (!was || was.look !== "truck") steer(0);
      r.go(viewOf(next), !was, next.look === "city" || was?.look === "city" ? 2600 : 1600);
    }
    pins();
    r.poke();
  };

  r.go(viewOf({ look: "city" } as Scene), true);
  land.light(40, 140);
  land.from(LOOKS.city.from);
  bars = columns([V(0, -90, 0)]);
  r.scene.add(bars.mesh);
  await r.start();
  // The large mixers are only seen up close, so they are built once the map is up.
  void slowly(mixerParts({ detail: light ? "light" : "near" })).then(async (mixer) => {
    const made = convoy(mixer, REAL);
    await r.prepare(made.group);
    r.scene.add(made.group);
    real = made;
  });
  return { update };
}
