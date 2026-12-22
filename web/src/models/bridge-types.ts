/**
 * What each bridge on the city map is. The rows are the National Bridge Inventory's own entry for every one of the 204
 * records (items 43 to 54): the kind of structure, how many main and approach spans, the longest span, the width of the
 * deck and the clearance under it. The bridges that have a face of their own follow by name, with their spans and
 * heights from the elevation drawings, HAER records and span tables at pghbridges.com. The rise of an arch or the sag
 * of a chain is scaled from those drawings where no figure is given.
 */
import type { Bridge } from "../records";
import type { XY } from "./bridge-mesh";

export type Style =
  /** Steel I girders, prestressed concrete I beams, steel boxes, side-by-side concrete boxes. */
  | "girders"
  | "beams"
  | "box"
  | "planks"
  /** Two deep plate girders with floor beams between them. */
  | "plate"
  | "slab"
  | "frame"
  | "culvert"
  /** Concrete arch, steel arch under its deck, arch over its deck with a tie. */
  | "arch"
  | "spandrel"
  | "tied"
  /** Trusses over, beside and under the road. */
  | "through"
  | "pony"
  | "under"
  | "sling";

export interface Structure {
  style: Style;
  /** Main and approach spans. */
  main: number;
  approach: number;
  /** Longest span, width of the deck, clearance under it (0 where none is recorded), m. */
  span: number;
  wide: number;
  clear: number;
}

