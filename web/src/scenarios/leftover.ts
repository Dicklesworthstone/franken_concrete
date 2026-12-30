/**
 * Three made-up loads at the same price, from `fixtures/recon/plan_loads.json`: a full one, one that travels far, and a
 * small one that takes its time at the site. How long the small one stays and what its contract asks for the yards it is
 * short of are the reader's.
 */
import costs from "../../../fixtures/recon/plan_costs.json";
import book from "../../../fixtures/recon/plan_loads.json";
import billing from "../../../fixtures/recon/plan_billing.json";

export interface State {
  by: "hour" | "yard";
  /** Dollars for each yard that a load has less than `BELOW`. */
  short: number;
  /** Minutes from the small load's arrival until its drum is empty. */
  stays: number;
}
export interface Load {
  id: string;
  yards: number;
  /** Dollars. */
  billed: number;
  materials: number;
  truck: number;
  left: number;
  minutes: number;
  /** What is left for an hour of the truck and for a cubic yard. */
  hour: number;
  yard: number;
}

/** In the order of the page: the full load, the far one, the small one. */
export const [FULL, FAR, SMALL] = ["32", "38", "3e"].map((tail) => `order:000000000000000100000000000000${tail}`) as [string, string, string];
const terms = billing.contracts.find((c) => c.orders.includes(SMALL))!;
export const PRICE = Number(terms.prices[0]!.usd_per_yd3);
export const MATERIALS = Number(costs.each_yd3[0]!.usd);
/** Dollars for an hour of a truck and its driver. */
export const TRUCK = Number(costs.truck.usd_per_hour);
export const BELOW = Number(terms.short_load!.below_yd3);
export const [FREE, WAITING] = [Number(terms.waiting!.free_min), Number(terms.waiting!.usd)];
export const EXTRAS = terms.each_load.reduce((sum, e) => sum + Number(e.usd), 0);

export function files(s: State) {
  const loads = structuredClone(book) as { loads: { events: { event: string; at_us: string; order_id?: string }[] }[] };
  const small = loads.loads.find((l) => l.events.some((e) => e.order_id === SMALL))!.events;
  const at = (name: string) => small.find((e) => e.event === name)!;
  at("Discharged").at_us = String(BigInt(at("Arrived").at_us) + BigInt(s.stays) * 60_000_000n);
  const bills = structuredClone(billing);
  bills.contracts.find((c) => c.orders.includes(SMALL))!.short_load!.usd_per_missing_yd3 = s.short.toFixed(2);
  return { "loads.json": loads, "billing.json": bills, "costs.json": costs };
}
export const args = ["recon", "margin", "--loads", "loads.json", "--billing", "billing.json", "--costs", "costs.json", "--revenue", "agreed"];
