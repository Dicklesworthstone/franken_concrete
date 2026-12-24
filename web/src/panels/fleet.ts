import { DAWN, DUSK } from "../scenarios/fleet";
import { choose, lab, slide, toggle } from "../parts";

export default () =>
  lab({
    name: "fleet",
    todo: "Pick who runs the day, and watch the trucks",
    controls: `${choose("by", "Who dispatches", [["punctual", "Looks ahead"], ["nearest", "Nearest truck"]], "punctual")}${choose("look", "Look at", [["city", "City"], ["plant", "Plant"], ["truck", "Truck"]], "city")}${slide("fleet", "at", "Time", DAWN, DUSK, 1)}${slide("fleet", "day", "Day", 1, 40, 1)}<div class="toggles">${toggle("play", "Let the clock run", true)}</div>`,
    note: "The city is real: every street in the county, and seven ready-mix plants where EPA’s Facility Registry has them. The orders, trucks, traffic and times are simulated at example prices, from a seed that you can play again.",
    sources:
      "Go to a plant or ride along with a truck, and what stands round you is at true size: the half mile round each plant from laser surveys, and along the streets the surveyed ground, freeways and overpasses at the heights a laser survey measured, buildings on their federal outlines, and trees where aerial photographs show them. Orders go to neighborhoods where homes were built since 2020. Concrete sells at $185 a yard and takes $112 of materials, a truck costs $78 an hour and a waiting crew $600. On the map, hills stand four times as high as they are and trucks are drawn larger than life. The plants’ equipment, the piers and rails of the bridges, the species of the trees, the shapes of the houses’ roofs and the way each site is set up are our choice. U.S. Census Bureau, TIGER/Line 2025, 2020 Census and American Community Survey 2020–2024; EPA Facility Registry Service; USGS 3D Elevation Program; USGS, USDA, The National Map: Orthoimagery; Oak Ridge National Laboratory and FEMA, USA Structures.",
    alt: "San Antonio from the air on an October morning, with its freeways, hills and lakes. Mixer trucks trail amber light on their way from seven batch plants to building sites, and blue light on their way back.",
  });
