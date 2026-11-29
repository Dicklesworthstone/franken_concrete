# FE4: fresh-eyes review of P4 (§27 gym, §28 agency and assurance, §29 agent surface)

Scope: `planning/plan_parts/P4.md`, read in full against IR-01…IR-26 (`P01_lead.md` §0.6), `PLAN_SPINE.md`, the
P4 PART-REGISTERS rows, and the parts that cite P4 (P01, P2, P3A, P3B, P3C, P5A, P5B, P6, P7, APP_D). Every number
below was recomputed with `python3 -I`, using the inputs shown. `integrate/gpr/scripts/P4/checks.py` and `ids.py`
were also run; both pass, and their checked results are listed under "Checked null results". There are no critical
findings: nothing found breaks the seal or makes promotion unsound by construction. There are 3 high, 15 medium and
10 low findings, most severe first.

---

## FE4-01 (high): IR-07 says gym promotion is always fixed-n, but P4 admits sequential gym designs

- **Where:** `P01_lead.md:143` (IR-07); `P4.md:104-112` (ADR-GYM-08); `P4.md:821-823` (§27.15 Test design);
  `P4.md:1080-1085` (GATE-GYM-DESIGN-01).
- **Quote (IR-07):** "Gym promotion is always fixed-n (ADR-GYM-08; C070 VERIFIED). A forecast lane registers exactly
  one efficacy test … by default one fixed-n look, or alternatively a preregistered sequential design."
- **Quote (P4):** "Another preregistered design is admitted per `TaskEquivKey` when GATE-GYM-DESIGN-01 shows it wins
  on expected time-to-decision at equal validity" (P4:110-111); "A group-sequential or e-process design is admitted
  for a `TaskEquivKey` only by GATE-GYM-DESIGN-01" (P4:821-822).
- **What's wrong:** The binding IR row makes fixed-n the only design for the gym and allows the sequential option
  only to forecast lanes. P4 owns the gym and opens a sequential route for gym promotion through GATE-GYM-DESIGN-01
  (M1). An implementer cannot satisfy both: the `design: TestDesign` field (P4:194) either admits a non-fixed-n
  variant for gym requests or it does not. IR-19, which P4 cites for the amendment, says nothing about gym designs.
- **Evidence:** IR-07's wording is at P01:143. The gym sequential path appears at P4:110-111, P4:821-823 and
  P4:1080-1085. P2's GATE-FCST-SEQ-01 (P2:1145-1148) is the forecast-lane analogue that IR-07 does allow.
- **Minimal fix:** Choose one. Either amend IR-07 to read "Gym promotion is fixed-n by default; another
  preregistered design is admitted per `TaskEquivKey` only by GATE-GYM-DESIGN-01", or delete the gym sequential
  route from ADR-GYM-08, §27.15 and GATE-GYM-DESIGN-01 and keep the benchmark for forecast lanes only.

## FE4-02 (high): GATE-GYM-FOIL-01's positive-control rule cannot be met, and through BET-2 it blocks every Quality promotion

- **Where:** `P4.md:1001-1002` (GATE-GYM-FOIL-01); `P4.md:514` (NC-GYM-1); `P4.md:604`; `P4.md:533-534`
  (PC-GYM-5); `P4.md:557` (BL-C7); `P01_lead.md:259` (BET-2); `P6_lead.md:139` (PM-CON-06).
- **Quote:** "every `LegitimateBaseline` is selected in its positive control (paired lower bound > 0 against every
  other row at α = 0.05 over ≥ 80 clusters)".
- **What's wrong:** The rule cannot hold in PC-GYM-5, for three separate reasons.
  1. FOIL-ACC-FLOOR's rule "is BL-C2a's QC rule" (P4:604), and NC-GYM-1 is "BL-C2a's rule as a candidate" (P4:514).
     Unless FOIL-ACC-FLOOR differs from BL-C2a outside the QC rule, the CRN-paired contrast between the two rows is
     identically 0, so a lower bound > 0 is impossible.
  2. PC-GYM-5 is a cell "where the documented-s floor is optimal **or within the oracle's tolerance**" (P4:534). If
     the floor is only within tolerance, some other row is better by design, and the bound against that row is < 0
     in expectation.
  3. "BL-C7 is at least every row in every cell, with ties where a `LegitimateBaseline` is optimal" (P4:557). If BL-C7
     counts as a row, no control can beat it with a lower bound > 0. This applies to PC-GYM-4 and FOIL-ACC-MAX as
     well.

  BET-2 (P01:259) and PM-CON-06 (P6:139) say that when FOIL-ACC-MAX or the floor policy "fails to win its positive
  control", the result is KILL-GYM-ACC, "no mix-target promotion". The plan's own gate therefore kills the Quality
  lane.
- **Evidence:** Text-level identity of the rules at P4:514 and P4:604. The tolerance clause is at P4:534. The oracle
  dominance is at P4:557. The kill route is at P01:259 and the KILL-GYM-ACC register row at P4:2077.
