/** The panel of `twin shock`: a state that takes more or less cement, or a kiln that stops. */
import { asCompiled } from "../data";
import { originName, stateName } from "../names";
import { choose, figure, pickOne, slide, when } from "../parts";

type Pair = [value: string, text: string];

export default () => {
  const table = asCompiled("archive/twin/shock.json", "twin shock");
  const byName = (pairs: Pair[]) => pairs.toSorted((a, b) => a[1].localeCompare(b[1]));
  const states = byName([...new Set<string>(table.areas.map((a: any) => a.state))].map((code): Pair => [code, stateName(code)]));
  const districts = byName(table.origins.filter((o: any) => o.kilns).map((o: any): Pair => [o.name, `${originName(o.name)} · ${o.kilns} kilns`]));
  // Six months from any of these end within the twelve.
  const starts = (table.year as string[]).slice(0, 7).map((m, i): Pair => [String(i), new Date(`${m}-15T00:00:00Z`).toLocaleString("en-US", { month: "long", year: "numeric", timeZone: "UTC" })]);
  const { from_2016: missed, months } = table.checks.demand;
  return figure({
    name: "shock",
    todo: "Press the map, or pick from the list",
    controls: `${choose("view", "What changes", [["demand", "Demand"], ["kiln", "A kiln stops"]], "demand")}${when(
      "shock",
      "view=demand",
      `${pickOne("shock", "state", "State", states)}${slide("shock", "change", "It takes", -40, 40, 1)}`,
    )}${when(
      "shock",
      "view=kiln",
      `${pickOne("shock", "district", "District", districts)}${choose("stop", "How many stop", [["one", "One kiln"], ["half", "Half"], ["all", "All"]], "one")}${pickOne("shock", "start", "From", starts)}${slide("shock", "months", "For", 1, 6, 1)}`,
    )}`,
    note: `This changes twelve months that happened. Each dot is a cement plant, and a line is as wide as what a district sends more or less. On ${months} months that this map had not seen, it missed a district’s shipments by ${Number(missed.map).toFixed(1)}% on average, and last year’s number missed them by ${Number(missed.year_before).toFixed(1)}%.`,
    sources: "Who supplies a state is worked out from distance and everybody’s totals. A stopped kiln counts as an equal share of what its district made. U.S. Geological Survey, Mineral Industry Surveys and Minerals Yearbook; Mine Safety and Health Administration; U.S. Census Bureau. Computed from their data by this project.",
  });
};
