/** The panel of `twin energy`: what the kilns burned, and what another fuel would have changed. */
import { asCompiled } from "../data";
import { FUELS } from "../figures/fuel";
import { figure, pickOne, slide } from "../parts";

export default () => {
  const { carbon, credit } = asCompiled("archive/twin/energy.json", "twin energy");
  const fuels = FUELS.map(([key, name]): [string, string] => [key, name]);
  return figure({
    name: "fuel",
    todo: "Drag to a year, then swap one fuel for another",
    controls: `${slide("fuel", "year", "Year", Number(carbon[0].year), Number(carbon.at(-1).year), 1)}${pickOne("fuel", "old", "Take out", fuels)}${pickOne("fuel", "new", "Burn instead", fuels)}${slide("fuel", "part", "Part of its heat", 0, 100, 5)}`,
    note: "Wastes and oil differ, so the CO₂ of the fuel is a range, and the chart takes the middle of their heat. A swap keeps the heat the same.",
    sources: `A swap’s heat is counted by the higher heating value. Gas loses more of its heat with the water in the flue gas, so a kiln would need 4 to 6% more of it than this says. ${credit}.`,
  });
};
