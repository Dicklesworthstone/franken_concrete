/**
 * Tested mixes to change. Two are from US reports, in pounds a cubic yard, as `archive/twin/mix/us_reports.csv` holds them:
 * laboratories that cast the same concrete again with part of its cement as Class F fly ash, and changed nothing else.
 */
export interface Tested {
  id: string;
  name: string;
  cement: number;
  water: number;
  /** Strength at 28 days. */
  psi: number;
  /** The same with ash: percent of the cement replaced, and the strength it had. */
  broken?: { ash: number; psi: number };
}

export const TESTED: Tested[] = [
  // FHWA/LA.11/486, tables 1 and 6: 100TI and 80TI-20F, 0.45 lb of water for a pound.
  { id: "louisiana", name: "Louisiana, 5,860 psi", cement: 500, water: 225, psi: 5860, broken: { ash: 20, psi: 4842 } },
  // WisDOT 0092-13-04, tables 42 and 44: B13 and B21, 280 kg in a cubic meter, 39.6 and 25.3 MPa.
  { id: "wisconsin", name: "Wisconsin, 5,740 psi", cement: 472, water: 212, psi: 5740, broken: { ash: 30, psi: 3670 } },
  { id: "six-sack", name: "Six sacks, 5,200 psi", cement: 564, water: 254, psi: 5200 },
];
export const testedOf = (id: string) => TESTED.find((t) => t.id === id)!;
