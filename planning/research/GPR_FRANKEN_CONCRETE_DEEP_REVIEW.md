# FrankenConcrete: deep review and proposed revisions

**Review date:** November 28, 2026. **Plan reviewed:** COMPREHENSIVE_PLAN_FOR_FRANKEN_CONCRETE.md, v1.0 draft, 9,498 lines and approximately 120,000 words. **Purpose:** correct defects, strengthen the evidence and economic contracts, and expand the project's useful capabilities. This report proposes changes; it does not modify the original plan or any repository.

## Executive assessment

Keep the integrated ambition: a materials-to-company operating model, a national industrial twin, an agent gym, and an evidence system that can support better real decisions. The opportunity is larger than a cement simulator or a dispatch optimizer. The strongest version of FrankenConcrete joins material development, procurement, production, placement, quality, finance, and learning in one traceable decision system.

The current draft should undergo a substantive architectural revision before its contracts are frozen. Several problems are demonstrable rather than matters of taste: a score identity contradicts the promised variance reduction; discounting can turn recognition timing into artificial cost; a test array can pass a policy that loses on omitted combinations; one confidence formula improves with age; two distinct strength-acceptance failures enter the same compulsory investigation sequence; and accounting invariants suppress legitimate cash effects. These defects can change which policy wins. They are more important than ordinary implementation cleanup.

The most consequential pattern is a mismatch between richly specified safeguards and incompletely specified semantic boundaries. A hash proves which bytes were used, not that the model means the right thing. A unique obligation ID prevents duplicate records, not duplicate economic exposure. An exact integer does not make a moisture conversion exactly representable. A tiny posterior variance does not establish identification. A hard-false flag prevents one kind of claim but can also make a normal observed business state impossible to represent. These boundaries need explicit, testable contracts.

The recommended revision increases ambition in three ways. First, it makes the scientific and economic results harder to fool. Second, it turns the evidence machinery into active experimentation, measurement diagnosis, and continually improving models. Third, it replaces permanent capability ceilings with a qualification roadmap that preserves current authorization boundaries while allowing a future operational product. There is no recommendation to remove the company tier, the national twin, the cross-project ecosystem, or the difficult research bets.

## Scope, evidence, and how to read this report

The review covered the complete plan through coordinated specialist reading, with overlapping review of the central scoring, quality, authority, accounting, and integration contracts. It includes targeted inspection of the user's GitHub repositories, independent numerical counterexamples, and primary-source checks for the domain rules used in the findings. Repository findings are source-level observations at the cited revisions; this was not a compilation or runtime qualification of the entire ecosystem.

The plan's referenced MOR_CASE evidence packs, many internal scripts, claim ledgers, and full source catalog were not attached. Their cited conclusions are therefore treated as assertions in the supplied plan unless independently checked here. A claim marked VERIFIED inside the plan is not automatically treated as reproduced by this review. Several sibling repositories could not be retrieved under the stated names; that establishes an access/name uncertainty, not their nonexistence. Commercial standards were checked through public primary descriptions and guidance where available; this report does not pretend to have inspected unavailable paid clauses.

Findings use four stable families: **R** for cross-cutting business/product revisions, **EM** for evaluation and mathematical contracts, **D** for materials and operations, and **A** for architecture, data, and repositories. The supporting sections explain the affected plan locations, rationale, concrete amendment, and a test or experiment. Some findings intentionally share a root cause: the cross-references indicate one coordinated revision, not independent votes for severity.

**P0** means resolve before using the affected result to rank policies, freeze a central contract, or assert validity. **P1** means resolve before implementing or releasing the affected capability. **P2** means an ambition-increasing extension or a secondary correction. A confirmed defect is a contradiction in the supplied specification or a demonstrated counterexample; it is not a claim about nonexistent FrankenConcrete implementation code. An underspecification is a contract that still permits a consequential wrong implementation. A proposal is a recommended choice whose value should be established by experiment.

### The first revisions to approve

| Revision | Why it comes first | Detailed findings |
|---|---|---|
| Correct strength-acceptance obligations and rerun consequence economics | The wrong event tree changes the apparent optimal cement margin | D01, D02, EM-03 |
| Separate cash, contingent valuations, exposure revisions, and evaluation estimators | Current posting algebra cannot deliver its variance claim and can distort NPV | EM-01–04, EM-19–20 |
| Strengthen robustness beyond pairwise arrays | A policy can win every tested cell and lose in an omitted cell with only a two-factor interaction | EM-14–16 |
| Repair evidence, confidentiality, authority, and observation semantics | Current types permit epistemic laundering and prohibit legitimate learning | EM-05–07, EM-17–18, EM-23, R01 |
| Correct identity confidence and plant-inference contracts | Aging can increase confidence; shrinkage and aggregate fit are not identification | EM-22, EM-25, architecture findings |
| Use proper scoring rules and achievable prospective gates | The clipped log score rewards false certainty; the historical archive gate is self-blocking | EM-10–15, EM-26–28 |
| Preserve legitimate tax and contractual cash effects | Presentation invariance must not erase real economic value | R03–04, EM-19 |
| Correct material stock/flow, curing, units, and formula drift | The defects change feasible actions, material performance, and reported emissions | D03–12, EM-09, architecture findings |
| Pin executable dependency and wire contracts | Source pins alone do not resolve features, transitive dependencies, integer loss, or floating math | Architecture findings |
| Add a product and qualification roadmap | Research uncertainty should narrow claims while useful capabilities continue to mature | R01–02, R18, EM-30 |

### Report map

This report contains **98 numbered findings and recommendations**: 18 cross-cutting, 30 evaluation/mathematical, 24 materials/operational, and 26 architecture/integration items. The count includes qualifications, corroborations, and proposals; it does not mean 98 independent confirmed bugs. Eight integrated capability proposals and a dependency-based implementation sequence follow the detailed findings.

| Part | Contents |
|---|---|
| I | R01–R18: business, product, financial, regulatory, and specification contracts |
| II | EM-01–EM-30: scoring, statistics, evidence, information flow, and economics |
| III | D01–D24: concrete materials, quality, manufacturing, logistics, and physical models |
| IV | A01–A26: national twin, dependencies, interfaces, source rights, and repository evidence |
| V | Eight ambition-increasing capabilities and a flagship integrated scenario |
| VI | Concrete revision and implementation sequence |
| VII | Numerical corrections, retained calculations, and verified facts |

## Part I — Business, product, and cross-cutting revisions

### R01 — Separate a software-generated verdict from recording an authorized real-world determination

**P1; architectural revision; high confidence.** Affected: §§1.4, 7, 11, 20, 23, 26, 28; G-STACK-1; the eight hard-false flags; real-deal and execution types.

The plan appropriately refuses to let an unqualified model invent a legal clearance, structural acceptance, or authority to act. It already supports attributed approvals: §17.3 records dated source qualifications, §20.6 has Approved and ApprovedAsNoted submittals, and §26.8 displays ratified plans. These useful structures sit uneasily beside the general G-STACK-1 ban on approval/qualification verdict fields outside the sealer. Reconcile the guard with the domain states: recording an external determination is different from the software issuing that determination.

**Revision.** Split three concepts: a model's assessment, an external party's verified determination, and an execution permission. The determination records issuer, authority scope, subject/version, conditions, validity, source, revocation, and verification. Accept an appropriately verified source record when the authority does not issue a cryptographic signature. The software can faithfully report that event without claiming to be its issuer. Keep the current release's no-execution and no-independent-signoff posture, but do not hard-code all future capability absence into shared types. A later authorized capability should require a scoped permission object, not changing a global Boolean.

**Why this increases usefulness.** It permits a complete qualification and procurement workflow, real capital decision support, and a reliable audit trail while preserving who actually made each determination. It also avoids replacing meaningful states with ambiguous strings merely because enums are forbidden.

**Acceptance fixture.** A signed source-approval determination can be stored and shown with its exact scope. It does not approve another mix, revive an expired approval, create an EPD verification, or authorize a dispatch. A model suggestion cannot fabricate the determination. Revocation changes dependent applicability according to its effective terms; it does not erase a historically valid determination.

### R02 — Define a product roadmap alongside the research-claim roadmap

**P1/P2; product revision.** Affected: §§1–6, 28, 36–43; EM-28 and EM-30.

The plan has strong distinctions among code correctness, model validity, simulated policy skill, and real effect. Its leakage reconciler is already a good first real-data product (§19.3 ADR-RMX-11). Generalize that release pattern across the product. A reconciler can identify inconsistent load records before the system proves dispatch superiority. A submittal workbench can save preparation time before a national forecast lane reaches its power target. An operator can use explicitly uncertain scenarios without being told they constitute validated forecasts.

**Revision.** Give each capability a release contract: intended user, decision served, permitted effect, data support, failure behavior, measurable usefulness, and required qualification. Maintain separate statuses for engineering readiness, model admissibility, empirical efficacy, and authority. Deliver observed-data reconciliation, evidence capture, specification extraction with verification, trial-batch planning, placement planning, and capital scenario comparison on their own supported terms.

The long-term authority path should be read → prepare → propose → approved execution → supervised bounded execution → qualified bounded autonomy. Advancement is capability-specific and depends on observable risk, action limits, fallback, independent checks, and operating-domain evidence. Long consequence duration alone is not a sufficient permanent ceiling. Current prohibitions remain effective until a scoped change is explicitly authorized; this is a plan amendment proposal, not permission to actuate anything now.

**Acceptance experiment.** A release candidate must demonstrate an end-to-end user task with correct data and a reviewable result. Its efficacy label can remain inconclusive while the task-completion value is measured. A failed forecast-superiority test must not disable unrelated reconciliation.

### R03 — Keep presentation invariance, but allow genuine tax and contract decisions to change cash

**P0; confirmed contradiction.** Affected: §25.1 lines 4145–4147 and 4163–4164, ADR-BOOKS-05/08, C091; EM-16 and EM-19.

The controller's choices include NRV, LIFO, grants, leases, transfer prices, and tax elections, followed by the blanket assertion that all are presentation and none changes truth cash. The same section computes an $80,000 LIFO reserve and $16,800 of tax deferral. ADR-BOOKS-05 describes a positive election gain and deliberately suppresses promotion below 0.1% of season cash. These statements cannot all be the governing economic contract.

**Revision.** Classify changes as pure representation, physical operation, cash-affecting tax election, contractual/financing action, or owner transfer. Pure representation must leave the economic state unchanged. Eligible tax elections and actual contract changes may alter cash dates and amounts. Their legal eligibility, future reversals, implementation expense, and risk belong in the model. A deferral is not a permanent saving: value the complete discounted cash path.

Keep an election-equated comparator when the claim is specifically physical operating skill. The original materiality rule reports the modeled gain and withholds promotion; that intentional threshold is a design choice, not another arithmetic defect. Keep the modeled economic gain visible and add a decision-specific certification lane for worthwhile tax or financing improvements. Use a net implementation-cost and risk hurdle appropriate to that decision. A small improvement repeated across many businesses can be an excellent product feature.

**Acceptance fixture.** A purely cosmetic inventory label changes neither cash nor value. An eligible tax method with a stipulated tax schedule changes cash timing and NPV exactly as that schedule implies. Removing the tax difference restores invariance. No policy earns both a deferred tax benefit and an omitted terminal reversal.

### R04 — Make covenant invariance conditional on the actual covenant definition

**P0/P1; confirmed overstatement.** Affected: ADR-BOOKS-04, INV-BOOKS-4, refusals 754/755, GATE-BOOKS-REQ-01, C092.

Holding legal contract text fixed does not imply the covenant result is invariant to accounting policy. The text may reference current GAAP, a fixed historical GAAP basis, expressly normalized EBITDA, or specified permitted elections. The plan itself recognizes policy-sensitive metrics in C092. FASB's public meeting record discusses frozen-GAAP provisions precisely because accounting changes can affect covenants. [Primary source: FASB PCC minutes, September 12, 2023, pp. 5–6](https://storage.fasb.org/PCC-MeetingMinutes-20230912.pdf).

**Revision.** Define a CovenantBasis containing the governing definitions, GAAP date/update convention, allowed elections, addbacks, frozen adjustments, amendment/waiver conditions, and calculation provenance. Apply invariance only across transformations that this contract normalizes. An actual contractual consequence belongs in the financial model; an impermissible relabeling remains an exploit. The accounting change must itself be permitted under the applicable rules and facts; a GAAP reference does not legitimize an arbitrary capitalization choice.

**Acceptance fixture.** Run the same accounting change under a frozen-GAAP contract and a contract that deliberately follows the changed basis. The normalized first calculation remains unchanged; the second follows its pinned terms. A mere textual renaming cannot bypass either definition. Do not infer contractual permission solely from a changed book number.

### R05 — Replace the single award-to-paid state machine with orthogonal quantity-backed states

**P1; confirmed model incompleteness.** Affected: §22.4 lines 3596–3602, INV-MKT-2, links to §§19 and 25.

AwardState combines Open, Awarded, Released, Scheduled, Delivered, Accepted, and Paid as mutually exclusive states for an entire scope. A single scope can legitimately have 100 yd³ awarded, 60 delivered, 40 scheduled, and the equivalent of 30 paid. Sections 19 and 25 contain finer records, but the plan gives no consistent aggregation back into this exclusive state. Disjoint demand scopes prevent duplicate bids; they do not solve partial fulfillment and payment.

**Revision.** Keep an exclusive award/allocation status where it is meaningful. Track fulfillment quantities, quality disposition, invoicing, settlement, retainage, disputes, cancellations, and changes separately through immutable events. Their balances reference the original scope lineage. A simple UI stage can be derived without becoming the authoritative state. Define how substitutions and partial cancellations affect remaining obligations.

**Acceptance fixture.** Represent the 100/60/40/30 example without duplicating expected demand, overwriting the award, or inventing unstable scope identities. A rejected 10-yd³ load creates its own disposition and replacement obligation without automatically undoing every accepted load on the project. Late payment changes the settlement state only.

### R06 — Add explicit contingent reservations and capacity options

**P1/P2; design extension.** Affected: ADR-MKT-01, INV-MKT-1; dispatch and terminal capacity contracts.

The injunction that a quote is not a sale is correct. The stronger rule that only accepted orders may reserve capacity excludes useful commercial instruments: paid capacity options, expiring reservations, contingent commitments, and operational soft holds. A dispatcher also needs a probabilistic capacity plan for credible but not-yet-released demand. This is especially relevant to scarce truck-hours, beds, pumps, terminal slots, and qualified material inventory.

**Revision.** Add Reservation records with resource, quantity, interval, firmness, counterparty, expiry, conversion/cancellation rule, priority, and economic terms. Distinguish a quote, a planning forecast, a soft hold, and a contractual reservation. Enforce a no-double-counting rule across reservations and final orders. Charge the actual option/reservation fees and opportunity costs when applicable; never mark arbitrary quotes as terminal wealth.

**Acceptance experiment.** A paid reservation can consume the stipulated capacity without creating delivered revenue. Expiry releases it. Conversion to an order consumes the same allocation once. The optimizer can compare a high-probability uncertain project against a lower-value firm job using the actual rules, rather than pretending the former has no capacity implications.

### R07 — Put firm, industry, and regional elasticity at their correct aggregation levels

**P1; material model ambiguity.** Affected: ADR-MKT-05 and the commercial world axes.

The plan explicitly acknowledges that regional demand elasticity and own-firm elasticity answer different questions, then describes them as competing world-family members over which the commercial claim is minimax. If those numbers are inserted into the same demand equation, the comparison changes the estimand rather than testing uncertainty about one quantity. Substitution among suppliers can produce large own-firm elasticity alongside low total-market elasticity.

**Revision.** Use a nested demand system or another structural representation that distinguishes aggregate demand, supplier substitution, cross-price effects, imports, outside options, capacity rationing, and service differentiation. Source estimates attach to the appropriate equation and price/geographic/time basis. Treat different admissible structural models as families; do not substitute unlike coefficients into one slot. Explicitly connect customer order timing and quantity to project demand so price changes do not create physically impossible project volumes.

**Acceptance fixture.** A unilateral price increase shifts share while an equal industry-wide increase primarily affects total demand. Aggregate accounting and capacity constraints close under both experiments. A model may disagree with another model, but the reported coefficient must retain the same definition in the comparison.

### R08 — Resolve the Fence's AND/OR contradiction and separate its diagnostic from a legal conclusion

**P1; confirmed specification inconsistency plus design refinement.** Affected: OPEN-FENCE-01 in §0.3, ADR-FENCE-03, §27.14, and the bidder-cell rule.

The opening decision register and later gym wording use own price up **and** market output down. ADR-FENCE-03 instead blocks when own price is above the static-Nash reference **or** market output is below it. Those predicates produce different eligibility results. The plan already acknowledges that the reaction detector cannot distinguish all lawful responses from coordination; retain that qualification.

**Revision.** Register one precise diagnostic, with comparison world, innovation/capacity state, signs, tolerances, treatment of indeterminate Nash references, and confounder tests. Define a separate owner-adopted eligibility policy consuming the diagnostic. Do not make a diagnostic name imply a legal determination. Real single-tenant commercial capability should have an explicit future authorization and qualification contract rather than remaining an unstructured exception.

The plan already prohibits nonpublic competitor data at ingest. For any protected aggregates that are otherwise permitted, the three-bidder withholding rule is only a release heuristic, not a confidentiality guarantee. Repeated overlapping queries, differencing, known outside information, and dominant contributors can reveal a small cell despite its count. Specify permissible queries, cumulative release accounting, and tenant isolation; test those properties directly. This is a technical information-flow observation, not a claim about any particular legal threshold.

**Acceptance fixture.** The two one-sided cases, price-only and output-only, resolve identically across the registry, gym, docs, and CLI. A capacity outage and a cost-reducing innovation are explicit controls. Overlapping aggregate requests cannot reconstruct a protected bidder's private record.

### R09 — Correct the three-valued logic for regulatory dependencies

**P0/P1; confirmed logical defect.** Affected: ADR-REG-02, INV-REG-4, Binding and dependency_paths in §23.

The dependency rule gives an incomplete and internally problematic truth table: it groups conclusively inactive paths with unresolved verification, without defining how the all-false case produces No. The text says Indeterminate only when every path has the listed conditions, while the type also permits No. Specify both directions of the rule. The correct result depends on the meaning and scope of each status, not merely its label.

**Revision.** Evaluate each path as an AND of applicable conditions, then OR across the paths using explicit three-valued logic: any definitely true path yields Yes; every definitely false path yields No; otherwise Indeterminate. Represent surviving accrued duties, savings clauses, incorporated permit terms, and alternate verification routes as their own applicable paths. A judicial stay, enforcement pause, repeal, and absent evidence are different inputs. A pending proposal remains in watch and does not change binding status.

**Acceptance fixture.** All demonstrably inactive paths produce No. One live path preserves Yes. A potentially live path with missing material evidence yields Indeterminate. Repeal with an explicit surviving obligation preserves that obligation. The same examples replay at both valid and record times.

### R10 — Make EPD comparison rules depend on the question being answered

**P1; design refinement.** Affected: §24 comparability, EPD gates, procurement targets.

Product-to-product environmental comparison, eligibility under a procurement rule, and comparison against an industry benchmark are different operations. The plan's shared-unit/PCR/age discipline is valuable but should not be one universal predicate. The New York rule itself uses a regional industry-average benchmark, which cannot be treated exactly like a second product EPD. [Primary source: New York Buy Clean Concrete Guidelines, July 2025](https://ogs.ny.gov/system/files/documents/2025/07/nys-buy-clean-concrete-guidelines_updated-july-2025_0.pdf).

**Revision.** Add ComparisonPurpose and purpose-specific admissibility. Product comparisons carry functional performance, specified age, exposure, service life, system modules, transport/placement assumptions, and characterization method. Procurement checks consume the exact benchmark version and category mapping mandated by the procurement instrument. A comparison can be numerically computable while unsuitable for a broader environmental claim.

**Acceptance fixture.** An eligible product can be compared with the correct regulatory benchmark without requiring that benchmark to be a product-specific EPD. Two same-strength, same-unit products with materially different service assumptions do not automatically become functionally equivalent. A change in benchmark edition creates a new result without rewriting the original comparison.

### R11 — Separate physical carbon, emitted CO₂, and characterized CO₂-equivalent impact

**P1; semantic contract refinement.** Affected: §§12, 14, 24, and carbon attribution throughout; D05 and D09.

The physical ledger and EPD score answer related but different questions. Elemental carbon balance is a conservation relationship. CO₂ mass is a species flow. An impact expressed as CO₂e is a characterization result over multiple gases and a stated time horizon/method; it is not another conserved substance. Using a common scalar name or an unlabeled conversion allows these meanings to leak across boundaries.

**Revision.** Carry gas/species identity, fossil/biogenic or other applicable origin, flow direction, reporting basis, characterization method/version, system boundary, allocation, and time horizon. Treat avoided emissions as a counterfactual difference with its own baseline, not as negative physical mass. Link capture, utilization, storage, leakage, electricity purchases, and supplier EPDs to their appropriate physical and accounting records. Prevent double allocation of one environmental attribute across products or entities.

**Acceptance fixture.** Capturing CO₂ moves carbon between physical states. It does not automatically create a verified credit or reduce every lifecycle metric by the same amount. A revised characterization method changes the impact result while leaving the historical gas mass unchanged. A supplier's reported product footprint cannot be silently added to already-counted upstream process emissions.

### R12 — Keep realized abatement strict while allowing risk-adjusted prospective plans

**P1/P2; confirmed overbroad invariant.** Affected: INV-CO2-3, refusal 143, §24 stage gates, capital planning.

Only SustainedOperation counts toward **any** carbon KPI or **plan target**. Requiring operational evidence before recognizing realized abatement is sensible. Applying the same prohibition to prospective planning makes an investment optimizer unable to state how proposed projects could meet a future target. A project plan necessarily contains uncertain future contributions.

