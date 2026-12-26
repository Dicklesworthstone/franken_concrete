import { choose, machineLab, slide, toggle, when } from "../parts";

export default () =>
  machineLab({
    name: "crossing",
    todo: "Send a loaded mixer over a bridge of 1883",
    controls: `${choose("view", "Look at", [["bridge", "Bridge"], ["truck", "Truck"], ["truss", "Truss"], ["walk", "Sidewalk"]], "bridge")}${slide("crossing", "yards", "Concrete aboard", 0, 11, 0.5)}${slide("crossing", "mph", "Speed", 5, 40, 5)}${slide("crossing", "scale", "Bending drawn", 1, 200, 1)}${when("crossing", "view=bridge|truck|walk", choose("lane", "Northbound lane", [["right", "Right"], ["left", "Left"], ["old", "Two-way"]], "right"))}${toggle("two", "Two mixers meet", false)}${when("crossing", "view=bridge|truck|walk", toggle("colors", "Color the steel by its load", false))}`,
    note: "Bridge under its own weight, its natural frequencies and its motion: FrankenSim’s frame and modal solvers. Truck on its springs: FrankenSim’s multibody solver.",
    sources:
      "Trusses: Gustav Lindenthal’s own paper on the bridge, in HAER PA-2. Damping: EN 1991-2. Buildings: USA Structures by Oak Ridge National Laboratory and FEMA, CC BY 4.0. Their heights, and the ground: USGS. Their windows, stonework and roof equipment are ours. Roads and streets: PennDOT and US Census.",
    alt: "A concrete mixer on the blue lens-shaped trusses of the Smithfield Street Bridge, with downtown Pittsburgh behind it.",
  });
