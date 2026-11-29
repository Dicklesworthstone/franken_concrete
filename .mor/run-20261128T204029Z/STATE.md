# STATE: run 20261128T204029Z

## Normalization (phase: normalized), 2026-11-28

**Ledger.** `/Users/jemanuel/projects/franken_concrete/MOR_CLAIMS.jsonl`
- 105 lines, sha256 `1e8fe2b700170de4578a9f231f9c93bd6df27a42be89bcb3f1945ea20b120a3f`.
- Byte-identical copy of `.mor/run-20261128T204029Z/MOR_CLAIMS.next.jsonl`, which is kept.

**Inputs.** Four raw outputs, all `RESULT_STATUS: MATERIAL_INCREMENT`, with 80 provisional ids: P00 40, P01 13, P02 15, P03 12. Every provisional id appears in some record's `source_claim_ids`.

**Ordering rule.** Records are sorted by primary provisional id (P00-C01 … P03-C12), then by split sequence, and numbered C001–C105. A merged record sits at its earliest source.

**Counts.**
- By status: AUDIT_PENDING 105.
  - There are no preliminary DUPLICATE, NON_MATERIAL or SUPERSEDED records, because duplicates were merged into one record that keeps every source id.
  - No audit status was assigned.
- By type: deductive 45, observation 27, design_option 14, question 13, recommendation 4, value 1, causal 1.
- By novelty: NOVEL 42, ELABORATED_KNOWN 42, CONFIRMED_KNOWN 20, UNASSESSED 1 (C073; the reason is in its note).
- By primary pass: P00 54, P01 15, P02 18, P03 18.

**Fields added beyond §4.**
- `source_assignment_ids`.
- `unindexed_evidence_refs`, holding path:line anchors, repro scripts and fetches not yet in MOR_CASE.
- `resolution_contract`, holding the §8 elements for each type.
- `normalization_note`.

### Merges (17)

No merge raises confidence. Where sources share a model or input, `independence_groups` records it.

**Cross-pass (8):**
- **C023, acceptance Monte Carlo outputs.** Sources: P00-C19, P01-C03, P02-C04, P02-C13, P03-C01. These are separate implementations of one i.i.d.-normal model, so their agreement checks the code, not the model.
- **C024, zero- or low-consequence scoring rewards under-design.** Sources: P00-C19, P01-C03 (the C_fail ≤ $20k result), P03-C02 (direction only).
- **C025, acceptance as a hard gate selects overdesign.** Sources: P00-C19, P02-C04, P03-C01. Magnitudes are reported per source.
- **C027, the C_fail and strength-SD prior question.** Sources: P00-C20 and P01-C13 item (2).
- **C028, issuer lane infeasible.** Sources: P00-C21 and P02-C14. P02 recomputed from R6-derived inputs, which is not an independent data source.
- **C075, R2 is ambiguous on how acceptance is classified.** Sources: P02-C04 and P03-C01.
- **C086, requirement on the decision against sealed truth, plus NC-CON-1.** Sources: P02-C04, P02-C15 G3, P03-C01, P03-C12.
- **C101, sealed quality-exposure term.** Sources: P02-C13 (sim scoring rule), P03-C02 (rule B), P03-C12 (DET row, N1, N10).

**Within-pass (9):**
- C034: twin measured layer, from the inferences of P00-C23, C24 and C25.
- C053: P00-C39, plus the inference of P00-C26.
- C087: P02-C15 G4–G8, plus the action parts of P02-C07, C09, C10 and C13.
- C095: P03-C07 plus its N8 row.
- C097: P03-C08 plus N9a–d.
- C102, C103, C104, C105: P03-C03, C04, C05 and C06, each merged with its P03-C12 rows.

### Splits (bundles made atomic)

