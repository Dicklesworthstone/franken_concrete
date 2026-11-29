# Round-2 verification: Verifier 1

Scope: every finding in R2-A.md (20) and R2-B.md (21), the step-3 regression sweep, and step-4 new defects.
All citations are `part:line` in `planning/plan_parts/*.md` or `planning/PLAN_SPINE.md` as they stood when read
(2026-11-29). Fixer and lead claims were not taken as evidence; every row below cites the text itself.

**Counts.** 41 findings: 36 RESOLVED, 5 PARTIAL, 0 OPEN, 0 REJECTED-OK. Regression hits: 0 high, 6 medium,
7 low. New defects: 0 high, 4 medium, 7 low (V1-10 restates the medium bead regression as a round-2 consequence).

## 1. Verdicts

| Finding | Verdict | Evidence (part:line) | What remains |
|---|---|---|---|
| R2A-01 | PARTIAL | Kills across the parts now carry a default or real residual exit, a Reentry field, and no IE class. For example: P2:1268–1300; P3A:198–222, 700–725, 1026–1040, 1269–1282; P3B:531, 1149, 1164, 1895, 1910, 2166; P3C:508–560; P4:1283–1345, 1855–1880; P5A:463–516, 1636–1644; P5B:1436–1446. The rule itself is at P6_lead:87–110 (§36.4). | KILL-FLAGSHIP-1, at P01_lead:495–496 and its register row P01_lead:567, has no residual exit (neither "default (§36.4)" nor named criteria) and no Reentry field. Its class is "the failing leg's `FailureClass`". That class can be IE, because a leg gate such as GATE-CEGIS-01 leg (b) is `ie_allowed` (APP_H:45–47), so G01.4 can be broken. |
| R2A-02 | RESOLVED | P5A:803–863 gives the GATE-SOLVE-02/03 bands, the power register and a KILL-DECOMP that covers SOLVE-03. All the numbers reproduce (nums.py, §4). | — |
| R2A-03 | RESOLVED | GATE-OBS-01 is an IUT with α₁ 0.05 (P5B:1347–1379), KILL-OBS-1 has an IE verdict and a default exit (P5B:1411–1416, 1444), and GATE-GYM-VOI-01 is aligned (P4:1250–1270). | — |
| R2A-04 | RESOLVED | BD-066 now runs before its consumers: P7_lead:281 (BD-026 deps BD-025, BD-017a, BD-066), :285 (BD-030 includes BD-066) and :293. The DAG check finds no cycle. | — |
| R2A-05 | RESOLVED | GATE-TP-01 and FIDELITY are staged, with the M2 legs on the scripted double and the certificate at M3 (P3C:1652–1680, 2437–2438). KILL-FA-LOOP is M3 (P3C:1665–1671). The G06 edge is at P7_lead:50–52; see also :147, :175, :308, :325 and the FX-MS-DAG-01 register row at :355. | See V1-10: no bead builds the scripted double or the M2 outbox. |
| R2A-06 | RESOLVED | KILL-WEDGE-SPLIT residual exit is at P5B:536–545 and 582. The moved gates are tagged at P7_lead:122 and 129, and BD-036's note is at :300. | — |
| R2A-07 | RESOLVED | P5B:1272–1290 gives `NotRun{no_target}`, the IUT and the power register; P7_lead:58–59. | — |
| R2A-08 | RESOLVED | The joined FC-1+FC-2 world is at M3 and FC-4 at M4 (P01_lead:466–469, 497). The M2 Explanation leg is `score explain`, CAP-OBSERVE and FX-GEN-DIVERGE-01, with the workbench at M3 (P01_lead:483). See also P7_lead:172 and 323. | Note: only P01 §5.5 defines the joined world. No owning part (P3A, P3B, P4) defines the terminal-shipment join or a fixture for it. |
| R2A-09 | RESOLVED | Rule 8 is at P6_lead:25–58, and IR-21 at P01_lead:171 says "`InsufficientEvidence` is never a fired kill's class". The kills relabel their IE branches as IE verdicts: KILL-FCST-1 (P2:1268–1300), KILL-IW11-LANES (P5B:544–546, 583) and KILL-OBS-1 (P5B:1411–1416). | — |
| R2A-10 | RESOLVED | P7_lead:311: BD-075's deps are BD-065, BD-072, BD-038 and BD-042. The ancestor checks are True. | — |
| R2A-11 | RESOLVED | BD-088, the TUI and workbench bead, is at P7_lead:346, and BD-046b, BD-080 and BD-083 depend on it (:319, :323, :326). See also P4:2224, 2238–2239 and 2267. | — |
| R2A-12 | RESOLVED | KILL-FQ-BYREF has the M3 trigger and a default exit (P5A:1601, 1636–1644); P7_lead:180. | Low: the Copied fallback cites `CopiedFrom{sibling rev, row}`, but the trigger includes "no sibling code" (V1-09). |
| R2A-13 | RESOLVED | The t0 clock, the M3 deciding date, power 0.18 and the M4 rerun are at P5B:1303–1331; P7_lead:179, 289. The numbers reproduce. | Low inconsistency at P5B:1305–1307 (regression row G07-b). |
| R2A-14 | RESOLVED (content) | P01_lead:506–510: FX-NONINT-01 is tagged "(at M1 …; IR-27 F06)", and package 2's later legs are named "M2–M3". | The edit split package 1's table row across P01_lead:506–507, which breaks the markdown row (V1-04). |
| R2A-15 | PARTIAL | KILL-CORE's denominator is now defined as "the agent-hours recorded on the M0 beads" (P5A:503–505). RISK-17 covers M1's 94 gates and the calendar (P6_lead:196), and the calendar rule is at P7_lead:17–20. | There is still no ex-ante capacity or effort figure, so the 59 M0 gates and the 94 M1 gates cannot be checked against one. KILL-CORE's 10% is a fraction of a figure that is known only once the M0 work is done. |
| R2A-16 | RESOLVED | BET-DATA-1 is decided at M3, its 12-month count starts at the Day-1 tape, and the 12.0–13.0-month figure reproduces (P5B:553–562, 1811). | Low: the stale quote at P5B:561–562 (regression row G07-a). |
| R2A-17 | RESOLVED | Exit-bead coverage: P7_lead:271, 300, 316, 327, 330, 339. In beads.py, only BD-053 is under no exit, and every exit cites it (P7_lead:316, 327). | — |
| R2A-18 | PARTIAL | The six cited WPs are fixed: WP-05 M0–M1 (P7_lead:217), WP-06 M0–M2 (:218), WP-15 M1–M3 (:227), WP-16 M0–M2 (:228), WP-18 M0–M2 (:230) and WP-22 M0–M3 (:234). | The same defect remains in four other WPs and one package row. WP-03, Ledger, is M0 (P7_lead:215), but GATE-FCST-SEQ-01 is M1 (BD-069, :296), the fsqlite leg of GATE-LEDGER-01 is M1 (BD-085, :343), and the outbox legs of GATE-CRASH-01 are M2/M3. WP-04 is M0 (:216), but GATE-ENV-01's envelopes are M1 (P4:2196–2197). WP-12 is M1 (:224), but GATE-GYM-PX-01 (59) is M2 (BD-037, :301) and GATE-GYM-VOI-01 is M2 (BD-075, :311). WP-28 is M1–M2 (:240), but proper scores and archive availability are M0 (BD-058, :336). P01_lead:509 gives package 4 as "M1–M2" for the same reason. |
| R2A-19 | RESOLVED | P7_lead:281, 296, 343. The ancestor checks are True (BD-024→BD-069, BD-068→BD-069, BD-068→BD-085). | — |
| R2A-20 | RESOLVED | P7_lead:99 and BD-013 (:267) give GATE-ENV-01's decode plus a recorded smoke run of `doctor`, `robot-docs` and `forecast lanes`. | — |
| R2B-01 | RESOLVED | `"limit_source":{"kind":"Contract","order":"ORD-…"}` (P4:2027) matches `LimitSource` (P4:1546–1547). The prose is at P4:2073, and the must-fail list includes the untagged form (P4:2094–2095). An untagged `{"contract"` occurs nowhere else. | — |
| R2B-02 | RESOLVED | §33.8 cites P4 §29.5, puts `snapshot_digests` in `data`, has no top-level `evidence_class` or `knowledge_state`, and writes the refusal as `RefusalBody` plus `RefusalExplanation` (P5B:386–397). §34.8 puts `posterior_digest` in `data` and uses `AT_RISK` (P5B:1130–1142). P4's lane list is at P4:2097–2103. The grep for `GHGRP_AT_RISK` and for `refusal { code, exit` finds 0 hits. | — |
| R2B-03 | RESOLVED | The block header is "fconc-core::receipt (M0; IR-28 G04)" (P4:228–247). See also P5A:306, 591, 610, 630 and 669–670, P3A:126 and 537, P4:1559–1560, and spine:368. | — |
| R2B-04 | RESOLVED | `DischargeTerm` and the other conduct types are in `fconc-core::conduct` (P3B:950–977). `Returned` uses `ReturnDisposition` (P2:793–806, 809–815). See also P5A:591, 610 and 671–672, and spine:368. | Low: P5A:591 omits `AnchorEvent` (V1-08). |
| R2B-05 | RESOLVED | "exit 9 appears exactly when `effect_state` is `unknown` (a timed-out send, 315 on an exact retry, or P5A's 508)" (P4:2196–2200). The same rule is at P4:2084–2085 and P2:1581–1583. | — |
| R2B-06 | RESOLVED | ADR-GUARD-07 puts the newtype payload under `value` and allows no multi-field tuple variant (P2:1389–1393). FX-ENV-EPI-01 carries a newtype case (P2:1471–1472, 1487), F26 cites it (P01_lead:177), and so does P4:2012–2015. The grep for multi-field tuple variants finds none in the wire types. | — |
| R2B-07 | RESOLVED | `pub struct Envelope` has 14 keys in wire order, with `Status`, `World`, `WorldClock`, `Anchor`, `EffectStateBlock`, `Refusal` and `Extensions` (P4:1980–2009). P2 cites it (P2:1378–1381, 1439–1441), and so does APP_G:90. | See V1-06: `LaneFields` and `GymBlock` are named but undefined. |
| R2B-08 | RESOLVED | `Receipt` has `runner` and `authors` (P4:238–242), and `ConfirmationRequest` has `runner` and `authors` (P4:212–213). `PolicyArtifact`, `AgentBundle` and `ConfigArtifact` carry `provenance` (P4:193, 196, 1654), and the FMT-RECEIPT-1 row is P4:2497. `AuthorFamily` has 0 hits. | Note: `RivalPolicy` and `PlanArtifact`, which P5A:316 also names, have no struct anywhere. |
| R2B-09 | PARTIAL | The three cited homes are fixed. `SeamOwnership` is in `fconc-core::seam` (P5A:1447–1451; P3A:115). `CampaignPlan.cert` is `CertificateRef` in `fconc-core::ids` (P3A:536; P2:1745–1747). The materials→wire edge is added (P5A:665–666; spine:371). | The same defect remains elsewhere. `BalanceKind` is a `fconc-ledger` type (P2:1722, 1734) that `fconc-world::kiln` uses "unchanged" (P3A:518, 542), but the law has no world→ledger edge (P5A:674). Also, `BalanceKind::Species` names `ReactionExtent`, which is defined in `fconc-world::kiln` (P3A:551), so the law gives a ledger→world edge, which closes a cycle. The new wire→ledger edge (FaBlock to FaOutcome) is V1-01. |
| R2B-10 | RESOLVED | `outcome: SolveOutcome<CampaignSchedule>` plus `cert: CertificateRef` (P3A:533–536). The B4 gap is claimed only against `Bound::Verified` (P3A:554–557). `CertifiedInfeasible` has 0 hits. | — |
| R2B-11 | RESOLVED | One `Co2Origin` in `fconc-core::units`, with no `Unknown` (an unknown origin refuses 161) (P2:585–600). P3A uses it (P3A:543–546). `SpeciesMass.origin: Co2Origin`, and `Origin` is retired (P3C:1027–1031). `CarbonOrigin` and `pub enum Origin` have 0 hits. | — |
| R2B-12 | RESOLVED | Every crate has a maturity row (P5A:609–622). The new `gen-verbs` rule allows IV for verify verbs (P5A:638–658). Fix verbs are tagged with `fix_cmd: null` until they ship (P3C:1125–1132, 2030–2043). | — |
| R2B-13 | RESOLVED | "fconc-core::econ (the types; M0 pure arithmetic and toy fixtures). The M1 scoring that uses them is in fconc-gym::score" (P4:437–438). | — |
| R2B-14 | RESOLVED | `state: FaIntentStateKind` is fieldless and the block has no `fc_exit` (P5A:1444, 1542–1557). | Low: `intent_key` and `books::Unknown{key}` repeat the key (V1-07). |
| R2B-15 | RESOLVED | One `pub` definition per type. Duplicate-definition scan: the only name that repeats is `Envelope`, which appears once as a definition (P4:1983) and otherwise as citations. `CashClass` is at P4:439 (P3C cites it at P3C:1460). `MarketMode` is at P3C:276 (P4 cites it at P4:199). `CarbonState` is at P2:1736 (P3C cites it at P3C:1023). P2's enum keeps the name `OutboxState` (P2:1743), and P5A's is renamed `FaIntentState` (P5A:1433–1434). | — |
| R2B-16 | RESOLVED | The register row is P3C:2288 ("FCONC-REF-133 \| retired, never emitted … reserved against reuse"). See also spine:448–449 and P3C:758. | — |
| R2B-17 | RESOLVED | Every refusal register row now states its exit. The scan finds 0 rows without one in P2, P3A, P3B, P3C, P5A or P5B. The one P4 row the scan flagged is P4:2356 (611), which does state its exit but writes "(2)" instead of "(exit 2)" (nit, V1-11). | — |
| R2B-18 | RESOLVED | The root verbs `explain` and `brief` are withdrawn (P4:1966–1969). See also P2:302 (`qc evidence buy core`) and P2:869 (`id evidence` in the verb list), plus P5A:654–658 (the milestone tag) and P5A:781, 788 (`solve explain`). | — |
| R2B-19 | RESOLVED | `EmpiricalCalibration` has `NotAssessed`, report-bearing `InsufficientEvidence` and `Miscalibrated{report, strata}` (P5B:893–901), and these map one-to-one onto `CalibrationFlag` (P2:1446–1447). | — |
| R2B-20 | RESOLVED | The spelling rule and the registered exceptions are at P2:1389–1405. The closed `Reason` enum, with its wire names, is at P2:1425–1432. | See V1-03: the new `Reason` now collides with P3C's `reason: Reason`. |
| R2B-21 | PARTIAL | `Instant` and `Timestamp` are gone from the persisted types (P3C:249–250, 709–711; P4:1576, 1660–1661). `AnchoredTime` and `BiTime` are defined once (P2:1745–1754), and the rule is "Persisted formats carry time only as ConcreteTime, Span, BiTime, AnchoredTime or a civil projection" (P2:1752). | Two time types outside that list remain. **`Date`** has about 23 uses and is defined nowhere: P3C:228, 233, 237, 260, 267, 269, 705–731, 1049, 1059–1068 and 1465–1466, plus P3A:1485 and 1498. P2 names `CivilDate` (P2:628). **`Duration`**, which is std's type and not `Span`, appears in `ActionClass.veto_window`, which is FMT-ACLASS-1, and in `QuoteLife::Fixed(Duration)` (P4:1548, 1554). P4:2014 cites `Fixed(Duration)` as a wire example. It also appears at P3A:530, 926, 1190, 1492 and 1494. |

