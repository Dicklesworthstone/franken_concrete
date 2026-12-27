/** The panel of `load adjust`: how much water a load may still get at the site. */
import { LOAD, TURNS } from "../figures/hose";
import { choose, figure, slide, toggle } from "../parts";

export default () =>
  figure({
    name: "hose",
    across: true,
    todo: "Open the hose, then make the sand wetter",
    controls: `${slide("hose", "ask", "Water the crew asks for", 5, 40, 5)}${slide("hose", "sand", "What the sand really holds", 0, 2, 0.5)}${choose("out", "Already out of the truck", [["0", "Full load"], ["0.25", "¼ yard out, for the slump test"], ["1", "1 yard out"]], "0")}<div class="toggles">${toggle("probe", "Plant measures the sand first", false)}</div>`,
    note: `The load is ours: ten yards with ${LOAD.cement / LOAD.yards} lb of cement and ash in each, batched at ${LOAD.batched} so that some water can be added at the site. The order allows ${LOAD.most}, water until about a quarter yard is out, and wants ${TURNS} turns of the drum after every pull.`,
    sources:
      "The rules, and an inch of slump for a gallon a yard, are from the National Ready Mixed Concrete Association’s CIP 26, “Jobsite Addition of Water” (2014). Put to work by this project, and not reviewed by the association.",
  });
