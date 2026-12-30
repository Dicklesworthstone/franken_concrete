/** The panel of `twin stops`: two kilns by the hour. */
import { choose, figure, slide } from "../parts";

export default () =>
  figure({
    name: "stops",
    todo: "Choose how long a stop has to be, and press a year",
    controls: `${choose("kiln", "Which kiln", [["Catskill", "Catskill"], ["Glens Falls", "Glens Falls"]], "Catskill")}${slide("stops", "hours", "Stops of at least", 1, 336, 1)}`,
    note: "The filings say when no fuel burned and not why, and a kiln that is being heated burns fuel before it makes clinker. Glens Falls is on record in the months from May to September.",
    sources: "Catskill is on record from April 2003 until its kiln closed in October 2010, and Glens Falls from July 2002 to 2018. U.S. Environmental Protection Agency, Clean Air Markets Division and Greenhouse Gas Reporting Program; U.S. Geological Survey, Mineral Industry Surveys. Computed from their data by this project.",
  });
