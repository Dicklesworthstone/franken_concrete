/** The panel of `gym fleet`: how many trucks to own. */
import { asCompiled } from "../data";
import { figure, pickOne, slide } from "../parts";

export default () => {
  const table = asCompiled("archive/twin/fleet.json", "gym fleet");
  const areas = (table.seasons as [string, string[]][]).map(([name]): [string, string] => [name, name]).toSorted((a, b) => a[1].localeCompare(b[1]));
  const [from, to] = table.years as [string, string];
  return figure({
    name: "trucks",
    todo: "Pick your area, then set your own volume and costs",
    controls: `${pickOne("trucks", "area", "Where you deliver", areas)}${slide("trucks", "yards", "Average day’s concrete", 600, 1200, 50)}${slide("trucks", "own", "A truck costs a year", 20_000, 80_000, 2500)}${slide("trucks", "hour", "An hour with a driver costs", 50, 100, 1)}`,
    note: `The engine has played ${table.days} days for each fleet, with three plants and made-up orders of the usual US sizes. We priced a waiting crew at $600 an hour and a cold joint at $2,500.`,
    sources: `An area’s seasons are the cement that went there from ${from} to ${to}, by the USGS. The starting costs come from the National Ready Mixed Concrete Association’s survey of 174 producers, and an hour includes fuel, tires and repairs.`,
  });
};
