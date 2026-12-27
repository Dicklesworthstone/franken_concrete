/** The panel of `recon run`: the bills of a morning beside its tickets, and what does not fit. */
import { choose, figure } from "../parts";
import { ALL } from "../scenarios/bills";

export default () =>
  figure({
    name: "bills",
    across: true,
    todo: "Press a red or yellow entry to put it right",
    controls: choose("fixed", "The bills", [["", "As they went out"], [ALL, "All put right"]], ""),
    note: "An invented Saturday: the loads, the bills and contract C-14 were made up for this example. Contract C-13 takes its price for concrete from a supplier’s 2015 quotation to the Missouri Department of Transportation. An entry shows where the papers disagree, and your billing desk decides what to charge.",
  });
