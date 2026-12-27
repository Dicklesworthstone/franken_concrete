/**
 * `twin closings`: which coal plants that sell fly ash are due to stop, and how much of the ash near a city comes from
 * units that go on. The engine names the plants and what is left each year; `data/ash.json` says where they stand.
 */
import ash from "../../data/ash.json";
import regions from "../../data/regions.json";
import { clamp, esc, figure, fmt, pct, reads } from "./lib";

interface State {
  /** A county by its five digits, called by its city. */
  near: string;
  km: number;
  /** The end of this year is drawn. */
  year: number;
  /** Only closings that owners have filed, or those too that were announced elsewhere. */
  plans: "filed" | "announced";
  /** Years by which every plan slips. */
  late: number;
}
interface Plant {
  id: string;
  name: string;
  state: string;
  /** Short tons of ash sold in 2025. */
  tons: number;
  /** The last year on coal, for what percent of the plant, and why. */
  stops: [year: number, percent: number, why: "due" | "announced" | "idle"][];
}
interface Data {
  tons: number;
  left: { year: number; filed: number; announced: number }[];
  plants: Plant[];
  /** Of the capacity that earlier lists had due, what percent had stopped by then. */
  record: { percent: number; by: string };
}

const { wide, tall, states, people } = regions as unknown as { wide: number; tall: number; states: [code: string, district: number, path: string][]; people: Record<string, [x: number, y: number]> };
const { km: UNIT, plants: PLACES, cities } = ash as unknown as { km: number; plants: Record<string, [x: number, y: number]>; cities: [code: string, city: string, x: number, y: number][] };
const land = states.map(([, , path]) => path).join("");
export const CITIES = cities;

const args = (s: State) => ["twin", "closings", "--near", s.near, "--within-km", String(s.km), ...(s.late ? ["--late", String(s.late)] : [])];
const city = (s: State) => cities.find(([code]) => code === s.near)!;
const tons = (v: number) => (v >= 999_500 ? `${fmt(v / 1e6, 1)} million tons` : v >= 9950 ? `${fmt(Math.round(v / 1000) * 1000)} tons` : `${fmt(Math.round(v / 100) * 100)} tons`);
const short = (v: number) => (v >= 999_500 ? `${fmt(v / 1e6, 1)}M` : `${fmt(v / 1000, v < 9950 ? 1 : 0)}k`);
/** The engine's names, without the state that some of them carry in brackets. */
const called = (p: Plant) => esc(p.name.replace(/ \([A-Z]{2}\)$/, ""));
/** And without what kind of a works it is, for a label on the map. */
const brief = (name: string) => name.replace(/ \([A-Z]{2}\)$/, "").replace(/ (Generating Station|Generating Plant|Power Station|Power Plant|Power Project|Steam Plant|Energy Center|Energy Complex|Station)$/, "");
/** What percent of a plant has stopped by the end of a year. */
const gone = (p: Plant, s: State, year = s.year) => clamp(p.stops.filter(([last, , why]) => last <= year && (s.plans === "announced" || why !== "announced")).reduce((sum, [, percent]) => sum + percent, 0), 0, 100);
const list = (names: string[]) => (names.length < 2 ? names.join("") : `${names.slice(0, -1).join(", ")} and ${names.at(-1)}`);
/** The part of the map that is drawn: the reach with some room round it, and never beyond the coasts. */
function frame(s: State) {
  const [, , x, y] = city(s);
  const high = Math.min((2.3 * s.km) / UNIT, tall);
  const across = (high * wide) / tall;
  return { left: clamp(x - across / 2, 0, wide - across), top: clamp(y - high / 2, 0, tall - high), across, high };
}
const CROWDED = new Set(["DC", "DE", "RI", "CT", "NJ", "MD", "NH", "VT"]);
/** Pixels that the map is wide, about, beside the list and on a phone. */
const [ROOMY, PHONE] = [570, 300];

/** The labels that stand clear of those before them on a map so many pixels wide. The city's hangs under its dot, a state's letters stand on their place, and the others stand over their discs. */
function clear<T extends { x: number; y: number; text: string; cls: string }>(labels: T[], px: number, high: number) {
  const kept: T[] = [];
  const half = (l: T) => (l.cls === "code" ? 13 : (l.text.length * 6.6 + 14) / 2);
  const middle = (l: T) => l.y * high + (l.cls === "city" ? 16 : l.cls === "code" ? 0 : -12);
  for (const l of labels) {
    const [w, across, down] = [half(l), l.x * px, middle(l)];
    if (across < w || across > px - w || down < 10 || down > high - 10) continue;
    if (!kept.some((k) => Math.abs(k.x - l.x) * px < half(k) + w && Math.abs(middle(k) - down) < 21)) kept.push(l);
  }
  return kept;
}

