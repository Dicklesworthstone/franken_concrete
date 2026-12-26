/**
 * Six concretes from Samuel Wade's thesis (Auburn University, 2005), as `archive/twin/ripe/tests.csv` holds them. Of each
 * one some cylinders were cured at 73 °F in the laboratory, some colder and some hotter, and broken at six ages.
 */
export type Broken = [days: number, psi: number];
export interface Mix {
  /** Its name in the archive, and what a reader calls it. */
  id: string;
  name: string;
  lab: Broken[];
  cold: Broken[];
  hot: Broken[];
}
/** Mean temperatures of the two other cures, °F, from the last test to the first. */
export const [COLD, HOT] = [[48, 55], [100, 106]] as const;

export const MIXES: Mix[] = [
  {
    id: "Type I - 0.44",
    name: "Portland cement only",
    lab: [[0.5, 830], [1, 1997], [2, 2840], [7.3, 4217], [14.2, 4977], [28, 5770]],
    cold: [[0.9, 425], [1.9, 1963], [3.5, 3090], [12.4, 4730], [25, 5673], [49.2, 6413]],
    hot: [[0.3, 1277], [0.9, 2573], [1.5, 3390], [5, 4387], [12.1, 5090], [20.1, 5397]],
  },
  {
    id: "20% F",
    name: "20% Class F fly ash",
    lab: [[0.6, 1520], [1, 2660], [2, 3390], [7, 5127], [14.1, 5933], [28.2, 6967]],
    cold: [[0.9, 730], [1.8, 2520], [3.4, 3343], [12.2, 5467], [24.9, 6107], [49, 6563]],
    hot: [[0.4, 1993], [0.8, 3287], [1.4, 4113], [4.9, 5407], [10, 6183], [19.8, 7070]],
  },
  {
    id: "30% F",
    name: "30% Class F fly ash",
    lab: [[0.6, 1185], [1.1, 2203], [2, 2865], [7, 4495], [14.1, 5427], [28.2, 6483]],
    cold: [[0.9, 680], [1.9, 1995], [3.5, 3095], [12.2, 4993], [25, 5480], [49, 6353]],
    hot: [[0.4, 1357], [0.8, 2863], [1.5, 3630], [5, 4963], [10.1, 6190], [20, 6965]],
  },
  {
    id: "30% Slag",
    name: "30% slag cement",
    lab: [[0.6, 1430], [1, 2730], [2, 3657], [7.1, 5783], [14.1, 6450], [28, 7187]],
    cold: [[0.9, 610], [1.9, 2057], [3.6, 3400], [12.2, 5087], [25.1, 6643], [49.4, 7757]],
    hot: [[0.4, 1505], [0.8, 3135], [2.9, 4997], [4.9, 5240], [10.8, 5963], [19.8, 6070]],
  },
  {
    id: "50% Slag",
    name: "50% slag cement",
    lab: [[0.5, 760], [1, 1683], [2.1, 3070], [7.2, 5780], [14.2, 7097], [28.1, 7840]],
    cold: [[0.9, 335], [1.9, 1343], [3.4, 2455], [12.3, 4970], [24.9, 6747], [49, 8567]],
    hot: [[0.3, 613], [0.8, 2333], [1.4, 3247], [5, 6065], [10.1, 6497], [19.8, 6550]],
  },
  {
    id: "Type III - 0.44",
    name: "High early strength",
    lab: [[0.4, 735], [1, 3047], [2, 3830], [7.2, 5107], [14, 5780], [28.2, 6250]],
    cold: [[1, 750], [1.8, 2377], [3.4, 3660], [12.1, 5637], [24.9, 6433], [49.2, 7077]],
    hot: [[0.3, 2400], [0.7, 3217], [1.4, 3740], [5.3, 5107], [10, 5295], [20.2, 5507]],
  },
];
export const mixOf = (id: string) => MIXES.find((m) => m.id === id)!;
/** The cylinders that were kept about as cold or as hot, if some were. */
export const kept = (mix: Mix, f: number): { broken: Broken[]; at: string } | undefined =>
  f >= COLD[0] - 3 && f <= COLD[1] + 3 ? { broken: mix.cold, at: `${COLD[0]} to ${COLD[1]} °F` } : f >= HOT[0] - 5 ? { broken: mix.hot, at: `${HOT[0]} to ${HOT[1]} °F` } : undefined;
