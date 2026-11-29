# FE1: fresh-eyes review of the lead files (v1.1, GPR integration)

- **Reviewer:** FE1. Read-only pass, 2026-11-29.
- **Files reviewed:** `plan_parts/P01_lead.md`, `P6_lead.md`, `P7_lead.md`, `APP_B_lead.md`, `APP_D_lead.md`,
  `APP_G_lead.md`, `APP_H_lead.md` and `planning/PLAN_SPINE.md`.
- **Sources treated as binding:** the IR-01…IR-26 rows (P01 §0.6), PLAN_SPINE.md, and the PART-REGISTERS rows.

**Method**
- Every PART-REGISTERS row was extracted: 1,996 rows, 217 of them GATE or INT.
- Every §41 gate was compared with its register row and its owning gate bullet, using `rg` and short `python3 -I`
  scripts.
- Every §43 bead was checked for the milestone of its gates, its dependencies, and coverage.
- §42 was checked against the P5A §31.4 atlas and the spine §S8 atlas.
- Every App D number was re-run with `integrate/gpr/scripts/lead/app_d_check.py`, plus one-liners for the rows the
  script does not cover.
- App G terms were checked against the `pub struct`/`pub enum` definitions in their owning parts.
- The retired-concept list was swept in all eight files.

**Checked and found clean (null results)**
- **App D arithmetic.** Every number reproduces: D.1–D.11, including CP 13.91% and 4.95%, n_req 88 and 117, LSF,
  SM and AM, 178.308 kJ/mol, KA-B6-CO2-01 and -02, refractory T* 5.92 months, bridge rounding, yields, CVaR, the
  chloride Θ values, and the DOE shares.
- **Other numbers.** GATE-CON-BL-01's 226/197/111 clusters become 281/245/138 at ×1.2465, at 2.352 CPU-h. RISK-14's
  2^53 µg ≈ 9,007 t, RISK-17's 58 M0 exit gates, LIFO $3,207.05, and POSCTL 0.968/0.132 also reproduce.
- **Bead ordering.** No bead depends on a bead of a later milestone.
- **Claim labels.** Every MOR claim status cited in these files matches `MOR_CLAIMS.jsonl`.
- **Retired concepts.** Each appears only as retired, except the two cases reported in FE1-11 and FE1-12:
  - $190.9091 and 58,666.7 lb appear only as the old values;
  - T1–T4 is the licence-tier notation;
  - MassLb, FMT-FA-CAP-1, 174, 811 and 815 are all marked retired;
  - KILL-FCST-1 is explicitly not tested at M1.

Findings are ordered by severity. Each one gives where it is, a quote, what is wrong, the evidence, and a fix.

---

## High

### FE1-01 (high): IR-07 forbids non-fixed-n gym promotion, which P4 and §41 admit
- **Where:** P01_lead.md:143 (IR-07).
- **Quote:** "Gym promotion is always fixed-n (ADR-GYM-08; C070 VERIFIED). … All other e-processes, GATE-POST-01's and the PIT dispersion monitor, only monitor and quarantine; they never promote".
- **What is wrong:** the binding ruling says gym promotion is *always* fixed-n. The owning ADR makes fixed-n the
  *default* and admits other preregistered designs through a gate, and §41.2 lists that gate as an M1 exit.
  - An implementer who follows IR-07 has no use for GATE-GYM-DESIGN-01 or refusal 644.
  - An implementer who follows P4 contradicts IR-07.
- **Evidence:**
  - P4.md:104–111 (ADR-GYM-08): "is the default … Another preregistered design is admitted per `TaskEquivKey` when GATE-GYM-DESIGN-01 shows it wins on expected time-to-decision at equal validity".
  - P4.md:821–823: "A group-sequential or e-process design is admitted for a `TaskEquivKey` only by GATE-GYM-DESIGN-01".
  - P4.md:194: `design: TestDesign /* FixedN default; GATE-GYM-DESIGN-01; 644 */`.
  - Register P4.md:1904: "other designs only via GATE-GYM-DESIGN-01".
  - P7_lead.md:60 lists GATE-GYM-DESIGN-01 at M1.
