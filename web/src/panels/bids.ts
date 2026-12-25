/** The panel of `twin bids`: what jobs of your size went for. */
import { ITEMS } from "../figures/bids";
import { figure, pickOne, slide } from "../parts";

export default () =>
  figure({
    name: "bids",
    todo: "Pick what you’re building, then set the size",
    controls: `${pickOne("bids", "item", "What you’re building", ITEMS.map(([code, name]): [string, string] => [code, name]))}${slide("bids", "size", "Concrete in the job", 0, 45, 1)}`,
    note: "Winning bids for concrete in place on California’s state highways, in the dollars of their day. A price pays for forms, placing, finishing and the contractor’s margin along with the concrete, and the quantity is what the agency expected. The bids in color are for half to twice your size, and the shading holds the middle half of them. California Department of Transportation, Contract Cost Data.",
  });
