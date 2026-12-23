/**
 * `twin haul`: the least that US cement must travel from its plants and ports to where it is used. USGS prints what each
 * district shipped and what each state took. The engine finds the plan with the fewest tonne-kilometres that fits both,
 * and checks its proof before it answers. Close a district or a port and it works the country out again.
 */
import { esc, figure, fmt, pct, tables } from "./lib";

export interface State {
  /** The origin that ships nothing, by the engine's name for it, or `all` when everything is open. */
  without: string;
  look: "country" | "close";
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
export interface Data {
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

/** With everything open the answer never changes, so it is asked for once. */
let open: Plan | undefined;

export default figure<State, Data>({
  needs: "twin haul",
  state: { without: "all", look: "country" },
  async run(ask, s) {
    const all = (open ??= read((await ask(["twin", "haul"])).data));
    const now = s.without === "all" ? all : read((await ask(["twin", "haul", "--without", s.without])).data);
    return { now, all, losses: (await tables.load()).losses };
  },
  say(s, d) {
    const { now, all } = d;
    if (s.without === "all")
      return `<b>Cement has to travel at least ${far(now.mean)} on average.</b> That is the shortest way to bring ${mt(now.tonnes)} million tonnes from every plant and port to where it is used, and the engine proves that no plan beats it. Close one and see who feels it.`;
    const [worst] = hits(d);
    const more = now.mean - all.mean;
    const lost = all.origins.find((o) => o.name === s.without)!;
    return `<b>Without ${esc(whose(s.without))}, cement travels ${far(now.mean)} on average${Math.abs(more) < 0.05 ? ", as far as before" : `, ${far(Math.abs(more))} ${more > 0 ? "farther" : "less"}`}.</b> The ${lost.port ? "other ports" : "ports"} land its ${mt(lost.tonnes)} million tonnes instead${worst && worst.mean - worst.was > 1 ? `, and what ${esc(stateName(worst.code))} uses comes ${fmt(worst.mean)}\u00a0km instead of ${fmt(worst.was)}` : ""}.`;
  },
  view(s, d) {
    const { now, all, losses } = d;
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
<dl class="record"><p>${shut ? "Who feels it most" : "The longest hauls"}</p>${felt.map((x) => `<div><dt>${esc(stateName(x.code))}</dt><dd>${shut ? `${fmt(x.was)} → <b>${fmt(x.mean)} km</b>` : `<b>${fmt(x.mean)} km</b>`}</dd></div>`).join("")}</dl>`;
  },
  shot: (s) => ({ args: ["twin", "haul", ...(s.without === "all" ? [] : ["--without", s.without])] }),
  scene: (s, d) => ({
    without: s.without,
    look: s.look,
    // By the engine's names, which are those of the record that the stage reads: kilometres, then thousands of tonnes.
    origins: Object.fromEntries(d.now.origins.map((o) => [o.name, [o.value, o.tonnes / 1000]])),
    usual: Object.fromEntries(d.all.origins.filter((o) => o.port).map((o) => [o.name, Math.round(o.tonnes / 100) / 10])),
    hits: s.without === "all" ? [] : hits(d).filter((x) => x.mean - x.was > 1).slice(0, 4).map((x) => [x.code, stateName(x.code), Math.round(x.mean - x.was)]),
  }),
});
