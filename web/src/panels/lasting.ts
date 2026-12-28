/** The panel of `kiln stock`: whether a cement plant's stock lasts from today on. */
import { choose, figure, slide, when } from "../parts";
import { CEMENT, CLINKER } from "../scenarios/lasting";

const tons = (v: number) => v.toLocaleString("en-US");

export default () =>
  figure({
    name: "lasting",
    across: true,
    todo: "Send a ship, or let the overhaul run late",
    controls: `${slide("lasting", "ship", "Clinker on the ship", 0, 60, 10)}${when("lasting", "ship=10|20|30|40|50|60", slide("lasting", "week", "It’s unloaded on", 0, 12, 1))}${choose("late", "How long the overhaul takes", [["0", "On time"], ["1", "+1 wk"], ["2", "+2 wk"], ["3", "+3 wk"]], "0")}`,
    note: `The plant is made up. On June 14, 2027 it has ${tons(CLINKER)} tons of clinker and ${tons(CEMENT)} of cement, and it sells about 75,000 tons a month. The engine plays its next 365 days 1,000 times. How often cement runs short is a count of those plays.`,
    sources:
      "The kiln stops as one at Catskill, New York, did from April 2003 to 2008, by its hourly filings to EPA. How far sales miss a plan comes from USGS’s monthly counts of cement shipped to 18 regions; a single plant’s sales miss by more.",
  });
