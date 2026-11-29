# FE2: fresh-eyes review of P2 (§7–§12) and P3A (§13–§17)

Scope: `planning/plan_parts/P2.md` and `planning/plan_parts/P3A.md`, read in full against P01 §0.6 IR-01…IR-26 and
`planning/PLAN_SPINE.md`. Where another part misstates an id these parts own, the finding is filed at that part's
line. All arithmetic was re-run with `python3 -I`; inputs are shown. 20 findings: 4 high, 10 medium, 6 low.

---

## FE2-01 · high · P2.md:1119 (also P2.md:968, P2.md:1776, P5B.md:467)

> "Before any counted resolution it commits: the covariance-aware test (ADR-FCST-04), α_i, … a futility and
> equivalence bound δ_min" (GATE-DATA-RHO-01, M0 Month 3)
>
> "committed at GATE-DATA-RHO-01 before any resolution" (ADR-FCST-05)

**What is wrong.** The efficacy test, α_i and δ_min are committed at Month 3, but witnessed, counted resolutions
start in about Month 1. That breaks IR-07 and the plan's own ADR-FCST-06.

- IR-07 (P01:143) says a lane "registers exactly one efficacy test before its data exist".
- ADR-FCST-06 (P2:971) says the design is "fixed at registration".
- The Day-1 tape registers forecasts from Week 1 (GATE-FCST-01, P2:1115, 0 late).
- RL-CON-03 resolves monthly at T − 2 d (P2:1055), and RL-CON-01/02 resolve at M + 45 d.
- `Counted` (P2:1024) has only `Counted | HindcastOnly | ExploratoryRevised | Late | Unwitnessed`. No variant covers
  "resolved before the test was committed", so those early resolutions are `Counted`.

As written, ADR-FCST-05's "before any resolution" cannot be met. GATE-DATA-RHO-01's "before any counted resolution"
is met only if Month-1–3 resolutions are silently dropped. In either reading the test is chosen after outcomes exist.

**Evidence.** The timeline is P2:1055 and 1067–1071 (the Day-1 mechanics and FMT-PRELEDGER-1 rows) against P2:1116
(Month 3).

**Fix.** Choose one:
- Fix `TestSpec`, `TestFamily`, α_i and δ_min in each lane's Day-1 registration, and keep only the covariance
  scenarios, n_req and the planning label at GATE-DATA-RHO-01. The plan already says these cannot change the
  efficacy test.
- Or add `Counted::PreCommit` and state that resolutions before the Month-3 commit are excluded from the
  confirmatory count.

Then align ADR-FCST-05, the register row at P2:1776 and P5B:467.

## FE2-02 · high · P2.md:797–798, P2.md:850–851

> "Aging alone never raises a score." / "FX-ID-CONF-01: … aging every item never raises a score (10⁵ random evidence
> sets)"

**What is wrong.** Under the §9.6 formula, aging contradicting items raises the score. So the property is false, and
the M0 gate's property test fails on any evidence set that contains a contradiction.

