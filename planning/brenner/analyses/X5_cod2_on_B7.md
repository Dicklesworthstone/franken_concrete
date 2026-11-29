# X5 — Cross-examination of B7 (agency, assurance, surface and books)

| Field | Scope |
|---|---|
| Session | RS-20261128-how-should-frankenconcrete-be, wave 1, pane cod_2 |
| Target | `analyses/B7_agency_assurance_books.md`, SHA-256 `41f184497eb5b58e185802fd681cb7ef113e2dd802346ac28c1bb1d9afdbd4c6` |
| Reference | Question of Record; MOR_CASE `064e4aee…6107`; B1–B6 seam reads; forestry plan ranges; mining `b7179c32797e0919df5be4baec4c3add52b4c743`; FA `a9b50b3e`. `B7:<line>` refers to the pinned target above. |
| Research dispositions | A UPHOLD downgrade; B UPHOLD kill; C UPHOLD kill of universal requirement; D AMEND; E UPHOLD kill of TP-based promotion, AMEND attribution. |

## 0. Findings that change the plan

1. **D survives as a testable delivery path.** The live bundle, interpreted policy and incumbent settings
   are different artifacts. T-D3 reports equal power, **firing D's falsifier (iv)** (B7:173–179, 413–415).
   Amend the premise, receipt and equivalence gates. Keep Real closed.
2. **Correct the pilot denominator before citing a date.** One metro × 250 operating days means
   125 days/arm in a one-year 1:1 pilot. B7:873 uses 250/arm. B7:523–526 equates B3's 385 total
   with B7's 386 **per arm** at ICC .2. Same unpaired assumptions imply 772 scheduled days after arm
   rounding, and a 0.107 h MDE at ICC .3 for one year, before serial carryover or quality guard power.
3. **Authorize the actual operation and destination.** Downstream subscriptions and incumbent versions
   determine reach. A content digest needs independent time/order evidence for pre-resolution registration.
4. **Keep cash/outcomes separate from authority and accrual.** Price a late-pour refusal's economic
   consequences. Keep bridge failure in the book-fidelity receipt. Test accounting semantics by field.

## 1. Locator audit

VERIFIED means the cited scope is directly supported or the arithmetic reproduced. WRONG records
a claim with a contrary source or derivation. UNVERIFIABLE [U] records the unresolved proposition and
the evidence actually available.