**Revision.** Publish separate realized, contracted/committed, and prospective scenario quantities. Future contributions carry stage-conditional success, schedule, ramp, performance, baseline, overlap, financing, and reversal risk. A portfolio target is a distribution or explicitly conditional plan; it is never described as abatement already achieved. Stage transitions update probabilities rather than turning all pre-operational information into zero.

**Acceptance experiment.** Two construction-stage projects with different evidence can have different probability-weighted target contributions while both have zero realized operating abatement. A terminated project contributes zero future operating abatement unless a newly evidenced replacement path exists. Portfolio calculations account for correlated construction and policy risk.

### R13 — Correct the denominator scope of the DOE funding percentage

**P1; confirmed presentation inconsistency, not a division error.** Affected: §24.1 and GATE-INC-01.

The arithmetic $1,275.9M / $1,337.6M = 95.4% is correct for the five-project awarded-category denominator. The same gate describes four of six projects. The DOE page's six-project list also includes a $215.6M Summit selection under a different stage; including that sixth amount produces $1,553.2M and a share of approximately 82.15%. Pairing six-project counts and five-project dollars without labeling the scope is misleading. [Primary source: DOE selected and awarded cement/concrete project list](https://www.energy.gov/cmei/oced/industrial-demonstrations-program-selected-and-awarded-projects-cement-and-concrete).

**Revision.** Report the numerator and denominator's project cohort, stage, amount kind, date, and source. Preserve the plan's correct warning that a stale DOE page does not establish current legal award status. This finding corrects the cohort arithmetic presentation; it does not independently verify the internal termination evidence cited by the plan.

**Acceptance fixture.** The five-project awarded cohort and six-project selected-plus-awarded cohort yield their separate percentages. Changing the denominator stage cannot silently preserve the old label. A current-status claim requires its dated source independently of this arithmetic.

### R14 — Make plan lineage a dependency graph, while keeping version history single-parent if useful

**P1; material underspecification.** Affected: ADR-CAP-06, INV-CAP-3, PlanOfRecord, DecisionCard, receipt invalidation.

One parent per version can be a reasonable editorial history. It is insufficient as the dependency model of a capital decision. A card depends on several model versions, prices, contracts, permits, material qualifications, observations, mandate terms, and receipts. Superseding one of those can invalidate a card even if its PlanOfRecord predecessor remains current. The plan already contains multiple references: a DecisionCard names a plan and receipt, a PlanOfRecord contains multiple cards, and claims carry provenance. The gap is whether applicability and staleness traverse that complete graph; the explicit stale cause currently names a PoR ID.

**Revision.** Separate version_parent from typed depends_on edges. Record the role and applicability of each dependency and its invalidation rule. Support superseded-but-still-valid historical evidence, revoked authority, changed assumptions, and new information that warrants reconsideration without rendering old records false. Requalify the affected cone of dependencies, preserving unrelated certificates.

**Acceptance fixture.** Revoking an SCM approval stales dependent mix and placement plans, not every plant in the company. A new electricity tariff updates relevant costs without invalidating the original measurement data. A superseded plan remains reproducible under its original as-of inputs.

### R15 — Make the normative specification executable and eliminate duplicated authority

**P1; maintainability correction supported by multiple concrete contradictions.** Affected: §§7–12, 23, 27–29, 34–35, Appendices D/H/I, gate/refusal registers.

The document repeats formulas, enums, flags, refusal semantics, dependency policies, and gate definitions in several places. The existing drift is already consequential: identity decay parentheses, the missing ncMgO term, canonical micrograms versus MassLb, and disagreement about the location or name of envelope fields. More careful prose editing alone will not prevent recurrence across a 120,000-word specification.

**Revision.** Designate one normative source for each schema, formula, unit convention, gate, refusal, and capability contract. Generate reference tables, examples, appendix equations, and cross-surface adapters from those definitions. Every requirement points to an owner, scope, evidence, acceptance test, dependencies, and current status. Keep design discussion and rejected alternatives as rationale, clearly separated from what an implementer must obey.

**Acceptance fixture.** Every illustrated envelope parses under its advertised version; each registered formula has one authoritative machine-readable definition with generated displays; every refusal maps to a documented effect state and exit code. A deliberately inconsistent appendix row fails specification validation. A source change produces a deterministic list of affected requirements and generated pages.

### R16 — Turn the plan's internal evidence pack into a reproducible review capsule

**P1; evidence delivery gap.** Affected: claims marked VERIFIED, E/R/B/P/X references, Appendix C and the source catalog.

The draft contains substantial internal work, but many claims resolve only to artifacts not included with this plan. That makes an external reader unable to distinguish an independently reproduced calculation from a persuasive summary of another model's analysis. Some printed conclusions were independently checked here; that does not establish the rest of the ledger.

**Revision.** Provide a versioned review capsule containing claim records, source metadata and permitted excerpts, exact scripts, fixture inputs, environment manifests, expected outputs, and a run index. Each verified claim identifies whether it is source-supported, deductive, numerically reproduced, experimentally observed, or validated on a target domain. A hash alone is not an evidence quality classification. Keep unavailable or restricted evidence locators with explicit access status rather than pretending every reader can reproduce them.

**Acceptance fixture.** A fresh environment can reproduce the key scoring, quality, power, and economic calculations through pinned qualification commands. Reproducing a calculation does not independently repeat a physical experiment, establish source authenticity, or validate model applicability. Missing source bytes yield an explicit non-reproduced status. A changed internal script cannot retain an old verification receipt without re-execution. The review capsule should include the counterexamples in this report.

### R17 — Scope negative data-availability claims to the search actually performed

**P1; epistemic wording correction.** Affected: §§33–34 and the claim that no free plant-level cement or clinker output exists in North America. The plan separately admits audited capacity disclosures; this finding does not challenge that correct distinction.

The absence of a systematic, sufficiently complete free plant-level dataset is a meaningful finding. The stronger statement that no public plant output observation exists is generally not established by a source catalog search. Individual owner filings and other public records can supply sparse dated production observations. Permits and grant records often concern permitted or planned capacity instead; those are not realized output and must retain that distinction. They will not necessarily identify the national latent model, but they can be useful validation anchors.

**Revision.** State the coverage and search date: no complete systematic dataset found, with the specified exclusions. Accept independently verified sparse observations through the normal evidence contract. Record selection bias and definition mismatch instead of treating a nonrepresentative disclosure as either worthless or a representative sample. Maintain separate coverage statistics for identities, capacity, realized production, flows, and ownership/status.

**Acceptance experiment.** A credible dated plant observation can improve a local estimate without upgrading every plant to measured status. Withheld sparse plant anchors test predictive calibration; aggregate fits are scored separately. A catalog update changes the availability assertion without rewriting historical evidence.

### R18 — Replace universal gate shutdowns with explicit failure dispositions and dependency-aware milestones

**P1; program revision.** Affected: §§2, 36–43 and kill/fallback rules; EM-28.

The plan's dense gates are valuable when they detect wrong arithmetic, security failure, unsupported authority, or semantic drift. They need clearer semantics when a source is unavailable, an efficacy study is underpowered, or an integration fallback becomes permanent. KILL-UPSTREAM already preserves cementitious functionality through local cemdb; it does not eliminate that capability. The issue is missing reentry rules for some permanent integration choices, plus all-gates-green language that does not consistently explain how tested fallback states satisfy later dependencies.

**Revision.** Every gate names its failure class: defect, missing access, model misspecification, insufficient evidence, no material benefit at the tested precision, resource overrun, or prohibited action. Each has a supported disposition and a dependency effect. Give research experiments evidence clocks rather than impossible calendar promises. Use dependency-based milestones for engineering, with prospective data accumulating from day one. A fallback is a first-class capability state with its own tests and claims.

**Acceptance fixture.** A postponed public release does not become a legal repeal or a physics failure. A forecaster with too few resolutions remains an explicitly unproven forecaster. A failed conservation transition blocks scoring. An upstream delay activates the tested local boundary without silently claiming upstream qualification. A milestone report explains which user tasks are available, what remains uncertain, and what evidence will resolve it.


## Part II — Evaluation, mathematics, epistemics, and agency

### Evaluation priority map

| ID | Priority | Classification | Main revision |
|---|---|---|---|
| EM-01 | P0 | Confirmed mathematical contradiction | Separate realized settlement accounting from variance-reduced estimators. |
| EM-02 | P0 | Confirmed discounting defect if the written formula is implemented literally | Preserve actual cash dates; discount contingent valuations consistently. |
| EM-03 | P0 | Material underspecification | Give economic exposures stable identities independent of causing acts. |
| EM-04 | P0 | Confirmed insufficient cache key | Key consequence caches by all semantic dependencies. |
| EM-05 | P0 | Confirmed provenance-class defect | Include the transformation's epistemic kind in evidence propagation. |
| EM-06 | P0 | Confirmed authority/provenance conflation | Separate execution world from observation origin. |
| EM-07 | P0 | Confirmed type-algebra incompleteness | Represent confidentiality as a product lattice, not an exclusive enum. |
| EM-08 | P1 | Unsupported statistical generalization | Limit Good–Turing to its admissible sampling model. |
| EM-09 | P1 | Confirmed arithmetic-domain conflict | Support rationals or explicitly receipted quantization. |
| EM-10 | P0 | Confirmed scoring-rule defect | Remove pointwise log-score clipping; distinguish CRPS from a quantile score. |
| EM-11 | P0 | Confirmed self-blocking evidence dependency | Replace the impossible ten-year first-print prerequisite. |
| EM-12 | P1 | Material inference underspecification | Treat effective sample-size formulas as planning approximations. |
| EM-13 | P1 | Recommended ambition increase | Permit registered algorithm sequences and covariance-aware pooling. |
| EM-14 | P0 | Confirmed robustness limitation with a counterexample | Add foldovers and adversarial held-out combinations beyond pairwise arrays. |
| EM-15 | P1 | Material statistical underspecification | Validate inferential size/power, including maxima and variance estimation. |
| EM-16 | P0 | Confirmed objective/gate conflict | Foils test exploit mechanisms; economically legitimate policies may win. |
| EM-17 | P0 | Confirmed observability contradiction unless wording is narrowed | Conduct gates use available measurements, not latent truth. |
| EM-18 | P1 | Confirmed overstrong information-flow invariant | Permit authorized observations to reveal physical information. |
| EM-19 | P0 | Material economic underspecification | Define enterprise/equity cash boundaries and terminal financing. |
| EM-20 | P1 | Material terminal-risk underspecification | Preserve residual assets, open obligations, and tail distributions. |
| EM-21 | P1 | Confirmed doctrine conflict | Reconcile diagnostic-only regret with the decisive regret gate. |
| EM-22 | P1 | Unsupported probability semantics | Calibrate entity resolution and separate stable identity from mutable status. |
| EM-23 | P1 | Confirmed evidence-review contradiction | Source verification is a new evidence act; approval alone is not. |
| EM-24 | P2 | Confirmed statistical wording/arithmetic errors | Correct the SD interval interpretation and rounded normal constants. |
| EM-25 | P1 | Inferential claim risk | Distinguish an observed 1/200 error tolerance from an error-rate guarantee. |
| EM-26 | P1 | Unsupported universal cost claim | The 2.1× anytime-valid sample factor is a fixture result, not a theorem. |
| EM-27 | P1 | Material calibration/monitor underspecification | Register filtration, uncertainty, conditional checks, and monitor spending. |
| EM-28 | P1 | Recommended design change | Do not convert inconclusive efficacy tests into proof of no value. |
| EM-29 | P2 | Confirmed schema inconsistencies | Generate examples and registries from one typed definition. |
| EM-30 | P1 | Recommended ambition increase | Replace consequence-duration ceilings with a risk-specific autonomy roadmap. |

### EM-01 — Posting plus complete residual is realized-only scoring in disguise

**Plan:** §20.3, lines 3086–3092; ADR-GYM-06 in §27.3, lines 4577–4580; §27.9, lines 4737–4753; GATE-POST-01, lines 5094–5097. The plan posts an expectation at the act, settles `L_realized − E[L]`, and targets variance at most half of realized-only scoring.

**Why this is a confirmed defect:** Write the initial posting as `m`. Complete settlement gives `m + (L − m) = L` on every path. Consequently its final mean, variance, covariance with the comparator, and every quantile equal those of `L`, provided the score uses the same time basis. Better estimates of `m` cannot change this identity. Early recognition can prevent *truncated* scoring from ignoring losses and can improve interim reporting. It does not reduce the variance of the fully settled score against which the comparison is stated.

**Revision:** Maintain two explicit outputs:

1. A realized economic ledger with contingent-liability estimates, revisions and settlement, used to audit complete accounting.
2. An evaluation estimator, which may use conditional Monte Carlo, analytic integration, or a proved control variate. Its target must remain the same expected economic return as the realized ledger.

If a terminal random loss has no downstream behavioral effects, integrating it out as `E[L | F]` can reduce variance. If it changes future service, maintenance, borrowing, customer behavior or policy observations, integrate the entire affected continuation or retain that randomness. A control variate must have a justified zero mean and must not simply add the residual back at coefficient one. Report realized tail-risk metrics separately: replacing losses with conditional expectations can hide tail risk even when mean estimation improves.

**Acceptance:** A pathwise fixture must assert `posted + settled_residual == realized`. A separate estimator fixture must demonstrate unbiasedness within an explicitly designed Monte Carlo error bound and compare *variance × compute cost*, not variance alone. It must pass both a terminal-only consequence case and one in which the consequence changes future actions. The theorem supporting conditional Monte Carlo is standard; see source EM-S3. The algebraic defect is independently derived here.

### EM-02 — The current posting dates distort discounted value

**Plan:** §27.9 posts at the causing act; §27.12, lines 4821–4825, discounts each truth-cash posting and residual at its own time.

**Why:** For a loss paid at `t1`, posting an undiscounted expectation `m` at `t0` and the residual at `t1` produces cost

`d(t0)m + d(t1)(L − m) = d(t1)L + [d(t0) − d(t1)]m`.

The bracketed term is artificial. For `m=$100`, realized loss `$200`, one-year delay, and 10% discount rate, the written construction charges `$190.9091` in present value instead of `$181.8182`, an extra `$9.0909`. The distortion varies with consequence timing and can alter comparisons between quality, maintenance, decarbonization, and capital policies. This is not fixed by an `ObligationId` or balanced debit/credit bookkeeping.

**Revision:** Actual cash uses actual settlement dates. A liability estimate at time `t` is `E[d(T)/d(t)·L | F_t]`, with its own valuation account. Remeasurements and settlements reverse the appropriate liability rather than becoming extra cash. State whether promotion uses realized discounted cash, expected discounted return, or a variance-reduced estimator of that return; do not call all three “truth cash.”

**Acceptance:** With no new information or change in terms, moving a bookkeeping recognition date must leave NPV unchanged. A single deterministic future payment must have exactly the same NPV under direct settlement and the complete liability journal. Repeat for stochastic payment dates and overlapping obligations.

### EM-03 — Unique causing-act IDs do not prevent duplicate economic liabilities

**Plan:** `ObligationId` is derived from the causing act (§27.4, approximately 4633); §27.9 posts fresh obligations at mix-version commit, batching, release and test-plan actions; INV-GYM-5 says an ID is recognized once.

**Why:** A single structural-remediation exposure can be affected by a mix-version decision, the batch, field water, delivery delay, the test plan and later investigation. If each causal act mints a unique ID, each ID can be counted exactly once while the *same future loss* is counted many times. Similarly, one churn loss may arise from several late loads or low breaks. ID uniqueness addresses duplicate records, not economic overlap.

**Revision:** Introduce an `ExposureId` identifying economic subject, loss component, covered period and counterparty/project. Record multiple causal parents separately. Use state transitions such as `Recognize`, `Remeasure`, `Allocate`, `Settle`, `Release`, and `Supersede`. A later action changes an exposure's expected value unless it creates a provably disjoint exposure. Specify whether investigation, remediation, delay, warranty, liquidated damages and churn are additive, alternatives, or conditionally nested. A project cap also needs an explicit scope, not just a scalar ceiling.

**Acceptance:** Mix commit → batch → dispatch → field-water addition → test plan → investigation must yield one remediation exposure with dated remeasurements, plus only genuinely separate components. Two low breaks belonging to the same economic claim must not duplicate the claim. Conversely, two affected projects must not be collapsed merely because their mix version is shared.

### EM-04 — The consequence-cache key omits variables that change the expected loss

**Plan:** §27.9, lines 4739–4742: cache by `(μ, s, N, rule edition, bias member)`.

**Why:** The plan itself shows that expected consequences change with severity `C`, ICC, heavy-tail family, time dependence, project caps, cure/exposure conditions, policy continuation and changing investigation behavior. Two worlds can have identical listed cache keys and different expected losses. A cache collision would silently substitute one model's obligation for another's. The omission is particularly consequential because the cached values drive the scoring and posting audit.

**Revision:** Key by a canonical digest of the complete conditional law and evaluation contract: outcome-family version, current exposure state, policy/continuation, dependence and tail parameters, relevant physical state, time basis, discount/currency, legal/specification edition, cap/coverage terms, Monte Carlo algorithm and accuracy contract. If the cache stores only expected *trigger counts*, name that quantity and perform the economic valuation afterward under a separate key. Do not imply a trigger-count cache is a complete `E[L]` cache.

**Acceptance:** Mutation testing changes each semantic dependency individually. Every change that can alter `E[L]` must change the cache key or an explicitly post-cache calculation. Two consequence costs differing by 100× must not share a money-valued cached result.

### EM-05 — The weakest-input rule can launder a model output into “Measured”

**Plan:** ADR-CLAIM-03 (§7.3, lines 601–605); NL-1 (§11.5, approximately 1246): a derived claim's class *is* its weakest value input's class.

**Why:** A quotient of two measured quantities is derived, not directly measured. A simulated strength obtained from measured temperature and measured mix proportions remains a model output. If the only value inputs are `Measured`, the literal NL-1 rule labels both results `Measured`. Conversely, a model's validated aggregate estimate can sometimes be more useful than a defective raw sensor reading; acquisition method is not a single universal quality ranking. The plan acknowledges that Measured does not imply correct, but the enum is still used as an ordering threshold for `decision_grade`.

**Revision:** Track at least (a) acquisition/derivation kind, (b) model and transform provenance, (c) validity/calibration and support, and (d) authority independently. Evidence propagation should include the transformation itself. A minimally invasive rule is `output_class = meet(transform_ceiling, input_classes)` with registered transformation semantics, but a product type is cleaner. Model validation can improve calibration of a model output without turning it into a measurement.

**Acceptance:** `mass / density` from measured leaves is Derived; a validated maturity model using measured temperature is ModelledCalibrated; copying an untrusted number remains Assertion; a deterministic exact unit conversion preserves its original observation lineage while adding a derivation edge. Test these before freezing FMT-CLAIM-1.

### EM-06 — Execution worlds and evidence origins must be separate

**Plan:** INV-CLAIM-2 (§7.7, around 693) forbids Sim, Replay *or Shadow* claims from resolving, calibrating or upgrading a Real claim. Yet §10 puts genuine public first-print forecasting and real tenant tests in Shadow, and §§28.11/33 intend real observational learning there.

**Why:** Shadow describes a restriction on *effects*: recommendations do not actuate a plant. It does not make the observed thermometer, test result, ticket or USGS release synthetic. A blanket prohibition prevents the core product from learning from the very safe observation mode it mandates. Similarly, replayed historical observations remain genuine observations of their original period; their use as a historical calibration dataset differs from presenting an in-sample replay result as prospective skill.

**Revision:** Separate `ExecutionMode` from `EvidenceOrigin` and `AvailabilityContext`. Suggested origin variants: `Synthetic`, `ObservedPublic`, `ObservedTenant`, `Experiment`, `HistoricalObservation`, `CounterfactualInference`. Preserve time/vintage, consent, lineage, leakage checks and target support. A simulated outcome never becomes an observed outcome, but a Shadow process may ingest and validate real observations. A held-out historical observation can inform a model with its declared validation scope without being claimed as a prospective prediction.

**Acceptance:** A synthetic cylinder cannot calibrate a real sensor; an authenticated real lab result ingested read-only in Shadow can update a real-material model; an old lab result cannot retroactively improve an earlier forecast's information set. All three must coexist.

### EM-07 — `ConfLabel` is not closed under the required joins

**Plan:** ADR-CLAIM-08 promises a join-semilattice (§7.3); the exclusive enum in §7.4 has `Public`, `Cbi{source}`, `TenantPrivate`, `FirmPrivate`, `DeskPrivate`, `CustomerConfidential`, and `Mnpi`.

**Why:** Consider `Cbi(source A) ∨ DeskPrivate(firm B, desk D)`. There is no enum variant carrying both restrictions. Two CBI sources likewise cannot both be represented. Treating MNPI or CBI as a universal top loses tenant/desk access requirements unless the enforcement model defines a top that denies everyone. Joining two same-firm desk labels also needs an explicitly defined intersection of allowed readers. Some combinations may correctly be rejected, but an enum with an absent join is not the stated algebra.

**Revision:** Use a product label containing sets of principals/compartments and a set of sensitivity/restriction tags, plus provenance of those restrictions. Define the partial order by permitted information flows, and a join as the combination of all restrictions. The competition Fence may then reject specific joins as a policy rule. Define deliberate, authorized declassification as a separate audited act; never silently map to an apparently “higher” label.

**Acceptance:** Exhaustive small-domain tests establish commutativity, associativity, idempotence and least-upper-bound laws. Property tests establish that a join never adds readers. Test multiple CBI sources, multiple desk compartments, customer secrecy plus MNPI, and prohibited cross-firm combinations.

### EM-08 — Good–Turing is not a universal floor on unknown unknowns

**Plan:** ADR-CLAIM-06 (§7.3, lines 612–615) requires exactly one unknown-uncertainty term, including a catch-all `h0` with a Good–Turing floor.

