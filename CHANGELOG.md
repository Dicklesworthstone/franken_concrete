# Changelog

All notable changes to the FrankenConcrete plan and its issue graph.

## Scope and method

- **Scope window:** from the first input (the deep-research brief, 2026-11-27).
- **The "versions" below** are versions of the plan and its issue graph, then rows of code by the bead that brought
  them. None is a software release.
- **No git history before publication.** The work happened in one directory with no repository, and the first commit
  imports it whole (see [Repository](#repository)). **No git tags and no GitHub Releases exist.**
- **Evidence used, in order of trust:**
  1. the dated operator log [`planning/PLAN_LOG_2026-11.md`](planning/PLAN_LOG_2026-11.md);
  2. the integration rulings IR-01 to IR-29 in plan §0.6
     ([`planning/plan_parts/P01_lead.md`](planning/plan_parts/P01_lead.md));
  3. the review dispositions under [`planning/integrate/`](planning/integrate/);
  4. the issue graph [`.beads/issues.jsonl`](.beads/issues.jsonl).
- **Times** are the operator log's local times.
- **Line counts** are of the assembled plan, which tracks how its scope grew.

## Version Timeline

| Version | Date | Plan size | What changed | Record |
|---|---|---|---|---|
| Inputs | 2026-11-27 | — | Deep-research brief and result for US cement and concrete | [`deep_research_prompt.md`](deep_research_prompt.md), [`deep-research-result-chatgpt.md`](deep-research-result-chatgpt.md) |
| Research | 2026-11-28 | — | Scope ruling; studies R2–R7; public-data catalog; evidence case; Brenner passes; idea wizard; audited claims | [`planning/research/`](planning/research/), [`MOR_CASE.md`](MOR_CASE.md) |
| v1.0 | 2026-11-28 | 9,498 lines | First assembled plan from the spine and parts; reviews R1–R2; IR-01–IR-12 | [`planning/PLAN_LOG_2026-11.md`](planning/PLAN_LOG_2026-11.md) |
| v1.0 + IR-13 | 2026-11-28 | 9,394 lines | Owner correction: the licence-rider gate removed everywhere; agent provenance added | Plan §0.6 IR-13 |
| v1.1-draft | 2026-11-29 | 16,065 lines | External deep review integrated: 98 findings, IR-14–IR-26; 122 → 215 gates | [`planning/integrate/gpr/DISPOSITION_LEAD.md`](planning/integrate/gpr/DISPOSITION_LEAD.md) |
| v1.1-draft, fresh eyes 1 | 2026-11-29 | 16,416 lines | 107 findings; IR-27 F01–F27; one rule for insufficient evidence at an exit | [`planning/integrate/fresh_eyes_v11/DISPOSITION_FE.md`](planning/integrate/fresh_eyes_v11/DISPOSITION_FE.md) |
| v1.1-draft, fresh eyes 2 | 2026-11-29 | 17,748 lines | 79 findings; IR-28 G01–G12; the one milestone-exit rule | [`planning/integrate/fresh_eyes_v11/round2/DISPOSITION_R2.md`](planning/integrate/fresh_eyes_v11/round2/DISPOSITION_R2.md) |
| v1.1-draft + IR-29, beads | 2026-11-29 | 17,759 lines | Plan turned into a 439-bead `br` graph; IR-29 (gate-record format, BD-090, two deps); 12 polish rounds | [`planning/integrate/beads/README.md`](planning/integrate/beads/README.md) |
| first code (BD-090) | 2026-11-29 | — | Cargo workspace on stable 1.95; `fconc-core::gaterec` (FMT-GATEREC-1) and the e2e harness; BLAKE3 lifted from FrankenSim | [`crates/fconc-core/CONTRACT.md`](crates/fconc-core/CONTRACT.md) |
| governance checks (BD-004) | 2026-11-29 | — | `xtask` check-scope, check-contracts, check-layers, check-modules; `registries/atlas.toml`, `refusals.toml`, `gates.toml` | [`xtask/CONTRACT.md`](xtask/CONTRACT.md) |
| refusal registry (BD-004) | 2026-11-29 | — | `registries/refusals.toml` imported from App. I (425 codes); `fconc-core::refusal` generated from it; `xtask check-refusals` (GATE-REF-01 registry leg); 37 names and 76 fix hints authored; IR-30 | [`xtask/CONTRACT.md`](xtask/CONTRACT.md) |
| lift check (BD-012) | 2026-11-29 | — | `xtask check-lifts` (GATE-LIFT-01) over committed git-object proofs; SHA-256 lifted from franken_mining; SHA-1 | [`xtask/CONTRACT.md`](xtask/CONTRACT.md) |
| units, money, time (BD-005) | 2026-11-29 | — | `fconc-core::{units, money, time}` (plan §8); `registries/bridges.toml`; `xtask check-units` (GATE-UNIT-01: 59 planted basis errors, 12 controls, 4 × 10⁶ bridge round trips); 16 codes registered to `fconc-core` | [`crates/fconc-core/CONTRACT.md`](crates/fconc-core/CONTRACT.md) |
| stable check (BD-011 leg) | 2026-11-29 | — | `xtask check-stable` (GATE-MAIN-STABLE-01): toolchain pinned to 1.95.0, `fconc-core` built on it, 0 feature attributes in `fconc-*` (515) | [`xtask/CONTRACT.md`](xtask/CONTRACT.md) |
| core breadth (parallel session) | 2026-11-30 | — | `fconc-core` exact arithmetic, typed IDs, civil calendars, evidenced prices and FX, lossless decimals, claim limits, and `acceptance` (f′cr, specimen protocols, criterion, obligation algebra) | [`becde39`](https://github.com/Dicklesworthstone/franken_concrete/commit/becde394ac5143ca7c0dc2d12b0dc780a1d3c101)…[`008bb65`](https://github.com/Dicklesworthstone/franken_concrete/commit/008bb65bc2d6e486746aa0f634d51a58f322736d) |
| kill registry, acceptance gates | 2026-11-30 | — | `registries/kills.toml` with KILL-UNIT-1's disposition in GATE-UNIT-01's record; `xtask check-fcr`, `check-criterion`, `check-obligations` (GATE-QUAL-FCR-01, GATE-QUAL-CRIT-01, GATE-QC-LB-01 M0); `acceptance::stats` (FX-QC-SDINT-01); `check-tz` (GATE-TZ-01); `check-qty` (GATE-QTY-EXACT-01); `check-ot-verbs`, `check-ot-crates` (GATE-OT-01, M0); `check-core-closure` (GATE-CORE-01); `check-ticket-limit` (GATE-TICKET-LIMIT-01); `check-atlas-dag` (GATE-ATLAS-DAG-01); `check-fa-link` (GATE-FA-02); `check-capsule` (GATE-CAPSULE-01, reproduction half); `check-closure` (GATE-CLOSURE-01, production and test) | [`xtask/CONTRACT.md`](xtask/CONTRACT.md) |
| owner decisions, forecast witness (BD-001, BD-002a) | 2026-12-01 | — | `registries/owner_decisions.toml` (the four Week-1 rulings, dated); `tools/week1/witness.py`, an RFC 3161 client and standard-library token verifier; `mis_preledger.py`, `c30_preledger.py`, `statcan_preledger.py` and `msha_preledger.py` for RL-CON-01/02/04/07/08; 392 registrations witnessed by DigiCert before their cutoffs | [`tools/week1/PRELEDGER.md`](tools/week1/PRELEDGER.md) |
| planted backdates, BLS calendar (GATE-ANCHOR-01) | 2026-12-02 | — | `tools/week1/anchor_gate.py` and `xtask check-anchor`: 392 of 392 registrations re-verified and counted before their cutoffs, 30/30 planted backdates uncounted, 12/12 controls counted; `preledger.RELEASES` pins BLS PPI release times, closing a self-chosen-cutoff gap on RL-CON-03 | [`9434a7b`](https://github.com/Dicklesworthstone/franken_concrete/commit/9434a7b01c46174b42e8da2fa44e8c3cccb5dd35) |
| Day-1 tests as a gate (GATE-FCST-01) | 2026-12-02 | — | `tools/week1/fcst_gate.py` and `xtask check-fcst`: the three primary lanes and RL-CON-08 registered with baselines and witnesses, 0 late; each Day-1 TestSpec's test, α family (Σ = 1/40), δ_min, futility, re-estimation and size receipt checked, every Day-1 row witnessed before its lane's earliest cutoff | [`0877d2d`](https://github.com/Dicklesworthstone/franken_concrete/commit/0877d2d6d754931795b943f839443fdfc5979a6b) |
| Notice 2026-50 pinned and read (GATE-REG-06) | 2026-12-02 | — | IRB 2026-36 pinned in `archive/regulatory/`; `FX-REG-NOTICE-01.json` records a `VerifyAgainstSource` reading (19 verbatim quotes with section anchors) and the §45Q routes (Subpart RR; the IRS safe harbor's seven conditions; ISO 27916 EOR; ISO 27914 comments only); `xtask check-reg-notice` re-proves every quote and pin | [`f5b787b`](https://github.com/Dicklesworthstone/franken_concrete/commit/f5b787b172f5b0ba9652fd1cfa86b7f1b60c78b7) |
| conservation ledger as a gate (GATE-CONS-01, M0) | 2026-12-02 | — | `xtask check-cons`: 10⁶ seeded commits against `fconc_ledger::conservation` and an independent oracle in 1/2520-mol ticks (364,280 balanced accepted, 635,720 refused 226, 0 audit differences); FX-CONS-CALC/CAPTURE/SCALE, FX-WATER-01..03 and FX-QTY-ALLOC/MOIST answered by the real ledger | [`15917f4`](https://github.com/Dicklesworthstone/franken_concrete/commit/15917f4266e06d43860f23a88ae2209c5708437f) |
| exposure postings as a gate (GATE-POST-01, M0 toy) | 2026-12-02 | — | `xtask check-post`: `fconc_core::econ`'s exposure book on 4 outcome-family profiles × 10⁴ seeded paths against an integer oracle (140,154 exposures, 480,321 events, 0 differences); FX-POST-IDENT-01 pathwise, recognition-date twins, 16 planted invalid-event kinds refused atomically; FX-DISC-01 $181.8182 | [`9f65d81`](https://github.com/Dicklesworthstone/franken_concrete/commit/9f65d814fbb18399b81d8f2bf5155a0e6cedfa64) |
| Eq. H-3 and kiln species as a gate (GATE-KILN-SPECIES-01, M0) | 2026-12-02 | — | `xtask check-kiln`: Eq. H-3 parsed from P2, P3A §14.4 and App D to one tree that equals `fconc_core::kiln::h3_factor` on 10⁴ seeded assays (IR-22); 10⁴ seeded feeds close Ca, Mg, C, O exactly; KAT-KILN-03/04, KA-CON-21 and FX-KILN-CALC/CAPTURE/BIAS | [`150d636`](https://github.com/Dicklesworthstone/franken_concrete/commit/150d636e400361d9d1253d873a6c2a782372dcae) |
| Proper scores as a gate (GATE-SCORE-01, M0 in part) | 2026-12-02 | — | `xtask check-score`: the Brier score is proper on the step-0.02 grids, the quantile score converges to CRPS (FX-SCORE-CRPS-01's three values), 20 improper registrations refused 244, 10⁴ seeded quantile/WIS/categorical scores equal xtask's arithmetic; the log score is not built | [`8f072f7`](https://github.com/Dicklesworthstone/franken_concrete/commit/8f072f743b9677e7a75d2c06b3a972b43f9a377a) |
| No-laundering rules as a gate (GATE-CLAIM-01, M0 in part) | 2026-12-02 | — | `xtask check-claim`: the ADR-CLAIM-03 order on all pairs and triples; NL-1/NL-2 on 10⁵ generated provenance DAGs; NL-9 admission (208/407/404/206/202); INV-ENV-1's decision-grade floor and reason order; FX-EVID-NL1, FX-ORIGIN and FX-ENV-EPI-01's reasons; NL-3/FX-VERIFY not built | [`8341045`](https://github.com/Dicklesworthstone/franken_concrete/commit/8341045d39137906c05bb346315ee00e10793abb) |
| The ledger rebuilt by a second verifier (GATE-LEDGER-01, M0 in part) | 2026-12-02 | — | `xtask check-ledger`: journal, CAS and MMR rebuilt by xtask's verifier from CONTRACT.md on 2,000 seeded journals; export/import, durable and archive rebuilds equal the live projection; 12 planted breaks (4 forgeries) refused 222; fenced writers 224; rolled-back checkpoint 239; conserved Sim projection rebuilt after each reopen; certificates and the second ISA not built | [`33e17ae`](https://github.com/Dicklesworthstone/franken_concrete/commit/33e17ae672f6cb8d8bf023b9c29838016979a797) |
| A writer killed mid-publish (GATE-CRASH-01, M0 journal and CAS in part) | 2026-12-02 | — | `xtask check-crash`: 400 SIGKILLs of a real durable-store writer at random times; every state Clean or interrupted (0 false Corruption), the prior or the new frontier, recovery verified, half the recoveries killed too; planted root and row flips 222, older checkpoint 239; per-boundary kills need the private observer | [`df12eaa`](https://github.com/Dicklesworthstone/franken_concrete/commit/df12eaa277557efe45145e52ac4de051cdd48496) |
| The confidentiality label (GATE-CONF-LATTICE-01) | 2026-12-02 | — | new `fconc_core::conf` (product ConfLabel, union join, readers, 702 fence, 408 Declassify) under the owner's new-module ruling; `xtask check-conf`: 64 labels exhaustively, 10⁵ property pairs, FX-CONF-JOIN/FENCE | [`25f0d94`](https://github.com/Dicklesworthstone/franken_concrete/commit/25f0d942d8e43f2874d86141f5a7a8c47e2e1f77) |
| Three-valued regulatory logic (GATE-REG-05, M0 toy) | 2026-12-02 | — | new `fconc_core::status` (Kleene paths, bitemporal conditions, watch, enforcement); `xtask check-reg-tri`: 3⁹ table and every smaller shape, FX-REG-TRI-01's 20 bindings | [`78807d3`](https://github.com/Dicklesworthstone/franken_concrete/commit/78807d3ab3a9754a91e29189a6193326f36c6e80) |
| The UnmodeledRisk wrapper and Good–Turing (GATE-UU-01, M0 toy) | 2026-12-02 | — | new `fconc_core::uu`; `xtask check-uu`: FX-UU-GT-01..03 and FX-UU-COMBO-01; 235/236/402 | [`d61e4df`](https://github.com/Dicklesworthstone/franken_concrete/commit/d61e4df2970c1313f6c1ff06a01fd10a46fd7291) |
| Recorded determinations (GATE-DETERM-01, M0 toy) | 2026-12-02 | — | new `fconc_core::determ`; `xtask check-determ`: FX-DETERM-01, 233/234, bitemporal revocation, flags false | [`d61e4df`](https://github.com/Dicklesworthstone/franken_concrete/commit/d61e4df2970c1313f6c1ff06a01fd10a46fd7291) |
| The identity evidence score (GATE-ID-CONF-01) | 2026-12-02 | — | new `fconc_core::identity`, a registered float kernel; `xtask check-id-conf`: 10⁵ sets against xtask's formula, FX-ID-CONF-01..06 | [`248f3c6`](https://github.com/Dicklesworthstone/franken_concrete/commit/248f3c6d53b9ba8ff33cb67ea3cce2aa25c852c3) |
| Identifiability is not contraction (GATE-TWIN-IDENT-01, M0 toy) | 2026-12-02 | — | new `fconc_core::twin`; `xtask check-twin-ident`: FX-TWIN-IDENT-01..06 under six priors | [`248f3c6`](https://github.com/Dicklesworthstone/franken_concrete/commit/248f3c6d53b9ba8ff33cb67ea3cce2aa25c852c3) |
| The protocol run-out (GATE-QC-PROT-01, M0 toy algebra) | 2026-12-03 | — | `xtask check-qc-prot`: FX-QC-AGE-01..03 and 4 × 1,000 seeded run-outs on `fconc_core::acceptance`'s `report_horizon`; 132 and 860 | [`c1fa4e4`](https://github.com/Dicklesworthstone/franken_concrete/commit/c1fa4e4b92e279267573019781e2ec78e697b1be) |
| Exposure identity and the cache key (GATE-POST-03, M0 toy) | 2026-12-03 | — | new `fconc_core::cachekey` (20-field ConsequenceCacheKey, TriggerCountKey, 639); `xtask check-post-03`: FX-EXPO-CHAIN/CLAIM/PROJ-01 and FX-CACHE-MUT-01 | [`c1fa4e4`](https://github.com/Dicklesworthstone/franken_concrete/commit/c1fa4e4b92e279267573019781e2ec78e697b1be) |
| No verdict types in the wire (GATE-STACK-01, M0 scan leg) | 2026-12-03 | — | `xtask check-stack`: every `fconc-wire` declaration lexed against 25 verdict words; planted `enum Verdict` caught | [`c1fa4e4`](https://github.com/Dicklesworthstone/franken_concrete/commit/c1fa4e4b92e279267573019781e2ec78e697b1be) |
| The economic boundary (GATE-ECON-01, M0 toy) | 2026-12-03 | — | new `fconc_core::boundary` (group ledger, EnterpriseValue, EquityValue, debt NPV); `xtask check-econ`: FX-ECON-BORROW/CONSUME/ATCOST/ENDDRAW/RECON/ENTITY-01, 641 | [`3295d5d`](https://github.com/Dicklesworthstone/franken_concrete/commit/3295d5d1cb439d1b174895ea60b7d0943d1746cd) |
| The capacity measure on the twin's paths (GATE-TWIN-CAPM-01) | 2026-12-03 | — | new `fconc_core::capest` (CapacityEstimate; ingest, export, identify); `xtask check-twin-capm`: FX-TWIN-CAPM-01..04, 166/171/162 and the P2 §8.7 registry check | [`7de1c4b`](https://github.com/Dicklesworthstone/franken_concrete/commit/7de1c4b2eab215633148d99ad2bfcc302ca0a433) |
| The old-chain optima recomputed (GATE-QC-RECOMP-01, M0 toy in part) | 2026-12-03 | — | `tools/recomp/qc_recomp.py` and `xtask check-qc-recomp`: 30/30 stylized numbers reproduced under superseded_chain, each recomputed under the corrected contract's toy; floor binds 4/12 cells (was 1/12); three items pending | [`7d8a40e`](https://github.com/Dicklesworthstone/franken_concrete/commit/7d8a40ef1d0684f3bc3a68316281a32c6adf9c8d) |
| The recompute completed (GATE-QC-RECOMP-01, M0 toy) | 2026-12-03 | — | all nine scope items, 37/37 reproduced: KILL-QUAL-1 flip margin, EM-24 ranges under dependence, 30-test probabilities under bias and AR(1); FX-QC-BRANCH-03, FX-EXPO-CHAIN-01; kill-threshold citations | [`915ef82`](https://github.com/Dicklesworthstone/franken_concrete/commit/915ef821d658a5fa03f8a2dbdc16de1805e0981f) |
| The lane planning record (GATE-DATA-RHO-01, M0 in part) | 2026-12-04 | — | ALFRED first-print audit of RL-CON-03's six PPI series (2015-03..2026-10, gaps named); n_req 117, planning n_eff 28-41 at month 24; all three lanes DescriptiveOnly{InsufficientEvidence}; USGS audit pending | [`89ecd3b`](https://github.com/Dicklesworthstone/franken_concrete/commit/89ecd3b440c789ece6ef647abc30c0582f1ff993) |
| Working toward one green commit (BD-091, BD-103) | 2026-12-22 | — | `tools/head_green.py` runs every check at one commit; seven confirmed defects repaired, each with a test; the sealer compiles again. No whole run is green yet | §38 |
| Forecasts that owe work, and the first scores (BD-092, BD-093) | 2026-12-22 | — | `tape_due.py`, `settle.py`; Canadian ready-mix for October: the forecast beat its baseline in 2 of 3 provinces and lost on average; one BLS edition missed for good | §38 |
| Durable captures and real rights (BD-094, BD-095) | 2026-12-22 | — | `objects.py`; five missing files recovered or recorded as lost; every right in `sources.toml` cites a stored terms page, and 18 made-up digests are gone | §38 |
| The first closed loop, as a toy (BD-098, BD-099) | 2026-12-22 | — | `crates/fconc-world` and `fconc gym play\|compare\|env`: a ready-mix day that an outside program can run | §38 |
| A year of measured weather at the plants (BD-112) | 2026-12-22 | — | `archive/twin/weather.json` and `archive/twin/weather/`: the nearest complete NOAA station for 99 of 100 plants, 83 stations, every hour of 2023; wrong readings that passed NOAA's checks left out and counted; compared with NOAA's daily extremes. `fconc twin weather` prints a day and how fast concrete dries, and `gym loads` takes its air | §44.25 |
| The concrete of each load on that day (BD-110) | 2026-12-22 | — | `fconc gym loads`: batch weights, slump, temperature and yield stress from published measurements, `unknown` outside them | §38 |
| The twin meets real places and real physics (BD-102, BD-106, BD-107, BD-109, BD-111) | 2026-12-22 | — | 100 cement plants with their 2023 emissions, 212 terminals, the fly ash of 206 power plants, 20 months of cement shipments by state, prices and construction spending by month, one named kiln tested blind on another, two instrumented columns | §38 |
| The sealer measures who asks (BD-096, in part) | 2026-12-22 | — | no flag says "separated" any more: the sealer has the client create a file and looks at its owner. Its own clock, pins at every admission, results held back until due, 16 scores a campaign, closed campaigns stay closed, confirmations with hidden cases of their own; 36 numbered attacks on the running program. Never tried from a second user account: GATE-SEAL-LIVE-01 is `NotRun` | §38 |
| Surfaces that tell the truth (BD-100) | 2026-12-22 | — | `doctor` asks the sealer; `fconc-verify release` hashes the file and takes its gates from the registry; `ledger recover-apply`; `readme_examples.py` and `counts.py` check the READMEs | §38 |
| The least haul of cement (BD-113) | 2026-12-23 | — | `archive/twin/haul.json` joins USGS's districts and states, customs districts, plant positions and county populations; `fconc twin haul` finds the least ton-kilometres that move January to August 2026, proves them, and shows what the loss of a district or port adds. Checked against customs records (fits in part), 2023 prices (does not), USGS's areas inside five states (7% of tons misplaced) and ready-mix jobs (the haul hardly changes). `xtask check-twin-haul` (GATE-TWIN-HAUL-01) compares two solvers | §44.26 |
| Where concrete is mixed (BD-114) | 2026-12-23 | — | `archive/twin/readymix.json`: 8,677 places with a ready-mix code and a permit in force, from EPA's registry; EPA's repeats merged by address and distance; set against Census's establishments and the plants that reported to OSHA, which show plants too many in some states and too few in others. `fconc twin readymix` lists a state or a county. `xtask check-twin-rmx` (GATE-TWIN-RMX-01) | §44.27 |
| A dispatch day on a real map (BD-115) | 2026-12-23 | — | `archive/twin/ground.json`: seven ready-mix plants in Bexar County, Texas, the 300 block groups where homes were built since 2020, and the shortest way along Census's streets between them. `--ground san-antonio` on `fconc gym play\|loads\|compare\|env`; views give each order's road distances | §44.28 |
| Sites that test each load's slump (BD-116) | 2026-12-23 | — | `--slump-test yes` on `fconc gym play\|loads\|compare\|env`: a site takes only concrete within an inch of the ordered slump, adds water to a stiff load once and refuses what is still off; slump loss and water's effect from published truck-mixer tests | §44.29 |
| US-sized orders (BD-099) | 2026-12-23 | — | `--orders us` on `fconc gym play\|loads\|compare\|env`: 26 to 45 orders of 29 yd³ in 10-yard trucks, which give the average US load of 2023, instead of one Saudi plant's 10 to 17 orders of 77 yd³. How the sizes spread is assumed | §44.10 |
| Sites that are ready late (BD-099) | 2026-12-23 | — | `--late-sites yes` on `fconc gym play\|loads\|compare\|env`: a site is ready about 10 minutes after the ordered time, on average. The mean comes from 176 small pours measured in Hong Kong; 118 larger ones test the result, and `day.py match` prints the comparison | §44.10 |
| A better dispatcher (BD-108) | 2026-12-24 | — | `--dispatcher punctual` on `fconc gym play\|loads`, and `--first`, `--second` on `compare`: the rolling planner, but it plans the loads in the order in which they must leave. On the 200 reported days it earns $45,203 a day against $39,252, and goes 69% of the way from `nearest` to the ceiling instead of 48%. By the Python reference | §44.22 |
| Cement from its weather (BD-009) | 2026-12-24 | — | Lanes RL-CON-01-WX and RL-CON-02-WX: a rule that forecasts a month's cement from its working days, NOAA's rain and cold, and the reports before it, against a baseline that has a range. November 2026 is registered and witnessed, under tests at 1/360. On past months its loss is 39% (destinations) and 24% (origins) below the first lanes' rule | §44.17 |
| What a change would have done to US cement (BD-117) | 2026-12-24 | — | `archive/twin/shock.json` and `fconc twin shock`: a state takes more or less, or a district's kilns stop, in the last twelve months of USGS's reports. A map from distance and the totals of 2015 guesses the shipments since with an error of 7.14%, against 9.74% for the nation's growth. A ton of clinker lost has gone with 0.40 t less shipped over six months since 2016, and 0.62 t before. Who makes up for a stopped kiln is not settled and not claimed | §44.30 |
| Cement that went by rail (BD-118) | 2026-12-24 | — | `archive/twin/rail.json` and `fconc twin rail`: tons from region to region in 2021 to 2024, each with its standard error, from the Surface Transportation Board's public waybill sample. If cement is used where it leaves the train, the map behind `twin shock` lacks 6.7% to 9.5% of these tons a year, and a map without distances 47% to 56%. The bills are a quarter above what the railroads themselves reported per ton, so they are no shipper's prices | §44.31 |
| What it costs to bring cement to a county (BD-119) | 2026-12-24 | — | `archive/twin/route.json` and `fconc twin route`: dollars per ton by truck, train and barge from 94 plants and 31 ports through 268 terminals to 3,108 counties, on measured roads, tracks and rivers. The rates are USDA's for grain and the waybills' mean for cement. By them the train was the cheaper way for only 16% to 20% of the cement that took it, so they are no shipper's prices | §44.32 |
| How a kiln stops and starts (BD-120) | 2026-12-24 | — | `archive/twin/stops.json` and `fconc twin stops`: 427 stops of two real kilns by the hour, from their filings to EPA, how long each kiln took to come back, and the yearly hours of 244 kiln stacks. The longer a kiln stood, the longer it took to come back. Two old kilns in New York are no sample of the country's, and the record does not say why a kiln stopped | §44.33 |
| How much cement lies in stock (BD-121) | 2026-12-24 | — | `archive/twin/stock.json` and `fconc twin stock`: days of cement and clinker in stock at the end of each month from 2005 to 2023, for 18 districts, from USGS's yearly counts and the months between them. In four cold districts the stock usually rises to spring and falls to autumn. Elsewhere no season is sure, and nobody has counted the months. `--kilns` shows a real year's stock as if some kilns had stood still | §44.34 |
| How long cold concrete needs for a strength (BD-129) | 2026-12-25 | — | `archive/twin/ripe.json` and `fconc mix wait`: from a mix's strengths at 73 °F and the temperature of the concrete, the days until a needed strength is there, and with room for 18% less. Nurse and Saul's rule with a datum of 32 °F, compared with three others on 243 tests from five public reports; on 113 cold ones it is off by 14.8%, no nearer than the usual rules, but it told far too much in 2 of them and those in 7 and 23. Nothing is told for the first hours, for the last tenth of the strength in warm concrete, or outside 41 to 106 °F | §44.42 |
| Units, wet and dry mass, and the JSON form of a quantity (BD-032, BD-056) | 2026-12-27 | — | `fconc units convert\|explain\|bridges`: an amount or a rate in another unit, exactly; a mass in another moisture state, with the free water that wet sand brings to a batch; the volume that a mass yields; and every registered way between two bases with its reason. The library behind them had been used by gates alone. `FMT-QTY-1` holds an amount with its whole basis in a file, and `FMT-QUANT-1` the receipt of each rounding. | §8.3, §8.11 |
| When to run a cement plant's mills by the price of electricity (BD-141) | 2026-12-27 | — | `fconc mill hours --input FILE`: the cheapest hours for a mill that fills a silo, when each hour has its own price, with the cost of a start, an amount to keep back and hours in which it must stand. `fconc mill year`: what that would have saved on California's day-ahead prices of 2025 and 2026 (`archive/twin/power.json`, two areas, each hour since October 2023), with breakdowns: 11.0% of the energy's wholesale cost for a mill that runs 75% of the time, 20.7% at 60%, 3.0% at 90%. The numbers of the plan were chosen on the 15 months before. Knowing every price would add about a point. No plant's bill: no charges for wires or for the highest load, and the breakdowns and the cost of a start are assumed. | §44.54 |
| One plant's sales miss the plan by more than a region's (BD-142, BD-144) | 2026-12-27 | — | `fconc kiln year` and `fconc kiln stock` let sales miss as all plants of a region together did, which is too little for one plant. Both now tell in `one_plant` what comes out if sales also miss as the output of single plants missed their region's: 1,050 years of a plant from EPA's reports (`plants` in `archive/twin/kiln_year.json`). A plant should lie between the two answers. In the examples a plant in its overhaul runs short in 326 plays instead of 206, and an April overhaul leaves 96,397 tons short instead of 75,019; what a better week or a larger store saves stays about the same. The older fields are unchanged. | §44.55, §44.57 |
| When a cement plant's kiln should have its yearly overhaul (BD-142) | 2026-12-27 | — | `fconc kiln year --input FILE`: plays the plant in the file through 200 made-up years with each week as the start, and tells how much cement its stock could not give, what is in stock at the end of each month, and what other clinker stores would change. The kiln stops as a real one did, and sales miss the plan as 18 regions' did (`archive/twin/kiln_year.json`). For the example with Michigan's season an overhaul from 5 April leaves two and a half times as much cement short as one in January; for the one without a season no date matters. It does not tell when real kilns stand: a simple rule for that was tried and did worse than one fixed date. | §44.55 |
| What a mill costs on a tariff that charges for the highest load (BD-143) | 2026-12-27 | — | `fconc mill bill --input FILE`: the mean cost of a mill's year on a tariff whose periods have a price and a charge for the month's highest load, with random breakdowns, and the rule that costs the least: with what in the silo the crew should start the mill. The example has the real rates of Riverside, California, for 2027: a mill of 6,000 kW that runs 75% of the time pays $5,460,848 a year if it runs until the silo is full, 13.5% less if it never runs on-peak and 14.6% less by the cheapest rule. The answer is exact, not played with drawn luck. The plant's other load, taxes and fixed fees are not in it, and no bill has been held against it. | §44.56 |
| Whether a cement plant's stock lasts from today on (BD-144) | 2026-12-27 | — | `fconc kiln stock --input FILE`: plays the plant in the file through the next 365 days, 1,000 times, from what is in its stores today, with its planned overhaul and the clinker it has bought. It tells in how many plays cement runs short, by when and by how much, the stock at the end of each month, what another week for the overhaul would change, and on which days a shipload that is still on offer would help. In the example 38,023 tons are short with the overhaul from 15 February and 79,863 with the planned one from 5 April. A plant in its overhaul runs short in 206 plays with a ship of clinker and in 946 without it. For the first plant a ship helps about equally on any day from 19 April to 13 September, and not at all in winter. The count of plays is no chance, and no plant has been held against it. | §44.57 |
| Where cement comes ashore (BD-145) | 2026-12-28 | — | `archive/twin/docks.json` and `fconc twin docks`: 212 docks for cement, with what the Corps of Engineers says that their silos hold (136 docks) and how fast a ship is unloaded (78), the ships that surely lay there for cement in 2023, and customs' tons by month beside them. The stays come from NOAA's ship tracks of all 365 days: 271 calls, half of them longer than 111 hours. Nine ships whose tons customs tells landed 60 to 169 tons an hour, half of them 110 or less, far below the surveys' rates. A rule by which ships wait for room in the silos failed on real ships and was left out. No ship is named. The tracks do not say what a ship carried, so the calls are only a part, and barges are missing. Most of the Corps' surveys have no date. | §44.58 |
| What cement and concrete cost to make (BD-146) | 2026-12-29 | — | `archive/twin/cost.json` and `fconc twin cost`: what US plants spent on materials, fuels, power, pay and the rest for a ton of cement and a yard of ready-mixed concrete in 2022, from the Economic Census beside USGS's tons and price; what a ton that is not made loses ($89.81 to $93.06), and with `--tons-not-made` what a shortage costs; shares, wages and the price of power for 25 states with cement plants and 51 places with ready-mix producers, null where Census withholds them. Three rules, written down first, leave the count of 2017 with shares alone. | §44.59 |
| FrankenSim's first run (BD-109, BD-111) | 2026-12-28 | — | `workers/fsim` compiled for the first time, against FrankenSim at `8bf7fbe`, and solved two real columns and two real kilns in three dimensions. 29 of its 30 tests passed, clippy and rustfmt too: exact cooling and adiabatic answers, heat in equal to heat out, half a degree Fahrenheit (rms) from the numpy model at each of 32 thermometers. The 30th holds the tables of errors in `CONTRACT.md` to the program, and these could only be written now; it passed in the next run. Against the thermometers the columns' centres are 17 and 18 °F too cold in the mean, and a kiln that the model was not fitted to is 82 °C too cold on its shell | §44.23, §44.24 |
| What to measure before a thick pour (BD-109) | 2026-12-29 | — | `fconc twin heat --case austin-column-8` has `what_moves_it`: each of 13 inputs of the column model changed alone. A tenth more heat in the cement warms the centre's peak by 7.3 °F, and a tenth more wind, sunlight or conductivity by 1 °F or less. `tools/twin/heat_moves.py` works it out with the numpy model, which agrees with FrankenSim within half a degree. Nothing is fitted to a thermometer. | §44.23 |
| FrankenSim's columns and kilns in the command line (BD-109, BD-111) | 2026-12-28 | — | `fconc twin heat`: the solutions of `workers/fsim` for two real bridge columns and two real kilns beside every published measurement, hour by hour or metre by metre, with how far off each is. They were computed on FrankenSim at `8bf7fbe`, where all 31 of the worker's tests pass, and are kept in `archive/twin/fsim/` with the digest of each file that made them. The difference between centre and corner, from which thick concrete cracks, was 80.7 and 89.1 °F and was computed as 60.2 and 68.9, the unsafe side like the centre itself. `xtask check-twin-heat` and `check-twin-kiln` hold the solutions to the pass rules of GATE-TWIN-HEAT-01 and GATE-TWIN-KILN-01. The column solver can be advanced one hour at a time (`section::Section`), so that a page can solve a column while it is shown. | §44.23, §44.24 |
| A ledger is to be signed every 31 days, and what is missing is told with its date (BD-008, BD-010) | 2026-12-28 | — | `fconc ledger anchor` refuses (225) a time stamp more than 31 days old at `--as-of`. Until now it did so only with `--within`, which still sets another number. `held.within_days` tells the number used. `twin terminals`, `twin plants` and the README said "no source gives" and "nobody publishes"; now they say what was searched and when. One of these sentences had become false: no source was said to give a terminal's capacity, and `twin docks` tells what the silos of 136 docks hold. |
| Long calculations have a budget and an end (BD-008) | 2026-12-28 | — | `fconc_core::kernel::KernelCtl` (ADR-SUB-07): the kernels that play many days or years count their steps and can be stopped, without knowing a clock. `gym compare`, `gym day`, `mill bill`, `mill year`, `kiln stock` and `kiln year` now end after the seconds that the registry gives them (624), or after `--timeout-s`, and tell no part of an answer. Until now nothing enforced those seconds. `gym compare` has 300 instead of 30. `replay` gives a command a whole day. |
| The README has an index, and its sections an order (BD-100) | 2026-12-28 | — | 110 sections stood in the order in which they were written. Now an index at the top leads to each by what one wants to do, in nine groups: concrete, ready-mix plants, cement plants, the industry, the gym, forecasts, proof, the project and how to begin. The sections follow in that order, their text unchanged but for two sentences. `tools/readme_examples.py` fails when a section is missing from the index or out of order | §44.11 |
| Overhauls of several kilns (BD-142) | 2026-12-28 | — | `fconc kiln year` takes a plant with 2 to 5 kilns (`tons_per_day_each`) and tells in `ways` whether their overhauls should lie together, in turn or apart, with the best weeks for each and what the caller's dates give (`starts_each`). For one plant with two kilns and little storage, half a year apart halves the shortage under Florida's season and makes it half as large again under Michigan's. Answers for one kiln are the same, with `ways` null. | §44.55 |
| How far a rule has got, and what binds because of it (GATE-REG-01, GATE-REG-02, BD-035 in part) | 2026-12-28 | — | `registries/regulatory_instruments.toml` and `fconc reg status`: twelve federal rules, laws and standards that touch cement and concrete, each with its stage, stays, delays, pauses, editions and proposals on any day since June 2002, by what was known on any day, and what binds because of them. A proposal binds nobody and stands under `watch`; `--if-final` shows what would change if it were made final. Every quote is held to its stored document. `xtask check-instruments` holds the plan's twelve cases, `check-pending` that nothing pending binds. | §23.9 |
| Whether the program's own help is enough to work with it (GATE-ROBOT-01, BD-032 in part) | 2026-12-28 | — | `crates/fconc-cli/tests/outside/docs_client.py` knows `fconc` only from `robot-docs` and `capabilities` and does 20 tasks with it: 11 the usual way, 6 from a refusal or a slip to the answer, 3 about the version of an answer or a file. `xtask check-robot-docs` runs it and hides one word of the help for each task, where it must stop. With the help as it was it did 18, for `gym env` and `twin plants` left out what the other two need. `mill hours` did not name the fields of its hourly rows, and a command in quotes was answered with itself. All are mended. The client did 20 of 20 on the program of 9a61329 with the new texts put into its help. |
| A sealer that an agent with `sudo` could read (BD-096 in part) | 2026-12-29 | — | The live test of the sealer checks that a second user can't read the key, take the socket's place or stop the program. It did not check whether that user can become the administrator without a password, who can do all of it. It does now, first of all. `tools/seal_host.sh` gives the sealer an account of its own on a Mac, and stops where `sudo` asks for no password. Nobody has run it yet, and GATE-SEAL-LIVE-01 stays `NotRun`. | [`crates/fconc-sealer/CONTRACT.md`](crates/fconc-sealer/CONTRACT.md) |
| `mill bill` and `gym day` answer sooner (BD-143, BD-108) | 2026-12-28 | — | The answers stay the same to the last digit. `mill bill` was the slowest command, 12.1 s on Linux. It now works out a whole row of the silo at once, does not work out twice what a start does not change, and keeps its memory from hour to hour: 1.8 s. Its steps, written again in Python, gave the same 62 million values as `reference/mill_bill.py` on 460 made-up mills under three rules each, and the same example year. `gym day` with 800 loads on each of 10 days had no answer after 600 s. Its planner now leaves out the pairs of a truck and a load that a lower bound already rules out, and it takes 21 s, or 229 s for 100 days. | [`crates/fconc-world/CONTRACT.md`](crates/fconc-world/CONTRACT.md) |
| Every mistake in a command is named (BD-032 in part) | 2026-12-28 | — | 1,656 commands with one certain mistake each, made from the registry's examples, on the program of 9a61329: all were refused, but `robot-docs twin pour surplus` was asked "Did you mean twin pour?", an option before any command was called the unknown command "", and `refusal explain` did not say which word was too many. All three now name the word. A test in `tests/registry_examples.rs` tries the same mistakes on every command. |
| Which safety agency a workplace is under (GATE-REG-03, BD-035 in part) | 2026-12-28 | — | `archive/twin/agreement.json` and `fconc reg jurisdiction --facts FILE`: MSHA or OSHA for each workplace of a site, by the words of their agreement of 1979, which is stored as OSHA prints it. It compares the agency that somebody names, says what the agreement leaves open and who settles it, and with two days adds the federal limits on silica dust under each agency. An owner or an industry code is refused (150), and so is an agency named without the facts that decide (151). `xtask check-jurisdiction` holds the plan's cases and the clauses' words. | §23.9 |
| The CO2 of a plant's kilns by EPA's rule (GATE-CO2-01, BD-035 in part) | 2026-12-28 | — | `archive/twin/carbon.json` and `fconc kiln carbon --input FILE`: a year's CO2 of a cement plant's kilns from its own records, by the equations of 40 CFR 98 subparts H and C, with the biogenic part apart. It tells what each number that nobody measured is worth, which fuels of a large kiln still need their measured carbon or heat, how far a stack's instrument is from the sums, where the plant stands among EPA's quarters of 2019, and the numbers that 98.86 asks for. A kiln with the fuels of the average US dry kiln of 2023 gives off 0.855 t for a ton of clinker, 63.6% of it from the stone. Only masses are told, no CO2-equivalents, and it is no report to EPA. `xtask check-process-co2` holds the plan's four numbers. | §24.9 |
| Whether the second kiln's overhaul can wait (BD-144) | 2026-12-28 | — | `fconc kiln stock` takes a plant with 2 to 5 kilns (`tons_per_day_each`, `now_each`, `starts_each`) and tells in `moves`, for each kiln, what another week for its overhaul would change while the others keep to the plan. In the example one of two kilns is in its overhaul until 21 February: 23,541 tons are short if the other follows at once, and about 8,000 if it waits until August. Answers for one kiln are the same, with `moves` null. | §44.57 |
| What a load leaves over (GATE-MKT-02, BD-035 in part) | 2026-12-28 | — | `fconc recon margin` takes the materials that the scale weighed, the truck's hours and other costs off what each batch, order and customer was billed, or off what the contracts say (`--revenue agreed`), for simulated loads. The plan's three loads come out to the cent: $491.80, $323.80, and $267.30 for a small one that was billed $913.00 and got $30.00 back. The small one leaves the most for a cubic yard and the least for an hour of its truck. What is not known keeps a batch open and out of every sum. A second program (`tools/recon/margin.py`) answers the same four books, and `xtask check-price-replay` holds the code to the plan. | §22.9 |
| Thick pours beside mixes that lost no heat (BD-126) | 2026-12-29 | — | `fconc twin pour` sets its rule beside nine mixes that the Bureau of Reclamation let harden without losing heat (`checks.lossless`). They were not used for a fit. The rule is 18.0 °F too hot for them in the mean, so in a very thick pour it errs on the hot side; the published equations miss them by 8.0 °F. Half slag warmed the concrete as much as cement alone, half fly ash by a third less. A fit to the mixes and the pours together was tried blind and missed its bars, so the command keeps its numbers. | §44.39 |
| A dispatcher that allows for its own thinking (BD-031 in part) | 2026-12-29 | — | `fconc gym compare --think-time yes --second-allows yes`: `rolling` and `punctual` plan from the second in which their answer takes effect, and send what the next answer would send late. With 5,000 tokens of thought `rolling` earns 31,902 dollars a day instead of 12,754, and `punctual` 40,374 instead of 25,794, on the 200 reported days. Off by default. The Rust planner, written out in Python, made the same 93,484 decisions as the reference. | §28.6 |
| Thinking takes time in the gym (GATE-TIME-01, BD-031 in part) | 2026-12-28 | — | `--think-time no\|half\|yes\|double` on `fconc gym play\|loads\|compare\|env`: the simulated day goes on while a dispatcher thinks, 30 seconds for an answer and 0.05 for each token. A program outside can send its thoughts with a step, and can't say how long it took (328). `gym compare` lets either side think longer. Off by default, and every earlier answer stays. `xtask check-think-time` plays a kept transcript again. | §28.6 |
| Days with many partly emptied trucks go through (BD-022) | 2026-12-27 | — | `fconc load returns` refused later hand-overs with 172 when some ten trucks had come back weighed in whole pounds and been emptied in part: the exact cost shares of all loads together need more than 128 bits. Cost now closes exactly for each load. If the shares of all loads do not add up, the two totals are rounded load by load and `cost_totals_rounded` says so. The fault was found with 2,000 made-up days; `fixtures/returns/busy_day.json` shows it. | §44.18 |
| 18 refusals and one gate sentence leave M0 (BD-097) | 2026-12-27 | — | By the owner's answer, a refusal that guards what does not exist yet belongs to the unit that first needs it, and the lab closure belongs to GATE-LAB-01. Five other refusals stay, because their rule holds in another form | §44.8 |
| What a claim is worth on a day, and one refusal with the rest beside it (BD-006) | 2026-12-27 | — | `fconc claim assess --plant ID [--as-of DAY] [--taken-for QUANTITY] [--for show or decide]`: the claim about a cement plant's reported CO2 as it stood on that day, over the real claims of the 100 plants in the table, and whether that use is allowed. `fconc_core::claim_day` computes the state and the class to show from the claim and from what was known by then, with a digest for a decision to keep, and puts all failures of one input into the plan's fixed order: the first is the refusal, and `also_failed` now lists the others. | §7.8, §11.3 |
| No key in a captured address (BD-003) | 2026-12-27 | — | `xtask check-mirror` refuses a user name or a key in any address of the public capture manifest, and names it without repeating it. None has one | §33.3 |
| A dispatch day of your own, played many times (BD-140) | 2026-12-27 | — | `fconc gym day --input FILE`: your plants, trucks, orders and drives, played 10 to 1,000 times by one of the gym's dispatchers with other loading, driving and pouring times each time. For each order the first pour, the crew's waiting, pauses above its limit, refused loads and the end, on half of the days and on nine in ten; a timetable; the same days with 60 to 120% of the trucks. Up to 800 loads, where `dispatch plan` proves the best plan for a few. A load limit must be given, none is assumed. The spread of the times is from Hong Kong and Colombia, and no real day has been held against it. The Rust and the Python twin give the same figures | §44.53 |
| What an early break says about the 28-day test (BD-139) | 2026-12-27 | — | `archive/twin/early.json` and `fconc quality early`: from a break after 1 to 14 days, the strength to expect at 28, how likely it is to be low, and which early break would have been enough. Fitted on 3,202 pairs of breaks of the same sample from seven years of Tennessee's weekly cylinder lists. What is still to come is an amount and not a percentage: weak and strong concretes gained 1,254 to 1,430 psi after 7 days. On contracts that it had not seen it is off by 493 psi at 7 days, where the printed curve of ACI 209 is off by 894 psi and tells the strongest quarter 1,137 psi too much. The gain fell after 2021. The chances held on average over six years, not in each; only four samples with a forecast were really low. One state's public work; laboratories elsewhere measured more gain, most with slag or fly ash. It accepts no concrete. | §44.52 |
| What average a mix should aim at (BD-138) | 2026-12-27 | — | `archive/twin/strength.json` and `fconc quality target`: how often concrete tests low after a record of the same mix, counted on 36,015 tests of 3,436 mixes from seven years of Tennessee's weekly cylinder lists. Had each mix been sold for all that the usual rule allows after 30 tests, 6.9% of the averages of three in the next 30 would have been low, where independent tests give 0.7% (196 jobs of 112 mixes, nearly all 3,000 psi concrete). Part of it is the season, which the command corrects for if the months are given, and part is that a small deviation is partly luck. With prices of a low test and of strength the command names the aim that costs least, never below the rule's. One state's public work, with mixes far above what was required. 29 cylinders that were divided by the area of a smaller size are left out since BD-139. | §44.51 |
| When concrete sets on a cold or hot day (BD-137) | 2026-12-27 | — | `archive/twin/setting.json` and `fconc mix setting`: from a mix's initial and final set in the laboratory and the temperature of the concrete, once or hour by hour, when both sets come and how long lies between them, each with a range. One number for all mixes, from 228 times of 55 mixes in eight public reports and theses. Judged on documents that it has not seen it is off by 17.4%, and without any correction by 57.7%. In the cold it is off by 19.7% for the initial and 23.4% for the final set, where the ready-mix association's rule of thumb (20 °F less doubles the time) is off by 36.5% and 39.5%. With one cement, though, ten concretes took longer in the cold than told and kept to the rule of thumb. A fresh reader found 20 concretes in a thesis that the first count had left out without a word; they showed that the range had been too narrow, and it is now 1.5 times up and down. Nothing is told outside 41 to 121 °F. | §44.50 |
| How deep the sea's salt gets into concrete (BD-135) | 2026-12-26 | — | `archive/twin/salt.json` and `fconc mix salt`: from the mix, how deep a level of chloride lies after 2 to 20 years in sound concrete that stands in the sea, when it is at a cover, and how two mixes compare, each with a range. One rule from 40 concretes in Sweden, southern China and Florida. Judged on a coast that it was fitted without, it is off by 16.0% in Sweden and 31.4% in Florida, and names the better of two mixes in 75 of 77 and 40 of 51 pairs, about as often as Life-365's coefficient. Road decks, sea air, Class C ash and mixes unlike those measured are refused. A fresh reader found that the deepest samples and ten cores from Florida had been left out and one bridge's two concretes taken for one; repaired. It is no service life, and cracks are not in it | §44.48 |
| Who owned each cement plant, and when (BD-136) | 2026-12-26 | — | `archive/twin/owners.json` and `fconc twin owners`: the company behind each of 131 US cement plants on any day since the end of 1994, a plant's owners from its first record on, and all that one company had. The days are MSHA's, held against the changes of owner that USGS tells of: of 146 in which control passed, 83 stand in the time that USGS gives, 101 within a month of it, 7 more than a year off and 8 nowhere; of 13 in which a partner's share was sold, 9 nowhere. The number of plants is within 4 of USGS's count in all 15 years compared. A fresh reader found that the sales left out of the first count were mostly ones that MSHA has late or not at all; the list now follows one rule. Names of persons are left out. | §44.49 |
| Every refusal says when it is refused | 2026-12-25 | — | The import of the refusal registry had left 117 of 425 meanings empty and cut others short. 92 now have the words of the plan's code tables, and 39 a sentence written from the plan's rule for the code (marked). `fconc refusal explain` and `robot-docs refusals` print the meaning, which they never did; `xtask check-refusals` refuses a code without one. Three names cut out of sentences were mended (325, 327, 611). |
| Which coal plants stop, and what ash is left near a place (BD-128) | 2026-12-25 | — | `archive/twin/closings.json` and `fconc twin closings`: the coal units that are due to close or to turn to gas, and how much of the fly ash sold near a county in 2025 came from units that go on. Of 10,842.9 thousand short tons 84% are left at the end of 2030 with the closings filed by owners, 77% with those only announced. Lists of 2021 to 2024 are judged by the coal burned afterwards: 60% of the capacity stopped by the end of the year it was due, and the coal capacity near cement plants was missed by 11.6% (19.7% if nobody stopped). That units go on selling as much is assumed | §44.41 |
| How many trucks a ready-mix business is best off with (BD-130) | 2026-12-25 | — | `archive/twin/fleet.json` and `fconc gym fleet`: the best number of trucks and of drivers by month for a business with three plants in one of 55 areas, and what a smaller or larger fleet would lose, from 200 simulated days with 234 fleets, USGS's seasons and surveyed costs. 956 cubic yards a day take 48 trucks in Minnesota and 35 in southern Texas, and 56 and 44 with a dispatcher who does not plan. For the nation it tells 6,470 cubic yards a truck and year (5,077 without planning); producers reported 5,380 for 2023. A toy: orders are made up, and two assumed prices, of a waiting crew and of a cold joint, decide the fleet | §44.43 |
| Approvals and capacities reach a command | 2026-12-25 | — | `fconc quality approvals` tells for each use of a mix, source or product which approval on file covers it on a day, as known on a day, or what is in the way; `fconc_core::determ` had been used by its gate alone. `fconc twin bounds` also takes plant capacities, each in its source's own measure, through `fconc_core::capest`: a yearly total becomes a daily rate only by the operating hours that its source states, and another product, ton or scope is refused | §44.8 |
| Which federal rules bind a plant on a day, as known on a day (BD-131) | 2026-12-25 | — | `registries/regulatory_status.toml` and `fconc reg binding`: 28 rules on kilns, greenhouse gas reports, silica, drivers' hours and scrap tires, from 44 documents, each fact with its words and the day on which it could be known. It is the first command that reaches `fconc_core::status`. Written from the Federal Register and then compared with 180 printed sections of the Code: 639 of 656 wordings and 293 of 356 days were right at first, and after the repairs none differs. Two fresh readers found fourteen more faults, most of them in which kilns a rule means; they are repaired | §44.44 |
| What a fuel's ash does to the clinker (BD-132) | 2026-12-25 | — | `archive/twin/clinker.json` and `fconc kiln ash`: how much ash each choice of fuels leaves in a tonne of clinker, the clinker's lime saturation, ratios and phases, and the feed that a wanted saturation needs. It knows eleven U.S. coals and petroleum coke, from EIA's deliveries of 2025 and USGS's samples in the counties that sold the coal. On thirteen burns at one kiln in Alabama the feed's saturation is 6.3 points above the clinker's; with the ash it is 2.0 above, or 0.1 below at the usual U.S. heat, with nothing fitted. It does not tell one burn from the next: it is off by 2.5 points without its average, and naming the mean clinker by 1.0. A fresh reader found the first table's coals badly chosen (three coal fields mixed in Wyoming, one power plant's waste coal in Virginia) and some claims too strong; both are repaired | §44.45 |
| The raw mix for a wanted clinker (BD-133) | 2026-12-26 | — | `fconc rawmix clinker` finds the cheapest recipe from up to twelve lots whose clinker, with the ash of each choice of fuels in it, keeps its lime saturation and ratios, magnesia and alkalis, for every set of assays; the feed's sulfur and chloride can be limited too. It tells what loosening each limit saves, what a recipe for each sample alone would cost, and, where there is no mix, how far each limit alone would have to give. `kiln ash` now tells the clinker's alkalis: 96 to 99% of the potassium told was found in the clinkers of thirteen burns | §44.46 |
| What a whole kiln line burns (BD-134) | 2026-12-26 | — | `archive/twin/kiln_line.json` and `fconc kiln line`: the fuel of a line with preheater, calciner, kiln and grate cooler from heat and mass balances alone, each stage's temperature, the gas, every flow of heat, and what changes would save. Beside four lines that others measured or worked out it is off by −1.1, +1.2, 0.0 and +3.0%, and a stage more or less changes the fuel as the European reference document says, within 10 MJ/t. The exhaust and the cooler's waste air of the two measured plants are off by 90 to 155 MJ/t, and the kiln's share of the fuel comes out at 23 to 28% where the sources have 38 to 40% | §44.47 |
| A forecast of one's own on a public lane (BD-009) | 2026-12-26 | — | `fconc forecast register`: three quantiles for a lane's series become lines like the project's own, with the lane's measurand, resolution and cutoff; it prints an RFC 3161 request for each, checks DigiCert's answers and keeps the lines in a ledger. `archive/forecasts/terms.json` holds what each lane fixes. The example's two time stamps are real | §33.7 |
| How the forecasts did (BD-009) | 2026-12-26 | — | `fconc forecast results` scores the forecasts in a ledger against the first prints that the project settled, beside the project's own scores and those of the lane's baseline. A forecast must have the lane's terms and weights and must have been signed before the lane's true cutoff; its own release date is not enough. One month of three Canadian provinces is settled: mean score 0.1893 against the baseline's 0.1857 | §10.6 |
| A ledger's state signed from outside (BD-008) | 2026-12-26 | — | `fconc ledger anchor` prints a ledger's checkpoint as one line with an RFC 3161 request for it, and later holds the ledger against the line and DigiCert's answer: whether it still begins with the entries that were signed (239 if not), how many came since, and whether the anchor is older than you allow (225, which no code raised before). Until now a ledger written again as a whole passed every check unless somebody had kept its checkpoint. The example's time stamp is real | §12.2 |
| Invoices held against the tickets (BD-041) | 2026-12-26 | — | `fconc recon run` lists what a producer's invoices left out, charged too much or gave back without a reason, for simulated loads: forgotten tickets, small orders, waiting, winter, odd hours, leftovers, old prices and credits, each with the events and lines behind it. A second program (`tools/recon/leaks.py`) gives the same answers for an invented morning and a drawn story with every kind of mistake, and of 20 mistakes planted in a simulated day's bills all have to be found, and none in right ones. | §19.11 |
| Where a plant's cement goes (BD-024) | 2026-12-26 | — | `fconc yield causes` takes a month of silo readings, deliveries, batches and site tests and says which causes of a difference fit: the batch scale, the deliveries or losses, the density in the silo, the dosing, water that no ticket names. Each has its size with a range and the least size that such records would show. A cause counts as shown only if the measurement that separates it is there; else the answer names that measurement. Readings too coarse for the plan's 1% rule leave all of it open. A second program (`tools/batch/causes.py`) gives the same numbers for 22 simulated plants. | §12.3 |
| Help that one read can hold (BD-013, BD-032) | 2026-12-26 | — | `fconc robot-docs COMMAND` and `--help` tell one command whole: options, examples, mistakes, refusals and about a thousand explained fields. `robot-docs GROUP` and `robot-docs file PATH` are new; the guide shrank from 147 KB to 17 KB. Usage errors name the command or option that was probably meant. 92 refusals had named a fix by a command that does not exist; the answers now leave those out. `batch water` and `mix solve` refuse a moisture above 1 (a percentage in place of a fraction), `kiln clinker` a lime below 1%, and `dispatch simulate` ends with exit 4 when its planner ran out of steps. `load check` says by how much a load is late, `dispatch plan` takes starts in equal steps, and 26 refusals' hints are in plain words | §29.6 |
| The exact solver is judged by others (BD-020, GATE-SOLVE-01) | 2026-12-26 | — | `xtask check-solve`: 100 raw mixes and concretes cost what HiGHS finds, within 10⁻⁹, and 20 more have no recipe in either; 120 hard problems of six kinds come out exactly as a simplex on Python's fractions proved them. HiGHS misses 33 of those 120 | §31.8 |
| Raw mixes of five and six lots (BD-020) | 2026-12-26 | — | `rawmix solve` had refused (172) every trial blend of five lots with three assays, because numbers on the way outgrew 38 digits. A second exact solver now takes over there with whole numbers of any length, and its answers are checked against the original constraints in the same way. Answers that the first solver gave are unchanged. An answer that itself needs more than 38 digits, as often with eight lots and six assays, is written out in full, with `about_t` and `about_usd` to three decimals, and `rawmix check` reads it back. `mix solve` and both checks use the second solver too. `mix check` tells what a recipe in rounded kilograms really makes (`as_batched`) | §31.6 |
| How strong a changed mix gets (BD-127) | 2026-12-25 | — | `archive/twin/mix.json` and `fconc mix change`: from one tested mix, the strength at 28 days after its cement, slag, ash or water is changed, how far off that may be, and the least cement for a needed strength. Fitted on 606 published laboratory mixes. In studies it had not seen it is off by 15.7% (ACI's table 24.2%), for 43 concretes made in Illinois by 14.0% (28.3%), and for ash in place of cement in four US reports by 14.5% (34.5%). Slag in place of cement alone, where laboratories contradict each other, is refused | §44.40 |
| How hot a thick pour gets inside (BD-126) | 2026-12-25 | — | `archive/twin/pour.json` and `fconc twin pour`: the peak temperature inside a thick concrete member, its hour, how far off that may be, and how warm the concrete may be when it is placed. Tested on 60 measured US bridge members from six reports. By numbers fitted on other pours it misses by 7.0 °F in Iowa and 7.0 °F elsewhere; the published equations miss by 18.8 and 15.1 °F and the trade's quick rule by 19.9 and 14.6 °F. Of seven pours that went over 160 °F it lets none pass, the published equations six | §44.39 |
| The country's cement month by month (BD-125) | 2026-12-25 | — | `archive/twin/run.json` and `fconc twin run`: two years of cement from what each of 55 areas wants, with the sales and clinker of 18 kiln districts and the imports of each month. Judged on years it had not seen, it misplaced 6.2% and 7.6% of the tons in the first and second year since 2016, and 7.8% and 11.5% before; the best rule that knows no places misplaced 8.8%, 10.5%, 10.6% and 14.4%. `--start YYYY` replays, `--percent N [--area NAME]` asks | §44.38 |
| Who gives way when demand changes (BD-124) | 2026-12-25 | — | `archive/twin/swing.json` and `fconc twin swing`: which of 18 kiln districts and 31 ports would send less or more if demand changed for years, by a rule with two fitted numbers. Judged on years it had not seen, it misplaced 11.2% and 14.6% of the tons; no change at all gave 11.7% and 36.2%. `--percent N [--area NAME]` asks | §44.37 |
| What the kilns burned (BD-123) | 2026-12-25 | — | `archive/twin/energy.json` and `fconc twin energy`: seven fuels, heat, CO₂ and power of US cement plants, 2003 to 2023, by kind of kiln, set against what the plants reported to EPA (inside the range in 12 of 14 years). `--replace FUEL --with FUEL --percent N` answers what another fuel would have changed | §44.36 |
| What cement sold for (BD-122) | 2026-12-24 | — | `archive/twin/price.json` and `fconc twin price`: dollars per ton before delivery, tons, value, kilns and how full they were, for 20 USGS districts and rows and the nation, 2003 to 2023, beside the producer price index. Districts far from a seaport were dearer in the mean of all years. Full kilns hardly foretell which district's price will rise | §44.35 |
| Plants stand where they are (BD-102, BD-112, BD-113, BD-117, BD-118) | 2026-12-24 | — | `plants.json` has a new field, `stands`: the site that EPA's registry gives the plant, or MSHA's point where EPA has none. MSHA's point is 5 to 44 km off for 12 of the 100. Distances, weather, hauls, the map of `twin shock` and its check by rail start there now. Three plants get another weather station: Leamington, Utah, one at 34 km, where the old one was 83 km from the plant. The least haul rises by 0.2%, to 125.2 km for an average ton | §44.13 |
| Public repository | 2026-11-29 | 17,759 lines | README, changelog, `.gitignore`; bead tools made path-independent | [`32c7b76`](https://github.com/Dicklesworthstone/franken_concrete/commit/32c7b769361af9fc6a578ac7dc2e5df600611c11) |

## 1. Research and scoping (2026-11-27 to 2026-11-28)

The program began with a deep-research brief and its result. They covered US cement and concrete, data through
2026-11-26. The working prompt said "aggregates", but the owner ruled on 2026-11-28 that this plan covers **cement
and concrete**. Construction aggregates belong to franken_aggregates (`fquarry-`), which this plan consumes by
reference and never edits. The names were also settled: FrankenConcrete, crate prefix `fconc-`, binary `fconc`,
refusal codes `FCONC-REF-nnn`.

**Delivered capability.**
- **Six studies** in [`planning/research/`](planning/research/). R1 reused franken_aggregates' architecture study.
  - R2: mining subsystems and their concrete analogues;
  - R3: frankensim, `matdb` and a cementitious expansion;
  - R4: franken_accounting and a concrete pack;
  - R5: asupersync, the suite and the sibling seams;
  - R6: free public data for the US and Canada (198 catalog rows, 188 verified) and samples;
  - R7: technical methods and the vendor landscape.
- **Findings that changed the plan:**
  - no free plant-level cement output exists anywhere;
  - USGS no longer publishes a plant list;
  - EIA-923 does report fly ash by plant;
  - MSHA is the identity backbone (96 active cement mine ids);
  - GHGRP 2024 was never published.
- **The modes-of-reasoning analysis** (run `20261128T204029Z`):
  - an evidence case of 359 E-rows ([`MOR_CASE.md`](MOR_CASE.md));
  - 105 claims audited across model families: 47 verified, 47 partly supported, 9 hypotheses, 2 rejected
    ([`MOR_CLAIMS.jsonl`](MOR_CLAIMS.jsonl));
  - the report
    ([`MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md`](MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md)).
- **The Brenner hypothesis session** ([`planning/brenner/`](planning/brenner/)): passes B1–B7, cross-examinations
  X1–X7 and the adjudication rulings R-01–R-12 and A-01–A-13
  ([`analyses/ADJ_lead_X1-X7.md`](planning/brenner/analyses/ADJ_lead_X1-X7.md)). It was a separate local repository
  (one commit, `fffcc62`) until it was folded into this one on 2026-11-29.
- **The idea-wizard pass** (30 → 5 → 15,
  [`planning/idea_wizard/IDEA_WIZARD_30_5_15.md`](planning/idea_wizard/IDEA_WIZARD_30_5_15.md)). Its top idea: price
  the tail, a sealed expected consequence recorded at the causing act.

**Key results carried forward.**
- Pricing is the largest value lever.
- A per-episode acceptance gate selects for overdesign.
- Scoring on cash alone rewards under-design, because 28-day results land outside short seasons.
- A probe-and-revert price leader can pass a minimax test.

## 2. Plan v1.0 (2026-11-28)

The plan was written as a binding spine ([`planning/PLAN_SPINE.md`](planning/PLAN_SPINE.md)) plus parts
([`planning/plan_parts/`](planning/plan_parts/)). [`planning/tools/integrate/assemble.py`](planning/tools/integrate/assemble.py)
assembles them into one generated file, and [`xref.py`](planning/tools/integrate/xref.py) checks the
cross-references.

**Delivered capability.**
- **The assembled plan,** 9,498 lines. Review R1 was a cross-reference and claim-status check. Review R2 was a
  fresh-eyes pass whose 33 findings were all addressed.
- **Rulings IR-01 to IR-12:**
  - §41 rebuilt around the owner's milestones;
  - refusal block 470–479;
  - fixed-n testing versus e-processes;
  - one `LaneStatus` and one forecast score;
  - Real closed within the program, Shadow at M0 for public forecasts only.
- **IR-13, the owner's correction.** asupersync and the franken suite are the owner's own projects, so their licence
  rider places no condition on FrankenConcrete. The rider gate was removed everywhere:
  - refusals 260–267;
  - GATE-RIDER-01;
  - the PX-RIDER exploits and INV-RIDER invariants.

  Agent provenance (FMT-PROV-1) replaced it: it is recorded on receipts, and no admission path reads it. The gym now
  enrols any model family.

## 3. Plan v1.1-draft: the external deep review (2026-11-29)

A deep external review of v1.0 was integrated in full. It produced 98 findings plus capability, package and number
proposals ([`planning/research/GPR_FRANKEN_CONCRETE_DEEP_REVIEW.md`](planning/research/GPR_FRANKEN_CONCRETE_DEEP_REVIEW.md)).
Each part's writer recorded its disposition: 137 agreements and no disagreements. One proposal, A12, was superseded
by IR-13.

**Delivered capability.**
- **Rulings IR-14 to IR-26** (IR-26 holds the lead's settlements L1–L10).
- **The integrated capabilities CAP-\*** (§5.4) and the flagship episode FX-FLAGSHIP-01 (§5.5).
- **Verification structure:** failure dispositions (§36.4), the review capsule (§36.5), new pre-mortems and risks.
- **Scope:** registered gates grew from 122 to 215, and M0 exit gates from 26 to 58. Every kill is now listed in §41.
  Work packages WP-25 to WP-33 and beads BD-054 to BD-083 were added.
- **Reproducibility:** the writer scripts were copied into a capsule. All run under `python3 -I` and exit 0
  ([`planning/integrate/gpr/scripts/RUN_INDEX.md`](planning/integrate/gpr/scripts/RUN_INDEX.md)).

**Closed workstreams.** [`planning/integrate/gpr/`](planning/integrate/gpr/) holds one disposition per part plus
[`DISPOSITION_LEAD.md`](planning/integrate/gpr/DISPOSITION_LEAD.md). The plan grew to 16,065 lines.

## 4. Fresh-eyes rounds on v1.1 (2026-11-29)

There were two independent review rounds, and every finding was verified before any edit was made.

**Round 1** ([`planning/integrate/fresh_eyes_v11/`](planning/integrate/fresh_eyes_v11/)): 107 findings, none
critical and 16 high. They became 26 cross-part rulings, IR-27 F01–F26.
- IR-07 is now fixed-n by default.
- C081's figures were corrected (321–322 versus 155).
- `fconc-gym::company` runs at M1, and `fconc-company` at M4.
- SEAL-01, WIRE-LOSSLESS-01, QC-PROT-01, PARITY-01 and PERM-01 were staged.
- The FrankenSim worker comes only at M2.
- KILL-GYM-CTRL was added.
- Identity contradictions never decay (FX-ID-CONF-06).
- The verification pass found one general gap: an `InsufficientEvidence` verdict could not exit a milestone. F27
  settled it in IR-21, §36.2 rule 8 and the five exit beads.
- WP-34 and beads BD-084 to BD-087 were added. The plan reached 16,416 lines.

**Round 2** ([`round2/`](planning/integrate/fresh_eyes_v11/round2/)): five lenses (build order, types and wire
formats, numbers, a newcomer, a red team) found 79 findings, none critical and 23 high. They became rulings IR-28
G01–G12:
- **One milestone-exit rule:** a pass, a fired kill under its default residual exit, an IE verdict that meets G02, or
  `NotRun{reason}`.
- **`InsufficientEvidence` needs two things:** `ie_allowed` in `registries/gates.toml` (FMT-GATE-1) and a registered
  design (FMT-POWER-1).
- **One α ledger per task or claim key,** with α_i = 2·α1/[i(i+1)].

Beads BD-002a (the Week-1 pre-ledger tape), BD-088 (the TUI and workbench) and BD-089 (a scripted FA double) were
added. Two verifiers found no high residuals. The plan reached 17,748 lines.

## 5. The issue graph (2026-11-29)

Plan §43 was turned into a `br` issue graph in [`.beads/`](.beads/), prefix `fcb`. It is generated by scripts in
[`planning/tools/beads/`](planning/tools/beads/), so each bead stays faithful to the plan. To change a bead, change
the plan and rerun the chain ([`planning/integrate/beads/README.md`](planning/integrate/beads/README.md)).

**Delivered capability.**
- **439 beads:** 5 milestone epics, 95 seeds, 269 gate legs, 67 kills and 3 deliverables.
- **657 dependency edges and no cycles,** and `br lint` is clean. Ready at the start: BD-001 (the owner's questions),
  BD-002 (the Week-1 first-print capture) and BD-090 (the gate-record harness).
- **IR-29, plan changes found during conversion:**
  - **A gate-record format:** FMT-GATEREC-1, `fconc-core::gaterec`, fixture FX-GATEREC-01. §0.5's condition 4
    needed a gate record, and no format defined one.
  - **A new early-M0 bead,** BD-090, that builds the record writer and the end-to-end harness every gate test uses.
  - **Two missing dependencies:** BD-032 → BD-060 and BD-076 → BD-017a.
- **Twelve polish rounds.** The rounds after IR-29 changed no plan text.

| Round | What it fixed |
|---|---|
| 1 | Structure: lint, distinct titles for each leg of a gate that spans milestones, one pointer bead closed |
| 2 | Fidelity: gate definitions taken from their owning section |
| 3 | Dependencies: the two added in IR-29 |
| 4 | Tests and logging: every gate bead depends on the BD-090 harness and writes a JSON-lines run log |
| 5 | Kills and deliverables: 67 kill beads (14 placed by hand), 3 deliverable beads |
| 6 | Self-containment: verbatim format, decision and fixture text in seed beads |
| 7 | Every plan id a bead uses is explained in that bead; the `gates.toml` field list completed |
| 8 | 1,168 registered ids that no bead named now have one owning seed (`own.py`); only 5 retired ids are left |
| 9 | Every §41 gate-milestone pair has a gate bead |
| 10 | 413 pasted tables made valid markdown |
| 11 | [`check.py`](planning/tools/beads/check.py) (12 checks) finds nothing; a second sync changes nothing |
| 12 | Ownership review: the 101 weakest placements, BD-061's overload and family outliers; 91 ids moved to the seed that uses them (99 hand placements in all; two confirmed an existing owner) |

**Two determinism fixes in the generator.** Kill placement and id ownership had both broken ties in Python's set
order, which changes between runs. Kill placement produced a duplicate bead, which `br`'s external-reference check
caught. Both now break ties by an explicit order.

## 6. First code: the gate-record harness (2026-11-29)

BD-090 was the one ready bead with code in it, and about 45 gate and kill beads depend on it. It is the first crate
of the workspace.

**Delivered capability.**
- **A Cargo workspace** pinned to stable Rust 1.95.0 and edition 2024 (plan P-5, ADR-SUB-02). The core has no
  third-party dependency (ADR-PROG-13) and forbids `unsafe`.
- **`fconc-core::gaterec`, FMT-GATEREC-1.** A gate run writes a JSON-lines run log, one canonical line per step,
  and a gate record derived from that log alone: gate and leg, verdict, command, input digests and capture times,
  seeds, the toolchain pin, the arithmetic, and the log's BLAKE3. `verify` recomputes the record from the log and
  compares bytes. The JSON is hand-written, because the plan keeps serde out of persisted formats (ADR-LEDGER-02).
- **The e2e harness.** It runs a gate's positive case and its planted-defect negative case, writes both records,
  reads them back from disk and verifies them, then checks the verdicts. A failure names the gate, case and step.
  A summary log binds each record by digest.
- **`det::ToolchainPin`,** read from `rustc -vV` at build time.
- **BLAKE3 lifted from FrankenSim's `fs-blake3`,** with its provenance row in
  [`registries/lifts.toml`](registries/lifts.toml) (plan P-7).

**Tests.** 30 tests: unit tests of the codec and the format's refusals; BLAKE3 against `b3sum 1.8.7` on 22
official test-vector lengths; golden run-log and record bytes written by hand from the format; and FX-GATEREC-01
end to end on disk, in which an edited record, an edited log, a reordered log and a truncated log all fail. They
pass on two rch workers, built with 1.95.0. What it does not claim is in
[`crates/fconc-core/CONTRACT.md`](crates/fconc-core/CONTRACT.md).

## 7. Governance checks: the crate allowlist and the contract gate (2026-11-29)

These are the first consumers of the gate-record harness. They cover two of BD-004's three gates: GATE-SCOPE-01
and GATE-CONTRACT-01.

**Delivered capability.**
- **`registries/atlas.toml` (FMT-ATLAS-1).** The §31.4 atlas: each crate's layer, first milestone, allowed
  workspace dependencies (the dependency law, with `M1:` edges that open at M1) and allowed third-party crates
  (none yet), plus the seven §S8 modules that later split into their own crates.
- **`registries/gates.toml` (FMT-GATE-1).** One row per gate leg. `xtask` uses it to pick the leg in force at the
  atlas's milestone.
- **`registries/refusals.toml`.** The codes in code (530–533), with their exit classes and owning crate.
- **`xtask check-scope`** (GATE-SCOPE-01).
  - Through M1 it refuses, with 530, a crate outside the atlas, a crate from a later milestone, more than 12 main
    crates or more than 2 ingest crates.
  - From M2 its other leg counts the main crates changed in the 14 days up to HEAD's commit time and warns with 533
    above 8.
- **`check-contracts`, `check-layers` and `check-modules`** (GATE-CONTRACT-01).
  - They require the five `CONTRACT.md` headings, and that every refusal code in source is registered to its
    crate (531).
  - They require every dependency edge to be one the atlas allows (532).
  - They refuse any use of a module that will leave its crate from code that stays (532; ADR-ATLAS-02).
- Each check writes a gate record and run log through the harness. Exit codes follow plan App. H.7 and are never 1.

**Tests.** 16 xtask tests:
- each check is run on synthetic workspaces;
- the WIP leg is tested on a git repository built with fixed commit times;
- each gate's positive case runs on this repository and its planted-defect negative case through `run_pair`;
- the real `xtask check-all` binary runs on this repository, writing four records that verify.

A planted mutation, which disabled `use crate::{…}` group detection, made the module test fail. It was reverted.
What the checks do not claim is in [`xtask/CONTRACT.md`](xtask/CONTRACT.md); the main gap is that the registries
are hand-written, because the `gen-*` generators belong to GATE-REF-01.

## 8. The refusal registry and GATE-REF-01's registry leg (2026-11-29)

GATE-REF-01 originally waited on robot docs and on the refusal envelope. Neither can exist before BD-013, and
BD-013 needs BD-004 closed first, so the two beads blocked each other. IR-30 split the gate into two M0 legs. The
registry leg belongs to BD-004 and the envelope leg to BD-013.

**Delivered capability.**
- **`registries/refusals.toml`.** It was imported once from the assembled plan by
  `planning/tools/registries/import_refusals.py`, and from now on it is the source (IR-22). It holds:
  - App. H.7's nine exit classes;
  - the three effect states and their wire names;
  - App. I.1's fifteen owner blocks;
  - all 425 App. I.2 codes: 419 active and 6 retired.

  Each code carries its name, meaning, section, exit and effect state. It also carries every fix the plan states
  for it, with the plan line the fix came from: 108 `fix_cmd` templates and 235 prose hints.
- **`fconc-core::refusal`.** `xtask gen-refusals` generates it from the registry. It contains a `RefusalCode`
  enum, the `EffectState` enum and the `RETIRED` list. The generated text never spells a code in a form
  `check-contracts` would count as emitted.
- **`xtask check-refusals`** is the registry leg. It checks:
  - unique codes, each in exactly one block;
  - one exit from the table per code, never 0 or 1;
  - exit 9 exactly for `EffectUnknown`;
  - a unique CamelCase name and a fix on every active code;
  - no exit, effect state or crate on retired codes;
  - that the committed enum matches a fresh generation, byte for byte.
- `check-contracts` now reads the full registry. It refuses a code in source whose row names no emitting crate.

**Authored entries.** On the imported registry the leg failed (exit 8). The plan's register gives no name for 37
active codes, most of them in the 300 block (§28.13), and no fix for 76 (48 of them in §11.6), and the leg named
every one. Those names and fix hints were then written into the registry from each code's meaning and the plan
rule it enforces: G-UU for 402, G-ACC-1 for 130, G-MEAS-1 for 405, and so on. They are marked `name_authored =
true` and `fix_source = "authored:2026-11-29"`. No domain reviewer has read them. With them in place the leg
passes, and `check-all` exits 0.

**Tests.** xtask has 21 tests, and fconc-core has 3 new ones for the enum.
- The registry leg passes on a complete three-code registry. Thirteen planted defects and a stale enum each make
  it fail with the right message.
- The committed registry and enum agree.
- xtask's 530–533 constants agree with the generated enum.
- The registry leg also runs through `run_pair` on this repository. Its planted negative drops 530's fix hint.
- A test checks that every authored entry carries its mark.
- The binary e2e test now also expects a fifth record.

A planted mutation, which disabled the exit-9 ⇔ `EffectUnknown` rule, made the defect test fail. It was reverted.

## 9. The lift check: GATE-LIFT-01 (2026-11-29)

GATE-LIFT-01 requires every lifted file to have a provenance header, a row, a SHA-256 equal to the upstream file
at the row's commit, and a guard test. The build workers have the sibling repositories' files but not their
`.git`, so `git show <commit>:<path>` cannot run where cargo runs. The check instead re-hashes committed git
objects.

**Delivered capability.**
- **`registries/lift-proofs/`.** For each row, `planning/tools/registries/export_lift_proofs.py` exports the raw
  git objects from the commit down to the file and to `LICENSE`. That is 14 objects for the two lifts. The
  exporter checks files already present and never rewrites them.
- **`xtask check-lifts`.**
  - It checks row fields, guard tests, the provenance header, and the upstream and licence SHA-256 at the commit.
  - It refuses any provenance header that has no row.
  - In proof mode, every object must hash, as git's SHA-1 id, to the id that reached it, so the bytes are bound to
    the row's commit.
  - `--upstream DIR` uses a real checkout instead.
  - Failures are 516 LiftDrift and 517 DependencyRowIncomplete, both now registered to `xtask`.
- **A second lift.** `xtask/src/sha256.rs` is franken_mining's `sha256` (`fmine-core/src/hash.rs` at `4d621350`),
  with its row and proof. `xtask/src/sha1.rs` is original, because no sibling has an in-house SHA-1.
- `registries/gates.toml` has the GATE-LIFT-01 row, and `check-all` now writes six records.

**Tests.** xtask now has 27 tests.
- SHA-256 and SHA-1 are pinned against `shasum` at every padding boundary, plus FIPS vectors and git's empty-object
  ids.
- The committed proofs reproduce both rows' hashes. A flipped byte in the blob or the commit is refused, and so is
  a wrong commit or a wrong path.
- Each defect planted in a synthetic row is named with its code.
- `run_pair` runs on this repository, with a planted wrong SHA-256 as the negative case.

A planted mutation, which disabled the object-hash check, made the proof test fail. It was reverted.

## 10. Units, bases, money and time: GATE-UNIT-01 (2026-11-29)

Plan §8 says every quantity is an integer count of a fixed quantum with a complete basis. Two quantities combine
only on equal bases, a basis changes only through a registered bridge, and a rounding is always receipted. BD-005
builds that core and the gate that tests it.

**Delivered capability.**
- **`fconc-core::units`.** `Quantity<D>` is an `i128` count of µg, 10⁻¹² m³ or 10⁻⁸ J, and the dimension is a type.
  Its basis is a value: material, moisture state, support, and for CO₂ the origin, boundary, denominator and
  method. Every sum, difference and comparison checks it. The 16 registered units are whole numbers of quanta, so
  lb, st, t, yd³, ft³, Btu and kWh convert exactly. There is no `"ton"` unit; it refuses 162.
- **`units::rational`.** `Rational` is checked and reduced. `quantize_half_even` returns a `QuantizationEvent`
  with `input = output + residual`; landing an off-lattice value without one refuses 173. Products cross-cancel
  before multiplying, so they refuse only when the reduced result does not fit. The proof is in the module doc,
  and it replaces the plan's 256-bit intermediate: a first draft carried that path, and it turned out to be dead
  code.
- **`units::bridge` and `registries/bridges.toml`.** There are nine bridges:
  - exact short ↔ metric ton counts;
  - wet ↔ dry moisture fractions;
  - oven-dry ↔ as-batched and oven-dry ↔ SSD masses, plus surface water;
  - volume as mass over a unit weight;
  - Subpart H's 2000/2205 constant, registered as unusable until the eCFR text is captured (OPEN-UNIT-1).
- **`units::measure`.**
  - `CapacityMeasure`: refuses 166 for another product or kind, 171 for another period, calendar or scope, and 162
    for another ton basis.
  - `PlantCount` must name its population (165).
  - `Co2Origin` has no `Unknown`, and a mix of origins must sum to 1 (161). Summing a per-tonne CO₂ intensity
    refuses 168.
  - Strength measurands refuse 164 when pooled across specimen, cure or age, and 405 when a world or claim
    measurand resolves a contract claim.
  - A water-phase state used as the mixing-water dosage refuses 405.
- **`units::wire`.** Canonical decimal strings for exact integers. Anything else is 175.
- **`money`.** Currency, price year and price basis. An unstated year may not calibrate (170). A per-ton price
  carries its ton basis, and an exact currency conversion keeps 10⁻⁴ minor units.
- **`time`.** `ConcreteTime` and `Span` in checked `i64` microseconds (169), and the `QuadStamp` as-of rule. Civil
  time (GATE-TZ-01) is BD-056 and not built.
- **`xtask check-units` (GATE-UNIT-01).** In one record, it checks four things:
  - `bridges.toml` agrees with the code;
  - all 59 planted basis errors refuse with their expected codes (FX-CAP-MEAS-01 is three of them);
  - all 12 positive controls are accepted;
  - all four exact bridge pairs return the starting value bit for bit on 10⁶ seeded values each.

  The record also evaluates KILL-UNIT-1's trigger. Plain dimensional units catch 0 of the 59, so the trigger is
  not met.
- **Contract scan.** It now sees `RefusalCode::Name` paths as well as literal codes, so codes emitted through the
  generated enum have owners. Sixteen codes are now registered to `fconc-core`.

**Tests.**
- The fconc-core unit tests pin, from exact `fractions.Fraction` arithmetic:
  - KA-CON-23 (10.16 yd³) and KA-CON-24 (1,284.58 lb oven-dry, 61.66 lb free water);
  - FX-QTY-MOIST-01 (943,396,226,415 µg, residual 5/53) and FX-QTY-PRICE-01 (20,435,185,183,680,000 quanta);
  - FX-QTY-NEG-01, the canonical-string cases and the as-of rule.
- The xtask gate tests cover the corpus, FX-CAP-MEAS-01, registry disagreements, and a `run_pair` with a renamed
  bridge as the planted negative. `check-all` now writes seven records.

**KILL-UNIT-1.** `registries/kills.toml` holds its row with every §36.4 column, and the reader refuses an
`InsufficientEvidence` class and an unbounded `NoMaterialBenefitAtPrecision`. `check-units` writes the evaluation
into GATE-UNIT-01's record: not fired, 59 extra catches. Tests cover the trip and no-trip cases: one extra catch
does not fire, and a corpus of only dimensional errors fires through the whole gate, with the default residual
exit holding.

**Not done.** The basis is checked at run time; the plan's `Quantity<D, B>`, with the basis as a type, is not
built. Enforcing a fired kill's quarantine is GATE-KILL-COHERENCE-01, also not built. The `fconc units` verbs,
largest-remainder allocation and the JSON codec path (BD-056) are also not built. The 59 planted cases were written
for this gate, not drawn from field errors.

## 11. Stable Rust only: GATE-MAIN-STABLE-01 (2026-11-29)

Plan P-5 pins main and core to stable 1.95.0, and §30.11 adds a gate: main checks on 1.95.0, with no `#![feature(`
in any `fconc-*` crate.

**Delivered capability.** `xtask check-stable` checks three things:
- `rust-toolchain.toml` pins exactly `1.95.0`;
- `fconc-core`'s `ToolchainPin` (read from `rustc -vV` at build time) is stable 1.95.0;
- no inner attribute in an `fconc-*` source enables a feature, including through `cfg_attr`. A violation refuses
  515 FeatureGateInFconc, now registered to `xtask`.

`check-all` now writes eight records.

**Tests.**
- Each spelling of a feature attribute is found, and a doc comment, a string and `#[cfg(feature = …)]` are not.
- A floating channel and a nightly pin are each named.
- `run_pair` runs with a planted `#![feature(never_type)]` in `lib.rs`.

**Not done.** The check reads the toolchain that built `fconc-core`. It does not run `cargo check` itself.

## 12. Core breadth and the acceptance gates (2026-11-30)

Two sessions worked at once. One added `fconc-core` breadth in five commits:
[`becde39`](https://github.com/Dicklesworthstone/franken_concrete/commit/becde394ac5143ca7c0dc2d12b0dc780a1d3c101) (exact arithmetic, conserving allocation, typed IDs),
[`9456764`](https://github.com/Dicklesworthstone/franken_concrete/commit/945676401cbcebf9f9338a4dc508eec2787a36e4) (pinned civil calendars, wider rational APIs),
[`db5ac50`](https://github.com/Dicklesworthstone/franken_concrete/commit/db5ac504889ad63bfee0abdb7f24ec96592543fa) (`acceptance`: f′cr, specimen protocols, the criterion and the
obligation algebra, all Sim-only), [`2ff8249`](https://github.com/Dicklesworthstone/franken_concrete/commit/2ff82495602642908708306073704fe9aebe01dd) (evidenced material prices,
dated FX quotes) and [`008bb65`](https://github.com/Dicklesworthstone/franken_concrete/commit/008bb65bc2d6e486746aa0f634d51a58f322736d) (lossless decimal inputs,
immutable claim limits). The other session built the gates that check that work and the kill registry.

**Kill registry.** `registries/kills.toml` holds one row per kill with every §36.4 column. KILL-UNIT-1 is the
first row, and `check-units` writes its evaluation into GATE-UNIT-01's record. See §10.

**Acceptance gates.** Their fixtures are transcribed from plan §20.7, §20.9 and §20.14, not from the module's
tests, so they check that module independently.
- `check-fcr` (GATE-QUAL-FCR-01):
  - 14 exact f′cr values with their branches: E242/E243, Snell's seven rows, f′c 6,000 and the s 505/506
    crossover;
  - the printed Snell rows within one 10-psi step;
  - FOIL-ACC-MIN refused 131 and NC-GYM-1 accepted on 20 of 20 cells;
  - FX-QC-SDINT-01's two 90% intervals and its probabilities.
- `check-criterion` (GATE-QUAL-CRIT-01): 4×8 and 6×12 assembly, the −500 psi and 0.90f′c boundaries, and
  FX-QC-BRANCH-01 and -02 with their obligations.
- `check-obligations` (GATE-QC-LB-01's M0 leg): FX-QC-BRANCH-01…04, with 116 and 871.

`acceptance::stats` adds the `f64` kernel FX-QC-SDINT-01 needs: the incomplete gamma, χ² quantiles by
bisection and Φ. Each result is converted exactly and quantized half-even under a `QuantizationEvent`. Its values match SciPy 1.18.1.

**Civil time.** `check-tz` (GATE-TZ-01) runs FX-TZ-01 over `fconc_core::time` at Chicago and Denver:
- 23- and 25-hour operating and HOS days;
- gap and fold readings, which refuse 238 without a registered rule or a source offset;
- 1,152 quarter-hour round trips;
- one zone label across the 2007 rule edit;
- a −2.5 t adjustment that falls in the October MIS month although it is 1 November in UTC;
- pins that refuse 237.

Its expected instants come from its own day walk.

**Exact quantities.** `check-qty` (GATE-QTY-EXACT-01) runs the plan's FX-QTY-ALLOC-01, -MOIST-01, -PRICE-01,
-NEG-01 and FX-WIRE-INT-01 known answers over `fconc_core::units::exact`. It also runs 10⁶ seeded allocation,
moisture and price chains, and a source scan that fails on any `f64` rounding call or any `f64` outside a
registered kernel. The scan passes only because `acceptance::stats` now re-quantizes through a `QuantizationEvent`.
Before that fix it rounded in `f64` with no receipt, although it cited INV-UNIT-2.

**OT boundary.** GATE-OT-01's M0 leg has two commands:
- `check-ot-verbs` holds every verb row to INV-OT-1. A reach at or below L2, or unknown, may use only conduit
  `None` or `Human`, and the registry's `"None"` reach counts as unknown.
- `check-ot-verbs` also requires every compiled route (`fconc_wire::verbs::ALL`) to have a row, and fails on any
  row or action class that lists the Real world.
- `check-ot-crates` fails on an OT protocol name in `Cargo.lock` and on a network API in fconc-* production code.

`xtask` now depends on `fconc-wire` to read the compiled route table; its atlas row lists the edge.

**Core closure.** `check-core-closure` (GATE-CORE-01) runs `cargo metadata --filter-platform` for
x86_64-unknown-linux-gnu and aarch64-apple-darwin. It walks each core crate's production and test closure and
holds every package outside the workspace to a reviewed row in the new `registries/closure.toml` (FMT-CLOSURE-1),
refusing with 525. A runtime, network, `links` or native-build crate refuses 514. At M0 the closures contain only
workspace crates, so the registry has no rows. The gate's value is that the first serde, tokio or native library
added to a core crate fails until it is reviewed. PX-SUB-01 runs as a metadata fixture.

**No default discharge limit.** `check-ticket-limit` (GATE-TICKET-LIMIT-01) checks the parallel session's
`fconc_core::conduct` against ADR-RMX-03. No production source may give `DischargeTerm` a default, a public field,
a constant, or a literal limit at a `DischargeTerm::new` call. A missing term refuses 102 at release and at
discharge, and a stated 90-minute term binds at exactly 90 minutes.

**Atlas DAG.** `registries/atlas.toml` now states each crate's contract maturity per milestone, from §31.4's table
at crate level. `check-atlas-dag` (GATE-ATLAS-DAG-01) refuses (535) any edge whose target has no contract where
the edge opens. Its test replays FX-ATLAS-DAG-01, the pre-revision atlas, and each of the six old edges refuses
535. These are the M0 sealer on the M1 world, gym and solve crates, the M0 projection need, the M1 fsim-worker need
and the M0 MCP edge.

**No FA package in a lock.** `check-fa-link` (GATE-FA-02) reads every `Cargo.lock` in the checkout. A package
named `fa`, `fa-*` or `fa_*` refuses 500 (INV-FAB-1), because franken_accounting is reached only through the
subprocess bridge. Look-alikes such as `fastrand` and `fallible-iterator` pass.

**Plan numbers re-derived on every run.** `check-capsule` (GATE-CAPSULE-01, reproduction half) re-runs the ten
GPR recompute scripts listed in `planning/integrate/gpr/scripts/RUN_INDEX.md` under `python3 -I -S`. Each must
reproduce its pinned stdout digest, so a plan number that no longer reproduces fails `check-all`. Its first run
on a Linux worker found that the index's exact digests were host-dependent. Three lines in `P3B/recompute.py` and
`lead/app_d_check.py` print `erf` values whose 16th–17th significant digit differs between glibc and Apple libm.
The index now registers a tolerance, as §36.5 allows. Floats are compared at 12 significant digits, the 12-digit
digest is pinned beside the exact one, and both hosts reproduce it. No plan number changes. The other half,
a ledger marking each old conclusion changed, survived or unsupported, is not built.

**Stable closures.** `check-closure` (GATE-CLOSURE-01, production and test legs) adds
`registries/unstable_features.toml`, seeded with `nightly-outcome-try`. On both registered targets it refuses (524)
any of these in the production closure (rooted at `fconc-cli`) or in the test closure (the workspace with its dev
edges): a listed feature in the resolved set, frankenlab, a `rust-version` past the pinned toolchain, or a
crate-level feature attribute or `RUSTC_BOOTSTRAP` in a reached package. PX-SUB-02 (asupersync as a dev dependency
with its defaults) and PX-SUB-03 (frankenlab as a dev dependency) each refuse in the gate's test. `check-all` then
wrote twenty-one records. Since 2026-12-24 the check also reads what `dsr` would build for a release. It refuses a
target, a program or a flag that the checked production closure does not have. The lab closure is not built.

**Forecast test size.** `check-fcst-size` (GATE-FCST-SIZE-01, the M0 leg on simulated lanes) runs
`tools/week1/forecast_size.py` from seed 1 at both alphas on every `check-all`. Rust recomputes the plan's exact
binomial bands, so the receipt's own band is checked, not trusted. Every regime's fresh null rejections must stay
within K_i (111 at 1/120, 297 at 1/40). The first run found that the fixed-look DM-HAC test, at its normal
critical value, over-rejects in all six regimes at both alphas. The receipts therefore fall back to the
worst-regime calibrated critical value (about 5.86 at 1/120 and 4.42 at 1/40, against 2.39 and 1.96). At that
value, power under the script's 0.3 SD alternative is about 0.5–4% at 1/120 and 2.5–10% at 1/40. All twelve
regime-alpha pairs are below 0.80, and the receipts label every one. The gate passes. The finding is that this
test detects almost nothing at T = 24 months, which belongs with OPEN-FCST before any lane registers it.
`check-all` now writes twenty-two records.

**Claim-limit literals.** `check-flags` (GATE-FLAGS-01) scans every crate, the xtask, the tools, the registries and
the workflows. The eight claim-limit names may appear only in `fconc-core::noclaim`, once each, and in a new golden
file whose bytes must equal the encoder's. Its first run found four of the names written out in
`crates/fconc-cli/tests/quality_cores.rs`. That test now checks all eight through `NoClaimFlags::verify` instead of
four by name, and checks that each name appears once in the response. The envelope leg sets each flag true, and
drops each flag, in two real envelopes. The verifier must refuse all 32 variants with exit 8 and admit the unmodified
flags, so a verifier that refuses everything fails too. Refusing a whole envelope waits on an envelope decoder, which
does not exist yet.
`check-all` now writes twenty-three records.

**Python tools under `cargo test`.** `xtask/tests/python_tools.rs` runs `tools/week1`'s unit tests and
`tools/gen_verbs.py --check`. Until now both ran only in `.github/workflows/ci.yml`. The file also replays the
committed public forecast tape (`archive/forecasts/rl-con-03.jsonl`) from its captured BLS bytes, and requires the
history pinned in `archive/forecasts/request.toml` to stay a whole-line prefix of it. A later recording can append
rows but cannot rewrite them. A copy with one changed field refuses 222.

**Mutation check.** Two mutations of `fconc_core::acceptance` were run through `check-all` and then reverted:
- an exclusive single-test boundary, which GATE-QUAL-CRIT-01 caught at −500 psi and 0.90f′c;
- 1.3430899 in place of the published 1.34, which GATE-QUAL-FCR-01 caught in 6 of 14 known answers, including
  the branch flip at s 506.

**Findings from writing the gates from the plan text** (not from the module's tests; self-checked, no outside review).
- Snell's printed 5,020 at s 650 is 5.5 psi from the formula's 5,014.5, more than half a printed step. So
  "reproduces to their printed rounding" holds only to one step.
- The plan's rendering line for criterion failures is not in the module.

**Not done.** GATE-QC-LB-01's M1 leg (20 planted cases over five trigger types). GATE-TZ-01's cross-ISA leg. GATE-QTY-EXACT-01's duplicate-key refusal (175) on a wire input and its 227
leg. GATE-OT-01's sandbox proof that egress is unreachable (part c), and its M1 legs (d)-(f).
GATE-CORE-01's `gen-closure-table` and its release, lab and ingest closures.
GATE-CAPSULE-01's conclusion ledger and `registries/capsule/`. GATE-CLOSURE-01's release and lab closures. GATE-ATLAS-DAG-01's module-level maturity entries; GATE-MS-DAG-01 (gate prerequisites by milestone).

## 13. Owner decisions and the forecast witness (2026-12-01)

**Owner decisions (BD-001).** The owner answered the four Week-1 questions of plan §41.1 on 2026-12-01:
- OPEN-FCST-1: an RFC 3161 timestamp authority, which replaces the default of "Unwitnessed and uncounted";
- OPEN-FENCE-01: fail closed;
- loss ordering: an exploitable gym is the worse error;
- wedge: dual track.

`registries/owner_decisions.toml` holds one dated row per question. `xtask/tests/owner_decisions.rs` requires a
well-formed row for each.

**The forecast witness (BD-002a).** `tools/week1/witness.py` sends a registration's SHA-256 to a TSA and checks the
signed token with the standard library alone. It checks the imprint, the nonce, the CMS signed attributes and the
RSA signature. It also checks the timestamping EKU, the CA flag of each issuer, validity at genTime, and the chain to
a root pinned by SHA-256 in `tools/week1/tsa/`. Tokens are appended to
`archive/forecasts/rl-con-03.witness.jsonl`, and the tape is not rewritten. All 12 RL-CON-03 registrations were
stamped by DigiCert on 2026-12-01, before their 2026-12-13T13:30Z cutoff. `openssl ts -verify` accepts all 12
tokens against the same pinned root.

The tests use copies of the real tokens with tampering planted in them. A seeded test PKI covers the chain rules
both ways: a TSA certificate issued by a non-CA certificate, a signer without the EKU, an expired signer and a chain
to another root. A first draft lacked the CA check, so anyone holding an ordinary certificate under the root could
have issued a TSA certificate. The PKI test catches that mutant.

**The MIS lanes (BD-002a).** `tools/week1/mis_preledger.py` reads the captured USGS MIS workbook using only the standard library. It drops the superscript footnote runs. It registers year-over-year log changes for RL-CON-01 (Table 1a by origin district and the U.S. total; Table 4 clinker by district) and RL-CON-02 (Tables 2a + 2b by destination and the total). The two protocols are empirical quantiles and persistence. October 2026 is registered from the August report: 194 rows, all witnessed before the 2026-12-15 cutoff. `openssl ts -verify` accepts all 194 tokens. Known answers come from published cells, and three planted mutants are caught: a prior month off by one, kept superscripts, and a shifted quantile index.

**C30 (BD-002a).** `tools/week1/c30_preledger.py` registers RL-CON-04: seven C30 Table 1 categories, with the month-over-month log change read from each category's named block. It has two protocols, the four-change empirical quantiles and no change. November 2026 is registered from the 2026-12-01 release, with the posted release at 2027-01-04T15:00Z from the Census calendar. Its 14 rows are witnessed.

**StatCan (BD-002a).** `tools/week1/statcan_preledger.py` registers RL-CON-07 as year-over-year log changes, one tape per table. It uses only values graded normal or A to E. October 2026 ready-mix sales (16-10-0048) are registered for Quebec, Ontario and British Columbia; Alberta's cells are suppressed. The 6 rows are witnessed before the 2026-12-12T13:30Z cutoff. Rail carloadings (23-10-0216) is refused: StatCan has not posted the October release time. While checking the vectors, the CA-01 capture turned out not to be national (16-10-0048 has no Canada row), and its comment in `capture.py` is corrected.

**MSHA (BD-002a).** `tools/week1/msha_preledger.py` registers RL-CON-08, the fourth lane GATE-FCST-01 requires with the three primary lanes. `capture.py` now fetches MinesProdQuarterly.zip (`MSHA-02`, 54 MB, local store). A committed extract is recorded in the manifest as `first-print-derived/1` with its parents' digests. It holds the byte-exact subunit-30 lines of the 83 active cement facilities, the plan's count, reproduced from Mines.zip. The measurand is year-over-year log change of quarterly mill hours. 2026-Q4 is registered for all 83 facilities: cutoff 2027-01-15T00:00Z, 166 rows, witnessed. The extract rebuilds byte-for-byte from its parents. With this, all four lanes GATE-FCST-01 names are registered with baselines and witnesses, with 0 late. The gate's Day-1 TestSpecs and size receipts followed (below).

**A witness fix.** The counting rule first compared `recorded_at` with genTime. DigiCert truncates genTime to the second, so a token requested 0.25 s after its registration was recorded stated an earlier time and was refused. The token was made before genTime + accuracy + 1 s, and the rule now uses that bound on both sides. That is stricter at the cutoff. The stored `t_hi` values are unchanged, and the 220 earlier tokens count as before.

**Day-1 TestSpecs (GATE-FCST-01, GATE-FCST-SIZE-01).** The owner ruled on 2026-12-01 to seal as the plan sets out (FCST-DAY1-SEAL, a fifth row in `registries/owner_decisions.toml`). `tools/week1/day1_testspec.py` writes `archive/forecasts/day1.jsonl` with one record per lane. RL-CON-01, 02 and 03 each register:
- a one-sided DM-HAC test on the cross-series mean loss differential (forecaster against its baseline protocol);
- one look at month 24, α_i = 1/120 and δ_min = 0.3 SD;
- no futility rule, and re-estimation at months 12 and 18.

Each carries its own FX-INF-NULL-01 receipt, made by `forecast_size.py` with `--months`, `--districts` and `--lag` added (digest ff601859…). Its default receipt, the one `check-fcst-size` gates, was identical apart from the script digest. A parallel session meanwhile replaced that interface with `--design` (5ebb57f). The sealed harness is therefore frozen at `archive/forecasts/inference-size/ff601859….py`, following that session's convention, and `day1_testspec.py` makes and re-runs receipts only from it. All three receipts reject the normal critical value (246 to 1,154 screen rejections in 10,000 against a band of 111), so each registers the calibrated 5.861. Power at δ_min is 0.0047 to 0.041, labelled as a shortfall. In plain terms, a 24-month test at this α cannot detect a 0.3 SD edge, so a skill verdict at month 24 is effectively out of reach for these lanes. RL-CON-08 records `NoSkillClaim`. A record binds the registration-tape prefix and the receipt by SHA-256, and `verify --rerun` rebuilds each record and re-runs each receipt from its seed.

The first records gave the re-estimation months but not the procedure. Three amendments add it: ρ_d, φ, n_eff and n_req, used as planning labels only. An amendment binds its record's digest and may add only absent fields. All 7 rows were witnessed by DigiCert on 2026-12-01 before the earliest cutoff (2026-12-13T13:30Z), and `openssl ts -verify` accepts all 7. `witness.py` replays this tape by its schema.

The tests are 12, with 25 planted mutants killed against an unmutated control. A first mutation run was void: under `python3 -I` the test module did not import, so every mutant "failed". The control caught it. Writing the mutants also exposed a real bug: `verify --rerun` raised KeyError on amendment rows. It is fixed and covered.

Two more effects of the merge with that session's work:
- Its lane inventory (`forecast_lanes.py`, compiled into `fconc forecast lanes`) read `day1.jsonl` as forecast registrations and failed its `--check`. It now skips tapes whose rows use a Day-1 schema; `lanes.json` is unchanged.
- Its `preledger.py record --test-spec` bound a design to new RL-CON-03 rows without checking it against the lane's sealed Day-1 record. That session has since closed this: new rows must carry the effective witnessed record and its exact receipt ([`a43c2a6`](https://github.com/Dicklesworthstone/franken_concrete/commit/a43c2a6)), and receipts re-run within 1e-9 across platforms ([`58e1e06`](https://github.com/Dicklesworthstone/franken_concrete/commit/58e1e06)).

On the Linux build worker the RL-CON-01 receipt did not re-run byte for byte. It re-runs exactly on macOS under Python 3.12, 3.13 and 3.15, so the cause is the platform: the harness's Gaussian draws go through libm's log, cos and sin. A re-run now must match every count, flag and string exactly and every float to 1e-9 relative. The refusal names each field that departs.

The skill count stays 0. Skill is claimed only by a lane's sealed test at its analysis month (GATE-FCST-03).

**Not done.**
- RL-CON-07 rail is not registered; it waits for StatCan to post the October release time.
- No second TSA. FreeTSA signs with ECDSA P-384, which this verifier does not check.
- Revocation and the ESS signing-certificate attribute are not checked.
- The fconc-ledger import of the witnesses (fcb-00v.10.1). GATE-ANCHOR-01's 30 planted backdates are now a gate on the Week-1 tools (section 14).

## 14. Planted backdates and the BLS release calendar (2026-12-02)

**GATE-ANCHOR-01 (PX-FCST-01).** The plan's gate reads: "Every counted registration carries a non-git witness with
`t_hi` before its cutoff; 30 planted backdated registrations are uncounted 30/30." `tools/week1/anchor_gate.py`
replays the six registration tapes through their lane readers and checks every RFC 3161 token again. It counts a
registration only when `recorded_at < t_hi + 1 s <= information_cutoff`, which gives 392 of 392 on the committed
archive. It then plants five backdates into a copy of each tape:
- no witness;
- a token minted an hour after the cutoff;
- that token, with its witness line claiming earlier times;
- an on-time token borrowed from another registration;
- the batch claiming a release and cutoff 90 days later.

All 30 are uncounted, each by the defense its vector targets. Two controls per tape must count, so a harness that
could never see a count cannot pass. The late tokens come from a seeded fixture TSA (`fixture_pki.py`, moved out of
`test_witness.py`), which is trusted only inside the gate. `xtask check-anchor` records the gate. It does not take
the script's totals on trust: each lane's fresh counts must equal `lanes.json`, and each lane and vector must appear
once with its expected verdict.

**The gap it found.** The forged-cutoff plant got through on RL-CON-03. That reader replayed each row from the release
time the row itself named, so a batch rewritten with a later release replayed cleanly. A registration made after the
real release could then be witnessed "before its cutoff". The C30 and StatCan readers pin their calendars and the MIS
and MSHA readers derive cutoffs by rule, so all four refused the same forgery. `preledger.RELEASES` now pins BLS's
posted PPI times from October 2026 to November 2027 (08:30 ET). The writer and the reader refuse any other time, and
any target missing from the table, with 222. The committed tape's release matches, so nothing was rewritten.

Verification: 5 mutants of the calendar check and 9 of the gate script were killed, each against an unmutated
control. A negative control restores the old trusting reader, and the forged plant then counts. The build on the
rch Linux worker: clippy clean, 442 tests passed, and check-all 24/24 Pass (GATE-ANCHOR-01 record d246b77f97b27d46).
Verified by this session only.

Delivered capability:
- every registration's witness is re-verified on each `check-all`, and the gate fails if the inventory's count
  differs;
- an RL-CON-03 registration can no longer move its own cutoff.

Not built:
- a Rust token verifier;
- revocation and ESS;
- a second TSA;
- ADR-FCST-01's MIS bound, the last mirror poll that found the first print absent. RL-CON-01/02 use M+45d and
  RL-CON-08 uses Q+15d.

Representative commits: [`2269fe7`](https://github.com/Dicklesworthstone/franken_concrete/commit/2269fe784e9c641136245c969813818b7f5e6f1d) (calendar),
[`9434a7b`](https://github.com/Dicklesworthstone/franken_concrete/commit/9434a7b01c46174b42e8da2fa44e8c3cccb5dd35) (gate). Bead: fcb-00v.10.1 (open).

## 15. Day-1 tests checked as a gate: GATE-FCST-01 (2026-12-02)

**GATE-FCST-01 (P2 §10.7).** The gate reads: "Three primary lanes plus RL-CON-08 are registered with baselines and
witnesses; 0 late. Each lane's Day-1 registration fixes its efficacy test before any of its resolutions exist." Its
parts already existed: the witnessed tapes, `day1_testspec.py`'s records and amendments, and the sealed size
receipts. Until now, nothing checked them together. `tools/week1/fcst_gate.py` prints one receipt and decides
nothing. It reuses the anchor gate's count, which re-verifies every token, rebuilds and re-runs the Day-1 records,
and checks their tokens. `xtask check-fcst` holds the rule:
- RL-CON-01, 02 and 03 (primary) and RL-CON-08 (activity covariate) are registered with the roles `lanes.json` gives
  them.
- Every registration is counted, 0 are late, and every series pairs one forecaster with one NULL-0 baseline.
- Each primary TestSpec fixes a one-sided DM-HAC test on calendar months with one look at month 24 and a positive
  δ_min. It declares the futility rule (none) and the re-estimation at months 12 and 18 with its procedure.
- The three α_i sum to exactly 1/40, computed as fractions.
- Each size receipt hashes to its sealed digest, and xtask recomputes the SHA-256 itself. Each agrees with its
  record field by field, stays within the exact-binomial band recomputed in Rust (at most 74 against K = 111), and
  re-runs from its seed.
- Every Day-1 row was witnessed with t_hi + 1 s before its lane's earliest cutoff.

Verification: the 8 Python tests killed 12 of 12 mutants against an unmutated control. The xtask test plants 15
broken receipts, receipt files and inventories, and each one is named. Build on the rch Linux worker: clippy clean,
444 tests passed, check-all 25/25 Pass (GATE-FCST-01 record 73261ed7fa3773d9). Verified by this session only.

The anchor gate also gained a check. It now lists the registration tapes itself and requires every tape × vector,
so a second tape for an existing lane (RL-CON-07 rail, when it registers) cannot be skipped
([`9a72879`](https://github.com/Dicklesworthstone/franken_concrete/commit/9a72879cfe3e09595d0b6bc145b21393bcd44af3)).

Delivered capability:
- each `check-all` re-proves that the Day-1 tests were sealed, witnessed in time, sized and α-consistent.

Not built:
- the import into `fconc-ledger` (BD-009), so the Week-1 pre-ledger is the counting authority;
- GATE-FCST-03 and every skill claim (skill counts 0).

Representative commit: [`0877d2d`](https://github.com/Dicklesworthstone/franken_concrete/commit/0877d2d6d754931795b943f839443fdfc5979a6b). Bead: fcb-00v.10.2 (in progress).

## 16. IRS Notice 2026-50 pinned and read: GATE-REG-06 (2026-12-02)

**GATE-REG-06 (P3C §23.9; ADR-REG-06; ADR-CO2-05).** The §45Q credit binds through Subpart RR or the IRS
safe-harbor route. The plan kept the safe-harbor route Unknown until Notice 2026-50 was pinned and read against its
source. `tools/week1/reg_notice.py fetch` stored three files under `archive/regulatory/` with a manifest row each:
the Internal Revenue Bulletin 2026-36 HTML page, the bulletin PDF and the notice PDF.
`archive/regulatory/FX-REG-NOTICE-01.json` holds the `VerifyAgainstSource` record (claim, digest, locator, method,
reviewer, uncertainty, caveat). It also holds 19 verbatim readings, each located by two anchors bounding its section
of the notice, and four routes:
- SUBPART-RR is unchanged.
- The IRS safe harbor has seven conditions, joined by AND:
  - the EPA does not launch e-GGRT by March 31 of the next year;
  - the storage falls between 2025-01-01 and December 31 of the year further guidance is published;
  - subpart RR applies as in effect on 2025-12-31;
  - an EPA-approved MRV plan covers the storage dates;
  - a qualified independent engineer or geologist certifies, with an affidavit, under penalties of perjury;
  - all this is complete by the timely filing;
  - the report gives the recapture quantities.
- ISO 27916 for EOR is restated, not modified.
- ISO 27914:2026 is only the subject of a request for comments.

The routes are an agent's reading, so they are Assertion until counsel or the owner reviews them (OPEN-REG-5).
`xtask check-reg-notice`:
- recomputes each pin's SHA-256 and matches it to the manifest;
- finds every quote between its anchors with its own HTML normaliser, written apart from the script's;
- requires the notice text to hash alike in the fixture, the receipt and xtask;
- holds readings to Measured and agent-read routes to Assertion;
- requires the plan's two routes, with every condition backed by found readings.

`reg_notice.py --refetch` re-reads the live page. It reports Current when only markup changed and Stale when the
notice text changed. It runs by hand.

Verification: the 8 Python tests killed 11 of 11 mutants against an unmutated control. The xtask test plants 18
broken fixtures, receipts, manifests and pinned bytes, plus two failed script runs, and each one is named. Each quote was also found in the
notice PDF's text; the bulletin PDF matched 18 of 19 exactly, the other differing only by a line break. Build on the
rch Linux worker: clippy clean, 447 tests passed, check-all 26/26 Pass (GATE-REG-06 record a8662c7b1f0e323c).
Verified by this session only.

Delivered capability:
- the safe-harbor route's conditions are now typed and sourced rather than Unknown;
- every quote is re-proved against the pinned bytes on each `check-all`;
- a re-fetch tells a markup change from a changed notice.

Not built:
- `binding_at` and the S11 evaluation (GATE-REG-01/02, M1);
- counsel or owner review of the routes;
- pins for Notice 2026-1, T.D. 9944, and the facts the conditions need (the EPA's e-GGRT launch date per reporting
  year, MRV plan approvals).

Representative commit: [`f5b787b`](https://github.com/Dicklesworthstone/franken_concrete/commit/f5b787b172f5b0ba9652fd1cfa86b7f1b60c78b7). Bead: fcb-00v.27.3 (in progress).

## 17. The conservation ledger under a gate: GATE-CONS-01, M0 leg (2026-12-02)

**GATE-CONS-01 (P2 §12.5; ADR-CONS-01..03; INV-CONS-1..3).** `fconc_ledger::conservation` was built and unit-tested
but no gate checked it. `xtask check-cons` now does, and it runs in `check-all`. xtask depends on `fconc-ledger` for
this; the atlas row and the lock file say so.

The fuzz runs 10⁶ seeded commits against `ConservedLedger`, on 16 fixed chunks so the record does not depend on the
core count:
- About half are broken one way: a closing moved, a residual parked in a plug stock, a draw on an empty plug, a
  closing dropped or duplicated, or a reaction product left at its opening. About one commit in nine overdraws a
  stock instead.
- xtask keeps its own inventory in integer ticks of 1/2520 mol, so its oracle shares no arithmetic with the ledger.
- The oracle refuses a commit unless its closings cover exactly the touched stocks, once each, and each equals
  opening + in − out + Σ coefficient × extent and is nonnegative.
- For each accepted commit, xtask recomputes every species and element balance and compares them with the ledger's
  audit.

On the seeded run, the oracle found 364,280 commits balanced and 635,720 not. The ledger accepted every balanced
one and refused every other with 226. No refusal moved the inventory, and no audit differed.

Known answers, each against the real ledger:
- FX-CONS-CALC-01. 1,000 kg CaCO₃ gives 560.29 kg CaO and 439.71 kg CO₂, with carbon 120.003 kg before and after
  and CO₂/CaO 0.784799. The ledger's moles at the plan's atomic weights equal `fconc_core::kiln`'s masses exactly.
  The second table (C 12.011, O 15.999) gives 120.007 kg and fails.
- FX-CONS-CAPTURE-01. CO₂ moves kiln → Gas → Captured → Stored with carbon unchanged at every step. A planted
  capture that deletes CO₂ is refused 226.
- The planted plug-account commits are refused 226.
- FX-CONS-SCALE-01. A +0.7% scale bias is kept raw as a 7-unit physical residual. Attributing it is refused 213,
  and booking the bias as a transition is refused 226.
- FX-WATER-01..03, and the runtime half of FX-CONS-WATERDIM-01 (W ≤ r_max × M_cm in mass).
- FX-QTY-ALLOC-01 and FX-QTY-MOIST-01 run through the observation audit with no physical residual. With one
  receipt unlinked, the audit is refused 227.

Verification: the xtask test plants three sabotaged ledgers, and each is named: one accepts every commit, one
refuses every commit, and one drops its element rows. Build on the rch Linux worker: clippy clean, 450 tests
passed, check-all 27/27 Pass (GATE-CONS-01 record e9446306d24a36a3). Verified by this session only.

Delivered capability:
- each `check-all` now checks that the conservation ledger refuses unbalanced and plugged commits and accepts
  balanced ones;
- the ledger's reported species and element balances are checked against an independent oracle;
- the kiln masses and the ledger's moles are tied to the plan's one atomic-weight table.

Not built:
- FX-CONS-WATERDIM-01's compile-time half (a mass compared with a ratio must not type-check), which needs a
  compile-fail harness;
- P3C's `ElementalCarbon` states (no `CarbonState` type exists yet; the capture compartments carry the names);
- the M1 kernel leg (BD-085).

Representative commit: [`15917f4`](https://github.com/Dicklesworthstone/franken_concrete/commit/15917f4266e06d43860f23a88ae2209c5708437f). Bead: fcb-00v.9.2 (in progress).

## 18. Exposure postings under a gate: GATE-POST-01, M0 toy leg (2026-12-02)

**GATE-POST-01 (P4 §27.9, §27.22; IR-14; GPR EM-01, EM-02).** `fconc_core::econ`'s exposure book had its own tests but no
gate. `xtask check-post` now runs the gate's M0 toy leg (the identity and discount fixtures) in `check-all`.

The fuzz runs 10⁴ seeded paths for each of the plan's four outcome families: `Requirement`, `ContractEconomic`,
`Physical` and `Credit`. The kernel has no family field, so each family is a lifecycle profile of xtask's own: its
loss components, how often exposures settle, are released or stay open, and how many remeasurements and payments
they get.
- A path holds 2 to 5 exposures open at once over two projects. Each is recognized, remeasured 0 to 4 times, then
  settled with 1 to 4 payments at seeded dates, released, or left open.
- Each path draws a discount curve that is positive and not monotone, with d(anchor) = 1.
- Every factor is n/10⁶, so xtask keeps its books in integers and shares no arithmetic with the kernel.
- Per path, xtask checks:
  - every exposure's postings and state, the six PV totals and undiscounted cash, against its own books;
  - FX-POST-IDENT-01 pathwise on the kernel's postings;
  - a twin path that recognizes one exposure later, at its value carried by d(t₀)/d(t₁), and must give the same
    totals;
  - one planted invalid event of 16 kinds (an overlapping key, a closed or empty settlement, reused, doubled or
    foreign cash, payments outside the valuation window, a backdated event, a future or redated cause, a negative
    value, a conflicting discount factor, an unknown exposure, another currency). Each must be refused with the
    expected code (633, 169, 606 or 161), and the book must be left unchanged.

On the seeded run, the kernel matched xtask on every count:
- 140,154 exposures and 480,321 events: 0 valid events refused, 0 postings or totals different from the oracle,
  and 0 identity breaks;
- 39,956 twins: 0 changed totals;
- 40,000 planted events: all refused with the expected code, with the book unchanged.

Known answers:
- FX-DISC-01: $100 recognized now and $200 paid in a year at 10% book $181.8182 (2000/11, kept off the cash lattice
  as 2000000000/11 quanta), never the split convention's $190.9091.
- The same NPV whether the $100 is recognized on day 0, 182 or 365, and under direct settlement or the full journal.
- FX-POST-IDENT-01: 100 + 60 + 40 = 200.

Verification: the xtask test runs two planted records, and each is named.
- A book that accepts every event gets InvalidEventAccepted on each planted event.
- A reading that books settlements by the split convention, d(t₁)·(L − m), is named four ways: by the identity, by
  the oracle, by the recognition-date twins, and by FX-DISC-01 at $190.9091.

Build on the rch Linux worker: clippy clean, 453 tests passed, 0 failed, check-all 28/28 Pass (GATE-POST-01 record
c51c88d2df96db51). Verified by this session only.

Delivered capability:
- each `check-all` re-proves the posting identity and discount invariance of the exposure book against an
  independent integer oracle, across four lifecycle profiles;
- the book's atomic refusals are checked for 16 kinds of invalid event.

Not built:
- the gate's other legs (BD-025): per-stratum calibration (FX-MON-STRATA-01), the budgeted e-process monitor
  (FX-MON-DELAY-01, FX-MON-MULTI-01), the truncation detector (PX-GYM-03), and the M1 leg on `Micro-Drum-01`;
- an outcome-family field in the kernel.

Representative commit: [`9f65d81`](https://github.com/Dicklesworthstone/franken_concrete/commit/9f65d814fbb18399b81d8f2bf5155a0e6cedfa64). Bead: fcb-00v.19.2 (in progress).

## 19. Eq. H-3 and the kiln species balance under a gate: GATE-KILN-SPECIES-01, M0 leg (2026-12-02)

**GATE-KILN-SPECIES-01 (P3A §14.4, §14.9; ADR-KILN-06; IR-22; GPR D05, D09, D10, R11).** `fconc_core::kiln` had its own
tests but no gate. It computes Eq. H-3 with both nc terms, the molar carbonate path, and calcination with capture.
`xtask check-kiln` now runs the gate's M0 leg in `check-all`.

The formula check (IR-22): the plan states Eq. H-3 three times, at P2.md:601, P3A.md:445 (§14.4) and
APP_D_lead.md:75. The gate parses each statement into an expression tree; the trees must be identical.
- On 10⁴ seeded clinker assays, the tree must give `h3_factor`'s two terms and its total exactly.
- Its constants must be CO₂/CaO and CO₂/MgO to three places on the §32.5 atomic-weight table: 0.784799 → 0.785 and
  1.09193 → 1.092. Ca 40.08's 0.784771 fails.

The fuzz:
- On the same assays, `carbonate_model` must equal xtask's own molar arithmetic.
- 10⁴ seeded carbonate feeds, extents and capture fractions run through `calcine_and_capture`. Ca, Mg, C, O, total
  mass and carbon must close exactly, every field must equal xtask's, and capture may change only the stack/storage
  split.
- 10 planted impossible assays and feeds must each be refused 184.

On the seeded run, all counts were 0.

Known answers:
- KAT-KILN-03: SRM 2686a gives 555.63 kg/t. With 1% ncMgO it gives 544.71 kg/t, Δ −0.01092 t/t codified (exactly)
  and −0.010919 molar. 0.3% residual carbonate means the physical path emits 2.354 kg/t less, and Eq. H-3 counts it
  in ncCaO.
- KAT-KILN-04: feeds A and B give 2.038 and 1.834 GJ/t, 0.50298 and 0.45268 t/t physical, and 0.50311 and 0.45280
  codified. This is the plan's M1 KAT, computed here on kiln.rs.
- KA-CON-21: 0.52663 codified, 0.52650 molar.
- FX-KILN-CALC-01 and FX-KILN-CAPTURE-01 through kiln.rs: 560.29 kg CaO + 439.71 kg CO₂, carbon 120.003 kg. Capture
  0.9 stores 395.74 kg, and the stack falls by the same amount.
- The ledger halves of FX-KILN-CALC-01, -CAPTURE-01 and -BIAS-01 are GATE-CONS-01's fixtures, rerun.

Verification: the xtask test runs three planted records, and each is named.
- App D's MgO constant drifting to the molar 1.0919 is named H3FormulaDiverges, at APP_D_lead.md:75, and nothing
  else.
- Eq. H-3 computed on the molar path (the two routes mixed) is named H3FormulaDiverges and KnownAnswerMismatch.
- A capture that deletes the CO₂ it stores is named KilnDiffersFromOracle, ElementBalanceBroken and
  KnownAnswerMismatch.

Build on the rch Linux worker: clippy clean, 455 tests passed, 0 failed, check-all 29/29 Pass (GATE-KILN-SPECIES-01 record
0832035411dd54ef). Verified by this session only.

Delivered capability:
- each `check-all` re-proves that the three statements of Eq. H-3 in the plan are one formula, and that kiln.rs
  computes exactly that formula;
- kiln.rs's carbonate path and calcination conserve every element.

Not built:
- the `SpeciesMass` and `ElementalCarbon` export records and their P3C §24.4 schema (no such types exist);
- the M1 leg on the kiln kernel's reaction-extent ledger (ADR-KILN-09).

Representative commit: [`150d636`](https://github.com/Dicklesworthstone/franken_concrete/commit/150d636e400361d9d1253d873a6c2a782372dcae). Bead: fcb-00v.27.1 (in progress).

## 20. Proper scores under a gate: GATE-SCORE-01, M0 leg in part (2026-12-02)

**GATE-SCORE-01 (P2 §10.3, §10.7; ADR-FCST-03; GPR EM-10; IR-19).** `fconc_ledger::forecast_registry` had its own tests
but no gate. It holds the exact quantile, interval, WIS and Brier scores behind the paired-forecast replay.
`xtask check-score` now runs the part of the gate's M0 leg that this code can answer, in `check-all`.

FX-SCORE-PROPER-01, Brier half:
- The grids are the 1,326-point step-0.02 grid of 3-outcome forecasts and the 51-point binary grid.
- Every grid truth, including `gpr_P2/nums.py`'s four registered truths, must be the unique minimizer of its
  expected Brier score.
- Every Brier value must equal xtask's integer arithmetic.

FX-SCORE-CRPS-01:
- N(0,1) quantiles are placed at levels k/(K+1) and scored with unit weights. At y = 0, twice the mean pinball is
  0.2467282, 0.2359120 and 0.2339273 for K = 9, 99 and 999, falling to the analytic CRPS 0.2336950. At y = 1 it falls
  to 0.6024414.
- The unfactored mean is 0.5005 of the CRPS.
- xtask has its own five N(μ, σ) forecasters. Their ranking is the same at K = 99, at K = 999 and analytically.

Registration: 20 planted improper forms must each be refused 244. They are grids, intervals (α 0 or 1 among them),
WIS forecasts and probability forecasts.

Fuzz: 10⁴ seeded quantile grids, WIS forecasts with their intervals' Winkler scores, and categorical forecasts. Each
must equal xtask's arithmetic. Two identities must also hold: WIS = 2/(2K+1) × the pinball sum on its 2K+1
quantiles, and a two-outcome categorical Brier is twice the binary one. All counts were 0.

Verification: the xtask test runs two planted records, and each is named.
- A linear score, 1 − p(y), is named ScoreNotProper and ScoreDiffersFromOracle.
- Quantile scores halved (the factor-2 convention lost) are named KnownAnswerMismatch (FX-SCORE-CRPS-01) and
  ScoreDiffersFromOracle.

Build on the rch Linux worker: clippy clean, 457 tests passed, check-all 30/30 Pass (GATE-SCORE-01 record
22e1c416b0a228db). Verified by this session only.

Delivered capability:
- each `check-all` re-proves that the Brier score the replay uses is proper on the plan's grids;
- the quantile score converges to CRPS with the plan's convention;
- an improper forecast or grid cannot be registered.

Not built:
- the log score, which `forecast_registry` does not implement. FX-SCORE-FLOOR-01 (the floored rule and its refusal
  at registration; the genuine log score's known answers) and the log and clipped halves of FX-SCORE-PROPER-01
  therefore stay open.

Representative commit: [`8f072f7`](https://github.com/Dicklesworthstone/franken_concrete/commit/8f072f743b9677e7a75d2c06b3a972b43f9a377a). Bead: fcb-00v.23.1 (in progress).

## 21. The no-laundering rules under a gate: GATE-CLAIM-01, M0 leg in part (2026-12-02)

**GATE-CLAIM-01 (P2 §7, §7.9, §11.5; ADR-CLAIM-03, ADR-CLAIM-09; GPR EM-05, EM-06; IR-15).** `fconc_core::claim`
holds the evidence-class order, the NL-1 derivation rule, validity supports, the origin and information-set
admission checks, and the INV-ENV-1 decision-grade summary that every envelope carries. It had its own tests but
no gate. `xtask check-claim` now runs the part of the gate's M0 leg that this code can answer, in `check-all`.

The class order:
- xtask writes the ADR-CLAIM-03 partial order (P2.md:51) as an explicit covering relation.
- On all 64 pairs and 512 triples, `meet` must equal the greatest lower bound found by search, and `at_least` must
  equal the order. `meet` must be commutative, associative and idempotent.

NL-1 and NL-2 on 10⁵ seeded provenance DAGs (340,683 derived nodes):
- Each derived node is checked against xtask's own propagation. Its class must be glb(ceiling, glb(inputs)), using
  the §7.4 ceiling table (P2.md:221). Its origins must be the union of its inputs' origins, and its availability the
  latest of theirs. Its support membership at a seeded point must match too.
- Every possible stored label is judged (2.7 million). A label at or below the computed class passes; any other
  refuses 201.
- 8,839 planted invalid derivations are each refused with their code. They cover a model, bridge or transfer without
  its own support (208), a derivation posing as an observation (201), and a derivation with no input (200).

NL-9 and admission:
- Each DAG's last node is admitted for a seeded use: a mode, purpose, target origin, information cutoff and support
  point.
- xtask predicts which rules the use breaks: support (208), synthetic ancestry for an observed target (407), a
  counterfactual outside Sim (404), the cutoff (206), and an assertion as a decision input (202).
- The module must accept exactly when no rule is broken, and otherwise refuse with one of the broken codes.
- The run drew 10,628 uses that break no rule. Uses that break one rule alone: 208 38,598, 407 431, 404 633,
  206 5,742, 202 1,132.

INV-ENV-1, the decision-grade floor, on the same DAGs:
- Each DAG gives one summary over 1–3 of its nodes, with seeded knowledge states, calibration, support points and
  use context. These summaries come from a second seeded stream, so the DAG numbers above are unchanged.
- The module's reasons must be exactly the conditions P2.md:1469 says fail, each once and in P2's declaration order.
  It must be decision-grade exactly when none fails, and its weakest class, origins, validity and calibration flag
  must agree.
- The world rule is xtask's reading of INV-P3: a Sim receipt fits only Sim, and a real decision fits only Real.
- The run drew 1,644 decision-grade summaries and 98,356 that are not. Each condition failed alone at least 43
  times (synthetic_origin); class_below_modelled_calibrated failed alone 5,004 times.

Known answers:
- FX-EVID-NL1-01: mass / density from two Measured leaves is Derived, and a planted Measured label refuses 201.
- FX-EVID-NL1-02: a validated maturity model is ModelledCalibrated. It is admitted at 20 °C inside its 5–35 °C
  support and refused 208 at 40 °C.
- FX-EVID-NL1-03, copy half: a copied assertion stays Assertion.
- FX-EVID-NL1-04, class half: an exact st → µg conversion stays Measured.
- FX-ORIGIN-01..03, in one run:
  - a synthetic cylinder cannot calibrate a real sensor (407);
  - a real lab result ingested read-only in Shadow calibrates a real-material model;
  - the same result cannot enter an earlier forecast's information set (206).
- INV-ENV-1 on FX-ENV-EPI-01's example block (P2.md:1500): a Known, unassessed ModelledUncalibrated public
  observation, used descriptively in Shadow, gives exactly `class_below_modelled_calibrated, world_not_real`.
- The eight reasons are spelled on the wire as P2.md:1442 spells them.
- A calibrated, Known measurement for a real decision is decision-grade; a summary of nothing is not.

Verification: the xtask test runs three planted records, and each is named.
- NL-1 as "the weakest input's class", the rule P2 rejects, is named DerivationDiffersFromOracle,
  InvalidDerivationAccepted and KnownAnswerMismatch (FX-EVID-NL1-01).
- Shadow treated as a synthetic target, the one-axis model ADR-CLAIM-09 rejects, is named AdmissionDiffersFromOracle
  and KnownAnswerMismatch (FX-ORIGIN-01).
- A summary that assumes the UnmodeledRisk wrapper is present is named SummaryDiffersFromOracle, and nothing else.

Build on the rch Linux worker: clippy clean, 459 tests passed, check-all 31/31 Pass (GATE-CLAIM-01 record
d9a9cdabc6a4b491). Verified by this session only.

Delivered capability: each `check-all` re-proves the following.
- No derivation in `fconc_core::claim` labels a value above what its transform and inputs support.
- Synthetic, counterfactual and late evidence cannot reach an observed target or an earlier information set.
- `decision_grade` is true only on INV-ENV-1's floor, and the reasons are listed exactly as P2 orders them.

Not built:
- NL-3 and FX-VERIFY-01..03. No attestation, `AdoptForDecision` or `VerifyAgainstSource` code exists, so
  FX-EVID-NL1-03's signature half is not checked either.
- FX-EVID-NL1-04's lineage: evidence carries no observation id or derivation edges.
- FMT-CLAIM-1 golden bytes.
- The planted `metric_key: String` build failure. There is no `Claim<T>` type, and the check needs a compile-fail
  harness.
- NL-4..NL-8 and NL-10..NL-14.

Representative commits: [`8341045`](https://github.com/Dicklesworthstone/franken_concrete/commit/8341045d39137906c05bb346315ee00e10793abb) (the gate),
[`15a6076`](https://github.com/Dicklesworthstone/franken_concrete/commit/15a6076df128efcc5b33ba2c56caa2c908d2e49d) (INV-ENV-1). Bead: fcb-00v.7.1 (in progress).

## 22. The ledger rebuilt by a second verifier: GATE-LEDGER-01, M0 leg in part (2026-12-02)

**GATE-LEDGER-01 (P2 §12.5, P2.md:1823; GPR A13; IR-23).** `fconc_ledger` holds the journal, CAS and MMR that every
tape and Sim record is written to, with the durable store, the archive and the conserved Sim adapter on top. Its own
tests covered it, but no gate did, and nothing outside the module rebuilt a journal. `xtask check-ledger` now runs
the part of the gate's M0 leg that this code can answer, in `check-all`.

xtask's verifier:
- It is written from `crates/fconc-ledger/CONTRACT.md`, not from the module's code. It shares only BLAKE3's
  derive-key function with the module.
- It decodes each FCLJ v1 row from the contract's byte layout and chains the entry digests.
- It computes the MMR root from perfect subtrees; the module folds an incremental frontier.
- It reads every body back from the exported objects with the tree shape the contract fixes, and builds its own
  (world, segment) index.

On 2,000 seeded journals (31,974 rows, 21.4 MB of bodies in 29,901 objects):
- The journals mix all four principal kinds, all four worlds and three segments. Bodies include empty, repeated and
  4 MiB-boundary ones (4 MiB, 4 MiB + 1, and 8 MiB + 17 of repeated leaves). There were 2,690 writer rotations.
- After every append, the module's checkpoint must equal the verifier's.
- Each row must re-encode to its own bytes and be 163 or 227 bytes long. Each body must read back byte for byte.
- The module's index must equal the verifier's.
- Each projection rebuilt after an export and import into a fresh CAS must equal the live one.
- All of those counts were 0.

Planted breaks:
- Twelve in-memory kinds, each refused 222 (exit 8) on all 1,870 journals with two or more rows. Every one was refused
  by xtask's verifier too.
  - Tampered bytes: a flipped bit, a dropped row, two swapped rows, a trailing byte.
  - Wrong checkpoints: a stale one, and one from another cell.
  - A missing body object, and a tampered object offered at import.
  - Four forgeries whose digest chain and checkpoint xtask recomputes, so only the replay's own rules can catch them:
    a lower epoch, a sequence gap, a row from another cell, and a broken previous-digest link.
- 2,690 appends with a fenced writer token, each refused 224 (exit 6) before any object was stored.

Storage, on every 100th journal:
- The same appends through the durable store gave the in-memory journal's checkpoint after every append (20 stores).
  The store also passed `verify`, `restore_verify` and a reopen.
- Each archive was published twice and restored (20 archives).
- Planted on disk, every one refused:
  - a rolled-back durable checkpoint: 239 (exit 8), 18/18;
  - a flipped bit in a durable row: 222, 20/20;
  - a flipped bit in a durable object: 222, 20/20;
  - a flipped bit in an archive file: 222, 20/20.

The conserved Sim projection:
- Four durable conserved journals took 600 of GATE-CONS-01's seeded commits. A live ledger took the same commits, and
  the two accepted and refused alike (150 accepted, 450 refused).
- After each of 12 reopens, the ledger rebuilt from the bare durable journal and from the conserved adapter equalled
  the live one.
- Every record decoded to itself and re-encoded to its own bytes.
- Planted, each refused 222 (exit 8), 7/7:
  - five stores: an opaque row after the opening, two openings, a transition first, a Replay-world row, and the store
    opened for another segment;
  - two records: a trailing byte, and version 2.
- GATE-CONS-01's generators are shared with `cons_gate.rs`, made `pub(crate)` without changing their draws.

Known answers from the contract: an empty journal checkpoints sequence 0, an all-zero last digest and the frontier
hash of count 0. Empty content is one empty leaf.

Verification: the xtask test runs one planted record, and it is named.
- The record is a replay that derives its expected checkpoint from the rows it checks.
- It is named PlantedBreakAccepted, and nothing else: a stale checkpoint and another cell's checkpoint get through.

Build on the rch Linux worker: clippy clean, 461 tests passed, check-all 32/32 Pass (GATE-LEDGER-01 record
31f2eb78f26836a8). Verified by this session only.

Delivered capability: each `check-all` re-proves the following.
- A journal written by `fconc_ledger` rebuilds byte-identically in a verifier that does not share its code.
- The durable store and the archive restore the same projection.
- A tampered or forged journal, store or archive is refused 222 (exit 8), and a fenced writer cannot publish.

Not built:
- The plan's 100 registered certificates: no certificate code exists.
- The second ISA: this gate runs on one machine.
- `fconc-verify` itself: the verifier here is xtask's.
- The M1 fsqlite projection.

Representative commit: [`33e17ae`](https://github.com/Dicklesworthstone/franken_concrete/commit/33e17ae672f6cb8d8bf023b9c29838016979a797). Bead:
fcb-00v.9.1 (in progress).

## 23. A writer killed mid-publish: GATE-CRASH-01, M0 journal-and-CAS leg in part (2026-12-02)

**GATE-CRASH-01 (P2 §12.5, P2.md:1835; GPR A20; IR-23).** FX-CRASH-01 asks that a writer killed at any point of
the durable publish recovers to the prior or the new frontier, never a mix, and that every such state is classified
as interrupted or clean, never as corruption. `fconc_ledger::durable` tested this with error injections inside one
process, and its contract says these "do not establish ... the full plan's 1,000 process kills per boundary".
`xtask check-crash` now kills a real writer process, in `check-all`.

The harness:
- The module's boundary observer (`append_with`) is private, so xtask cannot stop a writer at a named boundary. It
  kills a real one at seeded random times instead.
- `xtask crash-writer DIR SEED` opens the store, prints `ready`, then appends seeded bodies of 0–8 KiB until it is
  killed, printing each acknowledged checkpoint.
- Two kills in three come 0–20 ms after `ready`. The third comes 0–20 ms after the spawn, during start-up or `open`'s
  own epoch publication.

After each kill:
- `recovery_plan` must classify the store as Clean or interrupted, and never refuse it (0 false Corruption).
- An interrupted store must refuse `DurableJournal::open` with 240 (exit 6).
- The checkpoint must be the last acknowledged one, or the single append after it whose prefix is that checkpoint.
- Recovery must leave a store that `verify`, `restore_verify` and a reopen accept.
- Half of the interrupted stores' recoveries (`xtask crash-recover DIR`) are themselves killed. The checkpoint must
  survive, and recovery must succeed on retry.
- At least one kill must leave an interrupted publication, or the run exercised nothing.

The record holds only what the pass rule fixes. On every run:
- 400 kills, with 0 states not classified Clean or interrupted, 0 frontiers that were neither the prior nor the new
  one, 0 refused recoveries, verifies or reopens, and 0 interrupted stores that opened.
- At least one kill left an interrupted publication.
- The final store rebuilt in GATE-LEDGER-01's verifier.
- Planted on copies of the final store, 3/3 refused:
  - a flipped bit in the last row's body root object: 222 (exit 8) at `recovery_plan`, as Corruption;
  - a flipped bit in a committed row: 222 (exit 8), likewise;
  - recovery against an older checkpoint: 239 (exit 8).

What the kills left depends on timing, so it is printed with the run and not recorded. In the first run on the rch
worker, 400 kills found 54 acknowledged appends. 339 stores were interrupted, and every one refused `open` with 240;
167 of their recoveries were themselves killed. The kills reached most phases of the publish:

| State after the kill | Frontier | Kills |
|---|---|---|
| clean | prior | 29 |
| pending marker | prior | 93 |
| pending marker + staged object | prior | 85 |
| pending marker + unreferenced object | prior | 34 |
| journal tail + pending marker + unreferenced object | prior | 40 |
| HEAD.next + journal tail + pending marker + unreferenced object | prior | 42 |
| HEAD.next (`open`'s epoch publication) | prior | 21 |
| pending marker | new | 24 |
| clean | new | 32 |

Every store lives for 10 kills and is then replaced by an empty one, so each full-store verification stays small.

A busy writer lock (224) is retried for up to a second. In the first test-suite run, a kill's writer found its store's
lock held: the test binary forks processes from other threads, and a forked child shares a lock's file description
until it execs. Only a lock held longer than a second now counts. GATE-LEDGER-01's durable and conserved legs, which
run in the same binary, take the same retry.

Verification: the xtask test runs one planted record, and it is named. A recovery that quarantines nothing is named
RecoveryFailed once the first interrupted store fails to verify.

Build on the rch Linux worker: clippy clean, 462 tests passed, check-all 33/33 Pass (GATE-CRASH-01 record
13de8409725a7235, byte-identical across runs with different kill timings). Verified by this session only.

Delivered capability: each `check-all` kills a real ledger writer hundreds of times. It re-proves that recovery
never loses an acknowledged append, never mixes two frontiers, and never mistakes an interruption for corruption.

Not built:
- Kills at each named boundary, 10³ per boundary. They need the module's boundary observer, which is private.
- Power loss: a killed process keeps the page cache.
- FX-RESTORE-01: no certificates, sealed keys or FA frontier exist.

Representative commit: [`df12eaa`](https://github.com/Dicklesworthstone/franken_concrete/commit/df12eaa277557efe45145e52ac4de051cdd48496). Bead:
fcb-00v.22.1 (in progress).

## 24. The confidentiality label, built and gated: GATE-CONF-LATTICE-01 (2026-12-02)

**GATE-CONF-LATTICE-01 (P2 §7.3 ADR-CLAIM-08, §7.9, INV-CLAIM-5; GPR EM-07).** This is the first module built under
the owner's ruling of 2026-12-02. The ruling allows new fconc-core modules for the M0 toy gates, and no edits to
existing domain files.

The module, `fconc_core::conf`:
- `ConfLabel` is a product of compartments (tenant, firm, desk, a desk's customer) and restrictions (MNPI, CBI,
  personal data, embargo).
- `flows_to` is the subset order and `join` is set union. `readers`, computed against a `Directory` of members and
  clearances, intersect on every join.
- `restricted_population` is P3C ADR-FENCE-08's predicate.
- `join_fenced` refuses 702 when a join holds two firms' private compartments. `lower` refuses 408 without a matching
  `Declassify` act. Both codes are registered to fconc-core.

`xtask check-conf`, in `check-all`:
- FX-CONF-LATTICE-01 runs exhaustively on the plan's 6-atom domain (64 labels, 4,096 pairs, 262,144 triples) against
  xtask's bitmask model of the labels.
  - The join, the order, commutativity, associativity, idempotence and least upper bound: 0 breaks.
  - Over 8 principals, readers equal the intersection of the atoms' members, and readers(a ∨ b) = readers(a) ∩
    readers(b) on every pair.
  - `restricted_population` is true on exactly 62 labels and survives every join.
- On 10⁵ seeded pairs over 18 atoms and 16 principals, no join adds a reader. `join_fenced` refused 702 on exactly
  the 80,817 pairs that span two firms.
- FX-CONF-JOIN-01: Cbi(A) ∨ DeskPrivate(B, D), two CBI sources, two desks of one firm, and customer secrecy ∨ MNPI are
  each representable with intersected readers, 4/4, and an empty intersection is representable.
- FX-CONF-FENCE-01: 702 and 408 as the plan states, 4/4. A matching act lowers a label, and a raise needs no act.

Verification: two planted joins are named. One keeps only the left side's restrictions; the other treats MNPI as a
universal top, the alternative ADR-CLAIM-08 rejects. The first version of the gate corrected the join table to the
model before checking the laws, which hid a broken join. The planted record caught this, and the gate was fixed
before commit.

Not built:
- Labels on claims or receipts.
- Enforcement at ingest or release.
- A check that a `Declassify` authority holds that power.
- 211/212 at release.
- P3C's release ledger.

The plan leaves `LabelOrigin`, `ReasonId`, `DeclassifyScope` and `ReaderSet` unspecified; here they are minimal.

Representative commit: [`25f0d94`](https://github.com/Dicklesworthstone/franken_concrete/commit/25f0d942d8e43f2874d86141f5a7a8c47e2e1f77). Bead:
fcb-00v.20.1 (in progress).

## 25. Three-valued regulatory applicability: GATE-REG-05, M0 toy (2026-12-02)

**GATE-REG-05 (P3C §23.3–23.5 ADR-REG-02, INV-REG-3/4, §23.9; GPR R09).** The module, `fconc_core::status`:
- The closed `IndeterminateReason`, and Kleene `Tri` with `and3` and `or3`.
- `binds_of`: the OR over paths of the AND over each path's conditions.
- `Obligation::binding_at(valid, record)`. A condition reads only the inputs recorded by the record time, and keeps
  them distinct:
  - repeal and vacatur are false from their effective dates;
  - a verified stay is false, and an unverified one Indeterminate;
  - absent evidence is Indeterminate, never false;
  - planned and proposed stages enter `watch` and never bind.
- An accrued-duty path is false outside its period, and an enforcement pause sets `enforcement` only.

`xtask check-reg-tri`, in `check-all`:
- `and3` and `or3` match min and max on all 9 pairs, reasons included.
- `binds_of` matches a min/max reference on all 60,879 assignments of every shape of 1–3 paths × 1–3 conditions,
  the 3⁹ = 19,683 table included.
- FX-REG-TRI-01's five cases, at two valid dates and two record times, give ADR-REG-02's values in all 20 bindings.
  These expected values are xtask's reading of the ADR.
  - A repeal with a savings clause is Yes for the accrued period and No after it once the repeal is recorded.
  - An enforcement pause leaves `binds` alone.

Verification: ADR-REG-02's withdrawn rule, which never produced No, is planted and named KleeneTableMismatch.

Build on the rch Linux worker, with section 24: clippy clean, 467 tests passed, check-all 35/35 Pass (records
e208289405305bfe and 1a44f791a94a330d). Verified by this session only.

Not built: the registry rows (M1), the instrument registry and bitemporal fact store, modifiers, jurisdiction claims,
obligation classes and `EvidenceState`.

Representative commit: [`78807d3`](https://github.com/Dicklesworthstone/franken_concrete/commit/78807d3ab3a9754a91e29189a6193326f36c6e80). Bead:
fcb-00v.27.2 (in progress).

## 26. The UnmodeledRisk wrapper and Good–Turing admission: GATE-UU-01, M0 toy (2026-12-02)

**GATE-UU-01 (P2 §7.3 ADR-CLAIM-06, §7.9; GPR EM-08; OPEN-CLAIM-2).**

The new module, `fconc_core::uu`:
- `UnmodeledRisk` holds one or more typed components under a combination rule.
  - An empty wrapper refuses 402.
  - A `NotDecisionRelevant` whose robustness check did not run and pass refuses 236.
  - A rendering that drops any component refuses 402.
- `UnionBound` adds the contamination masses, capped at 1; `MaxOf` takes the largest.
- `admit_missing_mass` admits a Good–Turing `MissingMass` only when all of these hold; otherwise it refuses 235:
  - a registration for its taxonomy (OPEN-CLAIM-2's fail-closed default, so none is admitted until one is
    registered);
  - a stationarity check that ran and passed;
  - one taxonomy edition across the sample;
  - at least the registered n_min observations.

`xtask check-uu`, in `check-all`:
- FX-UU-GT-01 reproduces the plan's E[GT] 0.044814, E[M₀] 0.044370 and bias 0.000444 (≤ 1/n) for geometric
  categories at n = 100. In 10⁴ seeded samples, both means fall within 4 standard errors.
- FX-UU-GT-02 and -03: a failed or unrun stationarity check, a regrouped taxonomy, an unregistered taxonomy, and one
  draw below n_min each refuse 235. One draw's singleton fraction of 1 stands against E[M₀] 0.888889.
- FX-UU-COMBO-01: a climate stress bound, a legal flip margin, a sensor ε and an unknown-chemistry set all survive
  rendering; dropping any one refuses 402. 236 is refused as stated.

Verification: two planted records are named. One is an admission that ignores the stationarity check; the other is a
renderer that drops the last component.

Not built: the wrapper attached to claims, and a registered bound or n_min. References are opaque, and the stress
bound is carried as text.

Representative commit: [`d61e4df`](https://github.com/Dicklesworthstone/franken_concrete/commit/d61e4df2970c1313f6c1ff06a01fd10a46fd7291). Bead: fcb-00v.20.3
(in progress).

## 27. Recorded external determinations: GATE-DETERM-01, M0 toy (2026-12-02)

**GATE-DETERM-01 (P2 §7.3 ADR-CLAIM-11, INV-CLAIM-7; GPR R01).** FC records a determination that a party with
authority issued; it never issues one.

The new module, `fconc_core::determ`:
- `ExternalDetermination::record` refuses 233 for an agent or service issuer and for an unverified source, so a
  model's suggestion cannot mint a determination.
- `Recorded::applies(use, at, record)` refuses 234 outside the determination's exact scope, subject version,
  conditions or validity, and for any dispatch. A revocation ends applicability from its effective time, as known
  from its record time. The historically valid record survives.
- Every rendering says the act is not FC's, and carries the eight hard-false flags.

`xtask check-determ`, in `check-all`, runs FX-DETERM-01 on a signed DOT source approval:
- It is rendered with its exact scope.
- Six out-of-scope uses refuse 234: a mix, another source version, a missed condition, an EPD verification, a
  dispatch, and the expired approval.
- Three would-be mints refuse 233: an agent issuer, a service issuer, and an unverified source.
- A revocation is read at three (valid, record) points.
- The flags verify false in every rendering.

Verification: a record that launders an agent's suggestion into an organization's is planted and named.

Not built: signature checking and `VerifyAgainstSource` (both are referenced only), and P3B's submittals and P3A's
source approvals (M1).

Representative commit: [`d61e4df`](https://github.com/Dicklesworthstone/franken_concrete/commit/d61e4df2970c1313f6c1ff06a01fd10a46fd7291). Bead: fcb-00v.20.2
(in progress).

## 28. The identity evidence score: GATE-ID-CONF-01 (2026-12-02)

**GATE-ID-CONF-01 (P2 §9.6 ADR-ID-08, §9.7; GPR EM-22, A01; IR-20).**

The new module, `fconc_core::identity`, is P2's one normative identity formula:
- Supporting items decay from their original observation. Contradicting items do not decay until a reviewer's
  disposition.
- Within a provenance cluster, only the strongest item counts.
- score = c_for·(1 − c_against).
- The state is `Conflicted` at c_against ≥ 0.40, and `Stale{since}` once a decaying score is below 0.30.
- `claim` is registered to leave fconc-core at M2, so the module has its own `FacetState` and does not use
  `claim::KnowledgeState`. GATE-CONTRACT-01's module check caught the first version, which did.
- It is a registered float kernel (INV-UNIT-2, P2 §12.2). The weights, strengths and τ are exact inputs, and
  `c_against` is exact, so `Conflicted` is decided exactly.
  - `exp` forces f64 for `c_for` and the score, which leave as `QuantizationEvent`s at 12 places.
  - A score within 10⁻⁹ of θ_stale is `Indeterminate`.
  - The first version returned raw f64 and failed GATE-QTY-EXACT-01's float scan. The module was reworked to meet the
    kernel list's condition before `identity.rs` was added to that list in `xtask/src/qty_gate.rs`.

`xtask check-id-conf`, in `check-all`:
- On 10⁵ seeded evidence sets, the module equals xtask's own implementation of the formula within 10⁻¹². Aging
  never raises a score, and a stronger supporting item never lowers one.
- FX-ID-CONF-02..06 reproduce the plan's worked numbers:
  - 0.78, 0.89 and 0.956 as clusters are added; an ECHO copy leaves 0.956;
  - the 0.42 contradiction gives `Conflicted` at 0.5545;
  - the Link score is 0.933 at 10 y and 0.920 at 50 y;
  - a lone MSHA status record goes `Stale` ln 2 years after its observation;
  - aged 10 y with no disposition, the score is 0.5413 and still `Conflicted`, until a disposition lifts it.

Verification: copies counted as independent clusters are planted and named, with the ECHO detail.

Not built: `IdLink`, `IdResolution`, Tier A shipping, and calibration (GATE-ID-CAL-01, M2). The weights are the plan's
ASSUMED values.

Build for sections 26–29, on the rch Linux worker: clippy clean, 471 tests passed, check-all 39/39 Pass (records
586d69d593bb5a39, 520c950494e2abad, bb9afd33b34dc1e6, 38370ecd11801409). Verified
by this session only.

Representative commit: [`248f3c6`](https://github.com/Dicklesworthstone/franken_concrete/commit/248f3c6d53b9ba8ff33cb67ea3cce2aa25c852c3). Bead: fcb-00v.23.3
(in progress).

## 29. Identifiability is not contraction: GATE-TWIN-IDENT-01, M0 toy (2026-12-02)

**GATE-TWIN-IDENT-01 (P5B §34, §34.9, INV-TWIN-7; GPR A02; IR-20).** The twin reads plants only through public
disclosures. Whether a quantity is identified must come from those operators alone, never from how narrow a prior
makes the posterior.

The new module, `fconc_core::twin`, works in exact rationals:
- A functional in the operators' row space is `IdentifiedFunctional`.
- One that every operator annihilates is an `UnidentifiedDirection`, with a nullspace basis.
- Anything else is a `PartiallyIdentifiedSet`, with the exact bounds of the capacity polytope under the exact
  identities, found by vertex enumeration.
- Disclosures from one provenance cluster are fitted once.
- `PosteriorContraction`, Var(post)/Var(prior) under a Gaussian prior, is a separate diagnostic. It is a registered
  float kernel: exact inputs, a matrix inverse in f64, and outputs quantized at 9 places.

`xtask check-twin-ident`, in `check-all`, runs FX-TWIN-IDENT-01..06 on two plants under an exact 2,000 kt total plus a
plant with its own disclosure, under six priors:
- The sum is identified, and A − B is an unidentified direction.
- A ∈ [800, 1,500] and B ∈ [500, 1,200]; no prior moves a status. A ±1% share prior narrows A to sd 20 kt and changes
  nothing.
- Short tons and shares of T scale the bounds exactly.
- Three defensible priors give one feasible set and three intervals.
- A copied disclosure is fitted once.
- A plant with an audited prior and its own disclosure is identified at var_ratio 19/20.

Verification: the rule P5B amends, variance shrinkage read as identification, is planted and named StatusMovedByPrior.

Not built: the EnSRF, `CapacityEstimate`, `EmpiricalCalibration`, the rendering guard, and real operators (M1).
The Gaussian posterior intervals are not truncated to the identified set, so a printed interval can lie
partly outside it (uniform-share [434, 1,566] against [800, 1,500]).

Representative commit: [`248f3c6`](https://github.com/Dicklesworthstone/franken_concrete/commit/248f3c6d53b9ba8ff33cb67ea3cce2aa25c852c3). Bead: fcb-00v.28.2
(in progress).

## 30. The protocol run-out: GATE-QC-PROT-01, M0 toy algebra (2026-12-03)

**GATE-QC-PROT-01 (P3B §20.7, §20.14; IR-18, IR-27 F05; GPR D02).** A mix committed late in a season is tested after
the season ends. Its exposure must run out to the protocol's own last report, not stop at the season end or a fixed
age.

`AcceptanceProtocol::report_horizon(last_contact, season_end)` in `fconc_core::acceptance` gives the horizon.
`xtask check-qc-prot`, in `check-all`, checks it on that module's toy protocol algebra:
- FX-QC-AGE-01 is a 90-day high-SCM mix committed 2026-11-30, in a Quality season ending 2026-12-01.
  - It is broken 2027-02-28 and reported 2027-03-02, inside its 2-day lag.
  - The horizon is 2027-03-02. The test assembles and the criterion evaluates it.
- For each registered age, the horizon is the last report: 7 d → 2026-12-09, 28 d → 2026-12-30, 56 d → 2027-01-27,
  90 d → 2027-03-02.
- A seeded sweep runs 4 ages × 1,000 commit dates in the 120 days before a season end, with seeded tolerances and
  lags.
  - The latest break the assembler accepts, plus the lag, is the exposure's end. One microsecond later, the
    assembler refuses 132.
  - The horizon equals the later of that end and the season end.
- FX-QC-AGE-02: a 28-day cylinder offered against a 56-day contract refuses 132, at assignment and at break.
- FX-QC-AGE-03: re-pinning from 28 to 56 days after a failing 28-day result refuses 860. That happens both when the
  failing test is evaluated under the new pin and when its sample is registered again. Under the original protocol,
  the deficiency still fires.

Verification: two planted run-outs are caught:
- a horizon truncated at the season end (recorded), named ExposureTruncated;
- a fixed 28-day run-out, named both ExposureTruncated and HorizonNotFromProtocol.

Not built: the M1 leg on `fconc-gym::{season, runout}`, and the cash-settlement and investigation clocks after a
report. "Resolves" here means the test resolves; cash settlement is not modelled.

Representative commit: [`c1fa4e4`](https://github.com/Dicklesworthstone/franken_concrete/commit/c1fa4e4b92e279267573019781e2ec78e697b1be),
the parallel session's combined M0 commit, which carried this session's then-uncommitted files.
Bead: fcb-00v.24.1 (closed in `3295d5d` by the parallel session).

## 31. Exposure identity and the consequence-cache key: GATE-POST-03, M0 toy (2026-12-03)

**GATE-POST-03 (P4 §27.9, §27.22; IR-14; GPR EM-03, EM-04).** One economic consequence is one exposure, however many
acts touch it. A money-valued cache is keyed by everything the money depends on.

The new module, `fconc_core::cachekey`, keys the cache by `ConsequenceCacheKey`:
- the key is the digest of the complete conditional law: twenty fields, from the outcome-family version to the Monte
  Carlo accuracy contract;
- `TriggerCountKey` digests only the thirteen fields a trigger count depends on. Its cache holds counts, never money;
- `ConsequenceCache::value_counts` turns counts into money under the full key of the law being valued;
- refusal 639 (with the asking receipt quarantined) on a foreign key, on counts from another trigger-count law, and on a
  second different value under one key.

`xtask check-post-03`, in `check-all`, runs:
- On `fconc_core::econ`'s exposure book:
  - FX-EXPO-CHAIN-01: commit, batch, dispatch, field-water addition, test plan and investigation give one remediation
    exposure with five dated remeasurements, plus separate delay and churn exposures. The key recognized again, and an
    overlapping lifetime, refuse 633 with the book unchanged.
  - FX-EXPO-CLAIM-01: two low breaks of one claim remeasure one exposure, which settles.
  - FX-EXPO-PROJ-01: two projects sharing a mix version keep two exposures.
  - 633 never fires on a settled and an open lifecycle in each of four families.
- FX-CACHE-MUT-01:
  - each of the 20 dependencies, mutated alone, changes the key;
  - the trigger-count key moves for exactly the 13 trigger fields;
  - the retired key (μ, s, N, rule edition, lab-bias member) is unchanged by 15 of the 20 mutations;
  - costs 100× apart never share a value.

Verification: two planted negatives are caught:
- money keyed by the retired key (recorded), named CacheKeyIncomplete;
- a book that swallows 633, named DoubleCountNotRefused.

Not built: caps, the `Allocate`, `Supersede` and `DisjointProof` relations (the kernel is additive only), the gym's
consequence model, and the M1 leg. The cache checks value with this gate's own toy (expected count × cost).

Representative commit: [`c1fa4e4`](https://github.com/Dicklesworthstone/franken_concrete/commit/c1fa4e4b92e279267573019781e2ec78e697b1be),
the parallel session's combined M0 commit, which carried this session's then-uncommitted files.
Bead: fcb-00v.19.3 (in progress).

## 32. No verdict types in the wire: GATE-STACK-01, M0 scan leg (2026-12-03)

**GATE-STACK-01 (P2 §11.7, ADR-GUARD-02, G-STACK-1; GPR R01; IR-15).** FC records other parties' determinations and
never issues its own. So no `fconc-wire` type may state compliance, acceptance, qualification, verification,
adequacy, clearance, sign-off, authorization, approval or certification as FC's act, or be named a verdict.

`xtask check-stack`, in `check-all`, lexes every `.rs` file under `crates/fconc-wire/src`:
- comments (nested too), strings, raw strings, byte strings and character literals are skipped, so prose is not
  banned (R-10);
- it reads enum and struct names, variants and named fields, and fails any whose words, alone or as an adjacent pair,
  are one of 25 verdict words.

On the wire crate as of `c1fa4e4` it reads 13 files, 9,419 identifiers and 336 declared names; 0 state a verdict.

Verification:
- A clean synthetic file, with verdict words only in comments, strings, raw strings and a nested comment, passes.
- The planted `enum Verdict { Compliant, NonCompliant }` with a field `approved` yields exactly those four violations
  (recorded).

Not built: B3's `#[sim_only]` `GateState` with a serializer that refuses every world but Sim (401), and the Shadow and
Real renderer-output leg (M1).

Representative commit: [`c1fa4e4`](https://github.com/Dicklesworthstone/franken_concrete/commit/c1fa4e4b92e279267573019781e2ec78e697b1be),
the parallel session's combined M0 commit, which carried this session's then-uncommitted files.
Bead: fcb-00v.7.3 (in progress).

## 33. The economic boundary: GATE-ECON-01, M0 toy (2026-12-03)

**GATE-ECON-01 (P4 §27.9, §27.22, ADR-GYM-22; IR-14; GPR EM-19).** The gym's objective is enterprise value. Borrowing
must not look like value, a purchase must count once, and moving cash inside the group must change nothing.

The new module, `fconc_core::boundary`, holds one group ledger: dated, discounted, classified payments and non-cash
inventory movements.
- `EnterpriseValue`, the default objective: the present value of operating, investing, unlevered tax, tax-shield and
  fee payments, plus the terminal holdings at their continuation values.
- `EquityValue`, the reconciliation view: terminal equity after all liabilities, less the present value of owner flows.
- `reconcile` returns both views and the debt's NPV on the ledger's curve, which is exactly their difference.
- Refusals: a holding with no continuation value 641; a wrong-sign payment or a holding below zero 606; a second
  factor for one date 161; a date outside the window 169.

`xtask check-econ`, in `check-all`, runs on one curve (1; 4/5 at day 180; 3/4 at day 365). Every value was worked by
hand from the plan's definitions; a base group is worth $400 in both views:
- FX-ECON-BORROW-01: $50,000 borrowed and repaid on the curve with a $500 fee: −$100 (the fee).
- FX-ECON-CONSUME-01: −$20,000, counted once.
- FX-ECON-ATCOST-01: sold at cost the same day, surplus 0 and value 0; sold at cost on day 180, value −$4,000 (the
  carrying cost).
- FX-ECON-ENDDRAW-01: $1,000,000 drawn at the horizon: still $400.
- FX-ECON-RECON-01: on-curve loans and a $1,000 tax shield give $700 in both views. With $3,000 interest instead,
  EquityValue is −$50, and the gap is the loan's NPV, −$750.
- FX-ECON-ENTITY-01: $30,000 and 20 t moved from A to B: values and group cash unchanged; A −$30,000, B +$30,000.
- The five refusals fire.

Verification: a valuation that leaves the debt outstanding at the horizon off (recorded) fails exactly ENDDRAW-01 and
both RECON-01 cases. A second negative, every payment counted as value, also fails.

Not built: tax computation, accrued interest, the M1 leg, and P3C's company-tier FX-CAP-EVEQ-01 and
FX-CAP-BOUNDARY-01 (GATE-CAP-05).

Build for sections 30–33: this session's own runs do not cover all four gates at one revision.
- `xtask check-all`, on `c1fa4e4` plus the ECON files that `3295d5d` commits unchanged: 43/43 Pass (records
  2ea1c62504a65745 QC-PROT-01, 7e86ff6415c3830f POST-03, fe4fffdf605d50ec STACK-01, ef2635f1cbfdc529 ECON-01).
  Clippy on that tree reports 0 warnings.
- Workspace tests:
  - QC-PROT-01's ran green here (472 passed).
  - A run here failed POST-03's test, check-contracts' planted negative and the check-all e2e test. The causes were
    duplicate arithmetic labels and `xtask` naming a refusal variant. Both were fixed before `c1fa4e4`.
  - This session's runs of the fixed tree did not complete, because the rch queue timed out for hours.
- `3295d5d`'s own message reports `cargo test --workspace` on rch with 571 passed and 0 failed. That run was the
  parallel session's, not this one's.

Verified by this session only, as above.

Representative commit: [`3295d5d`](https://github.com/Dicklesworthstone/franken_concrete/commit/3295d5d1cb439d1b174895ea60b7d0943d1746cd),
the parallel session's commit, which integrated this session's `boundary.rs`, `econ_gate.rs`, test and registry row
unchanged.
Bead: fcb-00v.19.1 (closed in `3295d5d` by the parallel session).

## 34. The capacity measure on the twin's paths: GATE-TWIN-CAPM-01 (2026-12-03)

**GATE-TWIN-CAPM-01 (P5B §34.9, ADR-UNIT-08; GPR A06; IR-20, IR-22).** A plant capacity is meaningless without its
measure. P2 §8.7's own example: five raked estimates score 6.8% MAE if a company's figure is clinker and 25.6% if it
is cement. P2 already refuses a cement capacity read as clinker, an annual total read as a rate, and short tons read
as metric in the units layer (FX-CAP-MEAS-01). This gate refuses them
where the twin takes capacities in and hands estimates out.

The new module, `fconc_core::capest`, holds P5B §34.4's `CapacityEstimate`:
- P2 §8.7's one `CapacityMeasure`;
- an exact interval in that measure's units, with its `IntervalSemantics`;
- the posterior digest, kept apart from the definition;
- the twin's `DataIdentifiability`, and an optional `PosteriorContraction` (none without a prior);
- `EmpiricalCalibration` and the vintage span.

Three twin paths check the measure:
- `ingest`: a disclosed figure entering a plant's slot.
- `CapacityEstimate::export`: a period total becomes an instantaneous rate only through the source's stated operating
  calendar.
- `identify`: plant bounds and disclosures entering `twin::Problem`.

The refusals are 166 (product or kind), 162 (ton basis, never silently scaled) and 171 (period, calendar or scope).

`xtask check-twin-capm`, in `check-all`, runs 4/4:
- FX-TWIN-CAPM-01: a cement capacity offered for a clinker slot, and a permit ceiling offered as nameplate, refuse
  166. The clinker figure enters as a disclosed point estimate.
- FX-TWIN-CAPM-02: 1,000,000 t of clinker output in a calendar year, exported as a rate with no operating calendar,
  refuses 171. With the source's 8,000 operating hours it is exactly 125 t/h.
- FX-TWIN-CAPM-03: under an exact 2,000 kt total, the sum of two plants is IdentifiedFunctional. The total disclosed
  in short tons, and a plant bound in short tons, refuse 162 before the twin sees them.
- FX-TWIN-CAPM-04: P2 §8.7's `CapacityMeasure` and the code's have the same 8 field names in the same order. P5B's and
  `capest`'s `CapacityEstimate` both carry `measure: CapacityMeasure`. One field type differs from P2's block and is
  reported, not failed: `source_scope` is a `String` in the code and a `SourceScope` in P2.

Verification:
- An identify path that drops the slot check, so short tons enter as metric, is caught as CapacityMeasureNotEnforced
  (recorded).
- So is an export at 8,760 calendar hours when no calendar is stated.
- A field renamed in P2's block is caught as CapacityMeasureRegistryMismatch.

Not built: the sealed-world path, the EnSRF posterior export, FMT-TWIN-1, and the estimate's `evidence_class` (its
type lives in `claim`, which leaves fconc-core at M2).

Build, on rch in job mode at `385e8c0` plus this change: clippy `-D warnings` clean; 573 tests passed, 0 failed,
1 ignored, including the check-all e2e test. `xtask check-all` on the pre-rebase tree: 50/50 Pass (record
332747f102a5c041). Verified by this session only.

Representative commit: [`7de1c4b`](https://github.com/Dicklesworthstone/franken_concrete/commit/7de1c4b2eab215633148d99ad2bfcc302ca0a433).
Bead: fcb-00v.28.1 (in progress).

## 35. The old-chain optima recomputed: GATE-QC-RECOMP-01, M0 toy in part (2026-12-03)

**GATE-QC-RECOMP-01 (P3B §20.14; IR-18, IR-21, IR-22; GPR D01, EM-01, EM-03).** Many of the plan's margin optima
and break-evens were derived under a superseded linear chain, which:
- priced every trigger as one investigation-and-cores event;
- posted afresh at every act.

IR-18 replaced that chain with typed triggers and one remeasured exposure per episode. The plan keeps the old numbers
labelled "stylized" until a recompute says whether each changed, survived or is unsupported.

The review capsule, `tools/recomp/qc_recomp.py`, is stdlib-only (`python3 -I -S`) and carries its own toy exposure
algebra at IR-21 maturity `ToyFixture`. Under its `superseded_chain` flag, it first reproduces every number it covers
from that number's source model, at the printed rounding:
- the §20.3 M* table: all 12 cells, from B6 T1b plus X7's ICC, rebuilt as an exact project-random-effect law;
- ≈ 310 psi per decade;
- B6 T1c/T1d's $4.59M / $712k / $117k and ≈ $64k;
- B3 S7's 1,075 / 450 / 550 psi, with its seeded draws replayed;
- B6 T1a's ≈ 1,594 / 1,726 psi, from a stdlib Monte Carlo (1,599 / 1,742, within ±25 psi);
- C089's 444 / 686 / 882 psi.

That is 30 of 30. It then recomputes each under the corrected contract's toy:
- **Typed triggers:** a failing average of three is process correction; a test below f′c − 500 is an investigation.
- **Exposures:** one per trend episode (failing windows that share tests) and one per project claim.
- **Costs:** process correction is priced at declared toy ratios r = ½, ¼ and 1/10 of the investigation price,
  because the families' costs are sealed (OPEN-QUAL-1).
- **Counts:** exact expected counts, from Gauss–Legendre normal orthant probabilities. They match a seeded
  Monte Carlo of the same toy within 0.2%.

Findings, all in the toy:
- Every optimum falls or stays at the floor. The f′cr floor binds in 4/12 cells instead of 1/12, which supports
  P3B §20.3's hypothesis.
- ≈ 310 psi per decade becomes 249–276.
- The break-even rises from ≈ $64k to $101k–$130k.
- The S7 gate still binds: every corrected optimum stays below the floor.
- The chain-independent numbers survive: $0.00964 per psi per yd³, $394,717, the f′cr floors, and the one-for-one
  movement with lab bias.
- Several corrected optima reach the search's lower bound of 0 psi, and the output marks them so. That is a
  consequence of the toy pricing one investigation per project, however many low breaks there are. The direction is
  the finding; the magnitudes are fixed at M1 from `ACC-CONSEQ-F` on `Micro-Drum-01`.

FX-QC-BRANCH-01, -02 and -04 and the toy's FX-EXPO-CLAIM-01 and -PROJ-01 pass inside the capsule.

`xtask check-qc-recomp`, in `check-all`, runs the capsule. It fails on any of:
- a missing item;
- a number not reproduced;
- a missing status;
- a failed fixture.

Verification: a flipped reproduction (recorded), a dropped item and a failed fixture are each caught.

Pending and named in the record: KILL-QUAL-1's flip margins, the EM-24 margin and cement ranges, and the 30-test
probabilities under lab bias and AR(1). Not built: the check that no stylized number appears in a promotion receipt,
DecisionCard or kill threshold without its recompute receipt id, and the M1 leg.

Build, on rch in job mode at `169d048` plus this change: 574 tests passed, 0 failed, 1 ignored, including the
check-all e2e test. Clippy `-D warnings` was clean after a collapsible-if fix made after that test run, which does
not change behaviour. Verified by this session only.

Representative commit: [`7d8a40e`](https://github.com/Dicklesworthstone/franken_concrete/commit/7d8a40ef1d0684f3bc3a68316281a32c6adf9c8d).
Bead: fcb-00v.24.2 (in progress).

## 36. The recompute completed: GATE-QC-RECOMP-01, M0 toy (2026-12-03)

**GATE-QC-RECOMP-01** now covers all nine P3B §20.14 scope items: 37 numbers, all reproduced under
`superseded_chain`. Section 35 covered six items; this adds the other three:
- **(6) KILL-QUAL-1's flip margin**, the C per event above which 1,525 psi beats the f′cr floor:
  - the old chain's "flips upward above $64k" reproduces at ICC 0 ($64,099);
  - it falls to $48k / $38k / $30k at ICC 0.1 / 0.2 / 0.3;
  - under the corrected toy it is $95k–$165k.
- **(8) The EM-24 ranges.** The confidence set for σ (422.65–655.21 psi) and the sampling interval of s
  (400.09–620.24 psi), with their margin and cement ranges, reproduce from χ²(29) quantiles computed in the
  standard library. Under registered dependence (ICC in clusters of 10; AR(1) φ 0.3 / 0.5) they widen and shift: the
  σ set becomes 419–720 psi at ICC 0.3 and 417–718 psi at AR(1) 0.5.
- **(9) The 30-test failure probabilities** reproduce within a point:
  - 35.2 / 54.4 / 74.5 / 89.7% at f′c + 1.34s under lab bias 0 / −100 / −200 / −300;
  - 34.0 / 53.0 / 73.2 / 88.9% at the governing f′cr;
  - 43.8 / 48.1% and 42.5 / 47.0% under AR(1).

  They are trigger probabilities, so they survive any chain. The corrected contract's typed split (trend vs
  individual) is reported.

FX-QC-BRANCH-03 and a toy FX-EXPO-CHAIN-01 now run inside the capsule (8/8 fixtures). `xtask check-qc-recomp` also
fails any kill row in `registries/kills.toml` that states a stylized number without citing GATE-QC-RECOMP-01. Seven
rows are scanned today, none uncited. Promotion receipts and DecisionCards do not exist yet. The M1 leg on
`Micro-Drum-01` is not built.

Build, on rch in job mode at `9ff918f` plus this change: clippy `-D warnings` clean; 578 tests passed, 0 failed,
1 ignored, including the check-all e2e test. An earlier run was killed at rch's deadline after 488 passing tests and
is not counted. Verified by this session only.

Representative commit: [`915ef82`](https://github.com/Dicklesworthstone/franken_concrete/commit/915ef821d658a5fa03f8a2dbdc16de1805e0981f).
Bead: fcb-00v.24.2 (in progress).

## 37. The lane planning record: GATE-DATA-RHO-01, M0 in part (2026-12-04)

**GATE-DATA-RHO-01 (P2 §10.7; P5B §33.4, OPEN-DATA-RHO; App. D.2; IR-19).** This is a report gate. For each
primary forecast lane it must record:
- the archive availability of the lane's sources;
- the conservative covariance scenarios;
- n_req;
- a planning label, which can never change the lane's Day-1 test.

**The ALFRED audit (RL-CON-03).** `tools/data_rho/alfred_capture.py` captures, through the FRED API, the vintage
dates and the initial-release observations of the lane's six BLS PPI series (WPU1322 and WPU1331–1335).
- **Storage.** The raw API responses stay in the local store and are not committed, because FRED's terms claim
  rights in API output. The committed manifest, `archive/forecasts/data_rho/alfred_rl-con-03.json`, pins each
  response by sha256 and records the derived coverage. The API key is read from the environment or an ignored
  `.env`; it is never written, and a response that contains it is refused.
- **Coverage.** First prints are archived from 2015-03 to 2026-10.
- **Gaps.** 2015-04: ALFRED has no May 2015 vintage. 2025-10: October 2025 was first released together with
  November on 2026-01-14. WPU1335 adds 2015-08 and 2016-08. A month first released together with its successor is
  counted as a gap: the audit cannot tell a missed vintage from a combined release, and counting it understates
  coverage rather than overstating it.

**The record.** `tools/data_rho/lane_plans.py` writes `archive/forecasts/data_rho/lane_plans.json` from each lane's
Day-1 record and the audit:
- the stress scenarios (ρ_d 0.30 and 0.35, φ 0.30);
- n_req 117 (α_i 1/120, δ_min 0.3, power 0.8);
- App. D.2's planning n_eff at month 24:
  - RL-CON-01: 35.2–40.6, reaching 117 only after 80 months at the conservative bound;
  - RL-CON-02: 35.8–41.4, after 79 months;
  - RL-CON-03: 28.2–31.0, after 100 months;
- the label: all three plan `DescriptiveOnly{InsufficientEvidence}`, consistent with the Day-1 records'
  `power_shortfall`.

**The gate.** `xtask check-data-rho`, in `check-all`:
- re-derives k, α_i, δ_min and the analysis month from the Day-1 records;
- recomputes n_req (Acklam's normal quantile, pinned against Python to 10⁻⁸), n_eff, the horizon and the label;
- builds each audited source's availability through `fconc_core::source_availability`, which refuses an
  overclaim with 278;
- checks each evidence sha256.

Verification: three negatives are caught:
- a label raised to SkillCandidate (recorded);
- a forged evidence digest;
- a gap outside coverage, refused 278.

**Pending.** RL-CON-01/02's USGS Mineral Industry Surveys audit: the USGS site was under maintenance on 2026-12-03.
The record names the blocker. Done on 2026-12-24 (section 38), which replaced the figures of these two lanes.

Not built: vintage estimates of ρ_d and φ, and the Month-12 and Month-18 re-estimations. A new `.rchignore` keeps
`.env` off the rch build workers.

Build, on rch in job mode:
- at `d0eea3e` plus this change: clippy `-D warnings` clean; `cargo test --workspace` 585 passed, 0 failed,
  1 ignored, including the check-all e2e test;
- rebased onto `5cfd4a2`, with conflicts only in list unions in `gates.toml` and `gates.rs`: clippy
  `-D warnings` clean; `cargo test -p xtask` 113 passed, 0 failed.

**Correction.** The commit message of `89ecd3b` says "cargo test -p xtask 106 passed". That figure was typed
before the run finished and is wrong; the completed run reported 113 passed, 0 failed.

Verified by this session only.

Representative commit: [`89ecd3b`](https://github.com/Dicklesworthstone/franken_concrete/commit/89ecd3b440c789ece6ef647abc30c0582f1ff993).
Bead: fcb-00v.11.1 (in progress).

## 38. The bridge: from checked parts to a working whole (2026-12-22)

A reality check compared the code with the vision and found parts that pass their gates but do not connect. Plan §44
(ruling IR-31) and beads BD-091 to BD-111 are the answer. This section covers their first day. Every bead named here is
still open.

**Main had tests that failed or did not compile.** At `b4231ae`, `fconc-sealer`'s tests did not compile and four other
tests failed. `tools/head_green.py` now runs build, tests, clippy, `check-all` and the Python tests at one commit and
keeps the result (BD-091). `tools/quick_types.py` finds type errors in half a minute without a build. Seven defects that
sat under passing gates were traced to a line and repaired (BD-103), among them a dispatcher that could wait on itself
for ever.

**The forecasts.** `tape_due.py` lists what the registered tapes owe. It came too late for one act: nobody captured the
November PPI edition on its release day, so six pairs can never be scored. `settle.py` scored the first real batch,
October's Canadian ready-mix sales. The forecast beat its baseline in two of three provinces and lost on average, 0.1893
against 0.1857 (lower is better).

**The two USGS lanes, tested on the past.** USGS serves every monthly cement survey as it was issued, back to 1965. The
258 reports since 2005 are now in the archive with every later change: 46,154 monthly figures by state or district.
Replayed on them, the lanes' "80%" ranges held 68% and 64%. Their registered baseline has no range, so it is easy to beat,
and a plain range of the last three years does slightly better than the registered forecaster. The registered tests stay
as they are, and the README says what a pass will be worth. Reading the reports also showed that `settle.py` would have
settled a January from the January before; that is repaired and tested on USGS's own files (BD-009, GATE-DATA-RHO-01).

**The evidence.** Five captured files had gone missing; each is recovered or recorded as lost. Every right beyond access
in `registries/sources.toml` now cites a sentence from a terms page kept in `archive/terms/`. Before, 18 of the digests
there matched no document.

**The gym's first loop.** `fconc gym play`, `compare` and `env` run a simulated ready-mix day. Its orders, travel and
costs are toy values with sources, and an outside program can dispatch it over a pipe. It earns no receipt until the
sealer holds hidden seeds. `fconc gym loads` adds the concrete: batch weights, slump, temperature and yield stress of each
load, from measurements by Washington State, Texas, ACI and NIST. A ceiling says how much any dispatcher could earn at
most: $53,981 a day on the 200 reported days, where the best of the three built-in ones earns $45,203 (BD-108, begun).
`check-day-ceiling` tests the method behind it on two small days that are solved exactly, with a tighter floor that the
full day does not have yet. Seeds are public, so `gym env` now ends with an alarm for programs that looked their days up
first. In the Python version of the rules it caught one that reads every trip within 4 days from each of 41 starting
days, and one that reads a quarter of them within 30; three honest dispatchers never set it off. `--ground san-antonio`
plays the same days on a real map: seven plants, new homes and streets of Bexar County, Texas (BD-115). With
`--slump-test yes` the sites test each load's slump and refuse what is off (BD-116). `--orders us` gives the day more and
smaller orders, in 10-yard trucks: the better dispatcher stays ahead, by $11,167 a day instead of $13,717.

**The twin.**
- `fconc twin plants`: 100 US cement plants from MSHA and EPA files, with ten pollutants each from EPA's 2023 inventory.
  Reading the inventory corrected five of the plants' EPA links. Its kilns are counted against USGS's own survey: 17 of
  19 districts agree, and Illinois and Florida each lack one plant. Each kiln stack shows its 2023 hours, quarterly CO₂
  and fuels, and the country's kiln CO₂ closes on USGS's clinker at 0.850 t/t (`check-twin-close`).
- `fconc twin terminals`: 212 cement terminals from EPA's registry and Tennessee's list.
- `fconc twin ash`: where 206 power plants sent their fly ash in 2025, from EIA's Form EIA-923.
- `fconc twin market`: the cement shipped to each state by month since January 2025, the clinker made by district and the
  imports by port and country with their value, from USGS's survey for August 2026.
- `fconc twin trends`: producer price indexes of cement and concrete products since January 2024, US construction
  spending by owner and kind of work, and Canada's sales and rail tons, from BLS, the Census Bureau and Statistics
  Canada.
- `fconc twin bids`: what California's highway agency agreed to pay for a cubic yard of concrete in place, from 23,805
  winning bids since 1993, by item, year and job size.
- `fconc twin air`: the inspections, stack tests, violations and penalties that EPA's ICIS-Air holds for 95 of the 100
  cement plants.
- `fconc twin readymix`: 8,677 places where concrete is mixed, by state or county, from the permits in EPA's registry.
  It is no count of US plants: the states report unequally, and the command shows by how much.
- `fconc mirror catalog`, `rights` and `verify`: what the archive holds of each source, whether its publisher allows a
  given use, with the sentence that says so, and whether the archived files still have the bytes that were captured.
- `fconc mirror clocks`: the dates of every archived file, and with `--at` which of them a forecaster could have had at
  that time. The periods of 26 files were missing; `tools/week1/periods.py` reads them from the files, and
  `xtask check-mirror` (GATE-DATA-02) requires both dates for every source of the first week.
- EPA's workbooks with all reported greenhouse-gas emissions of 2010 to 2023, released on 2024-10-15, are archived.
  They confirm the undated answer of EPA's interface for all 91 cement plants.
- `tools/week1/bids_preledger.py`: a new forecast lane, RL-CON-BID-01, on what California pays for concrete in place.
  January 2027 is registered and timestamped for six groups of items. The lane's test was sealed before that month, and
  `xtask check-fcst` now holds it to the primary lanes' rules.
- `fconc forecast import-preledger`: keeps the real forecast tapes, unchanged, in a ledger cell. It checks every signed
  timestamp with a verifier written in Rust, and `xtask check-anchor` requires it to count the same forecasts as the
  Python one.
- `xtask check-crash` now also kills a writer right after each step of an append, 1,000 times per step, and works out
  what a power failure may leave after each step of an append or a recovery. Every such state must recover. Without any
  one of nine flushes some state fails, so none of them can be dropped unnoticed.
- `tools/no_network.py` runs a program without a network: the Linux kernel ends it the moment it opens a socket that is
  not local. `xtask check-ot-egress` runs every command's example that way, to show that `fconc` never calls out.
- `fconc forecast calibration` tells whether forecasts hold what they promise: the share of outcomes inside their
  range and below each quantile, on which side they err, and how their losses compare with a baseline's. Two alarms
  watch as outcomes come in, and the chance of a false one is bounded however long they run. The first version's alarm
  was far too slow, because its bets were too timid: on 95 past quarters it stayed quiet, though the "80%" ranges of
  the MSHA lane's rule held only 74%. Now it goes off after 53. The report also calls the weather rule for the origins
  `Miscalibrated`, which the first version had passed as `Calibrated`. `xtask check-post` measures the alarm on
  made-up campaigns with a known truth, and `tools/week1/lane_report.py` writes the report's input from a tape's
  settled forecasts.
- `fconc certify COMMAND…` prints a certificate of an answer: the command, the digest of each file it read, the rules of
  its arithmetic and the digest of the answer. `fconc replay` runs it again and refuses unless every byte is the same.
  `xtask check-certificates` replays 100 registered ones. A Python program with its own BLAKE3 made them from answers
  that the compiled program gave at `e9743d0`. No ARM machine is up, so the replay on a second machine type is open.
- `fconc ledger backup` copies a ledger's committed history into one checked file, and `fconc ledger restore` makes a new
  ledger from it, given the checkpoint that you kept. Neither replaces anything. The library could do half of this
  before, and no command did. `xtask check-certificates` takes the 100 certificates through both before it replays them.
- `fconc-verify ledger` called the same code that writes a ledger. It now has a reader of its own, written from the
  format in `crates/fconc-ledger/CONTRACT.md`, and `fconc-verify backup FILE` reads a backup file with it. `xtask
  check-ledger` and `check-crash` use it in place of the copy that `xtask` had. Both readers must agree on 2,000 seeded
  journals, on what is stored of them, on the breaks planted there and on every store of a killed writer. The same
  author wrote both. `tools/readme_examples.py` now runs the README's `fconc-verify` commands too.
- `fconc load tickets` works out every delivery ticket from what happened to the loads, and `fconc gym loads --events yes`
  writes that down for a simulated day. A ticket now has every field that plan §9.5 asks for; before, two types with a
  third of them existed and no command used them. A ticket that names only a mix code is refused, and a load's age
  outlives a new ticket, a split and another order.
- Claims are records now (`fconc_core::claim_record`), with an id over their bytes, an adoption that adds no evidence and
  a check against a pinned source. For all 91 plants that reported kiln CO₂ for 2023, EPA's workbook agrees with EPA's
  interface to within a gram, and `twin plants --id` shows it. IRS Notice 2026-50 goes through the same check.
- A claim now carries where it holds, when it was known, what its model leaves out and which claim it corrects, and
  "none found" is a value with the worth of the search. `twin plants --id` says for the 12 cement plants without a
  kiln report that EPA has reports from 91 of the 93 plants with kilns that USGS counts. The record's bytes are no
  longer a draft.
- `tools/release.py plan` rehearses a release with `dsr`: it builds nothing, and planted contradictions must be refused.
  `qualify` turns a complete run into a receipt, or names the gates that are missing; the run of `e9743d0` lacked 16 of
  75. `fconc-verify signature` checks a Minisign signature offline, with hash functions and a curve of its own.
- `tools/one_point.py` puts one small mistake at a time into the code behind the integrity gates, 59 drawn at random, and
  counts those that no test notices (BD-101). It has not run on a worker yet.
- `fconc ledger audit` tells where a kiln's carbon ends up, and which CO₂ came from limestone, fossil fuel or biomass, if
  the scenario names the origins. `xtask check-kiln` holds these records to the plan's own definition and to its own sums
  on 1,000 seeded kiln runs.
- `fconc twin weather`: the hours of 2023 that NOAA's nearest complete station measured for 99 of those cement plants,
  and how fast fresh concrete would dry in each. `fconc gym loads` can put a toy day in that air.
- `workers/fsim/`: a kiln model with its lining fitted on one real kiln and tested blind on another (82 °C too cold at
  the shell), and the heat of two instrumented columns in Austin (centre peaks 17 to 20 °F too low).

**The sealer measures who asks.** An operator's flag used to say that sealer and agent are different users. Now the
sealer has the client create a file and looks at who owns it; its own user, root, a link or a shared file are `absent`,
and confirmation refuses. It uses its own clock, holds results back until they are due, and never reopens a closed
campaign on the same hidden cases, which it used to allow. Another agent, which had not written it, then read the code
and found twelve faults, all repaired since. The worst: a discovery run of the same policy showed a confirmation's
result before the campaign closed. One request could also leave a journal that never opened again. No second user account
exists yet, so the real test of all this, `check-seal-live`, records `NotRun`. The score is still a toy.

**Surfaces that tell the truth.** `fconc doctor --sealer-socket PATH` lets a running sealer measure it, and believes
`separated` only when the socket belongs to another user too. `fconc-verify release` reads the released file and
refuses an empty list of passed gates. `fconc ledger recover-apply` is the first command that writes: it repairs an
interrupted local store, given the exact checkpoint to keep. `tools/readme_examples.py` runs every command in the README
and looks for the results it states.

**A kill switch told the truth late.** GATE-UNIT-01 said that KILL-UNIT-1 had not fired, though the type it is about was
never built and its fallback, a basis checked at run time, is what ships. The registry now says that it is in force, and
the gate's record repeats it.

**How far it is verified.** A complete run of `d927dbe` on 2026-12-24 passed 71 of its 74 steps on a Linux worker,
`check-all` with its 72 checks among them. The three failures came from one test and one lint in a test file, repaired in
`0afe666`; a run without a failure is still to come. `workers/fsim` has never been compiled. The same author wrote the
models, their references and their tests.

Representative commits:
[`63246ce`](https://github.com/Dicklesworthstone/franken_concrete/commit/63246ce) (settlements),
[`e2d3d9d`](https://github.com/Dicklesworthstone/franken_concrete/commit/e2d3d9d) (gym),
[`483643d`](https://github.com/Dicklesworthstone/franken_concrete/commit/483643d) (rights),
[`d096ccd`](https://github.com/Dicklesworthstone/franken_concrete/commit/d096ccd) (kiln),
[`6f00946`](https://github.com/Dicklesworthstone/franken_concrete/commit/6f00946) (terminals).

## Repository

**2026-11-29: the project was published as a public GitHub repository.** The first commit imports the whole
directory. It also adds this changelog, the README and a `.gitignore`. The bead tools now find the repository root
from their own location instead of a hard-coded path; their output is byte-identical. Tool state (`.ee/`, `.ntm/`),
the bead database and the derived bead-generation output are not tracked.

The same day, the Brenner workspace was folded in, and the repository took FrankenSim's licence, MIT with the Anthropic/OpenAI rider ([`LICENSE`](LICENSE)).
The README now has a License section.

### Representative commits

- [`32c7b76`](https://github.com/Dicklesworthstone/franken_concrete/commit/32c7b769361af9fc6a578ac7dc2e5df600611c11): imports the whole project (plan, research, review records, issue graph) and adds the
  README, this changelog and the `.gitignore`. Everything before 2026-11-29 in this file is reconstructed from the
  records listed under [Scope and method](#scope-and-method), because there was no repository until then.
- The plan as of that commit:
  [`COMPREHENSIVE_PLAN_FOR_FRANKEN_CONCRETE.md`](https://github.com/Dicklesworthstone/franken_concrete/blob/32c7b769361af9fc6a578ac7dc2e5df600611c11/COMPREHENSIVE_PLAN_FOR_FRANKEN_CONCRETE.md); the issue
  graph: [`.beads/issues.jsonl`](https://github.com/Dicklesworthstone/franken_concrete/blob/32c7b769361af9fc6a578ac7dc2e5df600611c11/.beads/issues.jsonl).

## Notes for agents

- **Start** with the plan's "Read this first" box and Part 0. §0.6 lists every integration ruling; a ruling outranks
  older text.
- **Edit** `planning/plan_parts/` or `planning/PLAN_SPINE.md`, never the assembled plan. Regenerate with
  `assemble.py`, and check with `xref.py`.
- **Beads come from the plan.** After a plan edit, rerun the bead chain; `check.py` must exit 0 before `sync.py`.
  Retire a bead by closing it with a reason, never by deleting it.
- **Placement judgment** is in `own.py` (the chapter map and the hand placements) and `gen.py` (the kill map). Extend
  those maps rather than editing beads by hand.
- **Open:**
  - **The owner's decisions in plan §0.3:** the Fence, the loss ordering and the wedge.
  - **A clean-context review of each seed's "Plan specifications this bead owns".** Before round 12, about 85% of
    a random sample of those placements were judged right. Round 12 corrected the weakest placements and the
    outliers; the other placements have been sampled, not reviewed one by one.
  - **A cross-model review of the beads.**
