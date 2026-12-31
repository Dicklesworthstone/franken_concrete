/** The panel of `mill bill`: a cement mill on a tariff that charges for the highest load of each month. */
import { DAYS } from "../figures/tariff";
import { choose, figure } from "../parts";
import { POWER } from "../scenarios/tariff";

export default () =>
  figure({
    name: "tariff",
    across: true,
    todo: "Pick a way to run the mill",
    controls: `${choose("busy", "How much of the time the mill has to run", [["60", "Busy 60%"], ["75", "75%"], ["90", "90%"]], "75")}${choose("holds", "Days of sales that fit into the silo", [["1", "Silo for 1 day"], ["3", "3 days"]], "3")}${choose("day", "The working day of the month that the rule is for", Object.entries(DAYS).map(([v, text]): [string, string] => [v, v === "first_day" ? "First day" : text]), "first_day")}`,
    note: `The tariff is a real one, the City of Riverside’s for large customers from January 2027. The mill of ${POWER.toLocaleString("en-US")} kW is an example. An hour with an empty silo is taken to cost $10,000, and taxes and fixed fees come on top.`,
    sources:
      "City of Riverside, California: Schedule TOU, Large General and Industrial Service, at high voltage, rates from January 1, 2027, adopted on September 19, 2023. A start of the mill costs $200, and it breaks down once in 100 hours of running, for six hours on average. The engine works back from the last hour of the year over every content of the silo, running or standing, and every set of charges paid in the month, so each sum is the exact average over all breakdowns. A charge counts for the whole power of the mill from its first hour in a period, and the plant’s other load is taken as even. What the silo has gained or lost by the end of the year counts at the cheapest price. One year takes the engine several seconds, so the six years here were worked out when this site was built.",
  });
