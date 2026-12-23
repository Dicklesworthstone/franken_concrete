/**
 * One truckload at the batch plant: what goes in, how fast each scale fills and empties, and what every scale and the
 * water meter read at any second.
 *
 * The mix is the one that the page's engine finds for a yard at Missouri prices, the default of the "one yard" figure
 * (src/figures/cubic.ts, 4,500 psi, cement at $149 a ton). Its weights for a cubic yard are written down here.
 *
 * Rates:
 * - Belt: the section of its load (CEMA) times its speed, 2.29 m/s.
 * - Screws: 9 in, 8.2 cu ft an hour for each rpm at a 45% load, 230 rpm.
 *   https://www.kwsmfg.com/engineering-guides/screw-conveyor/screw-conveyor-capacity/
 * - Water: a 3 in meter passes up to 500 gallons a minute (CON-E-CO LO-PRO 12, see plant.ts).
 * - Order: cement ribbons in with the stone, and the last water comes with the last of the stone to wash the fins.
 *   https://onlinemanuals.txdot.gov/TxDOTOnlineManuals/TxDOTManuals/pdm/conc_plant_operation.htm
 *
 * Kilograms, cubic metres, seconds. No three.js, so the page can read it too.
 */
import { DENSITY, DRIVE, FULL_SECTION, PLANT } from "./plant-size";

/** Cubic metres in a cubic yard. */
const YARD = 0.764554858;
/**
 * The engine's mix for one cubic yard, kg. Sand is dry, stone is as it lies in the bin with 1% of water. `water` is all the
 * water that counts, and `stoneFree` is what comes on the stone beyond what soaks into it. Sand soaks up 1.2% of its weight.
 */
export const MIX = { cement: 166.667, ash: 111.111, stone: 787.8, sand: 540.462, water: 125, stoneFree: 3.9, soak: 0.012, dryStone: 780, air: 0.055 } as const;
/** Solid densities the engine works with, kg/m³. */
const SOLID = { cement: 3150, ash: 2400, stone: 2700, sand: 2630, water: 1000 } as const;

const { chargeBelt } = PLANT;
/** Seconds a stone rides from the scale's gate to the truck. */
export const RIDE = (Math.hypot(chargeBelt.head[0] - chargeBelt.tail[0], chargeBelt.head[1] - chargeBelt.tail[1]) - chargeBelt.loadAt) / chargeBelt.speed;
/** How full the belt runs. */
export const BELT_LOAD = 0.92;
const CUFT = 0.0283168;
const SCREW = (8.2 * CUFT * DRIVE.screw.rpm) / 3600;
/** Kilograms a second. */
export const RATE = {
  /** A clamshell gate under the overhead bin. */
  gate: 420,
  belt: FULL_SECTION * chargeBelt.speed * BELT_LOAD * ((DENSITY.stone + DENSITY.sand) / 2),
  cement: SCREW * DENSITY.cementAired,
  /** Fly ash fluffed up in a screw weighs 55 lb a cubic foot. */
  ash: SCREW * 881,
  water: (500 * 3.785411784) / 60,
} as const;

export interface Load {
  /** Cubic yards. */
  yards: number;
  /** Water in the sand, percent of its dry weight. */
  moisture: number;
}
/** Seconds from the last water in one truck to the first stone in the next: one pulls out and another pulls in. */
const CHANGE = 62;
/** From `from` to `to`, seconds after the gate over the belt opens. */
type Span = readonly [from: number, to: number];
export interface Batch extends Load {
  /** What the scales and the meter are set to, kg. */
  stone: number;
  sand: number;
  cement: number;
  ash: number;
  water: number;
  /** Seconds from one truckload to the next. */
  cycle: number;
  /** Into the truck. Water goes in two parts: most of it ahead of the stone, the rest to wash the fins. */
  belt: Span;
  powder: Span;
  head: Span;
  tail: Span;
  /** The last of it is in the truck. */
  done: number;
  /** Onto the scales for the next one. */
  weigh: { stone: Span; sand: Span; cement: Span; ash: Span };
}

