/**
 * One morning at a small ready-mix plant, as the input `fconc dispatch economics` takes: one plant, four trucks, three
 * jobs, 45 cubic yards, and a discharge term, a weight limit, a permit and a driver for every load. The hero and the
 * dispatch chapter both run it.
 *
 * A weight reading only counts when it is taken after the batch finishes and before the truck leaves. Nobody knows
 * those times until the day has been played, so `play` runs the day, takes each reading at the time the engine reports,
 * and runs it again until the times stop moving.
 */

export type Ask = (args: string[], files: Record<string, unknown>) => Promise<{ exit: number; data: any; refusal?: any }>;

const MIN = 60_000_000;
const us = (minutes: number) => String(Math.round(minutes * MIN));
export const minutes = (micros: string | null | undefined) => (micros == null ? null : Number(micros) / MIN);

export interface Day {
  /** Extra minutes every batch takes. */
  slow: number;
  /** Minutes the plant is down, from 07:14. */
  outage: number;
  /** A bridge on the footing road is posted at 56,000 lb. */
  posted: boolean;
  /** Truck 3's permit lapses at 07:30. */
  permit: boolean;
  /** Truck 4's driver came on shift thirteen and a half hours ago. */
  driver: boolean;
}
export const calm: Day = { slow: 0, outage: 0, posted: false, permit: false, driver: false };
/** Which of the four switches at the top of the page are thrown, as `1010`. */
export const thrown = (d: Day) => [d.outage > 0, d.posted, d.permit, d.driver].map(Number).join("");

/** The clock on the wall when the day starts. */
export const OPENS = 7 * 60;
export const clock = (minute: number) => {
  const t = Math.round(OPENS + minute);
  return `${String(Math.floor(t / 60)).padStart(2, "0")}:${String(((t % 60) + 60) % 60).padStart(2, "0")}`;
};

const BATCH = 6;
const WASH = 4;
const TURN = 4;
/** What the purchaser's order allows between first contact and the start of discharge. */
export const TERM = 60;
export const OUTAGE_AT = 14;
const PERMIT_LAPSES = 30;
const UNTIL = 300;

export const sites = {
  tower: { name: "Tower deck", out: 18, back: 16 },
  footing: { name: "Footing", out: 12, back: 10 },
  slab: { name: "Warehouse slab", out: 22, back: 20 },
} as const;
export type Site = keyof typeof sites;

export interface Load {
  pour: Site;
  id: string;
  yards: number;
  unload: number;
  truck: string;
  /** Planned batch start, minutes after opening. */
  at: number;
}
export const loads: Load[] = [
  { pour: "tower", id: "1", yards: 8, unload: 12, truck: "T1", at: 0 },
  { pour: "footing", id: "1", yards: 7, unload: 10, truck: "T2", at: 6 },
  { pour: "tower", id: "2", yards: 8, unload: 12, truck: "T3", at: 12 },
  { pour: "slab", id: "1", yards: 8, unload: 12, truck: "T4", at: 18 },
  { pour: "tower", id: "3", yards: 8, unload: 12, truck: "T2", at: 52 },
  { pour: "slab", id: "2", yards: 6, unload: 10, truck: "T1", at: 60 },
];
export const trucks = ["T1", "T2", "T3", "T4"];
export const yards = loads.reduce((n, l) => n + l.yards, 0);

/** How the day will be run: which truck takes each load, and which road the footing goes by. */
export interface Plan {
  loads: Load[];
  /** Send the footing the long way, over a bridge that carries a full truck. */
  detour: boolean;
}
export const booked: Plan = { loads, detour: false };
export const LONG_WAY = { out: 19, back: 17 };
const key = (l: { pour: string; id?: string; load?: string }) => `${l.pour}/${l.id ?? l.load}`;

