/** The panel of `twin price`: what cement sold for at the mill in each district, year by year. */
import { asCompiled } from "../data";
import { districts } from "../districts";
import { originName } from "../names";
import { figure, pickOne, slide } from "../parts";

export default () => {
  const { nation } = asCompiled("archive/twin/price.json", "twin price");
  const [first, last] = [Number(nation[0].year), Number(nation.at(-1).year)];
  return figure({
    name: "price",
    todo: "Press a state, then drag through the years",
    controls: `${pickOne("price", "district", "District", districts.map(([name]): [string, string] => [name, originName(name)]).toSorted((a, b) => a[1].localeCompare(b[1])))}${slide("price", "year", "Year", first, last, 1)}`,
    note: "Each dot is a cement plant, and a state is brighter the dearer its cement is. A price is the mean of what plants and terminals in a district sold in the year, for a metric ton before delivery, imported cement included.",
    sources: "U.S. Geological Survey, Minerals Yearbook, Cement. Computed from its data by this project.",
  });
};