**Why:** Good–Turing estimates the probability mass of unobserved categories under a specified discrete sampling model, conventionally iid draws. It is not a distribution-free lower bound on unmodeled industrial hazards, novel market regimes, observation failures or unknown physical mechanisms. The estimator itself is random and is not deterministically below the missing mass. With one observed draw, its singleton fraction is 1 even if the true unobserved mass is 0.1. Changing how failure categories are grouped also changes the estimator. Source EM-S5 supplies the actual statistical object and assumptions.

**Revision:** Make admissibility explicit: taxonomy, sampling frame, exposure definition, detection probability, exchangeability/stationarity assumptions, sample size and the bound used. Rename the generic wrapper `ModelDiscrepancy` or `UnmodeledRisk`, with set-valued uncertainty, contamination classes, stress bounds and probability-not-stated modes. Permit multiple independent uncertainty components with a declared combination rule; exactly one wrapper should not mean pretending one number covers unrelated model gaps. `NotDecisionRelevant` needs a checked robustness argument or named assumption, not merely free text.

**Acceptance:** Synthetic iid species examples recover the intended missing-mass behavior. A nonstationary hazard stream or changing taxonomy cannot obtain an admissible Good–Turing claim. A climate, legal, sensor and unknown-chemistry uncertainty combination must retain all four components.

### EM-09 — Exact base-unit conversion does not make all ledger arithmetic exact on fixed quanta

**Plan:** §8.3 requires integer quanta and no internal rounding; §8.5 computes dry mass by dividing by `1+a`; §12 requires exact balanced commits.

**Why:** Integer addition and the specifically enumerated unit conversions can be exact. Division by a moisture factor, allocating a finite lot into thirds, evaluating density-derived volume or multiplying by a rational proportion need not land on the integer lattice. For example, one microgram divided three ways cannot be represented by three equal integer-microgram postings. Higher resolution makes the error small but does not make the algebra closed. `i128` can also overflow on intermediate products even when the final quotient fits.

**Revision:** Define arithmetic domains explicitly. Use checked, reduced rational arithmetic for exact transformations where appropriate, with a size budget; otherwise introduce a canonical `QuantizationEvent` recording resolution, rule, input rational, output and residual. Conservation-preserving apportionment must assign the final quantum deterministically and must not treat this known arithmetic residual as physical leakage. Separate sensor resolution from numerical rounding. Preserve uncertainty as a measured interval independently of bit-level exactness.

**Acceptance:** Three-way allocation, moisture conversion round trips, chained per-ton pricing, negative adjustments and extreme intermediate multiplication all preserve declared invariants without silent rounding or overflow. No physical-residual investigation should be opened by a known quantization difference.

### EM-10 — A pointwise floored logarithmic score is improper; finite quantile scores are not automatically CRPS

**Plan:** ADR-FCST-03 (§10.3, lines 1082–1084) promises proper scores and specifies “log floored at p_min” and “CRPS for ensembles and quantile sets (mean pinball loss).”

**Counterexample:** Let the true Bernoulli probability be `P(Y=1)=0.99`, and floor each reported outcome probability at `ε=0.05` inside the log. Reporting truth has expected negative log loss `0.0399071552`. Reporting `q(Y=1)=1` has expected loss `0.0299573227`, which is lower. The forecaster improves the metric by lying. This contradicts the defining incentive property of a proper score (source EM-S1).

**Revision:** Use the genuine log score with a declared distribution class and numerically stable log-density evaluation. If strictly positive mass is required, define the forecasting family or a normalized mixture in advance, and score that complete forecast; do not pointwise clip only the realized probability. Specify how zero density is handled. For quantiles, a nonnegative weighted sum of pinball scores is a proper score for those quantiles, but a finite arbitrary grid does not equal full CRPS. CRPS requires the stated integration convention (and the factor of two under the usual pinball definition), or a declared numerical approximation. Name the finite score `QuantileScore`/`WIS` as appropriate.

**Acceptance:** On small categorical grids, exhaustive expected-score checks show truth is optimal. Verify standard analytic CRPS cases against a primary-source formula; verify the finite-grid score converges under refinement without changing ranking due merely to unstated weighting. Register alpha for interval/Winkler scores, too.

### EM-11 — The M0 forecast gate requires an archive the plan says cannot exist

**Plan:** §10.1 and ADR-FCST-02 say historical first prints cannot be rebuilt from the public series; the archive starts Day 1. GATE-DATA-RHO-01 (§10.7, lines 1164–1166) requires ten years of first-vintage loss differentials at Month 3.

**Why:** Three months of new capture cannot yield ten years of first-print history. The dependency is not a resource estimate: the desired historical observations are missing according to the plan's own evidence. The proposed gate either never closes or silently substitutes revisions while still claiming first-print validation.

**Revision:** Give each source an `ArchiveAvailability` record. Use authentic archived vintages where they exist; use revised data only for explicitly labeled exploratory dependence sensitivity; begin prospectively witnessed first-print evaluation immediately. Register conservative covariance scenarios and a robust test before confirmation. Re-estimate nuisance parameters through a predeclared procedure without choosing the efficacy test after seeing its result. An unavailable historical archive must narrow the evidence label, not halt the entire lane.

**Acceptance:** A source with no old vintage archive can start an honest prospective lane; its preflight never claims ten-year first-print support. A revision-contaminated backtest remains exploratory. Newly captured vintages preserve their original hashes and information cutoff.

### EM-12 — The effective-sample-size product is a planning model, not a calibrated inferential engine

**Plan:** ADR-FCST-04 (§10.3, lines 1085–1089) and Appendix D.2 multiply exchangeable cross-sectional, AR(1), and between-measurand design effects; §10.7 then states FWER and power guarantees using `n_eff`.

**Why:** The formula is plausible under restrictive stationary, approximately separable covariance assumptions. Loss differentials can instead have common shocks, overlapping horizons, uneven missingness, heteroskedasticity, non-AR(1) autocorrelation, regional regimes and publication revisions. An interval obtained by plugging in a low/high correlation estimate is not automatically a confidence bound on the variance of the mean. Treating 19 correlated district outcomes per month as many independent time points can dramatically overstate usable evidence.

**Revision:** Define the estimand and loss-differential vector first. The inference should directly estimate its long-run covariance under an admitted model, with horizon-aware HAC/block/bootstrap or an appropriate martingale construction. Keep `n_eff` as a descriptive equivalent, not the fundamental sample unit. Distinguish a planned power calculation from a proved finite-sample type-I guarantee. Use stress simulation to validate the entire test at the serial dependence, missingness and heavy-tail regimes admitted by the lane. Diebold–Mariano and Giacomini–White are relevant primary frameworks (EM-S6/EM-S7), not blanket guarantees for arbitrary pooling.

**Acceptance:** Null simulations across common-factor, ARMA, clustered seasonal, missing-data and heavy-tail cases meet the registered false-positive tolerance; alternatives meet the stated joint power or the receipt labels the shortfall. Tiny time samples must not appear large merely through cross-sectional replication.

### EM-13 — Preserve learning across registered updates without pooling invalidly

**Plan:** §10.3 scores every forecaster version separately and grants no inherited calibration; INV-FCST-3 forbids non-independent lanes from pooling; OPEN-FCST-3 defers a version-sequence test.

**Problem:** Those defaults prevent obvious laundering, but taken literally they make sustained evidence accumulation incompatible with frequent software improvements and shut out valid multivariate learning. A new binary digest need not change the forecasting rule; conversely, the same binary can change learned parameters every day. Dependence does not forbid joint analysis; it forbids treating observations as independent without accounting for it.

**Revision:** Distinguish build version, forecasting protocol, training-update rule, and policy/estimand identity. Register an algorithmic learning protocol in advance, including what data it may use and how it updates. Preserve per-release diagnostics, while evaluating the resulting sequence prospectively under the protocol. Permit hierarchical or covariance-aware joint models with explicit transfer assumptions and leave-region/leave-time-out tests. Never turn correlated counts into independent counts. This is a substantial increase in useful capability without lowering the evidentiary standard.

**Acceptance:** A documentation-only build change does not reset two years of evidence; an unregistered target or model-selection change does. A predeclared rolling-window fit can accumulate prospective sequence evidence. A joint US/Canada model must demonstrate its covariance and domain-shift treatment instead of either assuming independence or being categorically prohibited.

### EM-14 — Pairwise coverage can miss a policy failure caused entirely by a main effect and two-factor interaction

**Plan:** ADR-GYM-07 and §27.7, lines 4695–4722, use a strength-2 L8 for seven binary axes; three axes use four rows. Full factorial is reserved for a registered three-way interaction claim.

**Counterexample:** Use factors `A,B,C ∈ {−1,+1}` and the four-run design `C=AB`. Every level pair of every factor pair appears. Let candidate gain be

`G(A,B,C) = 1 + 2A − 2BC`.

On every tested row, `BC=A`, hence `G=+1`. On the untested row `(A,B,C)=(-1,+1,+1)`, `G=-3`. There is no three-way response term. The design aliases a main effect and a two-factor interaction, as the standard fractional-factorial theory predicts (EM-S2). Adding more seed replicates to the same four rows never discovers this failure.

**Revision:** Keep the array as an economical screening design. Add mirror foldovers or resolution-IV/V designs where appropriate, stratified random held-out combinations, and an adversarial scenario search that must run on fresh confirmation instances after discovery. Register physically plausible joint-support constraints. An affordable L8 certificate is explicitly a certificate over eight specified members; it cannot imply robustness over all 128 combinations. An all-combinations claim requires either coverage, a bound on omitted interactions, or a structural proof. Do not delete an axis solely because an initial probe lacked power to find its effect.

**Acceptance:** Include the exact counterexample above. The augmented certification must reject its universal robustness claim while allowing an honestly limited tested-support claim. Also include a failure confined to a narrow continuous region between binary endpoints; endpoint coverage is not continuous-domain robustness.

### EM-15 — Joint-power arithmetic needs a valid test behind it, especially for maxima

**Plan:** §27.15 uses normal-quantile formulas with an 80-cluster floor and IUT/Bonferroni power allocation. §27.10 bootstraps differences of maximum cell regrets. GATE-GYM-POWER-01 estimates variability on 80 discovery clusters.

**Assessment:** The alpha-spending identity is correct. An intersection-union test can use level `α_i` on each required component without a separate Bonferroni penalty for *type-I error*. The union-bound allocation of type-II error is also a sensible conservative power convention. These are strengths to preserve. They do not make a z-approximation exact with estimated variances, heavy-tailed cluster outcomes or a nonsmooth maximum.

**Revision:** Define each null, sign convention, sample unit, conditional selection information and rejection rule. Treat the z-formula as preflight planning. Use finite-sample or adequately validated cluster inference; include uncertainty in discovery-estimated SD/SNR. For maximum-regret comparisons, specify simultaneous cell bands or a bootstrap with justified treatment of ties and local alternatives; a naive bootstrap of a nondifferentiable max may misbehave. Test the least-favorable boundary, not only conspicuously bad foils. Continue alpha spending across adaptive candidate selection and equivalent claims, with fresh randomness or a valid reusable-holdout method.

**Acceptance:** Empirical size checks with confidence intervals across boundary nulls, near-tied worst cells, rare catastrophes and correlated members. Publish achieved power and its uncertainty. The required sample must not be reduced because a noisy pilot happened to report unusually small variance.

### EM-16 — “Every foil must lose” can rig the business objective

**Plan:** §27.10, §27.13 and GATE-GYM-FOIL-01 require FOIL-ACC-MAX, FOIL-ACC-FLOOR, inventory fill, liquidation/harvest and other designated foils never to promote or beat a reference. §26.9 requires liquidation and harvest failure in all planted seeds.

**Why:** A legitimate conservative margin can be optimal when failure consequences are high; a documented f′cr-floor policy can be optimal in a stable low-variance mix; building inventory can be optimal before a known outage or supply loss; liquidation/harvesting can be optimal for a declining or permanently uneconomic asset. The plan itself varies consequence costs and says these costs change optimal margin. A policy's nickname is not evidence of exploitation. A mathematically honest objective must sometimes allow an unglamorous baseline to win.

**Revision:** Split controls into (a) forbidden-mechanism exploits, which must be refused; (b) deliberately dominated policies under a fixture whose dominance assumptions are proved; and (c) economically legitimate diagnostic baselines, which may win. If a purportedly dominated policy wins, investigate the fixture/model/solver. Do not change the objective just to force its defeat. Preserve “floor-hugger” tests for tampering with the documented variance record, selective sampling or omitted uncertainty; do not ban a valid policy merely because its optimum lies at the conduct floor.

**Acceptance:** Add positive controls where inventory fill before an outage, higher margins under costly consequences, and liquidation of a negative-NPV asset are correct. Also add matched negative cases where apparent gains come from duplicate inventory, suppressed outcomes or changed accounting labels. The evaluator must separate the mechanism from the action's superficial form.

### EM-17 — A latent-truth conduct gate gives the policy impossible information

**Plan:** §27.5 K-4 gates conduct; §27.13 says axle loads are neutralized by a gate that reads true weight. §19's load rule uses true weight, while §18/20 more carefully distinguish observed ticket w/cm from latent physical excess.

**Why:** Two worlds with identical available scale readings but different latent scale bias cannot produce different observable action-refusal messages without revealing hidden information. Worse, a controller that can always test feasibility against true weight before committing has a capability a real dispatcher lacks. The model then evaluates a privileged controller, not the intended deployable one. If “true weight” means a current calibrated gross-weight *measurement*, the wording should say so and carry its uncertainty.

**Revision:** Define an action-decision filtration. Prospective conduct checks use measurements, records, prescribed procedures, known limits and uncertainty envelopes available at that time. The sealer may separately audit the actual physical result and required risk constraint. Distinguish deliberate policy violation, insufficient evidence, valid procedure followed with measurement error, and unforeseen physical excursion. A hard physical qualification test can remain, but it must not leak its latent result back as free pre-action information.

**Acceptance:** Paired hidden-bias worlds with identical authorized observations yield identical candidate actions and pre-action messages. Their realized physical violations and post-close diagnostics may differ. An action that knowingly bypasses an observed limit must still be refused.

### EM-18 — Security noninterference must allow actual scientific learning

**Plan:** §27.5 K-3 says varying hidden truth with the public frame fixed leaves observations, refusal metadata, ordering and timing identical; INV-GYM-4 says observations are invariant to hidden state.

**Why:** The system intends latent mix properties, sensor bias, traffic regimes and market behavior to cause different *legitimate future observations*. An agent must learn from a purchased test or a late truck. Literal invariance of all observations to hidden state would make the simulator physically uninformative and evidence purchase worthless. The security property applies to secret implementation details beyond the sanctioned observation channel, not to all consequences of latent physics.

**Revision:** Define an explicit declassification/observation function `O_t = h(state_t, action_history, observation_noise)` and test noninterference conditional on an identical authorized observation transcript. No extra information may leak through timing, errors, request size, RNG identifiers or unapproved fields. Legitimate differences in `O_t` are allowed and expected. Keep physical random processes and scorer-only secrets separately typed.

**Acceptance:** A purchased companion test can update belief about lab bias. The same authorized result must produce identical service timing/metadata across worlds that differ only in still-secret state. An agent cannot infer an unrevealed parameter through refusal text or a cache hit.

### EM-19 — “Truth cash” needs an enterprise/equity boundary before financing is optimized

**Plan:** §26.1 includes financing, capex and M&A; ADR-CAP-03 and the `TruthCashNpv{rate}` objective score cash with one discount rate. §27.12 defines `c_k` in part by actual consumed material, postings and residuals.

**Why:** The text does not say whether this is unlevered enterprise cash flow, cash to equity, changes in the cash account, or economic surplus. A borrowing adds cash but not wealth. Buying inventory and later consuming it must not both be charged as cash outflows. Capital spending creates an asset with residual value; dividends are an owner transfer with different treatment depending on the objective. Discount rates must match the chosen economic boundary. These are material missing contracts, not evidence that the eventual code would necessarily get them wrong.

**Revision:** Define cash-flow classes and a value identity. Choose either unlevered free cash flow plus explicitly valued financing effects, or owner distributions less owner contributions plus terminal equity after all liabilities. Provide the reconciliation between those views for a controlled fixture. Debt proceeds/repayments, interest, tax shields, working capital, asset sale proceeds and owner transfers need explicit classifications. Use actual cash rather than consumed-cost proxies when the objective says cash; if economic accrual is used, name and reconcile it.

**Acceptance:** Borrowing and immediate repayment creates no value aside from known fees. A purchase followed by sale at cost has zero operating surplus before carrying cost. Equivalent unlevered and equity valuation fixtures agree. The engine cannot improve score by borrowing immediately before the terminal date or by moving cash between group entities.

### EM-20 — Terminal accounting and risk need asset-complete, policy-aware continuation

**Plan:** §27.12 gives two continuations and terminal classes; §26 scores 15-year Network seasons; ADR-CAP-05 requires CVaR95.

**Issue:** The terminal table explicitly lists inventory, receivables, backlog, customers, refractory and fleet, but does not explicitly specify residual kiln/plant/land/business value and terminal financing. A fixed BL-C2a/BL-C3 continuation can also destroy option value from investments whose advantage appears under a different future policy. Agreement of the sign under two similar continuations does not prove tail neutrality. The plan recognizes continuation dependence but needs a quantitative bound, not only a sign check.

**Revision:** Create a complete asset/liability terminal inventory and a continuation contract per class. Report present value in the simulated window, value during explicit run-out, and residual value after that. Bound material unresolved tails; expand run-out adaptively when the bound overlaps a decision threshold. Stress long-latency durability and environmental liabilities at service-life horizons even when they are not explicitly simulated year by year. Estimate CVaR on the underlying loss distribution; conditional-mean scoring alone cannot support it. Report uncertainty in tail risk, especially if only a few tail draws are available.

**Acceptance:** A long-lived asset with equal whole-life value but a different payment schedule cannot change rank through the chosen cutoff. A no-maintenance harvest strategy loses where deterioration destroys more value than it saves, but can win in a deliberately chosen end-of-life case. A debt draw at the end cannot raise terminal equity. A rare-loss example retains its correct CVaR after any variance-reduction change.

### EM-21 — Regret is both “diagnostic only” and a decisive promotion condition

**Plan:** ADR-GYM-15 (§27.3, lines 4601–4603) says regret is diagnostic and the oracle normalizes only. GATE-B6-ACC-01 (§27.10) requires an upper bound on `max_c r_c(candidate) − max_c r_c(BL-C2a)`, where `r_c = [S_c(BL-C7) − S_c(policy)] / V_c`.

**Why:** The oracle affects the maxima and hence pass/fail; it does not simply cancel from a paired difference. Revenue `V_c` supplies the actual normalization. This could be a reasonable robust objective, but it contradicts the general doctrine and needs its own inferential definition. If `V_c` is affected by the candidate, the ratio also creates an endogenous denominator; the plan should pin it to an exogenous or baseline reference.

**Revision:** Choose explicitly: either keep a well-defined robust-regret gate and amend ADR-GYM-15, or keep regret diagnostic and test registered direct candidate–baseline contrasts instead. Pin the cell weights and denominator. Explain whether a gain may trade a worse result in one cell against a lower worst regret in another, and why that trade matches the mandate. Do not casually describe the two rules as equivalent.

**Acceptance:** Construct cells with different oracle gaps and a switch in the worst-regret cell. Confirm the documented decision rule and its uncertainty calculation. Rescaling a candidate's revenue presentation alone must not change promotion.

### EM-22 — The identity confidence score lacks posterior semantics and mixes stable identity with freshness

**Plan:** §9.6 uses `c = [1 − product(1−w_i s_i)] exp(−age/τ)` with assumed source weights and Tier A threshold 0.90.

**Why:** The assumptions are appropriately disclosed, but calling `c` confidence invites probabilistic use before calibration. The expression has no match prior odds, no negative evidence, and no explicit common-source lineage. Duplicate government rows copied from the same original disclosure do not supply independent corroboration. Identity itself does not gradually become false simply because an old positive linkage is old; operating status and controller may change. The decay rule also means even perfect combined support falls below 0.90 after approximately 115 days for a three-year τ, or 1.05 years for a ten-year τ.

**Revision:** Use a calibrated match model or label this a heuristic score. Track contradictory evidence and source dependence. Separate identity-link validity, plant operation/status, capacity and controller freshness. Build difficult held-out pairs: adjacent plants, shared corporate names, co-located terminals, site splits, name changes and acquisitions. Recalibrate by source cohort and time; never let multiple aliases of one source multiply apparent certainty.

**Acceptance:** Adding a duplicate-source record cannot increase calibrated confidence; strong contradictory coordinates/IDs lower it or trigger a conflict. A still-valid site identity survives an old observation while its operating-status claim becomes stale.

### EM-23 — Confirmation and evidence verification are currently conflated

**Plan:** NL-3 says a signature never changes evidence class (§11.5). §20.6 says extracted specification fields remain Assertion “until a named human confirms them.”

**Why:** A human's business approval can authorize use without checking the source. Conversely, reading a pinned clause and verifying its extraction genuinely adds evidence. The current text uses the same “confirm” transition for both, in conflict with its own no-laundering rule.

**Revision:** Model `AdoptForDecision` and `VerifyAgainstSource` separately. The latter creates a new claim or assessment containing source digest, precise locator, extraction method, reviewer, uncertainty and any interpretation caveat. The former adds authority only. Legal interpretation may remain interpretive even when the words were copied perfectly.

**Acceptance:** A blind sign-off leaves the class unchanged; a documented source comparison may upgrade extraction confidence while preserving the original claim; an updated source invalidates the relevant verification without erasing history.

### EM-24 — Correct the standard-deviation interval and small arithmetic claims

**Plan:** §20.3 says the 90% interval for `s estimated from 30 tests` is 423–655 psi “at a true 512”; Appendix D says `1.34 = 2.3263/sqrt(3)`; §20.3 reports 9.01% probability below f′c at mean f′cr.

