/** `twin shock`: a state takes more or less cement, or some of a district's kilns stop, and who ships less for it. */
import regions from "../../data/regions.json";
import { originName, stateName } from "../names";
import { esc, figure, fmt, pct, reads } from "./lib";

interface State {
  view: "demand" | "kiln";
  state: string;
  change: number;
  district: string;
  /** One kiln, half of them, or all. */
  stop: "one" | "half" | "all";
  /** The first month, counted from the first of the twelve that the engine holds. */
  start: number;
  months: number;
}
interface Data {
  /** The twelve months as they were. */
  year: any;
  answer: any;
  /** Of the district's kilns, how many it has and how many stop. */
  kilns: [stopped: number, all: number];
}
const { wide, tall, states, districts, people } = regions as unknown as {
  wide: number;
  tall: number;
  /** A state's code, the number of its district or -1, and its outline. Texas is there twice. */
  states: [code: string, district: number, path: string][];
  /** The middle of each district's mills, in the engine's order. */
  districts: [name: string, x: number, y: number][];
  mills: [x: number, y: number][];
  people: Record<string, [x: number, y: number]>;
};
/** Every mill as a point that a round pen makes a dot of. */
const mills = (regions.mills as [number, number][]).map(([x, y]) => `M${x} ${y}h0`).join("");

const NUMBERS = ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];
const count = (n: number) => NUMBERS[n] ?? String(n);
const monthName = (month: string, style: "long" | "short" = "long") => new Date(`${month}-15T00:00:00Z`).toLocaleString("en-US", { month: style, timeZone: "UTC" });
const inYear = (month: string) => `${monthName(month)} ${month.slice(0, 4)}`;
/** Tonnes as people say them: 34,000 tonnes, 1.9 million tonnes. */
const tonnes = (t: number) => (t >= 999_500 ? `${fmt(t / 1e6, t < 1e7 ? 1 : 0)} million tonnes` : t >= 9950 ? `${fmt(Math.round(t / 1000) * 1000)} tonnes` : `${fmt(t)} tonnes`);
const short = (t: number) => (t >= 999_500 ? `${fmt(t / 1e6, 2)} Mt` : `${fmt(t / 1000, t < 9950 ? 1 : 0)} kt`);
const signed = (v: number, digits = 1) => `${v > 0 ? "+" : ""}${fmt(v, digits)}`;
/** The same for a range: between 25,000 and 44,000, or between 1.3 and 2.2 million. */
const between = (low: number, high: number) => (high >= 999_500 ? `between ${fmt(low / 1e6, 1)} and ${fmt(high / 1e6, 1)} million` : `between ${fmt(Math.round(low / 1000) * 1000)} and ${fmt(Math.round(high / 1000) * 1000)}`);
/** A share as the engine rounds it, which leaves nothing of a very small one. */
const part = (o: { tons: number; share: number }) => (o.tons && !o.share ? `${o.tons > 0 ? "+" : "−"}under 0.1` : signed(o.share));
/** A district inside a sentence. */
const inWords = (name: string) => (name === "imports" ? "imports" : originName(name).replace(/^(North|South)ern/, (t) => t.toLowerCase()));

let year: Promise<any> | undefined;
const question = (s: State, d: Pick<Data, "year" | "kilns">) => {
  const months = d.year.months as string[];
  return s.view === "demand"
    ? ["twin", "shock", "--state", s.state, "--percent", String(s.change), "--from", months[0]!, "--months", String(months.length)]
    : ["twin", "shock", "--district", s.district, "--kilns", String(d.kilns[0]), "--from", months[s.start]!, "--months", String(Math.min(s.months, months.length - s.start))];
};

/** An arc from a district's mills to where the people of a state live. */
function arc([x0, y0]: number[], [x1, y1]: number[]) {
  const [dx, dy] = [x1! - x0!, y1! - y0!];
  const lift = Math.sign(dx || 1) * 0.18;
  return `M${x0} ${y0}Q${Math.round(x0! + dx / 2 + dy * lift)} ${Math.round(y0! + dy / 2 - dx * lift)} ${x1} ${y1}`;
}

/** Which labels stand clear of those before them, where a pixel is `scale` of the map's units. */
function clear<T extends { x: number; y: number }>(labels: T[], scale: number) {
  const kept: T[] = [];
  for (const l of labels) if (!kept.some((k) => Math.abs(k.x - l.x) < 56 * scale && Math.abs(k.y - l.y) < 23 * scale)) kept.push(l);
  return kept;
}

