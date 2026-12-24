/**
 * `twin haul`: the least that US cement must travel from its plants and ports to where it is used. USGS prints what each
 * district shipped and what each state took. The engine finds the plan with the fewest tonne-kilometres that fits both,
 * and checks its proof before it answers. Close a district or a port and it works the country out again.
 *
 * `twin rail` is what happened: the tons that a public sample of the railroads' waybills puts between two regions.
 */
import { esc, figure, fmt, pct, tables } from "./lib";

export interface State {
  /** The origin that ships nothing, by the engine's name for it, or `all` when everything is open. */
  without: string;
  look: "country" | "close" | "rail";
  /** The year whose waybills are shown when the look is `rail`. */
  year: string;
}
interface Origin {
  name: string;
  port: boolean;
  /** Tonnes it ships in this plan, and how many of them it takes over from the one that closed. */
  tonnes: number;
  more: number;
  /** Kilometres of haul that one more tonne here would save. */
  value: number;
}
interface Plan {
  mean: number;
  tonnes: number;
  /** Tonnes that travel no farther than so many kilometres. */
  within: [km: number, tonnes: number][];
  origins: Origin[];
  states: { code: string; mean: number }[];
}
/** A region by its code and the city that it is called by. */
type Region = [code: string, city: string];
interface Rail {
  years: string[];
  /** Tonnes of cement that went by rail in each year. */
  all: number[];
  /** Tonnes with one bill between two regions that the Board names, with their standard error, by year. */
  moves: { from: Region; to: Region; tonnes: (number | undefined)[]; off: (number | undefined)[] }[];
}
export interface Data {
  rail?: Rail;
  now: Plan;
  /** With everything open. */
  all: Plan;
  /** The mean haul without each origin in turn. */
  losses: [name: string, mean: number][];
}

const NAMES = Object.fromEntries(
  "AL Alabama,AR Arkansas,AZ Arizona,CA California,CO Colorado,CT Connecticut,DC Washington D.C.,DE Delaware,FL Florida,GA Georgia,IA Iowa,ID Idaho,IL Illinois,IN Indiana,KS Kansas,KY Kentucky,LA Louisiana,MA Massachusetts,MD Maryland,ME Maine,MI Michigan,MN Minnesota,MO Missouri,MS Mississippi,MT Montana,NC North Carolina,ND North Dakota,NE Nebraska,NH New Hampshire,NJ New Jersey,NM New Mexico,NV Nevada,NY New York,OH Ohio,OK Oklahoma,OR Oregon,PA Pennsylvania,RI Rhode Island,SC South Carolina,SD South Dakota,TN Tennessee,TX Texas,UT Utah,VA Virginia,VT Vermont,WA Washington,WI Wisconsin,WV West Virginia,WY Wyoming"
    .split(",")
    .map((s) => [s.slice(0, 2), s.slice(3)]),
) as Record<string, string>;
export const stateName = (code: string) => NAMES[code] ?? code;

const PORT = /^port of (.+), [A-Z]{2}$/;
/** An origin's name in words: `Texas, northern` is northern Texas, and three states get their "and". */
export const originName = (name: string) => {
  const port = PORT.exec(name)?.[1];
  if (port) return `Port of ${port}`;
  const half = /^Texas, (.+)$/.exec(name)?.[1];
  if (half) return `${half[0]!.toUpperCase()}${half.slice(1)} Texas`;
  return / and /.test(name) ? name : name.replace(/, ([^,]+)$/, " and $1");
};
/** The same inside a sentence, with what it is. */
const whose = (name: string) => (PORT.test(name) ? `the port of ${PORT.exec(name)![1]}` : `the plants of ${originName(name).replace(/^(North|South)ern Texas/, (t) => t.toLowerCase().replace("texas", "Texas"))}`);

const read = (d: any): Plan => ({
  mean: Number(d.mean_km),
  tonnes: Number(d.tons),
  within: d.within.map((w: any) => [Number(w.km), Number(w.tons)]),
  origins: d.origins.map((o: any) => ({ name: o.name, port: o.kind === "port", tonnes: Number(o.tons), more: Number(o.more ?? 0), value: Number(o.value_km) })),
  states: d.states.map((s: any) => ({ code: s.state, mean: Number(s.mean_km) })),
});
/** How much farther each state's cement comes, the worst first. */
const hits = ({ now, all }: Data) =>
  now.states
    .map((s) => ({ ...s, was: all.states.find((a) => a.code === s.code)!.mean }))
    .sort((a, b) => b.mean - b.was - (a.mean - a.was));
const mt = (tonnes: number) => fmt(tonnes / 1e6, tonnes < 1e6 ? 2 : 1);
/** With a space that keeps the unit on its line. */
const far = (km: number) => `${fmt(km, 1)}\u00a0km`;

