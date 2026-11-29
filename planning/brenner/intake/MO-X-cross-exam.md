# Marching order: Phase 5 cross-examination (X1–X7)

Session `RS-20261128-how-should-frankenconcrete-be`. Workspace
`/Users/jemanuel/projects/franken_concrete/planning/brenner`.

Coordination is ntm-inbox: no Agent Mail, and never repair it.

Operators: † Theory-Kill, ✂ Exclusion-Test, ⊘ Level-Split, ⊞ Scale-Check.

You are the **attacker** of another model family's pass. The adjudicator is the lead operator, who re-checks the decisive premises.

| Pane | Wave | Attacks (author family) | Output |
|---|---|---|---|
| cod_1 | 1 | `analyses/B3_gym.md` (Claude) | `analyses/X1_cod1_on_B3.md` |
| agy_1 | 1 | `analyses/B1_substrate_consumption_frankensim.md` (Claude) | `analyses/X2_agy1_on_B1.md` |
| cc_1 | 1 | `analyses/B4_operations_commercial_solvers.md` (Codex) | `analyses/X3_cc1_on_B4.md` |
| cc_2 | 1 | `analyses/B5_wedge_data_twin_premortem.md` (Gemini) | `analyses/X4_cc2_on_B5.md` |
| cod_2 | 1 | `analyses/B7_agency_assurance_books.md` (Claude) | `analyses/X5_cod2_on_B7.md` |
| cod_1 | 2 | `analyses/B6_quality_regulation_carbon.md` (Claude) | `analyses/X6_cod1_on_B6.md` |
| cc_1 | 2 | `analyses/B2_physical_state_fidelity.md` (Codex) | `analyses/X7_cc1_on_B2.md` |

## Procedure

1. Read the target pass end to end, plus `intake/question_of_record.md` and `/Users/jemanuel/projects/franken_concrete/MOR_CASE.md`. Read the other B passes (`analyses/B*.md`) enough to check consistency, but attack only your target.
2. **Locator audit.** Sample at least 12 of the target's FACT claims, favouring load-bearing ones.
   - Open each cited `path:line`, command, probe script or URL. Record VERIFIED, WRONG (with what the source says) or UNVERIFIABLE.
   - Re-run any cheap command or probe script the target reports. Scripts are in `deliverables/scripts/`; run Python with `python3 -I`.
   - Never accept a number you have not reproduced or traced.
3. **Attack every SURVIVE verdict and every recommended design element.** Fire its falsifier with evidence, find a counter-example in code, data or a sibling plan, or show a hidden assumption that would reverse it if false. A failed attack is a valid result: say so plainly.
4. **Check the KILL verdicts.** Was anything killed on weak grounds that deserves resurrection?
5. **Check integration against the other passes.** Test these known seams, and add any others you find:
   - **Solvers.** B1 says "no production MILP" (exact dense simplex; lifted PDLP plus fix-and-relax for kiln campaigns; integer network simplex). B4 says "add restricted MILP where indivisibility changes the answer". Which holds for FC-1 dispatch, FC-2 campaigns and terminal siting?
   - **Acceptance semantics.** B3 Amendment 1 and B6 both price ACI acceptance outcomes and gate conduct. B6 also prices the C94 discharge limit as a contract outcome, while B3 gates "the purchaser's delivery-time limit stated on the ticket". Reconcile.
   - **Season ladder.** B3's Pour → Quality/Campaign → Commercial → Network → Franchise, and the 4× rule. Check it against B2's resolution lags and B5's build order.
   - **The licence rider.** B1's default `unruled` refuses Restricted-Party agents (Claude, GPT) in every evaluation. Does that make the gym unable to evaluate the very agents the owner wants (E001)? What do B3, B5 and B7 assume?
   - **The scored object in reality.** B7 says the real-world output is a ratified configuration run by the incumbent dispatch system, the same object as B3's frozen artifact. Check that B3's `AgentBundle` and B4's rolling insertion/repair policy can be expressed as that configuration.
   - **Multi-firm worlds.** B3's profit-gain index Δ > 0.2 makes a run Ineligible. B6's Fence uses one controlled firm with frozen rivals and real-world pricing advice refused. B5's FC-5 national twin with "several producer seats".
   - **The wedge.** B5's `Micro-Drum-01` (3 plants, 35 trucks) and ≤ 12 main crates through M1. Check against B3's FC-1 power (200 clusters), B4's solver needs, and B1's closures and crate map.
   - **Books.** B7 kills "FA books every episode" and uses three ledgers, with harness truth cash as the score. Check against B4's revenue recognition on delivered receipts and R4's pack.
   - **ID collisions.** R2 PX-CON vs R4 PX-CON (B6/B7 propose PX-ACC for R4); FOIL ids; the hard-false flag set (B6: eight flags).
6. **Disposition table.** One row per target hypothesis or design element: ID | target verdict | your disposition (UPHOLD / DOWNGRADE / KILL / AMEND / RESURRECT) | decisive evidence | what the plan should do. Then list the **decisive premises the adjudicator must check**: at most 8, each phrased as one cheap check.
7. **Update the beads you dispositioned**, from this workspace directory. Append to the description with `br update <id> --description-file <tmpfile>`; build the file outside the workspace, in your own scratch, with the old description plus a line `cross_exam: X<n> <disposition> <one line>`. On a lock error, wait 20 s and retry twice. If it still fails, record the dispositions only in your file.

## Rules

- All sibling repos and FrankenSim are read-only. Write only your X file and bead updates. Never delete any file.
- Do not run cargo builds; the build host is heavily loaded.
- No filler or praise. Target 15–35 KB.
- Invented citations are a hard failure. Mark anything unverified **[U]**.
- When done, print exactly: `PASS X<n> DONE analyses/<file>`.
