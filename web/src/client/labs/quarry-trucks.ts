/**
 * The haul trucks of the quarry on their round: empty up the ramps, a turn in reverse to the broken rock, the load, full
 * down again, and in reverse to the crusher. The rear axle follows the way, as it does on a truck that steers in front.
 *
 * Paces: 6.4 m/s empty uphill and 7.5 m/s full downhill, about what the 777G's charts give for 10 % of grade and 2 % of
 * rolling resistance. It takes nine buckets of 10 t to fill one, 20 s each, and 15 s to raise the body.
 */
import * as THREE from "three";
import { v3, type V3 } from "../../models/kit";
import { DIGGER, DROPS, makeDigger } from "../../models/excavator";
import { HAULER, makeHaulers } from "../../models/haul-truck";
import { CRUSHER } from "../../models/works";
import { driven, LOADED, MUCK, type Muck, onBench, RAMPS } from "./quarry";

/** Half the distance between the middles of the two lanes, m, and the radius of the turns. */
const [LANE, TURN] = [4.1, 11];
/** What a truck picks up and sheds of its pace, and how hard it takes a bend, m/s². */
const [PUSH, LEAN] = [0.6, 0.9];
/** Buckets to a load. */
const PASSES = 9;
const PACE = { up: 6.4, down: 7.5, back: 2.2, slow: 3.4 } as const;

interface Leg {
  /** Where the rear axle goes, a point every metre or two, with when it is there, s, and how fast, m/s. */
  at: V3[];
  when: number[];
  fast: number[];
  reverse: boolean;
  /** Seconds that it takes, and that it stands afterwards. */
  takes: number;
  stands: number;
  /** What happens while it stands. */
  then?: "load" | "tip";
  full: boolean;
}

/** When a truck is at each point of a way and how fast, from standstill to standstill: it slows down for bends before it is in them. */
function paced(at: V3[], pace: number): { when: number[]; fast: number[] } {
  const n = at.length - 1;
  const far = (i: number, k: number) => Math.hypot(at[k]!.x - at[i]!.x, at[k]!.z - at[i]!.z);
  const heading = (i: number, k: number) => Math.atan2(at[k]!.x - at[i]!.x, at[k]!.z - at[i]!.z);
  const fast = at.map((_, i) => {
    if (!i || i === n) return 0;
    const [a, b] = [Math.max(0, i - 3), Math.min(n, i + 3)];
    const turn = heading(i, b) - heading(a, i);
    const bend = Math.abs(Math.atan2(Math.sin(turn), Math.cos(turn))) / ((far(a, i) + far(i, b)) / 2);
    return Math.min(pace, Math.sqrt(LEAN / Math.max(bend, 1e-6)));
  });
  for (let i = 1; i <= n; i++) fast[i] = Math.min(fast[i]!, Math.sqrt(fast[i - 1]! ** 2 + 2 * PUSH * far(i - 1, i)));
  for (let i = n - 1; i >= 0; i--) fast[i] = Math.min(fast[i]!, Math.sqrt(fast[i + 1]! ** 2 + 2 * PUSH * far(i, i + 1)));
  const when = [0];
  for (let i = 1; i <= n; i++) when.push(when[i - 1]! + (2 * far(i - 1, i)) / (fast[i - 1]! + fast[i]!));
  return { when, fast };
}

