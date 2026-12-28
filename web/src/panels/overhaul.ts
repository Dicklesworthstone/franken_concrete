/** The panel of `kiln year`: which week a cement plant's kiln should stand still. */
import { figure, select, slide } from "../parts";
import { KILN, REGIONS, SOLD } from "../scenarios/overhaul";

export default () =>
  figure({
    name: "overhaul",
    across: true,
    todo: "Turn the overhaul through the year",
    controls: `${slide("overhaul", "week", "The overhaul begins", 0, 51, 1)}${slide("overhaul", "days", "It takes", 14, 42, 7)}${slide("overhaul", "store", "Clinker the store holds", 30, 150, 15)}${select("like", "Sales go with the season of", REGIONS.map((r): [string, string] => [r, r]), "Michigan")}`,
    note: `The plant and its 200 years are made up: a kiln of ${KILN.toLocaleString("en-US")} tons a day, and ${SOLD / 1_000_000} million tons of cement sold a year. Short is what its own stock can’t give, and a plant may buy that in.`,
    sources:
      "The kiln stops as one at Catskill, New York, did from April 2003 to 2008, by its hourly filings to EPA. The seasons, and how far sales miss a plan, come from USGS’s monthly counts of cement shipped to 18 regions. One plant’s sales miss by more, as the output of single plants missed their region’s in reports to EPA, so a plant should lie between the two numbers.",
  });
