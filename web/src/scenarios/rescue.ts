/**
 * The repairs an agent can try on a broken morning: send the footing the long way round, give the two late loads to any
 * truck, and start them a little later. Each one is a whole day for the engine to play and price.
 */
import { loads, play, trucks, type Ask, type Day, type Plan, type Played } from "./day";

/** The bridge on the footing road was posted overnight. */
export const broken: Day = { slow: 0, outage: 0, posted: true, permit: false, driver: false };

export interface Repair {
  plan: Plan;
  /** What the plan changes, in the words a dispatcher would use. */
  moves: string[];
}
const late = (pour: string, id: string) => loads.find((l) => l.pour === pour && l.id === id)!;
const deck = late("tower", "3");
const slab = late("slab", "2");
export const WAITS = [0, 8, 16];

export const repairs: Repair[] = [false, true].flatMap((detour) =>
  WAITS.flatMap((wait) =>
    trucks.flatMap((a) =>
      trucks.map((b) => ({
        plan: { detour, loads: loads.map((l) => (l === deck ? { ...l, truck: a, at: l.at + wait } : l === slab ? { ...l, truck: b, at: l.at + wait } : l)) },
        moves: [
          ...(detour ? ["Send the footing the long way, over the stronger bridge"] : []),
          ...(a === deck.truck ? [] : [`Give the third deck load to Truck ${a.slice(1)}`]),
          ...(b === slab.truck ? [] : [`Give the second slab load to Truck ${b.slice(1)}`]),
          ...(wait ? [`Batch the last two loads ${wait} minutes later`] : []),
        ],
      })),
    ),
  ),
);
export const asBooked = repairs.findIndex((r) => !r.moves.length);

export interface Tried {
  /** Dollars the day loses, or null when the engine turned the plan down before playing it. */
  cost: number | null;
  delivered: number;
  held: number;
  played?: Played;
}
export async function attempt(ask: Ask, repair: Repair, day = broken): Promise<Tried> {
  const played = await play(ask, day, repair.plan).catch(() => null);
  return played ? { cost: played.cost, delivered: played.delivered, held: played.held, played } : { cost: null, delivered: 0, held: 0 };
}