/** Three trucks at work in the pit of `hill`. */
export function haulage(hill: (x: number, z: number) => number, count = 3) {
  const ground = driven(hill);
  /* ---------- The middle of the road, from the crusher up ---------- */
  const middle: V3[] = [];
  const mark = ([x, z]: readonly [number, number]) => void middle.push(v3(x, 0, z));
  // From beside the crusher over the floor, and up every ramp to its landing.
  const [sin, cos] = [Math.sin(CRUSHER.ry), Math.cos(CRUSHER.ry)];
  for (const back of [0, 20, 45]) mark([CRUSHER.x + (CRUSHER.stop + TURN) * cos - back * sin, CRUSHER.z - (CRUSHER.stop + TURN) * sin - back * cos]);
  for (const p of [[-270, -440], [-277, -470], [-263, -491]] as const) mark(p);
  let from = 0.04;
  RAMPS.forEach((r, k) => {
    const next = RAMPS[k + 1];
    const back = next?.way !== r.way;
    // A road that turns back on itself keeps to the drop below and to the face above, for as wide a bend as there is room for.
    for (const t of [from, 0.25, 0.5, 0.75, 0.9]) mark(onBench(k, r.from + r.way * t * r.long, k ? 0.56 : 0.83));
    from = back ? 0.12 : 0.04;
    if (!back) return;
    const end = r.from + r.way * r.long;
    const [a, b] = [v3(), v3()];
    [a.x, a.z] = onBench(k, end, 0.5);
    [b.x, b.z] = onBench(k + 1, end, 0.66);
    const [c, out] = [a.clone().add(b).divideScalar(2), b.clone().sub(a).divideScalar(2)];
    const on = v3(-Math.sin(end), 0, Math.cos(end)).multiplyScalar(r.way * out.length());
    for (let i = 0; i <= 6; i++) {
      const turn = (i / 6) * Math.PI;
      const p = c.clone().addScaledVector(out, -Math.cos(turn)).addScaledVector(on, Math.sin(turn));
      mark([p.x, p.z]);
    }
  });
  for (const a of [3.84, 4, 4.16, 4.32, 4.44]) mark(onBench(LOADED, a, 0.46));
  const road = new THREE.CatmullRomCurve3(middle, false, "centripetal").getSpacedPoints(520);
  // Nobody grades a road with corners in it.
  for (let pass = 0; pass < 12; pass++) for (let i = 1; i < road.length - 1; i++) road[i]!.lerp(road[i - 1]!.clone().add(road[i + 1]!).divideScalar(2), 0.5);
  const ahead = (line: V3[], i: number) => v3().subVectors(line[Math.min(line.length - 1, i + 1)]!, line[Math.max(0, i - 1)]!).setY(0).normalize();
  /** The road at `by` metres to the right of who drives up it, closing to the middle at both ends, where trucks turn. */
  const lane = (by: number) => {
    const last = road.length - 1;
    const far = road[0]!.distanceTo(road[1]!);
    return road.map((p, i) => {
      const d = ahead(road, i);
      const share = THREE.MathUtils.smoothstep(Math.min(i, last - i) * far, TURN, TURN + 34);
      return v3(p.x - d.z * by * share, 0, p.z + d.x * by * share);
    });
  };
  /** A quarter turn from `p`, which heads along `d`: `side` 1 to the left, `way` -1 in reverse. */
  const bend = (p: V3, d: V3, side: number, way: 1 | -1) => {
    const left = v3(d.z, 0, -d.x);
    return Array.from({ length: 19 }, (_, i) => {
      const a = ((i / 18) * Math.PI) / 2;
      return p.clone().addScaledVector(d, way * TURN * Math.sin(a)).addScaledVector(left, side * TURN * (1 - Math.cos(a)));
    });
  };

  /* ---------- The round ---------- */
  const legs: Leg[] = [];
  const leg = (at: V3[], pace: number, full: boolean, o: { reverse?: boolean; stands?: number; then?: Leg["then"] } = {}) => {
    for (const p of at) p.y = ground(p.x, p.z);
    const { when, fast } = paced(at, pace);
    legs.push({ at, when, fast, full, reverse: !!o.reverse, stands: o.stands ?? 1.5, then: o.then, takes: when.at(-1)! });
  };
  /**
   * Turns at the end of `line` with its tail to `side` (1 left): on past the place, back in a quarter turn, and out in
   * another, to where it came from. Gives what it drives out on.
   */
  const about = (line: V3[], side: number, full: boolean, stands: number, then: "load" | "tip") => {
    const [p, d] = [line.at(-1)!, ahead(line, line.length - 1)];
    const past = p.clone().addScaledVector(d, TURN);
    const back = bend(past, d, side, -1);
    leg(back, PACE.back, full, { reverse: true, stands, then });
    // Now it heads away from that side.
    const from = back.at(-1)!;
    const out = v3(d.z, 0, -d.x).multiplyScalar(-side);
    leg(bend(from, out, -side, 1), PACE.slow, !full, { stands: 0 });
  };
  const onward = (line: V3[]) => {
    // The turn begins a little beyond the end of the road.
    const [p, d] = [line.at(-1)!, ahead(line, line.length - 1)];
    return [...line, ...Array.from({ length: TURN }, (_, i) => p.clone().addScaledVector(d, i + 1))];
  };
  // Who has turned round is already as far down the road as the turn is wide.
  const turned = (line: V3[]) => {
    const first = line[0]!;
    return [first.clone().addScaledVector(ahead(line, 0), TURN), ...line.slice(line.findIndex((p) => Math.hypot(p.x - first.x, p.z - first.z) > TURN + 0.5))];
  };
  const up = lane(LANE);
  const down = lane(-LANE).reverse();
  // The next one waits down the bench until the one before it has left.
  const way = onward(turned(up));
  const wait = way.length - 40;
  leg(way.slice(0, wait), PACE.up, false, { stands: 14 });
  leg(way.slice(wait - 1), PACE.slow, false);
  about(up, 1, false, PASSES * DIGGER.cycle, "load");
  leg(onward(turned(down)), PACE.down, true);
  about(down, -1, true, 42, "tip");

  const round = legs.reduce((sum, l) => sum + l.takes + l.stands, 0);
  const trucks = makeHaulers(count);
  /* ---------- The excavator, on the pile beside the trucks ---------- */
  const filled = legs.findIndex((l) => l.then === "load");
  const under = legs[filled]!;
  const [stop, before] = [under.at.at(-1)!, under.at.at(-2)!];
  // Trucks stand with their tails to the face. The pile begins 3.8 m to the left of the middle of one, as seen from its tail.
  const face = v3().subVectors(stop, before).setY(0).normalize();
  const side = v3(-face.z, 0, face.x);
  const muck: Muck = { at: stop.clone().addScaledVector(side, 3.8).addScaledVector(face, 1.9), along: Math.atan2(side.x, side.z) };
  const digger = makeDigger(v3(stop.x, stop.y + MUCK.high, stop.z).addScaledVector(side, 10.2).addScaledVector(face, -0.7), muck.along);
  trucks.group.add(digger.group);
  const begins = legs.slice(0, filled).reduce((sum, l) => sum + l.takes + l.stands, 0) + under.takes;
  const [axle, front] = [v3(), v3()];
  /** The place on a leg `t` seconds after it began, and where the way leads from there. */
  const along = (l: Leg, t: number, to: V3, way: V3) => {
    let [a, b] = [0, l.when.length - 1];
    while (b - a > 1) {
      const m = (a + b) >> 1;
      if (l.when[m]! <= t) a = m;
      else b = m;
    }
    const [v, w, all] = [l.fast[a]!, l.fast[b]!, l.when[b]! - l.when[a]!];
    const s = Math.min(1, (t - l.when[a]!) / all);
    // Between two points the pace changes evenly.
    const share = (2 * v * s + (w - v) * s * s) / (v + w);
    const turn = (i: number) => ahead(l.at, i);
    way.copy(turn(a)).lerp(turn(b), share).normalize();
    return to.lerpVectors(l.at[a]!, l.at[b]!, share);
  };
  const place = (i: number, when: number) => {
    let t = ((when % round) + round) % round;
    let l = legs[0]!;
    for (l of legs) {
      if (t < l.takes + l.stands) break;
      t -= l.takes + l.stands;
    }
    along(l, Math.min(t, l.takes), axle, front);
    // It points along its way, and the other way in reverse.
    front.multiplyScalar((l.reverse ? -1 : 1) * HAULER.wheelbase).add(axle);
    front.y = ground(front.x, front.z);
    const stood = Math.max(0, t - l.takes);
    // The body goes up in 15 s and comes down in 13.
    const passes = stood / DIGGER.cycle;
    const load = l.then === "load" ? Math.min(1, (Math.floor(passes) + THREE.MathUtils.smoothstep(passes % 1, ...DROPS)) / PASSES) : l.then === "tip" ? 1 - THREE.MathUtils.smoothstep(stood, 9, 19) : l.full ? 1 : 0;
    const tip = l.then === "tip" ? Math.min(THREE.MathUtils.smoothstep(stood, 4, 19), 1 - THREE.MathUtils.smoothstep(stood, 25, 38)) : 0;
    trucks.place(i, axle, front, load, tip);
  };
  return {
    group: trucks.group,
    /** Where each truck is `seconds` in. They follow one another at equal distances in time. */
    drive(seconds: number) {
      let busy = 0;
      for (let i = 0; i < count; i++) {
        const when = seconds + 60 + (i * round) / count;
        place(i, when);
        const loading = THREE.MathUtils.euclideanModulo(when - begins, round);
        if (loading < under.stands) busy = loading % DIGGER.cycle;
      }
      digger.pose(busy);
    },
    muck,
    round,
    legs,
  };
}
