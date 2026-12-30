/**
 * The two simulations behind the mixer. The drum's solver works on one cut through the load. Its reports of the last half
 * turn are kept by where the fins stood, so that every station of the drum can be shown the concrete as it lies when a fin
 * comes by. A new slump or volume starts a new solver out of sight, and the picture melts into it once it has gone round.
 */
import { wound } from "../../models/mixer-drum";
import { middleOf, resting, type Filled } from "../../models/mixer-load";
import { DENSITY } from "../../machines/mixer";
import { MIXER, type MixerPose } from "../../models/mixer";
import { away, mix, mixerCut, type Away, type Bump, type DrumGauges, type Road, type TruckDrive, type TruckGauges } from "../physics";
import { clamp, mix as between, smooth } from "./stage";

/** Slots for the fin's angle over half a turn, after which the other fin stands in its place. */
const SLOTS = 64;
const HALF = Math.PI;
/** Seconds a new load takes to melt into the picture, and the longest it may stay out of sight. */
const MELT = 1.1;
const PATIENCE = 9;

type DrumState = NonNullable<ReturnType<Away<"drum">["read"]>>;
interface Shot {
  /** Angle of a fin's foot, 0 to half a turn. */
  fin: number;
  fill: Float32Array;
  flow: Float32Array;
}
const wrap = (a: number, by: number) => ((a % by) + by) % by;

/** One run of the solver, and its shots, turned back into the frame of the axis. */
class Run {
  readonly shots: (Shot | undefined)[] = Array(SLOTS).fill(undefined);
  readonly radius: number;
  readonly up: number;
  readonly at: number;
  side = 0;
  cell = 0;
  now?: DrumState;
  /** Turned since the last look, radians, and seconds since the start. */
  turned = 0;
  age = 0;
  private readonly sim?: Away<"drum">;
  /** What `develop` works in. */
  private rough = [new Float32Array(0), new Float32Array(0)];
  private soft = new Float32Array(0);
  constructor(readonly volume: number, slump: number, readonly cells: number, rpm: number) {
    const cut = mixerCut(slump, volume, cells);
    const { at, up } = middleOf(volume);
    [this.radius, this.at, this.up] = [cut.radius, at, up];
    this.sim = away("drum", cut, { rpm });
  }
  get pace() {
    return this.sim?.pace ?? 1;
  }
  /** The solver has given up on this load. */
  get stopped() {
    return this.sim?.stopped ?? false;
  }
  /** It has gone round far enough for every station to have its picture. */
  get round() {
    return this.shots.filter(Boolean).length > SLOTS * 0.55 && (this.now?.angle ?? 0) > HALF * 1.6;
  }
  steer(rpm: number) {
    this.sim?.steer({ rpm });
  }
  run(on: boolean) {
    this.sim?.run(on);
  }
  free() {
    this.sim?.free();
  }
  look(seconds: number) {
    const next = this.sim?.read();
    this.turned = 0;
    this.age += seconds;
    if (!next) return;
    this.turned = Math.max(0, next.angle - (this.now?.angle ?? 0));
    this.now = next;
    if (!this.side) {
      this.side = Math.round(Math.sqrt(next.fills.length));
      this.cell = (2 * this.radius) / this.cells;
    }
    const fin = wrap(next.angle, HALF);
    const slot = Math.floor((fin / HALF) * SLOTS) % SLOTS;
    this.develop(next, (this.shots[slot] ??= { fin, fill: new Float32Array(next.fills.length), flow: new Float32Array(next.fills.length * 2) }), fin);
  }
  /** Fills the fins' own cells from beside them, takes the steps off the surface, and turns it all back by the drum's angle. */
  private develop({ fills, flows, angle }: DrumState, into: Shot, fin: number) {
    const n = this.side;
    const mid = (n - 1) / 2;
    if (this.soft.length !== n * n) [this.rough, this.soft] = [[new Float32Array(n * n), new Float32Array(n * n)], new Float32Array(n * n)];
    const { soft } = this;
    let a = fills;
    for (const b of this.rough) {
      b.set(a);
      for (let i = n + 1; i < n * n - n - 1; i++) {
        if (a[i]! >= 0) continue;
        let [sum, count] = [0, 0];
        for (let v = -n; v <= n; v += n)
          for (let u = -1; u <= 1; u++) {
            const near = a[i + u + v]!;
            if (near < 0) continue;
            sum += near;
            count++;
          }
        if (count) b[i] = sum / count;
      }
      a = b;
    }
    for (let i = 0; i < n * n; i++) soft[i] = Math.max(0, a[i]!);
    for (let i = n + 1; i < n * n - n - 1; i++) {
      if (a[i]! < 0) continue;
      let [sum, weight] = [0, 0];
      for (let v = -1; v <= 1; v++)
        for (let u = -1; u <= 1; u++) {
          const near = a[i + u + v * n]!;
          if (near < 0) continue;
          const w = (u ? 1 : 2) * (v ? 1 : 2);
          sum += near * w;
          weight += w;
        }
      soft[i] = sum / weight;
    }
    const [c, s] = [Math.cos(angle), Math.sin(angle)];
    const { fill, flow } = into;
    into.fin = fin;
    for (let k = 0; k < n; k++)
      for (let j = 0; j < n; j++) {
        const [x, y] = [j - mid, k - mid];
        const [u, v] = [clamp(x * c + y * s + mid, 0, n - 1.001), clamp(y * c - x * s + mid, 0, n - 1.001)];
        const [p, q] = [Math.floor(u), Math.floor(v)];
        const [fu, fv, o] = [u - p, v - q, q * n + p];
        fill[k * n + j] = (soft[o]! * (1 - fu) + soft[o + 1]! * fu) * (1 - fv) + (soft[o + n]! * (1 - fu) + soft[o + n + 1]! * fu) * fv;
        const near = (Math.round(v) * n + Math.round(u)) * 2;
        const [vx, vy] = [flows[near]!, flows[near + 1]!];
        flow[(k * n + j) * 2] = vx * c - vy * s;
        flow[(k * n + j) * 2 + 1] = vx * s + vy * c;
      }
  }
  /** The shots on either side of a fin's angle, and how far it is from the first to the second. */
  around(fin: number): [Shot, Shot, number] | undefined {
    const f = wrap(fin, HALF);
    const slot = Math.floor((f / HALF) * SLOTS) % SLOTS;
    let [before, after]: (Shot | undefined)[] = [];
    for (let i = 0; i < SLOTS && !before; i++) {
      const shot = this.shots[(slot - i + SLOTS) % SLOTS];
      if (shot && (i || shot.fin <= f)) before = shot;
    }
    for (let i = 0; i < SLOTS && !after; i++) {
      const shot = this.shots[(slot + i) % SLOTS];
      if (shot && (i || shot.fin > f)) after = shot;
    }
    if (!before || !after) {
      const only = before ?? after;
      return only && [only, only, 0];
    }
    const gap = wrap(after.fin - before.fin, HALF) || HALF;
    return [before, after, clamp(wrap(f - before.fin, HALF) / gap)];
  }
}

