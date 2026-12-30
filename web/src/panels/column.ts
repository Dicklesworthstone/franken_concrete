import { choose, cures, machineLab, slide, toggle, when } from "../parts";
import { CHANGES } from "../scenarios/column";

export default () =>
  machineLab({
    name: "column",
    todo: "Cut a bridge column open while it hardens",
    controls: `${choose("view", "Look at", [["cut", "Inside"], ["whole", "Column"], ["today", "Today"]], "cut")}${when("column", "view=cut", choose("tint", "Color by", [["heat", "Heat"], ["strength", "Strength"]], "heat"))}${when("column", "view=cut|whole", `${slide("column", "hour", "Hours since the pour", 0, 126, 1)}${cures ? slide("column", "placed", "Concrete as placed", ...CHANGES.placed, 1) + slide("column", "warmer", "Air that week", ...CHANGES.warmer, 5) : ""}${toggle("play", "Run the clock", true)}`)}`,
    note: "FrankenSim solved the heat equation across the column on 2,400 tetrahedra, a step every 15 minutes, with its mix, its steel forms and the weather of that week. The dots are the thermometers that were cast in. At the hottest they read 152 °F in the middle, where FrankenSim has 135.",
    sources:
      "Column, mix, weather, thermometers and the lab’s cylinders: the University of Texas at Austin, “ConcreteWorks Implementation: Final Report”, FHWA/TX-12/5-4563-01-1, read off its curves. FrankenSim solved the plain rectangle, 11 ft 10 in by 7 ft 6 in, without the shallow recess in each wide face, and the colors run smoothly between its answers six hours apart. Strength: the lab’s cylinders at each place’s own age by temperature. Ground, bridges, buildings, trees and lighting masts: USGS laser survey of 2017. Ground from the air: USDA, 2010, with what lay under the bridges filled in from beside them. The decks’ joints, and where traffic has darkened each lane: the state’s photographs of 2020 and 2021, from the Texas Geographic Information Office. Ours: the size of the bars and ties, the ribs and platform of the forms, the crew, the traffic, the species of the trees, and beams and piers that the survey couldn’t see. The sun stands where it stood at 3 p.m. on December 21, 2010.",
    alt: "A bridge column between the two halves of Interstate 35 in Austin, sawn off 75 feet up. The cut glows orange in the middle and violet at the faces, steel bars stand out of it, yellow steel forms wrap it, and traffic passes on both sides under a curved ramp.",
  });
