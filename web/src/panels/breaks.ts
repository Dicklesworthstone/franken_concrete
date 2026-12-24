import { existsSync } from "node:fs";
import { join } from "node:path";
import { choose, machineLab, slide, when } from "../parts";

/** The slumping cone is played back from a recorded run of the physics (`bun run physics`). Without the recording the panel leaves it out. */
const slumps = existsSync(join(import.meta.dir, "../../physics/out/slump.bin"));
const views: [string, string][] = [["press", "Press"], ...(slumps ? ([["slump", "Slump"]] as [string, string][]) : []), ["curing", "Curing"], ["room", "The lab"]];

export default () =>
  machineLab({
    name: "breaks",
    todo: "Set the scatter, then break the next three",
    controls: `${choose("view", "Look at", views, "press")}${when("breaks", "view=press|room", `${slide("breaks", "fc", "Specified strength", 3000, 6000, 500)}${slide("breaks", "mean", "Average strength", 3000, 8000, 50)}${slide("breaks", "scatter", "Scatter between tests", 100, 1000, 50)}<button type="button" class="throw" data-key="again">Break the next three</button>`)}${slumps ? when("breaks", "view=slump", `${choose("slump", "Slump", [["4", "4 in"], ["6", "6 in"], ["8", "8 in"]], "4")}<button type="button" class="throw" data-key="again">Lift the cone again</button>`) : ""}`,
    note: "Accepted or not, and the average to aim for: the `fconc` engine, on ACI 318’s two rules.",
    sources:
      "Load: 35 psi a second, as ASTM C39 has it, on a clock 15 times fast. Height lost: ACI 318’s stiffness, 57,000 times the root of the strength. Tests are drawn at random around your settings, and the three cylinders of a test 2.5% apart, inside the 2 to 3% of [NRMCA’s CIP 35](https://www.nrmca.org/wp-content/uploads/2021/01/35pr.pdf)." + (slumps ? " Slump: ASTM C143." : ""),
    alt: "A concrete testing lab: a cylinder in a four-column press behind a yellow guard, its load on the readout beside it.",
  });
