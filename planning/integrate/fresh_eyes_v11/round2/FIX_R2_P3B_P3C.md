# FIX_R2_P3B_P3C: round-2 part fixer for P3B and P3C

Scope: `planning/plan_parts/P3B.md` and `planning/plan_parts/P3C.md` only. Line numbers are those of the parts as they
stand after this fix. Every finding was checked against the current text before any edit. The statistics were
recomputed in scratch (`r2fix_P3B_P3C/cp_check.py`, run with `python3 -I`).

## Findings

| Finding | Verdict (FIXED, PARTIAL or REJECTED) | Change (part:line) |
|---|---|---|
| R2B-04 (P3B side) | FIXED, with two additions | P3B:564 (§19.1) says the conduct types that cross the wire live in `fconc-core::conduct` from M0 and that the logic stays in `fconc-world::rmx`. P3B:950–967 (§19.12): `TermSource`, `ClockAnchor` and `DischargeTerm` move to `fconc-core::conduct`, and `ReturnDisposition` is new (Reassign, FreshReuse, Stabilize, SecondaryProduct, AggregateReclaim, Disposal, Quarantined). It is kept distinct from `ReceiptDisposition` and `LoadDisposition`. Additions: `ReturnReason`, which `LoadEvent::Returned` uses and which was defined nowhere, and `AnchorEvent`, the payload of `ClockAnchor::Stated`. Every variant is a struct or unit variant (G05). P2 has already made its `LoadEvent` side match (P2:794, 801). |
| R2B-17 (P3B exits) | FIXED | In the P3B register block, 40 rows gain "; exit 3": 190–198 (P3B:2206–2214); 101–105, 107–110, 118 and 119 (2278–2288); 111–117 and 130–132 (2354–2364); and 850–859 (2420–2429). Every section of P3B says exit 3 throughout. The other P3B codes already carried an exit. |
| R2C-01 | FIXED | P3B:1096–1121, GATE-PLACE-02. The metric is now two IUT legs, usable yd³ per cluster and truth $ per cluster, so unlike units are never summed. *Pass:* the paired lower simultaneous bound is > 0 on both legs in the hot-weather and congestion families, at one-sided α_i on the claim's ledger. The n is registered (see R2E-01). P3B:1144, KILL-PLACE-1: it reads the upper bound of a failing leg, so the inverted "LB excludes the benefit" trigger is gone. The classes are `EconomicallyDominated` for UB < 0, `NoMaterialBenefitAtPrecision` for UB < benefit, and `BudgetExceeded`. P3B:1173 and P3B:2313: OPEN-PLACE-2 holds the benefits. The same inverted "interval excludes" wording is also corrected in KILL-MATLAB-1 (P3B:1889) and KILL-PRE-KIN (P3B:2146). |
| R2E-01 (P3B) | FIXED | P3B:1107, power register for GATE-PLACE-02: `ie_allowed`; `ClaimKey{CAP-PLACE, independent mix+dispatch baseline, four held-out cell families}`; α = 0.05 spent at α_i = 0.05/[i(i+1)]; K = 4 at a per-contrast power of 0.95. n_req = max ⌈((z_{1−α_i/4} + z_{0.95})/SNR)²⌉ with a floor of 80, so SNR 0.399 needs 108, from a planning factor of 17.16. The record prints the achieved n and the power, and a run below n_req ends in `BudgetExceeded`. P3B:1853, power register for GATE-MATLAB-01: registered per stage (M2 Sim and M3 FC-3), with `ClaimKey{CAP-MATLAB, …}`. The routes split α_i/2; K = 6 for route a and K = 3 for route b. The margins come from OPEN-QUAL-8 (P3B:1924 and P3B:2392). `ie_allowed` covers the comparison legs only; the discipline legs are integrity legs. Pilot SD is taken at its 90% upper bound × 1.2465 (P4 §27.15). |
| R2A-05 (G06; P3C side) | FIXED | P3C:1644, GATE-TP-01 is staged. *M2:* pack invariance, with the FA leg run against P5A's scripted FA double at ToyFixture. *M3:* the FA one-book certificate at the pinned rev, after INT-FA-001. P3C:1650, GATE-FIDELITY-SAMPLE-01: at M2 the FC-1 run uses the double; the FC-1 FA leg runs at M3 and FC-4 at M4. P3C:1657, KILL-FA-LOOP: the FA-ACC-CONC leg moves to M3 at the pinned rev; a failure at M2 against the double is FC's own defect and never this kill. Register rows at P3C:2429–2432. The P7 side and the FX-MS-DAG-01 edge belong to the lead (see requests). |
| R2B-11 | FIXED | P3C:939, ADR-CO2-01: the origin is P2's `Co2Origin` (`fconc-core::units`). It has no `Unknown` variant; an unknown origin refuses 161. P3C:1019–1023: `Origin` is marked retired, not deleted, and its old mapping is recorded (Calcination → Process{RawCarbonate}, ElectricityIndirect → PurchasedElectricity). `SpeciesMass.origin` is now `Co2Origin`. |
| R2B-12 (P3C) | FIXED | P3C:1109–1124 (§24.7): each verb carries its milestone and backing module, `fconc-materials::carbon` (→ `fconc-carbon` at M2). The `sustain` verbs are M1/M2 and `capital stagegate`, `abatement` and `share` are M2. Refusals 143 and 159 raised at M1 carry `fix_cmd: null`. P3C:2018–2041 (§26.7): the company and option verbs are tagged M4, because P5A §31.4's `gen-verbs` rule now requires AdmittedProduction for answer verbs and `fconc-gym::company` is IV at M3. The `fconc-capital` and `fconc-gym::score` verbs are tagged M4. Until M4, 438, 774, 776 and 779 carry `fix_cmd: null` with hints. P3C:2049 (§26.8): the `next_actions` lists apply only from M4. |
| R2B-15 (P3C) | FIXED | P3C:250 and P3C:1452: `CashClass` is cited from P4 §27.9 (`fconc-core::econ`, where P4:436 defines it), not redefined. P3C:1016: `CarbonState` is cited from P2 §12 (`fconc-ledger`), not redefined. P3C:273: `MarketMode` stays owned here in `fconc-gym::fence`, which matches P4:199. P4's extra variant `ResearchMultiSeat` (sealer-internal, never promotes; 703) is merged into this one definition. |
| R2B-16 (P3C row) | FIXED | P3C:2280: `FCONC-REF-133 \| retired, never emitted: … is P3B's FCONC-REF-102 (reserved against reuse)`. Listing it in spine §S10 and App I is the lead's part. |
| R2B-21 (P3C) | FIXED, with one addition | `Instant` becomes `ConcreteTime` in `Reservation.interval` and `.expiry` and `Allocation.interval` (P3C:246–252), in `SourceDoc.fetched_at`, `StatusFact.recorded` and `binding_at`'s `t_record` (P3C:702–724), and in `ComparisonResult.at` (P3C:1047). Addition: `Duration` becomes P2's `Span` (ADR-UNIT-12) in `FaOutcome::Retryable.after` (P3C:1477) and `RealOption.lead_time` (P3C:1957). `BiTime` is still defined nowhere (see requests to P2). |
| R2C-04 (G09) | FIXED | P3C:404–422, GATE-FENCE-01. The ingest, join and detection rows are integrity rows and never end IE. The M3 false-alarm row is the only `ie_allowed` row, with n = 59 and a CP one-sided 95% bound; the record prints k, n and the bound. *Pass:* k = 0 (bound 4.95%), or a rerun on an enlarged registered set with bound ≤ 4.95%; k = 1 passes from n = 94. *Kill:* an observed rate above 10% (k ≥ 6) fires `ModelInvalid`. *IE verdict:* 1 ≤ k ≤ 5, with bounds from 7.79% to 17.0%. P3C:506, KILL-FENCE-1: the IE class is removed. Register rows at P3C:2213 and P3C:2222. |
| G01 (all 19 kills) | FIXED | See the audit table. |
| G08 (KILL-RMX-LEAK) | FIXED | P3B:1129: "tenant-conditional" becomes "data-conditional (… P7 data-conditional gates, IR-28 G08)". The register row at P3B:2303 matches. |

