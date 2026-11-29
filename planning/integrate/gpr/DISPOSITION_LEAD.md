# DISPOSITION_LEAD — GPR integration by the lead (P01, spine, P6, P7, App B/D/G/H, tools)

- **Lead.** The integrating agent (Claude Opus 5.5), 2026-11-29.
- **Brief.** `planning/plan_parts/MO-REVISE-GPR.md`, row "Lead".
- **Review.** `planning/research/GPR_FRANKEN_CONCRETE_DEEP_REVIEW.md`, a copy of the GPT Pro review in
  `~/Downloads/FRANKEN_CONCRETE_DEEP_REVIEW_AND_PROPOSED_REVISIONS.md`.
- **Writers' records.** Each part writer kept one: `DISPOSITION_{P2,P3A,P3B,P3C,P4,P5A,P5B}.md`. They hold 137
  AGREE rows and no DISAGREE or PARTIAL rows.
- **Files the lead changed.** `plan_parts/P01_lead.md`, `PLAN_SPINE.md`, `plan_parts/P6_lead.md`,
  `plan_parts/P7_lead.md`, `plan_parts/APP_{B,D,G,H}_lead.md` and `tools/integrate/xref.py`.
- **One edit inside a writer part.** A final sweep of the assembled plan found one stale number: P4 §27's
  baseline note still cited the unrounded 58,667-lb fixture. The lead changed it to 58,500 lb (GPR D12).
- **Edit method.** Each edit was made by a replacement script that asserts exactly one match.
- **Owner rulings applied:**
  - IR-13: the franken suite is the owner's own, and its rider gates nothing;
  - IR-11: Real is closed and Shadow is open;
  - dispatch stays at L1 or below in this program.

## Findings owned by the lead

