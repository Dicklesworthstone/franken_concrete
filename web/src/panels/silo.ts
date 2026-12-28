/** The panel of `ledger audit`: a month of cement at one plant, against the count in the silo. */
import { PRICE } from "../figures/silo";
import { choose, figure, slide, toggle, when } from "../parts";
import { CAME, CARRIED } from "../scenarios/silo";

export default () =>
  figure({
    name: "silo",
    across: true,
    todo: "Let something go wrong at the plant",
    controls: `${choose("cause", "What really happened", [["none", "Nothing"], ["scale", "Scale reads light"], ["short", "A short delivery"], ["gauge", "Gauge misread"]], "scale")}${when("silo", "cause=scale|short|gauge", slide("silo", "tons", "How far off", 0.5, 5, 0.5))}${toggle("round", "Books post whole tons", true)}`,
    note: `The month is made up: ${CAME} tankers of cement in, ${CARRIED} loads of 10 cubic yards out, at 564 lb a yard. We took $${PRICE} for a ton of cement. When something is off, the answer asks for a separate measurement, such as the scale against test weights.`,
  });
