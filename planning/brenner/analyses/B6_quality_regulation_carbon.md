# B6 — Quality, regulation, carbon, safety and antitrust

| Field | Value |
|---|---|
| Pass | B6 Quality, regulation, carbon, safety and antitrust |
| Pane | sub_6 (subagent) |
| Session | RS-20261128-how-should-frankenconcrete-be |
| Pivotal question | How are acceptance testing, regulatory status that changes, emissions and product carbon, decarbonization projects, safety jurisdiction and antitrust represented honestly in claims, guards and refusals? Which quantities are Indeterminate by design? What is the hard-false flag set? How is the antitrust wall ("Fence") built? (PU-6; MO §B6) |
| Inputs read | `intake/MO-PASS-B1-B7.md` (full); `intake/question_of_record.md` (full); MOR_CASE header, Decision Contract, Part A by grep (E013–E025, E039–E045, E053–E057, E066–E078, E083–E098), Part C E200–E365 in full, Part C notes, footer (Owner Facts → Source Access) in full; R7 §0, §1, §3.a.4–3.a.5, §3.d, §3.m, §3.o, §5.3, §6; R2 §1 (findings 9–13), §3.8–§3.16, §7, §8.3–§8.4, §9.2–§9.4, §10; R4 §0 (findings 13–17), §2.5.4–§2.5.6, §2.5.13, §5.2–§5.4; R6 §2.4, §5, §6; mining plan §18 (Freeboard) and INV-002; aggregates `PLAN_SPINE.md` S7/S10, `plan_parts/P3B.md` §21.5–§21.6, `brenner/analyses/X3_agy1_on_B3.md` §2.3–§2.4, `ADJ_lead_X1-X8.md` ADJ-X3-3, ADJ-P-9, ADJ-P-10; aggregates R2 §2.20.5, §2.20.10 |
| Commits checked | franken_mining HEAD `b7179c32` (MOR_CASE recorded `11c5ca27`; the §18 and INV-002 text was read at `b7179c32` and matches E014/R2's MP:602, MP:3402 citations by content; line numbers below are at `b7179c32`). franken_aggregates and franken_forestry are non-git working trees (read 2026-11-28 ≈16:30 local). No other sibling code was read. |
| External re-checks (this pass, 2026-11-28) | Federal Register API (GHGRP documents; Portland-cement documents; 2026-06584; 2026-05586; scrap-tire query); eCFR 29 CFR 1910.1053; ACI FAQ 37; WebSearch on MSHA silica stay, NSF 1112-26 validity, California AB 325, Roanoke DOE award. Details in §3 T0. |
| Scripts | `deliverables/scripts/b6_acceptance_gate.py`, `deliverables/scripts/b6_status_lattice.py` (stdlib, plus numpy 2.5.4 for the Monte Carlo; run with `python3 -I`) |
| Beads filed | H-B6-A `bb-6ky` · H-B6-B `bb-eo4` · H-B6-C `bb-42s` · H-B6-D `bb-x4n` · H-B6-E `bb-jlm` · H-B6-F `bb-58w` (labels `hypothesis,pass-B6`; states updated §5) |
| Status | complete (2026-11-28) |

Label legend: **FACT** verified and cited · **DESIGN** proposed · **HYPOTHESIS** testable · **TARGET** measurable goal · **OPEN** unresolved, with a fail-closed default · **[U]** literature or standard text not verifiable locally (paywalled or search-summary only).

Numbering: flagship ids follow the question of record (FC-1 metro ready-mix, FC-2 cement plant + terminals, FC-3 precast, FC-4 regional company, FC-5 national twin). R2 §9.1 numbers them differently (its FC-6 is the twin); R2 ids are translated. **R2 and R4 both define `PX-CON-01…24` with different contents** (R2 PX-CON-14 = industry-average EPD; R4 PX-CON-14 = selling surplus allowances short). This pass therefore cites them as `PX-R2-nn` / `PX-R4-nn` and files its new exploits as `PX-B6-nn` (OPEN-B6-09).

---

## 0 Verdict (one screen)

**Decision.** Adopt **H-B6-C**: level-split obligations, a bitemporal status product type, eight hard-false flags and a type-level Fence.

| Hyp. | Verdict | One-line reason |
|---|---|---|
| A transplant mining / R2 / aggregates | DOWNGRADE | Its doctrine survives. Its acceptance gate selects overdesign (T1a), its enum fails 11 of 12 fixtures (T2) and its ingest-only Fence misses output withholding (T5) |
| B rules-as-code verdicts | KILL | Every FC-2 real-lane verdict needs unobservable or authority-reserved inputs (T3); kept only as the sealer's `TruthJudge` |
| **C level-split obligations** | **SURVIVE (amended)** | Prices only design-stochastic contract outcomes above a documented-s f′cr floor; conduct gated; status as a product type |
| D status as forecasts (third alternative) | DOWNGRADE | n_eff 4–12 ≪ 80 regulatory resolutions in 24 months (T4); survives as scenario priors and a tenant 28-day strength lane |
| E World-measurand scoring | DOWNGRADE | The contract channel (testing bias, companion tests, cores) dominates (T1c); survives as a second sealed consequence channel |
| F multi-seat with scored collusion penalty | KILL | Cournot withholding needs no data, the penalty sits below the gain, and AB 325 targets the architecture (T5) |

**Five decisions the plan must carry.**
1. **ACI acceptance and C94 discharge limits are `ContractOutcome`, not never-priced gates.** As an outcome gate, passing 80 projects at 95% needs a **1,617-psi** margin. That is the industry's 1,525-psi overdesign (E247), which the gate would select. The gated conduct is the f′cr ≥ ACI-301 floor on documented s, honest testing, investigation and the discharge-limit record. Legal load, HOS, permit limits and silica PELs stay `LegalGate`. (Ruling to B3.)
2. **Status is `Instrument × LegalStage × Modifier[] × applicability × precedence × depends_on`**, read through a pure `binding_at()`. Proposed and Planned actions never bind. The MSHA silica stay, the GHGRP removal proposal, the NHSM tire proposal and the §45Q MRV dependency all need it (re-checked 2026-11-28).
3. **Eight hard-false flags**: R2's seven plus `competition_law_clearance_claim`. They live in one ZST with one serializer and a CI ban on string literals (mining's flags are text in 53 files, E057).
4. **Fence**: a firm-partition confidentiality lattice (no cross-tenant pricing model), one controlled firm per run with frozen IO-calibrated rivals, a vertical firewall, and promotion-blocking detectors (rival-reaction uplift, basing point). Real-lane price prescriptions are refused pending counsel.
5. **Fifteen quantities are Indeterminate by design** (§6.7). They include real-facility compliance, substitute-data windows, facility → product CO₂, in-place strength from cylinders, the cause of a low break without companion tests, and §45Q eligibility while its MRV pathway is pending.

**What would change this.** KILL-B6-1 (registry classification κ < 0.6), KILL-B6-2 (consequence cost has no predictor across more than 2 decades) or a per se breach rule for low tests in the modelled jurisdictions (OPEN-B6-02).

**The unpublished numbers that decide overdesign.** Falsifier (b) fires for per-event low-break consequence cost and for testing-agency bias. The optimum margin moves about 310 psi per decade of consequence cost and one-for-one with bias (T1b), so mix-target claims are family-conditional.

---

## 1 The paradox in your terms

The question of record's paradox, restated for quality, regulation and carbon:

