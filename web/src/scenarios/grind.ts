/**
 * Two days of a cement mill at the day-ahead prices of Southern California, as the input `fconc mill hours` takes. The
 * mill and its silo are made up; the prices are those of `archive/twin/power.json`.
 */
import type { Ask } from "../figures/lib";

/** Cents a MWh for every hour of two days that follow each other, in 2026. */
export const PRICES = {
  "2026-04-21": ["2999 2781 2776 2754 2764 2779 3030 1885 61 -75 -171 -231 -224 -215 -207 -270 -407 189 2658 2728 2721 2767 2761 2708", "2469 2328 2093 2076 2095 2029 2212 346 -643 -1262 -1598 -1618 -1454 -1412 -1386 -1357 -1320 -936 1072 1880 1839 1858 1869 1885"],
  "2026-07-15": ["4758 4621 4356 4260 4258 4624 4679 3703 3531 3618 3739 3796 3892 4419 4936 5162 5325 5837 6074 6840 6337 6057 5387 5125", "4447 4405 4371 4238 4334 4401 4378 3463 3325 3307 3370 3442 3471 3743 3926 4709 4739 5200 5713 6162 5677 5558 5501 5423"],
  "2026-10-05": ["8863 7200 6278 6148 6137 6248 7062 6345 4977 4676 4634 4706 4923 5068 6212 7800 9464 18532 24779 20958 14340 14153 10041 8651", "7602 6300 5532 5383 5372 5410 6409 5446 4507 4043 4122 4300 4287 4713 5692 6700 6974 15282 22231 17846 12873 12253 8968 7651"],
  "2026-01-21": ["3604 3557 3548 3548 3572 3856 4118 4146 4010 3784 3744 3629 3638 3631 3680 4025 4274 4354 4332 4318 4328 4340 3960 3659", "4464 4170 4199 4190 4255 4590 5029 5028 4536 4124 3999 3901 3878 3839 3816 3982 4798 4866 4846 4793 4729 4612 4375 4079"],
};
export type Day = keyof typeof PRICES;

export interface State {
  day: Day;
  /** Tons of cement that leave the silo each hour. */
  drawn: number;
  /** Tons in the silo as the two days begin. */
  now: number;
  /** Whether the mill stands for repairs on the second day, from 8 to 4. */
  repair: boolean;
}
/** Tons an hour, kilowatts and dollars a start of the mill, and what its silo holds and keeps back. */
export const [RATE, POWER, START, HOLDS, KEEPS] = [130, 5200, 200, 6000, 1800];

const two = (v: number) => String(v).padStart(2, "0");
/** The day after, which is in the same month for all of these. */
export const next = (day: string) => day.slice(0, 8) + two(Number(day.slice(8)) + 1);
const MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
export const spoken = (day: string) => `${MONTHS[Number(day.slice(5, 7)) - 1]} ${Number(day.slice(8, 10))}`;
export const cents = (s: State) => PRICES[s.day].flatMap((d) => d.split(" ").map(Number));
export const stands = (s: State, hour: number) => s.repair && hour >= 32 && hour < 40;

export const args = ["mill", "hours", "--input", "mill.json"];
export const input = (s: State) => ({
  schema: "fconc.mill.hours.v1",
  mill: { tons_per_hour: String(RATE), power_kw: String(POWER), start_usd: String(START), runs_now: true },
  silo: { holds_tons: String(HOLDS), in_it_tons: String(s.now), keep_tons: String(KEEPS) },
  hours: cents(s).map((price, i) => ({
    starts: `${i < 24 ? s.day : next(s.day)}T${two(i % 24)}:00`,
    price_usd_per_mwh: (price / 100).toFixed(2),
    drawn_tons: String(s.drawn),
    ...(stands(s, i) ? { must_stand: true } : {}),
  })),
});

interface Way {
  hours: number;
  starts: number;
  /** Dollars for the power, and with the starts. */
  power: number;
  all: number;
  least: number;
}
export interface Data {
  plan: Way;
  /** The same mill without a look at the prices. */
  full: Way;
  /** Dollars saved, with what is left in the silo counted. */
  saves: number;
  /** The first hour in which the silo can't give what is drawn. */
  empty: string | null;
  hours: { price: number; run: boolean; left: number }[];
}
const way = (v: any): Way => ({ hours: Number(v.run_hours), starts: Number(v.starts), power: Number(v.energy_usd), all: Number(v.total_usd), least: Number(v.least_tons) });
export const read = (d: any): Data => ({
  plan: way(d.plan),
  full: way(d.until_full),
  saves: Number(d.saves_usd),
  empty: d.runs_empty_at,
  hours: d.hours.map((h: any) => ({ price: Number(h.price_usd_per_mwh), run: h.run, left: Number(h.tons_after) })),
});
export const plan = async (ask: Ask, s: State) => read((await ask(args, { "mill.json": JSON.stringify(input(s), null, 2) })).data);
