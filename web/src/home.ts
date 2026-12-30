/** Every word on the front page and on the chapters' own pages, in reading order. */
import { atlas, beside, chain, forecasts, ideas, next, questions, rules, session, tryIt, why } from "./boards";
import country from "../data/country.json";
import prices from "../data/prices.json";
import tapes from "../data/tape.json";
import { code, engine, fetched, knows, lanes, refusals, registrations, verbs, witnessed } from "./data";
import { lanes as lanesOf, summary, yardbar } from "./figures/day";
import { CLASSES, VIA } from "./figures/evidence";
import { placeName } from "./figures/tape";
import { planUrl, repo } from "./layout";
import { ANSWER, LINES } from "./own";
import { choose, cures, escape, figure, front, icon, later, moves, onward, panel, pickOne, select, slide, title, toggle, whole, type Chapter } from "./parts";
import bidsPanel from "./panels/bids";
import closingsPanel from "./panels/closings";
import docksPanel from "./panels/docks";
import breaksPanel from "./panels/breaks";
import columnPanel from "./panels/column";
import bridgePanel from "./panels/bridge";
import bridgesPanel from "./panels/bridges";
import countryPanel from "./panels/country";
import crossingPanel from "./panels/crossing";
import dryingPanel from "./panels/drying";
import fleetPanel from "./panels/fleet";
import haulPanel from "./panels/haul";
import heatPanel from "./panels/heat";
import cubicPanel from "./panels/cubic";
import kilnPanel from "./panels/kiln";
import mixerPanel from "./panels/mixer";
import plantPanel from "./panels/plant";
import pourPanel from "./panels/pour";
import fuelPanel from "./panels/fuel";
import pricePanel from "./panels/price";
import rerunPanel from "./panels/rerun";
import shockPanel from "./panels/shock";
import grindPanel from "./panels/grind";
import tariffPanel from "./panels/tariff";
import overhaulPanel from "./panels/overhaul";
import lastingPanel from "./panels/lasting";
import stockPanel from "./panels/stock";
import stopsPanel from "./panels/stops";
import aimPanel from "./panels/aim";
import earlyPanel from "./panels/early";
import billsPanel from "./panels/bills";
import dollarPanel from "./panels/dollar";
import bindsPanel from "./panels/binds";
import co2Panel from "./panels/co2";
import leftoverPanel from "./panels/leftover";
import ownersPanel from "./panels/owners";
import barePanel from "./panels/bare";
import coresPanel from "./panels/cores";
import hosePanel from "./panels/hose";
import saltPanel from "./panels/salt";
import settingPanel from "./panels/setting";
import slagfeedPanel from "./panels/slagfeed";
import siloPanel from "./panels/silo";
import replanPanel from "./panels/replan";
import joulesPanel from "./panels/joules";
import swapPanel from "./panels/swap";
import trucksPanel from "./panels/trucks";
import owndayPanel from "./panels/ownday";
import waitPanel from "./panels/wait";
import { refusalRow } from "./refusal";
import { closer, results, type Landed } from "./results";
import { clock, type Played } from "./scenarios/day";
import type { Worked } from "./tables";
import { needsDisk } from "./terminal";

const n = (v: number) => v.toLocaleString("en-US");
const lines = `${n(Math.round(code.lines / 1000))},000`;

/** `title` and `blurb` are what search results and link previews say about a chapter's own page. */
export const chapters = [
  { id: "dispatch", label: "Dispatch", title: "Ready-mix dispatch that saves a bad morning", headline: "Fit the jobs in, then *break the day*.", blurb: "Post a bridge or stop the plant, and watch the engine play 96 mornings to save one. Then find out how many trucks are worth owning." },
  { id: "load", label: "The load", title: "Mixer truck weights, bridges and water", headline: "Check the truck and driver *before they move*.", blurb: "Send a loaded truck at 204 real Pittsburgh bridges and see which are rated below it. At the site, ask how much water the load can still take." },
  { id: "strength", label: "Strength", title: "Concrete mix design, heat and strength", headline: "Steadier concrete *needs less cement*.", blurb: "Find the cheapest cubic yard at real cement prices, with a proof that nothing beats it. See how hot a footing gets and how long cold concrete takes." },
  { id: "kiln", label: "The kiln", title: "Cement kiln raw mix, heat and CO₂", headline: "The cheapest rock that *still makes clinker*.", blurb: "Find the cheapest raw mix that works on every assay, follow the heat and the carbon through the line, and see whether the silos last when the kiln stops." },
  { id: "market", label: "The market", title: "US cement plants, prices, freight and docks", headline: "Read the cement market *plant by plant*.", blurb: "Owners, prices, docks and freight of US cement, from federal records. Take a plant away and see the whole country re-route." },
  { id: "proof", label: "Proof", title: "Answers you can check yourself", headline: "Check the answer *without trusting the solver*.", blurb: "Tamper with an answer and watch the checker catch it. Look up any refusal, then hand the whole thing to an agent." },
] as const;
const [dispatch, load, strength, kiln, market, proof] = chapters;
/** Whether the engine can work out the least haul of the country's cement yet. */
const hauls = knows.has("twin haul");
/** Whether it can follow a change in one state back to the kilns yet. */
const shocks = knows.has("twin shock");
const reruns = knows.has("twin run");
const priced = knows.has("twin price");
const spends = knows.has("twin cost");
const stocks = knows.has("twin stock");
const burns = knows.has("twin energy");
/** Whether it knows which coal plants are due to stop yet. */
const ashes = knows.has("twin closings");
/** Whether it holds the hours of two kilns yet. */
const stands = knows.has("twin stops");
/** Whether it knows how hot thick concrete gets yet. */
const warms = knows.has("twin pour");
/** Whether it holds California's winning bids yet. */
const sold = knows.has("twin bids");
/** Whether it reads the hours of the weather stations yet. */
const dries = knows.has("twin weather");
/** Whether it can play a day of dispatch yet. */
const plays = knows.has("gym play");
/** Whether it can play a day of the reader’s own yet. */
const tries = knows.has("gym day");
/** Whether it can size a fleet of trucks yet. */
const sizes = knows.has("gym fleet");
/** Whether it can work out the heat of a whole kiln line yet. */
const traces = knows.has("kiln line");
/** Whether it can plan the hours of a mill yet. */
const grinds = knows.has("mill hours");
/** Whether it can work out a mill’s year on a tariff yet. */
const billed = knows.has("mill bill");
/** Whether it can play a cement plant’s year yet. */
const rests = knows.has("kiln year");
/** Whether it can play a cement plant’s stock from today on yet. */
const lasts = knows.has("kiln stock");
const counts = knows.has("kiln carbon");
const binds = knows.has("reg status");
/** Whether it can tell who had which plant yet. */
const owned = knows.has("twin owners");
/** Whether it knows the docks yet. */
const lands = knows.has("twin docks");
/** Whether it can tell how deep the sea's salt gets yet. */
const salts = knows.has("mix salt");
/** Whether it can set a target strength by real tests yet. */
const targets = knows.has("quality target");
/** Whether it can read an early break yet. */
const earlies = knows.has("quality early");
/** Whether it can tell when cold and hot concrete sets yet. */
const sets = knows.has("mix setting");
/** Whether it can hold bills against tickets and contracts yet. */
const bills = knows.has("recon run");
const leaves = knows.has("recon margin");
/** Whether it can tell how long cold concrete needs yet. */
const waits = knows.has("mix wait");
/** Whether it can tell what a changed mix does to the strength yet. */
const swaps = knows.has("mix change");
export const nav = chapters.map((c) => `<a href="/${c.id}/" data-spy="${c.id}" data-chapter="${c.id}"><i class="joint"></i>${c.label}</a>`).join("") + '<a href="/terminal/"><i class="joint"></i>Terminal</a>';

