# Vision Checklist: reality check of 2026-12-22

This is the evidence behind plan §44 and decision IR-31. It records what was true at commit b4231ae. It is not a plan and
is not updated; the beads carry the work. The tests ran later the same day, on the same code.

**How it was made.** Every plan part was read in full. Each goal below is something the README or the plan promises, with
its source line, the milestone it is due, and what the code did when it was read or run.

**Status.**
- `WORKING`: on 2026-12-22 a gate check that covers it passed, its own tests passed, or the command was run.
- `UNPROVEN`: the code exists, and nothing that ran settles it.
- `PARTIAL`, `STUB`, `NOT_STARTED`: some of it, a placeholder, or no code.
- `REGRESSED`: it worked before and does not now.

**Severity.** Critical: the product cannot exist, or data is lost for good, without it. Major: a core goal of its
milestone. Minor: the rest.

**Beads.** `*` is a bead IR-31 added. `+` is an older bead whose scope IR-31 extended.

| Status | Goals |
|---|---|
| WORKING | 32 |
| PARTIAL | 35 |
| UNPROVEN | 3 |
| STUB | 6 |
| REGRESSED | 2 |
| NOT_STARTED | 70 |
| **All** | **148** |

Not working, by severity: 21 critical, 54 major, 41 minor. Beads after the check: 477, of which 51 are closed.

## Goals that no bead had to deliver

20 goals could have stayed undone with every bead closed. Each now has one.

| # | Goal | Bead now |
|---|---|---|
| 11 | The README's 85 commands run and print the results it states | BD-100\* |
| 24 | Compile-time basis typing | BD-097\* |
| 44 | Raw-mix MgO, alkali, Cl, SO3 caps; fuel ash | BD-038+ |
| 49 | CEMCAP stage check (KAT-KILN-02), live KILL-KILN-1 | BD-038+ |
| 88 | Agent lists tasks, describes a world | BD-104\* |
| 91 | Agent submits, gets quote, confirms, reads receipt | BD-104\* |
| 92 | Sealer worker runs the submitted artifact | BD-105\* |
| 95 | Receipts carry six digests; pin moves refuse 519 | BD-096\* |
| 106 | `next`; robot-docs autonomy, ot-boundary, books | BD-032+ |
| 120 | GHGRP delay policy before 2027-03-10 | BD-092\* |
| 122 | Normalise source content into FMT-SNAP-1 | BD-106\* |
| 124 | Three IW-11 lanes on the Day-1 tape | BD-106\* |
| 137 | Cement terminals | BD-107\* |
| 141 | Mirror, ingest, twin and observe verbs | BD-106\* BD-033+ BD-034+ BD-042+ BD-072+ BD-075+ |
| 143 | Fleet sizing by marginal truck value | BD-037+ |
| 144 | Own-bid win/loss model | BD-037+ |
| 145 | Credit limits and lien-notice decisions | BD-037+ |
| 146 | Customer-allocation detector | BD-046a+ |
| 147 | GAAP-like projection of the journal | BD-077+ |
| 148 | Products and packaged-goods desk | BD-046+ |

A further 256 commands that the plan names had no owning bead. `planning/integrate/beads/verb_owners.json` lists the owner
of each, and `check.py` fails if one has none.

## All goals

