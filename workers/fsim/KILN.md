# One named kiln, end to end

A dry cement kiln along its length: temperature of the gas, the bed, the inner wall and the steel shell, the clinker
minerals as they form, the depth of the bed and the time it spends. Plan §44.24, bead BD-111.

```sh
# From this folder; needs numpy. Each run takes a few seconds.
python3 reference/kiln1d.py cases/kiln-elizabeth.json                                  # fitted to its own shell
python3 reference/kiln1d.py cases/kiln-mugher.json --fit cases/kiln-elizabeth.json     # the blind test
python3 reference/kiln1d.py cases/kiln-mugher.json --fit cases/kiln-elizabeth.json --spread
python3 reference/kiln1d.py cases/kiln-elizabeth.json --json                           # every cell, for other programs
python3 reference/test_kiln1d.py
```

The two kilns are real, and every input in `cases/kiln-*.json` names its page or says `assumed` or `calculated`:

| | Elizabeth Cimentos, Alhandra, Brazil | Mugher Cement, line 3, Ethiopia |
|---|---|---|
| Size | 4 × 60 m | 4.4 × 66 m |
| Clinker | 120.9 t/h | 130.8 t/h |
| Published shell | one value per metre, 15 February 2017 | seven zones, mean of three readings, 2014 |

No US kiln with a published shell profile was found (`planning/research/R9_named_kiln_sources.md`).

## How far off it is

**Blind test.** Mugher's shell, computed with the lining fitted to Elizabeth. Nothing is fitted to Mugher.

| From the outlet, m | Measured, °C | Computed | Error |
|---|---|---|---|
| 0 to 6.58 | 311 | 233 | −79 |
| 6.58 to 16.05 | 405 | 277 | −128 |
| 16.05 to 26.55 | 366 | 282 | −84 |
| 26.55 to 35.25 | 374 | 276 | −99 |
| 35.25 to 44.53 | 307 | 246 | −61 |
| 44.53 to 53.53 | 308 | 223 | −84 |
| 53.53 to 58.78 | 259 | 215 | −43 |

- **Every zone is too cold, by 82 °C on average (86 °C rms).** The order from hot to cold is mostly right (correlation
  0.88). Copying Elizabeth's shell over does worse (114 °C), and so does a whole, uncoated lining (136 °C).
- **The lining is the reason.** Changing each assumed input over its plausible range moves the mean by at most 6 °C.
  Fitted to its own shell, Mugher's coating resists 0.05 to 0.14 m²K/W where Elizabeth's resists 0.15 to 0.24. One
  kiln's lining does not predict another's: a twin of a plant needs that plant's own shell scan.
- **Elizabeth's own shell is fitted**, one resistance for each 10 m, so its 20 °C rms error over 49 points shows only
  what happens inside a zone. The program prints all 60 points.
- **Elizabeth's published heat figures do not close.** With every figure as printed, 42% of the kiln's fuel heat (553
  kJ/kg of clinker) has nowhere to go if clinker leaves at the stated 1,450 °C. For Mugher it is 17% (215 kJ/kg) at the
  stated 1,400 °C. The model lacks sinks that real kilns have (below), but they do not add up to 553. The likely
  suspects are the secondary air, whose 1,133 °C comes from a balance and not a thermometer, and the kiln's share of
  the coke, which is worked back from the air. The model leaves the surplus out as one stated number and changes no
  input.

## What is solved

Steady state, one dimension, 120 cells, gas and bed in opposite directions. Newton's method solves all the equations
together. `planning/research/R10_kiln_equations.md` has each equation's source.

| Part | Law |
|---|---|
| Bed depth | Saeman's equation from the outlet lip up the kiln |
| Residence time | 1.77 √A · L / (S · D · N), as published |
| Gas to bed, gas to wall | Tscheng and Watkinson |
| Radiation | gas emissivity from Smith, Shen and Friedman, plus dust; bed and wall see each other through the gas |
| Wall to the bed over it | Tscheng and Watkinson's covered-wall law |
| Into the bed from its surface | grains on top heat as a thick solid for as long as they slide down |
| Lining and shell | conduction through brick whose conductivity depends on temperature; radiation and convection outside |
| Reactions | calcite between the temperatures where its equilibrium pressure is 0.2 and 1 of the kiln's; belite, aluminates and alite over published temperature windows, 60 s behind |
| Heat contents | NIST for gases and oxides; Hanein et al. for clinker minerals |

**On FrankenSim.** The Rust program solves the same kiln, with its lining and shell as 12,960 tetrahedra that
`fs-conduction` solves in three dimensions. `--wall radial` leaves out the heat that flows along the wall. Then each
temperature of both kilns is within 0.05 °C of the numpy program's. With it, Mugher's shell stays 82 °C too cold.

```sh
cargo run --release -- kiln cases/kiln-mugher.json --fit cases/kiln-elizabeth.json --wall solid
```

## Checked against

- the exact formula for two streams in counterflow: the error halves with each doubling of the cells, and what is left
  goes to zero. A kiln that runs the wrong way misses it by far;
- the balance: heat in equals heat out to 1 part in 10⁶ on both kilns;
- JANAF heat contents of four gases at 1000 K, within 0.02 kJ/mol;
- itself at 60 and 240 cells: clinker temperature moves by 4 °C or less from the 120-cell answer.

The same author wrote the model and its tests. No one else has checked it yet.

**A good shell does not prove the inside.** With the same lining, a kiln whose gas and bed flow the same way balances
too, and its shell is within 13 °C of the right one, though its gas leaves over 200 °C hotter. Neither plant published
a gas temperature at the feed end, which would settle it.

## Assumed, not measured

Slope of Elizabeth (3.5%), shell 30 mm and brick 200 mm thick, flame 4.8 inside diameters long, angle of repose 40°,
the bed's density and conductivity, dust, and how far reactions trail their windows. `--spread` prints what each is
worth: dust matters most (clinker temperature +68 to −83 °C for 0.05 to 0.30 kg/kg), then the reactions' lag and the
bed's conductivity (about 25 °C).

## What it does not claim

No evaporation and return of alkalis, sulphate and chloride, no dust carried up the tower, no false air, no
temperature differences inside the bed below its surface, no start-up or upset. Only `--wall solid` lets heat flow along
the shell. The flame's shape is assumed, not solved. Fuel and emissions advice must not be drawn from it.
