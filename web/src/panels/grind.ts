/** The panel of `mill hours`: a cement mill, its silo and two days of the power market. */
import { choose, figure, slide, toggle } from "../parts";
import { POWER, PRICES, RATE, spoken, START, HOLDS } from "../scenarios/grind";

export default () =>
  figure({
    name: "grind",
    across: true,
    todo: "Pick two days and see when the mill runs",
    controls: `${choose("day", "The first of the two days", Object.keys(PRICES).map((d): [string, string] => [d, spoken(d)]), "2026-04-21")}${slide("grind", "drawn", "Cement going out", 30, 130, 10)}${slide("grind", "now", "In the silo at the start", 2000, 5500, 500)}${toggle("repair", "Repairs on day two, 8 AM to 4 PM", false)}`,
    note: `The mill is made up: ${RATE} tons an hour, ${POWER.toLocaleString("en-US")} kW, $${START} a start and a silo for ${HOLDS.toLocaleString("en-US")} tons. The prices are wholesale, for the energy alone, and a plant’s bill has more on it.`,
    sources:
      "Day-ahead prices for Southern California Edison’s area in 2026: California ISO, Open Access Same-Time Information System, which endorses nothing here. The plan costs the least of all patterns of whole hours that never overfill the silo. What is left in the silo at the end counts at the price of an hour the mill would have needed anyway.",
  });
