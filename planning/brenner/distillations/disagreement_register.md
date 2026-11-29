# Disagreement register: Phase 6, written before the meta-synthesis

**Families:** cc (Claude: B1, B3, B6, B7, X3, X4, X7), cod (GPT/Codex: B2, B4, X1, X5), agy (Gemini: B5, X2, X6). The lead is a Claude seat.

An entry is a disagreement only where claims align, are supported and are incompatible. Each row gives its resolution and evidence.

| # | Pair | Proposition | Positions | Resolution | Status |
|---|---|---|---|---|---|
| D-01 | cc ↔ H-000 (lead framing); cod, agy concur with cc | Acceptance as a hard gate | H-000: acceptance is a gate. B3/B6 (cc): price outcomes, gate conduct. X1 (cod) and X6 (agy) concur. MOR C025 VERIFIED: a gate selects overdesign. | R-01 + A-04…A-06: gate the planned act and price the realized outcome, with the code floor as a gate and three acceptance foils. | RESOLVED, against the lead's own framing |
| D-02 | cc (B1) ↔ cod (B4) | MILP in production | B1: no production MILP. B4: restricted MILP where indivisibility binds. X2 (agy): partial resurrect. X3 (cc): kill on admissibility only. | R-02: no third-party MILP; a std-only bounded B&B with gap certificates and GATE-SOLVE-03. | RESOLVED |
| D-03 | agy (B5) ↔ cc (B3, X4) | Why 3 plants / 35 trucks | B5: Kish-optimal. X4: the cluster is the Sim unit, so Kish is irrelevant. | R-07: keep the scale for build cost; the rationale is corrected; the engine is parameterized. | RESOLVED, B5's rationale rejected and its scale kept |
| D-04 | cc (B3) ↔ cod (X1) | The live AgentBundle as the confirmation unit | B3: SURVIVE, 57× fewer calls. X1: 18.1 B tokens > 10 B cap; replay proves determinism, not robustness. | R-05: discovery pending a bounded qualification, after the rider ruling. | RESOLVED, cod upheld |
| D-05 | cc (B3) ↔ cod (X1), agy (X6) | Δ > 0.2 as an eligibility rule | B3: Ineligible. X1: Δ = 0.24 on identical offers, and the denominator can be 0. X6: RRU false-alarms on a Cournot cost cut. | R-06 + A-10: Δ is a diagnostic; RRU is direction-gated; fail-closed on anti-competitive reaction gains. | RESOLVED |
| D-06 | cod (B2) ↔ cc (B3) ↔ cc (B7) | Number of truth members | B2: 2 families. B3: 3 strength families. B7: ≥ 2 of 3. | R-08 + A-02: decision-flipping axes in a strength-2 orthogonal array. | RESOLVED |
| D-07 | lead ↔ cc, cod | Season lengths | ADJ R-03 printed the anchor clocks as lengths. | A-01: anchor and window are separate; windows from B3:353–358. | RESOLVED, lead error |
| D-08 | lead ↔ cod | The rider default in discovery | ADJ R-04 allowed RP discovery without receipts. cod: the use list covers testing and benchmarking, so default closed. | A-07: closed for all gym activities with RP involvement. | RESOLVED, lead error |
| D-09 | lead ↔ agy | `rider-free-required` size | ADJ: ≈ 24–27 k LOC. agy: the whole suite plus matdb seed-v1. | A-08: a program-level fork. | RESOLVED, lead error |
| D-10 | cc (B6) ↔ agy (X6) ↔ cc (B7) | C94 discharge: price or gate | B6: ContractOutcome. B7: ex-ante LoadPastSpecAge gate. X6: three-part prohibition. cod: a producer-set term is allowed. | R-01 + A-04: gate the planned discharge past the order's `DischargeTerm`; price exogenous late arrival. | RESOLVED |
| D-11 | agy (B5) ↔ cc (X4) | H-B5-D killed | B5: kill. X4: no cost test behind the kill. | ADJ §5 + A-11: OPEN, with a time-boxed trigger. | RESOLVED, OPEN |
| D-12 | cc (B3/B5 gates) ↔ cod (B4-04) | The M1 dispatch gate | Three different M1 gates for one claim; B4-04's point clause passes at P = 0.5. | ADJ §4: one jointly sized M1 gate on the lower confidence bound. | RESOLVED |
| D-13 | value: owner ↔ any | Reaction-dependent price gains | The detector also flags lawful price-war avoidance. | Not resolvable by evidence. OPEN-FENCE-01 goes to the owner/counsel; the default fails closed (A-10). | OPEN (value) |
| D-14 | value: owner | The rider's scope over gym workflows | — | OPEN-RIDER-FC (Week 1). | OPEN (authority) |

**Cross-family pairs covered:** cc↔cod (D-02, D-04, D-06, D-12), cc↔agy (D-03, D-05, D-11), cod↔agy (D-05, D-10). The count of 14 is at least 3 = C(3,2).

**Model-family pattern.**
- cod attacks were strongest on statistics and token budgets (D-04, D-12) and on licence wording (D-08).
- agy was strongest on id hygiene and fail-closed defaults (D-09, A-09, A-10).
- cc was strongest on cross-pass arithmetic and on correcting its own passes (D-03, D-07; its D1 self-corrected B3:162).
- Three of the lead's own rulings were corrected (D-07, D-08, D-09). This is the reason the register precedes synthesis.
