/** The big drawings on the front page that aren't live figures: maps of what there is, drawn from the project's data. */
import { fetched, lanes, refusals, verbs } from "./data";
import { summary } from "./figures/day";
import { exact, num, usd } from "./figures/lib";
import { mark } from "./layout";
import { escape, icon, stills } from "./parts";
import type { Played } from "./scenarios/day";
import type { Turn } from "./tables";
import { needsDisk, opening } from "./terminal";

const verb = (name: string) => {
  const v = verbs.find((v) => v.name === name);
  if (!v) throw Error(`No command called ${name}`);
  return v;
};
/** The terminal, with a command's worked example already typed. */
export const tryIt = (name: string, example?: number) =>
  `/terminal/#run=${encodeURIComponent((example === undefined ? opening(verb(name)) : verb(name).examples[example]!).replace(/^fconc ?/, ""))}`;

/* ---------- Every command, where the work happens ---------- */
const STATIONS: [name: string, chapter: string, what: string, art: string, verbs: string[]][] = [
  ["Quarry", "kiln", "What to blend", '<path d="M4 14h12l5 12h12l5 12h22"/><path d="M4 50h56M34 38l5-9h9l5 9"/>', ["rawmix solve", "rawmix check", "rawmix clinker"]],
  ["Kiln", "kiln", "What it gives off", '<path d="M8 22l44 9v11L8 33z"/><path d="M20 24.500v11M40 28.500v11M14 36v14M44 43v7M4 50h56M55 34c4 2 4 5 0 7"/>', ["kiln clinker", "kiln calcine", "kiln carbon", "kiln line", "kiln year", "kiln stock", "kiln ash", "twin energy", "twin stops"]],
  ["Mix design", "strength", "What goes in the drum", '<path d="M14 20l18-9 18 9v22l-18 9-18-9zM14 20l18 9 18-9M32 29v22"/>', ["mix solve", "mix check", "mix change", "mix wait", "mix setting", "mix salt", "mix compare", "mix match-risk", "twin pour", "twin heat"]],
  ["Batch plant", "dispatch", "What really went in", '<path d="M12 8h14v20l-5 6h-4l-5-6zM38 8h14v20l-5 6h-4l-5-6zM19 34v8h26v-8M24 42v8M40 42v8M4 50h56"/>', ["batch water", "yield audit", "yield causes"]],
  ["Dispatch desk", "dispatch", "What leaves, and when", '<circle cx="32" cy="29" r="21"/><path d="M32 16v13l9 6"/>', ["dispatch plan", "dispatch simulate", "dispatch economics", "dispatch replan", "dispatch reservations", "gym play", "gym loads", "gym compare", "gym day", "gym fleet", "gym env"]],
  ["Truck", "load", "What may go on the road", '<path d="M6 40V28l6-9h8v21M20 34l5-14 20-5 9 7-4 14-28 2zM4 44h52"/><circle cx="14" cy="46" r="4"/><circle cx="38" cy="46" r="4"/><circle cx="49" cy="46" r="4"/>', ["load check", "load limits", "load adjust", "load returns", "load tickets", "driver clocks"]],
  ["Test lab", "strength", "What the cylinders say", '<path d="M12 8h40M12 50h40M16 8v42M48 8v42M24 20h16v24H24zM32 8v12"/>', ["quality fcr", "quality target", "quality early", "quality evaluate", "quality season", "quality investigate", "quality cores", "quality approvals", "maturity applicability"]],
];
/** What runs along under all the stations. The market has too many commands for a column of its own. */
const RAILS: [name: string, what: string, verbs: string[], chapter?: string][] = [
  ["The price", "of cement, concrete and the power to grind it", ["twin price", "twin cost", "twin bids", "mill hours", "mill bill", "mill year", "market reserve"], "market"],
  ["The country", "its plants, docks, tracks and trucks", ["twin market", "twin plants", "twin owners", "twin docks", "twin terminals", "twin readymix", "twin haul", "twin rail", "twin route", "twin bounds", "twin air", "twin weather", "twin ash"], "market"],
  ["The months ahead", "stocks, closings and forecasts that get scored", ["twin stock", "twin closings", "twin shock", "twin swing", "twin run", "twin trends", "forecast lanes", "forecast score", "forecast replay", "forecast results", "forecast calibration"], "market"],
  ["The record", "a journal, sources and clocks under all of it", ["ledger audit", "ledger verify", "ledger anchor", "ledger restore-verify", "ledger recover", "ledger recover-apply", "ledger backup", "ledger restore", "forecast import-preledger", "forecast register", "econ replay", "recon run", "reg binding", "recon margin", "reg jurisdiction", "reg status", "evidence derive", "envelope verify", "certify", "replay", "sources audit", "sources availability", "mirror catalog", "mirror rights", "mirror clocks", "mirror verify", "claim assess", "time project"]],
  ["The front desk", "for whoever is driving, a person or an agent", ["triage", "capabilities", "doctor", "robot-docs", "refusal explain", "units convert", "units explain", "units bridges"]],
];
/** The same places in words, for a page without drawings. */
export const BOARD: [name: string, what: string, verbs: string[]][] = [...STATIONS.map((s): [string, string, string[]] => [s[0], s[2], s[4]]), ...RAILS.map(([name, what, list]): [string, string, string[]] => [name, what, list])];
const chip = (name: string) => {
  const v = verb(name);
  return needsDisk(v) ? `<span class="cmd own" title="${escape(v.about)}">${name}</span>` : `<a class="cmd" href="${tryIt(name)}" title="${escape(v.about)}">${name}</a>`;
};
export function chain() {
  const shown = [...STATIONS.flatMap((s) => s[4]), ...RAILS.flatMap((r) => r[2])];
  const left = verbs.filter((v) => !shown.includes(v.name)).map((v) => v.name);
  if (left.length || new Set(shown).size !== shown.length) throw Error(`The map misses ${left.join(", ") || "nothing, but repeats a command"}`);
  const chips = (list: string[]) => list.filter((name) => verbs.some((v) => v.name === name)).map(chip).join("");
  return `<ol class="chain">${STATIONS.map(
    ([name, chapter, what, art, list]) =>
      `<li data-chapter="${chapter}"><a class="stop" href="#${chapter}"><svg viewBox="0 0 64 58" aria-hidden="true">${art}</svg><b>${name}</b><small>${what}</small></a><div class="cmds">${chips(list)}</div></li>`,
  ).join("")}</ol><div class="rails">${RAILS.map(([name, what, list, chapter]) => `<section${chapter ? ` data-chapter="${chapter}"` : ""}><p><b>${name}</b><small>${what}</small></p><div class="cmds">${chips(list)}</div></section>`).join("")}</div>`;
}