/** id, style, main spans, approach spans, longest span, deck width, clearance. */
const ROWS = `
1672 spandrel 3 25 115.8 13.3 3.12, 1808 under 15 10 143.3 15 4.98, 1030 box 3 20 35.7 13.3 4.7,
2043 girders 15 0 64 9.7 4.8, 68228 beams 36 0 16.5 10.5 0, 2384 tied 3 31 133.2 18.2 2.62,
41708 beams 35 0 17.1 5.6 0, 1254 girders 2 16 53.6 13.3 4.52, 2044 beams 19 0 32.9 9.8 4.51,
1248 girders 2 16 50 13.3 4.48, 1032 girders 1 19 27.7 18.1 4.47, 826 box 4 14 48.8 23 4.42,
1133 girders 7 5 54.9 14.2 4.52, 1640 tied 1 11 189 32 9.24, 2412 beams 30 0 17.1 12.3 0,
1245 girders 10 0 65.8 13.3 4.57, 2398 girders 7 2 91.4 20.6 0, 1241 girders 10 0 59.4 13.3 6.46,
2030 beams 17 0 36 9.9 4.9, 2837 box 15 0 30.2 7.8 4.44, 2928 girders 3 10 43.3 10.5 5.74,
42749 box 12 0 42.7 12.8 4.63, 1321 girders 20 0 30.2 8.6 4.44, 801 box 13 0 32.6 11.1 4.45,
2388 sling 3 0 221 12.8 6.1, 2835 girders 7 5 72.5 7.2 3.48, 2842 plate 3 12 37.2 6 4.98,
535 tied 1 3 237.7 13 7.32, 2844 plate 6 7 39.6 6.1 4.47, 2741 girders 10 0 55.5 7.5 4.27,
1019 tied 1 4 229.2 17.8 6.76, 1011 tied 1 5 229.2 17.8 4.34, 40852 plate 3 11 36.6 13 6.8,
2924 box 3 9 33.5 10.5 4.94, 1143 girders 15 0 25.6 10.5 7.62, 804 box 12 0 46.9 10.2 4.6,
1687 girders 25 1 23.5 16.5 4.18, 2892 girders 7 0 77.1 9.9 7.41, 2730 girders 5 8 40.2 7.5 5.65,
40785 through 5 2 97.8 8.4 6.78, 1642 girders 7 0 56.7 24.6 4.47, 1320 girders 24 0 20.4 14 4.29,
2382 sling 3 3 134.7 11.4 4.24, 2742 girders 10 0 41.1 7.5 4.19, 1222 girders 5 3 51.5 9.8 4.84,
1157 under 4 2 80.5 30.3 4.09, 2821 girders 8 0 38.1 7.5 0, 2383 sling 3 2 131.1 11.6 4.42,
2381 sling 3 2 131.1 11.6 4.37, 2733 girders 6 4 38.1 7.5 4.6, 2813 girders 10 0 51.5 10.1 10.31,
43172 tied 1 4 128.9 17.4 0, 1023 tied 1 4 128.9 17.8 4.24, 2932 girders 6 3 37.8 10.5 4.34,
1028 box 8 0 42.7 12.8 4.62, 2878 girders 7 0 47.9 11.9 4.45, 2877 girders 8 0 47.9 10.2 4.43,
533 girders 8 0 41.1 13 4.62, 44345 slab 1 0 239.3 7.5 0, 1137 girders 3 4 36.6 14.2 4.37,
2416 girders 7 0 39.6 14 5.97, 2811 girders 7 0 46.3 8.7 4.21, 2929 girders 6 0 41.1 10.5 6.96,
2855 girders 5 0 53.3 7.3 5.23, 1116 girders 5 0 51.8 10.5 4.5, 1014 girders 2 5 46.3 10.5 4.33,
815 beams 6 0 32 19.5 4.52, 2825 girders 3 5 33.2 7.5 6.74, 1294 girders 6 22 8.5 23.3 4.44,
2732 girders 4 3 38.1 7.5 4.72, 2457 plate 6 6 22.9 9.1 9.53, 2731 girders 9 1 28 8.7 4.69,
2843 girders 7 0 24.1 6.6 0, 2429 through 1 11 65.5 11.1 6.86, 2910 girders 8 0 23.5 8.8 4.39,
1120 girders 5 0 55.8 10.8 4.34, 2927 beams 5 0 29.9 10.5 0, 2859 girders 5 0 53.3 7.2 5.64,
2438 spandrel 1 2 109.7 24.4 12.8, 1159 girders 7 0 20.7 30.3 4.8, 54496 spandrel 1 2 99.4 16.4 18.59,
1020 girders 2 3 46 12.4 0, 2452 plate 7 2 27.4 17.1 15.39, 2862 girders 4 0 41.1 6.4 4.79,
2424 girders 3 0 56.4 10.7 11.28, 1022 girders 3 2 34.7 9.3 4.24, 45327 under 3 0 73.8 8.9 5.36,
45326 under 3 0 73.8 8.9 7.89, 2886 girders 3 0 46.3 7.2 8.17, 2913 girders 3 0 46.9 7.8 4.65,
2428 plate 3 0 48.8 11 14.02, 2807 plate 5 0 26.8 10.8 5.26, 2430 girders 12 0 10.7 11.4 0,
1230 girders 3 0 44.5 18.3 0, 2930 beams 4 0 29.6 10.5 4.82, 44344 slab 1 0 108.2 8.1 0,
42018 beams 3 0 35.4 7.2 0, 1027 girders 3 0 37.2 8.8 4.33, 48089 beams 4 0 26.5 5.6 0,
2739 girders 4 0 36 7.5 4.57, 1324 planks 12 0 8.5 8.1 0, 2891 girders 5 0 24.4 10.7 5.79,
2906 girders 1 5 19.5 7.3 0, 2834 plate 3 0 45.4 7.6 4.57, 2817 girders 3 1 27.1 9.3 4.24,
2461 through 1 4 64 7.5 4.55, 2858 beams 3 0 32 7 4.78, 45203 girders 2 0 50.9 17.4 4.97,
1229 girders 1 2 58.5 18.3 8.26, 2907 girders 5 0 18.6 10.9 4.75, 2425 plate 10 0 8.8 9.8 0,
2417 girders 1 2 53.9 11.6 0, 1219 girders 3 0 31.7 15.4 4.57, 1990 beams 3 0 27.7 15.7 4.42,
1236 girders 3 0 31.4 17.5 5.08, 48090 beams 3 0 26.5 5.6 0, 1041 girders 2 0 39.6 16.4 5.07,
1042 girders 2 0 38.7 13.6 5.14, 1047 girders 2 0 37.8 11.4 5.01, 2404 pony 2 1 32.6 15.2 5.82,
2743 girders 3 0 26.8 8.2 4.22, 2023 girders 2 0 34.1 24.5 4.7, 2427 plate 3 0 28.3 11 6.24,
2472 girders 3 0 34.4 18.3 8.92, 524 girders 4 0 20.7 14.4 7.71, 2903 girders 1 0 64.9 9.9 4.47,
2450 girders 3 0 26.2 17.1 8, 1237 girders 2 1 31.7 13.2 4.65, 2766 girders 3 0 26.8 11.2 4.57,
1322 slab 27 0 11 7 0, 820 girders 2 0 30.2 36.9 4.7, 1171 girders 3 0 20.4 21.8 4.8,
1152 girders 3 0 23.2 30.2 5.16, 2820 girders 2 0 37.8 9.1 4.29, 45848 girders 1 0 57.3 22.9 5.22,
2887 girders 2 0 30.5 5.7 5.27, 2466 girders 2 0 35.4 11.4 0, 40674 girders 1 0 55.2 25.9 4.88,
1018 arch 1 0 55.5 50.6 0, 999 girders 3 0 24.4 26.7 4.24, 526 girders 2 2 18.3 12.1 4.37,
45849 girders 1 0 54.9 9.8 5.64, 2814 girders 3 0 20.7 9.1 11, 2437 girders 6 0 11.3 11.2 0,
2934 girders 2 0 26.2 8.1 4.82, 1170 girders 3 0 19.8 26.5 4.4, 1235 girders 2 0 26.2 25.8 4.29,
2411 girders 1 0 45.7 17.1 13.6, 1743 plate 3 0 23.8 36.2 4.55, 2433 plate 1 0 43.9 18.3 6,
570 girders 2 0 24.1 20 4.69, 54732 girders 2 0 21.3 10.5 5.03, 1234 girders 2 0 23.5 13.2 4.75,
813 girders 1 0 39 19.4 4.47, 806 girders 1 0 39 26.2 4.62, 1056 girders 1 0 36.6 47.4 4.22,
47751 girders 1 0 23.8 15.2 4.54, 41373 girders 3 0 14 23.8 0, 2467 beams 4 0 9.1 5.3 0,
1325 planks 4 0 11.6 8.3 0, 1240 girders 2 0 18.9 15.5 4.42, 40675 girders 1 0 30.5 10.1 5.54,
2890 girders 3 0 15.2 6.9 5.18, 1217 girders 1 0 30.5 13.7 4.47, 45188 planks 1 0 29 11.3 0,
809 planks 1 0 28 21.1 4.62, 2432 plate 1 0 25.6 14.3 5.56, 69447 planks 1 0 25 7.7 0,
69448 planks 1 0 23.5 7.7 0, 42334 planks 1 0 21.6 23 0, 2454 girders 1 0 21.6 12.3 6.37,
55802 girders 1 0 20.7 18.9 6.86, 40788 planks 1 0 21.3 21 6.86, 2464 girders 1 0 20.7 23.8 5,
2455 plate 1 0 20.4 26.4 4.45, 2405 culvert 2 0 10.7 0 0, 2463 plate 1 0 20.4 29 4.48, 531 culvert 1 0 19.5 0 0,
2745 girders 1 0 20.4 8.7 4.75, 765 planks 1 0 17.7 18 0, 2749 girders 1 0 17.4 8.8 4.14,
2449 plate 1 0 15.2 12 0, 2839 beams 1 0 15.5 9 4.37, 2819 girders 1 0 15.5 7.4 4.27, 2809 beams 1 0 15.2 10.7 0,
2444 arch 1 0 17.1 7.3 0, 1145 girders 1 0 16.5 10.7 6.3, 2884 girders 1 0 14.3 10.8 6.5,
2460 slab 3 0 5.8 6.9 0, 2421 planks 1 0 14.3 12.2 4.15, 2441 arch 1 0 13.7 8.4 0, 2392 plate 1 0 12.2 3.6 0,
2912 frame 1 0 10.4 79.2 4.42, 763 culvert 1 0 10.7 14.8 0, 2827 frame 1 0 11 8.7 4.55,
2474 girders 1 0 9.8 24.9 4.61, 1879 culvert 1 0 11 12.2 0, 1740 planks 1 0 9.1 23.2 2.69,
803 culvert 1 0 10.4 0 4.55, 2908 frame 1 0 9.1 49.7 4.55, 2828 frame 1 0 9.1 8.7 4.42,
824 culvert 1 0 8.5 0 5.11, 2397 culvert 1 0 8.2 17.2 4.42, 1153 frame 1 0 7.3 0 4.34
`;
const TABLE = new Map(
  ROWS.trim()
    .split(/,\s*/)
    .map((row): [string, Structure] => {
      const [id, style, main, approach, span, wide, clear] = row.split(" ") as [string, Style, string, string, string, string, string];
      return [id, { style, main: +main, approach: +approach, span: +span, wide: +wide, clear: +clear }];
    }),
);