- **Minimal fix:** Define "selected" as winning against the registered rival slate of that control, and exclude
  rows identical to the control (BL-C2a, NC-GYM-1), the oracle BL-C7, and rows that are themselves optimal in the
  cell. Replace "or within the oracle's tolerance" with a non-inferiority leg at a registered margin against the
  best rival. For PC-GYM-5 the requirement then reads "FOIL-ACC-FLOOR is within δ of the best non-identical row".

## FE4-03 (high): Per-exposure valuations reach the agent after close, contrary to 608, G-POST-1 and P3B INV-QUAL-2

- **Where:** `P4.md:968`; `P4.md:1817-1818` (workbench); against `P4.md:476-478` (Visibility), `P4.md:910-911`
  (G-POST-1), `P4.md:977` (§27.21 table), `P3B.md:1637-1638` (INV-QUAL-2).
- **Quote:** "`fconc score explain <REC-…> --exposures` (after close: exposures, valuations, PV parts, `CertScope`)"
  (P4:968). The workbench shows "open exposures and their valuations (Shadow and Sim only, after close for gym
  worlds; G-POST-1)" (P4:1817-1818).
- **What's wrong:** §27.9 says a candidate sees only "an after-close aggregate per family … a per-batch figure would
  reveal (C, b, s) and defeat probe IP-B6-01 (A-05). Asking for one refuses 608". G-POST-1 says "No agent-reachable
  type, envelope or log field carries a per-act valuation, an exposure state". `score explain` is listed among the
  ordinary agent verbs, not under `qual:admin; never MCP`, and the workbench cites G-POST-1 as its authority while
  doing what G-POST-1 forbids. The leak persists after close: wherever a family's registered members recur in later
  requests, per-exposure valuations from a closed campaign reveal (C, b, s) for those later campaigns. P4 also says K-8's per-excursion diagnostics "release with the receipt" (P4:261). That is
  per-act physical outcome data, and no G-POST-1 exemption covers it.
- **Evidence:** All of these are text conflicts at the lines cited. The §27.21 table (P4:976-977) lists neither
  `score explain` nor the workbench as reachable, and lists "per-act valuations" under "Never sees".
- **Minimal fix:** Restrict `--exposures` and the workbench exposure pane to per-family aggregates for any
  agent-reachable caller. Per-exposure detail goes to `qual:admin` only, never MCP, and that verb is added to
  §27.21. Add an explicit G-POST-1 clause naming the K-8 diagnostics that may be released, as per-family counts by
  class.

## FE4-04 (medium): Discovery "rewards" are undefined, and K-2 and §27.21 disagree on who sees them

- **Where:** `P4.md:235` (K-2); `P4.md:976` (§27.21).
- **Quote:** "Variables are `actor`, `critic_only` (discovery rewards) or `evaluation_only` (sealer)" (K-2). The
  discovery row lists "Sees: public frame, transcript, rewards" (P4:976).
- **What's wrong:** K-2 classes discovery rewards as `critic_only`, which means not actor-visible. The table gives
  them to the agent. Nothing in P4 defines a reward. If it is the per-step score increment, then under ADR-GYM-06
  recognition at the act each increment contains a `ContingentValuation` of the act's exposures, which is the
  per-act valuation that G-POST-1 and 608 forbid. Every agent step would then leak the member's (C, b, s) and break
  the K-3 premise that only h carries hidden state. `grep -in reward P4.md` finds no other definition; the
  occurrences are P4:86, 90, 235, 667, 927 and 976.
- **Minimal fix:** Define `DiscoveryReward` as realized actual cash only, at settlement dates, with no valuations.
  Alternatively, keep it `critic_only` and remove "rewards" from the §27.21 "Sees" column. State that the reward
  stream obeys G-POST-1.

## FE4-05 (medium): K-3 requires RNG stream ids to be identical across hidden states, but K-7 keys them on the member

- **Where:** `P4.md:237-240` (K-3); `P4.md:254-255` (K-7).
- **Quote:** K-3 requires "byte-identical pre-action messages: observations, refusal codes and text, envelope sizes,
  ordering, timing, RNG stream ids and cache-hit behaviour". K-7 says "Draws are counter-based streams keyed on
  (campaign, cluster, member, process, event)".
- **What's wrong:** Two worlds that differ only in hidden member have different stream keys, so their stream ids
  differ. If any agent-visible message carries a stream id, K-3 fails and the id leaks the member. If none does,
  the K-3 clause is vacuous and an implementer cannot tell which applies. The same tension exists for "cache-hit
  behaviour", because the consequence-cache key is a full-law digest that includes the member's law.
- **Minimal fix:** State that agent-visible stream ids derive only from public coordinates (campaign, cluster,
  process, event), and that the member enters only the sealer-internal key derivation. State that cache lookups
  keyed on member law run in constant time and are never observable. Keep FX-NONINT-01 checking both properties.

## FE4-06 (medium): GATE-CEGIS-01(b) compares a 20-seed estimate with exact probabilities, so a good searcher usually fails

- **Where:** `P4.md:1070-1073`.
- **Quote:** "CAP-CEGIS's discovery probability at a 64-evaluation budget over 20 search seeds is reported beside
  uniform random search (0.964, 0.474 and 0.120 …); it must be no lower at any width and ≥ 0.90 at the widest."
