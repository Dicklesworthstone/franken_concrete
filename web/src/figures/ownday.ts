/**
 * `gym day`: a day of one's own plants, trucks and orders, played a hundred times. The sheet shows the day with average
 * times by order or by truck, beside each row what most of the days brought, and under it how long crews wait with fewer
 * and more trucks, planned ahead and sent out first come, first served.
 */
import { clock, DOWN, FEWEST, fleets, input, minute, MOST, read, type By, type Day, type Load, type Order, type Played } from "../scenarios/ownday";
import { chart, clamp, esc, figure, fmt, key, pct, reads, trace, type Span } from "./lib";

export interface State extends Day {
  by: By;
  sheet: "orders" | "trucks";
}
type Curve = [trucks: number, hours: number][];
export interface Data {
  /** The day under both dispatchers. */
  played: Record<By, Played>;
  /** Null until the plays with other fleets are through, which take longer. */
  curves: Record<By, Curve> | null;
  /** The curves belong to the day before the reader's last change. */
  old: boolean;
}
const DAYS = "100";
const BOTH = ["punctual", "nearest"] as const;
const args = (by: By, more = false) => ["gym", "day", "--input", "day.json", "--days", DAYS, "--dispatcher", by, ...(more ? ["--fleets", "yes"] : [])];

/** The curves of the days that were asked for last. The number of trucks doesn't matter to them. */
const curves = new Map<string, Record<By, Curve>>();
let last: Record<By, Curve> | null = null;

const [OPEN, CLOSE] = [6 * 60, 18 * 60];
const TICKS = [6, 8, 10, 12, 14, 16, 18].map((h) => h * 60);
const at = (m: number) => pct(clamp(m, OPEN, CLOSE), OPEN, CLOSE);
const bar = (from: number | null, to: number | null, kind: string, title = "") =>
  from === null || to === null || to <= from ? "" : `<u class="${kind}" style="left:${at(from)};width:${pct(clamp(to, OPEN, CLOSE) - clamp(from, OPEN, CLOSE), 0, CLOSE - OPEN)}"${title ? ` title="${esc(title)}"` : ""}></u>`;
const row = (name: string, sub: string, bars: string, end: string, note: string, tone = "") =>
  `<div class="g-row ${tone}"><span class="g-name"><b>${esc(name)}</b><small>${esc(sub)}</small></span><div class="g-lane">${TICKS.map((t) => `<s style="left:${at(t)}"></s>`).join("")}${bars}</div><span class="g-end"><b>${end}</b><small>${note}</small></span></div>`;

const minutes = (v: number) => `${fmt(v)} min`;
const days = (n: number) => `${n} day${n === 1 ? "" : "s"}`;
const often = (n: number) => (n === Number(DAYS) ? `all ${n} days` : `${days(n)} in ${DAYS}`);
const hours = (v: number) => fmt(v, 1);
/** What goes wrong with an order on most of the days on which something does. */
const trouble = (o: Order) => (o.short && o.short >= (o.paused ?? 0) ? `short on ${days(o.short)}` : o.paused ? `pause too long on ${days(o.paused)}` : o.refused ? `a load refused on ${days(o.refused)}` : "");
const about = (l: Load) =>
  `${l.order}, load ${l.load}, ${l.yards} yd³: truck ${l.truck} loads at ${clock(l.loads)}${l.from !== null && l.to !== null ? ` (${clock(l.from)} to ${clock(l.to)} on 8 days in 10)` : ""}${l.pours !== null ? `, pours at ${clock(l.pours)}` : ""}`;