/** The structure of a record; one that is not in the table is taken by its year and length. */
export function structureOf(b: Bridge): Structure {
  const known = TABLE.get(b.id);
  if (known) return known.wide ? known : { ...known, wide: 14 };
  const style: Style = b.long < 9 ? "culvert" : b.built < 1935 ? (b.long < 40 ? "plate" : "girders") : b.long < 45 && b.built > 1960 ? "beams" : "girders";
  const span = Math.min(b.long, style === "beams" ? 30 : 38);
  return { style, main: Math.max(1, Math.round(b.long / span)), approach: 0, span, wide: 12, clear: 5 };
}

// ───────────────────────────── the ones with a face of their own ─────────────────────────────

/** One span, or a run of spans that is one structure. Lengths in metres, heights over the road unless they say otherwise. */
export type Span =
  /** Girders over any number of spans, `haunch` deeper at the piers. */
  | { as: "girders"; long: number[]; deep: number; haunch?: number }
  /** A truss the road runs through: `high` at the middle, `end` at the first posts. */
  | { as: "through"; long: number; panels: number; high: number; end: number; crossed?: boolean; web?: "pratt" | "warren" }
  /** A solid arch rib with its ends tied: by a girder `tie` deep, or by a truss `truss` deep between two decks. */
  | { as: "tied"; long: number; panels: number; rise: number; rib: [deep: number, wide: number]; tie: number; truss?: number; every?: number }
  /** A trussed arch: `rise` to its outer chord, `deep` between the chords, `end` the height of its end posts. */
  | { as: "ribbed"; long: number; panels: number; rise: number; deep: number; end: number }
  /** Chains or cables over two towers, `low` over the road at their lowest. */
  | { as: "sling"; main: number; side: number; panels: [main: number, side: number]; sag: number; low: number; deep: number; chain: "eyebar" | "wire" }
  /** A continuous truss under the road, `deep` in general and `at` each support. */
  | { as: "under"; long: number[]; panels: number[]; deep: number; at: number[] }
  /** Steel arch ribs under the road, springing `rise` below their crowns. */
  | { as: "spandrel"; long: number; panels: number; rise: number; gap: number; pier: number }
  /** A concrete arch, filled to the road. */
  | { as: "arch"; long: number; rise: number }
  /** The two lenses of Smithfield Street, from `bridge-smithfield.ts`. */
  | { as: "lens" };

