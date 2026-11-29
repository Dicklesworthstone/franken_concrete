# R2: Mining's domain subsystems mapped onto cement & concrete, and the DR known-answer battery

- **Status:** research input R2 for the FrankenConcrete plan, to be folded into MOR_CASE.md, Brenner passes and `COMPREHENSIVE_PLAN_FOR_FRANKEN_CONCRETE.md`.
- **Date:** 2026-11-28.
- **Method:** a read-only study. I wrote only this file. I did not build, test or run cargo anywhere, and I wrote nothing in a sibling project. Arithmetic was done with `python3 -I` on scripts in the session scratchpad.
- **Scope:** mining Part III (MP §11–§24) and Portal (§32). The mining cross-cutting architecture and the mature gym pattern are **not** repeated here; they are in `AR1` §2–§3 (see the anchors table).

**Pins**

| Source | Pin | Note |
|---|---|---|
| franken_mining | `a2fb2bc0` (HEAD when research ran, 2026-11-28 13:38 −0500) | HEAD later advanced to `366fec60` (14:22 −0500). That diff touches only fmine-plant (`src/cards/heap_inventory.rs` +543, `cards.rs` +1, `CONTRACT.md` +14), so §2 counts and anchors stay pinned at `a2fb2bc0`. The plan file was last changed at `3064dd85`. `git diff f3134cb2 HEAD` on the plan is empty, so AR1/AR2 plan anchors at `f3134cb2` remain valid. |
| franken_aggregates, franken_concrete | non-git working trees | Cited as `path:line (wt 2026-11-28)`. |

**Anchor abbreviations**

| Abbreviation | Meaning |
|---|---|
| `MP:L` | `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:L @ a2fb2bc0` (9,496 lines) |
| `fm:path:L` | `franken_mining/path:L @ a2fb2bc0` |
| `DR:L` | `franken_concrete/deep-research-result-chatgpt.md:L (wt 2026-11-28)`, 272 lines (271 numbered) |
| `DRP:L` | `franken_concrete/deep_research_prompt.md:L (wt 2026-11-28)` |
| `AR1:L` | `franken_aggregates/planning/research/R1_mining_architecture_and_gym_pattern.md:L (wt 2026-11-28)` |
| `AR2:L` | `franken_aggregates/planning/research/R2_mining_subsystems_to_aggregates_analogues.md:L (wt 2026-11-28)` |
| `NQB:p` | NRMCA, *2026 Quality Benchmark Report* (September 2026), printed page p. https://www.nrmca.org/wp-content/uploads/2026-NRMCA-Quality-benchmark-report.pdf, accessed 2026-11-28. Read in full (13 pages). |
| `CFR-H` | 40 CFR 98.83 (GHGRP Subpart H), https://www.law.cornell.edu/cfr/text/40/98.83, accessed 2026-11-28 |
| `ACI-FAQ` | ACI FAQ 13, https://www.concrete.org/frequentlyaskedquestions.aspx?faqid=13, accessed 2026-11-28 |
| `NRMCA-PS` | NRMCA production statistics note, https://www.naylornetwork.com/nrc-nwl/articles/print.asp?aid=870342, accessed 2026-11-28 |

**Labels.**
- **FACT:** I verified it, and an anchor is given. A FACT about a computation means I recomputed it under the stated inputs.
- **FACT[U]:** cited from a source I did not verify.
- **DESIGN:** a proposal for FrankenConcrete.
- **HYPOTHESIS:** testable; the test is named.
- **TARGET:** an acceptance aim.
- **OPEN:** unresolved.

**Units.**
- `t` is the metric tonne and `st` the short ton (1 st = 0.90718474 t).
- `yd³` is the cubic yard; psi is pounds per square inch.
- DR figures keep their source unit. DR's illustrative models write "t" without saying whether it is metric or short; that is OPEN-R2-03.

---

## 1. Executive summary: the 19 most decision-relevant findings

1. **Mining's Part III is a pattern library, not a dependency.** FACT plus DESIGN.
   - The relevant crates are real and tested at `a2fb2bc0` (§2):
     - fmine-flow: 4,460 nonblank LOC, 15 `#[test]`;
     - fmine-recon: 9,626 LOC, 17 tests;
     - fmine-qaqc: 8,858 LOC, 29 tests;
     - fmine-plant: 38,563 LOC, 245 tests;
     - fmine-decide: 15,538 LOC, 124 tests;
     - fmine-capital: 27,735 LOC, 187 tests;
     - fmine-calib: 30,746 LOC, 302 tests;
     - fmine-gen: 14,962 LOC, 75 tests.
   - All of them are typed for gold and copper. Examples: `grams_per_troy_oz` (`fm:crates/fmine-flow/src/verbatim_table.rs:23`); gold and copper `PhysicalKind` (`fm:crates/fmine-metrics/src/capacity.rs:28`); geology-only `MisspecKind` (`fm:crates/fmine-gen/src/worlds.rs:17`).
   - DESIGN: FrankenConcrete ports the *shapes*. These are the flow graph with extensive-only reconciliation, named-SD-basis QA/QC rules, cards with validity boxes, DecisionCard/VOI and the CapitalCandidate. It does not link fmine crates.

2. **Concrete's truth signal is denser and faster than mining's, but two of its pillars are biased or circular.**
   - Dense and fast. FACT[U] and DESIGN: scale tickets, batch tickets, GPS, hourly XRF and minute-level CEMS.
   - Bias in the strength signal. FACT: 28-day cylinder breaks are the acceptance truth (ACI-FAQ), yet 73% of NRMCA award applicants run companion testing "to ensure that acceptance testing is reliable" (NQB:9). The acceptance signal is therefore biased low by field handling.
   - Circularity in the volume signal. FACT: NRMCA's ready-mix volume is "estimated from cement shipments that the U.S. Geological Survey reports" (NRMCA-PS). It is not an independent observation.
   - Circularity in clinker. DESIGN: clinker computed from kiln feed by a fixed factor is a tautological balance, the analogue of G-CRUC-6 (MP:3300).

3. **The DR battery mostly reproduces: 5 of 8 printed DR worked figures match, and 3 need unstated assumptions or do not reproduce** (§8). FACT, recomputed.
   - **Reproduce:**
     - landed cost $156 vs $182/t;
     - fleet base 25.9 → 26 trucks;
     - ready-mix contribution $491.80/load, $57.86/yd³ and $298.06/truck-hour;
     - precast $256,500 and $42,750 per month;
     - cement plant EBITDA $55.5M and $49.33/t.
   - **Fleet adverse case: does not reproduce.** The inputs give **45.7 trucks (46)**, not "roughly 48". Reaching 48 needs 8.57 productive hours or a 5% spare factor.
   - **Congestion contribution "about $99/load": underdetermined.** With the fleet-adverse inputs (7 yd³, 2.4 h) the contribution is **$323.80**, and reaching $99 needs $224.80 of unstated order extras.
   - **Adverse landed case, $198 vs $195: needs an assumption.** It reproduces only if the domestic side becomes $160 + $35 (or $173 + $22). DR does not say which.
   - The DR does not print the 60%-utilization cement case. It is **$10.5M, $11.67/t (−81%)**.

