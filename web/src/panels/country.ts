import country from "../../data/country.json";
import { called } from "../figures/country";
import { choose, lab, pickOne, slide, toggle } from "../parts";
import type { Plant } from "../records";

/** By state, then town. */
const plants = (country.plants as Plant[]).toSorted((a, b) => a[1].localeCompare(b[1]) || a[0].localeCompare(b[0]));

export default () =>
  lab({
    name: "country",
    todo: "Fly to a plant",
    controls: `${choose("look", "Look at", [["country", "Whole country"], ["plant", "This plant"]], "country")}${pickOne("country", "plant", "Plant", Object.fromEntries(plants.map((p) => [called(p), `${p[1]} · ${p[0]}`])))}${slide("country", "gas", "CO₂ per tonne of clinker, at least", 51, 95, 1)}<div class="toggles">${toggle("terminals", "Cement terminals", false)}${toggle("ash", "Fly ash", false)}${toggle("yards", "Ready-mix yards", false)}</div>`,
    note: "Worked out by the engine from two federal tables for 2023: the clinker of each district and the CO₂ of each plant. The rock alone gives off about 0.51 t of CO₂ a tonne, and the fuel adds the rest.",
    sources:
      "Clinker: USGS Minerals Yearbook 2023, table 5. CO₂: EPA Greenhouse Gas Reporting Program 2023, subpart H. Plants stand where EPA’s Facility Registry Service has them, and three that have closed where its greenhouse gas program does. Terminals, an incomplete list: EPA Facility Registry Service, and Tennessee Department of Transportation (https://www.tn.gov/tdot.html) for its own entries; neither endorses it. Fly ash: EIA form 923, 2025. Ready-mix yards: places in EPA’s Facility Registry Service with a ready-mix permit in force or a report; states pass on their permits unequally, so some are lit more fully than others. Weather: NOAA National Centers for Environmental Information, Global Historical Climatology Network hourly (GHCNh); modified: one reading an hour; NOAA has not reviewed or endorsed this table. Relief: NOAA, drawn 25 times as high as it is, and round one plant with its finest slopes 10 times as steep. Colors of the land: NASA Earth Observatory, Blue Marble Next Generation, July 2004, 500 m to a point round one plant. Water: Natural Earth, and small lakes as the satellite saw them.",
    alt: "The United States at dusk in relief, with 90 cement plants glowing at their true places, each as large as the carbon dioxide it reported. A column over each shows the clinker the records prove it made.",
  });
