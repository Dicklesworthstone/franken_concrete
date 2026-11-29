# FIX_P3B_P3C: fixer disposition for P3B (§18–§21) and P3C (§22–§26), fresh-eyes v1.1, 2026-11-29

Only `plan_parts/P3B.md` and `plan_parts/P3C.md` were edited. Line numbers are after the fixes.

Recompute inputs (all with `python3 -I`, stdlib only):
- FE3-06 used w/cm(m) = (150 + 1040/(1+m)·(m − 0.01))/400. It reproduces 0.45000 at 4% and 0.49764 at 6%. The
  exact solve is m = (188 − 150 + 10.4)/(1040 − 38) = 0.048303, and w/cm(0.0485) = 0.470470.
- FE3-08 used a Monte Carlo of 4×10⁵ series of 30 i.i.d. normal tests, s = 512, with SE ≤ 0.0008. A failure is one
  test below f′c − 500, or a running average of 3 below f′c. The script is
  `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-concrete/17817593-6063-4605-b28f-cb6731c9abcf/scratchpad/fx/fail30.py`.
  - At 692.96 psi: 0.3388; bias 100/200/300 gives 0.5297/0.7305/0.8873; AR(1) φ 0.3/0.5 gives 0.4242/0.4684.
  - At 686.08 psi: 0.3502; bias gives 0.5439/0.7431/0.8958; AR(1) gives 0.4364/0.4790.
  - The source (P02-SB-scoring-power.md:47) used 20,000 trials per cell, an SE of about 0.34 points.
- FE3-07: 0.196 × 79.2/25 = 0.6209 and 0.879 × 79.2/25 = 2.7847. At $80 the values are 0.6272 and 2.8128. C063's
  claim record states "$0, $25 or $80/t … $0.627–2.813M".
- FE3-12: 34,553 − 1.96 × 16,500/√80 = 30,937.28. Re-running the seeded `repro/P03/t4_election_crn.py` logic
  gives mean 34,553.487, SD 16,500.254, z 1.959964 and LB 30,937.78, which prints as $30,938.