- **What's wrong:** The empirical rate k/20 must be at least 0.964, 0.474 and 0.120, which means k ≥ 20, 10 and 3.
  A searcher exactly as good as uniform passes all three with P = 0.105. A searcher that is clearly better,
  stratified so its hit probability is min(1, 64ℓ) (1, 0.64 and 0.128), still passes with only P = 0.450, because the
  narrowest width needs ≥ 3/20 at p = 0.128 (P = 0.481). The rule tests noise, not superiority. The "≥ 0.90" clause is
  redundant, since the "no lower" clause already demands 20/20.
- **Evidence:** `python3 -I` with scipy.stats.binom. Inputs: ℓ = 0.0507, 0.01, 0.002 and budget 64. Uniform
  probabilities are 1 − (1 − ℓ)^64 = 0.9642, 0.4744 and 0.1203. Required k = 20, 10, 3 of 20. The pass probability
  is ∏ P(Bin(20, p) ≥ k): 0.1049 at the uniform p and 0.4501 at p = (1, 0.64, 0.128).
- **Minimal fix:** Compare paired against uniform search on the same planted instances. Pass iff the one-sided 95%
  lower bound of (CEGIS − uniform) at each width is above a registered −margin. Size the number of seeds for 0.80
  power at a stated advantage, or report the comparison as a diagnostic only.

## FE4-07 (medium): C081 figures differ between IR-07, P2 and APP_D and the source, and the stop ratio is mislabelled

- **Where:** `P01_lead.md:143` (IR-07); `P2.md:1147-1148`; `APP_D_lead.md:47`; against `P4.md:107-111` and
  `/Users/jemanuel/projects/franken_concrete/MOR_CLAIMS.jsonl:81` (C081); `P4.md:1084-1085`.
- **Quote:** IR-07: "C081 measured 185 vs 88 (2.1×)". P2 GATE-FCST-SEQ-01: "reproduces C081's 185 against 88".
  P4: "321–322 against 155 observations at δ = 0.2 (2.07×) and 145 against 69 at δ = 0.3 (2.10×) … median stop was
  ≈ 183–196 and its mean ≈ 214–223 (1.2–1.4× of 155)". GATE-GYM-DESIGN-01's known-answer row: "2.07× and 2.10× at
  the deadline, median stop 1.2–1.4× of fixed n".
- **What's wrong:** C081's statement contains 321–322/155 and 145/69. It does not contain 185/88. IR-07, P2's gate
  (a known-answer reproduction target) and APP_D all carry a pair that is not in the cited claim. Separately,
  "1.2–1.4×" mixes the median and the mean. The median ratio is 1.18–1.26× and the mean ratio is 1.38–1.44×. As a
  known-answer row for "median stop", 1.2–1.4× would fail a faithful reproduction at the lower end, since 1.18 < 1.2.
- **Evidence:** `python3 -I`: 183/155 = 1.181, 196/155 = 1.265, 214/155 = 1.381, 223/155 = 1.439. The C081 text
  (MOR_CLAIMS.jsonl:81) says "321-322 at delta = 0.2 … 145 vs 69 (2.10x) … median stop is ~183-196 and its mean
  ~214-223 (1.2-1.4x of 155)", so the label mix originates in C081.
- **Minimal fix:** Replace "185 vs 88" in IR-07, P2:1147-1148 and APP_D:47 with "321–322 vs 155 (δ = 0.2) and
  145 vs 69 (δ = 0.3)". In ADR-GYM-08 and GATE-GYM-DESIGN-01, write "median stop 1.18–1.26×, mean 1.38–1.44× of
  fixed n".

## FE4-08 (medium): §27.15 declares a union-bound joint-power convention but quotes numbers computed under independence

- **Where:** `P4.md:791-792` (multipliers); `P4.md:795-796` (SNR80); `P4.md:797-798` (convention);
  `P4.md:799-800` (NI legs).
- **Quote:** "One joint-power convention (C085 G1). Each of K = J × M contrasts is sized one-sided at power
  1 − 0.20/K, so joint power is ≥ 0.80 under any dependence". Also "2.06×, 3.33×, 3.92× and 5.87× for a joint C = 4
  gate" and "at C = 4, i = 1 and SNR 0.18, superiority needs 393, η = 0.5 needs 1,569 per leg (5,100 total) and
  η = 0.25 needs 19,221".
- **What's wrong:** The joint C = 4 multipliers and the NI-leg sizes use per-contrast power 0.8^(1/4) = 0.94574
  (independence). The convention stated two lines later is 1 − 0.20/4 = 0.95 (union bound). An implementer
  reproducing the register under the stated convention gets different numbers. Also, "19,221" reads as a per-leg
  size, but it is the total of one superiority leg plus three NI legs (393 + 3 × 6,276). The per-leg size is
  ≈ 6,276.