- §9.6 decays every item by exp(−age/τ) and computes score = c_for·(1 − c_against).
- A geo/name contradiction decays at τ = 10 y, while id-key support does not decay.
- Aging alone therefore clears `Conflicted` with no human review. That breaks INV-ID-4 (P2:828, "merges are human
  acts") and §9.6's own "waits for review".

**Evidence** (`python3 -I`, §9.6 weights). Supporting MSHA id: w 0.6, s 1.0, no decay. Contradicting MSHA coordinate
3 km away naming another site: w 0.6, s 0.7, τ 10 y.

| Age | c_against | Score | Conflicted? |
|---|---|---|---|
| 0 y | 0.42 | 0.3480 | yes |
| 5 y | 0.2547 | 0.4472 | no |
| 10 y | 0.1545 | 0.5073 | no |
| 20 y | 0.0568 | 0.5659 | no |

The §9.6 four-cluster example ages from 0.5545 (`Conflicted`) to 0.7890 at 10 y, with c_against falling to 0.1545,
below θ_conflict 0.40.

**Fix.**
- Contradicting items do not decay. c_against holds until a human disposition supersedes it.
- `Conflicted` stays set until a reviewer records a disposition.
- Add FX-ID-CONF-06: the 0.42 example aged 10 y stays `Conflicted` with a score ≤ 0.5545.

## FE2-03 · high · P2.md:1149–1152 (FX-CAL-STRATA-01, GATE-CAL-01, M1)

> "300 warm with 260 covered and 100 cold with 60 covered … the verdict is `Miscalibrated{cold}`; with only 10 cold
> cases (6 covered, interval 0.304–0.850) it is `InsufficientEvidence{cold}`"

**What is wrong.** Under ADR-FCST-07's own rule (P2:987–989), the warm stratum is Miscalibrated as well, because its
interval also excludes the nominal level. Both expected verdicts are therefore wrong. The rule says:
- `Calibrated` needs every stratum's interval to contain the nominal level.
- `Miscalibrated` needs an interval that excludes it.

**Evidence** (`python3 -I`, exact Clopper–Pearson at 90%).

| Stratum | Covered | CP90 interval | Against 0.80 |
|---|---|---|---|
| Warm | 260/300 | 0.8300–0.8978 | excludes it (over-coverage) |
| Cold | 60/100 | 0.5130–0.6825 | excludes it |
| Cold, small variant | 6/10 | 0.3035–0.8500 | contains it |
| Marginal | 320/400 | 0.7642–0.8324 | contains it |

A correct implementation returns `Miscalibrated{warm, cold}` for the main case. For the 10-case variant it returns
`Miscalibrated{warm}` overall, with cold `InsufficientEvidence`. The fixture as written forces a one-sided,
under-coverage-only check.

**Fix.** Choose one:
- Set the expected verdicts to `Miscalibrated{strata: [warm, cold]}` and, for the variant, `Miscalibrated{[warm]}`
  overall with cold `InsufficientEvidence`.
- Or change the warm counts so the warm interval contains 0.80, and recompute the marginal.

## FE2-04 · high · P3A.md:462–467

> "P3C's `Origin` has no raw-organic value yet, so `RawOrganic` exports as `Unknown` with its evidence" / "P3C's
> `Co2Method` has no value for a Sim-truth ledger flow yet. Until it does, such flows export inside Sim only"

**What is wrong.** Both statements are stale, and following the first one refuses.
- P3C §24.4 now has `Origin::RawOrganic` and `Co2Method::PhysicalLedger { ledger }` (P3C:983–991). IR-26 L7 settled
  this.
- `SpeciesMass.origin` must equal `basis.origin`, or P2's 161 fires (P3C:987).
- `basis.origin` for TOC carbon is P2's `Process{RawOrganic}` (P2:577–578).
- So exporting it as `Unknown` refuses 161 on every kiln with a raw-organic term. That blocks the
  GATE-KILN-SPECIES-01 export check (P3A:472).

The generated plan still carries this text, so regenerate it after the fix.

**Fix.** Map `RawOrganic → Origin::RawOrganic` and Sim-truth flows to `Co2Method::PhysicalLedger{ledger}`, and delete
both "yet" sentences.

## FE2-05 · medium · P3A.md:526 (and P2.md:1563)

> P3A: `pub enum BalanceKind { Element(Element), Species(Species), Energy, QuantityReconciliation, BalancedJournalEntry }`
>
> P2: `pub enum CarbonState { Feed, Clinker, Gas, Captured, Stored, Product }  // P3C ElementalCarbon (ADR-CO2-01)`

**What is wrong.** There are two incompatible definitions of a type that P2 §12.5 owns.
- P2:1561–1562 defines `Element{element}`, `Species{species, extents}`, `Energy{basis: HeatingValueBasis}`,
  `JournalEntry` and `Quantization`.
- P3A drops `extents`, `basis` and `Quantization`, and renames `JournalEntry` to `BalancedJournalEntry`.
- `ConsDelta.kind` (P2:1564) serializes this enum, so the two spellings cannot round-trip.

Separately, P2's `CarbonState::Product` has no `stream`. P3C:981 has `Product { stream: StreamId }`, and P3A:470
requires the stream to be named. Yet P2 claims to mirror P3C.

**Fix.**
- Delete P3A's `BalanceKind` and cite P2 §12.5.
- In P2, change `Product` to `Product { stream: StreamId }`, or replace P2's enum with a reference to P3C's type.

## FE2-06 · medium · P2.md:1310–1321 (FX-ENV-EPI-01, GATE-REF-01, M0); also P4.md:1719–1723

> "The generated `epistemic` fragment below decodes" … `"uu":{"components":[{"kind":"FlipMargin"}],"combine":"NotCombinable"}`

**What is wrong.** The must-decode fixture does not decode against the type defined 40 lines above it.
- `Epistemic` (P2:1276–1281) has non-optional `states`, `calibration: CalibrationFlag`, `families`, `absence` and
  `determinations`. The fragment has none of them.
- `UuComponent::FlipMargin { flips_if: FlipSpec }` (P2:177) requires `flips_if`, which the fragment omits.
- ADR-GUARD-06 says examples are generated from the types and that strict decoding is the point, so this fixture
  either fails GATE-REF-01 or forces lax decoding.
- P4's §29.5 example has the same gaps.

**Fix.** Regenerate the fragment from the struct. Add `"states":[]`, `"calibration":{"NotAssessed":null}` (or the
registered spelling), `"families":[]`, `"absence":[]`, `"determinations":[]` and a `flips_if` value. Alternatively,
declare explicit defaults on those fields in the struct.

## FE2-07 · medium · P3A.md:1499

> "… network{path[], binding_node}}`, and `flags.source_qualification_claim: false`."

**What is wrong.** This places a no-claim flag in a top-level `flags` object.
- ADR-GUARD-06 (P2:1255) says "The eight flags live only at `epistemic.no_claim`; there is no top-level `flags`
  object".
- INV-ENV-2 (P2:1303) says the same.
- FX-ENV-EPI-01 (P2:1311) lists a top-level `"flags"` object as a must-fail variant.

**Fix.** Write `epistemic.no_claim.source_qualification_claim: false`, or drop the clause, since `NoClaimFlags`
always writes all eight.

## FE2-08 · medium · P3A.md:1512–1520 (GATE-SCM-01, M2)

> "Pass when the 90% interval covers ≥ 18 of 20 held-out plant-years; P(pass) = 0.924 if coverage is truly 95% and
> 0.206 if it is 80% … Dispositions follow IR-19's `CalibrationReport`"

**What is wrong.**
- The operating characteristic is not quoted at the nominal level. A correctly calibrated 90% interval passes only
  67.7% of the time.
- The pass rule disagrees with the `CalibrationReport` mapping it cites. ADR-FCST-07's rule (P2:987–989) calls 16/20
  and 17/20 `Calibrated`, because CP90 contains 0.90, but the gate fails them, and no disposition is given for that
  case.
- 0.92452 rounds to 0.925, not 0.924.

**Evidence** (`python3 -I`, binomial and exact CP90 at n = 20).

| Truth | P(≥ 18/20) |
|---|---|
| 0.95 | 0.92452 |
| 0.90 | 0.67693 |
| 0.80 | 0.20608 |

| Covered | CP90 interval | Verdict under ADR-FCST-07 |
|---|---|---|
| 15/20 | 0.5444–0.8959 | Miscalibrated (excludes 0.90) |
| 16/20 | 0.5990–0.9286 | Calibrated (contains 0.90) |
| 17/20 | 0.6563–0.9578 | Calibrated |
| 20/20 | 0.8609–1 | Calibrated |

**Fix.** Choose one:
- Take the pass rule from the `CalibrationReport`: Calibrated passes, Miscalibrated is `ModelInvalid`, and fewer than
  20 is `InsufficientEvidence`.
- Or keep ≥ 18/20 as a stricter TARGET, state P(pass | 0.90) = 0.677 and the disposition for 16–17/20, and print
  0.925.

## FE2-09 · medium · P2.md:1617–1618 and P2.md:2047 (FX-CONS-CALC-01); P3A.md:619 (FX-KILN-CALC-01)

> "carbon is 120.007 kg before and after"

**What is wrong.** This known answer is computed on a second atomic-weight table, which contradicts IR-22's single
registry. P3A:443–444 and P5A:942–944 pin "the formula registry's one atomic-weight table": CaO 56.0774 and CO₂
44.0095, that is C 12.0107, O 15.9994 and Ca 40.078. The 120.007 kg figure comes from `gpr/scripts/P2/nums.py:241`,
which uses C 12.011 and O 15.999. Ledger quanta are exact, so an implementation on the registered table fails this
fixture, and FX-KILN-CALC-01 inherits it ("on the molar masses of P2 FX-CONS-CALC-01").

**Evidence** (`python3 -I`).

| Table | CaCO₃ | C per 1,000 kg CaCO₃ | CO₂/CaO |
|---|---|---|---|
| Registry: 40.078 / 12.0107 / 15.9994 | 100.0869 | 120.0027 kg | 0.784799 |
| nums.py: 40.078 / 12.011 / 15.999 | 100.0860 | 120.0068 kg | 0.784796 |

CaO 560.29 kg and CO₂ 439.71 kg agree under both tables.

**Fix.** Print 120.003 kg (and CO₂/CaO 0.784799), and switch nums.py to the registry table.

## FE2-10 · medium · P3A.md:902–903, P3A.md:892

> `results: Vec<(SpecPin, Verdict)>` / `status: ClaimStatus /* Supported | Unpinned | Failing | NoEvidence */`

**What is wrong.**
- `Verdict` is defined nowhere in P3A or P2.
- `enum Verdict { Compliant, .. }` is GATE-STACK-01's planted must-fail case (P2:1406).
- ADR-GUARD-02 (P2:1232) says that "A check reports `CheckOutcome {Pass, Fail(reason), Indeterminate(missing)}` with
  its `check_id`", and that no status field may assert compliance as FC's own act. A per-pin standard check is
  exactly such a check.
- `ClaimStatus::Supported` / `Failing` on a standard designation reads as a software compliance status.

**Fix.**
- Make it `results: Vec<(SpecPin, ModelAssessment)>`, which carries `CheckOutcome` and `check_id`.
- Make `ClaimStatus` an evidence-state enum, for example `EvidenceComplete | Unpinned | CheckFailed{check_id} |
  NoEvidence`, rendered as check outcomes.

## FE2-11 · medium · P3A.md:1555

> "KILL-IW11-LANES (P5B) applies to `RL-CON-ASH-01`: n_eff < 30 at 12 months drops the lane, as P5B revises it under
> IR-19 and IR-21."

**What is wrong.** This misstates the kill it cites. P5B:511–515 and the P5B:532 disposition row say a lane with
n_eff < 30 "becomes `DescriptiveOnly` with `InsufficientEvidence`". It is "dropped from skill claims only when a
registered equivalence/futility bound shows skill … below its material threshold", and "Its cost-capped capture
continues as an event tape". P3A's "drops the lane" is the pre-IR-21 behaviour.

**Fix.** Write: "…n_eff < 30 at 12 months makes the lane `DescriptiveOnly{InsufficientEvidence}`. Skill claims are
dropped only on its registered futility bound (`NoMaterialBenefitAtPrecision`), and capture continues (P5B)."

## FE2-12 · medium · P5B.md:1097–1100 (misuses P2's `CalibrationReport`)

> "The 90%-interval coverage verdict is P2's `CalibrationReport` on a cluster-adjusted `n_eff`. `Calibrated` needs
> the two-sided 90% Clopper–Pearson interval of observed coverage inside `[0.80, 0.98]`. At an observed 0.90 that
> takes `n_eff ≥ 50`"

**What is wrong.** This contradicts P2 in two ways.
- It uses n_eff as the binomial sample unit of an interval guarantee. That is refusal 246, NeffAsSampleUnit
  (P2:1910), and IR-19 says n_eff is planning only.
- It substitutes an inside-band rule for ADR-FCST-07's "interval contains the nominal level" (P2:987–988).

P5B:830's `EmpiricalCalibration::InsufficientEvidence { n_eff: u32 }` carries the same unit. The figures themselves
are correct: 45/50 gives 0.8012–0.9598 and 36/40 gives 0.7856–0.9651.

**Fix.** Choose one:
- Compute coverage on the independent unit that the cluster design names (companies or plant clusters), with
  cluster-robust or exact-cluster intervals, and use ADR-FCST-07's verdict rule.
- Or register `[0.80, 0.98]` as a stricter gate-level TARGET on top of the P2 verdict.

Rename the field to the count of independent units.

## FE2-13 · medium · P7_lead.md:52–67 (M1 exit table) vs P2.md:1595, 1614, 1951, 1954, 1733

**What is wrong.** P2's register rows stage two gates into M1, but P7's M1 exit table lists neither M1 part:
- GATE-CONS-01 is "(M0 … ; M1 with P3A §14 and P3B §18 kernels)".
- GATE-LEDGER-01 is "(M0; projection service M1)".

P7 places both only at M0 (P7:36). P7:17–18 even notes "The fsqlite projection service is M1". P2's own §12.7
(P2:1732–1733) puts IndependentVerifier at M1 for "GATE-CONS-01 (kernels)" and the fsqlite projection. As a result
the M1 parts of both gates are exit gates nowhere.

**Fix.** Add "GATE-CONS-01 (kernels), GATE-LEDGER-01 (fsqlite projection)" to P7 §41.2's epistemic row, and mark the
M0 entries "(types; in-memory rebuild)".

## FE2-14 · medium · P7_lead.md:49 vs P2.md:1631–1632

> "Kills tested at M0: … KILL-UNIT-1 and KILL-CONS-1."
>
> P2: "Trigger: the 90% lower confidence bound of CI-10 noise exceeds 1% of monthly cement usage on a tenant's data"

**What is wrong.** KILL-CONS-1 can only be tested on tenant data, and P2 gives it no fixture.
- Its trigger is defined on tenant data.
- Tenant Shadow opens at M2 (IR-11, P01:147), and IR-11 says tenant-conditional gates are not milestone exits.
- Unlike KILL-FCST-1 (FX-KILL-FCST-01, P2:1180), P2 defines no planted fixture for KILL-CONS-1's mechanism.

So an M0 "test" of this kill has no defined input.

**Fix.** Add FX-KILL-CONS-01: a Sim reconciliation with planted CI-10 noise whose LCB is above and below 1% yields
`InsufficientEvidence` and the stated quarantine scope. Test that fixture at M0, and record the tenant evaluation as
`NotRun{no_tenant}` until an export exists.

## FE2-15 · low · P2.md:1729, P2.md:1734 vs P01_lead.md:443

> "| IdentityEvidence (IR-20) | M0: GATE-ID-CONF-01 | M1 | M2: GATE-ID-CAL-01, GATE-ID-ER-01 |" /
> "| Genealogy core (CAP-GENEALOGY) | M1: GATE-GEN-01 (physical) | M2 | M3: GATE-GEN-01 (financial) |"

**What is wrong.**
- **Genealogy.** P01 §5.4's CAP-GENEALOGY row gives "ToyFixture M1 (physical) · IndependentVerifier M3 (financial)".
  P2 gives IndependentVerifier M2 and AdmittedProduction M3, so the milestones differ.
- **IdentityEvidence.** P2 lists GATE-ID-ER-01 as the M2 AdmittedProduction evidence for the public IdentityEvidence
  contract. But §9.6 (P2:821) says tenant alias fixtures "calibrate the tenant population only, never this one". The
  gate is also tenant-conditional (P7:22; IR-11).

**Fix.**
- Align the genealogy cell with P01 (IndependentVerifier M3 financial), or change P01.
- Drop GATE-ID-ER-01 from the IdentityEvidence row, or mark it "tenant population; `NotRun{no_tenant}` is not an
  exit".

## FE2-16 · low · P2.md:1171 (KILL-FCST-1); P5B.md:494 and P5B.md:530 copy it

> "`NoMaterialBenefitAtPrecision`: the interval excludes δ_min (the registered equivalence or futility bound)."

**What is wrong.** "Excludes" has no direction. An interval lying wholly above δ_min also excludes it, and that is
material skill, not no-benefit. An implementer coding the literal text classifies a skilled lane as
`NoMaterialBenefitAtPrecision`.

**Fix.** Write "the interval lies entirely below δ_min", and make the same change at P5B:494 and in P5B:530's
`KILL-FCST-1` row.

## FE2-17 · low · P3A.md:1464

> "INV-SCM-2. A plant without a numeric 8A value has no supply claim; no imputed national rate (P2 165, 168)."

**What is wrong.** Neither code names this failure.
- P2:1854 gives 165 as `PopulationUnstated: bare plant count`.
- P2:1857 gives 168 as `NonAdditiveAggregation: ratio or intensive quantity summed`.

Imputing a value into a missing plant cell is the case P5B refuses as 258 (P5B:133–135). Applying a national rate
outside its support is P2's 208 (`ValidityOutsideSupport`).

**Fix.** Cite the code that fits (258 or 208), or register a dedicated refusal.

## FE2-18 · low · P5B.md:489–490 (restates P2's GATE-FCST-03)

> "positive proper-score skill over seasonal naive (CRPS for full predictive distributions, WIS for quantile sets)"

**What is wrong.**
- P2 ADR-FCST-03 (P2:938–939) scores quantile sets with `QuantileScore` and reserves `WIS` for central intervals at
  registered α's.
- All three primary lanes register `QuantileScore` (P2:1053–1055).
- So P5B's gate statement scores them with a rule they did not register.

**Fix.** Write "(CRPS for full predictive distributions, `QuantileScore` for quantile sets, each as registered)".

## FE2-19 · low · P2.md:544, P3A.md:274

> "Utilization names numerator and denominator: 76,789 / 104,000 kt = 73.9%"

**What is wrong.** The stated division gives 73.8%: 76,789 / 104,000 = 0.738356 (`python3 -I`). P5B:576 and
P5B:1317 repeat 73.9%. The published USGS figure may come from unrounded inputs, but the plan presents the number as
this division.

**Fix.** Write "= 73.8%", or "73.9% as published (E226); 73.8% from the rounded figures".

## FE2-20 · low · P2.md:289

> "`fconc claim why <id>` (provenance fold naming the weakest input)"

**What is wrong.** This is a leftover of the retired rule. P2:30 and P2:67 retire "the weakest input's class"; NL-1
is meet(ceiling(transform), min(inputs)). When the transform ceiling binds (for example `mass / density` over
Measured leaves), the weakest input is not what sets the class, so `claim why` would name the wrong cause.

**Fix.** Write "(provenance fold naming the binding term of NL-1's meet: the transform ceiling or the weakest
input)".

