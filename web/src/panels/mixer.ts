import { choose, machineLab, slide, toggle, when } from "../parts";

export default () =>
  machineLab({
    name: "mixer",
    todo: "Open the drum, then take it for a drive",
    controls: `${choose("view", "Look at", [["work", "Plant"], ["drum", "Drum"], ["gears", "Gearbox"], ["road", "Road"]], "work")}${slide("mixer", "yards", "Concrete aboard", 3, 11, 0.5)}${when("mixer", "view=work|drum", slide("mixer", "slump", "Slump", 2, 8, 1))}${when("mixer", "view=work|drum|gears", slide("mixer", "rpm", "Drum speed", 2, 18, 1))}${when("mixer", "view=gears", toggle("slow", "Slowed down 20 times", true))}${when("mixer", "view=road", `${slide("mixer", "mph", "Road speed", 5, 65, 5)}${choose("surface", "Road", [["highway", "New highway"], ["county", "County road"], ["gravel", "Gravel"]], "county")}${slide("mixer", "bump", "Bump", 1, 4, 0.5)}<button type="button" class="throw" data-key="thrown">Send a bump</button>${toggle("third", "Third axle down", true)}`)}`,
    note: "Truck on its springs: FrankenSim’s multibody solver. Concrete in the drum: FrankenSim’s lattice solver on one cut through the load, drawn along the fins.",
    sources:
      "Drum: 497 cu ft, McNeilus. Gearbox: ZF Ecomix II, 62,000 N·m. Engine: 425 hp, Kenworth. 70 to 100 turns to mix: ACI. Axle limits: 23 U.S.C. 127, with FHWA’s bridge formula. Roads: ISO 8608.",
    alt: "A loaded concrete mixer in front of a ready-mix plant at golden hour.",
  });
