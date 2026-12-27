/**
 * `load adjust`: how much water a load may still get at the site. The engine keeps two books, the ticket's and the
 * drum's, and lets each pull at the hose in or refuses it by the order's own rule.
 */
import { figure, fmt, num, pct, reads, type Ask } from "./lib";

export interface State {
  /** Gallons the crew asks for, five at a pull. */
  ask: number;
  /** Points of moisture in the sand that nobody wrote down. */
  sand: number;
  /** Cubic yards already out of the truck. */
  out: string;
  /** Whether the plant measured the sand, and left its extra water off the batch. */
  probe: boolean;
}
export interface Data {
  /** For each pull, why the engine refused it, or null. */
  pulls: (string | null)[];
  /** Pounds of water for a pound of cement, at the end. */
  ticket: number;
  drum: number;
  /** Gallons on top of the batch: what the order has room for, and what the sand brought. */
  room: number;
  extra: number;
}
/** The load, in pounds: ten yards with 564 lb of cement and ash in each. The sand is weighed bone dry here. */
export const LOAD = { yards: 10, cement: 5640, sand: 13_000, stone: 17_800, batched: 0.42, most: 0.45 };
/** What the ticket says of the sand, and what the grains drink, as shares of its dry weight. */
const [BOOKED, DRINKS, STONE] = [0.05, 0.01, 0.006];
export const GALLON = 8.33;
export const PULL = 5;
export const TURNS = 30;

const GRAMS = 453.59237;
const kg = (lb: number) => (Math.round(lb * GRAMS) / 1000).toFixed(3);
/** The engine holds the whole against its parts, to the gram. */
const whole = (lb: number) => (Math.ceil(lb * GRAMS + 2) / 1000).toFixed(3);

/** What the engine gets. The crew only opens the hose where it was let, which `pulls` knows from asking first. */
export function input(s: State, pulls?: Data["pulls"]) {
  const water = LOAD.batched * LOAD.cement;
  const extra = (s.sand / 100) * LOAD.sand;
  const metered = water - (BOOKED - DRINKS) * LOAD.sand;
  const rest = LOAD.cement + LOAD.sand * (1 + BOOKED) + LOAD.stone * (1 + STONE);
  const [ticket, drum] = [rest + metered, rest + metered + (s.probe ? 0 : extra)];
  const out = Number(s.out) / LOAD.yards;
  const gallons = kg(PULL * GALLON);
  return {
    schema: "fconc.load.adjust.v1",
    protocol: {
      source: "sim/ten-yards/water-clause",
      edition: "v1",
      mode: { kind: "Incremental", max_discharged_fraction: "0.03" },
      max_wcm: String(LOAD.most),
      max_total_kg: null,
      authorizers: ["foreman"],
      permits: [{ location: "Site", automated: false, earliest_s: "0", latest_s: "5400", increment_max_kg: null }],
      min_mixing_revs: String(TURNS),
    },
    measured: { mass_kg: whole(ticket), cementitious_kg: kg(LOAD.cement), dosage_water_kg: kg(water) },
    physical: {
      mass_kg: whole(drum),
      cementitious_kg: kg(LOAD.cement),
      metered_kg: kg(metered - (s.probe ? extra : 0)),
      ...{ ice_kg: "0", admixture_water_kg: "0", wash_water_kg: "0", wash_solids_kg: "0" },
      aggregates: [
        { oven_dry_kg: kg(LOAD.sand), moisture: (BOOKED + s.sand / 100).toFixed(3), absorption: String(DRINKS) },
        { oven_dry_kg: kg(LOAD.stone), moisture: String(STONE), absorption: String(STONE) },
      ],
      uptake: "Delayed",
    },
    events: [
      ...(out ? [{ kind: "measured_discharge", id: "out", kg: kg(ticket * out) }, { kind: "actual_discharge", id: "out-of-drum", kg: kg(drum * out) }] : []),
      ...Array.from({ length: s.ask / PULL }, (_, i) => [
        { kind: "admit", id: `pull-${i + 1}`, authority: "foreman", kg: gallons, location: "Site", automated: false, elapsed_s: String(2400 + 180 * i) },
        ...(pulls?.[i] === null
          ? [
              { kind: "actual_add", id: `hose-${i + 1}`, authority: "foreman", kg: gallons },
              { kind: "mixing", id: `turns-${i + 1}`, increment: `pull-${i + 1}`, revolutions: String(TURNS) },
              { kind: "sample", id: `slump-${i + 1}`, increment: `pull-${i + 1}` },
            ]
          : []),
      ]).flat(),
    ],
  };
}
const args = ["load", "adjust", "--input", "load.json"];

/** Asks for every pull, and then plays the load once more with the hose open only for those that were let in. */
async function admitted(ask: Ask, s: State) {
  const pour = async (pulls: Data["pulls"]) => (await ask(args, { "load.json": input(s, pulls) })).data;
  const first = await pour(Array(s.ask / PULL).fill(null));
  const pulls: Data["pulls"] = first.events.filter((e: any) => e.kind === "admit").map((e: any) => (e.admitted ? null : String(e.reason)));
  return { pulls, data: pulls.every((p) => p === null) ? first : await pour(pulls) };
}

/* ---------- Drawing ---------- */
const MOST = 55;
const at = (gallons: number) => pct(Math.min(gallons, MOST), 0, MOST);
const wide = (from: number, to: number) => `left:${at(from)};width:${pct(Math.min(to, MOST) - from, 0, MOST)}`;
const ratio = (v: number) => fmt(v, 3);
const gal = (v: number) => fmt(v, 1);