| Source | Records |
|---|---|
| P00-C02 | C002 (observation), C003 (question) |
| P00-C11 | C012, C013 |
| P00-C14 | C016, C017 |
| P00-C16 | C019, C020 |
| P00-C19 | C023 (observation), C024, C025 |
| P00-C20 | C026, C027 |
| P00-C21 | C028, C029 |
| P00-C27 | C036, C037 |
| P00-C29 | C039, C040, C041 |
| P00-C31 | C043, C044 |
| P00-C32 | C045, C046 |
| P01-C08 | C062, C063 |
| P01-C13 | C068, C069; item (2) went to C027 |
| P02-C02 | C071 (power), C072 (frozen policy), C073 (sim lag) |
| P02-C15 | C085, C086, C087 |
| P03-C02 | C088 (lag), C089 (rule B), and into C024 and C101 |
| P03-C06 | C093, C094 (owner/counsel question), C105 |
| P03-C08 | C096 (observation), C097 |
| P03-C12 | C086, C095, C097, C101–C105 |

### Narrowings (no claim was strengthened)

- **C073:** narrowed to "the lag costs no wall-clock time in sim". Whether lagged outcomes enter the score is explicitly out of scope.
- **C100:** P03's "thirteen need no new mechanism" is restated as 11 unconditional rows plus 2 that hold only under a continuation-based mark, as P03's own table states.
- **C025:** materiality carries P03's "$8/yd³ lever" together with P01's narrower controllable share (C057).
- **C098:** stays a causal claim labelled HYPOTHESIS, as its author labelled it, with status AUDIT_PENDING.
- **C029:** flagged because the E327 figures it uses are disputed by C077.

### Tensions for audit and conflict detection (unresolved)

