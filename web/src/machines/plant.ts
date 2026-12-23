/**
 * A truckload at the batch plant. What each scale and the meter read comes from the batch's timetable in
 * models/plant-batch.ts, whose mix is the one the page's engine finds for a yard at Missouri prices.
 */
import { fmt } from "../figures/lib";
import { MIX, batchOf } from "../models/plant-batch";
import { facts, gauges, headline, machine, type Gauge } from "./lib";

export type View = "yard" | "scales" | "truck";
export interface State {
  view: View;
  yards: number;
  /** Water in the sand, percent of its dry weight. */
  moisture: number;
  /** Flips every time the reader calls for the next truck. */
  next: boolean;
}
/** What the stage reports. */
export interface Now {
  /** Seconds since the stone started to run, and whether it still runs into the truck. */
  seconds: number;
  loading: boolean;
  /** On the scales and through the meter, kg. */
  aggregate: number;
  powder: number;
  water: number;
  /** In the drum, cubic yards and kg. */
  yards: number;
  aboard: number;
  /** The drum's drive, once its physics runs: torque of the concrete, N·m, and oil pressure, Pa. */
  drum?: { torque: number; pressure: number };
}

/** The drum turns at this while it is charged, rpm. */
export const CHARGING = 14;
const LB = 2.20462262;
const GALLON = 3.785411784;
const PSI = 6894.757;
const pounds = (kg: number, to = 10) => `${fmt(Math.round((kg * LB) / to) * to)} lb`;
const gallons = (kg: number) => `${fmt(Math.round(kg / GALLON))} gal`;
const clock = (s: number) => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, "0")}`;

export default machine<State, Now>({
  state: { view: "yard", yards: 9, moisture: 5, next: false },
  live: "Batching now",
  show: {
    yards: (v) => `${v} cu yd`,
    moisture: (v) => `${v}%`,
  },
  say(s) {
    const b = batchOf(s);
    if (s.view === "scales") {
      const brought = MIX.sand * s.yards * (s.moisture / 100);
      return `<b>Sand at ${s.moisture}% brings ${gallons(brought)} of water with it.</b> So the scale takes ${pounds(brought)} more sand, and the meter holds back what the sand gives up. The concrete stays the same.`;
    }
    if (s.view === "truck") return `<b>Water first, stone and cement together, water last.</b> The drum pulls it all in at ${CHARGING} rpm, and the last fifth of the water washes the fins.`;
    return `<b>${s.yards} yards into the truck in ${clock(b.done)}.</b> The next load goes on the scales while the trucks change places: ${fmt((s.yards * 3600) / b.cycle)} yards an hour.`;
  },
  view(s, now) {
    const b = batchOf(s);
    const [stones, powders] = [b.stone + b.sand, b.cement + b.ash];
    const stone: Gauge = { name: "Stone and sand", value: now && `${pounds(now.aggregate)}`, at: now && now.aggregate / stones, marks: [b.stone / stones] };
    const powder: Gauge = { name: "Cement and fly ash", value: now && `${pounds(now.powder)}`, at: now && now.powder / powders, marks: [b.cement / powders] };
    const water: Gauge = { name: "Water through the meter", value: now && `${gallons(now.water)}`, at: now && now.water / b.water };
    const drum: Gauge = { name: "In the drum", value: now && `${now.yards.toFixed(1)} yd`, at: now && now.yards / s.yards };
    const since = now && clock(now.seconds);
    if (s.view === "scales")
      return `${headline(now && fmt(Math.round((now.aggregate * LB) / 10) * 10), `lb of stone and sand<br>of ${fmt(Math.round((stones * LB) / 10) * 10)}`)}${gauges([stone, powder, water])}${facts([["Stone", pounds(b.stone)], ["Sand", pounds(b.sand)], ["Cement", pounds(b.cement)], ["Fly ash", pounds(b.ash)], ["Water", gallons(b.water)], ["In the sand", gallons(MIX.sand * s.yards * (s.moisture / 100))]])}`;
    if (s.view === "truck")
      return `${headline(now && now.yards.toFixed(1), `yards in the drum<br>of ${s.yards}`)}${gauges([drum, water, { name: "Oil pressure at the drum", value: now?.drum && `${fmt(Math.round(now.drum.pressure / PSI / 10) * 10)} psi`, at: now?.drum && now.drum.pressure / 42e6 }])}${facts([["Aboard", now && pounds(now.aboard, 100)], ["Since the first stone", since]])}`;
    return `${headline(since, now?.loading === false ? "since the first stone<br>next load on the scales" : "since the first stone<br>loading")}${gauges([drum, stone, powder, water])}`;
  },
});