export interface Tumbling {
  /** The load as it lies now. */
  readonly lies: Filled;
  /** Concrete shown, m³. It glides to what was asked for. */
  readonly volume: number;
  /** How far the drum has turned, radians, and since this load went in. */
  readonly turn: number;
  readonly since: number;
  readonly now?: DrumGauges;
  /** How far to the left the whole load hangs, m: what rocks the truck. */
  readonly hangs: number;
  want(volume: number, slump: number, rpm: number): void;
  step(seconds: number): void;
  run(on: boolean): void;
  free(): void;
}

/**
 * How far off centre the whole load hangs, from how far the cut's load hung at each point of the drum's last turn. A fin
 * winds 3.25 times round from the head to the mouth, so what the cut goes through in one turn lies side by side along the
 * drum at any moment. All of the load swinging as the cut does would rock the truck far too hard.
 */
export function lastTurn() {
  const hung: number[] = [];
  return {
    put(turn: number, offset: number) {
      hung[Math.floor((wrap(turn, 2 * HALF) / (2 * HALF)) * 48)] = offset;
    },
    mean() {
      let [sum, n] = [0, 0];
      hung.forEach((m) => ([sum, n] = [sum + m, n + 1]));
      return n && sum / n;
    },
  };
}

/** `cells` across the drum to start with. A device that falls behind the clock gets fewer. */
export function tumbling(cells: number): Tumbling {
  let live: Run | undefined;
  let next: Run | undefined;
  let melted = 0;
  let asked = { volume: 0, slump: 0, rpm: 0 };
  let [volume, turn, since, late, slow] = [0, 0, 0, 0, 0];
  let on = true;
  let rest: Filled | undefined;
  const hung = lastTurn();
  const begin = () => {
    next?.free();
    [next, melted] = [undefined, 0];
    const run = new Run(asked.volume, asked.slump, cells, asked.rpm);
    run.run(on);
    if (live?.now) next = run;
    else {
      live?.free();
      live = run;
    }
  };
  const spare = { fill: new Float32Array(0), flow: new Float32Array(0) };
  const lead = () => (next && melted > 0 ? next : live!);
  const lies: Filled = {
    get side() {
      return lead().side;
    },
    get cell() {
      return lead().cell;
    },
    get radius() {
      return lead().radius;
    },
    get up() {
      return lead().up;
    },
    get spin() {
      return lead().now?.speed ?? 0;
    },
    fill(fin) {
      const run = lead();
      const [a, b, k] = run.around(fin)!;
      const n = run.side;
      if (spare.fill.length !== n * n) spare.fill = new Float32Array(n * n);
      const out = spare.fill;
      for (let i = 0; i < out.length; i++) out[i] = a.fill[i]! + (b.fill[i]! - a.fill[i]!) * k;
      if (run !== next || !live?.side) return out;
      // The old load, on the new one's cells and at its level.
      const [c, d, q] = live.around(fin)!;
      const share = 1 - smooth(clamp(melted));
      const [ratio, m] = [run.cell / live.cell, live.side];
      for (let r = 0; r < n; r++)
        for (let j = 0; j < n; j++) {
          const u = clamp(Math.round((j - (n - 1) / 2) * ratio + (m - 1) / 2), 0, m - 1);
          const v = clamp(Math.round((r - (n - 1) / 2) * ratio + (live.up - run.up) / live.cell + (m - 1) / 2), 0, m - 1);
          const o = v * m + u;
          out[r * n + j] = between(out[r * n + j]!, c.fill[o]! + (d.fill[o]! - c.fill[o]!) * q, share);
        }
      return out;
    },
    flow(fin) {
      const [a, b, k] = lead().around(fin)!;
      if (spare.flow.length !== a.flow.length) spare.flow = new Float32Array(a.flow.length);
      const out = spare.flow;
      for (let i = 0; i < out.length; i++) out[i] = a.flow[i]! + (b.flow[i]! - a.flow[i]!) * k;
      return out;
    },
  };
  return {
    get lies() {
      return live?.around(0) ? lies : (rest ??= resting(volume));
    },
    get volume() {
      return volume;
    },
    get turn() {
      return turn;
    },
    get since() {
      return since;
    },
    get now() {
      return live && lead().now;
    },
    get hangs() {
      return hung.mean();
    },
    want(v, slump, rpm) {
      const [first, new_] = [!asked.volume, v !== asked.volume || slump !== asked.slump];
      if (v !== asked.volume) since = 0;
      if (rpm !== asked.rpm) for (const run of [live, next]) run?.steer(rpm);
      asked = { volume: v, slump, rpm };
      if (first) {
        volume = v;
        begin();
        // The cut then shows the solver's newest report, and not one from a part of a turn ago.
        turn = -wound(live!.at);
      } else if (new_) late = 0.3;
    },
    step(seconds) {
      if (Math.abs(volume - asked.volume) > 1e-4) {
        volume += (asked.volume - volume) * Math.min(1, seconds * 5);
        rest = undefined;
      }
      if (late > 0 && (late -= seconds) <= 0) begin();
      // The same load once more, which takes over as a new one would.
      else if (live?.stopped && !next) begin();
      live?.look(seconds);
      next?.look(seconds);
      if (next && (melted > 0 || next.round || ((next.age > PATIENCE || live?.stopped) && next.now))) melted += seconds / MELT;
      const by = lead().turned;
      turn += by;
      since += by;
      const { now } = lead();
      if (now) hung.put(turn, now.offset);
      if (next && melted >= 1) {
        live!.free();
        [live, next, melted] = [next, undefined, 0];
      }
      // Behind the clock for some seconds: the same load on a coarser grid.
      slow = live && !next && live.age > 3 && live.pace < 0.85 ? slow + seconds : 0;
      if (slow > 3 && cells > 28) {
        cells -= 8;
        slow = 0;
        begin();
      }
    },
    run(yes) {
      on = yes;
      live?.run(yes);
      next?.run(yes);
    },
    free() {
      live?.free();
      next?.free();
    },
  };
}

