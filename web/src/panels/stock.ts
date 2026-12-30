/** The panel of `twin stock`: stop kilns in a district, and see how long its cement lasts. */
import { asCompiled } from "../data";
import { districts } from "../districts";
import { originName } from "../names";
import { figure, pickOne, slide } from "../parts";

export default () => {
  const { credit } = asCompiled("archive/twin/stock.json", "twin stock");
  return figure({
    name: "stock",
    todo: "Pick a district and stop some kilns. Press a silo to stop them in its month",
    controls: `${pickOne("stock", "district", "District", districts.map(([name]): [string, string] => [name, originName(name)]).toSorted((a, b) => a[1].localeCompare(b[1])))}${slide("stock", "kilns", "Kilns stopped", 0, 6, 1)}${slide("stock", "from", "From", 1, 12, 1)}${slide("stock", "months", "For", 1, 12, 1)}`,
    note: "The stock is cement at plants and terminals and clinker waiting to be ground, imported cement included, in days of what the district ships. USGS counts it at the end of each year, and the months between are worked out.",
    sources: `The months between two counts follow from the clinker made and the cement shipped. Each kiln counts as an equal share, and every delivery stays as it was. After real stops, about half of the lost cement showed up as fewer deliveries. ${credit}.`,
  });
};