## G01 kill audit

| Kill | Part:line | Before (exit, class) | After |
|---|---|---|---|
| KILL-MAT-1 | P3B:520 | The residual exit was "the slice stays advisory" (not the default). `ModelInvalid`; a too-few-rows branch was "class `InsufficientEvidence`". | That branch is now an IE verdict (no kill): claims are refused and the fallback ships. Residual exit: default (§36.4); the fallback has no gate of its own; the slice stays advisory. Reentry unchanged. |
| KILL-RMX-LEAK | P3B:1129 | The residual exit was "monthly check reports continue". `NoMaterialBenefitAtPrecision`; the straddle branch was "class `InsufficientEvidence`". "Tenant-conditional". | The straddle branch is now an IE verdict (no kill). Residual exit: default, with GATE-RMX-RECON-01; the monthly reports are kept. "Data-conditional" (G08). Reentry unchanged. |
| KILL-PLACE-1 | P3B:1144 | No residual exit. The "LB excludes the benefit" trigger was inverted. `NoMaterialBenefitAtPrecision` or `EconomicallyDominated`; an underpowered run was "`InsufficientEvidence`". | Classes are read from the UB of the failing leg: `EconomicallyDominated`, `NoMaterialBenefitAtPrecision` or `BudgetExceeded`. Otherwise an IE verdict (no kill). Residual exit: default, with GATE-PLACE-01. Reentry is on the same `ClaimKey` ledger. |
| KILL-QUAL-1 | P3B:1867 | The residual exit was "adaptive QC and variance pricing continue". The kill fired with class `InsufficientEvidence` and quarantined selection claims. | The id is kept. It records an IE verdict and never fires. Selection claims are refused, and nothing is quarantined. Terminal record: the IE verdict. Reentry unchanged. |
| KILL-QUAL-SPEC | P3B:1877 | No residual exit. `ModelInvalid`; the straddle branch was "class `InsufficientEvidence`". | The straddle branch is now an IE verdict (no kill). Residual exit: default, with GATE-SPEC-01's refusal legs for the checklist. Reentry unchanged. |
| KILL-MATLAB-1 | P3B:1889 | No residual exit. The "interval excludes" trigger was inverted. `NoMaterialBenefitAtPrecision` or `EconomicallyDominated`; underpowered was "`InsufficientEvidence`". | Fires when both routes fail. Classes from the UBs: `EconomicallyDominated`, `NoMaterialBenefitAtPrecision` or `BudgetExceeded`. Otherwise an IE verdict. Residual exit: default, with FX-LAB-NEGEVID-01 and 872 (the discipline legs, not the failed comparison). Reentry is on the same `ClaimKey`. |
| KILL-PRE-KIN | P3B:2146 | No residual exit. `NoMaterialBenefitAtPrecision` on "interval excludes"; the straddle branch was "class `InsufficientEvidence`". | `NoMaterialBenefitAtPrecision` when UB < benefit. The straddle branch is now an IE verdict. Residual exit: default, with GATE-KIN-ADMIT-01 stage one and 855. Reentry unchanged. |
| KILL-FENCE-1 | P3C:506 | "Exit and reentry" was the reopen condition. `ModelInvalid`, or `InsufficientEvidence` when controls are few. | `ModelInvalid` only. 1–5 of 59 is the gate's IE verdict. Integrity: no claim that depends on the RRU survives a detection miss. Residual exit: default, with GATE-FENCE-01's ingest and join rows. Reentry: as before. |
| KILL-FENCE-2 | P3C:518 | "Exit and reentry". `PolicyIneligible`. | Residual exit: default; the Sim desk needs no new gate. Reentry: counsel ruling plus `ReleaseContract`. |
| KILL-FENCE-3 | P3C:526 | "Exit and reentry". `ImplementationDefect`. | Integrity: a disclosure breach, so no dependent aggregate survives, including those already released. Residual exit: default, with GATE-FENCE-01's ingest rows. Reentry: GATE-FENCE-04 on fresh sequences. |
| KILL-MKT-1 | P3C:535 | "Exit and reentry". `ModelInvalid` or `ImplementationDefect`. | Integrity on the clone-invariance branch (INV-MKT-2): no expected-demand figure from the broken fold survives. Residual exit: default, with GATE-MKT-03. Reentry unchanged. |
| KILL-MKT-2 | P3C:545 | "Exit and reentry". `ModelInvalid`. | Residual exit: default. Reentry unchanged; "underpowered … is not a kill" is kept. |
| KILL-REG-1 | P3C:819 | "Exit and reentry". `ModelInvalid`. | Residual exit: default, with GATE-REG-01 and GATE-REG-05 for the binding evaluation. Reentry: κ ≥ 0.6 on 30 fresh obligations. |
| KILL-CO2-1 | P3C:1187 | "Exit and reentry". `NoMaterialBenefitAtPrecision`. | Residual exit: default; the deterministic scenarios need no gate. Reentry unchanged; "rank correlation alone never fires" is kept. |
| KILL-FA-LOOP | P3C:1657 | "Exit and reentry". `ImplementationDefect` at M2, or `InsufficientEvidence` if V34 is unproven at M3. | `ImplementationDefect` at M3 at the pinned rev (G06). Integrity: no "booked" label or FA treatment claim on the failed rows survives (771). V34 unproven is an IE verdict (no kill). Residual exit: default, with GATE-BOOKS-KAT-01. Reentry unchanged. |
| KILL-BOOKS-1 | P3C:1671 | "Exit and reentry". `ModelInvalid`. | Residual exit: default; the class settles only by the fallback. Reentry unchanged. |
| KILL-CAP-1 | P3C:2105 | "Exit and reentry". `BudgetExceeded` or `ModelInvalid`. | Residual exit: default, with GATE-CAP-02 and GATE-CAP-03, which the descriptive desk's cards still need. Reentry unchanged. |
| KILL-CAP-2 | P3C:2113 | "Exit and reentry". `ImplementationDefect` or `ModelInvalid`. | Integrity on the `ImplementationDefect` branch (known answers within 10⁻⁴): no financed or optioned plan, card or PlanOfRecord built on the failed optimizer survives. Residual exit: default, with GATE-CAP-05. Reentry unchanged. |
| KILL-CAP-SHADOW | P3C:2124 | "Exit and reentry". `ModelInvalid`. | Residual exit: default; the binding identity needs no gate. Reentry unchanged. |

