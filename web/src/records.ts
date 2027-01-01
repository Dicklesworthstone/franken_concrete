/**
 * The public records behind the labs. `data/make.py` writes the first four; the rest are the project's own archives. The
 * build and the browser each say how to load them.
 */

import type { ColumnRecord } from "./scenarios/column";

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
/** Heights or shares over a rectangle of ground, from its north-west corner, row by row. */
export interface Grid {
  cols: number;
  rows: number;
  /** The first cell, then signed bytes: the step from each cell to the next one east, and down the first column. */
  first: number;
  steps: string;
}
/** Ground above the map's floor, in units of `step` meters. `x` and `y` are its south-west corner. */
export interface Ground extends Grid {
  x: number;
  y: number;
  wide: number;
  tall: number;
  step: number;
}
/**
 * The middle of Pittsburgh, in meters east and north of 40.415° N, 80.045° W. All of it was fetched on December 22, 2026:
 *
 * - Bridges, their ratings, ages and traffic: FHWA National Bridge Inventory, in the public domain.
 *   https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_National_Bridge_Inventory/FeatureServer/0
 * - Where each bridge stands, and the state's roads: PennDOT, "for informational and planning purposes only".
 *   https://gis.penndot.pa.gov/gis/rest/services/opendata/pennsylvaniabridges/MapServer/0 and `roadwaysegments`
 * - Buildings: USA Structures by Oak Ridge National Laboratory and FEMA, CC BY 4.0, which asks for the credit on the page.
 *   https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/USA_Structures_View/FeatureServer/0
 * - Heights of the larger buildings and the setbacks of the towers: USGS 3DEP laser survey of 2019, in the public domain.
 *   https://s3-us-west-2.amazonaws.com/usgs-lidar-public/PA_WesternPA_2_2019/ept.json
 * - Rivers and streets: US Census Bureau, TIGER/Line 2024, in the public domain. https://www2.census.gov/geo/tiger/TIGER2024/
 * - Ground: USGS 3D Elevation Program, in the public domain.
 *   https://elevation.nationalmap.gov/arcgis/rest/services/3DEPElevation/ImageServer
 * - Trees: USDA Forest Service and MRLC, NLCD Tree Canopy Cover 2021, in the public domain. https://www.mrlc.gov/data
 */
export interface City {
  wide: number;
  tall: number;
  /** Meters above the sea where the heights start. */
  floor: number;
  near: Ground;
  /** The country round the map. */
  far: Ground;
  /** Percent of the ground under trees, over the rectangles of `near` and `far`. */
  trees: Grid;
  woods: Grid;
  shut: number;
  water: number[][];
  /** The state's roads between their bridges: feet across, lanes, vehicles a day, then the line. */
  roads: number[][];
  /** Every street, and those roads once more, bridges and all. Road tunnels are left out of both. */
  streets: number[][];
  /** The larger buildings: height in meters, then the outline. A tower on a wider foot has an entry for each, both from the street up. */
  towers: number[][];
  /** The others lie in squares of `tile` meters, row by row from the south-west corner: how many in each square. */
  tile: number;
  counts: string;
  /**
   * Six rows of bytes: east and north in the square in half meters, two sides in quarter meters, the turn of the first
   * from east in 256ths of half a turn, and height in eighths of a meter.
   */
  houses: string;
  bridges: Bridge[];
  /** The bridges that PennDOT has no entry for, by structure number. They stand where the federal inventory puts them. */
  unplaced: string[];
}
/**
 * San Antonio and the country round it, in the metres east and north of 29.45° N, 98.5° W that `gym play --ground
 * san-antonio` counts in. Plants, sites and streets are those of `archive/twin/ground.json`, which names their sources;
 * the rest was fetched on December 23, 2026:
 *
 * - Streets: US Census Bureau, TIGER/Line 2025, in the public domain. https://www2.census.gov/geo/tiger/TIGER2025/ROADS/
 * - Ground: USGS 3D Elevation Program, in the public domain.
 *   https://elevation.nationalmap.gov/arcgis/rest/services/3DEPElevation/ImageServer
 * - The ground from the air, `media/air` and, fetched on December 30, `media/grounds`: USDA National Agriculture Imagery
 *   Program by way of USGS The National Map, in the public domain. https://imagery.nationalmap.gov/arcgis/rest/services/USGSNAIPImagery/ImageServer
 */
