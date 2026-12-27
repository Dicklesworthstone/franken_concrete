/**
 * `yield audit`: a slab that comes up short. The engine turns what went on the scales and what a measure of fresh
 * concrete weighs into the yards that really came. What is missing after that went into ground that sits too low.
 */
import { clamp, figure, fmt, num, pct, reads } from "./lib";

export interface State {
  /** Pounds that a cubic foot of the fresh concrete weighs. */
  pcf: number;
  /** Inches that the ground sits too low. */
  low: number;
}
export interface Data {
  /** Cubic yards that each truck brought, and what one yard on the ticket came to. */
  trucks: number[];
  relative: number;
}
/** A slab of 108 by 24 feet and 4 inches takes 32 yards, which come in four trucks. */
export const SLAB = { long: 108, wide: 24, thick: 4, trucks: 4, yards: 8 };
/** A load for 8 yards, as in CIP 8, and what a cubic foot of it weighs when it makes exactly 8. */
export const BATCH = { cement: 3620, ash: 920, stone: 14_400, sand: 11_200, water: 2080 };
export const POUNDS = Object.values(BATCH).reduce((a, b) => a + b);
const PLANNED = (POUNDS / (SLAB.yards * 27)).toFixed(2);
const ordered = SLAB.trucks * SLAB.yards;
/** Cubic yards that the slab takes at a depth in inches. */
export const takes = (inches: number) => (SLAB.long * SLAB.wide * inches) / 12 / 27;

export function input(s: State) {
  const HOUR = 3_600_000_000;
  const stock = (lb: number) => ({ low: String(lb), high: String(lb) });
  return {
    schema: "fconc.yield.audit.v1",
    support: { plant: "sim-plant", silo: "cement-1", start_us: "0", end_us: String(2 * HOUR) },
    batch_scale: "hopper-1",
    stock: { opening_lb: stock(90_000), receipts_lb: "0", closing_lb: stock(90_000 - SLAB.trucks * BATCH.cement), other_withdrawals_lb: "0" },
    loads: Array.from({ length: SLAB.trucks }, (_, i) => ({
      id: `truck-${i + 1}`,
      batched_us: String((HOUR / 3) * (i + 1)),
      gross_lb: String(28_000 + POUNDS),
      tare_lb: "28000",
      components: Object.entries(BATCH).map(([id, lb]) => ({ id, lb: String(lb) })),
      design_cement_lb: String(BATCH.cement),
      ticketed_yd3: String(SLAB.yards),
      measured_pcf: String(s.pcf),
      reference_pcf: PLANNED,
    })),
  };
}
const args = ["yield", "audit", "--input", "loads.json"];

/* ---------- Drawing ---------- */
const EIGHTHS = ["", "⅛", "¼", "⅜", "½"];
const inches = (v: number) => `${Math.floor(v) || ""}${EIGHTHS[Math.round((v % 1) * 8)]}`;
/** The same for the typewriter face, whose small fractions nobody can read. */
const typed = (v: number) => [Math.floor(v) || "", ["", "1/8", "1/4", "3/8", "1/2"][Math.round((v % 1) * 8)]].filter(Boolean).join(" ");
const yd = (v: number) => fmt(v, 1);
const sum = (d: Data) => d.trucks.reduce((a, b) => a + b, 0);
/** Feet of the slab that a load covers. */
const feet = (yards: number, s: State) => (yards * 27) / ((SLAB.thick + s.low) / 12) / SLAB.wide;

const [LEFT, RIGHT] = [-1, 5];
function missing(name: string, v: number, why: string) {
  const [a, b] = [Math.min(0, v), Math.max(0, v)];
  return `<li><p><span>${v < -0.05 ? "Came on top of the tickets" : name}</span><b>${Math.abs(v) < 0.05 ? "nothing" : `${yd(Math.abs(v))} yd³`}</b></p><div><i class="${v < 0 ? "spare" : why}" style="left:${pct(a, LEFT, RIGHT)};width:${pct(b - a, 0, RIGHT - LEFT)}"></i></div></li>`;
}

