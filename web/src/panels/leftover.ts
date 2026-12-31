/** The panel of `recon margin`: three loads, and what is left of each bill. */
import { choose, figure, slide } from "../parts";
import { BELOW, EXTRAS, FREE, MATERIALS, PRICE, TRUCK, WAITING } from "../scenarios/leftover";

export default () =>
  figure({
    name: "leftover",
    across: true,
    todo: "Compare by the hour, then move the charge",
    controls: `${choose("by", "Compare them by", [["yard", "The cubic yard"], ["hour", "The hour of the truck"]], "yard")}${slide("leftover", "short", `Charge for each yard under ${BELOW}`, 0, 100, 5)}${slide("leftover", "stays", "The small load’s time at the site", 30, 120, 5)}`,
    note: `The loads, prices and costs are an example. Every yard sells at $${PRICE} and takes $${MATERIALS} of materials, and a truck with its driver costs $${TRUCK} an hour. The small load’s contract also charges $${EXTRAS} for fuel and disposal, and $${WAITING} an hour once the truck has waited ${FREE} minutes. The plant, the office and the owners are still to be paid from what is left.`,
  });