No kill in P3B or P3C now fires with `InsufficientEvidence`. Every residual exit is the §36.4 default, sometimes with
the fallback's own gates named; none is a pass rule or a negated trigger. Every reopen condition is labelled
Reentry.

## New ids registered

Before use, `rg` found each id only in P3B or P3C. `registers.py report` shows 0 collisions.
- `OPEN-PLACE-2` (P3B §19.17; table at P3B:1173, register at P3B:2313): the GATE-PLACE-02 benefits b_yd³ and b_$,
  registered before any pilot. Fail-closed default (ASSUMED): 0.5% of baseline usable yd³ and $0.10/yd³.
- `OPEN-QUAL-8` (P3B §20.15; table at P3B:1924, register at P3B:2392): the GATE-MATLAB-01 margins c_min, d_min and
  t_min. Default (ASSUMED): 10% of the grid plan's cost, and 7 d.
- `FCONC-REF-133` (P3C:2280): a retired, reserved row. It is never emitted.
- Types (DESIGN, not register ids):
  - new in `fconc-core::conduct`: `AnchorEvent`, `ReturnReason` and `ReturnDisposition`;
  - moved there: `TermSource`, `ClockAnchor` and `DischargeTerm`.

## Requests to the lead

1. **PLAN_SPINE §S8 row 1.** Add the `conduct` module to `fconc-core`: `TermSource`, `AnchorEvent`, `ClockAnchor`,
   `DischargeTerm`, `ReturnReason` and `ReturnDisposition` (G04). The spine has no `conduct` entry yet. P5A:596
   already lists it.