function map(s: State, d: Data) {
  const demand = s.view === "demand";
  const rows = d.answer.origins as any[];
  const moved = districts.map(([name]) => (demand ? rows.find((o) => o.name === name) : undefined));
  const share = moved.map((o) => Math.abs(Number(o?.change_percent ?? 0)));
  const tons = moved.map((o) => Math.abs(Number(o?.change ?? 0)));
  // What a state's own mills send it needs no line.
  const home = new Set(states.filter(([code]) => code === s.state).map(([, n]) => n));
  const [top, most] = [Math.max(...share, 0.01), Math.max(...tons.filter((_, n) => !home.has(n)), 1)];
  const own = districts.findIndex(([name]) => name === s.district);
  const land = states
    .map(([code, n, path]) => {
      const heat = n < 0 ? 0 : demand ? Math.sqrt(share[n]! / top) : n === own ? 0.35 + 0.65 * (d.kilns[0] / d.kilns[1]) : 0;
      const press = demand ? { state: code } : n < 0 ? null : { district: districts[n]![0] };
      return `<path d="${path}"${n < 0 && !demand ? ' class="none"' : ""} style="--t:${(heat * 100).toFixed(0)}%"${press ? ` data-set="${esc(JSON.stringify(press))}"` : ""}/>`;
    })
    .join("");
  // Drawn once more on top, so that no neighbour covers its border.
  const chosen = states.filter(([code, n]) => (demand ? code === s.state : n === own)).map(([, , path]) => path);
  const to = people[s.state]!;
  const ways = districts.map(([, x, y], n) => `<path d="${arc([x, y], to)}" style="--w:${demand && !home.has(n) && tons[n]! > most / 50 ? Math.max(1.5, 14 * (tons[n]! / most)).toFixed(1) : 0}"/>`).join("");
  const named = demand
    ? clear(districts.map(([, x, y], n) => ({ x, y, share: share[n]!, text: `${signed(Number(moved[n]?.change_percent ?? 0))}%` })).filter((t) => t.share >= 0.05).toSorted((a, b) => b.share - a.share), 1 / 0.42).slice(0, 5)
    : [];
  // On a phone the map is a third as wide as its units, and only what is clear there stays.
  const always = new Set(clear(named, 1 / 0.27));
  return `<div class="land ${demand && s.change > 0 ? "up" : "down"}" aria-hidden="true"><svg viewBox="0 0 ${wide} ${tall}"><g class="states">${land}</g><path class="chosen" d="${chosen.join("")}"/><path class="mills" d="${mills}"/><g class="ways">${ways}</g></svg>${named
    .map((t) => `<b${always.has(t) ? "" : ' class="roomy"'} style="left:${pct(t.x, 0, wide)};top:${pct(t.y, 0, tall)}">${t.text}</b>`)
    .join("")}</div>`;
}

/** Who ships less or more, the largest first. */
function felt(s: State, d: Data) {
  const rows = (d.answer.origins as any[]).map((o) => ({ name: o.name as string, tons: Number(o.change), share: Number(o.change_percent), used: o.kilns_used_percent })).toSorted((a, b) => Math.abs(b.tons) - Math.abs(a.tons));
  const most = Math.max(1, Math.abs(rows[0]!.tons));
  const rest = rows.slice(6).reduce((sum, o) => sum + o.tons, 0);
  return `<div class="felt ${s.change > 0 ? "up" : "down"}"><p><span>${s.change ? `Ships ${s.change > 0 ? "more" : "less"}` : "Ships as before"}</span><span>tonnes a year</span></p><ol>${rows
    .slice(0, 6)
    .map(
      (o) => `<li><b>${o.name === "imports" ? "Imports" : esc(originName(o.name))}</b><em>${signed(o.tons, 0)}</em><i style="--w:${((Math.abs(o.tons) / most) * 100).toFixed(1)}%"></i><small>${part(o)}% of what ${o.name === "imports" ? "lands" : "it ships"}${o.used === null ? "" : `, kilns ran at ${Math.round(Number(o.used))}%`}</small></li>`,
    )
    .join("")}</ol><p class="rest"><span>${count(rows.length - 6)} others</span><em>${signed(rest, 0)}</em></p></div>`;
}

/** What is not made while the kilns stand, and under it what then doesn't ship, month by month and to one scale. */
function months(d: Data) {
  const rows = d.answer.loss.by_month as any[];
  const most = (key: string) => Math.max(...rows.map((m) => Number(m[key])), 1);
  const top = most("clinker_lost");
  const bar = (cls: string, t: string) => `<div><i class="${cls}" style="--h:${(Number(t) / top).toFixed(4)}"></i><b>${kt(t)}</b></div>`;
  const kt = (t: string) => (Number(t) ? fmt(Number(t) / 1000, Number(t) < 9950 ? 1 : 0) : "");
  return `<div class="after" style="--low:${(most("shipped_less") / top).toFixed(4)}"><p><span>Month by month</span><span>thousand tonnes</span></p><ol>${rows
    .map((m) => `<li>${bar("made", m.clinker_lost)}<span>${monthName(m.month, "short")}</span>${bar("shipped", m.shipped_less)}</li>`)
    .join("")}</ol><ul class="key"><li><i class="made"></i>Clinker not made</li><li><i class="shipped"></i>Cement not shipped</li></ul></div>`;
}