export default figure<State, Data>({
  state: { pcf: 151, low: 0.125 },
  needs: "yield audit",
  async run(ask, s) {
    const { loads } = (await ask(args, { "loads.json": input(s) })).data;
    return { trucks: loads.map((l: any) => num(l.measured_yd3)), relative: num(loads[0].relative_yield) };
  },
  show: { pcf: (v) => `${fmt(v, 1)} lb/ft³`, low: (v) => (v ? `${typed(v)} in too low` : "as planned") },
  say(s, d) {
    const [came, needs] = [sum(d), takes(SLAB.thick + s.low)];
    const brought = came < ordered - 0.05 ? `brought ${yd(came)} of ${ordered} yards` : came > ordered + 0.05 ? `brought ${yd(came)} yards for ${ordered} on the tickets` : `brought the ${ordered} yards on their tickets`;
    const ground = s.low ? `low ground took ${yd(needs - ordered)} more than planned` : "the ground is where it should be";
    const bare = SLAB.long - feet(came, s);
    if (bare > 0.2) return `<b>The last ${fmt(bare, 1)} feet stay bare.</b> The four trucks ${brought}, and ${ground}.`;
    return `<b>The slab is full${came - needs > 0.05 ? `, with ${yd(came - needs)} yards to spare` : ""}.</b> The four trucks ${brought}, and ${ground}.`;
  },
  view(s, d) {
    const [came, needs] = [sum(d), takes(SLAB.thick + s.low)];
    const at = (ft: number) => pct(clamp(ft, 0, SLAB.long), 0, SLAB.long);
    let from = 0;
    const strips = d.trucks
      .map((yards, i) => {
        const to = Math.min(SLAB.long, from + feet(yards, s));
        const strip = `<i style="left:${at(from)};width:${at(to - from)}"><b>Truck ${i + 1}</b><small>${fmt(yards, 2)} yd³</small></i>`;
        from = to;
        return strip;
      })
      .join("");
    const bare = SLAB.long - from;
    const deep = 12.5;
    const [top, planned, real] = [6, 6 + SLAB.thick * deep, 6 + (SLAB.thick + s.low) * deep];
    const x = (ft: number) => (ft * 10).toFixed(1);
    return `<div class="barefloor" aria-hidden="true"><p class="yl">the slab from above, ${SLAB.long} by ${SLAB.wide} feet</p><div class="slab">${strips}${bare > 0.2 ? `<em style="left:${at(from)};width:${at(bare)}"></em>` : ""}</div>${
      bare > 0.2 ? `<p class="bare"><span>${fmt(bare, 1)} ft bare</span></p>` : `<p class="bare full"><span>covered to the end</span></p>`
    }<p class="yl">and from the side, with the depth enlarged</p><div class="side-on"><svg viewBox="0 0 1080 84" preserveAspectRatio="none"><path class="ground" d="M0 ${real}H1080V84H0z"/><path class="poured" d="M0 ${top}H${x(from)}V${real}H0z"/><path class="plan" d="M0 ${planned}H1080"/></svg></div><p class="depths"><span>${typed(SLAB.thick)} in planned</span><span class="${s.low ? "deeper" : ""}">${typed(SLAB.thick + s.low)} in poured</span></p><p class="yl">what is missing, in cubic yards</p><ul class="went">${missing("Never came in the trucks", ordered - came, "trucks")}${missing("Went into low ground", needs - ordered, "ground")}</ul><div class="scale">${[0, 1, 2, 3, 4, 5].map((v) => `<i style="left:${pct(v, LEFT, RIGHT)}">${v}</i>`).join("")}</div></div>${reads([
      ["Came in the trucks", `${yd(came)} yd³`, `of ${ordered} on the tickets`, came < ordered - 0.05 ? "hold" : "go"],
      ["A yard on the ticket", `${fmt(d.relative, 3)} yd³`, "the relative yield"],
      ["The slab takes", `${yd(needs)} yd³`, `at ${inches(SLAB.thick + s.low)} inches`],
      ["Still to order", came < needs ? `${fmt(Math.ceil((needs - came) * 4 - 1e-9) / 4, 2)} yd³` : "Nothing", came < needs ? "to the next quarter yard" : "the slab is full"],
    ])}`;
  },
  shot: (s) => ({ args, files: { "loads.json": input(s) } }),
});
