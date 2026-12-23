import { DAWN, DUSK } from "../scenarios/fleet";
import { choose, lab, slide, toggle } from "../parts";

export default () =>
  lab({
    name: "fleet",
    todo: "Pick who runs the day, and watch the trucks",
    controls: `${choose("by", "Who dispatches", [["rolling", "Looks ahead"], ["nearest", "Nearest truck"]], "rolling")}${choose("look", "Look at", [["city", "City"], ["plant", "Plant"], ["truck", "Truck"]], "city")}${slide("fleet", "at", "Time", DAWN, DUSK, 1)}${slide("fleet", "day", "Day", 1, 40, 1)}<div class="toggles">${toggle("play", "Let the clock run", true)}</div>`,
    source:
      "The city is real: every street in the county, the hills and the trees, and seven ready-mix plants where EPA’s Facility Registry has them. Orders go to neighborhoods where homes were built since 2020. The orders, trucks, traffic and times are simulated, from a seed that you can play again. Concrete sells at $185 a yard and takes $112 of materials, a truck costs $78 an hour and a waiting crew $600. Hills are drawn four times as high as they are, and trucks and plants larger than life. U.S. Census Bureau, TIGER/Line 2025, 2020 Census and American Community Survey 2020–2024; EPA Facility Registry Service; USGS 3D Elevation Program; USDA Forest Service, NLCD tree canopy.",
    alt: "San Antonio from the air on an October morning, with its freeways, hills and lakes. Mixer trucks trail amber light on their way from seven batch plants to building sites, and blue light on their way back.",
  });