const embed = (id: string, data: unknown) => `<script type="application/json" id="${id}">${JSON.stringify(data).replaceAll("<", "\\u003c")}</script>`;

/** The scene, the headline, and a morning the visitor can break. */
export function hero(calm: Played) {
  const { data: _data, input: _input, ...day } = calm;
  return `<section class="hero" id="top"><div class="stage" data-stage><picture><source media="(max-width: 960px) and (min-height: 501px), (max-width: 639px)" srcset="/media/morning-narrow.webp"><source media="(min-aspect-ratio: 11/5)" srcset="/media/morning-ultra.webp" width="4860" height="1555"><img src="/media/morning-wide.webp" width="2722" height="1555" alt="" fetchpriority="high"></picture><canvas aria-hidden="true"></canvas><div class="pins" data-pins aria-hidden="true"></div></div>
<i class="under-bar" data-cover="above"></i><div class="hero-copy"><p class="pill">Open source<i></i>Rust<i></i>Runs in this tab</p><h1 data-cover>${title("Run the pour before the *truck leaves*.")}</h1>
<p class="lede" data-cover>FrankenConcrete takes your orders, trucks, permits and driver logs, and plays the morning forward. It prices what goes wrong and names the rule behind every load it holds.</p>
<div class="cta"><a class="btn paint" href="#dispatch">See a day go wrong${icon("down")}</a><a class="btn" href="/terminal/">Open the terminal</a></div></div>
<div class="console-wrap"><div class="wrap"><div class="console" id="morning" data-cover="below">
<div class="breaks" role="group" aria-label="Break the morning"><p class="micro">Break the morning</p><div class="set">${toggle("outage", "Plant down an hour", false)}${toggle("posted", "Bridge gets posted", false)}${toggle("permit", "Permit lapses 07:30", false)}${toggle("driver", "Driver short on hours", false)}</div></div>
<div class="clock"><p class="micro">Six loads, four trucks, one plant</p><button type="button" class="play" data-play aria-label="Pause">${icon("pause")}</button><output data-clock>07:00</output><div class="lanes" data-lanes><div data-bars style="display:contents">${lanesOf(calm.trips, 0, 130)}</div><i class="head-line"></i><input type="range" data-scrub min="0" max="130" step="0.25" value="0" aria-label="Time of day" aria-valuetext="07:00"></div><div class="hours" aria-hidden="true">${[0, 30, 60, 90, 130].map((m) => `<span style="left:${((m / 130) * 100).toFixed(1)}%">${clock(m)}</span>`).join("")}</div></div>
<div class="outcome" data-outcome><p class="micro">Placed<span data-ran>Live engine</span></p><p class="tally"><b data-placed>${calm.delivered}</b><span>of 45 yards</span><span class="lost" data-lost></span></p><div class="yardbar" data-yardbar aria-hidden="true">${yardbar(calm.trips)}</div><p class="say" data-say aria-live="polite">${summary(calm)}</p></div>
</div><ul class="holds" data-held><li class="ok">Nothing held. Break something above and see what the engine refuses.</li></ul></div></div>
${embed("morning-data", day)}</section>`;
}

const facts = () =>
  `<section class="facts" aria-label="In numbers"><div class="wrap"><ul>${(
    [
      ["dispatch", String(verbs.length), "commands, all JSON in and JSON out"],
      ["load", String(refusals.length), "numbered refusals, so every no has a name"],
      ["strength", n(code.tests), `tests over ${lines} lines of Rust`],
      ["kiln", "0", "rounding steps in the mix and raw mix solvers"],
      ["market", String(registrations), "public forecasts, filed before the answers"],
      ["proof", `${fetched()}<small> MB</small>`, "to download the engine into this page"],
    ] as const
  )
    .map(([c, v, text]) => `<li data-chapter="${c}"><b>${v}</b><span>${text}</span></li>`)
    .join("")}</ul></div></section>`;

const refusalList = () => {
  const first = ["101", "103", "104", "105", "107", "131"].map((c) => refusals.find((r) => r.code === `FCONC-REF-${c}`)!);
  return `<div class="lookup">${atlas()}<div class="refusals" id="refusals"><label class="search"><span class="sr">Search all ${refusals.length} refusals</span>${icon("search")}${later(`<input type="search" data-refusal-search placeholder="Try water, permit or 105" autocomplete="off" spellcheck="false">`)}</label><p class="count" data-refusal-count aria-live="polite">Six of the ones a dispatcher would meet first</p><ul data-refusal-list tabindex="0" aria-label="Refusals">${first.map((r) => refusalRow([r.code, r.name, r.meaning, r.fix, r.planned ? 1 : 0])).join("")}</ul></div></div>`;
};