export interface Town {
  /** The south-west corner and the size, m. */
  x: number;
  y: number;
  wide: number;
  tall: number;
  /** Metres to a step of `nodes` and `links`. */
  fine: number;
  /** Heights above the sea in steps of 2 m. */
  high: Grid;
  /** How far the photograph round each plant reaches from it, m. */
  near: number;
  /** The ends and crossings of the streets, and the streets between them, as `client/labs/fleet-net.ts` unpacks them. */
  nodes: string;
  links: string;
  /** Where each plant and each site reaches the streets, how far it lies from there, and where it is. */
  plants: [node: number, gap: number, x: number, y: number][];
  homes: [node: number, gap: number, x: number, y: number][];
  /** The street address of each plant, and where the name of each freeway goes. */
  names: string[];
  roads: [name: string, x: number, y: number][];
}
/**
 * The mile round a plant of San Antonio as it was measured from the air, on December 23, 2026 from:
 *
 * - Ground, roofs, what stands on the large ones, trees and bridges: USGS 3D Elevation Program, laser survey of central Texas
 *   of 2017, in the public domain.
 *   https://s3-us-west-2.amazonaws.com/usgs-lidar-public/USGS_LPC_TX_Central_B2_2017_LAS_2019/ept.json
 *   Round plant 5 it is that of 2018, TX_Hurricane_2018_D18_SUPPLEMENTAL_DRRA, by way of The National Map.
 * - Outlines of the buildings, what they are used for, and the height of those built since: USA Structures, by Oak Ridge National Laboratory and FEMA's
 *   Geospatial Response Office. https://gis-fema.hub.arcgis.com/pages/usa-structures
 * - Which of the trees still stand: the near infrared of the same aerial photographs.
 * - The ground, 60 cm a point, and the cars in its car parks: the same photographs, of June 7, 2022, fetched on January 1, 2027.
 */
export interface Surroundings {
  /** Tenths of a metre above the lowest ground, ten metres to a cell. */
  high: Grid;
  /** Packed by `data/make.py`, and read by `client/labs/fleet-round.ts`. */
  buildings: string;
  trees: string;
  /** What is lower than the survey's least tree, read off the photograph by `data/bushes.py`. San Antonio has it. */
  bushes?: string;
  /** The cars that stood there when the photograph was taken, read off it by `data/parked.py`. */
  cars?: string;
  decks: string;
}
/**
 * IH 35 over SH 71 in Austin, Texas, in the frame of the column in `scenarios/column.ts`, fetched on December 28, 2026:
 *
 * - The decks' joints and how dark each lane is: the state's photographs of 2020 and 2021, 15 cm a point, from the Texas
 *   Geographic Information Office and the Capital Area Council of Governments.
 * - Ground, bridges, buildings, trees and masts: USGS 3D Elevation Program, laser survey of central Texas of 2017, in the
 *   public domain. https://s3-us-west-2.amazonaws.com/usgs-lidar-public/USGS_LPC_TX_Central_B1_2017_LAS_2019/ept.json
 * - The ground from the air in 2010, `media/air/austin-2010*.webp`, without the bridges and their shadows: USDA National
 *   Agriculture Imagery Program by way of the Texas Geographic Information Office, in the public domain.
 * - Which way the ramps run: US Census Bureau, TIGER/Line 2025, in the public domain.
 */
