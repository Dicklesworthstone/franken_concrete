/**
 * Placing concrete on the deck of a building going up. The boom's bounce, the pressure behind the concrete, and
 * the swing of the crane's load come from the physics. The rest is arithmetic on the sizes of the pump and the deck.
 */
import { fmt } from "../figures/lib";
import { FRAME, POUR } from "../models/building-size";
import { CRANE_MASS } from "../models/crane-size";
import { CELL, STROKE } from "../models/pump-size";
import { facts, gauges, headline, machine, type Gauge } from "./lib";

export type View = "site" | "deck" | "pump" | "crane";
export interface State {
  view: View;
  /** Strokes of the pump in a minute. */
  strokes: number;
  /** Inches. */
  slump: number;
  /** Miles an hour. */
  wind: number;
  load: "bucket" | "rebar";
  /** Where the hook is sent: up to the core or the deck, or down to the yard. */
  hook: "up" | "down";
  /** Percent of the deck's concrete that is in place. */
  poured: number;
}
/** What the stage reports, in SI units. */
export interface Now {
  boom?: { flow: number; pressure: number; /** How far the tip has gone up and down in the last seconds. */ bounce?: number; hertz: number };
  crane?: { pull: number; /** The widest swing of the last seconds. */ swing: number; /** Height of the hook over the street. */ height: number; period: number; reach: number };
}

export const YARD3 = 0.764554858;
export const INCH = 0.0254;
export const MPH = 0.44704;
const FT = 0.3048;
const PSI = 6894.757;
const LB = 4.4482216;
/** The crane keeps working up to this wind, 72 km/h, m/s: EN 14439, the standard on its data sheet. */
const GALE = 20;
/** Two falls carry the load, so the rope pulls with half the most they may lift. */
const PULL = ((CRANE_MASS.maxLoad + CRANE_MASS.hook) * 9.80665) / 2;
const SLAB = FRAME.slab;
export const DECK_YARDS = POUR.volume / YARD3;
const yardsAnHour = (strokes: number) => (strokes * STROKE * 60) / YARD3;

const whole = (v: number, unit: string, to = 1) => `${fmt(Math.round(v / to) * to)} ${unit}`;

export default machine<State, Now>({
  state: { view: "site", strokes: 11, slump: 5, wind: 12, load: "bucket", hook: "up", poured: 62 },
  show: {
    strokes: (v) => `${v} a minute`,
    slump: (v) => `${v} in`,
    wind: (v) => `${v} mph`,
    poured: (v) => `${fmt((v / 100) * DECK_YARDS)} of ${fmt(DECK_YARDS)} yd`,
  },
  say(s) {
    if (s.view === "deck")
      return s.poured >= 100
        ? `<b>The deck is full.</b> The last strip is struck off, and the bull float is right behind it.`
        : `<b>${fmt((1 - s.poured / 100) * DECK_YARDS)} yards to go on this deck.</b> One person steers the hose, and the rest finish right behind it. Pump in the boom’s own rhythm and its tip starts to bounce.`;
    if (s.view === "pump") return `<b>Two rams take turns.</b> While one pushes, the other fills from the hopper, and the S-tube swings across to join whichever is full.`;
    if (s.view === "crane")
      return s.load === "bucket"
        ? `<b>A yard at a time for the core.</b> The crane flies a bucket to the wall forms while the pump looks after the deck. Send the hook and watch the load settle.`
        : `<b>Sixty bars in one pick.</b> The bundle is 20 feet long, so the wind turns it as well as pushing it.`;
    if (s.poured >= 100) return `<b>${fmt(DECK_YARDS)} yards placed, 45 feet up.</b> The deck is full. Press it to send the hose back to an earlier strip.`;
    return `<b>${fmt(yardsAnHour(s.strokes))} yards an hour, 45 feet up.</b> The pump’s boom feeds the deck and the tower crane feeds the core. Press the deck to send the hose there.`;
  },
  view(s, now) {
    const { boom, crane } = now ?? {};
    // The pump stops when the deck is full.
    const full = s.poured >= 100;
    const rate = full ? 0 : yardsAnHour(s.strokes);
    const inches = boom?.bounce === undefined ? undefined : boom.bounce / INCH;
    const placed: Gauge = { name: "On the deck", value: `${fmt((s.poured / 100) * DECK_YARDS)} yd`, at: s.poured / 100 };
    const pressure: Gauge = { name: "Line pressure", value: boom && whole(boom.pressure / PSI, "psi", 10), at: boom && boom.pressure / (CELL.pressure * 1e5) };
    // Where it turns red is ours: with a yard of it and more, the hose drags along whoever holds it.
    const bounce: Gauge = { name: "Boom tip bounces", value: inches === undefined ? undefined : `${inches.toFixed(1)} in`, at: inches === undefined ? undefined : inches / 48, bad: (inches ?? 0) > 36 };
    const swing: Gauge = { name: "Load swings", value: crane && `${(crane.swing / FT).toFixed(1)} ft`, at: crane && crane.swing / FT / 10, bad: !!crane && crane.swing / FT > 8 };
    const pull: Gauge = { name: "Pull in the rope", value: crane && whole(crane.pull / LB, "lb", 10), at: crane && crane.pull / PULL };
    const wind: Gauge = { name: "Wind", value: `${s.wind} mph`, at: (s.wind * MPH) / GALE, bad: s.wind * MPH > GALE };
    if (s.view === "deck")
      return `${headline(fmt(rate), "yards an hour<br>out of the hose")}${gauges([placed, bounce, { name: "Concrete in the line", value: boom && `${(boom.flow / FT).toFixed(1)} ft/s`, at: boom && boom.flow / 4 }, { name: "Boom’s own rhythm", value: boom && `${fmt(boom.hertz * 60)} a minute` }])}${facts([["Deck done in", full ? "0 min" : `${fmt((((1 - s.poured / 100) * DECK_YARDS) / rate) * 60)} min`], ["Slab", `${(SLAB / INCH).toFixed(1)} in`]])}`;
    if (s.view === "pump")
      return `${headline(fmt(rate), `yards an hour,<br>of ${fmt(yardsAnHour(CELL.strokesPerMinute))} it can do`)}${gauges([
        pressure,
        { name: "In the 5 in line", value: boom && `${(boom.flow / FT).toFixed(1)} ft/s`, at: boom && boom.flow / 4 },
      ])}${facts([["One stroke", `${(STROKE / FT ** 3).toFixed(1)} cu ft`], ["Bore and stroke", `${fmt(CELL.bore / INCH)} × ${fmt(CELL.stroke / INCH)} in`]])}`;
    if (s.view === "crane") {
      const about: [string, string | undefined][] = [["One swing takes", crane && `${crane.period.toFixed(1)} s`]];
      if (s.load === "rebar") about.push(["Steel bars", whole(CRANE_MASS.rebar * 2.20462262, "lb", 10)]);
      return `${headline(crane && fmt(Math.round(crane.pull / LB / 10) * 10), "lb of pull<br>in the rope")}${gauges([swing, { name: "Hook", value: crane && `${fmt(crane.height / FT)} ft up`, at: crane && crane.height / 32 }, { name: "Out on the jib", value: crane && `${fmt(crane.reach / FT)} ft`, at: crane && crane.reach / 50 }, wind])}${facts(about)}`;
    }
    return `${headline(fmt(rate), "yards an hour<br>onto the deck")}${gauges([placed, pressure, bounce, swing, pull])}`;
  },
});