/* ---------- Six rules on one truck ---------- */
/** Where each part of the truck is in `media/art/truck.webp`, percent from the left and from the top. */
const PARTS = { hopper: [27.2, 31.4], axles: [41.1, 80.1], hood: [77.8, 64.1], cab: [68.1, 52.6], hose: [27.2, 60.5], drum: [44.4, 48.7] } as const;
const RULES: { name: string; ask: string; codes: string; at: keyof typeof PARTS; to: string }[] = [
  { name: "The ticket", ask: "Will it discharge inside the minutes and drum turns the order allows?", codes: "101 · 102", at: "hopper", to: "#simulate" },
  { name: "The axles", ask: "Is it legal on the bridge formula and every posted limit on the way?", codes: "103", at: "axles", to: "#weight" },
  { name: "The permit", ask: "Does it cover this truck, on these roads, until it arrives?", codes: "104", at: "hood", to: "#simulate" },
  { name: "The driver", ask: "Can they finish the next leg inside the federal hours limits?", codes: "105", at: "cab", to: "#hours" },
  { name: "The water", ask: "Was every gallon added on site within what the order permits?", codes: "107", at: "hose", to: "#water" },
  { name: "The drum", ask: "Is anything left from the last job, and who may use it?", codes: "119", at: "drum", to: tryIt("load returns") },
];
export const rules = () => `<div class="six"><div class="six-art"><img src="/media/art/truck.webp" width="1800" height="780" alt="A concrete mixer truck seen from the side, with six numbered points on it" loading="lazy" decoding="async">${RULES.map(
  (r, i) => `<i style="left:${PARTS[r.at][0]}%;top:${PARTS[r.at][1]}%" aria-hidden="true">${i + 1}</i>`,
).join("")}</div><ol>${RULES.map((r, i) => `<li><a href="${r.to}"><i aria-hidden="true">${i + 1}</i><b>${r.name}</b><span>${r.ask}</span><code class="ref">${r.codes}</code></a></li>`).join("")}</ol></div>`;

/* ---------- The forecasts ---------- */
const NAMES: Record<string, string> = {
  "RL-CON-01": "Cement shipped, by origin",
  "RL-CON-02": "Cement shipped, by destination",
  "RL-CON-03": "Cement and concrete prices",
  "RL-CON-04": "Construction spending",
  "RL-CON-07": "Ready-mix sales, Canada",
  "RL-CON-08": "Hours worked at the mills",
  "RL-CON-01-WX": "By origin again, from weather and workdays",
  "RL-CON-02-WX": "By destination again, from weather and workdays",
};
const month = (period: string) =>
  period.includes("Q") ? period.replace(/^(\d+)-(Q\d)$/, "$2 $1") : new Date(`${period}-01T00:00Z`).toLocaleDateString("en-US", { month: "long", year: "numeric", timeZone: "UTC" });