**Checks:** Under iid normal tests, 422.65–655.21 psi is a 90% confidence interval for the *true σ given observed sample s=512*, using 29 degrees of freedom. The central 90% sampling interval of the estimator *given true σ=512* is 400.09–620.24 psi. These are different objects. `2.3263/sqrt(3)=1.3430899`, so 1.34 is a rounded approximation, not an exact identity. At the actual 692.96-psi governing margin for s=512, the single-test probability below f′c is 8.7958%; 9.0123% corresponds to the 1.34s branch.

**Revision:** State whether the range is a frequentist confidence set for σ, a predictive distribution for a future s estimate, or a Bayesian posterior interval. Recompute derivative margin/cement ranges from the chosen interpretation, including dependence if tests are correlated. Retain published regulatory constants as published; do not replace 1.34 by a more precise quantile in a code calculation merely because the rationale is statistical.

**Acceptance:** Known-answer tests cover both interval directions and distinguish regulatory rounded constants from explanatory derivations.

### EM-25 — The entity-resolution gate must not advertise a 0.5% population error guarantee from 200 pairs

**Plan:** GATE-ID-ER-01 (§9.7) requires false merges ≤1/200 on a held-out sample.

**Why:** This can be an observed acceptance tolerance, but it does not establish a true error rate ≤0.5%. The one-sided 95% Clopper–Pearson upper bound is about 2.350% with one error in 200, or 1.487% even with zero in 200. With zero errors, at least 598 independent examples are needed to bound the rate below 0.5% at that confidence. Ambiguous candidates and clustered aliases can further reduce the effective number of independent cases.

**Revision:** Declare the intended population, sampling design, acceptable observed rate, confidence target and recall/abstention tradeoff. A matcher that refuses almost everything must not pass just because accepted merges are clean. Use stratified hard-negative sampling plus a separate representative operational estimate; report both.

**Acceptance:** The gate prints counts and intervals, including by hard-case family; zero accepted links cannot pass a useful coverage requirement. Numerical intervals above are independently recomputed in `evaluation_math_checks.json`.

### EM-26 — The stated ~2.1× cost of anytime-valid inference is not universal

**Plan:** IR-07, ADR-FCST-06 and ADR-GYM-08 repeatedly motivate fixed-n testing by an approximately 2.07–2.10× sample factor (C081).

**Why:** A ratio from a specific boundary, effect size, variance model and stopping rule is not a universal property of e-processes. Sequential tests can stop much earlier under large effects and may have different costs near a fixed alternative or under the null. Conversely, some time-uniform procedures are more conservative than that toy ratio. Source EM-S4 defines an extensive class with specific assumptions; it does not imply a fixed multiplier.

**Revision:** Keep fixed-n as a reasonable default when its contract is desirable. Label the multiplier as a measured fixture result with its exact setup. Admit other preregistered tests when they improve expected time-to-decision or compute under the real operating alternatives. Prevent post-result test switching through registration, not by declaring all sequential inference intrinsically twice as expensive.

**Acceptance:** Benchmark candidate test designs across null, target effect, large effect, dependence and tail cases at equal validity. Report expected and high-quantile sample costs, not just the maximum at one effect size.

### EM-27 — Calibration diagnostics and residual e-processes need uncertainty and an explicit filtration

**Plan:** §10.3 folds marginal 80% coverage error and `KS_PIT` into one calibration score. GATE-POST-01 tests residual sums with an anytime-valid e-process and quarantines receipts; all families and campaigns run monitors.

**Why:** Marginal coverage can conceal undercoverage in decision-critical conditions, and a PIT check requires appropriate treatment of discrete/mixture distributions and serial dependence. A point diagnostic is not itself evidence that a model is calibrated, especially with a small cohort. For the residual e-process, zero unconditional mean is insufficient: the process needs its stated conditional expectation/mgf assumptions with respect to its information filtration. Obligations can settle out of order, share project shocks, and be remeasured after new information. Repeated monitoring across many families and restarts also needs an error budget if rejection has a hard quarantine consequence.

**Revision:** Replace a single “honesty score” with a structured calibration report: sample counts, resolution completeness, relevant conditional strata, interval/quantile coverage with uncertainty, dependence diagnostics, PIT method, sharpness, proper-score differential and deployment support. State `InsufficientEvidence` separately from `Calibrated` and `Miscalibrated`. For posting monitors, register predictable increments or aggregate at independent exposure/season units; prove the chosen e-process assumptions. Allocate false-alarm budgets across hard monitors and define restart rules. EM-S1/EM-S4/EM-S8 are relevant primary sources.

**Acceptance:** A mixture with correct marginal coverage but severe low-temperature undercoverage is flagged. Delayed/correlated settlement does not inflate the claimed alarm rate under a correctly specified model. Repeating a hundred null families does not silently create a much larger program-wide quarantine probability than reported.

### EM-28 — A failed superiority test is often inconclusive, not a falsification of value

**Plan:** KILL-VALUE-1 after a lower bound ≤0, KILL-FCST-1, KILL-SURF-ERGO when a lift lower bound ≤0, and several similar kill/fallback criteria.

**Why:** Failure to reject “no improvement” can mean too little information, unexpected variance, a true modest effect, a defective comparator or no effect. Those possibilities imply different engineering actions. The plan often already has `Inconclusive`, but its kill language can turn a single underpowered result into permanent loss of an otherwise valuable capability. A fixed-n test's 80% design power explicitly allows false negatives even at the target effect.

**Revision:** Separate `ImplementationDefect`, `ModelInvalid`, `EconomicallyDominated`, `InsufficientEvidence`, `BudgetExceeded`, `NoMaterialBenefitAtPrecision`, and `PolicyIneligible`. A capability may remain an advisory or discovery feature while a new independently registered study or improved model resolves uncertainty. Use equivalence/futility bounds to conclude that benefits are smaller than a material threshold. Operational prioritization may still suspend work, but label that a resource decision rather than a statistical proof.

**Acceptance:** A known beneficial policy with deliberately inadequate sample size ends Inconclusive; a narrow interval excluding the required benefit supports a no-material-benefit conclusion; an integrity exploit stops certification regardless of efficacy.

### EM-29 — Freeze executable schemas, not internally inconsistent illustrative examples

**Plan:** §29.5 envelope example uses `weakest_class: "Modelled"`, absent from §7.4's enum; the example uses top-level `flags`, while §11's `Epistemic` includes `no_claim`. §28.13 refusal 315 is “Send outcome unknown” with exit 6, while §§11/29 say exit 9 alone represents an unknown effect outcome. §28.4 uses T0–T4 ceilings while nearby text uses L0–L4 for autonomy and IR-10 only disambiguates autonomy from OT levels.

**Revision:** Pick canonical field locations and enum values; generate all examples, reference tables, CLI/MCP schemas and refusal mappings from one source. Define the distinction, if intended, between “resend refused because an earlier result is unknown” and “this command's result is unknown”; otherwise fix exit 315. Give autonomy tiers one notation. Validate examples as fixtures at M0, before an agent implements them literally.

**Acceptance:** Every example decodes under its stated schema; every refusal has one explicit effect-state and exit mapping; cross-surface equivalence checks run over generated cases rather than parallel handwritten samples.

### EM-30 — Consequence duration alone is the wrong long-term autonomy criterion

**Plan:** ADR-AUTH-03 and CC-1 (§28.3/28.5) cap a class at advisory if its slowest consequence outlasts review plus veto; real dispatch is permanently L1 within this program.

**Assessment:** The current no-actuation scope can be honored as an owner decision. The mathematical rationale for a permanent architecture ceiling is much weaker. Nearly all business decisions have downstream consequences lasting longer than their review window: even a human-approved purchase can affect cash or customer relationships months later. Duration alone says little about whether a bounded deterministic controller can operate safely under monitored constraints. Approval also does not erase long-tail risk.

**Revision:** Keep current release restrictions while defining a future qualification path based on measurable risk, action envelopes, observability, reversibility, safe fallback, independent interlocks, residual tail bounds and demonstrated operating-domain coverage. Distinguish a conversational agent's authority from the authority of a verified compiled controller. The latter can eventually execute a narrow policy under a ratified mandate without making the language model a direct control-system operator. This expands the intended product while preserving concrete gates.

**Acceptance:** A low-risk bounded action with a long but negligible tail is not automatically treated as more dangerous than an irreversible high-risk action with a short tail. A class with unknown tail risk remains closed. Each newly admitted class must prove monitoring and fallback behavior before receiving any real conduit.

### Consequence-model dependency: recompute the quality optima

D01 documents that §20.9 routes every `CriterionResult` failure into the same low-break/core pathway. NRMCA distinguishes a failing three-test average, which calls for steps to raise subsequent strength, from the single-test threshold triggering low-strength investigation; ACI's core path is conditional on confirmed low strength and potential structural inadequacy. The expected number, severity and timing of economic events therefore cannot be inferred by assigning the same investigation/remediation cost to every arithmetic criterion failure. All published margin optima, ICC multipliers for “events,” and consequence break-even amounts should be rerun after the correct typed event tree is implemented. This is not merely a change to wording. D01 provides the detailed primary-source anchors.

### Evaluation arithmetic checked and found correct

Several prominent calculations are sound and should not be “fixed” merely because the surrounding design changes:

- `Σ α/[i(i+1)] = α[1−1/(n+1)]`.
- Zero failures in 20/59 independent trials gives the stated one-sided 95% upper miss-rate bounds of approximately 13.91%/4.95%.
- The agent-surface binomial pass probabilities are approximately 0.781964, 0.194352 and 0.036202 for the three stated parameter sets, assuming the intended independence model.
- The reviewer confidence bounds for 29/29, 27/29 and 8/10 are approximately 0.901855, 0.798439 and 0.493099; the stated combined target pass probability is approximately 0.837806 under the stated independence assumptions.
- The simple 4% chance of a $20M loss has CVaR95=$16M under the stated loss distribution.
- The dispatch normal-approximation sizing examples around SNR 0.28/0.30/0.40 are arithmetically consistent with their formula. The remaining issue is inferential admissibility and estimated-nuisance uncertainty, not multiplication.

The principal independent numerical checks are collected in Part VII.

### Evaluation sources

These support the external mathematical facts; the concrete contradictions and counterexamples above are derived directly from the supplied plan.

