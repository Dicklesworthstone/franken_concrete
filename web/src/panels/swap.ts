/** The panel of `mix change`: fly ash in place of cement, and what brings the strength back. */
import { figure, pickOne, slide } from "../parts";
import { TESTED } from "../scenarios/swap";

export default () =>
  figure({
    name: "swap",
    todo: "Drag across the chart: the share of ash, and the strength you need",
    controls: `${pickOne("swap", "mix", "The mix you tested", TESTED.map((t): [string, string] => [t.id, t.name]))}${slide("swap", "ash", "Cement swapped for ash", 12, 30, 1)}${slide("swap", "water", "Water", -30, 20, 5)}${slide("swap", "need", "Strength your tests must average", 4000, 6000, 100)}`,
    note: "Class F ash, 28 days, the same stone and sand. The mixes from Louisiana and Wisconsin come from reports of their transportation departments, whose laboratories cast them again with ash and changed nothing else.",
    sources: "The rule was worked out here from strengths published by I-C. Yeh and by the studies that M. Ünverdi collected, and tried on US reports and on concretes by B. Baten and others, © Meta Platforms, Inc. and affiliates. None of them has reviewed it.",
  });
