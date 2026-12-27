/**
 * Runs the physics away from the page. One worker holds one simulation, steps it against the clock and posts its state
 * at a fixed rate. The trees' worker is this one too: it answers with whole stretches of wind instead.
 */
import { type Ask, keeper } from "../models/breeze";
import * as pumpBoom from "../models/pump-boom";
import { type Axle, boomSpec, type Jobs, type Kind, open, type Order, type Physics, type Report } from "./physics";

const here = self as unknown as { onmessage: ((e: MessageEvent<Order & { wind?: Ask }>) => void) | null; postMessage(v: unknown, give?: Transferable[]): void };

interface Running<K extends Kind> {
  step(seconds: number, hands: Jobs[K]["hands"]): Jobs[K]["state"];
  once?(what: Jobs[K]["once"]): void;
}
const kinds: { [K in Kind]: (engine: Physics, make: Jobs[K]["make"]) => Running<K> } = {
  drum(engine, cut) {
    const drum = engine.drum(cut);
    return {
      step(seconds, { rpm }) {
        drum.turn(rpm);
        return { ...drum.step(seconds), fills: drum.fills().slice(), flows: drum.flows().slice() };
      },
    };
  },
  truck(engine, { road, start }) {
    const truck = engine.truck(road, start);
    // One that starts on the move gets there unseen and then settles for three seconds, since the solver pulls away as hard
    // as the tires grip, and no real truck does.
    const straight = { ...start, steer: 0 };
    for (let left = start.speed > 0 ? 90 : 0, k = 0; left > 0 && k < 600; k++) if (truck.step(1 / 30, straight).speed > start.speed - 0.01) left--;
    return { step: (seconds, drive) => truck.step(seconds, drive), once: ({ bump }) => void truck.bump(bump) };
  },
  bridge(engine, { plane, damping }) {
    const bridge = engine.bridge(plane, damping);
    const { settled, hertz } = bridge;
    let told: Axle[] | undefined;
    let now: Axle[] = [];
    return {
      step(seconds, { axles }) {
        if (axles !== told) now = told = axles;
        const { moves, forces } = bridge.step(seconds, now);
        now = now.map((a) => ({ ...a, x: a.x + a.speed * seconds }));
        return { moves: moves.slice(), forces: forces.slice(), settled, hertz };
      },
    };
  },
  crane(engine, { at, load }) {
    const crane = engine.crane(at, load);
    return { step: (seconds, hands) => crane.step(seconds, hands) };
  },
  boom(engine, { start, ...pump }) {
    const boom = engine.boom(boomSpec(pumpBoom, pump), start);
    return { step: (seconds, hands) => boom.step(seconds, hands) };
  },
  grains(engine, slice) {
    const grains = engine.grains(slice);
    return {
      step(seconds, { rpm }) {
        const state = grains.step(seconds, rpm);
        return { ...state, places: state.places.slice(), radii: grains.radii.slice(), round: slice.length };
      },
    };
  },
};

let engine: Promise<Physics> | undefined;
const fail = (error: unknown) => here.postMessage({ error: error instanceof Error ? error.message : String(error) } satisfies Report);
const wind = keeper((told) => here.postMessage(told, [told.stretch.buffer as ArrayBuffer]));

/** After this long without a word from the page, ms, a simulation waits for it. It would go on with nobody at the wheel. */
const ALONE = 250;

/** Steps one simulation for as long as it is told to. Returns what takes the page's further orders. */
function start(sim: Running<Kind>, first: Order) {
  const every = 1 / (first.rate ?? 30);
  let hands = first.hands!;
  let timer: ReturnType<typeof setTimeout> | undefined;
  /** Reports the page has not taken yet. */
  let flying = 0;
  let [last, heard, pace, at] = [0, 0, 1, 0];
  const tick = () => {
    const now = performance.now();
    const passed = (now - last) / 1000;
    last = now;
    if (flying > 2 && now - heard > ALONE) {
      timer = setTimeout(tick, every * 1000);
      return;
    }
    // More than two reports late, it runs slow instead of catching up.
    const seconds = Math.min(passed, 2 * every);
    if (passed > 0) pace += (seconds / passed - pace) * 0.1;
    try {
      const state = sim.step(seconds, hands);
      at += seconds;
      if (flying < 3) {
        flying++;
        const give = Object.values(state).flatMap((v: unknown) => (v instanceof Float32Array ? [v.buffer as ArrayBuffer] : []));
        here.postMessage({ state, at, pace } satisfies Report, give);
      }
    } catch (error) {
      timer = undefined;
      return fail(error);
    }
    timer = setTimeout(tick, Math.max(0, every * 1000 - (performance.now() - now)));
  };
  return (order: Order) => {
    heard = performance.now();
    if (order.seen) flying--;
    if (order.hands) hands = order.hands;
    if (order.once) sim.once?.(order.once);
    if (order.running === false) {
      clearTimeout(timer);
      timer = undefined;
    } else if (order.running && timer === undefined) {
      last = performance.now() - every * 1000;
      timer = setTimeout(tick, 0);
    }
  };
}

let sim: Promise<ReturnType<typeof start>> | undefined;
here.onmessage = async ({ data }) => {
  try {
    if (data.script && data.wasm) engine ??= open(data.script, data.wasm);
    if (!engine) return;
    if (data.wind) return wind(await engine, data.wind);
    if (data.job) {
      sim = engine.then((e) => start((kinds[data.job!] as (e: Physics, make: unknown) => Running<Kind>)(e, data.make), data));
      // The next order waits for it and tells the page if it failed. Until that comes, nobody is listening.
      sim.catch(() => {});
    } else (await sim)?.(data);
  } catch (error) {
    fail(error);
  }
};
