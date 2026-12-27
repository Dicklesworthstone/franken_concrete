/** The panel of `quality investigate`: a low break, followed until its case is closed. */
import { BREAKS, ORDER } from "../figures/cores";
import { choose, figure, slide, toggle, when } from "../parts";

export default () =>
  figure({
    name: "cores",
    across: true,
    todo: "Drill three cores, or try to do without them",
    controls: `${choose("calc", "What the engineer’s calculation says", [["short", "This spot needs the strength"], ["spare", "It has strength to spare"]], "short")}${when("cores", "calc=short", slide("cores", "first", "The first core", 2400, 4400, 50))}${when("cores", "calc=short", slide("cores", "others", "The other two", 2400, 4400, 50))}${when("cores", "calc=short", `<div class="toggles">${toggle("skip", "Skip the cores", false)}${toggle("mended", "The repair is done", false)}</div>`)}`,
    note: `The case is ours: ${ORDER.toLocaleString("en-US")} psi ordered, and two cylinders that broke at ${BREAKS.map((v) => v.toLocaleString("en-US")).join(" and ")}. The findings come from the lab and the engineer, and the engine keeps track of what they call for. Here the engineer asks for a repair whenever the cores miss a rule.`,
    sources:
      "The order of the steps and both rules for cores are those of ACI 318, as the National Ready Mixed Concrete Association gives them in CIP 9, “Low Concrete Cylinder Strength”, and CIP 10, “Strength of In-Place Concrete” (2014). Put to work by this project, and not reviewed by either.",
  });
