/** The panel of `twin docks`: a year at one of the docks where cement comes ashore. */
import { DOCKS } from "../figures/docks";
import { figure, pickOne } from "../parts";

export default () =>
  figure({
    name: "docks",
    across: true,
    todo: "Pick a dock and see its year",
    controls: pickOne("docks", "dock", "The dock", DOCKS.map(([id, name, place]): [string, string] => [id, `${place.replace(/^the /, "The ")}: ${name}`])),
    note: "A bar is a ship that surely came for cement, from the hour it made fast to the hour it left. The positions don’t tell what a ship carried, so it counts where the dock takes nothing else, or where the ship called at cement docks on most of its voyage. Barges send no positions. On the map, a large dot had more ships in 2023, and a small one had none that is sure. The names are those in the Corps of Engineers’ list.",
    sources:
      "NOAA Office for Coastal Management, Nationwide Automatic Identification System 2023, marinecadastre.gov: 3,027,580,506 position reports. US Army Corps of Engineers, navigation facilities, whose surveys are mostly undated and some decades old. Tons are from USGS’s Mineral Industry Surveys, Cement, January to December 2023.",
  });
