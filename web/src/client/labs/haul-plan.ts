/**
 * Who supplies each county in the least haul, worked out from the few numbers that `twin haul` prints.
 *
 * For every origin the engine prints its value: the kilometres of haul that one more tonne there would save. In a plan that
 * none beats, a county is supplied only by origins whose distance and value add up to the least. That is the condition in
 * the engine's own proof. Most counties have one such origin. Where several come within the rounding of the printed values,
 * the tonnes that each origin ships settle who brings how much, so what is drawn ships exactly what the engine says.
 */

/** `archive/twin/haul.json`, as far as it is used here. */
export interface Table {
  origins: { name: string; kind: string; tons: string; sites: { id: string | null; name: string | null; at: number[] }[] }[];
  /** State, county, tonnes, and its middle in metres from the earth's centre. */
  places: (string | number)[][];
}
export interface Site {
  /** Its origin, by place in the table. */
  of: number;
  /** The plant's MSHA number. A port has none. */
  id: string;
  name: string;
  at: number[];
}
export const sitesOf = (t: Table): Site[] => t.origins.flatMap((o, of) => o.sites.map((s) => ({ of, id: s.id ?? "", name: s.name ?? o.name, at: s.at })));

export interface Near {
  counties: number;
  origins: number;
  /** Kilometres to each county from each origin's nearest site, straight through the earth as the engine counts them. */
  km: Float32Array;
  /** Which site that is. */
  site: Uint8Array;
}
/** Some 400,000 distances, with a rest now and then. */
export function* nearest(t: Table, sites: Site[]): Generator<void, Near> {
  const n = t.places.length;
  const km = new Float32Array(t.origins.length * n).fill(Infinity);
  const site = new Uint8Array(t.origins.length * n);
  const at = Float64Array.from(t.places.flatMap((p) => p.slice(3) as number[]));
  for (const [k, s] of sites.entries()) {
    const [x, y, z] = s.at as [number, number, number];
    for (let j = 0; j < n; j++) {
      const [a, b, c] = [at[j * 3]! - x, at[j * 3 + 1]! - y, at[j * 3 + 2]! - z];
      const far = Math.sqrt(a * a + b * b + c * c) / 1000;
      const cell = s.of * n + j;
      if (far < km[cell]!) [km[cell], site[cell]] = [far, k];
    }
    if (k % 12 === 0) yield;
  }
  return { counties: n, origins: t.origins.length, km, site };
}

/** Two values, each rounded to a tenth of a kilometre, can set equal sums this far apart. */
const TIE = 0.101;
/** The tonnes that each origin brings to a county, by its place in the table. */
export type Legs = Map<number, number>;
/** The plan. `value` and `ships` are what the engine prints for each origin, undefined for one that is closed. */
export function supply(near: Near, value: (number | undefined)[], ships: (number | undefined)[], takes: number[]): Legs[] {
  const { counties, origins, km } = near;
  const least = new Float64Array(counties).fill(Infinity);
  const first = new Uint8Array(counties);
  for (let i = 0; i < origins; i++) {
    const v = value[i];
    if (v === undefined) continue;
    for (let j = 0; j < counties; j++) {
      const sum = km[i * counties + j]! + v;
      if (sum < least[j]!) [least[j], first[j]] = [sum, i];
    }
  }
  const legs: Legs[] = takes.map((t, j) => new Map([[first[j]!, t]]));
  /** What each origin has been given beyond what it ships. */
  const over = ships.map((s) => -(s ?? 0));
  takes.forEach((t, j) => (over[first[j]!]! += t));
  // The counties that more than one origin can supply at the least sum, and which origins those are.
  const open: [county: number, by: number[]][] = [];
  for (let j = 0; j < counties; j++) {
    const by: number[] = [];
    for (let i = 0; i < origins; i++) if (value[i] !== undefined && km[i * counties + j]! + value[i]! <= least[j]! + TIE) by.push(i);
    if (by.length > 1) open.push([j, by]);
  }
  // Move the surplus along chains of such counties until every origin ships what it should.
  const spare = () => over.findIndex((x) => x > 0.5);
  for (let from = spare(); from >= 0; from = spare()) {
    const came = new Map<number, [from: number, county: number]>([[from, [-1, -1]]]);
    let short = -1;
    for (const a of came.keys()) {
      if (over[a]! < -0.5) {
        short = a;
        break;
      }
      for (const [j, by] of open) if (legs[j]!.get(a)) for (const b of by) if (!came.has(b)) came.set(b, [a, j]);
    }
    // Only a table and an answer that don't belong together end here.
    if (short < 0) break;
    const chain: [from: number, to: number, county: number][] = [];
    for (let b = short; b !== from; ) {
      const [a, j] = came.get(b)!;
      chain.push([a, b, j]);
      b = a;
    }
    const amount = Math.min(over[from]!, -over[short]!, ...chain.map(([a, , j]) => legs[j]!.get(a)!));
    for (const [a, b, j] of chain) {
      const leg = legs[j]!;
      const rest = leg.get(a)! - amount;
      if (rest > 0) leg.set(a, rest);
      else leg.delete(a);
      leg.set(b, (leg.get(b) ?? 0) + amount);
    }
    over[from]! -= amount;
    over[short]! += amount;
  }
  return legs;
}

/** Tonnes to a lot, at most. A county is drawn as one or more, so that several origins can share it. */
const LOT = 25_000;
export interface Lots {
  county: Uint16Array;
  tons: Float32Array;
  /** Where each county's lots begin, and after the last county, where they end. */
  start: Uint16Array;
}
export function lotsOf(takes: number[]): Lots {
  const start = new Uint16Array(takes.length + 1);
  takes.forEach((t, j) => (start[j + 1] = start[j]! + Math.max(1, Math.ceil(t / LOT))));
  const all = start[takes.length]!;
  const [county, tons] = [new Uint16Array(all), new Float32Array(all)];
  takes.forEach((t, j) => {
    county.fill(j, start[j], start[j + 1]);
    tons.fill(t / (start[j + 1]! - start[j]!), start[j], start[j + 1]);
  });
  return { county, tons, start };
}
/** The origin of each lot. A county's lots go to its origins in proportion, in the order of the table. */
export function deal(legs: Legs[], lots: Lots): Uint8Array {
  const out = new Uint8Array(lots.county.length);
  legs.forEach((leg, j) => {
    const [from, to] = [lots.start[j]!, lots.start[j + 1]!];
    if (leg.size === 1 || to - from === 1) {
      // One supplier, or too little to share out: the one that brings the most.
      out.fill([...leg].reduce((a, b) => (b[1] > a[1] ? b : a))[0], from, to);
      return;
    }
    let [k, sum] = [from, 0];
    for (const [i, t] of [...leg].sort((a, b) => a[0] - b[0])) {
      sum += t;
      const end = Math.min(to, from + Math.round(sum / lots.tons[from]!));
      while (k < end) out[k++] = i;
    }
  });
  return out;
}