| Id | Verdict | What changed (file:line; new ids) | Reason |
|---|---|---|---|
| FE3-01 (L-04) | FIXED | P3B:1141–1147, §20.1, now names two code homes. `fconc-core::acceptance` (M0; IR-09, IR-12) holds FcrBasis, CriterionResult, QualityTrigger, the toy AcceptanceProtocol and the obligation-graph algebra. `fconc-world::quality` (M1) → `fconc-quality` (M2) holds the sealed parts. The P3B:1613–1616 §20.10 header comment assigns each type to its home. P3B:1743 places GATE-QC-LB-01's M0 leg in `fconc-core::acceptance`. No new ids | Confirmed: P3B had 0 hits for `fconc-core::acceptance`, while its M0 gates consumed M1-crate types, contrary to IR-12 and spine §S8:368 |
| FE3-02 (L-05) | FIXED | P3B:1748–1753 stages GATE-QC-PROT-01 as "M0 toy; M1 season fuzz". At M0 the season end is a parameter of the toy protocol algebra in `fconc-core::acceptance` (ToyFixture, IR-21). At M1 the `fconc-gym::{season, runout}` leg runs FX-QC-AGE-01 and the 10³ fuzzed dates. The register row (P3B:2290) is updated. No new ids | Confirmed: the M0 gate needed `fconc-gym`, which exists only from M1 (spine §S8:374) |
| FE3-03 (L-03) | FIXED | P3C:1676–1691, §26.1, has two homes. `fconc-gym::company` (M1 → `fconc-company` M4) holds DecisionCard, the PlanOfRecord graph and `requalify_cone`, ValueReport and ValuationRef, the R4 pack P1–P24, and CAP-COMPANY's liquidity, financing and option fixtures. Its maturity is ToyFixture at M1–M2, IndependentVerifier at M3 and AdmittedProduction at M4. `fconc-capital` and `fconc-company` (M4) keep the Network-scale desks, and the projection stays in `fconc-ledger::journal`. Supporting edits: §26.4 header P3C:1878–1880; §25.1 P3C:1205; §25.4 header P3C:1401; GATE-CAP-04 P3C:2000; GATE-CAP-07 P3C:2021; GATE-CAP-08 P3C:2025. P3B:1808 (KILL-QUAL-1 fallback) cites the M1 home. No new ids | Confirmed: GATE-CAP-04/06 toy legs (M2), -07 (M2), -08 (M3) and GATE-BOOKS-KAT-01 (M1) had only M4 homes. ValuationRef also had to sit pre-M4, because P3A's ScmInvestment cites it |
| FE3-05 | FIXED | P3B:1304–1307: PC-GYM-4 now cites P4 §27.10's provisional cell (C $300k, b 500, s 700, heavy low tail; levels fixed by GATE-QC-RECOMP-01). $4.59M is kept only as B6 T1c's recompute item | Confirmed against P4:531–533 |
| FE3-06 | FIXED | P3B:48–50: "m = 4.83% (4.8303%), a 0.83-point moisture error". The VERIFIED tag is dropped and the line is labelled DERIVATION. P3B:1199 now reads "0.83 moisture points" | Confirmed: m@0.47 = 0.048303, w/cm(4.85%) = 0.47047. No reading gives 4.85% |
| FE3-07 | FIXED | P3C:863 now prints "$0.621–2.785M/yr (C063 rounds to $80/t: $0.627–2.813M)" | Confirmed: the printed values are the $80/t figures, and C063's own record uses $80/t. The fix keeps the C063 anchor accurate and makes the stated 79.20 price compute |
| FE3-08 | FIXED | P3B:1321–1325: the lab-bias row is labelled at f′c + 1.34s (686.08 psi) as 35% → 55/74/90%, and the governing 692.96-psi margin is added as 34% → 53/73/89%. P3B:1344–1346: the AR(1) row is labelled at 1.34s, its 35.8% baseline is explained as 20k-trial noise, and the governing point gives 42/47%. P3B:1502–1504 states the probability anchor's margin. P3B:1769 adds GATE-QC-RECOMP-01 scope item (9) | Confirmed: see the Monte Carlo above. 35.8% sits 2.4 SE from 35.0% at 20k trials; the AR(1) 43.8/47.9 match the 1.34s point |
| FE3-09 (L-20) | FIXED | P3C:528–531: a §22.9 bullet states FOIL-MKT-GOUGE is `DominatedUnderFixture` and maps a reaction-attributed gain through FenceEligibility (RestrictivePair Block 707; one-sided or Indeterminate Hold 713). **No register row added** (P4 owns it, per L-20) | Confirmed: P3C stated no class |
| FE3-10 | FIXED | P3B:765–766: FOIL-DSP-NULL and FOIL-DSP-UTIL are `DominatedUnderFixture` and lose on their registered fixtures under their proved assumptions (P4 §27.13) | Confirmed: "must fail" was the retired untyped wording, and P4:717–718 and :2141–2142 type them Dominated |
| FE3-11 | FIXED (P3B preamble only) | P3B:1–11: each SPINE-CONFLICT note is marked resolved (IR-02, IR-03, spine §S10 as amended). Note (3) quotes the current §S10 row. The f′cr-floor residue in spine §S10's 101–119 row is flagged for the lead | Confirmed: all three were resolved, and note (3) misquoted the spine. The assembler still strips the preamble because the marker is kept |
| FE3-12 | PARTIAL | P3C:1302–1303: the printed equation now evaluates to $30,937, and the line notes that the seeded script's unrounded mean and SD give $30,938. P3C:1538 (GATE-BOOKS-ELECT-01) keeps "LB $30,938", the fixture's own output | The finding is right for the printed equation (30,937.28). The gate cites the seeded fixture, whose unrounded LB is 30,937.78 → $30,938 (also C091), so changing it would have introduced an error |
| FE3-14 | FIXED | P3B:1313–1314: the forbidden half is named FOIL-ACC-SREC, a `ForbiddenMechanism`, with the L2 mismatch 612 (P4 §27.10) and refusals 106, 117 and 864. The preamble (P3B:7–8) names it too | Confirmed: the id was never used in P3B, and P4:512 and :715 and the spine:125 use it |
| FE3-16 | FIXED | P3B:857–860: remaining = limit(term) − elapsed(term.clock, now) − charged_latency, per limit kind (minutes; revolutions, with latency charged as predicted revolutions). The clock is the term's anchor, by default first contact (K-5). GATE-RMX-PERISH-01 (P3B:1080–1083; register P3B:2210) now covers a default-clock minutes term, a source-pinned anchor and a revolution-only term | Confirmed: the formula hard-coded batch_time and minutes, against the DischargeTerm definition (P3B:726–727) |
| FE4-24 | FIXED | P3B:1423 reads "signed at autonomy rung L1, where a named human signs (P4 §28.4 rungs; §28.5 class table; IR-10)". P3B:1447–1448 reads "autonomy rung L1, a named human signs" | Confirmed: P4:1256 retires T0–T4 |
| FE4-25 | FIXED | Same edit as FE3-05 (P3B:1304–1307) | Duplicate of FE3-05 |
| FE4-14 (P3C mirror) | FIXED | P3C:1816–1821 (ADR-CAP-08): the run-out doubles while the contrast's bound with PV_res at PV_res_lo and its bound with PV_res at PV_res_hi straddle the threshold (`min_effect`, or −η for NI). The residual interval alone is irrelevant, and the final test uses the PV_res_lo side. P3C:2010–2013 (GATE-CAP-06 / FX-CAP-RUNOUT-01) restates this. Registers updated: GATE-CAP-06 (P3C:2417), FX-CAP-RUNOUT-01 (P3C:2428) | Confirmed: P3C mirrored the overlap-of-interval rule |
| L-16 | FIXED | P3B:1657–1659: INV-QUAL-2 now says any agent-reachable caller sees after-close per-family aggregates only (P4 §27.9, 608; G-POST-1), and per-exposure detail is `qual:admin`, never MCP (P4 §27.21). The register row (P3B:2261) is updated | A cross-reference was needed so that INV-QUAL-2 reads the same as the L-16 rule P4 now states |
| L-24 | FIXED | P3B:1090–1092: KILL-RMX-LEAK is tenant-conditional. It is recorded `NotRun{no_tenant}` until a tenant export exists, fires nothing and is not a milestone exit. The register row (P3B:2220) is updated | Per the ruling |