2. **Spine §S10 and App I.** List 133 among the retired, reserved codes. Its row is now P3C:2280.
3. **P7 (G06).**
   - GATE-TP-01 is M2 for the pack-invariance part (FA leg on the scripted double) and M3 for the FA-certificate
     clause.
   - The FC-1 FA leg of GATE-FIDELITY-SAMPLE-01 moves to M3 (P7:109).
   - KILL-FA-LOOP's FA-ACC-CONC leg moves from the M2 kill list (P7:120–122) to M3 (P7:143–145).
   - BD-044 (P7:260) and FX-MS-DAG-01 (P7:305) gain the edge from those M3 legs to INT-FA-001 (M3).
4. **P7:39 (G08).** "tenant-conditional" becomes "data-conditional". KILL-RMX-LEAK now cites "P7 data-conditional
   gates".
5. **KILL-QUAL-1 in the P7 M1 kill list, P01 §5.4 and GATE-KILL-COHERENCE-01.** KILL-QUAL-1 now records an IE verdict
   and never fires (G01(c)). Run it as an IE terminal record, not as a fired kill.
6. **App H, `registries/gates.toml`.**
   - Set `ie_allowed = true` for GATE-PLACE-02, for GATE-MATLAB-01's comparison legs only, and for GATE-FENCE-01's
     M3 false-alarm row only.
   - The MATLAB discipline legs and the Fence ingest, join and detection rows are integrity rows and stay
     `ie_allowed = false`.
