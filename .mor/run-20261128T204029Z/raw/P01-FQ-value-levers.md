RESULT_STATUS: MATERIAL_INCREMENT

# P01-FQ-value-levers: Fermi / Quantitative, "Where is the money?"

- Run `20261128T204029Z`. Assignment `P01-FQ-value-levers`. Operator: Fermi / Quantitative.
- Pivotal subquestion. Which decision families carry the largest annual value at stake per unit of controllable variance? Units: one metro ready-mix network, one integrated cement plant, one regional company. How large is each family relative to the others? Does the ordering support or contradict building the first trusted loop around a given family?
- Status of every claim below is PROPOSED. The raw author certifies nothing.

## WHAT I CHECKED

**Instructions.** I read these in full:
- `~/.claude/skills/modes-of-reasoning-project-analysis/references/PROMPTS.md`: the Shared Integrity Block, Prompt 2 and the Fermi addendum;
- `CLAIM_SCHEMA.md`, §3–§4 (and the rest).

**Case file.** `MOR_CASE.md` in full: the Decision Contract, the loss function, Part C (E200–E365) and its notes, owner facts, limitations, AS-01…AS-10 and PU-1…PU-10. Part A and Part B were read only for their headings and notes.

**Direct sources, read independently** (paths relative to `franken_concrete/`):
- DR: `deep-research-result-chatgpt.md`, lines 9–34, 56–127, 145–149, 196–227 and 255–261. These cover the unit-economics models, the AI-opportunity ranking and the diligence lists.
- R2: `planning/research/R2_mining_subsystems_and_concrete_analogues.md`:
  - 385–446: representative units, and decision volumes and clocks by subsystem;
  - 603–661: the KA-CON battery;
  - 669–700: flagship gym worlds, the M0 recommendation and misspecification families.
- R4: `planning/research/R4_franken_accounting_and_concrete_pack.md`:
  - 28–128: executive summary, including the refractory KAT input at R4:83–85 and freight and metric comparability at R4:63–75;
  - 905–958: the metric registry, and issuer definitions including Titan's FY2025 realized prices at R4:937.
- R7: `planning/research/R7_technical_methods_and_vendor_landscape.md`:
  - 40–80: findings;
  - 141 and 287–350: kiln energy and fuel CO₂;
  - 392–440: the vendor-claims table, the claims-versus-evidence assessment, and grinding energy;
  - 1081–1087 and 1200: evidence rows.