export function forecasts(names = NAMES) {
  const live = lanes.filter((l) => l.registrations);
  return `<div class="tape">${live
    .map(
      (l) =>
        `<section><header><b>${escape(names[l.id] ?? l.subject)}</b><span>${l.registrations}</span></header><div class="dots" aria-hidden="true">${'<i class="m"></i>'.repeat(l.method)}${"<i></i>".repeat(l.baseline)}</div><p>Next to be scored: ${escape(month(l.period))}</p></section>`,
    )
    .join("")}</div><ul class="key" aria-hidden="true"><li><i class="m"></i>Our method</li><li><i class="base"></i>The simple baseline it has to beat</li></ul>`;
}

/* ---------- Every refusal ---------- */
export const GROUPS = [
  ["1", "The load and the spec"],
  ["2", "Evidence and records"],
  ["3", "Who may act"],
  ["4", "Claims and solvers"],
  ["5", "Materials and the code itself"],
  ["6", "Tests and scoring"],
  ["7", "Rivals and the books"],
  ["8", "Plants and public data"],
] as const;
export const atlas = () =>
  `<div class="atlas" data-atlas aria-hidden="true">${GROUPS.map(([h, name]) => {
    const list = refusals.filter((r) => r.code.startsWith(`FCONC-REF-${h}`));
    return `<section class="h${h}"><p><b>${h}00s</b>${name}<span>${list.length}</span></p><div>${list.map((r) => `<i data-ref="${r.code.slice(-3)}"></i>`).join("")}</div></section>`;
  }).join("")}<output class="picked" data-picked><span>Tap a square to read its rule.</span></output></div>`;

/* ---------- An agent's session ---------- */
const json = (v: unknown) => escape(JSON.stringify(v, null, 2)).replace(/&quot;([\w-]+)&quot;:/g, "<b>$1</b>:").replace(/&quot;/g, '"');
export const session = (turns: Turn[]) =>
  `<div class="session" data-session><ol role="tablist" aria-label="Steps">${turns
    .map((t, i) => `<li role="presentation"><button type="button" role="tab" id="turn-${i}" aria-controls="turn-${i}-out" aria-selected="${i === 2}"${i === 2 ? "" : ' tabindex="-1"'}><i>${i + 1}</i>${escape(t.aim)}</button></li>`)
    .join("")}</ol>${turns
    .map(
      (t, i) =>
        `<div class="turn" role="tabpanel" id="turn-${i}-out" aria-labelledby="turn-${i}"${i === 2 ? "" : " hidden"}><p class="cmdline"><code>${t.line}</code><span class="exit" data-exit="${t.exit}">exit ${t.exit}</span></p><pre tabindex="0" aria-label="What came back"><code>${json(t.got)}</code></pre></div>`,
    )
    .join("")}</div>`;