## 2. Regression sweep

| Rule | Part:line | Quote | Problem |
|---|---|---|---|
| G01 | P01_lead:495–496, 567 | "KILL-FLAGSHIP-1 records the failing leg's `FailureClass` and quarantines only the composite claim" | **Medium.** It has no residual exit (default or named) and no Reentry, which breaks G01.2. Its class is inherited from a leg, so it can be `InsufficientEvidence`, which breaks G01.4. |
| G02 | P3A:686–689 (an M3 exit, P7_lead:173) | GATE-KILN-SB-01: "An interval that includes zero ends `InsufficientEvidence`" | **Medium.** The gate is not on App H's "exactly these" `ie_allowed` list (APP_H:45–49). It has no power register, and no rule for a run short of n. |
| G02 | P5B:1380–1384 (an M3 exit, P7_lead:172) | GATE-OBS-02: "`InsufficientEvidence` is a legal outcome" | **Medium.** Same problem: not `ie_allowed`, no registered design, no power register. |
| G02 | P5B:1397–1404, 1442; P3B:1872–1890; P3C:558, 1671; P3A:198–222, 700–725, 1026–1040, 1269–1282 | KILL-TWIN-DEMOTE, KILL-QUAL-1, KILL-QUAL-SPEC, KILL-MKT-2, KILL-FA-LOOP (V34), KILL-RAW-1, KILL-KILN-1 (b), KILL-MILL-1, KILL-TERM-1: each "records an IE verdict (no kill)" | **Medium.** G01.4 sends these to IE verdicts, but no gate they land on is `ie_allowed` (APP_H:45–49), and none has a registered design (G02.1). GATE-KILL-COHERENCE-01 sets only `ie_allowed` gates to IE (P7_lead:28; P6_lead:207), so these states are never exercised. Fix: name each verdict's gate in App H with a design, or have GATE-KILL-COHERENCE-01 also enumerate the kill-level IE verdicts. |
| D1 | P01_lead:535 | "Adopted: … α_i = α/[i(i+1)]" | **Low.** This is the old form. It equals D1 only when α = 2α₁, and P4:178 and P6_lead:53 state 2α₁/[i(i+1)]. |
| D1 | PLAN_SPINE:161 | "clusters at α_i = 0.05/[i(i+1)]" | **Low, informational.** It equals D1 for the gym's α₁ = 0.025 (P4:105), but has no D1 cite. |
| G04 | P2:1722, 1734; P3A:542, 551 | "BalanceKind is P2 §12.4's (fconc-ledger …): used unchanged" in `fconc-world::kiln`; `Species { …, extents: Vec<ReactionExtent> }` | **Medium.** This needs a world→ledger edge, which the law at P5A:674 does not have, and a ledger→world edge, which makes a cycle. See R2B-09. |
| G04 | P2:1887 | "Types (DESIGN; `fconc-ledger::genealogy`)" | **Low.** The `genealogy` module is not in spine §S8 row 3 (PLAN_SPINE:370: `cas`, `journal`, `mmr`, `forecast_registry`, `conservation`). |
| G04 | P5A:591 against PLAN_SPINE:368 | The P5A atlas row 1 lists `conduct` without `AnchorEvent` and `ids` without `LotId` | **Low.** The two lists of one module disagree (V1-08). |
| G07 | P5B:561–562 | "IR-27 F23's 'about Month 14' applies to the twin lane only" | **Low.** F23 now reads t0 + 14 (P01_lead:177), so the quote is stale. |
| G07 | P5B:1305–1307 | "t0 + 12 months for nowcasts and t0 + 14.5 for one-month-ahead … earliest decision is therefore about t0 + 14" | **Low.** If either lane is a nowcast, the earliest decision is about t0 + 12. State which horizon the two lanes use. |
| Bead | P7_lead:308, 313, 321; P5A:612, 619, 1618 | BD-044 (M2) "on the scripted FA double"; BD-077 (M2) "outbox crash against an FA double"; BD-047 (after BD-045, M3) "intent outbox" | **Medium.** No bead builds the scripted FA double, or the M2 `ToyFixture` (TF) legs of `fa_intent` and `fa_bridge` that P5A's maturity table requires. The only bead that builds the intent outbox comes after the M2 exit, so GATE-OUTBOX-CRASH-01 (a) at M2 has no builder upstream of it. |
| Bead | P7_lead:254–255 | BD-002a deps "—"; its done criterion is "the Day-1 tape witnessed in Week 1" | **Low.** The witness provider is BD-001's OPEN-FCST-1 (P7_lead:254; P2:1303, 2179), but BD-002a does not depend on BD-001. Under the default, "Unwitnessed and uncounted", its done criterion cannot be met. |

