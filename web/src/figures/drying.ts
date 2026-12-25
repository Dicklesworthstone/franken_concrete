/** `twin weather`: every hour of a month beside a real weather station, by how fast a fresh slab dries in it. */
import { skies } from "../records";
import { along, chart, esc, figure, fmt, pct, reads, type Ask, type Span } from "./lib";

interface State {
  /** The weather station. */
  place: string;
  month: number;
  day: number;
  /** The concrete's temperature in °F. */
  warm: number;
}
/** An hour's air in °F, its wind in miles an hour, and the pounds of water a square foot loses in it. */
type Hour = { air: number | null; wind: number | null; lost: number | null };
interface Day {
  hours: Hour[];
  /** How many hours are over the rate that makes cracks likelier. */
  over: number;
}
interface Data {
  id: string;
  path: string;
  days: Day[];
  day: number;
  /** The same day with concrete ten degrees cooler. */
  cooler: Day;
}

/** Stations that people know by their city. */
export const PLACES: [station: string, city: string][] = [
  ["USW00023050", "Albuquerque, New Mexico"],
  ["USW00014735", "Albany, New York"],
  ["USW00014737", "Allentown, Pennsylvania"],
  ["USW00053907", "Arlington, Texas"],
  ["USW00003888", "Atlanta, Georgia"],
  ["USW00013876", "Birmingham, Alabama"],
  ["USW00013882", "Chattanooga, Tennessee"],
  ["USW00014822", "Detroit, Michigan"],
  ["USW00024144", "Helena, Montana"],
  ["USW00013988", "Kansas City, Missouri"],
  ["USI0000KDKX", "Knoxville, Tennessee"],
  ["USW00024022", "Laramie, Wyoming"],
  ["USI0000KAVQ", "Marana, Arizona"],
  ["USW00012839", "Miami, Florida"],
  ["USW00003183", "Mojave, California"],
  ["USW00014923", "Moline, Illinois"],
  ["USW00013737", "Norfolk, Virginia"],
  ["USW00024101", "Ogden, Utah"],
  ["USW00093058", "Pueblo, Colorado"],
  ["USW00024090", "Rapid City, South Dakota"],
  ["USW00023185", "Reno, Nevada"],
  ["USW00013741", "Roanoke, Virginia"],
  ["USW00012921", "San Antonio, Texas"],
  ["USW00023293", "San Jose, California"],
  ["USW00024234", "Seattle, Washington"],
  ["USW00012842", "Tampa, Florida"],
  ["USW00013968", "Tulsa, Oklahoma"],
];
const MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const YEAR = 2023;
/** Pounds of water a square foot loses in an hour: below the first, cracks are unlikely, and above the second likelier. */
const [SAFE, RISKY] = [0.1, 0.2];
/** Where each colour of the month ends. */
const STEPS = [0.05, SAFE, 0.15, RISKY, 0.3, Infinity];

const clock = (h: number) => (h % 24 === 0 ? "midnight" : h === 12 ? "noon" : `${h % 12} ${h < 12 ? "am" : "pm"}`);
const city = (s: State) => PLACES.find(([station]) => station === s.place)![1];
const near = (s: State) => city(s).split(",")[0]!;
const warmth = (f: number) => `${f} °F`;
const count = (n: number) => `${fmt(n)} ${n === 1 ? "hour" : "hours"}`;
const degrees = (celsius: string | null) => (celsius === null ? null : Number(celsius) * 1.8 + 32);

/** The plant that each station stands nearest to, which is how the engine knows a station. */
let plants: Promise<Map<string, string>> | undefined;
const nearest = (ask: Ask) =>
  (plants ??= ask(["twin", "weather"]).then(
    ({ data }) => new Map<string, string>(data.plants.filter((p: any) => p.station).toSorted((a: any, b: any) => Number(b.metres) - Number(a.metres)).map((p: any) => [p.station, p.msha_id])),
    (error) => {
      plants = undefined;
      throw error;
    },
  ));
/** Days worked out already, so that another day of the same month is only a press. */
const known = new Map<string, Day>();

/** From when to when it was over the limit. */
function when(day: Day) {
  const over = day.hours.flatMap((h, i) => (h.lost !== null && h.lost > RISKY ? [i] : []));
  if (!over.length || over.length === 24) return "";
  const [first, last] = [over[0]!, over.at(-1)! + 1];
  return last - first === over.length ? `, from ${clock(first)} to ${clock(last)}` : `, between ${clock(first)} and ${clock(last)}`;
}
/** The four hours in a row whose worst is the lowest. */
function calmest(day: Day) {
  let best: { from: number; most: number } | null = null;
  for (let from = 0; from <= 20; from++) {
    const four = day.hours.slice(from, from + 4).map((h) => h.lost);
    if (four.some((v) => v === null)) continue;
    const most = Math.max(...(four as number[]));
    if (!best || most < best.most) best = { from, most };
  }
  return best;
}
const worst = (day: Day) => day.hours.reduce((at, h, i) => ((h.lost ?? -1) > (day.hours[at]!.lost ?? -1) ? i : at), 0);

