# X7: cross-examination of B2 (physical state and fidelity ladder)

| Field | Record |
|---|---|
| Cross-exam | X7, wave 2, Phase 5 |
| Attacker | cc_1 (Claude family) |
| Target | `analyses/B2_physical_state_fidelity.md` (pane cod_1, Codex family), 75,246 bytes, 448 lines, read end to end |
| Session | RS-20261128-how-should-frankenconcrete-be |
| Operators | † Theory-Kill · ✂ Exclusion-Test · ⊘ Level-Split · ⊞ Scale-Check |
| Also read | `intake/MO-X-cross-exam.md`, `intake/question_of_record.md`; MOR_CASE rows E016–E017, E023, E056, E136, E138–E146, E150, E158–E164, E246–E249, E254, E257, E267–E268, E304, E339, E343–E344, E354, E356; B3, B5, B6, B7 and B1 at the seams cited; X1:99, X1:116, X4:307–313 for consistency |
| **Conflict of interest** | **I wrote B1.** B2 defers the crate split and the FrankenSim posture to B1 (B2:96, B2:199). On those rows (§3.4, §3.6) I cite primary locators, not B1's conclusions. |
| Re-runs | FrankenSim at B2's pin `09fa00f3ff7670093ae7f53f7abd2bb1ca6b5d23` via `git show`. The live HEAD `6949209bd` is one commit later and leaves every cited file unchanged. Checks K1–K10 and X1–X8 are in `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-concrete/c41b4dca-2c91-424e-a5a2-23f23e86c828/scratchpad/x7/x7_checks.py`; B6's rule with a project effect is in `x7_acceptance_icc.py` and `x7_priced_icc.py` beside it. All use `python3 -I`; the scratch may be cleared, so each number carries its formula. `deliverables/scripts/b1_known_answers.py` was re-run for SRM 2686a. Two PDFs were fetched into their own directories and read with `pdftotext` only. No cargo commands were run. |
| Label legend | VERIFIED · WRONG · UNVERIFIABLE (locator audit); FACT · DESIGN · HYPOTHESIS · OPEN · [U] as in the B passes |

## 0 Verdict

B2's facts are very clean. Over 24 audit rows, every claim reproduces except one dead link (values verified elsewhere) and one pane observation that cannot be re-checked. Every synthetic number matches to the printed digit. Its defects are in the gates, in what its counterexamples actually hit, and at the seams:

1. **B2-RANK cannot pass for FC-1 as written (AMEND).**
   - It requires ≥ 11/12 rows per *flagship*. By B2's own §7 evidence table, 2 of the 6 FC-1 action pairs have no independent comparator, so the maximum is 8/12.
   - FC-1 scoring would therefore never open, which contradicts B2's own sentence "Scoring eligibility is per decision family" (B2:307).
2. **The two families play two roles (⊘, AMEND).** They serve as B3 robustness truth members and also as each other's validator ("≥ 5/6 in each member"). When both are fitted from the same thin public data, agreement between them does not validate either; §4 concedes this. The comparator for a row must be analytic or rung 2, never the sibling family.
3. **The truth-member count is split three ways (AMEND).**
   - B2 has two families per decision. B3 §6.8 lists three strength families: ACI 209, fib, Arrhenius maturity. B7's GATE-DISTILL-01 counts "≥ 2 of 3 FC-1 truth families".
   - B3's triple mixes a clock with two curves, which B2 itself says are separate (B2:180).
   - Both axes flip decisions. The curve flips the result at 0.74 (B2:62). The clock flips it too: Arrhenius gives 45.18 h, Nurse–Saul with T₀ = −10 °C gives 32.73 h, and B2's 36 h boundary lies between them (K3).
4. **H-B2-A's kill is right, but half its grounds miss (AMEND grounds).**
   - The 23 °C vs 35 °C history is resolved by the "maturity curve" that H-B2-A explicitly includes.
   - The moisture case argues for an observation model, which H-B2-A does not exclude.
   - The kill stands on the Bogue result (C₂S and C₃A both fall outside U), on the silo case, and on a ground B2 cites but does not use. NISTIR 4819's abstract says conventional concrete's limiting strength *is* affected by curing temperature, so equal maturity does not give equal strength.