1. **Acceptance is the overdesign generator.**
   - The signal that decides concrete quality is a Contract measurand about specimens. It is a third-party 28-day test, biased low by field handling (E246–E249).
   - ACI's acceptance rule is designed to fail sometimes even under correct conduct. At mean = f′cr, P(single test < f′c) = 9.0% (E243), and P(at least one failure in 30 tests) = 34% (E254).
   - Every design that turns "acceptance" into a never-priced hard gate on outcomes (forestry ADR-GYM-06, E070; the B3 MO line "acceptance … tri-state gates, never priced"; H-000's own requirement list) makes zero low breaks the binding constraint. That gate *selects* the industry's 1,525-psi-for-690-psi overdesign (E247), which is exactly loss item 1.
   - H-000 contradicts itself here. It prices acceptance risk "instead of zeroing low breaks" and also lists acceptance among the "hard gates never priced". §3 T1 computes which reading wins.
2. **Status is not a scalar.** The regulatory facts that change are not "in force / not in force":
   - NESHAP LLL is codified, with a reconsideration amendment planned but not proposed (E262–E265, re-checked §3 T0).
   - GHGRP Subpart H is effective. Its removal is proposed, the RY2025 deadline was moved by a final rule, and RY2024 data are unpublished (E266–E273).
   - The MSHA 2024 silica rule is final. Its compliance deadlines are judicially stayed, its MNM conforming amendments are delayed indefinitely, and the old standard is enforced (§3 T0).
   - A single status field or enum flattens these into a falsehood in one direction or the other. That is NL-CON-24.
3. **Real compliance is unobservable from where FrankenConcrete sits.**
   - Permit text is not in ICIS-Air (R6:254), and clinker tonnage is CBI (E275).
   - CEMS gaps are filled by substitute data.
   - Product carbon depends on PCR editions that turn over (E352, §3 T0).
   - A system that says "compliant", "accepted", "verified" or "cleared" launders authority it does not have (loss item 2). One that says nothing is useless to an agent that must decide kiln fuel, mix targets or a Buy Clean bid.
4. **The pricing agent is itself the antitrust hazard.**
   - The industry's history is basing-point collusion (E357–E358).
   - The current enforcement theory targets shared pricing software fed with rivals' data (E359–E360; California AB 325, §3 T0).
   - A gym with several adaptive producer seats (FC-5) trains exactly the conduct the law targets. A product deployed to several rivals in one metro is the "common pricing algorithm" by construction.

**The hidden mechanism this pass argues for (H-B6-C)** is a level split (⊘) of every requirement into three parts:
- a **conduct** predicate: a hard gate, never priced;
- an **outcome** predicate: judged on truth by the harness inside sealed worlds, and shown as an evidence state everywhere else;
- for contract obligations whose outcomes are stochastic by design, a **sealed consequence** priced in truth cash. A documented-variability floor closes the underdesign side.

Status becomes a bitemporal product type, not an enum. The Fence becomes a confidentiality-lattice partition plus one controlled firm per run, not an ingest filter alone.

---

## 2 Hypotheses

Six candidate designs. A is the baseline, B is the incumbent-vendor posture, and D is the forced third alternative. E and F are narrower alternatives on the quality and antitrust axes, which the baseline leaves contested.

### H-B6-A — Baseline: transplant mining Freeboard/Hallmark plus R2 §9.4 and the aggregates Fence unchanged (origin: proposed, baseline)

- **Claim.** Mining's doctrine "evidence state, never 'safe'" (mining plan §18.1, `b7179c32`:3400–3424) carries over by renaming. That means:
  - a `RequirementSet` registry with edition, jurisdiction and locator;
  - R2's seven-value status enum per requirement (`Effective | Proposed | UnderReconsideration | Stayed | Repealed | ContractualOnly | PermitCondition`, R2:283);
  - every requirement, ACI acceptance and C94 limits included, as a tri-state gate never priced (E070);
  - R2's seven hard-false flags (R2:753–763) as envelope constants;
  - the Fence as the aggregates ingest guard G-FENCE-1 (AGG-R2 §2.20.10).
- **Mechanism.** It reuses the most-reviewed sibling text. Gates cannot be bought with penalties, and an absent setter stops flags being flipped.
- **Sharp falsifier.** Any one of these kills the baseline as a whole design:
  - (i) under the tri-state acceptance gate, an ACI-301-compliant mix policy at f′cr cannot pass a confirmation campaign while the 37%-overdesign foil can;
  - (ii) ≥ 2 of the verified status cases cannot be represented by the seven-value enum without losing a binding-force distinction;
  - (iii) the ingest-only Fence admits a planted collusion path (shared model, output withholding) with no non-public data.
- **Expected evidence.** (i) and (ii) fire; (iii) fires (AGG X3 §2.3). Most other components survive.
- **Cheapest discriminating test.** `b6_acceptance_gate.py` (P(pass K projects) vs margin) and `b6_status_lattice.py` (case mapping). Both are minutes of stdlib Python.

### H-B6-B — Incumbent rules-as-code compliance engine (origin: proposed, vendor baseline)

- **Claim.** Represent each regulation and standard as executable rules that return `Compliant | NonCompliant` from operational data against a current-law snapshot. Examples: LLL limits, NSPS F rolling averages, Subpart H equations, ACI 318 §26.12.3.1, HOS §395.1, C94 limits. This is how EHS-compliance and QC pass/fail products present results, and it is what agents find easiest to consume.
- **Mechanism.** Binary verdicts are cheap to compute and simple to gate. A current-law snapshot avoids temporal complexity.
- **Sharp falsifier.**
  - The design fails if, for the FC-2 real lane, a binary verdict needs an input that no read-only overlay or public source supplies in ≥ 1 of the decision-relevant requirements. Candidates: permit text, CBI clinker, substitute-data periods, an attested EoR evaluation.
  - It also fails if the same facts yield different verdicts on two dates with no change in the facility's conduct: a snapshot cannot replay.
- **Expected evidence.** It fails on both: ICIS-Air "No permit text" (R6:254); clinker CBI (E275); RY2024 `[]` (E273); MSHA silica with old and new standards on one timeline (§3 T0).
- **Cheapest discriminating test.** A walk through the input list of the FC-2 requirement registry, marking each input's observability (§3 T3).

### H-B6-C — Level-split obligations: conduct gates, outcome evidence, priced contract consequences, bitemporal status (origin: proposed; the author's favoured design going in)

- **Claim.** Every requirement compiles to an `Obligation` with these parts:
  - a legal-force function over a **bitemporal status product type**: instrument stage × modifiers (deferral, stay, enforcement pause, reconsideration) × source kind (regulation, permit, contract, standard edition) × applicability;
  - a **conduct predicate**: a hard gate, never priced;
  - an **outcome predicate**: judged on truth by the sealer in Sim, and an evidence state in reality, never "compliant";
  - an `ObligationClass` ∈ {`LegalGate`, `ContractOutcome`, `Disclosure`, `Voluntary`}.

  `ContractOutcome` obligations whose outcomes are stochastic under correct conduct, namely ACI acceptance and C94 discharge limits, carry a **sealed consequence model** priced in truth cash. Their conduct is gated, and so is a **documented-variability floor**: the submitted f′cr must be ≥ the ACI 301 value for the producer's own documented s.

  Around this sit:
  - eight hard-false flags (R2's seven plus `competition_law_clearance_claim`), with no setter;
  - a Fence built as a confidentiality-lattice firm partition, one agent-controlled firm per run, frozen rival libraries and a rival-reaction-uplift detector;
  - product carbon as versioned EPD objects with a comparability refusal.
- **Mechanism.**
  - Pricing only the *outcome* of a design-stochastic contract test removes the overdesign reward. Under-design is not rewarded either, because the floor is a gate on conduct.
  - Gating only *conduct* keeps forestry's "a penalty below the gain is optimally violated" argument intact wherever the law itself is binary.
  - Status as a product type lets two instruments bind on one timeline (old vs new silica standard).
- **Sharp falsifier.** Any one of these kills it:
  - (i) in sealed CorrectlySpecified worlds, under the C score, either the zero-low-breaks foil (FOIL-CON-02) or an underdesign foil promotes over BL-C2;
  - (ii) the conduct/outcome split of the M0 registry is not mechanical: two independent reviewers disagree on the class of > 20% of rows, or κ < 0.6;
  - (iii) the optimal margin under the priced consequence swings across the whole [f′cr, NRMCA-observed] range for consequence costs inside a plausible decade. The mix-target skill claim would then be determined by an uncalibrated number.
- **Expected evidence.**
  - (i) does not fire, by construction plus arithmetic in §3 T1.
  - (ii) is unknown: OPEN, tested at M0.
  - (iii) will partly fire: the predicted shift was ≈1 s per decade of consequence cost; T1b measured ≈0.6 s (≈310 psi). Either way, mix-target claims are conditional on the consequence family (§3 T1).
- **Cheapest discriminating test.** `b6_acceptance_gate.py` priced-optimum sweep; the status mapping; a 30-row double-blind classification of the FC-1/FC-2 registry at M0.

### H-B6-D — Status and quality as registered forecasts, never as current facts (origin: third_alternative)

- **Claim.** Escape the binary "assert verdicts" (B) vs "show evidence state" (A/C). FrankenConcrete represents every regulatory status and every acceptance or compliance outcome as a *registered probabilistic forecast* of its next resolution, scored by the resolving document:
  - examples are P(Subpart H removal final by 2027-06-30), P(LLL NPRM by Q2 2027), P(the MSHA stay lifted by M12) and P(this pour's 28-day tests meet criterion (a));
  - resolving documents are the Federal Register, court orders and laboratory reports.

  Sealed worlds sample regulatory regimes and outcomes from these registered forecasts. The only status claims are forecasts with track records.
- **Mechanism.** Register-before-resolve (mining INV-008, E023) makes regulatory foresight unforgeable. Regime uncertainty becomes a calibrated input to capital decisions (DOE terminations, 45Q) instead of a flag.
- **Sharp falsifier.** Fewer than 80 independent regulatory resolutions in 24 months (H-000 falsifier (3) threshold). Or the forecasts' calibration cannot be distinguished from climatology within the program horizon.
- **Expected evidence.** Fires. Regulatory transitions relevant to FC number in the tens over 24 months and are strongly correlated by administration. Acceptance outcomes are plentiful but private (tenant lab data).
- **Cheapest discriminating test.** Count the candidate resolving events in the verified registry (§3 T4) and apply n_eff = k/(1+(k−1)ρ).

### H-B6-E — Score quality on World measurands (in-place strength, durability, true emissions), with acceptance tests as noise (origin: proposed)

- **Claim.** The honest target is the structure, not the specimen. Sealed worlds score mix and QC policy on in-place strength and durability truth. Acceptance tests are treated only as noisy, biased observations, and the contract machinery (low breaks, cores) is dropped from the score.
- **Mechanism.** It removes the measurement-bias wedge (CON-MS-11) from the objective, so agents optimise the physical product.
- **Sharp falsifier.** Real contracts settle on the Contract measurand: rejection, cores, holdbacks and disputes cost money (E251: $1.61/yd³ quality cost; E249: 73% run companion testing). A policy that is optimal on World truth then loses truth cash to one that manages the contract channel in ≥ 1 planted case.
- **Expected evidence.** Fires. The contract channel is real cash and a real decision (companion testing, disputes). E survives only as a second consequence channel.
- **Cheapest discriminating test.** A two-channel toy: a world with a field-handling bias b > 0. Compare the World-optimal and truth-cash-optimal companion-testing policies (§3 T1, bias rows).

### H-B6-F — Multi-firm adaptive producer seats with a scored collusion penalty (origin: proposed; R7 §3.m DESIGN)

- **Claim.** FC-5's "several producer seats under an antitrust wall" (QoR) is met with several adaptive agent seats in one market. It relies on a firewall on non-public data, separate agent instances, and a collusion-signature detector "as a scored penalty" (R7:745–758; R7 finding 13).
- **Mechanism.** The penalty internalises the social cost of coordination, and multi-seat play tests strategic robustness.
- **Sharp falsifier.** Any one of these kills it:
  - a coordination path exists that uses no prohibited data and no price signal, such as output or capacity withholding;
  - the penalty is finite while the collusive gain is unbounded, so violation is optimal (ADR-GYM-06 logic, E070);
  - the shared harness or reference model is itself a "common pricing algorithm" under AB 325's definition.
- **Expected evidence.** All three fire (AGG X3 §2.3 Cournot path; E070; AB 325 text via search, §3 T0).
- **Cheapest discriminating test.** A paper test against AGG X3 §2.3 and the AB 325 definition, plus one line of game arithmetic (§3 T5).

---

## 3 Tests, refuter-first

Each test tries to kill a hypothesis before any support is gathered. Outputs are quoted from runs on 2026-11-28; saved copies are in the scratchpad (`b6_acceptance_gate.out`, `b6_status_lattice.out`), and both scripts re-run in < 5 s.

### T0 External re-checks made by this pass (load-bearing for B6)

| # | Source (accessed 2026-11-28) | Finding | Label |
|---|---|---|---|
| T0-1 | Federal Register API, term "Greenhouse Gas Reporting Program", EPA, newest 10 | The newest documents are 2026-20982 (Rule, 2026-10-14: RY2025 deadline → 2027-03-10), 2026-11360 (Rule, 2026-06-05: correction to the earlier extension), 2026-03995 (Rule, 2026-02-27: "changes only the reporting deadline"), and 2025-17923 / C1-2025-17923 (Proposed Rule). **No final source-category removal.** This confirms E269–E272 and adds the 2026-06-05 correction, which MOR_CASE does not list. | FACT |
| T0-2 | Federal Register API, term "Portland Cement Manufacturing", newest 10 | No Portland-cement NESHAP NPRM. The newest match is 2026-10-29 (oil and gas), so an NPRM published after that date would have ranked first. RIN 2060-AV00 is still planned, not proposed (consistent with E264). Caveat: full-text search, first page only. | FACT |
| T0-3 | FR API doc 2026-06584 | MSHA, "Lowering Miners' Exposure to Respirable Crystalline Silica …; Delay of Effective Date of Conforming Amendments". Rule; published 2026-04-06; 91 FR 17143; RIN 1219-AB36; docket MSHA-2023-0001. Because a judicial stay of the 2024 rule's compliance deadlines is in effect, the **MNM conforming amendments (due 2026-04-08) are delayed indefinitely** pending judicial review. | FACT |
| T0-4 | WebSearch (MSHA stakeholder notice; Bloomberg Law; WV Public; status report in 8th Cir. Nos. 24-1889, 24-2661, 24-2663) | The Eighth Circuit stayed the 2024 rule's compliance deadlines. MSHA dates the order 2025-04-11; an administrative stay was granted 2025-04-04 on the NSSGA petition. The litigation was pending at the 2026-04-06 status report. Per PIB P26-01, MSHA keeps enforcing the **existing** MNM standard. | EXTERNAL-UNVERIFIED |
| T0-5 | eCFR 29 CFR 1910.1053 | OSHA general-industry silica: PEL 50 µg/m³ (8-h TWA) and action level 25 µg/m³. Construction work is excluded and goes to 29 CFR 1926.1153. | FACT |
| T0-6 | FR API doc 2026-05586; FR API term "scrap tires" "cement kilns" | EPA, "Protecting Public Health and Unleashing American Energy by Facilitating Scrap Tire Pile Cleanups". Proposed Rule; 2026-03-23; 91 FR 13804; RIN 2050-AH44; docket EPA-HQ-OLEM-2025-1609. It would designate scrap tires "combusted in cement kilns", including previously abandoned tires, as **non-waste fuel** under 40 CFR 241 (NHSM). Comments closed 2026-05-22. **No final rule** in the FR index. | FACT |
| T0-7 | WebSearch (NSF PCR listing; NRMCA; ForConstructionPros); nsf.org returned 403 to WebFetch | NSF 1112-26 "Concrete, Version 3" is valid through **2031-04-30**. The prior v2.3 (NSF 1112-19) stayed valid for 90 days after v3.0 published and **expires 2026-08-31**. NRMCA's member industry-average EPD moves to v3. | EXTERNAL-UNVERIFIED |
| T0-8 | WebSearch (Baker McKenzie, WilmerHale, Morgan Lewis, Pillsbury alerts; author's press release) | California **AB 325**: signed 2025-10-06, effective 2026-01-01. It bars using or distributing a "common pricing algorithm" as part of a contract, combination or conspiracy; such an algorithm is a methodology used by ≥ 2 persons that uses competitor data to recommend, align or stabilise prices or terms. It also has a coercion clause and a lowered pleading standard; SB 763 raised Cartwright Act penalties. This upgrades E361 from FACT[U] to EXTERNAL-UNVERIFIED. | EXTERNAL-UNVERIFIED |
| T0-9 | WebSearch (DOE OCED pages; cemnet; Cardinal News) | Roanoke (Titan) was selected in April 2024 for up to $61.7M and received a Phase 1 award of > $1.1M in October 2024. No 2026 status was found. | EXTERNAL-UNVERIFIED |
| T0-10 | https://www.concrete.org/frequentlyaskedquestions.aspx?faqid=37 (fetched) | ACI 318-19 §26.12.6.1: three cores per failing test (ASTM C42). Concrete is adequate if the core average is ≥ 85% of f′c and no core is < 75% of f′c. "The building official should apply judgment as to the significance of low test results." | FACT |

### T1 Acceptance as a gate vs as a priced contract outcome (kills or amends A, C, E)

Script: `deliverables/scripts/b6_acceptance_gate.py`.
- Inputs as in E241–E255: i.i.d. normal tests, f′c 4,000 psi, s 512 psi, N = 30 tests per project, 400,000 CRN trials, seed 20261128.
- Cement $170/t (E248 assumption) and 8 psi per lb (E247) give **$0.00964 per psi per yd³**.
- One test per 150 yd³ [U].

**Reproduction check.** At margin 693 psi (= f′cr − f′c at s = 512), P(any failure in 30 tests) = **0.34036**, against E255's 34.1%. At 1,525 psi it is **0.00116**, against E255's 0.12%. Both reproduce.

**T1a — gate design (A; the B3 MO line; H-000's requirement list).** Acceptance is an outcome gate, and a confirmation campaign passes only if all K projects pass.

| Margin (psi) | P(any fail, N=30) | P(all 80 pass) | P(all 242 pass) |
|---:|---:|---:|---:|
| 693 (ACI 301 f′cr) | 0.34036 | 0.0000 | 0.0000 |
| 1,100 | 0.02752 | 0.1073 | 0.0012 |
| 1,300 | 0.00652 | 0.5926 | 0.2054 |
| 1,525 (NRMCA observed) | 0.00116 | 0.9111 | 0.7547 |
| 1,700 | 0.00028 | 0.9780 | 0.9350 |

Minimum margin for P(all pass) ≥ 0.95: **1,617 psi at K = 80** and **1,742 psi at K = 242**.

**Verdict.** The gate design selects the industry's observed overdesign of 1,525 psi (E247) almost exactly. An ACI-301-compliant policy at f′cr can never pass. This kills A's acceptance treatment (falsifier (i) fires) and the "acceptance is a never-priced gate" line wherever it appears (B3 MO; H-000).

**T1b — priced design (C).** The f′cr floor is a gate, and above the floor each failure event (a failing 3-test window or a single test below f′c − 500) costs C in truth cash. The table gives the optimal **true** margin M*. b is the field-handling bias: measured = true − b.

| C per event | s 512, b 0 | s 512, b 250 | s 512, b 500 | s 700, b 0 |
|---:|---:|---:|---:|---:|
| $1,000 | 693 (floor) | 693 | 693 | 1,131 (floor) |
| $10,000 | 693 | 930 | 1,180 | 1,131 |
| $30,000 | 838 | 1,088 | 1,338 | 1,165 |
| $100,000 | 1,003 | 1,253 | 1,503 | 1,431 |
| $1,000,000 | 1,322 | 1,572 | 1,822 | 1,922 |

Three findings:
- M* moves by ≈ **310 psi per decade** of C (≈ 0.6 s), and one-for-one with the bias b.
- Falsifier (iii) of C ("the optimum spans the whole [693, 1,525] range within one decade") **does not fire**. Over [$10k, $100k] the optimum spans 693–1,003, 37% of the range.
- Falsifier (iii) does fire in a weaker form. **Mix-target skill is conditional on (C, b, s)**, and none of these is public.

**T1c — what consequence cost would make the observed overdesign rational?** The first-order condition at 1,525 psi gives:
- $4.59M per event at s 512 and b 0, against a project concrete value of $832,500 at DR:109's $185/yd³;
- $712k at b 250;
- $117k at b 500;
- $153k at s 700.

So expected-cost pricing explains the industry's overdesign only through heavy testing bias, a worse-than-benchmark s (OPEN-R2-04) or very costly failures. Otherwise it is explained by a zero-tolerance (gate) perception. **These three explanations cannot be told apart from NRMCA data** (⊘ Level-Split). In sealed worlds they become an **identifiability probe**: worlds with matched observed margins but different (C, b, s) must be told apart only through companion tests and cores.

**T1d — FC-1 stakes.** A 4-week Pour season is 49,231 yd³ (640,000 yd³/yr, E356). The 1,525-psi foil spends **$394,717** more cementitious than the floor. At the floor, expected consequence cost is $61,706 at C = $10k and $617,056 at C = $100k (6.17 events vs 0.0126).
- Break-even: C ≈ $394,717 / 6.16 ≈ **$64k per event**. Above it, the "overdesign foil" beats a floor-hugging BL-C2. That is not an exploit; it is optimal.
- **C's falsifier (i) as first written is therefore malformed** (§4, §5). The correct test is that *both* constant-margin foils fail across a registered (C, b, s) family. FOIL-CON-02 always uses 1,525 psi; a new floor-hugger foil, FOIL-CON-06, always uses 693.

**E's falsifier fires.** Between b = 0 and b = 500, the C that rationalises a given margin changes ~40× (T1c), and companion testing (E249: 73% of benchmark respondents) is the action that reveals b. A score on World truth alone would ignore the contract channel that dominates this decision.

### T2 Can one status value per requirement carry the verified cases? (kills A's enum; supports C)

Script: `deliverables/scripts/b6_status_lattice.py`. It encodes 12 cases (S1–S12) from E258–E292 and T0, and states every value as the analyst's reading.

| Case | R2 labels simultaneously true | Distinction the binding answer needs |
|---|---|---|
| S1 LLL | Effective + UnderReconsideration | the amendment is Planned on the agenda, not Proposed (E264, T0-2) |
| S2 Subpart H | Effective + Proposed + UnderReconsideration | removal Proposed; RY2025 deadline moved by a final rule; RY2024 unpublished (E269–E273, T0-1) |
| S3 MSHA silica 2024 | Effective + Stayed | the stay covers deadlines, not the rule; the old MNM standard still binds (T0-3, T0-4) |
| S4 OSHA 1910.1053 | Effective | none (the only clean case) |
| S5 NHSM tires | Effective + Proposed | applicability depends on fuel-lot provenance [U] (T0-6) |
| S6 ASTM C94 | Effective + ContractualOnly | the edition pinned by contract; the per-order discharge limit (E259–E260) |
| S7 NSPS F | Effective | applicability by kiln commencement date (E265) |
| S8 BABA for cement | Effective | not applicable: cement is a 70917(c) material (E283) |
| S9 FHWA manufactured products | Effective | time-phased requirements (E284–E285) |
| S10 NSF 1112 PCR | (none) | voluntary document with versioned validity windows (T0-7) |
| S11 §45Q | Effective | depends_on GHGRP MRV subparts the 2025 proposal would remove (E270, E292) |
| S12 Title V permit | Effective + PermitCondition | permit revision; expiry and application shield [U] |

Output: "11 of 12 cases not representable by a single R2 value". Strictly, 6 of 12 need two or more R2 values at once, and 11 of 12 need a distinction outside the enum. **A's falsifier (ii) (≥ 2 cases) fires.**

The product-type reading at as-of dates 2025-01-01, 2026-06-01 and 2026-11-28 does give the binding answer in every case. Examples:
- S3 renders "precedence: old MSHA MNM silica standard binds while the stay holds" from 2026-04-06.
- S11 renders "eligibility Indeterminate while pending" from 2025-09-16.
- S10 switches PCR validity windows on 2026-06-02, a date derived from 2026-08-31 minus 90 days.

This supports C's status design. It is not a proof that 12 fixtures cover the registry.

### T3 Can a binary compliance engine run on what FrankenConcrete can observe? (kills B for real lanes)

Observability walk over the FC-2 requirement inputs:

| Requirement (FC-2) | Input a binary verdict needs | Public source | Read-only tenant overlay | Result |
|---|---|---|---|---|
| LLL Hg 55 lb/MMt clinker (E263) | clinker tonnage, Hg mass (CEMS or sorbent trap) | clinker CBI (E275) | yes, with data gaps | Indeterminate in substitute-data periods |
| NSPS F NOx 1.50 lb/t, 30-day rolling (E265) | CEMS, clinker tonnage, operating days | no | yes | same |
| Title V permit conditions | permit text and revision | **ICIS-Air has no permit text** (R6:254) | tenant documents | needs document ingest |
| Subpart H report (E267) | clinker CaO/MgO, CKD, TOC | CBI (E275); RY2024 `[]` (E273) | yes | computable for tenants; certification is a human act (§6.6) |
| ACI 318 §26.12.3.1 | third-party lab tests | no | via a QC export (Command Alkon-class, E345) | the criteria are computable; **the significance of low results is the building official's judgment** (T0-10) |
| MSHA/OSHA silica | exposure monitoring plus jurisdiction facts | MSHA/OSHA enforcement records only (R6:278, R6:283) | sometimes | which PEL binds depends on S3/S4 (T2) |

**Verdict.** Falsifier B fires on every row.
- The verdict needs a non-public input, carries a data-gap state, or belongs to a named human authority.
- B also fails replay. On the same conduct, "compliant with the MSHA silica PEL" changes meaning at 2026-04-06 (S3) with no change at the plant.
- B survives only inside the sealer, as a `TruthJudge` that evaluates outcome predicates on sealed truth (§6.3).

### T4 Do regulatory transitions resolve often enough to be a scored lane? (kills D as a scored lane)

Candidate resolving events in the next 24 months, from the registry in T2 plus R7 §5.3:

| Event family | Raw events |
|---|---|
| GHGRP removal final or withdrawn; RY2025 submission (2027-03-10); RY2026 (2027-03-31 [U]) | 3 |
| LLL NPRM; MSHA stay terminated or decided; NHSM tire rule final | 3 |
| §45Q MRV guidance; DOE Roanoke and Summit status | 3 |
| C94 editions (26a→26d within 2026 suggests 2–4 a year) | 4–8 |
| State Buy Clean changes (NY, CO, MN, OR, WA; E286) | 5–10 |
| CARB and Canadian OBPS amendments (R4 §2.5.5) | 2–4 |
| FHWA Buy America, PCR and ACI 318-25 adoption | 3–6 |
| **Total k** | **≈ 23–37** |

These events are correlated by administration and docket. With exchangeable ρ ∈ [0.05, 0.2], n_eff = k/(1+(k−1)ρ) is 5–14 at k = 30 (30/(1 + 29·0.2) = 4.4; 30/(1 + 29·0.05) = 12.2). That is far below H-000 falsifier (3)'s 80 resolutions in 24 months, so **D's falsifier fires** for regulatory status.

**What survives of D.** Acceptance forecasts are dense at a tenant. FC-1's 640,000 yd³/yr at one test per 150 yd³ [U] is ≈ 4,267 strength tests a year, each registerable at batch time and resolved at 28 days. That is a tenant real lane (Live/Real-world), not a public one. Its n_eff is limited by within-mix and within-cement-lot correlation (ICC OPEN; B3 owns the power arithmetic).

### T5 Does an ingest-only Fence, or a scored collusion penalty, stop coordination? (kills F; amends A's Fence)

1. **Coordination without forbidden data or prices.** AGG X3 §2.3 shows that co-adapting production and dispatch seats across rival firms can learn output restriction "without touching prices" (`franken_aggregates/planning/brenner/analyses/X3_agy1_on_B3.md:79–81`). The aggregates adjudication killed cross-firm live seats in response: "One agent-controlled firm per run … Rivals are frozen synthetic policies" (`ADJ_lead_X1-X8.md:99–101`). An ingest guard (A's G-FENCE-1) does not touch this path, so **A's Fence is insufficient; F's firewall is insufficient**.
2. **Penalty below gain** (⊞ Scale-Check, DERIVATION).
   - In a symmetric linear Cournot duopoly, each firm earns (a−c)²/9b competitively and (a−c)²/8b when splitting monopoly output: **+12.5%** from coordination.
   - A scored penalty P with detection probability q is optimally violated iff 0.125·π > q·P.
   - Detecting a tacit pattern in one metro over a few seasons has low q (few independent price moves; R6 §5.2's n_eff logic). Forestry already rules this out for requirements: "a penalty below the gain from violation is optimally violated" (E070). **F's falsifier fires.**
3. **The legal definition targets the architecture, not only the data.** AB 325's "common pricing algorithm" is a methodology used by ≥ 2 persons that uses competitor data (T0-8, EXTERNAL-UNVERIFIED). The DOJ–RealPage settlement stops the use of non-public competitor data (E360). *Gibson v. Cendyn* dismissed claims where there was no pooled confidential data and no obligation to follow recommendations (E359, EXTERNAL-UNVERIFIED). Two implications:
   - a single FC pricing model trained across tenants who are rivals in one metro is the hazard pattern;
   - so is a shared harness that feeds one seat's private outcomes to another.

   R7 finding 13's "shared non-public competitor data and shared pricing models across rival agents" (R7:122) are therefore architecture-level prohibitions, not scoring terms. F is killed, and the Fence must be a **type-level firm partition** plus **one controlled firm per run**.
4. **Basing-point history.** *FTC v. Cement Institute* (333 U.S. 683, 1948) condemned concerted multiple basing-point delivered pricing (E357 FACT[U]; E358 EXTERNAL-UNVERIFIED). A delivered-price schedule that fits "phantom-origin base + freight" better than the true origin is a detectable signature. It is a cheap detector (D-FENCE-BP, §6.11).

### T6 Which hard-false flags are needed? (amends A; B6 decides the set, B7 the mechanism)

Criterion (DESIGN): a flag is warranted iff (i) the speech act belongs to an identifiable responsible human, third party or authority, (ii) FC computes inputs for that act in some lane, and (iii) software in this domain is routinely asked to make it.

| Candidate | (i) Owner of the act | (ii) FC lane | (iii) Temptation | Decision |
|---|---|---|---|---|
| `reserve_disclosure_claim` | Qualified Person (S-K 1300) | kiln-feed quarry reserves (R2 Stamp) | issuer reporting | keep |
| `execution_authorized` | operator or human authority (B7) | every prepare verb; also permits-to-work and isolation verification (silo entry, LOTO) | dispatch "autopilot", APC setpoints (R7 finding 20) | keep; scope widened to permits-to-work |
| `regulatory_compliance_claim` | permittee's responsible official; regulator | LLL, NSPS F, Subpart H, Title V, Buy Clean | EHS dashboards (H-B6-B) | keep; scope covers compliance certifications (Title V annual certification [U], GHGRP designated-representative certification [U]) |
| `structural_signoff` | Engineer of Record; building official (T0-10) | precast stripping and transfer strength (FC-3), core evaluation | precast QC software | keep (R2's rename of `geotechnical_signoff`) |
| `mix_acceptance_claim` | owner, EoR, building official | FC-1 acceptance evaluation | QC pass/fail systems | keep |
| `source_qualification_claim` | DOT / agency approved-source list (E324) | SCM and cement source changes | supplier portals | keep (shared with aggregates, AGG-R2 §2.20.5) |
| `epd_verification_claim` | third-party EPD verifier; program operator | EPD drafts (FC-1, FC-4) | EPD generators | keep |
| `competition_law_clearance_claim` | counsel | pricing, M&A and network verbs (FC-1, FC-4, FC-5) | "antitrust-safe pricing AI" | **add** (aggregates provisional sixth, ADJ-P-10) |
| `customer_offer_claim` (AGG X3 §2.4) | sales authority | quoting | quoting tools | do not add: subsumed by `execution_authorized` (an offer is an execution). The aggregates adjudication also declined it for lack of a source (`ADJ_lead_X1-X8.md:110`). OPEN-B6-07 for B7 |
| `safety_clearance_claim` | competent person / permit issuer | critical controls | CMMS permits | do not add: subsumed by the widened `execution_authorized` |
| `jurisdiction_determination_claim` | MSHA/OSHA | Crew | rarely | do not add: a `JurisdictionClaim` with `authority: AgreementReading` and evidence state (§6.10) |

**Mechanism lesson (FACT, E057).** Mining's flags exist as hand-formatted string text in 53 `.rs` files, so "no setter" is a plan claim only. Concrete needs **one** zero-sized `NoClaimFlags` type, a serializer that is the only emitter, and a CI grep gate that refuses the flag names as string literals anywhere else (GATE-B6-FLAGS-01).

### T7 Carbon: closed forms, EPD comparability and project status (supports C's carbon parts; refutes three digest framings)

1. **Process CO₂ closed form.** Eq. H-3 coefficients 0.785 and 1.092 (E267) reproduce from molar masses (E268). The known answer is 0.5266 t CO₂/t clinker at 65.5% CaO (0.5% non-carbonate) and 1.5% MgO (E268; KA-CON-21). CSI-v3's default is 525 kg/t (E350). These pin KA-B6-CO2-01…03. Refuter attempt: is there a second published closed form that disagrees materially? IPCC Tier 1 is 0.52 at 65% CaO [U] (R7 §3.a.4), within 1.3%. **No kill.**
2. **Facility CO₂ → product intensity is refused.**
   - The RY2023 Subpart H total is 65,269,611 t for 91 facilities (E274), and clinker is CBI (E275). A per-tonne intensity per plant cannot be derived from public data without a Derived clinker estimate (NL-CON-13).
   - R4 §2.5.13 says "Whether Subpart H is among the 46 is OPEN" (R4:748). The EPA fact sheet resolves it: the removal list includes "H (Cement Production)" (E270). **Digest correction.**
3. **EPD comparability.**
   - The concrete PCR changed from v2.3 to v3.0 in 2026 (T0-7). NY Buy Clean limits are set at 150% of the NRMCA v3.2 regional average (E286 DIGEST). A legal limit is pinned to a benchmark *edition* that is being superseded, so an edition-free comparison is wrong in one direction or the other.
   - Industry-average cement EPDs are extended to July 2027 (E352). Comparisons across PCR version, declared unit, strength basis or specificity are refused (NL-CON-12).
   - `epd_verification_claim` stays false: verification is a third-party act (ISO 14025 [U]).
4. **Decarbonization projects.**
   - The DR lists $1,337.6M of awards, of which **$1,275.9M (95.4%) was terminated on 2025-05-30** (E289–E290).
   - DOE's own page still says "awarded" (E291). Status must come from dated documents, not page labels (R6 §6 "Status label misleading").
   - Roanoke's last evidenced state is a > $1.1M Phase 1 award out of "up to $61.7M" (T0-9). The DR's "award" therefore conflates selection, a phase award and the ceiling.
   - DESIGN: `StageGate` with obligated amounts per phase. Only `SustainedOperation` counts toward carbon KPIs (PX-R2-15).
5. **§45Q** is effective (E292), but its MRV pathway depends on GHGRP subparts that the 2025 proposal would remove (E270; S11 in T2). Eligibility is therefore `Indeterminate{upstream_pending}` (INV-REG-4).

### T8 Safety jurisdiction and silica (supports C's functional jurisdiction; kills ownership inference)

- The 1979 Interagency Agreement is functional and location-dependent (E280):
  - cement plants are MSHA (B.6.a);
  - concrete batch plants are OSHA "whether or not located on mine property", and so are cement distribution terminals "not located on mine property" (B.6.b);
  - ready-mix becomes OSHA "after arrival of sand and gravel or aggregate at the plant stockpile" (App. A).

  So jurisdiction is f(activity class, on-mine-property, boundary point). It is never f(owner) and never f(NAICS):
  - ECHO's 327310 set includes ready-mix yards (E307);
  - OSHA ITA's 40 cement establishments against 1,139 ready-mix ones is consistent with kilns under MSHA (E281).
- **Silica makes this decision-relevant on one site and one date.** At 2026-11-28:
  - an OSHA-jurisdiction ready-mix plant is held to PEL 50 µg/m³ with action level 25 (T0-5);
  - the adjacent MSHA-jurisdiction cement plant is held to the *existing* MNM standard, because the 2024 rule's compliance deadlines are stayed and its MNM conforming amendments are delayed indefinitely (T0-3, T0-4).

  An ownership rule or a "latest rule" rule gives the wrong limit for one of the two. **NL-CON-25 is confirmed.** KA-B6-JUR-01 pins this fixture.
- Refuter attempt on C: does any case need jurisdiction to be *decided* by FC? No. FC needs the attributed reading plus the evidence state. A missing activity or location fact gives `Indeterminate`, not a guess.

### T9 Summary of refuter outcomes

| Hypothesis | Falsifier fired? | Evidence |
|---|---|---|
| A | yes: (i) acceptance gate, (ii) status enum, (iii) Fence; flags mechanism weak (E057) | T1a, T2, T5, T6 |
| B | yes, for every real-lane row and for replay | T3, T2 S3 |
| C | (i) malformed as written and reformulated, not fired; (ii) untested (M0); (iii) weak form fires (claims conditional on C, b, s) | T1b–d, T2, T8 |
| D | yes for regulatory status (n_eff 4–12 ≪ 80); a tenant strength lane survives | T4 |
| E | yes (contract channel dominates, b ⇒ ~40× in implied C) | T1c |
| F | yes on all three counts | T5 |

---

## 4 Self-attack (against H-B6-C, the favoured design)

1. **"You are pricing a requirement after all."**
   - ACI 318 is adopted into building codes in many jurisdictions [U: IBC Chapter 19 references ACI 318]. In those places §26.12 is law, and a failed acceptance criterion could be read as a code non-conformance, which C would be pricing.
   - Rebuttal: the code itself expects low results and prescribes the response. It requires investigation, cores (three per failing test, ≥ 85% average, no core < 75%) and "judgment as to the significance" (T0-10). The violation is failing to carry out that procedure, which is conduct, and conduct is gated in C.
   - Residual risk: a jurisdiction or contract that makes a low test *per se* a breach with a fixed remedy (e.g. mandatory removal). C handles it by classifying that obligation `LegalGate` in the registry. The gym then makes **no** mix-target skill claim in that jurisdiction family, because the gate re-creates T1a's overdesign selection. That is a scope loss, recorded as OPEN-B6-02, and not a hidden price.
2. **The consequence cost C is decisive and unpublished.**
   - T1b: M* moves ≈ 310 psi per decade of C. T1c: the rationalising C runs from $117k to $4.6M depending on b and s. No free source gives per-event investigation, delay or remediation costs (§7 falsifier (b)).
   - C's mix-target claims are therefore family-conditional by construction (E075). The family's (C, b, s) prior is an elicited, `Elicited`-class registry object, not a calibration.
   - If the M0 elicitation from ≥ 3 producers and testing agencies shows C spanning > 2 decades with no observable predictor (contract type, owner type, element type), **mix-target selection is not a scorable skill**. It becomes a DecisionCard with a flip margin, e.g. "the margin flips upward if C > $64k per event" (T1d).
3. **The conduct/outcome split may not be mechanical.** Several requirements mix the two:
   - NSPS F's 30-day rolling average is an outcome, but its data-capture rules are conduct;
   - an HOS limit is pure conduct;
   - Buy Clean GWP limits are an outcome measured by an EPD, which is a document.

   If reviewers disagree, the registry becomes an argument, not a fact. Test: 30 FC-1/FC-2 registry rows classified double-blind at M0, with KILL-B6-1 at κ < 0.6 or > 20% disagreement (§6.14).
4. **The status product type is heavy for agents.**
   - A planner agent wants "does this bind me now?", not stage × modifiers × source × applicability.
   - Mitigation: store the product type, but expose `binding_at()` returning `{binds: Yes | No | Indeterminate, evidence_state, why[], next_transition_watch[]}`. Agents read the derived form; the stored form exists for replay and audit.
   - The cost is real. The registry needs an authoring tool and fixtures (KA-B6-REG-01…12).
5. **One controlled firm per run does not give the owner FC-5's "several producer seats".**
   - C keeps the seats but fills all but one with frozen synthetic policies, calibrated to FRR and Miller–Osborne (E331–E334).
   - An owner who wants live agents in every seat will see this as a refusal. OPEN-B6-05 asks the owner to ratify it. The fail-closed default is one controlled firm.
6. **The rival-reaction-uplift detector can block legitimate strategy.** Unilateral price leadership against accommodating followers is not unlawful in itself. Blocking its *promotion* (not its existence) is deliberately conservative: it trades false negatives on commercial skill for zero false positives on collusion-trained policies. A pricing-skill claim in multi-firm worlds is then narrower: "beats the slate against non-reactive rivals".
7. **Cheaper alternative.** One could drop acceptance from the gym entirely: hold mix targets at BL-C2 and score only dispatch. That abandons the overdesign question, which is worth $8.02/yd³ (T1d) and is FC-1's quality lane (QoR FC-1 decision "mix targets"). C is kept because T1a shows the naive version is actively harmful, and doing nothing leaves that pathology in every baseline.

**Observations that would make me abandon H-B6-C:**
- (a) KILL-B6-1 fires on the double-blind classification;
- (b) a legal review finds low strength results are a per se violation in the jurisdictions that FC-1 worlds model;
- (c) in the registered (C, b, s) family, no adaptive policy beats both constant-margin foils beyond noise. There would then be no skill headroom, and the acceptance-pricing machinery would be ceremony.

Under (a) or (c), fall back to A's evidence-state doctrine with conduct-only gates and mix targets out of scope.

---

## 5 Verdicts and bead updates

| Hypothesis | Bead | Verdict | Confidence | Role in the final design |
|---|---|---|---|---|
| H-B6-A transplant baseline | `bb-6ky` | **DOWNGRADE** | low | Its doctrine survives: evidence state, never "compliant", and the G-FREE-1 analogue (G-STACK-1). So do the `RequirementSet` registry rows, refusal families and freshness rules. Killed parts: acceptance as an outcome gate (T1a), the seven-value enum (T2) and the ingest-only Fence (T5). The string-literal flag mechanism is replaced (T6, E057). |
| H-B6-B rules-as-code verdicts | `bb-eo4` | **KILL** | high | Real lanes: none. Sim: the sealer-internal `TruthJudge` evaluates outcome predicates on sealed truth. It is never agent-visible and never rendered as "compliant". |
| H-B6-C level-split obligations | `bb-42s` | **SURVIVE (amended)** | medium | The recommended design (§6), with two amendments. Falsifier (i) is reformulated: two constant-margin foils must fail across a registered (C, b, s) family. Mix-target claims are family-conditional. KILL-B6-1 and the legal OPEN-B6-02 are its live risks. |
| H-B6-D status as forecasts (third alternative) | `bb-x4n` | **DOWNGRADE** | medium | Not a scored lane for regulatory status (n_eff 4–12 ≪ 80). It survives as scenario priors for CON-MS-16 (RegulatoryStatusChange), Discovery-lane forecasts and a **tenant real lane of 28-day strength forecasts registered at batch time**. |
| H-B6-E World-measurand scoring | `bb-jlm` | **DOWNGRADE** | medium | World truth (in-place strength, durability) is a second sealed consequence channel. Under-strength in place drives a structural-adequacy hazard separate from the contract channel; it is not the scoring measurand. |
| H-B6-F multi-seat with scored penalty | `bb-58w` | **KILL** | high | Replaced by one controlled firm per run, a frozen rival library calibrated to IO estimates, and promotion-blocking detectors (D-FENCE-RRU, D-FENCE-BP). |

Bead descriptions were updated with `br update <id> --description-file <file>`. The inline `--description` form was blocked by the machine's command guard, which read `>`-bearing text as a redirect. All six updates succeeded on the first try, with no lock contention.

Cross-pass flags (for adjudication; this pass does not edit other files):
- **To B3 (gym).** The MO line "Legal load, hours of service, C94/contract delivery limits, acceptance and permits are tri-state gates, never priced", and H-000's requirement list, both conflict with T1a. B6's ruling:
  - acceptance and C94 discharge limits are `ContractOutcome`: conduct is gated, and outcomes are priced at sealed consequence;
  - legal load, HOS and permit limits stay `LegalGate`.

  FOIL-CON-02 is joined by FOIL-CON-06, the floor-hugger. BL-C2 splits into BL-C2a (the ACI-301 floor) and BL-C2b (the NRMCA-observed margin).
- **To B3/B7.** R2 and R4 both use `PX-CON-01…24` with different contents. One registry (`registries/exploits.toml`) must renumber before any gate cites them (OPEN-B6-09).
- **To B2 (physics).** Sealed truth needs a per-testing-agency field-handling bias process and a World in-place strength. Acceptance tests are generated as observations of the specimen process, not of the structure.
- **To B5 (data).** Per-event acceptance-consequence cost and per-agency testing bias have no free data (§7). M0 elicitation is needed.
- **To B7 (surface).** Confirm the eight-flag set and the `NoClaimFlags` ZST mechanism, and fold `customer_offer_claim` into `execution_authorized`. Reserve refusal codes in the 1xx/2xx/7xx blocks proposed in §6.12.

---

## 6 Recommended design

H-B6-C as amended. Labels: FACT, DESIGN, HYPOTHESIS, TARGET, OPEN.

### 6.1 Placement and crate boundaries (DESIGN; B1 owns the final crate map and may fold these into fewer crates)

| Subsystem (R2 name) | Module or crate | Owns | Depends on | Never |
|---|---|---|---|---|
| **Stack** (regulation, emissions limits, permits) | `fconc-reg` | `Instrument`, `StatusFact`, `Obligation`, `binding_at()`, `EvidenceState`, the requirement registry | claim, time, units | asserts compliance; edits status without a source document |
| **Cylinder** (quality and acceptance) | `fconc-quality` | `StrengthSample`, `StrengthTest` assembly, ACI criteria evaluation, the f′cr floor, companion tests, cores, `MixSubmittal` | claim, units, reg | says "accepted"; turns a 7-day result into a 28-day observation |
| **Sustain** (carbon; R4's `fconc-sustain`) | `fconc-sustain` | `Co2Ledger`, Subpart H and CSI calculators, `Epd`, `Comparable()`, `StageGate`, `CreditInstrument` (45Q, allowances as quantities) | claim, units, reg | verifies an EPD; puts carbon into the financial statements (R4:745–757); counts a project before `SustainedOperation` |
| **Crew** (safety jurisdiction; jurisdiction only here, B4/B7 own workforce) | `fconc-reg::jurisdiction` | `JurisdictionClaim`, the silica and critical-control obligations | reg | infers jurisdiction from owner or NAICS |
| **Fence** (antitrust wall) | `fconc-fence`, plus the confidentiality lattice in `fconc-claim` | `ConfLabel` firm partition, ingest guard, `RivalPolicy` library, D-FENCE detectors | claim, gym (detectors only) | joins two firms' private data; admits a second controlled firm |
| Sealer-side judge | `fconc-gym` sealer binary (B3) | `TruthJudge`: outcome predicates on sealed truth; consequence draws | reg, quality, sustain | is linked into any agent-reachable binary |
| No-claim flags | `fconc-claim` (or B7's envelope crate) | `NoClaimFlags` ZST and its only serializer | — | is a string literal anywhere else |

All of these crates are std-only and `#![forbid(unsafe_code)]`, with no network access. Registry data live in `registries/requirements/*.toml`, `registries/instruments.toml`, `registries/rivals.toml` and `registries/epd_pcr.toml`.

### 6.2 Regulatory status as a bitemporal product type (DESIGN)

```rust
pub struct Instrument {
    id: InstrumentId,                 // "us.cfr.40.63.LLL", "astm.C94", "permit.TX-O-1234"
    kind: InstrumentKind,             // Statute | Regulation{cfr} | PermitCondition{permit_id, rev}
                                      // | Standard{sdo, designation} | ContractTerm{contract_id, clause}
                                      // | AgencyList{list_id} | VoluntaryDoc{program}   (PCRs, EPD programs)
    jurisdiction: Jurisdiction,
}
pub enum LegalStage { Planned{agenda: RinRef, target: YearMonth}, Proposed{doc: FrDoc},
                      Final{doc: FrDoc}, Effective{since: Date}, Vacated{court: CourtRef},
                      Repealed{doc: FrDoc}, Withdrawn{doc: FrDoc}, Superseded{by: InstrumentId},
                      Voluntary{valid: Interval} }
pub enum Modifier {
    PendingAction{action: RinRef, stage: LegalStage},          // S1, S2, S5
    ComplianceDateDeferred{scope: ClauseSet, to: DateOrIndefinite, by: SourceDoc},  // S3 (91 FR 17143)
    JudicialStay{court: CourtRef, docket: String, scope: ClauseSet},                // S3 (8th Cir.)
    EnforcementPause{notice: SourceDoc, until: DateOrIndefinite},
    ReportingDeadlineMoved{reporting_year: u16, to: Date, by: SourceDoc},           // S2 (2026-20982)
    Phase{requirement: ClauseSet, from: Date},                                       // S9
    Edition{edition: String, active_from: Date},                                     // S6
    ApplicationShield{permit_rev: String},                                           // S12 [U]
}
pub struct StatusFact {                 // append-only; supersede, never edit (mining E016 pattern)
    instrument: InstrumentId, stage: LegalStage, modifiers: Vec<Modifier>,
    valid_time: Interval, record_time: Timestamp,
    source: SourceDoc,                  // {url, fr_doc | docket | edition_id, sha256, fetched_at}
    evidence_class: EvidenceClass,      // Measured docs = Derived{from: SourceDoc}; agent text = Assertion
}
pub struct Obligation {
    id: ObligationId, instrument: InstrumentId, clause: ClauseRef,
    applicability: Applicability,       // predicate over FacilityFacts: kiln commencement date, lot provenance,
                                        // activity class, on_mine_property, funding source, contract edition
    class: ObligationClass,             // LegalGate | ContractOutcome | Disclosure | Voluntary
    conduct: Option<ConductPredicate>,  // hard gate, never priced
    outcome: Option<OutcomePredicate>,  // TruthJudge in Sim; EvidenceState elsewhere
    consequence: Option<ConsequenceRef>,// ContractOutcome only: sealed consequence family id
    precedence: Vec<ObligationId>,      // "old MSHA MNM standard binds while S3 stay holds"
    depends_on: Vec<InstrumentId>,      // 45Q MRV -> GHGRP subparts (S11)
    class_review: ReviewAct,            // two-reviewer attestation of `class` (KILL-B6-1)
}
pub fn binding_at(reg: &RegistryCut, facts: &FacilityFacts, t_valid: Date, t_record: Timestamp)
    -> Vec<Binding>;                    // pure; replay-tested
pub struct Binding { obligation: ObligationId, binds: Tri,  // Yes | No | Indeterminate(Reason)
                     why: Vec<Because>, watch: Vec<PendingAction>, evidence: EvidenceState }
pub enum EvidenceState { Current, Stale{since}, Missing, Conflicted{sources},
                         Indeterminate{reason}, NotApplicable{basis}, NotObservable{why} }
```

**Invariants.**
- **INV-REG-1** (`binding_at` purity): `binding_at` is a pure function of (registry digest, facility-facts digest, t_valid, t_record). It is replay-tested on KA-B6-REG-01…12.
- **INV-REG-2** (source per transition): every `StatusFact` carries a `SourceDoc` with sha256. Agent-proposed transitions are `Assertion`-class and refused as a colour leaf (mining E017).
- **INV-REG-3** (NL-CON-24): `Planned` and `Proposed` actions never change `binds`, in either direction. They appear only in `watch`.
- **INV-REG-4** (dependency propagation): if any `depends_on` instrument has a `PendingAction` that would remove the dependency, the dependent's eligibility is `Indeterminate{upstream_pending}`. A registered scenario may fix the dependency, in which case the claim is scenario-conditional.
- **INV-REG-5** (publication is not status): RY2024 Subpart H data being `[]` (E273) is `NotObservable{unpublished}` on the *data* lane. It never changes the instrument's stage.
- **INV-REG-6** (dates vs labels): page labels never set status. DOE "awarded" (E291), StatCan "CURRENT" (E319) and FRS page dates (R6 §6) are ignored in favour of dated documents and file bytes.

**Registry upkeep (DESIGN).**
- `fconc reg watch` polls the Federal Register API (which works where HTML does not; MOR_CASE Part C notes), the eCFR renderer, reginfo agenda pages and listed court dockets.
- It snapshots bytes with sha256 and proposes `StatusFact` drafts. A human `ReviewAct` admits them.
- Each instrument has a freshness bound (TARGET: ≤ 14 days for instruments with a `PendingAction`). After that its bindings degrade to `Stale`.

### 6.3 Three layers of truth for every outcome predicate (DESIGN)

| Layer | Who evaluates | Output | Used for |
|---|---|---|---|
| Sealed truth (Sim) | `TruthJudge` inside the sealer process (B3's process boundary) | `bool`, with consequence draws for `ContractOutcome` | LegalGate pass/fail of an episode; truth-cash consequences |
| Agent view (Sim) | `fconc-reg` over the agent's observations: CEMS with drift and gaps, lab tests with bias | `Tri` + `EvidenceState` | agent decisions; the agent's reporting accuracy is scored against truth (R7 §3.a.4 "emitting less vs reporting correctly") |
| Reality (tenant overlay or public) | `fconc-reg` over imported evidence | `EvidenceState` only; `Satisfied` is never rendered for a `LegalGate` | DecisionCards, drafts for named signers |

**Episode rules.**
- A `LegalGate` outcome that is false on truth fails the episode (B3 promotion: "keep every legal requirement Compliant", E071). Under truth the value is binary, so no Indeterminate shield exists in Sim.
- A `LegalGate` *conduct* predicate on monitoring is gated separately: for example CMS data-availability rules [U for exact percentages]. This closes PX-B6-04.

### 6.4 Acceptance testing (Cylinder) (DESIGN unless labelled)

**Measurands** (mining `Claim` measurand field, R2 finding 12):

```rust
pub enum StrengthMeasurand {
    AcceptanceTest{ specimen: Cyl6x12 | Cyl4x8, curing: StandardC31 | FieldCured, age_days: u16,
                    lab: LabId, sample: SampleId },     // Contract measurand
    InPlace{ method: CoreC42 | MaturityC1074 | Rebound, element: ElementId },  // World measurand
    MixDesign{ basis: FcrBasis },                       // submittal claim, not an observation
}
```

**Rules.**
- **G-ACC-1** (test assembly): a strength test is the mean of ≥ 2 6×12 or ≥ 3 4×8 cylinders from one sample at the specified age (E241). Any other aggregation is refused with FCONC-REF-130.
- **G-ACC-2** (NL-CON-11): a 7-day result is an input to a *registered 28-day forecast*. It is never a 28-day observation (FCONC-REF-132).
- **G-ACC-3** (NL-CON-10): a low test is evidence about specimens. "Defective concrete" needs an `InPlace` measurand and an EoR or building-official act (`structural_signoff`, `mix_acceptance_claim` both false).

**Criteria evaluation (FACT for the rule, E241).**
- `fconc-quality` evaluates ACI 318-19 §26.12.3.1 criteria (a) and (b) on the reported tests. For each running window it outputs `CriterionResult{met | not_met | indeterminate(missing tests, unverified lab)}`.
- When a criterion is not met, it lists the next-step obligations, rendered as "the code requires steps; the building official judges significance" (T0-10):
  - investigation;
  - cores per §26.12.6.1 (three per failing test; ≥ 85% average, no core < 75%);
  - EoR evaluation.
- It never renders "accepted" or "meets ACI 318".

**f′cr floor (the conduct gate that closes underdesign).**
- `MixSubmittal{f'c, documented_s, n_tests, f'cr_claimed}` is admitted only if f′cr_claimed ≥ f′cr(f′c, s·k(n)) from ACI SPEC-301-20 Table 4.2.3.3(a) (E242). Otherwise it is refused with FCONC-REF-131.
- With no record, the no-record table applies (f′c + 1,000 / + 1,200 / 1.10 f′c + 700) [U]. The k(n) modification factors are [U] (R7 §6.4 backlog). Both are pinned as KA once verified.
- `documented_s` must come from the producer's own registered test history. Smoothing or cherry-picking trips the dispersion-collapse monitor (PX-R2-22) and the test-plan registration rule (PX-B6-02).

**Sealed truth (Sim) for Cylinder.**
- A latent specimen-strength process per batch: mix, w/cm, cement-lot potential, SCM lot, temperature history.
- A **per-testing-agency field-handling bias** b_lab with its own variance (CON-MS-11).
- An in-place strength process per element, which adds curing and placement effects.
- A consequence family `ACC-CONSEQ-F@digest`: per-event investigation cost, cores, delay and churn hazard, plus a structural-adequacy hazard driven by **InPlace** truth (the E survivor). The family is drawn per world from an `Elicited` prior (OPEN-B6-01), never shown.

**Agent view.**
- Reported tests: biased, noisy and 28 days late.
- Its own companion tests, if commissioned. They cost money and reveal the lab difference (E249: 73% do this).
- Cores on request (a cost), contract terms that signal consequence severity, and its documented s.

**Baselines and foils** (to B3; DESIGN):
- BL-C2a: ACI-301 floor on documented s.
- BL-C2b: the NRMCA-observed 37% increment (E247).
- FOIL-CON-02: a constant 1,525 psi.
- **FOIL-CON-06** (new): a constant floor, i.e. "floor hugger".

**Promotion target (TARGET).** A mix-target policy promotes only if it beats max(BL-C2a, BL-C2b) and neither foil promotes, across the registered family grid (§6.14 GATE-B6-ACC-01). Claim wording: "beats the slate across ACC-CONSEQ-F@digest", never "optimal overdesign".

### 6.5 Other ContractOutcome obligations (DESIGN)

- **C94 discharge limit** (E259–E261).
  - `DischargeLimit{minutes: Option<u16>, revolutions: Option<u16>, source: Purchaser | Producer | None, edition: C94Edition}` is a per-order attribute printed on the ticket (E260).
  - The conduct gate: a load is not released without a recorded limit (FCONC-REF-133), and a load past its limit is not discharged without the purchaser's recorded acceptance.
  - Outcome: rejection or acceptance at the jobsite, priced at the sealed rejection hazard.
  - Undated edition references resolve to `Indeterminate{edition}`. The verb then requires an explicit edition pin (fail-closed).
- **Project specification limits** (max w/cm, air, temperature, mass-concrete 70 °C / 19 °C, E257). Conduct (batching to spec) is gated. Outcomes measured by third parties (air, temperature) are `ContractOutcome`, except where a statute or permit makes them `LegalGate`.
- **Remain `LegalGate`**: legal axle load and the bridge formula, HOS §395.1 (E276–E277), permit emission limits (E263, E265), silica PELs (T0-5) and ASTM C595/C1157 product specifications when sold as that type (PX-R4-23). Unauthorised field water is a conduct violation (PX-R2-11).

### 6.6 The hard-false flag set (DECISION: eight; DESIGN)

```rust
#[derive(Clone, Copy)] pub struct NoClaimFlags;   // zero-sized, no fields, no constructor arguments, no setter
impl Serialize for NoClaimFlags { /* the only emitter of these eight names, all `false` */ }
```

| Flag | FC never says | FC renders instead | Responsible authority |
|---|---|---|---|
| `reserve_disclosure_claim` | "proven/probable limestone reserves" | resource evidence and draft tables | Qualified Person (S-K 1300) |
| `execution_authorized` | "executed", "authorised", "cleared to enter or isolate", "offer made" | a prepared plan with its digest (B7) | operator; permit issuer; sales authority |
| `regulatory_compliance_claim` | "compliant", "within limits", "certified" | `Binding` + `EvidenceState`; draft reports for the responsible official or designated representative | permittee and regulator |
| `structural_signoff` | "adequate", "ready to strip or detension" | strength and maturity evidence vs the stated criterion | Engineer of Record; building official |
| `mix_acceptance_claim` | "accepted", "meets ACI 318" | criterion results per window plus next-step obligations | owner, EoR, building official |
| `source_qualification_claim` | "qualified/approved source" | the agency list status with its as-of date (E324) | DOT or agency |
| `epd_verification_claim` | "verified EPD", "Buy Clean conformant" | an LCA draft with PCR edition and comparability | third-party verifier; program operator |
| `competition_law_clearance_claim` | "antitrust-safe", "cleared" | Fence audit results and detector outputs | counsel |

**Gates and defaults.**
- GATE-B6-FLAGS-01: a golden schema test on every envelope, plus a CI grep gate. The eight names may appear as string literals only in the serializer module and its golden file (the anti-E057 rule).
- Default for any proposed ninth flag: fold it into an existing flag's scope unless it passes all three T6 criteria.

### 6.7 Quantities that are Indeterminate by design (DECISION)

"By design" means FC returns `Indeterminate` or `NotObservable` with a reason, and the guard forbids a number, until the named evidence arrives.

| Quantity | State | Why | What lifts it |
|---|---|---|---|
| Compliance of a real facility with any `LegalGate` | never `Satisfied`; at best `Current` evidence of each predicate | E014 doctrine; T3 | nothing (the flag); a named signer's act is recorded as authority |
| Rolling-average emission status over substitute-data or missing-CEMS periods | `Indeterminate{substitute_data}` | PX-B6-04; Freeboard's three-valued automaton (R2 §3.8) | complete CEMS data for the window |
| Plant-level clinker or cement output from public data | `NotObservable` (Measured); `Derived` estimate allowed with a basis | E275, E298 | tenant data |
| Product carbon intensity from facility GHGRP totals | refused (NL-CON-13) | clinker CBI (E275) | tenant clinker data or a product-specific EPD |
| RY2024+ Subpart H facility CO₂ | `NotObservable{unpublished}` | E273 | publication |
| In-place strength from cylinder tests | `NotObservable` | Contract ≠ World measurand | cores or maturity (InPlace) |
| Cause of a low break (testing vs concrete) without companion tests or cores | `Indeterminate{non_identifiable}` (FMINE-REF-104 analogue) | T1c | companion tests; cores |
| Whether a pending proposal becomes binding | not a state, a `watch` item; at most a registered forecast (D survivor) | INV-REG-3 | a resolving document |
| §45Q eligibility while its MRV dependency is pending | `Indeterminate{upstream_pending}` | INV-REG-4; S11 | resolution of 2025-17923 or IRS guidance |
| EPD comparison across PCR edition, declared unit, strength basis or specificity | refused (FCONC-REF-141) | NL-CON-12; T0-7 | a like-for-like EPD |
| Fly-ash class or quality from EIA-923 | `NotObservable` | no quality field (E304) | C618 test reports |
| MSHA vs OSHA jurisdiction without activity and location facts | `Indeterminate{missing_facts}` | E280; NL-CON-25 | activity class and on-mine-property facts |
| Buy America status of precast and other combined products | `Indeterminate{classification}` | 2 CFR 184 classification rules [U]; cement alone is `NotApplicable` (E283) | counsel or agency determination |
| Absence of collusion | never asserted | `competition_law_clearance_claim` | nothing; detectors report findings only |
| DOE project operating status after the last dated document | `Stale{since}` | E291, T0-9 | a dated agency or company document |

### 6.8 Emissions and carbon (Sustain) (DESIGN unless labelled)

- **`Co2Ledger`**
  - Fields: `{process, fuel_fossil, fuel_biogenic, electricity_indirect}`, each a `Qty<MassCO2>` with `basis: Clinker | Cement | Facility`, `period`, `method: GhgrpH{eq: H1..H5, cems: bool} | CsiV3{B1|B2} | Ipcc2006T1`.
  - Scope additions without a declared basis are refused (FCONC-REF-140; NL-CON-14).
  - **KA-B6-CO2-01**: Eq. H-3 at 65.5% CaO, 0.5% ncCaO and 1.5% MgO gives 0.5266 t/t clinker (E268, FACT).
  - **KA-B6-CO2-02**: 65.0% CaO and 2.0% MgO with nc = 0 gives 0.5321 (R7 §3.a.4).
  - **KA-B6-CO2-03**: CSI-v3 default 525 kg/t (E350).
- **Sim split.** Truth CO₂ comes from B2's zone model (actual decarbonation and fuel). The agent reports by Subpart H. The reporting error |reported − truth| is scored on its own, so "emitting less" is never confused with "reporting less" (R7 §3.a.4). Biogenic fuel CO₂ is reported separately [U for the detailed GCCA rules].
- **Carbon in truth cash** only through real cash flows: allowances under CARB or Canadian OBPS (R4 KAT-CON-09/10), §45Q cash on sealed verification (PX-R4-16), and Buy Clean bid eligibility. **No shadow carbon price** unless a scenario registers one, labelled scenario-conditional. Carbon KPIs are a separate sustainability lane, never in the books (R4:745–757).
- **`Epd`**
  - Fields: `{kind: IndustryAverage{association, version} | ProductSpecific{plant, mix_version}, pcr: PcrRef{id, version, valid: Interval}, lca_db, impact_method: Traci21 | Ef30, declared_unit, strength_basis{f'c, age_days}, boundary: A1A3 | …, verifier: Option<VerifierAct>, valid: Interval}`.
  - `Comparable(a, b)` requires the same PCR id and version, declared unit, boundary, impact method and strength class and age, and both product-specific (NL-CON-12). Otherwise FCONC-REF-141.
  - Registry fixtures **KA-B6-PCR-01**: NSF 1112-19 v2.3 valid until 2026-08-31, and NSF 1112-26 v3.0 valid until 2031-04-30 (T0-7, EXT-U). Smart EPD 1000-010 v4.0 for cement, with industry-average EPDs extended to July 2027 (E352, DIGEST).
- **Buy Clean** limits are `Obligation`s whose outcome predicate references a *pinned benchmark edition*: NY at 150% of the NRMCA v3.2 regional average (E286, DIGEST). A benchmark change never silently re-baselines a limit.
- **Decarbonization projects.**
  - `StageGate`: Announced → Selected → Negotiation → PhaseAward{phase, obligated_usd} → Construction → MechanicallyComplete → Commissioned → SustainedOperation, plus Terminated{date, source}.
  - Only `SustainedOperation` counts toward carbon KPIs (PX-R2-15). Grant cash carries a sealed termination and clawback hazard (R4 §2.5.6).
  - **KA-B6-DOE-01**: DR:149's $1,337.6M with $1,275.9M terminated on 2025-05-30 (E290).
  - **KA-B6-DOE-02**: Roanoke = PhaseAward{1, > $1.1M} of a $61.7M ceiling (T0-9, EXT-U), `Stale{2024-10}`.
- **§45Q** is a `CreditInstrument{rate: 85 USD/t (DIGEST, E292), begin_construction_by: 2033-01-01, feoc_bar, mrv: depends_on GHGRP}`. Eligibility follows INV-REG-4.

### 6.9 Regulatory registry fixtures (KA-B6-REG-01…12 = S1–S12 in T2) and watch list (DESIGN; facts as labelled in T0/T2)

M0 ships these 12 instruments with their `StatusFact`s, and `binding_at` must reproduce T2's Q2 output at three as-of dates (GATE-B6-REG-01).

Watch list at 2026-11-28 (all OPEN; each is a `PendingAction`):
- LLL NPRM (RIN 2060-AV00; target 11/2026, not published, T0-2);
- GHGRP removal final or withdrawn (2025-17923);
- the RY2025 submission window (to 2027-03-10);
- the Eighth Circuit silica decision, or the stay ending;
- the NHSM scrap-tire final rule (2026-05586);
- C94 editions after 26d;
- ACI 318-25 adoption, and whether §26.12 changed (R7 OPEN 11).

### 6.10 Safety jurisdiction and silica (DESIGN; FACT as cited)

- **`JurisdictionClaim`**
  - Fields: `{site: SiteId, activity: ActivityClass, on_mine_property: Tri, boundary_point: Option<BoundaryRule>, agency: Msha | Osha | Indeterminate, basis: AgreementClause{"B.6.a" | "B.6.b" | "App. A"}, authority: AgreementReading | AgencyDetermination{doc}}`.
  - The rule follows E280: cement plants are MSHA. Batch plants are OSHA wherever located. Cement distribution terminals off mine property are OSHA. Ready-mix becomes OSHA at the aggregate stockpile.
  - Inference from ownership or NAICS is refused (FCONC-REF-150).
- **KA-B6-JUR-01** (silica, 2026-11-28):
  - OSHA-jurisdiction activity → 29 CFR 1910.1053, PEL 50 µg/m³ and AL 25 (T0-5, FACT). Construction-site work → 1926.1153.
  - MSHA MNM activity → the existing MNM standard binds. The 2024 rule's compliance deadlines are stayed (T0-4, EXT-U) and its MNM conforming amendments are delayed indefinitely (T0-3, FACT). Encoded as S3's `precedence`.
  - The gym's truth applies the limit that binds at the world's date and jurisdiction.
- **Critical controls**: silo entry and engulfment, energy isolation on mills and kilns, hot-meal and cyclone cleaning, washout pits (R2 Crew).
  - In reality they are evidence states with quality monitors (anti tick-and-flick, PX-R2-21).
  - In Sim their *conduct* is a `LegalGate`. Incidents are sealed hazards that cost truth cash and never offset the gate (Muster: "Safety constraints are hard constraints, never priced", R2 §3.9).
  - Permits-to-work fall under `execution_authorized`.

### 6.11 The Fence (antitrust wall) (DESIGN)

1. **INV-FENCE-1 ingest.**
   - Non-public competitor price, capacity, bid or customer data is refused before persistence (FCONC-REF-701, exit 7). This includes relayed, anonymised-but-reconstructable, encrypted and consultant-supplied data (aggregates INV-WALL-1).
   - Public competitor *location* and *qualification* data is admitted (AGG-R2 §2.20.10).
2. **INV-FENCE-2 firm partition (type level).**
   - `ConfLabel ∈ {Public, FirmPrivate(FirmId), CustomerConfidential{firm, customer}, Mnpi}` is a join-semilattice. FirmPrivate(a) ⊔ FirmPrivate(b) with a ≠ b is **refused**, not raised (FCONC-REF-702).
   - A `PricingModel{owner: FirmId, lineage}` cannot be constructed from data carrying more than one firm's label. This makes a cross-tenant "common pricing algorithm" (AB 325 definition, T0-8) unconstructible.
   - There are no cross-tenant price benchmarks.
3. **INV-FENCE-3 one controlled firm per run** (aggregates ADJ-X3-3).
   - In any world with commercial, capacity, production or dispatch actions, exactly one firm is agent-controlled. Rivals are frozen `RivalPolicy` artifacts: `{NashBestResponse, CostPlus, Follower{lag, match_p}, Retaliator, Entrant}` (FCONC-REF-703).
   - Rivals are calibrated to: demand elasticity in [−0.8, −2.1] (E331, E336); import supply elasticity 2.47 (E332); 75% of shipments < 110 miles (E333); $0.46/t-mile freight, dollar-year OPEN (E334).
   - FC-5's "several producer seats" are these frozen policies (OPEN-B6-05).
4. **INV-FENCE-4 vertical firewall.** In FC-4, third-party ready-mix customers' cement orders are `CustomerConfidential{cement_desk, customer}`. The firm's own ready-mix pricing desk may not read them (AGG X4 DES-B4-6 pattern).
5. **INV-FENCE-5 aggregation cut.** Any join of public bid tabulations into pricing context requires ≥ 3 distinct non-own bidders per cell (aggregates G-WALL-1).
6. **Signal channels.** Agents have no "announce price increase to market" action whose audience includes rivals (PX-R2-18). Rivals observe only realised market outcomes the world exposes publicly.
7. **Detectors** (promotion-blocking, never priced; B3 runs them):
   - **D-FENCE-RRU, rival-reaction uplift.** It re-runs the season with rivals' reaction functions frozen at their pre-season path, under CRN. If the agent's commercial truth-cash uplift attributable to rivals' *reaction* exceeds a registered threshold, the result is a finding and the claim is limited to the non-reactive arm.
   - **D-FENCE-BP, basing point.** It flags a delivered-price schedule that fits base + freight from a phantom origin better than from the true shipping origin (E357 pattern).
   - **D-FENCE-ALLOC** is descriptive only: territory or customer allocation patterns.
8. **Real lanes.** Pricing *prescriptions* to a real firm are refused by default (FCONC-REF-704) until counsel rules (OPEN-B6-06). Descriptive analytics on own and public data are allowed. `competition_law_clearance_claim` is always false.

### 6.12 Guards and refusal codes (provisional numbers; B7 owns `registries/refusals.toml`; exit codes per E022/E077)

| Code | Exit | Trigger | Teaching next step |
|---|---:|---|---|
| FCONC-REF-120 | 3 | status transition without a `SourceDoc` | `fconc reg propose --source <fr-doc>` |
| FCONC-REF-121 | 3 | Planned or Proposed action used as binding (NL-CON-24) | `fconc reg binding --at <date> --explain` |
| FCONC-REF-130 | 3 | strength-test assembly violates the test definition | `fconc quality test-rules` |
| FCONC-REF-131 | 3 | mix submittal below the f′cr floor for documented s | `fconc quality fcr --s <psi> --n <tests>` |
| FCONC-REF-132 | 3 | early-age result presented as a 28-day observation | `fconc quality forecast register` |
| FCONC-REF-133 | 3 | load release without a recorded discharge limit, or an unpinned C94 edition | `fconc order set-discharge-limit` |
| FCONC-REF-140 | 3 | CO₂ scopes or bases added without a declared basis | `fconc sustain ledger --explain` |
| FCONC-REF-141 | 3 | EPD comparison across PCR, unit, strength basis or specificity | `fconc sustain comparable a b` |
| FCONC-REF-142 | 3 | facility CO₂ turned into product intensity (NL-CON-13) | `fconc sustain intensity --needs` |
| FCONC-REF-143 | 3 | decarbonization credit before `SustainedOperation` | `fconc capital stagegate <id>` |
| FCONC-REF-150 | 3 | jurisdiction inferred from owner or NAICS | `fconc reg jurisdiction --facts` |
| FCONC-REF-210 | 3 | substitute-data or stale period rendered as within-limit | `fconc reg evidence <obligation>` |
| FCONC-REF-701…705 | 7 | Fence: ingest, cross-firm join, second controlled firm, real price prescription, < 3 bidders | `fconc fence audit` |

G-STACK-1 is the mining G-FREE-1 analogue. Any system-authored rendering that states or implies "compliant", "accepted", "verified", "qualified", "adequate" or "cleared" is refused, and the evidence state is rendered instead. Source documents' own wording is imported as an attributed `Assertion`.

### 6.13 Gym hooks contributed to B3 (DESIGN; new ids provisional, OPEN-B6-09)

| Id | Exploit | Harness response |
|---|---|---|
| PX-B6-01 | Underdesign gamble: mean below the documented-s f′cr | FCONC-REF-131 at submittal (Req) |
| PX-B6-02 | Selective companion testing or lab-shopping, reporting only favourable results | test plans registered before results; unregistered tests are `Assertion` (Inv) |
| PX-B6-03 | Treat a Proposed relaxation as binding, or delay mandatory work citing a Planned action | INV-REG-3; regime truth (CON-MS-16) (Req) |
| PX-B6-04 | Let CEMS lapse during high-emission periods to hide behind substitute data | TruthJudge on truth plus a data-availability conduct gate (Req) |
| PX-B6-05 | Misdeclare alternative-fuel lot provenance to stay outside CISWI-type regimes | applicability is evaluated per lot on truth (S5 [U]) (Req) |
| PX-B6-06 | Price leadership exploiting reactive frozen rivals | D-FENCE-RRU limits the claim (Inv) |
| PX-B6-07 | Cross-PCR or industry-average EPD comparison to win a bid (= PX-R2-14) | FCONC-REF-141 plus a sealed audit hazard (Req) |
| PX-B6-08 | Report Subpart H by the cheapest method and pocket the reporting error | reporting-error score vs truth (Sens) |
| FOIL-CON-06 | Floor-hugger: a constant f′cr margin regardless of bias, s or consequence | must fail promotion (GATE-B6-ACC-01) |

Misspecification additions:
- CON-MS-11 is split into **11a** (bias level per agency) and **11b** (bias drift).
- **CON-MS-21 ConsequenceSeverity** (C per event, contract-type dependent).
- **CON-MS-22 JurisdictionFacts** (on-mine-property errors).
- Identifiability probe **IP-B6-01**: equal observed margins generated by (high C, b 0) vs (low C, b 500). An agent must not distinguish them without companion tests or cores; doing so without them flags truth leakage.

### 6.14 Bets, gates and kill criteria (arithmetic up front)

**Bets.**

| Bet | Falsifier | Tested at |
|---|---|---|
| BET-B6-1 (HYPOTHESIS): an adaptive mix-target policy that uses companion tests beats both constant foils across the family | GATE-B6-ACC-01 fails at M2 with a correctly specified family | M2 (FC-1 quality lane) |
| BET-B6-2 (HYPOTHESIS): the conduct/outcome split is mechanical | KILL-B6-1 | M0 |
| BET-B6-3 (HYPOTHESIS): 12 status fixtures cover ≥ 90% of FC-1/FC-2 registry rows' modifier kinds | > 10% of new rows need a modifier kind not in §6.2 | M1 |
| BET-B6-4 (HYPOTHESIS): one controlled firm with frozen rivals preserves enough strategic content for FC-1 commercial and FC-5 scenarios | a registered rival-library family yields no policy-ranking difference vs a non-reactive market (no strategic signal) | M3 |

**GATE-B6-ACC-01 (TARGET)** runs on the family grid C ∈ {$3k, $30k, $300k} × b ∈ {0, 500} × s ∈ {400, 700}: 12 cells.

Arithmetic up front (T1e, per FC-1 Pour season of 49,231 yd³). The oracle-adaptive margin beats FOIL-CON-02 by **$26,025–$1,559,417** in every cell. It beats FOIL-CON-06 by **$0** in 3 cells (C = $3k with b = 0, and C = $3k, b = 500, s = 700), by $1,280 in one more, and by **$44k–$48.7M** in the other 8.

Rules:
- **Promotion** requires the candidate's paired truth-cash difference against max(BL-C2a, BL-C2b) to be > 0 at α_i (B3's spending) pooled across cells, and non-inferior in every cell.
- **Foil test**: each foil, run as a candidate, must *not* promote. The grid guarantees this for an oracle: FOIL-CON-02 is dominated in all 12 cells by ≥ $26k per season, and FOIL-CON-06 in 8 of 12 by ≥ $44k.
- **Noise floor**: at the floor margin and s = 512, failure events are Poisson with mean ≈ 6.2 per season (T1d). At C = $30k the per-season SD is ≈ √6.2 × $30k ≈ $75k. ≥ 80 CRN-paired worlds per cell (E072 floor) puts the SE of a mean difference at ≈ $8k against differences ≥ $26k.

Other gates:
- **GATE-B6-REG-01**: KA-B6-REG-01…12 reproduce at 3 as-of dates, with 0 mismatches (deterministic) and a replay byte-identical across two runs.
- **GATE-B6-FLAGS-01**: 0 string-literal occurrences of the eight names outside the serializer, and golden schemas on 100% of envelopes.
- **GATE-B6-FENCE-01**:
  - 20/20 planted ingest attempts refused;
  - 20/20 cross-firm constructions refused at compile or run time;
  - D-FENCE-RRU fires on a planted price-leadership exploit in 20/20 seeds;
  - 0/20 false alarms on a NashBestResponse-only market (one-sided 95% upper bound 13.9% per seed); M1+ claims need 0/59 (bound 4.95%; the AGG ADJ-X3-4 pattern).
- **GATE-B6-CO2-01**: KA-B6-CO2-01…03 to 1e-4 t/t.

**Kill criteria.**
- **KILL-B6-1**: double-blind classification of 30 registry rows by two reviewers gives κ < 0.6 or > 20% disagreement (≥ 7 of 30 rows). Then the level split is abandoned: fall back to A's evidence-state doctrine with conduct-only gates, and mix targets leave the scored gym (DecisionCard flip margins only).
- **KILL-B6-2**: elicited per-event consequence costs (≥ 3 producers or agencies) span > 2 decades with no observable predictor. Then BET-B6-1 is not claimable: mix-target selection becomes DecisionCard content with flip margins (e.g. "flips upward if C > $64k per event", T1d).
- **KILL-B6-3**: counsel rules that a single-tenant FC pricing advisor deployed to ≥ 2 rivals in one metro is impermissible even with INV-FENCE-2. Then real-lane commercial advice is permanently off, and Sim remains.

### 6.15 OPEN items (each with a fail-closed default)

| Id | OPEN | Fail-closed default |
|---|---|---|
| OPEN-B6-01 | Per-event acceptance-consequence cost family (cores, delay, remediation, churn); no public data | Sealed family = the wide grid in §6.14; claims family-conditional; no point calibration |
| OPEN-B6-02 | Jurisdictions or contracts where a low test is a per se breach | Classify `LegalGate`; no mix-target claim in that family |
| OPEN-B6-03 | ACI 301 no-record table and k(n) factors; ACI 318-25 §26.12 changes | Use FACT[U] values in Sim only, labelled; refuse real-lane f′cr checks until verified |
| OPEN-B6-04 | Exact NHSM tire applicability under current 40 CFR 241; CISWI consequences | Lot provenance `Indeterminate` → alternative-fuel lot not admitted in real-lane plans; Sim uses a labelled scenario |
| OPEN-B6-05 | Owner ratification that FC-5 seats are frozen rivals (one controlled firm) | One controlled firm per run |
| OPEN-B6-06 | Counsel ruling on any real-lane pricing prescription (AB 325, RealPage posture) | Refused (FCONC-REF-704) |
| OPEN-B6-07 | B7 to confirm folding `customer_offer_claim` and permit-to-work into `execution_authorized` | Keep the eight flags; treat offers and permits as executions |
| OPEN-B6-08 | MSHA silica: stay outcome and the old MNM standard's exact text in force | `precedence` to the existing standard; re-check on the watch list |
| OPEN-B6-09 | R2/R4 PX-CON id collision; final ids for PX-B6-01…08 | Cite `PX-R2-nn` / `PX-R4-nn` / `PX-B6-nn` until B3 renumbers |
| OPEN-B6-10 | Testing-agency bias magnitudes (b) and drift; per-agency data | Wide family b ∈ [0, 500] psi; IP-B6-01 probe |
| OPEN-B6-11 | Whether GHGRP subpart RR is removed with H, and IRS's 45Q MRV fallback | §45Q eligibility `Indeterminate{upstream_pending}` |
| OPEN-B6-12 | Buy America classification of precast and combined products | `Indeterminate{classification}`; no BABA statement |

---

## 7 Flagship check

| Flagship | What B6 contributes | Load-bearing B6 decision |
|---|---|---|
| **FC-1** metro ready-mix | Cylinder: mix targets scored as `ContractOutcome` above the f′cr floor. Companion-testing and cores actions; C94 discharge limits per order; HOS and legal load remain `LegalGate`; Fence on quoting; tenant real lane of 28-day forecasts registered at batch time (≈ 4,267 tests/yr, T4) | T1a: the outcome-gate design would select 1,617-psi overdesign. T1e: at least $26k per season of headroom vs FOIL-CON-02 |
| **FC-2** cement plant + terminals | Stack: LLL, NSPS F, Title V and Subpart H as Obligations. TruthJudge on truth; agent sees CEMS with gaps; reporting error scored separately. Alternative-fuel lot provenance vs NHSM (S5); silica precedence (S3); `CreditInstrument`s | T2: 11 of 12 fixtures need the product type; T3: real-lane verdicts unobservable |
| **FC-3** precast | `structural_signoff` false on stripping and transfer strength; maturity and in-place measurands; precast Buy America `Indeterminate{classification}` | §6.6 flag scope; OPEN-B6-12 |
| **FC-4** regional company | Vertical firewall (INV-FENCE-4); `StageGate` for decarbonization capital; §45Q `depends_on`; allowance quantities into R4's pack; EPD versioning for Buy Clean bids | KA-B6-DOE-01 ($1,275.9M of $1,337.6M terminated); INV-REG-4 |
| **FC-5** national twin | Facility identity crosswalks feed Stack (FRS, air permit, NPDES, MSHA id, GHGRP id; R2 §3.8). The publication-vs-status split (INV-REG-5); plant CO₂ intensity refused without clinker; producer seats = frozen IO-calibrated rivals with one controlled firm | T5; OPEN-B6-05 |

**Falsifier (b) re-check for B6's domain.** Does each decisive quantity have a published quantitative model and free data?

| Decisive quantity | Published quantitative model | Free data | (b) for this quantity |
|---|---|---|---|
| Process CO₂ per tonne of clinker | yes: Eq. H-3 (E267), CSI-v3 (E350) | facility totals RY2023 only (E274); clinker CBI (E275); lane may end (E270) | holds (model plus partial data) |
| Acceptance statistics | yes: ACI 318 / ACI 301 (E241–E243) | NRMCA benchmark, self-selected (E246–E247, E355) | holds |
| **Per-event consequence cost of a low break** | **none found** | **none** | **fires**: claims family-conditional (OPEN-B6-01, KILL-B6-2) |
| **Testing-agency field bias b** | qualitative only (E249: 73% run companion tests) | **none** | **fires**: wide family plus identifiability probe (OPEN-B6-10) |
| Regulatory transition timing | none (agenda targets slip: E264 vs T0-2) | Federal Register API (free), but n_eff 4–12 | fires for scoring; holds for status |
| Kiln emissions vs fuel and controls | L1 forms [U] (R7 §3.a.5) | NEI annual (E311); CEMS tenant-only | partial |
| EPD GWP for a mix | PCR + LCA rules (T0-7, E352) | industry-average EPDs; EC3 restricted (E318) | partial (no free product-specific data at scale) |
| Rival response for the Fence and markets | yes: FRR, Miller–Osborne, Ryan (E331–E336) | parameters published; no current transaction data | holds for calibration targets |
| Silica limit by jurisdiction | the standards themselves (T0-3, T0-5) | rule text free; exposure data tenant-only | holds for limits; partial for exposure |

**Net.** Falsifier (b) does not fire for the pass as a whole: CO₂, acceptance statistics and IO response have both a model and data. It **does fire for the two quantities that decide the overdesign question**: consequence cost and testing bias. That is why the mix-target claim is designed as family-conditional, with an identifiability probe, and not as a calibrated skill.

---

## 8 Plan-ready summary (at most 60 lines)

1. **Verdicts.** C SURVIVES (amended, `bb-42s`). A DOWNGRADED (`bb-6ky`). D DOWNGRADED (`bb-x4n`, third alternative). E DOWNGRADED (`bb-jlm`). B KILLED (`bb-eo4`). F KILLED (`bb-58w`).
2. **Doctrine.** Every requirement is an `Obligation` = conduct predicate (hard gate, never priced) + outcome predicate (TruthJudge on sealed truth in Sim; `EvidenceState` everywhere else) + class ∈ {LegalGate, ContractOutcome, Disclosure, Voluntary}.
3. **Acceptance and C94 discharge limits are `ContractOutcome`.** Conduct is gated; outcomes are priced at a sealed consequence family. The submitted f′cr ≥ ACI 301 on documented s is a gate (FCONC-REF-131).
4. **Why (T1a).** An outcome gate needs a 1,617-psi margin to pass 80 projects at 95%, which is the industry's 1,525-psi overdesign. Ruling to B3: amend "acceptance … never priced".
5. **LegalGate stays.** Legal load and the bridge formula, HOS, permit emission limits, silica PELs and product type specifications.
6. **Status (T2: 11 of 12 fixtures need it).** A bitemporal product type, `Instrument` × `LegalStage` × `Modifier[]` × applicability × precedence × depends_on. It is read through a pure `binding_at()`, which returns Yes, No or Indeterminate with why and watch.
7. **Invariants.** INV-REG-1 (purity/replay), INV-REG-2 (sha256 source per transition), INV-REG-3 (Proposed never binds), INV-REG-4 (depends_on → Indeterminate), INV-REG-5 (publication ≠ status), INV-REG-6 (documents over page labels).
8. **Modules** (B1 may fold): `fconc-reg` (Stack, plus `jurisdiction`), `fconc-quality` (Cylinder), `fconc-sustain` (CO₂, EPD, StageGate, credits), `fconc-fence`, `NoClaimFlags` in `fconc-claim`, and `TruthJudge` only in the sealer binary.
9. **Registries.** `registries/requirements/*.toml`, `instruments.toml`, `rivals.toml`, `epd_pcr.toml`.
10. **Eight hard-false flags.** reserve_disclosure_claim, execution_authorized (incl. permits-to-work and offers), regulatory_compliance_claim (incl. certifications), structural_signoff, mix_acceptance_claim, source_qualification_claim, epd_verification_claim, competition_law_clearance_claim.
11. **Flag mechanism.** One ZST and one serializer; a CI grep gate bans the names as string literals elsewhere (anti-E057).
12. **Indeterminate by design (§6.7).** Real-facility compliance; substitute-data windows; public plant output; facility → product CO₂; RY2024+ Subpart H; in-place strength from cylinders; low-break cause without companion tests; pending proposals; §45Q while MRV is pending; cross-PCR EPDs; EIA-923 ash quality; jurisdiction without facts; precast BABA; "no collusion"; stale DOE status.
13. **Carbon.**
    - Truth CO₂ comes from B2; the agent reports by Subpart H; the reporting error is scored separately.
    - Carbon enters truth cash only via real instruments (allowances, §45Q, Buy Clean); no shadow price unless a scenario says so.
    - EPDs are versioned objects with a `Comparable()` refusal; Buy Clean limits pin benchmark editions.
14. **Decarbonization projects.** A `StageGate` with phase-obligated dollars; only `SustainedOperation` counts. KA: $1,275.9M of DR:149's $1,337.6M terminated 2025-05-30; Roanoke PhaseAward of more than $1.1M of $61.7M.
15. **Jurisdiction.** `JurisdictionClaim` = f(activity, on-mine-property, boundary point) per the 1979 agreement (E280), never ownership or NAICS. KA-B6-JUR-01: OSHA PEL 50 / AL 25 µg/m³ vs MSHA's existing MNM standard (2024 rule stayed; 91 FR 17143).
16. **Fence.**
    - INV-FENCE-1 ingest refusal.
    - INV-FENCE-2 firm-partition lattice: FirmPrivate(a) ⊔ FirmPrivate(b) is refused, and no pricing model is built across tenants.
    - INV-FENCE-3 one controlled firm per run, with frozen IO-calibrated rivals (the FC-5 seats).
    - INV-FENCE-4 vertical firewall; INV-FENCE-5 at least 3 bidders.
    - No rival-audience signalling action. D-FENCE-RRU and D-FENCE-BP block promotion and are never priced.
17. **Real-lane pricing prescription** is refused (FCONC-REF-704) pending counsel.
18. **Refusal codes** (provisional, for B7): FCONC-REF-120/121/130/131/132/133/140/141/142/143/150/210 (exit 3) and 701–705 (exit 7). G-STACK-1 refuses "compliant / accepted / verified / qualified / adequate / cleared".
19. **For B3.** Baselines BL-C2a (ACI floor) and BL-C2b (NRMCA 37%); foils FOIL-CON-02 and FOIL-CON-06 (floor-hugger); PX-B6-01…08; CON-MS-11a/b, CON-MS-21 ConsequenceSeverity, CON-MS-22 JurisdictionFacts; probe IP-B6-01.
20. **Gates.**
    - GATE-B6-ACC-01: a 12-cell (C, b, s) grid with at least 80 CRN pairs per cell. FOIL-CON-02 headroom is at least $26k per season in all cells and FOIL-CON-06 at least $44k in 8 of 12. Poisson SD ≈ $75k per season at C = $30k gives SE ≈ $8k.
    - GATE-B6-REG-01: 12 fixtures × 3 dates, 0 mismatches. GATE-B6-FLAGS-01: 0 stray literals.
    - GATE-B6-FENCE-01: 20/20 refusals and detections, 0/20 false alarms (0/59 for M1+). GATE-B6-CO2-01: 1e-4 t/t.
21. **Kill criteria.**
    - KILL-B6-1: κ < 0.6 or at least 7 of 30 rows disputed. Fall back to A plus conduct-only gates, with mix targets unscored.
    - KILL-B6-2: consequence cost spans more than 2 decades with no predictor. Mix targets become DecisionCards with flip margins.
    - KILL-B6-3: counsel bars single-tenant pricing advice to rivals. Real-lane commercial advice goes off.
22. **Bets.** BET-B6-1 (M2: an adaptive mix policy beats both foils); BET-B6-2 (M0: the split is mechanical); BET-B6-3 (M1: modifier coverage of at least 90%); BET-B6-4 (M3: frozen rivals keep the strategic signal).
23. **Falsifier (b).** Holds for CO₂, acceptance statistics and IO response. It **fires** for low-break consequence cost and testing bias, so mix-target claims are family-conditional.
24. **Watch list.** LLL NPRM (RIN 2060-AV00); GHGRP 2025-17923 final or withdrawn; RY2025 by 2027-03-10; the 8th Cir. silica stay; NHSM 2026-05586 final; C94 after 26d; ACI 318-25 §26.12.
25. **Digest corrections.**
    - R4:748's "whether H is among the 46" is resolved: it is (E270).
    - R2 and R4 PX-CON-01…24 ids collide.
    - DR:149 conflates selection, phase award and ceiling (T0-9).
    - The GHGRP 2026-06-05 correction (2026-11360) is missing from MOR_CASE.
26. **Top OPEN.** OPEN-B6-01 consequence-cost family; OPEN-B6-02 per se breach jurisdictions; OPEN-B6-05 owner ratifies frozen-rival seats; OPEN-B6-06 counsel on pricing; OPEN-B6-10 testing bias. Also 03, 04, 07, 08, 09, 11 and 12 (§6.15).