7. **G02.2 list.** G09 makes GATE-FENCE-01's false-alarm row IE-capable, but G02.2 does not list it. Its registered
   design is a fixed bar: n = 59 with a CP one-sided 95% bound ≤ 4.95%. It has no margin-and-power design.
   - Confirm that this satisfies G02, or give the power rule.
   - Context: P(k = 1 | p = 1%) = 0.329, so about a third of clean detectors at a 1% true rate get an IE verdict.
     The way out is the enlarged registered rerun (k = 1 passes from n = 94).

## Requests to other parts

- **P2**
  - P2:1675's comment "the same variants as P3C §24.4's CarbonState" is out of date, because P3C now cites P2's
    `CarbonState` (P3C:1016) instead of defining one.
  - `RejectReason` (P2:793, `LoadEvent::Rejected`) is defined nowhere. Define it. If you want it in
    `fconc-core::conduct` beside `ReturnReason`, say so and P3B will host it.
  - `BiTime` is defined nowhere: P2:1814 and P3C:229, 1486, 1488, 1969. Define it once in P2 §12, in R2B-21's
    pattern: `ConcreteTime` valid and record times. P3C will cite it.
- **P3A (R2B-11).** P3A:429 and P3A:527–528 still define and use `CarbonOrigin`. P3C now names P2's `Co2Origin`,
  described as "P2's variants plus P3A's weighted Mixed" (P3C:1019–1021). Please replace `CarbonOrigin` with
  `Co2Origin` so that the description holds.
- **P5A (R2B-12)**
  - In the §31.4 atlas and maturity table, name the `fconc-materials::carbon` module. It must be AP from M1, because
    the M1 `sustain` verbs are generated from it, and it splits into `fconc-carbon` at M2.
  - Name `fconc-gym::score` as the backing module of `fconc score explain --constraints` (M4).
  - P5A:636–637's `gen-verbs` example (company answer verbs at M4) already matches P3C §26.7, so no change is
    needed there.
- **P4.** None. P4:199 cites P3C's `MarketMode`, and P4:248–249 places `DischargeTerm` in `fconc-core::conduct`.

## Checks

From the repo root:

```
python3 -I planning/tools/integrate/assemble.py --out /Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-concrete/17817593-6063-4605-b28f-cb6731c9abcf/scratchpad/r2fix_P3B_P3C/plan.md --stats
  -> .../r2fix_P3B_P3C/plan.md 16929 lines 1557598 bytes
python3 -I planning/tools/integrate/xref.py .../r2fix_P3B_P3C/plan.md
  -> undefined ids: 54
  -> undefined FCONC-REF codes: 0
  -> dangling § refs: 7
  -> prose lines > 118 cols: 0 (first: [])
python3 -I planning/tools/integrate/registers.py report
  -> rows 2002 unique 2002 ...; cross-part collisions: 0
awk width check on P3B.md and P3C.md (prose lines > 118, excluding table and register rows) -> none
```

- **Undefined ids.** None of the 54 undefined ids was introduced by this fix.
  - The ones that occur in P3B or P3C are provenance references to the upstream source documents, such as
    "adopts KILL-B6-3", OPEN-B6-*, GATE-B6-* and OPEN-B7-9. They are unchanged and were already present.
  - Compared with the first run, the two ids that are new (ADR-GUARD-07 and KILL-TWIN-COUNTY) are in P2 and P5B.
