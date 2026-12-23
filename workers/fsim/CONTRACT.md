# Heat in placed concrete, solved with FrankenSim

`fconc-fsim-worker` computes how the temperature, equivalent age and strength of a placed concrete section change over
its first days, from its mix, its shape and the weather around it. Plan §44.23, bead BD-109. The crate also holds a
model of one named kiln, described in [`KILN.md`](KILN.md) (BD-111).

> **Status, 2026-12-23: written, not yet compiled.** No remote build has got past reading its manifests, and the export
> they failed on is repaired. Every number below comes from
> the numpy model in `reference/section2d.py`. The checks listed are the ones the tests make, and none has passed yet.

## Commands

```sh
# From this folder. The toolchain and the FrankenSim crates come from ../../../frankensim.
cargo run --release -- solve cases/austin-column-9.json --inputs LOD1 > column-9.json
cargo run --release -- compare cases/austin-column-9.json
python3 reference/section2d.py cases/austin-column-9.json --sun 0.45
```

`solve` writes one line of JSON: temperature, equivalent age and strength at each thermometer every hour, the whole
section every six hours, and the heat account. `compare` prints the tables below for every input set. Exit codes: 0
done, 2 bad command line, 3 unreadable case, 8 the solver refused.

## What is solved

A quarter of the section, meshed with tetrahedra one layer deep. The two planes of symmetry and the two ends pass no
heat. FrankenSim's `fs-conduction` advances the temperature by backward Euler in 15-minute steps. Each step repeats
until the heat of hydration and the temperature it causes agree within 10⁻⁵ K, so the heat released is exactly the
hydration that happened.

| Quantity | Equation | Source |
|---|---|---|
| Equivalent age | rate = exp(−E/R · (1/T − 1/295.95 K)) | 5-4563-01-1; 0-4563-1 |
| Degree of hydration | α = αu · exp(−(τ/tₑ)^β) | 0-1700-2 |
| Heat of hydration | cementitious content · Hu · dα/dt | 0-1700-2 |
| Conductivity | k = ku · (1.33 − 0.33 α) | 0-1700-2, p. 83 |
| Heat capacity | Wc·α·(8.4 T + 339) + Wc·(1 − α)·1140 + Wa·ca + Ww·4187, T in °C | 0-1700-2, pp. 80–81 |
| Convection, vertical face | (20 + 14 w)/3.6 up to 5 m/s, 25.6 w^0.78/3.6 above | 0-1700-2, p. 88 |
| Heat radiation | to surroundings at air temperature, emissivity 0.88 | 0-1700-2 |
| Sunlight on a vertical face | averaged over the compass; beam and diffuse shares by Erbs, Klein and Duffie (1982) | see `weather.rs` |
| Strength | read from the cylinder tests on the log of equivalent age, between tested ages only | the case |

The reports are FHWA/TX-05/0-1700-2, FHWA/TX-06/0-4563-1 and FHWA/TX 5-4563-01-1, from library.ctr.utexas.edu.

## The two cases

Columns 8 and 9 of the IH 35 and SH 71 interchange in Austin, Texas, placed on 18 November and 20 December 2010
(5-4563-01-1, chapter 4). `cases/extract_austin.py` rebuilds both files from the report's PDF, which it checks by
SHA-256, and reads the curves from the vector drawing. Each file lists its own caveats.

**No input is adjusted to the thermometers.** `LOD1` is the input set that needs only the mix and library values. The
report says that fly ash contaminated the cement samples behind `LOD2` to `LOD4`, so `LOD1` is the honest prediction.

## How far off it is

Input set LOD1, over the hours each thermometer worked. The name gives the sensor and the corner it was near.

The table for each sensor waits for the first run of `compare`.

- **The centre runs 17 to 19 °F too cold (mean).** ConcreteWorks, with the same inputs, is too cold by about as much.
  The library values for this cement and fly ash release too little heat, or release it too slowly. Do not use the
  centre temperature of `LOD1` to decide whether a pour passes a temperature limit: it errs on the unsafe side.
- **Near the corners, where forms are stripped and frost bites, the error is 2 to 9 °F.**
- **Column 9's F sensors are 18 to 26 °F too cold.** They sit behind an inset 3 ft wide that was formed with insulation,
  and the model has plain faces.

## What the tests check

- the adiabatic equation, integrated separately, and the exact series for a cooling block: both within 0.1 K;
- `reference/section2d.py`, a finite-volume model in numpy that was written first and shares no code: every sensor of
  both columns within 0.5 °F (rms);
- ConcreteWorks' printed centre temperature for LOD1, LOD3 and LOD4: within 3 °F (rms). For LOD2 the two programs
  differ by 6 to 7 °F, and the report does not say enough to find out why;
- itself at twice the cells and half the step: within 0.25 K.

## Assumed, not measured

- The forms absorb 45% of the sunlight. 0-1700-2, table 3-11, gives 0.10 to 0.35 for white and 0.45 to 0.80 for dark
  surfaces; the report does not describe the forms' colour.
- Steel forms resist no heat. Solar noon is 12:30 by the clock.

## What it does not claim

One mix family, one city, one autumn week and one winter week. No cracking, no moisture, no insulated or wooden forms,
no footing or deck. Strength in the structure is read from cylinders by equivalent age; no core was tested. Nothing in
the main workspace links this crate or consumes its results (INV-SUB-6; GATE-FC-FSIM-RECONV is not met).