function sheet(s: State, p: Played) {
  const [from, to] = [minute(DOWN.from), minute(DOWN.to)];
  const down = s.stop ? bar(from, to, "down") : "";
  const rows =
    s.sheet === "orders"
      ? p.orders.map((o) => {
          const mine = p.timetable.filter((l) => l.order === o.id);
          const bars = mine.map((l) => bar(l.pours, l.poured, l.plant === "north" ? "work" : "alt", about(l))).join("");
          const bad = trouble(o);
          const done = Math.max(...mine.map((l) => l.poured ?? 0));
          const tail = Number.isFinite(o.ends[1]) && done ? bar(done, o.ends[1], "tail", `Done by ${clock(o.ends[1])} on 9 days in 10`) : "";
          return row(o.id, `${o.yards} yd³`, `${tail}${bars}<u class="now" style="left:${at(o.start)};width:2px" title="Ordered for ${clock(o.start)}"></u>`, minutes(o.waits[1]), bad || "&nbsp;", bad ? "hold" : "");
        })
      : [...Map.groupBy(p.timetable, (l) => l.truck)]
          .toSorted(([a], [b]) => a.localeCompare(b, "en", { numeric: true }))
          .map(([truck, mine]) => {
            const bars = mine
              .map((l) => `${bar(l.loads, l.leaves, "batch")}${bar(l.leaves, l.arrives, "road")}${bar(l.arrives, l.pours, "wait")}${bar(l.poured, l.back, "home")}${bar(l.pours, l.poured, l.plant === "north" ? "work" : "alt", about(l))}`)
              .join("");
            const home = Math.max(...mine.map((l) => l.back ?? 0));
            return row(`Truck ${truck.replace(/\D/g, "")}`, truck.replace(/ \d+$/, ""), `${truck.startsWith(DOWN.plant) ? down : ""}${bars}`, `${mine.length} load${mine.length === 1 ? "" : "s"}`, home ? `home ${clock(home)}` : "&nbsp;");
          });
  const keys: [string, string][] = [["work", "Pouring, from the north plant"], ["alt", "From the south plant"]];
  return `<div class="rota"><div class="gantt ${s.sheet === "orders" ? "by-order" : "by-truck"}" aria-hidden="true"><div class="g-axis"><span></span><div>${TICKS.map((t) => `<i style="left:${at(t)}">${clock(t)}</i>`).join("")}</div><span class="g-end">${
    s.sheet === "orders" ? "Crew waits at most, 9 days in 10" : "On an average day"
  }</span></div>${rows.join("\n")}</div>${key(s.sheet === "orders" ? [...keys, ["now", "Ordered for"], ["tail", "Done by then on 9 days in 10"]] : [...keys, ["batch", "Loading"], ["road", "On the way"], ["wait", "Waiting"], ["home", "Going home"], ...(s.stop ? [["down", "Plant down"] as [string, string]] : [])])}</div>`;
}

/** Hours on a scale of their logarithms: one truck more saves a small fleet hours, and a large one minutes. */
const y: Span = [Math.log(0.6), Math.log(50)];
const high = (v: number) => clamp(Math.log(Math.max(v, 0.01)), ...y);
/** How few planned trucks keep crews waiting less than the largest fleet does without a plan. */
function worth(curves: Record<By, Curve>) {
  const [most, hours] = curves.nearest.at(-1)!;
  const few = curves.punctual.find(([, h]) => h < hours)?.[0] ?? most;
  return few < most ? `<b>Planned ahead, ${few} trucks keep crews waiting less than ${most} do first come, first served.</b> ` : "";
}
function fleet(s: State, d: Data) {
  const x: Span = [FEWEST - 0.4, MOST];
  const line = (by: By) => (d.curves ? `<path class="${by}" d="${trace(d.curves[by].map(([n, h]) => [n, high(h)]), x, y)}"/>` : "");
  const planned = d.played.punctual.wait <= d.played.nearest.wait;
  const dots = BOTH.map((by) => {
    const wait = d.played[by].wait;
    // The longer wait has its number above the dot, and the shorter one below.
    return `<i class="dot ${by}${by === s.by ? " here" : ""}${planned === (by === "punctual") ? " less" : ""}" style="left:${pct(s.trucks, ...x)};top:${pct(high(wait), y[1], y[0])}"><b>${hours(wait)}</b></i>`;
  }).join("");
  return `<div class="crewed${d.old ? " old" : ""}"><p>${d.curves ? worth(d.curves) : ""}Hours that all crews together wait on a day:</p>${chart({
    x,
    y,
    xs: [9, 12, 15, 18].map((n): [number, string] => [n, n === FEWEST ? `${n} trucks` : String(n)]),
    ys: [1, 2, 5, 10, 20].map((h): [number, string] => [Math.log(h), String(h)]),
    marks: `${line("nearest")}${line("punctual")}`,
    over: dots,
    drag: { x: "trucks" },
  })}${key([["punctual", "Planned ahead"], ["nearest", "First come, first served"]])}</div>`;
}

