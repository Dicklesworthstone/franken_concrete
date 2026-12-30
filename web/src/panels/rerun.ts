/** The panel of `twin run`: the country's cement for two years, from any January since 2006 or from now. */
import { asCompiled } from "../data";
import { areaName } from "../figures/rerun";
import { figure, pickOne, slide } from "../parts";

type Pair = [value: string, text: string];

export default () => {
  const table = asCompiled("archive/twin/run.json", "twin run");
  const known: Record<string, string> = { "2008": "the crash", "2020": "the pandemic" };
  // The last start is the one after all months on record.
  const years = (table.starts as { month: string }[]).slice(0, -1).map((s) => s.month.slice(0, 4)).toReversed();
  const starts: Pair[] = [["", "Now"], ...years.map((y): Pair => [y, `Jan ${y}${known[y] ? `, ${known[y]}` : ""}`])];
  const areas: Pair[] = [["", "The whole country"], ...(table.areas as string[]).map((a): Pair => [a, areaName(a)]).toSorted((a, b) => a[1].localeCompare(b[1]))];
  const { kilns, imports } = table.checks.off;
  return figure({
    name: "rerun",
    todo: "Pick a start, change the demand, then drag through the months",
    controls: `${pickOne("rerun", "start", "Start", starts)}${slide("rerun", "change", "Cement wanted", -40, 15, 5)}${pickOne("rerun", "area", "Who wants it", areas)}${slide("rerun", "at", "Month", 0, 23, 1)}`,
    note: `Each dot is a cement plant, and a state is brighter the busier its district is. A run knows the months before its start, and after that only what the areas want. Over the first year of ${table.checks.runs.length} past runs it was ${kilns.this[0][0]}% off on what US kilns ship and ${imports.this[0][0]}% on imports, on average.`,
    sources: `The past runs were compared with USGS’s own counts. Moving everybody along with the nation’s demand is ${kilns.in_step[0][0]}% and ${imports.in_step[0][0]}% off. ${table.credit}.`,
  });
};