No hits for these checks:
- **G01, wording:** "all green", "different exits", or a pre-named fallback used as an exit. The only "pre-named fallback" text is the naming-convention row at APP_G:10 and spine:51.
- **G01, kill classes:** no kill is classed `InsufficientEvidence`. P5B:1442 relabels KILL-TWIN-DEMOTE as an IE verdict.
- **G02, "fresh α":** every hit is a negation (P2:1019, 1234; P5B:514; P6_lead:55).
- **D3:** no IE verdict removes modelling content. P5B:1403–1404 and P3A:1629–1631 keep the content.
- **D7:** "2.94" has 0 hits, and K = 111 and 297 reproduce (P2:1218–1225).
- **G04, duplicate definitions:** none (R2B-15).
- **G06:** no FA certificate or runtime leg at M2. See P3C:1652–1680, 2437–2440; P5A:1607, 1618, 2042; P2:2166; P7_lead:175, 325.
- **G07, the twin clock:** it counts from t0 (P5B:1304; P7_lead:179).
- **Bead spot checks:**
  - R2A-04, R2A-10, R2A-11 and R2A-19: True.
  - R2D-02: BD-002a has no dependencies, BD-002 caches only T1/T2-OPEN until BD-003 closes, BD-003 depends on BD-002 and BD-004, and BD-009 depends on BD-002a, all at P7_lead:255–263. OPEN-FCST-1 is due in Week 1 (P2:1303, 2179).
  - R2D-03: BD-073 depends on BD-038, BD-074, BD-075 and BD-078 (P7_lead:309), and BD-066 and BD-069 are ancestors of it. Every leg names a fixture or gate (P01_lead:479–485).

