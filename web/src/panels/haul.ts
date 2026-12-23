import haul from "../../../archive/twin/haul.json";
import { originName } from "../figures/haul";
import { choose, lab, pickOne } from "../parts";

/** The districts and then the ports, the largest first. */
const listed = (kind: string, note: string) =>
  haul.origins
    .filter((o) => o.kind === kind)
    .toSorted((a, b) => Number(b.tons) - Number(a.tons))
    .map((o) => [o.name, `${originName(o.name)}${note} · ${(Number(o.tons) / 1e6).toFixed(2)} Mt`]);

export default () =>
  lab({
    name: "haul",
    todo: "Close a plant district or a port",
    controls: `${pickOne("haul", "without", "What closes", { all: "Nothing: everything is open", ...Object.fromEntries([...listed("plants", ""), ...listed("port", "")]) })}${choose("look", "Look at", [["country", "Whole country"], ["close", "Close to it"]], "country")}`,
    source:
      "Each light is 1,000 tonnes, and all fly at one speed, so more lights in the air means a longer haul. The engine works the plan out from what each district’s plants shipped, what came in through each customs district and what each state took, January to August 2026. Distances are straight lines, and each state’s cement is spread over its counties by the people living there. When one closes, every other port lands the same share more. U.S. Geological Survey, Mineral Industry Surveys and Minerals Yearbook; Mine Safety and Health Administration; U.S. Census Bureau. Computed from their data by this project. Relief: NOAA, drawn 25 times as high as it is. Water: Natural Earth.",
    alt: "The United States at dusk in relief. Threads of light run from 94 cement plants and 34 ports to every county, warm from the plants and blue from the ports.",
  });