- C073 (sim lag costs nothing) against C088 (FC-1 cash-only lag rewards under-design) and against C030.
- C071 (sim power is set by paired ρ_p under CRN) against C030's choice of raw within-day ICC as the pilot measurand.
- C077 (corrects R6's n_eff in E327) against C028 and C029, which use E327.
- C065 against case row E356. C065 says R2:661's $0.83M uses DR:81's 1,200 yd³/day, not the 640k yd³ network.
- C058 against C084(c). They partly overlap and are kept separate because the mechanisms differ.
- C086 and C101: P02 charges realized breaks at contract cost, while P03 posts the expected consequence at delivery. These are two alternatives for the consequence side.
- C035: MOR_CASE Known Limitations says four DR facts are contradicted, but the Part C notes list five. C035 follows Part C.

### Most decision-relevant (material) ids

- **Gym acceptance semantics (loss 1):** C025, C024, C088, C089, C086, C101, C026, C027, C084.
- **Honest-scoring feasibility:** C071, C072, C079, C077, C078, C082, C083, C028, C029, C087.
- **Gym integrity:** C022, C090, C093, C094, C091, C092, C097.
- **Value thesis and wedge:** C056, C057, C058, C061, C066, C067.
- **Owner, licence and build order:** C002, C003, C005–C007, C052, C048, C049–C051, C038, C054, C018, C034.

### Evidence gaps for the lead (index before audit)

- **C016 has empty `evidence_refs` on purpose.** Its sources, frankensim `AGENTS.md:235-265` and `docs/MATERIAL_DATA_EXPANSION_PLAN.md:310, 365` at `09fa00f3`, are new and not in MOR_CASE. This causes the validator's single warning.
- **78 records carry `unindexed_evidence_refs`.** The main new anchors to index:
  - the assembled aggregates plan, which postdates E096 (C039–C042);
  - frankensim AGENTS.md (C016–C018);
  - P01's EIA fetches, QCR Table 27 (sha256 `e8b23745…f736`) and EPM Table 5.6.A (C055, C059);
  - the R2 §9, R4 §5 and forestry §27 line anchors used by P02 and P03 (C075, C088–C105);
  - the `repro/` scripts.
- **C023:** P00's `mc_accept.py` is in a volatile session scratchpad. The durable reproductions are `repro/P02/acceptance_mc.py` and `repro/P03/t1_acceptance_gate.py`.
- **C098 and C099:** they cite E003 (the DR file) and E008 (the digest listing) only to identify the documents. The line content they rely on is unindexed.

### Validator status

- **Command as specified** (`--phase normalized`): 105 errors, 1 warning.
  - Every error comes from parsing MOR_CASE.md: one "Evidence Index contains no E### definitions" plus 104 "unresolved evidence refs", one for each record that has refs.
  - Cause: `validate_case` resets the evidence scope at every heading. MOR_CASE keeps its rows under `###` sub-headings inside `## Evidence Index`, so the validator sees 0 ids.
  - This is outside the normalizer's remit, so neither MOR_CASE.md nor the validator was edited.
- **Scratch diagnostic** (validator unchanged except that the scope resets only at headings of level ≤ 2, counting table rows only): 359 E-ids parsed; the ledger has 0 errors and 1 warning (C016).
  - If list items are also accepted, as the validator's own regex does, MOR_CASE.md:583 ("- E297 uses the header's OWNER kind…", a Part C note) registers as a duplicate E297.
- **Cheapest fixes for the lead or case owner:**
  - flatten the sub-headings, or make the validator reset only at level ≤ 2;
  - reword MOR_CASE.md:583 so the line does not start with "- E297".
- **Author/auditor collisions:** multi-pass records join `assignment_id` and `author_role` with "+", and the validator's collision check compares only that joined string. The lead must make sure each auditor is none of the record's `source_assignment_ids`.

### Proposed audit batches (one auditor each; all 105 ids covered once)

**A. Acceptance, mix and value levers (29).** C023 C024 C025 C026 C027 C051 C055 C056 C057 C058 C059 C060 C061 C062 C063 C064 C065 C066 C067 C068 C069 C073 C075 C084 C086 C088 C089 C095 C101.

Skills needed:
- Statistics re-runs with `python3 -I`: repro/P02 `acceptance_mc.py` and `promotion_overdesign.py`, repro/P03 `t1` and `t2`, repro/P01 `overdesign_breakeven.py` and `value_levers.py`.
- Check the ACI 318/301 rules against E241–E248.
- Read R2 §9 and forestry FP:5586–5596, 5824–5832, 5869–5883 and 6275.
- Re-fetch the EIA pages (C059).
- Re-read DR (C064, C065).

**B. Scoring power, real lanes and the public-data twin (27).** C028 C029 C030 C031 C032 C033 C034 C035 C036 C037 C049 C050 C053 C070 C071 C072 C074 C076 C077 C078 C079 C080 C081 C082 C083 C085 C087.

Skills needed:
- Power and statistics re-runs: repro/P02 `power_tables.py`, `eproc_iut_check.py`, `mis_rho.py` and `ppi_statcan_rho.py`. Pass R6 sample paths as arguments; they are untrusted data.
- Check the ρ_d identity derivation.
- Read R6 §5 and AGG-R1 §3.9–3.10.
- Re-run the case's `repro/mor_c` sample parsers.
- Re-fetch the external sources behind C031–C036.

**C. Gym integrity, exploits, rider and antitrust (23).** C005 C006 C007 C014 C021 C022 C045 C046 C052 C090 C091 C092 C093 C094 C096 C097 C098 C099 C100 C102 C103 C104 C105.

Skills needed:
- Adversarial toy re-runs of repro/P03 T3–T5.
- Code locator checks at the then-current franken_mining HEAD (`git show HEAD:` on seal.rs and harness.rs).
- Read R2 §9 (R2:665–783) and R4 §5 (R4:971–1056) to confirm the cited lines and the PX-CON collision.
- Legal-text reading of LICENSE:24-27.
- Primary-source re-fetch for E357–E360.

**D. Substrate, interfaces, owner questions and build order (26).** C001 C002 C003 C004 C008 C009 C010 C011 C012 C013 C015 C016 C017 C018 C019 C020 C038 C039 C040 C041 C042 C043 C044 C047 C048 C054.

Skills needed:
- Code locator checks at sibling commits: frankensim `09fa00f3` and HEAD, the matdb compiler, FA, asupersync.
- Re-run the closure and `cargo metadata` checks (repro/mor_c).
- Grep the aggregates plan (C039).
- Re-grep ~/projects for OT protocol code.
- Check that the owner questions are posed correctly (C001–C004, C038, C042, C048).

## 19:10 lead: final snapshot
- The synthesizer subagent died (429) after writing the report (46 KB) and repro/SYN. The lead copied MOR_CASE.md, MOR_CLAIMS.jsonl and the report into final/.
- validate --phase final: 0 errors, 1 warning (C016 no E-refs; its sources are new and unindexed).
- Genuine conflicts: none survive alignment (see report Method Note). Tail hypotheses kept: H001 (C101), H002 (C102), H003 (C105). S001 is NEEDS_AUDIT.
