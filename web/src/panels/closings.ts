/** The panel of `twin closings`: which fly ash goes away near a city, and when. */
import { asCompiled } from "../data";
import { CITIES } from "../figures/closings";
import { choose, figure, pickOne, slide } from "../parts";

export default () => {
  const { edition } = asCompiled("archive/twin/closings.json", "twin closings");
  const listed = new Date(`${edition}T00:00:00Z`).toLocaleString("en-US", { month: "long", year: "numeric", timeZone: "UTC" });
  return figure({
    name: "closings",
    todo: "Pick a city, then move the year",
    controls: `${pickOne("closings", "near", "Near", CITIES.map(([code, city]): [string, string] => [code, city]))}${slide("closings", "km", "Within", 100, 1000, 50)}${slide("closings", "year", "Look ahead to the", 2025, 2030, 1)}${choose("plans", "Which closings count", [["filed", "Filed"], ["announced", "Announced too"]], "filed")}${slide("closings", "late", "The plans come", 0, 5, 1)}`,
    note: "A disc is a coal plant that sold fly ash in 2025, as large as what it sold for any use. A plant’s ash is shared out among its units by size, and a unit that goes on is taken to sell as much as before.",
    sources: `Filed closings are those in EPA’s list of ${listed}; the announced ones come from its list of June 2024. EIA doesn’t say which class an ash has. Short tons, and distances in a straight line. U.S. Environmental Protection Agency; U.S. Energy Information Administration, Form EIA-923.`,
  });
};