export interface Named {
  /** The road's line in the map's metres, where the record's own is too short or runs on another road. */
  line?: XY[];
  /** A place along the line, m, and how far into the spans it falls, m. Left out, the spans stand in the middle. */
  mid?: number;
  into?: number;
  spans: Span[];
  /** Road over the river's normal pool at `mid`, m, or 0 to follow the land; its fall to the ends of the river spans, and how far off those are. */
  high: number;
  camber: number;
  reach: number;
  /** Half the distance between the outer planes, and any planes between them. */
  planes: number[];
  wide: number;
  colour: string;
  pier: "stone" | "shaft" | "column";
  /** Set apart: `decked` draws only this lower road, hung that far under the road above. */
  decked?: number;
  /** Things that belong to one bridge alone. */
  has?: ("spheres" | "pylons" | "portals" | "gates")[];
}

const GOLD = "#dcae3a";
const PALE = "#c9ab58";

const sisters = (line: XY[], mid: number, main: number, side: number, sag: number): Named => ({
  line,
  mid,
  into: 18 + side + main / 2,
  spans: [
    { as: "girders", long: [18], deep: 1.8 },
    { as: "sling", main, side, panels: [20, 10], sag, low: 1.5, deep: 2.1, chain: "eyebar" },
    { as: "girders", long: [18], deep: 1.8 },
  ],
  high: 16.2,
  camber: 4.57,
  reach: side + main / 2,
  planes: [-6.6, 6.6],
  wide: 18.6,
  colour: GOLD,
  pier: "stone",
  has: ["pylons"],
});

