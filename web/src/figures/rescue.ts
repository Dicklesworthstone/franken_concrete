/**
 * What an agent does with an engine this fast: a bridge is posted overnight, so it plays 96 versions of the morning
 * through `dispatch economics` and keeps the one that loses least. Every tile is a whole day the engine played.
 */
import { clock, loads, play, trucks, type Day, type Played, type Trip } from "../scenarios/day";
import { asBooked, attempt, broken, repairs, WAITS, type Tried } from "../scenarios/rescue";
import { loadName } from "./day";
import { esc, figure, fmt, gantt, key, usd, type Bar, type Row } from "./lib";

export interface State {
  what: "bridge" | "plant" | "driver";
  /** The plan being looked at, or -1 for the best one found. */
  at: number;
}
const DAYS: Record<State["what"], Day> = { bridge: broken, plant: { ...broken, outage: 20 }, driver: { ...broken, driver: true } };
interface Kept {
  cost: number | null;
  delivered: number;
}
export interface Data {
  tried: (Kept | undefined)[];
  before: Played;
  shown: Played;
  best: number;
  /** Times the engine ran. */
  runs: number;
}
/** Searches already made, so looking at another tile doesn't make the engine start over. */
const memory = new Map<string, Data>();

const row = (t: Trip): Row => {
  const a = t.actual;
  const bars: Bar[] = [];
  const span = (from: number | null | undefined, to: number | null | undefined, kind: string, text?: string) => {
    if (from != null && to != null && to > from) bars.push({ from, to, kind, text });
  };
  if (a.depart != null) {
    span(a.batch, a.depart, "batch");
    span(a.depart, a.discharge, "road");
    span(a.discharge, a.finish, "work", String(t.yards));
  } else span(a.batch, END, "held", String(t.yards));
  return { label: loadName(t), sub: `Truck ${t.truck.slice(1)}`, bars, note: bars.length ? undefined : "never sent", tone: a.depart == null ? (t.code ? "hold" : "wait") : undefined };
};
const END = 130;
const ticks: [number, string][] = [0, 30, 60, 90, 120].map((m) => [m, clock(m)]);

export default figure<State, Data>({
  state: { what: "bridge", at: -1 },
  crew: true,
  async run(ask, s, tell) {
    const day = DAYS[s.what];
    let d = memory.get(s.what);
    if (!d) {
      const before = await play(ask, day);
      const tried: (Tried | undefined)[] = repairs.map(() => undefined);
      d = { tried, before, shown: before, best: asBooked, runs: before.runs };
      let next = 0;
      let last = 0;
      const answer = d;
      await Promise.all(
        (ask.crew ?? [ask]).map(async (to) => {
          for (let i; (i = next++) < repairs.length; ) {
            const t = await attempt(to, repairs[i]!, day);
            tried[i] = t;
            answer.runs += t.played?.runs ?? 1;
            const top = tried[answer.best]?.cost ?? before.cost;
            if (t.cost !== null && t.cost < top) {
              answer.best = i;
              answer.shown = t.played!;
            }
            delete t.played;
            // Often enough to watch it think, and no more often than the screen can show.
            if (tell && performance.now() - last > 45) {
              last = performance.now();
              tell({ ...answer });
            }
          }
        }),
      );
      memory.set(s.what, d);
    }
    if (s.at < 0 || s.at === d.best) return d;
    return { ...d, shown: await play(ask, day, repairs[s.at]!.plan).catch(() => d!.before) };
  },
  say(s, d) {
    const done = d.tried.filter(Boolean).length;
    if (done < repairs.length) return `<b>${done} mornings played.</b> Best so far loses ${usd(d.tried[d.best]?.cost ?? d.before.cost)}.`;
    const i = s.at < 0 ? d.best : s.at;
    const t = d.tried[i]!;
    if (i !== d.best) return `<b>${t.cost === null ? "The engine turns this plan down." : `This one loses ${usd(t.cost)}`}</b>${t.cost === null ? "" : ` and places ${t.delivered} of 45 yards.`} The best of the ${repairs.length} loses ${usd(d.tried[d.best]!.cost!)}.`;
    return `<b>From ${usd(d.before.cost)} lost to ${usd(t.cost!)}.</b> The booked plan places ${d.before.delivered} of 45 yards. The best of ${repairs.length} places ${t.delivered}.`;
  },
  view(s, d) {
    const i = s.at < 0 ? d.best : s.at;
    const worst = Math.max(...d.tried.map((t) => t?.cost ?? 0), d.before.cost);
    const least = d.tried[d.best]?.cost ?? d.before.cost;
    const tile = (n: number) => {
      const t = d.tried[n];
      if (!t) return '<i class="wait"></i>';
      const f = t.cost === null ? 1 : Math.sqrt((t.cost - Math.min(least, 0)) / worst);
      return `<button type="button" class="${n === d.best ? "best" : ""}${n === asBooked ? " booked" : ""}${t.cost === null ? " out" : ""}" style="--f:${f.toFixed(3)}" data-set='{"at":${n === i ? -1 : n}}' aria-pressed="${n === i}" title="${esc(repairs[n]!.moves.join(", ") || "As booked")}: ${t.cost === null ? "turned down" : `${usd(t.cost)} lost, ${t.delivered} yards placed`}"></button>`;
    };
    const blocks = [0, 1]
      .map(
        (road) =>
          `<section><h3>${road ? "Long way round" : "Booked road"}</h3><div>${WAITS.map(
            (w, k) => `<div class="block"><div>${Array.from({ length: 16 }, (_, j) => tile(road * 48 + k * 16 + j)).join("")}</div><small>${w ? `${w} min later` : "on time"}</small></div>`,
          ).join("")}</div></section>`,
      )
      .join("");
    const moves = repairs[i]!.moves;
    const lanes = (p: Played) => gantt(p.trips.map(row), 0, END, ticks);
    return `<div class="hunt"><div class="tiles">${blocks}<p class="scale" aria-hidden="true"><span>loses least</span><i></i><span>loses most</span></p></div>
<div class="find"><p class="micro tint">${i === d.best ? "The morning it found" : i === asBooked ? "As booked" : "This plan"}</p><ol>${(moves.length ? moves : ["Leave everything as booked"]).map((m) => `<li>${esc(m)}</li>`).join("")}</ol><div class="swing"><p><b class="no">${usd(d.before.cost)}</b><span>lost as booked, ${d.before.delivered} of 45 yd³ placed</span></p><p><b class="go">${d.tried[i]?.cost == null ? "…" : usd(d.tried[i]!.cost!)}</b><span>lost this way, ${d.tried[i]?.delivered ?? 0} of 45 yd³ placed</span></p></div></div></div>
<div class="twice"><div><p class="micro">As booked</p>${lanes(d.before)}</div><div><p class="micro tint">${i === d.best ? "Repaired" : "This plan"}</p>${lanes(d.shown)}</div></div>
${key([["batch", "Batching"], ["road", "On the road"], ["work", "Placing"], ["held", "Held full"]])}
<p class="fine">${fmt(d.runs)} engine runs, each a full day with ${loads.length} loads, ${trucks.length} trucks, and a ticket, a weight, a permit and a driver checked for every one.</p>`;
  },
  shot: (_, d) => ({ args: ["dispatch", "economics", "--input", "day.json"], files: { "day.json": d.shown.input } }),
});