function map(s: State, d: Data) {
  const [, name, x, y] = city(s);
  const f = frame(s);
  // Lengths on the screen, in the map's units.
  const k = f.across / wide;
  /** A disc's radius for so many tons, so that its area is the ash. It grows when the map comes near, though less than the map. */
  const round = (t: number) => Math.sqrt(t / 1_150_000) * 46 * k * clamp(k ** -0.5, 1, 1.7);
  const near = new Map(d.plants.map((p) => [p.id, p]));
  const far = Object.entries(PLACES)
    .filter(([id]) => !near.has(id))
    .map(([, [px, py]]) => `M${px} ${py}h0`)
    .join("");
  const discs = d.plants
    .toSorted((a, b) => b.tons - a.tons)
    .map((p) => {
      const [px, py] = PLACES[p.id]!;
      const lost = gone(p, s);
      const [all, on] = [Math.max(round(p.tons), 5 * k), lost < 100 ? Math.max(round((p.tons * (100 - lost)) / 100), 4 * k) : 0];
      return `${lost ? `<circle class="was" cx="${px}" cy="${py}" r="${all.toFixed(2)}"/>` : ""}<circle class="on" cx="${px}" cy="${py}" r="${on.toFixed(2)}"/>`;
    })
    .join("");
  const place = (px: number, py: number) => ({ x: (px - f.left) / f.across, y: (py - f.top) / f.high });
  const labels = [
    { ...place(x, y), text: name, cls: "city" },
    ...d.plants
      .toSorted((a, b) => b.tons - a.tons)
      .map((p) => {
        const [px, py] = PLACES[p.id]!;
        return { ...place(px, py - Math.max(round(p.tons), 5 * k)), text: brief(p.name), cls: gone(p, s) ? "shut" : "" };
      })
      .filter((l) => l.text.length < 24),
  ];
  const high = (px: number) => (px * f.high) / f.across;
  const drawn = clear(labels, ROOMY, high(ROOMY)).slice(0, 9);
  const always = new Set(clear(drawn, PHONE, high(PHONE)).slice(0, 5));
  // The small states of the crowded coast make room for the ones beside them.
  const letters = Object.entries(people)
    .map(([text, [px, py]]) => ({ ...place(px, py), text, cls: "code" }))
    .toSorted((a, b) => Number(CROWDED.has(a.text)) - Number(CROWDED.has(b.text)));
  const free = (kept: Iterable<(typeof labels)[number]>, px: number) => clear([...kept, ...letters], px, high(px)).filter((l) => l.cls === "code");
  const tight = new Set(free(always, PHONE).map((l) => l.text));
  const codes = free(drawn, ROOMY)
    .map(({ text }) => `<text${tight.has(text) ? "" : ' class="roomy"'} x="${people[text]![0]}" y="${people[text]![1]}">${text}</text>`)
    .join("");
  return `<div class="land" aria-hidden="true"><svg viewBox="${[f.left, f.top, f.across, f.high].map((v) => v.toFixed(1)).join(" ")}" style="--k:${k.toFixed(4)}"><path class="states" d="${land}"/><g class="codes">${codes}</g><circle class="reach" cx="${x}" cy="${y}" r="${s.km / UNIT}"/><path class="far" d="${far}"/>${discs}<path class="here" d="M${x} ${y}h0"/></svg>${drawn
    .map((l) => `<b class="${l.cls}${always.has(l) ? "" : " roomy"}" style="left:${pct(l.x, 0, 1)};top:${pct(l.y, 0, 1)}">${esc(l.text)}</b>`)
    .join("")}</div>`;
}

/** The ash that is left at the end of each year, with the part that only announced closings would take. */
function years(s: State, d: Data) {
  return `<div class="years"><p><span>From units that go on</span><span>tons a year</span></p><ol>${d.left
    .map((y) => {
      const v = y[s.plans];
      return `<li${y.year === s.year ? ' class="now"' : ""}><b>${y.year}</b><i style="--w:${((v / d.tons) * 100).toFixed(1)}%"></i><em>${short(v)}</em></li>`;
    })
    .join("")}</ol></div>`;
}