const FORT_PITT: Named = {
  line: [
    [2662, 2510],
    [2950, 2714],
    [3004, 2724],
    [3060, 2735],
  ],
  mid: 267,
  into: 184.3,
  spans: [
    { as: "girders", long: [35, 35], deep: 1.9 },
    { as: "tied", long: 228.6, panels: 30, rise: 35.5, rib: [1.9, 1.1], tie: 1, truss: 7.3, every: 2 },
    { as: "girders", long: [35, 35], deep: 1.9 },
  ],
  high: 24,
  camber: 1.2,
  reach: 114,
  planes: [-9.4, 9.4],
  wide: 17.8,
  colour: GOLD,
  pier: "stone",
};
const FORT_DUQUESNE: Named = {
  line: [
    [2996, 3514],
    [2988, 3407],
    [3040, 3192],
    [3058, 3123],
  ],
  mid: 262,
  into: 140.45,
  spans: [
    { as: "girders", long: [38, 38], deep: 1.9 },
    { as: "tied", long: 128.9, panels: 18, rise: 23.3, rib: [1.5, 1.0], tie: 1, truss: 7, every: 2 },
    { as: "girders", long: [38, 38], deep: 1.9 },
  ],
  high: 23,
  camber: 0.6,
  reach: 64,
  planes: [-9.4, 9.4],
  wide: 17.8,
  colour: PALE,
  pier: "shaft",
};
const lower = (n: Named, by: number): Named => ({ ...n, decked: by });

/** Liberty Bridge's south to north line, which its two records share with the parkway beneath it. */
const LIBERTY: XY[] = [
  [3874, 1572],
  [4134, 2067],
  [4176, 2146],
  [4202, 2212],
  [4248, 2301],
];