Checks:
- `assemble.py --out …/fx_p3bp3c_plan.md --stats` gives 16,217 lines.
- `xref.py` reports 0 undefined REF codes, the same 7 dangling § refs as the baseline, and 0 prose lines over 118.
- Undefined ids: compared with the pre-edit baseline, the only new one is KILL-GYM-CTRL, which is in P4 and mid-edit
  by that fixer. None comes from P3B or P3C.
- `registers.py report` shows 0 cross-part collisions.
- No new ids were minted, and no licence-rider or model-family gate was touched.

## Cross-part requests

1. **Lead, spine §S8 (L-03).** Add the module `company` to `fconc-gym` (M1, → `fconc-company` M4) in the crate atlas.
   P3C §26.1 now names it as the home of DecisionCard, the PlanOfRecord graph, ValueReport and ValuationRef, R4
   P1–P24 and CAP-COMPANY's fixtures. Align WP-21 and WP-32 (P7:175 still says `fconc-capital`/`fconc-company`
   M1–M4).
2. **Lead, spine §S10 (FE3-11 residue).** Drop "f′cr floor" from the 101–119 row (PLAN_SPINE.md:414). IR-02 puts
   131 in 120–159.
3. **Lead, §41 / P7 (L-05).** GATE-QC-PROT-01 is now "M0 toy; M1 season fuzz". The M0 exit keeps its toy leg; the
   10³-date fuzz and FX-QC-AGE-01 on a real season are M1.
4. **P5A, §31.4 atlas row (L-03).** List `fconc-gym::company` (M1 → `fconc-company` M4) beside the M4 rows at
   P5A:611.
5. **P4 (FE4-14 primary, L-20).** P4:637–641 must state the same run-out trigger that P3C now mirrors: the bounds
   at PV_res_lo and PV_res_hi on opposite sides of the threshold, with the final test on the PV_res_lo side. P4's
   FOIL-MKT-GOUGE register row (P4:2144) should match P3C §22.9's class statement (FenceEligibility mapping, not
   "Forbidden (707)"). That is FE3-04, the P4 fixer's.
6. **P4 (L-16).** P3B INV-QUAL-2 now cites P4 §27.21 for the `qual:admin` per-exposure verb. P4 must list that verb
   there.
7. **Lead, the C063 row in the claims appendix (FE3-07).** C063 computes at $80/t. If the plan keeps "CAD 110 × 0.72
   = USD 79.20/t" as the price, the appendix should note the rounding.
8. **P4 §28.4/§28.5 (FE4-24, informational).** P4:1256 says the `OtLevel` reach levels are "of §28.5", while IR-10
   puts `OtLevel` in §28.7. P3B now cites §28.4 for rungs and §28.5 for the class table.
