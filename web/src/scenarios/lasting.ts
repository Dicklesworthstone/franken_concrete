/**
 * A cement plant in the third week of its kiln's overhaul, with what is in its stores today, as the input that
 * `fconc kiln stock` takes. The plant is made up; the first setting is the engine's example
 * `fixtures/kiln_stock/in_the_overhaul.json`.
 */
import type { Ask } from "../figures/lib";

const DAY = 86_400_000;
const [TODAY, BEGAN] = ["2027-06-14", "2027-05-31"].map((d) => Date.parse(d)) as [number, number];
/** Clinker and cement in the stores today, and the tons of clinker that go into a ton of cement. */
export const [CLINKER, CEMENT, FACTOR] = [21_000, 18_000, 0.89];
/** How long the overhaul was planned to take, in days. */
const PLANNED = 35;
/** Tons of cement that the plant plans to sell, from January to December and in all. */
const SALES = [70_000, 68_000, 78_000, 75_000, 77_000, 76_000, 74_000, 77_000, 73_000, 78_000, 72_000, 70_000];
export const SOLD = SALES.reduce((sum, tons) => sum + tons, 0);

export interface State {
  /** The ship's clinker, in thousand tons. */
  ship: number;
  /** Weeks from today until it is unloaded. */
  week: number;
  /** Weeks that the overhaul takes longer than planned. */
  late: "0" | "1" | "2" | "3";
  /** Whether sales miss the plan as those of one plant do, or as a whole region's. A plant lies between the two. */
  who: "plant" | "region";
}
const iso = (time: number) => new Date(time).toISOString().slice(0, 10);
export const arrives = (week: number) => iso(TODAY + 7 * week * DAY);
/** The first day on which the kiln runs again. */
export const back = (late: State["late"]) => iso(BEGAN + (PLANNED + 7 * Number(late)) * DAY);
/** Days from today on. */
export const from = (date: string) => Math.round((Date.parse(date) - TODAY) / DAY);
const MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
export const spoken = (date: string) => `${MONTHS[Number(date.slice(5, 7)) - 1]} ${Number(date.slice(8))}`;
export const month = (date: string) => MONTHS[Number(date.slice(5, 7)) - 1]!;

export const args = ["kiln", "stock", "--input", "plant.json"];
export const input = (s: State) => ({
  schema: "fconc.kiln.stock.v1",
  today: iso(TODAY),
  kiln: { tons_per_day: "2600", runs_percent: "93.5" },
  overhaul: { days: String(PLANNED + 7 * Number(s.late)), starts: iso(BEGAN) },
  clinker_store: { holds_tons: "80000", has_tons: String(CLINKER) },
  ...(s.ship ? { clinker_bought: [{ on: arrives(s.week), tons: String(s.ship * 1000) }] } : {}),
  mills: { tons_per_day: "3800", clinker_per_ton: String(FACTOR) },
  cement_silos: { holds_tons: "35000", has_tons: String(CEMENT) },
  sales: { months: SALES.map(String) },
});

/** The end of a month: how many plays have run short by then, and the tons in stock in a low, the middle and a high play. */
interface End {
  on: string;
  gone: number;
  low: number;
  mid: number;
  high: number;
}
export interface Plan {
  /** Plays of 1,000 in which cement runs short. */
  plays: number;
  /** Tons short in the mean, and in one play of ten more than. */
  short: number;
  most: number;
  /** The day by which one play in ten, and by which half have run short. */
  tenth: string | null;
  half: string | null;
  ends: End[];
}
export interface Data {
  plan: Plan;
  /** The same without the ship. */
  bare: Plan;
}
export const read = ({ plan }: any): Plan => ({
  plays: Number(plan.plays_short),
  short: Number(plan.short_tons),
  most: Number(plan.one_in_ten_tons),
  tenth: plan.one_in_ten_short_by,
  half: plan.half_short_by,
  ends: plan.stock.map((e: any) => ({ on: e.at_end_of, gone: Number(e.plays_short), low: Number(e.one_in_ten_tons), mid: Number(e.median_tons), high: Number(e.nine_in_ten_tons) })),
});
const asked = async (ask: Ask, s: State) => {
  const { data } = await ask(args, { "plant.json": JSON.stringify(input(s), null, 2) });
  return read(s.who === "plant" ? data.one_plant : data);
};
export async function days(ask: Ask, s: State): Promise<Data> {
  const bare = await asked(ask, { ...s, ship: 0 });
  return { bare, plan: s.ship ? await asked(ask, s) : bare };
}
