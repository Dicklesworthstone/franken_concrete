/** `mix solve` as a place: the cheapest cubic yard that meets a specification, at real cement prices. */
import prices from "../../data/prices.json";
import { esc, exact, figure, fmt, num, usd } from "./lib";

export type View = "all" | "cube" | "powder" | "water";
/** What the stage draws. */
export interface Scene {
  view: View;
  /** Cubic meters of each solid and of the air. */
  fill: Record<string, number>;
  /** Cubic meters of mixing water: what is metered in, and what the sand and stone bring along on them. */
  water: [added: number, carried: number];
  /** Share of water in the sand pile. */
  wet: number;
  /** What the yard weighs. */
  pounds: number;
}
export interface State {
  view: View;
  /** Which district's cement price to use. */
  where: number;
  slag: number;
  ash: number;
  /** Percent of water in the sand pile. */
  wet: number;
  /** Hundredths of water to cementitious material, at the most. */
  wc: number;
}
/** A cubic yard in cubic meters, exactly. */
const YARD = "0.764554857984";
const material = (id: string, kind: string, density_basis: string, density: number, usd: number, more: Record<string, string> = {}) => ({
  id,
  source: `quote/${id}`,
  kind,
  density_basis,
  density_kg_m3: String(density),
  minimum_dry_kg: "0",
  available_dry_kg: "10000",
  usd_per_dry_kg: String(+(usd / 1000).toFixed(6)),
  ...more,
});
/** Water the mix is dosed with, kg, wherever it comes from. With it the parts add up to the yard exactly. */
const WATER = 125;
const AIR = 0.055;
const input = (s: State) => ({
  schema: "fconc.mix.solve.v1",
  water_model: "FullDeficitAbsorption",
  nominal_usd_year: "2026",
  volume_m3: YARD,
  air_fraction: String(AIR),
  dosage_water_kg: String(WATER),
  water_density_kg_m3: "1000",
  water_usd_per_kg: "0.002",
  minimum_cementitious_kg: "240",
  max_water_cementitious_ratio: String(s.wc / 100),
  max_scm_fraction: "0.4",
  max_pivots: "256",
  materials: [
    material("cement", "Cement", "DryParticle", 3150, prices[s.where]![1] as number),
    material("slag", "Scm", "DryParticle", 2900, s.slag),
    material("fly-ash", "Scm", "DryParticle", 2400, s.ash),
    material("stone", "Aggregate", "SSD", 2700, 17, { moisture: "0.01", absorption: "0.005", minimum_dry_kg: "780" }),
    material("sand", "Aggregate", "SSD", 2630, 13, { moisture: String(s.wet / 100), absorption: "0.012", minimum_dry_kg: "520" }),
  ],
});
const LB = 2.20462262185;
const NAMES: Record<string, string> = { cement: "Cement", slag: "Slag", "fly-ash": "Fly ash", stone: "Stone", sand: "Sand" };
/** From the same two federal tables as the national map: 65.3 Mt of gas over 76.8 Mt of clinker, with clinker nine tenths of the cement. */
const GAS = (65.27 / 76.79) * 0.9;
const find = (d: any, id: string) => d.batch.draws.find((x: any) => x.material === id);

export default figure<State, any>({
  state: { view: "all", where: 7, slag: 140, ash: 85, wet: 5, wc: 45 },
  run: (ask, s) => ask(["mix", "solve", "--input", "yard.json"], { "yard.json": input(s) }).then((r) => r.data),
  show: { slag: (v) => `$${v} a tonne`, ash: (v) => `$${v} a tonne`, wet: (v) => `${v}% water`, wc: (v) => (v / 100).toFixed(2) },
  say(s, d) {
    const swap = ["slag", "fly-ash"].filter((id) => num(find(d, id).dry_kg) > 0.5).map((id) => NAMES[id]!.toLowerCase());
    const place = String(prices[s.where]![0]);
    return `<b>${usd(num(d.minimum_cost_usd), 2)} is the least it can cost.</b> ${swap.length ? `In ${esc(place)}, ${swap.join(" and ")} ${swap.length > 1 ? "replace" : "replaces"} part of the cement.` : `In ${esc(place)}, straight cement is the cheapest binder.`} The engine proves that no other batch meets the specification for less.`;
  },
  view(_, d) {
    const cement = num(find(d, "cement").dry_kg);
    const rows = d.batch.draws.map((x: any) => [x.material, NAMES[x.material]!, num(x.batched_kg) * LB, num(x.cost_usd)] as const);
    const most = Math.max(...rows.map((r: any) => r[2]));
    const water = num(d.batch.metered_water_kg);
    return `<div class="tally"><b>${usd(num(d.minimum_cost_usd), 2)}</b><span>of materials<br>in a cubic yard</span></div>
<ul class="spans bill">${[...rows.filter((r: any) => r[2] > 0.5), ["water", "Water to add", water * LB, water * 0.002]]
      .map(([id, name, lb, cost]: any) => `<li class="m-${id}"><b>${name}</b><em>${fmt(lb)} lb</em><small>${usd(cost, 2)}</small><div aria-hidden="true"><i style="width:${((lb / most) * 100).toFixed(1)}%"></i></div></li>`)
      .join("")}</ul>
<dl class="pair"><div><dt>Kiln CO₂</dt><dd>${fmt(cement * GAS * LB)} lb</dd></div><div><dt>Exact cost</dt><dd class="frac">$${esc(exact(d.minimum_cost_usd))}</dd></div></dl>`;
  },
  shot: (s) => ({ args: ["mix", "solve", "--input", "yard.json"], files: { "yard.json": input(s) } }),
  scene: (s, d): Scene => {
    const metered = num(d.batch.metered_water_kg);
    return {
      view: s.view,
      fill: { ...Object.fromEntries(Object.keys(NAMES).map((id) => [id, +num(find(d, id).absolute_volume_m3).toFixed(5)])), air: +(AIR * Number(YARD)).toFixed(5) },
      // Dry sand takes some of what is metered into its grains, and then it brings none.
      water: [+(metered / 1000).toFixed(5), +(Math.max(0, WATER - metered) / 1000).toFixed(5)],
      wet: s.wet / 100,
      pounds: Math.round(num(d.batch.batched_mass_kg) * LB),
    };
  },
});