export interface Interchange {
  /** Half the side of the square, m. */
  half: number;
  /** Tenths of a metre over the column's footing. */
  ground: Grid;
  bands: {
    name: string;
    /** Whether it stood in 2010. */
    stood: boolean;
    /** The stretch of the interstate that is a bridge, by the numbers in `at`, m. */
    bridge?: [number, number];
    at?: number[];
    /** A roadway that lies on the ground. */
    road?: boolean;
    /** For every station five numbers: x, z, height and half the width in centimetres, and the fall to the right in thousandths. */
    line: number[];
  }[];
  /** Where columns stand under the ramps, x and z in decimetres. */
  columns: Record<string, number[]>;
  /** Joints of the decks: decimetres from the first station, and hundredths of a metre further along for each metre to the right. */
  joints: Record<string, number[]>;
  /** Height and then the outline, decimetres. */
  buildings: number[][];
  /** For every tree x, z, height and the reach of its crown, decimetres. */
  trees: number[];
  /** Lighting masts: x, z and the height of the top, decimetres. */
  masts: [x: number, z: number, top: number][];
}
/** `id` is the plant's MSHA number, as in `plants.json`. */
export type Plant = [city: string, state: string, x: number, y: number, co2: number, district: number, id: string];
export type District = [name: string, states: string, plants: number, clinker: number];
/**
 * The United States on a flat map, in kilometers. Fetched on December 22, 2026:
 *
 * - Land and sea floor: NOAA National Centers for Environmental Information, global elevation mosaic, in the public domain.
 *   https://gis.ngdc.noaa.gov/arcgis/rest/services/DEM_mosaics/DEM_global_mosaic/ImageServer
 * - Colors of the land, in `media/air/country.webp` and `country-around.webp`: NASA Earth Observatory, Blue Marble Next Generation, July 2004, without
 *   shaded slopes. https://science.nasa.gov/earth/earth-observatory/blue-marble-next-generation/base-map/
 * - The ground round each plant, in `media/near`, fetched on December 28, 2026: the same three sources, with the colors at their full 500 m, the
 *   heights every 900 m, and Natural Earth's finer rivers and lakes of North America.
 * - State outlines: US Census Bureau, 1:5,000,000 boundary files, in the public domain. https://www2.census.gov/geo/tiger/GENZ2023/shp/
 * - Lakes, rivers and neighboring countries: Natural Earth, in the public domain. https://www.naturalearthdata.com
 */
export interface Country {
  west: number;
  east: number;
  south: number;
  north: number;
  /** Land and sea floor, in signed square roots: 8 to the root of a metre on land, 3 at sea. */
  high: Grid;
  /** Outlines and lines, km, start and steps. Each state's begins with its district, or -1. */
  states: number[][];
  abroad: number[][];
  lakes: number[][];
  rivers: number[][];
  plants: Plant[];
  districts: District[];
}
/**
 * The country's main railroad lines on the map of `Country`, fetched on December 24, 2026:
 *
 * - Lines: Federal Railroad Administration and Bureau of Transportation Statistics, North American Rail Network, in the
 *   public domain. https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_North_American_Rail_Network_Lines/FeatureServer/0
 * - Cities: Natural Earth, in the public domain. https://www.naturalearthdata.com
 *
 * Which way a train took is on no record. A way here is the shortest over the tracks between two regions that
 * `archive/twin/rail.json` names together, from the city that each is called by to the other. 62 % of these ways
 * are within a sixth of the miles that the waybills give; most others belong to regions whose plants are far from the city.
 */
export interface Tracks {
  /** The city of each region, km. */
  cities: Record<string, [x: number, y: number]>;
  /** Lines that some way runs over, and the other main lines: x0, y0, then the step to each next point. */
  used: number[][];
  rest: number[][];
  /** The lines of each way by number, from 1 up, and below 0 where they are run backward. */
  routes: Record<string, number[]>;
}
/** The part of a network that the shortest ways between some places run over. */
export interface Web {
  /** The two nodes that a line joins, its length in kilometres, then the line itself: x0, y0 and the step to each next point. */
  lines: number[][];
  /** The nodes where each of the places stands, none if it doesn't. */
  stand: number[][];
}
/**
 * The rivers and tracks between the plants, ports and terminals of `archive/twin/route.json`, on the map of `Country`. They
 * come from the archived networks that `tools/twin/route_net.py` measured the ways on, and `data/make.py` found every way
 * as long as that table says, to within a kilometre. The bends of the rivers were fetched on December 24, 2026.
 *
 * - Rivers: US Army Corps of Engineers and Bureau of Transportation Statistics, National Waterway Network, in the public domain.
 *   https://services7.arcgis.com/n1YM8pTrFmm7L4hs/ArcGIS/rest/services/Waterway_Networks/FeatureServer/1
 * - Tracks: Federal Railroad Administration, North American Rail Network, in the public domain. https://geodata.bts.gov/
 */
export interface Ways {
  /** The places by the table's ids, plants and ports first and then terminals, and where each is, km. */
  ids: string[];
  at: number[];
  rivers: Web;
  tracks: Web;
}
/**
 * Where ready-mixed concrete is made on the mainland: the places of `archive/twin/readymix.json` whose position is known. EPA's
 * registry shows a ready-mix permit in force or a report for each. It is no count of plants, for states pass on their permits
 * unequally. Hundredths of a degree, east then north: the first place, then the step to each next one.
 */
