/**
 * `kiln clinker`: the CO2 that the stone gives off per tonne of clinker, with and without steel slag in the feed. The lime
 * in slag went through a furnace before, so it has no carbon left to give.
 */
import { figure, fmt, num, reads, type Ask } from "./lib";

/** Kilograms of slag for every tonne of clinker. */
export type Kg = 0 | 50 | 100;
export interface State {
  /** The slag, as the buttons have it: a choice gives back text. */
  slag: `${Kg}`;
  /** Million tonnes of clinker a year. */
  year: number;
}
export interface Mix {
  /** Percent of the clinker. */
  cao: number;
  mgo: number;
  c3s: number;
  /** Percent of the feed without the slag: its lime, and the limestone in it. */
  lime: number;
  limestone: number;
}
/** US patent 5,421,880, Tables III, IV and V: the feed and the clinker without slag and with 5 and 10% of it. */
export const MIXES: Record<Kg, Mix> = {
  0: { cao: 66.62, mgo: 0.74, c3s: 63.33, lime: 42.86, limestone: 89.67 },
  50: { cao: 66.62, mgo: 1.05, c3s: 63.61, lime: 43.36, limestone: 90.79 },
  100: { cao: 65.69, mgo: 1.35, c3s: 61.39, lime: 43.64, limestone: 91.43 },
};
/** Percent of lime and magnesia in the slag, as those tables have them. */
export const SLAG = { cao: 36.9, mgo: 6.99 };
/** What the slag brings, in percent of the clinker. */
export const brought = (slag: number) => ({ cao: (slag * SLAG.cao) / 1000, mgo: (slag * SLAG.mgo) / 1000 });
/** Kilograms of limestone for a tonne of clinker. */
export const limestone = (slag: Kg) => ((MIXES[slag].cao - brought(slag).cao) / MIXES[slag].lime) * 10 * MIXES[slag].limestone;

const kilograms = (s: State) => Number(s.slag) as Kg;
const args = (slag: Kg, route: "h3" | "carbonate-model") => {
  const [m, b] = [MIXES[slag], brought(slag)];
  const pct = (v: number) => String(Number(v.toFixed(4)));
  return ["kiln", "clinker", "--route", route, "--cao-pct", pct(m.cao), "--cao-residual-pct", "0", "--cao-noncarbonate-pct", pct(b.cao), "--mgo-pct", pct(m.mgo), "--mgo-residual-pct", "0", "--mgo-noncarbonate-pct", pct(b.mgo)];
};

export interface Data {
  /** Kilograms of CO2 out of the stone, and gigajoules to split it, for a tonne of clinker: with this feed, and without slag. */
  co2: number;
  heat: number;
  plain: { co2: number; heat: number };
}
async function burn(ask: Ask, s: State): Promise<Data> {
  const one = async (slag: Kg) => {
    const heat = (await ask(args(slag, "carbonate-model"))).data.result;
    const co2 = (await ask(args(slag, "h3"))).data.result;
    return { co2: 1000 * num(co2.process_factor), heat: num(heat.calcite_reaction_heat) + num(heat.magnesite_reaction_heat) };
  };
  const kg = kilograms(s);
  const plain = await one(0);
  return { ...(kg ? await one(kg) : plain), plain };
}

/** So many kilograms as squares of ten each. A square that is shared shows how much each has of it. */
function squares(parts: [kind: string, kg: number][], total: number) {
  const ends: [string, number][] = [];
  let sum = 0;
  for (const [kind, kg] of parts) ends.push([kind, (sum += kg)]);
  return Array.from({ length: Math.ceil(total / 10 - 1e-9) }, (_, i) => {
    const [from, to] = [i * 10, i * 10 + 10];
    const inside = ends.map(([kind, end], k) => [kind, Math.max(from, k ? ends[k - 1]![1] : 0), Math.min(to, end)] as const).filter(([, a, b]) => b - a > 0.05);
    if (inside.length === 1 && inside[0]![2] - inside[0]![1] > 9.9) return `<i class="${inside[0]![0]}"></i>`;
    return `<i>${inside.map(([kind, a, b]) => `<u class="${kind}" style="width:${((b - a) * 10).toFixed(1)}%"></u>`).join("")}</i>`;
  }).join("");
}
/** Tonnes, to the nearest hundred when they are few and the nearest thousand when they are many. */
const tonnes = (v: number, to: number) => `${fmt(Math.round(v / to) * to)} t`;

export default figure<State, Data>({
  state: { slag: "100", year: 1 },
  needs: "kiln clinker",
  run: burn,
  show: { year: (v) => `${fmt(v, 1)} million t` },
  say(s, d) {
    const kg = kilograms(s);
    if (!kg) return `<b>${fmt(d.co2)} kg of CO₂ from the stone alone.</b> All the lime in this tonne of clinker came as limestone, and gave off 785 grams of CO₂ for each kilogram. Trade some of it for slag.`;
    return `<b>${fmt(d.plain.co2 - d.co2)} kg less CO₂ for every tonne of clinker.</b> ${kg} kg of steel slag bring ${fmt(10 * brought(kg).cao)} kg of lime that has no carbon left, and the stone gives off ${fmt(d.co2)} kg in place of ${fmt(d.plain.co2)}.`;
  },
  view(s, d) {
    const kg = kilograms(s);
    const [stone, slag] = [10 * (MIXES[kg].cao - brought(kg).cao), 10 * brought(kg).cao];
    const less = d.plain.co2 - d.co2;
    const tag = (kind: string, name: string, v: number) => `<li><i class="${kind}"></i>${name}<b>${fmt(v)} kg</b></li>`;
    return `<div class="slagfeed" aria-hidden="true"><div><p class="micro">In a tonne of clinker</p><div class="tens">${squares([["stone", stone], ["slag", slag], ["rest", 1000 - stone - slag]], 1000)}</div><ul>${tag("stone", "Lime from limestone", stone)}${tag("slag", "Lime from slag", slag)}${tag("rest", "Silica, alumina, iron and the rest", 1000 - stone - slag)}</ul></div>
<div><p class="micro">Up the stack, out of the stone</p><div class="tens">${squares([["gas", d.co2], ["spared", less]], d.plain.co2)}</div><ul>${tag("gas", "CO₂", d.co2)}${tag("spared", "CO₂ that never forms", less)}</ul><p class="scale">Each square is 10 kg.</p></div></div>
${reads([
  ["CO₂ from the stone", `${fmt(d.co2)} kg`, kg ? `${fmt((100 * less) / d.plain.co2, 1)}% less than without slag` : "for a tonne of clinker", kg ? "go" : undefined],
  ["In a year", kg ? `${tonnes(less * s.year * 1000, 100)} less` : tonnes(d.co2 * s.year * 1000, 1000), `CO₂ at ${fmt(s.year, 1)} million tonnes of clinker`, kg ? "go" : undefined],
  ["Heat to split the stone", `${fmt(d.heat, 2)} GJ`, kg ? `${fmt(1000 * (d.plain.heat - d.heat))} MJ less for a tonne of clinker` : "for a tonne of clinker"],
  ["Limestone", `${fmt(limestone(kg))} kg`, kg ? `${fmt(limestone(0) - limestone(kg))} kg less for a tonne of clinker` : "for a tonne of clinker"],
])}`;
  },
  shot: (s) => ({ args: args(kilograms(s), "h3") }),
});
