| Field | Record |
|---|---|
| Pass | B2 · Physical state and fidelity ladder |
| Pane | cod_1 · RS-20261128-how-should-frankenconcrete-be |
| Pivotal question | Which physical states and independent world models are worth their cost for FC-1 and FC-2? |
| Inputs | Question of record, B2 marching order, MOR_CASE relevant evidence in Parts A–C, R2/R3/R6/R7, AGG-R1 §3.6, owner report, pinned sibling artifacts and linked primary sources. Source audit in §3. |
| Commits checked | FrankenSim `09fa00f3ff7670093ae7f53f7abd2bb1ca6b5d23`. Mining Claim precedent audited at MOR pin `11c5ca27`; the pane observed live mining HEAD `b7179c32797e0919df5be4baec4c3add52b4c743`. |
| Beads filed | `bb-hkj`, `bb-n0v`, `bb-5fo`, `bb-s45`; creation and verdict records in §5. |
| Label legend | FACT = checked observation or bound derivation. DESIGN = proposed contract. HYPOTHESIS = falsifiable claim. TARGET = predeclared gate. OPEN = unresolved with a bounded default. [U] = local primary evidence unavailable or incomplete for the attached claim. |

## 0 Verdict

**DESIGN.** Use a conserved material and energy ledger with two independently parameterized reduced-order world families. Expose a simpler, versioned forecast model through observations with support, latency and bias. Increase physical fidelity when a credible structural alternative reverses an action or changes a gate. Use small independent higher-fidelity reference cases at those seams.

**DESIGN.** FC-1 needs lot-specific water correction, load-level workability with an elapsed time and temperature history, and specimen outcomes with a delayed measurement process. FC-2 needs stage-wise heat and mass balances, volatile recycling, stock turnover, phase and PSD observations, and campaign wear that carries into the terminal state.

**TARGET.** Freeze action probes and acceptance bands before fitting. Promotion thresholds in §6 count family/operating-region rows, never individual time steps. A physical slice can be usable for sealed scenario comparisons while plant prediction remains unqualified.

## 1 The paradox in operational terms

A truck can report its batch timestamp and scale indications exactly while its effective water, air at placement and 28-day specimen outcome remain uncertain. A kiln can report a timestamped CEMS reading and oxide assay while a volatile recirculation pool, cooler heat recovery and refractory life are inferred. The latent variables change actions that affect cost, quality or outages. An agent can win by exploiting their omission even when every exposed reading is replayable.

**DESIGN.** Split the physical world, the observation process, and the contractual measurand. The first conserves material and advances physical state. The second has calibration, support and latency. The third selects observations and rules for a contract-defined object. Each can be correct on its own support while the implied decision differs.

## 2 Hypotheses

| ID | Claim and mechanism | Sharp falsifier | Expected evidence and cheapest test |
|---|---|---|---|
| H-B2-A | A shared, simple model is adequate. Use typical coefficients, well-mixed stocks, Bogue, a maturity curve and fixed slump loss. Give both world and agent the same laws with unknown coefficients. | A physically admissible omission flips the decision even with all shared-model parameters known. | Stable rankings under conservation. Compare equal oxide or silo bulk assays with different hidden phases or withdrawal histories, and equal age with different warm routes. |
| H-B2-B | A reduced-order world ensemble supports the recurring decisions. Use shared conservation and separate structural families plus a delayed observation model. | Credible reference or replay reverses the same tagged action in both families beyond the decision margin, or required data cannot identify the relevant direction. | Action-margin stability under withheld regimes. First run exact limiting cases, then common-input perturbation pairs and an independent reference. |
| H-B2-C | Detailed multiphysics everywhere is needed for a defensible world. Use spatial kiln/cooler, fine grinding, hydration microstructure and transport on the main event path. | A cheaper model resolves the prespecified action margins on held-out regimes where detailed state has no identifying inputs or cannot meet the season budget. | Verified physics improves action ranking per CPU second. Inventory available closures, then compare scale and input demands before building. |
| H-B2-D | Use empirical response packets with conservation and event traces. Freeze response intervals by declared operating region and escalate when an action boundary crosses the interval. `origin: third_alternative`. | Equivalent visible states and action sequences consistently produce distinct future regressions due to omitted history, leaving packets unable to rank the decision until state dynamics are added. | Held-out envelopes cover fresh states and local perturbations. Use matched-history silo or volatile-counterexamples first. |

## 3 Tests, refuter-first

### 3.1 H-B2-A · A shared simple model