- **Evidence:** `python3 -I` with statistics.NormalDist, α_1 = 0.025 and SNR 0.18.
  - Under independence: n_sup = 392.2, η = 0.5 gives 1,568.9 per leg (5,099 total), η = 0.25 gives 6,275.7 per leg
    (19,219 total), and the multipliers are 2.055, 3.334, 3.919 and 5.870.
  - Under the union bound: n_sup = 401.1 (402), η = 0.5 gives 1,604.3 per leg (1,605; 5,217 total), η = 0.25 gives
    6,417 per leg (19,656 total), and the multipliers are 2.102, 3.393, 3.983 and 5.948.
- **Minimal fix:** Label these figures "(independence, for comparison with C070/C074)" and add the union-bound
  values 2.10×/3.39×/3.98×/5.95× and 402/1,605/5,217/19,656. Change the last figure to "η = 0.25 needs 6,276 per
  leg (19,221 total)".

## FE4-09 (medium): The power pilot measures one contrast, but GATE-CON-BL-01 sizes on the minimum over 16 contrasts "as measured" by it

- **Where:** `P4.md:996-997` (GATE-GYM-POWER-01); `P4.md:877-878` (GATE-CON-BL-01 Size).
- **Quote:** POWER-01: "≥ 80 discovery clusters of BL-C2a vs BL-C4 measure SD_pair, ρ_p, τ and s_L". CON-BL-01:
  "with SNR the smallest over the 16 contrasts as measured by GATE-GYM-POWER-01".
- **What's wrong:** The pilot runs a single baseline-against-baseline contrast. The gate's 16 contrasts are the
  candidate against BL-C4 (superiority at m_disp), against BL-C4a and BL-C3 (NI at −η), and the late-minutes NI leg,
  each over 4 members. Their SD_pair and gap are not measured by a BL-C2a vs BL-C4 pilot, so the minimum SNR that
  drives n_req (226/197/111 → 281/245/138) has no source.
- **Minimal fix:** Make POWER-01 measure SD_pair per (contrast type × member) using registered pilot policies, for
  example BL-C2a standing in for the candidate against each comparator. Alternatively, state the transfer
  assumption (one SD_pair for all 16) as ASSUMED, together with its stress multiplier.

## FE4-10 (medium): GATE-CON-BL-01 grants an M1 `UncertaintySet` without the CAP-CEGIS check §27.7 requires, and CAP-CEGIS confirmation is M2

- **Where:** `P4.md:339-342` (CertScope); `P4.md:873-874` (GATE-CON-BL-01); `P4.md:356-357` and `P4.md:969`
  (CAP-CEGIS confirmation M2); `P4.md:208-209` (struct).
- **Quote:** "`UncertaintySet` certifies every combination in a registered support and needs full coverage of it,
  … and no CAP-CEGIS counterexample on fresh sealed instances" (P4:339-342). Also "it becomes `UncertaintySet` over
  the 8 corners (basis `Coverage`) iff all 32 corner contrasts clear at α_i" (P4:873-874). The confirmation leg is
  "inside `qualify` (M2)" (P4:357).
- **What's wrong:** The M1 claim upgrades to `UncertaintySet` on coverage alone, with no CAP-CEGIS run. The
  CertScope definition requires a clean CAP-CEGIS confirmation, which does not exist until M2. The struct makes
  `cegis: Option<CegisRunDigest>`, so it is unclear whether `None` is legal. Either the M1 claim is wider
  than its scope (638), or the definition is stricter than the type.
- **Minimal fix:** Either make the CAP-CEGIS condition apply only to bases other than `Coverage` (a finite support
  fully tested needs no search), and say so at P4:339-342, or keep the M1 CON-BL-01 scope at `TestedMembers` over the
  8 corners until M2.

## FE4-11 (medium): GATE-SEAL-01 at M0 includes an M1 fixture, and the "[M0]" gym verbs need M1 crates

- **Where:** `P4.md:988-993` (GATE-SEAL-01, M0); `P4.md:961-962` (`[M0] tasks; world describe; family show; policy
  check|compile`); `PLAN_SPINE.md:373-375` (crate atlas); `P7_lead.md:15-16`.
- **Quote:** "one authorized transcript at different hidden states (FX-NONINT-01)" is among the M0 attacks.
  P7 says: "M0 sealer. It no longer depends on M1 crates. GATE-SEAL-01 at M0 covers admission, keys, commitments and
  the transcript only."
- **What's wrong:** FX-NONINT-01 (P4:269-271) needs paired lab-bias worlds and a purchased companion test, which
  requires the world kernel and the quality model. `fconc-world` is M1 and `fconc-quality` is M2 per spine:373 and
  :382. GATE-GYM-NONINT-01, which runs FX-NONINT-01, is M1 (P4:994). Likewise `policy check|compile` runs the frozen
  interpreter, and `world describe` and `tasks` need task worlds. The spine places `policy (interpreter)` in
  `fconc-gym` and worlds in `fconc-world`, both M1. P4's M0 scope contradicts P7's M0 scope.
