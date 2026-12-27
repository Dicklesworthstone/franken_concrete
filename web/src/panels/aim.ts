/** The panel of `quality target`: the average that a mix should aim at, by what real tests did. */
import { FC, PRICES, STRONGER, YARDS } from "../figures/aim";
import { figure, pickOne, slide } from "../parts";

export default () =>
  figure({
    name: "aim",
    todo: "Drag your aim, then set what one low test costs you",
    controls: `${slide("aim", "sd", "Scatter of your last 30 tests", 500, 900, 50)}${slide("aim", "over", "Your aim", 0, 1400, 50)}${pickOne("aim", "price", "One low test costs", PRICES.map((p): [string, string] => [p, `$${Number(p).toLocaleString("en-US")}`]))}`,
    note: `For ${FC.toLocaleString("en-US")} psi concrete with a test every ${YARDS} yd³, where 100 psi more cost $${STRONGER} a yard. A job here is 30 tests, and a single test is low when it comes out more than 500 psi under the specified strength. Your contract’s own rule stays the floor, whatever a low test costs.`,
    sources:
      "The shares come from 36,031 tests of 3,437 mixes on Tennessee’s public roads and bridges, 2018 to 2024: Tennessee Department of Transportation, Division of Materials and Tests, weekly cylinder break results, as kept by the Internet Archive; the state endorses nothing here. Each is a count of what the 30 tests after a record of 30 did, on 196 jobs, nearly all of them with 3,000 psi concrete. Your plant can do better or worse.",
  });