function routes(day: Day, { loads, detour }: Plan) {
  const roads = { ...sites, footing: detour ? LONG_WAY : sites.footing };
  return {
    schema: "fconc.dispatch.simulate.routes.v1",
    snapshot: {
      schema: "fconc.dispatch.routes.v1",
      as_of_us: "0",
      resources: [
        { id: "plant", kind: "plant", slots: "1" },
        ...Object.keys(sites).map((s) => ({ id: `pump-${s}`, kind: "pump", slots: "1" })),
        ...trucks.map((t) => ({ id: t, kind: "truck", slots: "1" })),
      ],
      commitments: [],
      routes: Object.entries(roads).map(([s, r]) => ({ id: `road-${s}`, plant: "plant", pump: `pump-${s}`, outbound_us: us(r.out), inbound_us: us(r.back) })),
      shifts: trucks.map((t) => ({
        truck: t,
        plant: "plant",
        end_us: us(480),
        turnaround_us: us(TURN),
        batch_starts_us: loads.filter((l) => l.truck === t).map((l) => us(l.at)),
      })),
      pours: (Object.keys(sites) as Site[]).map((s) => ({
        id: s,
        pump: `pump-${s}`,
        opens_us: "0",
        closes_us: us(UNTIL),
        max_gap_us: null,
        loads: loads
          .filter((l) => l.pour === s)
          .map((l) => ({
            id: l.id,
            volume_yd3: String(l.yards),
            batching_us: us(BATCH),
            unloading_us: us(l.unload),
            washout_us: us(WASH),
            site_holds_us: ["0"],
            eligible: [{ route: `road-${s}`, truck: l.truck, max_yd3: "9" }],
          })),
      })),
    },
    strategy: "repair",
    until_us: us(UNTIL),
    delays: day.slow
      ? loads.map((l) => ({ pour: l.pour, load: l.id, batching_us: us(day.slow), outbound_us: "0", unloading_us: "0", inbound_us: "0" }))
      : [],
    outages: day.outage ? [{ id: "plant-down", resource: "plant", start_us: us(OUTAGE_AT), end_us: us(OUTAGE_AT + day.outage) }] : [],
    cancellations: [],
    desk_ranks: [],
  };
}

function ticketed(day: Day, plan: Plan) {
  return {
    schema: "fconc.dispatch.simulate.ticketed.v1",
    simulation: routes(day, plan),
    tickets: plan.loads.map((l) => ({
      pour: l.pour,
      load: l.id,
      edition: "C94-21",
      source: "purchaser",
      anchor: "first-contact",
      assessment: "start",
      valid_from_us: "0",
      valid_until_us: us(UNTIL),
      limit_min: String(TERM),
      limit_revs: null,
      first_contact: "batch_start",
      readings: null,
      release_forecast: null,
    })),
  };
}

const rule = (name: string) => ({ id: `sim/${name}`, edition: "sim-v1", source: "supplied/simulation-only", precedence: [`sim/${name}`] });
/** What a truck weighs on the scale: about 3,900 lb of concrete to the cubic yard. */
const batchLb = (l: Load) => 3900 * l.yards;

function audit(l: Load, day: Day, at: number, detour: boolean) {
  const segments = [`${l.pour}:mile-1`, `${l.pour}:mile-2`];
  const seen = (name: string) => `sim/${l.truck}/${l.pour}-${l.id}/${name}`;
  const lapses = day.permit && l.truck === "T3" ? PERMIT_LAPSES : UNTIL;
  return {
    schema: "fconc.load.limits.v1",
    units: { mass: "lb", spacing: "ft", volume: "yd3" },
    context: { vehicle: l.truck, route_segments: segments, at_us: us(at), axle_count: "5", route_rule: rule("route-rule") },
    gross: {
      tare: { value: "30000", uncertainty: "20", evidence: seen("tare") },
      batches: [{ value: String(batchLb(l)), uncertainty: "20", evidence: seen("batch-scale") }],
      retained: { value: "200", uncertainty: "5", evidence: seen("retained") },
      fuel_water: { value: "350", uncertainty: "5", evidence: seen("fuel-water") },
    },
    required_constraints: ["bridge", "posting", "permit", "drum"],
    constraints: [
      {
        id: "bridge",
        kind: "Bridge",
        scope: { kind: "Gross" },
        rule: rule("bridge"),
        limit: {
          kind: "Bridge",
          spacing_ft: { value: "35", uncertainty: "0", evidence: seen("axle-spacing") },
          rounding: { tie: "HalfUp", table_edition: "sim-nearest-500-v1" },
          spacing_convention: { kind: "MeasuredInterval" },
        },
        observation: null,
        permit: null,
      },
      { id: "posting", kind: "Posting", scope: { kind: "Gross" }, rule: rule("posting"), limit: { kind: "Fixed", value: day.posted && l.pour === "footing" && !detour ? "56000" : "72000" }, observation: null, permit: null },
      {
        id: "permit",
        kind: "Permit",
        scope: { kind: "Gross" },
        rule: rule("permit"),
        limit: { kind: "Fixed", value: "74000" },
        observation: null,
        permit: { evidence: seen("permit"), vehicle: l.truck, route_segments: segments, valid_from_us: "0", valid_until_us: us(lapses) },
      },
      {
        id: "drum",
        kind: "Drum",
        scope: { kind: "DrumVolume" },
        rule: rule("drum"),
        limit: { kind: "Fixed", value: "9" },
        observation: { value: String(l.yards), uncertainty: "0", evidence: seen("drum") },
        permit: null,
      },
    ],
  };
}

