# Whose measurements these are

`tools/twin/salt_table.py` reads the files in this folder. They hold numbers that were read out of the texts of four
publications. What this project computes from them is its own, and none of these authors has seen it.

| Rows | Work | Rights | SHA-256 |
| --- | --- | --- | --- |
| Sweden | Dimitrios Boubitsas, Luping Tang and Peter Utgenannt, *Chloride Ingress in Concrete Exposed to Marine Environment - Field data up to 20 years' exposure*, SBUF 12684, 2014: tables 2.1 and 2.2, appendices 2 and 3 | no statement in the report; only facts are used | `2f6fbc6c42e1f05b2308a71d0f86d9583e1a18f9906df738bd391654d93b16cb` |
| Zhanjiang | Zhihong Fan and others, *Transfer Parameter Analysis of Chloride Ingress into Concrete Based on Long-Term Exposure Tests in China's Coastal Region*, Materials 15(23), 8517, 2022, <https://doi.org/10.3390/ma15238517>: tables 4 and 7 | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/legalcode.en) | `c35965c99f6faff36137c8220f82574e0cd45b70bbb9574b5e2ff8691f9de470` (the article's XML at Europe PMC) |
| Florida | Alberto A. Sagüés, S. C. Kranc and others, *Corrosion Forecasting for 75-Year Durability Design of Reinforced Concrete*, Florida Department of Transportation BA502, 2001, corrected 2006: tables 2, 3 and 5 | report of a state agency; only facts are used | `c2e6e2224a8bfbf0a30ffdef3772586777c403215d8fa1d51a7c067a21671eb4` |
| the 74.5 °F in `salt_table.py` | NOAA, *U.S. Climate Normals 1991-2020*, Tampa International Airport, `ANN-TAVG-NORMAL` | public domain | `f388f297454c226b87d1283b847cf88957fd68695ab1a51e4badce893131b643` |
| `decks.csv` | Gregory S. Williamson, *Service Life Modeling of Virginia Bridge Decks*, dissertation, Virginia Tech, 2007: tables 2 and 6, and appendix D | in copyright; only facts are used | `449187526cd4dbe60a636192ff9231a5e6e508563229679d2aaeac9d2035b23b`, appendix D `490bea4149e57af73e217d74a49d4d138e6b4dba685aba3f0ab73f5345dfd2b7` |

What was changed or left out:

- Weights are pounds in a cubic yard. Chloride is in percent of the weight of cement, silica fume, ash and slag; for
  Florida the pounds of chloride in a cubic yard were divided by the pounds of these in the mix.
- Sweden's report counts a pound of fly ash as 0.3 pounds of cement in its water ratios. `water_ratio` in `mixes.csv`
  counts it as one. The panels in the air above the splash and a concrete with ash of rice husks (`RHA2`) are left out.
  So are the slabs 94-1 to 94-4, which were made with cracks: the report does not say how far from them it sampled.
- For eight of Florida's bridges the report knows only the least cement and the most water that the specification
  allowed; `note` says so. Bunces Pass and New Pass had ash of an unknown class, New Pass also in an unknown amount,
  which is counted as 20%, and Howard Frankland had less than 35% of Class C. Bayside has piles and a cast footing and
  strut of another concrete; table 3 tells which core is from which. Boca Ciega Bay's mixes are not all known, and its
  cores are left out, as are all cores from more than 6.1 ft above high tide.
- The last sample of each core from Florida (`G` in table 5) is a slice about an inch thick from its inner end.
- `coefficients.csv` has the numbers that the reports fitted themselves. A coefficient that Florida's report gives in
  square inches a year is turned into 10⁻¹² m²/s. `decks.csv` has the mean of each deck's cores in mm² a year.
