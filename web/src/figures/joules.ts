/**
 * `kiln line`: where the heat of a whole kiln line goes, for a tonne of clinker. The engine works the line out as it was
 * built and once more with everything that was changed, so each flow stands beside what it was.
 */
import { figure, fmt, reads } from "./lib";

export interface State {
  /** Cyclone stages of the preheater tower. */
  stages: string;
  fuel: "coal" | "gas";
  /** Kilograms of air that leak into the tower for a tonne of clinker. */
  leak: number;
  /** Points of oxygen in the gas, more than the line was built for. */
  oxygen: number;
  /** Degrees that the clinker leaves the cooler hotter than it was built for. */
  hotter: number;
}
interface Case {
  fuel_gj_per_t: string;
  more_than_the_line_mj: string | null;
  kiln_fuel_kg: string;
  calciner_fuel_kg: string;
  stages_c: string[];
  exhaust: { c: string };
  co2_kg: { stone: string; fuel: string };
  cooler: { clinker_c: string; vent_c: string; air_c: string };
  heat_in_mj: { fuel: string; meal_and_air: string };
  heat_out_mj: Record<"clinker_making" | "exhaust" | "dust" | "meal_water" | "vent" | "clinker" | "shells", string>;
}
export interface Data {
  built: Case;
  /** Null when no steady line can run that way. */
  now: Case | null;
}

/** What the European reference plant was given, of the things that change here. */
const CYCLONES = ["95.2", "86.01", "85.97", "85.74", "75.6"] as const;
const OXYGEN = [2.03, 2.84] as const;
const CLINKER = 114.9;
/** How well each cyclone catches in a taller or a shorter tower: a new stage is like the fourth. */
const TOWERS: Record<string, string[]> = {
  3: [CYCLONES[0], CYCLONES[3], CYCLONES[4]],
  4: [CYCLONES[0], CYCLONES[2], CYCLONES[3], CYCLONES[4]],
  5: [...CYCLONES],
  6: [...CYCLONES.slice(0, 4), CYCLONES[3], CYCLONES[4]],
};
const GAS = { c: "74", h: "24.5", n: "1.5", gj_per_t: "49" };

export function input(s: State) {
  const line: Record<string, unknown> = {};
  if (s.stages !== "5" || s.leak) {
    const n = Number(s.stages);
    line.cyclones_pct = TOWERS[s.stages];
    // The leak is in the stages above the calciner, the same in each.
    line.false_air_kg = Array.from({ length: n }, (_, i) => (i < n - 1 ? String(Math.round((1000 * s.leak) / (n - 1)) / 1000) : "0"));
  }
  if (s.fuel === "gas") line.kiln_fuel = line.calciner_fuel = GAS;
  if (s.oxygen) [line.kiln_o2_pct, line.calciner_o2_pct] = OXYGEN.map((v) => (v + s.oxygen).toFixed(2));
  if (s.hotter) line.clinker_out_c = (CLINKER + s.hotter).toFixed(1);
  return { schema: "fconc.kiln.line.v1", heat_basis: "Net", like: "CEMCAP-GS", ...(Object.keys(line).length ? { changes: [{ id: "yours", line }] } : {}) };
}

const OUT: { cls: string; name: string; at(c: Case): string; of: (keyof Case["heat_out_mj"])[] }[] = [
  { cls: "making", name: "turns meal into clinker", at: () => "", of: ["clinker_making"] },
  { cls: "tower", name: "up the stack", at: (c) => `gas at ${c.exhaust.c}\u202f°C`, of: ["exhaust", "dust", "meal_water"] },
  { cls: "walls", name: "through the walls", at: () => "", of: ["shells"] },
  { cls: "vent", name: "with the cooler’s air", at: (c) => `air at ${c.cooler.vent_c}\u202f°C`, of: ["vent"] },
  { cls: "warm", name: "in the clinker", at: (c) => `still ${c.cooler.clinker_c}\u202f°C`, of: ["clinker"] },
];
const heat = (c: Case, of: (typeof OUT)[number]["of"]) => of.reduce((a, key) => a + Number(c.heat_out_mj[key]), 0);
const kilos = (c: Case) => Number(c.kiln_fuel_kg) + Number(c.calciner_fuel_kg);
/** What it was in the line as built, where that is worth a word. */
const off = (v: number) => (Math.abs(v) < 3 ? "" : `<em class="${v < 0 ? "saved" : "spent"}">${v < 0 ? "−" : "+"}${fmt(Math.abs(v))}</em>`);
/** From the dull red of 300 °C to the yellow white of the burning zone, and gray below. */
const glow = (c: number) => (c < 200 ? "#7d8794" : `hsl(${fmt(4 + 44 * Math.min(1, (c - 200) / 1250))} ${fmt(62 + 34 * Math.min(1, (c - 200) / 900))}% ${fmt(34 + 32 * Math.min(1, (c - 200) / 1250))}%)`);