const readRail = (d: any): Rail => {
  const region = (code: string, name: string): Region => [code, name.split(/[-,]/)[0]!];
  return {
    years: d.years,
    all: d.totals.map((t: any) => Number(t.tons)),
    moves: d.moves.map((m: any) => ({
      from: region(m.from, m.from_name),
      to: region(m.to, m.to_name),
      tonnes: m.years.map((y: any) => (y ? Number(y.tons) : undefined)),
      off: m.years.map((y: any) => (y ? Number(y.error) : undefined)),
    })),
  };
};
/** What went by rail in a year, the heaviest first. */
const ran = (rail: Rail, year: string) => {
  const i = rail.years.indexOf(year);
  return rail.moves
    .flatMap(({ from, to, tonnes, off }) => (tonnes[i] ? [{ from, to, tonnes: tonnes[i], off: off[i]! }] : []))
    .sort((a, b) => b.tonnes - a.tonnes);
};
/** What each region sent or took, the most first. */
const ends = (moves: ReturnType<typeof ran>, end: "from" | "to") => {
  const sum = new Map<string, { code: string; city: string; tonnes: number }>();
  for (const m of moves) {
    const [code, city] = m[end];
    const row = sum.get(code) ?? { code, city, tonnes: 0 };
    row.tonnes += m.tonnes;
    sum.set(code, row);
  }
  return [...sum.values()].sort((a, b) => b.tonnes - a.tonnes);
};

/** With everything open the answer never changes, so it is asked for once. */
let open: Plan | undefined;
/** Nor does the table of waybills. */
let bills: Rail | undefined;

/* ---------- What went by rail ---------- */
const told = (s: State, rail: Rail) => {
  const moves = ran(rail, s.year);
  const [first] = moves.filter((m) => m.from[0] !== m.to[0]);
  const named = moves.reduce((sum, m) => sum + m.tonnes, 0);
  return `<b>Trains brought ${mt(rail.all[rail.years.indexOf(s.year)]!)} million tonnes of cement in ${s.year}.</b> The waybills follow ${mt(named)} million of them from region to region. The most, ${mt(first!.tonnes)} million, went from ${esc(first!.from[1])} to ${esc(first!.to[1])}.`;
};
const counted = (s: State, rail: Rail) => {
  const moves = ran(rail, s.year);
  const named = moves.reduce((sum, m) => sum + m.tonnes, 0);
  const all = rail.all[rail.years.indexOf(s.year)]!;
  const most = moves[0]!.tonnes;
  const kt = (tonnes: number) => fmt(tonnes / 1000);
  const top = ends(moves, "to").slice(0, 3);
  return `<div class="tally"><b class="go">${mt(all)}<small>Mt</small></b><span>of cement by rail in ${s.year}, from a sample of one waybill in five</span></div>
<div class="reach rode"><p>Followed from region to region<b>${mt(named)} Mt</b></p><div aria-hidden="true"><div><i style="--w:${((named / all) * 100).toFixed(2)}%"></i></div></div></div>
<div class="ranking"><p>The heaviest<span>thousand tonnes ± error</span></p><ul class="spans ranges">${moves
    .slice(0, 6)
    .map((m) => `<li><span>${esc(m.from[0] === m.to[0] ? `Within ${m.from[1]}’s region` : `${m.from[1]} to ${m.to[1]}`)}</span><em>${kt(m.tonnes)}<small> ±${kt(m.off)}</small></em><div aria-hidden="true"><i style="width:${((m.tonnes / most) * 100).toFixed(1)}%"></i></div></li>`)
    .join("")}</ul></div>
<div class="record"><p>Where the most arrived</p><dl>${top.map((x) => `<div><dt>${esc(x.city)}</dt><dd><b>${mt(x.tonnes)} Mt</b></dd></div>`).join("")}</dl></div>`;
};
/** For the stage: thousands of tonnes on every way, and the cities to name. */
const riding = (s: State, rail: Rail) => {
  const moves = ran(rail, s.year);
  const round = (tonnes: number) => Math.round(tonnes / 100) / 10;
  const [sent, came] = [ends(moves, "from"), ends(moves, "to")];
  const most = [...sent.slice(0, 3).map((x) => ({ ...x, sent: true })), ...came.map((x) => ({ ...x, sent: false }))]
    .filter((x, i, list) => list.findIndex((o) => o.code === x.code) === i)
    .slice(0, 5);
  return {
    year: Number(s.year),
    moves: moves.map((m) => [`${m.from[0]}>${m.to[0]}`, round(m.tonnes)]),
    most: most.map((x) => [x.code, x.city, round(x.tonnes), x.sent]),
  };
};

