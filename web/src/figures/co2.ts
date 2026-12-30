/**
 * `kiln carbon`: what a plant gives off for a tonne of cement, by where it comes from, on one scale with the plants that
 * measured their stacks.
 */
import { args, FILED, files, GAS, SOLID, type State } from "../scenarios/co2";
import { figure, fmt, reads } from "./lib";

/** Kilograms of CO2 for a tonne of cement. */
export interface Data {
  parts: { stone: number; solid: number; gas: number; rest: number };
  cement: number;
  /** A tonne of clinker, and the plant's year in tonnes. */
  clinker: number;
  year: number;
  /** Tonnes a year that one point less clinker in the cement saves. */
  point: number;
  /** Percent of the plant's CO2 that comes out of the stone. */
  stone: number;
  among: { low: number; middle: number; high: number; lies: string };
}
/** The scale's end, and its marks. */
const END = 1100;
const MARKS = [0, 250, 500, 750, 1000];
const PARTS: [keyof Data["parts"], string][] = [
  ["stone", "The stone itself"],
  ["solid", "Coal and coke"],
  ["gas", "Gas"],
  ["rest", "Oil, tires and waste"],
];
/** Where the engine says the plant lies, in words that go on from the number. */
const LIES: Record<string, string> = {
  "in the lowest quarter": "Three of four plants that measured their stacks in 2019 gave off more.",
  "between the lowest quarter and the middle": "More than half of the plants that measured their stacks in 2019 gave off more.",
  "between the middle and the highest quarter": "More than half of the plants that measured their stacks in 2019 gave off less.",
  "in the highest quarter": "Three of four plants that measured their stacks in 2019 gave off less.",
};
const at = (kg: number) => `${((Math.min(kg, END) / END) * 100).toFixed(3)}%`;
const asFiled = (s: State) => s.gas === FILED.gas && s.heat === FILED.heat && s.clinker === FILED.clinker;
/** The plant as its file has it, for the bar that stays behind. The recorded answer holds it in a test. */
export const BEFORE = 777;

export default figure<State, Data>({
  state: { ...FILED },
  needs: "kiln carbon",
  show: { gas: (v) => (v ? `${v}% of its heat` : "none"), heat: (v) => `${fmt(v, 2)} million Btu a ton`, clinker: (v) => `${v}%` },
  async run(ask, s) {
    const { plant, kilns, among_plants } = (await ask(args, files(s))).data;
    const cement = Number(plant.cement_t);
    const each = (t: string | number) => (Number(t) / cement) * 1000;
    // The rule tells the CO2 of biomass apart, and a plant's total is without it.
    const burned = (is: (fuel: string) => boolean) =>
      kilns[0].fuels.reduce((sum: number, f: { fuel: string; co2_t: string; biogenic_co2_t: string }) => (is(f.fuel) ? sum + Number(f.co2_t) - Number(f.biogenic_co2_t) : sum), 0);
    const them = among_plants.per_t_cement;
    return {
      parts: {
        stone: each(plant.stone_co2_t),
        solid: each(burned((f) => SOLID.includes(f))),
        gas: each(burned((f) => f === GAS)),
        rest: each(burned((f) => f !== GAS && !SOLID.includes(f))),
      },
      cement: Number(plant.co2_per_t_cement) * 1000,
      clinker: Number(plant.co2_per_t_clinker) * 1000,
      year: Number(plant.co2_t),
      point: Number(plant.one_point_less_clinker_t),
      stone: Number(plant.stone_pct),
      among: { low: Number(them.lowest_quarter_under) * 1000, middle: Number(them.middle) * 1000, high: Number(them.highest_quarter_over) * 1000, lies: them.yours_is },
    };
  },
  say(s, d) {
    const less = BEFORE - Math.round(d.cement);
    const moved = asFiled(s) || !less ? "" : ` That is ${fmt(Math.abs(less))} ${less > 0 ? "less" : "more"} than on file.`;
    return `<b>${fmt(d.cement)} kg of CO₂ for a tonne of cement.</b>${moved} ${LIES[d.among.lies] ?? ""} ${fmt(d.parts.stone)} kg of it come out of the stone, whatever burns.`;
  },
  view(s, d) {
    const bar = PARTS.filter(([k]) => d.parts[k] > 0.5).map(([k]) => `<i class="${k}" style="width:${at(d.parts[k])}"></i>`);
    const list = PARTS.map(([k, name]) => `<li class="${k}"><i></i>${name}<b>${fmt(d.parts[k])} kg</b></li>`);
    const { low, middle, high } = d.among;
    return `<div class="byrule"><p class="micro">kg of CO₂ for a tonne of cement</p>
<div class="scale" style="--now:${at(d.cement)}"><p class="ours"><span class="bar">${bar.join("")}</span><b>${fmt(d.cement)}</b></p>
<p class="filed${asFiled(s) ? " same" : ""}" aria-hidden="true"><span style="width:${at(BEFORE)}"></span><em style="left:${at(BEFORE)}">on file</em></p>
<p class="others"><span style="left:${at(low)};width:${at(high - low)}"></span><i style="left:${at(middle)}"></i></p>
<p class="marks" aria-hidden="true">${MARKS.map((m) => `<span style="left:${at(m)}">${fmt(m)}</span>`).join("")}</p></div>
<p class="among">Half of the plants that measured their stacks lie in the band, from ${fmt(low)} to ${fmt(high)} kg, and the line in it is the middle one at ${fmt(middle)}.</p>
<ul class="from">${list.join("")}</ul></div>${reads([
      ["In a year", `${fmt(d.year)} t`, "from the kiln, by EPA’s rule"],
      ["For a tonne of clinker", `${fmt(d.clinker)} kg`, "before anything is ground in"],
      ["Out of the stone", `${fmt(d.stone, 1)}%`, "the rest is from what burns"],
      ["One point less clinker saves", `${fmt(d.point)} t`, "of CO₂ a year", "go"],
    ])}`;
  },
  shot: (s) => ({ args, files: files(s) }),
});