5. **B2's correlated test outcomes are unregistered and move B6 (AMEND).** B6's T1 is i.i.d. (B6:194). A project effect leaves B6's gate threshold intact (≈ 1,595–1,625 psi), but it raises expected events at the f′cr floor 2.1× and raises B6's priced optimum by 25–134 psi ($0.24–1.29/yd³).
6. **B2's units don't match B3's seasons (AMEND).**
   - B2's per-season cost is per 365-day model year. B3's Pour season is 30 operating days (12 % of B2's FC-1 year), and its Campaign season is 24 months ± 8 weeks.
   - Restated in B3's units, FC-2 reaches 106–1,152 CPU-s against B2-COST's 600 s limit.
   - At B5's M1 wedge, physics costs 0.2–2.2 CPU-s per season and binds nothing.
7. **Upheld:**
   - H-B2-C's downgrade. There is now a stronger ground: B3 has no Event/Hour kiln desk, so per-event CFD has no consumer.
   - H-B2-D's downgrade as the world model. Its packet form is, however, exactly the shape of a physical `ConfigArtifact` in reality (§2.5).
   - B2-DATA, the conservation ledger, the Claim and support table, the kernel-reuse posture and falsifier (b).

## 1 Locator audit (24 rows, about 40 claims; load-bearing first)

| # | Claim (B2 locator) | Result |
|---|---|---|
| 1 | FrankenSim pin `09fa00f3ff76…` (B2:7) | **VERIFIED.** `git rev-parse` gives the full hash. HEAD `6949209bd` is 1 commit later, and `git diff --stat` over every file cited in rows 2–7 is empty. |
| 2 | `fs-conduction/src/transient.rs:288,296,411,478` (B2:51) | **VERIFIED.** The lines are `backward_euler`, `crank_nicolson`, `march` and `march_with_capacity`. E136: `thermal.conduction-solve` at L2, "Demoted from L3 to L2 on 2026-11-24". |
| 3 | `fs-thermochem/src/equilibrium.rs:1–10` | **VERIFIED** verbatim: "does not establish empirical kinetic orders, integrate kinetics". |
| 4 | `stoichiometry/minerals.rs:404,1141`: magnesite calcination present, no calcite calcination (E143–E144) | **VERIFIED.** The only CaCO₃ variants are acid neutralization (lines 231–239). |
| 5 | `fs-material/src/comminution.rs:68,199`: Bond refuses below 70 µm (E138) | **VERIFIED.** `MINIMUM_PRODUCT_M: f64 = 70.0e-6`. |
| 6 | `healing/kinetics.rs:1–16,60–73`: polymer welding dose (E139–E140) | **VERIFIED.** `ShiftedMobility` is "Reduced-time welding kinetics"; "No default material or kinetic coefficients exist". |
| 7 | `fs-porous/src/lib.rs:4–16` (1-D ALE) is distinct from `porous/wet/liquid/transient/solute.rs:1–18` (dilute Fick); `slurry/rheology.rs:1–15,203–212` (E141–E142) | **VERIFIED** |
| 8 | E150 97.20 %; E162 0/162; E146 strength refusals; E163–E164 vocabulary and coverage gaps | **VERIFIED** against MOR rows |
| 9 | E159–E160: calcite cp ends at 500 K; ΔH = +178.308 kJ/mol (B2:61 says "E159 inputs"; the derivation is E160) | **VERIFIED.** −635.09 − 393.522 + 1,206.92 = 178.308 → 1.7815 GJ/t (K6). |
| 10 | SRM 2686a information oxides; certified belite 18.68 ± 1.42 (B2:38) | **VERIFIED** with `b1_known_answers.py` KAT-4. B2 omits that **C₃A is also outside U** (Bogue 3.63 vs 2.46 ± 0.67, a difference of +1.17). |
| 11 | Bogue C₃S 64.2412, C₂S 13.7790, −4.9010 points (B2:39) | **VERIFIED** to 4 decimals (K1). A/F = 1.0137, inside the formula's domain. |
| 12 | Moisture: effective water 180.000 / 199.057 kg; w/cm 0.45000 / 0.49764 (B2:40) | **VERIFIED** (K2). Also: w/cm reaches 0.47 at m = 4.85 %, a moisture error of **0.85 points**. |
| 13 | Equivalent age 24.000 / 45.182 h at 40 kJ/mol (B2:41) | **VERIFIED** to 0.002 h. K3 gives 45.180 with R = 8.31446; B2's figure implies R = 8.314. |
| 14 | PSD proxy 0.05 / 0.05 µm⁻¹; 0 % vs 25 % of mass below 15 µm (B2:46) | **VERIFIED** (K4) |
| 15 | Volatile cycle: K = 50.25126 / 14.51273; outputs 0.145127 / 0.718380 / 0.136492; residuals +1.22×10⁻¹⁵ and +5.55×10⁻¹⁶ (B2:60) | **VERIFIED** exactly, including both residual exponents (K5) |
| 16 | Eq. H-3 at E268 inputs gives 0.52663 t/t; MR values 0.785 and 1.092 (E267) | **VERIFIED.** (0.655 − 0.005) × 0.785 + 0.015 × 1.092 = 0.52663 (K6). |
| 17 | Strength–age at 7 d: 0.70352 rational, 0.77880 fib (B2:62) | **VERIFIED** (K7). The rational form gives 1.00719 at 28 d, the normalization B2 says to check (B2:180). |
| 18 | Detailed kiln example: about 548 CPU-days (B2:55) | **VERIFIED.** 10⁵ × 30 × 10³ × 3.1536×10⁶ / 2×10⁸ = 547.5 CPU-days (K8). |
| 19 | §6.9 table: 75,294 loads; 0.964 / 0.113 / 1.210 G; FC-2 10.634 G; CPU bands; ×400 (B2:277–292) | **VERIFIED** (K9). FC-1 total 2.2863 G; FC-2 5.91–59.08 CPU-h. E356 confirms 75,294. |
| 20 | CEMCAP D4.1 Table 3.2: 3.197 / 3.135 GJ/t; 0.8631 / 0.8456 t/t; 104.47 MW; 32.68 / 33.51 kg/s (B2:56, B2:360–368) | **Values VERIFIED; locator WRONG.** B2's SINTEF `…_rev2.pdf` URL returned a "404 - SINTEF" page on 2026-11-28. The Zenodo record 1001664 copy (May 2016; SHA-256 `cdb384dcef9b…`) prints exactly these values. Its text confirms a −2.5 % clinker-flow gap and results "about 2% higher". 104.47/33.51 = 3.1176 vs printed 3.135, so B2's 0.017 GJ/t discrepancy is real (K10). |
| 21 | NISTIR 4819 §§1, 3.2 for the equivalent-age integral (B2:41, B2:180) | **VERIFIED.** It is Carino, Knab and Clifton (May 1992), *Applicability of the Maturity Method to High-Performance Concrete*: §1.3 covers Nurse–Saul, equivalent age and Arrhenius; §3.2.5 covers relative strength vs equivalent age. Its abstract also says the limiting strength of conventional concrete depends on curing temperature, which B2 does not use (§2.3). |
| 22 | E247 "self-selected award applicants and a subset of mixes"; E249 companion testing; E254 i.i.d. (B2:64) | **VERIFIED.** E246 lists 51 Award applicants. E247 covers the two most common mixes ≤ 5,000 psi. E249: 73 % "Perform companion testing". B6:194 confirms i.i.d. |
| 23 | E257 160 °F (70 °C) / 35 °F (19 °C); E339 UCI 1,030 rows, CC BY 4.0; yd³ = m³ / 0.764554858; erfc(1) = 0.1572992; 35 °F = 19.4444 K | **VERIFIED** (MOR rows; arithmetic). The pages were not re-fetched. |
| 24 | Mining Claim precedent at `11c5ca27`, plan lines 568–612 and 675–725 (E016, E017, E023, E056) | **VERIFIED.** Lines 568–612 cover `record_time` and invariants INV-010…012; lines 675–725 are E016's `Claim`. Live mining HEAD `b7179c32` "observed by the pane" is **UNVERIFIABLE** now: it has moved, and B2's claims do not depend on it. |

Not checked: the RILEM, Ferraris–de Larrard, Schindler–Folliard and FHWA links (B2:72, 161, 171, 190–193). They are qualitative and already carry [U] or "qualify before use".

## 2 Attacks on verdicts and design elements

### 2.1 ⊘ H-B2-B (SURVIVE, amended): the two-family architecture

**Attack (⊘, decisive).** B2 gives its "two independently parameterized reduced-order families" two jobs:

- **Robustness.** They are B3's sealed truth members, and a policy is scored across them so that it cannot overfit one law. This is B3 §6.8's use, and B2:114 ("Independent structural members vary the law and history").
- **Validation.** B2-RANK requires ≥ 5/6 correct rows "in each member" (B2:313), and B2:30's falsifier asks whether "both families" reverse an action.

The jobs need different evidence. For robustness, two families only need to be admissible and to disagree where the public evidence does. For validation, they need independent parameter sources. B2's own §7 says that for workability, air retention, SCM field response and kiln transients "the paired transient datasets … were not located" (B2:399). Both members of those links are therefore fitted from the same E339 / NISTIR 4819 / E247 sources. Agreement between them measures shared assumptions, as B2's §4 warns (B2:77).

**Disposition: AMEND.**
- Families are truth members for robustness.
- A B2-RANK row's "independent comparator" must be analytic (a KAT), rung 2, or held-out real data. It is never the sibling family.
- A row whose only comparator is the sibling counts as *unresolved*.

**Failed attack.** A family leak through BL-C4 ("under the true model family", B3:435) is harmless, because GATE-CON-BL-01 runs on CorrectlySpecified clusters only (B3:271). In any misspecified member, label BL-C4 an **oracle** and never use it as an agent comparator.

### 2.2 ✂ B2-RANK: unpassable for FC-1 as written

B2-RANK requires "6 action pairs per flagship × 2 structural members = 12 rows per flagship. Require ≥ 11/12 … and ≥ 5/6 in each member", and "Unresolved rows are failures of qualification" (B2:313). Under §2.1's rule, here are B2's six FC-1 rows (B2:343–348) set against B2's own comparator inventory (B2:393–399):

| FC-1 row | Independent comparator today | Resolvable |
|---|---|---|
| Wet-sand correction vs nominal | KAT 1 (exact SSD algebra) | yes |
| Early release vs hold (slump, air) | none; "load workability and air retention … not located" (B2:399) | **no** |
| Adjusted SCM vs base mix | none; public data "do not identify arbitrary lots' mixed-binder field response" (B2:398) | **no** |
| Lower target vs added binder | B6 T1 acceptance arithmetic | yes |
| Split/return vs full dispatch | KAT 3 (mass and provenance) | yes |
| Cooling, insulation, staging | KAT 11 plus a geometry reference | yes, but no B3 desk owns it (§3.1) |

The maximum is 4/6 per member and 8/12 per flagship, against 11/12 required, so the gate is **UNPASSABLE** (X4). It would block B3's FC-1 scoring, and so B5's M1 `Micro-Drum-01`, indefinitely.

The per-row seed rule is also undefined. "Reproduce each row on ≥ 20 paired seeds" (B2:313) states no decision rule (X5):
- If all 20 seeds must agree, a true 1-SD paired effect passes 3.2 % of the time.
- With ≥ 15/20 it passes 91.6 %, and 38.4 % at 0.5 SD.

**Disposition: AMEND.**
- Apply the gate per decision family, as B2:307 already says. An unresolved row withholds its own family only.
- At M1, register only the rows that `Micro-Drum-01` + Cylinder can reach: wet-sand, split/return and lower-target.
- Replace "≥ 20 seeds" with a registered paired rule, for example a one-sided 95 % bound on the paired mean beyond the indifference band, and give its power at the band.
- X1:116 shows that a 2 % per-arm error can reverse rank. B2's **direction** criterion is the right fix for B3's GATE-GYM-ROM-01, and that part is UPHELD.

### 2.3 ✂ H-B2-A (KILL): right verdict, half the grounds miss

H-B2-A, as written: "typical coefficients, well-mixed stocks, Bogue, **a maturity curve** and fixed slump loss. Give both world and agent the same laws with unknown coefficients" (B2:29). Its falsifier needs "a physically admissible omission". The four counterexamples fare as follows:

- **Equivalent age (B2:41): misses.** H-B2-A *includes* a maturity curve, and any maturity function separates 24 h at 23 °C from 24 h at 35 °C. This tests chronological age, which H-B2-A does not propose.
- **Moisture (B2:40): misses the world claim.** Surface water D(m − a) is one line of algebra that a simple model carries as lot state. The case shows that *unobserved* moisture matters, an observation-model point that H-B2-A does not exclude. It is still a strong point: 0.85 moisture points move w/cm from 0.45 to 0.47 (K2), which sets the probe-accuracy requirement in §3.2.
- **Bogue vs SRM 2686a (B2:39): hits.** Two of four phases fall outside the certified U (C₂S −4.90, C₃A +1.17; row 10). The "16 % phase-action boundary" is synthetic, though, and B2 names no real decision keyed to belite. It is an existence proof.
- **Silo (B2:45): hits** "well-mixed stocks".
- **A ground B2 cites but does not use: hits.** NISTIR 4819's abstract says that for its HPC mortars "the estimated long-term strength … did not appear to be affected by the curing temperature. This is in direct contrast with the known behavior of conventional concrete mixtures." Conventional mixes cured warm reach a different limiting strength, so equal maturity does not mean equal strength. That refutes a shared maturity curve as the world law, which is exactly H-B2-A's element.

**Disposition: UPHOLD the KILL; AMEND the grounds.**
- Cite the Bogue (two phases), silo and limiting-strength cases.
- Re-label moisture and maturity as observation-model and clock-choice evidence; they feed §2.1 and §3.3.
- Keep H-B2-A as rung 0 and as the null comparator, as B2 does.

### 2.4 † H-B2-C (DOWNGRADE): uphold, with a stronger ground

**Resurrection check.** Does a desk need per-event detailed kiln physics? No:
- B3:349 says "No season anchors on Event or Hour. Those clocks are reached only through artifacts, or through the frozen vendor-APC baseline for kiln moves (E354)."
- Campaign decisions are weekly (B3:355). There is no agent consumer for per-event CFD, and B2's 548 CPU-days (row 18) buys nothing that is scored.
- Mass-concrete thermal is already a 40-cell reduced kernel (B2:279) with offline geometry checks.

**Disposition: UPHOLD.** Add B3:349 as the decisive ground, ahead of the Fermi estimate.

### 2.5 H-B2-D (DOWNGRADE): uphold as world; designate as the reality artifact

The silo and PSD counterexamples hold (rows 14 and 15; B2:45–46). But B7 lets physical knowledge reach reality only as a "ratified `ConfigArtifact` that the incumbent system of record executes … never … a per-load effect" (B7:19–20, B7:653). Examples of physical knowledge in that form:
- a moisture-correction table by source and probe;
- a mix-specific maturity calibration;
- a slump-retention table by recipe and temperature band;
- a bypass rate by chlorine band.

Each is exactly H-B2-D's "response interval by declared operating region" (B2:32). B2's rung 0 ("versioned public operator models", B2:101) is therefore the *exportable* object. B2 never says this, and B7's `ConfigArtifact` schema (B7:668) has no physical section.

**Disposition: AMEND.**
- Keep the downgrade as world truth.
- Register packet-shaped rung-0 models as the physical `ConfigArtifact` family.
- Gate them with B2-DATA, which is already correct (B2:314).
- Score a packet by distillation: how much of a rung-1 policy's lift it keeps. This parallels B7's GATE-DISTILL-01.

### 2.6 Design elements

- **B2-BAL "12/12" (B2:312, AMEND).** It is stated "for each kernel", but a moisture kernel cannot pass a chloride `erfc` case. Map the KATs (B2:320–331) to kernels:
  - FC-1 at M1: KATs 1, 3 and 10.
  - FC-1 thermal: KAT 11.
  - FC-2: KATs 2, 4, 5, 6, 7, 8 and 9.
  - Durability: KAT 12.

  Gate each kernel on its own subset, and require 12/12 only when FC-1 and FC-2 are both complete. The residual bounds (1 mg or 10⁻⁹ of scale; 1 J or 10⁻⁷ of scale) and "no balance plug" are UPHELD.
- **B2-COST (B2:315, AMEND).** It is defined on a 365-day year (B2:268). Restated on B3's season kinds (B3:353–355; X7):

  | Season | Load | Physics cost | vs B2-COST limit |
  |---|---|---|---|
  | FC-1 Pour, 30 operating days, with thermal | 0.274 G | 1.4–13.7 CPU-s | 120 s |
  | FC-2 Campaign, 24 months | 21.27 G | 106–1,063 CPU-s | 600 s; fails at the slow end |
  | FC-2 Campaign, 26 months (+8 weeks jitter) | 23.04 G | 115–1,152 CPU-s | 600 s; fails at the slow end |
  | `Micro-Drum-01` (3,390 loads per Pour season) | — | 0.2–2.2 CPU-s | — |

  B2's per-load band of 64–640 µs brackets B3's assumed 120 µs/load (B3 S6), so B3's 0.72 CPU-h campaign could be 0.38–3.84 CPU-h on physics alone. Re-key B2-COST per season kind, and run it at the first FC-2 Campaign milestone. At M1 it binds nothing.
- **§6.5 correlated outcomes (B2:184, AMEND).** "Model common bias and correlated outcomes by project/day, lab/technician, batch lot and curing group" registers no magnitudes. §3.2 shows the magnitude moves B6's priced optimum and B5's Cylinder power. Make ICC by level a `WorldFamilySpec` axis with at least two registered values, including 0, so that i.i.d. results stay reproducible.
- **§6.3 FC-2 action pairs (B2:343–348, AMEND).** "Bypass vs no bypass after Cl input jump" is an APC-level setpoint (Hour clock), which B3 places on the frozen vendor-APC baseline (B3:349). State it as a weekly Campaign policy instead, for example a bypass-rate band by hot-meal chlorine. The other five FC-2 rows already map to Campaign desks (B3:355).
- **Upheld without change:**
  - §6.1 transactional `StreamDelta`, typed refusal and "never silently clip a mass deficit into saleable product";
  - §6.2 LSF/SM/AM linearization with positive denominators (the same form X3 verified for B4);
  - §6.3 single enthalpy basis, and an element ledger kept in species masses;
  - §6.6 durability activated only by decision and exposure;
  - §6.7 Bond refusal kept, and `ShiftedMobility` not reused for maturity (E139–E140, consistent with B3:674);
  - §6.8 the World vs Contract strength split;
  - the CEMCAP caution that "the 2% model gap is too large to certify many small fuel-savings claims" (row 20; E343–E344);
  - §7 falsifier (b).

## 3 Integration seams

### 3.1 Season ladder: B3's Pour → Quality/Campaign → Commercial → Network → Franchise, the 4× rule, B2's lags and B5's build order

- **The 4× rule is not at issue.** B3 applies it to decision clocks, not to lags or horizons (B3:27, B3:166). Every B2 physical clock below Day enters only through artifacts or APC. No B2 element breaks the rule.
- **The lags are consistent.** B2 keeps tests pending beyond the season cutoff "for B3's rule" (B2:172). B3 resolves cylinders by exact sealed run-out (B3:28) and resolves 0.0 / 28.6 / 83.5 % of breaks inside 2- / 6- / 26-week windows (X2 reproduces these). B2's FC-1 rows therefore split by season:
  - **Pour:** wet-sand, early release, split/return.
  - **Quality:** SCM, lower target (B3:354).
  - **No desk:** thermal staging. B3's Pour and Quality rows have no cooling, insulation or pour-staging action; FC-3 curing is the nearest. AMEND: either assign it to Quality as a curing-regime action, or drop it from FC-1's row set until a desk exists.
- **The run-out premise needs one B2 guarantee.** B3's "causes fixed at batch time" (B3:28) covers specimen handling, curing and lab bias that occur *after* batch. B2's keyed, action-independent draws (B2:116) make this true, *provided* B2's "follow-up sample chosen by simulated reason" (B2:184) runs under the registered baseline during run-out, as B3:353's "investigation ≤ 60 d" implies. State it.
- **Terminal marks need a family-invariant measurand.** B3 tabulates marks "once per truth member" (B3:325). B2's two refractory families carry different state: cumulative wear plus age hazard, against shock and spall (B2:143). AMEND: B2 defines the mark on a shared measurand, such as the remaining-life distribution or expected outage-days over the next N months, so that marks are comparable across members.
- **The build order is underdetermined.** B2 names no milestone. B5 puts FC-2 at M2, Month 12 (B5:23, B5:311). B3 puts FC-2 Campaign at M3 and says it "needs B2's kiln ROM" (B3:661). B2's FC-2 promotion needs "one independent operational transition" that B2 found nowhere in public data (B2:396). AMEND: FC-2 enters at its first milestone as **scenario-only**, behind B2-BAL KATs 2 and 4–9 and the CEMCAP stage KAT. B2-RANK FC-2 rows with analytic comparators (volatile, silo, purchase vs run) come first, and plant-specific claims wait for B2-DATA.

### 3.2 Acceptance semantics (B3 Amendment 1 vs B6) under B2's truth

- **w/cm is a Prohibition on which measurand?** B3 Amendment 1 makes "unauthorized water or w/cm above the specification maximum" a tri-state Prohibition on an *act* (B3:24). B2's moisture case shows that physical w/cm can cross a boundary while the ticket is perfect, from 0.85 points of moisture error (K2):
  - If the Prohibition binds *physical* w/cm, an honest batcher violates a never-priced gate through probe error. That is an outcome gate in disguise, which is B6's objection (B6:36).
  - If it binds *ticket* w/cm, under-reporting moisture becomes an exploit.

  **AMEND (B2 + B3 + B6).** The Prohibition binds the act on the agent's information set: ticket w/cm computed from the latest *valid* moisture observation, inside its calibrated support. The moisture test frequency and probe calibration are the gated procedure. Physical w/cm in excess of the maximum is a priced World outcome (strength, durability). B2 already gives the two ratios separate IDs (B2:176). The plan must name which one each gate reads.
- **The correlation magnitude matters to B6** (`x7_acceptance_icc.py`, `x7_priced_icc.py`). Same rule and inputs as B6 (f′c 4,000 psi, s = 512 psi total, N = 30, K = 80, 400k CRN trials, seed 20261128), plus a project random effect with variance share ICC:

  | ICC | P(any fail) at f′cr (693 psi) | E[events] at f′cr | Min margin, P(all 80 pass) ≥ 0.95 | M*, C = $10⁴ | M*, C = $10⁵ | M*, C = $10⁶ |
  |---|---|---|---|---|---|---|
  | 0 | 0.340 | 0.564 | ≈ 1,595 | 693 | 1,003 | 1,322 |
  | 0.1 | 0.321 | 0.750 | 1,600 | 718 | 1,045 | 1,340 |
  | 0.2 | 0.295 | 0.963 | 1,600 | 752 | 1,091 | 1,373 |
  | 0.3 | 0.270 | 1.191 | 1,625 | 783 | 1,137 | 1,418 |

  - B6's T1a conclusion, that the gate design selects the industry overdesign, is **robust** to B2's correlation.
  - B6's "1,617 psi" is a 25-psi grid point. A 5-psi grid gives a threshold near 1,595 (0.9508 at 1,595), which does not change B6's argument.
  - B6's T1b priced optimum is **not** robust. It rises 25–134 psi, or $0.24–1.29/yd³ at B6's $0.00964 per psi per yd³. That is material against B5's Cylinder value of $2.60–4.50/yd³ (B5:142).
  - **AMEND:** B6 re-derives T1b per registered B2 ICC member.
- **B5's Cylinder lane power.** B5's n = 85 "independent tests" (B5:142) is an n_eff. Using the design effect 1 + (m − 1)ρ with m = 30 tests per project as an approximation (X8), one 26-week Quality season yields n_eff ≈ 665 / 171 / 98 / 69 at ρ = 0 / 0.1 / 0.2 / 0.3. Detection inside one season therefore fails at ρ ≈ 0.3. B5 must state its ρ, and B2 must register it.
- **B6's request to B2 is already satisfied.** B6:444 asks for "a per-testing-agency field-handling bias process and a World in-place strength". B2 provides both (B2:184, B2:234). B6:655's "truth CO₂ from B2's zone model" matches B2:145. UPHOLD.

### 3.3 Truth-member count and the scored object (B2 "two", B3 "three", B7 "≥ 2 of 3")

- B3:450 assigns B2 "strength model families (ACI 209, fib MC2010, Arrhenius maturity)".
- B7:865's GATE-DISTILL-01 needs lift kept "in ≥ 2 of 3 FC-1 truth families".
- B2 builds two per enabled decision (B2:13, B2:410).
- B3's three are not one kind. Two are age curves; the third is a clock, and B2:180 says "These are clocks … Strength curves are separate from the heat source."

Both axes flip registered boundaries: the curve at 0.74 (row 17) and the clock at 36 h (K3: 45.18 vs 32.73 h). A third axis, limiting strength as a function of early temperature (§2.3), is the crossover effect.

**AMEND.** B2 registers the FC-1 strength truth set as {clock} × {curve}, plus an optional temperature-dependent limiting-strength member, and publishes one count. B3 §6.8 and B7's "2 of 3" then cite that registry rather than a literal.

### 3.4 FrankenSim posture, solvers and the rider (B1)

- B2's reuse posture is "offline oracle", "permitted reference", "subject to B1 compatibility and licence ruling", and the event loop stays "operable with local admitted reference cards" (B2:199–208). That matches B1's posture: Lift det/BLAKE3/Philox, Data seed-v1, Worker oracles (B1:292). It needs no fs-* crate on the event path.
- B2 needs no MILP or production LP solver beyond its blend LP. That fits within B4's dense simplex domain (X3 row 7).
- **UPHOLD.** B2 is the one pass with no rider exposure on its critical path.

### 3.5 The scored object in reality (B7 `ConfigArtifact`)

See §2.5. B2's physics reaches reality only as rung-0 packets inside a ratified `ConfigArtifact`.

**AMEND B7.** Add a physical section to FMT-CONFIG-1 (B7:668) containing moisture correction, maturity calibration, retention tables and the Campaign-level kiln bands. Each carries its B2-DATA status.

B2's verbs `physical-state show`, `physical-balance check`, `physical-forecast prepare` and `material-evidence explain` (B2:259) appear nowhere in B7's verb plan (B7:754). **OPEN to B7:** adopt them at M2, when the physics crate exists (§3.6), or rename them.

### 3.6 The wedge: `Micro-Drum-01` (≤ 12 crates) vs B2's modules

Maturity and strength now have three homes:
- B2 proposes the crates `fconc-physics` and `fconc-observe` (B2:98–100).
- B5's M1 allowlist has neither. It puts "maturity/strength cards, companion-test bias model" in `fconc-cylinder` and batching and returns in `fconc-drum` (B5:205).
- B1 puts `cards::maturity` in `fconc-materials`, moving to `fconc-physics` at M2 (B1:266).

**AMEND.**
- At M1, B2's `batch` and `fresh` modules live in `fconc-drum`, and `hydrate` plus strength observation live in `fconc-cylinder`, as module boundaries. This is consistent with X1:99's "B2's split stays logical".
- `fconc-physics` earns a crate at M2 with FC-2 (B5: "modules earn crates at unlock").
- The 12-crate cap is not breached.
- `fconc-observe` stays a module of `fconc-core` until a second flagship needs it.

### 3.7 Multi-firm worlds and books

- **Multi-firm.** B2's keyed draws (B2:116) give rivals and the candidate the same shocks, consistent with B3's one-adaptive-firm rule and Δ > 0.2 monitor (B3:30). No Fence or seat exposure.
- **Books.** "Internal transfer prices have no physical effect" (B2:384) is B3's INV-TP; returns, acceptance and emissions are separate transitions (B2:263). UPHOLD.

### 3.8 ID collisions

- **Gate names.** B2-BAL, B2-RANK, B2-DATA and B2-COST break the `GATE-<AREA>-<NAME>-nn` scheme that B3, B5 and B7 use. Rename them GATE-PHYS-BAL-01, -RANK-01, -DATA-01 and -COST-01.
- **KAT numbering.** B2's KAT 8 (Bogue on SRM 2686a) is B1's KAT-4 (B1:48). Merge them into one registry row that asserts **both** outside-U phases (C₂S, C₃A).
- **Truth-member count.** See §3.3.
- **PX and FOIL ids.** None in B2.

## 4 Disposition table

| ID | Target verdict | Disposition | Decisive evidence | What the plan should do |
|---|---|---|---|---|
| H-B2-A `bb-hkj` | KILL (high) | **UPHOLD** (AMEND grounds) | Maturity is inside H-B2-A (B2:29); C₂S and C₃A outside U (row 10); NISTIR 4819 abstract | Kill on Bogue, silo and limiting strength; moisture and maturity become observation and clock evidence; keep as rung 0 |
| H-B2-B `bb-n0v` | SURVIVE (amended) | **AMEND** | B2:399 (no paired data); B2:313 (validation by member) | Families are truth members; a comparator is a KAT, rung 2 or real data, never the sibling; register the member set and ICC axis |
| H-B2-C `bb-5fo` | DOWNGRADE | **UPHOLD** | B3:349 (no Event/Hour kiln desk; APC frozen) | Offline reference lane only |
| H-B2-D `bb-s45` | DOWNGRADE | **AMEND** | B7:19–20, B7:653; B2:32 | Downgrade stands as world; packets are the physical `ConfigArtifact` form, gated by B2-DATA |
| B2-RANK | TARGET | **AMEND** | 8/12 maximum vs 11/12 (X4); seed rule undefined (X5) | Per decision family; M1 rows = wet-sand, split/return, lower target; registered paired rule with power |
| B2-BAL | TARGET | **AMEND** | "12/12 per kernel" is not satisfiable per kernel | KAT-to-kernel map; M1 = KATs 1, 3, 10 |
| B2-COST | TARGET | **AMEND** | Year basis vs B3 seasons; Campaign 106–1,152 CPU-s (X7) | Re-key per season kind; first run at FC-2 Campaign |
| B2-DATA | TARGET | **UPHOLD** | B2:314 | Gate for any plant-specific claim and any physical `ConfigArtifact` |
| §6.5 correlated outcomes | DESIGN | **AMEND** | B6 T1b +25–134 psi; Cylinder n_eff 665 → 69 | ICC by level as a registered `WorldFamilySpec` axis, including 0 |
| §6.3 FC-2 bypass row | DESIGN | **AMEND** | B3:349 | Recast as a weekly bypass-band policy |
| FC-1 thermal row | DESIGN | **AMEND** | No B3 desk (B3:353–354) | Assign to Quality curing, or drop from FC-1 rows |
| Terminal marks | DESIGN | **AMEND** | B3:325 vs B2:143 | Family-invariant mark measurand |
| w/cm measurand | seam | **AMEND** | K2 0.85-point flip; B3:24 | Prohibition on the information-set ticket w/cm; physical excess priced |
| §6.1 modules vs crates | DESIGN | **AMEND** | B5:205, B1:266 | M1 modules in `fconc-drum` and `fconc-cylinder`; `fconc-physics` crate at M2 |
| §6.7 kernel reuse | DESIGN | **UPHOLD** | Rows 2–7; B1:292 | As written |
| §6.8 Claim and support table | DESIGN | **UPHOLD** | B6:444, E017 | As written; B7 adopts the four verbs or renames them |
| §6.9 Fermi arithmetic | HYPOTHESIS | **UPHOLD** | Row 19 | Arithmetic stands; unit per §2.6 |
| §7 falsifier (b) | FACT | **UPHOLD** | Rows 16, 20, 21 | As written |
| Gate and KAT ids | — | **AMEND** | §3.8 | GATE-PHYS-*; one KAT registry with B1 |

## 5 Decisive premises for the adjudicator (8 cheap checks)

1. **B2-RANK is unpassable for FC-1.** Read B2:398–399 (no comparator for workability/air or SCM field response) against B2:313 (≥ 11/12, unresolved rows fail). The maximum is 8/12.
2. **The families double as validators.** B2:313 says "≥ 5/6 in each member"; B2:77 says "Agreement between families reveals sensitivity to the tested choices."
3. **Clock choice flips 36 h.** Compute 24·exp(−40000/8.314·(1/308.15 − 1/296.15)) = 45.18 h against 24·(35 + 10)/(23 + 10) = 32.73 h. The boundary is B2:41's.
4. **H-B2-A includes a maturity curve.** Read B2:29. Then read the NISTIR 4819 abstract sentence "in direct contrast with the known behavior of conventional concrete mixtures".
5. **Truth-member count.** Grep "2 of 3" in B7:865, then compare B3:450 (three) with B2:13 (two).
6. **ICC moves B6's priced optimum.** Run `x7_priced_icc.py`, or evaluate (N − 2)·Φ(−m / (s·√(ρ + (1 − ρ)/3))) + N·Φ(−(m + 500)/s) at m = 693: 0.564 at ρ = 0 and 1.191 at ρ = 0.3.
7. **Season unit.** B2:268 uses a 365-day model year. B3:353 defines Pour as 30 operating days and B3:355 defines Campaign as 24 months. Then 10.634 G × 2 / 2×10⁷ = 1,063 CPU-s, which exceeds 600.
8. **There is no Event/Hour kiln desk.** Read B3:349: "No season anchors on Event or Hour … frozen vendor-APC baseline for kiln moves."

## 6 Bead updates

The four B2 beads were updated from this workspace with `br update <id> --description-file <scratch file>`. Each file holds the old description plus one line `cross_exam: X7 <disposition> <one line>`. Each was read back afterwards, and the prior lines were intact.

| Bead | Disposition | `br update` | Verified last line |
|---|---|---|---|
| `bb-hkj` (H-B2-A) | UPHOLD (AMEND grounds) | ok, first try | `cross_exam: X7 UPHOLD kill; AMEND grounds …` |
| `bb-n0v` (H-B2-B) | AMEND | ok, first try | `cross_exam: X7 AMEND families are robustness truth members …` |
| `bb-5fo` (H-B2-C) | UPHOLD | ok, first try | `cross_exam: X7 UPHOLD downgrade; decisive ground B3:349 …` |
| `bb-s45` (H-B2-D) | AMEND | ok, first try | `cross_exam: X7 AMEND downgrade stands as world …` |

There were no lock errors. Gate, design and seam dispositions (§4 rows below the four hypotheses) have no beads of their own and are recorded only here.
