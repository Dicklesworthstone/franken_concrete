/** The panel of `twin weather`: the hours in which a fresh slab dries too fast. */
import { PLACES } from "../figures/drying";
import { figure, pickOne, slide } from "../parts";

export default () =>
  figure({
    name: "drying",
    todo: "Pick a place and a month, then slide through its days",
    controls: `${pickOne("drying", "place", "Weather at", PLACES)}${slide("drying", "month", "Month", 1, 12, 1)}${slide("drying", "day", "Day", 1, 31, 1)}${slide("drying", "warm", "Concrete at", 60, 100, 5)}`,
    note: "Under 0.1 pounds a square foot in an hour, plastic shrinkage cracks are unlikely, and over 0.2 they are likelier. Hours are standard time, one behind the clock in summer. Sun, shade and rain are not in the record.",
    sources: "The engine works out what fresh concrete loses in an hour from the air’s dew point and wind, by Menzel’s equation. The two limits are the Portland Cement Association’s. NOAA National Centers for Environmental Information, Global Historical Climatology Network hourly, 2023, one reading an hour. NOAA has not reviewed or endorsed this.",
  });