/* ---------- The truck ---------- */

export interface Riding {
  readonly now?: TruckGauges;
  /** Driven in all, m. */
  readonly went: number;
  /** Starts a new road with the truck already at `speed`. What is shown glides over to it. */
  onto(road: Road, drive: TruckDrive): void;
  steer(drive: TruckDrive): void;
  /** Lays a bump ahead of the truck and says where on the scale of `went` its middle is. */
  bump(b: Bump): number;
  step(seconds: number): void;
  run(on: boolean): void;
  free(): void;
}
/** With `ahead` the road goes by at the speed asked for even before the engine has the truck there. */
export function riding(ahead = false): Riding {
  let sim: Away<"truck"> | undefined;
  let [now, was]: (TruckGauges | undefined)[] = [];
  let [went, glide, on] = [0, 1, true];
  /** What the engine's scale of distance last said. It starts anywhere. */
  let last: number | undefined;
  let [way, asked]: [Road?, TruckDrive?] = [];
  /** A truck that the engine gives up is put back on its wheels, but not without end. */
  let again = 3;
  return {
    get now() {
      return now;
    },
    get went() {
      return went;
    },
    onto(road, drive) {
      sim?.free();
      [way, asked] = [road, drive];
      sim = away("truck", { road, start: drive }, drive);
      sim?.run(on);
      [was, glide, last] = [now, now ? 0 : 1, undefined];
    },
    steer(drive) {
      asked = drive;
      sim?.steer(drive);
    },
    bump(b) {
      sim?.once({ bump: b });
      // The solver is ahead of what is shown.
      return went + (now?.speed ?? 0) * (sim?.behind ?? 0) + b.ahead + 2.755;
    },
    step(seconds) {
      if (sim?.stopped && again-- > 0) this.onto(way!, asked!);
      const next = sim?.read();
      if (!next) {
        if (!ahead || !asked) return;
        went += asked.speed * seconds;
        // The speed that is told is the one that is seen.
        if (now && now.speed !== asked.speed) now = { ...now, speed: asked.speed };
        return;
      }
      went += Math.max(0, next.distance - (last ?? next.distance));
      last = next.distance;
      glide = Math.min(1, glide + seconds / 0.5);
      now = glide < 1 && was ? { ...mix(was, next, smooth(glide)), distance: next.distance, speed: next.speed } : next;
    },
    run(yes) {
      on = yes;
      sim?.run(yes);
    },
    free: () => sim?.free(),
  };
}
/**
 * Writes a truck's gauges into a pose of the model, which leans about a point of its own, 0.6 m behind the truck's middle.
 * `hubs` has the lifting axle's height already: a trace of `pusher` only tells the drawing that its wheels stand still.
 */
