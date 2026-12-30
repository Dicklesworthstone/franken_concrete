/**
 * A flight over a town. The plain way between two places near the ground passes through a tower or a hill now and then.
 * This one looks ahead over the whole way first, and rises in time over whatever stands there.
 */
import * as THREE from "three";
import { eyeOf } from "./crossing-way";
import { clamp, mix, smooth, type Look, type Way } from "./stage";

const STEPS = 480;
/** So many places are looked at from one step to the next, so that no tower is missed between two. */
const BETWEEN = 3;
/** The share of the way over which it rises before a roof, and comes down after it. */
const REACH = 0.24;
/** How much time a climb takes, and how many times as long as the plain flight a flight may last. */
const [CARE, LONGEST] = [0.5, 1.7];
/** As steeply down as it looks, degrees. */
const DOWN = 74;

/** How high things stand below a place, in the scene's own units. */
export type Top = (place: THREE.Vector3) => number;

/** The first of some views that nothing stands in, or the clearest, with the sun behind the camera and room to leave. */
export function clearest(views: Look[], top: Top, sunward: THREE.Vector3): Look {
  const rated = views.map((look, i) => {
    const turn = THREE.MathUtils.degToRad(look.turn);
    const sunny = Math.sin(turn) * sunward.x + Math.cos(turn) * sunward.z;
    return { look, bad: hidden(look, top) * 3 + Math.min(CLOSED, climb(look, top)) * 4 + i * 0.5 - sunny * 2 };
  });
  return rated.reduce((a, b) => (b.bad < a.bad ? b : a)).look;
}
/** How much of the way from the camera to its subject lies in a hill or a building. */
function hidden(look: Look, top: Top): number {
  const eye = eyeOf(look);
  let hits = 0;
  for (let k = 0; k < 24; k++) {
    const p = eye.clone().lerp(look.at, k / 26);
    if (top(p) + 3 > p.y) hits++;
  }
  return hits;
}
/** As steep a climb as makes no more difference. */
const CLOSED = 2;
/** How steeply the camera has to climb over what stands behind it when it draws back. */
function climb(look: Look, top: Top): number {
  let steep = 0;
  for (let k = 1; k <= 24; k++) {
    const p = eyeOf({ ...look, distance: look.distance * (1 + k / 12) });
    steep = Math.max(steep, (top(p) + 15 - p.y) / ((look.distance * k) / 12));
  }
  return steep;
}

/** The camera stays `room` over whatever it passes. It takes `ms` for that, and longer where it has to climb steeply. */
export function overRoofs(top: Top, room: number, ms: number): Way {
  return (_, first, plain) => {
    const lifts = lifting((k) => eyeOf(plain.look(k, first)), top, room);
    // When it is how far along: the time that the plain flight takes for each step, and as much again for a climb as
    // high as the camera is from what it looks at.
    const when = new Float32Array(STEPS + 1);
    for (let i = 0; i < STEPS; i++) when[i + 1] = when[i]! + 1 / STEPS + (CARE * Math.abs(lifts[i + 1]! - lifts[i]!)) / plain.look((i + 0.5) / STEPS, first).distance;
    const long = when[STEPS]!;
    return {
      least: Math.max(ms, plain.least) * Math.min(LONGEST, long),
      look(k, to) {
        const now = clamp(k) * long;
        let i = 0;
        while (i < STEPS - 1 && when[i + 1]! < now) i++;
        const part = clamp((now - when[i]!) / (when[i + 1]! - when[i]!));
        return lifted(plain.look((i + part) / STEPS, to), mix(lifts[i]!, lifts[i + 1]!, part));
      },
    };
  };
}

/** The same look from so much higher up, turned down to its subject as far as that goes. */
function lifted(look: Look, by: number): Look {
  if (by <= 0) return look;
  const e = THREE.MathUtils.degToRad(look.rise);
  const [away, up] = [Math.cos(e) * look.distance, Math.sin(e) * look.distance + by];
  // Near the steepest it may look down it turns ever more slowly, and what it looks at moves on instead.
  const left = Math.max(0.01, DOWN - look.rise);
  const down = look.rise + left * Math.tanh((THREE.MathUtils.radToDeg(Math.atan2(up, away)) - look.rise) / left);
  const distance = away / Math.cos(THREE.MathUtils.degToRad(down));
  const at = look.at.clone();
  at.y += up - distance * Math.sin(THREE.MathUtils.degToRad(down));
  return { at, distance, turn: look.turn, rise: down };
}

/** How far the camera has to be raised at each step of the way: enough everywhere, nothing at either end, and no jolt between. */
function lifting(eye: (k: number) => THREE.Vector3, top: Top, room: number): Float32Array {
  const need = Float32Array.from({ length: STEPS + 1 }, (_, i) => {
    const end = Math.min(i, STEPS - i) / STEPS;
    if (!end) return 0;
    // The views at both ends may be nearer to a roof than that.
    const over = room * smooth(clamp(end / 0.12));
    let most = 0;
    for (let j = -BETWEEN; j <= BETWEEN; j++) {
      const p = eye(clamp((i + j / BETWEEN) / STEPS));
      most = Math.max(most, top(p) + over - p.y);
    }
    return most;
  });
  /** Steps to each side that count at step i. There are fewer near the ends, which have to stay as they are. */
  const wide = (i: number) => Math.min(REACH * STEPS, i, STEPS - i);
  const most = need.map((_, i) => {
    let high = 0;
    for (let j = Math.ceil(i - wide(i)); j <= i + wide(i); j++) high = Math.max(high, need[j]!);
    return high;
  });
  // Each of these reaches at least half as far as the step they are averaged for, so none is less than that step needs.
  return most.map((_, i) => {
    const half = wide(i) / 2;
    let [sum, weights] = [0, 0];
    for (let j = Math.ceil(i - half); j <= i + half; j++) {
      const w = 1 + Math.cos((Math.PI * (j - i)) / (half + 1));
      sum += most[j]! * w;
      weights += w;
    }
    return sum / weights;
  });
}