export default figure<State, Data>({
  state: { trucks: 15, by: "punctual", start: 11 * 60, stop: false, call: false, sheet: "orders" },
  needs: "gym day",
  crew: true,
  async run(ask, s, show) {
    const crew = ask.crew?.length ? ask.crew : [ask];
    const files = { "day.json": input(s) };
    const which = JSON.stringify([s.start, s.stop, s.call]);
    const [punctual, nearest] = await Promise.all(BOTH.map(async (by, i) => read((await crew[i % crew.length]!(args(by), files)).data)));
    const played = { punctual: punctual!, nearest: nearest! };
    let known = curves.get(which);
    if (!known) {
      show?.({ played, curves: last, old: true });
      // The listed fifteen trucks, of which the engine tries 60 to 120 percent.
      const listed = { "day.json": input({ ...s, trucks: 15 }) };
      const [a, b] = await Promise.all(BOTH.map(async (by, i) => fleets((await crew[i % crew.length]!(args(by, true), listed)).data)));
      if (curves.size > 30) curves.delete(curves.keys().next().value!);
      curves.set(which, (known = { punctual: a!, nearest: b! }));
    }
    return { played, curves: (last = known), old: false };
  },
  show: { trucks: String, start: (v) => clock(v) },
  say(s, { played }) {
    const [mine, rival] = s.by === "punctual" ? [played.punctual, played.nearest] : [played.nearest, played.punctual];
    const most = (of: (o: Order) => number) => mine.orders.reduce((a, b) => (of(b) > of(a) ? b : a));
    const [halted, empty] = [most((o) => o.paused ?? 0), most((o) => o.short)];
    const pain = empty.short && empty.short >= (halted.paused ?? 0)
      ? `“${esc(empty.id)}” comes up short on ${often(empty.short)}.`
      : halted.paused
        ? `The pour that suffers most is “${esc(halted.id)}”: it stops for too long on ${often(halted.paused)}.`
        : `No pour stops for too long on any of the ${DAYS} days.`;
    const other = s.by === "punctual" ? "First come, first served" : "Planned ahead";
    const wait = `${hours(rival.wait)} hours`;
    const rather =
      rival.short && !mine.short ? `${other}, an order would come up short on ${often(rival.short)}.` : mine.short && !rival.short ? `${other}, every order is filled and crews wait ${wait}.` : `${other}, it would be ${wait}.`;
    return `<b>With ${s.trucks} trucks, crews wait ${hours(mine.wait)} hours a day in all.</b> ${pain} ${rather}`;
  },
  view(s, d) {
    const p = d.played[s.by];
    return `<div class="ownday">${sheet(s, p)}<div class="beside">${fleet(s, d)}${reads([
      ["Orders of the day", `${fmt(p.yards, p.yards % 1 ? 1 : 0)} yd³`, `${p.loads} loads for ${p.orders.length} sites`],
      ["A pour stops too long", days(p.paused), `of ${p.days}${p.refused ? `, and a load is refused on ${p.refused}` : ""}`, p.paused > 10 ? "hold" : p.paused ? undefined : "go"],
      p.short ? ["An order comes up short", days(p.short), `of ${p.days}, by closing time`, "hold"] : ["Trucks out at once", String(p.out), "at most, on nine days in ten"],
      p.home === null ? ["Last truck home", "None went out"] : ["Last truck home", clock(p.home), "or sooner, on nine days in ten"],
    ])}</div></div>`;
  },
  shot: (s) => ({ args: args(s.by), files: { "day.json": input(s) } }),
});