- **FACT.** NIST SRM 2686a Table 3 gives bulk-oxide **information values** (CaO 64.09, SiO₂ 21.71, Al₂O₃ 3.70, Fe₂O₃ 3.65, SO₃ 0.56 mass %). Table 1 gives a **certified** belite mass fraction of 18.68 ± 1.42 percentage points, expanded uncertainty with k = 2. Treat the archived certificate as a fixed historical reference. [NIST SRM 2686a, pp. 2–3](https://tsapps.nist.gov/srmext/certificates/archives/2686a.pdf)
- **FACT.** The Bogue high-A/F, sulfate-corrected calculation gives potential alite 64.2412% and potential belite 13.7790% on those inputs. Belite differs by −4.9010 points and falls outside the certified interval [17.26, 20.10]. No separate free-CaO adjustment was applied for this reproduction. A synthetic 16% phase-action boundary lies between the two estimates. This refutes identity by structure, without deriving an industry bias from a single clinker. The public FHWA-hosted report prints the coefficients. [Direct Determination of Cement Composition by X-ray Diffraction](https://rosap.ntl.bts.gov/view/dot/43801/dot_43801_DS1.pdf)
- **FACT (synthetic counterexample).** With 1,040 kg wet sand, 150 kg metered water, 1% absorption on oven-dry basis and 400 kg binder, actual moisture 4% versus 6% gives effective water 180.000 versus 199.057 kg. Indicated wet weight and metered water agree between worlds. Effective w/cm is 0.45000 versus 0.49764, on opposite sides of a synthetic 0.47 decision boundary. An unknown moisture is decision-relevant even with a perfect weigh ticket.
- **FACT (synthetic counterexample).** 24 h at 23 °C versus 35 °C gives equivalent ages 24.000 and 45.182 h at 23 °C with 40 kJ/mol apparent activation energy. A 36 h equivalent-age threshold separates these histories at equal chronological age. This is a numerical check of the integral, independent of any release-strength calibration. [NISTIR 4819, §§1 and 3.2](https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nistir4819.pdf)

### 3.2 H-B2-D · Response packets without state

- **FACT (synthetic counterexample).** Two silo histories have the same mass and 5% bulk assay, with equal 2% and 8% lots. A preferential channel at the outlet can discharge 2% or 8% first depending on fill order and flow path. At a synthetic 6% constraint the stock can look usable while the immediate withdrawal fails. A mass-only response packet must cover both outcomes. Changing the packet key to include access and history adds the state this hypothesis omits.
- **FACT (synthetic counterexample).** Monodisperse 20 µm material and a 25/75 mass mixture of 10/30 µm material each have an inverse-size surface proxy of 0.05 µm⁻¹ at equal density and shape. The mass below 15 µm is 0% versus 25%. This disproves identical PSD from identical idealized surface. Actual Blaine is an air-permeability test. Qualify the PSD-to-hydration or strength effect using independent lab data before assigning an effect size.
- **DESIGN.** Retain packets where the decision interval is narrow enough and current state lies inside the tested domain. They can be conservative fallbacks for scheduling or observations. Wet-lot, silo, refractory and volatile histories remain explicit.

### 3.3 H-B2-C · Detailed multiphysics on every event

- **FACT.** The FrankenSim pin contains `crates/fs-conduction/src/transient.rs:288,296,411,478` for implicit time stepping and capacity-aware marching. The capability registry marks thermal conduction L2 (E136). Availability of an integrator says little about kiln coating, clinker kinetics, or concrete boundary coefficients.
- **FACT.** `crates/fs-thermochem/src/equilibrium.rs:1–10` bounds ideal-gas equilibrium. `crates/fs-thermochem/src/stoichiometry/minerals.rs:404,1141` has magnesite calcination. E143–E144 find no calcite calcination card. E158–E160 provide low-temperature property anchors and mixed-reference reaction arithmetic. Calcite heat-capacity coverage ends at 500 K in the cited pack. A production heat balance needs admissible high-temperature cards, a compatible enthalpy datum and actual process closures.
- **FACT.** `crates/fs-material/src/comminution.rs:68,199` guards the uncorrected Bond model at minimum P80 of 70 µm (E138). A 30 µm finish-grind fixture falls outside the model. `crates/fs-material/src/healing/kinetics.rs:1–16,60–73` implements a polymer welding dose with supplied shift parameters (E139–E140); §6 uses concrete maturity as its own measurand with validation against temperature-age data.
- **FACT.** E150 and E162 give 97.20% unstated uncertainty across matdb and 0 of 162 sampled finished cementitious-product claims with stated uncertainty. E146 verifies refusal of strength extrapolation across age or w/c. E163–E164 document split vocabulary and missing clinker/SCM/refractory coverage. These are constraints on parameter identification even if every kernel is callable.
- **DESIGN / Fermi.** A detailed kiln example of 100,000 cells, 30 nonlinear sweeps per 10 s simulated update and 1,000 primitive operations per cell-sweep costs about 548 CPU-days over 365 days at 200 million operations/s. This is a stated example, independent of actual CFD benchmarks. A spatial reference for a few tagged episodes is credible. Per-season detailed CFD needs independent evidence of ranking benefit and measured execution cost (§6.9).
- **FACT.** The CEMCAP D4.1 team generated published mass and energy stream tables for a dry five-stage PH–PC line from two model implementations. This supports a benchmark at the stage boundary. Both are model outputs and share reference design assumptions. [CEMCAP D4.1, §§2–3](https://www.sintef.no/globalassets/sintef-energi/cemcap/d4.1-cemcap-cement-plant-without-co2-capture_rev2.pdf)

### 3.4 H-B2-B · Try to falsify the reduced-order families

- **FACT (analytical limit, synthetic inputs).** For 1 kg per update of fresh input, volatilization and capture each 0.99, and effective gas bypass 0 versus 0.05, the steady circulation factors are 50.25126 and 14.51273. With bypass, clinker/bypass/stack outputs are 0.145127/0.718380/0.136492 kg per update. Closure residual is +1.22×10⁻¹⁵ kg. Without it, outputs are 0.502513/0/0.497487 and the residual is +5.55×10⁻¹⁶ kg. A correct steady limit is a necessary KAT. It leaves timing, deposited inventory, sulfur chemistry and transient thermal cost unresolved.
- **FACT (arithmetic).** E159 inputs produce +178.308 kJ/mol at the stated formation-enthalpy reference temperature, about 1.78 GJ/t calcite. Mixing baselines and extending the cp tables to reaction temperature require separate validation (E159–E160). For E268 inputs, Eq. H-3 gives 0.52663 t process CO₂/t clinker before CKD and raw organic-carbon terms. [40 CFR 98.83, E267–E268](https://www.law.cornell.edu/cfr/text/40/98.83)
- **FACT (illustrative curve inputs).** At 7 d, a rational strength–age curve with a = 4 and b = 0.85 gives 0.70352 times the reference strength. The fib-style curve with s = 0.25 gives 0.77880. A threshold at 0.74 of the reference strength flips. A shared hydration clock and a tuned 28 d point leave earlier decisions unidentified. Standard coefficients and validity bands in R7:484–507 are [U] pending licensed primary text. These numbers compare formulas only.
- **FACT.** A free 1,030-row concrete strength dataset (E339) includes ingredients and age with a compressive-strength outcome. Its published field list lacks load transit, calibration of aggregate probes, site temperature histories and matched structure measurements. Dataset performance can support a reference-class bound over interpolated recipes. It cannot independently qualify field release. [UCI Concrete Compressive Strength, DOI 10.24432/C5PK67](https://archive.ics.uci.edu/dataset/165/concrete+compressive+strength)
- **FACT.** E247 was measured on self-selected award applicants and a subset of mixes. E254 resolves a calculation under i.i.d. assumptions. E249 documents companion testing practice, while the pane has no paired field evidence that identifies the magnitude or direction of any given lab's bias. No independent plant replay was completed. This prevents promoting H-B2-B beyond a provisional architecture.
- **FACT (execution).** Ran a single inline `python3 -I` probe from the Brenner workspace using stdlib `exp`, `erfc` and `sqrt`. Inputs and outputs are given above and in §6.9. It also returned `erfc(1) = 0.1572992`, `70 °C = 158 °F`, and `35 °F difference = 19.4444 K`. No solver, world generator, cargo build or external dataset fit was run.

### 3.5 Source audit

- **FACT.** Reviewed the question of record, B2 order, MOR_CASE header/decision/limitations/corrections, physical methods and data in Parts A–C. Claim precedence comes from E016–E023, E034 and pinned mining plan lines 568–612 and 675–725. The plan type is the precedent. E056 records a different code type.
- **FACT.** R2 §9.1–9.3 supplied the recommended task shapes and probes. The question of record supplies the controlling FC-3…FC-5 numbering. R3 §§2, 4, 6–7, 10 supplied kernel and card leads. R7 §§3.a, 3.c–i and 3.n supplied model candidates. R6 samples and MOR rows E274–E275, E298–E306 supported the public-data boundary. The owner's DR kiln/concrete process and QC sections informed decisions. AGG-R1 §3.6 supplied the separating-observation pattern.
- **FACT.** `crates/fs-porous/src/lib.rs:4–16` describes conservative 1-D ALE multiphase reactive porous-media transport. The explicit dilute Fick plus independent linear/Langmuir binding implementation is instead in `crates/fs-material/src/porous/wet/liquid/transient/solute.rs:1–18` (E141). These are distinct reuse candidates.
- **FACT.** `crates/fs-material/src/slurry/rheology.rs:1–15,203–212` implements steady caller-parameterized Herschel–Bulkley (E142). NIST's experiment supports relating slump to yield stress in its tested domain and adds timed observations to infer viscosity. [Ferraris and de Larrard](https://www.nist.gov/publications/modified-slump-test-measure-rheological-parameters-fresh-concrete)
- **OPEN.** Full ACI 209/fib/ASTM clauses, numerical kiln kinetics and wear priors, CEMDATA redistribution rights, and tool qualification remain [U]. No production coefficients or certification status are derived from them.

## 4 Self-attack

**HYPOTHESIS.** H-B2-B could create a spurious consensus if both families fit the same noisy strength proxies, inherit the same undetected handling bias, or differ only in parameters. Agreement between families reveals sensitivity to the tested choices. A shared omission can still reverse both. Mill power and Blaine alone confound separator drift with grindability. Shell temperature alone confounds coating, cooling and lining thickness. An apparent improvement in acceptance driven by sample handling can hide a worse physical mix.

**DESIGN.** Freeze a small reference lane excluded from parameter fitting, family selection and acceptance-band setting. For FC-1 hold out paired moisture/scale checks and an entire source-by-temperature episode with matched delivery observations and breaks. For FC-2 hold out a fuel/bypass transition with hot-meal chlorine, clinker/free-lime assays and a separately measured energy stream. Separate by plant, material source and campaign where data permit. Keep poorly identified endpoints as flip margins with probability unstated.

**KILL CRITERION.** Abandon a decision family's reduced-order promotion if both frozen families are on the wrong side of a hard gate on a credible independent replay, or both reverse a consequential action against independent evidence outside the preregistered margin. Quarantine that action while selecting the cheapest separating measurement. One family failing is a reason to withhold pooled promotion and diagnose the regime. Expanding the state requires demonstrated direction recovery on a new withheld case. Where identifying data remain inaccessible, use a scenario-only or fixed baseline action.

## 5 Verdicts and bead updates

| Hypothesis | Bead | Verdict | Role |
|---|---|---|---|
| H-B2-A | `bb-hkj` | KILL · high confidence | Simplest exposed forecast and null comparator. Its structural sufficiency fails phase, moisture and history counterexamples. |
| H-B2-B | `bb-n0v` | SURVIVE (amended) · medium confidence in design | Recurring sealed worlds with independent closures, conditional decisions and explicit unidentifiability. No real-world predictive qualification. |
| H-B2-C | `bb-5fo` | DOWNGRADE · medium confidence | Offline conduction, axial kiln and materials reference cases. Reconsider event-path use only on demonstrated decision impact and measured budget. |
| H-B2-D | `bb-s45` | DOWNGRADE · high confidence | Bounded forecast/fallback region where latent state remains immaterial to the tagged action. Counterexamples defeat use as the common world. |

## 6 Recommended design

### 6.1 State, execution and fidelity

**DESIGN.** These are logical module boundaries. B1 owns the final crate split and dependency pins.

- `fconc-physics` owns basis conversions, stream algebra, physical laws, stable transition interfaces and a lot ledger.
- `raw`, `pyro`, `finish`, `stock`, `batch`, `fresh`, `hydrate`, `thermal` and `durability` are internal modules. Build each only when its decision arrives.
- `fconc-observe` owns measurement channels, method metadata, calibration, availability and observation-to-Claim projection.
- The B3 sealer owns the private world state and member parameters. Its worker contract accepts an allowed simulated action and returns timed observation events. Public forecasts use only anchored observations and versioned public operator models.
- B4 consumes bounded throughput, forecast quality, stock and cost-relevant energy/material flows. B6 owns interpretation of acceptance, permit and method rules. The physical worker emits the measurands and missing-evidence states those guards consume.
- Material/property IDs cross the aggregates seam by content hash. A moisture stream has collection time, support, method, dry-basis convention and staleness. No aggregate extraction model is needed in B2.

| Interface | Minimum payload and rule |
|---|---|
| `MaterialLot` | Lot/version ID, stage, source and parent receipts, component masses, wet/dry basis, sampling support, residence or cast history, reference card IDs. Child lots come from transfers, splits, merges and reactions. |
| `StreamDelta` | Transaction key, from/to node, interval, mass by constituent, optional enthalpy anchor, reaction and bound-reference IDs, marketable/held/disposed status. The event commits once across source and sink. |
| `ProcessKernel<S,A>` | State + admitted simulated action + resolved exogenous events + typed elapsed time → candidate `Transition` with storage changes, streams, residuals and scheduled events. Validate before commit. No external writes. |
| `ObservationModel` | Method, sampled entity/support, bias state, precision, censoring and schedule. Draw observation at collection, reveal after availability. Never substitute exact latent state for unavailable assays or instrument output. |
| `PhysicalForecastRequest` | Anchor, supported action set, horizon, requested measurand/support, family of public cards. Returns Claims plus governing bounds and missing-measurement hints. |
| `WorldFamilySpec` | Counterfactual regime, structural law IDs, parameter bounds and validity domains, randomness namespaces, observation-process profile, challenge action set, separating observation. Freeze and commit before replay. |

**DESIGN.** Rung 0 serves transparent, cheap agent models and known bounds. Rung 1 is the sealed reduced-order ensemble. Rung 2 runs independently in validation or material qualification. A higher rung is warranted when the cheaper bound straddles an action margin and the needed observation exists. A separate correctly specified member tests mechanics and observability. Independent structural members vary the law and history, such as a lagged recycle pool versus explicit deposits, or time-temperature dose versus distinct binder reaction clocks.

**DESIGN.** Action-independent random inputs are keyed by scenario, entity and event identity so competing policies share weather, blind-lot effects and assay shocks whenever their supports match. Keep world-family choice, shock realizations and latent parameters private. An ineligible transition produces a typed refusal or a virtual operational outcome; the solver cannot silently clip a mass deficit into saleable product. State rolls back atomically on failure.

### 6.2 Quarry, blending beds and raw meal

| Link | Sealed truth | Agent-visible and separating observation | Fidelity and action |
|---|---|---|---|
| Quarry bench | Correlated spatial domains with facies boundaries, moisture, Ca/Si/Al/Fe/Mg oxide equivalents, S/Cl/alkalis, carbonate fraction, LOI, coarse calcite/quartz and grindability. Preserve closure via endmember masses or an admissible compositional field. Alternate smooth and abrupt-contact worlds. | Assay composites and reserve intervals by support, with delayed XRF, survey and moisture readings. Drill/channel composites and paired LOI separate oxide drift from sample-support error. | Domain- and bench-lot extraction for raw mix and correctives. Stratification matters before cell resolution. |
| Blending bed and raw silo | Stack/reclaim by named layers and access paths with covariance carried across time. Alternate staged mixing versus selective reclaim; correlate moisture and chemistry within lots. | Dry-weighted blend expectation and variability range, lot assays, reclaim tonnage. Paired source and outlet samples across a reclaim transition identify homogenization. | Simulate tonne-scale lot parcels and transition episodes. A bench mean alone conceals variability and wet-feed limits. |
| Raw mill and meal | Mill drying load, raw grind residue and recycle with circuit power, throughput and moisture-dependent bottleneck. Whole process tracks carbonate versus returned dust and fuel ash. | Dry-basis linear mix windows, residue and power observations with lag. Monitor paired feed/meal PSD and chemistry around a source change. | Blend LP for permitted material ranges, correction availability and fuel-ash scenario. Raw grind Bond card usable only inside its domain. |

**DESIGN.** Let `x_i` denote dry mass available from lot i over a fixed operation window. Use one recorded oxide/ignition basis and write C, S, A and F as linear sums of the appropriate oxide mass equivalents. Set `D=2.8S+1.18A+0.65F` for the chosen versioned LSF convention. Enforce positive denominator lower bounds on accepted blends.

- LSF window [L,U] becomes `100C − L·D ≥ 0` and `100C − U·D ≤ 0`.
- SM window [L,U] becomes `S − L(A+F) ≥ 0` and `S − U(A+F) ≤ 0`.
- AM window [L,U] becomes `A − L·F ≥ 0` and `A − U·F ≤ 0`.
- Add dry mass demand, lot capacities, moisture/drying load and separate MgO/alkali/Cl bounds. The recipe pins sulfate adjustments, LOI/ignition basis, and placement of return streams. Fuel ash or return-rate uncertainty belongs in explicit scenarios when calculating kiln-feed/clinker targets.
- Robust feasibility evaluates each admitted joint assay scenario or bounds with composition constraints. Independent extrema of every oxide can describe an impossible lot. A denominator crossing zero, missing moisture or ineligible material basis refuses a definitive feasible blend. Formula references and typical plant windows in R7:196–229 remain [U] for default operating values.

### 6.3 FC-2 pyroprocess, clinker and campaign state

| Link | Sealed truth | Agent-visible and separating observation | Fidelity and action |
|---|---|---|---|
| Preheater | Grouped cyclones with gas/solid temperatures, material hold-up, dust capture and return, air in-leak and fan/draft ceiling. Alternative has separate cold/hot delays and nonlinear leak episode. | Feed, temperature, differential pressure and kiln/raw-mill status with sensor error and outages. Independent gas/solids samples and fan curves distinguish leaks from fouling. | Resolve draft, raw drying and restriction of feed before fuel/throughput optimization. |
| Precalciner | Calcination fraction, fuel ash/moisture/LHV, heat release and O₂/CO; compare temperature/residence closure with CO₂-pressure and particle-size-dependent kinetics. | Metered feed/fuels and gas indications, lagged LOI or hot-meal calcination estimate. A feed/fuel transition with paired samples separates the laws. | Minute-scale bounded states and heat capacity. Reconcile fuel quality, duty and constraint changes by regime. |
| Kiln | Countercurrent solids, gas and coating groups, thermal inertia and residence distribution, burning-severity proxy, reducing episodes and probabilistic phase/free-lime outputs. Second family uses an independent lagged burnability model, with explicit uncertainty on ash and coarse raw minerals. | Stream balance, trends in temperature/drive/O₂/CO, assay free lime with delay and bias. Paired clinker assay and thermal transition identify the marginal fuel response. | Several control volumes plus dynamic delays for fuel, quality and campaign scheduling. Axial/cross-section or CFD episodes belong to a reference lane for action reversals. |
| Cooler | Clinker thermal inventory, bed/grate efficacy, air leakage and recoverable secondary/tertiary air. Compare effective heat transfer with a two-bed channeling/constraint variant. | Estimated recuperation factor, clinker outlet and secondary/tertiary-air temperatures; recover gas/solid flow rates from tests. | Treat recovered air as an internal heat transfer. Cooler capacity/drop in recovery can bind alternative fuel and throughput before the kiln's nameplate. |
| Volatiles and bypass | Separate Cl, S, Na, K pools, recirculating dust, deposits, bleed and kiln/stack exits. Alternate lagged recirculation and hysteretic deposition/release, with reducing-zone sulfur response. | Quasi-steady element balance and per-lot bounds, hot-meal/bypass analyses and pressure alarms with latency. Assays before and after a fuel/bypass transition separate buildup and temporary carryover. | Include bypass heat and dust disposal, permitted range and flag for planned clearing. A temporary calm stack can coexist with growing internal stock. |
| Refractory and coating | Per-zone wear/thickness distribution and coating, thermal cycling and discrete spall, outage repair receipts. One family uses cumulative wear and age hazard; the other competing shock/spall risk. | Hours, outage inspections, shell-scanner support, hot spots and recent deviations. A shutdown thickness map distinguishes insulation/coating from lining damage. | Month-scale campaign decisions use persistent condition and explicit terminal outage exposure. Shell temperature alone leaves degradation unresolved. |
| NOₓ/SO₂/Hg | NOₓ as load, flame-temperature/O₂, fuel nitrogen, staging and abatement response. SO₂ as feed/fuel sulfur, reducing events and capture/re-release. Hg as fuel/raw feed, filter/dust capture and delay with mill-on/off effects. Include measurement downtime, bias and reporting basis. | Observed CEMS or permitted test results at applicable support plus a conservative forecast distribution, including averaging windows and missing coverage. Fuel assays, raw mill status, reagent and dust data separate production from measurement shifts. | Preserve each pollutant's response to fuel, bypass and raw-mill state. A planning estimate cannot resolve permit applicability or replace measured compliance evidence. E263, E265, E343–E344. |
| CO₂ | Carbon partitions by raw carbonate, organic/raw carbon, fossil/biogenic fuel, clinker/CKD/outflows and exhaust. GHG reporting and inventory calculators consume the appropriate measured and modelled supports. | Process, fuel and reported series as separate Claims. Report split/uncertainty by source. Eq. H-3 requires carbonate-derived oxide portions. | Carbon and energy balances at validated stage/period; retain distinguishable CKD and bypass streams. Emission factors are basis- and period-specific (E267–E275). |
| Clinker phases | Project Ca/Si/Al/Fe/Mg/sulfate inventory into feasible phase distributions including solid-solution variation, free lime, periclase and residual phases. One member uses process-conditioning over a constrained phase map. A second uses oxide-constrained independently fitted QXRD endmembers with cooling histories. | XRF, Bogue labelled potential, free lime and periodic QXRD with method covariance/support. Certified clinkers test phase observations. | Track phases when setpoint or lot assignment alters plausibly observable free lime/strength. Hard-refuse use of potential chemistry as measured phase abundance. |

**DESIGN.** Independent residuals cover total mass, conserved elements, reference enthalpy and persistent storage. For each node require opening + external in − external out = closing after internal cancellation. An element ledger uses species masses with stoichiometry, not oxide percentages summed across reactions. Use a single enthalpy basis end to end. A sensible-enthalpy formulation charges explicit reaction and fuel terms; a formation-enthalpy formulation carries chemical enthalpy in its streams. Every reference case states which convention, stack moisture/basis, LHV versus HHV and treatment of dust and air. Enforce passthrough or shutdown as an explicit state.

**DESIGN.** A volatile equilibrium check uses `r = εψ(1−b)` and `K=I/(1−r)` when `r<1`. Its dynamic counterpart updates stored mobile or deposited mass and posts the bleed each step. A setting near unity with insufficient measured outlets gives a flip margin or an indeterminate steady state. Heat integration, emissions attribution and dust mass must close simultaneously.

**DESIGN.** Process CO₂ generated from raw carbonates is physically accounted independently of the reporting estimate. Cross-check CaCO₃ stoichiometry and applicable Eq. H-3 (0.785 and 1.092 for carbonate-derived oxide), then add separately supported CKD and raw organic-carbon terms if using E267's reporting boundary. Oxygen consumed and products formed enter total mass once. Measured stack CO₂, predicted emissions and an allocation to a product have separate IDs and support.

### 6.4 Finish mills, silo inventory and SCMs

| Link | Sealed truth | Agent-visible and separating observation | Fidelity and action |
|---|---|---|---|
| Finish milling and separators | Cement-component size bins with grinding/selection-breakage and Tromp transfer, residence/changeover state, gypsum dehydration alongside temperature, media wear and limestone preferential grinding. Alternate compact PBM and a separately fitted size-bin response with distinct separator drift. | Shift kWh/t, tonnage, Blaine, residue, SO₃ and sometimes PSD with method errors. Finite, fitted recipe-specific throughput/kWh map and mortar strengths. Measure paired separator inlet/coarse/fines and product PSD during one changeover. | Retain PSD information sufficient for strength and water-demand decisions. Add mills' component material balances, sulfate/limestone content and carryover. Do not force fine Bond evaluation. E138; published PBM family in R7:420–465 [U] for coefficients. |
| Cement quality | Link phase/size fractions, sulfate balance, limestone and storage to a correlated latent lot response, calibrated on mortar tests and separate concrete outcomes. Include fineness interaction and source drift. | Mill certificate and periodic Blaine/PSD/mortar tests with their own collection support. Early mortar strength makes a weak prediction of concrete, with a separate validation record. | Sets valid FC-2 product schedules and supply knobs for FC-1. Fit a monotone/local law only inside its measured range. Equal Blaine cannot guarantee equal downstream water demand or strength. |
| Clinker/cement silo and terminals | Maintain true mass by family/lot, heel/stagnant fraction, channel and layer access, pile density and sensor angle, moisture/caking risk. Use mass-flow versus funnel-flow worlds and named loadout paths. | Belt/scale receipts and loadout, level-to-volume calibration with uncertain density, estimator range for accessible and total mass. Compare loadout assays and radar/weigh-reconciliation over a fill/drain cycle. | Detect stockout, changeover contamination and captive inventory. Two compartments or ordered parcels suffice until independent loadout evidence requires a fuller residence kernel. |
| SCM source and lot | Dry mass, chemistry/mineralogy, glass/phase fraction, fineness, LOI, moisture, source drift and material-specific reactivity with time and cure history. Heat, strength and durability depend on binder and admixture interaction; filler/dilution and reactive contributions are separate. | Source/type, certificate, bounded effective-reactivity proxy conditioned on mix and age, optional R³ heat or bound water and activity/mortar tests. Measure an SCM lot series crossed with binder and temperature to identify an interaction. | FC-1 mix and FC-2 blending decisions use SCM lot qualification and validity windows. Missing performance evidence bounds a scenario or keeps the qualified recipe. Shipment tonnage does not infer reactivity (E304). [RILEM TC 267-TRM phase 2](https://link.springer.com/article/10.1617/s11527-022-01928-6) |

**DESIGN.** Track mill specific electricity and separator circulating load as ratios of additive numerators and denominators. Sulfate, clinker contribution and PSD bins are mass-weighted with component/basis metadata. Blaine includes a test method and calibrated mapping. Transfer arrives with a cement-lot certificate and uncertainty at the concrete plant. Customers can have different access to the same physical lot in affiliated and external supplies.

### 6.5 FC-1 batching, fresh concrete, heat and strength

| Link | Sealed truth | Agent-visible and separating observation | Fidelity and action |
|---|---|---|---|
| Batch and moisture | Per-lot actual aggregate dry mass, accessible/absorbed water, live binder masses, admixtures/washwater, scale gain/tare/settling/carryover and correction events. Compare random drift with correlated bin and wet-stockpile shifts. | Ticketed weights, probe estimates, correction receipts and quality bands with calibration date. Paired test weights and oven-dry grab samples at source changes separate scale and moisture. | Resolve effective w/cm, billable yield and overbatching outcomes on each load. Missing valid moisture basis retains uncertainty or a qualified fixed recipe. |
| Fresh workability and air | Load age from first batch-water contact under the recipe's clock, concrete temperature, time-temperature history, static/dynamic yield stress, viscosity, thixotropic state, slump, air and mixing/shear history. One family uses state-dependent buildup and reversible shear; another uses a separate reaction-driven slump-loss and air-decay kernel with material compatibility shifts. | Batch/arrival/discharge times, truck sensors where mapped, sparse measured slump/air/temp and cheap time-temperature retention curves by recipe. Paired plant/site tests across wait and hot-route regimes distinguish retention from measurement artifacts. | Dispatch delay, staging, mix choice and acceptance risk require event-age and workability. Use seconds to minutes and analytical jumps between events. Authorized add-water events transfer mass, continue ageing, update all linked quality outcomes and preserve authority records. E250–E252, E258–E261. |
| Hydration heat | Per-binder reaction fractions, temperature and humidity histories, setting and cumulative specific heat. Compare calorimetry-fit Arrhenius progress with independent clinker/SCM clocks and self-desiccation/early-temperature effects. | Versioned heat curve for qualified lot family, temperature logger and simple maturity only where calibrated. Compare calorimetry and adiabatic/semi-adiabatic or field temperature traces from independent mixtures. | Ordinary load decisions can update cumulative states at events. Use an explicit heat source when temperature changes curing or placement choice. [Schindler and Folliard, primary abstract](https://www.concrete.org/publications/internationalconcreteabstractsportal/m/details/id/14246) |
| Strength development | Distinct specimen and placed-material supports. Latent strength depends on actual batching, specimen curing, field curing, chronology, consolidation and source. Competing members allow equal maturity to yield different development when material or first-day temperature history differs. | Mix-specific maturity fit, or a generic strength–age sensitivity band used within declared domain. Delayed standard-cured cylinders, field-cured companion specimens and separately mapped cores. Compare blind companion tests and controlled placements to estimate bias. | FC-1 target mean and variance, quality cost and scheduled resolution. Age 28 d is a test protocol time, not a reason to step every load each simulated minute. Keep tests pending beyond season cutoff for B3's rule. E241–E255 and E339. |
| Mass concrete | Reduced central/surface/edge thermal cells with placement sequence, heat, air/ground/form convection, insulation, weather and optional cooling. Alternate boundary/contact and heat-rate families. Small geometry-specific detailed solver checks hot spots. | 1-D geometry-bounded estimate, center/surface thermocouples with placement support, predeclared thermal screen and margin. Reconcile time-aligned traces at center, surface and edge. | Turn on for placement temperature, insulation, cooling or pour staging decisions. Local maxima and transient gradients decide the action. Result is a thermal-risk Claim, with geometry and limit registry. E257. |
| Precast/prestressed beds | Boundary-controlled curing with bed location, ramp/hold/cool and timing relative to set, near-surface and cold-spot temperatures, temperature-dependent strength, chamber leakage. Distinguish stripping and prestress-transfer outcomes from a single enclosure temperature. | Sensor maturity at supported locations, mix-specific release relation, companion breaks and specified stripping/transfer thresholds. Calibrate on controlled trials with ordered cure blocks. | Promote one geometry and one curing regime first. Stripping and transfer use separate authorized requirement/measurement pathways. No release inference from chamber setpoint alone. |

**DESIGN.** For aggregate dry mass `D`, total moisture `m` and absorption `a` on dry basis, wet mass is `D(1+m)` and SSD target is `D(1+a)`. Above SSD, add surface water `D(m−a)` to effective water. Below SSD, account for reservoir uptake over the mixing/transit period, bounded by the absorption deficit. The simple SSD correction uses full deficit; the sealed alternative delays uptake. For multiple lots, sum dry-basis contributions and all admitted water sources, then divide by actual cementitious mass to get the physical w/cm. If a contract uses a different accounting of SCM or water, give that ratio a separate definition. Entrained air changes density/yield, not the mass ledger's liquid-water quantity.

**DESIGN.** Slump is an observed response of a method and mix. A calibrated observation map can use yield stress, density and the test protocol. Air depends on ingredient compatibility, temperature, mixing/transit and hold. Retain an independent viscosity state when discharge/pumpability affects the decision. Conversions from slump to yield stress and air from torque require independent validation. Use calibrated fresh-density estimates to derive yield and returns from mass and avoid selling air or excess water as extra binder.

**DESIGN.** Use Nurse–Saul time-temperature factor `Σ(T−T₀)Δt` on its admitted range or Arrhenius equivalent age `Σexp[−E/R·(1/T−1/T_ref)] Δt` with absolute temperature. These are clocks. A validated mix-specific strength relation translates the clock into a predicted measurand. ACI 209-shaped rational and fib-shaped exponential age curves give simple sensitivity comparisons, and the fib form can take a versioned adjusted age. Check normalization at reference age and cure before importing published constants. Use a Schindler–Folliard style heat closure as a candidate for bounded cement/SCM regimes, and an independent reaction-clock model for alternate truth. Strength curves are separate from the heat source, and 28 d fit quality alone cannot admit a stripping calculation. Full standard editions and usage remain [U]. [NISTIR 4819](https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nistir4819.pdf)

**DESIGN.** For mass concrete integrate `ρc_p ∂T/∂t = ∇·(k∇T) + q_hyd`, with `q_hyd` from binder content times heat-release rate. Track sampled maximum temperature and paired center-to-surface history to the end of the relevant thermal cycle. E257's ACI FAQ gives nominal 70 °C (160 °F) and 35 °F (about 19 °C) differential for SPEC-301-20. Register the contract's adopted unit system and limits verbatim with edition and support. The paired values are rounded specification equivalents. Near a threshold, use its governing declared units and uncertainty rather than applying both numerical pairs. For the synthetic SI test case bind an explicit 70 °C peak and 19.444… K differential from the requested 35 °F. Escalate geometry/cure if a plausible reference crosses a limit. An unverified governing threshold yields Indeterminate for the requirement. [ACI mass concrete FAQ](https://www.concrete.org/frequentlyaskedquestions.aspx?faqid=12)

**DESIGN.** FC-1 decision cost includes permitted trial/QA and callbacks, endpoint delays, material cost and exposure under the sealed scenarios. Maintain test results in their original supports. Model common bias and correlated outcomes by project/day, lab/technician, batch lot and curing group. A few tests on the same load do not multiply independent experiment count. A simulated reason for low strength can affect how the system chooses a follow-up sample, while B6 defines what the contract can conclude.

### 6.6 Durability activated by exposure and decision

| Mechanism | Sealed truth | Agent-visible and separating observation | Decision-relevant fidelity |
|---|---|---|---|
| Chloride ingress | Finite volume in the cover, with diffusion aging, stochastic cover, linked saturation/weather, time-varying surface exposure and explicit binding. Include alternate cracked/high-diffusivity paths when in scope. | Fixed-boundary `erfc` or time-dependent effective diffusion screen with known supports. Profile depths, cover survey and binding/transport tests separate exposure from matrix diffusivity. Never equate a charge-passed proxy with diffusion coefficient. | Enable for marine/deicer mix or asset cases. At constant D, zero initial Cl and constant surface C, require `C/C_s = erfc(x/(2√(Dt)))`. An aging law uses integrated diffusivity under the applicable boundary. [FHWA chloride report](https://www.fhwa.dot.gov/publications/research/infrastructure/structures/chlconcrete.pdf) |
| Carbonation | Reaction-front state with curing, RH and CO₂ histories, binder buffer capacity and variable cover. Alternate sheltered exposure and variable wetting. | `k√t` screening interval and exposure class, with site cores/depth to check transfer. Use physically relevant cover minima and boundary histories. | Use only if exposure and binder change the asset choice. [FHWA corrosion review](https://www.fhwa.dot.gov/publications/research/infrastructure/structures/04093/01.cfm) |
| Alkali–silica reaction | Lot-linked aggregate reactivity, available alkalis, SCM mitigation, saturation and temperature jointly drive expansion proxy. Separate initiation and later strain. | Qualification status plus bounded, method-specific accelerated mortar/prism evidence and uncertainty on interpretation. Alternative threshold-and-incubation law flags plausible slow reaction. | Mix eligibility, mitigation or long-horizon scenarios. Accelerated tests have test support. Preserve long-horizon state as unidentified if expansion evidence fails to transfer. |
| Freeze–thaw | Saturation, air-void spacing, cycles, maturity and deicing exposure drive degradation/scaling. Alternate critical saturation and cyclic-damage laws. | Fresh air for process control, distinct hardened air-void and test-cycle observations plus exposure classification. Paired tests distinguish air loss from spacing variability. | Drive cold-region quality choices, for which percent air alone leaves hardened durability uncertain. A test result carries its cycling protocol. [FHWA-ASTM test crosswalk](https://www.fhwa.dot.gov/publications/research/infrastructure/structures/05056/chapt5.cfm) |

**OPEN.** Effective site coefficients for diffusion, carbonation, ASR expansion and frost-damage clocks lack a qualified joint reference set. General-purpose models or published method tests can support comparisons in specified settings. Carry lower/upper limits or Indeterminate when exposure, aggregate history or material regime is unknown. No generic durability score is accepted for material qualification. Life-365, ConcreteWorks, VCCTL and CEMDATA18 remain potential independently governed reference tools (E341–E342). Their availability does not qualify either the code or use of its data.

### 6.7 Kernel reuse and new implementation

| Existing asset at `09fa00f3` | Reuse posture, subject to B1 compatibility and licence ruling | Build or validate in FrankenConcrete |
|---|---|---|
| `fs-thermochem` thermodynamic cards, species enthalpy, reaction bookkeeping and ideal-gas tools (E143–E144, E158–E160) | Property/reference checks and permitted offline oracle. Reuse named constituents with matched reference, phase and temperature support. Gas equilibrium is a check on a declared regime. | Calcite calcination and heterogeneous kinetics, stage residence and process laws, cement fuel/ash/moisture property cards, cooling and emissions/volatile closures. Coal/fuel data need their own route. |
| `fs-conduction` transient BE/CN and capacity/source support (E136, E143) | Offline conduction reference with fixed material and boundaries, and compatible isolated worker if approved. Run time/mesh refinement plus a pure conduction limit. | Hydration heat coupling, contact/conditioning boundaries, aging properties, precast bed/placement state and small local heat kernel for repeated season steps. |
| `fs-porous` solver and `fs-material` dilute solute laws (E141) | Independent conservative storage/transport reference and explicit Fick/binding oracle. Start with zero-binding erfc and then manufactured linear retardation. | Cement transport card, free versus total chloride convention, mix-specific binding, saturation/aging exposure, cracks and critical concentration model. Ionic migration requires its own method. |
| `fs-material::slurry::rheology` (E142) | Steady Herschel–Bulkley small oracle and parameter-schema pattern for paste/grout/mixtures in the tested regime. The n = 1 limit checks a Bingham case. | Time-temperature slump/air/structure evolutions, concrete-specific observation and shear history, robust calibrated setting-specific response. |
| `fs-material::comminution` and Arrhenius temperature-shift building block (E138–E140) | Raw comminution oracle within support, and standalone mathematical comparison of temperature-shift sign. | Fine cement grinding with separator mass split. Concrete maturity integrator and strength calibration explicitly typed. |
| `fs-matdb` limestone, kiln feed, gas and some cementitious product data (E145–E164) | Read property IDs and refusal/validity evidence. Treat unstated-uncertainty rows as numerical no-claim for decision use. B1 owns upstream asks and lawful admission. | Concrete lot schemas, explicit uncertainty and transforms, reconciled age/strength vocabulary, clinker phases, SCM, high-temperature/kiln fuel/refractory and hydration/transport evidence packs. |

**DESIGN.** A kernel reference is pinned by code/hash, input set, measured quantity, tolerance, validity and environment. Record independent ancestry of reference data and model. A candidate regenerating its own oracle is circular. Ask B1 for import compatibility only after a known-answer test with defensible inputs. The physical event loop remains operable with local admitted reference cards if sibling runtime closure or approval is unresolved.

### 6.8 Claim contract, support and aggregation

**DESIGN.** Follow the mining **plan** Claim and guards (E016–E023, E056).
Hash a canonical body with subject, quantity kind, unit, support and additivity.
Retain representation, evidence class, uncertainty, validity, provenance, authority,
confidentiality, temporal anchor and supersession. Bind a typed measurand to quantity
and object support. Use exactly one applicable unmodelled-uncertainty term for a
decision-facing Claim. Where reference-class probabilities are absent, record
the action and the flip quantity with probability unstated.

The physical-valid interval, collection time, availability time and record anchor
answer different questions. The as-of projection requires timely availability
and an admitted record anchor. Audit revisions create new records with explicit
supersession. A backfill can reconcile an old period under a newer anchor.
It cannot improve the forecaster's earlier information set.

| Quantity and subject | Measurand and support | Additivity | Evidence class and example |
|---|---|---|---|
| Batch binder and aggregate masses | World, exact lot physical state at simulated batch, or actual sensor indication at a scale/time | Extensive by disjoint events and common basis | ModelledUncalibrated initially for a sealed scenario. Measured for signed, method-qualified scale indication, with calibration uncertainty. Reconciled actual mass is Derived or Modelled*, according to transform. |
| Raw meal oxide and clinker phase fractions | World assay of sample/composite plus derived lot prediction by named recipe and date | Fractions need joint mass-weighted mixing. Oxide equivalent and actual phase mass have distinct quantity kinds. | XRF and QXRD are Measured within sample support. Bogue is a Derived potential index or ModelledUncalibrated estimate if used inferentially. Phase response forecast is Modelled*. |
| Fresh concrete yield or delivered volume | World estimated volume for a load at stated time and material condition. Contract ticket volume separately tied to delivery/order/method. | Derived `yd³ = mass / density / 0.764554858` if mass is kg and density kg/m³. Disjoint volumes can sum under the same reporting convention. Volume is not conserved under mixing, aeration, bleeding, compaction or return. | Measured density or indicated ticket quantity has method support. Derived yield retains density uncertainty and its weakest input class. |
| w/cm, separation fractions, GJ/t, kWh/t and air fraction | World, lot/load/period, method and conditioning state | Ratio of aligned sums when valid. A generic arithmetic average is refused. | Derived only from aligned inputs, with uncertainty. Modelled where any needed latent quantity comes through a calibration/model. |
| Cement mortar strength | Contract or lab method, mortar specimen set with age, mixing, conditioning and method | Nonadditive. Named method mean only within the defined test grouping. | Measured on specimens. Separate model-based downstream transfer to concrete. |
| 28-day acceptance strength test | **Contract**, specimen group from sampled load or pour, method, cure and age | Nonadditive. Use stipulated grouping and consecutive-test rule scope. | Measured specimen breaks and Derived stipulated average, with method uncertainty. A 28-day prediction is Modelled* until resolved against this same Contract measurand. |
| In-place strength, maturity and thermal peak | **World**, material region/geometry, logger/core footprint, age and cure | Nonadditive. Maxima require co-temporal comparable samples and windows. | Logger temperature and core test are Measured at their own supports. Whole-structure inference is Modelled* and needs a transfer law; even a cores result has local support. |
| Refractory remaining thickness and silo accessible mass | World, zone or loadout path and current asset state | Thickness and risk are nonadditive. Accessible mass is additive across disjoint lots under the specified withdrawal model. | Estimator remains ModelledUncalibrated until independent inspection/withdrawal calibration. Assumed in fictional initialization if no anchor. |
| Stack CO₂ and process/carbon allocation | World stream/time/gas basis. Regulatory or product allocation has its own definition. | Additive mass over disjoint windows for aligned boundaries. No adding process-plus-fuel to a total covering both. | CEMS is Measured within instrument support. Subpart H arithmetic is Derived with supported inputs. Assumed clinker quantities yield assumptions downstream. |

**DESIGN.** A raw scale indication, “ticketed” amount and reconciled quantity
may have the same displayed unit and different IDs. Disjointness and
batch-to-test mappings must be explicit. Aggregate moisture percentages, clinker
mineral fractions and CEMS concentrations each have their own allowed weighting
rule. Respect a method-required flow or oxygen correction before deriving
emission inventory from concentration. A measured 28-day Contract result joins
a pre-registered forecast at the same support. It cannot resolve a World Claim
about a whole structure. A signature contributes authority and does not change
the evidence class (E017). Synthetic outcomes stay in their world namespace,
with trace provenance. They never upgrade a real-world parameter or observation.

**DESIGN.** Advance a candidate transition with bounded iterations. An explicit
sink receives returned concrete, washwater, rejects, CKD and bypass dust as
separate flows with lot and appurtenant energy/carbon support. Ledger reversals
are event records. Require nonnegative physical holdings after each committed
split/transfer and close total mass plus conserved elements after reactions
across each supported boundary. Use stable units and a budgeted roundoff policy.
Reconciliation tolerances for observations are calibrated by equipment and
sampling method and are separate from simulation numerical tolerances.

**DESIGN.** Proposed B2 operations for the B7 verb registry are
`physical-state show`, `physical-balance check`, `physical-forecast prepare`
and `material-evidence explain`. These return anchored claims, residuals and
typed issues. Reserve agent-surface authority and names to B7. Example refusals
are BasisMismatch, MissingSensorCalibration, UnidentifiedHistory, UseOutsideDomain
and SupportMismatch. Physical returns, test acceptance, source approval and
emissions applicability expose separate state transitions.

### 6.9 Fermi cost per season

**DESIGN.** Normalize physical cost to a 365-day model year. FC-1 uses 250 dispatch
days. FC-2 covers one year of a campaign; extend by 1.5× for 18 months if event
density stays fixed. One policy × one member × one seed is one season rollout.
Warm-up, queue engine, policy inference, optimization, logging/database and
reference solvers must be measured separately. No amortization across actions
is assumed below.

| Component | Arithmetic (assumed work per event) | Primitive-op equivalents |
|---|---|---:|
| FC-1 load mixing, heat clock and fresh states | 75,294 loads/yr from 640,000 yd³ ÷ 8.5 yd³ (E356) × 16 state/event updates × 800 ops | 0.964 G |
| FC-1 test/prep and pending resolution | Assume 1 sampling group per 8 loads (~9,412 groups) × 4 age or resolution events × 3,000 ops | 0.113 G |
| FC-1 optional thermal placements | Upper illustrative workload of 150 placements × 7 d × 24 h × 4 steps/h × 40 cells × 300 ops/cell-step | 1.210 G |
| **FC-1 total** | **1.077 G without thermal placements, 2.286 G with them** | **2.286 G** |
| FC-2 PH/PC/kiln/cooler | 105,120 five-minute year ticks × 8 effective volumes × 12,000 ops/volume-update including bounded nonlinear closures | 10.092 G |
| FC-2 finish mills | 2 mills × 8,760 h × 12 updates/h × 16² bin interactions × 8 ops, effective PSD per mill | 0.431 G |
| FC-2 other process state | 8,760 h × 64 raw/reclaim, wear, stock, flow or monitor updates × 200 ops | 0.112 G |
| **FC-2 total** | **10.634 G, or about 15.95 G at 18 months** | **10.634 G** |

**HYPOTHESIS.** Assuming 20–200 million primitive-op equivalents per CPU second
gives FC-1 ~11–114 CPU-s per year with thermal placements and ~5–54 CPU-s without
them. It gives FC-2 ~53–532 CPU-s per year, or ~80–798 at 18 months. Nonlinear
branching, transcendental evaluations, data layout and event materialization can
move runtime well outside this band. For a paired baseline/candidate run of
100 seeds on each of two structural families, multiply by 400. With thermal
placements this is about 1.3–12.7 FC-1 CPU-h and 5.9–59.1 FC-2 CPU-h/year.
These CPU costs do not establish the effective sample size or wall time.

**DESIGN.** Report p50 and p95 CPU and wall time by component, max iteration count,
events emitted and retained state bytes. A binary daily rollup suffices for
coarse wear updates away from action boundaries, with minute-scale transient
episodes around fuel, process and product changes. Use sparse timed resolution
for specimen and longer-term events, and near-threshold thermal refinements
only where the result has a decision consequence. Record each sampling and
protocol assumption with the receipt for comparison to a fuller replay.

### 6.10 Gates, bets and kill criteria

**TARGET.** These are proposed engineering admission tests. Freeze units, cases,
bands and reference provenance before fitting. Numerical cases exist for every
class of high-consequence transition. Scoring eligibility is per decision family,
with hard gates independent of ranking statistics.

| Gate and milestone | Arithmetic and required evidence | Failure disposition |
|---|---|---|
| B2-BAL · first implementation of each kernel | 12/12 nominated limiting cases below. Zero unauthorized/premature mutations. Simulated mass/element residual ≤ max(1 mg, 10⁻⁹ × stream scale) per committed event and period after using a separately budgeted accumulation method. Heat residual ≤ max(1 J, 10⁻⁷ × energy scale) at the declared boundary. | Reject transition or kernel. Measurement discrepancies get a separate evidence state, with no balance plug. |
| B2-RANK · before FC-1/FC-2 B3 scoring | 6 action pairs per flagship × 2 structural members = 12 rows per flagship. Require ≥11/12 clear correct directions (91.7%) and ≥5/6 in each member. Zero false favorable decisions on any hard gate. Reproduce each row on ≥20 paired seeds with common exogenous streams. | A row counts only if its effect lies beyond a predeclared physical indifference band and the independent comparator resolves. Unresolved rows are failures of qualification. Withhold the decision slice or narrow it under a revised declaration, and use a new withheld set. |
| B2-DATA · before using a plant-specific predictive claim | One complete held-out regime for each applicable flagship per §4, with observations tied to method/support and an identifying intervention or contrast. Freeze measurement uncertainty and decision margins before examining the holdout. Report count of eligible independent groups and interval coverage. | Uncalibrated/Transferred or Indeterminate. No confidence upgrade from synthetic scoring. Extend only from separable measurement, as a new version. |
| B2-COST · first representative end-to-end replay | 30 full physics-only season rollouts for each flagship on a recorded reference Apple Silicon core and declared version. At least 29/30 (96.7%) ≤120 CPU-s for FC-1 with thermal fixtures and ≤600 for FC-2 year. Also report wall-time and peak RSS. | Profile the largest kernel, replay coarser alternatives against the same tests, then restrict events/rung if needed. Detailed physics enters only after ranking benefit and a measured budget test. |

**DESIGN.** The twelve known-answer groups give a fixed minimum denominator.
These names are artifact descriptions. §3 shows the subset calculated here.

1. Wet/dry/SSD exact conversion plus single-load water closure at equilibrium.
2. Blend LP windows match manual moduli with positive denominators and reject empty denominators.
3. Constancy of total mass and parent provenance under a split, rejoin and returned-load transfer.
4. Calcite stoichiometry and admitted temperature/reference enthalpy anchors.
5. Stage-coupled clean steady heat balance and internal cooler heat cancellation.
6. Volatiles with zero recirculation, finite recycle and the non-finite steady boundary.
7. Discharge histories with equal indicated silo bulk and different accessible lots.
8. Bogue arithmetic on SRM 2686a and typed separation of potential and QXRD.
9. Separator no-breakage and all-pass/all-return mass balance.
10. Equivalent-age identity at reference temperature and acceleration at known warm case.
11. Transient conduction limit with zero source, then insulated-domain heat accumulation.
12. Chloride zero-binding constant-boundary erfc, with positive binding preserving total storage.

**DESIGN.** Seed repeats establish replay consistency and expose variance. They
do not turn twelve distinct rows into 240 independent references. Define a row
by one held-out operating region, direction and family. Select the clear
decision bands before fitting from source uncertainty and action consequence.
Keep hard-gate unknown outcomes separate and count unresolved rows in the fixed
denominator. Example synthetic bands in §3 are deliberately simple and imply
no field eligibility threshold.

| FC-1 action pairs with separating outcomes | FC-2 action pairs with separating outcomes |
|---|---|
| Wet-sand correction vs nominal recipe after a wet-lot switch, checked with paired dry moisture and test-weight measurements. | Layer-aware raw reclaim vs well-mixed corrective, checked against held-out composite feed and outlet chemistry. |
| Early release vs holding under equivalent travel distance and different time-temperature exposure, checked with plant/site slump and air. | Alternative-fuel substitutions at equal priced thermal input with different recovery and ash, checked against LHV, cooler streams and free lime. |
| Adjusted SCM vs qualified base mix with matched target and distinct temperature histories, checked with early/28-day tests. | Bypass vs no bypass after Cl input jump, checked against hot-meal and bleed inventories/assays. |
| Lower target vs added binder under changed measurement variance, checked with clustered independent specimen/companion outcomes. | Continue vs stop campaign when downtime can be shifted, checked with inspection wear and outage evidence. |
| Split/return vs full dispatch, checked with matched mass, density and actual residual load. | Switch finish-mill product vs continue run, checked with power, component PSD, quality cutoff and withdrawal history. |
| Cooling/insulation/staging alternatives at a thermal threshold, checked against independent geometry/time histories. | Purchase vs run with inaccessible or constrained clinker stock, checked by accessible mass, energy and quality balances. |

**HYPOTHESIS.** Early FC-1 value survives after adding a correlated measurement
layer and realistic hot/wet routes. Test at the first FC-1 physical slice using
B2-RANK and a held-out day/source or contract mix family. Kill the improvement
claim if the calibrated independent comparison loses the action direction.
If only an open-data strength curve is available, keep field-specific yield,
workability and acceptance policies inside scenarios.

**HYPOTHESIS.** FC-2 can resolve a campaign fuel choice after reduced-order heat,
volatile and cool-down state are added. Test at the first FC-2 stage-balance
milestone against CEMCAP D4.1 and one independent operational transition for a
plant-specific claim. CEMCAP Table 3.2 reports model-specific heat inputs of
3.197 and 3.135 GJ/t clinker, and total specific CO₂ of 0.8631 and 0.8456 t/t.
Recomputed heat-input ratios are 104.47/32.68 and 104.47/33.51 using its stated
MW and kg/s. Rounded values give about 3.197 and 3.118 GJ/t. The VDZ ratio and
printed specific heat differ by about 0.017 GJ/t. Preserve the discrepancy and
reconcile stream bases before using a strict fixture. For reference comparison
flag any discrepancy above the declared bands and resolve it from the source
tables. The 2% model gap is too large to certify many small fuel-savings claims
(E343–E344). [CEMCAP D4.1, Table 3.2](https://www.sintef.no/globalassets/sintef-energi/cemcap/d4.1-cemcap-cement-plant-without-co2-capture_rev2.pdf)

**OPEN.** Yard geometry, refractory records, loaned historic data, actual runtime
and measurement model fits are unverified here. A synthetic replay can pass
B2-BAL and the orthogonal known-answer cases while B2-DATA remains open.
Where both structural members are wrong or unidentifiable, narrow the action
and freeze repeatable baseline policy. Use a higher-fidelity reference only when
the required input is obtainable and the result would change a named action.

## 7 Flagship check and falsifier (b)

| Flagship | Physical contribution and most important boundary |
|---|---|
| FC-1 metro network | Load-calibrated mass, water, temperature, age and workability tie scheduling and QC to accepted and returned loads. Compare material, sample and site histories under paired policy evaluation. Add thermal mode for the designated placements. E356 supplies scale as a scenario input. |
| FC-2 integrated plant | Quarry and raw blend feed a dynamic kiln/cooler state with wear, recycle and emissions. Finish mills and silo accessible stocks feed product/changeovers and terminal shipments. Stage balances and independently tested responses matter more than piston-scale detail for fuel and campaign choices. |
| FC-3 precast/prestressed | Add constrained beds, per-location thermal histories and mix-specific release strength; carry independent stripping and transfer observations. Creep, camber and longer-term prestress losses are separate decisions requiring corresponding structure-level validation. |
| FC-4 regional integrated company | Pass lot quality, net energy, wear/outage exposure and distinct physical flow/quality Claims into capital and accounting. Transfers preserve mass, batch identity and provenance. Internal transfer prices have no physical effect. |
| FC-5 national twin | Use versioned archetype states and interval capacity/output estimates, with real source resolution at published supports. Aggregate derived CO₂ and shipment outcomes for appropriate scenario/forecast lanes. Plant county, permit, listed capacity and observed shipment support remain distinct. Do not infer exact production by dividing emissions by a default factor. E225, E274–E275, E298, E319. |

**FACT.** Falsifier (b) does not fire for B2. Both quantitative models and public
data exist for narrower decision-relevant quantities. The data supports differ
materially.

| Quantity | Quantitative model and public evidence | Decisive gap and bound |
|---|---|---|
| Process CO₂ per clinker with known raw chemistry | E267–E268 closed form, plus SRM oxide reference vectors and RY2023 facility emissions observations (E274). CEMCAP has worked stream tables for a modeled kiln. | SRM tests the oxide input only; carbonate provenance matters. E275 records reporting CBI. Facility emissions are a different support from independently measured emissions per tonne clinker. Retain site production and carbon fractions as uncertain. |
| Phase estimation | Bogue formula and NIST measured phase references on the same clinker sample. Tests phase/action inference and dataset discipline. | Reference clinkers cannot identify a site's phase dynamics or raw fuel ash. Restrict forecast to potential and bounded calibrated phase transfer, with measured QXRD when available. |
| Age and mix effects on compressive strength | NISTIR 4819 provides published maturity/strength functions and measured data for its mixtures. UCI gives open dose/age/strength data. NRMCA E246–E255 gives measured award-sample dispersion and independently checked acceptance arithmetic. | These do not calibrate a metro's temperature-dependent workability, plant/day/technician variance or in-place strength. Need lot-linked transitions and paired tests. Omit quantitative field prediction until then. |
| Heat intensity, kiln voids and free lime | Retain heat balance and calcination chemistry. CEMCAP offers a reproducible reference, and R7:283–322 summarizes methods. | CEMCAP is model-to-model evidence. No open independent intervention series was found for site's residence, cooler efficiency or free-lime response. Use bound scenarios, acquire a held-out trace for promotion. |
| Chloride ingress and temperature | Fick reference and FHWA lab/field data support bounded transport; NIST/FHWA and ACI anchor temperature-age methods and specified test thresholds (E257). | Exposure transfer, actual cover and curing boundary history may decide one site. No joint source qualifies long-term outcomes for FC generally. Declare uncertainty or narrow to source-like conditions. |
| SCM reactivity | RILEM reports measurements for specific SCMs on R³ methods. E304 supports availability/disposition and source identification. | Disposition records contain quantities rather than performance. Public lab observations do not identify arbitrary lots' mixed-binder field response. Use contract-specific qualification and observed lot IDs. |
| Refractory wear, volatile transients, silo accessibility, load workability and air retention | Generic hazard, mass balances, flow compartments and rheology exist. The paired transient datasets that would fit or score site-specific variants were not located (R7:249–282, 576–595, 762–797 [U] for closure priors). | Without both quantitative and identifying evidence these remain high-consequence open cases. Freeze conservative baseline decisions, offer a flip margin and request the named observation inside the simulation workflow. |

**DESIGN.** The test cases resolve policy comparisons before they qualify
deployment predictions. FC-1 can begin decision tests with sealed loads and the
public specimen references in a properly restricted domain. FC-2 can begin with
stage/stream KATs and known volatile and silo counterexamples. Applying either
to plant-specific field decisions depends on B2-DATA. B5 owns the choice of
program wedge and independent public-lane design.

## 8 Plan-ready summary

- **DESIGN.** Use a conserved material/energy ledger and two structural families
  per enabled physical decision. Put latent state and parameters behind the B3 sealer.
- **DESIGN.** Rung 0 serves public operator models; rung 1 runs reduced-order sealed
  worlds; rung 2 tests action reversals against independent reference cases.
- **DESIGN.** Provisional modules are `fconc-physics` and `fconc-observe`. Expose
  `MaterialLot`, `StreamDelta`, `ProcessKernel`, `ObservationModel` and anchored
  `PhysicalForecastRequest`. `WorldFamilySpec` is sealer-private.
- **DESIGN.** Seed the verb registry with state, balance, forecast preparation and
  evidence commands. Emit typed refusal, next needed measurement and anchor.
- **DESIGN.** Track lot chemistry, moisture, bench/bed stratification and raw-mill
  capacity. Linearize LSF/SM/AM with positive denominators on a pinned dry basis.
- **DESIGN.** Model preheater, calciner, kiln and cooler with coupled balances.
  Add free lime, volatile pools, bypass, refractory wear, NOₓ/SO₂/Hg and process/fuel CO₂.
- **DESIGN.** Keep Bogue potential, QXRD and measured mortar strength separate.
  Carry component PSD, separator split, silo access and SCM lot reactivity.
  SRM 2686a gives 13.779% potential versus 18.68% certified belite.
- **DESIGN.** Carry load moisture, scale bias, age/temp/shear, slump and air.
  Use mix-dependent maturation and independent reaction clocks, and delay breaks.
- **DESIGN.** Activate transient heat when cooling/staging/release decisions need it.
  Bind adopted limit and units. Keep chloride, carbonation, ASR and freeze–thaw
  conditional on material, exposure and an actual decision.
- **DESIGN.** Use thermochem, conduction, Fick/binding and Herschel–Bulkley as
  bounded sources and offline references subject to B1. Add concrete-specific laws.
  Keep the fine-grind Bond refusal and use a dedicated maturity integrator.
- **DESIGN.** Mass and elements close. yd³ derives from mass/density on a stated support.
  Test strength is Contract/specimen. Structure strength is a distinct World Claim.
  Import observation, authority, validity, timing and uncertainty without upgrading class.
- **TARGET.** B2-BAL 12/12 known-answer groups. B2-RANK ≥11/12 per flagship and
  ≥5/6 each member with zero false favorable hard gates. B2-DATA needs a withheld
  identifying regime. B2-COST ≥29/30 full rollouts below the per-flagship CPU budget.
- **HYPOTHESIS.** Physics-only costs per model year are FC-1 ~11–114 CPU-s with
  thermal fixtures and FC-2 ~53–532 CPU-s, pending measured replay.
- **KILL.** Withhold a slice when both families reverse a consequential independent
  action, breach support/hard gates, or cannot discriminate within budget.
  Re-open promotion against fresh withheld evidence after remediating the cause.
- **OPEN.** Kiln/cooler transitions, volatile retention, shell/lining separation,
  silo drawdown, local SCM and workability, and specimen-to-field transfer need
  tenant measurements. Conditional scenarios, qualified baselines or Indeterminate
  are the default until the separating observation exists.
