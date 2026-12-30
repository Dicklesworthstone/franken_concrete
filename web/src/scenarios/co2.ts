/**
 * A year of a dry kiln, from `fixtures/kiln_carbon/average_dry_kiln.json`: a million short tons of clinker, burned with
 * what US dry kilns burned for a ton in 2023. The reader changes the fuel, the heat and the clinker in the cement.
 */
import year from "../../../fixtures/kiln_carbon/average_dry_kiln.json";

export interface State {
  /** Percent of the heat from coal and coke that gas gives instead. */
  gas: number;
  /** Million Btu for a short ton of clinker. */
  heat: number;
  /** Percent of the cement that is clinker. */
  clinker: number;
}
/** What the file comes to, rounded to the steps of the sliders. There the engine gets the file as it stands. */
export const FILED: State = { gas: 0, heat: 3.65, clinker: 91 };

const kiln = year.kilns[0]!;
const made = kiln.clinker.reduce((sum, m) => sum + Number(m.short_tons), 0);
export const SOLID = ["Bituminous", "Petroleum Coke"];
export const GAS = "Natural gas";
/** Million Btu in a unit of a fuel, higher heating value: 40 CFR 98, table C-1. The engine takes the same. */
const HEAT: Record<string, number> = { Bituminous: 24.93, "Petroleum Coke": 30, [GAS]: 0.001026 };

export function files(s: State) {
  const share = s.heat / FILED.heat;
  const solid = kiln.fuels.filter((f) => SOLID.includes(f.fuel)).reduce((sum, f) => sum + Number(f.amount) * HEAT[f.fuel]!, 0);
  const amount = (f: { fuel: string; amount: string }) => {
    const filed = Number(f.amount);
    const left = SOLID.includes(f.fuel) ? filed * (1 - s.gas / 100) : f.fuel === GAS ? filed + (solid * s.gas) / 100 / HEAT[GAS]! : filed;
    return left * share;
  };
  const fuels = kiln.fuels.map((f) => ({ ...f, amount: share === 1 && !s.gas ? f.amount : amount(f).toFixed(0) })).filter((f) => f.amount !== "0");
  const cement = s.clinker === FILED.clinker ? year.cement_short_tons : ((made / s.clinker) * 100).toFixed(0);
  return { "plant.json": { ...year, cement_short_tons: cement, kilns: [{ ...kiln, fuels }] } };
}
export const args = ["kiln", "carbon", "--input", "plant.json"];