export const NAMED: Record<string, Named> = {
  "2381": sisters(
    [
      [3484, 3563],
      [3578, 3234],
    ],
    171,
    131.1,
    65.5,
    16.1,
  ),
  "2382": sisters(
    [
      [3647, 3627],
      [3737, 3296],
    ],
    170,
    134.7,
    67.4,
    16.56,
  ),
  "2383": sisters(
    [
      [3776, 3673],
      [3894, 3360],
    ],
    161,
    131.1,
    65.5,
    16.1,
  ),
  "1011": FORT_PITT,
  "1019": lower(FORT_PITT, 7.3),
  "1023": FORT_DUQUESNE,
  "43172": lower(FORT_DUQUESNE, 7),
  // West End: 778 ft between bearings, trussed ribs, wire hangers, stone pylons.
  "535": {
    line: [
      [1424, 3247],
      [1465, 3343],
      [1580, 3613],
      [1675, 3835],
    ],
    mid: 251,
    into: 165.45,
    spans: [
      { as: "through", long: 46.6, panels: 8, high: 4.6, end: 4.6, web: "warren" },
      { as: "ribbed", long: 237.7, panels: 28, rise: 46, deep: 6.6, end: 0 },
      { as: "through", long: 52.1, panels: 8, high: 4.6, end: 4.6, web: "warren" },
      { as: "girders", long: [35], deep: 2 },
    ],
    high: 22,
    camber: 1.5,
    reach: 119,
    planes: [-7.4, 7.4],
    wide: 18,
    colour: "#d2c493",
    pier: "stone",
    has: ["pylons"],
  },
  // Liberty: two cantilever river spans of 470 ft with arched lower chords, then plain trusses.
  "1808": {
    line: LIBERTY,
    mid: 440.6,
    into: 387.4,
    spans: [
      { as: "under", long: [75.4, 85, 83.6, 143.4], panels: [8, 8, 8, 14], deep: 9.4, at: [9.4, 9.4, 9.4, 19.5, 19.5] },
      { as: "under", long: [143.4, 75.4, 48, 44], panels: [14, 8, 6, 5], deep: 9.4, at: [19.5, 19.5, 9.4, 9.4, 9.4] },
      { as: "girders", long: [30, 30, 28], deep: 2.2 },
    ],
    high: 35.5,
    camber: 0,
    reach: 300,
    planes: [-5.8, 5.8],
    wide: 15,
    colour: "#d6cba4",
    pier: "shaft",
  },
  // Sixteenth Street: arches of 240, 437 and 240 ft with their decks hung from them, four pylons with bronze spheres.
  "2384": {
    line: [
      [4277, 4440],
      [4313, 4377],
      [4492, 4177],
      [4810, 3827],
    ],
    mid: 493.6,
    into: 359,
    spans: [
      { as: "girders", long: Array.from({ length: 16 }, () => 13.7), deep: 1.3 },
      { as: "ribbed", long: 73.2, panels: 10, rise: 23, deep: 4.2, end: 12.4 },
      { as: "ribbed", long: 133.2, panels: 18, rise: 37.5, deep: 6.4, end: 12 },
      { as: "ribbed", long: 73.2, panels: 10, rise: 23, deep: 4.2, end: 12.4 },
      { as: "girders", long: Array.from({ length: 6 }, () => 13.7), deep: 1.3 },
    ],
    high: 14.6,
    camber: 0.5,
    reach: 140,
    planes: [-7, 7],
    wide: 18.2,
    colour: GOLD,
    pier: "stone",
    has: ["spheres"],
  },
  // Thirty-First Street: three-hinged centre arch of 360 ft between granite-capped towers.
  "1672": {
    line: [
      [5521, 5532],
      [5945, 5286],
      [6060, 5219],
    ],
    mid: 340,
    into: 314.9,
    spans: [
      { as: "girders", long: [26, 26, 26, 26, 26, 26, 26], deep: 1.8 },
      { as: "spandrel", long: 75, panels: 14, rise: 11, gap: 1.5, pier: 5 },
      { as: "spandrel", long: 115.8, panels: 22, rise: 14, gap: 1.5, pier: 5 },
      { as: "spandrel", long: 75, panels: 14, rise: 11, gap: 1.5, pier: 5 },
      { as: "girders", long: [26, 26, 26, 26, 26, 26], deep: 1.8 },
    ],
    high: 26.6,
    camber: 1.8,
    reach: 134,
    planes: [-4.6, 4.6],
    wide: 13.3,
    colour: "#9fbfa8",
    pier: "stone",
    has: ["gates"],
  },
  // South Tenth Street: parallel-wire cables, 725 ft between towers, anchored in the ground.
  "2388": {
    line: [
      [4773, 1742],
      [4771, 1767],
      [4760, 1815],
      [4677, 2165],
    ],
    mid: 223,
    into: 194.3,
    spans: [{ as: "sling", main: 221, side: 83.8, panels: [30, 11], sag: 21.5, low: 2.2, deep: 2.3, chain: "wire" }],
    high: 18.4,
    camber: 4.4,
    reach: 194,
    planes: [-6.4, 6.4],
    wide: 15.4,
    colour: GOLD,
    pier: "stone",
  },
  // Birmingham: tied arch of 620 ft, nineteen pairs of rope hangers, a deep plate girder for a tie.
  "1640": {
    line: [
      [6022, 1815],
      [6024, 1918.5],
      [6126, 2523.5],
    ],
    mid: 216,
    into: 176.5,
    spans: [
      { as: "girders", long: [34, 48], deep: 2.8 },
      { as: "tied", long: 189, panels: 20, rise: 43.9, rib: [2.6, 1.4], tie: 4.6 },
      { as: "girders", long: [48, 48, 46, 46, 44], deep: 2.8 },
    ],
    high: 24.9,
    camber: 0.8,
    reach: 94,
    planes: [-14.8, 14.8],
    wide: 32,
    colour: "#9cc3ad",
    pier: "column",
  },
  // Its northern approach carries straight on from there.
  "1642": {
    line: [
      [6078.5, 2242],
      [6126, 2523.5],
      [6140, 2570],
    ],
    mid: 23.5,
    into: 23.5,
    spans: [{ as: "girders", long: [47, 56.7, 56.7, 50, 44, 42, 34], deep: 2.8 }],
    high: 24.4,
    camber: 0,
    reach: 60,
    planes: [-9, -3, 3, 9],
    wide: 24.6,
    colour: "#9cc3ad",
    pier: "column",
  },
  // The Monongahela Connecting Railroad's bridge, which carries Hot Metal Street.
  "40785": {
    line: [
      [6990, 1355],
      [7044, 1396],
      [7239, 1544],
      [7393, 1661],
    ],
    mid: 243,
    into: 200.15,
    spans: [
      { as: "girders", long: [24, 24], deep: 1.8 },
      { as: "under", long: [41.7], panels: [6], deep: 6.4, at: [6.4, 6.4] },
      { as: "through", long: 61.5, panels: 8, high: 9.4, end: 7.2 },
      { as: "through", long: 97.9, panels: 12, high: 14.6, end: 8.4, crossed: true },
      { as: "through", long: 44.3, panels: 6, high: 8.2, end: 8.2 },
      { as: "through", long: 49.4, panels: 7, high: 8.2, end: 8.2 },
      { as: "through", long: 41.7, panels: 6, high: 8.2, end: 8.2 },
    ],
    high: 18.6,
    camber: 0,
    reach: 90,
    planes: [-4.6, 4.6],
    wide: 8.6,
    colour: "#3a3d3f",
    pier: "stone",
  },
  // Veterans: haunched plate girders, 430 ft over the channel. Each record is one roadway.
  "1248": veterans([
    [4539, 3662],
    [4107, 4177],
    [4121, 4225],
    [4136, 4255],
  ], 258),
  "1254": veterans([
    [4593, 3638],
    [4324, 3958],
    [4231, 4058],
    [4144, 4186],
    [4150, 4215],
  ], 262),
  // Bloomfield: plate girders on tall piers over the ravine.
  "2398": {
    spans: [{ as: "girders", long: [38, 52, 66, 91.4, 66, 52, 50, 27, 27], deep: 3.4 }],
    high: 0,
    camber: 0,
    reach: 0,
    planes: [-7.6, -2.5, 2.5, 7.6],
    wide: 20.6,
    colour: "#7d8f86",
    pier: "column",
  },
  // The parkway over Nine Mile Run and the ravine beside it.
  "1157": {
    spans: [
      { as: "under", long: [62, 80.5], panels: [8, 10], deep: 8.6, at: [8.6, 8.6, 8.6] },
      { as: "under", long: [80.5, 62], panels: [10, 8], deep: 8.6, at: [8.6, 8.6, 8.6] },
    ],
    high: 0,
    camber: 0,
    reach: 0,
    planes: [-12, -4, 4, 12],
    wide: 30.3,
    colour: "#8a9a92",
    pier: "column",
  },
  "2438": {
    spans: [{ as: "spandrel", long: 109.7, panels: 18, rise: 17, gap: 1.6, pier: 4 }],
    high: 0,
    camber: 0,
    reach: 0,
    planes: [-9, -3, 3, 9],
    wide: 24.4,
    colour: "#6f8475",
    pier: "stone",
  },
  "54496": {
    spans: [{ as: "spandrel", long: 99.4, panels: 16, rise: 16, gap: 1.6, pier: 3 }],
    high: 0,
    camber: 0,
    reach: 0,
    planes: [-5.6, 5.6],
    wide: 16.4,
    colour: "#6d7f8a",
    pier: "shaft",
  },
};

