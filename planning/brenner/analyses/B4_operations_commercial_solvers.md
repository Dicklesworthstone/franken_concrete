# B4 — Operations, commercial decisions and solvers

| Field | Record |
|---|---|
| Pass / pane | B4 / cod_2 |
| Session | RS-20261128-how-should-frankenconcrete-be |
| Pivotal question | How should order, dispatch, production, freight and price decisions be represented and coupled, and which solver earns each role? |
| Inputs read | Intake and Question of Record, MOR_CASE header, Part C and footer, relevant Parts A–B rows, DR worked examples, R2–R7 topic excerpts and the aggregates R1 precedent. See §3 and §6 for primary-source locators. |
| Commits checked | Mining `b7179c3279`, SciPy `2573856bac`, NetworkX `efbec54488`, FrankenSim `09fa00f3ff`. Full revisions in §3. Concrete's planning workspace has no Git HEAD. |
| Beads filed | `bb-d8v.1`, `bb-d8v.2`, `bb-d8v.3`, `bb-d8v.4`, `bb-d8v.5`. Final research states in §5. |
| Label legend | FACT verified or directly recomputed · DESIGN proposed · HYPOTHESIS falsifiable · TARGET preregisterable threshold · OPEN unresolved with a fail-closed default · [U] literature/claim not verified locally |

## 0 Verdict

**DESIGN.** One event ledger with independent feasibility replay. A rolling insertion/repair policy
writes proposed FC-1 schedules against the same constraints used by exact small-instance oracles.
Use weekly capacity and inventory reservations and time-expanded freight flows for coupling, add
restricted MILP where indivisibility changes the answer, and recognize delivered receipts on verifiable customer terms.
Keep an incumbent-style dispatch rule as a valid fallback and use certificates with bounded scope.

**FACT.** DR's FC-1 examples imply 25.88 and 45.71 average truck-equivalents, $491.80/base load
and $323.80/adverse load if the adverse fleet inputs are reused. Its $99 and adverse domestic
$195/t need independent inputs (E230–E235). Those examples are arithmetic fixtures, not operator telemetry.

## 1 The paradox in operational terms

A truck can be dispatched optimally against its next visible order and still destroy a pour by
starving its later trucks. A quote book can count a project several times while the fleet really
does incur the booked waits. A kiln can make reported tonnes without freeing a silo or satisfying
a terminal's replenishment deadline. Consequently the optimization boundary needs both real
commitments and perishable time, while the observation boundary must preserve ambiguity and lateness.

## 2 Hypotheses

| ID / origin | Claim and mechanism | Sharp falsifier | Expected evidence / cheapest discriminating test |
|---|---|---|---|
| H-B4-A / proposed, incumbent-style baseline | First-confirmed order plus nearest qualified available truck/plant, visible ETA and human-like dispatch exceptions suffice. Rank by stable FCFS ties and apply feasible insertions without looking beyond the next pour. | With all constraints passing, a tiny shared-truck case loses a whole booked pour that a feasible pre-positioned assignment keeps. | Strong simple baseline when slack is broad, fragile at coupled pour windows. Enumerate two jobs and two trucks; compare completed volume. |
| H-B4-B / proposed | A single rolling time-indexed MILP over quote/order, trucks, products, shipments and plant sequences is a workable production hot path. Mechanism is a single feasible-set model with jointly valued opportunity costs. | A model builder emits a matrix that cannot fit the reference host before search, or the admitted local solver cannot deliver an incumbent or deterministic deadline while constraints remain intact. | Exact answers on tiny deterministic cases; dense full day fails a pre-solve dimensional check. Inspect current suite LP/MILP and count variables and dense cells. |
| H-B4-C / proposed | Deterministic discrete-event replay with rolling repair, bounded small exact subproblems and freight allocation yields a practical dispatcher. Resource reservations tie desks together, and shared constraints provide independent replay. | With equal observations and a preregistered work budget, replay cannot reject independent hand-counterexamples, or the paired FC-1 test cannot beat A at the declared service and cash thresholds. | Correct known answers and service-preserving gains concentrated at dispatch conflicts; executed counterexamples today, prospective runtime and holdout gates in §6. |
| H-B4-D / origin: third_alternative | Admit work by signing coarse pour-slot commitments and capacity envelopes, with each desk choosing its own actions; global coupling is an expiring reservation ledger plus explicit escalation. | Two feasible-looking local commitments strand a jointly feasible dependent pour inside a coarse bucket, with no feasible recovery before its deadline. | Coarse totals survive long-horizon plan exchange; indivisible serial pours require finer intervals and conflict witnesses. Enumerate a same-bucket counterexample and test atomic reservation semantics. |
| H-B4-E / proposed | A common delivered-radius and pooled quote-log demand curve can drive all commercial/network decisions. Combine observed quote counts and an average freight radius to infer demand and rival response. | Replaying an unchanged job through several bidder aliases changes predicted volume, or equal-distance jobs switch in opposite ways under a shipment cutoff or a terminal outage. | Spatial cost prior improves structure, but duplicate and modal counterexamples falsify the data shortcut. Clone one scope and switch one arc's availability. |

## 3 Tests, refuter-first

### 3.1 Executed counterexamples and arithmetic

**FACT · scope.** The following stdlib probe isolates A, B, D and E and gives C independent fixtures.
These are invented cases, enumerated using `python3 -I -c`. They provide no simulator runtime measurements
or solver benchmarks.

```python
from itertools import product

# One interval per trip. A can use either truck; B needs truck 0 in both slots.
plans = [(truck, b_times) for truck, b_times in product((0, 1), ((), (0, 1)))
         if (truck, 0) not in {(0, slot) for slot in b_times}]
greedy = max(1 + len(b_times) for truck, b_times in plans if truck == 0)
best = max(1 + len(b_times) for truck, b_times in plans)
print("A loads, greedy/pair-aware:", greedy, best)
assert (greedy, best) == (1, 3)

# Both desks book within the aggregate envelope. A is flexible, B is serial.
locally_booked = (0, 0, 1)
joint = [a for a in (0, 1, 2) if len({a, 0, 1}) == 3]
print("D slots requested, unique, joint A:", len(locally_booked),
      len(set(locally_booked)), joint)
assert len(set(locally_booked)) == 2 and joint == [2]

# Dense assignment to a truck and start bucket, before extra coupling rows.
loads, trucks, buckets = 172, 150, 24
variables = loads * trucks * buckets
rows = loads + trucks * buckets
gib = 8 * variables * rows / 2**30
print("B variables, rows, raw GiB:", variables, rows, round(gib, 2))
assert gib > 2

quotes = [("pour-1", 100)] * 10
before = sum(dict(quotes[:1]).values())
after = sum(dict(quotes).values())
# Same 40 miles, different effective arrival times due to a missed cutoff.
on_time = [route for route, eta in (("X", 2), ("Y", 4)) if eta <= 2]
print("E quote sum, dedup before/after, on-time routes:",
      sum(volume for _, volume in quotes), before, after, on_time)
assert (before, after, on_time) == (100, 100, ["X"])

for label, volume, cycle in (("base", 8.5, 1.65), ("adverse", 7, 2.4)):
    loads = 1200 / volume
    hours = loads * cycle
    contribution = (185 - 112) * volume - 78 * cycle
    print(label, *(round(x, 2) for x in (loads, hours, hours / 9, contribution,
          contribution / volume, contribution / cycle, loads * contribution)))
assert abs((185-112)*8.5-78*1.65-491.80) < 1e-9
assert abs((185-112)*7-78*2.4-323.80) < 1e-9
print("landed:", 82+28+22+24, 160+22, 95+38+30+35)
```

**FACT · receipt.** (A) greedy serves 1 load, pair-aware assignment 3. (D) requests 3 slots,
occupies only 2 distinct slots, and fits both jobs by moving A to slot 2. (B) counts 619,200
variables and 3,772 rows, or 17.40 GiB for one dense float64 matrix before presolve, copies or extra
constraints. This kills that dense encoding under a 2 GiB worker target. It leaves sparse restricted
MILP and time-space methods in contention. (E) quote totals inflate 100 yd³ to 1,000 yd³ while
physical scope stays 100 yd³, and just one of two equal-distance routes meets the cutoff.