function row(name: string, value: number, extra: number, d: Data, asked: boolean) {
  let to = extra;
  const pulls = d.pulls
    .map((why) => {
      if (why !== null && !asked) return "";
      const from = to;
      to += PULL;
      return `<i class="${why === null ? "in" : "no"}" style="${wide(from, to)}">${why === null ? "" : "✕"}</i>`;
    })
    .join("");
  const end = extra + PULL * d.pulls.filter((p) => p === null).length;
  const over = value > LOAD.most;
  return `<li class="${over ? "over" : ""}"><p><span>${name}</span><b>${ratio(value)}</b></p><div>${extra ? `<i class="sand" style="${wide(0, extra)}"></i>` : ""}${pulls}${over ? `<s style="${wide(d.room, end)}"></s>` : ""}</div></li>`;
}

export default figure<State, Data>({
  state: { ask: 15, sand: 1, out: "0", probe: false },
  needs: "load adjust",
  async run(ask, s) {
    const { data, pulls } = await admitted(ask, s);
    const last = data.events.at(-1);
    const lb = (f: any) => num(f) * (1000 / GRAMS);
    const { measured, physical } = data.events.filter((e: any) => /discharge/.test(e.kind)).at(-1) ?? data.initial;
    return {
      pulls,
      ticket: num(last.measured.wcm),
      drum: num(last.physical.wcm),
      room: lb(measured.wcm_margin_kg) / GALLON,
      extra: Math.max(0, lb(physical.dosage_water_kg) - lb(measured.dosage_water_kg)) / GALLON,
    };
  },
  show: {
    ask: (v) => `${v} gallons`,
    sand: (v) => (v ? `${v} point${v === 1 ? "" : "s"} wetter` : "as on the ticket"),
  },
  say(s, d) {
    const poured = PULL * d.pulls.filter((p) => p === null).length;
    const why = d.pulls.find((p) => p !== null);
    const extra = (s.sand / 100) * (LOAD.sand / GALLON) * (1 - Number(s.out) / LOAD.yards);
    if (why && /window/.test(why)) return `<b>The hose stays shut.</b> ${s.out === "1" ? "A yard is" : `${s.out} yards are`} out of the truck, and this order allows water only until about a quarter yard is.`;
    const over = d.drum > LOAD.most ? ` The sand brought ${gal(d.extra)} gallons that nobody wrote down, so the drum is already at ${ratio(d.drum)}.` : "";
    if (why) return `<b>The engine stops the hose after ${poured} gallons.</b> The next ${PULL} would take the ticket past ${LOAD.most}.${over}`;
    if (!s.sand) return `<b>Ticket and drum agree at ${ratio(d.ticket)}.</b> The sand is as wet as the ticket says, and there is room for ${gal(d.room - poured)} more gallons.`;
    if (s.probe) return `<b>Ticket and drum agree at ${ratio(d.ticket)}.</b> The plant measured the sand and left its ${gal(extra)} extra gallons off the batch, so the hose has all of its room.`;
    return `<b>The ticket says ${ratio(d.ticket)}, and the drum is at ${ratio(d.drum)}.</b> The sand brought ${gal(d.extra)} gallons that nobody wrote down, ${d.drum > LOAD.most ? `so the load is past the ${LOAD.most} of the order` : `and the load is still under the ${LOAD.most} of the order`}.`;
  },
  view(s, d) {
    const pulls = d.pulls.filter((p) => p === null).length;
    const more = d.extra + PULL * pulls;
    const shut = d.pulls.some((p) => p && /window/.test(p));
    /** What is left of the order's room, by either book. */
    const rest = (name: string, used: number): [string, string, string, "hold" | "go"] => {
      const by = d.room - used;
      return [name, shut || by < 0 ? "None" : `${gal(by)} gal`, by < 0 ? `${gal(-by)} gallons over` : shut ? "too much is out already" : `of ${gal(d.room)}`, shut || by < 0 ? "hold" : "go"];
    };
    const line = (name: string, value: string) => `<div><dt>${name}</dt><dd>${value}</dd></div>`;
    return `<div class="twobooks" aria-hidden="true"><div class="slip10"><p>Delivery ticket<b>${LOAD.yards} yd³</b></p><dl>${line("Cement and ash", `${fmt(LOAD.cement)} lb`)}${line("Sand, moisture", `${fmt(100 * BOOKED + (s.probe ? s.sand : 0), 1)}%`)}${line("Water to cement", ratio(LOAD.batched))}${line("Most allowed", ratio(LOAD.most))}${line("Room at the site", `${gal(d.room)} gal`)}</dl><ol>${d.pulls
      .map((p) => `<li class="${p === null ? "" : "no"}">${p === null ? `+ ${PULL} gal, ${TURNS} turns` : `${PULL} gal refused`}</li>`)
      .join("")}</ol></div><div class="hosed"><p class="yl">water on top of the batch, in gallons</p><div class="both"><ul>${row("On the ticket", d.ticket, 0, d, true)}${row("In the drum", d.drum, d.extra, d, false)}</ul><b class="cap" style="left:${at(d.room)}"><span>${LOAD.most}, the order’s limit</span></b></div><div class="scale">${[0, 10, 20, 30, 40, 50].map((v) => `<i style="left:${at(v)}">${v}</i>`).join("")}</div><ul class="key"><li><i class="in"></i>From the hose</li><li><i class="sand"></i>From wetter sand</li><li><i class="past"></i>Past the limit</li><li><i class="no"></i>Refused</li></ul></div></div>${reads([
      rest("Room left, says the ticket", PULL * pulls),
      rest("Room left in the drum", more),
      ["More slump", `${fmt(more / (LOAD.yards - Number(s.out)), 1)} in`, "about an inch for a gallon a yard"],
      ["Mixing it in", `${TURNS * pulls} turns`, `${TURNS} after every pull`],
    ])}`;
  },
  shot: (s, d) => ({ args, files: { "load.json": input(s, d.pulls) } }),
});
