# Heat in placed concrete, solved with FrankenSim

`fconc-fsim-worker` computes how the temperature, equivalent age and strength of a placed concrete section change over
its first days, from its mix, its shape and the weather around it. Plan §44.23, bead BD-109. The crate also holds a
model of one named kiln, described in [`KILN.md`](KILN.md) (BD-111).

> **Status, 2026-12-28: runs on FrankenSim.** All 31 tests pass, and so do clippy and rustfmt.
> `fconc twin heat` shows its solutions, which `tools/twin/heat_table.py` keeps under `archive/twin/fsim/` with the
> digest of every file here. After a change to one of them, run `tools/fsim_job.py` and then that tool's `--take`. The
> same author wrote the program, the numpy model and the tests.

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

As a library, `section::Section` solves the same section one hour at a time, each hour in the air it is given, so that
a program can show an hour while the next is being solved. `section::solve`, which the commands use, is a loop over it.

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

Column 8:

| sensor | rms error, F | mean error, F | computed peak, F | measured peak, F |
|---|---|---|---|---|
| C centre | 18.0 | -16.9 | 123.7 at 49 h | 143.6 at 39 h |
| D9 south | 9.0 | -5.9 | 92.5 at 40 h | 111.3 at 16 h |
| D7 south | 6.5 | -3.4 | 89.8 at 39 h | 107.4 at 15 h |
| D5 south | 6.1 | -3.3 | 87.4 at 38 h | 102.8 at 15 h |
| D3 south | 4.4 | -1.8 | 85.9 at 85 h | 97.7 at 14 h |
| D1 south | 4.1 | -0.6 | 87.1 at 85 h | 87.6 at 13 h |
| D17 north | 11.2 | -8.6 | 104.5 at 42 h | 125.6 at 25 h |
| D7 north | 5.3 | -2.1 | 89.8 at 39 h | 104.9 at 16 h |
| D5 north | 5.7 | -1.5 | 87.4 at 38 h | 100.4 at 16 h |
| D3 north | 3.1 | -0.4 | 85.9 at 85 h | 94.0 at 15 h |
| D1 north | 2.3 | +0.7 | 87.1 at 85 h | 85.9 at 84 h |

Column 9:

| sensor | rms error, F | mean error, F | computed peak, F | measured peak, F |
|---|---|---|---|---|
| C centre | 18.8 | -18.3 | 134.9 at 45 h | 151.7 at 42 h |
| F20 south | 19.7 | -19.1 | 124.3 at 37 h | 140.9 at 32 h |
| F12 south | 22.5 | -21.7 | 115.8 at 33 h | 134.6 at 29 h |
| F8 south | 24.6 | -23.6 | 110.3 at 31 h | 131.0 at 31 h |
| F6 south | 25.8 | -24.7 | 107.3 at 30 h | 128.3 at 29 h |
| F4 south | 27.7 | -26.4 | 104.1 at 29 h | 126.5 at 29 h |
| F20 north | 19.0 | -18.4 | 124.3 at 37 h | 140.9 at 33 h |
| F12 north | 21.7 | -20.9 | 115.8 at 33 h | 134.6 at 30 h |
| F8 north | 23.7 | -22.7 | 110.3 at 31 h | 130.1 at 29 h |
| F6 north | 24.7 | -23.6 | 107.3 at 30 h | 128.3 at 29 h |
| F4 north | 27.1 | -25.9 | 104.1 at 29 h | 126.5 at 28 h |
| D17 south | 9.5 | -8.3 | 117.1 at 33 h | 130.1 at 19 h |
| D9 south | 4.7 | -2.7 | 103.5 at 30 h | 111.2 at 14 h |
| D5 south | 2.7 | -1.2 | 96.1 at 28 h | 101.3 at 28 h |
| D3 south | 1.9 | +0.6 | 93.0 at 27 h | 96.3 at 28 h |
| D1 south | 2.0 | +1.4 | 90.9 at 27 h | 92.3 at 27 h |
| D17 north | 9.0 | -7.9 | 117.1 at 33 h | 130.1 at 23 h |
| D9 north | 4.7 | -2.7 | 103.5 at 30 h | 112.1 at 15 h |
| D5 north | 3.0 | -0.6 | 96.1 at 28 h | 98.6 at 13 h |
| D3 north | 2.7 | -0.3 | 93.0 at 27 h | 92.3 at 13 h |
| D1 north | 2.9 | +1.6 | 90.9 at 27 h | 85.1 at 27 h |

- **The centre runs 17 to 19 °F too cold (mean).** ConcreteWorks, with the same inputs, is too cold by about as much.
  The library values for this cement and fly ash release too little heat, or release it too slowly. Do not use the
  centre temperature of `LOD1` to decide whether a pour passes a temperature limit: it errs on the unsafe side.
- **Near the corners, where forms are stripped and frost bites, the error is 2 to 9 °F (rms, D1 to D9).** Farther in, at
  D17, it is 9 to 11 °F.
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
the main workspace links this crate: its results travel as files (INV-SUB-6; GATE-FC-FSIM-RECONV is not met).
