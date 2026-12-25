/** `dispatch economics` over the whole morning: planned against actual, load by load, and what the difference costs. */
import { calm, clock, minutes, play, TERM, yards, type Day, type Played, type Trip } from "../scenarios/day";
import { clamp, esc, figure, fmt, gantt, key, num, reads, tables, usd, type Bar, type Row, type Tables } from "./lib";

/** Why a load did not arrive, in words. */
export function why(t: Trip): string {
  if (t.code === "FCONC-REF-101") return `would pass ${TERM} minutes before it could discharge`;
  if (t.code === "FCONC-REF-102") return `reached the pump past its ${TERM} minutes`;
  if (t.code === "FCONC-REF-103") return "too heavy for the posted bridge";
  if (t.code === "FCONC-REF-104") return "permit lapses before it would arrive";
  if (t.code === "FCONC-REF-105") return "driver would pass the 14-hour limit";
  if (t.reason === "PredecessorUndelivered") return "the load before it never came";
  if (t.status !== "Delivered") return `Truck ${t.truck.slice(1)} is still full`;
  return "delivered";
}
export const loadName = (t: { pour: string; load: string }) => (t.pour === "footing" ? "Footing" : `${t.pour === "tower" ? "Deck" : "Slab"} load ${t.load}`);

const cap = (s: string) => s[0]!.toUpperCase() + s.slice(1);
export const summary = (p: Played) => {
  if (p.delivered === yards) return `<b>All ${yards} yards placed.</b> ${p.cost ? `Late arrivals cost ${usd(p.cost)}.` : "Every load arrived inside its 60\u00a0minutes."}`;
  const lost = [p.held && `${p.held} stayed in the drum`, p.unbatched && `${p.unbatched} were never batched`].filter(Boolean).join(" and ");
  return `<b>${p.delivered} of ${yards} yards placed.</b> ${cap(lost)}.`;
};

/** Six thin lanes over the clock, one for each load. */
export function lanes(trips: Trip[], outage: number, end: number) {
  const bar = (from: number | null | undefined, to: number | null | undefined, kind: string) =>
    from == null || to == null || to <= from || from > end ? "" : `<u class="${kind}" style="left:${((from / end) * 100).toFixed(2)}%;width:${(((Math.min(to, end) - from) / end) * 100).toFixed(2)}%"></u>`;
  return `${outage ? bar(14, 14 + outage, "down") : ""}${trips
    .map((t) => {
      const a = t.actual;
      if (a.batch == null) return `<div class="lane">${bar(t.planned.batch, t.planned.finish, "lost")}</div>`;
      if (a.depart == null) return `<div class="lane">${bar(a.batch, a.back_at_plant ?? end, "held")}</div>`;
      return `<div class="lane">${bar(a.batch, a.discharge, "live")}${bar(a.discharge, a.finish, "work")}</div>`;
    })
    .join("")}`;
}
/** One segment for each load, as wide as its yards. */
export const yardbar = (trips: Trip[]) => trips.map((t) => `<i class="${t.status === "Delivered" ? "" : t.actual.batch == null ? "lost" : "held"}" style="--y:${t.yards}"></i>`).join("");

/* ---------- The four gates, read off the engine's own checks ---------- */
interface Gate {
  share: number;
  value: string;
  of: string;
  ok: boolean;
}
const min = (us: string) => Number(us) / 60e6;
export function gates(p: Played): { trip: Trip; ticket?: Gate; weight?: Gate; permit?: Gate; driver?: Gate }[] {
  const x = p.data.execution;
  const last = (list: any[], t: Trip, stage: RegExp) => list.filter((c) => c.pour === t.pour && c.load === t.load && stage.test(c.stage)).at(-1);
  return p.trips.map((trip) => {
    const ticket = last(x.ticket_checks, trip, /Release/);
    const load = last(x.load_checks, trip, /Release/);
    const driver = last(x.driver_checks, trip, /Batch|Release/);
    const age = ticket && min(ticket.assessment_us) - min(ticket.clock.first_contact_us);
    const gross = load && num(load.audit.gross_lb.upper);
    const limits = load?.audit.constraints.filter((c: any) => c.kind !== "Drum").map((c: any) => num(c.limit.upper));
    const evidence = x.load_evidence.find((e: any) => e.pour === trip.pour && e.load === trip.load);
    const permit = evidence?.audit.constraints.find((c: any) => c.kind === "Permit").permit;
    const spare = load && min(permit.valid_until_us) - min(load.predicted_arrival_us);
    const start = driver && Number(driver.effective_clock.segments.find((s: any) => s.duty.kind !== "OffDuty").start_us);
    const window = driver && (Number(driver.predicted_driving_end_us) - start) / 3.6e9;
    return {
      trip,
      ticket: ticket && { share: age / TERM, value: fmt(age), of: `of ${TERM} min`, ok: ticket.accepted },
      weight: load && { share: gross / Math.min(...limits), value: fmt(gross), of: `of ${fmt(Math.min(...limits))}\u00a0lb`, ok: gross <= Math.min(...limits) },
      permit: load && { share: min(load.predicted_arrival_us) / min(permit.valid_until_us), value: spare < 0 ? `−${fmt(-spare)}` : fmt(spare), of: "min to spare", ok: spare >= 0 },
      driver: driver && { share: window / 14, value: fmt(window, 1), of: "of 14 h", ok: driver.admitted },
    };
  });
}
function board(p: Played) {
  const units: Record<string, string> = { Age: "Age, min", Weight: "Weight, lb", Permit: "Spare, min", Driver: "Day, h" };
  const cell = (g: Gate | undefined, name: string) =>
    g
      ? `<td class="${g.ok ? "ok" : "no"}" data-label="${name}" data-unit="${units[name]}"><b>${g.value}</b><small>${g.of}</small><i style="--v:${clamp(g.share, 0.02, 1).toFixed(3)}"></i></td>`
      : `<td class="off" data-label="${name}" data-unit="${units[name]}"><b>–</b><small>not reached</small><i style="--v:0"></i></td>`;
  return `<table class="board"><caption>At the gate, the minute each truck is ready to leave</caption><thead><tr><th scope="col">Load</th><th scope="col">Concrete’s age at the pump</th><th scope="col">Weight on the axles</th><th scope="col">Permit</th><th scope="col">Driver’s day</th><th scope="col">Outcome</th></tr></thead><tbody>${gates(p)
    .map(
      (g) =>
        `<tr class="${g.trip.status === "Delivered" ? "" : "held"}"><th scope="row">${loadName(g.trip)}<small>Truck ${g.trip.truck.slice(1)} · ${g.trip.yards}\u00a0yd³</small></th>${cell(g.ticket, "Age")}${cell(g.weight, "Weight")}${cell(g.permit, "Permit")}${cell(g.driver, "Driver")}<td class="end">${g.trip.status === "Delivered" ? "Placed" : `${g.trip.code ? `<code class="ref">${g.trip.code.slice(-3)}</code> ` : ""}${esc(cap(why(g.trip)))}`}</td></tr>`,
    )
    .join("")}</tbody></table>`;
}

