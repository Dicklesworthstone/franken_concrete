import type { Table } from "../client/labs/haul-plan";
import { asCompiled, knows } from "../data";
import { originName, port, site, stateName } from "../names";
import { choose, lab, pickOne, slide, when } from "../parts";

const haul: Table = asCompiled("archive/twin/haul.json", "twin haul");
/** Whether the engine knows the waybills yet. */
const rides = knows.has("twin rail");
const PLAN = "Each light is 1,000 tonnes, and all fly at one speed, so more lights in the air means a longer haul. Distances are straight lines.";
const PLANNED =
  "The engine works the plan out from what each district’s plants shipped, what came in through each customs district and what each state took, January to August 2026. Each state’s cement is spread over its counties by the people living there. When one closes, every other port lands the same share more. U.S. Geological Survey, Mineral Industry Surveys and Minerals Yearbook; Mine Safety and Health Administration; U.S. Census Bureau.";
const REST = " Computed from their data by this project. Relief: NOAA, drawn 25 times as high as it is. Colors of the land: NASA Earth Observatory, Blue Marble Next Generation, July 2004. Water: Natural Earth.";
const RODE = "Each train is 2,500 tonnes, about 26 cars, and runs the shortest way over the main lines between the cities that two regions are called by. The Surface Transportation Board names a region only where at least three stations share the traffic, so the map shows the part of the cement that can be followed.";
const RIDDEN =
  "A line is as wide as what it carried. Surface Transportation Board, Public Use Waybill Sample; Federal Railroad Administration, North American Rail Network. Cities: Natural Earth.";

/** Whether it knows what it costs to bring cement somewhere. */
const prices = knows.has("twin route");
const COST = "Trucks and barges have the rates that USDA collects for grain, and trains those of the waybills for cement. What a terminal charges is seldom published, so you set it. This is what the way costs, without the price of the cement.";
const COSTED =
  "Rates of the year chosen, a metric ton. The engine adds up the cheapest way by truck alone, or by barge or train to one of 268 terminals and on by truck. Roads, rivers and tracks were measured on federal maps. Barges and trains are drawn on theirs, and trucks to a county as arcs. Between two counties the colour is blended. Each state’s cement is spread over its counties by the people living there. U.S. Department of Agriculture, Agricultural Marketing Service; Surface Transportation Board; U.S. Department of Transportation, Bureau of Transportation Statistics, with the Federal Railroad Administration, the Federal Highway Administration and the U.S. Army Corps of Engineers; U.S. Geological Survey; Mine Safety and Health Administration; U.S. Environmental Protection Agency; U.S. Census Bureau.";

/** The plants and then the ports, by name. */
const places = (): [string, string][] => {
  const { origins } = asCompiled("archive/twin/route.json", "twin route");
  const named = (kind: string) =>
    origins
      .filter((o: any) => o.kind === kind)
      .map((o: any) => [o.id, (kind === "port" ? port : site)(o.name, o.state)])
      .toSorted((a: string[], b: string[]) => a[1]!.localeCompare(b[1]!));
  return [["any", "Whichever is the cheapest"], ...named("plant"), ...named("port")];
};
/** The counties that use the most. Any other is a press on the map away. */
const counties = (): [string, string][] => {
  const { counties } = asCompiled("archive/twin/route.json", "twin route");
  const most = counties.toSorted((a: string[], b: string[]) => Number(b[3]) - Number(a[3])).slice(0, 60);
  return [["all", "The whole country"], ...most.map(([code, state, name]: string[]) => [code, `${name}, ${stateName(state!)}`]).toSorted((a: string[], b: string[]) => a[1]!.localeCompare(b[1]!))];
};

/** The districts and then the ports, the largest first. */
const listed = (kind: string, note: string) =>
  haul.origins
    .filter((o) => o.kind === kind)
    .toSorted((a, b) => Number(b.tons) - Number(a.tons))
    .map((o) => [o.name, `${originName(o.name)}${note} · ${(Number(o.tons) / 1e6).toFixed(2)} Mt`]);

/** One text for all views, or one for each that this engine has. */
const each = (plan: string, cost: string, rail: string): string | [string, string][] =>
  prices || rides ? [["look=country|close", plan], ...(prices ? [["look=cost", cost] as [string, string]] : []), ...(rides ? [["look=rail", rail] as [string, string]] : [])] : plan;

export default () =>
  lab({
    name: "haul",
    todo: each("Close a plant district or a port", "Press a plant, a port or any county", "Follow the trains"),
    controls: `${choose("look", "Look at", [["country", "Country"], ["close", "Close up"], ...(prices ? [["cost", "Cost"] as [string, string]] : []), ...(rides ? [["rail", "By rail"] as [string, string]] : [])], "country")}${when("haul", "look=country|close", pickOne("haul", "without", "What closes", { all: "Nothing: everything is open", ...Object.fromEntries([...listed("plants", ""), ...listed("port", "")]) }))}${
      prices ? when("haul", "look=cost", `${pickOne("haul", "from", "From", places())}${pickOne("haul", "to", "To", counties())}`) : ""
    }${
      prices || rides ? when("haul", [prices && "cost", rides && "rail"].filter(Boolean).join("|").replace(/^/, "look="), choose("year", "Year", ["2021", "2022", "2023", "2024"].map((y) => [y, y]), "2024")) : ""
    }${prices ? when("haul", "look=cost", `${slide("haul", "fee", "Terminals charge", 0, 30, 1)}${slide("haul", "truck", "Trucks cost", 50, 200, 10)}`) : ""}`,
    note: each(PLAN, COST, RODE),
    sources: each(PLANNED + REST, COSTED + REST, RIDDEN + REST),
    alt: "The United States at dusk in relief. Threads of light run from 94 cement plants and 34 ports to every county, warm from the plants and blue from the ports.",
  });
