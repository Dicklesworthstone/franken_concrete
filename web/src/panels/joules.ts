/** The panel of `kiln line`: the heat of a whole kiln line, and what a change to it saves. */
import { choose, figure, slide } from "../parts";

export default () =>
  figure({
    name: "joules",
    across: true,
    todo: "Add a stage, stop a leak, change the fuel",
    controls: `${choose("stages", "Stages of the tower", [["3", "3 stages"], ["4", "4"], ["5", "5"], ["6", "6"]], "6")}${choose("fuel", "Fuel", [["coal", "Coal"], ["gas", "Natural gas"]], "coal")}${slide("joules", "leak", "Air leaking into the tower", 0, 200, 25)}${slide("joules", "oxygen", "Oxygen left in the kiln’s gas", -1, 3, 0.5)}${slide("joules", "hotter", "Clinker behind the cooler", -50, 100, 25)}`,
    note: "The line is a European reference plant for 3,000 tonnes a day, built with five stages. A change leaves the rest as it was: what the walls lose, how well each cyclone catches, how hot the burning zone is.",
    sources:
      "The plant’s settings come from CEMCAP’s report D4.1 (2017), and the heat that each mineral and gas holds from USGS Bulletin 2131 and from Hanein, Glasser and Bannerman (2020). Beside four lines in Europe, Brazil and Ethiopia that others measured or worked out, the fuel comes within 3%. Single flows can be further off: the air from the cooler comes out 100 to 250 °C colder than three of those sources have it. Fuel is counted at its lower heating value, and the natural gas has 49 GJ a tonne.",
  });