**External figures**, fetched 2026-11-28. The corpus has no fuel or power prices, so I fetched these rather than assume them.
- EIA Electric Power Monthly, Table 5.6.A (https://www.eia.gov/electricity/monthly/epm_table_grapher.php?t=epmt_5_6_a). US industrial electricity was 8.90 ¢/kWh in September 2025 (final) and 9.52 ¢/kWh in September 2026 (preliminary).
- EIA Quarterly Coal Report Q2 2026, Table 27 (https://www.eia.gov/coal/production/quarterly/pdf/t27p01p1.pdf). This is the average price of coal received at other industrial plants, c.i.f. The US total is $75.31/short ton YTD 2026 and $76.80 YTD 2025; quarterly values run $74.03–80.02.
  - PDF sha256 `e8b2374517ed99531da8e9f4ca3691c501b94c953b18f84f1a35c52d5903f736`.
  - It was isolated in `SP/p01_dl_eia_t27/` and converted with `pdftotext -layout`. Nothing in it was executed.
  - The coal heat content needed to convert $/st into $/GJ (20–25 MMBtu/st) is my ASSUMPTION. It is not in the table.

**Executions.** All run with `python3 -I` (Python 3.15.0) in `.mor/run-20261128T204029Z/repro/P01/`:

| Script | Output | sha256 (script / output) | What it computes |
|---|---|---|---|
| `overdesign_breakeven.py` | `overdesign_breakeven.out` | `5bd7ced0…` / `0a0c9d6f…` | ACI 318 failure probability against strength margin (Monte Carlo, 6,000 trials per grid point, seed 20261128; i.i.d. and AR(1) ρ = 0.3; s = 512 and 650). It finds the cost-minimizing margin for each failure cost C_fail. |
| `value_levers.py` | `value_levers.out` (v1) and `value_levers_v2.out` | `203ff196…` / `91b48439…`, `743e4bce…` | The value-at-stake Monte Carlo: 40,000 draws, seed 20261128, every input range labelled in `PARAMS`. It produces leverage tables, ΔV by family, rank probabilities, pairwise comparisons, a φ split, decarbonization scenarios, outcome-accumulation counts, and the v2 checks. The v1 sections of the v2 output match v1 exactly, ignoring blank lines (`diff -B`). |
| `check_phi_regional.py` | `check_phi_regional.out` | `6e3b7226…` / `9c11e29b…` | Whether the regional ready-mix-versus-plant comparison holds across φ and plant count. |

**Calibration cross-check.** At s = 512, i.i.d., 30 tests, `overdesign_breakeven.out` gives P(fail ≥ 1) = 32.3% at a 700 psi margin and 0.07% at 1,500 psi. E255 reports 34.1% at 693 psi and 0.12% at 1,525 psi. The two agree within Monte Carlo error and grid offset.

**Not read**, as instructed:
- `planning/brenner/analyses/`;
- `planning/idea_wizard/`;
- any other raw output in `.mor/`;
- `repro/P02/`.

## DEFINITIONS AND MODEL

- **Base B.** The annual dollar pool a decision family acts on: a spend, revenue or capex flow.
- **Leverage.** $/yr per 1% relative improvement of B. This is my reading of "value per unit of controllable variance".
- **Controllable fraction f.** How much of B a better decision policy could plausibly recover against a competent baseline (R2's BL-C2 notion, R2:682).
- **ΔV.** Annual value at stake, Σ B_i·f_i plus regime terms.
- **Measured inputs.** No f anywhere in the corpus is measured:
  - E344 and R7:406 find no independent evaluation of kiln APC or AI.
  - E353 finds no production use of exact ready-mix dispatch optimization.
  - DR:221 forbids "10% efficiency" claims.

  Every f is therefore an ASSUMED range. The Monte Carlo tests whether the ordering survives those ranges. It does not estimate true values.
- **Units.** These are R2's DESIGN representative units (R2:387–398), not observed firms:
  - **A. Metro ready-mix network.** 8 plants × 80,000 yd³ = 640,000 yd³/yr, about 75,300 loads/yr.
  - **B. Integrated cement plant.** The DR:123 illustrative plant: 1.5 Mt nameplate, 1.125 Mt shipped, $170/t, $78/t variable cost, EBITDA $55.5M (E238, E239).
  - **C. Regional company.** 1–2 cement plants, 30 ready-mix plants (2.4M yd³), 4 terminals and 2 precast plants.
- **Regime variable φ.** The fraction of the year a plant's effective capacity binds. It is UNKNOWN: no free source gives plant-level output (E298). It sets the value of throughput, reliability and freed clinker. Context: US clinker utilization was 69% of nameplate in 2025 (E207) and 73.9% in 2023 (E226); GCC's plants ranged 61–82% (E218); FRR find capacity costs binding at 87% (E332). φ ~ U(0, 0.5).
- **Decarbonization.** Reported by carbon-price scenario only. The US federal price is zero, and GHGRP subpart H is proposed for removal but not finalized (E266, E270–E272). Clinker-factor savings are counted once, under grinding and product mix.

### Key inputs

Full list with labels: `value_levers.py`, `PARAMS`.

| Input | Range used | Label and source |
|---|---|---|
| Ready-mix price | $160–190/yd³ | Titan FY2025 $162.36 (R4:937, FACT†); DR:111 $185 (illustrative) |
| Truck cost | $65–95/truck-h | DR:111 $78 (illustrative); QCEW wages (E309) |
| Cycle; load | 1.5–2.0 h; 8.0–9.0 yd³ | DR:81 (E232, E233) |
| Fleet ownership | $25–45k/truck/yr | ASSUMED; not in corpus |
| Dispatch controllable f | 3–15% of truck cost (log-uniform) | ASSUMED; no measured value exists (E353, DR:221) |
| Returned concrete | 0.3–1.5% of volume; 15–40% controllable | E252 distribution; control share ASSUMED |
| Removable overdesign | 0–60 lb/yd³ on 30–70% of volume | `overdesign_breakeven.out` (C03); eligible share ASSUMED (E247, E355) |
| Cement delivered | $170–200/t | E203 $160 mill value + DR:79 $22–35 inland (illustrative); E335 |
| Extra SCM replacement | 0–8 points at a $40–120/t discount | ASSUMED; SCM prices not in corpus; supply-gated (DR:54, E304) |
| Price-realization f | 0.25–2% (ready-mix), 0–1% (cement) | ASSUMED; DR:60, R4 M-14; FRR elasticity (E331); antitrust (E357–E361) |
| Kiln heat | 3.3–4.5 GJ/t clinker | R7:141, E351 |
| Fuel price | $2.5–5.0/GJ | EIA QCR coal $75/st (fetched) ÷ 20–25 MMBtu/st (ASSUMED) ≈ $2.9–3.6/GJ; AF lower, gas higher |
| Kiln fuel f; throughput f | 0.5–5%; 0–5% | E343 vendor 2–5% and R7:410 5–8%, UNAUDITED (E344); bounds widened down |
| Refractory spend | $1.5–3.0M/yr | R4:85 KAT-CON-06 input ($4.8M per 24 months), a DESIGN number |
| Grinding energy; power price | 25–42 kWh/t; $0.06–0.10/kWh | R7:432–433; EIA 5.6.A (fetched) |
| Further clinker-factor cut | 0.5–3 points | ASSUMED; Type IL capped at 15% limestone and already ≈60% of shipments (E212, E213) |
| Outbound freight | $15–35/t | DR:79 (illustrative); E226 |
| Capex and M&A | capex 4–12% of revenue; deals $100–600M every 3–8 yr; avoidable error 5–25% | ASSUMED throughout |
| Precast | $3.08M/yr contribution at the constraint; 3–12% more cycles | DR:115 / E237 (illustrative); f ASSUMED |

## RESULTS

### R1. Leverage per 1% of base (midpoint inputs; `value_levers_v2.out`)

| Unit | Base | $/yr per 1% |
|---|---|---|
| A ready-mix | Revenue ≈$112M | ≈$1.1M |
| A ready-mix | Cementitious spend ≈$30M | ≈$0.3M |
| A ready-mix | Truck variable cost ≈$10.5M | ≈$0.1M |
| A ready-mix | Fleet ownership ≈$2.6M (≈76 trucks at peak) | ≈$0.03M |
| B cement plant | Revenue ≈$188M | ≈$1.9M |
| B cement plant | Outbound freight ≈$28M | ≈$0.28M |
| B cement plant | Kiln fuel ≈$14M | ≈$0.14M |
| B cement plant | Finish-grinding power ≈$3M | ≈$0.03M |
| B cement plant | 1% throughput | ≈$0.98M if sold out; ≈$0.25M at φ = 0.25 |
| B cement plant | 1 clinker-factor point | ≈$0.42M demand-limited; ≈$1.17M sold out |

### R2. ΔV by family, $M/yr: median (p10–p90), with P(rank 1)

**A. Metro ready-mix network:**

| Family | ΔV | P(rank 1) |
|---|---|---|
| Dispatch & fleet | 1.05 (0.62–1.82) | 0.37 |
| Mix & overdesign | 0.84 (0.23–1.62) | 0.22 |
| Network capital | 0.81 (0.42–1.33) | 0.13 |
| Pricing & quoting | 0.79 (0.34–1.82) | 0.25 |
| SCM sourcing | 0.46 (0.09–1.01) | 0.03 |

- Dispatch & fleet splits into truck-hours 0.70, fleet 0.13 and returned concrete 0.20.
- P(mix > dispatch) = 0.35.

**B. Integrated cement plant:**

| Family | ΔV | Note |
|---|---|---|
| Plant capital | 1.57 (0.82–2.53) | Set by assumption |
| Grinding & product mix | 1.14 (0.56–1.90) | — |
| Pricing | 0.95 (0.19–1.70) | — |
| Terminal & logistics | 0.79 (0.37–1.40) | — |
| Kiln reliability & refractory | 0.76 (0.45–1.25) | — |
| Raw-mix & kiln fuel | 0.75 (0.25–1.74) | — |

The plant ordering moves with φ:
- At φ < 0.1, raw-mix & kiln fuel is last, at 0.36.
- At φ 0.25–0.5, it is third, at 1.15.

**C. Regional company:**

| Family | ΔV |
|---|---|
| Capital & M&A | 14.5 (8.4–25.1); P(rank 1) 0.96. At 1–5% controllability: 3.2 (1.8–5.5), P(rank 1) 0.12 |
| Pricing | 4.6 (2.3–8.3) |
| Dispatch & fleet | 3.9 (2.3–6.8) |
| Mix & overdesign | 3.2 (0.9–6.1) |
| SCM | 1.7 |
| Grinding & product mix | 1.6 |
| Logistics | 1.1 |
| Reliability | 1.1 |
| Fuel | 1.0 |
| Precast | 0.45 (0.23–0.67) |

- **Decarbonization**, for one plant (0.78–0.88 Mt CO₂/yr) with operational abatement of 1–4%:
  - $0 at the US federal status quo;
  - $0.2–0.9M at an ASSUMED $25/t;
  - $0.6–2.8M at ≈$80/t (CAD 110 × an ASSUMED 0.72 FX).

### R3. Economically removable overdesign (`overdesign_breakeven.out`; f′c 4,121 psi; 30-test projects)

The baseline is NRMCA's observed margin of 1,525 psi against the ACI 301 requirement of 693 psi, an excess of 832 psi, ≈104 lb/yd³ or $8.10/yd³ (E247, E248).

| s, correlation | C_fail = $100k | $500k | $2M |
|---|---|---|---|
| 512, i.i.d. | 63% removable (66 lb, $5.42/yd³) | 45% (47 lb, $3.87) | 21% (22 lb, $1.80) |
| 512, AR(1) 0.3 | 57% | 33% | 21% |
| 650, i.i.d. or AR(1) | 27% | 0% | 0% |

At C_fail = $20k the optimizer drops to the grid floor of 400 psi, below the ACI 301 requirement.

### R4. Outcome accumulation

These counts come from R2:404–446 volumes and the R3 failure probabilities.
- **Mix lever, one 640k-yd³ network.** That is ≈142 project-equivalents of 4,500 yd³ (30 tests) per year.
  - Today's margin gives 0.10–0.17 acceptance-failure events/yr.
  - A 1,150 psi margin gives ≈1.7/yr.
  - Observing 30 events would take 176–301 years at today's margin, and 18 years at 1,150 psi.
- **Dispatch.** About 301 loads/day, resolving the same day, in ≈250 day-clusters/yr.
- **Kiln switchback.** About 12 periods/yr per kiln.
- **Capital.** 0–3 decisions/yr per company.
- **Value per decision.** Dispatch ≈$14 per decision over ≈75,300; APC moves ≈$2; mix-design revisions ≈$3k–17k; refractory scope ≈$0.4M; vessel orders ≈$90k; plant capex ≈$1.6M.

## CANDIDATE CLAIMS

### P01-C01. Pricing carries the most value per unit of controllable movement in every unit
- **Claim type.** deductive.
- **Statement.** Measured as $/yr per 1% relative improvement, price realization is the largest lever in every representative unit:
  - about $1.1M per 1% for the metro ready-mix network;
  - about $1.9M per 1% for the integrated cement plant.

  That is 4–10× the next cost lever in the same unit: cementitious spend ≈$0.3M per 1%; freight ≈$0.28M; kiln fuel ≈$0.14M; truck variable cost ≈$0.1M; grinding power ≈$0.03M. The leverage ordering holds across the input ranges, because the bases differ by factors larger than their ranges. Exceptions: freight and kiln fuel overlap ($17–39M against $7–23M), and so do cementitious spend and truck cost at their extremes.
- **Scope, definitions, horizon.**
  - The R2 DESIGN units A and B.
  - Leverage as defined above. It says nothing about how far each base can actually be moved.
  - One year; nominal 2025–26 dollars.
- **Evidence.**
  - DR:111 / E234–E235; R4:937; E203; E221; E238–E239; DR:79 / E230; E351; R7:141; R7:432–433.
  - EIA QCR Table 27 and EPM 5.6.A (fetched).
  - `value_levers_v2.out`, Leverage section.
- **Inference.** Leverage is B/100. Each B is the product of corpus quantities and the ranges stated in `PARAMS`.
- **Assumptions.**
  - The DR's illustrative prices and costs are the right order of magnitude. Titan's realized $162/yd³ is used to bound the ready-mix price from below.
  - Cementitious material is priced at the delivered cement price, which overstates that base slightly because SCMs are cheaper.
- **Alternative or defeater check.** If price is mostly set by the market (FRR elasticity −2.03, E331; oligopoly), a 1% move in realized price may not be controllable at all. That limits f, not leverage, and is carried into C08. NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for a defeater of the leverage ordering itself; I checked base ranges across `PARAMS`.
- **Resolution or reversal.** Reverses if a measured cost base proves 4–10× larger than used here, for example a ready-mix material cost above $150M at 640k yd³. Check against issuer segment cost disclosures (R4 §4.2).
- **Materiality.** The plan's value thesis. Pricing is where a small controllable gain is worth the most money, and it is also the family that most needs a calibrated demand model (C08).
- **Uncertainty basis.** Low for the ordering, moderate for levels. The levels inherit DR's illustrative inputs (E238: "not industry-average cost claims").

### P01-C02. The metro ready-mix ordering is indeterminate among four families
- **Claim type.** deductive.
- **Statement.** For the metro ready-mix network, four families have the same order of annual value at stake, and their ordering cannot be determined within plausible ranges:

  | Family | ΔV, $M/yr | P(rank 1) |
  |---|---|---|
  | Dispatch & fleet | 1.05 (p10–p90 0.6–1.8) | 0.37 |
  | Mix & overdesign | 0.84 (0.2–1.6) | 0.22 |
  | Network capital | 0.81 (0.4–1.3) | 0.13 |
  | Pricing & quoting | 0.79 (0.3–1.8) | 0.25 |

  No family is first with probability above 0.37. Dispatch & fleet is the most robust top-three member (P 0.86). SCM sourcing is lower (0.46; P(dispatch > SCM) = 0.87).

  Two ASSUMED inputs decide dispatch against mix:
  - At ≤20 lb/yd³ removable overdesign, P(mix > dispatch) ≈ 0–0.06.
  - At 40–60 lb/yd³ it rises to 0.30–0.98, depending on the dispatch f tercile.
- **Scope, definitions, horizon.**
  - Unit A, 640,000 yd³/yr (R2:394), one year.
  - Dispatch & fleet covers truck-hours (median 0.70), fleet ownership (0.13) and returned concrete (0.20).
- **Evidence.**
  - E232–E235; E247–E248; E252; R2:394–395; R4:937.
  - `value_levers.out`, sections A and Sensitivity; `value_levers_v2.out`, sub-lines.
- **Inference.** ΔV = B × f per sub-lever, sampled over `PARAMS`. Ranks are taken per draw.
- **Assumptions.**
  - Every f is ASSUMED: dispatch 3–15%, price 0.25–2%, capex misallocation 5–20%, SCM 0–8 points.
  - Fleet ownership is $25–45k/truck/yr.
  - Removable overdesign follows C03.
  - Pricing includes fee capture, which partly overlaps dispatch through waiting-time fees. That double-count is not removed.
- **Alternative or defeater check.** A measured dispatch gain above 15% of truck cost would make dispatch clearly first. None is in the corpus. E353 reports no production use of exact dispatch optimization, and DR:221 warns against "10%" claims. Real vendor claims were not searched; doing so would add unaudited figures only. NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for a corpus figure that pins any f.
- **Resolution or reversal.** Becomes determinate if dispatch f or removable overdesign is measured. Cheapest step: run BL-C2 against an optimizing dispatcher on the 263 Tzanetos–Blondin instances (E337, CC BY 4.0 per R7) and measure the reduction in truck-hours per yd³. This is sim-only and yields an upper bound on f.
- **Materiality.** The first-loop and wedge choice. Money does not single out dispatch within ready-mix.
- **Uncertainty basis.** The ranges are wide and assumption-driven. The conclusion "indeterminate, same order of magnitude" is what survives.

### P01-C03. The $8.10/yd³ overdesign excess overstates the controllable value
- **Claim type.** deductive.
- **Statement.** Treating NRMCA's excess overdesign (≈104 lb/yd³, ≈$8.10/yd³; E247–E248) as the value at stake overstates the controllable value. Once expected acceptance-failure cost is priced in (ACI 318 rule, 30-test projects), the cost-minimizing margin removes only part of the 832 psi excess over ACI 301:
  - at s = 512 psi and C_fail of $0.1–2M per event: 21–63% (≈22–66 lb/yd³, ≈$1.8–5.4/yd³);
  - with test autocorrelation ρ = 0.3: 21–57%;
  - at s = 650 psi (if typical producers are less consistent than the self-selected award applicants, E355): 0–27%.

  At C_fail ≤ $20k the optimum falls below the ACI 301 required margin. A sealed gym world that prices failure that cheaply would reward cutting below code.
- **Scope, definitions, horizon.**
  - The two most common mixes at ≤5,000 psi with no specification governing them, as in NQB Q11 (E247).
  - f′c 4,121 psi; cement $182/t delivered; 8 psi per lb.
  - C_fail is the full cost of one acceptance-failure event on a project: investigation, cores, remediation and customer cost.
- **Evidence.**
  - E241, E242–E243, E247–E248, E254–E255, E355; R2:432 (one test per 150 yd³, FACT[U]); DR:119, DR:121.
  - `overdesign_breakeven.out`.
- **Inference.** Minimize cost per project = margin × $46.44 per psi + P_fail(margin) × C_fail over a 50 psi grid. The removable amount is observed margin minus the optimal margin, capped at the 832 psi excess.
- **Assumptions.**
  - C_fail is ASSUMED. The corpus has no figure, and DR:121 says it must be rebuilt from internal records.
  - Tests are normal with i.i.d. or AR(1) dependence.
  - One failure event per project is costed. Events of different severity are not separated.
  - Removed cementitious material is priced at cement, not at SCM.
- **Alternative or defeater check.** Overdesign also protects early-age strength, finishing and set time, and covers within-project SD shifts after a source change (CON-MS-10, R2:700). Those reasons lower the removable share further, which strengthens the claim. There is a defeater in the other direction: if a producer's within-project SD is well below its plant-level SD, P_fail falls and more becomes removable. This was not tested, because no within-project SD data are in the corpus.
- **Resolution or reversal.** Reverses toward the full $8/yd³ only if C_fail is well under $100k and s ≤ 512 holds for the producer. A producer's claim records (DR:121) and its plant SD resolve this.
- **Materiality.**
  - The value thesis: mix savings are a range of roughly $0–5/yd³, not $8/yd³.
  - Gym design: the reward for this lever is set by the sealed C_fail. This bears on loss item 1, since overdesign is a named pathology.
- **Uncertainty basis.** Monte Carlo SE ≈0.1–0.6 points per grid point (6,000 trials). Grid step 50 psi. The optimum is flat. C_fail dominates.

### P01-C04. The mix lever's risk side cannot be observed in a real lane at network scale
- **Claim type.** deductive.
- **Statement.** At network scale, the risk side of the mix and overdesign lever cannot be observed in a real lane within program time:
  - A 640,000 yd³/yr network has ≈142 thirty-test project-equivalents a year.
  - At today's ≈1,525 psi margin it would see ≈0.1–0.17 acceptance-failure events a year.
  - Even at a cost-optimal margin of ≈1,150 psi it would see ≈1.7 a year, so accumulating 30 events takes about 18 years. At today's margin it takes 176–301 years.

  The savings side is immediate and certain (cement not bought), while the cost side is rare and delayed (28-day lag). The lever's real-lane evidence is therefore one-sided. Any score for it comes from a sealed failure-hazard model whose C_fail and SD inputs set the reward. Dispatch, by contrast, resolves the same day across ≈250 day-clusters a year.
- **Scope, definitions, horizon.** Unit A. Real (non-simulated) evaluation lanes. A 24–36 month program (Decision Contract).
- **Evidence.**
  - E241, E253–E255; R2:424, R2:430–432, R2:673.
  - `overdesign_breakeven.out`; `value_levers.out`, Outcome accumulation section.
- **Inference.** Events per year = project-equivalents × P_fail(margin). Years to 30 events = 30 ÷ events per year.
- **Assumptions.**
  - Project-equivalents of 4,500 yd³ (one test per 150 yd³). Real projects vary in size.
  - An "event" is any ACI 318 rule violation on a project.
  - i.i.d. tests. AR(1) raises P_fail slightly (R3).
- **Alternative or defeater check.** Pooling across many producers, for example an industry consortium, would raise event counts. No such data source is in the corpus: NQB publishes aggregates only (E246–E252). Leading indicators such as 7-day strength or the margin in SD units (DR:119) are observable sooner, but they measure position relative to risk, not realized failure. NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for a public failure-event dataset; I checked E246–E252 and R7's oracle list (R7:73–76).
- **Resolution or reversal.** Reverses if a dataset of acceptance-failure events with denominators becomes available at ≥10× network scale.
- **Materiality.** Loss item 1: a mix lane can be exploited by trading certain savings for unpriced tail risk. This bears on whether mix can share the first loop as a scored lane.
- **Uncertainty basis.** The counts are order of magnitude. The conclusion holds across the C03 ranges.

### P01-C05. Vendor kiln-fuel claims are worth little on US fuel prices
- **Claim type.** deductive.
- **Statement.** At US fuel prices, the vendor-claimed 2–5% kiln fuel saving is worth about $0.3–0.7M/yr for a 1.125 Mt/yr plant. The fuel bill is about $7–23M (midpoint ≈$14M): 0.90–0.99 Mt clinker × 3.3–4.5 GJ/t × $2.5–5.0/GJ. Without the unaudited vendor anchor, the median is $0.75M with a range of $0.25–1.7M, including throughput when the plant is capacity-bound.

  Vendor $/t savings do not transfer to the US. Carbon Re's "$1.50/t clinker" (R7:399, FACT[U]), next to a −4.1% fuel-cost index (E343), implies a fuel cost of ≈$37/t clinker (≈$9–11/GJ). On US inputs the same −4.1% is $0.34–0.92/t (midpoint $0.60). For one plant that is ≈$0.57M/yr against $1.42M/yr at the vendor's $/t.
- **Scope, definitions, horizon.** Unit B. One year. US delivered fuel prices for 2025–26.
- **Evidence.**
  - E343, E344, E351; R7:141, R7:399, R7:406–410; E365.
  - EIA QCR Table 27 ($75.31/st, fetched).
  - `value_levers_v2.out`, Carbon Re check.
- **Inference.** Fuel bill = clinker × GJ/t × $/GJ. Saving = bill × f. The vendor's implied fuel cost is $1.50 ÷ 0.041.
- **Assumptions.**
  - Coal heat content of 20–25 MMBtu/st (ASSUMED).
  - The fuel mix (coal, petcoke, gas, AF) is represented by the $2.5–5/GJ range.
  - The −4.1% and the $1.50/t refer to the same base. The vendor source was not read by me; it is DIGEST via R7.
- **Alternative or defeater check.** If "fuel-cost index" includes AF substitution at negative gate-fee cost, the European $/t could reflect AF revenue rather than fuel price. That still means the figure does not transfer to a US plant without AF permits and feedstock (DR:91). If US plants run substantially on gas at $5–7/GJ, the bill and saving rise ≈1.5×, which still sits within the range above.
- **Resolution or reversal.** Reverses if a US plant's audited fuel cost exceeds ≈$30/t clinker. Check issuer disclosures of energy cost per ton (R4 §4.2), if any.
- **Materiality.** The value thesis and the wedge. A kiln-APC wedge cannot be justified on US fuel savings alone. Characteristic overreach (treating vendor % as measured) is avoided by construction: f's lower bound is 0.5%.
- **Uncertainty basis.** Moderate. Fuel mix by plant is unknown, and the vendor figures are unaudited (E344).

### P01-C06. The cement plant's ordering depends on how often capacity binds
- **Claim type.** deductive.
- **Statement.** The ordering of the cement-plant families depends on the capacity regime φ, and φ cannot be determined from public data:
  - One point of throughput is worth ≈$0.98M/yr if the plant is sold out, against ≈$0.25M at φ = 0.25.
  - One clinker-factor point is worth ≈$0.42M demand-limited against ≈$1.17M sold out.
  - Raw-mix & kiln fuel ranks last of six at φ < 0.1 (median $0.36M) and third at φ 0.25–0.5 ($1.15M).
  - Grinding & product mix, driven by clinker factor, leads the operational plant families at every φ band, at $0.9–1.3M.

  The plant capital family's lead ($1.57M) comes entirely from ASSUMED sustaining capex of $8–15/t and 5–20% misallocation. It is not evidence.
- **Scope, definitions, horizon.**
  - Unit B, the DR:123 illustrative plant.
  - φ = the fraction of the year effective capacity binds.
  - One year.
- **Evidence.**
  - E207, E218, E225–E226, E238–E239, E298, E332, E212–E213; DR:87, DR:89.
  - `value_levers.out`, sections B and φ split.
- **Inference.** Throughput, availability and freed clinker are valued at φ × margin (price − variable cost). Clinker-factor savings when not binding are valued at (1 − φ) × net clinker cost saved.
- **Assumptions.**
  - φ ~ U(0, 0.5).
  - Net clinker saving $25–50/t (ASSUMED).
  - 0.5–3 further clinker-factor points are available (ASSUMED; constrained by C595 and approvals, DR:56).
  - Unplanned downtime 2–8%, 10–30% reducible (ASSUMED).
  - Margin from DR:123 illustrative inputs.
- **Alternative or defeater check.** District data bound φ partly. 2023 district utilization reached 84.8% in Missouri (E225), against 73.9% nationally (E226). Monthly MIS seasonality (E209–E210) could show peak-month binding. Neither gives plant-level φ, because data are district-level only (E298). NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for a plant-level capacity-binding source; I checked E298–E302 and E225.
- **Resolution or reversal.** See C13 for the cheapest bound.
- **Materiality.** A kiln or plant wedge gains or loses roughly 2–3× in value depending on φ. A plant-first value thesis must name φ.
- **Uncertainty basis.** High for levels, because inputs are ASSUMED. The dependence on φ is structural.

### P01-C07. In the regional company, ready-mix operations outweigh cement-plant operations, unless two plants are often sold out
- **Claim type.** deductive.
- **Statement.** For the R2 regional company, the ready-mix network's operational families exceed the cement plants' operational families. The ready-mix families are dispatch & fleet, mix & overdesign and SCM (median ≈$9.4M/yr). The plant families are raw-mix & fuel, reliability & refractory, grinding & product mix, and logistics (median ≈$3.6M with one plant, ≈$7.2M with two):

  | Plants | φ band | P(ready-mix ops > plant ops) |
  |---|---|---|
  | 1 | any | ≥ 0.965 |
  | 2 | < 0.10 | 0.90 |
  | 2 | 0.10–0.25 | 0.80 |
  | 2 | 0.25–0.50 | 0.59 |
  | 2 | pinned at 0.5 | 0.46 (a coin flip) |

  Among operational families alone, dispatch & fleet ranks first with P 0.55 and mix & overdesign with P 0.32. Precast (two plants) is last at $0.23–0.67M.
- **Scope, definitions, horizon.** R2's DESIGN composition: 30 ready-mix plants (2.4M yd³) and 1–2 cement plants. One year. Pricing and capital are excluded from the operational sum.
- **Evidence.**
  - R2:398, R2:394; E237; the inputs of C02 and C06.
  - `value_levers.out`, section C; `value_levers_v2.out`, conditional on plant count; `check_phi_regional.out`.
- **Inference.** Sum the per-draw ΔV within each group and compare.
- **Assumptions.**
  - Ready-mix levers scale linearly with volume.
  - The company's composition. A cement-heavy company, for example 2 plants with 5 ready-mix plants, would invert the result.
  - All the ASSUMED f ranges.
- **Alternative or defeater check.** Real regional companies differ. Titan has 2 plants and 82 ready-mix plants; Cemex US has 8 plants and 244 active ready-mix plants; Buzzi has 8 plants and 64 Texas ready-mix plants (E215–E216, E220). These ready-mix-to-plant ratios (≈8–41) sit on both sides of R2's 15–30, but the integrated majors are all ready-mix-heavy. So the composition assumption is not implausible. NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for a corpus archetype where cement-plant operations dominate except a cement-only producer such as GCC (E218), where ready-mix is not the business.
- **Resolution or reversal.** Reverses for two or more plants with φ ≥ 0.25, or for a company with few ready-mix plants per cement plant.
- **Materiality.** The wedge's world. On value, a ready-mix network world holds more scoreable operational money than a cement-plant world for ready-mix-heavy companies, but not for sold-out cement-heavy ones.
- **Uncertainty basis.** Moderate. Composition and φ are the pivots and both are stated.

### P01-C08. The two largest company-level pools are the least scoreable
- **Claim type.** deductive.
- **Statement.** Capital & M&A and pricing have the largest company-level pools, and they are the least scoreable.

  **Capital & M&A** ranks first for the regional company (median ≈$14.5M/yr, P(rank 1) 0.96) at an ASSUMED 5–20% avoidable error. At 1–5% it falls to ≈$3.2M (P(rank 1) 0.12), and pricing (≈$4.6M) and dispatch (≈$3.9M) overtake it. Its position is therefore set by a controllability assumption that cannot be measured.

  **Value per decision** runs inverse to decision count:

  | Decision | Decisions/yr | Value per decision |
  |---|---|---|
  | Capital | ≈1 | ≈$1.6M |
  | Refractory scope | ≈2 | ≈$0.4M |
  | Vessel orders | ≈9 | ≈$90k |
  | Mix-design revisions | 50–300 | ≈$3k–17k |
  | Dispatch assignments | ≈75,000 | ≈$14 |

  So the families carrying the most money per decision give the fewest resolved outcomes per season.

  **Pricing's** ΔV cannot be calibrated from public data. PPI indices are not transaction prices (E227). Issuer $/t prices do not reproduce from revenue (R4:71–75). Cement $/t is not an XBRL tag (E325). In a simulated lane the pricing value equals whatever the sealed demand model's elasticity implies, and the family carries the antitrust exposure named in loss item 5 (E357–E361).

  **Decarbonization's** operational value is ≈$0 at the US federal status quo, $0.2–0.9M at $25/t and $0.6–2.8M at ≈$80/t for one plant. It is scenario-determined.
- **Scope, definitions, horizon.**
  - Units B and C. One year, with capital decisions annualized.
  - Decision counts from R2:404–446 (DESIGN).
- **Evidence.**
  - R2:404–446, R2:445, R2:677–678; E227–E228, E325; R4:71–75; E331, E357–E361; E266, E270–E272, E296, E292.
  - `value_levers.out` and `value_levers_v2.out`.
- **Inference.**
  - Capital ΔV = capex × f + (deal ÷ years) × f_ma.
  - Value density = ΔV ÷ decisions per year.
  - Decarbonization = CO₂ × abatement × price.
- **Assumptions.**
  - Capex is 7–12% of revenue.
  - Deals are $100–600M every 3–8 years.
  - Operational abatement is 1–4% beyond clinker factor.
  - The ≈$80/t figure uses an ASSUMED 0.72 FX.
- **Alternative or defeater check.** A sealed world can score capital through terminal marks (R2:677, per-share ΔNAV). But that score is a model output, not an observed outcome, and it falls under loss item 2. NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for a public dataset that would calibrate capital or M&A controllability; I checked E214, E220 and E333 (FRR's entry-cost distribution, $75M ± 27.9M).
- **Resolution or reversal.** Capital's rank resolves only with an owner-stated controllability prior. It is a value or authority input, not an empirical one. Pricing becomes calibratable only with transaction-level price and win/loss data, which are licensed or owner-supplied.
- **Materiality.** Pricing and capital & M&A carry real upside (loss item 7). They would be the costliest to score dishonestly (loss items 1, 2 and 5).
- **Uncertainty basis.** High for levels. The structural inverse relation between value per decision and decision count does not depend on the levels.

### P01-C09. DR:217 ranks dispatch first on measurability, not on value
- **Claim type.** observation.
- **Statement.** DR:217 ranks ready-mix dispatch first among AI opportunities on a measurability criterion, not a value criterion. The text is: "The highest-priority AI/optimization opportunities are the ones with a measurable operating denominator and clean counterfactual. Ready-mix dispatch ranks first because it can be measured in truck-hours/yd³…". DR's deployment sequence (DR:227) is labelled "analytical recommendations rather than observed universal best practices". The DR makes no cross-family comparison of value at stake.
- **Scope, definitions, horizon.** DR:196–227.
- **Evidence.** DR:217, DR:221, DR:227; E363.
- **Uncertainty basis.** Low. The quoted text was read directly.
- **Materiality.** Prevents a likely misreading of DR:217 as "dispatch is where the money is". Per C02 and C07, the money ordering does not single out dispatch.

### P01-C10. E356 misstates the basis of KA-CON-30's $0.83M
- **Claim type.** observation.
- **Statement.** E356 attributes KA-CON-30's "$0.83M/yr" from a 0.30 h shorter cycle to R2's 8-plant, 640,000 yd³/yr network. The arithmetic (R2:661) actually uses DR:81's 1,200 yd³/day: 141.18 loads/day, or 300,000 yd³/yr over 250 days. For the 640,000 yd³ network the same 0.30 h is ≈$1.76M/yr (301.18 loads/day × 0.30 h × $78 × 250).

  The 0.30 h comes from DR:81's mechanism, a new batch plant that "create[s] truck-hours by shortening the network". So it is a capital and siting lever, not a dispatch-software lever.
- **Scope, definitions, horizon.** E356; R2:661; DR:81.
- **Evidence.** R2:661 (KA-CON-30); R2:394–395; DR:81; E356; `value_levers_v2.out`, E356 basis check.
- **Uncertainty basis.** Low. The arithmetic is recomputed. The $78/h and 250 days are DESIGN inputs.
- **Materiality.** Prevents a double counting, or a misattribution of network-siting value to dispatch, in the value thesis.

### P01-C11. What the value ordering implies for the first loop
- **Claim type.** deductive.
- **Statement.** On value alone:
  - (i) The ordering does not contradict building the first trusted loop in a ready-mix network world. For ready-mix-heavy companies (C07) that world holds the largest scoreable operational value. Dispatch & fleet is its most reliably top-ranked family (C02) and the only top family that resolves the same day (C04).
  - (ii) It contradicts a value thesis that dispatch is where most of the money is. Mix & overdesign, pricing and network capital are of the same order within the network (C02). At company scale, pricing and capital & M&A are as large or larger (C08).
  - (iii) It does not favour a kiln or cement-plant first loop unless the plant is capacity-bound for a large part of the year (C05–C07).
  - (iv) It is silent on dispatch versus mix as the first scored lane. That choice turns on scoreability: mix's risk side cannot be observed in a real lane (C04) and its reward is set by sealed C_fail (C03). Value does not decide it.
- **Scope, definitions, horizon.**
  - The wedge and first-loop choice in months 0–3 (Decision Contract).
  - "Support" means the value ordering does not argue for a different family.
- **Evidence.** C01–C10 and their evidence.
- **Inference.** Each of (i)–(iv) follows from the cited result tables under their stated conditions.
- **Assumptions.** Those of C02–C08. The R2 representative units stand in for the target archetype; the owner named none (MOR_CASE "Owner Facts").
- **Alternative or defeater check.** If the owner's first target archetype is a cement-heavy, capacity-bound producer, (i) and (iii) reverse (C07). An owner choice of a coastal import-terminal archetype (FC-3) was not modelled beyond freight. FC-3 has few decisions (≈9 vessels/yr, R2:675). NONE_IDENTIFIED_AFTER_BOUNDED_CHECK beyond these; I checked FC-1 through FC-6 (R2:673–678).
- **Resolution or reversal.** Reverses if:
  - the owner names a cement-heavy or capacity-bound archetype;
  - φ is shown to be ≥0.25 for the target plants;
  - a measured dispatch f below ≈3% makes dispatch clearly smaller than mix (C02 sensitivity).
- **Materiality.** This is the direct answer to the subquestion's third part, for the downstream wedge and build-order decision.
- **Uncertainty basis.** Conditional. Each branch names its pivot.

### P01-C12. How the value thesis should be worded
- **Claim type.** recommendation.
- **Supporting claim ids.** P01-C01 through P01-C11.
- **Statement.** The plan's value thesis should:
  - (a) state dispatch's priority on measurability grounds, citing DR:217 accurately (C09), and not on value grounds;
  - (b) carry family value as order-of-magnitude ranges per representative unit, not point figures, naming φ, C_fail with within-project SD, and dispatch f as the pivots (C02, C03, C06, C13);
  - (c) not use vendor kiln percentages or $/t, or DR illustrative figures, as measured values. Concretely: no $8.10/yd³ "overdesign value" (C03), no "$1.50/t clinker" (C05), and KA-CON-30's basis corrected (C10);
  - (d) flag pricing and capital & M&A as the largest pools that the gym cannot score from public data or within program horizons (C08), so their value is claimed only as model-conditional.
- **Scope.** Wording and evidence discipline of the plan's value thesis. It makes no choice of wedge.
- **Evidence.** As in C01–C11; the loss function, items 1, 2 and 7 (Decision Contract).
- **Inference.** Loss item 2 ("numbers laundered from assumed to measured") is the costliest error this section can make. Every f here is ASSUMED, so ranges and named pivots are the only honest form.
- **Assumptions.**
  - The owner's loss ordering in the Decision Contract governs.
  - The plan will cite money figures at all.
- **Alternative or defeater check.** Omit value figures entirely. That avoids laundering but loses the upside signal (loss item 7) and the finding that dispatch is not uniquely valuable. Ranges with named pivots dominate omission at negligible cost. NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for another credible alternative.
- **Resolution or reversal.** Revise once any f, φ or C_fail is measured or owner-supplied. Replace the corresponding range with the measured value and its provenance class.
- **Acceptance test.**
  - Every money figure in the plan's value thesis carries one of FACT, DESIGN, HYPOTHESIS or ASSUMED, plus a range.
  - No figure in the thesis matches a vendor-claim or DR-illustrative number without that label.
- **Cost and reversibility.** Editing cost only; fully reversible.
- **Materiality.** Loss items 2 and 7.
- **Uncertainty basis.** Low for the recommendation. It follows from how the inputs are labelled.

### P01-C13. The unknowns that would make the ordering determinate
- **Claim type.** question.
- **Statement.** Which inputs would make the value ordering determinate, and what is the cheapest step for each?
  - **(1) φ, the plant capacity-binding fraction.** It flips the plant ordering and the regional ready-mix-versus-plant comparison for two-plant companies (C06, C07). Cheapest bound: compute monthly district shipments from the MIS series (E209–E210) against T5 district clinker capacity (E225), to find peak-month district utilization against FRR's 87% binding threshold (E332). These are public files already in R6_samples, and the computation is a district-level bound, not plant-level.
  - **(2) C_fail and within-project SD.** They set the removable overdesign from ≈0 to ≈66 lb/yd³ (C03). Cheapest step: an owner or producer supplies claim, credit-memo and core-test cost records (DR:121). Failing that, register C_fail as an owner-set gym parameter with a sensitivity sweep, not as a fact.
  - **(3) Dispatch controllable f.** It decides dispatch against mix (C02). Cheapest step: a sim-only replay of BL-C2 against an optimizing dispatcher on the 263 Tzanetos–Blondin instances (E337). That gives an upper bound on truck-hour reduction. Licence per R7; CC BY 4.0 is not re-verified (E338).
- **Why pivotal.** Each one moves a family's ΔV by 2–5× or more, across the gaps that separate families in C02, C06 and C07.
- **What changes.** The answer to the subquestion moves from "indeterminate among the top three or four" to an ordering, per unit.
- **Uncertainty basis.** The ranges stated in C02, C03 and C06.

## NULL OR BLOCKED RESULT

Not a null overall. Within the assignment, part of the answer is a checked indeterminacy, which the operator lists as a competent null:
- **Robust to the input ranges:**
  - the leverage ordering per 1% (C01);
  - precast is smallest;
  - SCM sits below dispatch;
  - kiln fuel is small at US prices unless the plant is capacity-bound;
  - decarbonization is scenario-determined;
  - the inverse relation between value per decision and decision count.
- **Indeterminate within the input ranges:**
  - which of dispatch, mix, pricing and network capital is largest in a metro network;
  - which plant family is largest;
  - whether capital & M&A dominates at company scale.

  The exact missing facts are listed in C13.

## LIMITS OF THIS PASS

- **Controllable fractions.** Every f is ASSUMED. The Monte Carlo maps robustness of the ordering; it does not estimate true values. I used log-uniform and uniform priors without calibration, and different priors would shift the medians.
- **The representative units are DESIGN** (R2:387–398), and DR's prices and costs are illustrative (E238). Titan's realized ready-mix price (R4:937, FACT†) is the only realized ready-mix $/yd³ input.
- **Coupling is not modelled.** The model omits:
  - service reliability → price and share;
  - the mix change → set-time → dispatch link;
  - outage → emergency imports (DR:89, DR:215).
- **External inputs.** The EIA fuel and power prices are national averages, and the heat-content conversion is assumed.
- **Scale.** No national-twin-scale aggregation was attempted. The subquestion asked for per-unit values.