- **Fix:** "Gym promotion is fixed-n by default (ADR-GYM-08; C070). Another preregistered design is admitted per
  `TaskEquivKey` only by GATE-GYM-DESIGN-01, before the first admitted cluster (644)." Change "All other
  e-processes" to "Monitoring e-processes (GATE-POST-01's, the PIT dispersion monitor)".

### FE1-02 (high): WP-08 and BD-018 still put the M2 fsim worker at M1, the edge FX-MS-DAG-01 must refuse
- **Where:** P7_lead.md:151 (WP-08) and P7_lead.md:202 (BD-018).
- **Quotes:**
  - WP-08: "| WP-08 | Materials reader, matdb cards, KATs, upstream asks | §18, §32 | `fconc-materials`, `fconc-fsim-worker` (`workers/fsim/`) | M1 |".
  - BD-018: "| BD-018 | Materials reader, seed-v1 at a pin, cards, KATs (`fconc-fsim-worker` parity) | BD-017 | GATE-KAT-FSIM-01, GATE-MATDB-01 |".
- **What is wrong:** this is the third of the three pre-GPR unsatisfiable edges. §41's own introduction says it is
  fixed, but the package and bead tables still encode it. The M1 bead closes GATE-MATDB-01 through a crate that
  exists only from M2.
- **Evidence:**
  - P7_lead.md:19: "GATE-MATDB-01 at M1 runs through the oracle adapter, not the M2 `fconc-fsim-worker`".
  - P7_lead.md:277 (FX-MS-DAG-01): "M1 matdb worker … refuse".
  - PLAN_SPINE.md:385: worker `fconc-fsim-worker`, from M2.
  - P5A.md:198: "worker-fsim (M2)".
  - P5A.md:595: "from M2 the comparison runs through `fconc-fsim-worker`".
  - P5A.md:1051–1052: "At M1 the reference is frankensim's own `xtask matdb-pack` at the P-9 pin, run in the oracle closure; from M2 it runs through `fconc-fsim-worker`".
- **Fix:**
  - WP-08 crates: "`fconc-materials`; the oracle adapter (`oracle/fsim-matdb/`, dev)". Move `fconc-fsim-worker`
    to an M2 package, for example WP-16, or a new WP-08b at M2.
  - BD-018 title: "(oracle-adapter parity)".
  - Add an M2 bead for GATE-MATDB-01's worker leg (see FE1-07).

### FE1-03 (high): CAP-COMPANY and the R4 pack live only in M4 crates, but their gates run at M1–M3
- **Where:**
  - P7_lead.md:175 (WP-32): "`fconc-ledger`, `fconc-capital`, `fconc-company` | M1–M4".
  - P7_lead.md:63, :90 and :115: GATE-CAP-05 at M1, GATE-CAP-06 and GATE-CAP-07 at M2, GATE-CAP-08 at M3.
  - P01_lead.md:444, the CAP-COMPANY row: "ToyFixture M1 · IndependentVerifier M3 · FC-4 M4".
- **What is wrong:** the owning section puts the company optimizer, the mandate, `DecisionCard`, `PlanOfRecord` and
  the R4 pack computations in `fconc-company`, and that crate exists only from M4. The spine's module map
  (§S8) gives no M0–M3 crate a module marked "→ `fconc-company`" or "→ `fconc-capital`", and ADR-ATLAS-02 requires
  every module to carry its future crate. The gates that exercise this code therefore have no home crate at their
  milestones. GATE-MS-DAG-01 (ADR-ATLAS-06) must refuse those edges. The affected gates are:
  - GATE-CAP-08 (M3, "liquidity and options; CAP-COMPANY");
  - GATE-CAP-07 (M2): FX-CAP-CONE-03 replays a superseded `PlanOfRecord`;
  - GATE-CAP-06 and GATE-CAP-04 (M2 parts);
  - GATE-CAP-05 (M1);
  - GATE-BOOKS-KAT-01 (M1, KAT-CON-00…28 on the R4 pack).
- **Evidence:**
  - P3C.md:1670–1673: "`fconc-company` (M4), which holds: … `DecisionCard` and `PlanOfRecord` … the company optimizer CAP-COMPANY".
  - P3C.md:1201: "the concrete pack computations (R4 P1–P24), written as modules with their `fconc-company` (M4) boundary".
  - PLAN_SPINE.md:368, the `fconc-core` module list: `econ` holds the IR-14 types and toy fixtures only.
  - PLAN_SPINE.md:384: "M4 | `fconc-capital`, `fconc-company`". `rg company PLAN_SPINE.md` finds no other module.
  - P5A.md:535 (ADR-ATLAS-02) and P5A.md:547 (ADR-ATLAS-06): "may depend only on what has the required level by M".
  - Gate milestones: P3C.md:1749 (GATE-CAP-05 M1), :1753 (GATE-CAP-06 M2 toy), :1761 (GATE-CAP-07 M2), :1765
    (GATE-CAP-08 M3) and :1518 (GATE-BOOKS-KAT-01 M1).
- **Fix:** add module homes in spine §S8, for example
  - `fconc-gym::company` (→ `fconc-company`, M4) for the mandate, the PlanOfRecord, CAP-COMPANY and the pack;
  - `fconc-gym::capital` (→ `fconc-capital`, M4).

  List them in WP-32 and P3C §26.1, or move GATE-CAP-07, GATE-CAP-08 and GATE-BOOKS-KAT-01 to M4.

### FE1-04 (high): the glossary defines the specified-age strength lane as public; it is the tenant lane RL-TEN-STR
- **Where:** APP_G_lead.md:101.
- **Quote:** "| Specified-age strength lane | The public lane that forecasts strength at the specified test age. …"
- **What is wrong:** this misuses the id RL-TEN-STR. That lane is fed by tenant acceptance tests and opens in
  Shadow at M2. Calling it public routes tenant data, with `ObservedTenant` origin and CBI, into the public data
  lane's licence and milestone rules (M0, mirror). The definition also contradicts App G itself.
- **Evidence:**
  - P2.md:1059: "| RL-TEN-STR | tenant specified-age acceptance tests (IR-18; 28 d is one instance), Contract | before batching | Shadow from M2 …".
  - Register P2.md:1737.
  - APP_G_lead.md:18: "`RL-TEN-STR` (tenant)".
  - P01_lead.md:260 (BET-3): "the tenant specified-age strength lane carries real skill".
  - P01_lead.md:147 (IR-11): tenant Shadow opens at M2.
  - P6_lead.md:135: "The strength-forecast tenant lane (C083) needs only lab exports".
- **Fix:** "RL-TEN-STR, the tenant lane that forecasts each acceptance test at its protocol age from tenant lab
  exports (Shadow from M2). The forecast feeds decisions and is never the acceptance observation (IR-18; §10.5,
  §20)."

---

## Medium

### FE1-05 (medium): the M1 confirmation beads do not depend on the bead that admits their size, estimator and design
- **Where:**
  - P7_lead.md:213, BD-029 "M1 confirmation", depends on "BD-022…BD-028".
  - P7_lead.md:214, BD-030 (GATE-B6-ACC-01), depends on "BD-025, BD-026".
  - P7_lead.md:258, BD-051 (GATE-FCST-03), depends on "BD-010".
- **What is wrong:**
  - BD-064 (P7:220) closes GATE-GYM-SIZE-01, GATE-POST-02 and GATE-GYM-DESIGN-01. Each of these must pass before
    a gate's first campaign, or before its first admitted cluster. Neither BD-029 nor BD-030 depends on BD-064.
  - BD-030 also lacks BD-027, which closes the power preflight.
  - BD-051 lacks BD-069 (GATE-FCST-SIZE-01).
  - §43 says "dependencies, not numbers, give the order" (P7:272–273). The bead graph therefore lets an agent run a
    campaign and spend α on an unsized rule. It can also hit 637 or 644 at the first campaign.
- **Evidence:**
  - P4.md:1076–1079: "GATE-GYM-SIZE-01 (M1, before each gate's first campaign) … the rejection rule of GATE-CON-BL-01, GATE-B6-ACC-01 … A failing rule is replaced before α is spent".
  - P4.md:193–194: a `ConfirmationRequest` carries `estimator /* GATE-POST-02; 637 */` and `design /* … GATE-GYM-DESIGN-01; 644 */`.
  - P4.md:825: "A budget below n_req refuses 613 before any α is spent".
  - P2.md:1163: GATE-FCST-03 is "valid under any dependence given each test's size (GATE-FCST-SIZE-01)".
- **Fix:** BD-029 depends on "BD-022…BD-028, BD-064". BD-030 depends on "BD-025, BD-026, BD-027, BD-064". BD-051
  depends on "BD-010, BD-069".

### FE1-06 (medium): the M0 sealer fix in §41 is not reflected in the gate that owns it
- **Where:** P7_lead.md:15–16.
- **Quote:** "**M0 sealer.** It no longer depends on M1 crates. GATE-SEAL-01 at M0 covers admission, keys, commitments and the transcript only."
- **What is wrong:** the owning gate has no M0 restriction. It runs "M0; every milestone" with the full attack list,
  and that list includes FX-NONINT-01, which needs paired lab-bias worlds. Those worlds belong to the M1 quality
  world, and the fixture itself is owned by an M1 gate. The M0 atlas row gives the sealer only toy-world scoring.
  The edge is fixed in P7's prose, not in P4.
- **Evidence:**
  - P4.md:988–993: "GATE-SEAL-01 (M0; every milestone; before any receipt). ≥ 20 deterministic attacks … one authorized transcript at different hidden states (FX-NONINT-01)".
  - P4.md:269–270: FX-NONINT-01 is "paired worlds with lab bias 0 and 500 psi".
  - P4.md:994: GATE-GYM-NONINT-01, which owns FX-NONINT-01, is M1.
  - P7:154: `fconc-world::quality` is M1 (WP-11).
  - P5A.md:582: sealer M0 is "AP: admission, key custody, commitments, transcripts, receipts; TF: toy-world scoring".
  - Register P4.md:2037 has no stage.
- **Fix:** stage GATE-SEAL-01 in P4 §27.22.
  - M0: the admission, key, commitment and transcript attacks, with FX-NONINT-01 either on a toy world or deferred.
  - M1: the full battery, including FX-NONINT-01.

  List both stages in §41.1 and §41.2.

### FE1-07 (medium): §41 omits staged parts that the owning gates and registers name
- **Where:** P7_lead.md:3, which says "where a gate has staged parts, each part is listed at its own milestone",
  against the §41 tables.
- **What is wrong:** each part below is defined by its owner or register but is missing from §41. For these gates
  the generated §41, or GATE-MS-DAG-01, and the prose disagree.

| Gate | Owner / register stage | §41 lists | Missing |
|---|---|---|---|
| GATE-LEDGER-01 | "M0; projection service M1" (P2.md:1595; reg P2.md:1951) | M0 only (P7:36) | M1 (fsqlite projection) |
| GATE-CONS-01 | "M0 on types …; M1 with P3A §14 and P3B §18 kernels" (P2.md:1614; reg P2.md:1954) | M0 only | M1 (kernels) |
| GATE-QC-LB-01 | "M0 toy; M1 planted" (P3B.md:1723; reg P3B.md:2266) | M1 only (P7:62) | M0 (FX-QC-BRANCH-01…04) |
| GATE-MAT-BAL-01 | FC-1 at M1; thermal KAT 11 at M2 (P3B.md:489); FC-2 subset M2 (P3A.md:615) | M1 only (P7:58) | M2 (thermal, FC-2 subset) |
| GATE-MATDB-01 | "at M1 and M2" (P5A.md:1051; reg P5A.md:1807 "worker from M2") | M1 only | M2 (worker) |
| GATE-TWIN-CLOSE-01 | "M1/M2" (P5B.md:1155; reg P5B.md:1569) | M1 only (P7:68) | M2 |
| GATE-TWIN-LANE-01 | "M2–M4" (P5B.md:1178; reg P5B.md:1574) | M3 only (P7:118) | owner and §41 disagree |

- **Note on GATE-TWIN-LANE-01:** §41's M3 is the feasible one. The gate needs 12 first-publication months of
  RL-CON-01 and RL-CON-02, which have a ~75-day lag from a Day-1 tape, so it cannot pass before about month 14–15.
  The owner's "M2" should change.
- **Fix:**
  - Add "GATE-LEDGER-01 (fsqlite projection)", "GATE-CONS-01 (kernels)" and "GATE-QC-LB-01 (toy)" at the
    milestones above.
  - Add "GATE-MAT-BAL-01 (thermal, FC-2 subset)", "GATE-MATDB-01 (worker)" and "GATE-TWIN-CLOSE-01" to §41.3.
  - Change P5B's GATE-TWIN-LANE-01 stage to "M3–M4".

### FE1-08 (medium): kills that need tenant data are listed as milestone kills
- **Where:**
  - P7_lead.md:49: "**Kills tested at M0:** … KILL-UNIT-1 and KILL-CONS-1."
  - P7_lead.md:101: "… KILL-QUAL-SPEC, KILL-RMX-LEAK, …" at M2.
- **What is wrong:** both triggers are evaluated on tenant data. Tenant Shadow opens at M2, and §41 itself makes
  tenant-data gates not milestone exits (`NotRun{no_tenant}`). KILL-CONS-1 cannot be tested at M0. KILL-RMX-LEAK at M2
  depends on an export the program may never have.
- **Evidence:**
  - P2.md:1631–1632 (KILL-CONS-1): "exceeds 1% of monthly cement usage on a tenant's data".
  - P3B.md:1087 (KILL-RMX-LEAK): "On the first tenant, recoverable leakage is under $0.10/yd³".
  - P01_lead.md:147 (IR-11): tenant Shadow opens at M2.
  - P7_lead.md:22: the tenant-conditional list names only GATE-ID-ER-01 and GATE-RMX-RECON-01's tenant part.
  - P6_lead.md:36–38 (rule 9): a tenant export is an evidence clock.
- **Fix:** move KILL-CONS-1 and KILL-RMX-LEAK to the tenant-conditional list at P7:22 ("tested when a tenant export
  exists; `NotRun{no_tenant}` otherwise"), and remove KILL-CONS-1 from the M0 kills.

### FE1-09 (medium): "185 vs 88" is attributed to C081, but C081 reports 145 vs 69 and nothing derives 185
- **Where:**
  - P01_lead.md:143 (IR-07): "C081 measured 185 vs 88 (2.1×) in its fixture".
  - APP_D_lead.md:47: "The 2.1× anytime-valid factor (C081) is a fixture result: 185 vs 88 resolutions in that setup."
- **What is wrong:** C081 measured δ = 0.3 at one-sided α = 0.05: 145 against 69. Neither 185 nor 88 occurs in
  the C081 record or its reproduction output. The capsule only divides 185 by 88 and does not derive 185. The figure
  appears to be 88 × 2.10, so it is an extrapolation labelled as a measurement. GATE-FCST-SEQ-01 must "reproduce
  C081's 185 against 88" (P2.md:1147), a known answer with no source.
- **Evidence:**
  - `MOR_CLAIMS.jsonl`, C081: "At delta = 0.3 it is 145 vs 69 (2.10x)", with no "185" or "88" anywhere in the record.
  - `.mor/run-20261128T204029Z/repro/P02/eproc_iut_check.out`: only α = 0.05 rows (δ 0.3, τ 0.20: 145 vs 69).
  - `integrate/gpr/scripts/P2/nums.py:231–232`: `print("185/88 = %.4f" % (185 / 88))` only.
- **Recompute:** scratchpad `fe1_eproc.py`, `python3 -I`, seed 1.
  - Method: C081's boundary S_n² ≥ (n + 1/τ²)(2 ln(1/α) + ln(1 + nτ²)), used one-sided, with N(0.3, 1)
    increments, 20,000 paths, and the 80% stopping quantile.
  - At α = 0.05 it gives 155, 149 and 146 for τ = 0.15, 0.20 and 0.30, against fixed-n 69. That reproduces C081's
    145–153 within about 3%.
  - At α = 0.025 it gives 177, 170 and 168, against fixed-n 88: ratios 2.01, 1.93 and 1.91. None of them is 185.
- **Fix:**
  - Either cite "C081: 145 vs 69 at one-sided α = 0.05, δ = 0.3σ (2.10×)",
  - or add the α = 0.025 derivation as a capsule script, label it DERIVATION (not C081), and print its own value
    in IR-07, App D.2, P2 §10.3 and FX-SEQ-BENCH-01.

### FE1-10 (medium): the capsule's "stdlib only, re-runs on a clean checkout" claim is not true of the scripts shipped
- **Where:**
  - P6_lead.md:107–108: "They are run with `python3 -I`, use only stdlib, and their outputs are pinned in the disposition files."
  - P6_lead.md:109–111: GATE-CAPSULE-01: "A clean checkout re-runs every capsule script and reproduces every pinned output exactly".
- **What is wrong:** this is an overclaim. One script needs SciPy, five cannot run without arguments, and one depends
  on an absolute path on the author's machine.
- **Evidence:** all checks were run with `python3 -I`, and the -S check with `python3 -I -S`, on
  `integrate/gpr/scripts/`.
  - `P4/checks.py:4` imports `from scipy import stats` unconditionally. Under `python3 -I -S` it fails with
    `ModuleNotFoundError: No module named 'scipy'`.
  - DISPOSITION_P4.md:113 says "run with `python3 -I` (scipy)", and its one-liners at :123–135 import SciPy.
  - Five scripts exit 1 with `IndexError` on `sys.argv` when run without arguments: `P2/measure.py`,
    `P3C/ghgrp_label.py`, `P3C/widths.py`, `P5A/check.py` and `P5B/width.py`.
  - `P5B/undef.py:5` inserts an absolute host path to `planning/tools/integrate` into `sys.path`.
  - `P3B/recompute.py` uses SciPy only in a `try`, so it is fine.
- **Fix:**
  - Port `P4/checks.py` to stdlib, as `lead/app_d_check.py` does, or state that SciPy is a pinned capsule dependency.
  - Register the arguments for the five argv scripts in FMT-CAPSULE-1's run index, or mark them as tools outside
    the capsule.
  - Make `undef.py` resolve the path relative to itself.

### FE1-11 (medium): App B row 1 presents the withdrawn posting doctrine as current and maps the wrong gate id
- **Where:** APP_B_lead.md:14.
- **Quote:** "Price the tail, not the draw: sealed expected-cost posting, a two-sided foil gauntlet, KPI quarantine … | §27 ConsequencePosting and foils … | Became R-01's doctrine. The wizard's GATE-POST-UNBIASED-01 and GATE-FOIL-CON-01 became GATE-POST-01 and GATE-GYM-FOIL-01".
- **What is wrong:**
  - IW #1's posted-expectation scoring was withdrawn by GPR EM-01 (IR-14). The row still presents "expected-cost
    posting" as the doctrine that landed, with no note that it was withdrawn. "Two-sided foil gauntlet" is the
    untyped foil wording that IR-17 replaced.
  - Unbiasedness is GATE-POST-02's test, not GATE-POST-01's, so GATE-POST-UNBIASED-01 maps to the wrong id.
- **Evidence:**
  - P01_lead.md:150 (IR-14): "Four objects replace posted-expectation scoring … The old "posting halves variance" target is withdrawn".
  - P4.md:1040–1041: "The old TARGET that posted scoring has ≤ 0.5× the variance … (IW #1) is withdrawn … Variance reduction is GATE-POST-02's."
  - P4.md:1042: "GATE-POST-02 (M1): estimator admission per gate … (a) *Unbiasedness*".
  - Register P4.md:2052: GATE-POST-01 is "identity and discount fixtures; per-stratum calibration; budgeted e-process".
- **Fix:** last column: "Posting as a variance device was withdrawn (GPR EM-01; IR-14). `ConsequencePosting` is now
  one sealer-only exposure transition. GATE-POST-UNBIASED-01 maps to GATE-POST-02 (estimator admission). GATE-FOIL-CON-01
  maps to GATE-GYM-FOIL-01 with typed controls (IR-17)."

### FE1-12 (medium): App H defines a registry by the retired bare E[L] score
- **Where:** APP_H_lead.md:16.
- **Quote:** "| `registries/outcome_families.toml` | — | §27 | E[L | sealed state, act] per outcome family |".
- **What is wrong:** this is the retired concept of ConsequencePosting as a bare E[L] score. IR-14 replaced it with
  `ContingentValuation` under a `ConsequenceCacheKey`, the digest of the full conditional law, scored by a
  registered `EvaluationEstimator`. No owning part names this registry.
- **Evidence:**
  - P01_lead.md:150 (IR-14): "The consequence-cache key is the digest of the full conditional law".
  - P4.md:198–201: `ConsequencePosting { … family: OutcomeFamily, valuation: ContingentValuation, law: ConsequenceCacheKey }`.
  - P4.md:406: `ContingentValuation … value /* E[d(T)/d(t)·L | F_t] */`.
  - `rg outcome_families plan_parts/` finds only APP_H_lead.md:16.
- **Fix:** "outcome families with their registered conditional laws (`ConsequenceCacheKey`) and admitted
  `EvaluationEstimator`s. Values are sealer-only `ContingentValuation` (IR-14; §27.9)". Alternatively, drop the row
  and fold it into the gym registry that P4 names.

### FE1-13 (medium): spine §S10 still puts the f′cr floor in 101–119 and gives all of 120–159 to P3C
- **Where:**
  - PLAN_SPINE.md:414: "| 101–119 | Conduct gates (… tolerance, f′cr floor, permit; 116 …) | P3B (§19–§20) |".
  - PLAN_SPINE.md:415: "| 120–159 | Regulatory status and carbon semantics (B6's 120–150 kept) | P3C (§23–§24) |".
- **What is wrong:** this contradicts binding IR-02. The f′cr floor refusal is 131, and 130–132 belong to P3B §20
  inside P3C's 120–159 block. A generator that follows the spine would mint an f′cr code in 101–119, or assign 131 to P3C.
- **Evidence:**
  - P01_lead.md:138 (IR-02): "FCONC-REF-130…132 keep B6's numbers and belong to §20 … They sit inside the 120–159 block. There is no second f′cr code in 101–119".
  - P3B.md:1666: FCONC-REF-131 `FcrBelowFloor`.
  - Registers P3B.md:2255–2257 (130–132, §20.11).
  - No 101–119 register row is an f′cr code (P3B.md:2172–2182).
- **Fix:** remove "f′cr floor" from the 101–119 row, and add "(130–132 are P3B §20's; IR-02)" to the 120–159 row.

### FE1-14 (medium): thirteen §41 exit gates, and three staged parts, have no bead that closes them
- **Where:**
  - P7_lead.md:180: "'Done when' names the gate or artifact that closes the bead".
  - P7_lead.md:200, :229 and :245: the exit beads require "§41.n all green".
- **What is wrong:** no bead's "Done when" names any of the following, so the exit reviews cannot close from the
  bead graph.
  - M0: GATE-FA-02 and GATE-PROV-01.
  - M1: GATE-BOOKS-KAT-01, GATE-FRESH-01, GATE-ID-MIX-01, GATE-LAB-01, GATE-MAT-COST-01, GATE-MAT-RANK-01 and
    GATE-SPINE-RT-01.
  - M2: GATE-GYM-BUNDLE-01, GATE-MAT-DATA-01, GATE-QC-VC-01 and GATE-SPEC-01.
  - Staged parts with no bead at their milestone:
    - GATE-ENV-01 at M0 ("example decode", P7:44). BD-013 (P7:196) defers it: "GATE-ENV-01 and GATE-ROBOT-01 close at M1 in BD-032".
    - GATE-ECON-01 at M1 (P7:60). BD-054 covers only the toy leg.
    - GATE-TWIN-CAP-01 held-out at M2 (P7:92). BD-034 covers only the first pass.
- **Evidence:** `grep -n <gate> P7_lead.md` restricted to the bead table (lines 182–271) returns nothing for each of
  the 13 gates.
- **Fix:** add each gate to the bead whose title already covers it:
  - GATE-FRESH-01, GATE-SPINE-RT-01 and GATE-ID-MIX-01 to BD-021 or BD-022;
  - GATE-MAT-COST-01 and GATE-MAT-RANK-01 to BD-024;
  - GATE-LAB-01 to BD-030 or BD-066;
  - GATE-BOOKS-KAT-01 to BD-071;
  - GATE-FA-02 and GATE-PROV-01 to BD-061 or BD-011;
  - GATE-GYM-BUNDLE-01 to BD-037;
  - GATE-QC-VC-01, GATE-SPEC-01 and GATE-MAT-DATA-01 to BD-074 or a new M2 quality bead;
  - "GATE-ENV-01 (example decode)" to BD-060;
  - "GATE-ECON-01 (M1)" to BD-064;
  - "GATE-TWIN-CAP-01 (held-out)" to BD-042.

---

## Low

### FE1-15 (low): App B's milestone column disagrees with §41 and the owners in four rows
- **Where and quotes:**
  - APP_B_lead.md:17 (#4): "M0 expressivity, M1".
  - APP_B_lead.md:18 (#5): "M1 court, M2 variance and matching".
  - APP_B_lead.md:27 (#14): "M3–M4 (GATE-TP-01, GATE-CAP-02)".
  - APP_B_lead.md:28 (#15): "M2 (GATE-REG-01…04, GATE-INC-01)".
- **What is wrong and evidence:**
  - GATE-GYM-EXPR-01 is M1 (IR-12, P01:148: "GATE-GYM-EXPR-01 runs at M1, the first point at which `fconc-gym`
    exists"; P4.md:1093; P7:60).
  - GATE-QC-MATCH-01 is M1 (P3B.md:1721; P7:62).
  - GATE-TP-01 is M2 (P3C.md:1592–1593 "M2."; P7:89).
  - GATE-REG-01, -02 and -03 are M1 (P3C.md:765–773; P7:65). Only GATE-REG-04 is M2.
- **Fix:** #4 "M1 (GATE-GYM-EXPR-01)"; #5 "M1 court and matching, M2 variance"; #14 "M2 (GATE-TP-01), M4
  (GATE-CAP-02)"; #15 "M1 (GATE-REG-01…03), M2 (GATE-REG-04, GATE-INC-01)".

### FE1-16 (low): the PX-ACC range in App G is wrong, and the spine's convention does not cover PX-ACC-25 and -26
- **Where:** APP_G_lead.md:15: "`PX-ACC-01…25` (accounting; R4's PX-CON renamed)". Also PLAN_SPINE.md:56.
- **What is wrong:** the renamed R4 set is 01…24. Numbers 25 and 26 are new, and the register's range is 01…26. The
  spine says new exploits use `PX-<AREA>-nn`, but §25 minted PX-ACC-25 and -26.
- **Evidence:**
  - P3C.md:1610: "R4's exploits PX-CON-01…24 are renamed PX-ACC-01…24".
  - P3C.md:1628: new PX-ACC-25 and PX-ACC-26.
  - Register P3C.md:2320: GATE-BOOKS-PX-01 "PX-ACC-01…26".
  - Registers P3C.md:2346–2348.
- **Fix:** App G: "`PX-ACC-01…24` (R4's PX-CON renamed) plus PX-ACC-25 and -26 (new; §25.9)". Spine §S3: "new ones
  extend their family's numbering (e.g. PX-ACC-25) or use `PX-<AREA>-nn`".

### FE1-17 (low): the App G definition of a foil drops the legitimate baseline's dominance-fixture loss
- **Where:** APP_G_lead.md:46: "a Legitimate baseline must win its positive control (§27.13; IR-17)".
- **What is wrong:** IR-17 requires two things: the positive-control win and the dominance-fixture loss. Read
  alone, the glossary lets a legitimate baseline pass without its dominance fixture.
- **Evidence:**
  - P01_lead.md:153 (IR-17): "a legitimate baseline may win, has a positive control, and must lose its dominance fixture".
  - P4.md:211: `LegitimateBaseline { positive: …, dominated: Vec<FixtureId> }`.
  - P4.md:510–511: "wins PC-GYM-4; loses FX-CTRL-MAX-DOM-01".
  - APP_H_lead.md:55.
- **Fix:** "… a Legitimate baseline may win, must win its positive control and must lose its dominance fixture".

### FE1-18 (low): the App G definition of run-out uses pre-IR-14 vocabulary and only one terminal class
- **Where:** APP_G_lead.md:57: "| Run-out | Settlement of posted obligations past the season window: stepped, never an NRV stock mark in coupled networks (R-09) |".
- **What is wrong:** "posted obligations" is the vocabulary of the withdrawn posting model. "Stepped" is one
  `TerminalClass`, while IR-14 makes the run-out adaptive and asset-complete.
- **Evidence:**
  - P01_lead.md:150 (IR-14): "The terminal is asset-complete, with an adaptive run-out".
  - P4.md:202–205: `RunOut { …, settled: Vec<CashFlowId> /* actual cash at actual dates */ }`, and
    `TerminalClass { ExactRunout, SteppedRunoff, TabulatedMark, ResidualContinuation, Excluded }`.
  - P4.md:637–638: "the run-out doubles, up to the class's registered cap".
- **Fix:** "Settlement of open exposures after the window, at actual cash dates, by the registered `TerminalClass`.
  The run-out doubles while the residual bound overlaps the threshold (§27.12). It is never an NRV stock mark in
  coupled networks (R-09)."

### FE1-19 (low): the App H registry list omits GPR registries, and its foils row points at the wrong table
- **Where:** APP_H_lead.md:5–28, and APP_H_lead.md:17: "`registries/foils.toml` | … | foils and their required behaviour (H.4)".
- **What is wrong:** the owning parts name registry files that H.1 omits:
  - `atlas.toml` (FMT-ATLAS-1, which feeds GATE-MS-DAG-01);
  - `fa_capabilities.toml` (IR-26 L2);
  - `release_contracts.toml` (IR-24);
  - `closure.toml` and `capsule/` (FMT-CAPSULE-1);
  - `warnings.toml`, `fence_eligibility.toml`, `terminal_inventory.toml`, `releases.toml`,
    `relationship_bases.toml` and `unstable_features.toml`.

  Separately, the foils row sends readers to H.4 for "required behaviour", while H.4 says the behaviour lives in P4
  §27.13.
- **Evidence:**
  - `rg -o 'registries/[a-z_/]+'` over the parts: for example P5A.md:507 (`atlas.toml`), P3C.md:1199
    (`fa_capabilities.toml`), P6_lead.md:86 (`registries/capsule/`).
  - APP_H_lead.md:49–50: "Each foil's `ControlClass` and required behaviour are in P4 §27.13's typed register, which is canonical".
- **Fix:** add the missing rows with their owning sections, and change the foils row to "foils with their
  `ControlClass` (P4 §27.13, canonical; H.4 maps old ids)".

### FE1-20 (low): two kill-list gaps in §41
- **Where:** P7_lead.md:49 (M0 kills) and P7_lead.md:121–124 (M3 kills).
- **What is wrong:**
  - GATE-SEAL-01 is an M0 exit gate (P7:41), and its kill is KILL-GYM-SEAL. That kill first appears at M1 (P7:72).
  - KILL-FA-LOOP has an M3 trigger, "V34 unproven at M3", but it is listed only at M2 (P7:99).
- **Evidence:**
  - P4.md:988: "GATE-SEAL-01 (M0; every milestone …) → KILL-GYM-SEAL".
  - P4.md:1108.
  - P3C.md:1597–1598: "`InsufficientEvidence` if V34 is unproven at M3".
  - Register P3C.md:2321.
- **Fix:** add KILL-GYM-SEAL to "Kills tested at M0" (and at every milestone). Add "KILL-FA-LOOP (V34 leg)" to the
  M3 kills.

### FE1-21 (low): BET-5 places GATE-TWIN-IDENT-01 at M2
- **Where:** P01_lead.md:262: "GATE-TWIN-CAP-01, GATE-TWIN-FLOW-01, GATE-TWIN-IDENT-01 (M2)".
- **Evidence:**
  - P5B.md:1115: "`GATE-TWIN-IDENT-01` (M0 toy, M1 real operators …)".
  - Register P5B.md:1566: "M0/M1".
  - P7:39 and :68.
- **Fix:** "GATE-TWIN-IDENT-01 (M1), GATE-TWIN-CAP-01 (M2 held-out), GATE-TWIN-FLOW-01 (M2)".

### FE1-22 (low): P6 §36.4's KILL-FCST-1 example differs from §10.7, which governs
- **Where:** P6_lead.md:68–72.
- **Quotes:**
  - `FailureClass` example: "InsufficientEvidence".
  - Residual exit: "GATE-FCST-01 and GATE-CAL-01 pass".
  - Reentry: "a re-registered lane that clears GATE-FCST-03".
- **What is wrong:**
  - §10.7 reads the class from the evidence, so it can also be NoMaterialBenefitAtPrecision, ModelInvalid,
    ImplementationDefect or ProhibitedAction.
  - The residual exit is GATE-FCST-01 alone.
  - Reentry is a new registration on fresh prospective data with fresh α.
- **Evidence:**
  - P2.md:1168–1180: "The class is read from the evidence, never assumed … Residual exit criteria: the tape stays witnessed with 0 late registrations (GATE-FCST-01). Reentry: a new registration under a new or the same `LearningProtocol`, on fresh prospective data with fresh α".
  - P01_lead.md:140 (IR-04): "where the wording differs, §10.7 governs".
- **Fix:** copy §10.7's fields, and label the class "read from evidence (planning default InsufficientEvidence)".

### FE1-23 (low): the early signal in PM-CON-05 names GATE-FENCE-01 for months 2–3
- **Where:** P6_lead.md:138: "Months 2–3: GATE-SEAL-01, GATE-DATA-01 (licence tiers), GATE-FENCE-01".
- **Evidence:** GATE-FENCE-01's first part is M1, month 6 (P7:64, "ingest and join rows"). Its detector rows are M3
  (P7:113). GATE-SEAL-01 and GATE-DATA-01 are M0 (P7:40–41).
- **Fix:** "Months 2–3: GATE-SEAL-01, GATE-DATA-01. Month 6: GATE-FENCE-01 (ingest and join rows)".

### FE1-24 (low): spine §S10 says codes 260–267 keep register rows, but none exists
- **Where:**
  - PLAN_SPINE.md:448–449: "Retired or withdrawn codes keep their register rows: 174 …, 811 and 815 …, 260–267 (IR-13)."
  - PLAN_SPINE.md:418: "260–269 unassigned (IR-13)".
- **What is wrong:** this is a refusal-registry bookkeeping inconsistency only. The IR-13 ruling itself is not
  questioned. Codes 174, 811 and 815 have retired or withdrawn rows. No part registers FCONC-REF-260…267, and the
  owners call the block unassigned, so a generator following the spine expects rows that do not exist.
- **Evidence:**
  - The register extract has no `FCONC-REF-26x` row.
  - P5A.md:400: "Block 260–269 is unassigned; it held the retired rider codes (IR-13)".
  - P5B.md:326.
  - Rows for 174, 811 and 815: P2.md:1863, P5B.md:1548 and P5B.md:1552.
- **Fix:** either add retired rows for 260–267 to P5A §30.9's register, or delete "260–267 (IR-13)" from the
  retained-rows sentence.

### FE1-25 (low): WP-21 puts PX-ACC and books at M3 in `fconc-fa-bridge`, but the books gates start at M1
- **Where:** P7_lead.md:164: "| WP-21 | Books: three ledgers, PX-ACC, the FA bridge | §25, §35 | `fconc-fa-bridge` | M3 |".
- **What is wrong:**
  - GATE-BOOKS-KAT-01 and GATE-BOOKS-CHANGE-01 are M1 (P7:63).
  - GATE-BOOKS-PX-01 (PX-ACC) and the other books gates are M2 (P7:89; BD-044 at P7:237).
  - No work package covers books at M1–M2.
- **Evidence:**
  - P3C.md:1338–1340 (ADR-BOOKS-09): "M1: synthetic invariant proofs and KATs … M2: conditional offline admission, FC-1 sampled fidelity. M3: the `fconc-fa-bridge` crate".
  - P3C.md:1186: the projection lives in `fconc-ledger::journal`.
- **Fix:** WP-21 milestone "M1–M3". Crates: "`fconc-ledger::journal`, `fconc-runtime::fa_bridge` (→
  `fconc-fa-bridge` M3)", plus the pack-module home from FE1-03.
