/** The panel of `kiln carbon`: a plant's CO2 by EPA's rule, and what moves it. */
import { figure, slide } from "../parts";
import { FILED } from "../scenarios/co2";

export default () =>
  figure({
    name: "co2",
    todo: "Change the fuel, the heat and the cement",
    controls: `${slide("co2", "gas", "Gas in place of coal and coke", 0, 100, 10)}${slide("co2", "heat", "Kiln heat", 2.75, 6, 0.05)}${slide("co2", "clinker", "Clinker in the cement", 60, 95, 1)}`,
    note: `The kiln makes a million short tons of clinker a year with ${FILED.heat} million Btu for each, from the fuels that US dry kilns burned in 2023. Its lime and its raw material are assumed. One fuel takes another’s place at equal heat, and power, quarry and trucks aren’t counted.`,
    sources:
      "The sums are those of EPA’s Greenhouse Gas Reporting Program for cement, 40 CFR 98, edition of July 2025: the lime and magnesia in the clinker, 0.2% organic carbon in the raw material, and the heat and carbon of each fuel from the rule’s own tables, by higher heating value. CO₂ from the biomass in tires and waste is told apart, as the rule has it, and isn’t in the numbers here. The plants are those of U.S. Cement Industry Carbon Intensities (2019), EPA 430-F-21-004. The fuels are from the U.S. Geological Survey’s Minerals Yearbook. Nothing here is a report to EPA or the footprint of a product.",
  });