| Finding | Verdict | What changed (§ and ids) | Lead's view |
|---|---|---|---|
| R02 product roadmap | AGREE | IR-24 (P01 §0.6): `ReleaseContract`, four separate statuses, and the read → prepare → propose → approved → supervised → qualified ladder. Specified in P4 §28.4–§28.5. P01 §5.4 lists the capabilities with their release contracts | Agree fully. Without this, a failed forecast-superiority test would have taken unrelated reconciliation down with it |
| R08 (§0.3 wording) | AGREE | OPEN-FENCE-01's §0.3 row now cites the single sign-pattern diagnostic (`RestrictivePair` → 707; one-sided or `Indeterminate` → 713). The diagnostic and the eligibility policy are P3C §22 ADR-FENCE-03/04 | Agree fully. The plan was internally inconsistent: one place used AND and another used OR |
| R15 executable specification | AGREE | IR-22. P6 §36.2 rule 10, GATE-SPEC-EXEC-01 and FX-SPEC-MUT-01 (M0). Generated docs in WP-26 and BD-060 | Agree, with a cost: the registry generator is real M0 infrastructure (RISK-17) |
| R16 review capsule | AGREE | P6 §36.5, FMT-CAPSULE-1, GATE-CAPSULE-01 (M0). The writers' recompute scripts are copied to `integrate/gpr/scripts/` (see below) | Agree fully, and it is cheap. Every GPR number in App D now reproduces from `scripts/lead/app_d_check.py` |
| R18 failure dispositions | AGREE | IR-21. P6 §36.4 (`FailureClass`, maturity levels, the kill disposition table) and §36.2 rule 9 (evidence clocks). In §41, kill lines per milestone, KILL-DATA-GHGRP and KILL-FENCE-2 as event-triggered, KILL-FCST-1 moved to M3/M4, and the IR-21 exit wording on every exit bead | Agree. It does add five fields to each of 61 kills |
| A12 licence rider | SUPERSEDED (not adopted) | Superseded by IR-13 (owner, 2026-11-28). The owner is the licensor and has ruled that the rider places no condition on this program. No `SoftwareLicenseDisposition` gate is added. `AgentProvenance` is stamped and read by no admission path (§30.7) | The review was right about the rider's text, but the owner's ruling makes its point moot here. A licence gate would contradict IR-13 |
| A13 satisfiable milestones | AGREE | §41 intro. GATE-MS-DAG-01 and FX-MS-DAG-01 are registered in P7. The M0 sealer covers admission, keys, commitments and the transcript only. The M0 ledger rebuilds in memory in `fconc-verify`. M1 matdb parity runs through the oracle adapter. P5A's GATE-ATLAS-DAG-01 checks the crate atlas | Agree fully. The three edges really were unsatisfiable |
| A21 one typed registry | AGREE | IR-22, PM-CON-08, and the generated §37/§38/App H/App I tables (unchanged mechanism, now with CAP, FX and PC ids checked by `xref.py`) | Agree |
| A22 kills as typed quarantine | AGREE | IR-21; P6 §36.4. GATE-KILL-COHERENCE-01 fires each kill in turn and checks that the advertised product stays coherent | Agree |
| EM-28 inconclusive is not falsified | AGREE | IR-21's `FailureClass::InsufficientEvidence` default; P6 §36.4; KILL-FCST-1 rewording in §41.2 and App D.2 | Agree fully |
| EM-30 autonomy criterion | AGREE (P4 wrote §28) | IR-24 row; CC-1 becomes one ladder input; GATE-LADDER-01 at M2, Sim only | Agree on the criterion. In this program the ladder stays documentation above L1 |
| D09, D10, D11, D12, D15, D16, EM-12, EM-24, EM-26, R13 (App D side) | AGREE | App D.1–D.4 revised; D.7–D.11 added | Every number re-derived (see below) |
| Part V capabilities | AGREE | IR-25; P01 §5.4 (eight CAP-*), §5.5 flagship (FX-FLAGSHIP-01, GATE-FLAGSHIP-01, KILL-FLAGSHIP-1), §3.7 Journey F; WP-29…WP-33; BD-073…BD-083 | Agree with the direction, but this is the largest growth in scope. Each capability is Sim-first, gated and killable |
| Part VI packages | AGREE | P01 §5.6 (the dependency order); WP-25…WP-28 are Packages 1–4, and Package 5 is WP-29…WP-33 | Agree |
| Part VII numerical table | AGREE | Every row is reproduced in App D (map in App D's intro) | Agree: all 18 rows re-derive |
| Survival list (Part VII) | AGREE | Kept: first-print archive, bitemporal status, typed bases, competent baselines, frozen confirmation. IRS Notice 2026-50 pinned (GATE-REG-06). The March 10, 2027 GHGRP date is a filing deadline, never a retirement clock (KILL-DATA-GHGRP is event-triggered) | Agree |

## Cross-part settlements (IR-26)

| Rule | Settlement |
|---|---|
| L1 | Each FMT-ENV-1 field lives in one place |
| L2 | There is one FA matrix, FMT-FACAP-1, with GATE-FA-CAP-01 |
| L3 | Capacity refusals: 166, 171 and 162 are canonical; 174 is retired; 811 and 815 are withdrawn |
| L4 | `RegulatoryObligation` |
| L5 | P3C §22.4 Firmness and Reservation are canonical |
| L6 | P4 §27.13 is the typed control register. App H.4 now maps old ids only and points there |
| L7 | CO₂ origin gains `RawOrganic` |
| L8 | GHGRP RY2023's 65,269,611 t is t CO₂ |
| L9 | One reconcile verb |
| L10 | AGENTS.md is not edited; the DSR policy is ADR-SUB-13 |

## Milestones, work packages and beads (P7)

- **§41.** It lists 215 of 217 registered gates and all 61 registered kills.
  - The 2 left out are deliberate: GATE-ID-ER-01 is tenant-conditional, and GATE-PROMOTE-CONFIG applies only to a
    real pilot (IR-11).
  - The checker reports 3 milestone "mismatches", all of them staged gates whose stages are named in §41:
    - GATE-FENCE-01: ingest rows at M1, detector rows at M3;
    - GATE-OT-01: scans at M0, positive cases at M1;
    - GATE-TWIN-LANE-01: defined as M2–M4 and listed at M3.
  - GATE-KILN-SB-01 moved to M3, matching its owning section (App B row 7 updated).
- **§42.** WP-25…WP-33 were added. WP-11 was reworded: exposures and typed controls replace "ConsequencePosting,
  foils".
- **§43.** BD-054…BD-083 were added. BD-010, BD-017, BD-025, BD-026, BD-033, BD-036, BD-045, BD-049, BD-050 and
  BD-052 were revised.
- **New risk.** RISK-17 (P6) records the cost of this revision. M0 went from 26 to 58 exit gates, and the
  assembled plan from 9,394 to 16,065 lines (final, sha256 prefix recorded in STATE.md).

## Verification

- **Assembly.** `python3 -I tools/integrate/assemble.py --stats` → 16,065 lines.
- **Cross-references.** `python3 -I tools/integrate/xref.py ../COMPREHENSIVE_PLAN_FOR_FRANKEN_CONCRETE.md`:
  - 0 undefined FCONC-REF codes and 0 prose lines over 118 columns.
  - 7 dangling § hits, all external citations: 49 CFR §395, IRC §45/§45Q, IRC §613, the B2 pass's §6.x, and the BABA
    statute IIJA §70917(c).
  - 49 "undefined" ids, all provenance names of adopted ids (B-pass ids, "adopts GATE-CONC-KAT-01", "IW's
    FOIL-DEFER", "R4 INV-FCONC-ACCT-1"), which App G allows.
  - Against the pre-GPR parts, the revision introduced 0 new undefined ids.
- **xref.py changes:**
  - CAP, FX and PC were added to the checked families. All 330 cited CAP/FX/PC ids resolve.
  - It now resolves KAT-n as KAT-FSIM-n (1–21), and the ranges PX-CON-01…24, PX-ACC-01…25 and KAT-CON-00…28.
  - Indented table rows are no longer measured as prose.
- **Milestone check.** `ms_check.py` (scratchpad; it compares registered gates with §41) gives the result above.
- **Capsule.** `integrate/gpr/scripts/` holds copies of every writer's recompute script, plus `lead/app_d_check.py`.
  - All eight numeric scripts run under `python3 -I` with exit status 0.
  - Each printed value matches the number written in the plan: 181.8182 vs 190.9091, 1.4867%, 598, 7.72 / 10.63 yd³,
    0.1354094 vs 0.1151151 yd³, Θ = 24 / 8 / 3.218876, 95.3873% / 82.1465%, 1.3430899, 8.7958% and 422.65–655.21
    psi.

## Process disclosures

- **A writer broke the brief.** P5A ran read-only `git log` and `git rev-parse` in sibling checkouts. Its brief
  forbids reading sibling checkouts. The output was discarded, nothing was written, and the break is disclosed in
  DISPOSITION_P5A.
- **Writer scripts are copies.** The scripts in `integrate/gpr/scripts/` were copied from the session scratchpad.
  Nothing was moved or deleted.