/** How many yards get placed at each outage and each batching delay. A cell sets both sliders. */
function map(s: Day, m: Tables["mornings"]) {
  const [ox, sx] = [m.outages.at(-1)!, m.slows.at(-1)!];
  const [n, r] = [m.outages.length, m.slows.length];
  const cells = m.slows
    .flatMap((slow, j) => m.outages.map((outage, i) => ({ slow, outage, y: m.yards[j]![i]! })))
    .map((c) => `<i style="--v:${(c.y / yards).toFixed(3)}" data-set='${JSON.stringify({ outage: c.outage, slow: c.slow })}'>${c.y}</i>`)
    .join("");
  const x = ((s.outage / ox) * (n - 1) + 0.5) / n;
  const y = ((s.slow / sx) * (r - 1) + 0.5) / r;
  return `<div class="heat" aria-hidden="true"><p>Yards placed, out of ${yards}</p><div class="cells" style="--n:${n};--r:${r}">${cells}<s style="left:${(x * 100).toFixed(2)}%;top:${(y * 100).toFixed(2)}%"></s></div><div class="heat-x">${m.outages.map((v) => `<span>${v}</span>`).join("")}</div><div class="heat-y">${m.slows.map((v) => `<span>${v}</span>`).join("")}</div><small class="hx">minutes the plant is down</small><small class="hy">extra minutes a batch</small></div>`;
}

type Data = Played & { map: Tables["mornings"] };
export default figure<Day, Data>({
  state: { ...calm, outage: 60 },
  run: async (ask, s) => {
    const [p, t] = await Promise.all([play(ask, s), tables.load()]);
    return { ...p, map: t.mornings };
  },
  show: {
    outage: (v) => (v ? `${v} min, from 07:14` : "none"),
    slow: (v) => (v ? `+${v} min a batch` : "on time"),
  },
  say: (_, p) => summary(p),
  view(s, p) {
    const rows: Row[] = p.trips.map((t) => {
      const a = t.actual;
      const bars: Bar[] = [];
      const span = (from: number | null | undefined, to: number | null | undefined, kind: string, text?: string) => {
        if (from != null && to != null && to > from) bars.push({ from, to, kind, text });
      };
      if (t.planned.batch != null) bars.push({ from: t.planned.batch, to: t.planned.finish!, kind: "plan", title: `Planned: batch ${clock(t.planned.batch)}, done ${clock(t.planned.finish!)}` });
      if (a.depart != null) {
        span(a.batch, a.depart, "batch");
        span(a.depart, a.arrive_site, "road");
        span(a.arrive_site, a.discharge, "wait");
        span(a.discharge, a.finish, "work", `${t.yards}`);
        span(a.finish, a.back_at_plant, "home");
        bars.push({ from: a.batch! + TERM - 0.4, to: a.batch! + TERM + 0.4, kind: "limit", title: `${TERM} minutes after batching` });
      } else if (a.batch != null) {
        span(a.batch, a.back_at_plant ?? minutes(p.data.execution.stopped_at_us), "held", `${t.yards}`);
      }
      return { label: loadName(t), sub: `Truck ${t.truck.slice(1)}`, bars, tone: a.depart == null ? (t.code ? "hold" : "wait") : undefined };
    });
    return `<div class="day"><div>${gantt(rows, 0, 160, [0, 30, 60, 90, 120, 150].map((m) => [m, clock(m)]))}${key([
      ["plan", "Planned"],
      ["batch", "Batching"],
      ["road", "On the road"],
      ["work", "Placing"],
      ["held", "Held full"],
      ["limit", "60-minute limit"],
    ])}</div>${map(s, p.map)}</div>${board(p)}${reads([
      ["Placed", `${p.delivered}\u00a0yd³`, `of ${yards} ordered`, p.delivered === yards ? "go" : undefined],
      ["Held in a drum", `${p.held}\u00a0yd³`, p.held ? "batched, then refused" : "none", p.held ? "hold" : undefined],
      ["Never batched", `${p.unbatched}\u00a0yd³`, p.unbatched ? "no concrete wasted" : "none"],
      ["Losses", usd(p.cost), "under the example contract", p.cost ? "hold" : undefined],
    ])}`;
  },
  shot: (_, p) => ({ args: ["dispatch", "economics", "--input", "day.json"], files: { "day.json": p.input } }),
});