function veterans(line: XY[], mid: number): Named {
  return {
    line,
    mid,
    into: 202,
    spans: [
      { as: "girders", long: [45, 92, 130, 91, 50, 50], deep: 3.8, haunch: 2.8 },
    ],
    high: 20.8,
    camber: 0.6,
    reach: 160,
    planes: [-5, -1.7, 1.7, 5],
    wide: 13.3,
    colour: "#cbbd97",
    pier: "shaft",
  };
}

/**
 * Bridges on the same rivers that carry no rating, and so are not among the 204: the river spans of Smithfield Street
 * (inventory number 1742, posted, not rated) and the light rail's Panhandle Bridge, set by its published river mile.
 * A map may draw them, but has no verdict on them.
 */
export const UNRATED: Bridge[] = [
  { id: "1742", name: "Smithfield Street Bridge", over: "Monongahela River", built: 1883, cars: 0, most: 0, daily: 0, posted: 0, long: 360, at: [3639, 2219], deck: [] },
  { id: "panhandle", name: "Panhandle Bridge", over: "Monongahela River", built: 1903, cars: 0, most: 0, daily: 0, posted: 0, long: 358, at: [3920, 2052], deck: [] },
];
NAMED["1742"] = {
  line: [
    [3478, 1902],
    [3571, 2085],
    [3709, 2357],
  ],
  mid: 345,
  into: 190.5,
  spans: [{ as: "girders", long: [26, 27, 28], deep: 1.5 }, { as: "lens" }, { as: "girders", long: [28, 26], deep: 1.5 }],
  high: 14.0,
  camber: 0,
  reach: 110,
  planes: [-7.645, 0.178, 7.645],
  wide: 21.8,
  colour: "#4a5a69",
  pier: "stone",
  has: ["portals"],
};
NAMED.panhandle = {
  line: [
    [3837, 1892],
    [4030, 2264],
  ],
  mid: 190,
  into: 246.7,
  spans: [
    { as: "under", long: [55.5, 55.5], panels: [8, 8], deep: 6.4, at: [6.4, 6.4, 6.4] },
    { as: "through", long: 80.7, panels: 10, high: 20, end: 12, crossed: true },
    { as: "through", long: 110, panels: 14, high: 26, end: 18.5, crossed: true },
    { as: "through", long: 55.8, panels: 8, high: 14.2, end: 10.4 },
    { as: "girders", long: [17, 17], deep: 1.6 },
  ],
  high: 15.4,
  camber: 0,
  reach: 150,
  planes: [-4.8, 4.8],
  wide: 9.6,
  colour: "#2e3032",
  pier: "stone",
};

/**
 * Ramps that the public record puts in the middle of the Monongahela, which none of them crosses: their published
 * coordinates are wrong. They are drawn where the record says, unless a map leaves them out.
 */
export const ASTRAY: ReadonlySet<string> = new Set(["801", "2730", "2731", "2907"]);
