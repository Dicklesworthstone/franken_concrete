## Appendix A. Brenner register

The design investigation ran as session `RS-20261128-how-should-frankenconcrete-be`. Its workspace is `planning/brenner/`, which has its own git repository and beads, and the question of record is Q-001 (bead `bb-d8v`). Each pass merged Phases 3–4: propose, run a refuter-first test, then self-attack. A pane from a different model family then cross-examined each pass.

### A.1 Question of record and its master hypothesis

- **Q-001.** "How should FrankenConcrete be architected, and in what order built", so that it is both (a) a bottom-up, evidence-honest simulation of the US cement and concrete system and (b) a gym in which AI agents manage cement and concrete assets and whole companies end to end, "with performance measured without being gamed"? `intake/question_of_record.md` holds the full statement, the paradox and the falsifiers.
- **H-000** (bead `bb-fpm`) is the paradox and its hidden mechanism (§1.2–§1.3). The adjudication **amended it and did not kill it**, and its effect is restated here from ADJ §9:
  - Sealed truth is a product of registered decision-flipping axes.
  - The act is gated and the outcome is priced, with the expected consequence posted at the causing act.
  - The agent authors frozen artifacts. An OS-separated sealer scores them, and reality sees only ratified ConfigArtifacts that carry DistillationReceipts.
  - Real-lane evidence starts with a registered Day-1 public tape whose n_eff values are intervals.
- **Falsifier (3)** has been restated on interval lower bounds. **It is not yet decided:** GATE-DATA-RHO-01 at M0 decides it, and the plan's response is BET-3 and KILL-FCST-1.

### A.2 Passes and cross-examinations

| Pass | Topic | Author pane (family) | Cross-exam (pane, family) | Outcome after ADJ | Plan sections |
|---|---|---|---|---|---|
| B1 | Substrate, consumption, FrankenSim/matdb, the aggregates seam | cc_1 (Claude) | X2 (agy_1, Gemini) | Amended. Main moves to stable 1.95 with `default-features = false`; solver posture per R-02 | §30–§32, §35 |
| B2 | Physical state and fidelity ladder | cod_1 (GPT) | X7 (cc_1, Claude) | Amended. Two families become a strength-2 array over decision-flipping axes (R-08, A-02); clock-flip fixture | §13–§18 |
| B3 | The gym | cc_2 (Claude) | X1 (cod_1, GPT) | Amended. The live AgentBundle is discovery-only (R-05); finite exploit coverage via CP bounds; Δ is diagnostic (R-06) | §27 |
| B4 | Operations, commercial decisions, solvers | cod_2 (GPT) | X3 (cc_1, Claude) | Amended. H-B4-C is a Sim controller and BL-C3, not a production design; no production MILP; legal load per R-11 | §14–§16, §19, §22 |
| B5 | Wedge, data, national twin, pre-mortem | agy_1 (Gemini) | X4 (cc_2, Claude) | Amended. The wedge scale is kept for build cost and not for the Kish argument; n_eff becomes an interval; H-B5-D is OPEN with a time-box (A-11) | §5, §10, §33–§34, §39 |
| B6 | Quality, regulation, carbon, safety, antitrust | sub_6 (Claude subagent) | X6 (agy_1, Gemini) | Survived with amendments. Gate conduct and price outcomes (H-B6-C); a bitemporal status product type; the eight flags | §20, §22–§24 |
| B7 | Agency, assurance, the agent surface, the OT boundary, the books | sub_7 (Claude subagent) | X5 (cod_2, GPT) | Amended. The ConfigArtifact path with DistillationReceipt; L3 restricted; three ledgers (R-09) | §25, §28–§29 |

The pass and cross-exam files are `planning/brenner/analyses/B*.md` and `X*.md`, and the probe scripts are in `planning/brenner/deliverables/scripts/`.

### A.3 Rulings (ADJ §1) and the addendum (ADJ §10)