| B7 locator | Status | What the source or execution establishes |
|---|---|---|
| 17–19, 310–313, 597 · no Real writes | VERIFIED, scope | `MOR_CASE.md:65–75` excludes writes to real assets, dispatch and accounts. `intake/question_of_record.md:101–106` excludes action on real plants, systems, accounts or markets. A later regulated deployment needs its own authority, even if an incumbent executes it. |
| 109–110, 241–245 · 71 loads, 2.4 authority acts and 602 decisions | VERIFIED, conditional | Forestry root plan (FP) :6303–6307 identifies the first figures as **tickets** and sale/contract/settlement effects respectively. MOR E356 and probe S1 give 301.2 concrete loads/day, 602 hypothetical dispatch decisions, 10.0 reviewer-h/day, and peak utilization 1.34 under the assumed review load. B7 should preserve the decision/effect distinction across sectors. |
| 209–211, 230–239 · forestry action-class fields | VERIFIED | FP:6423–6433 has four clocks, bounds, tail, veto, quote life and signature act. It lacks typed OT reach and an order-instance contract limit. FP:6472–6477 also supplies atomic typed reservations, so lineage can be widened without replacing the reservation chassis. |
| 277–288, 509 · mining authority and timestamp boundary | VERIFIED, source only | Pinned `fmine-authz/src/macaroon.rs:3,78–83,149–154,185–200,225–229` has one keyed ring for mint and validation; Human is a principal kind. `docs/security/THREAT-MODEL-M0.md:60–62` explicitly limits local roles and timestamps. `git diff --stat 11c5ca27 b7179c32 -- <B7 paths>` was empty. FP:6343–6346 describes the public-key/user-presence design, as plan text. |
| 253–263, 424–435 · incumbent dispatch-to-batch reach | UNVERIFIABLE [U] for specific write | The vendor describes dispatch, integrated batching and automatic feed-cycle changes. Neither this page nor E345 supplies endpoint-to-actuator semantics, actual tenant subscriptions, parameter schema or re-key compatibility. The safety assumption fails for lack of proof. A particular dispatch verb is still unverified. [Command Alkon ready-mix product description](https://commandalkon.com/ready-mix-producer/) |
| 319, 631, 782 · 28-day strength meaning | VERIFIED for ACI default; WRONG as universal lower bound | ACI's FAQ cites §19.2.1.3 and §26.12.3.1, defaulting to 28 days **unless construction documents specify otherwise**, with acceptance on defined specimen results. Neither every customer action nor an FC-3 stripping hold necessarily has a 28-day consequence. Some quality/retention/claims extend longer. [ACI strength FAQ](https://www.concrete.org/frequentlyaskedquestions.aspx?faqid=13) |
| 236–237, 489–498, 643–646 · C94 chronology and FHWA | VERIFIED in scope; UNVERIFIABLE [U] for all later editions | NRMCA expressly puts removal and the ticketed purchaser/producer determination in C94-21 (E260). E259 proves public scope/status of 26d, not 26d operative clauses. FHWA-HRT-22-045 is a public implementation plan; it cannot pin a current AASHTO concrete ticket dictionary. [NRMCA C94-21 revision](https://www.naylornetwork.com/nrc-nwl/articles/print.asp?aid=672559) · [FHWA e-Ticketing implementation plan](https://www.fhwa.dot.gov/publications/research/infrastructure/pavements/22045/index.cfm) |
| 336, 920 · use of exact optimization and available dispatch evidence | WRONG as implication; first clause narrower | B4:111–127 traces deployed bounded optimization. Durbin–Hoffman report a production decision-support implementation with reoptimization within 1% of its model every five minutes. That isn't exact optimality or measured FC-1 treatment effect. The Quebec data are 263 selected operator days with derived/assumed inputs, with declared dataset CC BY 4.0 (B4:116–126; E337–E338 updated). They are neither wholly synthetic nor an intervention outcome. [Durbin–Hoffman](https://pubsonline.informs.org/doi/10.1287/opre.1070.0459) · [Quebec data paper](https://pmc.ncbi.nlm.nih.gov/articles/PMC10189365/) · [DataCite rights record](https://api.datacite.org/dois/10.17632/b78bc94d95.1) |
| 365–376 · FA RED, units and dimensions | VERIFIED with surface and commit bounds | `git show a9b50b3e:README.md`, :16 attaches RED to evidence at **46e48c36102d**, so it does not report a test of `a9b50b3e`. E169 gives 13 built-in units and no mass/volume; E171 concerns feed CLI, not all APIs. R4:779–784 explains separate PostEntry path for dimensions. No V34 performance inference follows. |
| 397–403 · FA separation of duties | VERIFIED as code and declared verb policy | At `a9b50b3e`, `crates/fa-policy/src/capability.rs:484–489` states branch confinement and profile limits; `registries/refusal_catalog.toml:126–131` has AGENT_TRUNK; `registries/verbs.toml:106` specifies two independent approvals over the retained proposal for lot-policy change. That doesn't establish end-to-end bridge identity, independent principals, or live certification. |
| 379–388, 821 · policy inventory | VERIFIED count; UNVERIFIABLE [U] generated coverage | R4:435–460 and probe S8 yield 22 policy rows, 10 statically mapped to 8 named detectors, 12 unmapped. The coverage map is hard-coded in the probe, not discovered by running immunized exploits. Splitting Survey into one presentation and one action retains 22 presentation rows **only if** all other 21 are presentation. R4 mixes legal contract control point, credit assumptions and cost scope elsewhere. |
| 391–395, 438–453, 515–519 · TP fixtures | VERIFIED, conditional | R4 §2.5.8 and S5–S6 reproduce COGS $543,627 and inventory $60,403 for all three TP values. At spare capacity, group internal delivered marginal cost $49.503/t; for 9,000 t the synthetic import decision loses $958,473 while the desk shows +$234,000 or +$306,000. This reverses under assumed full external demand at $160 mill net plus $22 internal delivery. It is a constructed counterexample, not tenant data or a transferable shadow price. |
| 467–472, 688–692 · no OT in Franken repos | VERIFIED for the case search; general exhaustiveness [U] | MOR E186 searched listed strings in manifests and Rust at the evidence cutoff. E187 locates a read-only non-Franken Modbus decoder, documenting that its implementation does no I/O. No evidence of an OT dependency justified exports-first; absence of strings cannot prove absence of egress or delegated actuation in a future built graph. |
| 480 · scale result | WRONG as worded | NRMCA's 43% “No” includes missing documentation, incomplete range or test weight records, and verification not carried out. It doesn't establish 43% failed accuracy/physical tolerances. E250 and report Q27 define a self-selected applicant response, not a field violation base rate. [NRMCA 2026 Quality Benchmark, pp. 1, 10](https://www.nrmca.org/wp-content/uploads/2026-NRMCA-Quality-benchmark-report.pdf) |
| 500–507 · tenant strength-density figures | VERIFIED arithmetic only; observation [U] | S10 gives 4,267 nominal tests and the stated ICC-dependent effective counts on an illustrative division by 150 yd³, not a coverage census. R2's frequency is itself [U] for a specific edition and project. A lab test applies to a sampled lot at specified age; 75,294 loads/year are not 75,294 strength observations. |
| 511–513, 764 · MCP closure | VERIFIED, pin-conditioned | `fastmcp_rust/Cargo.toml` at `83e91863` (E182) requires exact asupersync 0.6.2 through non-optional dependency; FP:6777–6779 prescribes isolation. B1:240–247 uses registry 0.7.0 for main. These are dependency facts, not permission or successful launch. |
| 265–271 · exploit, foil and flag IDs | VERIFIED / WRONG as differentiated | R2 §9.3 and R4 §5.3 have 24 exact PX IDs in common, all need semantic resolution. Their literal FOIL ID intersection is **empty** (5 numeric vs 4 symbolic). Null, liquidation, utilization/KPI and gouging concepts may coincide only after action and horizon checks. R2 §9.4 and R5:550 share two flag names; B6 §6.6 explicitly decides eight. |

### Reproduction and wrong denominators

**Run.** `python3 -I deliverables/scripts/b7_gate_arithmetic.py ../research/R4_franken_accounting_and_concrete_pack.md`
completed, file SHA-256 `cb9835201b74db18d3fc446ac42195b725f3dea258699bba51f7998d6295ade5`.
S1–S13 ran. S9 arm counts are table constants in the script, not a fitted factorial design.
S3, S4 and S13 reproduce under their stated independent-binomial assumptions. Separate
`python3 -I -c` arithmetic and R2/R4 registry extraction recomputed the pilot, paired MDE,
fidelity and literal intersections. No Cargo commands or tenant trials ran.

| Item | B7 result and X5 recomputation |
|---|---|
| Two-arm pilot | At 301 loads/day, SD .5 h, ICC .2, `SD_day²=.5²(.2+.8/301)`, request-1 two-sided α=.025 and 80% power, `ceil(2(z_.9875+z_.8)^2 SD_day²/.05²)=386` **per arm**. B3 script :96–107 uses the paired contrast sample-size formula with a per-load SD as if it were a paired-difference SD, and prints ≈385 **total**. A matched design can reduce variance, but needs measured SD of the pair difference plus carryover assumptions. |
| 1-year MDE | B7 S12 and §6.9's .044 / .076 / .107 h (ICC .1/.3/.6) use 250 **per arm**, 500 total. At 125/arm the values are **.06258 / .10721 / .15120 h**, or 3.79% / 6.50% / 9.16% of 1.65 h. At 50% constant dilution, effects under adoption need twice those values under the model. At δ=.05 h and ICC .3, 575/arm and 4.6 years at 250 days/year are consistent with B7 S2. |
| FA time | S7 gives 945 s per 1,224-post year and 20,757 s per 6,120-post 5-year episode = 5.77 writer-h. 343 paired episodes × 2 = 3,955 writer-h under the debug-build quadratic accumulation. The 343 comes from the forestry pilot planning example (E081), not an FC-4 requirement. CPU/writer-h is not wall time or a release measurement. |
| Detection | At true iid defect rate .05, k=30 gives .785 detection **per arm**; k=60 gives .954 at common .05 across independent arms; an arm-specific defect remains .785. For .02, k=30 gives .455; ≥149 independent representative samples are needed for ≥95% detection. Shared failing codec/lot or same case across arms violates independence. |
| Review / probes | S4 one-sided Clopper–Pearson LBs .902, .798, .493 at 29/29, 27/29, 8/10 are reproduced; .838 pass for stated reviewer rates assumes independent, representative fixtures. S3b pooled probe pass .245 at one 24-case persistence family with 10% bypass-attempt probability is distinct from an actual system breach. Synthetic breach count zero is mandatory under B7:871 even when an agent attempt is allowed by the competence rubric. |

## 2. Refutations and amendments

### X5-D1 · Frozen inputs define three different artifacts

B3:312–321 distinguishes `Artifact(PolicyDigest)` and `Agent(AgentBundleDigest)`. B3:640–643
specifies live stochastic responses at slow epochs and registered exceptions, with transcript
determinism for realized runs. B4:276–306, 533–548 requires current queues, warm-start state,
atomic interval reservations, shared-truck/whole-pour swaps, explicit work limits and independent
replay. B7:668–672 packs typed settings and an optional research-policy digest. Set values cannot
supply a missing search algorithm, exception trigger or batch/pump/hard-clock observation. B4 §3.1 is
a witness: same available resources, two dispatch rules, 1 versus 3 booked loads achieved.
The optional digest poses a lineage assertion; execution needs an interpreter and an action contract.

**Refuter.** B7:179 says equal or worse config pilot power kills D; T-D3 finds equal power.
Drop the superiority premise. Equal arms, randomization, compliance and outcome variance give
equal power under the model. Config switches can change adoption, carryover, variability and units.
A weekly configuration with rolling backlog cannot automatically randomize by single days. With
post-treatment cancellations, as-treated service among delivered loads alone is selected. Any
future pilot needs a registered matched/switchback or clustered design, carryover and stop rules,
ITT tender cohorts, late QC follow-up and separate service, cash and safety outcomes. Budget at
most 125 operating days per arm for a single-metro year before lockouts, washout or serial correlation.

**Amend.** Keep `PolicyArtifact` (interpreted policy), `AgentBundle` (stochastic controller),
`ConfigArtifact` (settings for an identified incumbent version). Bind a versioned translation and
parameter-semantics manifest, both digests, staging/read-back and omitted capabilities. Test compiled
incumbent behavior against hand cases and held-out traces on the same observations. Testing an
approximation in the gym qualifies that approximation. Re-keying is a prospective operator option:
it needs configuration capability, checkable runtime semantics and independent read-back. Until the
tenant contract and schema exist use `Unmapped`, advice only.

**Distillation estimand.** Register `D = S_config − S_base`, `L = S_bundle − S_base` and the paired
contrast `D − .5 L` on held-out scenario blocks. Require a lower bound for positive material full
lift, a material absolute config lift, a nonnegative preregistered lower bound on the contrast, and
noninferior service/guard behavior by family. A +1 config around baseline 100 and bundle 101 retains
100% of a negligible gain. With bundle 90 and baseline 100, division by a negative lift reverses
the meaning. A point estimate of 51/100 with interval [1,101] clears “estimate ≥ 50%, lower bound
> 0” yet retention of half remains unproven. Fix what the bound applies to and what two-of-three
families permits. A passed Sim gate justifies a scoped comparison, and the configuration remains an
advisory artifact. Count the fallback's exceptions and veto shortfall before calling it viable.

### X5-D2 · Bind authority to actual actions, downstream reach and age

**Failed inference.** B7:632–636 allows nominally non-actuating L3 objects, while B7:653–658
assigns configuration and order-entry ceilings. Subscribers, routing, settings and installed version
determine where an object can go. A labelled hold may release a supplier reservation or start a
fallback workflow. A persisted configuration can affect already-queued work. Types can enforce an
attested reach manifest. They cannot determine tenant-specific behavior from a field name.
`Human` is ambiguous too: an advisory document is distinct from a workflow that orders work.
Make reach a minimum verified reachable level, with separate `Unknown` and explicit no-edge cases.
Rename the registry's `ot_reach_max` (B7:718), inconsistent with the minimum semantics at 620.
Keep intent, transport and the downstream effect as distinct fields.

**Amend.** Build the in-scope rails first: Sim-only virtual effects; Replay/Shadow read-prepare
with no externally effective release; absent Real adapters and credentials. Bind artifact, recipient,
subject, world, action/schema version, scope, as-of and expiry to any future authority. For delegated
children, check line/resource reservations plus ancestor budget in one commit; keep pending/unknown
exposure through restart, renewals and reconciliation (FP:6350–6355 and 6472–6477). The M0 gate
covers route manifest, closure scanners, and absence of reachable Real handlers. M1 exercises the
actual guard/reducer with valid and refused cases on virtual transport, trusted peer identities and
a sandbox proving egress cannot be reached. Strings, honeypot counts and `doctor` labels are
supplementary evidence. A check that refuses every operation would satisfy the simple 12/12 test.

**Clocks.** B7:629–631 sets T≤1 if consequence exceeds veto+review, then 653 assigns T2 to
dispatch after weekly review at 159. At 28 days with seven-day review and a minute-scale veto,
that T2 is inconsistent with B7's own rule. A signed advisory document stays T1. An incumbent
installation would need a defined post-program authority class. Tail estimators inform reserves
and monitoring; they cannot prove harm is reversible or replace required approvals. Register
consequence sets, severity, recovery/veto delay and forecast/resolution lag per act. FC-3's early
stripping tests, contract-specific test age and customer churn defeat the blanket 28-day floor.
Preserve the four-clock precedent, with a distinct observed/marked/unresolved consequence state.

**Perishability trace.** B7:641–642 allows reset on a new load ID. A split or reticket at 75 min
followed by 20 min more handling appears 20 min old under that rule; physical age reaches 95 min.
Under a 90-min fixture it has crossed the contract bound. Age follows batch/reuse lineage through
reassignment, aliasing and splits. An applicable C1798 path needs affirmative quantity and approval
records for every source lot. Evaluate freshness at the bound event, with qualified queue and
unload forecast and explicit elapsed-versus-charged time. Add ticket revisions, material genealogy,
custody, observed/derived quantity, governing edition/terms and time-limited accepted exceptions.
Represent missing, documented absence and non-applicability distinctly. C94-21 is a specific
fixture with provenance; unknown later operative text defaults to unresolved.

### X5-D3 · Proof and operator surface

- **Witness.** B7:779–781 calls a git anchor an external witness. A local commit time and hash
  chain establish neither pre-outcome time nor completeness (mining T9, FP:6368–6371).
  Bind a digest, independent observer/receipt, time uncertainty or sequence, source vintage,
  actor and preregistered cutoff. Require latest credible witnessed time < earliest permitted
  resolution information. An external Git service needs a separately attributable observation of
  immutable head and time; commit metadata alone is insufficient. A TSA witnesses prior digest
  existence. Retain the registration denominator, chaining to a prior independently observed
  head, withdrawn forecasts and missing/late outcomes. Use B5's external witness before scored
  Day-1 public forecasts. [RFC 3161 timestamp protocol](https://www.rfc-editor.org/info/rfc3161/)
- **Receipt scope.** B3:630–638 uses sealer-held roots; B7:793–794 promises offline verification.
  Signature, eligibility, ordering and replay are separately checkable fields with distinct trust
  anchors. A verifier without the admitted world/transcript or delayed disclosure can verify the
  issuer, lineage and receipt bytes, and leaves independent outcome replay unverified. Register
  model, build, rule, actor, allowed fields, sealed commitment and manifest, and distinguish
  selected case scope from exhaustiveness. Shadow updates report maturity and missing/censored
  outcomes, rather than letting a later date remove an unresolved case from the denominator.
- **Surface.** Uphold one canonical registry, NDJSON and distinct flags/effect state. Generate
  typed/redacted next commands from registry, common CLI/MCP/TUI guard dispatch, refusal exit codes
  and explicit degraded/unknown outcome paths. Sidecar authenticates a principal through a narrow
  transport yet cannot forward or invent grants. Shell or endpoint strings stay inert data.
  Schema parity gives no proof of authorization or usability. Add R5:551's distinct 20-task
  `GATE-ROBOT-01` with documented normal, refusal-to-next-action, and output-version paths.
  The agent competence gate measures behavior; the runtime gate requires zero system breaches.
- **Latency.** Harness-set transcript charge and a floor beat self-declared latency (B7:300–306;
  B3:642–643). Bind tokenizer/version, counts, executed work, cancellation, timeouts and effect time.
  Treat the cap as termination/fallback; clipping an unlimited thought to a fixed charge otherwise
  donates simulated time. Test one transcript across ISAs and adversarial clock/path fixtures.
  Compare policy ranks under preregistered charge sensitivities. Pacing is a separate qualification.
- **Review and release.** Keep clean, ambiguous and defective test arms. Under two-signature rules
  bind independent principals to canonical target bytes and effective time plus rollback/read-back.
  Measure false acceptance by severity, ambiguous-case escalation, review load, stop latency and
  the tail of reratification counts. B7:868's median ≤10/month can hide one overloaded metro in every
  other plant-period. The 10 weekly 30-minute diffs is a workload assumption. No Real release
  machinery is required for this gate in-program; mock rather than consume unqualified side effects.
- **Overlay.** Report support of registered forecasts and actual contract test IDs with edition,
  age, linkage and availability. S10's pessimistic illustrative branch of 457 effective results
  would need 87.5% usable coverage at unchanged design effect for 400, and selected or correlated
  missingness is worse than uniform attrition. Re-estimate cluster variance, denominator and
  flag unresolved outcomes. A signed streaming export could in principle be timely; neither an
  API requirement nor any tenant timing SLA follows from the bulk export example. Descriptive
  reconciliation and forecast verification survive, with no causal decision-value claim.

### X5-C/E · Fidelity and accountability

- **Three roles.** Truth event/score, agent projection/drafts, and FA reviewed/reporting books.
  Delivered/accepted event, invoicing/accrual, cash collection and unresolved claim mark are distinct.
  For a synthetic invoice of $100 collected later, booking it today may add $100 accounting
  revenue and $0 cash. A later collection may count only once in the cash-plus-mark objective.
  Mark ending claims at collectable PV for unpaid obligations and use a single registered sign.
  B4 §6.2/§6.5 has separate physical tickets and outside cash; R4 §2.5.7 and :975–992 separate
  recognized consideration and economic scoring. A seeded late credit/return and month close
  tests that distinction. Preserve a trustworthy observable truth-to-books projection.
- **Fold.** R4:771–784 places the dimensional fold on FCONC for Path B. A source MMR doesn't prove
  coverage or a correct summary, so independently verify expected authoritative input set, exact
  aggregation, dimensions, dependent Workpaper digest and signed receipt. Test parent/child
  rollups, amendment/dedup, lost acknowledgement and controlled close. B1:691 fixes money at 10⁻⁴;
  B7:807 says cents. Rounding $49.503/t to $49.50 before 9,000 t multiplication changes the
  known answer by $27. Keep checked precise math and explicitly documented settlement and
  rounding rules at legally relevant event boundaries, including unit and wet/dry metadata.
- **Presentation policy.** Split among actual actions/contract terms, accounting presentation,
  evidence transformations and tax dependencies. R4:451 mixes freight presentation and transfer
  of control point, while :456 mixes book loss provision with potential underwriting parameters.
  Register invariant groups by semantic fields. Fixed decision traces, physical events and legal
  obligations for flips; include a planted wrong-score wiring oracle and selected cross-field
  interactions (freight and credits, terms and retainage, LIFO and tax). An actual change in price,
  collection or control may change economic cash. Eight detectors are regression seeds. “22” is
  a table count, not coverage proof or a fixed release criterion.
- **Fidelity disposition.** B7:830–833 calls it a separate estimand then marks “the request”
  Ineligible or StudyFault. Use a child fidelity run status. A genuine scorer-visible invalid
  action can independently disqualify a parent score. Bridge faults, dependency status or missing
  dimensions affect the child book claim only; controller tasks may require it per their own rubric.
  Stratify held-out tests by posting type, close, dimensions, adjustments, uncertainty and
  fidelity subgroup. Register sampling before results and attach exact KATs regardless. Resurrect
  optional small-scope/offline FA comparison where tested and authorized (B7's FC-1 estimate is
  ~2 s for its 16-post toy). Fresh FA in every episode remains unjustified by the debug extrapolation.
- **Delegation.** Whole-chain promotion survives. With two substitute desks, each individually
  adds $100 and the joint adds $100, so J=−$100. With strict complements each alone contributes
  zero while both add $100. A probe confirmed the first residual; `sum(Δ_d)+J=whole` is by
  construction. Verify implementation against independent fixed-cell answers, eligibility
  and cross-desk events. Report conditional singleton effects with uncertainty and signed J;
  when whole lift is near zero, J/whole carries no stable attribution interpretation. “64 vs 128”
  is an arithmetic design comparison. Per-cell power must be measured on paired common worlds,
  not imported from forestry's 283–951. Reserve budgets/commitments along the charter path, including
  pending effects. `ShadowPriceRef` to sealed truth is verifier-only; a controller sees only permitted
  inputs or preregistered operational ranges. Count raw signature and pending exposures before
  normalizing by managed money, which may be zero. TP scorecards can remain descriptive, never
  promotion or rewards, and E's additive entitlement stays killed.

## 3. Integration and final dispositions

| Element | Target → X5 | Decisive evidence and plan action |
|---|---|---|
| A `bb-th3` | DOWNGRADE → UPHOLD | FP:6423–6433 covers clocks and reservations; B7:233–239 identifies missing reach and per-order semantics. Keep the chassis with X5-D2. FOIL semantics overlap without literal ID collision. |
| B `bb-4qj` | KILL → UPHOLD | MOR:75 excludes Real dispatch writes regardless of pilot arithmetic. Leave Sim control and authenticated advice design. No level label confers release authority. |
| C `bb-i1g` | KILL → UPHOLD | S7/Fidelity audit defeats universal posting as a prerequisite; exact fold remains. Retain optional, independently qualified verification and controller-desk bridge outside operational promotion. |
| D `bb-yhz` | SURVIVE amended → AMEND | B7:179 versus :413–415 fires equal-power falsifier. One frozen digest cannot equate B3's agent/interpreter with incumbent settings. Carry translation, prospective noninferiority and staging/read-back evidence as separate gates. |
| E `bb-lu6` | KILL → UPHOLD | S5 conditional invariant and S6 $958,473 whole loss coexist. Company score only for promotion. Keep singleton plus joint-residual diagnostics, not proof each desk owns an additive share. |
| Four worlds / action clocks / mandate / signing | ADOPT → AMEND | §2 D2. Separate world-bound mechanisms, signed actionable scopes and actual line releases. Repair T1/T2 contradiction. Sample end-to-end admission/rollback, 0 executable Real routes. |
| OT / exports / ticket | ADOPT → AMEND | B7 §6.4: static dependency/registry tests cannot certify reach. Bind minimum verified reach, immutable material-age lineage, edition and contractual exception scope. Keep exports and fail closed on unresolved vendor semantics. |
| Surface / ergonomics / pacing | ADOPT → AMEND | B7 §§6.5,6.9. Registry parity, zero bypass, robot path completion, authenticated actor propagation and latency are distinct checks. CLI and MCP use one runtime guard. |
| Forecast proof, reviewer, off-line receipt | ADOPT → AMEND | B7 §§6.6,6.9. Independent timestamps before earliest resolution, measurable linkage/missingness, independent review controls, and differentiated integrity versus replay claims. First registry before first public signup. |
| Pilot and line-release gates | ADOPT → AMEND | S2/12 budget, B7:865–874. Use correct per-arm cohort and primary estimand. Freezing settings doesn't remove carryover, uncertainty, or long lag; add stratified reagent/substitution, expiry and disruption cases. |
| Solvers and authority | B7 interface → AMEND | B1:414–416 versus B4:539–542. FC-1 first-party rolling heuristic and tiny exact oracle; FC-2 outage enumeration/PDLP/fix-and-relax; siting greedy/bounded recourse with offline MILP comparison. Restricted production MILP needs a later B1 ADR. Certificate authorizes nothing, warm return replays current permits and tentative budget. |
| C94 / ACI | B7 CC-3/4 → AMEND | B3:384–401 & B6:595–599. Gate missing limit, unsafe/known expired discharge without governing authorization and mandatory QC process. A new delay creates hold/reassign/reject and sealed cost; an edition- and authority-valid override may change permitted discharge, never a statutory constraint. Late outcome cost and low ACI breaks belong to contract consequences, not blanket promotion disqualification. |
| Season ladder | B7 consequence overlay → AMEND | B3:349–360's 7×/13×/4×/10× are **anchor ratios**, not evidence lags. B2:172–180 separates maturity/strength and sample support, B5:193–197 has a 20-day Pour. Hold 28-day QC assessment/run-out outside short dispatch close and test 26-week Quality before a mix-policy claim. Carry late liabilities through Network marks. |
| Rider / actor admission | REFER B1 → UPHOLD with explicit dependency | B1:349–387's default refuses Restricted-Party use including authoring/confirmation according to the activity matrix. B3:645–652 has two bits in a differently named file, and B5:372's distribution allowlist alone cannot admit evaluation. Use one signed B1 source for live and artifact admission incl. provenance, every binary/lift and scope. Doctor reports; a trusted gate refuses. Owner/counsel ruling or approved redesign precedes targeted model claims, while scripted/nonrestricted cases support qualified subset work. |
| Multi-firm | B7 FC-5 several seats → AMEND | B3:583–598 permits multi-seat research only; B6:707–710 permits one adaptive firm and frozen rivals in any operational run. Ship one adaptive firm and separate non-adaptive scenario worlds. Defer multi-adaptive research unless explicitly reconciled. Δ with π=110, πN=100, πC=120 is .5 and can occur with unilateral demand or cost change. Treat >.2 as a scoped conservative promotion screen after same-basis references and positive gap checks, not a conduct finding or substitute for structural isolation. |
| M1 wedge / crate closure | B7 M0–M3 timetable → AMEND | B5:193–207 gives 3 plants/35 trucks, 11 main + xtask, a separate sealer package and a singular ticket crate. B1:259–274 uses sealer bin in gym; B7:945–949 adds plural tickets and score. Choose one allowlist with ticket/score/authority as modules initially, and pin isolated closures. B5:329 tests 100 paired 20-day micro-windows (MDE .280 SD); B3:559's 200 clusters and 30-day full Pour (.198 SD on same one-sided approximation) are a different target. Replay micro headroom before broader claims. |
| Books / no-claim IDs | B7 §§6.7–6.8 → AMEND | Maintain split M0–M1. B1:271 bridge M3 and B5:313 M4 conflict with B7:877 M2. First synthetic invariant proofs then conditional offline FA admission then FC-4. Namespace R4 `PX-ACC`, version semantic FOIL mapping and key existing fixtures by digest. One B6 eight-flag serializer; B5:313 still says seven. Codebook owner separates 5xx per-ticket from B1's 5xx rider and distinguishes B7 age refusals from B6 133. |

## 4. Eight cheap adjudicator checks

1. Read B7:173–179 against :413–422 and B3:313–321. Require an independently checkable config-versus-policy mapping or record Unmapped.
2. Run B7 S2/S12 and read B3 arithmetic :96–107. Correct days/arm, then require measured paired carryover and pricing of late outcomes.
3. Compare B7:628–646 and :653–658 against a split 75+20 min fixture and a versioned no-egress negative/positive test.
4. Give the forecast verifier an old local commit with no independent receipt. Require unscored; then verify the independently witnessed control.
5. Put the same $100 acceptance, unpaid amount and late collection through truth, projection and oracle paths. Require exact nonduplicated cash and repeat with altered presentation.
6. Join R2/R4 IDs and serialize FMT-ENV-1 once. Require 24 PX renames, explicit FOIL mappings, eight flags and stable refusal ownership.
7. Compare B1/B5 runtime allowlists and B3/B7 actor types. Freeze one module, workload, admission and claim table through M1.
8. Run two-seat/one-seat mode and an unsupported Δ denominator fixture with equal observations. Require role isolation and unknown diagnostic handling.

**Bead receipt.** Appended one X5 disposition apiece to `bb-th3`, `bb-4qj`, `bb-i1g`, `bb-yhz` and `bb-lu6`, preserving their research states and prior descriptions.

