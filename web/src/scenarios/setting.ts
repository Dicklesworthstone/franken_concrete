/**
 * Mortars from NRMCA's report on concrete with much fly ash (Obla and others, 2008): when each set by ASTM C403 in the
 * laboratory, and when it did in a cold and two hot baths. As in `archive/twin/setting/tests.csv`.
 */
export interface Mortar {
  id: string;
  name: string;
  /** Hours to initial and final set, and the mortar's temperature in °C. */
  lab: [initial: number, final: number, celsius: number];
  tests: [initial: number, final: number, celsius: number][];
}
export const MORTARS: Mortar[] = [
  { id: "Control", name: "Portland cement alone", lab: [4.7, 8.5, 23.1], tests: [[7.8, 15, 6.2], [2.9, 4.1, 37.4], [1.8, 2.5, 49.6]] },
  { id: "20% FA-A", name: "20% fly ash", lab: [5.3, 10.4, 22.5], tests: [[7.9, 15.4, 6.8], [3.7, 5.1, 37.4], [2.1, 3, 49.6]] },
  { id: "35% FA-A", name: "35% fly ash", lab: [6.6, 13.2, 22.3], tests: [[10.2, 17.1, 7.3], [5, 7.1, 36.3], [3, 4.2, 48.9]] },
  { id: "50% FA-A", name: "50% fly ash", lab: [7.3, 14.1, 22.3], tests: [[10.9, 19.9, 6.4], [5.7, 8.4, 37], [3.3, 5, 49.4]] },
];
export const mortar = (id: string) => MORTARS.find((m) => m.id === id)!;
export const fahrenheit = (c: number) => (c * 9) / 5 + 32;
