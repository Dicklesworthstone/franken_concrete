/** The panel of `twin cost`: what a yard of concrete and a ton of cement cost to make, state by state. */
import { choose, figure } from "../parts";

export default () =>
  figure({
    name: "dollar",
    across: true,
    todo: "Press a state to set it beside the country",
    controls: `${choose("what", "What is made", [["concrete", "A yard of concrete"], ["cement", "A ton of cement"]], "concrete")}${choose("on", "On the map", [["wage", "Wages"], ["power", "Power"], ["materials", "Materials"], ["pay", "Pay"]], "wage")}`,
    note: "The means of an industry in dollars of 2022, before delivery. The head office, interest, taxes and the owners are still to be paid from what is left over. Census withholds a number where it would show one company’s, and those tiles have a dashed edge.",
    sources: "U.S. Census Bureau, Economic Census 2022; U.S. Geological Survey, Minerals Yearbook, Cement. Computed from their data by this project, and not reviewed by them. A ton of cement has two numbers where Census’s sales and USGS’s price give different ones.",
  });
