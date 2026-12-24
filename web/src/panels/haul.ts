import type { Table } from "../client/labs/haul-plan";
import { asCompiled, knows } from "../data";
import { originName } from "../figures/haul";
import { choose, lab, pickOne, when } from "../parts";

const haul: Table = asCompiled("archive/twin/haul.json", "twin haul");
/** Whether the engine knows the waybills yet. */
const rides = knows.has("twin rail");
const PLAN = "Each light is 1,000 tonnes, and all fly at one speed, so more lights in the air means a longer haul. Distances are straight lines.";
const PLANNED =
  "The engine works the plan out from what each district’s plants shipped, what came in through each customs district and what each state took, January to August 2026. Each state’s cement is spread over its counties by the people living there. When one closes, every other port lands the same share more. U.S. Geological Survey, Mineral Industry Surveys and Minerals Yearbook; Mine Safety and Health Administration; U.S. Census Bureau.";
const REST = " Computed from their data by this project. Relief: NOAA, drawn 25 times as high as it is. Water: Natural Earth.";
const RODE = "Each train is 2,500 tonnes, about 26 cars, and runs the shortest way over the main lines between the cities that two regions are called by. The Surface Transportation Board names a region only where at least three stations share the traffic, so the map shows the part of the cement that can be followed.";
const RIDDEN =
  "A line is as wide as what it carried. Surface Transportation Board, Public Use Waybill Sample; Federal Railroad Administration, North American Rail Network. Cities: Natural Earth.";

/** The districts and then the ports, the largest first. */
const listed = (kind: string, note: string) =>
  haul.origins
    .filter((o) => o.kind === kind)
    .toSorted((a, b) => Number(b.tons) - Number(a.tons))
    .map((o) => [o.name, `${originName(o.name)}${note} · ${(Number(o.tons) / 1e6).toFixed(2)} Mt`]);

export default () =>
  lab({
    name: "haul",
    todo: rides ? [["look=country|close", "Close a plant district or a port"], ["look=rail", "Follow the trains"]] : "Close a plant district or a port",
    controls: `${when("haul", "look=country|close", pickOne("haul", "without", "What closes", { all: "Nothing: everything is open", ...Object.fromEntries([...listed("plants", ""), ...listed("port", "")]) }))}${choose("look", "Look at", [["country", "Country"], ["close", "Close up"], ...(rides ? [["rail", "By rail"] as [string, string]] : [])], "country")}${rides ? when("haul", "look=rail", choose("year", "Year", ["2021", "2022", "2023", "2024"].map((y) => [y, y]), "2024")) : ""}`,
    note: rides ? [["look=country|close", PLAN], ["look=rail", RODE]] : PLAN,
    sources: rides ? [["look=country|close", PLANNED + REST], ["look=rail", RIDDEN + REST]] : PLANNED + REST,
    alt: "The United States at dusk in relief. Threads of light run from 94 cement plants and 34 ports to every county, warm from the plants and blue from the ports.",
  });