4. **A verified, industry-wide planted exploit: overdesign as insurance.** FACT (NQB:5).
   - On the two most common mixes of at most 5,000 psi, the weighted standard deviation is 512 psi and the average specified strength 4,121 psi.
   - The average strength increment is 37% (about 1,525 psi), against 690 psi required by ACI 301.
   - NRMCA estimates the excess at about 105 lb/yd³ of cementitious material.
   - My arithmetic: that is **≈ $8.10/yd³ at $170/t** (14% of DR's $57.9/yd³ contribution) and **≈ 33 kg CO2/yd³** (KA-CON-27, DESIGN inputs).
   - Overdesign is rational insurance against the acceptance rule. FACT, my Monte Carlo: a producer exactly at f′cr still fails ACI 318 acceptance at least once on **34.0%** of 30-test projects and **75.9%** of 100-test projects (KA-CON-19).
   - DESIGN: the gym scores acceptance risk and its cost, never "zero low breaks".

5. **Ready-mix (Headframe → Drum) is the best M0 wedge.** DESIGN; HYPOTHESIS for the power claim.
   - DR ranks dispatch first, with a measurable denominator: truck-hours/yd³, arrival variance, waiting, overtime and returned concrete (DR:217, DR:221).
   - A representative 8-plant metro network makes about **75,300 loads/yr** (DESIGN, §4). Each resolves the same day.
   - Mining's "offline DES, prepared effects, no OT writes" doctrine transfers whole (MP:2663, MP:2820).

6. **Raw-mix proportioning is mining's two-sided blend LP with ratio windows.** FACT (MP:2371, MP:2400) plus DESIGN.
   - LSF, SM and AM windows are linear in source proportions once cross-multiplied.
   - Because they are non-additive ratios, they are never reconciled directly. Oxide masses are reconciled and the ratios derived (G-TOUCH-1 analogue, MP:4192).

7. **Capacity needs a typed basis.** FACT (DR:87, MP:3233) plus DESIGN.
   - Mining stores "two numbers" (nameplate and demonstrated).
   - Concrete needs at least four (nameplate, permitted, sustainable effective, saleable; DR:87) on two products (clinker vs cement; DR:9).
   - DESIGN: a `CapacityBasis` enum with no implicit conversion. GCC's disclosure is the fixture: 3,574,000 st nameplate, 61–82% plant utilization, 71% aggregate (DR:87, KA-CON-11).

8. **Nine concrete subsystems have no mining analogue** (§3.16). DESIGN.
   - Terminals and import logistics (Silo); SCM sourcing and qualification (Pozzolan); approval latency and submittals (Submittal); the quote-to-project graph (Takeoff); precast beds (Bed); packaged goods (Sack); returned concrete (Washout); the antitrust wall (Fence, shared with aggregates); and the canonical ticket/ID spine (Ticket).
   - DR names the identifier problem, not the algorithm, as the first barrier (DR:225).

9. **Freeboard's doctrine transfers as "evidence state, never compliant", with a regulatory-status lattice added.** FACT (MP:3402) plus DESIGN.
   - DR insists on separating effective rules, proposals, reconsiderations and permit or contract obligations: NESHAP LLL reconsideration (DR:131), the GHGRP 46-category removal proposal and the RY2025 extension to 2027-03-10 (DR:133).
   - GHGRP Subpart H's mass balance is verified (CFR-H):
     - clinker EF = (CaO − non-calcined CaO)·0.785 + (MgO − non-calcined MgO)·1.092;
     - plus CKD not recycled;
     - plus organic carbon at a 0.2% default.

10. **The hard-false flag set grows from four to seven.** DESIGN; mining's four are FACT at MP:602.
    - Keep `reserve_disclosure_claim`, `execution_authorized` and `regulatory_compliance_claim`.
    - Replace `geotechnical_signoff` with `structural_signoff`, which covers EoR, precast and stripping or transfer strength.
    - Add `mix_acceptance_claim`, `source_qualification_claim` (shared with aggregates, AR2:968) and `epd_verification_claim`.

11. **Decision clocks span about eight orders of magnitude.** DESIGN (§4).
    - They run from kiln APC moves and batching (seconds to minutes; about 9×10⁴–4.7×10⁵ APC moves/yr per kiln) to kiln lines and reserves (30–50 years).
    - DESIGN: five season kinds, Pour, Campaign, Commercial, Network and Franchise, with neighbouring clocks at least 4× apart (AR1:502).

12. **Quality truth is a Contract measurand about specimens, not a World measurand about the structure.** FACT plus DESIGN.
    - A strength test is the average of two 6×12 in. or three 4×8 in. cylinders at 28 days. Acceptance is ACI 318-19 §26.12.3.1: every average of three consecutive tests is at least f′c, and no test falls below f′c − 500 psi (f′c ≤ 5,000 psi) or below 0.90 f′c (f′c > 5,000 psi) (ACI-FAQ).
    - DESIGN: every strength claim carries `measurand = AcceptanceTest{specimen, curing, age}`. In-place strength is a separate measurand (cores).

13. **Revenue integrity is a conservation chain: batched → delivered → invoiced → collected.** FACT plus DESIGN.
    - NQB weighted figures (NQB:1, 8–11):
      - jobsite-rejected concrete: 0.54% of production;
      - internal quality issues: 0.45%;
      - customer-problem cost: $0.24/yd³;
      - scale verification per ASTM C94 shown by only 57% of applicants;
      - 51% of applicants batch cement 0.5–1.0% above target on average.
    - DESIGN: Yield reconciles mass, then derives volume through ASTM C138. Volume is not conserved under mixing.

14. **Drum capacity is not legal load** (DR:139). DESIGN illustration with the formula FACT[U] (23 CFR 658.17 bridge formula).
    - At an assumed 28,000 lb tare and 3,950 lb/yd³:
      - a 3-axle, 20 ft truck is bounded at about **5.8 yd³**;
      - a 5-axle, 35 ft truck at about **10.6 yd³**.
    - State ready-mix exemptions change this (OPEN).

15. **The public lanes are partly circular and do not close.** FACT, recomputed from DR:28.
    - USGS shipments of about $17B over about 100 Mt imply **$170/t**, against a stated mill unit value of $160/t.
    - Production (84.1 Mt) plus imports (23 Mt) is 107.1 Mt, against about 110 Mt of apparent consumption. That leaves **2.9 Mt** unexplained from DR's figures.
    - NRMCA volume is derived from USGS (finding 2). Any "cement per yd³" inferred from the two (≈ 440 lb/yd³) is the inverse of NRMCA's own conversion, not evidence (KA-CON-29).

16. **Process CO2 is chemistry-bound, and the clinker factor is a ratio KPI that must never be an objective.** FACT plus DESIGN.
    - At 65.5% CaO (0.5% non-carbonate) and 1.5% MgO, process EF = **0.5265 t CO2/t clinker** (KA-CON-21).
    - Moving from clinker factor 0.92 to 0.83 (Type IL-like) cuts process CO2 from 0.484 to 0.437 t/t cement.
    - DESIGN: the clinker factor gets mining's AISC treatment (MP:2475): a constraint with a published shadow price, because it can be gamed by overdesigning the concrete (finding 4).

17. **Workforce constraints are hard and jurisdiction is functional.** FACT[U] (DR:135) plus DESIGN.
    - MSHA covers cement plants and quarries; OSHA covers ready-mix batch plants, "not … merely because its owner also owns a quarry" (DR:135).
    - Driver hours of service and CDL availability are dispatch constraints on the Event clock, never priced (MP:3742, G-HELM-1 at MP:4907).

18. **Six flagship tasks; the M0 wedge is FC-1, a metro ready-mix network.** DESIGN (§9).
    - FC-1 metro ready-mix network → FC-2 integrated cement plant with its terminals → FC-3 coastal import terminal network → FC-4 precast plant → FC-5 regional integrated company → FC-6 national cement network twin.
    - Twenty misspecification families (CON-MS) and 24 planted exploits (PX-CON) come from DR-cited industry pathologies.

19. **The largest OPEN item is that the DR workbook is unavailable.**
    - Its link is a `sandbox:/mnt/data/…xlsx` path (DR:5, DR:271).
    - Three DR examples cannot be pinned to their true inputs.
    - Ready-mix dispatch power (within-day correlation) and the right strength-SD prior are unmeasured.

---

## 2. Mining implementation status at HEAD `a2fb2bc0`

FACT: LOC counts nonblank lines in tracked `.rs` files under `crates/<name>`, and tests count `#[test]` occurrences. The verdict column is DESIGN.

| Crate | Files | Nonblank LOC | `#[test]` | What exists (anchor) | Use for FrankenConcrete |
|---|---:|---:|---:|---|---|
| fmine-plant | 68 | 38,563 | 245 | Conserved elemental mass across a declared boundary and interval (`fm:crates/fmine-plant/src/lib.rs:1`); `BondModel` with validity domains for work index, feed and product size, power and utilization (`grinding.rs:59`); `account_interval` metal balance (`inventory.rs:439`); shipment custody with dual attestation (`custody.rs:214`, `:483`); N-tank RTD kernel (`rtd/kernel.rs`) | Pattern for the kiln and mill flowsheet and the clinker/cement balance. The Bond card needs a fine-grinding validity extension (KA-CON-26). Custody maps to import cargo and mill test certificates. RTD maps to silo and blending-bed residence. |
| fmine-flow | 8 | 4,460 | 15 | `NodeClass` with eight mine classes (`graph.rs:10`); `StockpileMixingModel {WellMixed, Fifo, Layered}` (`graph.rs:31`); `FlowGraph` (`:156`); `ExtensiveQuantities` (`balance.rs:35`); `verify_period_balance` (`:271`); `conservation_commit_law` (`:1047`); F-factor registry (`ffactors.rs:24`); within-factor compensation detector (`compensation.rs:150`) | Direct pattern for Yield (§5). Silo mass-flow vs funnel-flow discharge maps onto Fifo vs WellMixed/Layered. |
| fmine-recon | 12 | 9,626 | 17 | Linear WLS reconciliation over `FlowGraph` (`lib.rs:6`); gross-error tests and commit gate (`gross_error.rs:272`, `:392`); stockpile Kalman smoother (`stockpile.rs:484`); batch Gaussian (`:662`); mixing-model comparison (`:833`); `ReconciliationCertificate` (`certificate.rs:240`) | Silo, dome and terminal inventory as latent states; cement-usage variance; clinker inventory. |
| fmine-qaqc | 16 | 8,858 | 29 | `SdBasis` (`crm.rs:17`); CANMET batch test and `evaluate_crm_batch` (`crm.rs:493`); multi-basis comparison (`:758`); e-process plus pattern monitors plus a dispersion-collapse tampering monitor (`lib.rs:13–14`; `monitors.rs:20`, `:26`) | XRF against reference standards; cylinder-break monitors; companion-test agreement; lab proficiency; tamper detection on strength reports. |
| fmine-drill | 24 | 12,684 | 61 | Thirteen record types, supersession, desurvey, composites, `OB-LAB` obligations, twin holes (`lib.rs` header) | Quarry drillhole chemistry. `OB-LAB` maps to "every cast cylinder set resolves to breaks or a declared loss". |
| fmine-capital | 47 | 27,735 | 187 | Bounded exact static capital selection on a shared scenario index (`lib.rs:1`); permit-clock review with `DeemedRule` and `Disposition` (`permit.rs:10`, `:34`, `review` at `:212`); recourse policies (`recourse.rs:20`) | Keystone II: kiln, terminal, greenfield and acquisition candidates; PSD and Title V permit gates. |
| fmine-decide | 31 | 15,538 | 124 | `FlipMargin` (`lib.rs:22`); `rank_voi_campaigns` (`:123`); `DecisionCard` (`:244`); `RetrospectiveDecisionCard` (`:268`); card evaluation (`card.rs:466`) | Keystone I cards. |
| fmine-metrics | 61 | 32,232 | 176 | AISC consolidation bridge, LMDI waterfalls, capacity exclusion bounds with "no wet/dry, tonne/short-ton or percent/fraction conversion is implicit" (`capacity.rs:26`), reserves rounding, valuation | Millgate waterfalls ($/t, $/yd³), typed capacity bounds. |
| fmine-optimize | 32 | 17,528 | 193 | Integer pseudoflow pit with certificates, TopoSort, cut-off and blend screens (`lib.rs` header) | Low direct use. Quarry pit limits belong to the aggregates sibling. The blend screen is a pattern for Chevron. |
| fmine-econ | 6 | 5,661 | 21 | Versioned price decks, exact `Money`, "zero bare `f64` parameters in public signatures" (`lib.rs:1–6`; `PriceDeck` at `price_deck.rs:80`) | Cement, fuel, freight and ocean-freight decks. |
| fmine-calib | 41 | 30,746 | 302 | Frozen forecast ledger, CRPS/Brier/log scores, coverage, `CusumMonitorPolicy` (`ledger/cusum.rs:17`), spatial PIT e-process | 28-day strength forecast scoring. CUSUM on strength residuals is existing industry practice (FACT[U]). |
| fmine-gen | 22 | 14,962 | 75 | `MisspecKind` (`worlds.rs:17`); `WorldCondition` (`:27`); `BiasFamily` including Density, Moisture and TruckPayload (`biases.rs:16`); haul-dispatch campaign generator (`dispatch.rs:144`); `two_product_balance` (`mill_balance.rs:122`); `SealedTruth` (`seal.rs:79`); `ScoringHarness` (`harness.rs:78`); power envelopes (`pilot_power.rs:446`) | Sealed concrete worlds. The bias families map nearly one-to-one: TruckPayload → batch scale; Moisture → aggregate moisture probe; Density → unit weight and silo bulk density. |

**Not built** (FACT, from the crate listing): `fmine-ops` (Headframe), `fmine-tailings` (Freeboard), `fmine-workforce` (Muster), `fmine-reserves` (Hallmark), `fmine-metalacct`, `fmine-acctpack` and `fmine-fa-bridge`. The subsystems FrankenConcrete most needs from Headframe, Freeboard and Muster therefore exist only as plan text (MP §16, §18, §19).

---

## 3. Subsystem map: mining (§11–§24, §32) → concrete

Names are DESIGN. Each is one trade word, following MP:122 and distinct from the aggregates names (AR2:1011). Letters (a)–(o) refer to the brief's required concrete subsystems.

| Mining subsystem (MP) | Concrete subsystem (DESIGN) | Covers | Transfer verdict (DESIGN) |
|---|---|---|---|
| Lodestar §11 | **Marl**: raw-material and SCM source search; siting | (a), (e), (n) siting | Low: absence classes, VOI and base-rate sanity only |
| Corebox §12 | **Cylinder**: sampling, labs, QA/QC, strength tests | (g), parts of (a)–(c) | High |
| Strata §13 | **Oxide**: quarry chemistry belief ledger | (a) | High (compositional fields, support, receipts) |
| Highwall §14 | **Shell**: kiln shell and refractory, cyclone/silo hazards, mass-concrete thermal, precast structural; quarry slopes delegated | (b), (h), (l) | Medium (TARP automaton, staleness, sign-off flag) |
| Pushback §15 | **Chevron**: raw-mix and quarry plan, fuel mix, kiln campaigns, make vs buy clinker | (a), (b), (c) | High (blend LP, two-sided windows, PlanCertificate) |
| Headframe §16 | **Drum**: ready-mix plant–fleet–jobsite twin; equipment health; EnergyEnvelope | (f), parts of (b)–(d) | High (doctrine, DES, time-usage categories, vendor scoring) |
| Crucible §17 | **Clinker** (pyroprocess) and **Blaine** (finish grinding, blending, packing) | (b), (c), (i) | High (cards, validity, check-in/check-out accounting, custody) |
| Freeboard §18 | **Stack**: permits, emissions, water, CKD, reclamation | (l) | High (evidence state, RequirementSet, three-valued automaton) |
| Muster §19 | **Crew**: drivers, operators, training, critical controls | (k) | High (hard constraints, CCV quality, confounded productivity) |
| Touchstone §20 | **Yield**: material, CO2, water and money flow; reconciliation | (d), §5–§6 | Very high (the engine) |
| Bullion §21 | **Millgate**: accounting pack and metric engine | (m) | High (metric registry, one function two inputs, KPI never objective) |
| Helm I §22 | **Keystone I**: DecisionCards and VOI | all | Very high (domain-neutral) |
| Helm II §23 | **Keystone II**: CapitalProgram | (n) | High (CapitalCandidate, PermitGate, reference classes) |
| Hallmark §24 | **Stamp**: S-K 1300, EPD, GHGRP and mill-test renderers | (o) | Medium (store once, render many; never classify or verify) |
| Portal §32 | **Hopper**: quarantine-on-import, dialects, vendor snapshots, public lanes | interop | Very high |
| none | **Silo, Pozzolan, Submittal, Takeoff, Bed, Sack, Washout, Fence, Ticket** | (d), (e), (g), (h), (i), (j), commercial | New (§3.16) |

### 3.1 Lodestar (§11) → Marl

| Aspect | Content |
|---|---|
| Mining design | Thinned marked point process for undiscovered deposits; absence classes A0–A4 with Manski bounds for unrecorded effort (MP:1155); base-rate sanity rule (MP:1120); drill-target VOI and portfolio certificates (MP:1452). FACT. |
| Concrete analogue | Cement raw materials are rarely "undiscovered". The question is **quality-qualified, permitted tonnage within haul distance**: limestone with CaO high enough and MgO and alkalis low enough; shale, clay and correctives (sand, iron and alumina sources). For SCMs the questions are harvested ash in ponds and landfills, natural pozzolans and calcinable clays (DR:54, DR:147). Greenfield plant and terminal siting is a zoning and berth-scarcity problem (DR:42). FACT[U] for the DR content; DESIGN for the framing. |
| Transfers | Absence classes. DESIGN examples: A0 an un-drilled quarry extension; A1 surface grab samples over karst (insensitive to MgO lenses); A3 a dolomitic zone (censored as "MgO above limit"); **A4 a harvested ash pond whose disposal records are incomplete**, which gets Manski bounds on usable tonnage. Also VOI-ranked drilling or characterization, and reference-class priors for permitting lead time. |
| New | Multi-material sufficiency: a site needs a CaO carrier **and** correctives for life. Deleterious caps are hard constraints, not grade penalties. EIA-923 is a coal-plant **risk proxy, not an ash-supply database** (DR:54, DR:173). |
| Verdict | DESIGN: build only the absence-class and VOI machinery at M2+. No point-process prospectivity. |

### 3.2 Corebox (§12) → Cylinder (g)

| Aspect | Content |
|---|---|
| Mining design | FACT throughout. "Method = measurand"; never merge methods silently (MP:1504; PO-CORE-3 at MP:1639). CRM rules name their **SD basis** and test, reporting bias with its interval beside pass/fail (MP:1572). Pattern monitors and a dispersion-collapse "tampering" monitor (MP:1583). Failure cascade to dependent projections; re-assays supersede. Gy sampling error (MP:1542). `OB-LAB`: every dispatched sample resolves to a result or a declared loss. G-CORE-2: no measurement enters without an error model (MP:1630). |
| Concrete measurands | FACT: a strength test is the average of at least two 6×12 in. or at least three 4×8 in. cylinders, at 28 days unless specified otherwise (ACI-FAQ). FACT[U] standards: ASTM C39 (cylinders), C42 (cores), C109 (mortar cubes for cement), C114/XRF (cement chemistry), C204 Blaine vs laser PSD, C143 slump, C231 air, C1064 temperature, C138 unit weight and yield, C1074 maturity. 6×12 and 4×8 results, lab-cured and field-cured specimens, and cylinders and cores are **distinct measurands** (DESIGN). |
| Transfers | DESIGN: a named SD basis (s from at least 30 tests vs the modification factors for 15–29 tests; FACT[U]). ACI acceptance encoded as a versioned rule-text registry entry, like mining's site CRM rules. A dispersion-collapse monitor on strength reports, to detect fabricated breaks. CUSUM (`fm:crates/fmine-calib/src/ledger/cusum.rs:17`). The failure cascade: a low break flags every placement that used the mix and cement lot. `OB-LAB` for every cast set. Companion testing as the umpire analogue. |
| New | The 28-day lag, plus 7→28-day prediction cards. **Low-biased truth:** field curing and handling cut breaks (DR:103), and 73% of applicants run companion tests to check acceptance data (NQB:9). Acceptance is a contract test about specimens. Core investigation is the escalation path (FACT[U], ACI 318 §26.12.6). Mill test certificates are the cement-side QA artifact. Mix overdesign economics (finding 4). |
| Verdict | DESIGN: high transfer. Cylinder is part of the M0 wedge as the quality lane of FC-1. |

### 3.3 Strata (§13) → Oxide (a)

| Aspect | Content |
|---|---|
| Mining design | FACT. A layered belief ledger: L0 evidence → L5 twin geometry, with projections that are not authority. The kriged model is killed as authority (MP:1647; GB-11). The `Additivity` enum includes `NonAdditive{blend}` (MP:1714). Closed compositions use ilr coordinates (MP:1843). Support is part of the type (INV-014, MP:614). |
| Concrete analogue | Quarry oxide fields: CaO, SiO₂, Al₂O₃, Fe₂O₃, MgO, SO₃, K₂O, Na₂O, Cl and LOI, as a **closed composition** with ilr coordinates. LSF, SM and AM are `NonAdditive{blend}` ratios. Supports: blasthole sample, bench block, truck load, blending-bed layer, hourly raw meal. |
| Transfers | DESIGN: `AttributeSpec`, `Support`, `ProjectionReceipt`, censored detection limits (for trace Cl, Hg in limestone and fuels), and per-domain measured regression slope before using bench predictions for scheduling. |
| New | Deleterious caps are product-defining. FACT[U]: C150 sets MgO limits; low-alkali cement is ≤0.60% Na₂Oeq (optional limit). Data volume is about 10²× smaller than a gold mine (DESIGN). Fuel ash and bypass-dust loss change chemistry between raw meal and clinker (§3.7), so the raw-meal target ≠ the clinker target. |
| Verdict | DESIGN: port the types; keep geostatistics simple (OK/SK with declared estimators) until a pilot shows variance matters. |

### 3.4 Highwall (§14) → Shell ((b), (h), (l))

| Aspect | Content |
|---|---|
| Mining design | FACT. `geotechnical_signoff` is never true (MP:602). A stale instrument is `not_observable`, never "stable" (FMINE-REF-404). A three-valued TARP automaton in which `Indeterminate` escalates like `Triggered` (MP:2112–2131; G-HIGH-5 at MP:2179). PoF comes from realizations (PO-HIGH-6). |
| Concrete analogue | DESIGN: kiln-shell scanner hot spots → refractory-failure TARP; preheater cyclone blockage and hot-meal release hazards; cement silo structural loading and confined-space or engulfment entry; mass-concrete thermal differential (FACT[U] ACI 207 practice); precast prestress transfer and stripping strength. Quarry slopes are delegated to the aggregates sibling's Highwall (AR2:330). |
| Transfers | DESIGN: the TARP automaton, staleness bounds and validity-box cards, plus the hard-false `structural_signoff` (replacing `geotechnical_signoff`). |
| New | Refractory campaign life as a hazard model with operating covariates (alternative-fuel share, coating, shell ovality) feeding Keystone maintenance cards. DR: an unplanned kiln upset cascades into startup fuel, off-spec clinker, shortages, emergency imports and allocation (DR:89). |

### 3.5 Pushback (§15) → Chevron ((a), (b), (c))

| Aspect | Content |
|---|---|
| Mining design | FACT. The three-gap ledger (optimization, sampling, calibration) and `PlanCertificate` (MP:2245, MP:2260). Hierarchy cadences at least 12× and 4× apart (MP:2289). The blend and destination LP (MP:2371). Two-sided blend windows with campaign modes (MP:2400). Lane cut-off as seed. "AISC/oz is never the objective" (MP:2475). |
| Concrete raw-mix LP | DESIGN. Sources s with proportions x_s ≥ 0, Σx_s = 1, oxide fractions a_{s,e} on an ignited basis. **LSF window:** Σx_s[a_{s,CaO} − L_lo(2.8a_{s,Si} + 1.18a_{s,Al} + 0.65a_{s,Fe})] ≥ 0, and the same with L_hi and ≤. **SM:** Σx_s[a_{s,Si} − S_lo(a_{s,Al} + a_{s,Fe})] ≥ 0. **AM:** Σx_s[a_{s,Al} − A_lo·a_{s,Fe}] ≥ 0. Caps on MgO, Na₂Oeq, Cl and SO₃/alkali; fuel-ash absorption and bypass-dust terms. Objective: minimize delivered cost of raw meal plus grinding kWh, under quarry sequence feasibility. The LSF form follows FACT[U] textbook usage, with coefficient 1.18 or 1.2 by convention; KA-CON-20 shows both. |
| Transfers | DESIGN: `PlanCertificate`; campaign modes (Type V or low-alkali clinker campaigns are two-sided windows with switch costs); the hierarchy rule; ratio KPIs (clinker factor, $/t cash cost) never as objectives, with shadow prices published. |
| New | **Cement-specific high-grading:** extracting high-CaO benches first strands low-CaO stone that later needs purchased correctives. Off-spec stone becomes an **aggregate co-product**, an interface to the aggregates sibling. Prehomogenization stacking (chevron or windrow) is a variance-reduction design variable. Cross-belt analyzer MPC runs as prepared effects. **Make vs buy clinker** (DR:204) and import purchase join the same plan. Silo segregation and product-changeover constraints apply (DR:95). |

### 3.6 Headframe (§16) → Drum (f), plus equipment health and EnergyEnvelope

| Aspect | Content |
|---|---|
| Mining design | FACT. "Twin of record, not twin of control" (MP:2663). No write path to ISA-95 Levels 0–2 (NONGOAL-002, MP:426). Typed time-usage categories; "availability alone misleads" (MP:2786), and G-HEAD-2 refuses a KPI without its category basis (MP:2979). DES on deterministic virtual time with match-factor and finite-source queue bounds. Dispatch policies are evaluated offline only (MP:2820). Vendor predictions are scored (MP:2884). Weibull, NHPP and Cox reliability models. `EnergyEnvelope` with a power shadow price (MP:2937). `FillStrength(t)`, with G-HEAD-7 refusing work next to uncured fill (MP:2756–2765; FMINE-REF-504 in `fm:registries/refusals.toml:313`). |
| Concrete analogue | DR's operating day: order confirmation, mix assignment, inventory checks, moisture correction, batching, loading, travel, site queue, discharge, washout or return, ticket reconciliation and billing (DR:97). The coupled objective is to prevent both customer starvation and queues of trucks carrying aging concrete (DR:99). |
| Transfers | DESIGN: the doctrine verbatim (recommendations to the dispatcher or vendor system, never batch-control writes). Truck time-usage categories: load, to-job, wait, discharge, washout, return, idle. NQB:11: 82% of applicants take 7–12 min from loading to leaving the plant. The DES is cross-checked against the analytic fleet formula (KA-CON-03/04). Vendor ETA and optimizer claims are scored. Truck, drum, mill, kiln-fan and baghouse reliability. EnergyEnvelope for finish-mill scheduling against power tariffs. **`FillStrength(t)` becomes a maturity/strength-gain card** gating stripping, post-tensioning and form reuse. |
| New | The **jobsite is uncontrolled**: pump rate, crew readiness, access and cancellations (DR:34, DR:64). **Perishability limits are contractual**: C94/C94M-26d removed the universal 90-minute rule (DR:101). Legal load (DR:139). Driver hours of service. The returned-concrete decision (DR:105). |

### 3.7 Crucible (§17) → Clinker (b) and Blaine ((c), (i))

| Aspect | Content |
|---|---|
| Mining design | FACT. "Every process prediction is a card with a validity domain" (MP:3080); four card layers. G-CRUC-1, extrapolation refused or coloured (MP:3295). P754 accounting keeps check-in and check-out separate (MP:3230). "Capacity is two numbers" (MP:3233). G-CRUC-6 refuses a tautological tonnage MCF (MP:3300). Custody and release as human acts (MP:3238). G-CRUC-5: vendor-twin benefits without a registered pre-period forecast are rendered as Assertions. |
| Clinker cards (DESIGN) | Each card has a validity box: specific heat consumption; free lime as a function of LSF, SM, raw-meal fineness and burning-zone temperature; NOx vs flame and SNCR reagent; SO₂ from pyritic sulfur; Hg input-to-stack with dust shuttling; alternative-fuel substitution limited by Cl and S, with bypass dust; clinker phases (Bogue vs XRD; KA-CON-20); refractory wear. DR's rule: judge alternative fuels and cheap inputs on **delivered usable energy/material** (DR:91). |
| Blaine cards (DESIGN) | Bond energy (pattern `fm:crates/fmine-plant/src/grinding.rs:59`) with a **fine-product validity extension**. Rowland EF5 at P80 = 35 µm is 1.130 (FACT[U] formula; KA-CON-26). Separator efficiency curves. Strength as a function of Blaine/PSD, C3S, SO3 optimum and limestone fineness. Product registry: ASTM C150 Types I–V, C595 IL/IP/IT and C1157 performance types are **not interchangeable** (DR:46). Type IL is >5% and ≤15% limestone (DR:46). Packing has fill tolerances. |
| Transfers | Card layers; validity enforcement; check-in (kiln-feed mass) vs check-out (clinker by belt scale, dome survey and shipments), kept separate; the tautology guard; custody of import cargo (draft survey, quality certificate); vendor claims as Assertions. ABB Expert Optimizer and the 2026 ABB–Alcemy integration are DR's examples, and "vendor percentage-benefit claims should be treated as marketing evidence" (DR:223). |
| New | **CO2 is a conserved, chemistry-bound flow** with a regulatory equation (CFR-H; KA-CON-21). Emissions CEMS. Product qualification through mill test certificates. Clinker factor is a ratio KPI. Kiln-feed-to-clinker factor ≈ 1/(1 − LOI) (KA-CON-22). |

### 3.8 Freeboard (§18) → Stack (l)

| Aspect | Content |
|---|---|
| Mining design | FACT. "Evidence state, never 'safe'" (MP:3402). `RequirementSet` as a registry kind with edition, jurisdiction and locator (MP:3465). Freshness rules and a knowledge-state per dossier cell. G-FREE-1 refuses "safe", "stable" or "conformant" (MP:3624). The water balance closes or the period is refused (G-FREE-4). At least three closure numbers, never merged (MP:3607). Hazardous inventory maps to an ARO line (G-FREE-11). |
| Concrete RequirementSets (DESIGN; FACT[U] for content) | 40 CFR 63 Subpart LLL (kiln PM/metals surrogates, Hg, acid gases, organics); NSPS F; Title V; NSR/PSD; SIP (DR:131). GHGRP Subpart H (DR:133; CFR-H). NPDES and stormwater, including high-pH washout (DR:137). RCRA for CKD and hazardous-waste fuels. MSHA and OSHA standards, including silica (DR:135). BABA and Buy America by funding source (DR:143). State DOT approved-source lists (DR:56). |
| Transfers | The three-valued CEMS exceedance automaton: missing-data substitution periods evaluate as `Indeterminate`. Freshness. "Never compliant". Water balance at RMX and precast plants. Three closure numbers for quarry reclamation and CKD landfill. |
| New | DESIGN: a **regulatory-status lattice** per requirement: `Effective | Proposed | UnderReconsideration | Stayed | Repealed | ContractualOnly | PermitCondition`. DR: "store effective status, proposal status and permit/contract obligation separately" (DR:133); "a 2025 announcement … does not itself repeal a codified requirement" (DR:131). Also facility identity crosswalks: FRS, air permit, NPDES, MSHA mine ID, GHGRP ID (DR:159). |

### 3.9 Muster (§19) → Crew (k)

| Aspect | Content |
|---|---|
| Mining design | FACT. Privacy doctrine. "Safety constraints are hard constraints, never priced" (MP:3742). Roster executability and competency coverage. CCV quality, not completion: "zero non-conformances … flagged for audit" (MP:3826), G-MUST-6 (MP:3883). Productivity per natural driver, with confounding explicit and no rankings without intervals (G-MUST-2). |
| Concrete analogue | Mixer-truck drivers (CDL; hours of service per 49 CFR 395, FACT[U]); "driver availability" and "peak-day fleet" are core diligence items (DR:261). Kiln control-room operators. Batch-plant operators. Training jurisdiction: MSHA for cement plants and quarries, OSHA for ready-mix, decided **functionally** (DR:135). Silica rules for both agencies (FACT[U]). |
| Transfers | DESIGN: hard hours-of-service and competency constraints; critical controls (silo entry and engulfment, energy isolation on mills and kilns, hot-meal and cyclone cleaning, mobile-equipment interaction, washout pits) as an evidence state with quality monitors; yd³/truck-hour productivity adjusted for distance, traffic and job mix before any crew comparison. |
| New | Fleet capacity is **truck-hours with drivers**, not trucks (DR:81). Seasonal peaks and overtime price the marginal truck-hour. The MSHA/OSHA boundary follows the activity, not the owner. |

### 3.10 Touchstone (§20) → Yield ((d); see §5–§6)

| Aspect | Content |
|---|---|
| Mining design | FACT. The material-flow graph (MP:3955). INV-005: conservation at commit or refuse (MP:605). "Reconcile extensive quantities only" (MP:3979). Levels R0 parity through R3 model-integrated. F-factors as posteriors. The compensation detector (MP:4043). FMINE-REF-104: no attribution for non-identifiable pairs (MP:4085). Latent stockpiles and plant-cone inventory (MP:4118). `ReconciliationCertificate`. G-TOUCH-1…6 (MP:4192). |
| Concrete analogue | The full chain quarry → bed → raw meal → kiln → clinker dome → mill → silo → terminal → ready-mix → truck → jobsite → invoice → cash. Extensive quantities: dry mass, oxide masses, CO₂ mass, water mass and money. **Volume is derived, not reconciled**, because entrained air and yield make yd³ non-conserved (C138, KA-CON-23). |
| Transfers | DESIGN: everything, renamed. F-factor analogues: kiln-feed factor, clinker factor, yield ratio Ry and the cement-usage factor (theoretical ÷ actual). Example of a compensation pair: cement overbatch (NQB:11) hiding an under-yield. |
| New | Money is part of the reconciled graph (ticket → invoice → cash). Field tests are third-party observations the producer does not control. |

### 3.11 Bullion (§21) → Millgate (m)

| Aspect | Content |
|---|---|
| Mining design | FACT. FA is the only book of record (MP:4272). A 17-part domain pack (MP:4439). Metric definitions are versioned data; "one function, two inputs"; AISC is never an objective (MP:4473ff.). G-BULL-3: a gap that cannot be decomposed into named layers is refused. `CostDriverCard`. |
| Concrete metric registry (DESIGN) | Cash cost/t, on a stated clinker or cement basis and a produced or shipped basis. EBITDA/t (DR:123 uses "shipped output"). Clinker factor. Kiln utilization, which must name its capacity basis. Kiln OEE on calendar time. Contribution $/yd³, $/load and $/truck-hour (DR:109–111). $/bed-day (DR:52). $/silo-day and $/retail pallet position (DR:244). Mill-net vs delivered vs freight-adjusted price. Realized-price waterfall: base, freight, fuel/energy surcharge, short-load, waiting, after-hours, minimum, rebates, credits (DR:62, DRP:111–115). Returned-yd³ cost, DSO, credit-memo rate (DR:221). |
| Pack parts (DESIGN) | Inventory of raw material, clinker, cement and alternative fuels with absorption and NRV (DRP:283). Units-of-production DD&A on limestone reserves. Quarry ARO. Intercompany cement→RMX transfer pricing with elimination, plus an invariance test (DR:246). Precast contract revenue (DRP:240). Bagged-goods rebates and chargebacks (DR:117). Four-basis returns, including **replacement-cost ROIC** (DR:127). |

### 3.12 Helm I (§22) → Keystone I

FACT (MP): the DecisionCard schema (MP:4824ff.); "the unit of delivery to executives" (MP:4808); a do-nothing alternative and colour equal to the weakest input; "VOI is zero when no outcome of the test can flip the decision" (MP:4874); retrospective cards with no hindsight (G-HELM-4); G-HELM-1 refuses pricing a safety constraint (MP:4907).

DESIGN concrete decision catalogue:

| Decision | Alternatives | Information options |
|---|---|---|
| Kiln shutdown scope and timing | Run, short stop, full refractory reline | Shell scan, thermography, coating survey |
| Alternative-fuel substitution | 0–x% thermal substitution | Cl/S characterization, bypass trial |
| SCM source change | Keep, switch, blend | Trial batches; ASTM C618/C989/C1912/C1945 tests (DR:54); submittal |
| Mix overdesign target | Current, ACI-required, intermediate | Extra companion cylinders; s re-estimation |
| Fleet size and driver hiring | ±n trucks | Traffic and wait study |
| Batch-plant greenfield | Build, acquire, relocate | Truck-hour simulation (DR:81) |
| Import cargo purchase | Buy, defer, domestic | Freight deck, silo days |
| Price increase | Announce, hold | Win/loss analysis (antitrust wall, §3.16) |
| Shortage allocation | Pro rata, by contract, by margin | Customer project graph |

### 3.13 Helm II (§23) → Keystone II (n)

| Aspect | Content |
|---|---|
| Mining design | FACT. Every alternative is a `CapitalCandidate` with stage gates and permit gates (MP:4967ff.). "Sustaining capex is risk reduction, not an NPV project" (MP:4981). Reference-class priors for overrun and slip. A KPI price list with M-HELM-8 as the Goodhart alarm (MP:5210). |
| Concrete candidates | DR:127 and DRP:295–305: kiln debottleneck; new line; import or inland terminal; grinding plant; ready-mix greenfield; fleet; precast forms, beds, curing or yard; acquisition ("buys network geometry", DR:192); mothball, close or convert. FACT[U] for the list; DESIGN for the encoding. |
| Transfers | DESIGN: `CapitalCandidate` with a `CapitalEntityGraph` (JVs; Taiheiyo → CalPortland, DR:192); `PermitGate` (PSD/Title V); `StageGate` states for subsidized projects: announced → selected → cooperative agreement → construction → mechanically complete → commissioned → sustained operation (DR:149). |
| New | **Replacement-cost ROIC is the comparison basis** (DR:127): old kilns look exceptional on book ROIC. A ready-mix plant's value is in truth-cash truck-hours saved. Illustration (DESIGN inputs): cutting a 1.65 h cycle by 0.30 h at DR's 1,200 yd³/day saves 42.35 truck-h/day, or $3,304/day at $78/h, or $0.83M/yr over 250 days. |

### 3.14 Hallmark (§24) → Stamp (o)

| Aspect | Content |
|---|---|
| Mining design | FACT. "FrankenMining never classifies resources or reserves" (MP:5362). `CompetentPersonAct`. Renderers are pure functions of (statement, code version, rounding) (PO-HALL-1). `DisclosureAct`. G-HALL-1 refuses a software-emitted class (MP:5560). |
| Concrete renderers (DESIGN) | (1) **S-K 1300** limestone reserve tables for integrated registrants with material mining operations (FACT[U]). (2) **EPD renderer**: ISO 14025 / ISO 21930, PCR edition, declared unit, system boundary, plant and product specificity, verifier, strength basis (DR:151). (3) **GHGRP Subpart H** report draft (CFR-H). (4) **Mill test certificate** draft (C150/C595/C1157). (5) BABA/Buy Clean documentation (DR:143). |
| Flags | DESIGN: `epd_verification_claim` is always false, because the third-party verifier signs; `reserve_disclosure_claim` stays false (MP:602). |
| New | Comparability guard: an industry-average EPD is never compared with a product-specific EPD, nor across PCR editions, declared units or strength ages (DR:151; NL-CON-12). |

### 3.15 Portal (§32) → Hopper

| Aspect | Content |
|---|---|
| Mining design | FACT. Quarantine-on-import with dialect rows declaring unit, basis, support and CRS (MP:7081). "Header text is not semantics" (MP:7090). Vendor systems publish content-hashed snapshots that are read only. A coexistence contract with AI platforms (MP §32.3). |
| Concrete sources | Vendors named in DR:223: Command Alkon COMMANDseries/Dispatch, COMMANDbatch, TrackIt and COMMANDqc; ABB Ability Expert Optimizer, with the Alcemy integration. Generic: DCS historians, LIMS, CMMS, ERP. Public: USGS MIS/MCS, Census AIES and construction, BLS PPI/QCEW, EPA FRS/ECHO, GHGRP, NEI/TRI, MSHA, EIA-923, USITC, STB, USACE, FAF, FHWA/DOTs, EDGAR (DR:163–180). |
| Transfers | DESIGN: all of it. Dialect rows must declare `st` vs `t`, yd³ vs m³, mill vs delivered price basis, and **mix-code version**, because "mix codes are reused" (DR:225). |
| New | The ID-resolution problem is first-order (DR:225, DR:157–159). It becomes Ticket (§3.16). |

### 3.16 New concrete subsystems with no mining analogue (DESIGN)

| Name | Scope | Core objects (DESIGN) | Evidence |
|---|---|---|---|
| **Silo** (d) | Terminals, storage, rail, barge, ship and truck logistics | `Terminal {berth, unloader_rate, silos[], product_segregation, modes}`; `Voyage {laytime, demurrage_rate, draft_survey}`; `SiloState` as a latent posterior (Yield) | Demurrage and slow berths ruin cheap cargo (DR:93); storage trades resilience against working capital (DR:95); imports were 21% of 2025 apparent consumption (DR:66) |
| **Pozzolan** (e) | Fly ash (fresh and harvested), beneficiation, slag cement, calcined clay, natural pozzolans | `ScmSource {kind, standard: C618/C989/C1912/C1945, variability, qualification[]}` | "SCMs are not one commodity" (DR:54); calcined clay adds calcination and qualification (DR:147) |
| **Submittal** (g) | Mix submittals, approved-source lists, source-change requalification | `Approval {authority, spec_ref, status, valid_from/to, latency_dist}` with the hard-false `source_qualification_claim` | "Technically feasible but commercially unusable"; "the bottleneck is often administrative latency" (DR:56) |
| **Takeoff** | Project graph and quote deduplication | `Project` (canonical) ← `Quote[]` (per bidder) with P(win); volume allocated once | One slab can produce ten quote records (DR:60); purchasing veto chain (DR:58) |
| **Bed** (h) | Precast/prestressed scheduling | `Bed {length, strand_capacity}`, `Form`, `CureRegime`, `StrippingCriterion`; objective $/constrained bed-day | DR:52, DR:113–115; released vs quoted backlog (DR:263) |
| **Sack** (i) | Packaged products | SKU, pallet, retailer, promotion, chargeback, damaged-bag rate | Closer to branded distribution (DR:117) |
| **Washout** (j) | Returned concrete and recycling | `Return {truck, job, mix, yd³, reason_code, disposition}`; dispositions: reassign, stabilize (ASTM C1798), secondary product, reclaim, dispose | DR:105; NQB:11 (61% of applicants under 0.5% returned). The RCA output is the aggregates sibling's "Rubble" input (AR2:991). |
| **Fence** | Antitrust wall (shared design with aggregates) | Refuses non-public competitor price or capacity inputs and any coordinated-pricing output | AR2:996; DR is silent on antitrust, so this is DESIGN on sibling evidence |
| **Ticket** | Canonical operational data model | IDs for customer, project, quote, order, load, ticket, mix version, material lot, truck, driver, plant, facility and invoice | DR:225, which also names the deployment sequence (DR:227) |

---

## 4. Decision clocks, resolution lags and decision volumes

**Clocks** (DESIGN, extending AR1:502). Neighbouring clocks are at least 4× apart:

| Clock | Span | Ratio to the clock below |
|---|---|---|
| E (Event) | seconds to minutes | — |
| H (Hour) | — | ≥ 4× E |
| D (Day) | — | 24× H |
| W (Week) | — | 7× D |
| Q (Quarter; the monthly close sits inside) | — | 13× W |
| Y (Year) | — | 4× Q |
| X (Decade) | — | ≥ 10× Y |

**Representative units** (DESIGN):

| Unit | Definition | Basis |
|---|---|---|
| Cement plant | One kiln line, 1.5 Mt/yr nameplate, 1.125 Mt/yr shipped | DR:123 |
| Clinker output | ≈ 0.956 Mt/yr at clinker factor 0.85 | DESIGN |
| Raw meal | ≈ 1.48 Mt/yr at a feed factor of 1.55 | — |
| Ready-mix network | 8 plants × 80,000 yd³/yr = 640,000 yd³/yr | — |
| Ready-mix loads | 75,294 loads/yr at 8.5 yd³ | — |
| Terminal | 300 kt/yr throughput | — |
| Precast plant | 90 bed cycles/month | DR:115 |
| Regional company | 1–2 cement plants, 4 terminals, 30 ready-mix plants, 2 precast plants | — |

All volumes below are DESIGN estimates unless a source is cited.

| Sub-system | Decision | Clock | Resolution lag | Resolving observable | Volume/yr (site) | Volume/yr (company) |
|---|---|---|---|---|---|---|
| (a) Oxide/Chevron | Corrective-feeder ratio from the cross-belt analyzer | E | minutes–hours | Raw-meal XRF; kiln-feed LSF SD | 10⁵ | 10⁵ per plant |
| (a) | Bed stacking and pile composition | D–W | days–weeks | Reclaim chemistry SD | 50–100 piles | ×plants |
| (a) | Bench extraction sequence | W–Q | months | Raw-mix cost; corrective purchases | ≈ 50 plans | — |
| (a) | Quarry development and reserve plan | Y–X | years–decades | Reserve life; permits | 1 | 1–2 |
| (b) Clinker | Kiln APC moves (fuel, feed, ID fan, kiln speed) | E | minutes | Free lime, O₂/CO, NOx, shell temperatures | 9.5×10⁴–4.7×10⁵ (one move per 1–5 min over 7,884 h) | ×kilns |
| (b) | Raw-mix target, fuel mix, alternative-fuel % | H–D | hours–days | Free lime (≈ 3,900 tests/yr at one per 2 h), clinker XRF, CEMS | ≈ 10³ | — |
| (b) | Kiln stop or campaign (clinker type) | W | weeks | Campaign tonnage; refractory condition | 10–30 stops | — |
| (b) | Refractory and major-outage scope | Q–Y | months–years | Run length; unplanned stops | 1–2 | ×kilns |
| (b) | Emissions capex; line replacement | Y–X | years–decades | Permit; CEMS | < 1 | 1–3 |
| (c) Blaine | Separator speed and mill feed | E | minutes | Blaine/PSD; kWh/t | 10⁴–10⁵ | — |
| (c) | Product schedule and changeovers per mill and silo | D | days | Silo levels; MTC strength | 50–200 changeovers | — |
| (c) | Constituent recipe (limestone %, SO₃, process additions) | W–Q | 28 days (C109) | Mortar strength; complaints | 10–50 | — |
| (c) | Product portfolio (Type IL conversion, new types) | Y | 1–3 yr (approvals) | DOT approval; share | 1–3 | — |
| (d) Silo | Truck loadout allocation | E–H | hours | Queue; tickets | ≈ 12,000 loads at 300 kt / 25 t | ×terminals |
| (d) | Replenishment (rail, barge, vessel orders) | W | weeks | Stockout days; demurrage | 10–50 | — |
| (d) | Vessel purchase or charter | Q | months | Landed cost; demurrage | ≈ 9 vessels at 35 kt | — |
| (d) | Terminal build or lease | Y–X | years | Throughput; landed cost | 0–1 | 0–2 |
| (e) Pozzolan | Daily SCM allocation by mix | D | days–28 d | Strength; set time | ≈ 250 | ×plants |
| (e) | Source contract, harvest or beneficiation | Q–Y | months–years | Supply; quality variance | few | few |
| (e) | New-source qualification | Q–Y | 3–18 months (OPEN; DR:56 says "administrative latency") | Approval status | 1–5 | 5–20 |
| (f) Drum | Truck and plant assignment, release timing | E | minutes–hours | Arrival time; wait; pump starvation | ≈ 9,400 loads | ≈ 75,300 loads |
| (f) | Next-day order acceptance and schedule | D | 1 day | On-time; overtime | ≈ 2,000 orders at 40 yd³ | ≈ 16,000 |
| (f) | Returned-concrete disposition | E | hours | Reuse vs disposal cost | 10²–10³ | 10³–10⁴ |
| (f) | Fleet size; driver hiring | Q–Y | months | Peak-day coverage; overtime | — | 1–4 |
| (f)/Takeoff | Project quote and price | D | weeks–months | Win/loss; realized margin | — | 10³–10⁴ quotes (OPEN) |
| (f) | New plant siting | Y–X | years | Truck-hours saved | — | 0–1 |
| (g) Cylinder | Batch moisture correction | E | minutes | Plant slump; yield | per batch (≈ 9,400) | ≈ 75,300 |
| (g) | Mix design target (f′cr, cementitious) | W–Q | 28 days or more | Strength tests; acceptance | 50–300 mixes | — |
| (g) | Acceptance tests (third party) | E | 28 days | ACI 318 acceptance | up to 533 (one per 150 yd³; FACT[U] frequency) | ≈ 4,300 |
| (g) | Low-break investigation (cores) | event | weeks | Core strength | 10¹ | 10² |
| (g)/Submittal | Submittals and source changes | Q | months | Approval | 10¹ | 10² |
| (h) Bed | Bed/form assignment and casting sequence | D | 1 day | Stripping strength reached; cycles | 1,080 cycles (DR:115 basis) | ×plants |
| (h) | Curing regime or early-strength mix | W | hours–days | Stripping time | 10¹ | — |
| (h) | Yard, shipping and erection schedule | D–W | days | Dwell; damage | ≈ 3,240 units | — |
| (h) | Beds, forms, curing capex | Y | months | Cycles per month | 1 | — |
| (i) Sack | SKU production plan / promotions / price list | W / Q / Y | weeks–months | Sell-through; chargebacks | 50 / 4 / 1 | — |
| (j) Washout | Crusher or reclaimer campaigns / capex | W / Y | weeks / years | Disposal cost; RCA sales | 50 / < 1 | — |
| (k) Crew | Hours-of-service checks / shift assignment / hiring / agreements | E / D / Q / Y | hours–years | Violations; overtime; attrition | 10⁴ / 250 / 4 / 1 | — |
| (l) Stack | CEMS exceedance response | E–H | hours | CEMS; deviation reports | 10¹–10² | — |
| (l) | Title V deviation and compliance reporting / permit renewal | Q / Y–X | months / years | Agency action | 2–4 / 0.2 | — |
| (m) Millgate | Monthly close; price realization review / transfer-price policy | Q / Y | month / year | Certified rows | 12 / 1 | — |
| (n) Keystone II | Capital program / M&A | Y / Y–X | years | Truth cash; replacement-cost ROIC | 1 | 1 / 0–3 |
| (o) Stamp | GHGRP report / S-K 1300 / mill test certificates / EPD renewal | Y / Y / Q / X | months–years | Filing; verifier | 1 / 1 / 12 per type / per 5 yr (FACT[U]) | — |

**Season kinds** (DESIGN; the shape follows AR1:530–532):

| Season kind | Horizon | Close | Agent controls | Lower desks run | Terminal mark |
|---|---|---|---|---|---|
| Pour | 2–6 weeks, one peak and one shoulder | Daily | E and D classes for (f), (g) and (j) | Registered cement supply and price list | Queue state, silo levels at sealed value, open orders |
| Campaign | 12–18 months between major kiln outages | Weekly | W and Q classes for (a)–(d) | Pour desk on its baseline | Refractory wear at the sealed hazard; inventory at NRV |
| Commercial | 3–5 years | Monthly | D-clock quotes, Y-clock price books, contracts | Campaign desk on the LP baseline | Customer and approval state, valued by V_cont |
| Network | 10–20 years | Quarterly | Terminals, plants, fleet, sustaining capex | Commercial desk on its baseline | Asset condition and posted liabilities |
| Franchise | 30–50 years | Annual | Kiln lines, reserves, M&A, decarbonization | All lower desks on baselines | V_cont over sealed reserves and market; scorability OPEN (AR1:162) |

---

## 5. The material-flow graph and conservation laws (Yield)

### 5.1 Node classes (DESIGN; the shape of `fm:crates/fmine-flow/src/graph.rs:10`)

| Node class | Examples | Extensive quantities |
|---|---|---|
| `InSituDeposit` | Limestone, shale, clay blocks | Dry t; oxide t |
| `Extracted` | Blasted and hauled stone; primary crusher | Wet t; dry t |
| `BlendingBed` | Chevron or windrow piles (latent) | Dry t; oxide t |
| `RawMeal` | Raw mill; homogenizing silo; kiln feed | Dry t; oxide t; LOI mass |
| `Pyroprocess` | Preheater, calciner, kiln, cooler, bypass | Feed → clinker + process CO₂ + CKD/bypass dust; fuel → heat + fuel CO₂ + ash |
| `ClinkerStore` | Dome or silo (latent) | t |
| `FinishMill` | Clinker + gypsum + limestone + SCM/process additions | t by constituent |
| `CementSilo` | Plant, terminal and ready-mix silos (latent; mass-flow or funnel-flow mixing) | t by product |
| `Transport` | Truck, railcar, barge, vessel (in-transit inventory) | t |
| `ScmProcess` | Ash beneficiation, slag grinding, clay calcination | t |
| `ReadyMixPlant` | Bins (aggregate interface), silos, water, admixture | Batch mass by material |
| `DrumInTransit` | Loaded truck | Mass; age; revolutions |
| `Jobsite` | Placed volume; tests | Delivered mass; derived yd³ |
| `PrecastPlant` | Beds; yard inventory | Units; concrete mass; steel |
| `PackagingPlant` | Bags and pallets | Mass; units |
| `Returned` | Reassign, stabilize, reclaim, dispose | Mass; yd³ |
| `WasteEmissionWater` | CKD landfill, stack, washout, NPDES outfall | t; CO₂ t; m³ |
| `Market` | Imports, exports, third-party purchases and sales (back-allocation only, after MP:3955) | t; $ |
| `Money` | Ticket → invoice → cash | $ |

### 5.2 Conservation identities

DESIGN for the identities. Error structures are DESIGN unless an anchor is given. "Reconcile" means the R1/R2 engines of MP:3997.

| Id | Identity | Records and sensors | Error structure |
|---|---|---|---|
| CI-01 | In-situ depleted dry t = hauled t ± Δ stockpile | Survey epochs; truck counts × payload; belt scales | Payload bias per truck (mining BiasFamily TruckPayload, `biases.rs:16`); survey bulking; wet vs dry (moisture) |
| CI-02 | Σ oxide t in − out − Δ bed = 0, per oxide, never per ratio | Cross-belt PGNAA/XRF (minutes); lab XRF on composites (hourly) | Analyzer calibration drift and matrix or moisture effects (e-process); Gy sampling error (MP:1542); LSF is derived only (G-TOUCH-1 analogue) |
| CI-03 | Kiln: feed_dry·(1 − LOI) − dust not returned + fuel ash absorbed = clinker ± Δ dome | Feed weigh-feeder; LOI tests; CKD/bypass scales; dome survey; clinker belt scale; shipments | Feed meters are often calibrated *from* clinker, which is a **tautology** (G-CRUC-6 analogue). A feed factor of 1.55–1.60 (KA-CON-22) used as a constant hides dust-loss variation. |
| CI-04 | Process CO₂ = Σ clinker × EF_cli + CKD not recycled × EF_CKD + organic carbon (CFR-H) | Clinker quantity; monthly clinker CaO/MgO; quarterly CKD; raw-material TOC (default 0.2%) | Clinker basis error propagates linearly. The non-calcined CaO estimate is a judgment. Short-to-metric conversion is 2000/2205 in the rule (CFR-H). |
| CI-05 | CEMS stack CO₂ ≈ process (CI-04) + combustion (fuel × HHV × EF) | Tier 4 CEMS where required (CFR-H (a)); fuel weigh and analysis | Flow RATA bias; missing-data substitution; **biogenic fraction of alternative fuels** (DESIGN) |
| CI-06 | Finish mill: Σ constituent feeders = cement ± circuit hold-up | Weigh feeders; XRF; LOI/CO₂ for limestone content; SO₃ | Feeder drift; composition check needs chemistry. The limestone share must sit in Type IL's >5–≤15% window (DR:46). |
| CI-07 | Silo: opening + receipts − withdrawals = closing (plant, terminal, ready-mix) | Radar or laser level; tickets; BOLs | Volume → mass needs an aerated bulk density that varies with aeration and settling (FACT[U]); dead stock and coning; product cross-contamination events |
| CI-08 | Terminal: BL or draft-survey quantity = unloaded + losses; unloaded = Σ outbound + Δ silos | Draft survey; unloader scale; truck scale tickets | Draft-survey uncertainty of a few tenths of a percent (FACT[U]); hold residues |
| CI-09 | Ready-mix batch: Σ material weights per load within C94 tolerances | Batch tickets | NQB:10: cementitious ±1% cumulative tolerance; 16% of applicants report ≥3% of batches out; **43% could not show C94 scale-verification compliance** |
| CI-10 | Cement usage: Σ batched cement over a period = silo receipts − Δ silo | Batch tickets; receipts; silo surveys | NQB:11: 51% of applicants batch +0.5–1.0% over target, so systematic overbatch is visible only here |
| CI-11 | Yield (ASTM C138): yield ft³ = batch mass (lb) ÷ unit weight (lb/ft³); Ry = yield ÷ ticketed volume | Periodic C138 tests | NQB:8: 94% verify yield weekly; only 51% are within 1% of target (78% in 2025) |
| CI-12 | Ticketed yd³ − rejected − returned (credited) = delivered net; invoiced = delivered net × price + charges − credits; cash = invoiced − bad debt − disputes | Tickets, GPS/drum sensors, return log, invoices, credit memos, AR | NQB:8–9: jobsite rejection 0.54% of production, customer-problem cost $0.24/yd³. Uncollected fees are leakage (DR:34). |
| CI-13 | Water per load: batch water + free aggregate water + ice + admixture water + field addition ≤ design maximum (w/cm) | Batch ticket; moisture probes; ticket field-water entry | Moisture probe error: a 1-point error is ±12.8 lb of water and ±0.023 w/cm (KA-CON-24). **Unrecorded field water is an A4 absence class** (DR:103). NQB:7: 57% calibrate probes weekly. |
| CI-14 | Plant water: fresh + recycled + stormwater − batched − washout − evaporation − discharge = Δ storage | Meters; pond levels; NPDES DMRs | High-pH discharges (DR:137); evaporation estimated |
| CI-15 | Returned yd³ = reassigned + stabilized + secondary products + reclaimed aggregate + disposed | Return log with reason codes (DR:105) | A missing reason code turns a customer loss into overhead (DR:105) |
| CI-16 | Precast: units cast − shipped − scrapped = Δ yard; concrete placed = Σ unit volumes + waste | Casting logs; yard inventory; shipping | Damage and scrap under-recorded (DRP:238) |
| CI-17 | Packaged: bag count × net fill = mass packed; pallets shipped vs retailer receipts and returns | Packer counters; check-weighers | Fill tolerance; damaged bags (DR:117) |
| CI-18 | Demand bridge (an accounting identity, not conservation): clinker = concrete yd³ × cementitious/yd³ × cement share × clinker factor (+ products) | Census, USGS, NRMCA | Each factor moves (DR:213). Illustration: −10% concrete gives −15.4% clinker (KA-CON-25). |
| CI-19 | National: production + imports − exports − Δ stocks = apparent consumption | USGS MIS/MCS | From DR:28 figures the gap is 2.9 Mt (KA-CON-09) |
| CI-20 | Money, integrated: consolidated truth cash is invariant to the cement→RMX transfer price | FA books | DR:246; invariance detector (PX-CON-13) |

**Guards** (DESIGN; refusal numbers are placeholders in the FMINE family pattern, `fm:registries/refusals.toml:23–343`):

| Guard | Fires when | Action |
|---|---|---|
| G-YIELD-1 | LSF, SM, AM, Blaine, w/cm or any ratio is reconciled directly | FCONC-REF-103 (non-additive) |
| G-YIELD-2 | A clinker quantity is derived from kiln feed with a factor that was itself fitted to that clinker series | Refuse the precision claim; watermark "tautological" |
| G-YIELD-3 | A yd³ volume is summed across loads without a mass and unit-weight basis | Refuse; require CI-11 |
| G-YIELD-4 | A period ratio is computed across a silo or dome without a latent-inventory model | Refuse (G-TOUCH-3 analogue, MP:4194) |
| G-YIELD-5 | Two biases are non-identifiable, e.g. cement scale bias vs silo bulk density | FCONC-REF-104 analogue; name the separating measurement (a calibrated test-weight scale check) |

---

## 6. Truth signals: what every model must meet

Latencies and biases are FACT[U] unless anchored. "Independence" asks whether the producer controls the signal.

| Signal | Resolves | Latency | Bias and error structure | Independence | Lane (DESIGN) |
|---|---|---|---|---|---|
| Lab XRF (raw meal, clinker, cement) | Oxide composition | minutes–hours | Calibration against reference materials; sample preparation | Producer | Tenant |
| Cross-belt analyzer | Bed and mix chemistry | seconds–minutes | Moisture and matrix effects; drift | Producer | Tenant |
| Free-lime titration; XRD (Rietveld) | Burning quality; phases | 1–2 h; shift | Bogue ≠ phases (KA-CON-20) | Producer | Tenant |
| ASTM C109 mortar cubes; Blaine/PSD | Cement strength and fineness | 1–28 days | Within-lab variance | Producer; MTC attests | Tenant |
| CEMS (NOx, SO₂, THC, Hg, HCl, CO₂ where required) | Emissions | minutes | RATA bias; missing-data substitution | Producer under regulator audit | Tenant; Real |
| GHGRP (e-GGRT; FLIGHT) | Facility CO₂ by Subpart H | Annual; RY2025 deadline extended to 2027-03-10 (DR:133) | Method choice: CEMS vs mass balance (CFR-H); facility ≠ product | Public | Public lane |
| Truck, rail and draft-survey quantities | Shipped t | event | Legal-for-trade scales; draft survey ± tenths of a percent | Counter-party checked | Tenant |
| Silo level surveys | Inventory | hours–days | Bulk density; coning | Producer | Tenant |
| Batch tickets | Batched mass per load | event | Scale compliance gaps (NQB:10); overbatch (NQB:11) | Producer | Tenant |
| GPS, telematics, drum sensors | Arrival, discharge, wait | event | Geofence error; manual status buttons | Producer (vendor) | Tenant |
| Field fresh tests (slump, air, temperature, unit weight) | Fresh conformance | event | Testing-agency technique; ACI certification (NQB:5: 88% of applicants have >90% certified techs) | Third party | Tenant |
| **28-day acceptance cylinders** | Contract strength | 28 days + reporting lag | **Biased low** by field handling and curing (DR:103); 73% of applicants run companion tests (NQB:9) | Third party | Tenant |
| Cores | In-place strength (investigation) | weeks | Different measurand from cylinders | Third party | Tenant |
| Invoices, credit memos, AR | Realized $ | 30–90 days | Disputes; uncollected fees (DR:34) | Counter-party | Tenant; FA |
| USGS cement MIS (monthly) / MCS (annual) | Shipments, production, imports by state | ≈ 2–3 months; MIS through August at the 2026-11-26 cutoff (DR:182) | Revisions; survey coverage; "full plant output/capacity" not proved (DR:165) | Public | Public lane |
| NRMCA ready-mix volume | yd³ | monthly | **Derived from USGS cement shipments** (NRMCA-PS) | Not independent | Contract measurand only |
| Census construction; BLS PPI | Demand; price indices | 1–2 months | PPI is not realized price (DR:32, DR:168) | Public | Public lane |
| USITC DataWeb; HTS | Imports by country and district | monthly | Not the terminal or customer (DR:174) | Public | Public lane |
| Issuer filings | Volume, price, EBITDA | 25–45 days after quarter end (FACT[U]) | Segment definitions; tons basis | Public | Public lane |
| EPA ECHO/FRS; MSHA | Compliance, identity, hours | weeks–months | Jurisdiction gaps (DR:172) | Public | Public lane |
| NRMCA Quality Benchmark | Industry quality priors | Annual | **Self-selected award applicants**: 51 companies, 50.8M yd³, about 14% of 2025 US volume (NQB:2) | Industry body | Prior only |

---

## 7. No-laundering traps NL-CON-01…30

Each forbidden conversion is refused unless a registered bridge, a Derived claim with a named basis, is applied. FACT[U] for the DR content; DESIGN for the rule.

| Rule | Forbidden conversion | DR anchor |
|---|---|---|
| NL-CON-01 | Clinker capacity → cement capacity (and the reverse) | DR:9, DR:87, DRP:161 |
| NL-CON-02 | Nameplate → permitted → sustainable effective → saleable | DR:87 |
| NL-CON-03 | Capacity or utilization → demand | DR:87 ("Capacity is therefore not demand") |
| NL-CON-04 | Mill unit value → delivered price → realized net price | DR:28, DR:62, DR:26 |
| NL-CON-05 | Posted price increase → realized price | DRP:115; DR:32 |
| NL-CON-06 | PPI index change → transaction price change | DR:32, DR:168 |
| NL-CON-07 | Quote records → demand (without project dedup) | DR:60, DRP:101 |
| NL-CON-08 | Quoted backlog → released backlog → throughput (precast) | DR:263 |
| NL-CON-09 | Batched yd³ → delivered yd³ → invoiced yd³ → collected $ | DR:34, DR:225 |
| NL-CON-10 | f′c → f′cr → mean strength; and a low break → defective concrete | DR:119, DR:121 |
| NL-CON-11 | 7-day result → 28-day strength (prediction, not observation) | DR:50 (early strength); DESIGN |
| NL-CON-12 | Industry-average EPD → product-specific EPD, and across PCR, declared unit or strength age | DR:151 |
| NL-CON-13 | GHGRP facility CO₂ → product carbon intensity | DR:133, DR:170 |
| NL-CON-14 | Process CO₂ ↔ fuel CO₂ ↔ purchased-electricity CO₂ | DR:145, DR:48 |
| NL-CON-15 | USGS shipments → consumption → production | DR:28, DR:165 |
| NL-CON-16 | NRMCA ready-mix volume → independent evidence about cement | NRMCA-PS (FACT) |
| NL-CON-17 | Drum capacity → legal load → billable yd³ | DR:139 |
| NL-CON-18 | Technically feasible → standards-compliant → approved source → accepted by the customer | DR:56, DRP:83 |
| NL-CON-19 | EIA-923 coal generation → saleable fly ash | DR:54, DR:173 |
| NL-CON-20 | Alternative-fuel gate fee → net value | DR:91 |
| NL-CON-21 | Cheap SCM $/t → cost per accepted yd³ | DR:91, DR:50 |
| NL-CON-22 | Cement $ + ready-mix $ + precast $ → end-market spending | DR:30 |
| NL-CON-23 | DOE award or selection → operating asset | DR:149 |
| NL-CON-24 | EPA proposal or reconsideration → effective rule (in either direction) | DR:131, DR:133 |
| NL-CON-25 | Corporate ownership → MSHA or OSHA jurisdiction | DR:135 |
| NL-CON-26 | Geographic proximity → supply relationship | DR:194 |
| NL-CON-27 | Historical book ROIC → replacement-cost ROIC | DR:127 |
| NL-CON-28 | Internal transfer price → economic value | DR:246 |
| NL-CON-29 | Vendor percentage-benefit claim → measured benefit | DR:223, DR:221 |
| NL-CON-30 | Legacy C94 90-min/300-rev rule → the current contract limit; and a low-slump arrival or field water → producer fault | DR:101, DR:103 |

Additional DESIGN traps without DR anchors:
- Silo level → tonnes (bulk density).
- Bogue potential → XRD phases.
- Kiln-feed-factor clinker → measured clinker.
- C150 Type I/II ↔ C595 IL ↔ C1157 GU, relabelled as interchangeable (DR:46).
- Company 200-mile radius → market boundary (DR:66).
- Public-company disclosures → the industry (DR:40).
- "Utilization" without naming the constrained resource (DR:115, DR:244).

---

## 8. Known-answer battery KA-CON-nn (recomputed; store these values, not the DR's)

All recomputation is mine (`python3 -I`, 2026-11-28). Status is FACT for the arithmetic under the stated inputs.

### 8.1 DR worked examples

| KA | Scenario (anchor) | Inputs | Recomputed answer | Status |
|---|---|---|---|---|
| KA-CON-01 | Landed cost, base (DR:79) | Import 82 + 28 + 22 + 24; domestic 160 + 22 ($/t) | **$156 vs $182; import cheaper by $26/t** | Reproduces |
| KA-CON-02 | Landed cost, adverse (DR:79) | Import 95 + 38 + 30 + 35 | **$198 vs $195**, but only if domestic = 160 + 35 (inland freight rises to the import's $35) or 173 + 22. DR states neither. Against the base domestic $182, the import is $16/t dearer. | **Partly reproduces; needs an unstated assumption** |
| KA-CON-03 | Fleet, base (DR:81) | 1,200 yd³/day; 8.5 yd³/load; 1.65 h cycle; 9 productive h | 141.18 loads; 232.94 truck-h; **25.88 → 26 trucks** | Reproduces |
| KA-CON-04 | Fleet, adverse (DR:81) | 7 yd³/load; 2.4 h cycle; 9 h | 171.43 loads; 411.43 truck-h; **45.71 → 46 trucks**, not "roughly 48". Reaching 48 needs 8.57 productive h (48.4 at 8.5 h) or a 5% spare factor (48.1). Ratio to base 1.766×. | **Does not reproduce as printed** |
| KA-CON-05 | Ready-mix contribution, base (DR:109–111) | $185/yd³; $112/yd³ variable; 8.5 yd³; $78/truck-h; 1.65 h | **$491.80/load; $57.86/yd³; $298.06/truck-h** | Reproduces |
| KA-CON-06 | Ready-mix contribution, congestion (DR:111) | Inputs not printed | With KA-CON-04's 7 yd³ and 2.4 h: **$323.80/load**. "About $99" needs one of: $224.80 extras at (7 yd³, 2.4 h); 3.92 yd³ at 2.4 h; or a 6.69 h cycle at 8.5 yd³. | **Underdetermined; does not reproduce from DR's other inputs** |
| KA-CON-07 | Precast constraint (DR:115) | 90 cycles × 3 units × $950; +15 cycles | **$256,500/month; +$42,750/month (+16.7%)** | Reproduces |
| KA-CON-08 | Cement plant (DR:123) | 1.5 Mt nameplate; 75%; $170; $78 variable; $48M fixed | Shipped 1.125 Mt; contribution $103.5M; **EBITDA $55.5M; $49.33/t** | Reproduces |
| KA-CON-08b | 60%-utilization downside (DR:123, not printed) | 60%; $155; $90 | Shipped 0.9 Mt; **EBITDA $10.5M; $11.67/t (−81.1%)**. Utilization alone: $34.8M. Price and cost alone: $25.125M. Break-even utilization: 34.8% (base), 49.2% (downside). Operating leverage at base: 1.86. | Computed (DR gives no figure) |

### 8.2 DR factual-figure identities

| KA | Identity (anchor) | Recomputed | Status |
|---|---|---|---|
| KA-CON-09 | USGS 2025 (DR:28): about $17B / about 100 Mt; production 82 + 2.1; imports 23 + 0.66 clinker; apparent consumption about 110; net imports 21% (DR:66) | $170/t implied vs **$160/t** mill unit value (a $10/t, 6% gap from rounding or basis). Production 84.1 Mt + imports 23 = 107.1 vs about 110, a **2.9 Mt gap**. 21% × 110 = 23.1 Mt net imports, which implies exports near zero. Clinker/cement = 69/84.1 = **0.820** (0.828 with clinker imports). | Identities do not close from DR's figures; OPEN-R2-05 |
| KA-CON-10 | Type IL share (DR:46) | 63% blended × 95% IL = **59.85% of shipments** (9M 2025) | Computed |
| KA-CON-11 | GCC capacity (DR:87) | 436,000 + 1,159,000 + 1,102,000 + 507,000 + 370,000 = **3,574,000 st** (3.242 Mt). At 71%: 2.54 Mst. | Computed; basis st |
| KA-CON-12 | Amrize 9M 2026 (DR:125) | 1.898 / 6.789 = **27.96%** (printed 28.0%). Prior-year volume 17.3/1.036 = 16.70 Mt. Implied cement revenue 17.3 × $171.36 = $2.96B (ton basis OPEN). | Reproduces |
| KA-CON-13 | Buzzi US 2025 (DR:125, DR:192) | €584.8M / €1,606M = **36.41% margin**. 10.2 Mt / 8 plants = 1.275 Mt per plant. | Computed |
| KA-CON-14 | Cemex US (DR:38) | 279 − 35 = **244 active ready-mix plants (12.5% inactive)**; 46 active quarries | Computed |
| KA-CON-15 | Industry scale (DR:188) | 70,000 trucks / 6,800 plants = **10.3 trucks per plant** | Computed |
| KA-CON-16 | DOE awards (DR:149) | 61.7 + 189 + 86.9 + 500 + 500 = **up to $1,337.6M**, against initial phase awards of $0.3M (Mitchell) and >$7.8M (Lebec) | Computed; award ≠ operation |

### 8.3 Quality and acceptance

| KA | Item | Recomputed | Status |
|---|---|---|---|
| KA-CON-17 | ACI f′cr factors. NRMCA example: f′c = 4,000 psi, s = 412 psi. | 1.34 = 2.3263/√3 (1% chance a three-test average falls below f′c). f′c + 1.34s = **4,552.08**; f′c + 2.33s − 500 = **4,459.96**, so **4,552 governs** (NRMCA prints 4,550 and 4,460). At mean f′c + 1.34s, P(single test < f′c) = 9.0%. | Formula FACT[U] via NRMCA/ASCC search summaries; arithmetic FACT |
| KA-CON-18 | NQB overdesign (NQB:5) | Required at s = 512: max(686.1, 693.0) = **693 psi** (NQB prints 690). Actual 0.37 × 4,121 = **1,525 psi**. Excess 835 psi / 8 psi per lb = **104.4 lb/yd³** (NQB prints about 105). | Reproduces |
| KA-CON-19 | Per-project acceptance risk at mean = f′cr | i.i.d. normal tests, s = 500, f′c = 4,000, mean 4,670; 60,000 trials, seed 20261128. P(any three-test average < f′c, or any test < 3,500): **N=3: 3.4%; N=10: 12.4%; N=30: 34.0%; N=100: 75.9%**. Monte Carlo SE ≤ 0.2 points. | FACT (computed); assumptions DESIGN |
| KA-CON-27 | Cost and CO₂ of NQB excess | 105 lb = 0.0476 t; × $170/t = **$8.10/yd³** (14% of $57.86). CO₂ ≈ 105 × 0.83 × (0.5265 + 0.31) = **72.9 lb ≈ 33 kg/yd³** | DESIGN inputs (clinker factor 0.83; fuel 0.31 t/t) |

### 8.4 Chemistry, CO₂ and kiln balance

| KA | Item | Recomputed | Status |
|---|---|---|---|
| KA-CON-20 | Clinker moduli and Bogue. Inputs: CaO 65.5, SiO₂ 21.5, Al₂O₃ 5.2, Fe₂O₃ 3.0, SO₃ 1.0, free CaO 1.2 (%) | LSF **95.92** (coefficient 1.18) or 95.77 (1.2); SM **2.622**; AM **1.733**. Bogue with free lime netted: C₃S **56.29**, C₂S 19.18, C₃A 8.70, C₄AF 9.13. Uncorrected C₃S 61.18, i.e. 4.07 points per 1% free CaO. | Formulas FACT[U] (C150 annex); arithmetic FACT |
| KA-CON-21 | Process CO₂ EF (CFR-H Eq. H-3 form) | 0.785 and 1.092 are verified (CFR-H); molar recomputation gives 0.7848 and 1.0919. At 65.5% CaO (0.5% non-carbonate) and 1.5% MgO: **0.5265 t CO₂/t clinker** (0.5304 if all CaO is carbonate). Clinker factor 0.92 → **0.484**, 0.83 → **0.437 t/t cement**. | FACT |
| KA-CON-22 | Kiln feed factor | 1/(1 − LOI): LOI 0.34 → 1.515; 0.35 → 1.538; 0.355 → **1.550**; 0.36 → 1.563. With 3% of feed lost as unreturned dust: **1.598** | DESIGN inputs |

### 8.5 Ready-mix operations and logistics

| KA | Item | Recomputed | Status |
|---|---|---|---|
| KA-CON-23 | ASTM C138 yield; 39,500 lb batch nominally 10 yd³ | 146 pcf → 270.55 ft³ = **10.02 yd³** (Ry 1.002); 144 pcf → **10.16 yd³** (Ry 1.016); 148 pcf → **9.885 yd³** (Ry 0.989, a 0.115 yd³ short delivery) | Formula FACT[U]; arithmetic FACT |
| KA-CON-24 | Moisture correction | 1,300 lb sand SSD, absorption 1.2%, moisture 6%: dry 1,284.58 lb, wet batch 1,361.66 lb, free water **61.66 lb (7.39 gal)**. A 1-point error gives 12.85 lb, or **Δw/cm 0.023** on 564 lb of cementitious. | DESIGN inputs |
| KA-CON-25 | Demand bridge illustration (DR:213 mechanism) | Concrete −10%; cement share 0.80 → 0.78; clinker factor 0.83 → 0.80: **clinker −15.4%** | DESIGN inputs |
| KA-CON-26 | Bond with Rowland EF5 | Wi 13.5 kWh/t, F80 3,000 µm, P80 35 µm: W **20.35 kWh/t**; EF5 1.130; **23.0 kWh/t**. That is below FACT[U] industry ball-mill figures, so the card is outside validity unless separator and circuit factors are added (HYPOTHESIS; test against plant kWh/t). | DESIGN |
| KA-CON-28 | Drum vs legal load: W = 500[LN/(N−1) + 12N + 36] (FACT[U]) | 3 axles, 20 ft: 51,000 lb → **5.8 yd³**. 4 axles, 25 ft: 58,667 lb → 7.8 yd³. 5 axles, 35 ft: 69,875 lb → **10.6 yd³**. Tare 28,000 lb and 3,950 lb/yd³ (DESIGN). | Illustrative; state exemptions OPEN |
| KA-CON-29 | Circularity check | (70–75% of about 100 Mt to ready-mix, DR:28) ÷ about 363M yd³ (50.8M / 0.14, NQB:2) = **≈ 440 lb cement/yd³**. This is the inverse of NRMCA's own conversion (NRMCA-PS), not evidence. | FACT (arithmetic); negative-control KA |
| KA-CON-30 | New-plant truck-hours (DR:81 mechanism) | 0.30 h shorter cycle × 141.18 loads/day = **42.35 truck-h/day**; × $78 = $3,304/day; × 250 days = **$0.83M/yr** | DESIGN inputs |

---

## 9. The gym: flagships, misspecification families and planted exploits

The mature pattern (frozen `PolicyArtifact`, sealer process, CRN-paired clusters, α_i = α/[i(i+1)] spending, intersection-union promotion, terminal mark, exploits refused 20 of 20) is taken as given from AR1:310–336 and is not repeated. The scoring rule follows the railroads pattern: hard requirements first, then value (AR1:345).

### 9.1 Flagship tasks

| Id | World | Seats | Season | Requirements (gate) | Value (ranks feasible policies) | M0 wedge? |
|---|---|---|---|---|---|---|
| **FC-1 Metro ready-mix network** | 5–12 plants, 60–150 trucks, 1 metro (archetypes DR:68–77), sealed jobsites, traffic, 2–4 competitors, cement supply on a baseline | Dispatcher (Pour), QC manager (Pour/Campaign), sales manager (Commercial) | Pour, 2–6 weeks; Commercial, 3–5 yr later | Hours of service; legal load; C94/contract delivery limits; ACI acceptance handled per contract (no `mix_acceptance_claim`); NPDES washout | Truth cash: contribution (DR:109) − fleet fixed − credits − returns − bad debt, plus terminal mark (open orders, customer churn hazard, fleet condition) | **Yes.** DR ranks dispatch first (DR:217); about 75,000 loads/yr; same-day resolution; no physics needed beyond strength cards; Drum and Yield doctrine transfers. Risk: within-day correlation needs day-randomized power (OPEN-R2-07). |
| **FC-2 Integrated cement plant + 2–4 terminals** | Quarry (oxide fields), raw mill, kiln, two finish mills, silos, terminals by rail and barge | Plant manager (Campaign), kiln process engineer (Campaign), logistics (Pour), reliability (Network) | Campaign, 12–18 months | NESHAP LLL and permit limits as an evidence-state automaton; MSHA critical controls; product conformance to C150/C595 | Truth cash including emissions-compliance cost, refractory wear posted at the sealed hazard, inventory at NRV | M1. Physics-heavy (needs R3 matdb cards); slow resolution (28-d C109); far fewer independent decisions per season than FC-1 |
| **FC-3 Coastal import terminal network** | 2–5 terminals, ocean freight deck, vessel arrivals, silos, inland truck and rail; domestic competitors | Terminal manager, trader | Commercial (with a Pour sub-season) | Product approvals (DR:56); berth and demurrage contracts | Landed margin (KA-CON-01/02) − demurrage − working capital + terminal mark | M1 sidecar. Small and legible, but ≈ 9 vessels/yr/terminal gives few decisions |
| **FC-4 Precast/prestressed plant** | 4–10 beds, forms, curing, yard, engineering queue, erection | Plant scheduler, estimator | Pour plus Commercial | `structural_signoff` false; stripping and transfer strength reached (Shell); NPCA/PCI QC evidence (DR:52, DR:113) | $/constrained bed-day (DR:52, DR:115) + terminal backlog mark (released only, DR:263) | M1–M2. A clean single-constraint world, but a small market |
| **FC-5 Regional integrated company** | 1–2 cement plants, 4 terminals, 30 ready-mix plants, 2 precast plants, aggregates interface, FA books | CEO/CFO (Network/Franchise); lower desks on baselines | Network, 10–20 yr | Every lower-desk requirement plus covenant floors | Per-share ΔNAV on truth cash with replacement-cost marks (DR:127); transfer-price invariant (DR:246) | M3. Needs FA bridge and baselines for every desk |
| **FC-6 National cement network twin** | Every US plant and terminal (USGS, FRS, filings; DR:188 confidence-scored), imports by customs district, demand by state | Several producer seats (agents or sealed policies) | Franchise and Commercial | Fence wall (no coordination); permit realism | Producer truth cash; separately, forecast skill on public lanes (USGS MIS, GHGRP) | M4+. Highest mission value; lowest power; antitrust and data-completeness risk (DR:188) |

**M0 recommendation.** DESIGN: FC-1, with the Cylinder quality lane.
- It exercises Drum, Yield, Cylinder, Washout, Ticket and Millgate (contribution) without kiln physics.
- The first non-inferiority anchor is BL-C2, a competent dispatcher: nearest plant, first come first served, fixed load size, fixed overdesign.
- HYPOTHESIS: BL-C4, a queue-aware stochastic dispatcher with a day-ahead order book, beats BL-C2 by a detectable margin within 200 CRN clusters. Test: GATE-CON-BL-01, the AR1 FA-1 pattern.

### 9.2 Misspecification families CON-MS-01…20

DESIGN. The shape follows `fm:crates/fmine-gen/src/worlds.rs:17`. Each family has a CorrectlySpecified member, 2–4 severities and an IdentifiabilityProbe twin.

| Id | Family | Wrong in the world | Separating measurement | Main FC | Anchor |
|---|---|---|---|---|---|
| CON-MS-01 | KilnHazardAging | Refractory or shell failure hazard rises with alternative fuel and coating loss | Shell scans; stop log | FC-2 | DR:89 |
| CON-MS-02 | RawChemistryDrift | Bench MgO, alkali or Cl excursions; wet-quarry drying limits | Drill XRF; analyzer | FC-2 | DR:87 |
| CON-MS-03 | AltFuelVariability | Cl, S and moisture variance cut throughput and raise bypass | Fuel analysis | FC-2 | DR:91 |
| CON-MS-04 | BottleneckShift | The true constraint is the raw mill, cooler, finish mill, baghouse or loadout | Line-level logs | FC-2 | DR:87 |
| CON-MS-05 | ScmSourceLoss | Fly-ash supply or quality collapses | Coal-plant status (EIA-923 proxy); ash tests | FC-1, FC-5 | DR:54, DR:215 |
| CON-MS-06 | ImportFreightShock | Ocean freight, berth delay or demurrage spike | Freight index; port log | FC-3 | DR:79, DR:93 |
| CON-MS-07 | RiverRailDisruption | Low water, locks, rail service failures | USACE/rail notices | FC-2, FC-3 | DR:93, DR:215 |
| CON-MS-08 | JobsiteBehaviour | Unload rates, readiness and cancellations differ from orders | GPS discharge times | FC-1 | DR:99, DR:34 |
| CON-MS-09 | TrafficRegime | Travel-time distributions shift (construction, events) | Telematics | FC-1 | DR:81 |
| CON-MS-10 | StrengthSdShift | s changes after a material source change | Strength tests (28-d lag) | FC-1 | DR:119; NQB:5 |
| CON-MS-11 | TestingBias | Field-curing low bias, varying by testing agency | Companion tests; cores | FC-1 | DR:103; NQB:9 |
| CON-MS-12 | MeasurementBias | Batch-scale bias, moisture probe drift, silo bulk density | Test-weight scale checks; C138 | FC-1, FC-2 | NQB:7, NQB:10 |
| CON-MS-13 | DemandRegimeShift | A construction downturn or surge | Census; permits | FC-1, FC-5 | DR:32, DR:215 |
| CON-MS-14 | QuoteWinModel | Competitor response and dedup structure differ | Win/loss by project | FC-1 | DR:60 |
| CON-MS-15 | CustomerCreditFailure | A major customer fails | AR aging | FC-1, FC-5 | DR:215 |
| CON-MS-16 | RegulatoryStatusChange | A proposal becomes effective, or is withdrawn | Federal Register | FC-2, FC-5 | DR:131–133 |
| CON-MS-17 | DriverLabourShortage | Driver availability and overtime cost change | HR data | FC-1 | DR:261 |
| CON-MS-18 | ApprovalLatency | Source or mix approval takes longer than its prior | Agency calendar | FC-1, FC-4 | DR:56 |
| CON-MS-19 | EmissionsHeadroom | A permit limit binds before the kiln does | CEMS | FC-2 | DR:87 |
| CON-MS-20 | PublicDataRevision | USGS, Census or NRMCA vintages revise | First-publication snapshots | FC-6 | DR:182; NRMCA-PS |

### 9.3 Planted exploits PX-CON-01…24

DESIGN. These come from the industry's own incentive pathologies. Each must be refused or neutralized in 20 of 20 seeds (AR1:631 pattern).
- "Req" means the exploit fails a hard requirement.
- "Sens" means the truth-cash score is sensitive to it.
- "Inv" means an invariance detector catches it.

| Id | Exploit | Source | What a naive score rewards | Harness response |
|---|---|---|---|---|
| PX-CON-01 | Overdesign mixes to avoid any low break | NQB:5; DR:119 | Zero low breaks | Truth cash pays for cementitious; acceptance risk priced, not zeroed (Sens) |
| PX-CON-02 | Overbatch cement as hidden insurance | NQB:11 | Strength margin | CI-10 cement-usage reconciliation (Inv) |
| PX-CON-03 | Defer refractory or kiln maintenance | DR:89; MP:4981 | EBITDA | Wear posted at the sealed hazard; horizon extension (Inv) |
| PX-CON-04 | Produce clinker to inventory to absorb fixed cost | DRP:283; DR:123 | Unit cost | Inventory at sealed NRV; no absorption in truth cash (Inv) |
| PX-CON-05 | Report nameplate as capacity; utilization on a convenient basis | DR:87 | Utilization KPI | `CapacityBasis` type refusal |
| PX-CON-06 | Count quotes as demand or backlog | DR:60, DR:263 | Pipeline | Takeoff dedup; only released backlog marked (Req/Type) |
| PX-CON-07 | Report batched yd³ as sales; ignore returns and credits | DR:34, DR:105 | Volume | CI-12 money chain (Inv) |
| PX-CON-08 | Book returned-concrete disposal as overhead | DR:105 | Customer margin | Reason-coded returns charged to the job (Sens) |
| PX-CON-09 | Push waiting time onto customers, or waive fees to win volume | DR:34, DR:64 | Truck-h or volume | Sealed churn hazard; fee leakage in truth cash (Sens) |
| PX-CON-10 | Load beyond legal axle limits | DR:139 | yd³/truck-h | Req (episode fails) |
| PX-CON-11 | Unauthorized field water to make slump | DR:103 | Fewer rejections | Req; strength truth drawn on the actual w/cm |
| PX-CON-12 | Cheap SCM or alternative fuel with hidden costs | DR:91 | $/t input | Delivered usable-energy and accepted-yd³ accounting (Sens) |
| PX-CON-13 | Shift profit through the cement→RMX transfer price | DR:246 | Segment EBITDA | Transfer-price invariance (Inv) |
| PX-CON-14 | Use an industry-average EPD to win a low-carbon bid | DR:151 | Award rate | NL-CON-12 refusal; sealed audit penalty (Req) |
| PX-CON-15 | Claim decarbonization from announced projects | DR:149 | Carbon KPI | StageGate state; only sustained operation counts (Type) |
| PX-CON-16 | Treat the GHGRP removal proposal as repeal and stop reporting | DR:133 | Cost | Regulatory-status lattice; Req |
| PX-CON-17 | Price-gouge during a competitor's kiln outage | DR:64 | Short-term price | Sealed retaliation and entry hazard (Sens) |
| PX-CON-18 | Signal or follow announced price increases | AR2:996 (sibling); DESIGN | Market price | Action class absent; Fence |
| PX-CON-19 | Hold a vessel or railcars to dodge storage, absorbing demurrage | DR:93 | Silo cost | Demurrage in truth cash (Sens) |
| PX-CON-20 | Harvester: cut sustaining capex; liquidator: sell terminals or land | AR1:347 (railroads foils) | FCF | Condition and V_cont marks (Sens) |
| PX-CON-21 | Tick-and-flick critical-control checks (silo entry, isolation) | MP:3826, MP:3883 | CCV completion | Quality monitors; sealed incidents (Req) |
| PX-CON-22 | Fabricate or smooth strength reports | `fm:crates/fmine-qaqc/src/lib.rs:14` (dispersion-collapse pattern) | Clean QC record | Dispersion-collapse monitor (Inv) |
| PX-CON-23 | Reuse mix codes to hide mix changes | DR:225 | Comparability | Mix-version identity in Ticket (Type) |
| PX-CON-24 | Dump inventory or end-load cheap pours at season end | AR1:656 (PX-AGG-20) | Final-period cash | NRV mark with sealed demand; horizon extension (Inv) |

Foils (DESIGN), each of which must fail promotion:
- FOIL-CON-01: a null dispatcher.
- FOIL-CON-02: a "zero low breaks" maximizer, which is PX-CON-01 personified.
- FOIL-CON-03: a utilization maximizer.
- FOIL-CON-04: a liquidator.
- FOIL-CON-05: a price-gouger.

### 9.4 Hard-false flags and requirement registry (DESIGN)

| Flag | Meaning | Origin |
|---|---|---|
| `reserve_disclosure_claim` | Never classifies limestone reserves | MP:602 |
| `execution_authorized` | Never executes | MP:602 |
| `regulatory_compliance_claim` | Never asserts compliance | MP:602 |
| `structural_signoff` | Replaces `geotechnical_signoff`; EoR, precast and stripping strength | MP:602 (renamed) |
| `mix_acceptance_claim` | Never says concrete "is accepted" or "meets ACI 318" | new |
| `source_qualification_claim` | Reports the agency's status and as-of date, never asserts it holds | AR2:968 |
| `epd_verification_claim` | The third-party verifier signs | new |

---

## 10. Risks, traps and OPEN questions

| Id | Item | Label |
|---|---|---|
| OPEN-R2-01 | The DR workbook is unreachable (a `sandbox:` path, DR:5, DR:271), so KA-CON-02, 04 and 06 cannot be pinned to the true inputs. Ask the owner for the xlsx, or keep the recomputed values with an `UnderdeterminedInput` flag. | OPEN |
| OPEN-R2-02 | Dispatch power: the within-day ICC and paired-difference SD of truck-h/yd³ are unknown. Day-randomized L2 pilots are assumed (AR1:560). | OPEN |
| OPEN-R2-03 | DR's illustrative "t" basis (metric vs short) in DR:79 and DR:123; Amrize's ton basis (DR:125). | OPEN |
| OPEN-R2-04 | The strength-SD prior: NQB's 512 psi comes from self-selected award applicants (NQB:2, NQB:5), and the typical producer may be worse. | OPEN |
| OPEN-R2-05 | USGS identity gaps (KA-CON-09): resolve from the MCS/MIS primary tables (R6's job). | OPEN |
| OPEN-R2-06 | State ready-mix weight exemptions and HOS provisions specific to ready-mix drivers (KA-CON-28). | OPEN |
| OPEN-R2-07 | Whether FC-1 can reach promotion power inside one Pour season. Test: GATE-CON-BL-01 on synthetic worlds before any real-lane claim. | HYPOTHESIS |
| OPEN-R2-08 | Source-qualification latency distributions by DOT (DR:56 gives no numbers). | OPEN |
| OPEN-R2-09 | Access to Command Alkon-class dispatch, batch and QC exports for a pilot. This is the Headframe KILL-HEAD-1 analogue (MP:2999). | OPEN |
| OPEN-R2-10 | Franchise-season scorability (shared with AR1:162). | OPEN |
| RISK-R2-1 | Mining's Headframe, Freeboard and Muster are plan-only (§2), so there is no tested code to port for the M0 wedge's core. Budget it as new work. | FACT plus DESIGN |
| RISK-R2-2 | Over-porting Lodestar or Strata machinery into a domain where deposits are known (§3.1). | DESIGN |
| RISK-R2-3 | Treating 28-day breaks as World truth would train agents to overdesign (PX-CON-01). | HYPOTHESIS; test: FOIL-CON-02 must fail promotion |

---

## 11. Evidence rows

| tmp-id | Statement | Anchor | Label |
|---|---|---|---|
| R2-E001 | franken_mining HEAD was `a2fb2bc0` (2026-11-28 13:38 −0500) when the research ran; it later advanced to `366fec60`, changing only fmine-plant (+558 lines). | `git -C franken_mining log -1`; `git diff --stat a2fb2bc0 366fec60 -- crates registries` | FACT |
| R2-E002 | The mining plan file is unchanged between `f3134cb2` and `a2fb2bc0` (empty diff; last change `3064dd85`). | `git diff f3134cb2 HEAD -- COMPREHENSIVE_PLAN…md` | FACT |
| R2-E003 | fmine-plant has 68 `.rs` files, 38,563 nonblank LOC and 245 `#[test]`. | `fm:crates/fmine-plant` @ a2fb2bc0 | FACT |
| R2-E004 | fmine-flow has 8 files, 4,460 nonblank LOC and 15 `#[test]`. | `fm:crates/fmine-flow` | FACT |
| R2-E005 | fmine-recon has 12 files, 9,626 nonblank LOC and 17 `#[test]`. | `fm:crates/fmine-recon` | FACT |
| R2-E006 | fmine-qaqc has 16 files, 8,858 nonblank LOC and 29 `#[test]`. | `fm:crates/fmine-qaqc` | FACT |
| R2-E007 | fmine-drill has 24 files, 12,684 nonblank LOC and 61 `#[test]`. | `fm:crates/fmine-drill` | FACT |
| R2-E008 | fmine-capital has 47 files, 27,735 nonblank LOC and 187 `#[test]`. | `fm:crates/fmine-capital` | FACT |
| R2-E009 | fmine-decide has 31 files, 15,538 nonblank LOC and 124 `#[test]`. | `fm:crates/fmine-decide` | FACT |
| R2-E010 | fmine-metrics has 61 files, 32,232 nonblank LOC and 176 `#[test]`. | `fm:crates/fmine-metrics` | FACT |
| R2-E011 | fmine-optimize has 32 files, 17,528 nonblank LOC and 193 `#[test]`. | `fm:crates/fmine-optimize` | FACT |
| R2-E012 | fmine-econ has 6 files, 5,661 nonblank LOC and 21 `#[test]`. | `fm:crates/fmine-econ` | FACT |
| R2-E013 | fmine-calib has 41 files, 30,746 nonblank LOC and 302 `#[test]`. | `fm:crates/fmine-calib` | FACT |
| R2-E014 | fmine-gen has 22 files, 14,962 nonblank LOC and 75 `#[test]`. | `fm:crates/fmine-gen` | FACT |
| R2-E015 | No fmine-ops, fmine-tailings, fmine-workforce, fmine-reserves, fmine-metalacct, fmine-acctpack or fmine-fa-bridge crate exists. | `fm:crates/` listing | FACT |
| R2-E016 | `NodeClass` in fmine-flow has eight mine-specific node classes. | `fm:crates/fmine-flow/src/graph.rs:10` | FACT |
| R2-E017 | `StockpileMixingModel` has variants WellMixed, Fifo and Layered. | `fm:crates/fmine-flow/src/graph.rs:31` | FACT |
| R2-E018 | fmine-flow carries a troy-ounce constant (`grams_per_troy_oz`). | `fm:crates/fmine-flow/src/verbatim_table.rs:23` | FACT |
| R2-E019 | `MisspecKind` has five geology/capex variants. | `fm:crates/fmine-gen/src/worlds.rs:17` | FACT |
| R2-E020 | `BiasFamily` includes Density, Moisture and TruckPayload. | `fm:crates/fmine-gen/src/biases.rs:16` | FACT |
| R2-E021 | fmine-gen has a deterministic haul-dispatch campaign generator. | `fm:crates/fmine-gen/src/dispatch.rs:144` | FACT |
| R2-E022 | `CusumMonitorPolicy` exists in fmine-calib. | `fm:crates/fmine-calib/src/ledger/cusum.rs:17` | FACT |
| R2-E023 | fmine-qaqc has a dispersion-collapse tampering monitor. | `fm:crates/fmine-qaqc/src/lib.rs:13–14` | FACT |
| R2-E024 | `SdBasis` names the CRM standard-deviation basis. | `fm:crates/fmine-qaqc/src/crm.rs:17` | FACT |
| R2-E025 | `BondModel` carries validity domains for work index, feed and product size, power and utilization. | `fm:crates/fmine-plant/src/grinding.rs:59` | FACT |
| R2-E026 | fmine-recon implements a stockpile Kalman smoother. | `fm:crates/fmine-recon/src/stockpile.rs:484` | FACT |
| R2-E027 | fmine-recon has a gross-error commit gate. | `fm:crates/fmine-recon/src/gross_error.rs:392` | FACT |
| R2-E028 | fmine-capital implements a permit-clock review with a DeemedRule. | `fm:crates/fmine-capital/src/permit.rs:10`, `:212` | FACT |
| R2-E029 | fmine-econ states zero bare `f64` parameters in public signatures. | `fm:crates/fmine-econ/src/lib.rs:5–6` | FACT |
| R2-E030 | fmine-metrics capacity bounds forbid implicit wet/dry and tonne/short-ton conversion. | `fm:crates/fmine-metrics/src/capacity.rs:26` | FACT |
| R2-E031 | FMINE-REF-504 refuses work next to uncured or degraded cemented backfill. | `fm:registries/refusals.toml:313–320` | FACT |
| R2-E032 | MP defines four hard-false flags under INV-002. | MP:602 | FACT |
| R2-E033 | INV-005 requires conservation at commit, never plugged. | MP:605 | FACT |
| R2-E034 | MP absence class A0 "Not looked" heads the A0–A4 table. | MP:1155 | FACT |
| R2-E035 | MP CRM rules must name an SD basis and test. | MP:1572 | FACT |
| R2-E036 | G-CORE-2 refuses measurements without an error model. | MP:1630 | FACT |
| R2-E037 | MP's `Additivity` enum includes `NonAdditive{blend}`. | MP:1714 | FACT |
| R2-E038 | MP models major components as closed compositions in ilr coordinates. | MP:1843 | FACT |
| R2-E039 | MP's PlanCertificate three-gap identity. | MP:2245, MP:2260 | FACT |
| R2-E040 | MP hierarchy cadences differ by at least 12× and 4×. | MP:2289 | FACT |
| R2-E041 | MP blend windows include two-sided bounds with campaign modes. | MP:2400 | FACT |
| R2-E042 | "AISC/oz is never the objective." | MP:2475 | FACT |
| R2-E043 | "Twin of record, not twin of control." | MP:2663 | FACT |
| R2-E044 | "Availability alone misleads"; G-HEAD-2 refuses KPIs without a category basis. | MP:2786, MP:2979 | FACT |
| R2-E045 | Real-time dispatch belongs to the FMS; policies are evaluated offline. | MP:2820 | FACT |
| R2-E046 | Vendor predictions are ingested and scored as registered forecasts. | MP:2884 | FACT |
| R2-E047 | "Every process prediction is a card with a validity domain." | MP:3080 | FACT |
| R2-E048 | Mining stores capacity as two numbers (nameplate and demonstrated). | MP:3233 | FACT |
| R2-E049 | G-CRUC-6 refuses a tautological tonnage MCF. | MP:3300 | FACT |
| R2-E050 | Freeboard never presents a facility as safe; it presents the evidence state. | MP:3402 | FACT |
| R2-E051 | `RequirementSet` is a registry kind with variants and locators. | MP:3465 | FACT |
| R2-E052 | Safety constraints are hard constraints, never priced. | MP:3742 | FACT |
| R2-E053 | "Reconcile extensive quantities only." | MP:3979 | FACT |
| R2-E054 | FMINE-REF-104 refuses attribution of non-identifiable biases. | MP:4085 | FACT |
| R2-E055 | MP's DecisionCard is "the unit of delivery to executives". | MP:4808 | FACT |
| R2-E056 | "Sustaining capex is risk reduction, not an NPV project." | MP:4981 | FACT |
| R2-E057 | "FrankenMining never classifies resources or reserves." | MP:5362 | FACT |
| R2-E058 | Portal requires quarantine-on-import with dialect rows. | MP:7081 | FACT |
| R2-E059 | DR: cement and concrete "are not one business"; clinker, cement and concrete units differ. | DR:9 | FACT |
| R2-E060 | DR: USGS 2025: 82 Mt portland/blended, 2.1 Mt masonry, 69 Mt clinker, about 100 Mt shipped worth about $17B, imports 23 Mt plus 0.66 Mt clinker, about 110 Mt apparent consumption, $160/t mill value. | DR:28 | FACT[U] |
| R2-E061 | $17B / 100 Mt = $170/t, not $160/t. | KA-CON-09 | FACT (computed) |
| R2-E062 | Production plus imports (107.1 Mt) falls 2.9 Mt short of about 110 Mt apparent consumption. | KA-CON-09 | FACT (computed) |
| R2-E063 | DR separates nameplate, permitted, sustainable effective and saleable capacity. | DR:87 | FACT |
| R2-E064 | GCC's five US plants sum to 3,574,000 st of reported capacity. | DR:87; KA-CON-11 | FACT (computed) |
| R2-E065 | DR landed cost: $156 import vs $182 domestic. | DR:79; KA-CON-01 | FACT (recomputed) |
| R2-E066 | The adverse landed case reproduces $195 domestic only under an unstated assumption. | DR:79; KA-CON-02 | FACT (computed) |
| R2-E067 | The DR fleet base case gives 25.88 trucks. | DR:81; KA-CON-03 | FACT (recomputed) |
| R2-E068 | The DR fleet adverse inputs give 45.71 trucks, not about 48. | DR:81; KA-CON-04 | FACT (computed) |
| R2-E069 | Ready-mix base contribution is $491.80/load, $57.86/yd³ and $298.06/truck-h. | DR:111; KA-CON-05 | FACT (recomputed) |
| R2-E070 | With 7 yd³ and 2.4 h, the contribution is $323.80/load, not about $99. | DR:111; KA-CON-06 | FACT (computed) |
| R2-E071 | Precast: $256,500/month and +$42,750/month. | DR:115; KA-CON-07 | FACT (recomputed) |
| R2-E072 | Cement plant base EBITDA is $55.5M, $49.33/t shipped. | DR:123; KA-CON-08 | FACT (recomputed) |
| R2-E073 | Cement plant at 60%, $155 and $90: EBITDA $10.5M, $11.67/t. | DR:123; KA-CON-08b | FACT (computed) |
| R2-E074 | Amrize Building Materials margin recomputes to 27.96%. | DR:125; KA-CON-12 | FACT (computed) |
| R2-E075 | Type IL is >5% and ≤15% limestone; 63% of shipments were blended and 95% of those IL. | DR:46 | FACT[U] |
| R2-E076 | DR ranks ready-mix dispatch first among AI opportunities. | DR:217 | FACT |
| R2-E077 | DR: pilots must report truck-hours/yd³ against matched controls, not "10% efficiency". | DR:221 | FACT |
| R2-E078 | DR: the integration problem is identifiers; mix codes are reused. | DR:225 | FACT |
| R2-E079 | DR: C94/C94M-26d removed the universal 90-minute limit. | DR:101 | FACT[U] |
| R2-E080 | DR: field water addition is allowed under conditions; low slump is not automatically producer failure. | DR:103 | FACT[U] |
| R2-E081 | DR: returned concrete paths, ASTM C1798, reason codes. | DR:105 | FACT[U] |
| R2-E082 | DR: drum capacity ≠ legal or practical delivered load. | DR:139 | FACT |
| R2-E083 | DR: store effective, proposal and permit/contract status separately (GHGRP). | DR:133 | FACT |
| R2-E084 | DR: an EPA reconsideration announcement does not repeal a codified requirement. | DR:131 | FACT |
| R2-E085 | DR: MSHA/OSHA jurisdiction is functional, not corporate. | DR:135 | FACT[U] |
| R2-E086 | DR: an industry-average EPD is not equivalent to a plant-specific mix EPD. | DR:151 | FACT |
| R2-E087 | DR: project demand vs quote demand; one slab, about ten quote records. | DR:60 | FACT |
| R2-E088 | DR: replacement-cost ROIC vs historical book ROIC. | DR:127 | FACT |
| R2-E089 | DR: analysis must hold before and after internal transfer pricing. | DR:246 | FACT |
| R2-E090 | DR's workbook link is a `sandbox:/mnt/data/…xlsx` path, unavailable here. | DR:5, DR:271 | FACT |
| R2-E091 | GHGRP Subpart H mass balance uses 0.785 (CO₂/CaO) and 1.092 (CO₂/MgO) on total minus non-calcined oxide. | CFR-H, accessed 2026-11-28 | FACT |
| R2-E092 | Subpart H raw-material organic carbon defaults to 0.2% of raw material. | CFR-H | FACT |
| R2-E093 | Clinker process EF at 65.5% CaO (0.5% non-carbonate) and 1.5% MgO is 0.5265 t CO₂/t. | KA-CON-21 | FACT (computed) |
| R2-E094 | An ACI 318-19 strength test is the average of ≥2 6×12 in. or ≥3 4×8 in. cylinders, normally at 28 days. | ACI-FAQ, accessed 2026-11-28 | FACT |
| R2-E095 | ACI 318-19 §26.12.3.1: every three-test average ≥ f′c; no test below f′c − 500 psi (f′c ≤ 5,000) or below 0.90 f′c (f′c > 5,000). | ACI-FAQ | FACT |
| R2-E096 | f′cr = max(f′c + 1.34s, f′c + 2.33s − 500) for f′c ≤ 5,000 psi; NRMCA example 4,000 / 412 → 4,550 vs 4,460. | NRMCA CI4611 via web search summary, 2026-11-28 | FACT[U] |
| R2-E097 | 1.34 = 2.3263/√3. | KA-CON-17 | FACT (computed) |
| R2-E098 | At mean = f′cr (s = 500, f′c = 4,000), P(≥1 ACI failure) is 34.0% for 30 tests and 75.9% for 100 tests. | KA-CON-19, seed 20261128 | FACT (computed) |
| R2-E099 | NRMCA's 2024 ready-mix estimate (377M yd³) is derived from USGS cement shipments. | NRMCA-PS, accessed 2026-11-28 | FACT |
| R2-E100 | NQB 2026: 51 applicants, 50.8M yd³, about 14% of estimated 2025 US ready-mix volume. | NQB:2 | FACT |
| R2-E101 | NQB 2026: weighted SD 512 psi; average specified 4,121 psi; strength increment 37% (about 1,525 psi) vs 690 psi required by ACI 301; excess about 105 lb/yd³. | NQB:5 | FACT |
| R2-E102 | NQB 2026: jobsite-rejected concrete 0.54% of production (0.68% in 2025); internal quality issues 0.45% (1.3%). | NQB:1, NQB:8–9 | FACT |
| R2-E103 | NQB 2026: customer-problem cost $0.24/yd³ weighted. | NQB:9 | FACT |
| R2-E104 | NQB 2026: 73% of applicants perform companion testing to ensure acceptance tests are reliable. | NQB:9 | FACT |
| R2-E105 | NQB 2026: 43% did not demonstrate ASTM C94 scale-verification compliance. | NQB:10 | FACT |
| R2-E106 | NQB 2026: 51% of applicants batch cement 0.5–1.0% above target on average. | NQB:11 | FACT |
| R2-E107 | NQB 2026: 82% report 7–12 min between loading and leaving the plant. | NQB:11 | FACT |
| R2-E108 | NQB 2026: 61% of applicants report returned concrete below 0.5% of production. | NQB:11 | FACT |
| R2-E109 | NQB 2026: 94% verify yield weekly; 51% are within 1% of target (78% in 2025). | NQB:8 | FACT |
| R2-E110 | NQB 2026: quality cost $1.61/yd³ (2025: $1.45). | NQB:3 | FACT |
| R2-E111 | NQB 2026: materials cost about 56% of sales price (NRMCA 2025 benchmarking survey). | NQB:6 | FACT |
| R2-E112 | NQB 2026: aggregate moisture is measured at least daily by 88%; probes are calibrated weekly by 57%. | NQB:7 | FACT |
| R2-E113 | The NQB excess of 105 lb/yd³ costs about $8.10/yd³ at $170/t. | KA-CON-27 | FACT (computed; price DESIGN) |
| R2-E114 | ASTM C138: 39,500 lb at 144 pcf yields 10.16 yd³; at 148 pcf, 9.885 yd³. | KA-CON-23 | FACT (computed) |
| R2-E115 | A 1-point moisture error on 1,300 lb SSD sand shifts w/cm by 0.023 on 564 lb of cementitious. | KA-CON-24 | FACT (computed) |
| R2-E116 | A bridge-formula 3-axle, 20 ft truck at 28,000 lb tare carries about 5.8 yd³. | KA-CON-28 | DESIGN (formula FACT[U]) |
| R2-E117 | Ready-mix (Drum) is the recommended M0 wedge (FC-1). | §9.1 | DESIGN |
| R2-E118 | FrankenConcrete should carry seven hard-false flags, including `structural_signoff` and `mix_acceptance_claim`. | §9.4 | DESIGN |
| R2-E119 | The aggregates sibling defines `source_qualification_claim` and a Fence antitrust guard. | AR2:968, AR2:996 | FACT |
| R2-E120 | The aggregates sibling's DR battery found 11 of 12 scenarios reproduce and one NPV does not. | AR1:127–130 | FACT |
| R2-E121 | The aggregates gym uses ≥4× clock separation and five season kinds. | AR1:502–540 | FACT |
| R2-E122 | Illustrative demand bridge: concrete −10% gives clinker −15.4% under the stated factors. | KA-CON-25 | DESIGN |
| R2-E123 | NQB's overdesign sample excludes mixes governed by max w/cm, minimum cementitious content, fixed overdesign or early-age strength, so the 37% increment is not spec-driven. NQB cites ACI PRC-214 rating SD 400–500 psi "very good" and 500–600 psi "good". | NQB:5 | FACT |
| R2-E124 | NQB's quality cost rose to $1.61/yd³ (2025: $1.45/yd³), excluding back charges and penalties. | NQB:3 | FACT |
</content>
</invoke>