### 3.2 RMCDP evidence and checks against the case file

- **FACT.** Kinable, Wauters and Vanden Berghe compare MIP, CP and heuristics for their delivery
  definition, with public instances and lower bounds. Kinable and Trick separate customer selection
  from concrete feasibility in logic-based Benders; their CP feasibility model includes nonoverlap
  and max-gap synchronization. These are distinct benchmark definitions (E337–E338).
  [Kinable et al.](https://research.tue.nl/en/publications/the-concrete-delivery-problem/) ·
  [Kinable and Trick, full text](https://lirias2repo.kuleuven.be/server/api/core/bitstreams/1d01d1a8-1cc8-4ea7-abc0-1a7ca79a01e7/content)
- **FACT.** There is a commercially implemented precedent for bounded mathematical reoptimization.
  Durbin and Hoffman (2008) report a deployed ready-mix decision-support system solving real-time
  order-taking and dispatch models within 1% every five minutes, with time-space networks and integer
  side constraints. This qualifies the negative search in R7/E353. Its reported performance belongs
  to its model, implementation and operator, rather than FC-1 or today's incumbent tools.
  [Durbin and Hoffman](https://pubsonline.informs.org/doi/10.1287/opre.1070.0459)
- **FACT.** Tzanetos and Blondin document 263 selected Quebec days, with real order parameters,
  anonymized dates, calculated Google travel times, and assumed unload and wash values.
  `curl -fsSL https://api.datacite.org/dois/10.17632/b78bc94d95.1 | jq '.data.attributes.rightsList'`
  returned SPDX `cc-by-4.0` for the dataset. The companion article has its own CC BY-NC-ND terms.
  This resolves the declared dataset licence in E338. Check constituent matrix redistribution terms
  before copying source files into a fixture corpus. Use recorded entry time for reveal only after
  checking time-of-day versus date removal, cross-midnight ambiguities and feature availability.
  Group the selected days as benchmark instances. They provide no proof of field service calibration.
  [DataCite record](https://api.datacite.org/dois/10.17632/b78bc94d95.1) ·
  [Companion data article](https://pmc.ncbi.nlm.nih.gov/articles/PMC10189365/)
- **OPEN.** Kinable instance redistribution terms remain unverified. Use published objective/bound
  summaries with citations or synthetic instances until the licence and provenance manifest pass
  review. The Quebec file payload was not downloaded or replayed in this pass.
- **DESIGN.** Archive benchmark dialect, objective, gates, scale, source and revealed-at rules.
  Static quality compares the same served-scope objective against enumerated/HiGHS certificates.
  Dynamic quality evaluates common order reveals and exogenous traffic draws. An offline
  perfect-information schedule is a hindsight bound on that realized instance, with its own label.
  A stochastic policy with less information cannot be graded as if that schedule were available.
  Schmid et al.'s multicommodity flow/heuristic family motivates neighborhoods by pour and fleet,
  with overlapping subproblems as in §6. [Author manuscript](https://tristanconference.org/system/tristan-vi/cd-content/Papers/029Schmid.pdf)

### 3.3 Source inspection and operations analogues

| Anchor | FACT observed |
|---|---|
| FrankenMining `b7179c32797e0919df5be4baec4c3add52b4c743` | Plan §§15.2, 15.5, 16.1, 16.4 and 22.4 at lines 2260, 2371, 2651, 2820 and 4874. `crates/fmine-lp/Cargo.toml:8–12` declares sparse PDLP, with `fmine-evidence` and `fmine-numerics` dependencies. `src/pdlp.rs:136,151,233,274,297` exposes objective, primal violation, result/bound and solve. `src/pdlp/bound.rs:368,380` exposes bound/infeasibility checks. `crates/fmine-decide/src/lib.rs:244` has DecisionCard. No `fmine-ops` manifest was present. |
| FrankenSciPy `2573856bac06e90449bf6a84582854198a82171d` (E175–E176) | `crates/fsci-opt/src/linprog.rs:208` takes dense rows; `crates/fsci-conformance/tests/diff_opt_linprog_highs.rs:447` includes a 50-variable differential. `crates/fsci-opt/src/lib.rs:876,1437,1800,1854,1945` exposes dense assignment, 2,048 default search nodes, a retained incumbent if one exists on limit, and first-fractional branching. `MilpOptions` has no wall deadline. No diff from E175's commit in the inspected paths. |
| FrankenNetworkX `efbec544887ab7fde314779a883619a680a81d04` (E177–E179) | `crates/fnx-algorithms/src/network_simplex_int.rs:40–80,799` exposes exact integer single-commodity flow, including overflow, unbounded and infeasible outcomes. No diff in that file from E179's commit. E178's weight defaults require explicit edge validation upstream. |
| FrankenSim `09fa00f3ff7670093ae7f53f7abd2bb1ca6b5d23` (E134–E138) | `crates/fs-opt/CONTRACT.md:3–10,623–645` describes typed optimization IR and bounded continuous numerical capabilities. It provides modelling patterns and physical kernels. Scheduling, integer flow, siting and quote resolution still need concrete models and solvers. R3-E050/E138 excludes uncorrected Bond for product P80 below 70 µm. |
| Local inputs | `MOR_CASE.md` SHA-256 `064e4aee38e0e6d8a909eb8462deb1a0d3894cac83dd4fb31657f0c8d6406107`; the records above are source inspection, and no Cargo commands ran. |

- **Headframe** transfers offline DES, time-usage categories, read-only vendor observation, forecast
  scoring and analytic queue cross-checks (E032, E045, E188). Build the operational state engine here.
  Mine match factor models a repeating closed cycle. FC-1 has open stochastic arrivals, a mutable
  customer site, shared pumps, time since batching, customer cancellation, multidepot eligibility,
  washout and regulatory clocks. Counting truck availability alone conceals all of them.
- **Pushback** transfers two-sided blend constraints, period inventory and the three-gap
  PlanCertificate, with value based on cash (plan §15.2; R2 §3.5). Cement raw mix has defined oxide
  support and material travel through prehomogenization, kiln and storage. A stationary linear blend
  is a surrogate. It cannot encode temperature, startup yield loss, grades consumed by the next
  campaign, silo line routing, or refractory risk by changing a cutoff grade.
- **Helm** transfers alternatives, no-action, as-of inputs, regret and VOI (plan §22; R2 §3.12).
  A second traffic study has zero incremental choice value when it cannot change a fixed fleet
  decision, under the same action set, timing and risk measure. An SCM lab test can also change
  feasible actions and lead time. A cheap VOI formula with a fixed action set misses those effects.
  Test information cost and expiry; use unresolved ranges for unknown alternative likelihoods.
- **OPEN.** Solver throughput, transport-window feasibility at FC-1 scale, and any shadow-replay
  gains await implementation and common-input comparison.

## 4 Self-attack

**HYPOTHESIS.** C could make its own planner look superior by optimizing the same queue
approximation the sealer uses. The scheduler may front-load work, make later pours infeasible, then
explain them as demand shocks. A clean plan can also depend on a narrow repair neighborhood that
never swaps a plant assignment across two serial pours. Equal solve budgets alone won't catch this.

**DESIGN.** Independently specify the reducer and integer/continuous model matrices, with common
versioned definitions for requirements. Register counterexamples outside the solver compiler.
Attack with site-readiness errors, correlated queues, abrupt driver loss, expiry race, partial pour
and an unannounced terminal delay. Score total tendered work, fixed-book service and outside cash on
identical exogenous seeds. Run a small exact-integer/time-space challenger plus a prespecified wider
swap neighborhood with the same observations and elapsed simulated time. If the independent hard
verifier accepts any planted violation, withhold the certificate. If C fails material-service or
cash gates on untouched scenarios, retain A as operational default and advance the bounded challenger
only after it passes the same gates. If feasibility depends on a cross-desk recovery routinely
missed by reservations, replace that coordination boundary with a jointly solved subproblem.

## 5 Verdicts and bead updates

| Hypothesis | Bead | Verdict | Role and decisive evidence |
|---|---|---|---|
| H-B4-A | `bb-d8v.1` | DOWNGRADE | Baseline and fallback. Case A falsifies sufficiency under competing truck eligibility. |
| H-B4-B | `bb-d8v.2` | KILL | Current dense whole-chain hot path exceeds the memory envelope before search, and its solver has no time deadline. Restricted sparse or exact subproblems remain live challengers. |
| H-B4-C | `bb-d8v.3` | SURVIVE (amended) | Preferred production design conditional on independent feasibility, service, cash and budget gates. Toys establish discrimination only. |
| H-B4-D | `bb-d8v.4` | SURVIVE (amended) | Coarse envelopes for planning plus atomic interval reservations for interdependent commitments. Case D kills coarse-only acceptance. |
| H-B4-E | `bb-d8v.5` | KILL | Project-identity and cutoff counterexamples. Spatial frictions remain a prior family with explicit route and scope state. |

**FACT · bead receipt.** All five creations and final description updates succeeded. The stored
descriptions carry the research state, confidence and refuting evidence. Q-001 is `bb-d8v`, linked as the parent.

## 6 Recommended design

### 6.1 Gates and decisions to fund

**TARGET.** Use these as proposed acceptance thresholds. Register the cohort, denominators,
randomness, baselines and exceptions before comparison.

| Gate / readiness | Arithmetic and required result | Failure response |
|---|---|---|
| B4-01, M0 contract and replay | 12 mandatory counterexample families in §6.10, both valid and invalid boundary members. 24/24 oracle dispositions. Zero committed required-state failures, duplicate bookings or unallocated material. Replay identical scenario, execution config, policy and actions byte-for-byte 3/3 on each supported execution profile. | Withhold release. Fix the invariant or narrow the advertised policy semantics. Keep unqualified inputs in quarantine. |
| B4-02, M0 solver truth | 40 static objective-aligned tiny cases, 10 per dispatch/window, raw blend, time-expanded flow and lot/facility schedule. Exhaustive when discrete tiny, independent solution/recomputation otherwise. All 40 statuses and replayed plans agree with independent witnesses. LP scaled primal residual ≤1e-7 and objective/bound difference ≤1e-7 × max(1, abs(oracle objective)) on solved cases. Flow has exact integer conservation and cost on the identical rounded model. | Quarantine the failing adapter. A disagreement on a weighted or scenario-conditional objective triggers model and unit audit before trusting either solver. |
| B4-03, M1 FC-1 budget | 5–12 sites, 60–150 trucks, 2–4 h horizon. At least 1,000 recorded replans on a declared single-worker reference machine. P95 ≤1 s and every request has a 5 s host watchdog; all produce a replay-valid action or typed hold. Peak worker RSS ≤2 GiB. Store deterministic expansion budget and report p99, fallback count and work by fixture. Host timeout yields a recorded fallback and disqualifies deterministic timing proof for that run. | Revert to A when candidate work budget is exhausted. If watchdog or fallback exceeds 1% (more than 10/1,000) on the cohort, keep optional improvement off until the budget passes. |
| B4-04, M1 FC-1 value | Complete booked-pour service rate paired by day (fixed book) and by exogenous eligible tender cohort (acceptance comparison). Noninferiority lower bound >−0.5 pp. On fixed book, point estimate ≥5% fewer truck-h/accepted yd³, lower confidence bound of savings >0, and outside cash lift lower bound >0. Report stranded volume, refusal rate, backlog, OTD, freshness breaches, wait/overtime and returns. | A remains default when service or net contribution fails. Empty/partial portfolios fail the cohort denominator check. No field claim based on synthetic or Quebec benchmark outcomes. |
| B4-05, M2 FC-2 / FC-3 operations | 20 independently built counterfactual worlds per capability for cutoffs, outages, qualification, curing and bottleneck shifts. All required events conserve quantities and replay; outage and make-buy / bed-capacity reversals match independently specified answers. Require one executable held-out chain with stock, timing and cash reconciliation. | Hold the affected decision desk on the last feasible plan with explicit unmet demand or unsequenced work. Continue scenario-only until data support opens. |
| B4-06, M3 network and markets | 10,000 nodes / 100,000 arcs is a proposed flow-scale target. At least five scaled networks plus overflow, shortage, rebate-cycle and terminal closure sentinels. Report repeat-time median/p95, memory and integer objective receipts. At least two distinct spatial specification families in holdout; register aggregate comparisons by vintage, with physical tonnage and PPI each on its native basis. | Drop unsupported penalties/elasticities and refine decomposition if ranking reverses across admissible assumptions. Scenario output stays conditional when the plant or freight data needed for real verification are absent. |

**HYPOTHESIS · power.** Size the efficiency and service endpoints with one-sided 97.5% intervals.
Stochastic power depends on paired deltas by independent metro-day/world blocks. With
day-level savings SD 15%, effect 5%, `ceil(((1.96 + 0.84) * 0.15/0.05)^2) = 71` pair-blocks
for superiority against zero. For service SD 2 pp and margin 0.5 pp at true zero degradation,
`ceil(((1.96 + 0.84) * 2/0.5)^2) = 126`. Plan at least 130 effective blocks before a value claim.
For five related days per block at ICC 0.20, design effect 1.8 means ≥234 days for 130 effective
day-equivalents under that equal-size approximation. Use blocks with an external holdout;
estimate clustering and paired variance in discovery. Independently size the cash endpoint from
discovery variance and a preregistered meaningful cash improvement. An inconclusive interval gates
the claimed effect. Treat branch/site/season correlation explicitly rather than using individual tickets.

### 6.2 Event and commitment model

**DESIGN.** Proposed modules are logical first and may share one crate until B1 fixes the workspace
boundary. Plan candidates are immutable payloads; the trusted reducer owns commitments.

| Module | Main records / responsibilities |
|---|---|
| `fconc-ops` | `OrderRevision`, `PourSpec`, `Load`, `BatchEvent`, `DispatchPlan`, `ReturnLot`, `EventReceipt`; event loop, coupled resources, official replay, refusals and fallback. |
| `fconc-plan` | `SolveRequest`, `SolveBudget`, `PlanCertificate`, `CapacityOffer`; solver adapters, reservation/sequence repair, fit bounds and lexicographic ordering. |
| `fconc-supply` | `CampaignState`, `MillRecipe`, `SiloBin`, `BlendRequest`, `QualifiedSource`, `BedSchedule`, `PackSku`; process and conversion scheduling, lot custody and stock expiry. |
| `fconc-net` | `ArcService`, `ShipmentLot`, `TerminalState`, `LandedCostBasis`, `SitingCase`; modal paths, inventory, fixed-charge planning and feasibility cuts. |
| `fconc-market` | `ProjectScope`, `QuoteRevision`, `ProjectLinkEvidence`, `Award`, `PriceBookVersion`, `MarketPrior`; own bids, tender outcomes, ambiguity ranges and isolated competition model. |

- **DESIGN.** Use stable IDs for owner/customer, project, procurement package or phase, quote,
  award, order/revision, pour, delivery/load, ticket/revision, mix/spec, material source/lot,
  plant/site, driver, truck and invoice (E362–E364). Resolve identities with source-side IDs,
  versioned mappings and match receipts. Physically realized time, event collection, source
  availability and ledger record time remain separate. `known_at <= decision_at` defines the view.
  IDs bind commitments to the actual lot, vehicle, site, date, route and source of authority.
- **DESIGN.** Events at one timestamp use deterministic precedence (release completed resources,
  apply fact reveals/cancellations, validate pending actions, then acquire/start commitments),
  stable IDs within each class, monotone causality and integer ticks. An expiry at the same
  instant as a new action applies the contract's inclusive/exclusive rule, fixed in the tuple.
  Counter/key random draws by world, exogenous process and entity preserve counterfactual pairing
  across policy order differences. Sensors and observations can arrive late or disagree with physical state.
- **DESIGN.** Use half-open reservations for shared concrete resources; intervals have last safe
  decision time and expire before automatic release. A valid reservation binds `resource_id`,
  versioned requirement checks, extent, interval, plan/input digest, owner, firm/indicative
  class, expiry, supersession and idempotency key. Commit mutually dependent reservations
  atomically against expected versions (truck, driver, lane, inventory, pump and qualified mix).
  On contention/stale version, expose a conflict witness and retry repair with current state.
  For operating approval, an indicative envelope can authorize a quote range only.
- **DESIGN.** Couple kiln/mill weekly supply and daily terminal bookings to dispatch with offers:
  `product × site × time bucket × quantity × basis × firmness × validity`. Firm slots consume
  an interval and inventory entitlement. Holds carry priority and expiry and can be preempted
  only per contract. Let downstream request capacity with cash and service consequences;
  return a valid dual interval from the applicable relaxation, or report a local perturbation.
  A shadow price has product/time scope, units and a valid range. Neither a dual nor a simulated
  procurement promise grants permission to consume the stock.
- **DESIGN.** Money and mass legs post on realized events, once. Dispatch chooses batch volume
  and (if allowed) return disposition. Executed tickets carry produced mass and derived yield,
  accepted and rejected discharged volumes, retained/recovered/disposed fractions and disposition
  charges. Internal business-unit allocations resolve as ledger pairs; enterprise scoring sees
  outside cash and opportunity cost, without adding internal transfer prices (R4 §2.5.8).
- **DESIGN.** Require `Pass` for hard constraints, with `Fail(reason)` and
  `Indeterminate(missing_evidence)` refusing the action. Contract perimeters include terms,
  legal vehicle and driver eligibility, quality/source disposition eligibility and permits.
  Report soft customer timing/retention and contractual cash amounts separately. In a realized
  disruption, keep emergency hold/return outcomes and outstanding customer commitments visible.

### 6.3 Ready-mix dispatch, order acceptance and fleet

**DESIGN.** Hidden-world discrete events account for intake, change/no-show, plant readiness,
material/moisture lots, mix and batch, loading, outbound travel, site queue, unload, washout,
returns and empty reposition. Correlate route delays by weather, zone and shift, site service
by pump/crew readiness, and plant load delays by equipment state. Model partial loads,
site refusal and terminal return queues. New observations expose forecasts with validity windows.
A returned load continues consuming the original age clock and the occupied truck.

**DESIGN.** Accept a tender only with firm/replayable allocation across the committed part of
the pour. Evaluate reject, defer, split where customer permits, alternative qualified plant,
subcontract where qualified, and accept with an inventory/driver plan. When offer expires or
site schedule changes, record explicit revision and release bindings. Book/decline timing is real
to the simulator. Existing commitments get hard priority on constraints and an escalation path.

**DESIGN.** A candidate pairs a truck/driver and plant with a load size and batch/release time.
For sequential discharges at one pump, let `s_k` be start and `u_k` be duration. Require
`0 <= s_(k+1) - (s_k + u_k) <= max_gap` where the order specifies continuity. If several pumps
operate, reserve separate resources plus access lanes and staging. Compute duration using site
service and load amount. End window and acceptance window attest a distinct requirement above
perishability time. Finite resources include one drum/load at a time and loading lanes, wash
stations, travel deadheads, shifts, rest and inventory by approved mix. Use forecast distributions
to rank feasible plans and report shortfall risk; realized release/discharge still recheck gates.

**DESIGN.** Warm-start from the last valid schedule. Reserve started and imminent dispatches,
then build conflict components across jobs, plants and truck availability. Construct a feasible
insertion incumbent, prioritizing already-promised continuous pours and constrained windows.
Explore bounded exchange by load, eligible plant and whole pour, with stable tie breakers. Use
small Hungarian/assignment where separable and limited exact local solve on crossings.
Replan for order revisions, plant downtime, missing site call or stale ETA, with a 10–15 minute
periodic sweep as a starting target. Test 5/10/15 minutes and 2/3/4 h lookahead on discovery
only. Hold departures when committed work has a newer invalid gate. Use a waitlist rather than
deliver a plan discovered infeasible by actual dispatch state. Charge decision latency to virtual time.

**DESIGN.** The baseline A uses earliest committed start with stable FCFS ties, nearest permitted
truck/plant and visible spacing/hold rules under the same inputs. Compare it with dispatcher-style
rule plus relief allocation and with a restricted time-space method. Compute fleet size offline by
enumerating nearby vehicle/shift/lease choices against held-out demand, peaks, mechanic/driver
availability and congestion. Report the marginal value of the last staffed truck, peak service,
return volume, idle distribution and tail delay; mean equivalents from §6.5 seed the search.

### 6.4 Hard dispatch requirements and returns

| Gate | FACT / DESIGN |
|---|---|
| Hours of service | **FACT.** E276–E277. Federal short haul under §395.1(e)(1) is tied to the normal reporting location, within 150 air miles (172.6 statute miles), return and release within 14 hours, 10 consecutive off-duty hours between periods for property carrier drivers, and retained carrier time records. The exemption concerns specified logs/record provisions. The applicable short-haul driver also has the §395.3 rest-break exception. Outside that exception, §395.1(t) permits a qualifying ≥30-minute wait with the vehicle at a jobsite or terminal without other work to count toward the applicable break. §395.1(m)'s construction-materials restart requires its own eligibility. **DESIGN.** Track driving, on-duty, wait-with/no-work, other work, break, release, rest, reporting point, and rolling 7/8-day history across vehicles. Check federal/intrastate and employer scope, dates and retained records. Air-radius is geospatial; departure travel uses permitted road paths. Unknown driver history or exemption ⇒ refuse unless the ordinary rules are independently established. [eCFR §395.1](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-III/subchapter-B/part-395/subpart-A/section-395.1) · [FMCSA HOS summary](https://www.fmcsa.dot.gov/regulations/hours-service/summary-hours-service-regulations) |
| Legal payload | **FACT.** FHWA's Interstate bridge formula uses `W = 500*[L*N/(N-1) + 12*N + 36]`, lb to nearest 500, for consecutive axle groups, plus applicable 20,000 lb single, 34,000 tandem and 80,000 gross limits/exceptions (E278). TxDMV publishes a three-axle annual RMCT permit with 69,000 lb gross and single/tandem limits of 25,300/50,600, with route and legal conditions. **DESIGN.** Compute every axle-group limit and actual distribution including tare, retained material, fuel, water and payload upper density bound. Limit by drum and GVWR, bridge postings and permit-segment overlap. R2's 3-axle 20-ft example gives 51,000 lb gross and (51,000−28,000)/3,950 = 5.823 yd³ as an outer-group ceiling before all other limits. At that gross ceiling 7 and 8.5 yd³ would both fail. State exemptions attach to exact vehicle, permit, dates and route; unknown exemption provides zero extra capacity. Unknown governing route law or axle load ⇒ refuse. [FHWA Bridge Formula Weights](https://ops.fhwa.dot.gov/freight/publications/brdg_frm_wghts/index.htm) · [TxDMV Annual Ready-Mixed Concrete Truck Permit](https://prod-origin.txdmv.gov/motor-carriers/oversize-overweight-permits/rmct-permit) |
| C94 delivery | **FACT.** E258–E261. ASTM lists C94/C94M-26d as active and the scope gives precedence to purchaser quality requirements. NRMCA dates removal of the universal 90-minute rule to C94-21, with purchaser order limit or a producer-established one, and describes the ticket requirement in that edition. Full 26d text and revisions remain OPEN. **DESIGN.** Capture the governing edition, source hierarchy, start/stop events, time/revolutions if specified, explicit absence only when supported, approved extensions and ticket fields under that scope. Track batch clock by mix and version, temperature, revolutions and additions. Contract can bind 90 minutes or other terms. Missing terms ⇒ request completed order terms and hold. Never reset age or infer an override from a later unload timestamp. [ASTM C94/C94M-26d](https://store.astm.org/c0094_c0094m-26d.html) · [NRMCA on C94-21](https://www.naylornetwork.com/nrc-nwl/articles/print.asp?aid=672559) |
| Returns / C1798 | **FACT.** C1798/C1798M-24 addresses returned fresh concrete incorporated in a new batch. Its scope distinguishes this from placement/cure and requires purchaser requirements for the new batch. E251–E252 report returns and rejection in a self-selected sample. **DESIGN.** Track source load, measured retained mass/derived volume, age, additions, custody, SCM lot, reasons and latest allowed disposition. Eligible alternatives are reassign to an independently accepting order, approved fresh reuse/stabilization under verified edition and purchase authority, secondary products, reclaim by process, or permitted disposal. Every transformation consumes the prior return lot and creates linked child material and cost legs. Verify new mix specification and inherited material age/proportion before fresh reuse. Unknown reuse authority ⇒ quarantine for allowed disposal/reclaim once evidence exists. Tank wash water is a separate material stream; one tick of clock expiry can't create salvage volume. [ASTM C1798/C1798M-24](https://store.astm.org/c1798_c1798m-24.html) · [NRMCA quality report](https://www.nrmca.org/wp-content/uploads/2026-NRMCA-Quality-benchmark-report.pdf) |

**DESIGN.** Boundary fixtures include 149/151 air miles with otherwise matched records (evaluate the
ordinary route if evidence exists), 29/30 minutes with and without other work, a bridge-subgroup
failure despite legal gross, permit expiry and route crossing, exact C94 bound and one late tick,
an unrecorded addition/water authorization check, and return reuse with missing source evidence.

### 6.5 FC-1 economics and whole-chain checks

**FACT.** DR:79, 81 and 109–111 with arithmetic independently reproduced in §3.1 match
E230–E235 on the values below. Volumes are all delivered in this simplified comparison.
Materials are charged on batched volume when these quantities differ in the actual model.

| 1,200 yd³/day, $185 net and $112 material per yd³, $78 per truck-hour, 9 productive h/truck | Base 8.5 yd³, 1.65 h | Adverse 7 yd³, 2.4 h |
|---|---:|---:|
| Equivalent loads/day | 141.18 | 171.43 |
| Productive truck-h/day | 232.94 | 411.43 |
| Average active truck-equivalents | 25.88 | 45.71 |
| Integer capacity under fluid averaging | 26 | 46 |
| Truck-h/yd³ | 0.1941 | 0.3429 |
| Contribution/load | $491.80 | $323.80 |
| Contribution/delivered yd³ | $57.86 | $46.26 |
| Contribution/productive truck-h | $298.06 | $134.92 |
| Illustrative daily contribution | $69,430.59 | $55,508.57 |

- **FACT.** At identical output, truck-hour demand rises 76.6%, and illustrated daily contribution
  falls $13,922.02 before other changes. To get 48, specify 8.571 productive hours, 2.52 hours per
  cycle, or an unrounded 5% spare factor applied to 45.714. The 46 integer rounding is a fluid
  equivalent floor on planning effort; actual event counting of residual load, pour timing,
  safety, variability and downtime can raise required fleet size.
- **FACT.** To get the DR's $99/load: at 7 yd³/2.4 h assume $224.80 extras or $152.89 net/yd³.
  Other single-variable fits include 3.921 yd³ at 2.4 h or 6.686 h at 8.5 yd³. No printed
  congestion fixture specifies which; $323.80 is only the result of reusing adverse fleet inputs.
  Keeping the net price, every 30 minutes at $78/h subtracts $39 per load.
- **FACT.** Import base $82 + $28 + $22 + $24 = $156/t; domestic $160 + $22 = $182/t.
  Adverse import $95 + $38 + $30 + $35 = $198/t and costs $16/t more than unchanged domestic.
  $195 domestic implies $35 inland at an unchanged mill price, $173 mill at unchanged inland,
  or a different jointly specified change. R7's claim that both printed comparisons reproduce
  is false from the visible inputs. Basis of DR's illustrative ton remains OPEN.
- **DESIGN.** If a synthetic order uses 600 lb binder/yd³ and 80% of binder mass is bought cement,
  with 0.45359237 kg/lb and the landed prices on a metric basis, cement is 0.217724 t/yd³.
  The $26 base advantage changes material cost by $5.66/yd³ ($48.12 per base load), assuming
  equal approvals, availability and performance and full variable pass-through. The $16 adverse
  premium adds $3.48/yd³. Do not append these deltas to $112 if that base already embeds the
  alternative. Show date/currency, loaded/billable quantities and relevant amortization separately.
- **DESIGN.** Separate variable fuel/driver cost and time-dependent charges from fixed lease,
  regular-pay commitments and capital/maintenance effect. DR's $78/h is an illustration. At
  base volume/load, a 0.30 h cycle reduction saves 42.35 truck-h/day, 4.71 fluid truck-equivalents,
  and at full hourly monetization and 250 days, $825,882/yr (E356). Realize cash only for hours
  that reduce paid variable resources or release capacity filled by demand. Compare same
  eligible cohort and contract service; nominal minutes with no roster/revenue change are not cash.
- **DESIGN.** Load economics join net customer receipts, credits/late credits and bad debt,
  actual materials consumed, clocked activity and salvage/disposal. Report both truck-hour
  diagnostic and total external cash. Penalizing acceptance failures via their real downstream
  costs can inform risk, while objective weights never purchase permission to violate required
  release controls. Attach B7's continuing obligations to rejected, interrupted and open pours.

### 6.6 Cement planning and physical coupling

**DESIGN.** Weekly S&OP chooses quarry blend envelope, kiln campaigns, clinker purchase,
finish grinding and terminal commitments. Daily sequencing fixes imminent batches/campaign
commitments and refines silos and mills. A rolling repair plan handles disruption, with
frozen maintenance and binding limits. Keep an explicit option for lost sales or outside qualified
procurement. A hold means unmet demand is visible, with no implied inventory or authorized expedient.

- **Raw blend LP.** For source dry/ignited basis fractions `x_s` supported on equivalent assays,
  `x_s >= 0` and `sum(x_s)=1`, with minimum/maximum feed supply and quarry constraints for
  this period. With strictly positive denominator and known assay uncertainty,
  apply `n(x) - lower*d(x) >= 0` and `n(x) - upper*d(x) <= 0`. LSF can use numerator CaO
  and denominator 2.8 SiO₂ + 1.18 Al₂O₃ + 0.65 Fe₂O₃ under the configured convention;
  subtract correction terms only when the basis clearly defines them. SM uses SiO₂ over
  (Al₂O₃ + Fe₂O₃), AM uses Al₂O₃ over Fe₂O₃. Impose positive denominator floors,
  lot-specific MgO/Na₂Oeq/Cl/S bounds and linear fuel-ash/bypass approximations only within
  their validated regions. Outside support report Indeterminate. Replay hot-end chemistry
  and uncertainty through B2's reduced-order model. A solver with point assays cannot prove
  a blend tolerance for underlying uncertain lots.
- **Kiln.** Variables `run_k,t`, start/stop, product campaign, corrective and fuels, clinker tonnes,
  stateful refractory wear, outage window, qualified incoming clinker and yield loss.
  Minimum run/down duration, startup fuel/off-grade lots, crew and spare availability, planned
  inspections, emissions windows and sellable capacity must survive timing replay. Fuel,
  quarry/calcinator, clinker and off-spec flows balance mass on versioned bases. A weathered
  kiln enters horizon close with remaining wear/liability from the sealer (E069). Pass a bounded
  validated wear envelope to the solver; never optimize off a free terminal reset.
- **Grinding.** For each mill, assign run and recipe, quantity and begin/end; ordered transition
  `from → to` consumes time, energy and quarantine/downgrade stock. Piecewise throughput
  uses validated product fineness and recipe charts. Shared drives, electrical demand windows,
  packing/diverter constraints and approved substitutions consume capabilities. Track lot identity
  through grinding and blend additions; Type I/II to IL can differ from the reverse. A plant
  can have tonnes of total headroom and zero compatible silo capacity.
- **Silos.** Per facility/bin/product/lot/time, `next_stock = stock + receipts + produced
  − withdrawals − qualified_losses`; enforce usable bottom and capacity with guarded physical
  inventory. Model heels, segregation and purge state; bin compatibility, line routing and
  interface shift lags are hard constraints. A mixable single-grade relaxation cannot promise
  a release. Surface low/credible headroom interval for scheduling and compare actual weigh-in/out.
- **Make/buy clinker.** Compare incremental fuel and avoidable operations plus restart,
  campaign, maintenance and scarce capacity cost with like-spec purchased landed and carry cost.
  Respect minimum cargo/lot, qualified plants/sources and dated use approvals. Convert saleable
  clinker to each cement grade via its clinker factor and add grinding, additions and delivery
  on equivalent basis. Internal transfer price/mill book cost remains a reporting attribute
  (E218–E219, E238–E240, R4 §2.5.8). Can optimally buy at premium when it avoids credible
  missed sales/outage and quality passes. Apply `Power × runtime` and hazard/nonlinear emissions
  checks in local replay when the linear surrogate is tight.

### 6.7 Terminal, multimodal freight and siting

- **DESIGN.** Model dated arc service (road, rail, barge, ocean vessel), cost basis and typed
  endpoints for origin load, destination unload and transfers. Distinguish network permissions,
  actual schedule/booking, expected transit, proof of receipt and carrier contract. Inventory arcs
  advance time locally and incur hold/carry; departures reserve carrier and unloader, arrivals
  add eligible stock only when title/quantity/status predicates are satisfied. Deadline-aware
  customer demand must have a qualified path through terminal, not just connection distance.
- **DESIGN.** Echelon base-stock by product and lead-time quantile is the baseline. For rail,
  hold car/load/unload/empty-return cycles with track slots and access rights. For barges use
  berth, tow, draft and lock/water-level closure. For vessels use discrete parcels, laycan,
  notice/laytime eligibility, berth and unloading rate, duty/insurance and storage. Calendar
  windows reserve a separate silo headroom band. Demurrage is `max(0, chargeable_laytime -
  free_laytime) × agreed_rate` with contractual clock pauses, rounding and proof; accrued
  charges do not imply paid cash. Model rail storage/detention on its own free days and terms.
  [USGS Cement Yearbook tables](https://www.usgs.gov/centers/national-minerals-information-center/cement-statistics-and-information)
- **DESIGN.** Time-expanded flow decomposes allocations only when mass commodity is homogeneous
  per solve, holdings incur additive costs, and mandatory restriction capacities are represented.
  Shared freight, single-bin dedication, discrete cargoes, take-or-pay, minimum loads, berths
  and sticky terminal openings break separability. Either allocate shared capacities explicitly
  before subproblem solves, or price/relax then repair and cross-replay. For commodity/lots that
  compete, an LP dual relaxation gives a conditional lower bound with its accounting basis.
  Never claim the independent flows form a feasible plan unless reservations validate jointly.
- **DESIGN.** Siting is a staged capacitated facility-location problem. Screen dated candidate
  parcels/permits/site constraints, then binary openings/capacity increments with fixed rent/capex
  and lead time in the master. Scenario routing/stock is recourse; learn capacity or infeasibility
  cuts from it. Compare enumeration on small candidate sets and a budgeted fixed-charge master
  around route-flow recourse externally. Keep status of lease vs own, rail interchange, berth
  and permit as explicit bounds. A split project has separate cash and gate transitions. Carry
  NPV, downside service and disruption risk. No single deterministic diameter or historical market
  share justifies a site.
- **FACT.** E226 provides modal aggregates, with 98.8 Mt truck customer shipments and 15.4 Mt rail,
  14.2 Mt truck, 8.76 Mt barge plant-to-terminal in 2023. R6 §§2.7,4.4 has road/rail/water topology
  and public proxy sources. Route topology and mass-flow shares are observable at different
  grains. Private contracted tariffs, interchanges, facility throughput, actual voyage clauses
  and lane prices are OPEN. Run scenario ranges and refuse lane rate claims where inputs are absent.

### 6.8 SCM, precast, and packaged goods desks

| Desk | DESIGN choices and refusal |
|---|---|
| SCM sourcing | `SourceLot × source_plant × process × material_class × quarry/supplier × time`. Maintain samples, adjudicated qualification and the permitted substitution scope (plant, mix version, customer/project and jurisdiction). FSM `candidate → sampled → trial → submitted → approved/rejected → expired/suspended` with explicit effective dates, independent lab/customer approvals and parallel lead-time risks. Buy speculative inventory separately, route only approved stock, with disruption choice among qualified alternatives or revised delivery. E304–E306 provide disposition supply prior, without lot chemistry/C618 approval. An approved-source list bounds eligibility evidence; it doesn't establish inventory or approval latency. |
| Precast/prestressed | Disjunctive interval sequence for each bed/form/cage, plus cumulative yard, crew, crane, curing and erection. Released design and approved embeds precede setup; assign compatible strands/length, cast, cure, test, strip/transfer, store, ship, erect. Early-age strength uses B2/B6 evidence and authorized release. Unreleased quotes, design changes, mould changeover, transfer-strength hold and yard congestion can each stall the cycle. Use precedence-aware list scheduling baseline; tiny exact CP/MILP challenger on a fixed job set. DR:115 E236–E237 gives 90 × 3 × $950 = $256,500/month and +15 cycles ≈$42,750/month before added costs, only when the bed is binding and sold/erectable backlog exists. |
| Packaged products | SKU/bag version, batch and dry blend, pallet/line roster, demand and order, package material, expiry and channel. Schedule pack lot sizes, grades and line clearance, SKU changeover, shelf life, staged pallets and retail allocation. Net cash includes slotting, rebates, damage, chargebacks, returns and warehouse transport. Physical pack receipts are supply events, retailer inventory deltas are distinct from sell-through. Baseline reorder/lot sizing plus sequence repair; use small fixed-charge/lot sizing cases before coupling to a shared silo. Private POS and channel contract terms are OPEN. |

### 6.9 Quoting, price books and competition

- **DESIGN.** A graph starts with a physical `ProjectScope(project, package, phase, grade,
  measure_basis)`. Edges connect bidder/GC/sub bids and their quote versions/options to scope
  with match confidence and evidence. Use deterministic source keys first, explicit contract
  documents second and probabilistic linkage as a hypothesis. Human/authoritative link receipts
  may split or merge prospectively, retaining reversible history. Multiple competitive quotes
  and renewal revisions are alternatives. Exact clone invariance is required. Overlapping or
  ambiguous packages carry a feasible volume interval and candidate sets; a transitive weak
  address match alone may never collapse two distinct pours.
- **DESIGN.** Record open, superseded, lost, awarded, cancelled, released, scheduled, delivered,
  accepted and paid quantities by stage with dated evidence (E362–E364). Expected awarded
  physical demand is the sum of `scope volume × P(authorized award state)` across disjoint scope
  partitions and mutually exclusive award states per scope. Independent probabilities by bidder
  would inflate expected quantity. A multi-award for distinct portions of one physical scope is
  supported by partition evidence with sum capped at net scope. Awards may be partial or expire;
  only accepted orders reserve fleet capacity and enter booked workload. Audit each partition and
  update prospective evidence without rewriting as-known forecasts.
- **DESIGN.** `PriceBookVersion` is keyed by own seller/site, product or versioned mix, customer
  class and eligibility, currency/unit, validity/rules precedence, point of sale, quote basis
  (mill/pickup or delivered), freight zones, fuel/distance/short-load/site-wait policy, rebates,
  expiry, and versioned approvals. A quote binds the version, route service hypothesis and quote
  validity. Changes become new versions, not retroactive rewrites. Require contract-authorized
  extras. Delivered network cost = plant economic marginal cash + dated path/handling/carry
  costs plus scarcity if supported. Delivered quote is its own commercial term and may absorb
  freight. Where quoted delivered margin is unattractive, compare free-on-board/collect with
  alternatives and capture capacity displacement. Never overwrite mill-value data with a
  delivered quote or duplicate a billed freight leg.
- **FACT.** Fowlie–Reguant–Ryan's working paper E331–E333 gives aggregate cement demand
  elasticity −2.03 preferred, alternatives −0.89 to −1.47, import supply 2.47 with SE 1.64,
  plus convex utilization costs with a fitted threshold near 87%. Miller–Osborne report
  Southwest 1983–2003 delivered spatial differentiation with $0.46/metric tonne-mile at
  2000 diesel prices, $0.43–$0.51 across specs. Their sample reports prices per tonne in
  real 2000 dollars (Table 1 notes; §4 results, pp. 232–234). The same model estimates
  median-year industry elasticity −0.02 and median own-firm elasticity −3.22. That rebuts
  a universal −0.8 to −2.1 band (R7 §3.m). The different levels and estimation designs
  are separate model parameters. E334's abstract leaves the dollar year open, whereas
  the full text supplies the price basis and diesel reference. The historic 110-mile
  percentile cited by FRR (E333) and $50.60/t at that distance are sensitivity anchors.
  [Fowlie, Reguant and Ryan, WP 234R](https://ei.haas.berkeley.edu/research/papers/WP234.pdf) ·
  [Miller and Osborne, journal text](https://www.nathanhmiller.org/cementstructure.pdf)
- **DESIGN.** Separate aggregate district demand and import response from origin/plant choice
  conditional on serveable delivered price, lead time and grade. Synthetic competitors act with
  their own hidden capacities, delivered cost trees and private shocks. Compare fixed rival offers,
  independent finite-capacity differentiated sellers, and import-supply shock priors. Calibrate
  to dated public district shipments, modal shares, imports and historic spatial/price indicators
  with proper dimension, survey basis and uncertainty (E206, E209–E211, E226–E228, E331–E335).
  Use aggregate out-of-sample validation by contiguous time and district, check rank across
  competing plausible freight/elasticity families, and register revisions. Never copy historical
  coefficients to live ready-mix buyer conversion. Modern price volumes and load/job win/loss
  require private single-tenant evidence with censoring for selective quotes and unobserved losses.
- **DESIGN.** Fit own-tenant win/loss with project/segment clusters and as-known features,
  time-blocked validation, calibration error and action sensitivity. Separate participation
  selection, award hazard, modeled volume at risk and realized price. Without supported win/loss
  or a credible causal design, publish intervals and simulated scenarios only. Rival actions
  arrive from isolated synthetic roles/public observations in the gym; private competitor prices,
  capacity, bid IDs, model weights and inferred current actions stay out of cross-tenant inputs.
  No shared price adjustments or query paths between rival seats. Detect duplicate quote volume
  and coordinated outputs in a sealed monitor; route actual authority through the agency pass.
  E357–E360 motivate the constraint without turning the historical basing-point model into a rule.

### 6.10 Solver inventory, build path and certificate

| Workload | DESIGN role / admission test |
|---|---|
| Tiny blend / separable one-epoch matches | Consume pinned `fsci-opt::linprog` or `linear_sum_assignment` after B1 closure and rights gate. Dense blend within 50 checked variables initially, then 10, 50, 100, 500 differentials at explicit size gates. Case above envelope defers to sparse LP. Use sparse eligible edges when dense sentinel values would admit forbidden matches. Assignment alone does not implement arrival gaps, driver clocks or multi-plant routes. |
| Period aggregate quantities | Lift inspected `fmine-lp` sparse CSR/PDHG and outward-bound components with exact provenance after rights approval, source-audit dependencies and §6.1. Define sparse rows once and allow that path to fail by status (budget, ill-conditioning, missing dual certificate). Respect units and finite-bound requirements. Cross-check primal residual and safe lower bound separately. Warm restart or downsize horizon as feasible; never promote from a dual bound alone. |
| Single-product freight/simple allocation | Lift `fnx` exact integer simplex kernel after rights approval. Validate authoritative endpoint, direction, cost sign, capacity and unit on every arc; missing route/weight gives no usable arc. Quantize quantity capacity down, hard required demand up under approved representational unit, and disclose when rounding creates a false shortage. Test objective and possible overflow on checked scaled integer quantities/cost totals. A negative finite rebate requires contract provenance; find/resist impossible counterexample cycles; no unbounded capacity sentinel from provider data. Non-Optimal, invalid and overflow yield separate statuses, with local replay or no candidate. |
| Dispatch online | Build a deterministic event runner, rolling constraint-aware insertion, exchange, resource calendars and independent validator. Time-space network/small MIP are refuters and optional restricted neighborhoods; design a deterministic work budget plus independent host watchdog. Keep a warm verified incumbent or hold reason even when a solver cannot find one. |
| Campaigning, grinding, precast and siting | Build domain compilers plus bounded constructive/fix-and-relax repair (campaign blocks, changeovers, bed intervals, facility switches). Only round/commit validated discrete decisions. Compile small independent MILP for fixture exactness and compare lexicographic objectives. When a fixed deadline's cuts/decomposition fail, return last legal schedule with an unserved witness. Big model and incumbent value are separate from certified gap. |
| Physical models and smooth decision support | FrankenSim physical cards feed coefficients and independent physics checks as B1/B2 allow (E136–E139). Use fs-opt typed models and guard patterns for continuous models. Use fs-voi where its assumptions hold and explicit decision trees for eligibility-changing studies. |
| Oracle | HiGHS only from a pinned dev/qualification subprocess. Exchange canonical MPS/solution/status digests with frozen units, bounds, objective direction and tolerances. Solver licence verified from upstream; validate primal and bound independently and distinguish native solver status from a certificate. Keep it off the runtime and production dependency graph. [HiGHS upstream licence](https://raw.githubusercontent.com/ERGO-Code/HiGHS/master/LICENSE.txt) |

**FACT.** Root licences for `franken_networkx`, `frankenscipy`, `franken_mining` and
`frankensim` carry riders, including automated evaluation language in the checked roots'
`LICENSE:24–43` section. Mining's `Cargo.toml:57` declares MIT and its root file has a rider.
Treat manifest labels and std-only dependency closure as insufficient for admission (E119–E123).
**OPEN.** Owner/counsel resolves B1's authorized posture per artefact and usage. Until then
only independent mathematics/known answers and rights-cleared oracle verification feed any
evaluation build, using independently specified kernels or the minimal heuristic where appropriate.
No lift or subprocess is assumed to clear another project's licence.

**DESIGN.** Certificate fields include snapshot/requirements/dialect/config hashes, model purpose,
risk/horizon, exact objective ordering and units, action/state digest, feasibility witnesses,
refusals and unserved events. Include optional relaxation bound, orientation, solver status,
residual/rounding witness and the set/coupling assumptions a proof covers. For minimization,
`gap = max(0, replayed feasible cost - proven lower bound)`; report absolute and
`gap / max(1 currency unit, |feasible cost|)` only on the same objective tier and scope.
For maximization reverse orientation. A relaxation bound only survives if it remains valid for
the compiled common model and cost basis. A rolling plan gap cannot certify another horizon,
sample, or realized field path. Sampling and calibration get distinct evidence. Verify authority
or authorization status separately from mathematical feasibility.

**DESIGN.** Three candidate outputs share one contract. `Feasible` returns hard-checked incumbent
and optional bound. `CertifiedInfeasible` demands a validated certificate for the full requested
scope. `Indeterminate` carries timeout, stale inputs, missing terms or unsupported case and any
last feasible plan whose scope remains current. Keep a bounded solver work profile and wall time
receipt. A candidate from a partial solve can enter dispatch only via full replay of its declared
executable prefix. A capital request consumes an interval/uncertainty envelope with its expiry
and compares do-nothing, delay and expansion (Helm). It does not place bookings.

**TARGET.** The 12 fixture families for B4-01 are (1) shared truck/pump synchronization,
(2) plant calendar/atomic reservation and retry, (3) driver hours/wait/air radius,
(4) weight subgroup and permit route/expiry, (5) contract freshness and recorded water authority,
(6) returned-concrete disposition and lot conservation, (7) quotes clone/partial scope split,
(8) oversold silo or commodity conflict, (9) kiln changeover/outage and inherited wear, (10)
terminal cutoff/demurrage/in-transit stock, (11) SCM date/bed release, (12) internal transfer
price flip with unchanged consolidated cash. Each has a matched passing case.
Reconciliation of event order makes failures reproducible. §3 toys vet subsets of families
(1), (2), (7) and (10); these are not the implemented 24-oracle release battery.

### 6.11 Bets and low-cost rejection tests

| Bet | Falsifier and milestone |
|---|---|
| **HYPOTHESIS.** Dispatch pays first through shared plant/truck sequencing, with no added legal exceptions. | M0 small exact counterexamples expose genuine gap; M1 B4-04 fails on matched eligibility or modeled savings vanish when paid-hour availability and external fees are replayed. |
| **HYPOTHESIS.** Expiring, firm interval reservations are enough to couple dispatch to upstream offers. | M1 immutable holdout racks up avoidable service misses in overlap cases that a boundary-crossing challenger admits with identical information. Jointly solve the critical resource/interval slice, or withhold claimed scale. |
| **HYPOTHESIS.** Most FC-2 decisions fit sparse blend/flow with integer campaign and berth repairs. | M2 exact small yard/campaign fixture misses an economically decisive make-buy flip or outage rescue that depends on shared resources. Integrate only that master/recourse decision, and require interval certificate. |
| **HYPOTHESIS.** Spatial delivered frictions and scope-deduplicated demand suffice for scenario rankings. | M3 using time-split district aggregates, distinct plausible priors reverse the recommendation or have similarly good fit and incompatible counterfactuals. Emit unresolved ranked set or break-even interval and withhold directional capacity advice. |
| **HYPOTHESIS.** A licensed held-out dynamic benchmark adds information beyond static feasibility. | M1 Quebec reveal fields plus NDA dates fail leakage audit or gap/outcome data cannot validate modeled queues. Keep static-public plus wholly synthetic dynamic scenarios, and seek private matched observations before any field claim. |

## 7 Flagship check and falsifier (b)

| Flagship | B4 delivery path | Free-data and quantitative support |
|---|---|---|
| FC-1 metro network | Quote → canonical scope → firm pour calendar → legal batch/assignment → staged discharge/return → externally realizable cash → fleet decision. Hold mix targets to supported release states while B2/B6 supply quality constraints. | **FACT.** RMCDP methods, 263-day licensed benchmark metadata and illustrated economics support schedule comparisons (E230–E235, E337–E338). NRMCA's sample is self-selected (E246, E251–E252). **OPEN.** True U.S. truck/driver/job/pump waits, corridor peaks, return contract details, recorded cancellations, field cost and observed pricing/award outcomes. Open Quebec inputs support methods testing and do not establish observed realized service or cash. |
| FC-2 integrated plant and terminals | Weekly on/off campaigns and conditional blend/ship decisions → mills and silos → modal reservation → ready-mix stock availability. Link alternative fuel and wear to B2, approved permits/limits to B6 and terminal shortage to market. | **FACT.** Public USGS aggregate throughput/modal split and EIA-923 plant-level byproduct disposition (E209, E226, E304–E306). **OPEN.** Plant-level production and private crew/rates, grinding transition costs, silo drawdown, berth laytime and lane rates. Public cement-specific scheduling benchmark not verified (E353 [U]). Publish synthetic cutover/make-buy counterexamples; real quantities remain scenarios or tenant evidence. |
| FC-3 precast/prestressed | Engineering releases and actual order backlog gate bed/form reservations. Curing, quality and owner evidence gate unloading/transfer. Compare extra beds versus curing, yard and staging. | **FACT.** E236–E237 only illustrate bottleneck arithmetic. **OPEN.** Public comparable precast cycle/bed/form/engineering and release sequence logs absent in the checked sources (E353 [U]); controlled synthetic and single-tenant lanes. Claim no structural release on the basis of the scheduler. |
| FC-4 regional integrated company | Assemble desk reservations under company constraints and roll up external cash across cement, bulk logistics, ready-mix, precast and packaged goods. Compare capex against alternative use of bottlenecks with Helm card and valid experiment. | **FACT.** Public disclosures have coarse segment metrics and reported internal eliminations (E221, R4 §2.5.8). **OPEN.** Marginal enterprise cash by route, plant and customer; external vs internal transfer-price gap. Synthetic invariance KAT and one scoped books reconciliation are the evidence for accounting coupling. |
| FC-5 national twin | Dated modal graph and estimated capacities feed scenario reach, rerouting, siting and import perturbations. Aggregate physical lanes score district/country outcomes, with rival data walls. | **FACT.** Published spatial IO and freely available district shipments/imports support aggregate calibration (E209, E226, E331–E335). **OPEN.** Facility rates/output, effective path prices, private buyer response and terminal contract constraints. USGS/EPA/MSHA evidence E225, E275, E281, E298 and Canadian E319 cannot certify observed plant output. Restrict absent-granularity lanes to labelled estimates and scenarios. |

**Verdict on (b).** Falsifier does not fire for B4. Dispatch benchmark inputs and published
quantitative models permit a bounded algorithmic validation. Spatial freight response plus
public district freight/physical totals permits historical and aggregate scenario checks.
No free observed lane has both the required causal design and full detail for today's local
quote elasticity, site starvation costs, qualification latency, plant sequencing/make-buy cash
or terminal demurrage. Reject claims that public inputs recover those quantities. E256's
shipment-derived national ready-mix estimate supplies no independent yardage calibration.

## 8 Plan-ready summary

- **Decision.** Adopt replayable DES with online rolling insertion/repair, offline dispatch and
  fleet comparison, plus qualified exact small-case challengers. A stays the conservative baseline.
- **Indicative modules.** `fconc-ops`, `fconc-plan`, `fconc-supply`, `fconc-net`, `fconc-market`.
  Keep these as modules until dependency and runtime scope is pinned by B1.
- **Spine.** `ProjectScope → QuoteRevision/Award → OrderRevision/PourSpec → Load/Ticket → CashEvent`.
  Carry plant, truck, driver, mix/source/lot revision IDs, observations' availability and actual time.
- **Coupling.** `CapacityOffer` for planning; expiring versioned `ResourceReservation` for firm
  concrete commitments. Atomic plant/driver/truck/job/inventory bindings with conflict witness.
- **Surface.** `order feasibility`, `dispatch plan/replay`, `fleet compare`, `campaign solve`,
  `terminal replenish`, `network site`, `source qualify status`, `bed schedule`,
  `quote prepare` and `project reconcile` are proposed simulation/analysis verbs.
- **Hard gates.** Ready-mix 150 air-mile short-haul eligibility and ordinary driver path, jobsite
  rest exception predicates, federal/state axle groups and permits, per-order C94 limits, C1798
  returned-load disposition and approvals. `Indeterminate` refuses hard-dependent actions.
- **Solvers.** Tiny fsci LP/assignment after admission; conditional sparse `fmine-lp` and integer
  `fnx` kernel lift. Build event calendars, repair, lot scheduling and fixed-charge master;
  HiGHS pinned oracle subprocess only. Confirm suites' riders with B1 before consumption.
- **Certificate.** Replay witness, incumbent and optional same-model bound, plus distinct
  sampling and calibration scope. Scope failures produce typed hold with the last valid plan.
- **Production.** Blend by approved dry/ignited assay basis, campaign and outages, product-changeover
  losses, stateful silos and refractory, make-buy by qualified equivalent delivered cash flow.
- **Freight.** Explicit rail, barge and vessel calendars, inventory, unload, laytime and
  charge rules. Solve additive flows then repair constrained shared facilities, or use recourse
  with fixed-charge siting. Mill and delivered means stay on separate price bases.
- **Other desks.** Date SCM qualification; couple engineering, bed/form and cure release; model
  packaged SKU, pallet, channel and returns separately from bulk inventory.
- **Commercial.** Count net scope once. Retain modelled alternatives and quote conversion
  uncertainty, price book versions and own-tenant fitted response. Rival worlds have separate
  data and policies. FRR and Miller–Osborne are historic, partly conflicting priors.
- **Known answers.** FC-1 adverse 45.71 truck-equivalents; base $491.80/load; 7 yd³/2.4 h implies
  $323.80/load with other inputs frozen. $99 and $195/t require missing assumptions. Base
  delivered cement $156/t import vs $182/t domestic; adverse import $198/t.
- **Gates.** M0 24 hard outcomes and 40 tiny solver fixtures, M1 1,000 replans and ≥130
  effective paired blocks for planned service/efficiency gates, cash endpoint sized separately.
  M2 diagnostic campaign/bed/terminal reversals; M3 flow scale and spatial ranking sensitivity.
- **Kill.** No dense monolithic hot path; no pooled quote-demand curve. Hold claim on any hard
  replay bypass, failed service/value or unsupported ranking. Delay a specific numerical lift
  independently of the semantic interfaces.
- **OPEN.** Verify domain runtime, rights to Kinable instances and Quebec source matrix use,
  governing 26d clauses, non-Texas ready-mix weight rules, data on U.S. dispatch outcomes,
  private contracts, source approval latency, asset outputs and plant/terminal economics.
  Use labelled synthetic cases or licensed evidence with explicit disposition where open.
