/**
 * `twin bounds` on two federal records. USGS prints how much clinker each district made in 2023. EPA prints how much
 * carbon dioxide each plant gave off. Making a tonne of clinker gives off at least so much gas, so each plant's gas caps
 * its clinker, the district total pins what is left, and the engine works out exactly how far each plant can move.
 */
import { records, type Country } from "../records";
import { esc, figure, fmt, num, pct } from "./lib";

export interface State {
  district: number;
  /** Hundredths of a tonne of carbon dioxide that every tonne of clinker gives off, at the least. */
  gas: number;
}
interface Found {
  /** Tonnes of clinker, low and high, for each plant in the record's order. */
  bounds: [low: number, high: number][] | null;
  /** How many rows the proof of a contradiction adds together. */
  proof: number;
  digest: string;
}
export interface Data {
  c: Country;
  found: (Found | undefined)[];
}
const inside = (c: Country, d: number) => c.plants.filter((p) => p[5] === d);
/** Named by city, and numbered where a city has more than one. */
const names = (plants: Country["plants"]) => {
  const seen = new Map<string, number>();
  return plants.map((p) => {
    const name = `${p[0]}, ${p[1]}`;
    const n = (seen.get(name) ?? 0) + 1;
    seen.set(name, n);
    return n > 1 ? `${name} (${n})` : name;
  });
};
const input = (c: Country, d: number, gas: number) => {
  const plants = inside(c, d);
  const ids = names(plants);
  const [name, , , clinker] = c.districts[d]!;
  return {
    schema: "fconc.twin.bounds.v1",
    basis: { quantity: "PeriodOutput", product: "Clinker", unit: "MetricTonne", period_start_us: "1672531200000000", period_end_us: "1704067200000000", population: name },
    assets: plants.map((p, i) => ({ id: ids[i], upper: String(Math.floor((p[4] * 100) / gas)) })),
    disclosures: [{ id: "usgs-district-total", coefficients: plants.map(() => "1"), value: String(clinker * 1000), noise_variance: "0", provenance_cluster: "5".repeat(64), scope_evidence: "USGS Minerals Yearbook 2023, table 5" }],
    functionals: plants.map((_, i) => ({ id: ids[i], coefficients: plants.map((_, j) => (i === j ? "1" : "0")) })),
    max_pivots_per_endpoint: "256",
  };
};
const mt = (v: number) => (v / 1e6).toFixed(2);

export default figure<State, Data>({
  state: { district: 6, gas: 75 },
  crew: true,
  async run(ask, s) {
    const c = await records.load("country");
    const found: Data["found"] = c.districts.map(() => undefined);
    const solve = async (to: typeof ask, d: number) => {
      const { data } = await to(["twin", "bounds", "--input", "district.json"], { "district.json": input(c, d, s.gas) });
      const first = data.results[0];
      found[d] = { bounds: first.interval ? data.results.map((r: any) => [num(r.interval.lower), num(r.interval.upper)]) : null, proof: first.certificate?.row_multipliers?.length ?? 0, digest: data.input_digest ?? "" };
    };
    // The one being looked at first, then the rest of the country, shared out between the engines.
    const rest = c.districts.map((_, d) => d).filter((d) => d !== s.district);
    const crew = ask.crew ?? [ask];
    await Promise.all(
      crew.map(async (to) => {
        for (let d; (d = rest.shift()) !== undefined; ) await solve(to, d);
      }),
    );
    await solve(ask, s.district);
    return { c, found };
  },
  show: { gas: (v) => `${(v / 100).toFixed(2)} t` },
  say(s, { c, found }) {
    const [name, , plants, clinker] = c.districts[s.district]!;
    const f = found[s.district]!;
    const gas = (s.gas / 100).toFixed(2);
    const here = inside(c, s.district);
    if (!f.bounds)
      return `<b>${esc(name)}: at ${gas} t of gas a tonne, the two records can’t both be right.</b> USGS counted ${fmt(clinker / 1000, 2)} million tonnes${plants === here.length ? "" : ` from ${plants} plants, and EPA lists ${here.length}`}. The engine proves the clash by adding up ${f.proof} rows.`;
    const [p, [low, high]] = [here[0]!, f.bounds[0]!];
    return low === high
      ? `<b>${esc(p[0])}, ${p[1]} made exactly ${mt(low)} million tonnes.</b> The records leave no other answer, as long as each tonne gave off at least ${gas} t of CO₂.`
      : `<b>${esc(p[0])}, ${p[1]} made ${mt(low)} to ${mt(high)} million tonnes.</b> ${low > 0 ? `Neither federal table prints that. Together they pin it down, as long as each tonne gave off at least ${gas} t of CO₂.` : "Raise the gas per tonne and watch it close in."}`;
  },
  view(s, { c, found }) {
    const here = inside(c, s.district);
    const f = found[s.district]!;
    const top = Math.max(...here.map((p) => (p[4] * 100) / 51));
    const clash = found.filter((x) => x && !x.bounds).length;
    const pinned = found.reduce((n, x) => n + (x?.bounds?.filter(([low]) => low > 0).length ?? 0), 0);
    const [name, , plants, clinker] = c.districts[s.district]!;
    return `<div class="tally"><b class="${f.bounds ? "go" : "no"}">${f.bounds ? here.length : "✕"}</b><span>${f.bounds ? `${here.length === 1 ? "plant" : "plants"} in ${esc(name)},<br>${fmt(clinker / 1000, 2)} Mt of clinker` : `${esc(name)}:<br>USGS counts ${plants}, EPA lists ${here.length}`}</span></div>
<ul class="spans ranges">${here
      .slice(0, 8)
      .map((p, i) => {
        const cap = (p[4] * 100) / s.gas;
        const [low, high] = f.bounds?.[i] ?? [0, cap];
        return `<li><b>${esc(p[0])}, ${p[1]}</b><em>${f.bounds ? `${mt(low)}–${mt(high)}` : `≤ ${mt(cap)}`}</em><div aria-hidden="true"><s style="width:${pct(cap, 0, top)}"></s><i class="${f.bounds ? "" : "no"}" style="left:${pct(low, 0, top)};width:max(3px,${pct(high - low, 0, top)})"></i></div></li>`;
      })
      .join("")}${here.length > 8 ? `<li class="none">and ${here.length - 8} more</li>` : ""}</ul>
<p class="line">${pinned} of ${c.plants.length} plants now have a floor above zero${clash ? `, and ${clash === 1 ? "one district" : `${clash} districts`} can’t add up` : ""}.</p>`;
  },
  shot: (s, d) => ({ args: ["twin", "bounds", "--input", "district.json"], files: { "district.json": input(d.c, s.district, s.gas) } }),
  scene: (s, { c, found }) => ({
    district: s.district,
    // Thousands of tonnes, in the record's order.
    plants: c.plants.map((p) => {
      const f = found[p[5]];
      const b = f?.bounds?.[inside(c, p[5]).indexOf(p)];
      return b ? b.map((v) => Math.round(v / 1000)) : [0, Math.round((p[4] * 100) / s.gas / 1000)];
    }),
    clash: found.flatMap((f, d) => (f && !f.bounds ? [d] : [])),
  }),
});