| Id | Ruling | Amended by |
|---|---|---|
| R-01 | Acceptance and C94: gate the planned act, price the realized outcome | A-04 `DischargeTerm`; A-05 residual netting; A-06 FOIL-ACC-FLOOR |
| R-02 | No third-party MILP in production; a bounded std-only B&B where indivisibility binds | — |
| R-03 | Clocks and seasons | A-01 anchor clock plus window (§S13.1) |
| R-04 | The licence rider: two bits | Superseded by IR-13: the suite is the owner's own, so there is no rider gate (A-07 and A-08 fall with it) |
| R-05 | The scored object: PolicyArtifact in Sim, ConfigArtifact in reality | — |
| R-06 | Multi-firm worlds: one adaptive seat; Δ is diagnostic | A-10 fail-closed on anti-competitive reaction gains |
| R-07 | Wedge and build order | A-11 KILL-WEDGE-SPLIT time-box in Month 4 |
| R-08 | Physics fidelity | A-02 strength-2 orthogonal array; A-03 N = 30 event-count convention |
| R-09 | Books: three ledgers | A-12 the detector count is derived from semantic fields |
| R-10 | Regulatory status and carbon as a product type | — |
| R-11 | Legal load and fleet realism (`LoadLimitRule` × `AxleConfig`) | — |
| R-12 | Identifier hygiene: PX-ACC rename; CON-MS ids | A-09 JurisdictionFacts = CON-MS-25 |

### A.4 Disagreement register (Phase 6)

The three families each distilled the results separately (`distillations/by_cc.md`, `by_cod.md`, `by_agy.md`). Their disagreements were registered before the meta-synthesis.

| Id | Between | Topic | Resolution | Status |
|---|---|---|---|---|
| D-01 | cc ↔ H-000 (cod and agy concur with cc) | Acceptance as a hard gate | R-01: gate conduct, price outcomes | Resolved |
| D-02 | cc (B1) ↔ cod (B4) | MILP in production | R-02 | Resolved |
| D-03 | agy (B5) ↔ cc (B3, X4) | Why 3 plants and 35 trucks | R-07: the scale is kept for build cost | Resolved; rationale corrected |
| D-04 | cc (B3) ↔ cod (X1) | The live AgentBundle as the confirmation unit | R-05: the bundle is discovery-only | Resolved |
| D-05 | cc (B3) ↔ cod (X1), agy (X6) | Δ > 0.2 as an eligibility rule | R-06: Δ is diagnostic | Resolved |
| D-06 | cod (B2) ↔ cc (B3) ↔ cc (B7) | Number of truth members | R-08 + A-02 | Resolved |
| D-07 | lead ↔ cc, cod | Season lengths | A-01 | Resolved (lead error) |
| D-08 | lead ↔ cod | The rider default in discovery | A-07, then IR-13 | Moot (IR-13) |
| D-09 | lead ↔ agy | The size of `rider-free-required` | A-08, then IR-13 | Moot (IR-13) |
| D-10 | cc (B6) ↔ agy (X6) ↔ cc (B7) | C94 discharge: price it or gate it | R-01 + A-04 | Resolved |
| D-11 | agy (B5) ↔ cc (X4) | H-B5-D killed | A-11: OPEN, with a time-box | Resolved (now OPEN) |
| D-12 | cc (B3/B5) ↔ cod (B4-04) | The M1 dispatch gate | ADJ §4: one jointly sized gate (GATE-CON-BL-01) | Resolved |
| D-13 | value: owner | Price gains that depend on rival reaction | OPEN-FENCE-01, with a fail-closed default | OPEN (authority) |
| D-14 | value: owner | The rider's scope over gym workflows | IR-13 | Resolved by the owner: no rider gate |

### A.5 Remaining Brenner phases

Three Brenner phases remain open:
- the fresh-eyes audit (Phase 7);
- freeze and handback (Phases 8–9);
- the drift check (Phase 10).

They are workspace tasks, and their results amend this plan only through §0.6.
