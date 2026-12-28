/**
 * `twin docks`: where cement comes ashore, and the ships that lay there in 2023. A dock's year is drawn as twelve rows of
 * days, with every stay and the wait at anchor before it at its hour. The engine has them from the positions that ships
 * send by radio, the silos from the Corps of Engineers' surveys, and the tons from customs.
 */
import { onMap, states, tall, wide } from "../districts";
import { clamp, esc, figure, fmt, pct, reads } from "./lib";

export interface State {
  /** A dock by the Corps of Engineers' number. */
  dock: string;
}
interface Call {
  /** Hours since the year began: when the ship made fast, and for how long it lay there. */
  from: number;
  hours: number;
  /** Hours from its first anchor to the dock. */
  waited: number;
  /** What it brought, where customs counted a single load in that month, t. */
  load?: number;
}
interface Dock {
  calls: Call[];
  /** Hours that half of the ships stayed for, or longer. */
  half: number;
  /** Short tons in the silos, and short tons an hour, as the surveys have them. */
  silos?: number;
  rate?: number;
  /** What customs counted in the port's district, t, and where the most of it came from. Not on the Great Lakes. */
  district?: { name: string; tons: number; most: string };
}
interface Spot {
  id: string;
  ships: number;
  at: [x: number, y: number];
}
export interface Data {
  dock: Dock;
  /** Every dock on the mainland, and how many ships surely came for cement. */
  spots: Spot[];
  docks: number;
}

