/**
 * Four weeks of cement at one plant, as the input `fconc ledger audit` takes: what the silo held, what the delivery tickets
 * say came in, what the scale says was batched, and what the silo held at the end. Something may have gone wrong on the
 * way. The books don't know what, only the figure does.
 */
import type { Ask } from "../figures/lib";

export type Cause = "none" | "scale" | "short" | "gauge";
export interface State {
  cause: Cause;
  /** How far off, in tons: every week for a scale, once for a delivery or a reading of the gauge. */
  tons: number;
  /** Whether the books post each day in whole tons. */
  round: boolean;
}
export interface Week {
  opening: number;
  tickets: number[];
  /** What each day's batches took by the scale, to the pound. */
  batched: number[];
  closing: number;
}

/** Pounds. */
export const TON = 2000;
/** Truckloads batched on each day, and how far their cement was from 564 lb for each of 10 cubic yards, all together. */
const LOADS = [[24, 27, 25, 28, 21], [26, 24, 29, 25, 22], [23, 28, 27, 24, 25], [27, 25, 26, 29, 20]];
const ODD = [[-212, 345, 118, -87, 401], [260, -154, 73, 392, -318], [187, -266, 431, 95, -41], [-377, 208, 164, -129, 286]];
/** Truckloads in the month. */
export const CARRIED = LOADS.flat().reduce((a, b) => a + b, 0);
/** Tankers a week. A truck scale reads in steps of 20 lb. */
const TANKERS = [14, 13, 14, 13];
export const CAME = TANKERS.reduce((a, b) => a + b, 0);
const TICKETS = [52_840, 53_060, 52_520, 52_980, 53_300, 52_660, 52_900, 53_140, 52_420];
/** In the silo when the month begins. */
const START = 144_300;
/** The week with the short delivery, and the one after which the gauge is misread. */
export const [SHORT, MISREAD] = [2, 1];
/** SHA-256 of the line "A made-up month at one plant, for franken-concrete.com". */
const EVIDENCE = "91926147886700a3aa0675f148ada37299096fce5ecfd39e838a0e7fdbdd60fb";

const sum = (list: number[]) => list.reduce((a, b) => a + b, 0);

/** The month as the plant's people wrote it down. */
export function month({ cause, tons }: State): Week[] {
  const off = tons * TON;
  let [held, read, ticket] = [START, START, 0];
  return LOADS.map((loads, w) => {
    const opening = read;
    const tickets = Array.from({ length: TANKERS[w]! }, () => TICKETS[ticket++ % TICKETS.length]!);
    const batched = loads.map((n, d) => n * 5640 + ODD[w]![d]!);
    held += sum(tickets) - sum(batched) - (cause === "scale" || (cause === "short" && w === SHORT) ? off : 0);
    read = held + (cause === "gauge" && w === MISREAD ? off : 0);
    return { opening, tickets, batched, closing: read };
  });
}

/** To the nearest ton, and halves to the even one, as the engine checks it. */
export function posted(pounds: number) {
  const [low, rest] = [Math.floor(pounds / TON), pounds % TON];
  return (low + Number(rest > TON / 2 || (rest === TON / 2 && low % 2 === 1))) * TON;
}
const day = (w: number, d: number) => `week ${w + 1}, day ${d + 1}`;
const raw = (value: number) => ({ raw: String(value) });

export function input(s: State) {
  const weeks = month(s);
  return {
    schema: "fconc.conservation.scenario.v1",
    species: [],
    reactions: [],
    opening: [],
    transitions: [],
    quantizations: s.round
      ? weeks.flatMap(({ batched }, w) =>
          batched.map((exact, d) => ({ operation: day(w, d), cause: EVIDENCE, unit: "lb", input: String(exact), quantum: String(TON), output: String(posted(exact)), residual: String(posted(exact) - exact) })),
        )
      : [],
    observations: weeks.map(({ opening, tickets, batched, closing }, w) => ({
      id: `week ${w + 1}`,
      support: "cement silo 1",
      unit: "lb",
      evidence: EVIDENCE,
      opening: raw(opening),
      inputs: tickets.map(raw),
      outputs: batched.map((exact, d) => (s.round ? { ...raw(posted(exact)), quantization: day(w, d) } : raw(exact))),
      closing: raw(closing),
    })),
  };
}

export const args = ["ledger", "audit", "--input", "month.json"];

export interface Data {
  /** For each week, in tons: what doesn't add up, how much of that is rounding, and what is left. More than zero is missing. */
  weeks: { off: number; rounding: number; missing: number; cause: string }[];
}
type Ratio = { numerator: string; denominator: string };
const tons = (v: Ratio) => Number(v.numerator) / Number(v.denominator) / TON;

export async function count(ask: Ask, s: State): Promise<Data> {
  const { data } = await ask(args, { "month.json": JSON.stringify(input(s), null, 2) });
  return {
    weeks: data.observations.map((o: any) => ({ off: tons(o.raw_residual), rounding: tons(o.quantization_contribution), missing: tons(o.physical_residual), cause: o.attribution.status })),
  };
}