/** The plants that stop by 2030 and take the most ash with them. */
function leaving(s: State, d: Data) {
  const rows = d.plants
    .map((p) => ({ p, lost: (p.tons * gone(p, s, 2030)) / 100, last: Math.max(...p.stops.filter(([y, , why]) => y <= 2030 && (s.plans === "announced" || why !== "announced")).map(([y]) => y)) }))
    .filter((r) => r.lost > 0)
    .toSorted((a, b) => b.lost - a.lost);
  if (!rows.length) return `<div class="leaving"><p><span>Due to stop by 2030</span></p><p class="none">None of them, by these plans</p></div>`;
  return `<div class="leaving"><p><span>Due to stop by 2030</span><span>tons sold in 2025</span></p><ol>${rows
    .slice(0, 5)
    .map(({ p, lost, last }) => `<li${last <= s.year ? ' class="shut"' : ""}><b>${called(p)}, ${p.state}</b><span>${last}</span><em>${short(lost)}</em></li>`)
    .join("")}</ol>${rows.length > 5 ? `<p class="rest"><span>${rows.length - 5} more</span><span>${short(rows.slice(5).reduce((sum, r) => sum + r.lost, 0))}</span></p>` : ""}</div>`;
}

export default figure<State, Data>({
  state: { near: "08031", km: 300, year: 2030, plans: "filed", late: 0 },
  needs: "twin closings",
  async run(ask, s) {
    const told = (await ask(args(s))).data;
    const last = told.record.on_time.at(-1);
    return {
      tons: Number(told.sold_2025) * 1000,
      left: told.left.map((y: any) => ({ year: Number(y.end_of), filed: Number(y.sold) * 1000, announced: Number(y.sold_if_announced) * 1000 })),
      plants: told.plants.map((p: any) => ({ id: p.eia_id, name: p.name, state: p.state, tons: Number(p.sold_2025) * 1000, stops: p.stops.map(([y, percent, why]: string[]) => [Number(y), Number(percent), why]) })),
      record: { percent: Number(last.stopped_by_the_end_of_that_year_percent), by: last.to_the_end_of },
    };
  },
  show: { km: (v) => `${fmt(v)} km`, year: (v) => `end of ${v}`, late: (v) => (v ? `${v} year${v === 1 ? "" : "s"} late` : "on time") },
  say(s, d) {
    const where = esc(city(s)[1]);
    if (!d.plants.length) return `<b>No coal plant within ${fmt(s.km)} km of ${where} sold fly ash in 2025.</b> Reach farther, and see where the nearest comes from.`;
    const left = d.left.find((y) => y.year === s.year)![s.plans];
    const share = Math.round((left / d.tons) * 100);
    const shut = d.plants.map((p) => ({ p, lost: p.tons * gone(p, s) })).filter((r) => r.lost > 0).toSorted((a, b) => b.lost - a.lost);
    const names = shut.slice(0, shut.length === 3 ? 3 : 2).map(({ p }) => called(p));
    const rest = shut.length - names.length;
    const who = shut.length ? ` ${list(rest ? [...names, `${rest} others`] : names)} ${shut.length === 1 ? "stops" : "stop"} by then${shut.some(({ p }) => gone(p, s) < 100) ? ", in whole or in part" : ""}.` : "";
    return `<b>${share === 100 ? "All" : `${share}%`} of the fly ash sold near ${where} comes from units that run past ${s.year}${s.late ? ", if every plan slips" : ""}.</b> ${d.plants.length === 1 ? "One plant" : `${d.plants.length} plants`} within ${fmt(s.km)} km sold ${tons(d.tons)} in 2025.${who}`;
  },
  view(s, d) {
    const left = d.left.find((y) => y.year === s.year)!;
    const part = (v: number) => `${Math.round((v / d.tons) * 100)}% of what they sold`;
    return `<div class="closings">${map(s, d)}<div>${d.plants.length ? `${years(s, d)}${leaving(s, d)}` : `<p class="none">No plant within ${fmt(s.km)} km sold ash</p>`}</div></div><ul class="key closings-key" aria-hidden="true"><li><i class="on"></i>Ash from units that run past ${s.year}</li><li><i class="was"></i>From units that stop</li><li><i class="far"></i>Plants beyond ${fmt(s.km)} km</li></ul>${!d.plants.length ? "" : reads([
      ["Sold nearby in 2025", tons(d.tons), `by ${d.plants.length} plant${d.plants.length === 1 ? "" : "s"}, for any use`],
      [`Lasts past ${s.year}, as filed`, tons(left.filed), part(left.filed)],
      ["With the announced ones too", tons(left.announced), part(left.announced)],
      ["How earlier lists did", `${d.record.percent}%`, `of the capacity due by ${d.record.by} had stopped by then`],
    ])}`;
  },
  shot: (s) => ({ args: args(s) }),
});
