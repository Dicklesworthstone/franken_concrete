/** `load limits` on a real city: one mixer against every rated bridge in the middle of Pittsburgh, in one call. */
import { records, type Bridge } from "../records";
import { clamp, esc, figure, fmt, num, pct } from "./lib";

export interface State {
  yards: number;
  /** Which of the inventory's two ratings to hold the truck to. */
  by: "daily" | "most";
  /** The bridge being looked at. */
  at: string;
}
const EMPTY = 30_000;
const PER_YARD = 4_000;
export const weight = (yards: number) => EMPTY + PER_YARD * yards;

const rule = { id: "nbi/rating", edition: "2024", source: "FHWA National Bridge Inventory, items 64 and 66", precedence: ["nbi/rating"] };
const input = (s: State, bridges: Bridge[]) => ({
  schema: "fconc.load.limits.v1",
  units: { mass: "lb", spacing: "ft", volume: "yd3" },
  context: { vehicle: "mixer", route_segments: ["pittsburgh"], at_us: "0", axle_count: "5", route_rule: rule },
  gross: {
    tare: { value: String(EMPTY), uncertainty: "0", evidence: "scale/empty" },
    batches: [{ value: String(PER_YARD * s.yards), uncertainty: "0", evidence: "scale/batch" }],
    retained: { value: "0", uncertainty: "0", evidence: "scale/drum" },
    fuel_water: { value: "0", uncertainty: "0", evidence: "scale/fuel" },
  },
  required_constraints: bridges.map((b) => b.id),
  constraints: bridges.map((b) => ({ id: b.id, kind: "Posting", scope: { kind: "Gross" }, rule, limit: { kind: "Fixed", value: String(b[s.by]) }, observation: null, permit: null })),
});

export interface Data {
  bridges: Bridge[];
  /** Pounds over the rating, for each bridge the engine turned down. */
  over: Map<string, number>;
}
/** The busiest first: those are the ones a dispatcher would route over. */
const refused = (d: Data) => {
  const named = new Set<string>();
  // A bridge with two decks is listed twice in the record. One row is enough here.
  return d.bridges.filter((b) => d.over.has(b.id)).sort((a, b) => b.cars - a.cars || d.over.get(b.id)! - d.over.get(a.id)!).filter((b) => !named.has(b.name) && named.add(b.name));
};
const [LO, HI] = [20_000, 160_000];

export default figure<State, Data>({
  state: { yards: 10, by: "daily", at: "" },
  async run(ask, s) {
    const { bridges } = await records.load("pittsburgh");
    const { data } = await ask(["load", "limits", "--input", "pittsburgh.json"], { "pittsburgh.json": input(s, bridges) });
    const over = new Map<string, number>();
    for (const c of data.constraints) if (c.verdict !== "Compliant") over.set(c.id, num(c.observed.upper) - num(c.limit.lower));
    return { bridges, over };
  },
  show: { yards: (v) => `${fmt(v, v % 1 ? 1 : 0)} yd³` },
  say(s, d) {
    const b = d.bridges.find((b) => b.id === s.at);
    if (b) {
      const over = d.over.get(b.id);
      const room = Math.floor(((b[s.by] - EMPTY) / PER_YARD) * 2) / 2;
      return over
        ? `<b>${esc(b.name)}: ${fmt(over)} lb over its ${s.by === "daily" ? "everyday rating" : "absolute most"}.</b> ${room > 0 ? `This truck fits it with ${fmt(room, room % 1 ? 1 : 0)} yards aboard.` : "This truck is over it even empty."}`
        : `<b>${esc(b.name)}: clear.</b> It has ${fmt(b[s.by] - weight(s.yards))} lb to spare.`;
    }
    return d.over.size
      ? `<b>${d.over.size} of ${d.bridges.length} bridges are rated below this truck.</b> It weighs ${fmt(weight(s.yards))} lb, and the engine checked every bridge in one call.`
      : `<b>All ${d.bridges.length} bridges are rated for it.</b> It weighs ${fmt(weight(s.yards))} lb, and the engine checked every bridge in one call.`;
  },
  view(s, d) {
    const lb = weight(s.yards);
    const dots = [...d.bridges].sort((a, b) => a[s.by] - b[s.by]);
    // Dots pile up where many bridges share a rating.
    const piles = new Map<number, number>();
    const strip = dots
      .map((b) => {
        const x = Math.round(clamp((b[s.by] - LO) / (HI - LO), 0, 1) * 60);
        const y = piles.get(x) ?? 0;
        piles.set(x, y + 1);
        return `<i class="${d.over.has(b.id) ? "no" : ""}${b.id === s.at ? " at" : ""}" style="--x:${x};--y:${y}"></i>`;
      })
      .join("");
    const tallest = Math.max(...piles.values());
    const rows = refused(d).slice(0, 5);
    const at = d.bridges.find((b) => b.id === s.at);
    if (at && !rows.includes(at)) rows.splice(4, 1, at);
    return `<div class="tally"><b class="${d.over.size ? "no" : "go"}">${d.over.size}</b><span>of ${d.bridges.length} bridges<br>say no</span></div>
<div class="strip" style="--n:${tallest}" aria-hidden="true"><div>${strip}<s style="left:${pct(clamp(lb, LO, HI), LO, HI)}"><em>${fmt(lb)} lb</em></s></div><p><span>${fmt(LO / 1000)}k</span><span>what each bridge may carry</span><span>${fmt(HI / 1000)}k+</span></p></div>
<ul class="spans">${rows
      .map((b) => {
        const over = d.over.get(b.id);
        return `<li><button type="button" data-set="${esc(JSON.stringify({ at: b.id === s.at ? "" : b.id }))}" aria-pressed="${b.id === s.at}"><b>${esc(b.name)}</b><em class="${over ? "no" : "go"}">${over ? `${fmt(over)} lb over` : "clear"}</em><small>Built ${b.built} · ${fmt(b.cars)} vehicles a day</small></button></li>`;
      })
      .join("") || `<li class="none">Nothing in the way at this weight.</li>`}</ul>`;
  },
  shot: (s, d) => ({ args: ["load", "limits", "--input", "pittsburgh.json"], files: { "pittsburgh.json": input(s, d.bridges) } }),
  scene: (s, d) => ({ at: s.at, over: Object.fromEntries(d.over) }),
});
