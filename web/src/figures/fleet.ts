/**
 * `gym play --ground san-antonio`: a whole day of dispatch over a real city, played twice. The plants, the streets and the
 * places where homes were built are San Antonio's; orders, trucks, times and prices are the gym's. Both dispatchers get
 * the same calls, the same traffic and the same pours, so what differs at night is what the dispatcher did.
 */
import { books, clock, DAWN, DISPATCHERS, DUSK, ends, read, type Dispatcher, type Fleet } from "../scenarios/fleet";
import { chart, clamp, esc, figure, fmt, pct, trace, usd } from "./lib";

export interface State {
  /** The day, which is its seed. */
  day: number;
  by: Dispatcher;
  look: "city" | "plant" | "truck";
  /** The plant or truck to look at, as `plant 3` by its number in the log. For any other look the scene finds one with much going on. */
  pick: string;
  /** Minutes since midnight. The scene's clock moves it. */
  at: number;
  play: boolean;
}
/** How the day went under the other dispatcher. */
interface Rival {
  /** Dollars earned so far, every ten minutes from the first shift. */
  curve: number[];
  total: number;
  waited: number;
  joints: number;
  end: number;
}
export interface Data {
  day: Fleet;
  rival: Rival;
}

const STEP = 10;
const times = Array.from({ length: (DUSK - DAWN) / STEP + 1 }, (_, i) => DAWN + i * STEP);
const curveOf = (day: Fleet) => times.map((m) => Math.round(books(day, m * 60).total / 100));
const sum = (day: Fleet): Rival => {
  const { total, waited, joints } = books(day);
  return { curve: curveOf(day), total, waited, joints, end: ends(day) };
};
const other = (by: Dispatcher): Dispatcher => (by === "rolling" ? "nearest" : "rolling");
const args = (day: number, by: Dispatcher) => ["gym", "play", "--seed", String(day), "--dispatcher", by, "--ground", "san-antonio"];

/** Both plays of the days that were asked for last. */
const played = new Map<number, Record<Dispatcher, Fleet>>();

const hours = (seconds: number) => `${fmt(seconds / 3600, 1)} h`;
/** Yards of the orders that nobody called off. */
const wanted = (day: Fleet) => day.orders.reduce((n, [, , volume, , , off]) => n + (off < 0 ? volume : 0), 0) / 2;

export default figure<State, Data>({
  needs: "gym play",
  crew: true,
  state: { day: 3, by: "rolling", look: "city", pick: "", at: 585, play: true },
  async run(ask, s) {
    let both = played.get(s.day);
    if (!both) {
      const crew = ask.crew?.length ? ask.crew : [ask];
      const [rolling, nearest] = await Promise.all((["rolling", "nearest"] as const).map(async (by, i) => read((await crew[i % crew.length]!(args(s.day, by))).data)));
      if (played.size > 7) played.delete(played.keys().next().value!);
      played.set(s.day, (both = { rolling: rolling!, nearest: nearest! }));
    }
    return { day: both[s.by], rival: sum(both[other(s.by)]) };
  },
  say(s, { day, rival }) {
    const mine = sum(day);
    const [ahead, near] = s.by === "rolling" ? [mine, rival] : [rival, mine];
    const more = (ahead.total - near.total) / 100;
    const joints = (n: number) => (n ? `${n} cold joint${n === 1 ? "" : "s"}` : "no cold joints");
    return `<b>${more >= 0 ? `Looking ahead earns ${usd(more)} more on this day` : `On this day the nearest truck earns ${usd(-more)} more`}.</b> The orders, the trucks and the traffic are the same. Crews wait ${fmt(ahead.waited / 3600, 1)} hours in all, with ${joints(ahead.joints)}. Sending the nearest truck leaves them waiting ${fmt(near.waited / 3600, 1)} hours, with ${joints(near.joints)}.`;
  },
  view(s, { day, rival }) {
    const now = books(day, s.at * 60);
    const mine = sum(day);
    const [lo, hi] = [Math.min(0, ...mine.curve, ...rival.curve) / 1000, Math.max(...mine.curve, ...rival.curve) / 1000];
    const y: [number, number] = [Math.floor(lo / 10) * 10, Math.ceil((hi + 4) / 20) * 20];
    const x: [number, number] = [DAWN, DUSK];
    const line = (curve: number[]) => trace(times.map((m, i) => [m, curve[i]! / 1000]), x, y);
    const ys: [number, string][] = Array.from({ length: Math.floor(y[1] / 40) + 1 }, (_, i) => [i * 40, i ? `$${i * 40}k` : "$0"]);
    const xs: [number, string][] = [6, 9, 12, 15, 18, 21].map((h) => [h * 60, `${String(h).padStart(2, "0")}:00`]);
    const here = clamp(s.at, DAWN, DUSK);
    const names = { mine: DISPATCHERS[s.by], rival: DISPATCHERS[other(s.by)] };
    const row = (label: string, a: string, b: string) => `<tr><th scope="row">${label}</th><td>${a}</td><td>${b}</td></tr>`;
    return `<div class="tally"><b class="${now.total >= 0 ? "go" : "no"}">${usd(Math.round(now.total / 100))}</b><span>earned by <time>${clock(here)}</time>, with ${fmt(now.placed / 2)} of ${fmt(wanted(day))} yards placed</span></div>
${chart({
  cls: "race",
  x,
  y,
  xs,
  ys,
  marks: `<path class="was" d="${line(rival.curve)}"/><path class="is" d="${line(mine.curve)}"/>`,
  over: `<i class="now" style="left:${pct(here, ...x)}"></i><i class="spot" style="left:${pct(here, ...x)};top:${pct(clamp(now.total / 100_000, ...y), y[1], y[0])}"></i>`,
})}
<table class="versus"><thead><tr><td></td><th scope="col" class="is">${esc(names.mine)}</th><th scope="col" class="was">${esc(names.rival)}</th></tr></thead><tbody>${row("Earned that day", usd(Math.round(mine.total / 100)), usd(Math.round(rival.total / 100)))}${row("Crews kept waiting", hours(mine.waited), hours(rival.waited))}${row("Cold joints", String(mine.joints), String(rival.joints))}${row("Last truck home", clock(mine.end / 60), clock(rival.end / 60))}</tbody></table>`;
  },
  shot: (s) => ({ args: args(s.day, s.by) }),
  scene: (s, d) => ({ ...s, ...d }),
  follow: ({ day, rival }) => ({ day, rival }),
  show: { at: (v) => clock(v), day: (v) => `Day ${v}` },
});