- **Dangling § refs.** All 7 were present before this fix, with the same set as the first run. They are
  citations of external sources, such as B4 §6.3 and §6.4 and 49 CFR §395.1, which the tool reads as plan
  sections. This fix added none.

## Round 2b

These are the requests from the other fixers addressed to P3B or P3C, plus the lead's decisions D1–D7. I checked
each against the current text first. Line numbers are those of the parts after this round.

| Request | Verdict | Change (part:line) |
|---|---|---|
| D6 and P2: define `RejectReason` in `fconc-core::conduct` | FIXED | P3B:961–967. `RejectReason` has six variants: FreshPropertyOutOfSpec { property, sample }, PastTerm (102), UnauthorizedWater (107), WrongMix { delivered }, TicketDeficient, and Uncoded { evidence }. All are struct or unit variants (G05). `FreshProperty` is new beside it. P3B:565–567 (§19.1) lists `RejectReason` among the conduct types. P3C:239: P3C's `LoadDisposition` now has a definition, with `Rejected { reason: RejectReason }`. Before this round it existed only as a comment. |
| P2: `LotRef` | FIXED (D6) | D6 makes it P2's `LotId` (P2:768), not a P3B type. P3B:402: `WaterLedger.free_agg` now uses `LotId`. |
| P2: `LoadEvent` cites the conduct types | ALREADY DONE | P3B §19.12 defines all of them. P2:794–795 cites them. |
| P4: `CertScope` comes from `fconc-core::receipt` | ALREADY DONE | Neither P3B nor P3C names `CertScope` (checked with `rg`), so no change was needed. |
| P4: P4 cites `ReturnDisposition` | ALREADY DONE | It is defined at P3B §19.12. |
| P4: cite P4's `CashClass` and drop the `fconc-ledger::journal` copy | ALREADY DONE | Done in round 2. P3C:1460 cites P4 §27.9 inside the `fconc-ledger::journal` block, P3C:253 is the citation in `ReservationTerms`, and no `enum CashClass` remains in P3C. |
| P4: `MarketMode` is defined only in P3C §22.4 | ALREADY DONE | P3C:276 is the only definition. P4:199 cites it. |
| P2: no runtime mapping of `Calcination` or `ElectricityIndirect` | FIXED | P3C:1026–1029. The retirement note is now marked "History only" and states that no code, decoder or export maps the retired names. 161 refuses an unknown origin. No other P3C text names them. |
| P2: any remaining `Instant` | ALREADY DONE | Done in round 2. `rg` finds no `Instant`, `Timestamp` or `Duration` in P3B or P3C. |
| D6 and P2: cite P2's `BiTime` | FIXED | P3C:230 cites P2 §12.4 (`fconc-core::time`, { valid, recorded } in `ConcreteTime`). Its other uses carry `/* P2 §12.4 */` (P3C:1494, 1977); the remaining use (P3C:1496) is in the same block. |
| P5A_P5B: tag verbs; give 438 and 774 `fix_cmd: null` until M4; name the M2 backing module for `capital stagegate\|share` | ALREADY DONE | Done in round 2. P3C §24.7 names `fconc-materials::carbon` (→ `fconc-carbon` at M2) as the backing module. P3C §26.7 has the company verbs at M4, with null fixes for 438, 774, 776 and 779. |
| D4: fixed-bar design; print the IE rate; rerun level 1 − α_i; n for k = 1 at α₂ | FIXED, with a corrected figure | P3C:417–424. The design is n = 59, a bar of ≤ 4.95%, and a CP bound at 1 − α_i on the `ClaimKey` ledger, with α₁ = 0.05 and α₂ = 0.0167. A rerun passes at 98.33% from n = 81 when k = 0 and from n = 120 when k = 1. Before this round the text said n = 94, a value computed at 95%. **The IE rate at a 1% true rate is 0.45, not 0.33.** It is P(1 ≤ k ≤ 5 \| n = 59, p = 0.01) = 0.447, and 0.33 is P(k = 1) alone, which my round-2 request misstated as "about a third". The design prints both figures. Register row: P3C:2221. |
| D1: rerun α uses α_i = 2α₁/[i(i+1)] | FIXED | P3B:1118–1119 (GATE-PLACE-02: α₁ = 0.025, α₂ = 0.0083, total 0.05). P3B:1864 (GATE-MATLAB-01: α₁ = 0.025, total 0.05). P3C:418–420 (FENCE). The values are unchanged, so the planning factors 17.16 and n = 108 still hold. |
| D2: no "fresh α" | ALREADY DONE | `rg` finds no "fresh α" in P3B or P3C. |
| D3: an IE verdict never removes modelling content | FIXED | P3C:559: KILL-MKT-2's underpowered study keeps its member scored and quarantines nothing. Every other IE verdict in P3B and P3C ships a fallback that is not a modelling simplification and quarantines nothing. KILL-CO2-1 has no IE branch: if it does not fire, the hazard processes stay. |
| D5: too few units records `NotRun{too_few_units}` | FIXED | P3B:524–527. The "too few separating rows" branch of KILL-MAT-1 was an IE verdict with no registered power. It now records `NotRun{too_few_units}`: the members stay scored, the claims stay advisory, a separating measurement is requested, and nothing is quarantined. |
| D7 | Not applicable | GATE-FCST-SIZE-01 is not in P3B or P3C. |

