/** The panel of `yield audit`: why a slab came up short, by what the trucks brought and what the ground took. */
import { POUNDS, SLAB } from "../figures/bare";
import { figure, slide } from "../parts";

export default () =>
  figure({
    name: "bare",
    across: true,
    todo: "Weigh the concrete, then lower the ground under the slab",
    controls: `${slide("bare", "pcf", "What the fresh concrete weighs", 147, 153, 0.5)}${slide("bare", "low", "The ground under the slab", 0, 0.5, 0.125)}`,
    note: `Each truck carries ${POUNDS.toLocaleString("en-US")} lb, batched for ${SLAB.yards} yards. Take the weight of the fresh concrete as the average of samples from three trucks. Less air in the concrete makes it heavier, so the same pounds fill fewer yards.`,
    sources:
      "The load, the average of three trucks and the rule that an eighth of an inch costs a 4-inch slab 3 percent are from the National Ready Mixed Concrete Association’s CIP 8, “Discrepancies in Yield” (2016). The slab is ours. Put to work by this project, and not reviewed by the association.",
  });