function month(s: State, d: Data) {
  const paths = STEPS.map(() => "");
  d.days.forEach((day, x) =>
    day.hours.forEach(({ lost }, y) => {
      if (lost !== null) paths[STEPS.findIndex((end) => lost <= end)] += `M${x} ${y}h.92v.9h-.92z`;
    }),
  );
  const n = d.days.length;
  const gaps = d.days.some((day) => day.hours.some((h) => h.lost === null));
  return `<div class="spell"><p><span>each hour of ${MONTHS[s.month - 1]} ${YEAR}</span><span>darker is safer</span></p><div class="grid"><div class="times" aria-hidden="true">${[0, 6, 12, 18].map((h) => `<i style="top:${pct(h, 0, 24)}">${clock(h)}</i>`).join("")}</div><div class="field"><svg viewBox="0 0 ${n} 24" preserveAspectRatio="none" aria-hidden="true">${paths.map((p, i) => `<path class="w${i}" d="${p}"/>`).join("")}</svg><div class="picks" style="--n:${n}">${d.days
    .map((day, i) => `<button type="button" data-set="${esc(JSON.stringify({ day: i + 1 }))}" aria-pressed="${i + 1 === d.day}" aria-label="${MONTHS[s.month - 1]} ${i + 1}: ${count(day.over)} over the limit"></button>`)
    .join("")}</div></div><div class="dates" aria-hidden="true">${[1, 5, 10, 15, 20, 25].map((v) => `<i style="left:${pct(v - 0.5, 0, n)}">${v}</i>`).join("")}</div></div><ul class="key" aria-hidden="true"><li><i class="w0"></i><i class="w1"></i>Cracks unlikely</li><li><i class="w2"></i><i class="w3"></i>In between</li><li><i class="w4"></i><i class="w5"></i>Cracks likelier</li>${gaps ? '<li><i class="gap"></i>No reading</li>' : ""}</ul></div>`;
}

function oneDay(s: State, d: Data) {
  const day = d.days[d.day - 1]!;
  const top = Math.max(0.4, Math.ceil(Math.max(...d.days.flatMap((x) => x.hours.map((h) => h.lost ?? 0))) * 10 + 0.2) / 10);
  const [X, Y]: Span[] = [[0, 24], [0, top]];
  const y = (v: number) => +(1000 - along(v, Y!)).toFixed(1);
  // An hour is one level step. A missing one leaves a gap.
  const steps = (of: Day, close: boolean) => {
    let path = "";
    of.hours.forEach(({ lost }, h) => {
      if (lost === null) return;
      const [a, b] = [along(h, X!), along(h + 1, X!)];
      path += close ? `M${a} 1000V${y(lost)}H${b}V1000Z` : `${h && of.hours[h - 1]!.lost !== null ? "L" : "M"}${a} ${y(lost)}H${b}`;
    });
    return path;
  };
  const ticks = [0, 0.1, 0.2, 0.3, 0.4, 0.6, 0.8, 1, 1.5, 2].filter((v) => v <= top && (top <= 0.6 || v !== 0.1 && v !== 0.3) && (top <= 1 || v % 0.5 === 0 || v === RISKY));
  return `<div>${chart({
    x: X!,
    y: Y!,
    xs: [[0, "midnight"], [6, "6 am"], [12, "noon"], [18, "6 pm"]],
    ys: ticks.map((v) => [v, v ? fmt(v, 1) : "0"]),
    cls: "oneday",
    yl: `${MONTHS[s.month - 1]} ${d.day}, in pounds a square foot an hour`,
    marks: `<path class="risky" d="M0 0H1000V${y(RISKY)}H0Z"/><path class="wet" d="${steps(day, true)}"/><path class="line" d="${steps(day, false)}"/><path class="cooler" d="${steps(d.cooler, false)}"/><path class="limit" d="M0 ${y(RISKY)}H1000"/>`,
  })}<ul class="key" aria-hidden="true"><li><i class="steady"></i>Concrete at ${warmth(s.warm)}</li><li><i class="less"></i>At ${warmth(s.warm - 10)}</li><li><i class="edge"></i>Cracks likelier above</li></ul></div>`;
}