export function ridden(g: TruckGauges, into: Partial<MixerPose>) {
  into.heave = g.y + 0.6 * Math.sin(g.pitch);
  into.pitch = g.pitch;
  into.roll = g.roll;
  into.hubs = g.hubs as [number, number, number, number];
  into.pusher = g.loads[2]! + g.loads[3]! === 0 && g.hubs[1]! > 0.25 * MIXER.pusherLift ? 0.021 : 0;
}
/**
 * The speed a driver has after some seconds of making for another, m/s. Kenworth's own 10.5-yard T880 mixer has an engine
 * of 425 hp (https://www.kenworth.com/about-us/news/woc-advance-1). Assumptions: four fifths of that reach the road, past
 * the drum, the fan and the gears; low gear gives 1.2 m/s² at most; and the tires' and the air's drag are usual ones.
 */
export function gaining(speed: number, wish: number, mass: number, seconds: number): number {
  if (speed >= wish) return Math.max(wish, speed - 1.5 * seconds);
  const push = Math.min(1.2, (0.8 * 425 * 745.7) / (mass * Math.max(speed, 1)));
  const drag = 0.0065 * 9.81 + (0.5 * 1.2 * 0.8 * 9 * speed * speed) / mass;
  return Math.min(wish, speed + Math.max(0.02, push - drag) * seconds);
}
/** What the truck is told: its speed, and the load as the drum holds it. */
export const drive = (speed: number, volume: number, offset: number, third: boolean): TruckDrive => ({ speed, steer: 0, braking: 0.3, load: Math.min(22_000, volume * DENSITY), loadX: offset, lift: third ? 0 : 1 });
