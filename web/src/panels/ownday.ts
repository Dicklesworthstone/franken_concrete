/** The panel of `gym day`: a day of one's own, played a hundred times. */
import { choose, figure, slide, toggle } from "../parts";
import { FEWEST, MOST } from "../scenarios/ownday";

export default () =>
  figure({
    name: "ownday",
    across: true,
    todo: "Take trucks away, move the big pour, or shut a plant at ten",
    controls: `${slide("ownday", "trucks", "Mixer trucks", FEWEST, MOST, 1)}${slide("ownday", "start", "Mat at pier 4 begins", 9 * 60, 13 * 60, 60)}<div class="toggles">${toggle("stop", "South plant down 10:00 to 11:30", false)}${toggle("call", "30 yards called in at ten", false)}</div>${choose("by", "How trucks are sent", [["punctual", "Plan ahead"], ["nearest", "First come, first served"]], "punctual")}${choose("sheet", "Rows of the timetable", [["orders", "By order"], ["trucks", "By truck"]], "orders")}`,
    note: "The day starts as an example, with two plants, 12 orders and 582 yards. Press **Get day.json**, type in your own plants, trucks, orders and drive times, and `fconc gym day` plays yours. The dispatcher hears of a stopped plant or a late call only when it happens.",
    sources:
      "Every play draws new times for loading, driving, pouring and washing. How much they vary was measured on real deliveries in Hong Kong and Colombia, and it is the same at every hour, so put the rush hour into your drive times. **Plan ahead** plans the loads of the next hours together before each truck is sent. **First come, first served** sends each order the nearest plant’s next truck. The day is a simulation. In it trucks don’t break down and don’t drive empty from one plant to the other, and drivers’ hours and legal weights have commands of their own, `driver hos` and `load check`.",
  });