const DAY = 24 * 60;
/** Off duty for two days, then on shift for `on` minutes when the morning starts. */
function driver(truck: string, on: number) {
  const id = `driver-${truck}`;
  return {
    history: {
      schema: "fconc.driver.clocks.v1",
      driver: id,
      as_of_us: "0",
      coverage: { start_us: us(-2 * DAY), end_us: "0" },
      rule: { id: "sim/federal-property-carrier", source: "supplied/49-CFR-395", edition: "2025", valid_from_us: us(-2 * DAY), valid_until_us: us(DAY) },
      cycle: "SixtyInSeven",
      carrier_day_origin_us: "0",
      records_evidence: `sim/${id}/complete-history`,
      reporting_location: "plant",
      segments: [
        { id: "rest", start_us: us(-2 * DAY), end_us: us(-on), duty: { kind: "OffDuty" }, max_air_miles: "0", evidence: `sim/${id}/rest` },
        { id: "work", start_us: us(-on), end_us: "0", duty: { kind: "OnDuty" }, max_air_miles: "0", evidence: `sim/${id}/work` },
      ],
      short_haul: [],
      ready_mixed: true,
      construction_restart: null,
    },
    staffed_until_us: us(UNTIL),
    standby_max_air_miles: "0",
    evidence: `sim/${id}/staffed`,
  };
}

/** When a load's batch finished and its truck stood ready to leave, minutes after opening. */
export interface Release {
  batched: number;
  leaves: number;
}

export function qualified(day: Day, releases: Map<string, Release>, plan: Plan = booked) {
  const { loads, detour } = plan;
  return {
    schema: "fconc.dispatch.simulate.driver-qualified.v1",
    simulation: {
      schema: "fconc.dispatch.simulate.load-qualified.v1",
      simulation: ticketed(day, plan),
      route_segments: Object.keys(sites).map((s) => ({ route: `road-${s}`, segments: [`${s}:mile-1`, `${s}:mile-2`] })),
      load_evidence: loads.map((l) => {
        const r = releases.get(key(l)) ?? { batched: l.at + BATCH, leaves: l.at + BATCH };
        return {
          pour: l.pour,
          load: l.id,
          route: `road-${l.pour}`,
          volume_yd3: String(l.yards),
          observed_at_us: us(r.batched),
          available_at_us: us(r.batched),
          valid_until_us: us(r.leaves + 5),
          audit: audit(l, day, r.leaves, detour),
        };
      }),
    },
    driver_clocks: trucks.map((t) => driver(t, day.driver && t === "T4" ? 13.5 * 60 : 60)),
    driver_assignments: loads.map((l) => ({
      pour: l.pour,
      load: l.id,
      driver: `driver-${l.truck}`,
      truck: l.truck,
      route: `road-${l.pour}`,
      max_air_miles: "25",
      evidence: `sim/driver-${l.truck}/${l.pour}-${l.id}`,
    })),
  };
}