## 3. New defects from the round-2 edits

| Id | Severity | Part:line | Problem | Suggested fix |
|---|---|---|---|---|
| V1-01 | medium | P5A:1550, 1555–1557; P5A:1439; P3C:1454, 1484 | `FaBlock` sits in `fconc-wire::envelope` and carries `books: FaOutcome`. `FaOutcome` (with `FaFailureKind`, `FaReceiptRef`, `SlotKey` and `IdemKey`) is defined in the block headed `fconc-ledger::journal`. The law says wire depends on core only and ledger on core and wire (P5A:664), so this makes a wire→ledger cycle, and `xtask check-layers` fails. | Home `FaOutcome` and its field types in `fconc-core`, for example beside `seam`, or in `fconc-wire::fa_intent`, and add them to spine §S8. P3C then cites them. |
| V1-02 | medium | P5A:426–429; P2:1731 | `SubstrateBlock` (in `fconc-wire::envelope`) has `toolchain: ToolchainPin // P2 §12.4`. `ToolchainPin` is defined nowhere, and P2 §12.4 is the `fconc-ledger` block, so the field also implies a wire→ledger edge. | Define `ToolchainPin` once in `fconc-core`, for example under `det`, and cite that home. |
| V1-03 | medium | P2:1425; P3C:727 | R2B-20 defines `pub enum Reason` as INV-ENV-1's closed list of failing conditions. P3C's regulatory `EvidenceState::Indeterminate { reason: Reason }` (in `fconc-core::status`) now resolves to that envelope enum, whose meaning is wrong for regulatory indeterminacy. | Rename the envelope enum (for example `NonDecisionReason`), or give P3C its own `IndeterminateReason`. |
| V1-04 | low | P01_lead:506–507 | Package 1's table row is split across two lines ("FX-NONINT-01 (at M1, with" / "IR-27 F06), …"), so the markdown table breaks at that row. | Join the row onto one line. |
| V1-05 | low | P4:1548, 1554, 2014; P3A:530, 926, 1190, 1492, 1494; P3C (about 21 uses of `Date`) | Persisted and wire types use `Duration` and an undefined `Date`, against P2:1752's list. P4:2014 offers `QuoteLife::Fixed(Duration)` as a wire example, but std `Duration` has no FC codec rule (see R2B-21). | Replace them with `Span` and `CivilDate`, or define both in `fconc-core::time` with their FMT-QTY-1 codec. |
| V1-06 | low | P4:1985, 2006, 2009, 1100–1101, 2097–2103 | The normative `Envelope` names `LaneFields`, `GymBlock` and `VerbOutput` without defining them. Only prose field lists exist. | Add the two structs (lane fields in P2 §11.3's key order; `gym{campaign, index, quote, power}`), or mark them as generated from the cited prose. |
| V1-07 | low | P5A:1555–1557; P3C:1484–1486 | When the state is `Unknown`, the FA idempotency key appears twice, at `fa.intent_key: Digest32` and inside `books` as `FaOutcome::Unknown { key: IdemKey }`, with two different types. `fa_code` is `String` in `FaIntentState::Refused` (P5A:1435) but `u16` in `FaOutcome::LawRefusal`. This is against L1, which P5A:1543 claims to meet. | Use one key type, and drop the key from either `books` or the block. Give `fa_code` one type. |
| V1-08 | low | P5A:591; PLAN_SPINE:368 | The atlas contract row for `fconc-core` omits `AnchorEvent` (from `conduct`, P3B:954) and `LotId` (from `ids`), but the spine row lists both. | Add both to P5A:591, or say that the row is a summary of spine §S8. |
| V1-09 | low | P5A:1636–1640 | KILL-FQ-BYREF fires when "no sibling revision with stable ids exists by M3 … no sibling code". Its fallback still copies values `CopiedFrom{sibling rev, row}`, but with no sibling code there is no revision to copy from. | Say what the Copied mode holds when no sibling revision exists (for example `cemdb` values with FC provenance), or split the trigger. |
| V1-10 | medium | P7_lead:308, 313, 321; P5A:612, 619, 1618 | The beads cannot produce G06's M2 legs: no bead builds the scripted FA double or the M2 TF legs of `fa_intent` and `fa_bridge`, and the intent outbox is BD-047, which comes after BD-045. (This is the bead regression row above, listed again as a round-2 consequence.) | Add a bead before BD-044, for example "scripted FA double; `fa_intent`/`fa_bridge` TF; Sim outbox journal". Make BD-044 and BD-077 depend on it. |
| V1-11 | low (nit) | P4:2356 | FCONC-REF-611 writes its exit as "(2)", while every other row writes "(exit N)". | Write "(exit 2)". |

## 4. Commands run and result lines

All Python was run as `python3 -I`. The scripts are in the r2verify_1 scratch directory, at
`/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-concrete/17817593-6063-4605-b28f-cb6731c9abcf/scratchpad/r2verify_1/`.

- `python3 -I tools/integrate/xref.py ../COMPREHENSIVE_PLAN_FOR_FRANKEN_CONCRETE.md` gave:
  - lines 17528; sections 45; subsections 370;
  - undefined ids: 49 (the known baseline);
  - undefined FCONC-REF codes: 0;
  - dangling § refs: 7 (§395, §45, §6.3, §6.4, §6.9, §613, §70917);
  - prose lines > 118 cols: 0.

  This ran on the assembled file as found; `assemble.py` was not run.
- `python3 -I nums.py` reproduced every number below.
  - **GATE-SOLVE-02/03:**
    - CP upper bounds at n = 50: k = 33 gives 0.788, 34 gives 0.805, 40 gives 0.8997, 41 gives 0.914.
    - At n = 100 and α₂ = 0.00833: k = 69 gives 0.796, 70 gives 0.804, 81 gives 0.894, 82 gives 0.902.
    - Pass and shortfall powers: 0.991, 0.584, 0.079; 0.962, 0.616, 0.219, 0.048; 0.316, 0.451; 0.999, 0.559; 0.556, 0.638; 0.989, 0.583.
  - **D4 (FENCE):**
    - P(1 ≤ k ≤ 5 \| 59, 0.01) = 0.447, and P(k = 1) = 0.329.
    - The rerun at α₂ = 0.0167 passes from n = 81 with k = 0 and from n = 120 with k = 1 (94 at α = 0.05).
    - At n = 59, the bounds for k = 1…5 run from 0.0779 to 0.1700.
  - **Twin lane:** power at T = 12 is 0.179 and at T = 16 is 0.116; δ for power 0.80 is 0.809σ; joint power if the lanes are independent is 0.032.
  - **Planning factor:** 17.161, which gives 108 clusters at SNR 0.399.
- `python3 -I d7.py` checks the D7 band.
  - At α_i = 0.00833: exact K = 111 (P⁶ = 0.9909), normal band 110 (0.9875), and the 2 SD band 101 (0.8559).
  - At α_i = 0.025: exact K = 297 (0.9910), normal band 295 (0.9867), and the 2 SD band 281 (0.8676).
  - z at the per-regime level is 2.934. All of this matches P2:1220–1225.
- `python3 -I beads.py plan_parts/P7_lead.md` found 93 beads, no CYCLE and no UNKNOWN DEP.
  - Only BD-053 is under no exit, which is acceptable because every exit cites it.
  - 32 of the scripted ancestor checks are True. These are expected False: BD-088 is not an ancestor of BD-045, which is fine (M2–M3 work), and the M2 beads BD-040–BD-044 do not descend from BD-036, by design.
  - An inline check confirmed that BD-038, BD-066, BD-069, BD-074, BD-075 and BD-078 are ancestors of BD-073, and that BD-001 is not an ancestor of BD-002a.
- These greps over `plan_parts/*.md` and `PLAN_SPINE.md` each returned 0 hits: `GHGRP_AT_RISK`, `refusal { code, exit`, `AuthorFamily`, `CertifiedInfeasible`, `enum CarbonOrigin`, `pub enum Origin`, `2.94`, `all green` and `different exit`.
- These greps returned only negations or historical text: `fresh α`, `Instant` and `Timestamp`.
- The duplicate-definition scan over `(pub )?(enum|struct) Name` repeats only `Envelope`, and that is one definition plus citations.
- Two more scans:
  - **crate::module citations:** only `fconc-ledger::genealogy` is missing from spine §S8. `fconc-ingest::quarantine` is an ingest crate, whose modules the spine does not list.
  - **refusal register rows:** every row carries an exit, except P4:2356, which writes it in a different format.