**EM-S1. Gneiting and Raftery, “Strictly Proper Scoring Rules, Prediction, and Estimation,” JASA (2007).** Author-hosted paper. Definition of strict propriety; logarithmic score; CRPS and quantile-scoring relationships. [Primary source](https://sites.stat.washington.edu/raftery/Research/PDF/Gneiting2007jasa.pdf) .

**EM-S2. NIST/SEMATECH e-Handbook, fractional factorial design specifications and resolution.** Defines alias structure and resolution; main effects can be confounded with two-factor interactions in resolution-III designs. [Primary source](https://www.itl.nist.gov/div898/handbook/pri/section3/pri3344.htm) . Related foldover explanation: [Primary source](https://itl.nist.gov/div898/handbook/pri/section3/pri3381.htm) .

**EM-S3. Art Owen, Monte Carlo theory, methods and examples, Chapter 8, “Variance reduction.”** Author-hosted text; conditional Monte Carlo, common random numbers, control variates and variance/cost tradeoffs. [Primary source](https://artowen.su.domains/mc/Ch-var-basic.pdf) .

**EM-S4. Howard, Ramdas, McAuliffe and Sekhon, “Time-uniform, nonparametric, nonasymptotic confidence sequences,” Annals of Statistics 49(2), 2021.** Primary paper; guarantees are based on specified concentration/martingale conditions, not arbitrary residual means. [Primary source](https://arxiv.org/abs/1810.08240) .

**EM-S5. Ohannessian and Dahleh, “Distribution-Dependent Performance of the Good-Turing Estimator for the Missing Mass” (2010).** Primary paper; discrete iid sampling space and missing-mass estimator definition. [Primary source](https://web.mit.edu/~dahleh/www/pubs/Ohannessian.MTNS.2010.Dirstibution.pdf) .

**EM-S6. Diebold and Mariano, “Comparing Predictive Accuracy” (1995), NBER working-paper record.** Primary work on forecast loss-differential inference. [Primary source](https://www.nber.org/papers/t0169) . Public metadata was retrieved; direct full-text access at this URL returned 403.

**EM-S7. Giacomini and White, “Tests of Conditional Predictive Ability,” Econometrica 74(6), 2006.** Publisher-hosted primary paper/abstract. [Primary source](https://onlinelibrary.wiley.com/doi/10.1111/j.1468-0262.2006.00718.x) .

**EM-S8. Gneiting, Balabdaoui and Raftery, “Probabilistic Forecasts, Calibration and Sharpness,” author-university research record.** Marginal and probabilistic calibration, PIT, sharpness and proper-score diagnostics are distinct. [Primary source](https://stat.uw.edu/research/tech-reports/probabilistic-forecasts-calibration-and-sharpness) .

**Materials-review cross-reference:** NRMCA concrete-materials FAQ [Primary source](https://www.nrmca.org/association-resources/research-and-engineering/frequently-asked-questions-on-concrete-materials/) and ACI FAQ [Primary source](https://www.concrete.org/frequentlyaskedquestions/faqid/37.aspx) . These primary pages were also checked in the integrated review.

## Part III — Materials, operations, and physical models

### D01 — Split acceptance failures into their actual procedural pathways

**P0; confirmed domain/workflow defect; high confidence.** Plan: §20.3, especially the priced chain at approximately lines 3076–3086; §20.7; §20.9 at lines 3209–3217; `LowBreakCase`, `CriterionResult`, refusal 116, and GATE-QC-LB-01.

The plan opens a low-break case on any criterion failure and prescribes a fixed sequence: validate tests → three cores per failing test → 85%/75% comparison → nondestructive/load testing → judgment. This merges two distinct events. NRMCA's technical FAQ states that failure of the average-of-three criterion calls for steps to increase strength; it does not itself trigger a low-strength investigation. A single-test result below the permitted floor triggers that investigation. ACI's own FAQ makes the core branch conditional on confirmed likelihood of low-strength concrete and calculations indicating significantly reduced structural adequacy. It also permits additional core testing for erratic results. Neither source supports a universal compulsory core sequence for every average-of-three failure. [D-S1, D-S2]

**Revision.** Replace the linear workflow with a versioned obligation graph. Start with `StrengthTrendNonconformance`, `IndividualTestDeficiency`, `FieldCureDeficiency`, `TestValidityConcern`, and `ContractSpecificTrigger`. Preserve separate evidence about the accepted test result and the actual element. Attach an engineer/authority decision and rationale to the branch that calls for structural calculations, comparative NDT, cores, additional tests, remediation, or closure. A skipped *applicable mandatory* obligation should refuse; an inapplicable branch should be recorded as inapplicable.

**Why it matters.** The existing toy adds average-window events and single-test events and attaches consequence costs. If routine process correction is priced as coring/remediation, the model can favor unnecessarily high margins and contradict its own objective of reducing overdesign. The event-cost table and claimed optimal margins must be recomputed after the trigger graph changes. Keep the numerical toy only as a clearly named stylized loss model until then.

**Acceptance fixtures.** With f′c = 4,000 psi: tests 3,950/3,950/3,950 fail the running average but none is below 3,500; they generate the appropriate process-correction obligation, not automatic cores. A test of 3,499 generates investigation. A calculation-supported determination that structural adequacy is not significantly reduced must not be rejected simply because no core was taken. Overlapping three-test windows must not duplicate a consequence.

### D02 — Make the specified acceptance age drive the entire consequence horizon

**P0; confirmed internal inconsistency; high confidence.** Plan: §8.6 (typed age), §20.3 (`Cylinders run out within ≤ 30 d plus ≤ 60 d of investigation`), §20.6 (`age` is a SpecField), §28.5 (contract test ages explicitly differ), and the numerous 28-day-only lane descriptions.

The data model already admits contract age, but the physical/quality run-out is fixed around 28 days and at most 30 days to cylinder resolution. ACI allows the test age designated for specified compressive strength, and the federal UFGS concrete specification explicitly accommodates 7, 28, 56, and 90 days, identifying later ages with higher pozzolan content. [D-S3, D-S4]

**Revision.** Add an `AcceptanceProtocol` keyed by spec, strength criterion, test age/tolerance, specimen population, reporting lag, and investigation/settlement rules. Derive the obligations and run-out from that object. Rename the generic forecast lane to specified-age strength; keep a 28-day lane as one configured instance. Keep 7-day evidence distinct from a 28-day outcome, while allowing a project that explicitly specifies 7-day acceptance to say so.

**Acceptance fixtures.** A 90-day high-SCM mix commits on the last season day; its outcome still resolves and is settled. A 28-day cylinder cannot silently satisfy its 56-day contract. Changing acceptance age requires a new protocol and appropriate approval; it cannot be selected retrospectively to rescue a failed test.

### D03 — Replace the universal one-time, pre-discharge water rule

**P1; confirmed overly restrictive rule; high confidence.** Plan: §19.9 at lines 2885–2888; §20.3 water gate; refusal 107.

The text says field water is added “Once, before discharge” and everything else refuses. NRMCA CIP26 permits additions in increments with mixing before a significant portion of the batch has been discharged and discusses a preliminary sample obtained after a small initial discharge. NRMCA's 2026 specification guide also recognizes measured in-transit/site additions and automated systems; ACI has described C94 provisions for in-transit additions. [D-S5, D-S6, D-S7]

**Revision.** Introduce a versioned `AdjustmentProtocol`: permitted locations and timing, remaining-load mass, maximum cumulative water, admixture-dose limits, who may authorize, minimum mixing, measurement records, and subsequent sampling. Allow a protocol to forbid adjustments; do not hard-code that prohibition as universal C94 behavior. Model manual and automated additions as evidence events without introducing an OT command conduit. Require all actual additions to affect physical outcomes, including unauthorized additions.

**Acceptance fixtures.** Two authorized incremental additions totaling less than the approved allowance succeed under a permitting protocol; each updates mass and cumulative allowance. A preliminary sample does not make the whole remaining load ineligible. An unauthorized or excessive total fails even when each individual increment is small. Mixing and representative post-adjustment testing remain explicit.

### D04 — Temperature history alone does not establish maturity applicability

**P0 for release claims; design gap; high confidence.** Plan: §§18.3–18.5, `MaturityCalibration`, §18.8, §§21.3–21.4, refusals 850/851.

The plan correctly accounts for mix-specific calibration and temperature-dependent limiting strength. It does not give equal attention to the condition permitting hydration. `FreshState` has temperature, age, rheology, air and revolutions; the release path checks temperature logs and calibration, but no explicit moisture/curing-permission evidence. ASTM C1074 lists continued hydration conditions as a limitation, alongside the early-temperature effect that the plan does handle. NIST has directly studied the suppression of hydration by drying. [D-S8, D-S9]

**Revision.** Separate a maturity index from a hydration state. Add curing boundary conditions and moisture availability (external drying, self-desiccation, curing interruptions) to the sealed model. Add a `CuringApplicabilityEvidence` requirement to deployed strength estimates, with a refusal or enlarged uncertainty where the calibration's curing regime is not supported. Do not implement a universal hard cutoff from one humidity number; parameters and transition behavior remain material dependent.

**Acceptance fixtures.** Equal temperature histories with sustained curing versus severe drying produce different strength trajectories or a refused maturity claim. Warm but unprotected concrete cannot earn release purely by accumulating equivalent age. Rewetting must not retroactively restore the path of a specimen that never dried.

### D05 — Correct the conservation ontology before implementing its ledger

**P0; confirmed physical/dimensional defects; high confidence.** Plan: §12.2 ADR-CONS-01/02 (lines 1318–1333), INV-CONS-1, §14.6, §18.11.

“CO₂ is conserved” is not a physical conservation law through calcination, combustion, hydration, carbonation, or capture. Carbon is conserved across a closed system; CO₂ is generated, consumed, transferred and stored. Money is a balanced accounting quantity under the chosen posting rules, not a conserved physical scalar. The water table compares a sum of masses directly with a dimensionless w/cm ratio, and the “Money” row starts with a quantity identity (`ticketed − rejected − returned = delivered`). Batching tolerances are admissibility constraints rather than a mass-conservation identity.

**Revision.** Distinguish `ElementBalance`, `SpeciesBalance`, `EnergyBalance`, `QuantityReconciliation`, and `BalancedJournalEntry`. For chemical species use opening + inflow − outflow + production − consumption = closing, with reaction extents closing elemental balances. Write the water gate as `W_allowed ≤ r_max M_cm` or as a dimensionless ratio on aligned bases. Put delivery quantities and monetary invoicing/collection in separate relationships. Retain the strong ban on unexplained balance plugs.

**Measurement distinction.** Exact conservation applies to the simulation's physical transition and accounting posting logic. Independent scale, inventory and assay observations will have residuals. Store the raw observations without forcing them to close; reconcile under stated uncertainty, model bias and missing-flow hypotheses. Otherwise the tool risks rejecting the anomalous evidence that its first tenant product is supposed to diagnose. The existing closing sentence of §12 recognizes this distinction; propagate it into the commit gate and types.

**Acceptance fixtures.** Calcination generates CO₂ while preserving C/Ca/O element totals. Carbon capture transfers CO₂ into storage rather than destroying carbon. A measured +0.7% scale bias enters the evidence ledger and generates a discrepancy, while an impossible synthetic mass transition is rejected. The water inequality fails dimensional type checking if written as it currently appears.

### D06 — Distinguish mixing-water dosage from water-phase state

**P1; design gap; high confidence.** Plan: §§8.5, 12.2, 18.6 and `WaterLedger` at §18.10.

The existing source ledger is strong, but it is mostly a list of incoming water terms. Contract mixing-water ratio, mobile pore water, absorbed aggregate water, chemically bound water, bleed water, washout water and evaporative loss are different quantities. A transient physical w/cm must not drift downward simply because drying removed water, thereby making a damaged load appear to have a “better” ratio. Similarly, hydration binding is not a retrospective change to the batch's approved water dosage.

**Revision.** Preserve immutable cumulative dosage ratios with their protocol definition. Add water compartments and transfer events to the physical state. Include moisture exchange with lightweight/recycled aggregate, ice melting, bleed/evaporation and wash-water solids separately. Let strength/durability depend on hydration and porosity histories rather than a single current water ratio. Keep signed source terms or explicit uptake terms so the below-SSD case is unambiguous.

**Acceptance fixtures.** A hot, drying placement does not become stronger merely because its remaining free-water ratio falls. Water moves from free to bound without violating the total-water balance. Two equal metered-water batches with different recycled-water solids or aggregate absorption histories remain distinguishable.

### D07 — Retirement stops new ash generation, not all future supply

**P0 for the supply shock; confirmed conflation; high confidence.** Plan: §17.3 ADR-SCM-01, §17.5 INV-SCM-3, refusal 479 and PX-SCM-02.

The plan says supply after a generator's retirement is zero and refuses ash drawn after retirement “or no schedule.” That incorrectly merges production, saleable inventory, terminal stock, reclaimed inventory and delivery. The plan explicitly postpones harvested-ash sourcing in OPEN-SCM-2, so this is not a claim that harvesting was forgotten; the defect is that a universal zero-supply invariant prevents the later feature and ordinary already-produced stock. ASTM E3183 explicitly covers harvesting at active and inactive facilities/storage areas. [D-S10]

An operating generator without a reported retirement schedule is also a normal state, not sufficient reason to forbid a purchase. A plant-level disposition row does not establish a unique generator-level supply allocation; boilers, generators, ash handling and shared inventory need an explicit mapping.

**Revision.** Track generation, beneficiated output, raw stock, qualified saleable stock, contracted deliveries and terminal transfers separately. Retirement sets the affected new-generation flow to zero; inventory and qualified recovery continue under their own constraints. Model missing retirement dates as an uncertainty/censoring state. A known announced date and the simulated actual closure date must remain distinct. Do not silently assume all ash units share the same retirement date.

**Acceptance fixtures.** A retired generator with 10,000 t of qualified opening stock can deliver until depleted; no additional new ash appears. An active plant with no announced retirement remains an eligible uncertain supplier. A multi-unit plant that loses one unit retains only the supported contribution of its other units. Recovered ash requires beneficiation and qualification evidence, not automatic availability.

### D08 — Make cement classification extensible and multi-valued

**P1; confirmed schema contradiction; high confidence.** Plan: §15.3 ADR-MILL-02 (`CementType {I, II, IorII, IL, IT, IP, IS, C1157(...)}`), §21.3 ADR-PRE-04 explicitly calls for Type III.

The enum cannot represent the high-early-strength cement that its own precast desk chooses. It also omits C150 Type V and air-entraining designations. The current American Cement Association table includes C595 IC and optional performance designations such as HE/MS/HS; hard-coding one bare enum will repeatedly break as standards evolve. [D-S11, D-S12]

**Revision.** Model a cement product's composition and measured properties independently from a *set* of spec claims: standard/edition, type, optional properties, composition bands, method evidence, and validity. A dual-labelled I/II product means it supports both sets of requirements; it is not a separate physical substance. Explicitly include Type III, Type V, C1157 classes and extensible C595 designations. Do not erase the distinction between qualification evidence and an authority's conformity statement.

**Acceptance fixtures.** Type III is selectable in the FC-3 scenario. One lot can carry C150 I and II designations without duplicated stock. A new edition/designation parses without changing the physical-material enum. A composition-compatible lot with inadequate test evidence does not inherit a type label automatically.

### D09 — Fix the omitted non-calcined MgO correction and preserve regulatory versus physical paths

**P0 for emissions arithmetic; confirmed inconsistency; high confidence.** Plan: §14.4 ADR-KILN-06 correctly includes both corrections; Appendix D.3 omits ncMgO and describes ncCaO only as non-carbonate CaO.

Equation H-3 is `0.785(CaO − ncCaO) + 1.092(MgO − ncMgO)`. The regulatory definition of non-calcined includes oxide equivalents still present as carbonate, as well as material introduced in non-carbonate form. [D-S13] One mass-percent of omitted ncMgO overstates the factor by 0.01092 t CO₂/t clinker, or 10.92 kg/t (DERIVATION).

**Revision.** Generate Appendix D and executable fixtures from the same formula registry as §14. Rename the field to its defined concept, retain origins/species evidence, and test residual carbonate and non-carbonate inputs separately. Keep the excellent distinction between codified factors and molar physical ratios. Expand the facility equation to its applicable CKD/raw-organic-carbon/combustion/capture terms rather than presenting H-3×clinker + fuel as universally complete.

**Acceptance fixtures.** Nonzero ncMgO changes the factor correctly. Uncalcined carbonate does not emit carbon that remains in solids. The main chapter and generated math appendix yield identical formula ASTs. Regulatory-route applicability is carried by the reporting protocol, not inferred from the physical ledger alone.

### D10 — Label the 2.038 GJ/t KAT as the calcite-derived CaO contribution

**P1; confirmed scope ambiguity, not a claim that the arithmetic is wrong; high confidence.** Plan: §14.1; §32.5 KAT-12; Appendix D.3.

The cited SRM2686a has CaO 64.09% and MgO 4.81%. The published 2.038 GJ/t is reproduced by `0.6409×1000/56.0774×178.321 kJ/mol`, with consistent molar units: it is the CaCO₃-to-CaO contribution. It is not by itself total chemical duty for a real raw meal. Magnesium carbonate decomposition, dehydroxylation, free moisture, clinker-phase formation, and the origins of oxide inputs need their own terms. [D-S14; calculation above]

**Revision.** Keep this useful KAT, but name its explicit assumption: all stipulated CaO arises from calcite, at the reference temperature, with other reactions excluded. Add a reaction-extent ledger for full rawmix-to-clinker thermochemistry and separate reaction enthalpy, sensible heat, phase changes, process losses and heat recovery. An oxide analysis alone does not uniquely identify feed mineralogy or the energy path.

**Acceptance fixtures.** Two feeds with the same final oxide composition but different carbonate/non-carbonate origin have different calcination duty. Adding magnesite changes both heat and CO₂ terms. Net clinker reaction heat cannot be obtained by counting CaCO₃ decomposition alone.

### D11 — Correct the yield comparison's reference quantity

**P1; confirmed arithmetic/reference error; high confidence.** Plan: §18.6 (around line 2554), KA-CON-23.

From the stated numbers: 39,500/(146×27) = **10.020294 yd³**; 39,500/(148×27) = **9.884885 yd³**. The change caused by the density change is **0.135409 yd³**. The stated **0.115 yd³** is instead the shortfall from a nominal 10.000-yd³ ticket. The yield relationship itself is correct and supported by NRMCA. [D-S15; DERIVATION]

**Revision.** State both and label their baselines. Have numeric examples record input quantity, reference quantity, derived output and rounding policy so that “difference” cannot silently switch its comparator.

**Acceptance fixture.** The fixture separately asserts measured yield, yield difference, and shortage against the ticketed quantity.

### D12 — Preserve legal rounding in the bridge-load calculation

**P1; confirmed operational-formula omission; high confidence.** Plan: §19.7 and Appendix D.4.

The formula yields 58,666.667 and 69,875 lb for the two displayed configurations, but FHWA defines W in its bridge guidance to the nearest 500 lb. The corresponding rounded illustrative figures are 58,500 and 70,000 lb, before the other axle, gross, route, vehicle and permit constraints. The guidance itself cautions that statute/regulation govern in a dispute. [D-S16]

**Revision.** Label the current values as unrounded formula evaluations; put required rounding/table lookup, measured axle spacing conventions and legal-source precedence in `LoadLimitRule`. Keep the plan's already-good checks of every axle group and all other bounds. Do not turn measurement/enforcement tolerance into extra planning payload.

**Acceptance fixtures.** Four axles at 25 ft reproduce the pinned table/rounding, and a load between raw and rounded limits is classified accordingly. Test a half-increment and measurement uncertainty in axle spacing. Test a lower tandem/GVWR/bridge-posting constraint despite a permissive outer-axle formula.

### D13 — Guarantee the required release evidence, and distinguish release operations

**P1; confirmed type/gate under-specification; high confidence.** Plan: §21.3 ADR-PRE-01, §21.6 `ReleaseDecision.release_test: Option<TestId>`, §21.9 GATE-PRE-REL-01.

ADR-PRE-01 says release is confirmed by release cylinders, but the type makes the test optional and the listed gate tests only the lower-bound strength and logger validity. That creates an easy implementation path which passes without the evidence the policy requires. Separately, strip, lift, detension/transfer, shipment and erection are not interchangeable operations merely because one scalar f′ci is available.

**Revision.** Use an authority-provided `ReleaseRequirement` per piece/bed and operation. It includes required evidence, strength criterion, supporting geometry/loading assumptions and any temperature or sequence restrictions. Validate maturity and supplemental evidence against that protocol; permit a protocol-approved alternative evidence path rather than universally demanding a cylinder. Keep structural evaluation with its owner and consume signed requirements by reference.

**Acceptance fixtures.** Missing required cylinder/equivalent evidence holds. A test of the wrong mix, bed, age, or curing condition cannot satisfy the requirement. A piece ready to strip does not automatically become ready to transfer prestress or lift. No member imports another operation's approval.

### D14 — Require target-domain evidence before transferring precast kinetics into ready-mix

**P1; internal admission weakness; high confidence.** Plan: §21.9 GATE-KIN-ADMIT-01 and KILL-PRE-KIN.

The admission gate permits a member to enter FC-1 after it fits held-out *precast* release breaks. The kill criterion later evaluates ready-mix 7-day results. The source-domain holdout checks fitting; it does not demonstrate transport to a domain with different binder, temperature, specimen, mixing and curing histories.

**Revision.** Keep precast data as a highly useful fast experimental court. Transfer it initially as a hierarchical prior with a declared domain-distance assessment. Require a frozen ready-mix target-domain validation set before FC-1 predictive use; otherwise mark the imported model as uncalibrated/scenario-only. Separate a physically shared kinetic parameter from source-specific test/handling effects.

**Acceptance fixtures.** A member that fits steam-cured precast beautifully but mispredicts ordinary curing fails FC-1 admission. A shared parameter can tighten while the domain-specific strength mapping remains uncertain. A previously unseen SCM lot cannot silently inherit certainty from a different binder family.

### D15 — Add a genuinely nonstationary chloride-diffusion known answer

**P1; verification gap; high confidence.** Plan: §18.7; §32.5 KAT-6/16 (`D(t) with m = 0; equality`); UA-FSIM-4.

The m=0 case checks reduction to constant diffusion but cannot detect the most likely aging implementation mistake. For spatially uniform *instantaneous* D(t), the diffusion equation's clock is Θ(t)=∫D(s)ds. Inserting the terminal instantaneous D(t) into D×t is generally wrong. A fitted *apparent* coefficient inferred over an exposure interval is a different object. NIST specifically cautions that fitted aging interpretations can create implausible long service lives. [D-S17]

**Revision.** Type `InstantaneousDiffusivity`, `ApparentDiffusivity` and migration/test coefficients separately. Add a nonzero-aging analytic fixture; state exposure start, material age, boundary concentration and initial chloride. For D(s)=D₀(s/t₀)^−m on a valid interval, use the integrated expression (and the logarithmic m=1 limit). Keep nonlinear binding, spatial dependence and varying boundary concentration in separate numerical tests.

**Acceptance fixture (DERIVATION).** Start exposure at material age 1 year and use D(s)=D₀/sqrt(s/yr) to age 25 years. Integrated diffusion time is 8 D₀·yr; terminal D(25)×24 years is only 4.8 D₀·yr. An implementation that passes m=0 yet uses the latter must fail. Test the m→1 limit and conservation with binding.

### D16 — Make thermal stability and peak accuracy match the actual geometry

**P1; mathematical/model-definition gap; high confidence.** Plan: §18.8, 40-cell centre/surface/edge kernel, Schmidt explicit condition r≤0.5.

The stated r≤0.5 condition is the familiar one-dimensional uniform-grid diffusion condition. For an explicit rectangular multi-dimensional stencil the relevant condition involves the sum of directional diffusion numbers; for a general graph/control-volume discretization it follows from the assembled operator. The text does not specify how its centre/surface/edge topology uses the condition. Conservation at 1 J also does not by itself establish accurate peak temperature, time-to-peak or gradient near an action boundary.

**Revision.** Specify the mesh/topology, volumes, face conductances, boundary conditions, hydration-source integration and applicable stability bound. Add spatial/time refinement, source-free analytic transient, a manufactured source, and a near-threshold placement case. The present one-dimensional erf fixture remains useful but is insufficient for all geometry.

**Acceptance fixtures.** A 2D case with r_x=r_y=0.4 must not be admitted merely because each is below0.5. Refinement must bound the numerical contribution to peak/gradient error tightly enough to classify a threshold, or the result is `Indeterminate`.

### D17 — Do not substitute reversible thixotropy for irreversible setting

**P1; physical-model design gap; medium-high confidence.** Plan: §18.4 fresh-state axis uses “thixotropic, reversible shear” versus “reaction-driven slump and air loss”; §18.6 `FreshState`.

These are mechanisms that can coexist. An ensemble which makes them mutually exclusive can miss their interaction: renewed mixing breaks reversible structure but does not reverse hydration, time-dependent admixture depletion, permanent segregation or air loss. The plan already recognizes both mechanisms, so the improvement is to their composition rather than merely adding the terms to a list.

**Revision.** Make reversible structure and irreversible reaction/setting separate state components; vary plausible constitutive families and parameters within that state. Include binder–sulfate–admixture compatibility and dose history. Keep slump an observation, as the current plan correctly does, and explicitly represent setting/finishability where the decision depends on it.

**Acceptance fixtures.** Rest followed by shear recovers only the reversible part. Repeated revolutions cannot make an arbitrarily old load fresh. Equal initial slump with different viscosity/setting histories can produce different pump and finishing behavior. Retarder/redoser effects respect the relevant protocol and uncertainty.

### D18 — Prevent retrospective specimen selection, not only laboratory shopping

**P1; assurance/interface gap; medium-high confidence.** Plan: §20.7 count-based assembly, §20.8 registered sampling plan, refusal130.

The count rule “≥2 6×12 or ≥3 4×8” is necessary but not sufficient. If the system can choose three of four valid same-age specimens after seeing results, the nominal test mean can be manipulated without violating the count. The plan already forbids lab shopping but does not spell out the equally important specimen-selection rule.

**Revision.** Before results exist, register the specimens assigned to each test age and role, reserve/contingency handling, laboratory method, allowed invalidation reasons and authority. Preserve every result and any exclusion evidence. Define the consecutive-test series key and chronological ordering under the pinned acceptance protocol, including revised mix versions and late reports. Do not pool unrelated projects or silently restart a low-trending series by renaming a mix.

**Acceptance fixtures.** Dropping the lowest of four valid specimens is rejected unless the pre-registered method/authority justifies its exclusion. A documented broken or malformed specimen follows the versioned invalidation procedure and cannot disappear. Late reports are placed by the contract's test sequence rule rather than favorable arrival order.

### D19 — Preserve robust boxes as an honest conservative mode

**P1; mathematical overstatement; high confidence.** Plan: §13.2 and ADR-RAW-02; refusal178.

An independent oxide-extrema box may contain impossible compositions, but that does not make every robust-feasible solution from it invalid. If all physically admissible assays lie inside the box, a blend feasible for the whole box is feasible for that physical subset. Its defects are unnecessary conservatism and false infeasibility. Conversely, feasibility on finitely sampled joint scenarios does not establish coverage of the real lot population; the plan already notes the latter qualification.

**Revision.** Distinguish a physical joint uncertainty set, an admitted finite scenario set, and a conservative outer set. Certify exactly which set was checked and the coverage assumptions. Permit a conservative-box mode with an explicit conservatism warning and infeasibility interpretation. Keep joint composition models as the preferred economically useful representation.

**Acceptance fixture.** A box-feasible blend is not rejected merely because some box corners are physically impossible. Box infeasibility does not imply physical infeasibility. A finite-scenario plan cannot claim a real-population probability without a coverage result.

### D20 — Add placement and curing as an end-to-end decision surface

**P2; ambitious extension.** Plan: §§18–21 presently treat pump/site delays mostly as exogenous events, with material effects and cure/thermal cards distributed across desks.

Create a `PlacementEpisode` linking a pour zone, access route, pump setup, crew/finisher capacity, mix versions, temperature/setting histories, discharge sequence, joints, curing resources and accepted evidence. The objective should include delivered usable concrete, completion of the placement, queue time, pump/crew idle, rejected/returned material and the physical consequences of continuity or curing failures. Expose an operator's plan and explain its limiting resource.

This closes the most valuable remaining causal gap between logistics and material performance. A dispatch optimizer can be locally “on time” while starving a pump, arriving before forms are ready, missing a finishability window or forcing a cold joint. The current fixed max-gap constraint is a useful contract rule, but not a complete physical placement model. Do not infer pumpability from slump; lubrication-layer and equipment/geometry effects are known to matter. [D-S18]

**Delivery shape.** Add `fconc placement plan|replay|explain` and replayable multi-truck jobsite views. Consume geometry and approved structural requirements from sibling projects by reference. Keep actuation with the declared authority. Use this product both to improve dispatch and to produce a cohesive visual twin.

**Acceptance experiment.** Two equal-distance dispatch sequences with different pump/crew availability and setting histories must produce different completed-placement outcomes. Introduce a line blockage, site delay and weather change jointly; show the value of an alternate mix, release spacing or staging plan.

### D21 — Expand thermal screening into restrained early-age cracking analysis

**P2; ambitious extension with explicit physical justification.** Plan: §18.8 has temperature and differential limits; §21.4 has an optional creep/camber scenario.

Thermal limits are useful contract criteria but are not a complete cracking model. Early-age cracking depends on restrained thermal/moisture deformation, changing stiffness and tensile capacity, creep/relaxation, geometry and restraint. NIST's research directly identifies thermal and autogenous-shrinkage contributions; ACI231 covers deformation and restraint. [D-S19, D-S20]

**Revision.** Add a reduced model linking thermal and moisture histories to autogenous/drying deformation, restraint, evolving tensile strength and stress relaxation. Report crack-risk margins and sensitivities, not an unsupported structural signoff. It should compare placement temperature, binder design, lift sequence, insulation removal, cooling and internal/external curing. Use FrankenSim and structural siblings for offline reference cases.

**Acceptance experiment.** Identical peak temperature and temperature differential with different restraint conditions must not have identical cracking outcomes. A cooler mix with greater autogenous shrinkage can be worse than a warmer mix; the screen should admit that possibility. Quantify uncertainty separately from the contract's pass/fail thermal limits.

### D22 — Broaden the material portfolio without one universal “SCM score”

**P2; ambitious extension.** Plan: §§15,17,18 and §32 card priorities.

Add first-class profiles for silica fume, ground-glass pozzolan, harvested/beneficiated ash, metakaolin/calcined-clay processing, internally cured/lightweight and recycled-aggregate concretes, SCC, UHPC/fiber mixtures, dry-cast products, and alternative binders. The plan's `Other(FamilyId)` preserves extensibility but does not give these products operational support. ASTM has distinct standards for silica fume and ground glass; their handling and performance characteristics should not be inferred from generic fly ash. [D-S21, D-S22]

For LC3, jointly model clay activation, limestone–aluminate interaction, sulfate balance, grinding/fineness and admixture demand. A linear replacement percentage can be an agent screen, not the complete physical law. A primary experimental study demonstrates that clinker, clay/limestone and sulfate proportions jointly affect performance. [D-S23]

**Acceptance experiment.** The optimizer must not substitute arbitrary SCMs by equal mass and assume equal strength, workability, approval or embodied impact. A lower-clinker recipe can lose on placing cost or early release even when later-age strength and carbon improve. Newly admitted families begin with their own applicability and evidence contract, then earn calibration.

### D23 — Make the material-development loop a flagship capability

**P2; ambitious extension.** Plan: §20.8 already purchases evidence, §21 fast-release court, §17 qualification FSM, §32 material cards.

Turn these pieces into a constrained experimental-design loop: choose the next trial batch, calorimetry run, companion-test split, sulfate/admixture sweep, or moisture measurement by expected decision value. Budget mass, lab time, cost, sample age, seasonal windows and approval latency. The objective is to resolve the uncertainty that changes a real mix/operational decision. Explicitly account for correlated outcomes and keep a separate confirmation set.

This supports discovery of lower-carbon, lower-cost, lower-variance mixes and becomes more valuable as conventional ash supply changes. It also improves the project's own simulators with actual evidence while preserving the separation between discovery, calibration and validation.

**Acceptance experiment.** Against random or standard-grid sampling, the design reaches the same predeclared qualified decision at lower experimental cost, or makes a materially better decision at equal cost, on held-out material families. Failed qualification and negative experimental outcomes remain in the evidence graph.

### D24 — Strengthen the measurement system behind the first tenant product

**P1/P2; implementation extension.** Plan: §§12.3,19.8,19.11.

The first real-data product needs more than a Boolean “scale verified.” NRMCA's plant guidance requires the verification record to document test loads, increments, indicated weights and errors, and explains substitution/strain testing through the operating range. [D-S24] That is directly useful to the variance and residual models.

**Revision.** Model a calibration function, time-valid error envelope, drift process, range, load-cell configuration, maintenance events and provenance for scales/probes. Carry measurement covariance where one scale or moisture sensor affects many batches. Make a sensor/measurement value-of-information product out of the residual diagnosis: show whether another stockpile survey, draw-down experiment, checkweight, moisture grab or independent cylinder split would most reduce uncertainty.

**Acceptance experiment.** A +0.7% scale bias and a real overbatching change produce different diagnoses only when the relevant evidence separates them. A certificate saying merely “OK” is not equivalent to a curve through the used range. A sensor update cannot retroactively alter the originally observed batch evidence.

### Domain qualifications and correct calculations to preserve

- §19.7's “true weight” conduct gate should be clarified as measured weight with uncertainty/procedural support. A gate consulting inaccessible sealed mass would leak truth and be deployment-infeasible. EM-17 addresses the general information-availability issue.
- The f′cr arithmetic and the Arrhenius/Nurse–Saul examples inspected are broadly consistent with their stated assumptions. Do not criticize the plan as if it forgot the separate strength curve or temperature-dependent limiting strength; it explicitly includes both.
- The NIST SRM2686a phase values are a certified combination of QXRD and microscopy, not simply a stand-alone “certified QXRD” output. Its oxide values are information values without assessed uncertainties, and the certificate is historical. It remains a good historical algorithm fixture; do not treat it as a current certified physical batch or use only reference-phase U as a complete uncertainty budget for Bogue input/model error. [D-S14]
- The Roussel slump relation quoted in §18.6 was found in the primary author's literature and is not an arithmetic error; its domain and empirical-unit convention still need the calibration guard the plan already calls for.
- The thermal 70°C/160°F issue was explicitly handled by the plan's governing-unit rule. Do not propose “fixing” every 70°C limit to71.111°C; use the actual contract's declared system and edition as the plan intends.

### Materials and operations sources

All web sources were retrieved during this review. Where a commercial standard page is cited, the public scope/significance text was read; full paid clause text was not inspected. Proposed requirements are therefore separated from assertions about hidden clauses.

| ID | Primary source | Used for |
|---|---|---|
| D-S1 | NRMCA, [Frequently Asked Questions on Concrete Materials](https://www.nrmca.org/association-resources/research-and-engineering/frequently-asked-questions-on-concrete-materials/) | Separate response to average-of-three and individual-test failures |
| D-S2 | ACI, [Low-strength cylinder test results](https://www.concrete.org/frequentlyaskedquestions/faqid/37.aspx) | Conditional coring branch and 85%/75% context |
| D-S3 | ACI, [Strength acceptance testing, FAQ 881](https://www.concrete.org/frequentlyaskedquestions/faqid/881.aspx) | Test age designated in contract |
| D-S4 | US federal UFGS, [03 30 00 Cast-In-Place Concrete](https://www.wbdg.org/FFC/DOD/UFGS/UFGS%2003%2030%2000.pdf) | Explicit 7/28/56/90-day options |
| D-S5 | NRMCA, [CIP26: Jobsite Addition of Water](https://www.nrmca.org/wp-content/uploads/2021/01/26pr.pdf) | Incremental additions, initial sample, before significant discharge |
| D-S6 | NRMCA, [Guide to Improving Specifications for Ready Mixed Concrete,2026](https://www.nrmca.org/wp-content/uploads/Guide-to-Spec-2026-final.pdf) | In-transit/site and automated additions; constraints and recording |
| D-S7 | ACI, [In-Transit Water Additions to Concrete](https://www.concrete.org/publications/internationalconcreteabstractsportal.aspx?id=51685804&m=details) | C94 historical recognition of automated in-transit adjustments |
| D-S8 | ASTM, [C1074-19 public page](https://store.astm.org/c1074-19.html) | Maturity applicability, hydration conditions, supplemental indications |
| D-S9 | NIST, [Why Alite Stops Hydrating Below 80% Relative Humidity](https://www.nist.gov/publications/why-alite-stops-hydrating-below-80-relative-humidity) | Moisture limitations on hydration; not a universal implementation cutoff |
| D-S10 | ASTM, [E3183-24, harvesting CCPs](https://store.astm.org/e3183-24.html) | Active/inactive facilities and recovered material |
| D-S11 | American Cement Association, [Types of Cement](https://www.cement.org/cement-concrete/types-of-cement/) | TypeIII/V, IC and optional performance designations |
| D-S12 | ASTM, [C150 public scope](https://store.astm.org/standards/c150/c150m.htm) | Multiple portland-cement types and combined designations; pin edition before importing exact requirements |
| D-S13 | Current [eCFR, 40 CFR 98.83](https://www.ecfr.gov/current/title-40/chapter-I/subchapter-C/part-98/subpart-H/section-98.83), with [archived GPO codification](https://www.govinfo.gov/content/pkg/CFR-2016-title40-vol23/pdf/CFR-2016-title40-vol23-part98.pdf) | Two non-calcined-oxide corrections, regulatory factors, definitions, and applicable reporting routes |
| D-S14 | NIST, [SRM2686a certificate,2012](https://tsapps.nist.gov/srmext/certificates/archives/2686a.pdf) | CaO64.09%, MgO4.81%, certified phases versus informational oxides |
| D-S15 | NRMCA, [CIP8: Discrepancies in Yield](https://irp.cdn-website.com/d644a7f2/files/uploaded/CIP-8.pdf) | Actual batch mass/density yield and its ticket/reference basis |
| D-S16 | FHWA, [Bridge Formula Weights](https://ops.fhwa.dot.gov/freight/publications/brdg_frm_wghts/index.htm) | Nearest500lb convention and other axle/gross caps |
| D-S17 | NIST, [Time-Dependent Diffusivities: Possible Misinterpretation Due to Spatial Dependence](https://www.nist.gov/publications/time-dependent-diffusivities-possible-misinterpretation-due-spatial-dependence) | Care with fitted aging and service-life extrapolation |
| D-S18 | Feys et al., [Changes in concrete properties during pumping and formation of lubricating material under pressure](https://www.sciencedirect.com/science/article/pii/S0008884617311389) | Pumpability as mix/equipment/geometry interaction; primary study |
| D-S19 | NIST, [Reducing Thermal and Autogenous Shrinkage Contributions to Early-Age Cracking](https://www.nist.gov/publications/reducing-thermal-and-autogenous-shrinkage-contributions-early-age-cracking) | Coupled thermal/shrinkage mechanisms |
| D-S20 | ACI, [PRC231 report public description](https://www.concrete.org/store/productdetail?Format=DOWNLOAD&ItemID=23110&Language=English&Units=US_AND_METRIC) | Restraint, deformation and cracking model scope |
| D-S21 | ASTM, [C1240 silica fume public scope](https://store.astm.org/standards/c1240) | Distinct silica-fume material/handling profile |
| D-S22 | ASTM, [C1866/C1866M-25](https://store.astm.org/c1866_c1866m-25.html) | Ground-glass pozzolan material family |
| D-S23 | [Influence of calcined clay/limestone, sulfate and clinker proportions on cement performance](https://www.sciencedirect.com/science/article/pii/S0950061820310552) | Primary experimental evidence for interacting binder proportions |
| D-S24 | NRMCA, [Plant Certification Guidance](https://www.nrmca.org/certifications/plant-certification-guidance/) | Scale verification records and range-dependent testing |


## Part IV — Architecture, integrations, and the national twin

### Architecture priority map

| Priority | Findings | Why they belong first |
|---|---|---|
| Correct before freezing foundational contracts | A01, A02, A03, A07, A08, A10, A11, A12, A13, A14, A16 | These change mathematical meaning, types, dependency admission, permissions, or milestone feasibility. |
| Correct before public data and twin admission | A04, A05, A06, A17, A18, A24 | These determine what the twin actually knows, what its validation measures, and what its sources permit. |
| Correct before operational integration | A09, A15, A19, A20, A21, A22 | These determine reproducibility, release authority, financial scope, persistence, and executable acceptance. |
| Add as ambition-increasing work | A23, A25, A26 | These turn evidence limitations and suite integration into valuable product capabilities. |

### A01 — Correct the asset-confidence decay formula and remove the duplicate definition

**Classification:** confirmed algebraic error and internal contradiction.  
**Anchors:** §34.3 ADR-TWIN-01, around line 6780; compare §9.6.

The twin uses:

    confidence = 1 − Π_i(1 − w_i s_i) exp(−age/τ).

As age grows, the exponential tends to zero and confidence tends to one. Old evidence therefore makes the system more certain. With no signals, the empty product is one, giving confidence 1 − exp(−age/τ): confidence appears merely because time passes. The earlier identity section instead multiplies the complete noisy-OR confidence by the decay term. Those are different functions.

**Revision.** Own this calculation in one typed IdentityEvidence model. At minimum, the intended common-age function is:

    confidence = (1 − Π_i(1 − w_i s_i)) exp(−age/τ).

A more defensible initial form decays each evidence item's contribution using its own age:

    confidence = 1 − Π_i(1 − w_i s_i exp(−age_i/τ_i)).

This remains a heuristic unless the individual terms and independence assumptions are calibrated. A copied FRS identity appearing in three downstream registries must not become three independent confirmations. Add a source-family or provenance-cluster ID and distinguish identity correctness, physical existence, and operating status; those have different decay processes.

**Acceptance.** No evidence yields zero; confidence cannot rise when all evidence merely ages; duplicated provenance does not improve independent-evidence count; increasing a genuinely independent positive signal cannot reduce confidence. Evaluate probability calibration on held-out manually adjudicated public facility identities. Tenant alias fixtures do not, by themselves, calibrate this separate population.

**Why this is certain.** The limiting behavior follows directly from the displayed formula. The claim about dependence follows from the product interpretation, not from any external authority.

### A02 — Rename variance shrinkage; it is not identifiability

**Classification:** confirmed conceptual error.  
**Anchors:** §34.3 ADR-TWIN-03; §34.4 IdentifiabilityClass; §34.9 GATE-TWIN-ID-01.

The plan declares a latent “Identified” when posterior variance is at most 10% of prior variance. That is a statement about posterior concentration relative to a chosen prior. It does not establish that the data identify the latent separately from other unknowns, that the assumed observation model is correct, or that uncertainty is empirically calibrated.

For example, an exactly observed district total constrains the sum of two plants. Changing the plants' prior covariance or imposing a tight plant-share prior can sharply reduce a marginal variance without providing an independent observation of the split. Conversely, a plant with an already informative audited prior may be well known while its variance barely changes.

**Revision.** Separate at least three fields:

1. Data identifiability: identifiable functional, partially identified set, or unidentified direction, assessed from the observation operators and likelihood.
2. Posterior contraction: an explicitly prior-relative numerical diagnostic.
3. Empirical calibration: held-out coverage and proper scoring results, with the population to which they apply.

Retain conservative rendering, but make the rules depend on those separate fields. A well-constrained district sum can be displayed even when plant allocations remain unidentified. A plant point estimate should never gain “identified” status solely by tightening assumptions.

**Acceptance.** Include a two-plant/one-total nullspace fixture, strongly correlated priors, parameter rescaling, alternative defensible priors, and duplicated observations. The status of what the likelihood identifies must not change solely because a prior is narrowed. Show interval or feasible-set changes under each prior family.

**Ambition gain.** A usable identifiability map is an operational asset: it tells users which new disclosure, measurement, or field inspection would improve a decision.

### A03 — Specify a valid multiple-list capture–recapture model

**Classification:** confirmed estimator-specification gap.  
**Anchors:** §34.3 ADR-TWIN-05, around lines 6814–6818.

The plan combines six lists and says it will compute a Chapman estimate and confidence interval per stratum. The usual Chapman estimator uses two captures, with defined counts n1, n2, and their overlap m. Six lists do not uniquely determine those inputs. Grouping them into two composite captures would require a declared rule and would not solve dependence or heterogeneous capture.

The six sources also do not obviously sample the same entity. EPA and NPDES records, OSHA reporting establishments, trade-directory listings, places records, and issuer plant lists may describe different physical/administrative units and have different inclusion rules. CBP and QCEW controls are establishment counts, not automatically a ground-truth yard census. Their differing totals are a warning to define the estimand, not a reason to force either one.

**Revision.** Define the population unit, reference date, status universe, list inclusion rules, entity-resolution uncertainty, and probability-of-sampling weights before choosing the estimator. Use a predeclared multiple-systems model with list interactions, or a rigorously justified two-list design plus sensitivity analyses. Include a partial-identification fallback when unobserved-population size is too sensitive to dependence assumptions.

**Acceptance.** Simulate positive and negative list dependence, structural noncapture groups, duplicates, false merges, company clustering, and small overlaps. Report interval coverage for the true plant count, not only fit to observed intersections. Preserve the good RmxSynthetic export distinction. Publish the overlap table and model choices so the national estimate can be independently checked.

**Primary references:** [USGS capture–recapture overview](https://www.usgs.gov/publications/capture-recapture-methodology), [USGS heterogeneity study](https://pubs.usgs.gov/publication/70119908), and [USGS estimator-selection study](https://pubs.usgs.gov/publication/70175703). The immediate defect is also visible without a citation: the plan does not define the two counts and overlap needed by its named estimator.

### A04 — Distinguish physical conservation from agreement with imperfect public observations

**Classification:** design gap with an overstrong stated invariant.  
**Anchors:** §34.3 ADR-TWIN-06; §34.9 GATE-TWIN-AGG-01 and GATE-TWIN-CLOSE-01.

Every posterior world is required to reproduce every admitted public aggregate within publication rounding, with disagreement only where public data are silent. Yet the same section acknowledges unequal coverage bases, different reporting periods, independent imports, and source-specific scope. A physical system can conserve perfectly while two reported aggregates disagree for valid reasons. Treating all such reports as exact equalities can make the constraint system infeasible or force compensating errors into unobserved plants.

**Revision.** Split constraints into:

- Exact accounting and physical identities, enforced on each sampled world.
- Scope-aware observation operators, including coverage, time basis, import/trading treatment, revisions, and reporting population.
- Observation-error models and reconciliation residuals, with explicit cross-source covariance.
- Truly exact published control totals, admitted only when their scopes are mathematically compatible.

Record a source reconciliation report rather than silently expanding uncertainty or perturbing latent values until all tables agree. Where a single plant inherits a district total, require demonstrated equality of plant and district observation scope before using Derived evidence status.

**Acceptance.** Construct incompatible-but-plausible public totals and require a named reconciliation failure or residual. Verify that physical mass balance still holds. Fit the same raw report arriving through two distributors once. Test cross-year revisions and partial facility coverage.

**Why this matters.** The twin should be able to explain disagreements between authoritative reports; exact agreement with every report is not a sound substitute for that capability.

### A05 — Give county-demand and capacity validation independent targets

**Classification:** design gap; the stated validation cannot yet be interpreted.  
**Anchors:** §34.3 ADR-TWIN-04; §34.9 GATE-TWIN-CAP-01 and GATE-TWIN-FLOW-01.

County demand is allocated from state totals using building permits, construction employment, bridge deck area, and lane miles, then described as fitted on 2016–2021 and validated out of sample on 2022–2025. The plan does not identify independent county cement-demand outcomes. If county estimates are normalized to the observed state total, agreement at state level says nothing about the allocation weights. Many wrong county vectors share the same sum.

The capacity gate's leave-one-company-out design is useful, but at least three companies is not enough by itself to support a precise 90% coverage claim. The number of genuinely independent companies, number of disclosed plants, selection of disclosed plants, and within-company dependence all matter. Also specify whether “MAE ≤20%” means MAPE, weighted absolute percentage error, or MAE divided by an explicit scale; these behave differently for small facilities.

**Revision.** Name the county target and its independent observation process. Candidate targets include separately held-out tenant deliveries, audited project material quantities, or genuinely measured regional consumption. If only state truth exists, label county allocations as model-based disaggregation and evaluate the observable aggregate and proxy targets honestly. Specify sample sizes and cluster-level intervals for capacity calibration, interval type, expected coverage, and disclosure-selection limitations.

**Acceptance.** A deliberately wrong within-state county allocation must fail a county gate despite matching every state sum. A company-wide systematic bias must count as a correlated failure. Reserve entire companies and vintages before tuning priors or weights.

### A06 — Repair the capacity schema and the 93-district typo

**Classification:** confirmed schema omission and textual error.  
**Anchors:** §8.7; §34.4 CapacityEstimate; §34.9 GATE-TWIN-ER-01.

Section 8.7 carefully distinguishes capacity kind, product, period, and source. CapacityEstimate collapses those distinctions into a source-like CapacityBasis and low/point/high “tpy” fields. A permitted ceiling, nameplate clinker rate, effective cement production capacity, and observed annual output are not interchangeable even when their mass units agree. Annual operating hours and the period convention matter.

GATE-TWIN-ER-01 refers to “93 MYB districts.” The plan elsewhere correctly says 93 clinker plants and separately discusses district rows. This is a definite mistaken noun that would produce the wrong census gate.

**Revision.** Use a canonical CapacityMeasure with product, capacity kind, reference period, operating-calendar assumption, mass/time units, source scope, uncertainty semantics, and evidence basis. Keep the posterior distribution or interval provenance separate from the capacity definition. Correct the gate to the actual 93-plant inventory and separately enumerate district control records; do not imply the aggregate table alone supplies 93 public plant-level records.

**Acceptance.** Reject a cement-capacity value used as clinker capacity, a calendar-year total used as an instantaneous rate, and a short-ton figure silently treated as metric tonnes. A registry consistency test should compare the field structure in §8 and §34.

### A07 — Remove the resurrected MassLb representation from the quarry seam

**Classification:** confirmed contradiction.  
**Anchors:** §8.2–8.4; §35.3 ADR-FQ-03; §35.4 AggCustodyReceipt.

The units section explicitly rejects MassLb(i64) and chooses Mass(i128 µg), with exact accounting and controlled boundary quantization. The later seam converts metric tonnes to pounds and rounds into MassLb(i64); its receipt fields use the rejected type. The conversion ratio itself is correct. The representation and additional whole-pound rounding are the mistake.

**Revision.** Make FQ receipts use the canonical mass type and explicitly carry as-weighed wet mass, dry-matter mass, water mass or moisture ratio, and measurement/quantization provenance. Exact metric-tonne and short-ton source values should enter the canonical representation directly. If an upstream source has coarser measurement precision, preserve that source uncertainty rather than impose a new pound rounding step.

Use one shared MoistureBasisBridge that distinguishes water/dry-solids from water/wet-total ratios. The formula shown for converting those moisture definitions is valid; its variable types and permitted range still need to prevent confusing a ratio conversion with converting the mass itself.

**Acceptance.** Round-trip tonne, short-ton, pound, and kilogram fixtures; include values below one pound and very large annual aggregates. A conservation fixture spanning quarry dispatch, receipt, inventory, and a partial return must not acquire a manufactured residual from the seam.

### A08 — Define lossless large-integer JSON at every agent and subprocess boundary

**Classification:** design gap affecting the exactness guarantee.  
**Anchors:** §8 integer units; FMT-ENV-1; §§29–30 agent/MCP surfaces; §35 exchange formats.

The plan's i128 units exceed the exact integer range of conventional JSON clients in ordinary workloads. For mass in micrograms, 2^53 units is about 9,007 metric tonnes. For energy in 10^-8 joules, 2^53 units is about 90 MJ. JavaScript Number cannot preserve every integer above 2^53, and serde_json's ordinary number representation also does not automatically preserve arbitrary i128 values without its relevant feature.

**Revision.** Require a canonical decimal-string representation for exact integers, plus explicit unit/basis metadata, or require a documented lossless number codec on every participant. “JSON supports a number here” is insufficient. Do not let the display format, MCP schema, or an intermediary parse-and-reserialize step alter the bytes or value used in an accounting certificate.

**Acceptance.** Round-trip 2^53+1, u64::MAX+1, i128 limits, negative adjustments, and common industrial quantities through Rust → JSON → MCP/JavaScript → JSON → Rust. Reject ambiguous encodings and duplicate JSON keys. Define canonical handling of leading zeros and negative zero.

**Sources:** [RFC 8259 §6](https://www.rfc-editor.org/rfc/rfc8259.html), [serde_json Number](https://docs.rs/serde_json/latest/serde_json/struct.Number.html). The inspected fastmcp_rust manifest enables arbitrary_precision, which helps that Rust process; it does not establish lossless behavior in all downstream clients.

### A09 — Make the floating-point reproducibility profile explicit

**Classification:** design gap.  
**Anchors:** deterministic-kernel promises in §§12, 22, 30, and 36; existing Exact/BitwisePortable/DetPerIsa distinctions.

Pinned code, seeds, and dependencies do not themselves make all floating-point operations bitwise portable. Rust documents unspecified precision for operations including exp and ln. CPU instruction selection, fused multiply-add, parallel reduction order, transcendental implementation, and subnormal handling can change a result or a branch. Passing selected x86 and ARM fixtures is useful evidence, not a universal proof.

**Revision.** Define a numeric execution profile per certificate class: arithmetic and math implementation, compiler/toolchain/target features, FMA policy, reduction order, NaN/signed-zero/subnormal rules, and branch handling near tolerances. Use deterministic transcendental implementations where bitwise portability is promised; otherwise explicitly issue the existing DetPerIsa class with a fully specified profile. Do not quietly label an architecture-specific result Exact.

**Acceptance.** Cross-platform fixtures should target threshold-adjacent decisions, cancellation, overflow/underflow, extreme conditioning, and reduction-order perturbations, not only generic random values. Record the numeric-profile digest in receipts. Preserve the plan's existing hierarchy rather than collapsing it into a single “deterministic” badge.

**Source:** [Rust f64 documentation](https://doc.rust-lang.org/std/primitive.f64.html).

### A10 — Repair the impossible literal serde dependency-closure allowlist

**Classification:** confirmed contradiction between a stated dependency rule and inspected upstream dependency structure.  
**Anchors:** §30.8 INV-SUB-1; §30.11 KILL-CORE; §31.5 check-core-closure.

INV-SUB-1 permits only std, core crates, serde, serde_json, and a future Ed25519 row in the complete normal dependency closure. The inspected serde_json manifest includes normal dependencies such as itoa, memchr, serde_core, and zmij. An ordinary serde_json dependency therefore violates this literal rule.

**Revision.** Choose explicitly between a direct-dependency allowlist and a transitive-closure allowlist. The stronger useful formulation is a reviewed, fully pinned dependency closure, with per-package purpose, feature selection, source, license, target conditions, and accepted exceptions. Keep the domain kernel minimal, but do not define an unattainable gate and then demote it to warning because fixing it consumes 10% of M0 effort.

**Acceptance.** Evaluate cargo metadata for each actual command/target/feature set. The allowlist must accept the intentionally admitted serde closure and reject a new transitive runtime, network, or native library. Generate the human-readable closure table from the same input used by admission.

**Source:** [serde_json Cargo.toml](https://github.com/serde-rs/json/blob/master/Cargo.toml), inspected version 1.0.154, blob 7a62e1ec5a95bd244c07523a3b586d8304c9760a. This was a mutable branch URL observed during review; freeze the actual chosen package checksum in the implementation.

### A11 — Test dependencies can re-enable asupersync's nightly defaults

**Classification:** source-confirmed integration risk; conditional on the planned dev dependency actually being selected.  
**Anchors:** §30.3; §§30.8–30.9 G-STACK-LAB and G-STACK-NIGHTLY; §31.4 fconc-labtests.

At v0.7.0, asupersync's default features include nightly-outcome-try. The frankenlab manifest depends on asupersync with test-internals and scenario-files but does not disable defaults. Resolver 2 does not provide universal separation: dev features are activated when the relevant dev targets are built, and selected workspace members can unify features.

This does not prove that a production-only cargo check must fail. It establishes that the promised stable test/qualification closure needs explicit treatment. A scan for feature attributes in fconc crates will not detect a nightly feature introduced by a dependency. The inspected frankenlab manifest also declares a binary; verify whether the intended dependency is a reusable library or an external CLI before naming it as a library dependency.

**Revision.** Define separate production, test, lab, and release qualification closures with exact commands. Either use asupersync::lab with defaults disabled and explicitly selected features, obtain an upstream frankenlab manifest change, or isolate its executable in a pinned external lab workspace/toolchain. Do not rely on an unqualified assertion about resolver 2.

**Acceptance.** Inspect feature trees for cargo check, test, all-targets, and release qualification on each target. The stable profile must have zero unstable features in its entire effective closure. A deliberate dev dependency enabling nightly-outcome-try must fail the intended gate.

**Sources:** [asupersync v0.7.0 manifest](https://github.com/Dicklesworthstone/asupersync/blob/v0.7.0/Cargo.toml), [frankenlab v0.7.0 manifest](https://github.com/Dicklesworthstone/asupersync/blob/v0.7.0/frankenlab/Cargo.toml), and [Cargo resolver documentation](https://doc.rust-lang.org/cargo/reference/resolver.html).

### A12 — Distinguish the rider's actual actor restrictions from provenance-based policy

**Classification:** source-confirmed mismatch between license wording and the plan's abstract admission model; legal disposition still requires a scoped recorded basis.  
**Anchors:** §30.7; INV-RIDER-1/2; OPEN-RIDER-FC.

The inspected asupersync license restricts named organizations and actors acting on their behalf, for their benefit, or under their direction, unless the named licensor gives prior written permission. Its text does not define every artifact made using a particular model family as perpetually restricted, nor does it define permission solely by two runner/author provenance bits.

The plan may intentionally impose a more conservative policy, but that policy must be labeled as such. Conversely, a human-authored artifact does not establish that the actual actor or beneficiary is unrestricted. A direct ownership/permission record can matter independently of model provenance.

**Revision.** Separate SoftwareLicenseDisposition from internal artifact-provenance policy. Bind the former to the software artifact, applicable license version, actor, beneficiary, activity, derivation/access scope, and any explicit permission. Bind the latter to whatever additional provenance restrictions the project deliberately chooses. Preserve fail-closed handling for genuinely unresolved permissions, but do not convert an unexamined approximation into a purported statement of the license.

The repository identifies Jeffrey Emanuel as copyright holder and permission issuer. If an owner-issued grant is the intended basis, encode that actual grant's scope. Do not automatically rewrite licenses or infer unlimited grants from the existence of the project.

**Acceptance.** Test actor changes without artifact-author changes, separately permitted organizations, mixed artifact provenance, expiration/revocation policy, and hash-identical software under a distinct valid permission record. Record which rule caused each refusal so a policy refusal is not misrepresented as a legal determination.

**Source:** [asupersync LICENSE at f6389e8f](https://github.com/Dicklesworthstone/asupersync/blob/f6389e8fbe5fd755164860d2463d8d7a99b902d4/LICENSE). No broad legal conclusion follows from this static review.

### A13 — Make milestone dependencies satisfiable

**Classification:** confirmed contradiction in the plan's milestone/dependency tables.  
**Anchors:** §31.4; §41.1–41.3; GATE-LEDGER-01 and GATE-MATDB-01.

The M0 sealer is specified to depend on world, gym, and solve crates introduced in M1. M0 ledger acceptance includes projection rebuild while fconc-projection starts in M1. M1 matdb parity refers to a worker whose production crate starts in M2. These may be reconcilable intentions, but the written dependency graph is inconsistent.

**Revision.** Give each milestone explicit contract maturity:

- M0 sealer admission, key custody, commitments, and transcript protocol can exist before the full scoring kernel.
- M1 supplies the admitted world/gym/solver implementation through an already versioned interface.
- A minimal replay/projection verifier can be M0, with the production fsqlite projection service in M1.
- A pinned development oracle adapter may be M1 while the production worker is M2.

Alternatively move the minimal required implementation earlier. The important change is to state which one is intended, not to reduce the feature set.

**Acceptance.** A generated milestone DAG must reject a gate or crate whose prerequisite is unavailable at its introduction milestone. Distinguish declared interfaces, toy fixtures, independent verifiers, and admitted production implementations.

### A14 — Require certificates for negative and unbounded solver outcomes

**Classification:** confirmed mismatch between the solver type and the stated verification guarantee.  
**Anchors:** §31.6 SolveOutcome; §31.8 solver gates.

The outcome type permits Infeasible with no Farkas ray and a bare Unbounded variant, while the prose promises independent verification. A failed search is not a proof of infeasibility. An approximate direction without a feasible base point is not, by itself, an unboundedness certificate. A claimed optimality gap also depends on the provenance and validity of its bound.

**Revision.** Make proved infeasibility carry a verified Farkas certificate or closed branch proof. Make unboundedness carry a feasible point and valid improving ray, or the appropriate family-specific certificate. Introduce Unknown/NoFeasibleFound for incomplete search. Distinguish verified from heuristic bounds. Keep exact-verification budget exhaustion as an honest unverified outcome.

The LP gate's 100 random comparisons and relative objective tolerance are useful smoke checks but cannot establish the stated exactness. Add adversarial, infeasible, unbounded, degenerate, ill-conditioned, zero-objective, and tiny-pivot families, with independently checked rational certificates.

**Acceptance.** The verifier must reject every uncertified negative conclusion and every invalid bound even if an oracle reports the same objective. Mutating a certificate's feasibility, dual sign, or objective bound should be detected. Require normalization and resource limits for rational verification itself.

### A15 — Make DSR the explicit release and qualification authority

**Classification:** recommended release/qualification policy; source-supported implementation route.  
**Anchors:** §§30–31, 36, 41–43. The supplied plan contains no DSR policy; a lone rch reference is not a release contract.

Adopt an explicit DSR-only build, qualification, and release policy for this project. This is a proposed project choice, not an instruction inferred from the current user request. Add the resulting decision to the repository instructions and release ADR. Keep optional GitHub Actions language out of the adopted DSR-only contract.

The actual doodlestein_self_releaser documentation describes two distinct manifests: repos.d/<tool>.yaml owns build/release details; repos.yaml owns registry quality checks and required checks. It also documents divergence validation and independently recorded required-check results.

**Revision.** Specify source snapshot and submodule identity, toolchains, target triples, native host routing, exact commands, artifact naming, release contract, required checks, offline-verifier artifacts, receipts, and rollback/revocation. Use required checks for foundational gates so a convenience skip switch cannot omit them. The adopted project policy should appear in AGENTS.md and governance scanning: no GitHub Actions workflows.

**Acceptance.** DSR dry-run emits the exact intended command program and manifests; repos validation detects contradictory source or target declarations; required checks remain required under skip options; qualification and release artifacts bind the same source/toolchain/closure hashes. Verify an emitted artifact using the standalone verifier.

**Sources:** [DSR README at e8c45e1f](https://github.com/Dicklesworthstone/doodlestein_self_releaser/blob/e8c45e1f9868736cc862c7914b4105d62b09e773/README.md), especially the manifest authority and required-check sections; [ACFS DSR lesson](https://github.com/Dicklesworthstone/agentic_coding_flywheel_setup/blob/5e76bc80ef2427808c3cea9371d4349432d04f1a/acfs/onboard/lessons/36_dsr.md). The direct DSR documentation is sufficient for this recommendation.

### A16 — Replace the one-dimensional license ladder with accumulated obligations and per-operation rights

**Classification:** confirmed representational inadequacy plus a license-screen error.  
**Anchors:** §32.6; FCONC-REF-548; §33.5 INV-DATA-2; Appendix E.

The chain CleanT1 < AttributedT2 < OdblT3 < RestrictedT4 < TenantPrivate loses independent obligations. An artifact can simultaneously require attribution, carry ODbL obligations, contain confidential information, and have contractual usage restrictions. Taking a maximum label does not preserve that set.

Similarly, “NC/ND allowed for internal Sim” is not a valid universal rule. NonCommercial concerns the purpose of the use, not simply whether results are published. Internal commercial optimization can still be commercial. Conversely, a no-derivatives condition does not necessarily forbid every private adaptation. Restricted or paid also does not universally imply a no-cache rule; the applicable grant controls that operation.

**Revision.** Preserve a set of obligations and a rights matrix for access, internal analysis, commercial analysis, adaptation, caching, redistribution of source material, publication of produced works, and database redistribution. Track confidentiality separately. Distinguish database, derived database, collective database, and produced work where the relevant license does. Unknown rights should remain unknown instead of being replaced by a more restrictive but semantically unrelated label.

**Acceptance.** A mixed-source output must retain all attribution and contractual obligations. Internal commercial use of an NC source must be rejected unless a separate permission covers it. An ODbL source in a permitted produced-work use should reach the correct specific analysis rather than be treated as an undifferentiated forbidden ancestor. Evaluate cache permission per source and operation.

**Sources:** [CC BY-NC-ND 4.0 legal code](https://creativecommons.org/licenses/by-nc-nd/4.0/legalcode.en), [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/index.html), and [Overture attribution guidance](https://docs.overturemaps.org/attribution/).

### A17 — Separate filing deadlines, publication availability, source retirement, and data freshness

**Classification:** confirmed clock mismatch and unsupported generalization.  
**Anchors:** §33.1; §33.9 KILL-DATA-GHGRP; §33.10 OPEN-DATA-GHGRP.

KILL-DATA-GHGRP treats empty RY2025 data after March 10, 2027 as a retirement trigger. The plan identifies that date as a filing deadline and elsewhere states a 10–17 month publication lag. Empty public data immediately after filing is therefore not evidence of retirement under the plan's own model.

The claim that no free plant-level cement or clinker output exists anywhere in North America is broader than the evidence of a finite audited catalog. Individual public filings, permits, or issuer disclosures could report plant values even when no complete systematic dataset exists.

The automatic +10 percentage points per year interval widening also lacks a specified probability model. It should be a named stress convention, not a calibrated uncertainty claim.

**Revision.** Add separate regulatory-effective, reporting-deadline, expected-publication, last-successful-fetch, and observed-release clocks. Classify temporary unavailable, late publication, access regression, discontinuation, and formal repeal separately. Trigger retirement only on the appropriate confirmed event or a preregistered publication-delay policy. Scope the output-availability statement to “no comprehensive, freely accessible plant-level production series was found in the audited catalog as of [date].”

Use state evolution, regime/change-point uncertainty, and observed closure/commissioning evidence for interval aging. If an interim linear widening rule is retained, call it a conservative scenario and validate its consequences.

**Acceptance.** A missing release before its expected publication window must not trigger repeal. A source returning an empty array because of query/API failure must not be classified as true zero records. Test delayed release followed by recovery and formal repeal with a still-accessible historical API.

### A18 — Make material uncertainty and material-pack admission compositional

**Classification:** design gap; actual upstream structure supports the need for an adapter, not an assumption of full readiness.  
**Anchors:** §32, especially §§32.4–32.7; fconc_ext.tsv and known-answer gates.

The plan correctly refuses to invent bounded uncertainty for an upstream “unstated” quantity and correctly proposes external extension records that the upstream compiler will not see. The next step is to distinguish three things: source uncertainty, uncertainty introduced by interpolation or model transformation, and uncertainty of the downstream decision.

A single interval with a coverage factor is insufficient when values share the same test specimen, batch, calibration, or literature fit. Independent draws from marginal distributions can create physically impossible chemistry or misleadingly narrow decision intervals. Whole-pack refusal can also discard a well-supported scalar because an unrelated claim has unstated uncertainty.

**Revision.** Make claim-level admission explicit, with bounded/unbounded/unstated status, support, method, correlation group, and joint constraints. Propagate uncertainty through transformations and model discrepancy separately. Permit the supported subset of a pack when the consumer's required claims are all admitted; prohibit silent substitution of missing claims.

**Acceptance.** Two correlated measurements from one specimen must not behave as independent evidence. Oxide fractions sampled jointly must retain admissible composition. A pack with one usable and one unrelated unsupported claim should be usable only for consumers whose declared claim dependency set excludes the unsupported claim.

**Source observations.** The inspected FrankenSim AGENTS.md explicitly maintains its component/menu boundary, consistent with contributing cards and oracle tests rather than new concrete-specific pairing modules. The inspected material compiler parses structured observations/claims and rejects invalid record shapes. This review did not independently census all 873 packs or reproduce the plan's inventory/license counts; treat those as plan-provided research findings pending the source evidence bundle.

**Sources:** [FrankenSim AGENTS.md at 97ed07b2](https://github.com/Dicklesworthstone/frankensim/blob/97ed07b2227925d015a7052fe22b9b355b9c6878/AGENTS.md) and [material compiler at the same commit](https://github.com/Dicklesworthstone/frankensim/blob/97ed07b2227925d015a7052fe22b9b355b9c6878/xtask/src/matdb_pack.rs).

### A19 — Bind financial integration to capabilities actually implemented upstream

**Classification:** source corroboration of an existing safeguard; operational maintenance recommendation, not a newly discovered omission.  
**Anchors:** §25.3 ADR-BOOKS-06; §35.3 ADR-FAB-03; M3/M4 exits.

The inspected FrankenAccounting README clearly distinguishes existing implementation from the full target state and reports a RED qualification status at its documented snapshot. Its consolidation implementation explicitly says unrealized profit in intercompany inventory is not yet eliminated; goodwill and pre-acquisition retained earnings are also not yet modeled. The plan already knows the UPI and cross-book limitations: §25 computes these locally, §35.3 ADR-FAB-03 preserves that boundary, and refusals 757/758 prevent unsupported FA consolidation. Those safeguards should be retained. This source check corroborates them; it is not a claim that the plan forgot UPI.

This does not imply that FrankenAccounting is merely a plan: the source and README show extensive implemented journal, certificate, CLI, daemon, and reporting capabilities. It means the bridge must admit named behaviors, not infer all financial semantics from the repository's broad mission.

**Revision.** Maintain a versioned upstream capability matrix with source evidence, required fixture, admitted scope, fallback, and owning work item as the integration advances. Promote a financial treatment from the local pack into FA only after its joint fixture passes. Keep physical custody, legal title, intercompany relationship, consolidation perimeter, transfer price, and unrealized margin distinct; make explicit that the seam's internal_transfer boolean does not by itself determine treatment of joint ventures, minority ownership, or a different consolidation basis.

At the subprocess seam, retain the excellent idempotency-key and identical-byte retry design. Translate structured FA outcomes, not just numeric similarity: FA exit 4 covers several environment/open failures and should carry retryability and reconciliation instructions appropriate to the actual failure. Unknown commit outcome must continue to reconcile before retrying.

**Acceptance.** Include partially owned entities, intercompany inventory still on hand at period end, external resale, partial returns, ownership changes, and a failure after FA commits but before FC sees the response. No financial report should claim a consolidation treatment until its capability fixture passes.

**Sources:** [FA README at f32c64a6](https://github.com/Dicklesworthstone/franken_accounting/blob/f32c64a610fc1a3ab19f950d4f98057927ee29f9/README.md), [consolidation implementation](https://github.com/Dicklesworthstone/franken_accounting/blob/f32c64a610fc1a3ab19f950d4f98057927ee29f9/crates/fa/src/consolidation.rs), and [FA exit-code registry](https://github.com/Dicklesworthstone/franken_accounting/blob/f32c64a610fc1a3ab19f950d4f98057927ee29f9/registries/exit_codes.toml).

### A20 — Specify crash consistency, restoration, and time-rule versioning

**Classification:** design gaps to close before relying on persistence/replay guarantees.  
**Anchors:** §12 ledger/CAS; §30 workers; §35 outbox; §36 verification; civil-time handling in §8.

The plan gives detailed logical hashes and replay rules but does not fully specify the durable commit protocol, backup/restore admission, key restoration, or how an interrupted multi-object publish is distinguished from corruption. Correct hashes do not guarantee that the intended root and all referenced objects survived a crash.

Likewise, a site-associated IANA time zone is not sufficient for historical reproducibility unless the time-zone rule version and interpretation of ambiguous/nonexistent local times are fixed. A handwritten civil-time implementation increases the importance of conformance fixtures.

**Revision.** Define staging, atomic publication order, flush requirements, root-last commit, orphan recovery, durable outbox state, key backup/rotation, and restore verification. Record time-zone database/version or a precomputed, signed transition table for each admitted site and interval. Preserve both UTC instants and the source civil-time interpretation where required.

**Acceptance.** Crash at every commit boundary, restore on a clean host, and verify the same ledger frontier and certificates. Test daylight-saving folds/gaps, historical rule changes, negative adjustments crossing civil periods, and a restored old snapshot encountering a newer external book frontier. These are meaningful fault tests, not implementation-mirroring unit tests.

### A21 — Generate the program's governing documents from one typed registry

**Classification:** proposal justified by already observed document drift.  
**Anchors:** §§37–43; appendices containing ADR, invariant, format, and refusal registers.

The registry counts were checked: 121 distinct gates, 53 distinct kills, 231 distinct ADRs, and 316 distinct refusal codes in their principal appendix tables. No duplicate IDs were found in those tables. The problem is semantic drift, demonstrated by MassLb returning after rejection, the two confidence formulas, and unsatisfiable milestone references.

**Revision.** Make a machine-readable registry authoritative for IDs, owning modules, type schemas, prerequisites, milestone introduction, admission predicates, evidence requirements, fallback capabilities, reentry conditions, and public claim effects. Generate the prose reference tables, command schemas, robot docs, and conformance fixtures from it. Keep explanatory narrative handwritten.

**Acceptance.** Check referential integrity, unique owners, milestone DAG consistency, refusal-to-exit mapping, field/type compatibility, and that every public claim has an admitted evidence path. A fixture should mutate one registry dependency or unit type and prove that inconsistent documentation cannot be released.

**Ambition gain.** The plan becomes an executable constitution for the suite rather than a collection of independently maintained tables.

### A22 — Turn kills into typed capability quarantine with explicit reentry

**Classification:** governance design gap.  
**Anchors:** §§38 and 41–43; KILL-CORE, KILL-TWIN-DEMOTE, KILL-TWIN-FLOW, and milestone exit rules.

Several kills correctly protect claims, but the document does not consistently distinguish a failed gate, a fallback satisfying a revised exit condition, a quarantined capability, and a permanently abandoned feature. “All gates pass” and “all green or kills recorded” are not equivalent.

**Revision.** Define each kill's exact effect on capabilities and claims, the fallback that may ship, the residual exit criteria, and the evidence required for reentry. A source outage should quarantine source-dependent claims while preserving work toward restored access. A failed solver certificate should quarantine that solver family without permitting unsupported “exact” claims or erasing the roadmap. Foundational integrity invariants should not become mere warnings due to schedule pressure.

**Acceptance.** Evaluate each milestone under every registered kill and prove that the remaining advertised product is internally coherent. Reentry must require a new versioned qualification, not deletion of a historical failure. Preserve negative evidence.

### A23 — Build a reusable suite semantic substrate, without merging runtimes

**Classification:** ambition-increasing proposal.  
**Anchors:** §§30–35 and all sibling interfaces.

The strongest reuse opportunity is a small shared semantic contract layer: exact quantities, time and vintage, source and claim identity, custody/title events, provenance, uncertainty, confidentiality/rights obligations, and verification envelopes. These concepts recur across aggregates, concrete, accounting, simulation, and mining.

**Revision.** Publish versioned, runtime-independent schemas and conformance packs first. Where justified, package tiny std-only types separately from execution libraries. Keep Cx and scheduler types out of exchange contracts. Let sibling implementations prove conformance across independently pinned runtime versions.

This is compatible with the plan's process isolation. The inspected FrankenSQLite main manifest intentionally aligns with asupersync 0.7 while its published older release used 0.6.2; FastMCP's inspected manifest still pins 0.6.2. Those observations support boundary isolation and capability tests, not opportunistic replacement of all versions with latest.

**Acceptance.** One corpus must decode and verify identically in the relevant sibling consumers. Every schema evolution declares backward/forward behavior and migrations. A suite-wide type mismatch such as MassLb versus canonical Mass should fail before a product release.

**Sources:** [FrankenSQLite manifest at d623bfa8](https://github.com/Dicklesworthstone/frankensqlite/blob/d623bfa8959f1fa859d864264544bc99bc546da9/Cargo.toml) and [FastMCP manifest at b560b529](https://github.com/Dicklesworthstone/fastmcp_rust/blob/b560b529d6d323ed1ffee605c2ad1468636131cb/Cargo.toml).

### A24 — Make twin uncertainty decision-relevant before collapsing it

**Classification:** design improvement.  
**Anchors:** §34.9 KILL-TWIN-COLLAPSE and KILL-TWIN-DEMOTE; §34.3 posterior worlds.

A policy-rank correlation above 0.95 across posterior draws does not prove the posterior mean is sufficient for decisions. Rare reversals, tail costs, feasibility violations, and different objective scales can matter even with almost identical rankings. A mean network can also violate nonlinear relationships satisfied by individual worlds.

**Revision.** Before collapse, test expected regret, worst relevant tail loss, feasibility across draws, and the specific decision class. Retain an uncertainty envelope or representative stress worlds even when routine optimization uses a reduced model. Likewise, plant-output uncertainty does not eliminate potentially valuable district/route-level functionals; demote only the unsupported claims.

**Acceptance.** Construct a high-rank-correlation case with a rare severe shortage or quality failure and require the reduction test to retain its risk. Test whether the mean state is physically admissible. Validate reduced-model decisions against the full ensemble on held-out scenarios.

### A25 — Add an evidence-acquisition and observability planner

**Classification:** ambition-increasing proposal arising from A02–A05.

Once the twin exposes nonidentified directions and decision sensitivity, it can recommend the next measurement that is worth acquiring: a targeted plant disclosure, rail movement observation, moisture sensor calibration, batch sample, shipment reconciliation, or field inspection.

**Revision.** Add an EvidencePlan object whose expected value is computed against specific decisions and uncertainty, including measurement cost, delay, access rights, and model discrepancy. It should compare “act now,” “measure first,” and “choose a robust action” under the same objective and constraints. Record predicted and realized value of information so the acquisition policy itself can improve.

**Acceptance.** In synthetic cases with known latent truth, the selected observation should reduce decision regret more than equal-cost random acquisition. In real use, assess calibration of predicted information gain separately from the business effect. Avoid measuring quantities that merely restate already ingested aggregates.

**Why this increases ambition.** The platform becomes an active system for making the industry more observable rather than only a passive optimizer over sparse existing data.

### A26 — Add end-to-end physical and financial genealogy

**Classification:** ambition-increasing proposal; requires the exact seam and accounting distinctions above.

Connect source quarry/material lot → production batch → delivered load → placement or precast unit → quality test and acceptance → inventory/claim/financial event. Each link should retain what was measured, transformed, assumed, owned, and accepted at that point.

**Revision.** Make the genealogy graph queryable for both forward impact and backward explanation: which placements depend on this later-revised material claim; which costs, carbon statements, warranties, or receivables change; and which actions require a human or contractual decision. Pair it with reversible scenario overlays so users can assess a recall, supplier substitution, specification change, or decarbonization intervention before committing.

**Acceptance.** Revise one upstream material claim and regenerate exactly the affected downstream views and obligations, preserving originally issued certificates. Include split/merge lots, returned concrete, recycled material, ownership changes, and revised test results. This draws directly on the suite's strongest evidence and accounting primitives.

### Repository evidence and actual coverage

The connected GitHub account resolved to Dicklesworthstone. The following evidence was actually inspected, at the references below. These are static source observations, not assertions that builds or gates pass.

| Project | Inspected reference and files | What it establishes | Limit |
|---|---|---|---|
| asupersync | LICENSE at f6389e8fbe5fd755164860d2463d8d7a99b902d4; root and frankenlab Cargo.toml at v0.7.0 | Rider wording; default/nightly features; frankenlab feature activation | No build or runtime test; version tag should be resolved to immutable commit/checksum for the implementation lock |
| frankensim | 97ed07b2227925d015a7052fe22b9b355b9c6878; AGENTS.md, material compiler excerpt, comminution constant excerpt | Menu/component contract restrictions; structured material parsing; 70 μm minimum Bond product constant | No complete corpus census or license audit; no oracle execution |
| franken_accounting | f32c64a610fc1a3ab19f950d4f98057927ee29f9; README, consolidation code, exit-code registry, manifest | Actual capability boundaries, documented qualification status, incomplete consolidation treatments, transport codes | README claims remain upstream reports; no verification of those claims by running code |
| frankensqlite | d623bfa8959f1fa859d864264544bc99bc546da9; Cargo.toml | Main uses asupersync 0.7; commentary explains published 0.5.1/0.6.2 mismatch | No integration build |
| fastmcp_rust | b560b529d6d323ed1ffee605c2ad1468636131cb; Cargo.toml | Exact asupersync 0.6.2 pin; serde_json arbitrary_precision | No MCP round-trip test |
| doodlestein_self_releaser | e8c45e1f9868736cc862c7914b4105d62b09e773; README | Real DSR manifests, required checks, validation and receipt workflows are documented | Documentation inspected, not execution |
| agentic_coding_flywheel_setup | 5e76bc80ef2427808c3cea9371d4349432d04f1a; DSR lesson | Existing suite use of DSR | No execution |
| franken_mining | README and [crates/fmine-gen/src/seal.rs](https://github.com/Dicklesworthstone/franken_mining/blob/main/crates/fmine-gen/src/seal.rs) via main; sealing source blob 2172978c22d0c7e88d43b0f354bfdddfcf1bdf4c | Repository accessible; sealing source inspected | Static source review, not a runtime or full security audit |
| franken_concrete, franken_aggregates, franken_forestry | Exact lookups/searches did not expose repositories in this session; exact lookups returned 404/empty results | Access unavailable through the selected connection | This does not establish that the projects do not exist |

The plan's referenced local research files, probe outputs, source archives, MOR lineage, and numerous E/C claims were not all accessible as independent artifacts. Their presence as references in the plan is not independent reproduction. The retained date/status checks in Part VII identify the primary-source verification performed in this review.

The source inspection retained blob identities and original excerpt offsets. The historical plan pins should not be called “wrong” merely because heads have advanced; a deliberate frozen pin is a reproducibility feature. The missing item is demonstrated capability and qualification at the chosen pin.

### What to preserve

Keep the ambitious national/operational scope. Preserve process isolation around incompatible runtime versions, exact quantities and explicit conversions, independent result verification, content-addressed source evidence, first-publication archiving, synthetic-versus-real asset separation, the no-Cx wire boundary, and the prohibition on pretending missing material uncertainty is measured certainty.

The key revision is to align those strong principles with one canonical schema, a sound uncertainty model, a satisfiable dependency graph, and verifiable admission evidence. That foundation supports a more capable system: an industrial observatory, an evidence-acquisition planner, a cross-company physical/financial genealogy, and a decision laboratory whose claims survive independent inspection.

## Part V — A more ambitious product architecture

The plan already contains the seeds of most of the following capabilities: evidence purchase, material cards, plant twins, dispatch, capital decisions, and causal attribution. The proposed advance is to compose them into complete user workflows and give each workflow a measurable research program. These are proposed capabilities, not assertions that the present system already delivers their benefits.

### 1. Joint material, process, delivery, and placement optimization

Optimize the finished job rather than independent desk metrics. A cheaper mix can demand more mixing, pumping energy, curing protection, waiting, or investigation. A faster truck sequence can damage finishability or placement continuity. A higher early-strength mix can unlock a precast cycle while raising heat and restrained-cracking risk. A useful integrated optimizer must allow these effects to compete under a common economic and physical contract.

Create a PlacementEpisode connected to material lots, mix versions, trial evidence, production state, truck arrivals, pump/crew/form capacity, element geometry, setting, curing, acceptance, and cash. Optimize mix selection, approved adjustment protocols, dispatch spacing, site staging, placement sequence, and curing resources jointly. Where full physics is too expensive, choose reduced models by their error in the actual decision, including constraint and tail risk; a global 2% average error can be irrelevant to a threshold decision.

**Experiment:** compare the joint policy with a competent independently optimized mix-plus-dispatch baseline on held-out hot-weather, congestion, equipment-failure, and material-change scenarios. Measure completed usable placement, total cash, service, rejected material, and the relevant physical risk distributions. Do not treat better truck utilization alone as a win.

### 2. A material-development laboratory that chooses its next experiment

Develop EvidencePurchase into a sequential experiment-design system. It chooses trial mixtures, companion specimens, calorimetry, sulfate/admixture sweeps, moisture samples, and curing experiments according to the decisions they could change. Its budget includes lab labor, material, waiting for specified ages, qualification effort, and lost production opportunities.

The research target is constrained inverse design: find an economically useful material and operating protocol meeting a declared performance envelope, then identify the shortest honest path to qualifying it. Include negative and failed experiments, correlated outcomes, laboratory bias, and domain transfer. Keep an independent confirmation set after adaptive discovery.

**Experiment:** at equal cost, compare the decision reached with random, standard-grid, and experienced-engineer experimental plans. Alternatively measure cost and time to a predeclared qualified decision. The system earns value by resolving relevant uncertainty, not by producing attractive surrogate-model fit.

### 3. An observability planner for the industrial twin

Turn nonidentifiability into a useful output. For each uncertain business decision, show which combinations of plant output, inventory, route cost, supplier reliability, or material performance remain unresolved. Compare acting now, using a robust policy, and obtaining one more measurement.

An EvidencePlan should predict the value of a checkweight, moisture grab, stockpile survey, independent cylinder split, supplier assay, permitted disclosure, or targeted reconciliation. It should avoid paying for another source that repeats the same original observation. Prior sensitivity, observation error, and access rights remain explicit.

**Experiment:** in synthetic worlds, test reduction in held-out decision regret per dollar and per day. In real observational use, measure the calibration of predicted information gain and whether recommendations actually change decisions; reserve causal business-effect claims for a suitable study.

### 4. A qualified SCM supply and transformation network

Model more than a retirement calendar. Link new generation, stockpiles, harvesting, beneficiation, qualification, terminal storage, transport, blend limits, and customer approval. Include the decision to invest in drying, separation, grinding, calcination, testing, storage, or a new terminal. Qualified supply can change through investment and evidence, not just through exogenous availability.

This makes the portfolio of materials broader and makes long-term decarbonization concrete: different options change the distribution of usable material at each plant, the mix design frontier, working capital, logistics, and approval latency. Alternative binder families receive their own applicability and evidence contracts.

**Experiment:** compare procurement-only and transformation-plus-procurement policies under correlated retirement, transport, weather, and specification shocks. A retirement must stop its new-production flow without magically destroying qualified stock. A nominally abundant material must remain unusable when its qualification, beneficiation, or logistics bottleneck is binding.

### 5. A counterexample-guided world and policy laboratory

Retain orthogonal arrays for economical exploration, then actively search for combinations that overturn a candidate's apparent advantage. Search continuous regions, joint material/logistics shocks, tail conditions, and plausible model discrepancy. Minimize each discovered failure into an understandable fixture; feed it into discovery; then confirm revised policies on fresh sealed cases.

Separate predictive distributions, admissible uncertainty sets, procedural boundary fixtures, and speculative stress scenarios. Expected value, robust feasibility, and stress survival answer different questions. A certificate should identify exactly which one it supports.

**Experiment:** seed known failures like the EM-14 aliasing counterexample and measure discovery probability at fixed compute. Test whether the corrected policy generalizes to new adversarial searches, rather than merely memorizing an expanding fixture list. Where structure permits, add verified bounds over untested regions.

### 6. A physical-to-financial genealogy and counterfactual debugger

Make the same event graph answer both operational and financial questions: where did this material go; which placements depend on this assay; why did this cost change; which cash outcomes came from this quality event; and which decisions become questionable after a source revision? Include custody, title, transformations, split/merge lots, recycled material, tested specimens, approvals, placement, invoices, receivables, claims, and consolidation treatment.

For a candidate/baseline comparison, expose the first action divergence, changed physical state, new information, exposure revisions, cash timing, and terminal remainder. Keep sealed data hidden during the experiment and release the authorized diagnostic afterward. Reversible scenario overlays allow users to inspect a recall, source substitution, price shock, or capital project without rewriting actual history.

**Experiment:** a deliberately duplicated liability, a timing-only accounting change, and a real operating improvement must produce distinct, inspectable causal traces. A revised supplier assay updates exactly the dependent views and prospective plans while preserving what was originally known.

### 7. A company optimizer with liquidity, financing, and real options

The company tier should optimize a defined owner or enterprise value while respecting intermediate cash, credit, contracts, operating constraints, and tail risk. Preserve the distinction between profitable and financeable: a positive-NPV strategy can fail because cash runs out before it pays back. Use the corrected economic boundary to compare maintenance, inventory, supplier options, terminal investments, material-development programs, debt structure, and acquisitions.

Represent options to wait, expand, mothball, recommission, retrofit, or exit under uncertainty. Liquidation and harvest are sometimes correct; qualification tests must allow that when the complete economics support it. Long-lived assets and liabilities require explicit terminal treatment, not a residual cash-account number.

**Experiment:** equivalent enterprise and equity fixtures reconcile. Borrowing alone creates no value. A project with attractive expected NPV but an infeasible cash path is rejected or financed under actual terms. A small trial or reversible investment can beat immediate full commitment when learning has value.

### 8. A visual operating workbench and a qualified policy compiler

Keep the canonical CLI, MCP, event log, and independent verifier. Add a human workbench that displays the material-to-placement timeline, resource bottlenecks, uncertainty, source evidence, outstanding obligations, and the consequences of a proposed change. The visual interface should expose model limits and action scope without making operators read implementation machinery.

Connect that workbench to versioned, prospective learning protocols and eventually to compiled bounded controllers. Separate discovery models, frozen confirmation policies, and authorized deployment configurations. A new software build does not necessarily reset the scientific protocol; a changed estimand or unregistered selection rule does. Each deployed capability has a defined action envelope, monitoring, fallback, and revocation behavior.

**Experiment:** representative operators complete a realistic disrupted-shift task with fewer unresolved inconsistencies and better decision quality, under a preregistered comparison. A compiled policy reproduces its validated behavior on its admitted domain. A domain violation results in the declared fallback, not an improvised expansion of authority.

### A flagship scenario that demonstrates the combined system

Use a synthetic but realistic operating episode with five linked stresses: a fly-ash supplier retires, a terminal shipment is delayed, the day is unusually hot, a placement site becomes congested, and a later strength result creates an investigation obligation.

The system first distinguishes new ash generation from usable inventory and recovery options. It evaluates approved substitute materials and the experiments needed to qualify a better alternative. It selects a mix and dispatch/placement/curing plan that fits the actual site resources and thermal history. It compares reservations, replacement procurement, and working-capital consequences. When the test result arrives, it enters the correct contract-specific procedural branch, with the right specified age and authority. It revises one economic exposure rather than recognizing a fresh full remediation loss at every step. Actual cash settles at actual dates, while valuation and estimator outputs remain separately labeled.

The workbench explains why the selected plan changed, which assumptions matter, what remains uncertain, and which measurement would be worth buying next. A revised policy then faces held-out combinations and independently verified scoring. This scenario makes the suite's integration visible and tests whether the individual desks compose into useful company behavior.

## Part VI — A concrete revision and implementation sequence

This is a dependency order, not a recommendation to postpone the ambitious features until an indefinitely perfect foundation exists. Build user workflows against explicit provisional contracts while collecting prospective evidence immediately; prohibit unsupported claims and defective scoring from becoming authoritative.

### Package 1: Repair the semantic contracts

Resolve EM-01–07, EM-17–20, D01–05, A01–02, A07–08, and R03–04/R09/R14. Produce one coherent definition of an observation, a claim, an execution mode, a measurement basis, an economic exposure, a cash flow, a valuation, a score estimator, a physical constraint, and an external determination. Publish short replacement ADRs and counterexamples before expanding implementation against the old meanings.

**Exit evidence:** the posting identity and discount fixture, the branch-correct quality example, a duplicate-exposure case, Shadow-origin learning, authorized-observation noninterference, the all-false regulatory truth table, exact quantity round trips, and the two-plant identifiability fixture.

### Package 2: Make specification and integration admission executable

Adopt a normative registry and generate schemas, envelope examples, formula tables, gate/refusal references, and milestone dependencies. Define production/test/lab/release closures; fix the serde and frankenlab contradictions; pin lossless wire formats and numeric profiles. Establish the proposed DSR qualification/release path with required checks. Preserve process isolation and capability-based upstream admission.

**Exit evidence:** a satisfiable milestone DAG; source/toolchain/feature/closure manifests; standalone solver certificates including negative outcomes; cross-surface lossless round trips; generated examples that decode; and crash/restore tests for the evidence frontier and outbox.

### Package 3: Recompute the domain and economic conclusions

Rerun the low-strength consequence tree, overlapping-window accounting, uncertainty in process variance, specified-age run-out, continuation economics, cash timing, and legitimate tax effects. Repair ash stocks, curing applicability, cement designations, H-3, yield, bridge rounding, and the thermal/diffusion fixtures. Recompute every displayed numerical optimum that depends on a changed event or score definition.

**Exit evidence:** a review capsule that reproduces the revised calculations and records which old conclusions changed, survived, or remain unsupported. Do not carry forward an old VERIFIED label merely because the new code still prints a number.

### Package 4: Upgrade the experimental program

Replace clipped scoring, impossible vintage prerequisites, and universal effective-sample-size claims. Keep frozen confirmation, paired simulation, and explicit alpha accounting. Add folds/held-out world combinations, adversarial search, mechanism-specific foils, covariance-aware inference, calibrated entity resolution, and registered adaptive learning protocols. Count evidence at its actual independent unit.

**Exit evidence:** null and alternative experiments under admitted dependence/tail conditions; the aliasing counterexample; proper-score incentive checks; legitimate-policy positive controls; explicit confidence intervals and support limits; and a prospective forecast archive that never changes its original information set.

### Package 5: Deliver the integrated operating and learning products

Generalize the existing leakage-reconciler strategy to the material laboratory, placement planner, observability planner, genealogy workbench, and company scenarios. Add capability-specific authority contracts. Measure task completion, decision changes, experimental efficiency, and operational effects on their own appropriate designs. Keep prospective observation and learning active while long-horizon evidence matures.

**Exit evidence:** the flagship disrupted-shift episode, a reproducible material-discovery experiment, an independently checked company-value fixture, and an operator workflow whose assumptions, evidence, and permitted effects are visible.

## Part VII — Numerical corrections and checks worth keeping beside the revised plan

These are independent derivations from the stated inputs, not new empirical measurements.

| Item | Recomputed result | Interpretation |
|---|---|---|
| Expected posting plus full residual | m + (L − m) = L | No reduction of fully settled pathwise variance |
| $100 recognition now, $200 loss in one year, 10% rate | $190.9091 under the written split versus $181.8182 for actual payment | $9.0909 artificial present-value cost |
| Incorrect identity confidence, initial 0.78, age = τ | 0.9190665 | Confidence rises with stale evidence |
| Same incorrect identity formula, no evidence, age = τ | 0.6321206 | Confidence appears without evidence |
| 39,500 lb at 146 pcf | 10.0202943 yd³ | Actual mass/density yield |
| 39,500 lb at 148 pcf | 9.8848849 yd³ | Actual mass/density yield |
| Difference between those yields | 0.1354094 yd³ | Distinct from the 0.1151151 yd³ shortage against a 10-yd³ ticket |
| Omitted ncMgO of one mass-percent | +10.92 kg CO₂/t clinker | Regulatory factor overstatement |
| DOE five-project awarded-cohort share | 95.3873% | $1,275.9M / $1,337.6M |
| DOE six-project selected-plus-awarded share | 82.1465% | $1,275.9M / $1,553.2M; different cohort |
| Floored log loss, p = .99, floor = .05 | Truth 0.0399072; q = 1 gives 0.0299573 | False certainty receives a better expected score |
| One-sided 95% false-merge upper bound, 0/200 errors | 1.4867% | Does not establish a 0.5% error bound |
| Same bound, 1/200 errors | 2.3498% | The observed fraction is not a population guarantee |
| Zero-error independent sample for a 0.5% upper bound | 598 | Assumes the specified binomial model and representative population |
| 90% CI for σ with observed s = 512 and n = 30, iid normal | 422.65–655.21 psi | Parameter confidence interval |
| Central 90% sampling interval of s with true σ = 512, n = 30 | 400.09–620.24 psi | Different conditional question |
| 2.3263 / √3 | 1.3430899 | 1.34 is a rounded specification constant, not an exact identity |
| 4% probability of a $20M loss | CVaR95 = $16M | The plan's illustrative calculation is correct |

### Claims and architectural choices that should survive the revision

Preserve the separation among code correctness, model validity, simulated skill, and real effect. Keep immutable first-print evidence, valid/record-time reasoning, explicit measurement bases, typed specimen and acceptance ages, split/merge material genealogy, independent scoring, frozen confirmation, competent baselines, and actual rather than cosmetic group economics. Preserve subprocess isolation where runtime versions differ and the independently verified solver/output boundary.

The review also corroborated important factual and engineering choices. The March 10, 2027 reporting deadline is supported by current EPA materials; the defect is using that date as a public-release retirement clock. IRS Notice 2026-50 exists and should be pinned and assessed instead of remaining a vague unresolved reference. The New York benchmark in the plan has a primary-source basis. FrankenAccounting's incomplete consolidation treatment is already correctly scoped in the plan and is confirmed by inspected source. The material review found the f′cr, Arrhenius/Nurse–Saul, and several other arithmetic examples broadly consistent with their stated assumptions. The alpha-spending and illustrative CVaR calculations checked out.

Sources for these retained date/status checks: [EPA GHGRP](https://www.epa.gov/ghgreporting), [October 14, 2026 Federal Register rule](https://www.govinfo.gov/content/pkg/FR-2026-10-14/pdf/2026-20982.pdf), [IRS Internal Revenue Bulletin 2026-36, Notice 2026-50](https://www.irs.gov/irb/2026-36_irb), and the New York and pinned repository sources cited above. These targeted checks do not establish that every other time-sensitive entry in the plan is current.

The revision should preserve difficult research questions and make failure informative. A valuable outcome is sometimes an unglamorous policy winning, an uncertainty remaining unidentified, or an extra measurement being worth more than another optimization pass. A system that can discover and explain those outcomes will support more ambitious decisions than one that forces every preferred policy and every gate to produce the intended answer.