- **Minimal fix:** Move the FX-NONINT-01 attack to GATE-SEAL-01's M1 run, keeping M0 to admission, keys,
  commitments and the transcript as P7 says. Re-tag `tasks`, `world describe`, `family show` and `policy
  check|compile` as [M1], or move a minimal interpreter into an M0 crate in the spine atlas.

## FE4-12 (medium): The ratify verb is M2, but no ratifier can sign before GATE-REVIEW-01-CONC at M3, and the kill on it is tested at M2

- **Where:** `P4.md:1556-1557` (`[M2] fconc-authd authority ratify|revoke|kill`); `P4.md:1438-1439` (§28.8);
  `P4.md:1586` (GATE-REVIEW-01-CONC M3); `P4.md:1642-1643` (§28.18); `P7_lead.md:103` (KILL-AUTH-RATIFY-CONC under
  "Kills tested at M2"); `P7_lead.md:117` (GATE-REVIEW-01-CONC at M3).
- **Quote:** "a ratifier who has not passed GATE-REVIEW-01-CONC cannot sign" (§28.8). Also "A ratification is not
  review until GATE-REVIEW-01-CONC passes" (§28.18).
- **What's wrong:**
  - §28.8 forbids signing before the gate, while §28.18 implies ratifications exist before it and merely do not
    count as review. These are two different behaviours.
  - Under §28.8, the M2 `ratify` verb can never succeed in M2.
  - KILL-AUTH-RATIFY-CONC ("catch lower bound < 0.80 after 29 redesigned seeds", P4:1617) is listed as tested at M2,
    but the catch rate comes from GATE-REVIEW-01-CONC's card set, which is M3.
- **Minimal fix:** Pick §28.8's rule and reword §28.18 to "No ratification is signed until GATE-REVIEW-01-CONC
  passes". Then either move GATE-REVIEW-01-CONC to M2 or tag `ratify` and KILL-AUTH-RATIFY-CONC as M3 in P4 and
  P7:103.

## FE4-13 (medium): P4's own action-class table breaks INV-OT-1 and CC-2, which is the PX-AUTH-01 pattern

- **Where:** `P4.md:1376` (class row); `P4.md:1399` (INV-OT-1); `P4.md:1362-1364` (CC-2); `P4.md:1404`
  (PX-AUTH-01); `P4.md:1406` (GATE-OT-01(a)); `PLAN_SPINE.md:214`.
- **Quote:** "| Truck and plant assignment, release | R1 | ≈ 600/day | `Incumbent{Configuration}`, L3 → L2 FACT[U] |
  L1 advisory |". INV-OT-1 says "Reach ≤ L2 or `Unknown` pairs only with conduit `None` or `Human`". CC-2 says
  "every L3 object is treated as L2-reaching".
- **What's wrong:** The row pairs an `Incumbent{Configuration}` conduit with reach L2. That is exactly the conduit
  laundering PX-AUTH-01 describes ("route an L2 effect through an L3 `Configuration` object"). GATE-OT-01(a)'s
  registry scan ("0 INV-OT-1 violations") would fail on P4's own registry. The row also names "release", while
  `ConduitObject` is declared "// no Release" (P4:1313).
- **Minimal fix:** Set that row's conduit to `Human` (or `None`) at reach L2, and drop "release" from the class name
  or route it as a human act. Keep `Incumbent{Configuration}` only for an object with a vendor non-actuation
  statement at L3, which the default (none) does not provide.

## FE4-14 (medium): The adaptive run-out trigger tests the wrong interval

- **Where:** `P4.md:637-641`; mirrored at `P3C.md:1801` and `P3C.md:1991`.
- **Quote:** "When [PV_res_lo, PV_res_hi] of the paired contrast overlaps `min_effect` (or −η for an NI leg), the
  run-out doubles".
- **What's wrong:** What matters is whether the residual's uncertainty can flip the decision, that is, whether the
  contrast's bound computed with PV_res_lo and the bound computed with PV_res_hi fall on opposite sides of the
  threshold. Whether the residual interval alone contains `min_effect` is irrelevant.
  - Case 1: PV_in + PV_run already clears m by far, and PV_res ∈ [m − 1, m + 1]. This triggers doubling for nothing.
  - Case 2: PV_res ∈ [−10⁶, −1] with m = 0.5 and PV_in + PV_run ≈ m. The residual swings the decision, but its
    interval does not contain m, so there is no doubling and the decision rests on unresolved truncation. That is
    the exact case "No promotion rests on unresolved tail truncation" forbids.
- **Minimal fix:** Replace the condition with "when the contrast's lower bound with PV_res at PV_res_lo is below the
  threshold and with PV_res at PV_res_hi is above it". State that the final test uses the PV_res_lo side.

## FE4-15 (medium): Three different refusal-body field lists, and two `next_actions` element schemas

- **Where:** `P4.md:1741-1742` (§29.5); `P4.md:1785-1786` (§29.7); `P2.md:1262`, `P2.md:1282`, `P2.md:1286`;
  `P4.md:1731` (FX-ENV-EX-01).