| # | Goal | Source | Due | Status | Severity | Evidence | Beads |
|---|---|---|---|---|---|---|---|
| 1 | Bottom-up simulation of the industry in which every output says what it rests on | README.md:5 | M0–M4 | PARTIAL | Critical | 46 read-only verbs; no `fconc-world`, no generated day | BD-021 BD-037 BD-038 BD-099\* |
| 2 | National twin of every clinker and grinding plant and major terminal, with delivered-cost distance | README.md:6 | M1–M3 | NOT_STARTED | Critical | no plant record from real data | BD-102\* BD-106\* BD-033 BD-107\* BD-042 |
| 3 | A gym in which AI agents run the assets | README.md:8 | M1 | NOT_STARTED | Critical | no policy interface; no policy ever scored | BD-099\* BD-104\* BD-029 |
| 4 | Performance measured in a way an agent cannot game | README.md:8 | M0–M1 | REGRESSED | Critical | the sealer does not compile; separation is a hand-set flag; the score is a hash | BD-091\* BD-096\* BD-105\* BD-064 |
| 5 | Decisions on six clocks, from a load (minutes) to a kiln line (decades) | README.md:16 | M1–M4 | PARTIAL | Major | load dispatch and mix only | BD-023 BD-037 BD-038 BD-050 BD-081 |
| 6 | FC-1 metro ready-mix: 5–12 plants, 60–150 trucks | README.md:1368 | M2 | PARTIAL | Major | replays a supplied day | BD-037 |
| 7 | FC-2 integrated cement plant | README.md:1369 | M2 | NOT_STARTED | Major | species balance only | BD-038 |
| 8 | FC-3 precast | README.md:1370 | M3 | NOT_STARTED | Major | none | BD-046 |
| 9 | FC-4 integrated company with real books | README.md:1371 | M4 | NOT_STARTED | Major | FA bridge types only | BD-050 BD-047 |
| 10 | FC-5 national network twin, imports by customs district | README.md:1372 | M2–M3 | NOT_STARTED | Major | none | BD-042 BD-046a BD-079 |
| 11 | The README's 85 commands run and print the results it states | README.md:34 | now | UNPROVEN | Minor | all are registered and their files exist; nothing runs them | BD-100\* |
| 12 | M0 exits: every §41.1 gate has a terminal record | README.md:1387 | M0 | PARTIAL | Critical | 33 of 59 gate legs closed, 2 of those now fail; 66 gates with IR-31 | BD-097\* BD-101\* BD-017 |
| 13 | Immutable claim body, content-hashed id, closed measurand | P2.md:141,270,314 | M0 | NOT_STARTED | Major | GATE-CLAIM-01 passes on support rules only | BD-006 |
| 14 | NL-1 class, support and origin admission | P2.md:49-68,277 | M0 | WORKING | – | GATE-CLAIM-01 passed | BD-006 |
| 15 | Envelope carries states, risk, absence, families | P2.md:69,287,1469 | M0 | PARTIAL | Major | constants, documented; wire/envelope.rs:238-243,301 | BD-006 BD-013 |
| 16 | Absence classes A0–A4 | P2.md:72-75,288 | M0 | NOT_STARTED | Minor | no type | BD-006 BD-056 |
| 17 | UnmodeledRisk on decision claims | P2.md:76-89,338 | M0/M1 | PARTIAL | Major | no product caller; core/uu.rs:175-247 | BD-055 BD-069 |
| 18 | Confidentiality labels on claims and receipts | P2.md:93-105,279 | M0 | PARTIAL | Minor | source rights only; core/conf.rs | BD-055 |
| 19 | Adopt versus Verify | P2.md:115-122,281 | M0 | NOT_STARTED | Minor | xtask/src/claim_gate.rs says it is not built | BD-006 |
| 20 | ExternalDetermination scope and revocation | P2.md:123-135,347 | M0/M1 | PARTIAL | Minor | no caller; core/determ.rs:131-155 | BD-055 BD-069 |
| 21 | World/Contract mismatch refuses 405, both ways | P2.md:289 | M0 | PARTIAL | Major | one way; core/units/measure.rs:496 | BD-103\* |
| 22 | Fixed guard order with `also_failed` | P2.md:1385 | M0 | NOT_STARTED | Minor | wire/output.rs:58 | BD-006 |
| 23 | Exact quanta, receipted rounding | P2.md:390-460 | M0 | WORKING | – | GATE-QTY-EXACT-01 passed | BD-056 |
| 24 | Compile-time basis typing | P2.md:441,673 | M0 | PARTIAL | Minor | documented; core/CONTRACT.md:179-181 | BD-097\* |
| 25 | Capacity, population, CO2, water, strength types | P2.md:494-604 | M0 | WORKING | – | GATE-UNIT-01 passed; library | BD-005 BD-063 |
| 26 | UTC time, pinned time zones | P2.md:624-669 | M0 | WORKING | – | GATE-TZ-01 passed | BD-056 |
| 27 | Minted typed ids | P2.md:717 | M0 | WORKING | – | its 3 tests passed | BD-007 |
| 28 | Dated aliases, Unresolved, human merges | P2.md:720 | M0 | NOT_STARTED | Major | documented; core/CONTRACT.md:406 | BD-007+ |
| 29 | Canonical mix version; ticket refuses without it (229) | P2.md:723 | M0 | STUB | Major | core/ids.rs:221; wire/records.rs:197 | BD-007+ |
| 30 | Load event stream, ticket as projection | P2.md:727,794-815 | M0/M1 | STUB | Major | wire/records.rs:85,197 | BD-007+ BD-021 |
| 31 | Identity-evidence score | P2.md:741,824-859 | M0 | PARTIAL | Minor | core/identity.rs:227 | BD-103\* BD-058 |
| 32 | Witnessed registrations in the ledger | P2.md:959,1191 | M0 | PARTIAL | Major | Python tape only; ledger/CONTRACT.md:~121; tools/week1/ | BD-009 BD-097\* |
| 33 | Proper scores, never clipped | P2.md:977,1216 | M0 | WORKING | – | GATE-SCORE-01 passed | BD-058 |
| 34 | Calibration, monitors, learning protocol | P2.md:1045-1068 | M1 | NOT_STARTED | Major | in Rust; no type | BD-069 |
| 35 | Journal, content store, MMR | P2.md:1624 | M0 | WORKING | – | GATE-LEDGER-01 passed | BD-008 |
| 36 | 100 certificates replay on two ISAs | P2.md:1823 | M0 | NOT_STARTED | Minor | xtask/src/ledger_gate.rs says it is not built | BD-097\* BD-008+ |
| 37 | External MMR anchor (225) | P2.md:1656 | M0 | NOT_STARTED | Major | documented; ledger/CONTRACT.md:28,79 | BD-008 |
| 38 | Crash-safe publish, killed at each named boundary | P2.md:1658-1684 | M0 | PARTIAL | Major | random-time kills; ledger/durable/mod.rs; crash_gate says it is not built | BD-057 BD-097\* |
| 39 | Typed balances, rounding kept apart | P2.md:1685-1722 | M0/M1 | WORKING | – | GATE-CONS-01 passed; toy | BD-008 BD-085 |
| 40 | CI-10 toy-ledger reconciliation fixture | P2.md:1879-1885 | M0 | PARTIAL | Minor | core/kill_cons.rs | BD-097\* |
| 41 | Load genealogy | P2.md:1894-1972 | M1/M3 | NOT_STARTED | Minor | returns only; core/returns.rs | BD-069 BD-082 |
| 42 | Raw-mix LP with checked certificates | P3A.md:65-72 | M1 | WORKING | – | 10 solver tests and 8 command tests passed | BD-020 BD-103\* |
| 43 | Uncertainty sets, CertScope, coverage | P3A.md:73-90,189 | M1/M2 | PARTIAL | Minor | 12-member cap; core/solver/lp/rawmix.rs:201 | BD-038+ |
| 44 | Raw-mix MgO, alkali, Cl, SO3 caps; fuel ash | P3A.md:120-122 | M2 | NOT_STARTED | Minor | documented; solve/CONTRACT.md | BD-038+ |
| 45 | Bench/bed sealed truth, raw-mill card | P3A.md:91-98 | M1 | NOT_STARTED | Minor | no code | BD-020 |
| 46 | Eq. H-3, calcination, capture | P3A.md:438-493 | M0 | WORKING | – | GATE-KILN-SPECIES-01 passed; toy | BD-062 BD-068 BD-035 |
| 47 | SpeciesMass/ElementalCarbon export | P3A.md:651 | M0/M1 | NOT_STARTED | Minor | xtask/src/kiln_gate.rs says it is not built | BD-062 BD-068 |
| 48 | Kiln ensemble, fuels, volatiles, headroom, Campaign | P3A.md:319-506,678 | M2 | NOT_STARTED | Major | no code | BD-038+ BD-065 |
| 49 | CEMCAP stage check (KAT-KILN-02), live KILL-KILN-1 | P3A.md:682,722 | M2 | NOT_STARTED | Major | xtask/src/kills.rs:546 | BD-038+ |
| 50 | Mill, silo, cement-spec claims | P3A.md:867-1041 | M1/M2 | NOT_STARTED | Minor | no code | BD-068 BD-038 BD-074 |
| 51 | Terminals, demurrage, landed cost | P3A.md:1150-1267 | M2 | NOT_STARTED | Minor | no code | BD-038 |
| 52 | SCM flows, state machine, network | P3A.md:1409-1629 | M2/M3 | NOT_STARTED | Minor | no code | BD-038 BD-074 BD-081 |
| 53 | Strength truth as product of axes | P3B.md:168-195 | M1 | NOT_STARTED | Major | no crate | BD-024 |
| 54 | Batch water conserved, dosage fixed | P3B.md:238-253 | M1 | WORKING | – | its 7 tests passed | BD-067 |
| 55 | Maturity clock is not strength (191, 861) | P3B.md:199-211 | M1 | PARTIAL | Major | Nurse–Saul only; core/maturity.rs:168, 214 | BD-067+ |
| 56 | Yield, difference, shortage separate | P3B.md:272-278 | M1 | WORKING | – | 10 library tests and 5 command tests passed | BD-024 |
| 57 | Aging chloride, 2D thermal, fresh state, cracking | P3B.md:301-362 | M2/M3 | NOT_STARTED | Minor | no code | BD-073 BD-080 |
| 58 | Absolute-volume mix LP | P3B.md:1470 | M1 | WORKING | – | 10 library tests and 15 of 16 command tests passed; the other reorders envelope keys, which FMT-ENV-1 forbids (§44.2) | BD-020 |
| 59 | No-default discharge term (101/102) | P3B.md:729-737 | M0/M1 | UNPROVEN | Major | GATE-TICKET-LIMIT-01 fails: the checker cannot read two calls | BD-007+ BD-022 |
| 60 | Load limits, 500-lb rounding | P3B.md:777-818 | M1 | WORKING | – | 20 library tests and 27 command tests passed | BD-022 |
| 61 | Driver hours | P3B.md:819-826 | M1 | WORKING | – | 22 library tests and 36 command tests passed | BD-022 |
| 62 | Dispatch controller and oracle | P3B.md:754-771 | M1 | PARTIAL | Critical | ran: one outage delivers 0 of 15 yd³ under one naming of the loads | BD-103\* BD-098\* BD-099\* |
| 63 | Field-water protocol (107), truth separate from admission | P3B.md:643-659, 873-892 | M1 | WORKING | – | 5 library tests and 9 command tests passed | BD-067 |
| 64 | One allocation, five firmness levels (866) | P3B.md:675-689 | M1 | PARTIAL | Major | no soft holds or stock; core/reservation.rs:180 | BD-067 |
| 65 | Scale calibration and drift | P3B.md:838-850 | M2 | WORKING | – | its 10 tests passed | BD-073 |
| 66 | Returned lots conserve mass, keep age | P3B.md:920-929 | M1 | WORKING | – | 36 library tests and 51 command tests passed | BD-022 |
| 67 | Leakage reconciler; placement episode | P3B.md:893-946 | M2/M3 | PARTIAL | Major | yield audit only; core/yield_audit.rs | BD-041 BD-073 BD-080 |
| 68 | f′cr floor (131) | P3B.md:1271-1281 | M0 | WORKING | – | GATE-QUAL-FCR-01 passed | BD-015 |
| 69 | Criterion evaluator; pinned protocol; specimens (106/132/860) | P3B.md:1513-1552 | M0/M1 | WORKING | – | GATE-QUAL-CRIT-01 passed; as toy | BD-015 BD-059 BD-066 |
| 70 | Investigation graph, five triggers (116/871) | P3B.md:1628-1668 | M0/M1 | PARTIAL | Major | full case only for individual deficiency; core/acceptance/case.rs:310-708 | BD-015 BD-030 |
| 71 | One exposure, remeasured | P3B.md:1288-1342 | M1 | PARTIAL | Major | not joined to quality cases; core/econ.rs:887 | BD-025 BD-066 |
| 72 | Matched acceptance (111) | P3B.md:1430-1480 | M1 | PARTIAL | Major | no fitted distribution; core/acceptance/matched.rs:229-268 | BD-030 |
| 73 | Recompute superseded optima | P3B.md:1343-1379 | M0 | WORKING | – | GATE-QC-RECOMP-01 passed | BD-059 BD-066 |
| 74 | Quality promotion gate and foils | P3B.md:1362-1377 | M1 | NOT_STARTED | Major | no code | BD-030 BD-026 |
| 75 | Evidence purchase; material lab; LC3 | P3B.md:1485-1626 | M2/M3 | NOT_STARTED | Minor | no code | BD-086 BD-074 BD-081 |
| 76 | Precast release, bed schedule, kinetics | P3B.md:1988-2150 | M3 | NOT_STARTED | Major | no code | BD-046 |
| 77 | Quote graph, price books, scope balances | P3C.md:67-117 | M1/M2 | NOT_STARTED | Major | no code | BD-037 BD-078 BD-035 |
| 78 | Reservation economics, break-even 0.5455 | P3C.md:118-133 | M2 | WORKING | – | tests passed: break-even exactly 6/11, and double booking refuses 866; quote, forecast and soft-hold reservations are not built (BD-078) | BD-078 |
| 79 | Fence: ingest 701, join 702 | P3C.md:185-191 | M1 | PARTIAL | Major | labels only; core/conf.rs:235, 274 | BD-035 BD-078 |
| 80 | Three-valued legal status | P3C.md:668-770 | M0/M1 | PARTIAL | Major | core/status.rs:126, 227-281 | BD-103\* BD-035 |
| 81 | Regulatory registry, §45Q, jurisdiction | P3C.md:605-832 | M1/M2 | NOT_STARTED | Major | no registry file | BD-035 BD-043 |
| 82 | Carbon types, EPDs, stage gates | P3C.md:961-1036 | M1/M2 | NOT_STARTED | Major | no code | BD-071 BD-043 BD-078 |
| 83 | Score reads only sealed truth cash | P3C.md:1259-1270 | M1 | PARTIAL | Major | books and replay, no score; ledger/economic.rs:232, 285, 363 | BD-064 BD-025 |
| 84 | Accounting policies, LIFO, covenants, tax | P3C.md:1273-1434 | M1-M3 | NOT_STARTED | Major | no code | BD-071 BD-044 BD-077 BD-082 |
| 85 | Enterprise/equity value reconcile | P3C.md:1848-1874 | M0/M1 | WORKING | – | GATE-ECON-01 passed; as toy | BD-071 BD-103\* |
| 86 | Decision card, CVaR, options, transfer price | P3C.md:1875-1973 | M2-M4 | NOT_STARTED | Minor | no code | BD-077 BD-050 BD-083 |
| 87 | Agent discovers verbs, schemas, refusals | P4.md:2156 | M0 | WORKING | – | 15 of 16 `tests/cli.rs` tests passed; the other is the stale `lanes.json` (§44.2) | BD-013 BD-032 |
| 88 | Agent lists tasks, describes a world | P4.md:1089 | M1 | NOT_STARTED | Major | none of 46 verbs | BD-104\* |
| 89 | Agent plays discovery days through an interface | P4.md:1089 | M1 | NOT_STARTED | Critical | no policy interface | BD-099\* BD-104\* |
| 90 | Agent checks and compiles a policy | P4.md:1298 | M1 | NOT_STARTED | Major | no `PolicyArtifact` type | BD-017a+ |
| 91 | Agent submits, gets quote, confirms, reads receipt | P4.md:1089 | M1 | NOT_STARTED | Critical | no verb | BD-104\* |
| 92 | Sealer worker runs the submitted artifact | P4.md:437 | M1 | NOT_STARTED | Critical | socket takes a digest only: crates/fconc-sealer/src/ipc.rs:147-169 | BD-105\* |
| 93 | Sealer: commit, quote, admit, chained transcript | P4.md:437 | M0 | REGRESSED | Critical | does not compile since 276b06a: five errors | BD-091\* |
| 94 | Measured separation, own clock, limited feedback | P4.md:437 | M0 | STUB | Critical | operator flag; client `now_us` ipc.rs:141,156 | BD-096\* |
| 95 | Receipts carry six digests; pin moves refuse 519 | P5A.md:363 | M0 | PARTIAL | Critical | library only; socket never binds | BD-096\* |
| 96 | Real score in dollars against a baseline | P4.md:452, 697 | M1 | STUB | Critical | hash modulo 100,000: lib.rs:702-719 | BD-025 BD-105\* BD-099\* |
| 97 | Exposure ledger: one id, exact cash, residual 0 | P4.md:452 | M0-M1 | WORKING | – | ran `dispatch economics`: exit 0 | BD-025 |
| 98 | Complete cache key | P4.md:452 | M0 | PARTIAL | Minor | toy; cachekey.rs; only caller is xtask/src/post03_gate.rs | BD-025 |
| 99 | Baselines BL-C0 to C8 | P4.md:667 | M1 | NOT_STARTED | Critical | no code | BD-017a BD-099\* BD-026 |
| 100 | Power preflight, α ledger | P4.md:755, 886 | M1 | NOT_STARTED | Major | no type | BD-027 |
| 101 | Foils, exploits, detectors | P4.md:766 | M1 | NOT_STARTED | Major | no code | BD-026 BD-028 BD-064 |
| 102 | First confirmation, GATE-CON-BL-01 | P4.md:968 | M1 | NOT_STARTED | Critical | no code | BD-029 |
| 103 | Autonomy ladder, permissions, release contracts | P4.md:1495 | M1-M2 | NOT_STARTED | Major | action_classes.toml has one class | BD-031 BD-070 BD-076 |
| 104 | One strict envelope per response | P4.md:1999 | M0 | WORKING | – | six runs, each one strict envelope | BD-013 |
| 105 | `doctor` reports true state | P4.md:2162 | M0 | PARTIAL | Major | sealer and ledger text hard-coded: app.rs:422-503 | BD-100\* |
| 106 | `next`; robot-docs autonomy, ot-boundary, books | P4.md:2156 | M1 | NOT_STARTED | Minor | four topics only: app.rs:312-356 | BD-032+ |
| 107 | Fresh agents of any family succeed, GATE-AGENT-01 | P4.md:2215 | M1 | NOT_STARTED | Major | no code | BD-032 |
| 108 | MCP, workbench parity | P4.md:2181 | M2-M3 | NOT_STARTED | Minor | no code | BD-087 BD-088 |
| 109 | Reached asupersync runtime call | P5A.md:127 | M0 | WORKING | – | ran `doctor`: the runtime probe reached its call site | BD-011 |
| 110 | `KernelCtl` in kernels | P5A.md:246 | M0 | NOT_STARTED | Minor | absent; core CONTRACT.md:8 says later | BD-008 |
| 111 | Separate `ingest/` closure | P5A.md:135 | M0 | NOT_STARTED | Minor | documented deferral: crates/fconc-ingest/CONTRACT.md:36 | BD-011 |
| 112 | Offline check of a released artifact | P5A.md:161 | M0 | PARTIAL | Major | compares receipts, never hashes the binary: crates/fconc-verify/src/release.rs:311 | BD-061 BD-100\* |
| 113 | Aggregates seam (FQ) types and drift check | P5A.md:1610 | M0 | WORKING | – | 4 tests passed; GATE-FQ-IFACE-00 passed | BD-061 |
| 114 | Accounting bridge (FA) | P5A.md:1610 | M2-M3 | STUB | Minor | types only, documented; crates/fconc-wire/src/fa_intent.rs | BD-047 |
| 115 | Archive Week-1 first prints with hashes | P5B.md:455 | M0 | PARTIAL | Critical | `tools/week1/capture.py:202`, script only | BD-002 BD-094\* |
| 116 | Apply registry rights at capture | P5B.md:88 | M0 | NOT_STARTED | Major | `capture.py:65` hard-codes tier; never reads `sources.toml` | BD-095\* |
| 117 | Rights and CBI firewall | P5B.md:437 | M0 | WORKING | – | GATE-DATA-01 passed; on supplied input | BD-003 BD-095\* |
| 118 | Rights for 198 sources | P5B.md:599 | M0 | NOT_STARTED | Minor | 19 rows; `registries/sources.toml` | BD-095\* BD-003 |
| 119 | Five clocks and lifecycle on real sources | P5B.md:148 | M0 | PARTIAL | Major | kernel only; `crates/fconc-core/src/source_availability.rs:109` | BD-058 |
| 120 | GHGRP delay policy before 2027-03-10 | P5B.md:598 | M0 | NOT_STARTED | Minor | type only, `source_availability.rs:66` | BD-092\* |
| 121 | Daily USGS, weekly MSHA/ECHO/FRS polls | P5B.md:128 | M0 | NOT_STARTED | Critical | last capture 2026-12-06 | BD-092\* |
| 122 | Normalise source content into FMT-SNAP-1 | P5B.md:82 | M0 | STUB | Critical | `crates/fconc-ingest/src/lib.rs:475` parses only the manifest | BD-106\* |
| 123 | Lanes 01, 02, 03, 08 registered and witnessed | P5B.md:505 | M0 | WORKING | – | GATE-FCST-01 passed; 392 rows in six tapes | BD-009 |
| 124 | Three IW-11 lanes on the Day-1 tape | P5B.md:506 | M0 | NOT_STARTED | Minor | absent from `tools/week1/forecast_lanes.py:21` | BD-106\* |
| 125 | Lanes 05, 06, rail | P5B.md:424 | M0 | NOT_STARTED | Minor | rail documented; `tools/week1/PRELEDGER.md:227` | BD-010 BD-092\* |
| 126 | Import tape into ledger | P5B.md:137 | M0 | PARTIAL | Minor | example program; `crates/fconc-ledger/examples/replay_preledger.rs` | BD-009 BD-097\* |
| 127 | Settle every lane | P7_lead.md:447 | M1 | PARTIAL | Critical | PPI only; `tools/week1/ppi_observations.py:119` | BD-093\* |
| 128 | Archive and dependence audit | P5B.md:474 | M0 | PARTIAL | Minor | USGS pending; `archive/forecasts/data_rho/lane_plans.json` | BD-010 |
| 129 | Month-24 public skill verdict | P5B.md:516 | M4 | UNPROVEN | Major | power 0.0047–0.041, `PRELEDGER.md:315` | BD-051 |
| 130 | Asset spine (AssetId, tiers, aliases) | P5B.md:696 | M0–M1 | NOT_STARTED | Major | no `AssetRecord` type; `identity.rs` only scores evidence | BD-033+ BD-079 |
| 131 | Census of real clinker plants | P5B.md:1160 | M1 | NOT_STARTED | Critical | no linker code | BD-033 |
| 132 | First plant table | P7_lead.md:621 | M1 | NOT_STARTED | Major | no table; 99 ids are in the archived file | BD-102\* |
| 133 | Capacity basis checks | P5B.md:1223 | M0 | WORKING | – | GATE-TWIN-CAPM-01 passed on toy data | BD-063 |
| 134 | Exact identifiability | P5B.md:1232 | M0–M1 | WORKING | – | GATE-TWIN-IDENT-01 passed on supplied data | BD-063 BD-072 |
| 135 | Capacity and flow posterior | P5B.md:732 | M1–M2 | NOT_STARTED | Major | `capest.rs` says it is not built | BD-034 BD-042 |
| 136 | Delivered-cost flows | P5B.md:1305 | M2 | NOT_STARTED | Critical | no network-flow solver in `crates/` | BD-042 |
| 137 | Cement terminals | P5B.md:725 | M1 | NOT_STARTED | Major | no code | BD-107\* |
| 138 | Ready-mix population estimate | P5B.md:1263 | M1–M2 | NOT_STARTED | Minor | no `RmxFrame` | BD-072 BD-079 |
| 139 | Sealed twin worlds, FMT-TWIN-1 | P5B.md:805 | M2–M3 | NOT_STARTED | Major | no `WorldDraw` | BD-042 |
| 140 | Evidence planner | P5B.md:839 | M2 | NOT_STARTED | Minor | no `EvidencePlan` | BD-075 BD-083 |
| 141 | Mirror, ingest, twin and observe verbs | P5B.md:355, 1101 | M0–M2 | NOT_STARTED | Minor | only `twin bounds` and two `sources` verbs exist; `registries/verbs.toml` | BD-106\* BD-033+ BD-034+ BD-042+ BD-072+ BD-075+ |
| 142 | Milestone and kill graph covers the plan | P7_lead.md:31 | M0 | PARTIAL | Minor | documented; 60 of 229 §41 gate ids; `registries/gates.toml:7` | each gate's own bead |
| 143 | Fleet sizing by marginal truck value | P3B.md:827 | M2 | NOT_STARTED | Major | no code | BD-037+ |
| 144 | Own-bid win/loss model | P3C.md:63 | M2 | NOT_STARTED | Major | no code | BD-037+ |
| 145 | Credit limits and lien-notice decisions | P3C.md:13 | M2 | NOT_STARTED | Minor | no code | BD-037+ |
| 146 | Customer-allocation detector | P3C.md:61 | M3 | NOT_STARTED | Minor | no code | BD-046a+ |
| 147 | GAAP-like projection of the journal | P3C.md:1264 | M2 | NOT_STARTED | Minor | no code | BD-077+ |
| 148 | Products and packaged-goods desk | P3B.md:2026 | M3 | NOT_STARTED | Minor | no code | BD-046+ |