export interface Yards {
  places: number;
  at: number[];
}
export interface Tape {
  months: string[];
  series: Record<string, { past: number[]; empirical: number[]; naive?: number[]; values: string[]; sha: string; at: string; month: string; cutoff: string }>;
}
/** How many vehicles a day go over each of the streets in `Town.links`, and the share of them in each hour. `data/traffic.py` names the sources. */
export interface Counts {
  hours: number[];
  /**
   * Households that own their home, by the number of their cars from none to five and more; the share of all cars that
   * somebody drives to work; from which minute of the day how many people leave; and how many minutes they are away.
   */
  homes: { cars: number[]; work: number; leave: [minute: number, people: number][]; away: number };
  flow: string;
}
/** The plants of San Antonio, by their number in `Town.plants`. */
export const ROUNDS = ["round-0", "round-1", "round-2", "round-3", "round-4", "round-5", "round-6"] as const;
interface Files extends Record<(typeof ROUNDS)[number], Surroundings> {
  pittsburgh: City;
  country: Country;
  "san-antonio": Town;
  traffic: Counts;
  tape: Tape;
  /** `archive/twin/plants.json`, `terminals.json`, `ash.json`, `weather.json` and `haul.json`, and the published kiln `workers/fsim/reference/kiln-mugher.json`. */
  plants: any;
  terminals: any;
  ash: any;
  weather: any;
  haul: any;
  rails: Tracks;
  ways: Ways;
  yards: Yards;
  mugher: any;
  interchange: Interchange;
  "round-austin": Surroundings;
  /**
   * The bridge column of figure 5.32 ff. in FHWA/TX-12/5-4563-01-1, "ConcreteWorks Implementation: Final Report", Center for
   * Transportation Research, University of Texas at Austin (2012): its thermometers, weather, mix and cylinders. FrankenSim's
   * solution is what `workers/fsim` makes of its case `cases/austin-column-9.json` with the inputs LOD1.
   */
  column: ColumnRecord;
}
export const records: { load: <K extends keyof Files>(name: K) => Promise<Files[K]> } = { load: () => Promise.reject(Error("no records")) };

/** The hourly readings of a weather station in 2023, `archive/twin/weather/<station>.txt`, byte for byte: the engine checks their digest. */
export const skies: { load: (station: string) => Promise<string> } = { load: () => Promise.reject(Error("no weather")) };

export const bytes = (text: string) => Uint8Array.from(atob(text), (c) => c.charCodeAt(0));
/** The cells of a grid, row by row from its north-west corner. */
export function cells(g: Grid): Int16Array {
  const step = new Int8Array(bytes(g.steps).buffer);
  const out = new Int16Array(step.length);
  for (let i = 0; i < out.length; i++) out[i] = step[i]! + (i % g.cols ? out[i - 1]! : i ? out[i - g.cols]! : g.first);
  return out;
}
/** Reads a grid between its cells, at shares of its width from the west and of its height from the south. */
export function between(g: Grid, cell = cells(g)): (u: number, v: number) => number {
  const hold = (k: number, n: number) => Math.max(0, Math.min(n - 1, k));
  return (u, v) => {
    const [c, r] = [hold(u * g.cols - 0.5, g.cols), hold((1 - v) * g.rows - 0.5, g.rows)];
    const [a, b] = [Math.floor(c), Math.floor(r)];
    const [i, j] = [b * g.cols, hold(b + 1, g.rows) * g.cols];
    const e = hold(a + 1, g.cols);
    const north = cell[i + a]! + (cell[i + e]! - cell[i + a]!) * (c - a);
    const south = cell[j + a]! + (cell[j + e]! - cell[j + a]!) * (c - a);
    return north + (south - north) * (r - b);
  };
}
/** Undoes the start-and-steps form. */
export function points(flat: number[], from = 0): [x: number, y: number][] {
  const out: [number, number][] = [];
  let [x, y] = [0, 0];
  for (let i = from; i < flat.length; i += 2) out.push([(x += flat[i]!), (y += flat[i + 1]!)]);
  return out;
}