/** Ribbons from the fuel on the left to everything that takes heat on the right; their heights are megajoules. */
function ribbons(now: Case, built: Case) {
  const H = 330;
  const gap = 11;
  const flows = OUT.map((o) => ({ ...o, mj: heat(now, o.of), was: heat(built, o.of) }));
  const [fuel, rest] = [Number(now.heat_in_mj.fuel), Number(now.heat_in_mj.meal_and_air)];
  // One scale for every tower and fuel on the controls, so a ribbon that grows needs more heat.
  const scale = (H - gap * 4) / 4300;
  const all = flows.reduce((a, f) => a + f.mj, 0) * scale;
  let left = (H - all) / 2;
  let right = (H - all - gap * 4) / 2;
  const top = left;
  const at: number[] = [];
  const paths = flows
    .map((f) => {
      const h = f.mj * scale;
      const [l, r] = [left, right];
      left += h;
      right += h + gap;
      at.push(r + h / 2);
      return `<path class="flow ${f.cls}" d="M24 ${l.toFixed(2)}C200 ${l.toFixed(2)} 240 ${r.toFixed(2)} 440 ${r.toFixed(2)}V${(r + h).toFixed(2)}C240 ${(r + h).toFixed(2)} 200 ${(l + h).toFixed(2)} 24 ${(l + h).toFixed(2)}Z"/>`;
    })
    .join("");
  // A label sits at the end of its ribbon, moved when its neighbor needs the room.
  const room = 58;
  for (let i = 1; i < at.length; i++) at[i] = Math.max(at[i]!, at[i - 1]! + room);
  const over = Math.max(0, at.at(-1)! - (H - 26));
  at[at.length - 1]! -= over;
  for (let i = at.length - 2; i >= 0; i--) at[i] = Math.min(at[i]!, at[i + 1]! - room);
  return `<div class="joules" aria-hidden="true"><p class="in"><b>${fmt(fuel)} MJ</b>of fuel, and ${fmt(rest)} in warm meal and air</p><svg viewBox="0 0 440 ${H}" preserveAspectRatio="none"><rect class="feed" x="0" y="${top.toFixed(2)}" width="24" height="${all.toFixed(2)}"/>${paths}</svg>
<ul>${flows.map((f, i) => `<li class="${f.cls}" style="top:${((100 * at[i]!) / H).toFixed(2)}%"><b>${fmt(f.mj)} MJ${off(f.mj - f.was)}</b><span>${f.name}</span>${f.at(now) && `<small>${f.at(now)}</small>`}</li>`).join("")}</ul></div>`;
}

/** How hot everything gets on its way from the meal to the clinker. */
function way(now: Case) {
  const stops: [name: string, c: number, cls: string][] = [
    ["Meal", 60, ""],
    ...now.stages_c.map((c, i): [string, number, string] => [String(i + 1), Number(c), "cyclone"]),
    ["Kiln", 1450, ""],
    ["Clinker", Number(now.cooler.clinker_c), ""],
  ];
  return `<figure class="heatway"><ol style="--n:${stops.length}">${stops
    .map(([name, c, cls]) => `<li class="${cls}"><b>${fmt(c)}°</b><i style="height:${((100 * c) / 1450).toFixed(1)}%;background:${glow(c)}"></i><span>${name}</span></li>`)
    .join("")}</ol><figcaption>Degrees Celsius on the way down: the meal, cyclones 1 to ${now.stages_c.length}, the kiln’s burning zone, and the clinker behind the cooler</figcaption></figure>`;
}