---

## Checked, no finding

These were recomputed with `python3 -I` or cross-read, and match the plan.

**Statistics**
- Bonferroni α_i = 0.025/3 = 0.008333 and z = 2.39398.
- FWER over three looks = 0.073141.
- n_req = 87.21 → 88 and 116.32 → 117.
- CP 0/200 = 1.4867%, and 598 errorless cases are needed for 0.5% (IR-20).
- FX-CAL-MULTI-01 gives 0.04878 and 0.99408.
- GATE-SCM-02 gives 0.9802 and 0.8179. GATE-SOLVE-02 and GATE-MAT-COST-01 binomials match.

**Identity and carbon**
- The §9.6 identity examples match: 0.78, 0.89, 0.956, 0.978, 0.5545, 0.933 at 10 y, 0.920 at 50 y, 0.60 / 0.22 and
  ln 2.
- Eq. H-3 matches: 0.78480, 1.09193, 0.52663 rounded and 0.52650 unrounded, with ncMgO = 0 stated in P3A.
- 65,269,611 t is labelled as CO₂ species mass everywhere it appears (IR-26 L8).

**Retired concepts (sweep of the other parts)**
- Clean: refusal 174 live, `MassLb`, an exclusive-enum `ConfLabel`, floored log score or `p_min`, and the old
  identity formula. The IR-20 and App. D citations quote the deleted formula only as a must-fail case.
- Clean: a bare `UU`, capacity without `CapacityMeasure`, a stale "named human confirms", and top-level `flags`
  outside P3A:1499.

**Cross-part refusal-code citations**
- P2's refusal codes are cited consistently in P3B, P3C, P4, P5A and P5B: 161, 167, 175, 210, 213, 219/278, 222,
  239–241, 243, 248, 408, and 811 withdrawn to 166/171/162.