/** What goes on each scale and through the meter for a yard, kg. Wet sand weighs more, and the meter gives that much less. */
export function yard(moisture: number) {
  const m = moisture / 100;
  const { cement, ash, stone, sand, water, stoneFree, soak } = MIX;
  return { cement, ash, stone, sand: sand * (1 + m), water: water - stoneFree - sand * (m - soak) };
}
/** Works out a truckload and its timetable. */
export function batchOf({ yards, moisture }: Load): Batch {
  const y = yard(moisture);
  const [stone, sand, cement, ash, water] = [y.stone, y.sand, y.cement, y.ash, y.water].map((kg) => kg * yards) as [number, number, number, number, number];
  const from = (at: number, kg: number, rate: number): Span => [at, at + kg / rate];
  const belt = from(0, stone + sand, RATE.belt);
  const powder: Span = [RIDE + 3, RIDE + belt[1] - 3];
  const head = from(1, water * 0.8, RATE.water);
  const washed = RIDE + belt[1] + 3;
  const tail: Span = [washed - (water * 0.2) / RATE.water, washed];
  const first = from(belt[1] + 2, stone, RATE.gate);
  const second = from(first[1] + 1, sand, RATE.gate);
  const third = from(powder[1] + 2, cement, RATE.cement);
  const fourth = from(third[1] + 1, ash, RATE.ash);
  return { yards, moisture, stone, sand, cement, ash, water, belt, powder, head, tail, done: washed, weigh: { stone: first, sand: second, cement: third, ash: fourth }, cycle: Math.max(fourth[1] + 4, second[1] + 4, washed + CHANGE) };
}

/** What the scales and the meter read, kg, and what is in the truck. */
export interface Reading {
  stone: number;
  sand: number;
  cement: number;
  ash: number;
  water: number;
  /** Concrete in the drum so far, m³, and the load on its springs, kg. */
  volume: number;
  aboard: number;
}
export const share = (s: number, [a, b]: Span) => Math.min(1, Math.max(0, (s - a) / (b - a)));
/** Reads everything `s` seconds after the gate over the belt opened. */
export function read(b: Batch, s: number, into: Reading = { stone: 0, sand: 0, cement: 0, ash: 0, water: 0, volume: 0, aboard: 0 }): Reading {
  const [ran, blew] = [share(s, b.belt), share(s, b.powder)];
  // The stone lies at the bottom of the scale, so it leaves first.
  const left = (1 - ran) * (b.stone + b.sand);
  into.sand = s < b.weigh.stone[0] ? Math.min(b.sand, left) : b.sand * share(s, b.weigh.sand);
  into.stone = s < b.weigh.stone[0] ? left - into.sand : b.stone * share(s, b.weigh.stone);
  into.cement = b.cement * (s < b.weigh.cement[0] ? 1 - blew : share(s, b.weigh.cement));
  into.ash = b.ash * (s < b.weigh.cement[0] ? 1 - blew : share(s, b.weigh.ash));
  const metered = 0.8 * share(s, b.head) + 0.2 * share(s, b.tail);
  // The truck drives off with its load, and the meter goes back to zero for the next.
  const here = s > b.done + EMPTY ? 0 : 1;
  into.water = here * b.water * metered;
  // The belt carries the last `RIDE` seconds of what has left the scale.
  const arrived = share(s - RIDE, b.belt);
  const y = b.yards;
  const solid = (kg: number, density: number) => kg / density;
  into.volume = (here * (y * (solid(MIX.cement, SOLID.cement) + solid(MIX.ash, SOLID.ash)) * blew + y * (solid(MIX.stone - MIX.stoneFree, SOLID.stone) + solid(MIX.sand * (1 + MIX.soak), SOLID.sand)) * arrived + solid(b.water * metered + (y * MIX.water - b.water) * arrived, SOLID.water))) / (1 - MIX.air);
  into.aboard = here * ((b.cement + b.ash) * blew + (b.stone + b.sand) * arrived + b.water * metered);
  return into;
}
/** Seconds after the last water before the truck is gone and the meter is set back. */
const EMPTY = 14;
/** What a load comes to in the drum, m³. */
export const volumeOf = (yards: number) => yards * YARD;

/** The same moment in another batch's timetable: as far through loading, or through weighing. */
export function carry(s: number, from: Batch, to: Batch): number {
  const [a, b] = [[0, from.belt[1], from.done, from.cycle], [0, to.belt[1], to.done, to.cycle]] as const;
  for (let i = 1; i < 4; i++) if (s <= a[i]!) return b[i - 1]! + ((s - a[i - 1]!) / (a[i]! - a[i - 1]!)) * (b[i]! - b[i - 1]!);
  return b[3];
}