export default figure<State, Data>({
  needs: "twin haul",
  state: { without: "all", look: "country", year: "2024" },
  async run(ask, s) {
    const all = (open ??= read((await ask(["twin", "haul"])).data));
    if (s.look === "rail") return { now: all, all, losses: [], rail: (bills ??= readRail((await ask(["twin", "rail"])).data)) };
    const now = s.without === "all" ? all : read((await ask(["twin", "haul", "--without", s.without])).data);
    return { now, all, losses: (await tables.load()).losses };
  },
  say(s, d) {
    const { now, all } = d;
    if (d.rail) return told(s, d.rail);
    if (s.without === "all")
      return `<b>Cement has to travel at least ${far(now.mean)} on average.</b> That is the shortest way to bring ${mt(now.tonnes)} million tonnes from every plant and port to where it is used, and the engine proves that no plan beats it. Close one and see who feels it.`;
    const [worst] = hits(d);
    const more = now.mean - all.mean;
    const lost = all.origins.find((o) => o.name === s.without)!;
    return `<b>Without ${esc(whose(s.without))}, cement travels ${far(now.mean)} on average${Math.abs(more) < 0.05 ? ", as far as before" : `, ${far(Math.abs(more))} ${more > 0 ? "farther" : "less"}`}.</b> The ${lost.port ? "other ports" : "ports"} land its ${mt(lost.tonnes)} million tonnes instead${worst && worst.mean - worst.was > 1 ? `, and what ${esc(stateName(worst.code))} uses comes ${fmt(worst.mean)}\u00a0km instead of ${fmt(worst.was)}` : ""}.`;
  },
  view(s, d) {
    const { now, all, losses } = d;
    if (d.rail) return counted(s, d.rail);
    const shut = s.without !== "all";
    const more = now.mean - all.mean;
    const bar = (p: Plan) => {
      const steps = [...p.within.map(([, t]) => t), p.tonnes];
      return `<div>${steps.map((t, i) => `<i style="--w:${(((t - (steps[i - 1] ?? 0)) / p.tonnes) * 100).toFixed(2)}%"></i>`).join("")}</div>`;
    };
    const near = (p: Plan) => Math.round((p.within.find(([km]) => km === 100)![1] / p.tonnes) * 100);
    const ranked = losses.toSorted((a, b) => b[1] - a[1]);
    const top = ranked.slice(0, 5);
    const mine = ranked.find(([name]) => name === s.without);
    const rows = mine && !top.includes(mine) ? [mine, ...top.slice(0, 4)] : top;
    const most = ranked.length ? ranked[0]![1] - all.mean : 1;
    const signed = (v: number) => `${v < -0.05 ? "−" : "+"}${far(Math.abs(v))}`;
    const felt = shut ? hits(d).slice(0, 3) : now.states.toSorted((a, b) => b.mean - a.mean).slice(0, 3).map((x) => ({ ...x, was: x.mean }));
    return `<div class="tally"><b class="${more > 0.05 ? "no" : "go"}">${fmt(now.mean, 1)}<small>km</small></b><span>${shut ? `the shortest an average tonne can travel, ${signed(more)}` : "the shortest an average tonne can travel"}${shut ? ' <button type="button" class="reopen" data-set="{&quot;without&quot;:&quot;all&quot;}">Open it again</button>' : ""}</span></div>
<div class="reach"><p>Travels 100 km or less<b>${near(now)}%${shut ? `, was ${near(all)}%` : ""}</b></p><div aria-hidden="true">${bar(now)}${shut ? bar(all) : ""}</div><p class="ticks" aria-hidden="true">${["50", "100", "200", "400", "800", "more"].map((t, i) => `<span class="far${i}">${t}</span>`).join("")}<span>km</span></p></div>
${
  rows.length
    ? `<div class="ranking"><p>What closing each one adds to every tonne</p><ul class="spans ranges">${rows
        .map(([name, mean]) => {
          const on = name === s.without;
          return `<li><button type="button" data-set="${esc(JSON.stringify({ without: on ? "all" : name }))}"${on ? ' aria-current="true"' : ""}>${esc(originName(name))}</button><em>${signed(mean - all.mean)}</em><div aria-hidden="true"><i${on ? ' class="on"' : ""} style="left:0;width:max(3px,${pct(Math.max(0, mean - all.mean), 0, most)})"></i></div></li>`;
        })
        .join("")}</ul></div>`
    : ""
}
<div class="record"><p>${shut ? "Who feels it most" : "The longest hauls"}</p><dl>${felt.map((x) => `<div><dt>${esc(stateName(x.code))}</dt><dd>${shut ? `${fmt(x.was)} → <b>${fmt(x.mean)} km</b>` : `<b>${fmt(x.mean)} km</b>`}</dd></div>`).join("")}</dl></div>`;
  },
  shot: (s, d) => ({ args: d.rail ? ["twin", "rail"] : ["twin", "haul", ...(s.without === "all" ? [] : ["--without", s.without])] }),
  scene: (s, d) => ({
    without: d.rail ? "all" : s.without,
    look: s.look,
    ...(d.rail ? { rail: riding(s, d.rail) } : {}),
    // By the engine's names, which are those of the record that the stage reads: kilometres, then thousands of tonnes.
    origins: Object.fromEntries(d.now.origins.map((o) => [o.name, [o.value, o.tonnes / 1000]])),
    usual: Object.fromEntries(d.all.origins.filter((o) => o.port).map((o) => [o.name, Math.round(o.tonnes / 100) / 10])),
    hits: d.rail || s.without === "all" ? [] : hits(d).filter((x) => x.mean - x.was > 1).slice(0, 4).map((x) => [x.code, stateName(x.code), Math.round(x.mean - x.was)]),
  }),
});
