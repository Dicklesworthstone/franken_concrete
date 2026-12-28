/** The panel of `kiln clinker`: steel slag in the feed of a kiln, and the CO2 that never forms. */
import { MIXES } from "../figures/slagfeed";
import { choose, figure, slide } from "../parts";

export default () =>
  figure({
    name: "slagfeed",
    across: true,
    todo: "Trade some of the limestone for slag",
    controls: `${choose("slag", "Slag for a tonne of clinker", [["0", "No slag"], ["50", "50 kg slag"], ["100", "100 kg slag"]], "100")}${slide("slagfeed", "year", "Clinker the kiln makes in a year", 0.5, 2.5, 0.1)}`,
    note: `The clinker stays much the same: without slag ${Math.round(MIXES[0].c3s)}% of it is alite, the part that gives concrete its early strength, and with 100 kg of slag ${Math.round(MIXES[100].c3s)}%. Lime that didn’t come with the slag counts as limestone. The fuel’s own CO₂ comes on top.`,
    sources:
      "The three feeds, their clinkers and the slag’s analysis are those worked out in US patent 5,421,880, “Method and apparatus for using steel slag in cement clinker production” (Texas Industries, 1995). The CO₂ follows Equation H-3 of EPA’s reporting rule, 40 CFR 98.83.",
  });