const ARGS = ["kiln", "line", "--input", "line.json"];
/** The line as built comes with every answer, so a refusal finds it here. */
let known: Case | undefined;

export default figure<State, Data>({
  state: { stages: "6", fuel: "coal", leak: 0, oxygen: 0, hotter: 0 },
  needs: "kiln line",
  async run(ask, s) {
    const question = { "line.json": input(s) };
    let { data } = await ask(ARGS, question);
    if (!data?.cases && !known) {
      known = (await ask(ARGS, { "line.json": input({ stages: "5", fuel: "coal", leak: 0, oxygen: 0, hotter: 0 }) })).data.cases[0];
      // Asked again, so that the figure shows how this question ended.
      ({ data } = await ask(ARGS, question));
    }
    if (!data?.cases) return { built: known!, now: null };
    known = data.cases[0];
    return { built: data.cases[0], now: data.cases.at(-1) };
  },
  show: {
    leak: (v) => `${v} kg`,
    oxygen: (v) => `${(OXYGEN[0] + v).toFixed(1)}%`,
    hotter: (v) => `${Math.round(CLINKER + v)} °C`,
  },
  say(s, { built, now }) {
    if (!now) return `<b>This line can’t run.</b> With ${(OXYGEN[0] + s.oxygen).toFixed(1)}% oxygen left in the gas, the burners want more air than the cooler blows. Leave less oxygen, or go back to coal.`;
    const gj = `<b>A tonne of clinker takes ${fmt(Number(now.fuel_gj_per_t), 2)} GJ of ${s.fuel === "gas" ? "gas" : "coal"}.</b>`;
    const mj = Number(now.more_than_the_line_mj ?? 0);
    if (!mj) return `${gj} ${fmt((100 * Number(now.heat_out_mj.clinker_making)) / Number(now.heat_in_mj.fuel))}% of that goes into making it, and the rest leaves as hot gas, hot air and warm walls.`;
    const co2 = Number(now.co2_kg.fuel) - Number(built.co2_kg.fuel);
    const year = co2 ? ` In a year with a million tonnes of clinker that comes to about ${fmt(Math.abs(co2) * 1000)} tonnes ${co2 < 0 ? "less" : "more"} CO₂.` : "";
    return `${gj} That’s ${fmt(Math.abs(mj))} MJ ${mj < 0 ? "less" : "more"} than the line as it was built.${year}`;
  },
  view(s, d) {
    const { built, now } = d;
    if (!now) return `<p class="because">The engine refuses it. For a tonne of clinker the cooler of this plant blows 2,353 kg of air, and the burners would need more. Below is the line as it was built.</p><div class="line-heat asleep">${ribbons(built, built)}${way(built)}</div>`;
    const mj = Number(now.more_than_the_line_mj ?? 0);
    const [co2, was] = [now, built].map((c) => Number(c.co2_kg.stone) + Number(c.co2_kg.fuel));
    return `${reads([
      ["Fuel for a tonne of clinker", `${fmt(Number(now.fuel_gj_per_t), 2)} GJ`, mj ? `${fmt(Math.abs(mj))} MJ ${mj < 0 ? "less" : "more"} than as built` : "as built", mj < 0 ? "go" : mj > 0 ? "hold" : undefined],
      [s.fuel === "gas" ? "Gas burned" : "Coal burned", `${fmt(kilos(now))} kg`, `${fmt(kilos(built))} kg of coal as built`],
      ["CO₂ for a tonne of clinker", `${fmt(co2!)} kg`, `${now.co2_kg.stone} of them out of the stone`, co2! < was! ? "go" : co2! > was! ? "hold" : undefined],
      ["Gas leaving the tower", `${now.exhaust.c}\u202f°C`, `${built.exhaust.c}\u202f°C as built`],
    ])}<div class="line-heat">${ribbons(now, built)}${way(now)}</div>`;
  },
  shot: (s) => ({ args: ARGS, files: { "line.json": input(s) } }),
});
