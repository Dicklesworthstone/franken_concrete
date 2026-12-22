/** The public records behind the labs. `data/make.py` writes them; the build and the browser each say how to load them. */

export interface Bridge {
  id: string;
  name: string;
  over: string;
  built: number;
  /** Vehicles a day. */
  cars: number;
  /** Operating rating in pounds: the most it may ever carry. */
  most: number;
  /** Inventory rating in pounds: what it can carry every day, for as long as it stands. */
  daily: number;
  posted: number;
  /** Meters. */
  long: number;
  at: [x: number, y: number];
  /** The road over it, as a start and then steps, in meters. */
  deck: number[];
}
export interface City {
  wide: number;
  tall: number;
  cols: number;
  rows: number;
  floor: number;
  /** Heights above the floor, one byte of meters to a cell, from the north-west corner. */
  land: string;
  shut: number;
  water: number[][];
  roads: number[][][];
  /** Height in meters, then the outline. */
  towers: number[][];
  bridges: Bridge[];
}
export type Plant = [city: string, state: string, x: number, y: number, co2: number, district: number];
export type District = [name: string, states: string, plants: number, clinker: number];
export interface Country {
  west: number;
  east: number;
  south: number;
  north: number;
  cols: number;
  rows: number;
  /** 0 outside the country, else 1 plus the height in steps of 14 m. */
  land: string;
  zone: string;
  states: number[][];
  plants: Plant[];
  districts: District[];
}
export interface Tape {
  months: string[];
  series: Record<string, { past: number[]; empirical: number[]; naive?: number[]; values: string[]; sha: string; at: string; month: string; cutoff: string }>;
}
interface Files {
  pittsburgh: City;
  country: Country;
  tape: Tape;
}
export const records: { load: <K extends keyof Files>(name: K) => Promise<Files[K]> } = { load: () => Promise.reject(Error("no records")) };

export const bytes = (text: string) => Uint8Array.from(atob(text), (c) => c.charCodeAt(0));
/** Undoes the start-and-steps form. */
export function points(flat: number[], from = 0): [x: number, y: number][] {
  const out: [number, number][] = [];
  let [x, y] = [0, 0];
  for (let i = from; i < flat.length; i += 2) out.push([(x += flat[i]!), (y += flat[i + 1]!)]);
  return out;
}
