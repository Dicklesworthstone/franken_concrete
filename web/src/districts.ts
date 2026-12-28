/** The map of the 18 districts that USGS counts cement kilns in, for the figures that draw on it. */
import regions from "../data/regions.json";

export const { wide, tall, states, districts, people } = regions as unknown as {
  wide: number;
  tall: number;
  /** A state's code, the number of its district or -1, and its outline. Texas is there twice. */
  states: [code: string, district: number, path: string][];
  /** The middle of each district's mills, in the engine's order. */
  districts: [name: string, x: number, y: number][];
  mills: [x: number, y: number][];
  people: Record<string, [x: number, y: number]>;
};
/** Every mill as a point that a round pen makes a dot of. */
export const mills = (regions.mills as [number, number][]).map(([x, y]) => `M${x} ${y}h0`).join("");

/**
 * A place on this map, or nothing where the map has no land, as in Puerto Rico. It is the conic projection that
 * `data/make.py` drew the states with, and its corner is the one that puts every mill where it is above.
 */
export function onMap(latitude: number, longitude: number): [x: number, y: number] | undefined {
  const rad = Math.PI / 180;
  const n = (Math.sin(29.5 * rad) + Math.sin(45.5 * rad)) / 2;
  const c = Math.cos(29.5 * rad) ** 2 + 2 * n * Math.sin(29.5 * rad);
  const from = (deg: number) => Math.sqrt(c - 2 * n * Math.sin(deg * rad)) / n;
  const turn = n * (longitude + 96) * rad;
  const [x, y] = [593.527 + (6371 / 4) * from(latitude) * Math.sin(turn), 800.418 - (6371 / 4) * (from(23) - from(latitude) * Math.cos(turn))];
  return x > 0 && x < wide && y > 0 && y < tall ? [x, y] : undefined;
}

/** Which labels stand clear of those before them, where a pixel is `scale` of the map's units. */
export function clear<T extends { x: number; y: number }>(labels: T[], scale: number) {
  const kept: T[] = [];
  for (const l of labels) if (!kept.some((k) => Math.abs(k.x - l.x) < 56 * scale && Math.abs(k.y - l.y) < 23 * scale)) kept.push(l);
  return kept;
}
