/**
 * A cement plant of a million tons a year and the weeks its kiln stands for its overhaul, as the input `fconc kiln year`
 * takes. The plant is made up; its kiln stops as a real one did, and its sales go with a real region's season.
 */
import type { Ask } from "../figures/lib";

/** The regions of `archive/twin/kiln_year.json`, those with the strongest season first. */
export const REGIONS = [
  "Iowa, Nebraska, South Dakota",
  "Michigan",
  "Indiana and Ohio",
  "Illinois",
  "Colorado and Wyoming",
  "Missouri",
  "Montana, Nevada, Oregon, Utah, Washington",
  "Kansas",
  "Maine, New York, Pennsylvania",
  "Georgia, Maryland, Virginia, West Virginia",
  "Arkansas and Oklahoma",
  "Texas, northern",
  "Alabama, Kentucky, Tennessee",
  "South Carolina",
  "California",
  "Arizona and New Mexico",
  "Texas, southern",
  "Florida",
];
const DAYS = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
const MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
/** Tons of cement sold a year, and tons of it the silos hold. */
export const [SOLD, SILOS, KILN] = [1_000_000, 50_000, 3300];

export interface State {
  like: string;
  /** The week the overhaul starts, 0 to 51. */
  week: number;
  /** How long it takes, in days. */
  days: number;
  /** Thousand tons of clinker the store holds. */
  store: number;
}
const two = (v: number) => String(v).padStart(2, "0");
/** The day a week begins, as the engine writes it. */
export function begins(week: number) {
  let [day, month] = [week * 7, 0];
  while (day >= DAYS[month]!) day -= DAYS[month++]!;
  return `${two(month + 1)}-${two(day + 1)}`;
}
export const spoken = (date: string) => `${MONTHS[Number(date.slice(0, 2)) - 1]} ${Number(date.slice(3))}`;

export const args = ["kiln", "year", "--input", "plant.json"];
export const input = (s: State) => ({
  schema: "fconc.kiln.year.v1",
  kiln: { tons_per_day: String(KILN) },
  overhaul: { days: String(s.days), starts: begins(s.week) },
  clinker_store: { holds_tons: String(s.store * 1000) },
  mills: { tons_per_day: "5500", clinker_per_ton: "0.92" },
  cement_silos: { holds_tons: String(SILOS) },
  sales: { like: s.like, year_tons: String(SOLD) },
});

interface Start {
  starts: string;
  /** Tons of cement a year that the plant's own stock can't give. */
  short: number;
}
/** What is in stock at the end of each month, in days of sales: in a year out of ten less than `low`, in half `mid`. */
type Stock = { low: number; mid: number; high: number }[];
export interface Data {
  best: Start & { stock: Stock };
  yours: Start & { stock: Stock };
  weeks: Start[];
  /** The starts that are within half a percent of a year's sales of the best. */
  near: string[];
  /** Tons short a year without an overhaul, and with twice the clinker store and the same start. */
  without: number;
  twice: number;
  /** Tons short a year from the best week and from yours, if sales miss the plan as those of one plant do. */
  alone: { best: number; yours: number };
}
const start = (v: any): Start => ({ starts: v.starts, short: Number(v.short_tons) });
const whole = (v: any) => ({ ...start(v), stock: v.stock_days.map((m: any) => ({ low: Number(m.one_in_ten), mid: Number(m.median), high: Number(m.nine_in_ten) })) });
export const read = (data: any): Data => ({
  best: whole(data.best),
  yours: whole(data.yours),
  weeks: data.starts.map(start),
  near: data.nearly_as_good,
  without: Number(data.without_overhaul_short_tons),
  twice: Number(data.stores[2].yours_short_tons),
  // The second store is the plant's own.
  alone: { best: Number(data.one_plant.stores[1].short_tons), yours: Number(data.one_plant.stores[1].yours_short_tons) },
});
export const year = async (ask: Ask, s: State) => read((await ask(args, { "plant.json": JSON.stringify(input(s), null, 2) })).data);