/* ---------- Who asks what ---------- */
export function questions(broken: Played) {
  const say = (name: string) => stills.get(name)!.say;
  /** The first two sentences: the answer and what it rests on. */
  const brief = (name: string) => say(name).split(/(?<=[.?!](?:<\/b>)?) /).slice(0, 2).join(" ");
  type Card = [who: string, chapter: string, ask: string, answer: string, verb: string, to: string];
  const cards: Card[] = [
    ["Dispatcher", "dispatch", "The plant goes down at 07:14 for an hour. What do I lose?", `${summary(broken)} That costs $${Math.round(broken.cost).toLocaleString("en-US")} under the example contract.`, "dispatch economics", "#simulate"],
    ...(stills.has("trucks") ? [["Fleet owner", "dispatch", "How many trucks should we own?", brief("trucks"), "gym fleet", "#trucks"] as Card] : []),
    ...(stills.has("leftover") ? [["Owner", "dispatch", "Does a small load pay for its truck?", brief("leftover"), "recon margin", "#leftover"] as Card] : []),
    ["Driver", "load", "The load came out stiff. Can it still take water?", brief("hose"), "load adjust", "#water"],
    ["Quality manager", "strength", "If our tests scattered less, how much cement could come out?", say("margin"), "mix compare", "#margin"],
    ...(stills.has("heat") ? [["Bridge engineer", "strength", "How hot will the middle of this footing get?", brief("heat"), "twin pour", "#heat"] as Card] : []),
    ["Kiln chemist", "kiln", "What is the cheapest raw mix that holds on every assay?", say("rawmix"), "rawmix solve", "#rawmix"],
    ...(stills.has("co2") ? [["Plant manager", "kiln", "How much CO₂ comes with a tonne of our cement?", brief("co2"), "kiln carbon", "#co2"] as Card] : []),
    ["Estimator", "market", "Should I hold the plant for a job we might not win?", say("reserve"), "market reserve", "#reserve"],
    ["Market analyst", "market", "How much clinker did one Missouri plant really make?", say("country"), "twin bounds", "#country"],
    ...(stills.has("binds") ? [["Contracts office", "proof", "Does Buy America cover ready-mix?", brief("binds"), "reg status", "#binds"] as Card] : []),
    ["Agent builder", "proof", "What will my agent be told when the answer is no?", `<b>One of ${refusals.length} numbered refusals,</b> with what broke and the next step.`, "refusal explain", "#refuse"],
  ];
  return `<ul class="asks">${cards.map(([who, chapter, ask, answer, name, to]) => `<li class="reveal" data-chapter="${chapter}"><a href="${to}"><p class="micro tint">${who}</p><h3>${ask}</h3><p class="answer">${answer}</p><code>fconc ${name}</code>${icon("right")}</a></li>`).join("")}</ul>`;
}

/* ---------- What it adds ---------- */
const BESIDE: [have: string, good: string, adds: string][] = [
  ["A dispatch board", "Shows where the trucks are now", "Plays out the rest of the day with the plant down, and prices each load you’d lose"],
  ["A spreadsheet", "A quick sum anyone can open", "Exact fractions, checked units, and a label on every result that rests on a guess"],
  ["An optimizer", "The best mix or blend it can find", "A proof with the answer, which a separate checker tests without rerunning the search"],
  ["An AI assistant", "Reads anything and explains it", "Commands it can call, and a numbered refusal when a load can’t go"],
  ["A consultant’s report", "One situation, understood well", "The same analysis on tomorrow’s numbers, in well under a second"],
];
export const beside = () =>
  `<table class="beside" role="table"><thead><tr role="row"><th scope="col" role="columnheader">You have</th><th scope="col" role="columnheader">It’s good for</th><th scope="col" role="columnheader">FrankenConcrete adds</th></tr></thead><tbody role="rowgroup">${BESIDE.map(
    ([have, good, adds]) => `<tr role="row"><th scope="row" role="rowheader">${have}</th><td role="cell">${good}</td><td role="cell">${adds}</td></tr>`,
  ).join("")}</tbody></table>`;

/* ---------- What sets it apart ---------- */
export function why() {
  const yard = stills.get("cubic")!.data;
  const cost = yard.minimum_cost_usd;
  const { tried, before, best } = stills.get("rescue")!.data;
  const worst = Math.max(...tried.map((t: any) => t.cost ?? 0));
  const [top, bottom] = exact(cost).split("/");
  const tile = (cls: string, chapter: string, head: string, text: string, art: string, to: string) =>
    `<li class="${cls} reveal" data-chapter="${chapter}"><a href="${to}"><div class="w-art" aria-hidden="true">${art}</div><h3>${head}</h3><p>${text}</p>${icon("right")}</a></li>`;
  return `<ul class="why">${[
    tile(
      "wide",
      "strength",
      "The cheapest mix comes with its proof",
      "Ask for the cheapest batch and you get two things back: the batch, and a certificate that nothing cheaper exists. A separate checker confirms both.",
      `<div class="meet"><p><span>This batch costs</span><b>${usd(num(cost), 2)}</b></p><i></i><p><span>No batch can cost less than</span><b>${usd(num(cost), 2)}</b></p></div><em>gap: exactly 0</em>`,
      "#yard",
    ),
    tile(
      "",
      "dispatch",
      "Fast enough to try everything",
      `It plays ${tried.length} whole mornings in seconds and keeps the one that turns a ${usd(before.cost)} loss into ${usd(tried[best].cost)}.`,
      `<div class="mini">${tried.map((t: any, i: number) => `<i${i === best ? ' class="best"' : ""} style="--f:${(t.cost === null ? 1 : Math.sqrt(Math.max(0, t.cost) / worst)).toFixed(2)}"></i>`).join("")}</div>`,
      "#rescue",
    ),
    tile(
      "",
      "load",
      "It says no, and names the rule",
      `${refusals.length} numbered refusals cover the ticket, the axles, the permit, the driver and the books. A script can act on every one.`,
      `<div class="noes">${["101", "103", "105"].map((c) => refusals.find((r) => r.code.endsWith(c))!).map((r) => `<p><code class="ref">${r.code.slice(-3)}</code>${escape(r.name)}</p>`).join("")}</div>`,
      "#refuse",
    ),
    tile(
      "",
      "market",
      "It reads between public records",
      "Two federal tables go in. Out comes how much each cement plant can have made, a range neither table prints.",
      `<div class="pinned"><p><span>EPA</span><i style="left:0;width:100%"></i></p><p><span>USGS</span><i style="left:22%;width:78%"></i></p><p><span>Both</span><i class="fit" style="left:58%;width:9%"></i></p></div>`,
      "#country",
    ),
    tile(
      "",
      "kiln",
      "Exact to the last digit",
      "Mixes, blends and odds are worked in whole-number fractions. Run it on another machine and every digit matches.",
      `<div class="frac"><b>${top}</b><b>${bottom ?? "1"}</b></div>`,
      "#rawmix",
    ),
    tile(
      "wide",
      "proof",
      "Your AI agent can drive it",
      "Every command takes JSON and returns JSON with the same 14 fields. The manual ships inside the program, and exit codes tell an agent what to do next.",
      `<pre><code><i>$</i> fconc load limits --input truck.json\n{ <b>"exit"</b>: 3, <b>"refusal"</b>: { <b>"code"</b>: "FCONC-REF-103" } }\n<i>$</i> fconc refusal explain 103</code></pre>`,
      "#agents",
    ),
  ].join("")}</ul>`;
}