export default figure<State, Data>({
  state: { view: "demand", state: "TX", change: -10, district: "Kansas", stop: "one", start: 6, months: 2 },
  needs: "twin shock",
  async run(ask, s) {
    year ??= ask(["twin", "shock"]).then(
      (r) => r.data,
      (error) => {
        year = undefined;
        throw error;
      },
    );
    const known = await year;
    const all = Number(known.origins.find((o: any) => o.name === s.district).kilns);
    const kilns: Data["kilns"] = [s.stop === "one" ? 1 : s.stop === "half" ? Math.ceil(all / 2) : all, all];
    return { year: known, kilns, answer: (await ask(question(s, { year: known, kilns }))).data };
  },
  show: { change: (v) => (v ? `${signed(v, 0)}%` : "no change"), months: (v) => `${v} month${v === 1 ? "" : "s"}` },
  say(s, d) {
    if (s.view === "demand") {
      const taken = Number(d.answer.demand.taken);
      if (!s.change) return `<b>${stateName(s.state)} took ${tonnes(taken)} in twelve months.</b> Drag the slider, and see who ships more or less.`;
      const most = (d.answer.origins as any[]).filter((o) => o.name !== "imports").reduce((a, b) => (Math.abs(Number(b.change_percent)) > Math.abs(Number(a.change_percent)) ? b : a));
      const way = s.change > 0 ? "more" : "less";
      const several = / and /.test(originName(most.name));
      const kilns = s.change > 0 ? ` ${several ? "Their" : "Its"} kilns ran at ${Math.round(Number(most.kilns_used_percent))}% of what they can make.` : "";
      return `<b>${stateName(s.state)} takes ${Math.abs(s.change)}% ${way}: ${tonnes(Math.abs(Number(d.answer.demand.change)))} in a year.</b> ${originName(most.name)} ${several ? "feel it most and ship" : "feels it most and ships"} ${fmt(Math.abs(Number(most.change_percent)), 1)}% ${way}.${kilns}`;
    }
    const { loss } = d.answer;
    const [stopped, all] = d.kilns;
    const which = all === 1 ? "the one kiln" : stopped === all ? `all ${count(all)} kilns` : `${count(stopped)} of the ${count(all)} kilns`;
    const long = loss.by_month.length - 5;
    return `<b>Stop ${which} in ${inWords(s.district)} for ${count(long)} month${long === 1 ? "" : "s"}, and the district ships ${tonnes(Number(loss.shipped_less))} less.</b> Going by every month since 2016, it’s ${between(Number(loss.low), Number(loss.high))}, spread over ${count(loss.by_month.length)} months.`;
  },
  view(s, d) {
    const span = d.answer.months as string[];
    if (s.view === "demand") {
      const { taken, change } = d.answer.demand;
      const sea = d.answer.origins.find((o: any) => o.name === "imports");
      const own = d.answer.origins.filter((o: any) => o.name !== "imports").reduce((sum: number, o: any) => sum + Number(o.change), 0);
      return `<div class="shock">${map(s, d)}${felt(s, d)}</div>${reads([
        [`${stateName(s.state)} took`, short(Number(taken)), `${inYear(span[0]!)} to ${inYear(span.at(-1)!)}`],
        ["The change", `${Number(change) > 0 ? "+" : Number(change) < 0 ? "−" : ""}${short(Math.abs(Number(change)))}`, s.change ? "over the same twelve months" : "nothing moves"],
        ["US kilns’ part", `${own < 0 ? "−" : own > 0 ? "+" : ""}${short(Math.abs(own))}`, "in 18 districts"],
        ["Imports’ part", `${Number(sea.change) < 0 ? "−" : Number(sea.change) > 0 ? "+" : ""}${short(Math.abs(Number(sea.change)))}`, `${signed(Number(sea.change_percent))}% of what lands`],
      ])}`;
    }
    const { loss } = d.answer;
    const [origin] = d.answer.origins;
    const [stopped, all] = d.kilns;
    return `<div class="shock">${map(s, d)}${months(d)}</div>${reads([
      ["Clinker not made", short(Number(loss.clinker_lost)), `${stopped} of ${all} kilns from ${inYear(span[0]!)}`],
      ["Cement not shipped", short(Number(loss.shipped_less)), `${short(Number(loss.low))} to ${short(Number(loss.high))}`, "hold"],
      ["Its kilns ran at", `${fmt(Number(origin.kilns_used_percent))}%`, "of what they can make, those months"],
      ["Cement in stock", short(Number(origin.cement_stock)), "at the end of 2023"],
    ])}`;
  },
  shot: (s, d) => ({ args: question(s, d) }),
});