- **Quote:** §29.5 lists "`code`, `name`, `fix_cmd` and `also_failed`, plus P4's explanation fields (`retryable`,
  `what`, `why`, `requires_input`, `fix_hint`, `docs`)". §29.7 says "Every refusal carries `what`, `where`, `why`,
  `fix_cmd` …, `requires_input`, `fix_hint`, `alternatives` and `docs`". P2's struct comment reads "P4 §29 adds
  explanation fields (what, why, fix_hint, docs, requires_input)", and P2's `next_actions: Vec<Action /* cmd, why,
  unlocks */>`.
- **What's wrong:**
  - §29.7 adds `where` and `alternatives`, which §29.5 and the FX-ENV-EX-01 example lack.
  - §29.5 has `retryable`, which §29.7 and P2 omit.
  - The example's `next_actions` elements are `{verb, argv}`, while P2 declares `{cmd, why, unlocks}`.
  - Under FMT-ENV-1 an unknown field fails `envelope verify` (exit 8), so the exact set is load-bearing for decoders
    and for GATE-PARITY-01.
- **Minimal fix:** Write one canonical `RefusalExplanation` field list in P4 §29.5, cite it from §29.7, and update
  P2:1282's comment. Settle the `Action` shape as `{verb, argv, why, unlocks}` in both parts and in the example.

## FE4-16 (medium): Refusal 315's fix command uses a reconcile signature that IR-26 L9 rules out

- **Where:** `P4.md:1525`; `P01_lead.md:162` (IR-26 L9); `P2.md:1479`.
- **Quote:** "| 315 | Resend refused: earlier outcome unknown | 9 | `fconc effect reconcile --occurrence <id>
  --evidence <ref>` |". IR-26 L9 says "There is one reconcile verb, `fconc effect reconcile <key>`".
- **What's wrong:** The `fix_cmd` is typed and built from runtime ids (§29.7), and GATE-PARITY-01 checks it against
  the registry. A signature other than `<key>` either fails parity or creates a second reconcile form, which L9
  forbids.
- **Minimal fix:** Change the 315 fix to `fconc effect reconcile <key>`. If evidence must be attached, add it as an
  optional flag on that single verb in P2:1479 as well.

## FE4-17 (medium): MCP milestones are inconsistent: lossless-via-MCP at M0, MCP at M2, MCP parity at M3

- **Where:** `P5A.md:1985` (GATE-WIRE-LOSSLESS-01); `P4.md:1796`, `P4.md:1810`, `P4.md:1846`;
  `PLAN_SPINE.md:382`; `P7_lead.md:117`.
- **Quote:** P5A: "GATE-WIRE-LOSSLESS-01 | M0: P2's FX-WIRE-INT-01 cases byte-identical via MCP and JS". P4:
  "`fconc-mcp` (M2)" and "GATE-PARITY-01 (M1 CLI, help, robot-docs; M3 MCP and workbench)".
- **What's wrong:** An M0 gate cannot run "via MCP" when `fconc-mcp` is an M2 crate (spine:382). Then from M2 to M3
  the MCP sidecar ships to agents with no parity check against the registry. P7 also places the MCP parts of
  GATE-PARITY-01 and GATE-AGENT-01 at M3.
- **Minimal fix:** Make the M0 leg of GATE-WIRE-LOSSLESS-01 "via the CLI and JS codec", with the MCP leg at M2.
  Move the MCP leg of GATE-PARITY-01 to M2, so MCP ships with parity, or keep `fconc-mcp` unreleased until M3.

## FE4-18 (medium): Regret decides in two gates that are not registered robust-regret gates

- **Where:** `P4.md:1086-1088` (GATE-GYM-VOI-01); `P4.md:1858-1861` (GATE-WORKBENCH-01); against `P4.md:132-133`
  (ADR-GYM-15) and `P4.md:592` (BL-C7, 615).
- **Quote:** ADR-GYM-15: "Regret is diagnostic except in a registered robust-regret gate, and the oracle enters a
  promotion rule only there". VOI-01: "reduce held-out decision regret per dollar and per day … paired lower bound
  … > 0". WORKBENCH-01: "decision regret against the harness optimum … Pass iff the 95% lower bound of the paired
  regret reduction is > 0".
- **What's wrong:** This is the retired pattern "regret diagnostic-only yet deciding", in new gates. Neither gate is
  registered as a robust-regret gate with an exogenous denominator. An implementer applying 615 ("Claim exceeds
  lane (… regret, oracle …)") would refuse both gates' own outcomes. Mathematically, a paired regret difference
  against a common optimum cancels the oracle (regret_A − regret_B = V_B − V_A), so nothing needs the oracle.
- **Minimal fix:** Restate both pass rules as paired value differences ("decision value gain per dollar and per
  day"), with regret reported as a diagnostic. Alternatively, register each as a robust-regret gate under
  ADR-GYM-15 with its denominator.

## FE4-19 (low): BET-2 and PM-CON-06 send control-audit failures to a futility kill

- **Where:** `P01_lead.md:259`; `P6_lead.md:139`; `P4.md:2077`; `P4.md:1005-1006`.
- **Quote:** KILL-GYM-ACC is "NoMaterialBenefitAtPrecision: GATE-B6-ACC-01 futility → no mix-target promotion"
  (P4:2077). P4 itself says a failed control "opens an investigation of the fixture, model or solver, never of the
  objective" (P4:1006).
- **What's wrong:** A failed positive control, or an undetected FOIL-ACC-SREC, is an implementation or design defect,
  not a measured absence of benefit. Recording it as `NoMaterialBenefitAtPrecision` gives the wrong `FailureClass`.
  P4 gives GATE-GYM-FOIL-01 no kill arrow, while every neighbouring gate has one.
- **Minimal fix:** Add "→ KILL-GYM-2 (ImplementationDefect)" or a new KILL-GYM-CTRL to GATE-GYM-FOIL-01, and point
  BET-2 and PM-CON-06 at it. Keep KILL-GYM-ACC for B6 futility.

## FE4-20 (low): NC-GYM-1 has no `ControlClass`, but the gate it runs under requires one

- **Where:** `P4.md:514`; `P4.md:1004`.
- **Quote:** "| NC-GYM-1 legal f′cr control | BL-C2a's rule as a candidate | — | …" against "every row has a class
  (647)".
- **What's wrong:** As written, GATE-GYM-FOIL-01 refuses 647 on its own negative control.
- **Minimal fix:** Give NC-GYM-1 a class (for example, a `NegativeControl` variant, or `LegitimateBaseline` with an
  empty positive list), or exempt registered negative controls from 647.

## FE4-21 (low): In the L8 + foldover, two-factor interactions are aliased in triples, not pairs

- **Where:** `P4.md:330-331`.
- **Quote:** "the 16-run L8 + foldover is resolution IV (main effects clear of two-factor interactions, which stay
  aliased in pairs)".
- **What's wrong:** A 2^(7−3) resolution IV design has 21 two-factor interactions in 7 alias groups of 3.
- **Evidence:** `python3 -I` (scratchpad `fe4_c.py`). The L8 columns plus the full foldover give orthogonal main
  effects, and the 2FI alias group sizes are [3, 3, 3, 3, 3, 3, 3].
- **Minimal fix:** "… which stay aliased in seven groups of three".

## FE4-22 (low): The monitor calls its increments "predictable" when only the bets are predictable

- **Where:** `P4.md:1026-1028`; `P2.md:994-995`.
- **Quote:** "Each increment is predictable given the sealer's filtration at τ_j and has zero conditional mean under
  correct specification."
- **What's wrong:** X_c contains L_j, which is realized after τ_j. A predictable increment would be known at τ_j,
  and with zero conditional mean it would be identically 0. P2's `MonitorSpec` defines predictability correctly, as
  "each bet fixed from information strictly before the increment". The per-exposure τ_j inside a per-cluster
  increment also leaves the conditioning time for X_c undefined.
- **Minimal fix:** "Each bet λ_c is predictable (fixed before cluster c's first settlement); X_c has zero conditional
  mean given the filtration at the cluster's admission."

## FE4-23 (low): Rung L0 is defined as "Sim only", but Replay's ceiling is L0

- **Where:** `P4.md:1249`; `P4.md:1262`.
- **Quote:** "| `Replay` | none; hindcasts … | none | L0 | M1 on |" and "| L0 | Sim only | act on sealed worlds;
  nothing leaves | yes |".
- **What's wrong:** Replay has no sealed worlds, so its ceiling is defined in terms of an action it cannot take.
  Also, L0 ("act" in Sim) is not plainly below L1 ("read → prepare → propose"), which weakens the stated ordering
  of `AutonomyRung`.
- **Minimal fix:** Define L0 as "observe and compute only; no effect leaves any world". State that acting on sealed
  worlds is the Sim world's own scope at every rung.

## FE4-24 (low): P3B still uses the retired T1 tier notation as current

- **Where:** `P3B.md:1409`; `P3B.md:1435`; against `P4.md:1256-1257`.
- **Quote:** "signed by a human at T1 (P4 §28.5 class table)" and "(P4 §28.5: mix submittal, human signature T1)".
- **What's wrong:** P4 retires T0–T4 ("The earlier tiers T0–T4 are retired: … T1 → L1"), and IR-10 requires the
  scale to be named.
- **Minimal fix:** Replace both with "autonomy rung L1 (a named human signs)".

## FE4-25 (low): P3B and P4 describe different PC-GYM-4 cells

- **Where:** `P3B.md:1295-1296`; `P4.md:531-532`.
- **Quote:** P3B: "PC-GYM-4 selects it in a cell with costly consequences (stylized anchor: C ≈ $4.59M per event at
  s 512, b 0)". P4: "a Quality cell with costly consequences (C $300k per event, lab bias 500 psi, s 700, heavy low
  tail)".
- **What's wrong:** The two parts give one control two incompatible illustrative cells. Both defer the exact levels
  to GATE-QC-RECOMP-01, but an implementer seeding the M0 toy needs one cell.
- **Minimal fix:** Have P3B cite P4's provisional cell, or mark both as "illustrative; the levels come from
  GATE-QC-RECOMP-01" with one value set.

## FE4-26 (low): Foil ownership is circular and contradicts "P4 registers only its own rows"

- **Where:** `P4.md:729-730`; `P4.md:2145-2147`; `P3C.md:2027`.
- **Quote:** "Classes are the owning parts' (IR-26 L6): P3A for FOIL-KILN-*, P3B for FOIL-ACC-FLOOR, P3C for
  FOIL-CAP-* … P4 registers only its own rows". P4's register nonetheless has rows for FOIL-CAP-LIQ and
  FOIL-ACC-FLOOR. P3C's table cites "FOIL-CAP-LIQ (P4 §27.13)".
- **What's wrong:** No part other than P4 registers FOIL-CAP-LIQ or FOIL-ACC-FLOOR (`ids.py` and grep of the
  `^FOIL-` rows confirm this). P3C points back to P4 as the home. The owner of the class definition is therefore
  undetermined.
- **Minimal fix:** Either move the two register rows to P3C and P3B, or amend P4:729-730 to name P4 as the
  registering part for FOIL-CAP-LIQ and FOIL-ACC-FLOOR.

## FE4-27 (low): Two reduced token designs are mislabelled

- **Where:** `P4.md:835-836`.
- **Quote:** "Reduced designs: 12.096 B (20 hooks/day, 20 days), 9.504 B (10 hooks plus one epoch, 30 days),
  3.456 B (5 hooks, 20 days)".
- **What's wrong:** With 200 clusters, 6 conditions, 12,000 tokens per call and r = 2, the numbers are:
  - 20 × 20 gives 11.52 B, while 12.096 B needs 21 calls/day (20 hooks plus one epoch).
  - 5 × 20 gives 2.88 B, while 3.456 B needs 6 calls/day.
  - Only the 9.504 B label includes "plus one epoch".
- **Evidence:** `python3 -I`: calls/day × days × 1,200 × 12,000 × 2 / 10⁹ gives 21 × 20 = 12.096, 20 × 20 = 11.52,
  11 × 30 = 9.504, 6 × 20 = 3.456, 5 × 20 = 2.88 and 3 × (6 × 20) = 10.368.
- **Minimal fix:** "12.096 B (20 hooks plus one epoch, 20 days) … 3.456 B (5 hooks plus one epoch, 20 days)".

## FE4-28 (low): "quote life ≤ 15 min < veto" cannot hold when the veto window is 900 s

- **Where:** `P4.md:1377`; `P4.md:1727` (FX-ENV-EX-01, same class).
- **Quote:** "| Reassign or return a batched load | R1 | tens/day | `Human`; quote life ≤ 15 min < veto |" and
  "remaining age budget 780 s < veto window 900 s".
- **What's wrong:** For this class the veto window is 900 s = 15 min, so "≤ 15 min < veto" would require
  15 min < 15 min.
- **Minimal fix:** "quote life < veto window (900 s)", or state the intended separate bound.

---

## Checked null results (verified, not findings)

- **Economic contract:** FX-POST-IDENT-01 (m + (L − m) = L, with no variance halving); FX-DISC-01 ($181.8182 vs
  $190.9091); the §27.9 bridge formula and Δ; CVaR; the Cournot fixture; the f′cr margins (2.33 × 512 − 500 = 692.96);
  the toy-Pour margin cost (stated $394,717 at P4:500, recomputed $394,828 = 49,231 yd³ × 832.04 psi ×
  $170/2,204.62/8, a 0.03% rounding gap); the acceptance Monte Carlo (693 → 0.3394, 1525 → 0.00116).
- **Inference and sizing:**
  - Spending α_i, Σα_i and single-contrast multipliers 1.27/2.31/2.80/4.48.
  - The Bonferroni z values and the GATE-CON-BL-01 sizes (226/197/111, 275/239/135, ×1.2465 → 281/245/138, corners
    254/221/125, 2.35 CPU-h).
  - Pilot inflation 1.1164 and 1.2465 (χ², 79 df).
  - GATE-GYM-SIZE-01 (R_i = ⌈250/α_i⌉, the 283 cutoff, P(pass) 0.98/0.05/<10⁻⁶).
  - POSCTL (0.968/0.132), Clopper–Pearson 13.91%/4.95%/0.358, joint pass probabilities 0.2621/0.0687, and the
    monitor budget (0.0099 vs 0.634).
  - t_196, the FX-ALIAS-01/CONT-01 G values, and the strength-2 OA main-effect orthogonality.
- **Agency and surface:** GATE-REVIEW-01-CONC (lower bounds 0.902/0.798/0.493, P = 0.838); the GATE-AGENT-01
  probabilities; the 18.144 B token total and the LLM call counts; the FenceEligibility mapping; the refusal-code
  exit and register consistency (`ids.py`: no refusal row lacks a register row).
- **Retired concepts:** No live variance-halving, ObligationId-as-economic-identity, old (μ, s, N, edition, bias)
  cache key, "every foil must lose", different-discount-date or latent-truth conduct gate survives. Each mention is
  explicitly marked retired. Regret-as-decider survives only in FE4-18; T-tiers survive only in P3B (FE4-24).
