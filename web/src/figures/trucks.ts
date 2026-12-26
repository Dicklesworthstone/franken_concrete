/**
 * `gym fleet`: how many mixer trucks a business is best off with. The yard is drawn month by month with a mark for every
 * truck, bright if it goes out on a working day, and beside it stands what other fleets would earn less in a year.
 */
import { esc, figure, fmt, reads } from "./lib";

interface State {
  area: string;
  /** Cubic yards on an average working day. */
  yards: number;
  /** Dollars: a truck for a year, and an hour that a driver is paid, with fuel, tires and repairs in it. */
  own: number;
  hour: number;
}
interface Data {
  told: any;
  /** The best fleet if every load went to the nearest truck. */
  nearest: number | null;
  /** Yards that a truck carried in a year, as producers told the survey. */
  survey: { year: string; yards: number };
}

const args = (s: State) => ["gym", "fleet", "--area", s.area, "--yards-a-day", String(s.yards), "--own-year", String(s.own), "--paid-hour", String(s.hour)];
/** An area in a sentence: southern Texas for "Texas, southern". */
const within = (area: string) =>
  area
    .replace(/^District/, "the District")
    .replace(/, excluding (.+)$/, " outside $1")
    .replace(/^Illinois, (metropolitan .+)$/, "$1")
    .replace(/^(.+), (.+)$/, "$2 $1");
const money = (v: number) => (v >= 999_500 ? `$${fmt(v / 1e6, 1)} million` : `$${fmt(v)}`);
const short = (v: number) => (v >= 999_500 ? `−$${fmt(v / 1e6, 1)}M` : `−$${fmt(v / 1000)}k`);
const NUMBERS = ["", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten", "Eleven", "Twelve"];
const LONG = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

/** The place that a mark takes, and a mixer truck in it, seen from the side. */
const [WIDE, TALL] = [16, 10];
const TRUCK = "M.5 7.200h14.500v1.300h-14.500zM1.500 6.400l1.500-4h5.200l2.600 2.700-.8 1.300zM11.400 6.400v-4.200h2.300l1.300 2v2.200z";
const marks = ["on", "off"].map((k) => `<pattern id="truck-${k}" class="${k}" width="${WIDE}" height="${TALL}" patternUnits="userSpaceOnUse"><path d="${TRUCK}"/></pattern>`).join("");

/** So many trucks, side by side from the ground up. */
function parked(n: number, across: number, high: number) {
  const [full, rest] = [Math.floor(n / across), n % across];
  const top = high - full * TALL;
  return `M0 ${high}V${top}H${across * WIDE}V${high}z${rest ? `M0 ${top}v${-TALL}H${rest * WIDE}V${top}z` : ""}`;
}

function yard(told: any) {
  const trucks = Number(told.trucks);
  const across = trucks <= 28 ? 2 : trucks <= 60 ? 3 : trucks <= 100 ? 4 : 5;
  const high = Math.ceil(trucks / across) * TALL;
  const months = (told.months as string[][]).map((m) => Number(m[3]));
  return `<div class="yard"><p><span>Trucks that go out on a working day</span></p><ol aria-hidden="true">${months
    .map((out, i) => `<li><b>${out}</b><svg viewBox="0 0 ${across * WIDE} ${high}"><path fill="url(#truck-off)" d="${parked(trucks, across, high)}"/><path fill="url(#truck-on)" d="${parked(out, across, high)}"/></svg><span>${LONG[i]!.slice(0, 3)}</span></li>`)
    .join("")}</ol></div>`;
}

/** What a year brings less with four, eight or twelve trucks fewer or more. */
function missed(told: any) {
  const rows = (told.other_fleets as string[][]).map(([n, less]) => [Number(n), Number(less)] as const);
  const most = Math.max(...rows.map(([, less]) => less), 1);
  const best = Number(told.trucks);
  return `<div class="missed"><p><span>With this many trucks</span><span>a year earns</span></p><ol>${rows
    .map(([n, less]) => `<li${n === best ? ' class="best"' : ""}><b>${n}</b><i style="--w:${((less / most) * 100).toFixed(1)}%"></i><em>${n === best ? "the most" : less ? short(less) : "about the same"}</em></li>`)
    .join("")}</ol></div>`;
}

export default figure<State, Data>({
  state: { area: "Minnesota", yards: 950, own: 37_500, hour: 78 },
  needs: "gym fleet",
  async run(ask, s) {
    const [looks, sends] = [await ask(args(s)), await ask([...args(s), "--dispatcher", "nearest"])];
    // Some costs ask for fewer trucks than were ever sent out, and the engine says so.
    if (looks.exit) return { told: null, nearest: null, survey: { year: "", yards: 0 } };
    const [year, yards] = Object.entries(looks.data.survey.yards_a_truck_year as Record<string, string>).at(-1)!;
    return { told: looks.data.told, nearest: sends.exit ? null : Number(sends.data.told.trucks), survey: { year, yards: Number(yards) } };
  },
  show: { yards: (v) => `${fmt(v)} yd³`, own: (v) => `$${fmt(v)}`, hour: (v) => `$${v}` },
  say(s, { told }) {
    if (!told) return "<b>No fleet that small was played.</b> At these costs the best one is smaller than any the engine has tried. Turn the hour or the truck down a little.";
    const best = Number(told.trucks);
    const less = (n: number) => Number((told.other_fleets as string[][]).find(([k]) => Number(k) === n)?.[1] ?? NaN);
    const step = [8, 4].find((k) => less(best - k) && less(best + k));
    const wrong = step ? ` ${NUMBERS[step]} too few would cost ${money(less(best - step))} a year, and ${NUMBERS[step]!.toLowerCase()} too many ${money(less(best + step))}.` : "";
    const out = (told.months as string[][]).map((m) => Number(m[3]));
    const low = Math.min(...out);
    const quiet = low === best ? " Every one of them goes out all year." : ` In ${LONG[out.indexOf(low)]}, ${low} of them go out.`;
    return `<b>${best} trucks earn the most in ${esc(within(s.area))}.</b>${wrong}${quiet}`;
  },
  view(s, { told, nearest, survey }) {
    if (!told) return `<div class="trucks"><p class="none">Not played</p></div>`;
    const best = Number(told.trucks);
    const [from, to] = told.nearly_as_good as [string, string];
    const calm = Number(told.without_seasons.trucks);
    return `<div class="trucks"><svg class="marks" aria-hidden="true">${marks}</svg><div class="tally"><b>${best}</b><span>trucks for ${fmt(s.yards)} yards on an average day. ${from === to ? "No other fleet comes close" : `From ${from} to ${to} earn almost as much`}.</span></div>${yard(told)}${missed(told)}</div>${reads([
      ["If every month were alike", `${calm} trucks`, calm < best ? `The busy months ask for ${best - calm} more` : "The work here comes evenly all year"],
      ...(nearest ? [["If the nearest truck always goes", `${nearest} trucks`, "for the same work, instead of looking ahead"] as [string, string, string]] : []),
      ["Each truck carries", `${fmt(Number(told.yards_a_truck_year))} yd³ a year`, `US producers averaged ${fmt(survey.yards)} in ${survey.year}`],
      ["A driver’s day", `${told.loads_a_driver_day} loads`, `${told.out_percent_of_paid_time}% of paid time on the road`],
    ])}`;
  },
  shot: (s) => ({ args: args(s) }),
});