**Request to the lead (D4).** The IE rate in D4 should read 0.45: P(1 ≤ k ≤ 5) at a 1% true rate. The figure 0.33
covers k = 1 alone and came from my round-2 wording. P3C now prints both.

**Checks (round 2b).**

```
python3 -I planning/tools/integrate/assemble.py --out .../r2fix_P3B_P3C/plan.md --stats
  -> 17342 lines 1607924 bytes
python3 -I planning/tools/integrate/xref.py .../r2fix_P3B_P3C/plan.md
  -> undefined ids: 49
  -> undefined FCONC-REF codes: 0
  -> dangling § refs: 7
  -> prose lines > 118 cols: 0
python3 -I planning/tools/integrate/registers.py report
  -> cross-part collisions: 0
```

The undefined ids that occur in P3B or P3C are the existing provenance references (OPEN-B6-*, GATE-B6-*, KILL-B6-*,
OPEN-B7-9, PX-CON …). None is new. The CP figures come from `python3 -I` in scratch: α₂ = 2·0.05/6; n is the
smallest value whose bound at 1 − α₂ is ≤ 1 − 0.05^(1/59) = 4.9508%.

## Round 2c

These are the verifier residuals from VERIFY_R2_1 and VERIFY_R2_2, applied with the lead's type homes. I checked each
against the current text first. Line numbers are those of the parts after this round.

