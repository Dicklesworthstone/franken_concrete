/**
 * A cement mill on a real tariff with charges for the highest load, as the input `fconc mill bill` takes. The tariff and
 * the mill are those of `fixtures/mill/bill.json`; a reader changes how busy the mill is and what its silo holds.
 */
import { tables, type Ask } from "../figures/lib";

export interface State {
  /** Percent of the hours that the mill has to run to keep up with sales. */
  busy: "60" | "75" | "90";
  /** Days of sales that fit into the silo. */
  holds: "1" | "3";
  way: Way["way"];
  /** The day of the month for which the crew's rule is shown. */
  day: "first_day" | "middle_day" | "last_day";
}
/** Kilowatts of the mill. */
export const POWER = 6000;
const summer = ["6", "7", "8", "9"];
const winter = ["1", "2", "3", "4", "5", "10", "11", "12"];

export const args = ["mill", "bill", "--input", "bill.json"];
export const input = (s: Pick<State, "busy" | "holds">) => ({
  schema: "fconc.mill.bill.v1",
  tariff_from: "City of Riverside, California: Schedule TOU, Large General and Industrial Service, at high voltage, rates from 2027-01-01, adopted 2023-09-19",
  year: "2027",
  mill: { power_kw: String(POWER), busy_percent: s.busy, start_usd: "200", stops_apart_hours: "100", stop_hours: "6" },
  silo: { holds_days: s.holds, lacking_usd_per_hour: "10000" },
  periods: [
    { name: "on-peak", energy_usd_per_kwh: "0.1314", highest_load_usd_per_kw: "8.41" },
    { name: "mid-peak", energy_usd_per_kwh: "0.1077", highest_load_usd_per_kw: "4.20" },
    { name: "off-peak", energy_usd_per_kwh: "0.0921", highest_load_usd_per_kw: "2.11" },
  ],
  any_hour_usd_per_kw: "5.18",
  hours: [
    { period: "on-peak", months: summer, weekdays: true, from: "12", to: "18" },
    { period: "mid-peak", months: summer, weekdays: true, from: "8", to: "23" },
    { period: "on-peak", months: winter, weekdays: true, from: "17", to: "21" },
    { period: "mid-peak", months: winter, weekdays: true, from: "8", to: "17" },
    { period: "off-peak", from: "0", to: "24" },
  ],
  holidays: ["2027-01-01", "2027-02-15", "2027-05-31", "2027-07-04", "2027-09-06", "2027-11-11", "2027-11-25", "2027-12-25"],
});

/** The periods of a working day in a month, one after the other: the first row of the tariff that fits an hour decides. */
export function working(month: number) {
  const rows = input({ busy: "75", holds: "3" }).hours;
  const at = (hour: number) => rows.find((r) => (!r.months || r.months.includes(String(month))) && hour >= Number(r.from) && hour < Number(r.to))!.period;
  const blocks: { period: string; from: number; to: number }[] = [];
  for (let hour = 0; hour < 24; hour++) {
    const last = blocks.at(-1);
    if (last?.period === at(hour)) last.to = hour + 1;
    else blocks.push({ period: at(hour), from: hour, to: hour + 1 });
  }
  return blocks;
}

export interface Way {
  way: "until_full" | "never_in_dearest" | "best";
  /** Dollars a year: all of it, against the first way, for the power used, and for the highest loads. */
  all: number;
  saves: number;
  energy: number;
  loads: number;
  starts: number;
  /** Hours a year in which the silo is empty. */
  lacking: number;
  hours: Record<string, number>;
  /** Months in which a period's charge is paid, on average. */
  paid: Record<string, number>;
}
type Ranges = [from: number, to: number][];
export interface Data {
  ways: Way[];
  /** Hours of the year in each period, and what its first hour in a month adds to that month's bill. */
  periods: Record<string, { hours: number; first: number }>;
  /** By month and period: with how many hours of sales in the silo a mill that stands should start. */
  rule: Map<string, Record<State["day"], Ranges>>;
}

const plain = (d: any): Data => ({
  ways: d.ways.map((w: any) => ({
    way: w.way,
    all: Number(w.total_usd),
    saves: Number(w.saves_usd),
    energy: Number(w.energy_usd),
    loads: Number(w.highest_load_usd),
    starts: Number(w.starts),
    lacking: Number(w.lacking_hours),
    hours: Object.fromEntries(w.periods.map((p: any) => [p.name, Number(p.run_hours)])),
    paid: Object.fromEntries(w.periods.map((p: any) => [p.name, Number(p.months_paid)])),
  })),
  periods: Object.fromEntries(d.periods.map((p: any) => [p.name, { hours: Number(p.hours), first: Number(p.one_month_usd) }])),
  rule: new Map(
    d.run_if_silo_holds.map((r: any) => {
      const ranges = (day: State["day"]): Ranges => r[day].map((ends: string[]) => ends.map(Number));
      return [`${r.month} ${r.period}`, { first_day: ranges("first_day"), middle_day: ranges("middle_day"), last_day: ranges("last_day") }];
    }),
  ),
});

const [BUSY, HOLDS] = [["60", "75", "90"], ["1", "3"]] as const;
/** Every year that the controls can ask for. */
export async function bills(ask: Ask) {
  const all: Record<string, unknown> = {};
  for (const busy of BUSY) for (const holds of HOLDS) all[`${busy} ${holds}`] = (await ask(args, { "bill.json": input({ busy, holds }) })).data;
  return all;
}
export const year = async (s: Pick<State, "busy" | "holds">) => plain((await tables.load()).bills[`${s.busy} ${s.holds}`]);
