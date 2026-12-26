import { choose, lab, slide } from "../parts";

export default () =>
  lab({
    name: "bridges",
    todo: "Load the truck, or press a bridge",
    controls: `${slide("bridges", "yards", "Concrete aboard", 0, 11, 0.5)}${choose("by", "Hold the truck to", [["daily", "Everyday"], ["most", "Absolute most"]], "daily")}`,
    note: "The everyday rating is the load a bridge can carry for as long as it stands, and it is usually stricter than the posted sign. The truck is 30,000 lb empty and 4,000 lb a yard.",
    sources:
      "Ratings, ages and traffic: Federal Highway Administration, National Bridge Inventory. Where the bridges stand, and the state’s roads: PennDOT, matched by structure number; 4 of the 204 have no entry there and stand where the federal inventory puts them. Buildings: USA Structures by Oak Ridge National Laboratory and FEMA, CC BY 4.0. Their heights, and the ground: USGS. Their windows, stonework and roof equipment are ours. Rivers and streets: US Census. Trees: US Forest Service.",
    alt: "The middle of Pittsburgh near sunset in 3D, with its rivers, hills, streets and buildings from the public record. Bridges rated below the loaded truck are red, with a shaft of light over each. A pressed bridge is seen from beside it, with a concrete mixer on its main span.",
  });
