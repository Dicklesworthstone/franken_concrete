/** `twin stops`: every hour on record of two real kilns, with fuel or without, and how long the gas took to come back. */
import { esc, figure, fmt, pct, reads } from "./lib";

interface State {
  kiln: string;
  year: string;
  /** How long a stop has to be to count. */
  hours: number;
}
interface Year {
  year: string;
  /** Its parts on record: the hour of the year they begin at, their hours, those with fuel, and each stop in them. */
  parts: { at: number; hours: number; ran: number; stops: [at: number, hours: number][] }[];
}
interface Data {
  answer: any;
  years: Year[];
  /** The year picked, or the nearest on record for this kiln. */
  year: Year;
}

const DAY = 86_400_000;
const hourOfYear = (date: string) => (Date.parse(`${date}T00:00:00Z`) - Date.UTC(Number(date.slice(0, 4)), 0, 1)) / (DAY / 24);
const dayOf = (year: string, hour: number) => new Date(Date.UTC(Number(year), 0, 1) + (hour * DAY) / 24).toLocaleString("en-US", { month: "long", day: "numeric", timeZone: "UTC" });
const long = (h: number) => (h === 1 ? "1 hour" : h < 72 ? `${fmt(h)} hours` : `${fmt(h / 24, h % 24 ? 1 : 0)} days`);
/** The hours a class of stops lasted, as people say them. */
const CLASSES: Record<string, string> = { "1": "1 or 2 hours", "3": "3 to 5 hours", "6": "6 to 11 hours", "12": "12 to 23 hours", "24": "1 to 2 days", "48": "2 to 7 days", "168": "1 to 2 weeks", "336": "Over 2 weeks" };
const stood = ([low, high]: [string, string | null]) => (high ? `after ${low === "1" ? "1 or 2" : `${low} to ${high}`} hours out` : `after ${Number(low) / 24} days out or more`);
const MONTHS = "JFMAMJJASOND";
const FIRST = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334, 365].map((d) => d * 24);

const sum = (y: Year, key: "hours" | "ran") => y.parts.reduce((all, p) => all + p[key], 0);
const box = (at: number, hours: number) => `M${at} 0h${hours}v10h${-hours}z`;

/** Both kilns, year by year, read once. */
let record: Promise<Map<string, Year[]>> | undefined;

function ribbons(s: State, d: Data) {
  // Glens Falls is on record from May to September, and its months fill the width.
  const all = d.years.flatMap((y) => y.parts);
  const [from, to] = [FIRST.findLast((h) => h <= Math.min(...all.map((p) => p.at)))!, FIRST.find((h) => h >= Math.max(...all.map((p) => p.at + p.hours)) - 24)!];
  const months = [...MONTHS].flatMap((m, i) => (FIRST[i]! >= from && FIRST[i]! < to ? [`<i style="left:${pct(FIRST[i]!, from, to)}">${m}</i>`] : []));
  const rows = d.years.map((y) => {
    const stops = y.parts.flatMap((p) => p.stops.map(([at, h]) => [p.at + at, h] as const));
    const [brief, counted] = [stops.filter(([, h]) => h < s.hours), stops.filter(([, h]) => h >= s.hours)];
    const ran = Math.round((100 * sum(y, "ran")) / sum(y, "hours"));
    return `<li><button type="button" data-set="${esc(JSON.stringify({ year: y.year }))}" aria-pressed="${y === d.year}" aria-label="${y.year}: fuel for ${ran}% of the hours on record, ${counted.length} stops of ${long(s.hours)} or more"><b>${y.year}</b><svg viewBox="${from} 0 ${to - from} 10" preserveAspectRatio="none" aria-hidden="true"><path class="burn" d="${y.parts.map((p) => box(p.at, p.hours)).join("")}"/><path class="brief" d="${brief.map(([at, h]) => box(at, h)).join("")}"/><path class="cold" d="${counted.map(([at, h]) => box(at, h)).join("")}"/></svg><em>${ran}%</em></button></li>`;
  });
  return `<div class="ribbons${d.years.length > 10 ? " many" : ""}"><p><span class="months">${months.join("")}</span><span>fuel</span></p><ol>${rows.join("")}</ol><ul class="key"><li><i class="burn"></i>Fuel burning</li><li><i class="cold"></i>Out ${long(s.hours)} or more</li>${s.hours > 1 ? '<li><i class="brief"></i>Out for less</li>' : ""}</ul></div>`;
}