/* ---------- The ideas inside ---------- */
const IDEAS: [year: string, who: string, name: string, does: string, to: string, chapter: string][] = [
  ["1789", "Lavoisier", "Mass balance", "What goes into the kiln comes out", "#calcine", "kiln"],
  ["1902", "Farkas", "Proof of a no", "Shows two records can’t both be right", "#country", "market"],
  ["1938", "The ICC", "Driver hours", "How long a shift may run", "#hours", "load"],
  ["1947", "Dantzig", "The simplex method", "The cheapest yard that passes", "#yard", "strength"],
  ["1950", "Brier", "Forecast scoring", "Rewards honest odds", tryIt("forecast score", 3), "market"],
  ["1951", "Saul", "Concrete maturity", "Strength from time and heat", tryIt("maturity applicability"), "strength"],
  ["1974", "Congress", "The bridge formula", "What the axles may carry", "#weight", "load"],
  ["1978", "Koenker, Bassett", "The quantile score", "Grades a whole range", "#tape", "market"],
  ["1979", "Merkle", "The hash tree", "A journal nobody can edit quietly", tryIt("ledger audit"), "proof"],
];
export function ideas() {
  const strand = (_: unknown, i: number) => {
    const x = ((i + 0.5) / IDEAS.length) * 1000;
    return `<path data-chapter="${IDEAS[i]![5]}" d="M${x.toFixed(1)} 0C${x.toFixed(1)} 130 500 90 500 240"/>`;
  };
  return `<div class="ideas reveal"><ol>${IDEAS.map(
    ([year, who, name, does, to, chapter]) => `<li data-chapter="${chapter}"><a href="${to}"><b>${year}</b><small>${who}</small><strong>${name}</strong><span>${does}</span></a></li>`,
  ).join("")}</ol><svg viewBox="0 0 1000 240" preserveAspectRatio="none" aria-hidden="true"><g>${IDEAS.map(strand).join("")}</g><g class="flow">${IDEAS.map(strand).join("")}</g></svg>
<div class="core">${mark}<p><b>One engine</b><span>${verbs.length} commands, ${fetched()} MB, in this tab</span></p></div></div>`;
}

/* ---------- Where it goes ---------- */
export const next = () =>
  `<ul class="next">${(
    [
      ["market", "country", "The whole industry, plant by plant", "Kilns, terminals, barges and batch plants across the United States, simulated together and held to the public record."],
      ["proof", "rescue", "A gym for AI agents", "Give an agent a kiln, a fleet or a company for a season, then score what it earned and what it broke."],
      ["dispatch", "bridges", "Plugged into the plant", "Batch panels, truck scales and dispatch boards feeding the engine as the morning happens."],
    ] as const
  )
    .map(([chapter, art, name, text]) => `<li class="reveal" data-chapter="${chapter}"><img src="/media/lab/${art}.webp" width="1600" height="900" alt="" loading="lazy" decoding="async"><div><h3>${name}</h3><p>${text}</p></div></li>`)
    .join("")}</ul>`;