/** The docks that take nothing but cement and had the most ships: by what they are called here, where they are, and whether on the Great Lakes. */
export const DOCKS: [id: string, name: string, place: string][] = [
  ["0UPK", "Glacier Northwest", "Seattle"],
  ["0UEB", "CalPortland", "Portland, Oregon"],
  ["1J6D", "Argos", "Houston"],
  ["0YKC", "Cemex", "Channelview, Texas"],
  ["0YGG", "Houston Cement West", "Houston"],
  ["0SXS", "Texas Lehigh", "Corpus Christi"],
  ["0SEL", "Holcim", "Tampa"],
  ["1259", "McInnis", "the Bronx"],
  ["0Y5E", "Marine Industrial Park", "Boston"],
  ["0N15", "Holcim’s cement plant", "Alpena, Michigan"],
  ["0US1", "Lafarge", "Green Bay"],
  ["0VG9", "Holcim", "Cleveland"],
  ["0V9Z", "Lafarge", "Oswego, New York"],
  ["0VB8", "Holcim", "Buffalo"],
  ["0VDW", "Lafarge", "Muskegon, Michigan"],
  ["0VLY", "Heidelberg", "Rochester, New York"],
];
const NUMBERS = ["none", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine"];
const YEAR = 2023;
const START = Date.UTC(YEAR, 0, 1);
const HOURS = 8760;
const MONTHS = Array.from({ length: 12 }, (_, m) => ({
  name: new Date(Date.UTC(YEAR, m)).toLocaleString("en-US", { month: "short", timeZone: "UTC" }),
  from: (Date.UTC(YEAR, m) - START) / 3_600_000,
  days: new Date(Date.UTC(YEAR, m + 1, 0)).getUTCDate(),
}));
const land = states.map(([, , path]) => path).join("");

const hours = (when: string) => (Date.parse(`${when}:00Z`) - START) / 3_600_000;
const span = (h: number) => (h < 48 ? `${fmt(h)} hours` : `${fmt(h / 24, 1)} days`);
/** Hours of the year with a ship at the dock. Two at once count once. */
export function busy(calls: Call[]) {
  let [all, end] = [0, 0];
  for (const c of calls.toSorted((a, b) => a.from - b.from)) {
    const to = Math.min(HOURS, c.from + c.hours);
    all += Math.max(0, to - Math.max(end, c.from, 0));
    end = Math.max(end, to);
  }
  return all;
}
const share = (d: Dock) => Math.round((busy(d.calls) / HOURS) * 100);
/** What the ships with a known load landed in an hour, t: the slowest and the fastest. */
function landed(d: Dock) {
  const all = d.calls.flatMap((c) => (c.load ? [c.load / c.hours] : [])).sort((a, b) => a - b);
  return all.length ? { n: all.length, least: Math.round(all[0]!), most: Math.round(all.at(-1)!) } : undefined;
}

/** Twelve rows of days with every stay, cut where the month ends. */
function year(d: Dock) {
  const parts = (m: (typeof MONTHS)[number]) =>
    d.calls
      .flatMap((c) => [["wait", c.from - c.waited, c.from], ["ship", c.from, c.from + c.hours]] as const)
      .flatMap(([kind, a, b]) => {
        const [from, to] = [clamp((a - m.from) / 24, 0, m.days), clamp((b - m.from) / 24, 0, m.days)];
        const cut = `${a < m.from ? " on" : ""}${b > m.from + m.days * 24 ? " off" : ""}`;
        return to > from ? [`<i class="${kind}${cut}" style="left:${pct(from, 0, m.days)};width:${pct(to - from, 0, m.days)}"></i>`] : [];
      })
      .join("");
  return `<ol class="berth" aria-hidden="true">${MONTHS.map((m) => `<li><b>${m.name}</b><div style="--days:${m.days}">${parts(m)}</div></li>`).join("")}</ol>`;
}

/** Every dock as a dot, the larger the more ships came, with the one that is shown. */
function map(s: State, d: Data) {
  const round = (ships: number) => 5 + Math.sqrt(ships) * 3.4;
  const here = d.spots.find((p) => p.id === s.dock)!;
  const place = DOCKS.find(([id]) => id === s.dock)![2].replace(/^the /, "").split(",")[0]!;
  const quiet = d.spots.filter((p) => !p.ships).map((p) => `M${p.at[0].toFixed(1)} ${p.at[1].toFixed(1)}h0`).join("");
  const dots = d.spots
    .filter((p) => p.ships && p !== here)
    .map((p) => `<circle cx="${p.at[0].toFixed(1)}" cy="${p.at[1].toFixed(1)}" r="${round(p.ships).toFixed(1)}"/>`)
    .join("");
  const [x, y] = here.at;
  return `<div class="land" aria-hidden="true"><svg viewBox="-8 -8 ${wide + 16} ${tall + 16}"><path class="states" d="${land}"/><path class="quiet" d="${quiet}"/>${dots}<circle class="here" cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="${round(here.ships).toFixed(1)}"/></svg><b class="${x < wide / 2 ? "right" : "left"}" style="left:${pct(x + 8, 0, wide + 16)};top:${pct(y + 8, 0, tall + 16)}">${esc(place)}</b></div>`;
}

/** The whole list never changes, so it is asked for once. */
let list: Pick<Data, "spots" | "docks"> | undefined;
const known = (v: string | null) => (v === null ? undefined : Number(v));

export default figure<State, Data>({
  state: { dock: "0UPK" },
  needs: "twin docks",
  async run(ask, s) {
    list ??= await ask(["twin", "docks"]).then(({ data }) => ({
      docks: Number(data.docks_in_table),
      spots: data.docks.flatMap((k: any) => {
        const at = onMap(Number(k.latitude), Number(k.longitude));
        return at ? [{ id: k.id, ships: Number(k.cement_ships), at }] : [];
      }),
    }));
    const { data } = await ask(["twin", "docks", "--id", s.dock]);
    const [k] = data.docks;
    const [of] = data.districts;
    return {
      ...list!,
      dock: {
        calls: k.calls.map((c: any) => ({ from: hours(c.from), hours: Number(c.hours), waited: Number(c.at_anchor_before), load: known(c.load_t) })),
        half: Number(k.hours_at_the_dock),
        silos: known(k.silos_hold),
        rate: known(k.unloads_an_hour),
        district: of && { name: of.name.split(",")[0]!, tons: Number(of.imported_t), most: of.imported_from[0]?.country.replace("Korea, Republic of", "South Korea") },
      },
    };
  },
  say(s, { dock: d }) {
    const [, name, place] = DOCKS.find(([id]) => id === s.dock)!;
    const part = share(d);
    const fast = landed(d);
    const first = `<b>${part >= 15 ? `A cement ship lay at this dock for ${part}% of ${YEAR}.` : `${d.calls.length} ships came here for cement in ${YEAR}.`}</b>`;
    const stays = `${esc(name)} in ${esc(place)} ${part >= 15 ? `had ${d.calls.length} of them` : "turned them round fast"}, and half stayed ${span(d.half)} or longer.`;
    if (fast && d.rate) return `${first} ${stays} Customs tells the load of ${NUMBERS[fast.n]}: they landed ${fast.least} to ${fast.most} tonnes an hour, where the survey of the dock says ${fmt(d.rate)} tons.`;
    if (d.silos) return `${first} ${stays} The silos behind it hold ${fmt(d.silos)} tons, by the Corps of Engineers’ survey.`;
    return `${first} ${stays}`;
  },
  view(s, d) {
    const k = d.dock;
    const waited = k.calls.filter((c) => c.waited > 0);
    const longest = Math.max(...k.calls.map((c) => c.hours));
    const facts: Parameters<typeof reads>[0] = [
      ["Ships for cement", fmt(k.calls.length), waited.length ? `${waited.length} of them lay at anchor first` : "none lay at anchor first"],
      ["Half of them stayed", span(k.half), `or longer; the longest ${span(longest)}`],
    ];
    if (k.silos) facts.push(["The silos hold", `${fmt(k.silos)} tons`, "by the Corps of Engineers’ survey"]);
    if (k.district) facts.push([`Landed around ${k.district.name}`, `${fmt(k.district.tons)} t`, `in ${YEAR} by customs’ count, most of it from ${k.district.most}`]);
    else facts.push(["Docks for cement in the table", fmt(d.docks), "on both coasts, the Gulf, the Great Lakes and the rivers"]);
    return `<div class="tally"><b class="go">${share(k)}<small>%</small></b><span>of ${YEAR} with a cement ship at the dock, by the positions that ships send by radio</span></div>
<div class="docks"><div>${year(k)}<ul class="key" aria-hidden="true"><li><i class="ship"></i>At the dock</li><li><i class="wait"></i>At anchor before</li></ul></div>${map(s, d)}</div>${reads(facts)}`;
  },
  shot: (s) => ({ args: ["twin", "docks", "--id", s.dock] }),
});