| Item | Verdict | Change (part:line) |
|---|---|---|
| 1. V1-03: `Reason` collision | FIXED, wider than cited | The defect was wider than P3C:727. P2's envelope `Reason` also captured seven bare `Reason` uses: `Component` and `SignPattern` (P3C:281–283), `Tri` (P3C:742), `Enforcement` (P3C:745), `EvidenceState` (P3C:747), `Admission::NotComputable` (P3C:1073) and `Tail` (P3C:2000). All now use `IndeterminateReason`, defined once in `fconc-core::status` (P3C:707–722). It is closed, with 11 unit variants: MissingFacts, ConflictingSources, StayScopeUnverified, ClassReview, SubstituteData, Edition, Classification, IntervalStraddles, ReferenceNotComputed, InputsIncomparable and FewTailDraws. Every reason the prose already uses maps to one of them: `{missing_facts}`, `{class_review}`, `{substitute_data}`, `(FewTailDraws)`, and P3B's `{edition}` and `{classification}`. No register row is needed, because it is a type, not a format or register id. |
| 2a. V1-05: `Date` becomes `CivilDate` | FIXED | All 22 type uses of `Date` in P3C are now P2's `CivilDate` (§22.4, §23.4, §24.4 and §25.4). P3C:230–231 cites P2 §12.4 (`fconc-core::time`). `rg '\bDate\b'` now matches only that citation comment. No P3B text used `Date`. |
| 2b. std `Duration` | ALREADY DONE | Done in round 2 (`Duration` became `Span`). `rg` finds no `Duration` in P3B or P3C. |
| 3. V1-01 and V1-07: FA types move to `fconc-wire::fa_intent` | FIXED | P3C:1503–1512. The definitions of `FaFailureKind` and `FaOutcome` are replaced by a citation of `fconc-wire::fa_intent` (P5A §35), marked "Moved (IR-28 G04; V1-01)". The comment keeps the old shapes as history and records both rulings. First, `IdemKey` is the one key type, held by the enclosing journal row or `fa{}` block, so `FaOutcome::Unknown` carries no key. Second, `fa_code` is `FaCode`, a newtype over `String`, everywhere, including `LawRefusal`. `FaReceiptRef`, `SlotKey` and `IdemKey` were never defined in P3C, only used. The journal types that are not among these five stay: `FidelityStatus`, `PhysRef`, `FinRef` and the rest. The ledger→wire edge they use is lawful. P3C has no other `fa_code` or `Unknown { key }` use. |
| 4. V2-04: b_$ units | FIXED | P3B:1184 (table) and P3B:2328 (register). The default is now b_$ = $0.10/yd³ × V̄, where V̄ is the baseline's delivered yd³ per cluster in the cell family, fixed from the pilot at registration. b_yd³ is 0.5% of the baseline's usable yd³ per cluster. |
| 5. IE audit (G02; P6 §36.2 rule 8) | FIXED | **(a) The gate's IE.** KILL-PLACE-1 (P3B:1158–1162) and KILL-MATLAB-1 (P3B:1908–1912) now say that their IE is GATE-PLACE-02's verdict, or GATE-MATLAB-01's on its comparison legs. Both gates carry an FMT-POWER-1 register under the D1 schedule (P3B:1116, 1863). The FENCE false-alarm row's IE is GATE-FENCE-01's, with an FMT-POWER-1 fixed-bar design (P3C:418–423); KILL-FENCE-1 already says that 1–5 of 59 is the gate's verdict. All three gates are already on App H's `ie_allowed` list (APP_H:45–47). **(b) Kill-only records.** These are labelled "IE record only (`ie_only`; IR-28 G01, P6 §36.2 rule 8)" in the text, and their register rows say "IE record only (ie_only)": KILL-RMX-LEAK (P3B:1143, row 2318), KILL-QUAL-1 (P3B:1881, row 2395; its "Nothing else is quarantined" becomes "Nothing is quarantined"), KILL-QUAL-SPEC (P3B:1893, row 2396), KILL-PRE-KIN (P3B:2166, row 2450) and KILL-FA-LOOP's V34 leg (P3C:1697, row 2468). Each text says that no gate's result is inconclusive there. **Neither.** KILL-MKT-2 has no IE branch: GATE-MKT-05's closures are known-answer. Its "underpowered commercial study" sentence was not about this kill's trigger, so it now sits under "No IE branch" (P3C:561–563). KILL-MAT-1's branch is `NotRun{too_few_units}` (D5), and its register row now says so (P3B:2243). The other P3B and P3C kills have no IE branch. |

**For the lead.**
- `ie_allowed`: no new gates. GATE-PLACE-02, GATE-MATLAB-01's comparison legs and GATE-FENCE-01's M3 false-alarm row
  are already listed in App H.
- `ie_only` in `kills.toml`: KILL-RMX-LEAK, KILL-QUAL-1, KILL-QUAL-SPEC, KILL-PRE-KIN and KILL-FA-LOOP (the V34 leg).

**Checks (round 2c).**

```
python3 -I planning/tools/integrate/assemble.py --out .../r2fix_P3B_P3C/plan.md --stats
  -> 17649 lines 1648953 bytes
python3 -I planning/tools/integrate/xref.py .../r2fix_P3B_P3C/plan.md
  -> undefined ids: 49
  -> undefined FCONC-REF codes: 0
  -> dangling § refs: 7
  -> prose lines > 118 cols: 0
python3 -I planning/tools/integrate/registers.py report
  -> cross-part collisions: 0
```

The undefined ids that occur in P3B or P3C are the same existing provenance references as in round 2b. None is new.
`CivilDate`, `FaCode` and the `fa_intent` names are P2's and P5A's. They are types, not register ids, so xref does not
check them.