/** The made-up contract the losses are priced under, in dollars. The engine counts in millionths of one. */
export const contract = { delayPerMin: 3, unserved: 900, returnedPerYard: 60, handling: 40 };
const usd = (v: number) => String(Math.round(v * 1e6));
const terms = () => ({
  project: "a".repeat(64),
  period: { start_us: "0", end_us: us(UNTIL + 1) },
  money: { currency: "USD", nominal_year: 2026, basis: "delivered" },
  discounts: [
    { at_us: "0", factor: "1" },
    { at_us: us(UNTIL), factor: "1" },
  ],
  terms: loads.map((l) => ({
    pour: l.pour,
    load: l.id,
    promised_by_us: us(l.at + BATCH + sites[l.pour].out + l.unload + 5),
    initial_service_quanta: usd(100),
    delay_quanta_per_us: String(contract.delayPerMin / 60),
    unserved_quanta: usd(contract.unserved),
    cancellation_quanta: usd(contract.unserved),
    initial_return_quanta: usd(contract.handling),
    return_quanta_per_yd3: usd(contract.returnedPerYard),
  })),
  payments: [],
});

export interface Trip {
  pour: Site;
  load: string;
  truck: string;
  yards: number;
  status: string;
  /** The refusal that held it, such as FCONC-REF-104. */
  code: string | null;
  reason: string | null;
  planned: Record<string, number | null>;
  actual: Record<string, number | null>;
}
export interface Played {
  delivered: number;
  held: number;
  unbatched: number;
  /** Dollars the day's losses come to under the supplied contract. */
  cost: number;
  trips: Trip[];
  events: number;
  input: unknown;
  runs: number;
  data: any;
}

const times = (row: any): Record<string, number | null> =>
  Object.fromEntries(
    Object.entries(row ?? {})
      .filter(([k]) => k.endsWith("_us"))
      .map(([k, v]) => [k.slice(0, -3), minutes(v as string | null)]),
  );

/** Plays the day until the scale readings and the times they were taken at agree. */
export async function play(ask: Ask, day: Day, plan: Plan = booked): Promise<Played> {
  let releases = new Map<string, Release>();
  let input: unknown;
  let data: any;
  let runs = 0;
  for (let settled = false; !settled; ) {
    if (++runs > 8) throw Error("the day did not settle in 8 runs");
    input = { schema: "fconc.dispatch.economics.v1", simulation: qualified(day, releases, plan), contract: terms() };
    const r = await ask(["dispatch", "economics", "--input", "day.json"], { "day.json": input });
    if (r.exit !== 0) throw Error(`dispatch economics exited ${r.exit}: ${JSON.stringify(r.refusal ?? r.data).slice(0, 600)}`);
    data = r.data;
    const next = new Map<string, Release>();
    for (const e of data.execution.events) {
      const at = minutes(e.at_us)!;
      if (e.kind === "BatchCompleted") next.set(key(e), { batched: at, leaves: Infinity });
      else if (e.kind === "Departed" || e.kind === "Held") {
        const r = next.get(key(e));
        if (r) r.leaves = Math.min(r.leaves, at);
      }
    }
    settled = [...next].every(([k, v]) => releases.get(k)?.batched === v.batched && releases.get(k)?.leaves === v.leaves);
    releases = next;
  }
  const x = data.execution;
  const refused = new Map<string, { code: string; reason: string | null }>();
  for (const list of [x.ticket_checks, x.load_checks, x.driver_checks])
    for (const c of list ?? [])
      if (c.refusal && !refused.has(key(c))) refused.set(key(c), { code: c.refusal, reason: c.reason ?? c.findings?.[0]?.detail ?? null });
  const open = data.totals.open_liability_pv.quanta;
  return {
    delivered: Number(x.volume_balance.delivered_yd3),
    held: Number(x.volume_balance.retained_yd3),
    unbatched: Number(x.volume_balance.unbatched_yd3),
    cost: Number(open.numerator) / Number(open.denominator) / 1e6,
    trips: plan.loads.map((l) => {
      const row = x.loads.find((r: any) => key(r) === key(l));
      return {
        pour: l.pour,
        load: l.id,
        truck: l.truck,
        yards: l.yards,
        status: row?.status ?? "Waitlisted",
        code: refused.get(key(l))?.code ?? null,
        reason: refused.get(key(l))?.reason ?? row?.hold_reason ?? null,
        planned: times(row?.planned),
        actual: times(row?.actual),
      };
    }),
    events: x.events.length,
    input,
    runs,
    data,
  };
}