export default figure<State, Data>({
  state: { place: "USW00012921", month: 8, day: 17, warm: 90 },
  needs: "twin weather",
  crew: true,
  async run(ask, s) {
    const id = (await nearest(ask)).get(s.place)!;
    const path = `archive/twin/weather/${s.place}.txt`;
    const file = await skies.load(s.place);
    const n = new Date(Date.UTC(YEAR, s.month, 0)).getUTCDate();
    const day = Math.min(s.day, n);
    if (known.size > 600) known.clear();
    // Its own days too, because another run may empty the shared ones meanwhile.
    const mine = new Map<string, Day>();
    const look = async (to: Ask, of: number, warm: number) => {
      const key = `${s.place} ${s.month} ${of} ${warm}`;
      const had = known.get(key) ?? (await work(to, of, warm));
      known.set(key, had);
      mine.set(`${of} ${warm}`, had);
    };
    const work = async (to: Ask, of: number, warm: number): Promise<Day> => {
      const { data } = await to(["twin", "weather", "--id", id, "--day", dated(s.month, of), "--hours", path, "--concrete-f", String(warm)], { [path]: file });
      return {
        hours: data.day.hours.map(([, air, , wind, lost]: (string | null)[]) => ({ air: degrees(air!), wind: wind === null ? null : Number(wind) / 0.44704, lost: lost === null ? null : Number(lost) })),
        over: Number(data.day.cracks_likelier_h),
      };
    };
    // The month is shared out between the engines, and the chosen day comes last, so its time is the one shown.
    const queue: [number, number][] = Array.from({ length: n }, (_, i): [number, number] => [i + 1, s.warm]).filter(([of]) => of !== day);
    queue.push([day, s.warm - 10]);
    await Promise.all(
      (ask.crew ?? [ask]).map(async (to) => {
        for (let next; (next = queue.shift()); ) await look(to, ...next);
      }),
    );
    await look(ask, day, s.warm);
    const kept = (of: number, warm: number) => mine.get(`${of} ${warm}`)!;
    return { id, path, day, days: Array.from({ length: n }, (_, i) => kept(i + 1, s.warm)), cooler: kept(day, s.warm - 10) };
  },
  show: { warm: warmth, month: (v) => MONTHS[v - 1]! },
  say(s, d) {
    const day = d.days[d.day - 1]!;
    const date = `${MONTHS[s.month - 1]} ${d.day}, ${YEAR}`;
    const all = d.days.reduce((sum, x) => sum + x.over, 0);
    const spell = all ? `${MONTHS[s.month - 1]} had ${fmt(all)} such ${all === 1 ? "hour" : "hours"}.` : `Nor did any other hour that ${MONTHS[s.month - 1]}.`;
    if (!day.over) return `<b>On ${date}, no hour near ${near(s)} dried ${warmth(s.warm)} concrete fast enough to make cracks likelier.</b> ${spell}`;
    const high = worst(day);
    return `<b>On ${date}, ${day.over === 24 ? "all 24 hours" : count(day.over)} near ${near(s)} dried ${warmth(s.warm)} concrete fast enough to make cracks likelier${when(day)}.</b> At the worst, from ${clock(high)}, each square foot lost ${day.hours[high]!.lost!.toFixed(2)} pounds of water in an hour. ${spell}`;
  },
  view(s, d) {
    const day = d.days[d.day - 1]!;
    const [high, calm] = [worst(day), calmest(day)];
    const at = day.hours[high]!;
    const all = d.days.reduce((sum, x) => sum + x.over, 0);
    const hours = d.days.reduce((sum, x) => sum + x.hours.filter((h) => h.lost !== null).length, 0);
    return `<div class="drying">${month(s, d)}${oneDay(s, d)}</div>${reads([
      [`${MONTHS[s.month - 1]} ${YEAR}`, count(all), `of ${fmt(hours)}, over the limit`],
      ["Calmest four hours", calm ? `${clock(calm.from)} to ${clock(calm.from + 4)}` : "not on record", calm ? `at most ${calm.most.toFixed(2)} pounds an hour` : "readings are missing"],
      ["Worst hour", at.lost === null ? "not on record" : `from ${clock(high)}`, at.lost === null ? "readings are missing" : `${at.air === null ? "" : `${warmth(Math.round(at.air))} air, `}${fmt(at.wind!)} mph wind`],
      [`Concrete at ${warmth(s.warm - 10)}`, count(d.cooler.over), `over the limit that day, and ${day.over} at ${warmth(s.warm)}`],
    ])}`;
  },
  shot: (s, d) => ({ args: ["twin", "weather", "--id", d.id, "--day", dated(s.month, d.day), "--hours", d.path, "--concrete-f", String(s.warm)] }),
});

function dated(month: number, day: number) {
  return `${YEAR}-${String(month).padStart(2, "0")}-${String(day).padStart(2, "0")}`;
}
