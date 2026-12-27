/** `dispatch replan`: a plant stops in the middle of the morning. Trucks that are out carry on, and the rest is planned again. */
import { esc, figure, gantt, key, reads, type Bar, type Row } from "./lib";
import { args, clock, input, ORDERED, PLANTS, replan, SITES, type Data, type Plant, type Site, type State, type Trip } from "../scenarios/replan";

const KIND: Record<Site, string> = { deck: "work", footing: "alt", slab: "third" };
/** Where the drawing ends: by twenty past eleven every truck is back, wherever the breakdown falls. */
export const END = 260;
const called = (t: Trip) => `${SITES[t.pour].name} ${t.load}`;
const span = (m: number) => (m === 60 ? "an hour" : m === 90 ? "an hour and a half" : `${m} minutes`);
const NUMBERS = ["No", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten"];
const count = (n: number, one: string, more = `${one}s`) => `${NUMBERS[n] ?? n} ${n === 1 ? one : more}`;
/** The longest wait at a pour between one truck and the next. */
export const longest = (trips: Trip[], pour: Site) => {
  const own = trips.filter((t) => t.pour === pour).sort((a, b) => a.there - b.there);
  return Math.max(0, ...own.slice(1).map((t, i) => t.there - own[i]!.done));
};
const ends = (trips: Trip[]) => Math.max(...trips.map((t) => t.done));

export default figure<State, Data>({
  state: { at: 60, long: 60, gap: 45 },
  needs: "dispatch replan",
  run: replan,
  show: { at: clock, long: (v) => `${v} min` },
  say(s, d) {
    const n = d.calls.length;
    const out = d.out.length === d.before.length ? "every truck has its load already" : `${count(d.out.length, "load").toLowerCase()} ${d.out.length === 1 ? "is" : "are"} already out or poured`;
    if (d.held.length) return `<b>${count(n, "load")} to call about.</b> The quick plan finds no room for the ${d.held.join(" and the ")} beside the other pours, and keeps ${d.yards} of ${ORDERED} yards.`;
    if (!n) return `<b>Nobody to call.</b> When the news comes at ${clock(s.at)}, ${out}, and no batch was due while the plant is down. All ${ORDERED} yards get poured as planned.`;
    const late = ends(d.after) - ends(d.before);
    return `<b>${count(n, "load")} to call about, and all ${ORDERED} yards still get poured.</b> The north plant is down for ${span(s.long)} and ${out}. ${late > 0 ? `The morning ends ${late} minutes later.` : "The morning ends no later than planned."}`;
  },
  view(s, d) {
    // Of a pour that is held, the trucks that are out still arrive.
    const now = [...d.after, ...d.out.filter((o) => d.held.includes(o.pour))];
    const moved = d.calls.map((c) => c.was);
    const title = (t: Trip) => `${called(t)}: loaded ${clock(t.batch)}, there ${clock(t.there)}, back ${clock(t.back)}`;
    const plant = (id: Plant): Row => ({
      label: PLANTS[id].name,
      bars: [
        ...(id === "north" ? [{ from: d.down[0], to: Math.min(d.down[1], END), kind: "down", title: `Down until ${clock(d.down[1])}` }] : []),
        ...moved.filter((t) => t.plant === id).map((t) => ({ from: t.batch, to: t.leaves, kind: "plan" })),
        ...now.filter((t) => t.plant === id).map((t) => ({ from: t.batch, to: t.leaves, kind: KIND[t.pour], title: title(t) })),
      ],
    });
    const lane = (truck: string): Row => ({
      label: `Truck ${truck}`,
      bars: [
        ...moved.filter((t) => t.truck === truck).map((t) => ({ from: t.there, to: t.done, kind: "plan" })),
        ...now
          .filter((t) => t.truck === truck)
          .flatMap((t) => [
            { from: t.leaves, to: t.there, kind: "road" },
            { from: t.there, to: t.done, kind: KIND[t.pour], text: String(t.load), title: title(t) },
            { from: t.done, to: t.back, kind: "home" },
          ]),
      ],
    });
    const news: Bar = { from: s.at, to: s.at, kind: "now" };
    const rows = [plant("north"), plant("south"), ...Object.values(PLANTS).flatMap((p) => p.trucks.map(lane))].map((r) => ({ ...r, bars: [...r.bars, news] }));
    const cell = (t: Trip) => `${t.truck} <b>${clock(t.batch)}</b>`;
    const list = d.calls.map(({ was, now }) => {
      const by = now && now.there - was.there;
      return `<li class="${KIND[was.pour]}"><i></i><b>${esc(called(was))}</b><s>${cell(was)}</s><span>${now ? cell(now) : "waits"}</span><small>${by === null ? "no truck yet" : by === 0 ? "there on time" : `there ${Math.abs(by)} min ${by > 0 ? "later" : "sooner"}`}</small></li>`;
    });
    return `<div class="replan">${gantt(rows, 0, END, [0, 60, 120, 180, 240].map((m) => [m, clock(m)]))}
<div class="whom"><p class="micro">${list.length ? "Whom to call: truck and loading time, before and now" : "Whom to call"}</p>${list.length ? `<ol>${list.join("")}</ol>` : "<p>Nobody. Every load goes as planned.</p>"}</div></div>
${key([["work", "Deck"], ["alt", "Footing"], ["third", "Slab"], ["plan", "Planned before"], ["down", "Plant down"], ["now", "The news comes"]])}
${reads([
  ["Poured by the end", `${d.yards}\u00a0yd³`, `of ${ORDERED} ordered`, d.yards === ORDERED ? "go" : "hold"],
  ["Left as planned", `${d.before.length - d.calls.length} of ${d.before.length}`, d.out.length === d.before.length ? "all of them out or poured" : `${d.out.length} of them out or poured`],
  ["Longest wait at the deck", `${longest(now, "deck")} min`, `up to ${s.gap} allowed between trucks`],
  ["Last load poured", clock(ends(now)), `${clock(ends(d.before))} as planned`],
])}`;
  },
  shot: (s, d) => ({ args, files: { "replan.json": input(s, d.before) } }),
});