/** How long the stops of both kilns lasted, with those that count lit up. */
function lengths(s: State, d: Data) {
  const rows = d.answer.lengths as { hours: [string, string | null]; stops: string }[];
  const most = Math.max(...rows.map((r) => Number(r.stops)));
  return `<div class="lasted"><p><span>How long they were out</span><span>stops</span></p><ol>${rows
    .map(({ hours: [low, high], stops }) => `<li class="${Number(low) >= s.hours ? "in" : !high || Number(high) >= s.hours ? "part" : ""}"><span>${CLASSES[low]}</span><i style="--w:${pct(Number(stops), 0, most)}"></i><em>${stops}</em></li>`)
    .join("")}</ol></div>`;
}

export default figure<State, Data>({
  state: { kiln: "Catskill", year: "2007", hours: 48 },
  needs: "twin stops",
  async run(ask, s) {
    record ??= (async () => {
      const { kilns } = (await ask(["twin", "stops"])).data;
      const [first, last] = [Math.min(...kilns.map((k: any) => Number(k.from.slice(0, 4)))), Math.max(...kilns.map((k: any) => Number(k.to.slice(0, 4))))];
      const answers = await Promise.all(Array.from({ length: last - first + 1 }, (_, i) => ask(["twin", "stops", "--year", String(first + i)])));
      const found = new Map<string, Year[]>();
      for (const part of answers.flatMap((a) => a.data.year)) {
        const years = found.get(part.kiln) ?? found.set(part.kiln, []).get(part.kiln)!;
        if (years.at(-1)?.year !== part.year) years.push({ year: part.year, parts: [] });
        years.at(-1)!.parts.push({ at: hourOfYear(part.from), hours: Number(part.hours), ran: Number(part.ran), stops: part.stops.map((q: string[]) => q.map(Number)) });
      }
      return found;
    })().catch((error) => {
      record = undefined;
      throw error;
    });
    const years = (await record).get(s.kiln)!;
    const off = (y: Year) => Math.abs(Number(y.year) - Number(s.year));
    const year = years.reduce((a, b) => (off(b) < off(a) ? b : a));
    return { answer: (await ask(["twin", "stops", "--hours", String(s.hours), "--year", year.year])).data, years, year };
  },
  show: { hours: long },
  say(s, d) {
    const { year } = d;
    const [ran, all] = [sum(year, "ran"), sum(year, "hours")];
    const stops = year.parts.flatMap((p) => p.stops.map(([at, h]) => ({ at: p.at + at, h, before: at === 0, beyond: at + h === p.hours })));
    const worst = stops.reduce((a, b) => (b.h > a.h ? b : a));
    const rate = Number(d.answer.stop.a_year);
    return `<b>In ${year.year} the ${s.kiln} kiln burned for ${fmt(ran)} of ${fmt(all)} hours on record, with ${stops.length} stops.</b> The longest stop ${worst.before ? "had begun by" : "began on"} ${dayOf(year.year, worst.at)} and lasted ${worst.before || worst.beyond ? "at least " : ""}${long(worst.h)}. Over all the years, a stop of ${long(s.hours)} or more came ${rate === 1 ? "once" : `${fmt(rate, rate % 1 ? 1 : 0)} times`} a year.`;
  },
  view(s, d) {
    const { stop, again } = d.answer;
    const back = stop.back.find((b: any) => b.kiln === s.kiln);
    const day = again.find((a: any) => a.within === "24");
    return `<div class="stops">${ribbons(s, d)}${lengths(s, d)}</div>${reads([
      [`Out ${long(s.hours)} or more`, `${fmt(Number(stop.a_year), Number(stop.a_year) % 1 ? 1 : 0)} a year`, `${stop.as_long} of ${stop.of} stops, both kilns`],
      ["Half the gas is back in", long(Number(back.half[1])), stood(back.stood)],
      ["Nine tenths in", long(Number(back.nine_tenths[1])), `half of them took ${back.nine_tenths[0]} to ${back.nine_tenths[2]} hours`],
      ["Out again within a day", `${day.percent}%`, "of the times it was lit, both kilns"],
    ])}`;
  },
  shot: (s, d) => ({ args: ["twin", "stops", "--hours", String(s.hours), "--year", d.year.year] }),
});
