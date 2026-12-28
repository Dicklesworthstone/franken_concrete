/** The panel of `twin owners`: who had which cement plant at the end of a year. */
import { FIRST, LAST } from "../figures/owners";
import { figure, slide } from "../parts";

export default () =>
  figure({
    name: "owners",
    across: true,
    todo: "Go back in time, and pick a company",
    controls: slide("owners", "year", "Year", FIRST, LAST, 1),
    note: "Each square is a plant, whatever its size. Companies go by the last name on file, so the Holcim of 1994 is there under the name it has now, and a plant with two owners counts for both. In the chart it is half a plant for each. A move is told for the year in which the new owner is first on file at the year’s end.",
    sources:
      "Mine Safety and Health Administration, Controller/Operator History and Mines, file of December 26, 2026, held against 75 sales that the U.S. Geological Survey tells of in its Minerals Yearbook and Mineral Commodity Summaries. In 101 of 146 changes of owner the two dates lie within 31 days of each other, in 131 within a year, and 8 never came to MSHA’s file. So a year is a good guide, and a day only sometimes.",
  });