/** What the map of commands says about the ones that a browser can't run. */
const disks = verbs.filter(needsDisk).length;
const COUNTED = ["", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine"];
const own = disks ? ` The ${COUNTED[disks] ?? disks} with a dashed edge ${disks === 1 ? "works" : "work"} on files on your own disk.` : "";

/** The front page, and each chapter's own page by its name. */
export function pages(calm: Played, broken: Played, worked: Worked, answers: Landed): { front: string; own: Record<string, string> } {
  // A second registration forecasts the months of another series again, by another method.
  const series = lanes.filter((l) => l.registrations && l.role !== "second_registration").length;
  const list: Chapter[] = [
    {
      id: dispatch.id,
      number: "1",
      label: dispatch.label,
      title: dispatch.headline,
      lede: "Book whole pours against plants, pumps and trucks. Then add the outage, the slow batch and the lapsed permit, and see what the day costs. The same engine finds how many trucks earn the most, and the money nobody billed.",
      jumps: [["rescue", "Save the morning"], plays && ["fleet", "A day in San Antonio"], tries && ["ownday", "Your own day"], sizes && ["trucks", "How many trucks"], ["simulate", "The day, minute by minute"], ["replan", "When a plant stops"], moves && ["plant", "Load a truck"], ["schedule", "One trade that saves a pour"], moves && ["pour", "Run the pour"]],
      sections: [
        {
          id: "rescue",
          front: true,
          lead: true,
          verb: "dispatch economics",
          title: "It played 96 mornings *to save this one*.",
          text: "The county posts a bridge overnight, and the plan that was fine yesterday now loses two trucks’ worth of work. An agent can try every road, truck and start time against the real engine before the first batch drops. Press a button and watch it happen in this tab.",
          to: tryIt("dispatch economics"),
          body: figure({
            name: "rescue",
            across: true,
            todo: "Choose what goes wrong, and the search runs again",
            controls: choose("what", "What goes wrong", [["bridge", "Bridge posted"], ["plant", "+ plant down 20\u00a0min"], ["driver", "+ driver near 14\u00a0hours"]], "bridge"),
            note: "Priced under an example contract: $3 a minute late, $900 for a load that never comes, and $40 plus $60 a yard for concrete brought back. Load in your own terms and it prices those.",
          }),
        },
        plays &&
          {
            id: "fleet",
            front: true,
            verb: "gym play",
            title: "Two dispatchers, *one day in San Antonio*.",
            text: "Seven plants, 81 trucks and every street in the county. One dispatcher always sends the nearest truck. The other plays the next hours through before each choice. The engine runs both days in your browser, with the same orders and the same traffic. Ride along with any truck.",
            to: tryIt("gym play"),
            body: fleetPanel(),
          },
        tries &&
          {
            id: "ownday",
            verb: "gym day",
            title: "Play *tomorrow’s orders* a hundred times tonight.",
            text: "Give the engine your plants, your trucks and your orders. It plays the day again and again, each time with other minutes for loading, driving and pouring, and tells how long each crew is likely to wait. Take two trucks away, move the big pour or shut a plant at ten, and see who pays for it.",
            to: tryIt("gym day"),
            body: owndayPanel(),
          },
        sizes &&
          {
            id: "trucks",
            verb: "gym fleet",
            title: "How many trucks *should you own*?",
            text: "Buy for August, and part of the yard sleeps all winter. Buy for the average, and summer pours wait. The engine plays the same days with small fleets and large ones, weighs them with the seasons of your area, and finds the fleet that earns the most in a year.",
            to: tryIt("gym fleet"),
            body: trucksPanel(),
          },
        {
          id: "simulate",
          verb: "dispatch economics",
          title: "One held truck can *lose two pours*.",
          text: "Post the bridge and Truck 2 never leaves with the footing. It is still full an hour later, when the deck needs it for a third load.",
          to: tryIt("dispatch economics"),
          body: figure({
            name: "day",
            across: true,
            todo: "Drag the outage, add a problem, or pick a square on the map",
            controls: `${slide("day", "outage", "Plant down", 0, 60, 5)}${slide("day", "slow", "Slow batching", 0, 12, 1)}<div class="toggles">${toggle("posted", "Posted bridge", false)}${toggle("permit", "Permit lapses 07:30", false)}${toggle("driver", "Driver near 14 hours", false)}</div>`,
            note: "The driver check runs before batching, so a driver short on hours costs a trip and no concrete. Look for the bright row on the map: with 8 more minutes a batch, the plant stops between two batches and no truck is caught full.",
          }),
        },
        {
          id: "replan",
          verb: "dispatch replan",
          title: "When a plant stops, *know whom to call*.",
          text: "At eight the north plant goes down for an hour. Six loads are out or poured already, and those stay as they are. The engine plans the other five again from both plants, and gives you the short list of loads that change: which truck, from which plant, at what time.",
          to: tryIt("dispatch replan"),
          body: replanPanel(),
        },
        moves &&
          {
            id: "plant",
            verb: "mix solve",
            title: "Every load starts *on the scales*.",
            text: "The plant weighs stone, sand, cement, fly ash and water for each truck, then feeds them into a turning drum. Pick 3 to 11 yards and follow the batch from the bins to the truck. Wet the sand, and the plant weighs out more of it and adds less water, so the concrete stays the same.",
            to: tryIt("mix solve"),
            body: plantPanel(),
          },
        {
          id: "schedule",
          verb: "dispatch plan",
          title: "The first job booked can *block a better morning*.",
          text: "Two jobs want the same truck and pump. Booked in order, the 16-yard deck takes the early slot and the 7-yard footing is turned away. The repair pass finds the one move that fits both.",
          to: tryIt("dispatch plan"),
          body: figure({
            name: "repair",
            todo: "Switch between the two schedules",
            controls: choose("stage", "Schedule", [["booked", "Booked in order"], ["repaired", "After one swap"]], "booked"),
            note: "The engine also tried every combination on this board. The quick repair found the best one there is.",
          }),
        },
        moves &&
          {
            id: "pour",
            front: true,
            verb: "the pour",
            title: "This is what *the schedule is for*.",
            text: "A pump feeds the deck through a folding boom while a tower crane carries buckets to the core. Set the pump’s pace, press the deck to move the hose, or fly the crane’s hook. FrankenSim works out how the boom droops and how the load swings while you do it.",
            body: pourPanel(),
          },
        bills &&
          {
            id: "bills",
            verb: "recon run",
            title: "Find the *$914 nobody billed*.",
            text: "Every load has a ticket, every ticket falls under a contract, and the bills are typed up at the end of a long day. The engine lays all three side by side and lists what was left off, charged too much or credited without a reason. Press an entry to put it right.",
            to: tryIt("recon run"),
            body: billsPanel(),
          },
        leaves &&
          {
            id: "leftover",
            verb: "recon margin",
            title: "Find out *what each load left you*.",
            text: "A small load brings in the most for each yard, and it holds a truck for two hours. The engine takes every load’s ticket, its bill and what its truck and concrete cost, and says what was left of it by the yard and by the hour. Move the charge for small loads and the time at the site, and see when the small one is worth its trip.",
            to: tryIt("recon margin"),
            body: leftoverPanel(),
          },
        dries &&
          {
            id: "drying",
            verb: "twin weather",
            title: "Find the hours when *a slab dries too fast*.",
            text: "Wind and dry air pull water out of a fresh slab, and above a fifth of a pound a square foot in an hour it cracks more easily. The engine works out every hour of a month from a weather station’s record. Press a day to see when to place, and turn the concrete down to see what cooling it buys.",
            to: tryIt("twin weather"),
            body: dryingPanel(),
          },
      ],
    },
    {
      id: load.id,
      number: "2",
      label: load.label,
      title: load.headline,
      lede: "Audit the measured weight against every limit on that road, and the driver’s record against the federal rules. If the scale leaves any doubt, the load is held. At the site, the engine works out how much water it can still take.",
      jumps: [["bridges", "204 real bridges"], moves && ["crossing", "Cross one"], ["rules", "Six rules, one truck"], ["weight", "Weight and axles"], moves && ["mixer", "Inside the mixer"], ["water", "Water at the site"], ["yield", "A short pour"], ["hours", "Driver hours"]],
      sections: [
        {
          id: "bridges",
          front: true,
          lead: true,
          verb: "load limits",
          title: "One truck. 204 bridges. *One call*.",
          text: "This is the middle of Pittsburgh, built from public records: the real ground, the real rivers and the federal ratings of 204 bridges. Load the truck and the engine checks it against all of them at once.",
          to: tryIt("load limits"),
          body: bridgesPanel(),
        },
        moves &&
          {
            id: "crossing",
            verb: "one bridge, up close",
            title: "See what a loaded mixer *does to a bridge*.",
            text: "The Smithfield Street Bridge has crossed the Monongahela since 1883, on two spans of 360 feet. Send a mixer over it with up to 11 yards aboard, and FrankenSim computes how the trusses bend and the truck rides its springs. Draw the bending up to 200 times larger to see its shape.",
            body: crossingPanel(),
          },
        {
          id: "rules",
          verb: "six checks",
          title: "A loaded truck answers to *six rules at once*.",
          text: "The answers sit in a batch panel, a truck scale, a permit PDF and a driver’s log. The engine reads them together, at the minute the truck is ready to leave.",
          body: panel({ todo: "Where each rule bites", chip: "Six questions, one truck", body: rules() }),
        },
        {
          id: "weight",
          verb: "load limits",
          title: "Spread the axles and the same truck *is legal again*.",
          text: "The federal bridge formula allows more weight when the axles stand further apart. This mixer swings a fifth axle down 35 feet behind its front wheels, and what it may carry goes from 4 cubic yards to 9. The engine reads the wheel scales and judges every axle and every group of axles at once.",
          to: tryIt("load limits"),
          body: bridgePanel(),
        },
        moves &&
          {
            id: "mixer",
            front: true,
            verb: "the truck",
            title: "Look inside the drum *while it turns*.",
            text: "Two spiral fins lift the concrete up one side and let it slide back over itself. Change the slump and it climbs higher or runs lower, because FrankenSim is computing the flow as you watch. Then take the truck over a bump and read each axle next to its federal limit.",
            body: mixerPanel(),
          },
        {
          id: "water",
          verb: "load adjust",
          title: "Know how much water *the load can still take*.",
          text: "When concrete arrives stiff, somebody reaches for the hose, and every order caps what may go in. The engine keeps two books for a load: what the ticket says and what is in the drum. If the sand came in one point wetter than anybody wrote down, the drum is nearly 16 gallons ahead before the hose opens.",
          to: tryIt("load adjust"),
          body: hosePanel(),
        },
        {
          id: "yield",
          verb: "yield audit",
          title: "Find out why the pour *came up short*.",
          text: "The slab was figured at 32 yards, the tickets add up to 32, and the last strip is still bare. Weigh the fresh concrete, and the engine turns the pounds in the trucks into the yards that came. The rest is in the ground: where it sits an eighth of an inch too low, this slab takes one more yard.",
          to: tryIt("yield audit"),
          body: barePanel(),
        },
        {
          id: "hours",
          verb: "driver clocks",
          title: "Find out at breakfast that *the last run won’t fit*.",
          text: "Eleven hours at the wheel, a 14-hour window, a break after eight, and 60 or 70 hours a week. The planned shift goes in first, and the answer names the limit and the minute it breaks.",
          to: tryIt("driver clocks"),
          body: figure({
            name: "hours",
            todo: "Give the driver a break, or a longer second run",
            controls: `${slide("hours", "prior", "Yard work first", 1, 6, 0.5)}${slide("hours", "first", "First run", 1, 10, 0.5)}${slide("hours", "second", "Second run", 1, 6, 0.5)}<div class="toggles">${toggle("rest", "30-minute break between them", false)}</div>`,
            note: "Ready-mix drivers have extra rules for waiting time and short-haul days. The command covers those too when the record supports them.",
          }),
        },
      ],
    },
    {
      id: strength.id,
      number: "3",
      label: strength.label,
      title: strength.headline,
      lede: "A mix has to average well above its specified strength, because some tests always come in low. The more they scatter, the higher the target, and cement is what gets you there.",
      jumps: [["yard", "One yard, taken apart"], swaps && ["swap", "Ash for cement"], warms && ["heat", "Inside a footing"], ["column", "Inside a column"], salts && ["salt", "Salt from the sea"], ["breaks", "Break a cylinder"], ["cores", "After a low break"], waits && ["wait", "Cold concrete"], ["margin", "What scatter costs"], targets && ["aim", "How high to aim"], earlies && ["early", "Day 28 from day 7"], ["drift", "Drift"], ["season", "Late lab reports"]],
      sections: [
        {
          id: "yard",
          front: true,
          lead: true,
          verb: "mix solve",
          title: "The cheapest yard that passes, *with proof*.",
          text: "Pick a district and the engine takes its real cement price, your quotes for slag and fly ash, and the water already sitting in your sand. It returns the least a yard can cost and a proof that nothing cheaper meets the specification.",
          to: tryIt("mix solve"),
          body: cubicPanel(),
        },
        swaps &&
          {
            id: "swap",
            verb: "mix change",
            title: "Swap in fly ash *and keep the strength*.",
            text: "At 28 days a pound of Class F fly ash does the work of about a third of a pound of cement, so a straight swap leaves you short. Start from a mix you have tested and set the ash and the water. The engine finds the pounds that bring the strength back, and there is still less cement in every yard.",
            to: tryIt("mix change"),
            body: swapPanel(),
          },
        warms &&
          {
            id: "heat",
            verb: "twin pour",
            title: "Thick concrete *cooks itself* for days.",
            text: "The middle of a thick footing can’t get rid of the heat that hardening cement gives off, and most specifications stop it at 160 °F. These footings stand under two bridges over the Missouri, with thermometers cast inside. Change the mix and watch the engine’s curve run beside what was read.",
            to: tryIt("twin pour"),
            body: heatPanel(),
          },
        {
          id: "column",
          verb: "a bridge column",
          title: "Look inside a column *while it hardens*.",
          text: "In December 2010 a crew in Austin cast a bridge column almost 12 feet wide with 21 thermometers inside, and the University of Texas published what they read. FrankenSim works out the heat through that column hour by hour, from its mix, its forms and that week’s weather. Cut it open and run the five days." + (cures ? " Then pour it on a hotter or a colder day." : ""),
          body: columnPanel(),
        },
        salts &&
          {
            id: "salt",
            verb: "mix salt",
            title: "Keep the sea *off the steel*.",
            text: "Salt works its way into a pier year after year, and once enough of it is at the steel, the steel can rust. Put your mix beside one with slag, ash or silica fume, and the engine tells how deep the salt is in both. Its rule comes from concretes that stood in the sea for up to 20 years.",
            to: tryIt("mix salt"),
            body: saltPanel(),
          },
        {
          id: "breaks",
          verb: "quality evaluate",
          title: "Break three cylinders and *see whether they pass*.",
          text: "Set the strength you promise and how far your tests scatter, then break the next three. The engine holds every result to both of ACI 318’s acceptance rules and works out the average your plant has to aim for.",
          to: tryIt("quality evaluate"),
          body: breaksPanel(),
        },
        {
          id: "cores",
          verb: "quality investigate",
          title: "Follow a low break *until its case is closed*.",
          text: "One test broke 620 psi under the 4,000 on the order. The lab looks for mistakes in the test, an engineer works out whether that spot needs the strength, and if it does, three cores are drilled. The engine knows which steps the findings call for, and keeps the case open until they are done.",
          to: tryIt("quality investigate"),
          body: coresPanel(),
        },
        sets &&
          {
            id: "setting",
            verb: "mix setting",
            title: "Know *when the slab will be ready to finish*.",
            text: "A mix that sets in five hours in the laboratory takes eight at 50 °F, and the crew that placed it after lunch is still there at midnight. Give the engine the laboratory’s two times and how warm the concrete is, and read the evening off the clock.",
            to: tryIt("mix setting"),
            body: settingPanel(),
          },
        waits &&
          {
            id: "wait",
            verb: "mix wait",
            title: "Cold concrete *takes its time*.",
            text: "At 50 °F concrete needs more than twice the days it needs in a laboratory at 73 °F. Pick a mix, set how cold it is and drag the strength you need for stripping, stressing or traffic. The engine gives you the likely day and a later one with room to spare, beside cylinders that were really kept that cold.",
            to: tryIt("mix wait"),
            body: waitPanel(),
          },
        {
          id: "margin",
          verb: "mix compare",
          title: "Put a price on *the scatter in your tests*.",
          text: "In a [2026 industry benchmark](https://www.nrmca.org/wp-content/uploads/2026-NRMCA-Quality-benchmark-report.pdf), 51 companies averaged about 1,525 psi of margin where the ACI formula asked for about 693. Narrow the spread and the target falls, and the cement with it.",
          to: tryIt("mix compare"),
          body: figure({
            name: "margin",
            todo: "Set your scatter today, then what you think you could hold",
            controls: `${slide("margin", "now", "Scatter today", 300, 900, 4)}${slide("margin", "then", "Steadier scatter", 300, 900, 4)}${slide("margin", "volume", "Concrete a year", 20, 1000, 20)}`,
            note: "Scatter is the standard deviation of 30 tests. The dots show where 30 results would fall on each curve. Put your own strength per pound and cement price in `compare.json` to see your plant’s number.",
          }),
        },
        targets &&
          {
            id: "aim",
            verb: "quality target",
            title: "Set your target by *36,015 real tests*.",
            text: "The usual rule picks an average that should leave one result in a hundred low. On Tennessee’s road and bridge mixes it would have left nearly seven, because a good record is partly luck. The engine counts what really followed, and finds where stronger concrete and low tests cost least together.",
            to: tryIt("quality target"),
            body: aimPanel(),
          },
        earlies &&
          {
            id: "early",
            verb: "quality early",
            title: "Read day 28 *off the day-7 break*.",
            text: "Everybody breaks a cylinder early and divides by 0.7. But weak and strong concretes gained nearly the same number of psi after day 7, and the usual rule told the strongest quarter over 1,100 psi too much. The engine adds what samples of that month really gained and says how many of them end low.",
            to: tryIt("quality early"),
            body: earlyPanel(),
          },
        {
          id: "drift",
          verb: "mix match-risk",
          title: "The same scatter can hide *a very different risk*.",
          text: "Same average, same spread, same number of tests. ACI 318 judges a running average of three, so the drifting plant fails far more often at the same target.",
          to: tryIt("mix match-risk"),
          body: figure({
            name: "dependence",
            across: true,
            todo: "Choose how often a run of three tests has to pass",
            controls: choose("target", "Pass rate", [["0.85", "85%"], ["0.95", "95%"], ["0.99", "99%"], ["0.999", "99.9%"]], "0.99"),
            note: "Swap in the pattern from your own plant and the odds come back as exact fractions.",
          }),
        },
        {
          id: "season",
          verb: "quality season",
          title: "One late lab report can turn *two problems into one*.",
          text: "Test 4 goes missing at the lab, and the results either side of it open two cases. On day 17 the report arrives and joins them. The engine merges the cases and keeps the history of both.",
          to: tryIt("quality season"),
          body: figure({
            name: "season",
            todo: "Step through the days",
            controls: slide("season", "day", "Today is", 7, 18, 1),
            note: "The season doesn’t close when casting stops. It stays open until every registered test has reported or is on record as overdue.",
          }),
        },
      ],
    },
    {
      id: kiln.id,
      number: "4",
      label: kiln.label,
      title: kiln.headline,
      lede: "Blend quarry lots to the lowest cost that keeps the chemistry in its window on every assay. Follow the heat and the carbon from the rock to the stack, then stop the kiln and see whether the silos last.",
      jumps: [moves && ["kiln-line", "Inside a kiln"], traces && ["joules", "Where the heat goes"], stands && ["stops", "Two kilns by the hour"], stocks && ["stock", "Stop a kiln"], rests && ["overhaul", "When to stop it"], lasts && ["lasting", "Will the stock last?"], ["rawmix", "The cheapest blend"], ["calcine", "Where the carbon goes"], counts && ["co2", "A plant’s CO₂"], ["slag", "Lime without carbon"], burns && ["fuel", "Swap the fuel"]],
      sections: [
        moves &&
          {
            id: "kiln-line",
            front: true,
            lead: true,
            verb: "the kiln",
            title: "Open a kiln *and follow the heat*.",
            text: "Raw meal drops through the tower, burns in a turning steel tube and leaves as clinker. Walk along the bed and read how hot it gets at every foot. Look at the drive, where a 21-tooth pinion turns a 172-tooth ring gear, or at the nodules, where a grain solver works out every one as it tumbles.",
            body: kilnPanel(),
          },
        traces &&
          {
            id: "joules",
            verb: "kiln line",
            title: "Trace every megajoule *through a kiln line*.",
            text: "About 55% of this plant’s fuel turns meal into clinker. Change the tower, a leak or the cooler, and the engine works out the whole line again. The European Union’s reference document puts a sixth stage at about 60 MJ a tonne. The engine never saw that number and arrives at 56.",
            to: tryIt("kiln line"),
            body: joulesPanel(),
          },
        stands &&
          {
            id: "stops",
            verb: "twin stops",
            title: "Every hour of two kilns, *lit or out*.",
            text: "Two New York cement plants filed every hour of their kilns with EPA, 119,181 of them. Each ribbon is a year: orange while fuel burned, blue where the fire was out. Choose how long a stop has to be, and see how often one came and how long the gas took to come back.",
            to: tryIt("twin stops"),
            body: stopsPanel(),
          },
        stocks &&
          {
            id: "stock",
            verb: "twin stock",
            title: "Stop a kiln *and watch the silos*.",
            text: "In 2023 California had about a month of cement in stock. Take one of its eight kilns out from April to June, and nine days are left by the end of October, fewer than at any month’s end in nineteen years. Pick a district, stop as many kilns as you like, and see how long the cement lasts.",
            to: tryIt("twin stock"),
            body: stockPanel(),
          },
        rests &&
          {
            id: "overhaul",
            verb: "kiln year",
            title: "Which weeks should *the kiln stand still*?",
            text: "Once a year a kiln stops for weeks of repairs, and the plant sells from its stores. Where building stops in winter, the season decides how far they fall short. The engine plays 200 years for every week of the calendar, with a real kiln’s breakdowns in them.",
            to: tryIt("kiln year"),
            body: overhaulPanel(),
          },
        lasts &&
          {
            id: "lasting",
            verb: "kiln stock",
            title: "One ship of clinker *prevents 583 of 909 shortages*.",
            text: "This plant is in the third week of an overhaul of five, and its stores are running down. The engine plays the next 365 days 1,000 times, with a real kiln’s breakdowns and real misses of sales. Send a ship of clinker, move its day or let the overhaul run late, and see how often cement runs short.",
            to: tryIt("kiln stock"),
            body: lastingPanel(),
          },
        {
          id: "rawmix",
          verb: "rawmix solve",
          title: "Some mornings *no blend works*, and it can prove it.",
          text: "Two assays of one quarry rarely agree, so a blend has to land inside the window on both lines at once. When one does, you also get a proof that nothing cheaper exists.",
          to: tryIt("rawmix solve"),
          body: figure({
            name: "rawmix",
            todo: "Change the prices, then raise the floor until it breaks",
            controls: `${slide("rawmix", "lime", "Limestone", 6, 20, 1)}${slide("rawmix", "corr", "Corrective", 6, 20, 1)}${slide("rawmix", "low", "Lime saturation", 60, 95, 1)}`,
            note: "Load your own lots and assays. The window covers the silica and alumina ratios too.",
          }),
        },
        {
          id: "calcine",
          verb: "kiln calcine",
          title: "Most of the carbon *is in the rock*.",
          text: "Heat limestone and it splits into lime and carbon dioxide. The gas is about 44% of the weight, whatever fuel you burn. What comes out adds up to what went in, down to the last digit.",
          to: tryIt("kiln calcine"),
          body: figure({
            name: "calcine",
            todo: "Feed the kiln",
            controls: `${slide("calcine", "kg", "Limestone", 20, 200, 10)}${slide("calcine", "extent", "Converted", 50, 100, 5)}${slide("calcine", "capture", "Captured", 0, 100, 5)}`,
            note: "Fuel comes on top, and at most plants it adds less than the rock does.",
          }),
        },
        counts &&
          {
            id: "co2",
            verb: "kiln carbon",
            title: "Add up a plant’s CO₂ *by EPA’s own rule*.",
            text: "US cement plants work out their greenhouse gases by a federal rule, line by line. The engine does those sums for a kiln that burns what dry kilns burned in 2023, and gets 777 kg for a tonne of cement. Give it gas for coal, save heat or grind in less clinker, and see where that puts it among real plants.",
            to: tryIt("kiln carbon"),
            body: co2Panel(),
          },
        {
          id: "slag",
          verb: "kiln clinker",
          title: "Lime from slag *brings no carbon*.",
          text: "Steel slag has been through a furnace already, so the lime in it has no CO₂ left to give off. Trade 95 kg of limestone for 100 kg of slag, and a tonne of nearly the same clinker sends 37 kg less up the stack. A kiln that makes a million tonnes a year saves 37,200 tonnes.",
          to: tryIt("kiln clinker"),
          body: slagfeedPanel(),
        },
        burns &&
          {
            id: "fuel",
            verb: "twin energy",
            title: "Swap the coal for gas, and *see what the stone keeps giving off*.",
            text: "In 2003 coal gave US cement kilns 67% of their heat, and gas 3.5%. By 2023 coal was down to 35% and gas up to 28%. Take any year, let one fuel do the work of another, and the engine tells how much less CO₂ the country’s cement would have given off, and how much gas that takes.",
            to: tryIt("twin energy"),
            body: fuelPanel(),
          },
      ],
    },
    {
      id: market.id,
      number: "5",
      label: market.label,
      title: market.headline,
      lede: "Who owns each plant, what a tonne sold for and which ships came in are all in public records, and the engine has read them. Take a plant away, and it works out how the rest of the country makes up for it.",
      jumps: [["country", "90 real plants"], owned && ["owners", "Who owned them"], lands && ["docks", "Where ships land it"], priced && ["price", "The price of cement"], spends && ["dollar", "Where the money goes"], hauls && ["haul", "Close a plant"], shocks && ["shock", "Move the demand"], reruns && ["rerun", "Two years ahead"], ashes && ["closings", "Fly ash"], sold && ["bids", "Price a job"], grinds && ["grind", "When to grind"], billed && ["tariff", "The power bill"], ["reserve", "Hold or sell"], ["tape", "The forecast record"]],
      sections: [
        {
          id: "country",
          front: true,
          lead: true,
          verb: "twin bounds",
          title: "What two public tables *prove about 90 plants*.",
          text: "USGS prints the clinker each district made in 2023. EPA prints the carbon dioxide each plant gave off. Neither says what one plant made. Put both into the engine and it works out exactly how far each plant can move, and where the two tables can’t both be right.",
          to: tryIt("twin bounds"),
          body: countryPanel(),
        },
        owned &&
          {
            id: "owners",
            verb: "twin owners",
            title: "Who owned *every cement plant*, year by year.",
            text: "At the end of 1994 the country had 119 cement plants, and 42 owners. Since then plants have been sold, merged and closed, and the names in old contracts and tables no longer match the gates. The engine keeps every spell of ownership since then, so you can look up any plant, any company or any day.",
            to: tryIt("twin owners"),
            body: ownersPanel(),
          },
        lands &&
          {
            id: "docks",
            verb: "twin docks",
            title: "Watch a year at the dock *where cement comes ashore*.",
            text: "Large ships send their position by radio, day and night. We went through the three billion reports of 2023 for those that lay at cement docks. The engine holds every stay beside what the silos hold and what customs counted. Pick a dock and see each ship come in, wait outside and unload.",
            to: tryIt("twin docks"),
            body: docksPanel(),
          },
        priced &&
          {
            id: "price",
            verb: "twin price",
            title: "A tonne of cement, *$111 here and $187 there*.",
            text: "It sold for $111 at the mill in Kansas in 2023, and for $187 next door in Colorado and Wyoming. The engine holds twenty-one years of such prices for 18 districts, and how hard the kilns there were running. Press a state and follow its price through the building boom, the crash and the jump after 2021.",
            to: tryIt("twin price"),
            body: pricePanel(),
          },
        spends &&
          {
            id: "dollar",
            verb: "twin cost",
            title: "Where the *$112 for a yard* goes.",
            text: "Ready-mix plants took in $112 for every yard in 2022, and materials took half of it. The engine joins the Economic Census with the yards and tons that USGS counts, and sets every state beside the country: what an hour of work costs there, what a kilowatt-hour costs, and how much of each sale goes for materials.",
            to: tryIt("twin cost"),
            body: dollarPanel(),
          },
        hauls &&
          {
            id: "haul",
            verb: "twin haul",
            title: "Close a plant and *the whole country re-routes*.",
            text: "USGS publishes what each district shipped and what each state took. The engine finds the shortest way to move all 68 million tonnes from 94 plants and 34 ports to 3,108 counties, and proves that no plan beats it. Take one away and it does the whole country again, here in your browser.",
            to: tryIt("twin haul"),
            body: haulPanel(),
          },
        shocks &&
          {
            id: "shock",
            verb: "twin shock",
            title: "When Texas slows down, *who ships less*?",
            text: "Every month USGS prints what each district shipped and what each state took. The engine changes one of those numbers and follows it back to the kilns and the ports. Or stop a kiln, and see how much less cement leaves the district in the months after.",
            to: tryIt("twin shock"),
            body: shockPanel(),
          },
        reruns &&
          {
            id: "rerun",
            verb: "twin run",
            title: "Run the country’s cement *two years ahead*.",
            text: "Tell the engine what 55 areas want each month, and for 24 months it works out which kilns ship it, how much is imported and how much clinker gets made. Here it runs into the crash of 2008, beside what USGS counted. Cut the demand and see imports fall faster than what US kilns ship.",
            to: tryIt("twin run"),
            body: rerunPanel(),
          },
        ashes &&
          {
            id: "closings",
            verb: "twin closings",
            title: "Know which fly ash *goes away, and when*.",
            text: "Fly ash saves cement in every yard, and it comes from coal plants that are closing. The engine follows each plant that sold some in 2025, unit by unit, through the closing dates in EPA’s lists. Pick your city and see who stops, in which year, and how much of today’s ash still has a source.",
            to: tryIt("twin closings"),
            body: closingsPanel(),
          },
        sold &&
          {
            id: "bids",
            verb: "twin bids",
            title: "Price a job against *23,805 winning bids*.",
            text: "California’s highway agency publishes every bid it accepts. Pick what you’re building and how much of it, and see what jobs of that size went for, with the date, the district and the contract number. A small pour costs several times as much a yard as a big one, and this shows how much for each item.",
            to: tryIt("twin bids"),
            body: bidsPanel(),
          },
        grinds &&
          {
            id: "grind",
            verb: "mill hours",
            title: "Grind the cement when *the power is cheapest*.",
            text: "In California every hour of the next day has its own price for power. With enough sun it falls below zero, as it did in about one hour in ten in the south in 2026. A mill fills a silo, so it can wait for such an hour. The engine finds the cheapest ones and keeps the silo from running low.",
            to: tryIt("mill hours"),
            body: grindPanel(),
          },
        billed &&
          {
            id: "tariff",
            verb: "mill bill",
            title: "One hour on one evening *costs $50,460*.",
            text: "Large plants pay for the power they use, and once more for the highest load of the month. On this tariff a 6,000 kW mill that runs for a single hour on a winter evening adds $50,460 to that month’s bill. The engine finds the cheapest way through the year and writes the crew a rule for each month.",
            to: tryIt("mill bill"),
            body: tariffPanel(),
          },
        {
          id: "reserve",
          verb: "market reserve",
          title: "Hold the plant for the bid, or *take the firm job*?",
          text: "A contractor offers $600 to keep 100 yards of capacity open for a job they may not win. A smaller job would take the slot today. Where the lines cross, the two are worth the same.",
          to: tryIt("market reserve"),
          body: figure({
            name: "reserve",
            todo: "How likely is the bid? Drag across the chart",
            controls: `${slide("reserve", "p", "Chance the bid wins", 0, 100, 1)}${slide("reserve", "fee", "Fee to hold", 0, 2000, 50)}${slide("reserve", "firm", "Firm job’s margin", 1000, 6000, 100)}`,
          }),
        },
        {
          id: "tape",
          verb: "forecast lanes",
          title: `${registrations} forecasts, filed *before the answers came out*.`,
          text: `Real forecasts of real government numbers, on the record. ${witnessed === registrations ? "An outside witness timestamped each one" : `An outside witness timestamped ${witnessed} of them`} before its cutoff, across ${series} series. The first answers are in.`,
          to: tryIt("forecast lanes"),
          body:
            panel({
              todo: `Our range was closer in ${closer(answers)} of the first ${answers.rows.length}`,
              chip: answers.month,
              body: results(answers),
              foot: `<p class="fine">Ready-mix sales by province, filed ${answers.filed} and published by Statistics Canada ${answers.published}. The score adds up how far each forecast missed, so lower is better. The engine scored them again when this page was built, and got the archive’s numbers exactly.</p>`,
            }) +
            figure({
              name: "tape",
              todo: "Drag the outcome up or down, and the engine scores both",
              controls: `${pickOne("tape", "place", "Cement shipped to", Object.fromEntries(["Total shipments", ...Object.keys(tapes.series).filter((k) => k !== "Total shipments")].map((k) => [k, placeName(k)])))}${slide("tape", "change", "October 2026 comes in at", -40, 40, 1)}`,
              note: "Shipments: USGS Mineral Industry Surveys, cement, August 2026. The forecast is three points on a range, the 10th, 50th and 90th percentiles, and the score adds up how far each one missed.",
            }) +
            panel({
              todo: "One dot, one forecast",
              chip: "Public archive",
              cls: "gap",
              body: forecasts(),
              foot: `<p class="fine">The rules for scoring them were filed with the forecasts, so the goalposts stay where they are.</p>`,
            }),
        },
      ],
    },
    {
      id: proof.id,
      number: "6",
      label: proof.label,
      title: proof.headline,
      lede: "The mix and raw mix solvers return a proof with every optimum. A separate checker goes over it in exact arithmetic and rejects anything that doesn’t add up.",
      jumps: [["check", "Tamper with an answer"], ["silo", "Count the silo"], binds && ["binds", "Which rules apply"], ["evidence", "What a guess can become"], ["refuse", "Every refusal"], ["agents", "An agent’s session"], ["map", `All ${verbs.length} commands`]],
      sections: [
        {
          id: "check",
          front: true,
          verb: "mix check",
          title: "Change one number and *the checker finds it*.",
          text: "This is a real answer from `mix solve`: the cheapest cubic meter that meets a specification. Edit it the way a typo or a helpful colleague might.",
          to: tryIt("mix check"),
          body: figure({
            name: "tamper",
            todo: "Pick what to change",
            controls: choose("edit", "Change", [["none", "Nothing"], ["cost", "Shave $1 off the cost"], ["cement", "Drop 1 kg of cement"], ["water", "Add 10 kg of water"], ["proof", "Edit the proof"]], "cost"),
          }),
        },
        {
          id: "silo",
          verb: "ledger audit",
          title: "Count the silo and *find the missing cement*.",
          text: "Cement comes in by the tanker and leaves by the batch, so every week the books and the silo ought to agree. The engine adds up each ticket and each day to the pound. Then it takes out what is only rounding, and what is left is really gone.",
          to: tryIt("ledger audit"),
          body: siloPanel(),
        },
        binds &&
          {
            id: "binds",
            verb: "reg status",
            title: "Know which federal rules apply, *on any day you pick*.",
            text: "Courts stay a rule, agencies move its dates, and last year’s checklist is wrong. The engine follows twelve rules, laws and standards of this trade to the documents behind them. Go back a year, and it answers with what was known by then.",
            to: tryIt("reg status"),
            body: bindsPanel(),
          },
        {
          id: "evidence",
          verb: "evidence derive",
          title: "A guess stays *a guess*, however much arithmetic follows.",
          text: "Combine a scale reading with an assumption and the result is an assumption. No later step can promote it. The grid shows every pair.",
          to: tryIt("evidence derive"),
          body: figure({
            name: "evidence",
            todo: "Combine two numbers, or pick a square",
            controls: `${select("a", "First number", CLASSES, "Measured")}${select("b", "Second number", CLASSES, "Assumed")}${select("via", "What you do with them", VIA, "arithmetic")}`,
          }),
        },
        {
          id: "refuse",
          verb: "refusal explain",
          title: "When the answer is no, it *names the rule*.",
          text: `${refusals.length} refusals, each with its own number and name. A script can branch on the number, and a person can read the rule.`,
          to: tryIt("refusal explain"),
          body: panel({ todo: "Pick a square, or search", chip: `${refusals.length} in force`, body: refusalList() }),
        },
        {
          id: "agents",
          front: true,
          verb: "capabilities",
          title: "Made for *an agent to drive*.",
          text: "Every command prints one JSON object with the same 14 fields. The exit code separates a refusal from a mistake, and exact numbers travel as strings.",
          to: tryIt("capabilities"),
          body: panel({ todo: "Four turns, recorded from the engine", chip: "Answers shortened", body: session(worked.session), foot: `<p class="fine">Point your agent at <a href="/llms.txt">llms.txt</a>. It lists every command with its inputs.</p>` }),
        },
      ],
    },
  ];
  /** Every command. It stands with the agent’s session. */
  const map = `<section class="band" id="map" data-chapter="dispatch"><div class="wrap"><h2>${title("From the quarry to *the test lab*.")}</h2><p class="lede">All ${verbs.length} commands, at the place in the business where you’d reach for them. Press one and it runs in your browser.${own}</p>
${panel({ todo: "Pick a command", chip: `${verbs.length} commands`, cls: "gap", body: chain() })}</div></section>`;
  return {
    own: Object.fromEntries(list.map((c, i) => [c.id, `${whole(c)}\n${c.id === proof.id ? map : ""}${i + 1 < chapters.length ? onward(chapters[i + 1]!) : onward(dispatch, "First chapter")}`])),
    front: `${hero(calm)}${facts()}
<section class="band" id="why" data-chapter="dispatch"><div class="wrap"><h2>${title("An engine that can *prove it*.")}</h2><p class="lede">Ready-mix runs on phone calls, spreadsheets and a good dispatcher’s memory. FrankenConcrete puts the rules, the money and the chemistry into one program that shows its work.</p>${why()}</div></section>

${list.map(front).join("\n\n")}

<section class="band" id="ideas" data-chapter="proof"><div class="wrap"><h2>${title("Two centuries of good ideas, *poured into one engine*.")}</h2><p class="lede">Each of these lives in its own textbook, statute or software package. Here they share one set of units, one kind of exact number and one way of saying no.</p>${ideas()}</div></section>

<section class="band" id="questions" data-chapter="market"><div class="wrap"><h2>${title("Bring it *a question* from work.")}</h2><p class="lede">Each answer below came out of the engine when this page was built, by one of its <a href="#map">${verbs.length} commands</a>.</p>${questions(broken)}</div></section>

<section class="band" id="beside" data-chapter="dispatch"><div class="wrap"><h2>${title("What it adds to *the tools you have*.")}</h2>${panel({ todo: "Side by side", chip: "Keep them all", cls: "gap", body: beside() })}</div></section>

<section class="band" id="next" data-chapter="proof"><div class="wrap"><h2>${title("Where it goes *next*.")}</h2><p class="lede">Everything above runs today. The <a href="${planUrl}">plan</a> is public, and it goes a long way further.</p>${next()}</div></section>

<section class="band start" id="start" data-chapter="dispatch"><div class="wrap"><div class="two"><div><h2>${title("Try it on *your own bad morning*.")}</h2><p class="lede">Real bridges, real prices and real plants are already loaded in the terminal, with room for a file of yours. Everything stays on your machine.</p><div class="cta"><a class="btn paint" href="/terminal/">Open the terminal${icon("right")}</a><a class="btn" href="${repo}">Read the code${icon("out")}</a></div></div>
${panel({
  todo: "Or on your own machine",
  chip: "Node 20 or newer",
  cls: "shell",
  body: `<div class="take"><pre tabindex="0" aria-label="Commands to run it yourself, and the answer, shortened">${LINES.map((line) => `<span><i>$</i> <code>${line.split(" ").map((word) => `<u>${escape(word)}</u>`).join(" ")}</code></span>`).join("")}<span>{ "exit": ${ANSWER.exit}, "required_strength": <b>"${ANSWER.need}"</b>, "margin": "${ANSWER.margin}" }</span></pre><button type="button" class="btn small" data-take>Copy</button></div>`,
  foot: `<p class="fine">The script fetches the engine this page runs, checks its digest and keeps it beside itself. For your agent there is <a href="/llms.txt">llms.txt</a>, with every command and its inputs. To compile it yourself, take commit <a href="${repo}/commit/${engine.commit}">${engine.commit.slice(0, 7)}</a> and run <code>cargo build --locked -p fconc-cli</code>.</p>`,
})}</div></div></section>`,
  };
}
