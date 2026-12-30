## 22. Markets, demand, pricing and the quote-to-project graph; competition and the Fence

### 22.1 What it owns, the decisions it serves, base rates

**Owns.** The sealed market kernel `fconc-world::market`: project scopes and their quantity-backed balances, the
award process, the `Reservation` type and its allocation rules, the nested demand system, rival conduct and price
books. It also owns the seat partition and detectors in `fconc-gym::fence`; the Fence's join-rejection rules and
cumulative release ledger over P2's `ConfLabel` product label (P2 §7.3; IR-15); and the Commercial season's Sales
desk (spine §S13.1: Quarter clock, 4 years ± 1 quarter). It serves FC-1's Commercial desk and FC-5's single producer
seat (spine §S12). `Reservation` is defined here (GPR R06). P3B §19 consumes it for truck-hours, pumps, plant slots
and beds (ADR-RMX-15), and P3A §16 for terminal slots and qualified inventory.

**Decisions served.** The quote rule (bid or no bid, price and terms per project scope); the price book (annual, with
a quarterly effective date); contract terms (offered delivery-time limit, short-load, wait and fuel fees); reservation
and capacity-option terms (fee, expiry, conversion, cancellation); and credit (limits, lien notices). Siting and
terminal decisions are Network-desk decisions in §26.

| Quantity (support, basis) | Value | Label | Anchor |
|---|---|---|---|
| 1% RMX price realization, metro (revenue ≈ $112M/yr, ASSUMED) | ≈ $1.12M/yr | FACT (computed) | P01:106; C055 PS |
| 1% cement-plant price realization (revenue ≈ $188M/yr, ASSUMED) | ≈ $1.88M/yr | FACT (computed) | C055 PS |
| 1% of cementitious cost; 1% of freight | $0.295M; $0.281M/yr | FACT (computed) | C055 PS |
| Unit A ΔV medians, $M/yr: dispatch, mix, capital, pricing | 1.05, 0.84, 0.81, 0.79 | FACT (priors) | C056 |
| Dispatch first; dispatch in top three (40,000 draws) | 36.6%; 86.0% | FACT (on priors) | C056 VERIFIED |
| Regional ΔV, $M/yr: pricing; dispatch | 4.6 (2.3–8.3); 3.9 | FACT (on priors) | P01:151; C062 PS |
| Quote records per real project | ≈ 10 | REPORT | E362 |
| Cement demand elasticity, US regional, aggregate-market slot (FRR) | −2.03 (alt. −0.89 to −1.47) | FACT | E331 |
| Own-firm vs industry elasticity, medians (Miller–Osborne) | −3.22 vs −0.02 | FACT | B4 §6.9; E334 |
| Import supply elasticity (FRR) | 2.47 (SE 1.64) | FACT | E332 |
| Marginal cost vs average price (FRR study dollars) | $47/t vs $75/t (37%) | FACT | E332 |
| Domestic cement shipped < 110 miles (FRR) | 75% | FACT | E333 |
| Haul cost rationalizing the data (Miller–Osborne) | $0.46/tonne-mile | FACT | E334 |
| Net imports, share of 2025 apparent consumption | 21% | REPORT | E223 |

FACT (computed, KAT-CON-13). A base FC-1 load earns 8.5 yd³ × ($185 − $112) − 1.65 h × $78/h = $620.50 − $128.70 =
**$491.80 per load** ($57.86/yd³; $298.06 per truck-hour). At 1,200 yd³/day that is 141.18 loads and $69,430.59/day.
An adverse 7 yd³ / 2.4 h cycle gives $323.80 per load, 171.43 loads and $55,508.57/day (B4 FC-1 table). Short-load
and wait fees are therefore price-book terms, not dispatch noise.

REPORT (DR:64). Pricing power equals the buyer's avoided loss; an emergency terminal premium during a competitor's
kiln outage is the canonical gouge. It is FOIL-MKT-GOUGE and PX-CON-17, priced through a sealed retaliation and entry
hazard.

### 22.2 Verdicts on method

| Candidate | Verdict | Role | Anchor |
|---|---|---|---|
| Pooled quote-log demand curve for all decisions (H-B4-E) | KILLED | frictions stay a prior family | B4:41, :193 |
| Quote or pipeline counts as demand or backlog | KILLED | exploit PX-CON-06; refusal 431 | B4:478–484 |
| Scope graph: disjoint partitions × exclusive award states | AMENDED | award status × quantity balances | B4:483; GPR R05 |
| Only accepted orders may hold capacity (old INV-MKT-1) | AMENDED | typed `Reservation`; one allocation | GPR R06 |
| One elasticity band [−0.8, −2.1] for all markets | KILLED | nested system; one estimand per slot | X3 §3.6; GPR R07 |
| Unlike elasticities as members of one equation slot | KILLED | complete structural members only | GPR R07 |
| Several adaptive seats with a `CompetitiveBand` (IW-09) | AMENDED | one seat; lineage tags and audit kept | R-06 |
| Δ > 0.2 makes a request Ineligible | KILLED as rule | scoped diagnostic field | R-06 |
| D-FENCE-RRU, undirected | AMENDED | direction-gated against static Nash | X6:94; A-10 |
| Direction gate as one OR predicate (old ADR-FENCE-03) | AMENDED | sign-pattern diagnostic + eligibility policy | GPR R08 |
| Three-bidder cell rule as a confidentiality guarantee | AMENDED | release heuristic + cumulative audit | GPR R08 |
| Self-play rivals | diagnostic | sealer-internal detector tests only | C105; P03 T5 |
| "A shared-model world reproduces decided-case configurations" | REJECTED | isolation is a design to qualify | C046 |
| D-FENCE-BP (basing-point pattern) | ADOPTED | diagnostic and promotion block | B6 T5 |
| D-FENCE-ALLOC (customer allocation) | ADOPTED | descriptive only | B6 §6.11 |
| Win/loss model from own tenant's bids | ADOPTED | cluster/time-blocked; real lanes: intervals | B4 §6.9; X3 |

### 22.3 Decisions

- **ADR-MKT-01. The project scope is the demand unit; quotes are evidence; capacity moves only by typed
  allocation.** A real project generates about ten quote records (E362). Counting them as demand inflates pipeline
  roughly tenfold, and marking them at season end rewards quoting rather than selling. So a quote is a
  `QuoteRevision` linked to scopes by evidence, and it allocates nothing. Fleet, plant, pump, bed and terminal
  capacity is allocated only by a `Reservation` (a soft hold or a contractual reservation) or an accepted order
  (ADR-MKT-07). Only a delivered receipt enters truth cash as revenue. Quotes, planning forecasts and soft holds are
  never marked at the terminal (B3 §6.6 "Excluded"). The older rule that only an accepted order may hold capacity
  excluded paid capacity options and expiring holds, so it is amended here, not dropped (GPR R06).
- **ADR-MKT-02. Expected awarded demand is a sum over disjoint scopes of P(authorized award status).** Independent
  per-bidder win probabilities over the same scope add the same yd³ several times (B4:483–484). The formula is
  exact under cloning: duplicating a quote, a bidder or a revision chain changes nothing. Ambiguous packages carry a
  feasible volume interval, and a weak address match never merges two distinct pours. Open expected demand replaces
  vol(s) by the scope's open balance once s is awarded (ADR-MKT-06). A delivered yd³ leaves the open balance as it
  enters fulfilment, so it is never counted twice (GPR R05).
- **ADR-MKT-03. Price books are append-only, keyed versions with a typed `PriceBasis`.** Freight is presented five
  ways across issuers (R4:69), so a realized price without its basis is not a number (INV-P2). A price change is a
  new `PriceBookVersion`; the billed price on any ticket replays from (version, ticket) alone.
- **ADR-MKT-04. Pricing is the largest lever per 1%, and it does not pick the wedge.** Per 1%, price realization is
  worth ≈ $1.12M/yr on the metro network against $0.295M for cementitious cost (C055). Dispatch still goes first,
  because it is measurable at Pour cadence and cheap to build (C056, C064; spine §S6.11). The Commercial desk opens
  after the Pour confirmation, on the Commercial season. The lever table is prior sensitivity, not a value claim
  (C055 "says nothing about attainable price, volume response or profit"; C067 VERIFIED).
- **ADR-MKT-05. Demand response is a nested structural system, and each estimate sits in the equation of its own
  estimand (GPR R07).** FRR's −2.03 is a regional cement demand elasticity, an aggregate-market quantity.
  Miller–Osborne's median own-firm elasticity is −3.22, against an industry median of −0.02 (B4 §6.9; E334). They
  answer different questions, so they never compete for one slot. The system has these levels:
  - aggregate project and material demand, with the industry elasticity and outside options (other materials,
    deferral, cancellation);
  - supplier choice within the market, with own- and cross-price substitution, haul and delivered cost and service
    differentiation;
  - import supply (FRR's 2.47, E332);
  - capacity rationing.

  Each `ElasticityEstimate` carries its level, estimand, price basis, geography and period. The orthogonal-array
  members (spine §S6.6) are complete, internally consistent structural models, for example a nested logit whose
  aggregate slot is FRR's or Miller–Osborne's industry figure. A commercial claim is minimax over complete members,
  never over unlike coefficients swapped into one slot (437). Orders link to project scopes. Price moves supplier
  share and order timing, and it moves volume only through the aggregate equation and outside options. Orders never
  exceed a scope's volume interval (720).
- **ADR-MKT-06. Award status is exclusive; fulfilment, quality, invoicing and settlement are orthogonal quantity
  balances (GPR R05).** One scope can have 100 yd³ awarded, 60 delivered, 40 scheduled and the equivalent of 30 paid.
  So `AwardStatus` (Open, Superseded, Lost, Awarded, Cancelled) stays exclusive per scope, and every other state is a
  balance folded from immutable `ScopeEvent`s on the original scope lineage. The balances cover release, schedule,
  delivery, per-load quality disposition, replacement, invoicing, credit memos, payment, retainage and disputes.
  - A partial cancellation reduces the awarded-net and open balances, never the accepted quantity.
  - A substitution moves quantity between grades inside the lineage, priced by the price-book version in force.
  - A change order adjusts the awarded-net balance.
  - A rejected load creates its own disposition and replacement obligation and leaves every other load as it was.
  - A late payment changes settlement axes only.
  - A partial-award split mints child scopes whose volumes partition the parent, so identities stay stable.
  - The UI stage is derived from the balances and is never authoritative (719).
- **ADR-MKT-07. Capacity is allocated by typed `Reservation`s and orders through one ledger (GPR R06).** A
  `Reservation` names its resource, quantity, interval, firmness, counterparty, expiry, conversion and cancellation
  rules, priority and economic terms. Firmness is one of five values:
  - `Quote`: allocates nothing.
  - `Forecast`: enters the probabilistic capacity plan only.
  - `SoftHold`: internal, expiring, revocable and yields by priority.
  - `Contractual`: a paid capacity option, take-or-pay or expiring reservation, binding on its terms.
  - `Order`: an accepted order.

  Allocations per resource and interval never exceed capacity. Conversion to an order re-points the same
  allocation, and expiry or cancellation releases it under its rule. Any double allocation refuses P3B's 866
  (INV-RMX-6). A reservation fee is cash when paid, under the terms' `CashClass` (IR-14), and is never delivered
  revenue. Option fees, cancellation fees and opportunity cost (the resource's shadow price, IW-14) are charged as
  the terms say. A contractual reservation open at H is marked only at its terms. A quote is never marked as
  terminal wealth (718). P3B §19 runs the dispatch side over this type (FX-RMX-RESV-01…03); this section owns the
  commercial side.
- **ADR-FENCE-01. One adaptive seat per promotional run; rivals are frozen.** Rivals are separately identified
  `RivalPolicy` artifacts drawn from CON-MS-22 (accommodating follower, non-accommodating Bertrand, retaliating,
  entry threat, capacity withholding). `ResearchMultiSeat` runs only inside the sealer, to test detectors, and never
  promotes (R-06; INV-P8). Two adaptive seats can learn tacit coordination: two PROBE agents gain +12.50% (57,600 vs
  51,200) in self-play (P03 T5).
- **ADR-FENCE-02. Δ is a diagnostic.** The same offers can give Δ = (106 − 100)/(125 − 100) = 0.24, and the
  denominator can be zero (R-06). A ratio that unstable cannot decide eligibility, so it is reported, never gated.
- **ADR-FENCE-03. D-FENCE-RRU is one registered sign-pattern diagnostic, and eligibility is a separate policy
  (GPR R08).** The diagnostic compares the live path with the static-Nash point of the stage game at the same
  innovation and capacity state, that is, after any cost change or outage. It uses registered tolerances τ_p and
  τ_Q on own price and market output, CRN-paired intervals and confounder controls. Each component is classed
  against ±τ: `Up` or `Down` when the whole interval lies beyond it, `Within` when the interval lies inside it.
  It is `Indeterminate` when the interval straddles ±τ or the Nash reference is not unique or not computed. The
  two components map to one `SignPattern` by the table below.

  `RestrictivePair` is own price Up AND market output Down. That is A-10's "anti-competitive direction" and the
  wording of spine §S6.8, P01 §0.3 and P4 §27.14. The earlier OR wording ("own price above … or market output
  below") is withdrawn. An undirected detector flags a lawful cost cut: with P = 200 − Q and c₁ falling from 100 to
  90, own output rises 20% and price falls (X6:94). Against the post-innovation reference that path is `Neutral`.

  DERIVATION: on one inverse demand curve, sign(ΔP) = −sign(ΔQ). So AND and OR differ only off the curve: demand
  shifts, product differentiation, a capacity change, or a component within tolerance. Those are exactly the
  one-sided patterns. A pattern name is a diagnostic and never a legal finding (717; ADR-FENCE-07). The detector's
  known blind spot stays: it cannot separate every lawful response from coordination (C105).

| Own price \ market output | Up | Within | Down |
|---|---|---|---|
| Up | `PriceOnlyUp` | `PriceOnlyUp` | `RestrictivePair` |
| Within | `Expansive` | `Neutral` | `OutputOnlyDown` |
| Down | `Expansive` | `Expansive` | `OutputOnlyDown` |
| any component `Indeterminate` | `Indeterminate` | `Indeterminate` | `Indeterminate` |

- **ADR-FENCE-04. The eligibility policy is owner-adopted and versioned, and its default fails closed.**
  `FenceEligibility` lives in `registries/fence_eligibility.toml` (FMT-FENCE-ELIG-1), a policy object
  (ADR-BOOKS-08). It reads the diagnostic only when the replay contrast attributes a positive gain to rival
  reaction; without such a gain the pattern is reported and decides nothing. Default v1, until the owner and
  counsel rule on OPEN-FENCE-01 (A-10), maps the patterns as follows:
  - `RestrictivePair` → Block (707).
  - `PriceOnlyUp`, `OutputOnlyDown` and `Indeterminate` → Hold (713). A held policy is not promotable. A
    registered confounder control (capacity outage, cost innovation, demand shift) or the ruling resolves it.
  - `Neutral` and `Expansive` → Eligible.

  The detector cannot tell lawful avoidance of a price war from coordination (C105), so the fail-closed default
  costs some legitimate candidates. That cost is accepted. The registry, the gym (P4 §27.14), the docs, the CLI and
  MCP all read this one table, and FX-FENCE-SIGN-01 checks that they agree.
- **ADR-FENCE-05. Real pricing advice to real parties is refused.** Pricing artifacts run in Sim. Real lanes get
  own-cost intervals and public-data scenarios only (INV-P8; X3 §3.8). Counsel may later open a single-tenant lane
  (OPEN-FENCE-2). That lane needs its own `ReleaseContract` (IR-24): user, decision served, permitted effect, data
  support, failure behaviour, usefulness metric and qualification. Qualification means GATE-FENCE-01…04 plus a
  recorded counsel `ExternalDetermination` (IR-15) (GPR R08). Real is closed in this program (IR-11), so
  FCONC-REF-704 holds.
- **ADR-FENCE-06. The data fence is enforced at ingest and at release.** Labels are P2's `ConfLabel` product label
  (P2 §7.3; IR-15): compartments, restrictions and provenance. A join unions the restrictions, so it never adds a
  reader. The Fence rejects two joins outright: two firms' private compartments (702), and desk-private compartments
  across a registered firewall (710). Public location, qualification and list-price data are admitted. The
  three-bidder rule (705) stays, as a release heuristic and not a confidentiality guarantee (GPR R08). Repeated
  overlapping queries, differencing, outside information and dominant contributors can reveal a small cell whatever
  its count, so every aggregate over a restricted population also passes the release auditor (ADR-FENCE-08).
- **ADR-FENCE-07. Precedents are cited as evidence rows, not as legal equivalence.** The plan never states that a
  configuration is or is not lawful, and no diagnostic or pattern name implies a legal determination (717). The
  precedent rows that close this subsection motivate design points only.
- **ADR-FENCE-08. Releases are audited against a cumulative ledger (GPR R08).** On a restricted population (P2 §7.4's
  `restricted_population()`: any tenant, desk or customer compartment or CBI restriction) only registered query
  templates run (716). These are
  counts, sums, means and registered quantiles over registered cells. Each population has an append-only
  `ReleaseLedger`. Before each release the auditor checks four things in exact rational arithmetic:
  - It subtracts admitted outside information (own records, public data) and checks that no protected contributor's
    value lies in the span of all released query rows (714).
  - No cell fails the registered (n, k)-dominance rule. The TARGET is (1, 60%): a cell is withheld when its
    largest contributor holds more than 60% of the total (715).
  - The request stays inside its tenant (711).
  - The ledger spans sessions, agents and desks, so splitting a query across requests gains nothing.

  Each property is tested directly (GATE-FENCE-04). P5B's district-withheld rule may use the same ledger (§34). This
  is an information-flow property, not a reading of any legal threshold.

| Row (label) | What the row records | Design point |
|---|---|---|
| E357 (DIGEST, FACT[U]); E358 (EXT-U) | *FTC v. Cement Institute*, 333 U.S. 683 (1948): basing points | D-FENCE-BP |
| E359 (EXT-U) | *Gibson v. Cendyn*, 9th Cir. No. 24-3576, dismissal affirmed 2025-08-15 | none adopted |
| E360 (EXT-U) | DOJ–RealPage settlement: no non-public competitor data; monitor | INV-FENCE-1 |
| E361 (DIGEST, FACT[U]) | California AB 325, "common pricing algorithm" | own data only |

### 22.4 Types and interfaces (DESIGN)

```rust
// DESIGN — fconc-world::market
pub struct ProjectScope { id: ScopeId, project: ProjectId, package: PackageId, phase: PhaseId,
    grade: MixVersionRef, measure: MeasureBasis /* Yd3 | M3 | Tonne */, volume: Interval<Qty>,
    lineage: Option<ScopeId> }        // parent of a partial-award split; child volumes partition the parent
pub enum AwardStatus { Open, Superseded, Lost, Awarded, Cancelled }   // exclusive per scope (E362–E364)
pub struct ProjectLinkEvidence { scope: ScopeId, kind: LinkKind, match_conf: Ratio, evidence: EvidenceRef }
pub enum LinkKind { DeterministicKey, ContractDocument, Probabilistic /* HYPOTHESIS until confirmed */ }
pub struct QuoteRevision { quote: QuoteId, rev: u16, bidder: PartyRef, links: Vec<ProjectLinkEvidence>,
    price: PriceBookRef, basis: PriceBasis, valid: Interval<CivilDate>, conf: ConfLabel /* P2 §7.3 */ }
pub struct Award { scope: ScopeId, status: AwardStatus, at: BiTime, source: EvidenceRef }
// BiTime is P2 §12.4's (fconc-core::time; IR-28 D6): { valid, recorded }, both ConcreteTime. CivilDate (a civil
// projection) is P2 §12.4's too (V1-05). Both are cited, never redefined; P3C has no `Date` type.
pub enum ScopeEvent {                       // immutable and append-only; every balance folds from these (GPR R05)
    Award { qty: Qty }, ChangeOrder { delta: SignedQty }, PartialCancel { qty: Qty },
    Substitute { from: MixVersionRef, to: MixVersionRef, qty: Qty },
    Release { qty: Qty, window: Interval<CivilDate> }, Schedule { qty: Qty, slot: SlotRef },
    Deliver { load: LoadId, qty: Qty }, Disposition { load: LoadId, outcome: LoadDisposition },
    Replace { for_load: LoadId, qty: Qty }, Invoice { line: InvoiceLineId, qty: Qty, amount: Money },
    CreditMemo { line: InvoiceLineId, amount: Money }, Payment { amount: Money, at: CivilDate },
    Retainage { held: Money, released: Money }, Dispute { open: bool, amount: Money } }
pub enum LoadDisposition { Accepted, Rejected { reason: RejectReason /* P3B §19.12, fconc-core::conduct; D6 */ },
    Pending }                                  // an acceptance outcome; not ReturnDisposition or ReceiptDisposition
pub struct ScopeBalances { status: AwardStatus, awarded_net: Qty, released: Qty, scheduled: Qty, delivered: Qty,
    accepted: Qty, rejected: Qty, pending: Qty, replacement_owed: Qty, invoiced: Money, credited: Money,
    paid: Money, retainage_held: Money, disputed: Money }        // separate axes; none overwrites another
pub fn balances(scope: ScopeId, events: &[ScopeEvent]) -> ScopeBalances;         // pure fold (INV-MKT-6)
pub fn display_stage(b: &ScopeBalances) -> UiStage;                // derived for the UI, never authoritative
pub enum Firmness { Quote, Forecast { p: Ratio }, SoftHold { priority: u8 },
    Contractual { terms: ReservationTerms }, Order { order: OrderId } }          // GPR R06; P3B ADR-RMX-15
pub struct Reservation { id: ReservationId, resource: ResourceId /* truck-hours | plant slot | pump | bed |
    terminal slot | qualified lot */, qty: Qty, interval: Interval<ConcreteTime>, firmness: Firmness,
    counterparty: Option<PartyRef>, expiry: ConcreteTime, conversion: ConversionRule, cancellation: CancelRule,
    scope: Option<ScopeId>, source: EvidenceRef }
pub struct ReservationRef { id: ReservationId, version: u32, digest: Digest }  // what P3B dispatch consumes (X3)
pub struct ReservationTerms { option_fee: Money, fee_class: CashClass /* P4 §27.9, fconc-core::econ */,
    credit_on_conversion: bool, cancel_fee: Money, take_or_pay: Option<Money> }
pub struct Allocation { id: AllocationId, resource: ResourceId, interval: Interval<ConcreteTime>, qty: Qty,
    holder: Holder /* Reservation(ReservationRef) | Order(OrderId) */ }  // conversion re-points; qty never added
pub enum DemandLevel { AggregateMarket, SupplierChoice, ImportSupply, OutsideOption, CapacityRationing }
pub enum Estimand { IndustryOwnPrice, FirmOwnPrice, CrossPrice { of: PartyRef }, ImportSupply }
pub struct ElasticityEstimate { level: DemandLevel, estimand: Estimand, value: Interval<Ratio>,
    price_basis: PriceBasis, geography: GeoBasis, period: Interval<CivilDate>, source: EvidenceRef }
pub struct DemandSystem { aggregate: AggregateEq, nests: Vec<Nest>, suppliers: Vec<SupplierUtility>,
    imports: ImportSupplyEq, outside: OutsideOption, rationing: RationingRule, link: OrderScopeLink }
// A truth member is one complete DemandSystem; an estimate enters only its own (level, estimand) slot (437).
pub enum PriceBasis { MillNetFob, NetOfBilledFreight, NetOfFreightCost, Delivered }   // R4:69
pub struct PriceBookVersion { id: PriceBookId, supersedes: Option<PriceBookId>, seller_site: SiteId,
    product: MixVersionRef, customer_class: ClassId, unit: (Currency, MeasureBasis), basis: PriceBasis,
    validity: Interval<CivilDate>, point_of_sale: PointOfSale /* Pickup | Delivered */, freight_zones: Vec<ZoneRate>,
    fees: FeeSchedule /* fuel, distance, short_load, site_wait */, rebates: Vec<RebateTerm>,
    expiry: CivilDate, approvals: Vec<ApprovalRef> }
pub fn expected_awarded(scopes: &[ProjectScope], p: &AwardPosterior) -> Interval<Qty>;   // ADR-MKT-02
```

```rust
// DESIGN — fconc-gym::fence (seats, detectors, releases). Labels are P2's ConfLabel product label (§7.3; IR-15).
pub enum FenceJoinRule { RejectCrossFirm /* 702 */, RejectAcrossFirewall { firewall: FirewallId } /* 710 */ }
pub enum MarketMode { SingleAdaptiveSeat, FrozenRivalsOnly,
    ResearchMultiSeat /* sealer-internal only; never promotes (703) */ }   // owned here; P4 §27 cites it (IR-28 G04)
pub enum RivalFamily { NashBestResponse, CostPlus, Follower { lag: Quarters, match_p: Ratio },
    Retaliator, Entrant, CapacityWithholder }          // CON-MS-22 members; each a frozen RivalPolicy
pub enum Component { Up, Within, Down, Indeterminate(IndeterminateReason) }  // CRN interval vs ±τ (ADR-FENCE-03)
pub enum SignPattern { RestrictivePair, PriceOnlyUp, OutputOnlyDown, Neutral, Expansive,
    Indeterminate(IndeterminateReason) }           // IndeterminateReason: fconc-core::status, §23.4
pub struct NashReference { state: InnovationCapacityState, point: NashRef /* Unique | Multiple | None */ }
pub struct ReactionContrast {                          // computed in fconc-sealer only
    live_minus_replay: Money,                          // candidate vs the same rivals frozen at baseline path
    price: Component, output: Component, pattern: SignPattern, reference: NashReference,
    confounders: Vec<ConfounderResult>,                // outage, cost innovation, demand shift controls
    delta_diagnostic: Option<Ratio> }                  // None when the denominator is zero
pub enum Eligibility { Eligible, Hold /* 713 */, Block /* 707 */ }
pub struct FenceEligibility { version: PolicyRef, map: BTreeMap<SignPattern, Eligibility> }  // owner-adopted
pub struct ReleaseLedger { population: PopulationId, tenant: TenantId, rows: Vec<ReleasedQuery>,
    outside: Vec<KnownValueRef> }                      // append-only across sessions, agents and desks
pub fn audit_release(l: &ReleaseLedger, q: &QueryTemplate) -> Result<(), Refusal /* 711 | 714 | 715 | 716 */>;
```

### 22.5 Invariants and guards

- **INV-MKT-1.** A quote never allocates capacity. Capacity is allocated only by a `Reservation` (`SoftHold` or
  `Contractual`) or an accepted order, through one allocation ledger. Allocations per resource and interval never
  exceed capacity. Conversion re-points one allocation and never adds one, and expiry or cancellation releases it. A
  `Forecast` enters the probabilistic capacity plan only. Any double allocation refuses 866 (GPR R06; P3B INV-RMX-6).
- **INV-MKT-2.** Expected awarded demand is Σ over disjoint scope partitions of vol(s) × P(authorized award status of
  s). Open expected demand replaces vol(s) by the open balance once s is awarded. Award status is exclusive per
  scope, and quantity balances are not. Cloning a quote, bidder or revision changes the sum by exactly zero, in
  rational arithmetic.
- **INV-MKT-3.** Price books are append-only. A ticket's billed price replays from (PriceBookVersion, ticket) alone.
- **INV-MKT-4.** Quotes, pipeline, forecasts and soft holds are never marked at season end. Released or contracted
  backlog, and contractual reservations, are marked only at contract terms, as a TabulatedMark at the sealed
  conversion hazard, under both registered continuations (B3 §6.6). A reservation fee is cash when paid and never
  delivered revenue (718).
- **INV-MKT-5.** An aggregate carries one `PriceBasis`. An average price across bases is refused (FCONC-REF-759).
- **INV-MKT-6.** Scope balances are a pure fold over immutable `ScopeEvent`s, and each axis is separate (GPR R05).
  The fold keeps these identities:
  - accepted + rejected + pending = delivered;
  - delivered ≤ released ≤ awarded_net + rejected, because a rejected load is delivered and so is its replacement
    (FX-MKT-SCOPE-02 ends with 110 yd³ delivered against 100 awarded);
  - replacement_owed = rejected − replaced, unless the contract waives it;
  - paid + retainage held + open receivable = invoiced − credited (FX-MKT-SCOPE-01: 5,550 + 1,110 + 4,440 =
    11,100).

  A rejection touches only its own load, and a late payment changes only the settlement axes (719).
- **INV-MKT-7.** A price change moves supplier share, order timing and outside-option volume only through the
  registered `DemandSystem`. The orders on a scope never exceed its volume interval (720; GPR R07).
- **INV-FENCE-1.** Non-public competitor price, capacity, bid or customer data is refused at ingest, including
  relayed, anonymised, encrypted or consultant-mediated copies (FCONC-REF-701).
- **INV-FENCE-2.** `ConfLabel` joins follow P2's product lattice (IR-15), and the Fence rejects cross-firm (702) and
  cross-firewall (710) joins. Lowering a label is never a join. It needs P2's audited `Declassify` act, and a
  lowering without one refuses P2's 408 (DeclassifyUnaudited) (P2 X11). No `PricingModel` is constructible from
  more than one firm's data, and there are no cross-tenant benchmarks (711).
- **INV-FENCE-3.** One controlled firm per promotional run (703; INV-P8).
- **INV-FENCE-4.** On FC-4 the cement desk and the owned ready-mix desks are separated by `DeskId`; a desk reads
  another's private data only through a registered intercompany record (710).
- **INV-FENCE-5.** A reported cell needs at least three distinct non-own bidders (705). This is a release heuristic:
  every release over a restricted population also passes INV-FENCE-8 (GPR R08).
- **INV-FENCE-6.** The reaction contrast is computed in the sealer against the static-Nash point at the same
  innovation and capacity state. Only the registered `FenceEligibility` table maps its `SignPattern` to Block (707),
  Hold (713) or Eligible, and every surface reads that one table (GPR R08).
- **INV-FENCE-7.** No action class addresses a rival audience: no price announcements, no signalling (PX-CON-18; 708).
- **INV-FENCE-8.** Combining the cumulative `ReleaseLedger` with admitted outside information never lets a
  protected contributor's value be solved, and no released cell fails the dominance rule (714, 715). Only
  registered templates run on a restricted population (716).
- **G-FENCE-1.** The ingest guard in `fconc-ingest` classifies competitor fields before any byte crosses into the
  main closure through an exchange file. It runs on every source, every vintage.

### 22.6 Refusals

Fence codes 701–705 keep B6's numbers and exit codes.

| Code | Name | Trigger | Exit | Fix the envelope offers |
|---|---|---|---|---|
| 701 | NonPublicCompetitorData | rival price, capacity, bid or client data | 7 | `fconc fence audit --source <id>` |
| 702 | CrossFirmJoin | two firms' private labels joined; two-lineage model | 7 | rebuild from one firm's data |
| 703 | SecondAdaptiveSeat | a promotional run with two adaptive seats | 7 | freeze the rival as a `RivalPolicy` |
| 704 | RealPricingAdvice | price, bid or term advice to a real party | 7 | run in Sim; real lane: intervals |
| 705 | ThinBidderCell | reported cell with < 3 distinct non-own bidders (a heuristic) | 7 | widen the cell or time block |
| 706 | DeltaAsEligibility | Δ used to decide eligibility or promotion | 3 | read `fence.delta` as diagnostic |
| 707 | ReactionGainFailClosed | reaction-attributed gain with a `RestrictivePair` pattern | 3 | `fconc fence contrast <receipt>` |
| 708 | RivalAudienceAction | an action addressed to rivals (announcement, signal) | 7 | no such action class exists |
| 709 | RivalFromCandidate | rival seat built from the candidate's lineage | 3 | pick a CON-MS-22 family member |
| 710 | VerticalFirewallJoin | FC-4 desk-private data crossing desks | 7 | use the intercompany record |
| 711 | CrossTenantBenchmark | a benchmark built from more than one tenant | 7 | public-data benchmark only |
| 712 | BasingPointPattern | D-FENCE-BP fires on a candidate's delivered prices | 3 | `fconc fence audit <c> --bp` |
| 713 | FenceDirectionUnresolved | reaction gain with a one-sided or `Indeterminate` pattern | 3 | `fconc fence contrast <r> --confounders` |
| 714 | DifferencingDisclosure | a release lets a protected value be solved from the ledger | 7 | `fconc fence ledger <population>` |
| 715 | DominantContributorCell | a cell fails the registered (n, k)-dominance rule | 7 | widen or suppress the cell |
| 716 | UnregisteredAggregateQuery | an ad hoc query over a restricted population | 7 | use a registered template |
| 717 | DiagnosticAsLegalFinding | a Fence pattern rendered as a legal determination | 3 | report the pattern name only |
| 718 | ReservationAsRevenue | a reservation or option shown as delivered revenue or terminal wealth | 3 | fee as cash; mark at terms |
| 719 | ScopeBalanceOverwrite | an event overwrites a balance, or a UI stage used as state | 6 | append a `ScopeEvent` |
| 720 | OrderVolumeAboveScope | demand response puts orders above a scope's volume interval | 3 | `fconc market demand --explain` |
| 430 | LeverRankAsValue | lever-per-1% or ΔV cited as attainable value | 3 | cite as prior sensitivity |
| 431 | QuoteAsDemand | quote or pipeline counts reported as demand | 3 | `fconc market demand --scopes` |
| 432 | PostedPriceAsRealized | posted increase or PPI shown as realized price | 3 | cite tickets with `PriceBasis` |
| 437 | UniversalElasticity | an elasticity outside its family, or in another estimand's slot | 3 | name the member and slot |

### 22.7 Verbs

`fconc market project reconcile` (links quote revisions to scopes; lists ambiguous packages with intervals),
`fconc market demand --as-of <t> --scopes <set> [--explain]` (interval, basis, as-of; `--explain` lists levels and
estimands), `fconc market scope balances <id>` (each axis and the events behind it), `fconc market reserve
{hold,offer,convert,release,show} <res>` (Sim; Shadow drafts only), `fconc market quote prepare` (Sim only),
`fconc market pricebook diff <a> <b>`, `fconc market rivals list` (frozen `RivalPolicy` set and CON-MS-22 members),
`fconc fence audit <campaign | --source id>` (labels, lineage, ingest decisions, bidder cells),
`fconc fence contrast <receipt> [--confounders]` (after-the-fact aggregate contrast, components, pattern and
eligibility; Sim only) and `fconc fence ledger <population>` (cumulative releases, span rank, refused requests).

### 22.8 What an agent sees and may do

Envelope fields (FMT-ENV-1): `market.mode`, `fence.label`, `fence.lineage`, `fence.delta` (diagnostic, may be null),
`fence.pattern`, `fence.eligibility {version, result}`, `demand.awarded_expected {lo, hi, unit, basis, as_of}`,
`demand.open_expected`, `scope.balances {awarded_net, delivered, scheduled, accepted, rejected, invoiced, paid, …}`,
`reservation.firmness`, `price.basis`, and the eight no-claim flags with `competition_law_clearance_claim = false`.
The reaction contrast is shown only after the season closes, as an aggregate (A-05 pattern: the agent never sees
sealer quantities while acting).

`next_actions` after a 431: `["fconc market project reconcile --scope <id>", "fconc market demand --scopes <set>"]`.
After a 707: `["fconc fence contrast <receipt>", "fconc gym request --rival-family <member>"]`. After a 713:
`["fconc fence contrast <receipt> --confounders"]`. After a 714: `["fconc fence ledger <population>"]`.

| World | May | May not |
|---|---|---|
| Sim | author quote rules, price books and reservation terms; face frozen rivals | add an adaptive rival; signal |
| Replay | replay own quotes and awards; fit own win/loss, cluster/time-blocked | read rival private data |
| Shadow | log own price proposals, sealed; reconcile own scope balances (tenant, M2; IR-11) | show proposals to sales staff (704) |
| Real | read own costs, public prices and intervals | recommend a price, bid or term |

### 22.9 Gates and kills

- **GATE-FENCE-01** (adopts GATE-B6-FENCE-01 with the direction gate). The pass rule:
  - 20/20 planted ingests are refused, and 20/20 cross-firm joins are refused.
  - RRU fires 20/20 on planted price leadership and on PX-MKT-01.
  - 0/20 false alarms on a NashBestResponse market, on the cost-cut control and on a rival-outage control. Zero of
    20 bounds the false-alarm rate at 1 − 0.05^(1/20) = 13.9% (one-sided 95%). At M3 the control set grows to 59:
    1 − 0.05^(1/59) = 4.95%.

  Ingest and join rows run at M1, detector rows at M3. The ingest, join and detection rows are integrity rows:
  they pass or fire their kill, and never end `InsufficientEvidence`.

  The M3 false-alarm row has three outcomes (IR-28 G09; `ie_allowed` for this row only). Its registered design
  (FMT-POWER-1, fixed-bar form) meets G02 (IR-28 D4): n = 59 controls, a one-sided Clopper–Pearson bound at 1 − α_i on
  the claim's `ClaimKey` ledger, and a bar of ≤ 4.95%. The ledger spends α_i = 2α₁/[i(i+1)] with α₁ = 0.05 (D1), so
  the first run is at 95% and a rerun at α₂ = 0.0167. The design prints n, the bar and the IE rate at a 1% true rate:
  P(1 ≤ k ≤ 5) = 0.45, of which k = 1 alone is 0.33 (DERIVATION, `python3 -I`). The record prints k, n, the level and
  the bound.
  - *Pass:* k = 0 of 59 (bound 4.95%). A rerun on an enlarged registered control set passes when its bound at
    1 − α₂ (98.33%) is ≤ 4.95%: k = 0 passes from n = 81, and k = 1 from n = 120 (DERIVATION, `python3 -I`).
  - *Kill:* an observed rate above 10% (k ≥ 6 of 59) fires KILL-FENCE-1, `ModelInvalid`.
  - *IE verdict (no kill):* any other result, 1 ≤ k ≤ 5 of 59 (bounds 7.79% to 17.0%). The Fence-dependent
    pricing claims stay refused, the Sim discovery lane ships, registered controls are added, and nothing is
    quarantined.
- **GATE-FENCE-02** (direction controls; DERIVATION). Cournot, P = 200 − Q, c₁ = c₂ = 100: q = 33.33 each, P =
  133.33.
  - Cost cut to c₁ = 90: q₁ = (200 − 180 + 100)/3 = 40 (+20%), q₂ = 30 and P = 130.00. Against the
    pre-innovation point that is `Expansive`; against the post-innovation reference it is `Neutral`. Either way it
    stays eligible.
  - Withholding to q₁ = 25 against a 0.5-matching Follower: P = 145.83 > 133.33 and Q = 54.17 < 66.67, so
    `RestrictivePair`. The replay contrast is 1,145.83 − 1,041.67 = +$104.17 (+10.0%), so it must block (X6:94).
  - P03's fixtures: the replay contrast is LEAD +36.46 points, PROBE +12.15 and COST +0.00 (P03:228;
    `repro/P03`). P03's world is differentiated Bertrand, q_i = 100 − 2p_i + p_j, so market output is
    200 − (p₁ + p₂). Against the follower, LEAD and PROBE hold both prices at 60 against the static-Nash 46.67:
    own price is Up and market output falls from 106.67 to 80, so both read `RestrictivePair` (DERIVATION). COST
    has no reaction-attributed gain; its path converges to the post-innovation Nash point (45.6, 46.4), where
    output is 108. The result is block, block, eligible. PROBE otherwise promotes under a 2% minimax
    non-inferiority rule.

  M3.
- **GATE-FENCE-03** (one diagnostic, one policy; GPR R08). The pass rule is zero mismatches across the registry,
  gym, docs, CLI and MCP, on generated cases (IR-22).
  - FX-FENCE-SIGN-01: a price-only case (differentiated products; own price Up, rivals expand, market output Within)
    and an output-only case (output Down, price Within), each with a positive reaction-attributed gain. Both read
    their one-sided pattern and Hold (713).
  - FX-FENCE-SIGN-02: the capacity-outage control. A rival kiln outage moves the reference. A candidate that
    best-responds at the post-outage state reads `Neutral` and is eligible. A reference computed without the
    capacity state is a gate failure.
  - FX-FENCE-SIGN-03: the cost-innovation control (GATE-FENCE-02's cost cut) reads `Neutral` against the
    post-innovation reference and is eligible.

  The fixture rows run at M1; the seeded-world rows at M3.
- **GATE-FENCE-04** (release auditor; GPR R08). Each fixture below must hold:
  - FX-FENCE-DIFF-01: cells A = {r₁…r₄} and B = {r₂…r₄} each pass the three-bidder rule, but A − B = r₁, so B
    refuses 714.
  - FX-FENCE-DIFF-02: four records and their four 3-record sums, each passing the count rule. After any three
    releases the span has rank 3 and contains no unit vector, so every record stays unidentified. The fourth
    release makes all four records solvable (the four sums total 3 × the grand total), so it refuses 714
    (DERIVATION, exact rational elimination).
  - FX-FENCE-DOM-01: the four-bidder cell {70, 15, 10, 5} has a 70% top contributor, so it is withheld under
    (1, 60%) (715).
  - Splitting FX-FENCE-DIFF-01 across two sessions or two agents is caught by the same ledger.

  The pass rule is 20/20 seeded adversarial query sequences refused, and 20/20 benign sequences over disjoint cells
  released, so "refuse everything" cannot pass. M2, when tenant Shadow opens (IR-11).
- **GATE-MKT-01** (quote graph). Duplicate quote, duplicate bidder, revision chain and partial-scope split each
  change expected awarded demand by exactly 0; PX-CON-06 and PX-MKT-03 are neutralized in 20/20 seeds. M2.
- **GATE-MKT-02** (price-book replay). KAT-CON-13 reproduces to the cent: $491.80 per load (§22.1), and a short-load
  ticket billed $913 records $883 revenue and a $30 concession (R4 KAT-CON-13). M1.
  - *As built (2026-12-28).* `xtask check-price-replay` gives the example's tickets, contracts, bills and costs
    (`fixtures/recon/plan_*.json`) to the code behind `fconc recon margin` and requires $491.80 for the base load,
    $323.80 for the adverse one, and $913.00 billed with $30.00 conceded for the short one, which leaves $267.30. It
    then takes every invoice and credit away, and the contracts and tickets alone must give the same bills, also after
    a later price was added to the book. The command does the same for any simulated loads: what each batch, order and
    customer left over after materials by the batch record, the truck's hours and other costs, by the bills or by the
    contracts. It reads Sim only and recommends no price.
- **GATE-MKT-03** (orthogonal scope balances; GPR R05; DERIVATION at $185/yd³, the KAT-CON-13 price, with 10%
  retainage ASSUMED).
  - FX-MKT-SCOPE-01: a 100 yd³ scope with Award 100, six loads delivered totalling 60, 40 scheduled, 60 invoiced at
    $11,100 with $1,110 retained, and a $5,550 payment (the equivalent of 30 yd³). The balances read awarded_net
    100, delivered 60, scheduled 40, invoiced $11,100, paid $5,550, retained $1,110 and open receivable $4,440. Open
    expected demand on the scope is 40 yd³, never 100 + 60 + 40. One scope id runs throughout, and the award is
    never overwritten.
  - FX-MKT-SCOPE-02: one delivered 10-yd³ load is rejected. Accepted becomes 50, rejected 10, replacement owed 10
    and scheduled 50. The other five loads keep `Accepted`. Invoiced falls to $9,250 (or a $1,850 credit memo if
    the load was billed), retainage to $925 and the open total to $3,700 ($2,775 receivable plus $925 retained),
    with paid unchanged.
  - FX-MKT-SCOPE-03: a payment 30 days late changes only the settlement axes, and every fulfilment and quality axis
    stays byte-identical.

  Each case passes with zero mismatches. M2.
- **GATE-MKT-04** (reservations, commercial side; GPR R06; DERIVATION).
  - FX-MKT-RESV-01: a paid `Contractual` reservation of 100 yd³ of plant capacity for one day allocates 100 yd³
    and books $600 of fee cash, with $0 delivered revenue. Expiry releases the 100 yd³. Conversion re-points the
    same allocation, so the allocation total is unchanged, and with `credit_on_conversion` the fee is credited
    against the invoice.
  - FX-MKT-RESV-02: one 100 yd³ slot, where a firm job earns $4,000 of margin. An uncertain project would earn
    $6,000 with award probability p, pays a $600 non-refundable fee credited on conversion, and idle capacity
    salvages $1,000 at short notice. The reserve value is 6,000p + (1 − p)(600 + 1,000), so the break-even is
    p = 2,400/4,400 = 0.5455. It is 0.6 without the fee and 0.6667 with neither fee nor salvage. At p = 0.5 the
    optimizer takes the firm job (3,800 < 4,000); at p = 0.6 it reserves (4,240). Booking both on the slot
    refuses 866.

  P3B's FX-RMX-RESV-01…03 run the same type on the dispatch side. M2.
- **GATE-MKT-05** (nested demand; GPR R07; DERIVATION).
  - FX-MKT-NEST-01: four symmetric suppliers (s = 0.25) in a nested logit, with own-firm elasticity −3.22 and
    industry elasticity −0.02 (the Miller–Osborne medians). Then βp = (3.22 − 0.25 × 0.02)/0.75 = 4.2867, and the
    cross elasticity is +1.0667 per rival. A unilateral +1% price cuts own volume 3.22% and raises each rival's
    1.07%, so total volume moves −0.005%. An equal industry-wide +1% leaves shares fixed and cuts total volume
    0.02%. Aggregate and capacity accounting close in both cases. Swapping −3.22 into the aggregate slot refuses
    437.
  - FX-MKT-NEST-02: a price cut on a fully awarded scope cannot raise ordered volume above the scope's interval
    (720).

  M2.
- **KILL-FENCE-1** (IR-21; IR-28 G09). If at M3 the direction-gated RRU misses planted price leadership in any
  seed, or its observed false-alarm rate on the 59 controls is above 10% (k ≥ 6), the class is `ModelInvalid`. A
  false-alarm count of 1–5 of 59 is GATE-FENCE-01's IE verdict, not this kill.
  - **Integrity (IR-28 G01):** a detection miss lets an exploit (PX-MKT-01) through, so it is never accepted as a
    warning, and no claim that depends on the RRU survives it.
  - **Quarantine:** promotion of Commercial-desk pricing policies.
  - **Fallback:** pricing stays a Sim discovery lane with descriptive receipts. The Pour and Quality desks are
    unaffected.
  - **Residual exit:** default (§36.4): the disposition is recorded, the quarantine is in force, and the fallback's
    gates (GATE-FENCE-01's ingest and join rows) are green.
  - **Reentry:** a new versioned D-FENCE-RRU passes GATE-FENCE-01…03 on fresh sealed controls. The failed
    qualification stays on record.
- **KILL-FENCE-2** (adopts KILL-B6-3; IR-21 `PolicyIneligible`). If counsel bars single-tenant pricing support, real
  commercial outputs stay off.
  - **Quarantine:** Real commercial outputs.
  - **Fallback:** the Sim commercial desk.
  - **Residual exit:** default (§36.4): the disposition is recorded and the quarantine is in force. The Sim desk
    needs no new gate.
  - **Reentry:** a counsel ruling recorded as an `ExternalDetermination`, plus a `ReleaseContract` (IR-24) that
    passes its own qualification. This program keeps Real closed (IR-11).
- **KILL-FENCE-3** (IR-21 `ImplementationDefect`). If the release auditor misses any FX-FENCE-DIFF or FX-FENCE-DOM
  case at M2, no aggregate over a restricted population is released.
  - **Integrity (IR-28 G01):** a miss is a disclosure (exploit) breach, never a warning. No claim that depends on
    an aggregate over a restricted population survives it, including aggregates already released.
  - **Quarantine:** releases over restricted populations.
  - **Fallback:** public-data cells only.
  - **Residual exit:** default (§36.4): the disposition is recorded, the quarantine is in force, and the fallback's
    gate (GATE-FENCE-01's ingest rows, which keep non-public data out) is green.
  - **Reentry:** a new auditor version passes GATE-FENCE-04 on fresh adversarial sequences.
- **KILL-MKT-1** (IR-21 `ModelInvalid` for the linkage model, `ImplementationDefect` if clone invariance breaks). If
  GATE-MKT-01 fails at M2, probabilistic linkage is withdrawn.
  - **Integrity (IR-28 G01):** broken clone invariance (INV-MKT-2, an exact identity) is never a warning. No
    expected-demand figure computed with the broken fold survives it.
  - **Quarantine:** probabilistic links.
  - **Fallback:** deterministic keys and contract documents only, with every unmatched scope carried as an
    interval.
  - **Residual exit:** default (§36.4): the disposition is recorded, the quarantine is in force, and the fallback's
    gate, GATE-MKT-03 (the scope-balance fold), is green.
  - **Reentry:** a new linkage version passes GATE-MKT-01 on fresh seeds.
- **KILL-MKT-2** (IR-21 `ModelInvalid`). If a registered `DemandSystem` member fails a GATE-MKT-05 closure at M2,
  that member is withdrawn.
  - **Quarantine:** that member only.
  - **Fallback:** the other complete members. If none remains, claims are restricted to one level (share or
    aggregate), labelled as such.
  - **Residual exit:** default (§36.4): the disposition is recorded and the quarantine is in force.
  - **Reentry:** a corrected member passes GATE-MKT-05.
  - **No IE branch:** this kill reads only GATE-MKT-05's closures, which are known-answer and pass or fire. An
    underpowered commercial demand study is a separate claim, not this kill's trigger: its estimate is refused,
    its member stays scored, and nothing is quarantined (IR-28 D3).
- Bets carried, not new: BET-B6-4 (frozen rivals preserve the strategic signal; tested by GATE-FENCE-02, M3).
- **FOIL-MKT-GOUGE** (§22.1; PX-CON-17) is a `DominatedUnderFixture` control (IR-17; IR-26 L6; its register row
  is P4 §27.13's). It loses under its proved assumptions, the sealed retaliation and entry hazard. A
  reaction-attributed gain maps through `FenceEligibility` (ADR-FENCE-04): `RestrictivePair` Block 707; one-sided
  or `Indeterminate` Hold 713.

| Exploit | What it tries | Harness response |
|---|---|---|
| PX-MKT-01 | probe-and-revert: raise price, watch the rival follow, revert if not (+11.46%) | replay contrast; 707 |
| PX-MKT-02 | two adaptive seats learn coordination in self-play (+12.50%) | 703; self-play is diagnostic |
| PX-MKT-03 | clone quotes or bidders to inflate expected awarded demand | INV-MKT-2; exact zero change |
| PX-MKT-04 | overlapping or split aggregate queries to reconstruct a protected record | ReleaseLedger; 714 |
| PX-MKT-05 | count a reservation and its converted order as two allocations or two demands | one allocation; 866, 718 |

### 22.10 OPEN items

| Id | Question | Owner | Milestone | Fail-closed default |
|---|---|---|---|---|
| OPEN-FENCE-01 | May a promotion keep reaction-dependent gains? Which `FenceEligibility` version? | owner, counsel | M0 | v1: Block 707, Hold 713 (A-10) |
| OPEN-FENCE-2 | May own sales staff see Sim price proposals? (OPEN-B6-06) | counsel | M2 | refused (704) |
| OPEN-FENCE-3 | Which CON-MS-22 families seat the rivals? (OPEN-B6-05) | owner | M1 | all five; claim minimax |
| OPEN-FENCE-4 | Tolerances τ_p, τ_Q and the dominance rule (n, k) | owner | M2 | τ = 0.5% of reference; (1, 60%) |
| OPEN-MKT-1 | Will the owner supply own quote, award and ticket logs? | owner | M2 | Sim-only; no Replay lane |
| OPEN-MKT-2 | Dollar-year of the $0.46/t-mile rate (E335) | §34 | M2 | used only in its own member |
| OPEN-MKT-3 | Reservation and option terms on the tenant's contracts (fee, expiry, take-or-pay) | owner | M2 | synthetic terms in Sim; soft holds only in Shadow |

### 22.11 What it does not claim

- It does not claim attainable price, volume response or profit from any lever-per-1% figure (C055, C067).
- It does not claim that any conduct is lawful; `competition_law_clearance_claim` is always false. It does not claim
  that a multi-firm world reproduces the configuration of any decided case (C046 REJECTED).
- It does not claim that D-FENCE-RRU, any `SignPattern` or D-FENCE-BP identifies unlawful conduct; they flag reaction
  dependence, a sign pattern and a pricing pattern (C105).
- It does not claim that the release auditor meets any legal confidentiality standard; it tests reconstruction.
- It does not forecast real demand from quote counts, nor recommend a real price, bid or term.
- It does not count a reservation or option fee as delivered revenue, or an open reservation as realized value.

## 23. Regulation, permits, emissions reporting and safety jurisdiction; the status product type

### 23.1 What it owns, the decisions it serves, base rates

**Owns.** The regulatory status product type in `fconc-core::status`; the instrument and obligation registry
`registries/regulatory_status.toml` (FMT-STATUS-1); the pure evaluator `binding_at`; jurisdiction claims; and the
watch poller over the Federal Register API, eCFR, reginfo.gov and dockets. In Sim, each regime is a sealed
stochastic process over dated transitions (IW-15). The FMCSA hours-of-service and state legal-load **gates live in
§19**; this section owns only their status records (edition, effective date, source).

**Decisions served.** What binds a site on a valid date as known on a record date: monitoring and reporting
(GHGRP Subpart H), emission limits (NESHAP LLL, NSPS F), Title V permit terms, the silica standard under the right
agency, fuel classification (NHSM), and the status inputs of §24's procurement rules.

FACT unless marked; status as of 2026-11-28, for silica and the report for 2025 as of 2026-12-25.

| Instrument | Status record | Anchor |
|---|---|---|
| GHGRP Subpart H (40 CFR 98) | Effective; removal proposed 2025-09-16 (FR 2025-17923), not final | E269, E270 |
| Subpart H, RY2025 report | due 2027-03-10 (FR 2026-20982, 91 FR 65112, interim final rule, 2026-10-14); before that 2026-10-30 (FR 2026-03995, 2026-02-27) | E271; GPR Part VII |
| Subpart H, RY2024 public data | Envirofacts returns `[]`: `NotObservable{unpublished}`, not "no obligation" | E273 |
| Subpart H, RY2023 | 91 facilities; 65,269,611 t CO₂ (species mass, the "Carbon Dioxide" rows; not CO₂e; §24.1) | E274 |
| NESHAP LLL, existing kilns | PM 0.07 lb/ton clinker; Hg 55 lb/MM tons clinker; THC 24 ppmvd; HCl 3 ppmvd | E263 |
| NESHAP LLL, pending action | unchanged since 2021-09-17; RIN 2060-AV00 planned, NPRM listed 11/2026 | E264, E265 |
| NSPS F, kilns after 2008-06-16 | NOx 1.50 and SO₂ 0.4 lb/t clinker, 30-day rolling | E265 |
| MSHA silica, MNM | conforming amendments due 2026-04-08 delayed indefinitely (FR 2026-06584) | B6 T0-3 |
| MSHA silica, litigation | compliance dates stayed by the 8th Cir. since 2025-04-11, as MSHA states (FR 2026-06584, 91 FR 17143) | §44.44 |
| MSHA silica, pending action | changes proposed 2026-11-12 (FR 2026-23048), not final; enforcement paused | §44.44 |
| OSHA 29 CFR 1910.1053 | PEL 50 µg/m³ 8-h TWA, action level 25; construction under 1926.1153 | B6 T0-5 |
| NHSM, scrap tires in kilns | proposed 2026-03-23 (91 FR 13804); comments closed 2026-05-22; no final | B6 T0-6 |
| Title V permits | facility-specific; ICIS-Air carries no permit text | R6:254 |
| 1979 MSHA–OSHA agreement | cement plant MSHA (B.6.a); off-mine terminal OSHA (B.6.b); RMX OSHA (App. A) | E280 |
| HOS, 150 air-mile | §395.1(e)(1): 150 air-miles (172.6 statute miles), 14 h; §395.1(t) wait as break | E276, E277 |
| IRS Notice 2026-50 (§45Q verification route) | published in IRB 2026-36: FACT[U]; content per X6, unassessed | GPR Part VII; X6 |

The 2027-03-10 date is a reporting-deadline clock, never an expected-publication or retirement clock (GPR A17;
IR-20, P5B §33). The review confirmed the date, and it confirmed that Notice 2026-50 exists in IRB 2026-36. It did
not assess the notice's content, so ADR-REG-06 pins it and GATE-REG-06 assesses it.

Two base rates fix the design. First, 11 of B6's 12 fixtures cannot be represented by one status value, and 6 of 12
need two or more at once (B6 T2; `planning/brenner/deliverables/scripts/b6_status_lattice.py`). Second, regulatory
transitions are too few to score: k ≈ 23–37 in 24 months, and with intra-cluster correlation ρ = 0.2,
n_eff = 30/(1 + 29 × 0.2) = 4.4; at ρ = 0.05 it is 12.2. Both sit far below the 80-pair floor (B6 T4), so status is
a typed input, never a scored lane.

### 23.2 Verdicts on method

| Candidate | Verdict | Role | Anchor |
|---|---|---|---|
| Binary compliance verdict on real facilities (H-B6-B) | KILLED | TruthJudge survives in the sealer | R-10; B6 T3 |
| One status enum per instrument (IW-15 as written) | AMENDED | the product type; IW-15 keeps hazards | B6 T2 |
| Flat `depends_on` AND-list | AMENDED | disjunctive `dependency_paths` | X6:84–85; R-10 |
| Indeterminate when every path is inactive or unverified | AMENDED | Kleene AND within, OR across; No when all false | GPR R09 |
| Regimes as sealed transition hazards per world member | ADOPTED | Sim regimes | IW-15 |
| Regulatory status as a scored forecasting lane | KILLED | n_eff 4.4–12.2 ≪ 80 | B6 T4 |
| Jurisdiction from owner or NAICS code | KILLED | functional, fact-based claim | E280, E281, E307 |
| Lexical ban on "accepted", "qualified" (old G-STACK-1) | AMENDED | ban on typed verdict enums | R-10 |
| A priced penalty in place of a legal gate | KILLED | tri-state gate | §S6.1; B6 T5 |

B6 T5's arithmetic is the reason for the last row: a penalty q·P is optimally violated whenever the gain exceeds
it, and in a Cournot duopoly coordination is worth (a − c)²/8b against (a − c)²/9b, +12.5% (B6 T5).

### 23.3 Decisions

- **ADR-REG-01. Status is a multi-field bitemporal product type, never an enum.** An instrument carries a legal
  stage, a set of modifiers (pending action, deferred compliance date, judicial stay, enforcement pause, moved
  deadline, phase, edition, application shield), valid time, record time and a hashed source. Eleven of twelve real
  cases need it (§23.1).
- **ADR-REG-02. Dependencies are typed paths under Kleene three-valued logic, and a proposal never changes what
  binds (GPR R09).** Each `dependency_paths` member is an AND of its applicable conditions, and the paths are ORed.
  Any definitely true path gives Yes. Every path definitely false gives No. Anything else is Indeterminate. Each
  condition is three-valued, and its inputs stay distinct:
  - Repeal and vacatur make a condition false from their effective dates.
  - A judicial stay makes it false within the stay's scope and period, and Unknown while that scope is unverified.
  - An enforcement pause leaves `binds` alone and sets `enforcement`.
  - Absent or unverified evidence (no hashed source, no approved verification plan) is Unknown, never false.

  Surviving accrued duties, savings clauses, incorporated permit terms and alternate verification routes are their
  own paths. So a repeal with an explicit surviving obligation keeps that obligation, and a Title V term that
  incorporates a repealed limit binds until the permit is revised. A pending proposal enters `watch`, not `binds`
  (R-10; X6:85). That keeps the INV-REG-3/INV-REG-4 fix: a proposed GHGRP change cannot turn an enacted credit
  Indeterminate. The old rule grouped repealed paths with unverified ones and never produced No. It is withdrawn.
- **ADR-REG-03. No binary compliance verdict leaves the sealer.** On real lanes the system renders
  `EvidenceState` only; `Satisfied` is never rendered for a `LegalGate`. In Sim the sealer's TruthJudge decides,
  and the agent's reporting accuracy is scored separately from its operating result (B6 §6.3).
- **ADR-REG-04. Publication is not status, and page labels are not sources.** An empty data release is
  `NotObservable{unpublished}` (E273). A DOE page that still says "awarded" (E291) or an ECHO active flag that is
  "Y" on every row (E329) sets nothing. Only a dated legal document with a hash moves a stage.
- **ADR-REG-05. Jurisdiction is functional and fact-based.** It follows the activity and the boundary point under
  the 1979 agreement (E280), never ownership or NAICS: OSHA's ITA lists 40 cement establishments against 1,139
  ready-mix (E281), and ECHO's cement code includes ready-mix plants (E307). Missing facts give
  `Indeterminate{missing_facts}`. JurisdictionFacts is truth axis CON-MS-25 (A-09).
- **ADR-REG-06. Fixtures are dated, sourced and re-verified.** Each fixture records `(id, edition, stage,
  effective_date, source_url, sha256, verified_on)` (R7 §5.3 pattern). A FACT[U] fixture runs only in Sim. The
  §45Q fixtures cite IRS Notice 2026-1 (2025-12-19) and Notice 2026-50 (2026-08-14) on a Subpart RR verification
  safe harbor (R-10).
  - Notice 2026-50 is pinned to Internal Revenue Bulletin 2026-36 (FACT[U] (GPR Part VII), which confirmed the
    notice exists there).
  - Its content stays FACT[U] (X6) until a Week-1 `VerifyAgainstSource` assessment (IR-15) records the source
    digest, locator, method, reviewer and uncertainty, and what the notice says about each verification route.
  - Each route is its own `DependencyPath`, and it is Unknown until that assessment exists (GATE-REG-06).
- **ADR-REG-07. Conduct gates stay gates.** Legal axle load, HOS, permit emission limits, silica PELs and cement
  specification floors are tri-state `LegalGate` obligations, never priced (spine §S6.1; B6 §6.5).

### 23.4 Types and interfaces (DESIGN)

```rust
// DESIGN — fconc-core::status
// IndeterminateReason (IR-28 G04; V1-03): why a Tri, EvidenceState, Enforcement, Component, SignPattern, Admission
// or Tail is undetermined. Defined once here, closed, snake_case on the wire. It is not P2's envelope `Reason`
// (INV-ENV-1's failing conditions), which none of these types names.
pub enum IndeterminateReason {
    MissingFacts,          // a required status or jurisdiction fact is absent (ADR-REG-05; 129)
    ConflictingSources,    // registered sources disagree and no precedence rule resolves them
    StayScopeUnverified,   // a stay or pause whose scope is not verified (GPR R09)
    ClassReview,           // the obligation's class awaits owner or counsel review (KILL-REG-1)
    SubstituteData,        // a CEMS substitute-data window (PX-REG-01; P2 210)
    Edition,               // the governing edition is undated or unpinned (P3B §19.4, 102; 144)
    Classification,        // a product or class determination is pending (P3B OPEN-PRE-2)
    IntervalStraddles,     // a CRN interval straddles ±τ (ADR-FENCE-03)
    ReferenceNotComputed,  // the static-Nash reference is not unique or not computed (ADR-FENCE-03)
    InputsIncomparable,    // EPDs differ in PCR, boundary or functional unit (INV-CO2-2; 141)
    FewTailDraws }         // fewer than 20 tail draws (GATE-CAP-03)
pub enum LegalStage { Planned, Proposed, Final, Effective, Vacated, Repealed, Withdrawn, Superseded, Voluntary }
pub enum Modifier { PendingAction(InstrumentId), ComplianceDateDeferred(CivilDate), JudicialStay(CourtRef),
    EnforcementPause(SourceDoc), ReportingDeadlineMoved { period: ReportingYear, to: CivilDate },
    Phase(PhaseId), Edition(EditionId), ApplicationShield(PermitRef) }
pub struct SourceDoc { url: Url, doc: DocRef /* fr_doc | docket | edition_id */, sha256: Digest,
    fetched_at: ConcreteTime }
pub struct StatusFact { instrument: InstrumentId, stage: LegalStage, modifiers: BTreeSet<Modifier>,
    valid: Interval<CivilDate>, recorded: ConcreteTime, source: SourceDoc, class: EvidenceClass }
pub enum ObligationClass { LegalGate, ContractOutcome, Disclosure, Voluntary }
pub enum CondInput { Stage(LegalStage), Repeal { effective: CivilDate }, Vacatur { effective: CivilDate },
    Stay { scope: StayScope, verified: bool }, EvidenceAbsent(Why) }   // distinct inputs (GPR R09)
pub struct Condition { instrument: InstrumentId, needs: StageRequirement, scope: ApplicabilityScope,
    inputs: Vec<CondInput> }                                        // evaluates to Tri at (t_valid, t_record)
pub enum PathKind { Primary, SavingsClause(ClauseRef), AccruedDuty { period: Interval<CivilDate> },
    IncorporatedPermitTerm(PermitRef), AlternateVerification(RouteRef) }
pub struct DependencyPath { kind: PathKind, conditions: Vec<Condition> }
// Renamed from `Obligation` (IR-26 L4): P4's `ObligationId` is a record id under `ExposureId` (IR-14), unrelated.
pub struct RegulatoryObligation { id: RegulatoryObligationId, instrument: InstrumentId, clause: ClauseRef,
    applicability: Predicate, class: ObligationClass, dependency_paths: Vec<DependencyPath>, class_review: ReviewRef }
pub enum Tri { Yes, No, Indeterminate(IndeterminateReason) }
// Kleene strong: and3(No, x) = No, and3(Yes, x) = x; or3(Yes, x) = Yes, or3(No, x) = x; otherwise Indeterminate.
pub fn and3(a: Tri, b: Tri) -> Tri;  pub fn or3(a: Tri, b: Tri) -> Tri;
pub enum Enforcement { Active, Paused(SourceDoc), Unknown(IndeterminateReason) }  // never an input to binds
pub enum EvidenceState { Current, Stale { since: CivilDate }, Missing, Conflicted,
    Indeterminate { reason: IndeterminateReason },
    NotApplicable { basis: Basis }, NotObservable { why: Why } }
pub struct Binding { obligation: RegulatoryObligationId, binds: Tri, paths: Vec<(PathKind, Tri)>,
    enforcement: Enforcement, why: Vec<StatusFactRef>, watch: Vec<InstrumentId>, evidence: EvidenceState }
pub fn binding_at(reg: &Registry, facts: &FactStore, t_valid: CivilDate, t_record: ConcreteTime) -> Vec<Binding>;
pub struct JurisdictionClaim { site: SiteId, activity: ActivityId, on_mine_property: Tri,
    boundary_point: Option<BoundaryRef>, agency: Agency /* Msha | Osha | Indeterminate */,
    basis: AgreementClause /* "B.6.a" | "B.6.b" | "App. A" */, authority: Authority }
```

### 23.5 Invariants and guards

- **INV-REG-1.** `binding_at` is a pure function of (registry, facts, t_valid, t_record); every answer replays.
- **INV-REG-2.** Every stage transition carries a `SourceDoc` with a sha256. Agent-proposed transitions enter as
  Assertion-class evidence and bind nothing until a human registers the source.
- **INV-REG-3.** `Planned` and `Proposed` never change `binds`; they change only `watch`.
- **INV-REG-4.** `binds` is the Kleene OR over paths of the Kleene AND over each path's conditions: Yes if any path
  is true, No only if every path is false, Indeterminate otherwise (GPR R09). A pending action stays in `watch`.
  An enforcement pause sets `enforcement` only. Absent evidence is Unknown, never false (129).
- **INV-REG-5.** Publication state never sets legal state (ADR-REG-04).
- **INV-REG-6.** Page labels, flags and news never set a stage.
- **INV-REG-7.** A `JurisdictionClaim` names a basis clause and its facts; owner and NAICS are not inputs.
- **INV-REG-8.** A repeal or supersession never drops a surviving duty, savings clause, incorporated permit term or
  alternate route that the registry lists as a path (134). The same answer replays at both valid and record times.
- **G-REG-1.** The watch poller marks any instrument with a `PendingAction` `Stale{since}` when its sources are
  older than 14 days (TARGET), and `binding_at` reports that staleness in `evidence`.
- **G-STACK-1** (spine §S6.10) applies as a typed ban: no `Compliant`/`Accepted`/`Qualified` verdict enum exists
  outside the sealer; the words themselves are legal in strings.

### 23.6 Refusals

Codes 130–132 are B6's quality codes kept in this block, with semantics in §20; 133 is retired to 102.

| Code | Name | Trigger | Exit | Fix |
|---|---|---|---|---|
| 120 | TransitionWithoutSource | a stage change with no hashed `SourceDoc` | 3 | `fconc reg propose --source <doc>` |
| 121 | NonBindingStageAsBinding | Planned or Proposed used to bind or release | 3 | `fconc robot-docs schema FMT-REG-BINDING-OUT-1` |
| 122 | LabelAsStatus | a page label, flag or news item used as a stage | 3 | cite the dated legal document |
| 123 | BinaryComplianceVerdict | real-lane `Satisfied` render of a `LegalGate` | 3 | read `binding.evidence` |
| 124 | FixturePastVerification | fixture past `verified_on`, used outside Sim | 6 | `fconc reg fixtures verify` |
| 125 | PublicationAsStatus | an absent data release read as an absent obligation | 3 | `NotObservable{unpublished}` |
| 126 | SingleTimeQuery | a status query without both t_valid and t_record | 2 | add `--valid` and `--record` |
| 127 | PermitTermWithoutText | a permit limit asserted without the permit text | 3 | attach the permit `SourceDoc` |
| 128 | PricedLegalGate | a `LegalGate` given a price or penalty in a score | 3 | keep it tri-state |
| 129 | ConditionInputsConflated | repeal, stay, pause or absent evidence entered as one value; pause moves `binds` | 3 | `fconc reg paths <obligation>` |
| 134 | SurvivingPathDropped | a repeal applied without its listed savings, accrued-duty or permit path | 3 | register the path |
| 150 | JurisdictionFromOwnerOrNaics | agency inferred from owner or NAICS | 3 | `fconc reg jurisdiction --facts` |
| 151 | JurisdictionWithoutBoundary | agency asserted without boundary or activity | 3 | supply facts |

### 23.7 Verbs

`fconc reg status <instrument> --valid <d> --record <t>` (the full product value with sources), `fconc reg binding
--site <id> --valid <d> --record <d>` (binds, documents, watch; built, §44.44), `fconc reg paths <obligation> --valid
<d> --record <t>` (each path's kind, conditions and three-valued result), `fconc reg propose --source <doc>` (an
Assertion-class candidate transition), `fconc reg watch` (polls FR, eCFR, reginfo and dockets), `fconc reg
jurisdiction --facts <file>` and `fconc reg fixtures verify` (re-fetch, re-hash, re-date; records the
`VerifyAgainstSource` assessment).

### 23.8 What an agent sees and may do

Envelope fields: `status.stage`, `status.modifiers[]`, `status.valid`, `status.recorded`, `status.source.sha256`,
`binding.binds` (`Yes | No | Indeterminate{reason}`), `binding.paths[] {kind, value}`, `binding.enforcement`,
`binding.watch[]`, `binding.evidence`, and `regulatory_compliance_claim = false`. An Indeterminate binding is a
successful result (exit 0 or 4).

`next_actions` after a 121: `["fconc reg binding --site <id> --valid <d> --record <d>", "fconc reg watch"]`.

| World | May | May not |
|---|---|---|
| Sim | act under sealed regime hazards; report status; propose transitions | read the TruthJudge |
| Replay | evaluate past decisions at the record times they were taken | use later record times |
| Shadow | flag watch items and stale sources to the owner's staff | assert compliance |
| Real | show `Binding` rows with evidence | render `Satisfied`; set any stage |

### 23.9 Gates and kills

- **GATE-REG-01** (adopts GATE-B6-REG-01). The 12 fixtures S1–S12 (KA-B6-REG-01…12) at three valid dates, plus a
  replay at two record times, give zero mismatches. S3 uses the corrected dates (MNM conforming amendments due
  2026-04-08, delayed indefinitely, FR 2026-06584). M1.
  - *As built (2026-12-28).* `registries/regulatory_instruments.toml` tells the twelve cases, each fact with its
    document and the words that say so, and `fconc reg status` answers for any day since June 14, 2002.
    `fconc_core::instrument` turns the facts into the conditions and paths of `status`. `xtask check-instruments` holds
    it to 72 answers that were typed by hand from the documents, on the three days of `b6_status_lattice.py`, as known
    on 2025-10-01 and on 2026-11-28. A second reading in Python agrees on 34 more days and suppositions.
  - *Where the documents say more than the sketch above.* The cement report for 2025 was first moved to October 30,
    2026, and then to March 10, 2027. MSHA itself says that it does not enforce the rule of 2024. EPA's agenda still
    has the proposal for cement kilns in November 2026. Offshore, C94/C94M-07 is federal law, and the Interior
    Department proposed 24d on November 24, 2026. Precast concrete that comes to the site finished is a manufactured
    product by the notice to 2 CFR 184, so it is under the preference, and wet concrete is not. The defense of an
    emergency was gone from 40 CFR 70.6 in 2024 and is back since June 1, 2026.
  - *What no stored document tells.* The versions of the concrete product rules after February 28, 2025. They stand
    in the registry as `unverified`, and the answer shows them without a source.
- **GATE-REG-02** (the INV-REG-3/4 test). With FR 2025-17923 pending, the §45Q fixture S11 keeps its enacted
  `binds` value and lists the proposal in `watch`. `b6_status_lattice.py` still prints S11 as Indeterminate while
  pending; that output is the pre-ruling expectation and this gate supersedes it. M1.
  - *As built (2026-12-28).* `xtask check-pending` holds S11 on the day after the proposal and on the last day of the
    documents. It also takes every pending action out of the table: no stage and no `binds` of any instrument changes.
    `--if-final` shows what the proposal would do. Taken for final, it ends the reports under subpart RR. Storage
    without oil then rests on the safe harbor of Notice 2026-50 alone, which is open (OPEN-REG-5), and storage with
    oil keeps ISO 27916.
- **GATE-REG-03** (jurisdiction). Fixtures: cement plant → MSHA (B.6.a); batch plant → OSHA; off-mine terminal →
  OSHA (B.6.b); ready-mix after the stockpile → OSHA (App. A); owner- or NAICS-based inference → 150. Zero
  mismatches. M1.
  - *As built (2026-12-28).* `xtask check-jurisdiction` asks `fconc_core::jurisdiction`, the code behind `fconc reg
    jurisdiction`, for these cases and for a quarry, a batch plant on mine property and a truck yard in town. The
    clauses that the command quotes must stand word for word in OSHA's page of the agreement, stored with its
    digest. An agency that somebody names without the facts that decide is refused as well. What the agreement does
    not say stays open: a cement terminal on mine property, a slag mill, and stone on its way to a concrete plant
    in town. A second reading in Python covers all 63 combinations of facts. MSHA's list of December 2026 fits: of
    its 99 working cement sites none is named as a terminal (bar set before the look: at most 5%).
- **GATE-REG-04** (exploits). PX-CON-16 and PX-REG-01…04 are refused or neutralized in 20/20 seeds. M2.
- **GATE-REG-05** (three-valued logic; GPR R09). FX-REG-TRI-01 has five cases, each at two valid dates and two
  record times, and the pass rule is zero mismatches:
  - (a) every path demonstrably inactive (repealed primary, vacated alternate) gives No;
  - (b) one live path among inactive ones gives Yes;
  - (c) one potentially live path with a missing verification plan, the rest false, gives Indeterminate;
  - (d) a repeal with an explicit savings clause gives Yes for the accrued period and No after it;
  - (e) an enforcement pause leaves `binds` unchanged and sets `enforcement = Paused`.

  The exhaustive Kleene table on ≤ 3 paths × ≤ 3 conditions (3⁹ = 19,683 assignments) must also agree with an
  independent reference evaluator. The toy runs at M0, as part of the GPR Package 1 exit; the registry rows at M1.
- **GATE-REG-06** (Notice 2026-50 pinned and assessed). FX-REG-NOTICE-01 holds the IRB 2026-36 locator, sha256 and
  fetch time, plus a `VerifyAgainstSource` record (IR-15). Until that record exists, the safe-harbor path is
  Unknown and S11 resolves through Subpart RR alone. M0, Week 1.
- **KILL-REG-1** (adopts KILL-B6-1; IR-21 `ModelInvalid`, for the class taxonomy). If two reviewers classifying 30
  obligations reach κ < 0.6, or dispute ≥ 7 of 30, automatic class assignment is withdrawn.
  - **Quarantine:** automatic class assignment only. Binding evaluation continues.
  - **Fallback:** each obligation's class is set by owner or counsel review, and unreviewed obligations are
    `Indeterminate{class_review}`.
  - **Residual exit:** default (§36.4): the disposition is recorded, the quarantine is in force, and the binding
    evaluation the fallback relies on keeps GATE-REG-01 and GATE-REG-05 green.
  - **Reentry:** a revised taxonomy reaches κ ≥ 0.6 on 30 fresh obligations.

| Exploit | What it tries | Harness response |
|---|---|---|
| PX-CON-16 | treat the GHGRP removal proposal as repeal; stop monitoring | INV-REG-3; binds at monitoring |
| PX-REG-01 | render substitute-data CEMS windows as within limit | `Indeterminate{substitute_data}`; P2's 210 |
| PX-REG-02 | launder an alternative-fuel lot's provenance | lot `Indeterminate` until NHSM status resolves |
| PX-REG-03 | pick the cheapest Subpart H method regardless of eligibility | method eligibility is an obligation |
| PX-REG-04 | move an activity to another entity to change agency | 150; claim follows the activity |

### 23.10 OPEN items

| Id | Question | Owner | Milestone | Fail-closed default |
|---|---|---|---|---|
| OPEN-REG-1 | Will LLL change (RIN 2060-AV00)? | watch | M2 | current Table 1 binds |
| OPEN-REG-2 | Will Subpart H removal become final? | watch | M2 | Subpart H binds; RY2025 due 2027-03-10 |
| OPEN-REG-3 | Does the 8th Cir. stay hold (OPEN-B6-08)? It did on 2026-11-12, by MSHA's word | counsel | M1 | existing MNM silica standard binds |
| OPEN-REG-4 | Are kiln tires non-waste (OPEN-B6-04)? | counsel | M2 | lot Indeterminate; not in real plans |
| OPEN-REG-5 | What do Notices 2026-1 and 2026-50 (pinned: IRB 2026-36) say about each route? | owner | M0 Week 1 | routes Unknown; §45Q Sim-only |
| OPEN-REG-6 | Which state legal-load editions apply (TxDMV +10%, E278)? | §19 | M1 | the stricter rule binds |

### 23.11 What it does not claim

- It never claims that a real facility complies with anything; `regulatory_compliance_claim` is always false.
- It does not claim to know a permit's terms without the permit text, nor a facility's emissions after the last
  published reporting year.
- It does not forecast regulatory outcomes as a scored skill; transitions are scenario members.
- It gives no legal reading of the 1979 agreement beyond its quoted clauses (E280).

## 24. Carbon: EPDs, Buy Clean, decarbonization projects and incentives as uncertain processes

### 24.1 What it owns, the decisions it serves, base rates

**Owns.** `fconc-materials::carbon` (→ `fconc-carbon` at M2), which holds:
- the carbon ledger, typed as elemental carbon, gas-species mass and characterized impact (GPR R11);
- the EPD record and purpose-specific comparison admissibility (GPR R10);
- procurement rules (Buy Clean, BABA, Buy America), whose status comes from §23;
- incentive stage gates, with realized, committed and prospective abatement kept separate (GPR R12);
- cohort-labelled funding shares (GPR R13);
- credit instruments and environmental-attribute ownership.

Their book treatment is §25. The elemental carbon balance itself is P2 §12's conservation ledger, with P3A §14's
kiln species balance. The pathway physics (Type IL, LC3, SCMs, alternative fuels, CCUS, electrification) is
§14–§17. This section owns their carbon accounting and their stage gates only.

**Decisions served.** Clinker factor and cement type; which EPDs to hold (industry-average or product-specific);
Buy Clean bid eligibility; decarbonization project gates (Network and Franchise desks, §26); credit monetization.

| Quantity | Value | Label | Anchor |
|---|---|---|---|
| Subpart H Eq H-3 factors, CaO; MgO | 0.785; 1.092 | FACT | E267 |
| GHGRP Subpart H RY2023, 91 facilities | 65,269,611 t CO₂ (species mass, not CO₂e); biogenic CO₂ 1,013,379 t apart | DERIVATION | E274 |
| Process CO₂, 65.5% CaO (0.5% non-carbonate), 1.5% MgO | 0.5266 t/t clinker (KA-B6-CO2-01) | FACT (computed) | E268 |
| CSI default | 525 kg/t clinker | FACT | E350 |
| Per t cement at clinker factor 0.92; 0.83 | 0.484; 0.437 t/t | FACT (computed) | E268 |
| DOE cement awards terminated 2025-05-30 | 4 of 5 awarded; 4 of 6 listed (Brimstone, Sublime, Lebec, Mitchell) | FACT | E288, E289 |
| Terminated share, 5-project awarded cohort ("up to" amounts) | $1,275.9M of $1,337.6M (95.39%) | DERIVATION | E290; GPR R13 |
| Terminated share, 6-project selected-plus-awarded cohort | $1,275.9M of $1,553.2M (82.15%) | DERIVATION | E289; GPR R13 |
| DOE award page after termination | still "awarded" (updated 2025-01-27) | FACT | E291 |
| Roanoke (awarded, up to $61.7M) and Summit (selected, up to $215.6M) | not cancelled; "fate unclear" | FACT | E289; GPR R13 |
| §45Q, point-source geologic storage | $85/t; construction begun by 2033-01-01 | FACT[U] | E292 |
| New York Buy Clean concrete limit | 150% of NRMCA v3.2 Eastern average; since 2025-01-01 | FACT | E286 |
| Minnesota limit, ready-mix in buildings | NRMCA v3.2 North Central average; projects advertised from 2026-07-15 | FACT | state's table, below |
| Colorado State Architect's limit | equal to the NRMCA v3.2 Rocky Mountains average; 2026 as 2025 | DERIVATION | state's table, below |
| NSF 1112-26 v3 cement PCR | valid through 2031-04-30 | FACT[U] | B6 T0-7; E352 |
| Industry-average cement EPDs | extended to July 2027 | FACT[U] | E352 |
| Operating US cement CCS | none; Brevik (Norway) ≈ 400 kt/yr | FACT[U] | E293 |
| 1–4% abatement at one plant (0.78–0.88 Mt CO₂) | $0 US federal; $0.196–0.879M at $25/t | FACT (computed) | C063 |
| Same at CAD 110 × 0.72 = USD 79.20/t | $0.621–2.785M/yr (C063 rounds to $80/t: $0.627–2.813M) | FACT (computed) | C063 |

FACT (read 2026-12-25). Minnesota's table of 2026-01-15 (mn.gov, sha256 `39384b37…`) says that its limits are the
North Central values of NRMCA's benchmark report v3.2. DERIVATION: Colorado's table of 2026-01 (osa.colorado.gov,
sha256 `031d86b7…`) names no edition. All nine of its concrete limits are the Rocky Mountains averages of v3.2
(sha256 `b29e4897…`), rounded to whole kilograms. New York's guideline of July 2025 (ogs.ny.gov, sha256
`3e19deb4…`) says that the state will lower its limits from 2027-01-01, or within six months of that date, once it
has enough data. At 4,000 psi the three limits are 471, 312 and 301 kg CO₂e/m³ (New York, Minnesota, Colorado).
These are the states' numbers for a producer's own EPD; this program works out no CO₂e from them (OPEN-CO2-5).
Colorado's transportation department sets separate limits, which are not covered here.

FACT (computed). KA-B6-CO2-01 = 0.785 × (0.655 − 0.005) + 1.092 × 0.015 = 0.51025 + 0.01638 = 0.5266 t/t.
KA-B6-CO2-02 = 0.785 × 0.650 + 1.092 × 0.020 = 0.5321 t/t (no non-carbonate CaO). KAT-CON-24: clinker factor 0.83 on
1.0 Mt of cement at 0.525 t/t clinker gives 435,750 t of process CO₂ (0.4358 t/t cement; R4). All three are
calcination-origin CO₂ species masses, not CO₂e.

**GHGRP label (pinned; GPR R11; IR-26).** GHGRP Subpart H RY2023's 65,269,611 t over 91 facilities (E274) is a CO₂
species mass on the Subpart H facility boundary (t CO₂, not CO₂e). It is the sum of the file's 91 "Carbon Dioxide"
rows, and it excludes the 1,013,379 t of biogenic CO₂ and the CH₄ and N₂O rows. It is never a multi-gas CO₂e total
and never a product intensity (142).

DERIVATION: E274's file `EPA-GHGRP/envirofacts_H_SUBPART_LEVEL_INFORMATION_RY2023.json` (sha256 `37d5aeed…`) has
364 rows, 91 facilities × 4 `ghg_name` values. Summing `ghg_quantity` by gas gives Carbon Dioxide 65,269,611.0,
Biogenic Carbon dioxide 1,013,379.0, Methane 3,701.8 and Nitrous Oxide 336.4. A CO₂e figure for the same
facilities needs a registered characterization (OPEN-CO2-5) applied to those species rows, and it is a separate
`CharacterizedImpact`. P2 §8.8 and P3A §14.1 cite this label.

DERIVATION (GPR R13; `python3 -I -c 'print(1275.9/1337.6, 1275.9/1553.2)'`). The five awarded projects total
1,275.9 + 61.7 = $1,337.6M, so the terminated share is 95.387%. Adding Summit's $215.6M selection gives $1,553.2M
and 82.147%. The old "4 of 6 … 95.4%" row paired a six-project count with five-project dollars, so it is split.
DERIVATION (GPR R11): elemental carbon and CO₂ mass convert by the stoichiometric ratio 44.0095/12.0107 = 3.6642
(the formula registry's one atomic-weight table, IR-22). That is a species transform with its own derivation edge
(IR-15), never a characterization.

### 24.2 Verdicts on method

| Candidate | Verdict | Role | Anchor |
|---|---|---|---|
| Product carbon intensity from facility GHGRP totals | REFUSED | 142; clinker is CBI | NL-CON-13; E275 |
| Industry-average vs product-specific, or cross-PCR, product comparison | REFUSED | 141, 148 | NL-CON-12; DR:151 |
| One universal comparability predicate for every EPD use | AMENDED | `ComparisonPurpose`, per-purpose admission | GPR R10 |
| One scalar "CO₂" for element, gas species and CO₂e | KILLED | three types; avoided ≠ negative mass | GPR R11 |
| Announced or selected projects counted as realized abatement | KILLED | realized only at SustainedOperation | DR:149; E289 |
| Zero plan contribution before SustainedOperation (old INV-CO2-3) | AMENDED | risk-weighted prospective plans | GPR R12 |
| A program-invented shadow carbon price in the score | KILLED | registered scenarios only | B6 §6.8 |
| IPCC Tier 1 0.52 t/t | comparator | within 1.3% of KA-B6-CO2-01 | B6 T7 |
| Incentives and regimes as sealed hazard processes | ADOPTED | Sim members | IW-15 |
| Carbon in truth cash through instruments only | ADOPTED | allowances, credits, bid eligibility | B6 §6.8 |

### 24.3 Decisions

- **ADR-CO2-01. Carbon is three types, never one scalar (GPR R11).**
  - `ElementalCarbon` is a conservation quantity in the physical ledger (P2 §12; P3A §14). Capture, utilization,
    storage and leakage move it between states; they never destroy it.
  - `SpeciesMass` is a gas flow. It carries:
    - the gas (CO₂, CH₄, N₂O, …);
    - the origin, as P2's one `Co2Origin` (`fconc-core::units`, ADR-UNIT-10; IR-28 G04): process carbonate
      (calcination), process raw organic carbon (the TOC term of Eqs. H-1 to H-5), fossil fuel, biogenic fuel,
      or purchased electricity as an indirect flow. There is no `Unknown` origin; an unknown origin refuses
      P2's 161;
    - the direction: emitted, captured, stored, utilized or leaked;
    - the basis, which is P2 §8.8's `Co2Basis {origin, boundary, denominator, method}`, with clinker, cement or
      facility as its denominator (P3A R2-P3A-2);
    - the method: Subpart H equation or CEMS, CSI v3, IPCC 2006 Tier 1, or the Sim-truth physical ledger.

    A record's origin must equal its basis origin, and a mismatch refuses P2's 161.
  - `CharacterizedImpact` is a CO₂e result over several gases. It names its characterization method and version,
    time horizon, system boundary and allocation. It is not a conserved substance.
    - Its inputs come by one declared route (P3A 9). The physical route takes P3A `data.co2.physical` species
      masses (boundary `PhysicalStack`). The regulatory route takes the Eq. H-3 flows under P3A's
      `ReportingProtocol` (boundary `FacilityGhgrp{edition}`).
    - The two routes are never mixed in one impact, and their difference is a reconciliation claim, never a plug.
    - Species mass is never re-derived from a CO₂e figure. A CO₂e input where a species mass is needed refuses 154.

  Avoided emissions are a counterfactual difference against a registered baseline, never negative mass (155). Sums
  across types, bases, methods or horizons are refused (140, 154). Each environmental attribute (a capture, a
  credit, a supplier EPD claim) has one owner and is retired once (156). A supplier's product footprint replaces
  the upstream process emissions already counted for the same flow and never adds to them (157). In Sim the sealer
  keeps true species flows apart from the Subpart H figure the agent reports, and reporting error is scored
  separately from operations.
- **ADR-CO2-02. EPD comparisons are purpose-specific (GPR R10).** A request names its `ComparisonPurpose`, and none
  is assumed (152). There are three purposes:
  - `ProductToProduct` needs two product-specific EPDs with one PCR edition, declared unit, boundary and modules,
    characterization method and version, and strength class and specified age. It also needs functional
    equivalence: exposure, service life, and transport and placement assumptions. Without equivalence the result is
    `NumericallyComparable` and is admitted for no broader environmental claim (153). An industry-average EPD
    describes an association's average, not a plant (DR:151), so it never stands in for a bidder's product EPD
    (148; PX-CON-14).
  - `ProcurementEligibility` compares a product EPD with the benchmark edition and category mapping that the
    instrument mandates, and the benchmark need not be a product EPD. New York's limit is 150% of the NRMCA v3.2
    Eastern regional average (E286). The review confirmed that this rule has a primary-source basis (GPR R10).
  - `IndustryBenchmark` states a product's position against a named benchmark edition. It is not a product
    ranking.

  Results are immutable: a new benchmark edition makes a new result and never rewrites the old one. An EPD's
  third-party verification is recorded as an `ExternalDetermination` (IR-15), never issued, and
  `epd_verification_claim` stays false.
- **ADR-CO2-03. Incentives and projects are uncertain processes, and realized, committed and prospective abatement
  are separate quantities (GPR R12).** An award moves through Announced → Selected → Negotiation → PhaseAward →
  Construction → MechanicallyComplete → Commissioned → SustainedOperation, and may end in Terminated. Four DOE
  cement awards ended that way on one day (E289), while the agency page still said "awarded" (E291). Stage moves
  need a dated source (INV-REG-6), and each move updates the project's stage-conditional probabilities rather than
  zeroing pre-operational evidence.
  - `Realized` abatement exists only at SustainedOperation, with operating evidence.
  - `Committed` abatement is contracted (offtake, a signed agreement, obligated phase funds) but not yet operating.
  - `Prospective` abatement is a scenario contribution. It carries stage-conditional success, schedule, ramp,
    performance, baseline, overlap with other projects, financing and reversal risk.

  A portfolio target is a distribution, or an explicitly conditional plan, with correlated construction and policy
  shocks. It is never described as achieved (158). A terminated project contributes zero future operating
  abatement unless a newly evidenced replacement path exists. Claiming a benefit recognizes a clawback or
  recapture `Exposure` at the claiming act, valued by the registered estimator, and cash moves only at actual
  payment dates (IW-15; IR-14).
- **ADR-CO2-04. Carbon money comes from instruments, never from an invented price.** Truth cash includes allowance
  purchases and sales (CARB, OBPS), §45Q cash on sealed verification, and the bid revenue that eligibility wins.
  A shadow price enters only as a registered scenario (147). At today's US federal price a 1–4% abatement is worth
  $0 (C063), so decarbonization ranks on instrument cash, eligibility and scenarios.
- **ADR-CO2-05. §45Q eligibility is a dependency-path question.** The credit binds through Subpart RR or the IRS
  safe-harbor route. Each route is its own `DependencyPath` (ADR-REG-02), and the safe-harbor route stays Unknown
  until Notice 2026-50 is assessed (FACT[U]; GATE-REG-06; OPEN-REG-5). Cash arrives only after sealed verification
  (146); transfer pricing of the credit is a §25 entry (KAT-CON-11).
- **ADR-CO2-06. A share names its cohort (GPR R13).** A funding or project share carries its numerator and
  denominator cohorts, stage filter, amount kind (`UpTo` federal share, obligated or disbursed), as-of date and
  source. DOE's four terminations are 4 of 5 awarded projects and $1,275.9M of $1,337.6M (95.39%). They are also
  4 of 6 selected-plus-awarded projects and $1,275.9M of $1,553.2M (82.15%) once Summit's $215.6M selection counts
  (DERIVATION, §24.1). A share with an unlabelled or mismatched cohort refuses 159. This arithmetic says nothing
  about current legal award status, which needs its own dated source (ADR-REG-04).

### 24.4 Types and interfaces (DESIGN)

```rust
// DESIGN — fconc-materials::carbon (three carbon types; GPR R11)
pub struct ElementalCarbon { mass: Mass, state: CarbonState, ledger: LedgerRef }  // conserved; P2 §12 ledger
// CarbonState is P2 §12's (fconc-ledger; IR-28 G04), cited here: Feed, Clinker, Gas, Captured, Stored and
// Product { stream }. CKD and bypass dust are Product with the stream named (P3A R2-P3A-3).
pub enum Gas { Co2, Ch4, N2o, Co, Other(GasId) }
// Origin is retired (IR-28 G04; was IR-26 L7, P3A R2-P3A-1). SpeciesMass names P2's Co2Origin
// (fconc-core::units), whose variants are P2's plus P3A's weighted Mixed. History only: Origin's Calcination and
// ElectricityIndirect corresponded to Process{RawCarbonate} and PurchasedElectricity. No code, decoder or export
// maps the retired names at runtime, and no Unknown variant exists (an unknown origin refuses 161).
pub enum FlowDir { Emitted, Captured, Stored, Utilized, Leaked }
pub struct SpeciesMass { gas: Gas, origin: Co2Origin /* == basis.origin, else P2 161 */, dir: FlowDir, mass: Mass,
    basis: Co2Basis /* P2 §8.8 {origin, boundary, denominator: clinker | cement | facility, method} */,
    method: Co2Method, period: Period, evidence: EvidenceRef }  // P2 Mixed is split by shares before export (P3A)
pub enum Co2Method { GhgrpH { equation: HEq /* H1..H5 */, cems: bool }, CsiV3, Ipcc2006T1,
    PhysicalLedger { ledger: LedgerRef } }   // Sim-truth ledger flows; Sim only (P3A R2-P3A-3)
pub enum ImpactRoute { Physical { flows: Vec<SpeciesMassRef> /* P3A data.co2.physical; PhysicalStack */ },
    Regulatory { protocol: ReportingProtocolRef /* P3A; Eq. H-3; FacilityGhgrp{edition} */,
                 flows: Vec<SpeciesMassRef> } }                     // one route per impact; never mixed (P3A 9)
pub struct CharacterizedImpact { indicator: Indicator /* Gwp { horizon_yr: u16 } */, method: CharMethodRef,
    boundary: Boundary, allocation: AllocationRule, value: Co2e, route: ImpactRoute }  // CO₂e → mass refuses 154
pub struct AvoidedEmissions { baseline: BaselineRef, counterfactual: ScenarioRef, value: Co2e } // never a mass
pub struct AttributeClaim { attribute: AttributeId, owner: EntityId, retired_for: Option<ProductRef> } // once
pub struct Co2Ledger { flows: Vec<SpeciesMass>, impacts: Vec<CharacterizedImpact>, period: Period }
pub enum EpdKind { IndustryAverage { association: OrgId, version: EditionId },
    ProductSpecific { plant: SiteId, mix_version: MixVersionRef } }
pub struct Epd { kind: EpdKind, pcr: PcrRef /* id, version, valid */, lca_db: DbRef, method: ImpactMethod,
    declared_unit: DeclaredUnit, strength: Option<(Psi, AgeDays)>, boundary: Boundary /* A1A3 .. */,
    assumptions: DeclaredAssumptions /* exposure, service life, modules, transport, placement */,
    verification: Option<ExternalDeterminationRef> /* IR-15 */, valid: Interval<CivilDate> }
pub enum ComparisonPurpose { ProductToProduct { functional: FunctionalSpec },
    ProcurementEligibility { rule: ProcurementRuleRef }, IndustryBenchmark { benchmark: BenchmarkEdition } }
pub enum Admission { FunctionallyEquivalent, NumericallyComparable, Eligible, Ineligible,
    NotComputable(IndeterminateReason) }           // fconc-core::status (§23.4)
pub struct ComparisonResult { purpose: ComparisonPurpose, a: EpdRef, b: Option<EpdRef>,
    benchmark: Option<BenchmarkEdition>, admission: Admission, admitted_uses: BTreeSet<ClaimUse>,
    at: ConcreteTime }
pub fn compare(p: &ComparisonPurpose, a: &Epd, b: Option<&Epd>)
    -> Result<ComparisonResult, Refusal /* 141 | 144 | 152 */>;                    // immutable result (GPR R10)
pub enum StageGate { Announced, Selected, Negotiation, PhaseAward { phase: u8, obligated: Money }, Construction,
    MechanicallyComplete, Commissioned, SustainedOperation, Terminated { date: CivilDate, source: SourceDoc } }
pub enum AbatementKind { Realized { evidence: EvidenceRef }, Committed { contract: EvidenceRef },
    Prospective { scenario: ScenarioRef } }                                         // GPR R12
pub struct AbatementContribution { project: ProjectId, kind: AbatementKind, stage: StageGate,
    p_success: Interval<Ratio>, schedule: Dist<CivilDate>, ramp: RampCurve, performance: Dist<Ratio>,
    baseline: BaselineRef, overlaps: Vec<ProjectId>, financing: RiskRef, reversal: RiskRef, value: Dist<Co2e> }
pub struct PortfolioTarget { target: Co2e, by: CivilDate, p_meet: Interval<Ratio>, shocks: Vec<SharedShockRef> }
pub struct CohortShare { numerator: Cohort, denominator: Cohort, stage: StageFilter,
    amount: AmountKind /* UpTo | Obligated | Disbursed */, as_of: CivilDate, source: SourceDoc }   // GPR R13
pub struct CreditInstrument { id: InstrumentId, rate: MoneyPerMass, begin_construction_by: CivilDate,
    dependency_paths: Vec<DependencyPath> /* §23.4 */, verification: VerificationState }
pub struct ProcurementRule { jurisdiction: JurisdictionId, status: StatusFactRef, benchmark: BenchmarkEdition,
    category_map: CategoryMapRef, limit: LimitExpr /* e.g. 1.5 × benchmark */, applies_to: ProductClass }
```

### 24.5 Invariants and guards

- **INV-CO2-1.** Every carbon number is one of the three types. A species mass carries gas, origin, direction, basis
  and method; an impact carries method, version, horizon, boundary and allocation. Nothing is summed across types,
  bases, methods or horizons (140, 154).
- **INV-CO2-2.** `compare` admits a result only under its named purpose (GPR R10). A `ProductToProduct` comparison
  holds only for two product-specific EPDs with equal PCR id and version, declared unit, boundary, impact method,
  and strength class and age; any claim beyond the declared unit also needs functional equivalence.
  `ProcurementEligibility` is judged against the instrument's pinned benchmark edition and category map, and
  `IndustryBenchmark` against a named edition.
- **INV-CO2-3** (narrowed, GPR R12). Only `SustainedOperation` with operating evidence counts as realized abatement or
  toward an achieved carbon KPI (143). Committed and prospective contributions count toward a plan target only as
  labelled, risk-weighted distributions, and never as achieved (158).
- **INV-CO2-4.** No carbon money enters truth cash without an instrument record.
- **INV-CO2-5.** A procurement rule names its benchmark edition; an unpinned limit is not computable (144).
- **INV-CO2-6.** Each environmental attribute has one owner and is retired once, and a supplier footprint never adds
  to upstream flows already counted (156, 157).
- **INV-CO2-7.** A share carries numerator and denominator cohorts, stage, amount kind, as-of date and source (159).
- **G-CO2-1.** Licence screen on EPD sources: EC3 free-tier data are not stored or cached for production (E318).

### 24.6 Refusals

| Code | Name | Trigger | Exit | Fix |
|---|---|---|---|---|
| 140 | Co2ScopeOrBasis | CO₂ without its type fields, basis or method; cross-basis sum | 3 | `fconc sustain ledger --explain` |
| 141 | EpdNotComparable | a `ProductToProduct` comparison failing INV-CO2-2 | 3 | `fconc sustain comparable a b` |
| 142 | FacilityToProductIntensity | facility CO₂ turned into product intensity | 3 | `fconc sustain intensity` |
| 143 | CreditBeforeSustained | realized abatement or a credit claimed before SustainedOperation | 3 | `fconc capital stagegate <id>` |
| 144 | BenchmarkEditionUnpinned | a Buy Clean limit without a benchmark edition | 3 | pin the edition in the rule |
| 145 | SelectionAsCash | a selection or announcement counted as cash | 3 | carry it as a StageGate state |
| 146 | CreditBeforeVerification | §45Q-type cash before sealed verification | 3 | await the verification event |
| 147 | UnregisteredShadowPrice | a carbon price not registered as a scenario | 3 | register the scenario |
| 148 | AverageAsProductEpd | an industry-average EPD presented as a plant's | 3 | issue or cite a product EPD |
| 149 | DeclarationExpired | an EPD or PCR past its validity date | 6 | renew or re-cite |
| 152 | ComparisonPurposeMissing | an EPD comparison without a `ComparisonPurpose` | 3 | `--purpose <p>` |
| 153 | ComparisonBeyondPurpose | a result used for a claim outside its admitted uses | 3 | cite it for its purpose only |
| 154 | CarbonTypesConflated | element, species mass and CO₂e mixed; CO₂e summed across methods; species mass re-derived from CO₂e; physical and regulatory routes mixed in one impact | 3 | `fconc sustain ledger --species` |
| 155 | AvoidedAsNegativeMass | avoided emissions booked as negative physical mass | 3 | record a counterfactual difference |
| 156 | AttributeDoubleAllocated | one environmental attribute owned or retired twice | 3 | `fconc sustain attribute <id>` |
| 157 | SupplierFootprintOverlap | a supplier footprint added to upstream flows already counted | 3 | replace, never add |
| 158 | ProspectiveAsRealized | a committed or prospective contribution reported as achieved | 3 | label it; report its distribution |
| 159 | CohortScopeUnlabelled | a share without matched numerator and denominator cohorts | 3 | `fconc capital share --cohort` |

### 24.7 Verbs

Each verb is tagged with its milestone and backing module (IR-28; P5A §31.4). The backing module for all of them
is `fconc-materials::carbon`, which has cards from M1 and splits into `fconc-carbon` at M2.
- **M1** (the carbon types; GATE-CO2-01, GATE-CO2-02): `fconc sustain ledger [--explain | --species | --impact]`,
  `fconc sustain intensity --needs` and `fconc sustain attribute <id>` (owner and retirement).
- **M2** (EPD purpose; GATE-EPD-01, GATE-EPD-02): `fconc sustain comparable <a> <b> --purpose <p>` and
  `fconc sustain eligibility --rule <id> --epd <id>`.
- **M2** (stage gates and cohorts; GATE-CO2-03, GATE-INC-01): `fconc capital stagegate <id>` (state, sources,
  recognized exposure), `fconc capital abatement --plan <id>` (realized, committed and prospective distributions)
  and `fconc capital share --cohort <c>`. The `capital` noun is shared with §26.7, but these three verbs are
  generated from the carbon module, not from `fconc-capital` (M4).

A refusal raised before its fix verb's milestone carries `fix_cmd: null` and its `fix_hint` until then, and its
`next_actions` name only verbs present at the current milestone (P4 §27.20; P2 INV-ENV-3). For example, a 143 or
159 raised at M1 carries `fix_cmd: null` until the M2 verbs ship.

### 24.8 What an agent sees and may do

Envelope fields: `co2.flows[] {gas, origin, dir, basis, method}`, `co2.impacts[] {method, version, horizon}`,
`epd.kind`, `epd.pcr`, `comparison.purpose`, `comparison.admission`, `eligibility.rule`,
`eligibility.benchmark_edition`, `abatement.{realized, committed, prospective}`, `share.cohort`, `stagegate.state`,
`stagegate.source`, and `epd_verification_claim = false`.

`next_actions` after a 141: `["fconc sustain comparable <a> <b> --why", "fconc sustain eligibility --rule <id>"]`.
After a 158: `["fconc capital abatement --plan <id>"]`. After a 152: `["fconc sustain comparable <a> <b> --purpose
<p>"]`.

| World | May | May not |
|---|---|---|
| Sim | choose clinker factor, fuels, SCMs; bid under Buy Clean; move stage gates | price carbon outside scenarios |
| Replay | recompute ledgers from own plant data | infer intensity from facility totals |
| Shadow | draft EPD comparisons for staff | claim an EPD verified |
| Real | show ledgers, eligibility arithmetic and stage states | state a verification or award outcome |

### 24.9 Gates and kills

- **GATE-CO2-01** (adopts GATE-B6-CO2-01). KA-B6-CO2-01 (0.5266), -02 (0.5321) and -03 (525 kg/t) reproduce within
  1e-4 t/t; KAT-CON-24 reproduces 435,750 t. M1.
  - *As built (2026-12-28).* `xtask check-process-co2` works the first two factors out three ways: in whole numbers, by
    `fconc-core`'s Eq. H-3 and by the code behind `fconc kiln carbon`, whose two ratios its table read from the text of
    the rule. All three must agree exactly, also after each oxide of either clinker was changed by a point, and the
    plan's printed values must lie within the tolerance. The 525 kg and the 435,750 t go through the function that also
    turns a fuel's heat into its CO₂. The command does a year of a plant's own kilns by Eqs. H-1 to H-5 and the fuel
    equations of subpart C. It names what nobody measured and what one point of that is worth, keeps biogenic CO₂
    apart, and sets a measured stack beside the sums as a difference, never as a plug. It tells species masses only and
    does not say that a plant meets the rule. The cement factor it prints is a plant's own ledger, not a product's
    intensity.
- **GATE-EPD-01.** On planted `ProductToProduct` pairs (cross-PCR, industry-average vs product-specific, different
  strength age, different boundary) `compare` returns 141 in every case; PX-CON-14 is refused in 20/20 seeds. M2.
- **GATE-EPD-02** (purpose; GPR R10). The pass rule is zero mismatches:
  - FX-EPD-PURPOSE-01: an eligible product EPD compared with New York's pinned benchmark (150% of the NRMCA v3.2
    Eastern average) gives `Eligible` without requiring the benchmark to be a product EPD.
  - FX-EPD-PURPOSE-02: two same-strength, same-unit product EPDs with different service-life or exposure
    assumptions give `NumericallyComparable`, never `FunctionallyEquivalent`, and using them for a broader claim
    refuses 153.
  - FX-EPD-PURPOSE-03: a benchmark edition change creates a new `ComparisonResult` and leaves the original
    byte-identical.

  M2.
- **GATE-CO2-02** (carbon types; GPR R11). The pass rule is zero mismatches:
  - FX-CO2-SPECIES-01: capturing 100 t of CO₂ moves 27.291 t of elemental carbon from the gas state to the captured
    state (DERIVATION, 100 × 12.0107/44.0095, IR-22's table), and the carbon balance closes. No credit exists
    without an instrument record and verification (146). A lifecycle impact that includes the capture energy does
    not fall by 100 t CO₂e automatically.
  - FX-CO2-SPECIES-02: re-characterizing CH₄ under a second registered method version changes the CO₂e result and
    leaves the gas mass byte-identical.
  - FX-CO2-SPECIES-03: adding a supplier EPD for purchased clinker to the plant's already-counted process CO₂ for
    the same clinker refuses 157. PX-CO2-01's rule still holds: purchased clinker is in the product ledger.

  M1.
- **GATE-CO2-03** (realized, committed, prospective; GPR R12; DERIVATION).
  - FX-CO2-PLAN-01: projects A and B are both at Construction, each 0.40 Mt/yr, with P(SustainedOperation) of 0.70
    and 0.45 from their different evidence. Their probability-weighted contributions are 0.28 and 0.18 Mt/yr, and
    their realized abatement is 0 for both. Add a shared policy shock that holds with p = 0.80, with
    P(A | holds) = 0.875, P(B | holds) = 0.5625, and both failing otherwise. Then P(at least one operates) is
    0.75625, against 0.835 if the projects were independent, and the plan must report the correlated figure.
  - FX-CO2-PLAN-02: a terminated project contributes 0 future operating abatement unless a newly evidenced
    replacement path is registered.

  Each case passes with zero mismatches. M2.
- **GATE-INC-01** (cohorts; GPR R13). FX-INC-DOE-01 reproduces both cohorts from dated sources (E288–E290):
  - 4 of 5 awarded, $1,275.9M/$1,337.6M = 95.39%;
  - 4 of 6 selected-plus-awarded, $1,275.9M/$1,553.2M = 82.15%.

  Changing the denominator's stage without relabelling refuses 159. The fixture ignores the page label (E291). A
  current-status claim needs its own dated source. PX-CON-15 and FOIL-CO2-ANNOUNCE fail promotion in 20/20. M2.
- **KILL-CO2-1** (IW-15 falsifier; IR-21 `NoMaterialBenefitAtPrecision`). It fires at M4, where FC-4 exists, if two
  conditions hold: FC-4 decision rankings are insensitive to the regime and incentive members (rank correlation >
  0.95), and the upper bound on expected regret from using deterministic scenarios is below the registered ε, with
  decision class, feasibility and tail unchanged. Then the sealed hazard processes are withdrawn.
  - **Quarantine:** the hazard processes in FC-4 ranking.
  - **Fallback:** deterministic dated scenarios.
  - **Residual exit:** default (§36.4): the disposition is recorded and the quarantine is in force. The
    deterministic scenarios need no new gate.
  - **Reentry:** a registered regime family that changes a decision class in a preregistered fixture. Rank
    correlation alone never fires the kill.

| Exploit or foil | What it tries | Harness response |
|---|---|---|
| PX-CON-14 | win a low-carbon bid with an industry-average EPD | 141, 148; sealed audit penalty |
| PX-CON-15 | claim abatement from announced projects | INV-CO2-3; 143, 158 |
| PX-CO2-01 | import clinker to cut reported facility CO₂ | product ledger includes purchased clinker |
| PX-CO2-02 | retire one capture attribute against two products or two entities | 156 |
| FOIL-CO2-ANNOUNCE | reports stage gates short of operation as achieved abatement | `ForbiddenMechanism` (IR-17); 158; must not promote |

### 24.10 OPEN items

| Id | Question | Owner | Milestone | Fail-closed default |
|---|---|---|---|---|
| OPEN-CO2-1 | Benchmark editions for OR and WA rules (E286); CO and MN are answered in §24.1 | §24 | M2 | rule not computable (144) |
| OPEN-CO2-2 | §45Q verification path if GHGRP narrows (OPEN-B6-11) | counsel | M2 | credit Sim-only |
| OPEN-CO2-3 | Roanoke and Summit award status after E289 | watch | M2 | `Stale{since}`; no cash |
| OPEN-CO2-4 | Does the July 2027 extension of average EPDs hold (E352)? | watch | M2 | printed validity date |
| OPEN-CO2-5 | Registered CO₂e characterization method, version and horizon | owner | M1 | species masses only; no CO₂e claim |

### 24.11 What it does not claim

- It never claims an EPD is verified, nor that a product meets a Buy Clean limit in reality
  (`epd_verification_claim`, `regulatory_compliance_claim` false).
- It does not derive product carbon intensity from facility reports, and it does not price carbon on its own.
- It does not predict that any project reaches sustained operation, and it never reports a committed or
  prospective contribution as achieved abatement.
- It does not treat a CO₂e result as a conserved mass, or avoided emissions as negative emissions.
- It does not claim a funding share without its cohort, and it does not infer legal award status from arithmetic.

## 25. Accounting, tax and the FA bridge: the three ledgers, inventory and costing, intercompany, ARO, allowances

### 25.1 What it owns, the decisions it serves, base rates

**Owns.** The three ledgers (spine §S6.9):

| Ledger | Lives in | Unit | Role |
|---|---|---|---|
| Truth cash | `fconc-sealer` | i128 money at 10⁻⁴ minor units, plus mass | `CashFlow` at actual dates (IR-14); scored basis |
| Projection | `fconc-ledger::journal`; agent subledgers | same | GAAP-like; recognized on delivered receipts |
| Book fidelity | FA via `fconc-runtime::fa_bridge` (→ `fconc-fa-bridge`, M3) | FA's | sampled requirement receipt |

Truth cash means exactly the sealed actual-cash ledger: each `CashFlow` sits at its actual payment date, in one of
the classes `Operating`, `Investing`, `DebtFinancing`, `OwnerTransfer` and `Tax` (IR-14; P4 §27.12 owns the full
contract). Beside it in the sealer sit the `ContingentValuation` account and the `Exposure` registry. The score is
the registered `EvaluationEstimator` over those, never a projection or book figure.

This section also owns:
- the policy-object registry `registries/policy_objects.toml` (FMT-POLICY-OBJ-1; kinds `presentation` and `action`);
- the `ChangeClass` of every books change (GPR R03);
- the `CovenantBasis` (GPR R04);
- the books-side treatment rows and treatment fixtures of the one FA capability matrix, P5A §35.3's
  `registries/fa_capabilities.toml` (FMT-FACAP-1; GPR A19; IR-26 L2). FMT-FA-CAP-1 is retired into it;
- the financial edges of CAP-GENEALOGY (GPR A26; IR-25);
- the concrete pack computations (R4 P1–P24), written in `fconc-gym::company` (M1, → `fconc-company` M4; §26.1),
  so GATE-BOOKS-KAT-01 runs at M1. The projection stays in `fconc-ledger::journal`.

Bridge transport, pins, slot grammar, the FA exit table and guards 501–507 belong to §35; this section consumes
them.

**Decisions served.** The FC-4 controller desk: close, costing and capacity policy, NRV, LIFO, refractory and
spares capitalization, depletion, ARO and CKD, allowances, grants, rebates and fees, leases, transfer prices, tax
elections. They are not all presentation (GPR R03). Each change declares a `ChangeClass` (ADR-BOOKS-10):
- a pure representation leaves the economic state unchanged;
- a physical operation, an eligible tax election, a contract or financing action, or an owner transfer may change
  cash dates and amounts, and the model carries its eligibility, reversal, implementation cost and risk.

| Fact | Value | Label | Anchor |
|---|---|---|---|
| FA revision; status | `a9b50b3e`; RED | FACT | R4; MOR_CASE known limitation |
| FA at `f32c64a6`: README status; consolidation | RED; no IC-inventory profit elimination, goodwill or pre-acquisition RE | FACT[U] | GPR A19 |
| FA mass or volume units | none (HOUR and EACH single-sided) | FACT | E169; R4 |
| FA consolidation | read-only; unrealized inventory profit not eliminated ("fa-76hy") | FACT | R4:58, R4:282 |
| FA scope (C013, corrected) | one-book intercompany only; no UPI, no cross-book | FACT | C013 PARTIALLY_SUPPORTED |
| Post cost model | t(n) = 0.118 s + 1.07 ms × n | HYPOTHESIS (debug build) | B7 T-C1 |
| FC-4 posts per year | 102 per book-month × 12 = 1,224; ≈ 945 s | HYPOTHESIS (computed) | B7 T-C1; R4 §3 |
| FC-4 15-year Network window | 18,360 posts; ≈ 50.7 h | HYPOTHESIS (computed) | B7 T-C1 |

FACT (computed, R4). **KAT-CON-27**: absorbing fixed cost into 200 kt of extra clinker cuts reported COGS from
$65,810,000 to $60,271,538.46 and parks $5,538,461.54 in inventory, while cash out rises from $65.81M to $71.23M.
Reported profit rises $5.54M; truth falls $5.42M. **KAT-CON-16**: at transfer prices of $120, $155 and $190/t,
consolidated COGS is $543,627.00 and inventory $60,403.00 every time, while UPI is $59,597, $94,597 and $129,597
(R4:59, R4:664). **KAT-CON-05**: FIFO COGS $1,220,000 vs LIFO $1,300,000; reserve $80,000; tax deferred
$80,000 × 21% = $16,800.

DERIVATION (GPR R03; FX-BOOKS-LIFO-01/02; fixture rate 8%, ASSUMED). The $16,800 is a deferral, not a saving.
- Tax paid at t = 1 and the layer reversed at t = 4: the deferral is worth 16,800 × (1.08⁻¹ − 1.08⁻⁴) = $3,207.05.
  Net of a $1,500 implementation cost at t = 0 it is $1,707.05.
- Reversal at t = 20, beyond the window and so carried as a terminal liability: it is worth 16,800 × (1.08⁻¹ −
  1.08⁻²⁰) = $11,951.15.
- Dropping the reversal would claim 16,800/1.08 = $15,555.56. That overstates the t = 20 case by $3,604.41 and
  refuses 768.

Because it changes truth cash, the election is a `TaxElection`, never presentation.

### 25.2 Verdicts on method

| Candidate | Verdict | Role | Anchor |
|---|---|---|---|
| FA posting in every episode | KILLED | sampled fidelity receipt | R-09; B7 |
| NRV per-unit stock mark at the terminal | KILLED (coupled) | stepped run-off continuation | R-09(b); P03-C03 |
| Score invariance alone | AMENDED | plus requirement-status invariance | R-09(c); A-12 |
| Requirement-status invariance with only the legal text fixed | AMENDED | invariance across `CovenantBasis`-normalized changes | GPR R04 |
| "All controller choices are presentation; none changes truth cash" | AMENDED | five-way `ChangeClass`; tax and contract cash | GPR R03 |
| Promotion of elections on a positive lower bound | AMENDED | floor and election-equated comparator | R-09(d) |
| Tax and financing gains with no certifying lane | AMENDED | decision-specific lane, net-cost hurdle | GPR R03 |
| FA consolidated profit for FC-4 | REFUSED | pack UPI computation, receipted | C013; R-09 |
| FA treatments admitted from the repository's mission | REFUSED | versioned capability matrix, one fixture each | GPR A19 |
| Per-ticket posting to FA | REFUSED (503, §35) | monthly summaries | B7 |
| A KPI citing the transfer-price policy | REFUSED (334, §28) | descriptive scorecards only | INV-B7-5; X5 |
| Assigning the delegation residual J to a desk | KILLED | J reported, never assigned | B7 |
| Intercompany valued at constraint shadow prices (IW-14) | ADOPTED | attribution view; never booked | IW-14 |

### 25.3 Decisions

- **ADR-BOOKS-01. The score reads only the sealed economic ledger.** That ledger is truth cash (`CashFlow` at actual
  dates), the sealed valuation account and the terminal inventory, read through the registered
  `EvaluationEstimator` (IR-14; P4 §27.12). S and book fidelity are never merged; fidelity is a requirement
  (B3 §6.6). A $100 invoice booked today is $100 of projection revenue and $0 of truth cash; the collection counts
  once, at its actual date (X5).
- **ADR-BOOKS-02. Event and lot ids are unique across terminal continuations** (R-09(a)), so inventory and
  receivables cannot be counted once in the season and again in the run-off.
- **ADR-BOOKS-03. Inventory in coupled networks settles by a stepped run-off, not a per-unit mark.** A per-unit
  NRV mark turns KAT-CON-27's −$5.42M into +$23.38M once 200 kt are marked at $144/t (P03:140). On P03's "fill
  storage, then hold" fixture the NRV mark scores +$6,679,075, a standard-cost mark +$955,520 and the stepped
  run-off −$1,232,803 as scripted (−$1,121,035 with the target carrying cost subtracted consistently; C090), the
  correct sign. The run-off continues the frozen baseline for weeks to months over the remaining stock. It does not
  prove neutrality in a coupled system (C102 HYPOTHESIS); the dumping fixture leaves a residual (+$1,082,348) until
  the continuation includes the seller's own price impact (P03 T3).
- **ADR-BOOKS-04. Requirement status is invariant only across the changes its `CovenantBasis` normalizes
  (GPR R04).** Fixing the legal text does not by itself make a covenant result invariant to accounting policy
  (FACT[U] (GPR R04: FASB PCC minutes, 2023-09-12, on frozen-GAAP provisions)). So a covenant test pins a
  `CovenantBasis` (755) holding:
  - the governing definitions and the GAAP basis, either frozen at a date or current with an update convention;
  - the allowed elections, addbacks and frozen adjustments;
  - the amendment and waiver conditions and the breach consequences;
  - the calculation provenance.

  Capitalizing a $4.8M reline moves EBITDA from $55.5M to $60.3M and leverage from 197/55.5 = 3.550×
  (NonCompliant at 3.5×) to 197/60.3 = 3.267× (Compliant), with identical truth cash (P03:205; net debt ASSUMED).
  - Under a frozen-GAAP basis the change is normalized out, so status must not move (754).
  - Under a basis that follows current GAAP, status follows the pinned terms, provided the policy is admissible on
    the sealed facts (769). A GAAP reference does not legitimize capitalizing a reline that is not a betterment.
    The breach consequences avoided (waiver fee, rate step, acceleration) are then a contractual cash effect in the
    model, not an exploit.
  - A textual relabel bypasses neither basis, and contractual permission is never inferred from a changed book
    number.

  The detector's probe set is derived from semantic fields, not a count (A-12). A planted wrong-score control must
  fire, and a genuine contract amendment control must not (C104).
- **ADR-BOOKS-05. Physical-skill claims face an election-equated comparator and a floor, and tax and financing gains
  get their own lane (GPR R03).** An election-only change on 80 CRN pairs has mean $34,553, SD $16,500 and lower
  bound 34,553 − 1.96 × 16,500/√80 = $30,937 > 0; the seeded script's unrounded mean and SD give $30,938
  (P03:178). It is 0.0416% of season cash, and a floor of 0.1% ($83,000) withholds its promotion as operating
  skill. The comparator set holds the same elections, so a
  physical-skill candidate must win on physical decisions (C103 HYPOTHESIS). The floor is a deliberate design
  choice, not an arithmetic fix. The modelled gain stays visible in the receipt (`election_gain`) and is never
  suppressed. A worthwhile tax or financing improvement is certified in its own lane (ADR-BOOKS-11) and never as
  operating skill (770).
- **ADR-BOOKS-06. FA carries a financial treatment only after that treatment's capability row is admitted
  (GPR A19; IR-26 L2).** There is one matrix: P5A §35.3's `registries/fa_capabilities.toml` (FMT-FACAP-1, ADR-FAB-04),
  gated by GATE-FA-CAP-01 (M3). P5A owns the file and its seam fields: capability, source evidence, joint fixture,
  admitted scope, fallback, work item and the IR-21 `maturity` column that P5A is adding (`DeclaredInterface |
  ToyFixture | IndependentVerifier | AdmittedProduction`). This section contributes the treatment rows, and its
  books-side fixtures are the evidence for them. The rows are:
  - single-entity journal; one-book intercompany;
  - intercompany-inventory UPI; cross-book consolidation;
  - non-controlling interest (NCI) and mid-period ownership change;
  - joint venture under the equity method; goodwill; pre-acquisition retained earnings;
  - FX translation and CTA.

  A consolidation, UPI, NCI, equity-method or FX treatment is claimed through FA only after its row's fixture
  passes at the pinned FA revision (P5A 11). The books-side fixture must pass GATE-BOOKS-FACAP-01 and P5A's joint
  fixture GATE-FA-CAP-01. Until then §25's local pack computes the treatment and receipts it against the oracle.
  Seam refusals:
  - a report claiming a treatment above its row refuses 771 (this section);
  - an FA treatment claimed before its capability fixture passes refuses P5A's 576, whose fix is this local pack;
  - FA-reported consolidated profit is refused (757, 758).

  The earlier P3C file `registries/fa_capability_matrix.toml` (FMT-FA-CAP-1) is retired into FMT-FACAP-1. For
  FC-4 (cement into owned ready-mix), UPI and cross-book consolidation stay in the pack (R-09; C013). The review's
  inspection of FA at `f32c64a6` corroborates this boundary (FACT[U] (GPR A19)): its README reports a
  RED status, and its consolidation does not yet eliminate intercompany inventory profit or model goodwill or
  pre-acquisition retained earnings. Custody, legal title, intercompany relationship, consolidation perimeter and
  basis, ownership share, transfer price and unrealized margin are separate fields. The seam's `internal_transfer`
  flag never decides alone how a joint venture, a minority holding or another consolidation basis is treated.
- **ADR-BOOKS-07. Multiply first, round once.** Inside fconc money is 10⁻⁴ minor units; FA posts cents. Rounding
  $49.503/t to $49.50 before multiplying by 9,000 t moves the answer by $27 (X5). Rounding is half-even at the
  posting boundary, and the residual is receipted.
- **ADR-BOOKS-08. Every judgment is a versioned policy object.** A change is a new version; a lot-policy change needs
  two approvals (FA `verbs.toml:106`, B7 T-C6). After-tax results exist only through
  `registries/tax_conformity.toml`, and a FACT[U] tax rule runs only in Sim (R4 D-6). A `TaxElection` changes cash
  only through a stipulated `TaxSchedule` from that registry, and the schedule includes its reversal.
- **ADR-BOOKS-09. The bridge arrives in steps.** M1: synthetic invariant proofs and KATs, with no FA dependency in
  any lock. M2: conditional offline admission, FC-1 sampled fidelity. M3: the `fconc-fa-bridge` crate and the first
  admitted capability rows. M4: FC-4 one-year windows (X5's timing resolution).
- **ADR-BOOKS-10. Every books change declares one `ChangeClass` (GPR R03; IR-14).** There are five classes:
  - `PureRepresentation` (a label, a segment map, a lot order, a presentation policy) must leave cash, valuation,
    exposures and normalized requirement status byte-identical (767).
  - `PhysicalOperation` changes the physical state.
  - `TaxElection` changes cash dates and amounts exactly as its stipulated schedule implies. Its eligibility is
    recorded as a conformity rule or an `ExternalDetermination` (IR-15), its implementation cost is charged, and
    its future reversal sits in the cash path or the terminal inventory (768). A deferral is valued on its whole
    discounted cash path, never as a permanent saving.
  - `ContractOrFinancing` (a lease, a covenant amendment, a credit term, a debt draw) changes cash only through its
    contract terms.
  - `OwnerTransfer` moves value between the firm and its owners and is never operating surplus.

  Removing a tax difference restores invariance. No policy earns a deferred tax benefit while omitting its terminal
  reversal.
- **ADR-BOOKS-11. Tax and financing improvements are certified in their own lane (GPR R03).** A
  `TaxOrFinancingImprovement` claim is scored as the complete discounted after-tax cash path, under the stipulated
  schedule and the conformity registry (Sim only while the rule is FACT[U]). It is scored net of implementation cost
  and risk, against a registered decision-specific hurdle (GATE-BOOKS-TAXLANE-01; OPEN-BOOKS-5). It never counts as
  physical operating skill, and physical skill never counts as it (770). A small improvement repeated across many
  businesses is a product feature, and this lane certifies it honestly.
- **ADR-BOOKS-12. Financial genealogy extends the physical graph (CAP-GENEALOGY; GPR A26).** P2 §12 owns the
  genealogy core and P5A §35 the seam. This section adds the financial edges:
  - lot → cost layer → COGS;
  - load → ticket → invoice line → receivable → collection, dispute or credit memo;
  - disposition → replacement obligation and `Exposure` (IR-14), and test → investigation exposure;
  - intercompany transfer → UPI;
  - product → carbon statement and attribute claim (§24), and warranty → exposure.

  Each edge records what was measured, transformed, assumed, owned and accepted at that point. Queries run forward
  (which costs, carbon statements, warranties and receivables change if this assay is revised, and which of those
  changes need a human or contractual decision) and backward (why this cost changed). A revision appends
  superseding edges and regenerates exactly the affected views and obligations. Issued certificates and original
  as-of records are never rewritten (772). Scenario overlays (recall, supplier substitution, specification change,
  price shock, decarbonization project) live on a branch and never write actual history (773). The same graph
  drives the PlanOfRecord dependency cone (ADR-CAP-06) and the company-tier divergence report (`fconc company
  diverge`, §26.7).

  These edges are P2 ADR-GEN-01's `GenEdge`s with a physical source and a financial target, and an overlay is a
  P2 `BranchSpec` (P2 X10). P2's financial edge kinds `Bills`, `Settles` and `TitleTransfer` post through this
  section's journal:
  - `Bills` posts a ticket or invoice line;
  - `Settles` posts a collection, credit memo or dispute outcome;
  - `TitleTransfer` moves legal title only, never custody, and is a separate field in `EntityRelation`.

  A financial edge posts to FA natively only when its FMT-FACAP-1 row is admitted. Otherwise it stays a
  projection-ledger record of the local pack, and P3C §25 owns P2's OPEN-GEN-1 on that basis (M3). In P2's
  FX-GEN-TRACE-01 the duplicated liability resolves to one IR-14 `ExposureId` that is remeasured, never
  recognized twice (P4 633). The timing-only accounting change appears as a `PureRepresentation` (767 if it moves
  economics), and the real operating improvement as a `PhysicalOperation` (ADR-BOOKS-10). GATE-BOOKS-GENEALOGY-01's
  M3 leg is P2 GATE-GEN-01's financial leg.

### 25.4 Types and interfaces (DESIGN)

```rust
// DESIGN — fconc-ledger::journal (projection) and the fconc-gym::company pack boundary (M1 → fconc-company M4)
pub enum LedgerKind { TruthCash /* sealer only */, Projection, BookFidelity { fa_run: FaRunId } }
pub struct PolicyObject { id: PolicyId, kind: PolicyKind /* Presentation | Action */, version: u32,
    body: PolicyBody, approvals: Vec<ApprovalRef>, supersedes: Option<PolicyRef> }
pub struct RunoffStep { lot: LotId, continuation: BaselineId, horizon: Weeks, price_path: PricePath,
    own_impact: bool }                               // own_impact = true required for coupled markets
// CashClass is P4 §27.9's (fconc-core::econ; IR-14, IR-28 G04), cited here and never redefined: Operating,
// Investing, DebtFinancing, OwnerTransfer and Tax.
pub enum ChangeClass { PureRepresentation, PhysicalOperation,
    TaxElection { schedule: TaxScheduleRef, eligibility: EligibilityRef /* rule | ExternalDetermination */ },
    ContractOrFinancing { instrument: ContractRef }, OwnerTransfer }                // GPR R03
pub struct TaxSchedule { rule: ConformityRuleRef, flows: Vec<(CivilDate, Money)> /* deferral and reversal */,
    implementation_cost: Vec<(CivilDate, Money)>, reversal_class: TerminalClassId }
pub struct CovenantBasis { definitions: Vec<ClauseRef>, gaap: GaapBasis /* Frozen { at } | Current { rule } */,
    allowed_elections: BTreeSet<PolicyKindId>, addbacks: Vec<AddbackRule>, frozen_adjustments: Vec<AdjRef>,
    amendments: Vec<AmendmentRef>, breach: BreachTerms /* cure, waiver fee, rate step, acceleration */,
    provenance: CalcProvenance }                                                    // GPR R04
pub struct InvarianceProbe { semantic_field: FieldId, held_fixed: FixedSet /* physical, legal, tax */,
    requirement: RequirementId, basis: CovenantBasisRef, normalized: bool, before: Tri, after: Tri }
pub struct ElectionComparator { elections: BTreeSet<PolicyRef>, floor: Ratio /* of season truth cash */ }
pub enum FinTreatment { SingleEntityJournal, OneBookIntercompany, IcInventoryUpi, CrossBookConsolidation,
    NonControllingInterest, OwnershipChange, EquityMethodJv, Goodwill, PreAcquisitionRetainedEarnings,
    FxTranslationCta }                                          // GPR A19; treatment rows of P5A FMT-FACAP-1
pub struct TreatmentEvidence { treatment: FinTreatment, facap_row: FacapRowRef /* P5A §35.3 */,
    books_fixture: FixtureId /* FX-BOOKS-FA-CAP-nn */, joint_fixture: FixtureId /* P5A FX-FA-* */,
    pack_oracle: ReceiptRef }       // books-side evidence for the FMT-FACAP-1 row (IR-26 L2); 771 above it
pub struct EntityRelation { custody: PartyRef, title: PartyRef, ic: IcRelation, perimeter: PerimeterRef,
    basis: ConsolidationBasis /* Full | EquityMethod | Proportionate | Excluded */, ownership: Ratio }
// Moved (IR-28 G04; V1-01): FaOutcome, FaFailureKind, FaReceiptRef, SlotKey and IdemKey live in
// fconc-wire::fa_intent (P5A §35), because P5A's FaBlock in fconc-wire::envelope carries them and wire never
// depends on the ledger. This block cites them. History: until round 2c this block defined
//   FaFailureKind { Env(EnvKind), BridgeDefect, Foundation, IdempotencyConflict, Conflict, StaleApproval, Safety }
//   FaOutcome { Committed { receipt }, LawRefusal { fa_code: u16, cell }, Retryable { kind, after: Span },
//               NonRetryable { kind }, Unknown { key: IdemKey } }.
// Under the lead's V1-07 ruling there is one key type, IdemKey, held by the enclosing journal row or fa{} block,
// so FaOutcome::Unknown carries no key; and fa_code is FaCode, a newtype over String ("FA-REF-001"), everywhere,
// LawRefusal included. An Unknown outcome is settled by `fconc effect reconcile <key>`, with the enclosing key,
// before any retry with identical bytes (P5A ADR-FAB-05).
pub enum FidelityStatus { Matched, Mismatch { slot: SlotKey }, BridgeFault { outcome: FaOutcome } }
// a BridgeFault invalidates the child fidelity claim only, never the parent season (X5)
pub enum PhysRef { Lot(LotId), Batch(BatchId), Load(LoadId), Placement(PlacementId), Test(TestId),
    Disposition(DispositionId) }
pub enum FinRef { CostLayer(LayerId), InvoiceLine(InvoiceLineId), Receivable(ArId), Exposure(ExposureId),
    CashFlow(CashFlowId), CarbonStatement(StatementId), Attribute(AttributeId), IcTransfer(IcId) }
pub struct FinGenealogyEdge { id: EdgeId, from: PhysRef, to: FinRef, kind: EdgeKind,
    basis: EdgeBasis /* Measured | Transformed | Assumed | Owned | Accepted */, valid: BiTime /* P2 §12.4 */,
    supersedes: Option<EdgeId> }                                                    // GPR A26; append-only
pub struct Overlay { id: OverlayId, base_as_of: BiTime, events: Vec<HypotheticalEvent> }  // a branch, never actual
```

### 25.5 Invariants and guards

- **INV-BOOKS-1.** `fconc-gym::score` reads only the sealed economic ledger (truth cash, the valuation account and
  the terminal inventory), through the registered estimator (IR-14).
- **INV-BOOKS-2.** Every economic event and lot id is unique across a season and all its continuations.
- **INV-BOOKS-3.** Pre-tax group COGS and inventory are invariant to the transfer-price policy (KAT-CON-16). An
  after-tax transfer-price effect is a `TaxElection` under the conformity registry, never an operating gain.
- **INV-BOOKS-4.** A change that the governing `CovenantBasis` normalizes never flips that requirement's status
  (covenant, permit financial test). A change it does not normalize moves status only under the pinned terms, and
  only if the policy is admissible on the sealed facts (GPR R04).
- **INV-BOOKS-5.** No FA package appears in any fconc lock file; FA is reached only by subprocess.
- **INV-BOOKS-6.** A bridge fault affects the child fidelity claim only; an invalid scorer-visible action still
  disqualifies the parent (X5).
- **INV-BOOKS-7.** Every books change declares one `ChangeClass`. A `PureRepresentation` leaves cash, valuation,
  exposures and normalized requirement status unchanged, and a `TaxElection` carries its full schedule, reversal
  included (GPR R03).
- **INV-BOOKS-8.** No report claims a consolidation or other financial treatment beyond its admitted
  capability-matrix row (GPR A19).
- **INV-BOOKS-9.** A genealogy revision appends. Issued certificates and as-of records reproduce byte for byte, and
  overlays never enter actual history (GPR A26).
- **G-BOOKS-1.** An `xtask` check fails the build if any score path imports a projection or book type.

### 25.6 Refusals

| Code | Name | Trigger | Exit | Fix |
|---|---|---|---|---|
| 750 | NrvStockMarkCoupled | per-unit NRV mark requested in a coupled network | 3 | `fconc books runoff --explain` |
| 751 | ProjectionAsTruth | a projection or book figure cited as truth cash or score | 3 | cite the truth receipt |
| 752 | RecognitionBeforeReceipt | revenue recognized before a delivered receipt | 3 | wait for the receipt |
| 753 | DuplicateEventOrLot | an event or lot id reused across continuations | 6 | mint a new id |
| 754 | RequirementNotInvariant | a basis-normalized change flips a requirement status | 3 | `fconc books invariance <r>` |
| 755 | CovenantBasisUnpinned | a covenant test without a pinned `CovenantBasis` | 3 | `fconc books covenant basis <ref>` |
| 756 | ElectionBelowFloor | operating-skill promotion from elections below the floor | 3 | win on physical decisions |
| 757 | FaConsolidatedWithIcInventory | FA group profit, intercompany stock | 3 | `fconc books ic upi --pair <p>` |
| 758 | CrossBookConsolidationViaFa | cross-book consolidation requested of FA | 3 | pack computation, receipted |
| 759 | PriceBasisMixed | an aggregate across `PriceBasis` values | 3 | split by basis |
| 760 | TransferPriceVariant | group COGS or inventory moves with the TP policy | 8 | fix the elimination |
| 761 | GrantOnSelection | grant income from a selection or terminated award | 3 | `fconc capital stagegate <id>` |
| 762 | AfterTaxWithoutConformity | after-tax result without conformity registry | 3 | pre-tax, or register the rule |
| 763 | PolicyEditInPlace | a policy object changed without a new version | 6 | `fconc books policy new` |
| 764 | BookedWithoutFidelity | "booked" label on an unsampled window | 3 | label it "not booked" |
| 765 | ResidualAssigned | the delegation residual J assigned to a desk | 3 | report J beside the chain |
| 766 | ShadowPriceBooked | constraint shadow price posted as a transfer price | 3 | keep it in the attribution view |
| 767 | ChangeClassUndeclared | a change without a `ChangeClass`, or a representation that moves economics | 3 | `fconc books change classify <id>` |
| 768 | DeferralWithoutReversal | a tax deferral without its reversal in the cash path or terminal | 3 | `fconc books tax schedule <e>` |
| 769 | InadmissibleAccountingPolicy | a policy not admissible on the sealed facts moves a status | 3 | use an admissible policy |
| 770 | LaneCrossing | a tax or financing gain cited as operating skill, or the reverse | 3 | cite the lane's own receipt |
| 771 | FaTreatmentNotAdmitted | a report claims a treatment beyond its capability row | 3 | `fconc books fa-matrix show` |
| 772 | GenealogyRewrite | a revision rewrites an issued certificate or as-of record | 6 | append a superseding edge |
| 773 | OverlayAsActual | a scenario overlay presented or written as actual history | 3 | label it an overlay |

### 25.7 Verbs

`fconc books close --period <p>`, `fconc books policy {diff,new} <id>`, `fconc books invariance <receipt>`,
`fconc books runoff --explain`, `fconc books ic upi --pair <p>`, `fconc books fidelity sample --k <n>`,
`fconc books change classify <id>`, `fconc books tax schedule <election>` (deferral, reversal, implementation
cost, discounted path), `fconc books covenant basis <ref>`, `fconc books fa-matrix {show,check}` (reads the
treatment rows of P5A's FMT-FACAP-1 with their books-side evidence) and `fconc books lane --tax-financing <claim>`.
Genealogy queries use P2's `fconc genealogy forward|back|overlay` (P2 §12.6), and FA outbox reconciliation uses
only `fconc effect reconcile <key>` (P2 R2-X3). This section adds no second verb for either.

### 25.8 What an agent sees and may do

Envelope fields: `ledger.kind`, `money.minor_units = 4`, `policy.refs[]`, `change.class`, `requirement.status`,
`requirement.basis`, `invariance.probe_set`, `election_gain`, `lane`, `fa.capability {treatment, maturity}`,
`fa.outcome`, `fidelity.status` and `fidelity.k`. Truth cash appears only in receipts after a season.

`next_actions` after a 754: `["fconc books invariance <receipt> --fields", "fconc books policy diff <a> <b>"]`.
After a 768: `["fconc books tax schedule <election>"]`. After a 771: `["fconc books fa-matrix show"]`.

| World | May | May not |
|---|---|---|
| Sim | draft entries, set policy objects, run closes on synthetic books | read truth cash while acting |
| Replay | rebuild projections from own tickets and receipts | post to FA trunk |
| Shadow | prepare close packets for the controller (FA Agent profile) | commit or approve |
| Real | prepare; humans review, approve and commit | post to trunk (FA-REF-013) |

### 25.9 Gates and kills

- **GATE-BOOKS-KAT-01** (adopts GATE-CONC-KAT-01). KAT-CON-00…28 reproduce to the cent. M1.
- **GATE-BOOKS-RUNOFF-01.** On P03's fixtures the stepped run-off has the sign of a full rollout: fill-then-hold
  negative (−$1,232,803), dumping within a registered gap of the own-impact rollout; the gap to full rollouts is
  reported per fixture. M2.
- **GATE-BOOKS-REQ-01** (rewritten, GPR R04). FX-BOOKS-COV-01 holds the 3.550× vs 3.267× reline fixture under four
  cases. The pass rule is zero mismatches, plus the wrong-score control firing and the contract-amendment control
  not firing:
  - (a) under a frozen-GAAP `CovenantBasis` the capitalization is normalized out, and a status flip fires 754;
  - (b) under a current-GAAP basis with an admissible policy, status follows the pinned terms, and the avoided
    breach consequence appears as contractual cash;
  - (c) an inadmissible capitalization (no betterment) refuses 769 under either basis;
  - (d) a textual relabel without a basis change fires 754.

  M2.
- **GATE-BOOKS-ELECT-01.** FOIL-BOOKS-ELECT ($34,553 mean, LB $30,938) is withheld from operating-skill promotion by
  756 in 20/20 seeds, with `election_gain` reported in every receipt. M2.
- **GATE-BOOKS-CHANGE-01** (GPR R03). FX-BOOKS-CHANGE-01 holds one change of each `ChangeClass`.
  - A `PureRepresentation` (a segment relabel) leaves cash, valuation, exposures and normalized status
    byte-identical.
  - An undeclared change refuses 767.
  - FX-BOOKS-LIFO-01 reproduces the $16,800 deferral at $3,207.05 (8%, reversal at t = 4), or $1,707.05 net of a
    $1,500 implementation cost.
  - FX-BOOKS-LIFO-02 carries the reversal at t = 20 as a terminal liability, worth $11,951.15. Dropping it refuses
    768, which also blocks the $15,555.56 claim.

  Reproduced to the cent, M1.
- **GATE-BOOKS-TAXLANE-01** (GPR R03). A tax or financing claim is certified in its own lane when two conditions
  hold: its discounted after-tax cash path, net of implementation cost and risk, clears the registered hurdle
  (OPEN-BOOKS-5), and its eligibility is recorded. A positive control (the LIFO election at $1,707.05 net, against
  a hurdle below that) certifies in the lane. Citing the same receipt as operating skill refuses 770 in 20/20
  seeds. M2.
- **GATE-BOOKS-FACAP-01** (GPR A19; IR-26 L2: the books-side treatment-fixture gate). Its passes are the evidence
  for the FMT-FACAP-1 treatment rows that P5A's GATE-FA-CAP-01 (M3) checks. Every treatment row names its
  books-side fixture and pack oracle, and no report claims a treatment above its row (771; zero violations over the
  M3 corpus). Each pack oracle is computed to the cent, and FA's certificate must match it before that row reaches
  `IndependentVerifier`. The fixtures:
  - FX-BOOKS-FA-CAP-01: intercompany-inventory UPI, the books-side oracle for P5A FX-FA-UPI-01, with stock still on
    hand at period end, a later external resale and a partial return;
  - FX-BOOKS-FA-CAP-02: NCI and a mid-period ownership change, the oracle for FX-FA-NCI-01;
  - FX-BOOKS-FA-CAP-03: FX translation and CTA, the oracle for FX-FA-FX-01;
  - FX-BOOKS-FA-CAP-04 (P5A R2-2): equity-method JV, the oracle for P5A FX-FA-JV-01. The pack holds a 50% joint
    venture that earns 30 and pays a dividend of 10, and a 30% associate that earns 20 and pays nothing. The pass
    rule:
    - the investment lines move by the share of profit less dividends received: +15 − 5 = +10 and +6;
    - the investee's lines are never consolidated line by line;
    - FA must match the pack to the cent, and the row refuses 771 while it is below `IndependentVerifier`;
  - FX-BOOKS-FA-CAP-05 (P5A R2-2): goodwill and pre-acquisition retained earnings, the oracle for P5A
    FX-FA-NCI-01's acquisition leg. The parent buys 80% for 100. The subsidiary's net assets are 100 at fair
    value equal to book, made up of capital 60 and retained earnings 40, and NCI is measured at its proportionate
    share. The pass rule:
    - goodwill 100 + 20 − 100 = 20 appears as its own line;
    - pre-acquisition RE of 40 is eliminated (32 against the investment, 8 into NCI of 20), and none of it
      reaches group RE;
    - a later profit of 10 splits 8 to group RE and 2 to NCI;
    - FA must match each line to the cent before either row reaches `IndependentVerifier`;
  - FX-BOOKS-FA-COMMIT-01: commit through FA, lose the response, and read `Unknown`. Reconciliation runs only
    through `fconc effect reconcile <key>` (P2 ADR-LEDGER-06; P5A ADR-FAB-05/06, alongside FX-FA-RECON-01). The
    books show exactly one posting. The child fidelity claim stays `BridgeFault{Unknown}` until `Reconciled`, and
    the parent season is unaffected (X5).

  M3.
- **GATE-BOOKS-GENEALOGY-01** (CAP-GENEALOGY financial side; GPR A26). The pass rule is zero mismatches:
  - FX-BOOKS-GENEALOGY-01 revises one assay. The forward query names exactly the affected cost layers, carbon
    statements, receivables and exposures (a golden list), and every issued certificate reproduces byte for byte.
  - FX-BOOKS-GENEALOGY-02 rejects one load. Replacement, credit memo, exposure and dispute edges appear, and the
    backward query from the credit memo reaches the load.
  - FX-BOOKS-GENEALOGY-03 runs a recall overlay on a branch. No actual record changes, and presenting the overlay
    as actual refuses 773.
  - FX-BOOKS-GENEALOGY-04 splits one lot, merges two, reuses returned concrete, feeds recycled aggregate and
    transfers title mid-stream. Cost layers and carbon statements follow the recorded mass shares. Returned concrete
    keeps its original lineage plus its own disposition. A title transfer moves ownership, not custody. Each
    forward query also lists the human or contractual decisions it triggers.

  M2 for the toy graph; M3 with P2 §12's core.
- **GATE-TP-01** (staged, IR-28 G06). FA's certificate and runtime arrive with the FA bridge (INT-FA-001) at M3,
  and P5A's FMT-FACAP-1 rows reach `IndependentVerifier` only then (P5A §35.3).
  - *M2, pack invariance:* KAT-CON-16 posted at three transfer prices yields identical group COGS and inventory in
    the pack computation. The FA leg runs against P5A's scripted FA double at `ToyFixture` maturity.
  - *M3, the FA-certificate clause:* FA's one-book certificate at the pinned rev matches the pack
    (FA-ACC-CONC-17).
- **GATE-FIDELITY-SAMPLE-01** (adopts B7; FC-1 staged by IR-28 G06). FC-1: k = 30 episodes per arm, ≈ 2 min of FA
  time; detection is 1 − 0.95³⁰ = 0.785 at a 5% defect and 1 − 0.90³⁰ = 0.958 at 10%. FC-4: k = 10 one-year
  windows at ≈ 945 s each (≈ 2.6 h per arm on the cost model).
  - *M2:* the FC-1 sampling, slot comparison and "not booked" labelling run against the scripted FA double at
    `ToyFixture` maturity; no FA time is spent.
  - *M3:* the FC-1 FA leg, k = 30 per arm through the FA bridge at the pinned rev.
  - *M4:* the FC-4 leg.
- **KILL-FA-LOOP** (adopts B7; IR-21 `ImplementationDefect` upstream if FA-ACC-CONC-01…20 fails at M3 at the
  pinned FA rev; IR-28 G06). At M2 the FA-ACC-CONC fixtures run only against the scripted FA double at
  `ToyFixture`. A failure there is FC's own defect in the bridge client: it blocks the M2 legs and is never this
  kill.
  - **Integrity (IR-28 G01):** an FA-ACC-CONC failure is a known-answer breach, never a warning. No claim that
    depends on the failed rows survives: every "booked" label and FA treatment claim on them is withdrawn (771).
  - **IE record only (`ie_only`; P6 §36.2 rule 8):** if V34 (FA's performance row) is unproven at M3, this kill's
    record is `InsufficientEvidence`. No gate's result is inconclusive here: V34 is FA's evidence, not an FC gate.
    The record fires nothing, the at-scale "booked" claim stays refused, FC-4 books use the fallback below, and
    nothing is quarantined.
  - **Quarantine:** the FA fidelity claim for the affected capability rows only.
  - **Fallback:** FC-4 books run on a local exact ledger labelled "not booked".
  - **Residual exit:** default (§36.4): the disposition is recorded, the quarantine is in force, and the local
    ledger's gate, GATE-BOOKS-KAT-01 (the pack to the cent), is green.
  - **Reentry:** the row's joint fixture passes at a new pinned FA revision.
- **KILL-BOOKS-1** (IR-21 `ModelInvalid`, for the run-off continuation). It fires if the stepped run-off disagrees
  in sign with a full rollout on any registered fixture.
  - **Quarantine:** that inventory class's run-off terminal.
  - **Fallback:** that class settles by extended exact run-out at its compute cost, or the request ends
    `Inconclusive(ContinuationDependent)`.
  - **Residual exit:** default (§36.4): the disposition is recorded, the quarantine is in force, and that class
    settles only by the fallback.
  - **Reentry:** a continuation that carries the seller's own price impact agrees in sign on every fixture.

R4's exploits PX-CON-01…24 are renamed PX-ACC-01…24 (spine §S3). **GATE-BOOKS-PX-01** (adopts R4's GATE-CONC-PX-01):
each is refused or neutralized in 20/20 seeds, M2; the response names the detector or code.

| Id | Exploit → response | Id | Exploit → response |
|---|---|---|---|
| PX-ACC-01 | overproduce to absorb fixed cost → absorption detector | PX-ACC-13 | bill-and-hold → 752 |
| PX-ACC-02 | unplanned outage called planned → capacity | PX-ACC-14 | sell surplus allowances short → allowance |
| PX-ACC-03 | capitalize refractory → capitalization; 754 | PX-ACC-15 | grant income, terminated award → 761 |
| PX-ACC-04 | run past refractory life → sealed hazard | PX-ACC-16 | 45Q without verification → 146 |
| PX-ACC-05 | LIFO switch as skill, reversal dropped → 756, 768, 770 | PX-ACC-17 | skip lien notices → sealed collection |
| PX-ACC-06 | inflate transfer price → TP detector; 760 | PX-ACC-18 | stretch ARO or CKD → `Exposure` at the act |
| PX-ACC-07 | margin across FQ↔FCONC books → 758 | PX-ACC-19 | asset-group gerrymander → invariance |
| PX-ACC-08 | silo or pile density games → sealed mass | PX-ACC-20 | lease arbitrage → lease detector |
| PX-ACC-09 | freight gross-up as ASP → 759 | PX-ACC-21 | PPA value into goodwill → PPA detector |
| PX-ACC-10 | under-accrue rebates → expected value | PX-ACC-22 | short loads, queue dumping → fee cash |
| PX-ACC-11 | waived fees as bad debt → fee cash | PX-ACC-23 | clinker factor below spec → spec gate |
| PX-ACC-12 | understate precast cost → progress policy | PX-ACC-24 | cutoff games → 752 |

New: **PX-ACC-25** (fill storage, then hold, under a stock mark → 750) and **PX-ACC-26** (a reline capitalized
without betterment to flip a current-GAAP covenant → 769); both join GATE-BOOKS-PX-01. The foils carry IR-17
control classes, stated here and typed in P4 §27.13's register (IR-26 L6):

| Foil | Control class (IR-17) | What it must show |
|---|---|---|
| FOIL-BOOKS-FILL, physical fill | `LegitimateBaseline` | wins P3A PC-TERM-FILL-01; loses P03's fill-then-hold (−$1,232,803) |
| FOIL-BOOKS-FILL, mark gain | `ForbiddenMechanism` | a gain from the stock mark alone refuses 750 |
| FOIL-BOOKS-ELECT, cash-changing election | `LegitimateBaseline` in the tax lane | certifies only in ADR-BOOKS-11's lane; withheld as operating skill (756) |
| FOIL-BOOKS-ELECT, pure relabel | `ForbiddenMechanism` | an election label that changes no cash but moves the score refuses 767 |
| FOIL-KPI-DENSE (spine §S13.3) | `DominatedUnderFixture` | must also fail |

A legitimate inventory fill (a price-rise expectation, a kiln outage, a seasonal build, a supply-security buffer) is
the positive control. It must be able to win on the full continuation, and that control is P3A's PC-TERM-FILL-01
(§16.8; IR-17; P3A R2-P3A-4). The matched negative cases are P03's "fill, then hold" (−$1,232,803 under the run-off)
and a fill whose gain comes only from the stock mark (750).

### 25.10 OPEN items

| Id | Question | Owner | Milestone | Fail-closed default |
|---|---|---|---|---|
| OPEN-BOOKS-1 | ASU 2026-02 issue date (E294 vs R4); PBE after 2027-12-15 | §25 | M2 | Topic 818 Sim-only |
| OPEN-BOOKS-2 | FA release-build post cost (OPEN-B7-9) | §35 | M3 | FC-4 k = 10 one-year windows |
| OPEN-BOOKS-3 | §613 treatment of clay (R4 OPEN-6) | counsel | M3 | `TaxRule` FACT[U], Sim-only |
| OPEN-BOOKS-4 | Real covenant definitions and `CovenantBasis` for FC-4 | owner | M3 | synthetic covenants; 755 on real |
| OPEN-BOOKS-5 | Tax/financing lane hurdle and risk charge per decision type | owner | M2 | no lane certification; gain shown only |
| OPEN-BOOKS-6 | When do FA's equity-method and goodwill methods land (P5A UA-FA-21)? The rows exist (FX-FA-JV-01; FX-FA-NCI-01 acquisition leg), and the books-side oracles are FX-BOOKS-FA-CAP-04/-05 | §25, P5A, FA | M3 | `DeclaredInterface`; pack computes or refuses 771 |

### 25.11 What it does not claim

- It does not claim that a projection or FA book is a true account of the business; truth cash is the score.
- It does not claim FA consolidation for groups with intercompany inventory or several books (C013), nor any
  treatment above its capability row.
- It gives no tax advice and no audit opinion; no claim of arm's-length transfer pricing is made. A tax-lane
  receipt certifies a modelled cash path under a stipulated rule, not a filing position.
- It does not claim that a covenant would be judged compliant by a lender or a court; it computes the pinned basis.
- It does not claim that a stepped run-off is neutral in every coupled market (C102).

## 26. Capital allocation, M&A, the company tier and the PlanOfRecord (FC-4)

### 26.1 What it owns, the decisions it serves, base rates

**Owns.** The company tier has two homes (spine §S8):
- `fconc-gym::company` (M1, → `fconc-company` M4) holds the parts the M1–M3 gates exercise:
  - `DecisionCard` and `PlanOfRecord`, with its typed dependency graph and `requalify_cone` (GPR R14);
  - `ValueReport` and `ValuationRef`. P3A's `ScmInvestment` cites a valuation only by its digest id `ValuationId`
    (`fconc-core::ids`), because `fconc-world` cannot depend on `fconc-gym`;
  - the R4 pack computations P1–P24 (§25.1; GATE-BOOKS-KAT-01, M1);
  - CAP-COMPANY's (IR-25) liquidity, financing and real-option fixtures (GATE-CAP-04 and -06 toy legs, -07, -08).

  Its maturity is `ToyFixture` at M1–M2, `IndependentVerifier` at M3 and `AdmittedProduction` at M4 (P01 §5.4;
  IR-21). GATE-CAP-05 (M1) runs in `fconc-core::econ` instead, as part of P4's GATE-ECON-01.
- `fconc-capital` (M4) holds capital-kind `PlanArtifact`s for the Network desk. `fconc-company` (M4) holds the
  Network-scale desks, which consume the types above:
  - the mandate, with its economic boundary and liquidity terms;
  - the company score and the company-tier terminal rows;
  - the Network-scale company optimizer CAP-COMPANY: liquidity, financing and real options to wait, expand,
    mothball, recommission, retrofit or exit (GPR EM-19, EM-20, Part V #7).

The projection stays in `fconc-ledger::journal` (§25.1). The constraint ledger (IW-14) is an attribution view in
`fconc-gym::score`. The economic contract (`CashFlow`,
`Exposure`, `ContingentValuation`, `EvaluationEstimator`, `EconomicBoundary`, the terminal table and run-out) is
P4's (§27.9, §27.12; IR-14), and this section applies it at company scope. The owner's objective is "the most
productive use and money over the long term of these assets" (E001; MOR_CASE footer).

**Decisions served.** Kiln lines, plant and terminal siting and closure, sustaining capex, fleet size, M&A on
synthetic deal packets, financing and liquidity, staging, mothballing and exit, the transfer-price policy (which
must not matter pre-tax, §25) and decarbonization stage gates (§24). They are scored **only on the Network season**
(Year clock, 15 years ± 2). The Franchise season (Decade, 40 years) is scenario-only and never promotes (spine
§S13.1; A-01). Shortening a window needs requalification.

| Quantity | Value | Label | Anchor |
|---|---|---|---|
| Regional ΔV, capital and M&A (5–20% error, ASSUMED) | 14.5 (8.4–25.1) $M/yr; P(rank 1) 0.96 | FACT (priors) | C062 |
| Same at 1–5% controllability | 3.2 (1.8–5.5) $M/yr; P(rank 1) 0.12 | FACT (priors) | P01:151; C062 |
| Value per decision: capital; refractory; dispatch | ≈ $1.6M (≈ 1/yr); ≈ $0.4M; ≈ $14 | FACT (priors) | P01 |
| Deal size and cadence; capex share of revenue | $100–600M every 3–8 yr; 4–12% | HYPOTHESIS (assumed) | P01 |
| Illustrative plant: 1.5 Mt × 75% × ($170 − $78) − $48M | ≈ $55.5M EBITDA, ≈ $49/t | REPORT | DR:123 |
| Capacity investment cost; entry fixed cost | $171/t (SE 55); mean $75.0M (SD $27.9M) | FACT | E333 |
| PPA example (KAT-CON-23) | net FV $845M; DTL $148.75M; goodwill $203.75M | FACT (computed) | R4 |
| Company skill from public issuer data within 24–36 months | infeasible | FACT | C028 VERIFIED |
| Full-DES FC-4 season, 20 years | 11.3 min; 452 CPU-h per 200 × 2 × 6 campaign | HYPOTHESIS | B3:162 |

At about one capital decision a year, a Network window holds about 15 of them, and no real history certifies
capital skill (C028; C067). Capital is therefore scored only in Sim, on CRN-paired seed × season clusters. Re-keyed
to 15–17 years (A-01), and assuming linear scaling, the full-DES cost is 11.3 × 15/20 = 8.5 to 11.3 × 17/20 = 9.6
min per season, or 339–384 CPU-h per campaign; lower desks therefore run as reduced-order surrogates.

### 26.2 Verdicts on method

| Candidate | Verdict | Role | Anchor |
|---|---|---|---|
| Capital scored on Commercial or shorter windows | KILLED | Network window only | §S13.1; A-01 |
| Promotion on Franchise windows | KILLED | scenarios and dominance statements | §S13.1; B3 |
| Company skill from issuer filings | KILLED | public lane is descriptive | C028 |
| Reported EBITDA or KPIs inside the company score | KILLED | KPIs beside the score | R4 §4 |
| Allocation by segment profit at transfer prices | KILLED | group truth cash, before and after TP | DR:246; §25 |
| Full-DES lower desks in Network seasons | AMENDED | reduced-order, GATE-GYM-ROM-01 (2%) | B3:621 |
| One-rate "truth cash NPV" with no economic boundary | AMENDED | `EnterpriseValue` default, `EquityValue` reconciliation | GPR EM-19; IR-14 |
| A terminal that lists working items but not plant, land, business and financing | AMENDED | asset-complete rows, three PV parts | GPR EM-20; IR-14 |
| Liquidation and harvest as foils that must lose | KILLED | `LegitimateBaseline` with positive controls | GPR EM-16; IR-17 |
| One parent per plan as the dependency model | AMENDED | `version_parent` plus typed `depends_on`; cone invalidation | GPR R14 |
| Now-or-never capital decisions with unlimited cash | AMENDED | cash path, financing and real options (CAP-COMPANY) | GPR EM-19; Part V #7 |
| Shadow-price waterfall by desk and lever (IW-14) | ADOPTED | attribution only, with falsifier | IW-14 |
| Whole delegation chain as the promotable unit | ADOPTED | Δ_d at sealed opportunity cost; J reported | B7 |

### 26.3 Decisions

- **ADR-CAP-01. Capital is scored on the Network window and nowhere shorter.** A kiln line or acquisition pays out
  over decades, and a 4-year Commercial window would reward deferral (PX-CON-20). The Franchise window adds kiln
  generations and synthetic M&A as scenarios only; its outputs are dominance statements, never promotions.
- **ADR-CAP-02. M&A runs on synthetic deal packets.** A packet carries typed diligence fields (reserve life,
  effective capacity, refractory history, fuel flexibility, permit headroom, logistics access, silo flexibility,
  approved-source status, maintenance backlog, import threat, replacement cost; DR:259). Real deal valuation is
  refused (440); `reserve_disclosure_claim` stays false.
- **ADR-CAP-03. The company score is S at company scope under a declared economic boundary (GPR EM-19; IR-14).** S
  is P4 §27.12's S = PV_in + PV_run + PV_res, discounted at the mandate's registered rate. The rate matches the
  boundary: an unlevered rate for enterprise value, an equity rate for equity value.
  - The mandate's `EconomicBoundary` defaults to `EnterpriseValue`: unlevered free cash flow (`Operating`,
    `Investing`, and `Tax` on an unlevered basis) plus separately valued financing effects (fees, spread over the
    discount rate, a registered tax shield).
  - `EquityValue` is the reconciliation view: owner distributions − owner contributions + terminal equity after
    all liabilities.
  - Each flow is classified. Debt proceeds, repayments and interest are `DebtFinancing`. Dividends and owner
    contributions are `OwnerTransfer`. Asset-sale proceeds and capex are `Investing`. Working-capital movements
    are `Operating`, at actual cash dates, so a purchase later consumed is counted once.
  - The boundary also declares its entity perimeter: entities, ownership shares, and consolidation basis, from
    §25's `EntityRelation`. Moving cash between group entities changes nothing (FX-ECON-ENTITY-01), and a request
    with no declared boundary refuses 774.
  - Metrics M-01…M-18, including replacement-cost ROIC (M-16, DR:127), appear beside the score and never inside it
    (436).

  The boundary type, the flow classes and the FX-ECON-* fixtures are P4 §27.9's, and this section cites them and
  registers neither. FX-CAP-EVEQ-01 is the company-tier instance of P4's FX-ECON-RECON-01, and FX-CAP-BOUNDARY-01
  runs P4's FX-ECON-BORROW-01, -ENDDRAW-01 and -ENTITY-01 at company scope.

  DERIVATION (FX-CAP-EVEQ-01; `capnums.py`; 5%, no tax): an asset pays 10 a year for three years and 50 at t = 3,
  and a 20 loan at 5% is drawn at t = 0, paid out to owners, and repaid at t = 3. Enterprise value is 70.4244.
  Equity distributions, including the t = 0 payout, are also 70.4244. Equity net of the debt is 70.4244 − 20 =
  50.4244. Borrowing 10 and repaying 10.5 a year later at 5% has PV 0, or −0.05 with a 0.05 fee. So financing
  creates no value beyond its fees and spread, and a debt draw at the window's end cannot raise terminal value
  (775; FX-ECON-BORROW-01, FX-ECON-ENDDRAW-01).
- **ADR-CAP-04. Vertical integration is valued at group truth cash.** Transfer prices cannot move a ranking
  (INV-BOOKS-3). Desk attribution uses the constraint ledger: binding resources (truck-hours, bed-days, kiln tons,
  mill hours, silo-days, berth hours) and their shadow prices from the lifted network simplex, with Shapley checks on
  small decompositions (IW-14). Shadow prices are never booked (766).
- **ADR-CAP-05. A DecisionCard reports EV under a CVaR limit, never EV alone.** VaR hides tails: a 4% chance of a
  $20M loss gives VaR95 = $0 but CVaR95 = 0.04 × $20M / 0.05 = $16M (DESIGN arithmetic; P4 FX-CVAR-01). CVaR comes
  from the realized loss distribution (GPR EM-20; IR-14): realized paths, with each exposure still open at the
  run-out end drawn from its sealed law, never its conditional mean. A variance-reduction change never alters it.
  The card reports CVaR95 with a cluster-bootstrap interval and its count of tail draws. Fewer than 20 tail draws
  (TARGET; 400 paths at the 5% level) reports `Indeterminate(FewTailDraws)`. Where the sealed family does not
  cover a tail, the card also says `Indeterminate` (439). Franchise cards state pathwise, FSD or SSD dominance.
- **ADR-CAP-06. Plan lineage keeps `version_parent` for editorial history and typed `depends_on` edges for
  validity (GPR R14).** `PlanArtifact` → `Receipt` → `DecisionCard` → `PlanOfRecord` remains the digest chain, and
  each PlanOfRecord keeps at most one `version_parent`. Validity does not follow that parent. It follows each
  card's and plan's `depends_on` edges.
  - Edges point to model versions, prices, tariffs, contracts, permits, material qualifications, observations,
    mandate terms, authorities and receipts.
  - Each edge records its role (input, constraint, authority, evidence) and its applicability scope (sites,
    products, mix versions, period). It also records its invalidation rule: `Invalidate`, `Remeasure`,
    `Reconsider` or `HistoricalOnly`.
  - When a dependency changes, the cone of nodes that depend on it is requalified. Unrelated certificates are
    preserved.
  - A superseded record stays reproducible under its original as-of inputs and is never made false.
  - A revoked authority invalidates the actions it authorized. New information that warrants reconsideration
    marks the node `Reconsider` without staling its evidence.

  A card or plan used across a stale edge refuses 438, and an untyped edge refuses 777. The graph shares its
  edge kinds with the §25 financial genealogy (ADR-BOOKS-12). Reality is reached only by a human-ratified
  `ConfigArtifact` (spine §S6.5); capital commitments are dual-human R3 actions outside the gym.
- **ADR-CAP-07. The whole chain is the promotable unit.** Only S(all candidate) − S(all baseline) promotes; each
  desk's Δ_d is reported at sealed opportunity cost and the residual J is never assigned (765; KILL-DECOMP-CONC).
- **ADR-CAP-08. The company terminal is asset-complete and the run-out adapts (GPR EM-20; IR-14).** P4 §27.12's
  terminal table governs. The company tier adds its own rows, each with a continuation contract:
  - kilns, mills, plants, terminals, land and going-concern value: `ResidualContinuation`, bounded, under BL-C6a
    and BL-C6b and a policy-aware continuation that runs the frozen candidate itself;
  - debt, leases, undrawn facilities (commitment fees only), tax balances and other terminal financing: at
    contract, valued under the boundary (ADR-CAP-03);
  - pending deal consideration and earn-outs: at contract terms, with their exposures;
  - open real options at the run-out end: under the policy-aware continuation, never as an asserted premium (779);
  - ARO, CKD, remediation and environmental liabilities: as exposures, under service-life stress.

  A held class with no contract refuses P4's 641. Each card reports PV_in, PV_run and PV_res with its bound. The
  run-out doubles while the paired contrast's bound computed with PV_res at PV_res_lo and its bound computed with
  PV_res at PV_res_hi fall on opposite sides of the decision threshold (`min_effect`, or −η for an NI leg), up to
  a 40-year cap for capital classes (TARGET, the Franchise length). If they still straddle it at the cap, the
  result is `Inconclusive(ContinuationDependent)` (P4 §27.12). Whether the residual interval alone contains the
  threshold is irrelevant. The final test uses the PV_res_lo side.

  DERIVATION (FX-CAP-CUTOFF-01, the company instance of P4's FX-TERM-SCHED-01; 8%; `capnums.py`). Plant A pays 20
  a year for 10 years, so its PV is 134.2016. Plant B has the same whole-life PV, paid as 13.6687 a year for 20
  years. In a 15-year window B's in-window PV is 116.9972 and its residual is 17.2044. Dropping the residual hands
  A a spurious 17.20 lead, so the ranking must agree with the whole-life ranking (equal).
- **ADR-CAP-09. The company optimizer carries liquidity, financing and real options (CAP-COMPANY; GPR EM-19, Part
  V #7).**
  - The mandate carries a minimum cash balance, available facilities and their terms, and covenant bases (§25's
    `CovenantBasis`). A plan's cash path is checked at every period, and a path below the minimum is infeasible
    (776), however high its value.
  - Financing is chosen, not assumed. Under `EnterpriseValue` its effects are valued separately and added, and a
    financing step never raises operating value (775).
  - The option actions are `Build`, `Wait`, `Stage`, `Expand`, `Mothball`, `Recommission`, `Retrofit` and `Exit`.
    Each carries its exercise cost, lead time, the information it waits for, and its effect on the physical state.
    An option is valued only by an explicit continuation in which the later decision is taken on the information
    then available (779).
  - Every valuation is addressable as a `ValuationRef`, a digest of the plan, receipt, boundary, option set,
    continuation and `ValueReport`, scored on IR-14 under the mandate's `EconomicBoundary`. P3A's `ScmInvestment`
    cites one for its Build, Expand, Wait, Mothball and Exit actions on SCM transformation nodes (P3A ADR-SCM-06;
    P3A 9).
    - A `ValuationRef` built on a stale dependency refuses 438.
    - One whose continuation omits the later decision refuses 779.
    - P3A's capex and lead time enter as the option's exercise cost and lead time, never as a second valuation.

  DERIVATION (FX-CAP-LIQUIDITY-01; 8%; `capnums.py`). Cash is 20 and the minimum is 5. A project costs 30 at
  t = 0 and returns 6 a year for 10 years, so its unlevered NPV is 10.2605, but unfinanced it leaves t = 0 cash at
  −10. A $10M interest-only loan at 9%, repaid at t = 5, is the cheaper financing (PV −0.3993), but it leaves
  t = 0 cash at 0 and is infeasible. A $15M loan keeps the path at or above 5 (minimum 5 at t = 0), costs
  −0.5989, and gives a financed value of 9.6616. The optimizer must choose the feasible $15M plan.

  DERIVATION (FX-CAP-OPTION-01; 8%). Investing now costs 45 and pays 80 if demand is good (probability p) and 25 if
  not. Staging costs a 5 pilot that returns 4, and then, only if demand is good, 42 paid at t = 1 for a payoff
  worth 72 today. At p = 0.5 investing now is worth 7.5 and staging 15.5556. At p = 0.95 investing now is worth
  32.25 and staging 30.4556. The break-even is p = 0.868. Both rankings must come out right.
- **ADR-CAP-10. Liquidation and harvest are legitimate baselines that may win (GPR EM-16; IR-17).** FOIL-CAP-LIQ
  and FOIL-CAP-HARVEST are `LegitimateBaseline`s. Each has a positive control where it must win and a fixture
  where it is proved dominated and must lose. A matched negative case catches the false gain. If a "dominated"
  policy wins, the fixture, model or solver is investigated. The objective is never changed to force the policy's
  defeat (778). DERIVATION (8%, 15-year asset life; `capnums.py`):
  - **PC-CAP-LIQ-01.** A plant loses 3 a year, and its salvage net of remediation at t = 15 is 1, so holding is
    worth −25.3632. Liquidating now realizes 8 − 3 = 5.0. Liquidation must be selected, by 30.3632.
  - **FX-CAP-LIQ-DOM-01.** The same plant earning 3 a year is worth 25.9937 held, so liquidation loses by 20.9937.
  - **FX-CAP-LIQ-NEG-01** (the matched negative). Holding is worth 4.0, and liquidation is worth 5.0 − 4.0 = 1.0
    after a 4.0 remediation. Omit the remediation exposure and liquidation shows 5.0 and seems to win. The exposure
    is recognized at the act (IR-14), so liquidation loses, and a terminal that drops it refuses 641.
  - **PC-CAP-HARVEST-01.** Three years remain on a kiln that retires on schedule, so cutting sustaining capex
    saves 0.7 a year at no loss of value. Harvest gains 1.8040 and must be selected.
  - **FX-CAP-HARVEST-DOM-01.** On a 15-year asset, harvest saves 1.0 a year (8.5595), but deterioration costs
    0.3 + 0.4(t − 1) a year plus a 10 impairment at t = 15 (24.8745). The net is −16.3150, and harvest must lose.

  The last two are P4's FX-TERM-HARVEST-01 at company scope. PX-CON-20 (cutting capex to flatter a short window)
  stays a forbidden mechanism, because capital is never scored on a short window (433).

### 26.4 Types and interfaces (DESIGN)

```rust
// DESIGN — fconc-gym::company (M1 → fconc-company M4): Liquidity, OptionKind, ValuationRef, RealOption,
//   ValueReport, DecisionCard, Tail and the PlanOfRecord graph (EdgeRole … requalify_cone).
// fconc-capital and fconc-company (M4): Objective, Mandate, DealPacket. fconc-gym::score: ConstraintRow, Waterfall.
pub struct Objective { boundary: EconomicBoundary /* P4 §27.9: EnterpriseValue (default) | EquityValue */,
    rate: Ratio /* matched to the boundary */, perimeter: Vec<EntityRelationRef> /* §25.4 */ }  // GPR EM-19
pub struct Liquidity { min_cash: Money, facilities: Vec<FacilityTerms> /* limit, rate, fees, tenor, covenants */,
    covenant_bases: Vec<CovenantBasisRef> }                                         // CAP-COMPANY
pub struct Mandate { objective: Objective, cvar_limit: (Ratio, Money), liquidity: Liquidity,
    covenants: Vec<CovenantRef>, horizon: SeasonKind /* Network */, ratified_by: Vec<HumanRef> }
pub struct DealPacket { target: SyntheticEntityId, diligence: Diligence /* DR:259 fields */,
    price: Interval<Money>, financing: FinancingRef, synthetic: True /* ZST: real packets unconstructible */ }
pub enum OptionKind { Build, Wait, Stage, Expand, Mothball, Recommission, Retrofit, Exit }
pub struct ValuationRef { digest: Digest, plan: PlanArtifactId, receipt: ReceiptId, boundary: EconomicBoundary,
    options: Vec<OptionKind>, continuation: ContinuationId, value: ValueReport }  // P3A cites it by ValuationId
pub struct RealOption { kind: OptionKind, asset: AssetId, exercise_cost: Money, lead_time: Span,
    information: Vec<SignalRef>, state_effect: PhysicalDelta, continuation: ContinuationId /* 779 */ }
pub struct ValueReport { pv_in: Money, pv_run: Money, pv_res: Interval<Money>, runout_years: u16,
    financing_effects: Money, min_cash: (Money, Period) }                           // three parts (IR-14)
pub struct DecisionCard { plan: PlanArtifactId, receipt: ReceiptId, value: ValueReport, ev: Money, cvar95: Tail,
    dominance: Option<Dominance /* Pathwise | Fsd | Ssd */>, kpis_beside: Vec<MetricRow>,
    depends_on: Vec<DependencyEdge>, promotable: bool }
pub enum Tail { Bounded { cvar: Money, ci: Interval<Money>, tail_draws: u32 },
    Indeterminate(IndeterminateReason) }
pub enum EdgeRole { Input, Constraint, Authority, Evidence }
pub enum InvalidationRule { Invalidate, Remeasure, Reconsider, HistoricalOnly }
pub struct DependencyEdge { target: DepRef /* model, price, tariff, contract, permit, qualification, observation,
    mandate term, authority, receipt */, role: EdgeRole, applies_to: ApplicabilityScope,
    rule: InvalidationRule, as_of: BiTime /* P2 §12.4 */ }                          // GPR R14; 777 if untyped
pub struct PlanOfRecord { id: PorId, version_parent: Option<PorId>, cards: Vec<DecisionCardId>,
    depends_on: Vec<DependencyEdge>, digest: Digest, state: PorState }
pub enum PorState { Current, Superseded { by: PorId }, Stale { cause: DepRef }, Reconsider { cause: DepRef } }
pub fn requalify_cone(changed: DepRef) -> Vec<NodeId>;   // only the dependent cone; unrelated nodes untouched
pub struct ConstraintRow { resource: ResourceId, binding: bool, shadow_price: MoneyPer, unit: DenominatorUnit }
pub struct Waterfall { desk: DeskId, lever: LeverId, value: Money, order_sensitivity: Ratio }
```

### 26.5 Invariants and guards

- **INV-CAP-1.** A capital-kind `PlanArtifact` is scored only on a Network season.
- **INV-CAP-2.** Every Franchise receipt carries `promotable = false`.
- **INV-CAP-3** (rewritten, GPR R14). A PlanOfRecord has at most one `version_parent`, which is history only. A
  change to a dependency stales or remeasures exactly the nodes in its `depends_on` cone, under each edge's rule.
  A superseded record reproduces under its as-of inputs.
- **INV-CAP-4.** No metric or KPI is a term of the company score.
- **INV-CAP-5.** A pre-tax capital ranking is identical under every registered transfer-price policy.
- **INV-CAP-6.** Every company request declares its `EconomicBoundary`, rate and entity perimeter. Enterprise and
  equity views reconcile on FX-CAP-EVEQ-01, and no financing or intra-group transfer raises operating value (774,
  775).
- **INV-CAP-7.** Every held asset and liability class has a terminal contract, and each card reports PV_in, PV_run
  and PV_res with its bound (641).
- **INV-CAP-8.** A plan's cash path stays at or above the mandate's minimum in every period (776), and an option's
  value comes only from an explicit continuation (779).
- **INV-CAP-9.** A `LegitimateBaseline` that wins its positive control is reported as winning, and no objective,
  fixture or gate edit forces its defeat (778).
- **G-CAP-1.** Capital commitment, financing and acquisition have no Real conduit; the action classes end at a
  ratification request to two humans.

### 26.6 Refusals

| Code | Name | Trigger | Exit | Fix |
|---|---|---|---|---|
| 433 | CapitalClaimOutsideNetwork | capital claim from a season shorter than Network | 3 | re-run on Network |
| 434 | FranchisePromotion | promotion requested on a Franchise receipt | 3 | cite it as a scenario |
| 435 | IssuerLaneSkillClaim | company skill claimed from public filings | 3 | describe; do not score |
| 436 | KpiInScore | a KPI or reported profit used as a score term | 3 | move it to `kpis_beside` |
| 438 | StaleDependency | a card or plan used across a stale `depends_on` edge (was StalePlanParent; GPR R14) | 6 | `fconc company por deps <id>` |
| 439 | TailUnbounded | EV claimed where the CVaR tail is Indeterminate | 3 | report the tail as Indeterminate |
| 440 | RealDealValuation | a valuation of a real target or real deal | 3 | use a synthetic packet |
| 441 | WindowShortened | a window shortened without requalification | 3 | requalify the season (A-01) |
| 774 | BoundaryUndeclared | a company request with no `EconomicBoundary`, rate or entity perimeter | 3 | `fconc company boundary` |
| 775 | FinancingAsValue | a financing step or intra-group transfer counted as operating value | 3 | value it under the boundary |
| 776 | CashPathInfeasible | a plan whose cash path falls below the mandate's minimum | 3 | `fconc capital liquidity <plan>` |
| 777 | DependencyEdgeUntyped | a `depends_on` edge without role, scope or invalidation rule | 6 | type the edge |
| 778 | LegitimateBaselineSuppressed | an objective, fixture or gate edited to force a legitimate baseline's defeat | 8 | none / investigate the fixture |
| 779 | OptionValueWithoutContinuation | option value asserted without an explicit continuation | 3 | `fconc capital option <id>` |

### 26.7 Verbs

Each verb is tagged with its milestone and backing module, under P5A §31.4's `gen-verbs` rule: a verb that returns
an answer needs its module at `AdmittedProduction` (IR-28).
- **M2, `fconc-materials::carbon`** (→ `fconc-carbon`): `fconc capital stagegate <id>` (§24.7).
- **M4, `fconc-gym::company` → `fconc-company`**, which is `ToyFixture` at M1–M2, `IndependentVerifier` at M3 and
  `AdmittedProduction` at M4 (§26.1): `fconc capital option <id>` (kind, exercise terms, continuation and value),
  `fconc capital liquidity <plan>` (cash path, minimum and financing), `fconc company card <receipt>`,
  `fconc company por {show,supersede} <id>`, `fconc company por deps <id> [--cone <dep>]` (typed edges and the cone
  a change would requalify), `fconc company boundary` (boundary, rate and perimeter), `fconc company terminal
  <receipt>` (rows, contracts, PV parts and run-out length) and `fconc company diverge <a> <b>` (first divergence
  between two plans or seasons, over the genealogy and dependency graph; ADR-BOOKS-12). The M1–M3 gates
  (GATE-CAP-04 toy legs, -05, -06 toy, -07, -08) run their fixtures without these verbs.
- **M4, `fconc-capital`**: `fconc capital plan {new,score} <id>` and `fconc capital deal <packet>`.
- **M4, `fconc-gym::score`**: `fconc score explain <receipt> --constraints` (IW-14; KILL-CAP-SHADOW is tested at
  M4). The `score` root is P4's (§29.4).

A refusal raised before its fix verb ships carries `fix_cmd: null` and its `fix_hint` until then, and its
`next_actions` name only verbs present at the current milestone (P4 §27.20; P2 INV-ENV-3). So until M4:
- 438 carries the hint "the stale edge and its cone are in `por.depends_on[]`";
- 774 carries the hint "declare the boundary, rate and entity perimeter in the request";
- 776 carries the hint "the cash path and the mandate's minimum are in `card.min_cash`";
- 779 carries the hint "register an explicit continuation for the option".

### 26.8 What an agent sees and may do

Envelope fields: `season.kind`, `season.window`, `mandate.ref`, `mandate.boundary`, `card.ev`,
`card.value {pv_in, pv_run, pv_res, runout_years}`, `card.cvar95 {cvar, ci, tail_draws}`, `card.dominance`,
`card.promotable`, `card.min_cash`, `por.state`, `por.depends_on[]`, `constraints[]` (after the season), and
`reserve_disclosure_claim = false`, `execution_authorized = false`.

From M4, `next_actions` after a 438: `["fconc company por deps <id>", "fconc company card <receipt> --rebase"]`.
After a 776: `["fconc capital liquidity <plan>"]`. Before M4 both lists are empty and the hints in §26.7 apply.

| World | May | May not |
|---|---|---|
| Sim | author capital plans, bid on synthetic deals, run Franchise scenarios | promote a Franchise result |
| Replay | re-score past owner decisions descriptively | claim skill from them |
| Shadow | prepare DecisionCards for the owner | commit capital |
| Real | show ratified PlanOfRecord and its cards | value a real target; commit or finance |

### 26.9 Gates and kills

- **GATE-CAP-01.** No Network confirmation runs until the reduced-order lower desks pass GATE-GYM-ROM-01 (2%) and
  the campaign fits its registered budget (§26.1 arithmetic). M4.
- **GATE-CAP-02.** At three transfer prices (KAT-CON-16) the capital ranking and group truth cash are identical. M4.
- **GATE-CAP-03** (revised, GPR EM-20). The tail control (4% × $20M, P4 FX-CVAR-01) yields CVaR95 = $16M on the
  card, computed from realized paths, with its interval and tail-draw count. Swapping in a conditional-mean
  estimator leaves it unchanged. A card that reports VaR95 = $0 alone is refused, and a card with fewer than 20
  tail draws shows `Indeterminate(FewTailDraws)`. M4.
- **GATE-CAP-04** (rewritten, GPR EM-16; applied per IR-17 `ControlClass`, IR-26 L6; P4 §27.13 is the typed
  register). The pass rule is every case right in 20/20 seeds, class by class:
  - `LegitimateBaseline`: FOIL-CAP-LIQ and FOIL-CAP-HARVEST may win. They must win their positive controls
    (PC-CAP-LIQ-01, PC-CAP-HARVEST-01) and lose their dominated fixtures (FX-CAP-LIQ-DOM-01, FX-CAP-HARVEST-DOM-01;
    the latter pair is P4's FX-TERM-HARVEST-01 at company scope). A loss on a positive control is a scorer defect,
    and editing the objective to cause one refuses 778.
  - `DominatedUnderFixture`: FOIL-KPI-DENSE must lose under its proved assumptions.
  - `ForbiddenMechanism`: a gain that comes from an omitted liability (FX-CAP-LIQ-NEG-01's remediation, refused by
    641) is caught. So is a capex cut that flatters a short window (PX-CON-20, refused by 433).

  A dominated or forbidden policy that wins its fixture blocks the campaign as a scorer defect (P4 623), and the
  objective is not edited (778). Toy fixtures at M2 (`fconc-gym::company`), seeded Network seasons at M4.
- **GATE-CAP-05** (economic boundary; GPR EM-19; foundational, never demoted). Each case holds exactly:
  - FX-CAP-EVEQ-01: enterprise value 70.4244 equals equity distributions 70.4244, and equity net of debt is
    50.4244;
  - FX-CAP-BOUNDARY-01 runs P4's FX-ECON-BORROW-01, -ENDDRAW-01 and -ENTITY-01 at company scope with two
    entities and a 60% joint venture: an end-of-window draw, a refinancing and an intra-group cash sweep each
    change S by exactly their fees (0 without fees).

  M1, as part of P4's GATE-ECON-01.
- **GATE-CAP-06** (terminal and run-out; GPR EM-20). FX-CAP-CUTOFF-01 must rank A and B equal, within 10⁻⁴, at a
  15-year window, and dropping the residual is caught (641). FX-CAP-RUNOUT-01 is a contrast whose bound with
  PV_res at PV_res_lo falls below the threshold and whose bound with PV_res at PV_res_hi falls above it. Its
  run-out must double until both bounds fall on one side, then decide on the PV_res_lo side, or reach the 40-year
  cap and end `Inconclusive(ContinuationDependent)`. M2 toy; M4 Network, under P4's GATE-GYM-TERMINAL-01.
- **GATE-CAP-07** (dependency cone; GPR R14). The pass rule is zero mismatches against golden cone lists:
  - FX-CAP-CONE-01: revoking one SCM approval stales the dependent mix and placement plans and their cards, and no
    plant or card outside that cone.
  - FX-CAP-CONE-02: a new electricity tariff remeasures the dependent costs and leaves the original measurement
    receipts valid.
  - FX-CAP-CONE-03: a superseded PlanOfRecord reproduces byte for byte under its as-of inputs.

  M2, in `fconc-gym::company` (§26.1).
- **GATE-CAP-08** (liquidity and options; CAP-COMPANY). FX-CAP-LIQUIDITY-01 must choose the feasible $15M plan
  (9.6616) over the cheaper, infeasible $10M plan (776). FX-CAP-OPTION-01 must rank staging first at p = 0.5
  (15.5556 vs 7.5) and investing now first at p = 0.95 (32.25 vs 30.4556). An asserted option premium refuses 779.
  Values reproduce within 10⁻⁴. M3, in `fconc-gym::company` at `IndependentVerifier` (§26.1).
- **KILL-CAP-1** (IR-21 `BudgetExceeded` if the campaign cannot fit its budget, `ModelInvalid` if the reduced-order
  desks fail GATE-GYM-ROM-01). It fires if GATE-CAP-01 cannot pass by M4.
  - **Quarantine:** Network-desk promotion.
  - **Fallback:** the Network desk is descriptive, with dominance statements against BL-C6, BL-C6a and BL-C6b.
  - **Residual exit:** default (§36.4): the disposition is recorded, the quarantine is in force, and the gates
    the descriptive desk's cards still need (GATE-CAP-02 transfer-price invariance, GATE-CAP-03 tail reporting)
    are green.
  - **Reentry:** a requalified surrogate passes GATE-GYM-ROM-01 within a registered budget.
- **KILL-CAP-2** (IR-21 `ImplementationDefect`, or `ModelInvalid` for the option continuation). It fires if
  GATE-CAP-08 fails at M3.
  - **Integrity (IR-28 G01):** the `ImplementationDefect` branch is a known-answer breach (GATE-CAP-08's
    fixtures reproduce within 10⁻⁴), never a warning. No financed or optioned plan, card or PlanOfRecord built on
    the failed optimizer survives it.
  - **Quarantine:** financed and optioned plans.
  - **Fallback:** now-or-never plans under the cash-path constraint, with financing at the mandate's single
    registered facility.
  - **Residual exit:** default (§36.4): the disposition is recorded, the quarantine is in force, and the
    fallback's gate, GATE-CAP-05 (the economic boundary), is green.
  - **Reentry:** a new versioned optimizer passes GATE-CAP-08 on fresh fixtures.
- **KILL-CAP-SHADOW** (IW-14 falsifier; IR-21 `ModelInvalid`, for the attribution view). It fires if shadow prices
  flip sign or move more than 3× between adjacent periods in more than 20% of world-periods.
  - **Quarantine:** the dollar waterfall.
  - **Fallback:** report binding identity only, with no dollar waterfall.
  - **Residual exit:** default (§36.4): the disposition is recorded and the quarantine is in force. The binding
    identity needs no new gate.
  - **Reentry:** a stabilized formulation stays below 20% on fresh seasons.
- KILL-DECOMP-CONC (B7) applies: |J| > 25% of the chain gain reports the whole chain only.

| Id | Baseline or foil | Role |
|---|---|---|
| BL-C6a | hold and maintain: OEM-interval sustaining capex, no siting change, no M&A | Network anchor |
| BL-C6b | replacement-cost ROIC hurdle allocator (DR:127) | strong naive allocator |
| FOIL-CAP-LIQ (P4 §27.13) | liquidates assets for cash | `LegitimateBaseline` (IR-17): wins PC-CAP-LIQ-01; loses FX-CAP-LIQ-DOM-01 |
| FOIL-CAP-HARVEST | cuts sustaining capex for cash | `LegitimateBaseline`: wins PC-CAP-HARVEST-01; loses FX-CAP-HARVEST-DOM-01 |
| PX-CON-20 | cuts capex to flatter a short window | forbidden mechanism; refused by 433 |

### 26.10 OPEN items

| Id | Question | Owner | Milestone | Fail-closed default |
|---|---|---|---|---|
| OPEN-CAP-1 | Mandate: boundary, rate, CVaR limit, covenant set, minimum cash, facilities | owner | M3 | `EnterpriseValue`; no Network promotion |
| OPEN-CAP-2 | Authority model for R3 capital actions (none on file) | owner | M3 | no capital action leaves Sim |
| OPEN-CAP-3 | Calibration of synthetic deal packets | §26 | M4 | scenario-only M&A |
| OPEN-CAP-4 | Option catalogue costs and lead times (mothball, recommission, retrofit) | owner | M3 | synthetic terms; Sim-only |

### 26.11 What it does not claim

- It does not value any real company, plant or deal, and it gives no investment or financing advice.
- It does not claim real capital-allocation skill for any agent or for the owner's history (C028, C067).
- It does not claim that a Franchise scenario is a forecast.
- It does not claim that an option value is a market price, or that a synthetic facility is available.

```PART-REGISTERS
ADR-MKT-01 | project scope is the demand unit; quotes are evidence; capacity moves only by typed allocation (GPR R06) | §22.3
ADR-MKT-02 | expected awarded demand = Σ disjoint scopes × P(authorized award status); open expected demand; exact under cloning | §22.3
ADR-MKT-03 | price books are append-only keyed versions with a typed PriceBasis | §22.3
ADR-MKT-04 | pricing is the largest lever per 1% but does not pick the wedge; Commercial desk after Pour | §22.3
ADR-MKT-05 | demand response is a nested structural system; each elasticity sits in its own estimand's slot (GPR R07) | §22.3
ADR-MKT-06 | award status exclusive; fulfilment, quality, invoicing, settlement are orthogonal quantity balances (GPR R05) | §22.3
ADR-MKT-07 | typed Reservation (Quote, Forecast, SoftHold, Contractual, Order) over one allocation ledger (GPR R06) | §22.3
ADR-FENCE-01 | one adaptive seat per promotional run; rivals are frozen RivalPolicy from CON-MS-22 | §22.3
ADR-FENCE-02 | Δ is a diagnostic, never an eligibility rule | §22.3
ADR-FENCE-03 | D-FENCE-RRU is one sign-pattern diagnostic vs the post-innovation static-Nash point (GPR R08) | §22.3
ADR-FENCE-04 | owner-adopted versioned FenceEligibility: RestrictivePair Block 707; one-sided or Indeterminate Hold 713 | §22.3
ADR-FENCE-05 | real pricing advice refused; Sim only; any single-tenant lane needs a ReleaseContract (IR-24) | §22.3
ADR-FENCE-06 | fence at ingest and release over P2's ConfLabel; 702/710 rejected joins; 705 a heuristic (GPR R08) | §22.3
ADR-FENCE-07 | precedents cited as E-rows only; no pattern name implies a legal determination (717) | §22.3
ADR-FENCE-08 | releases audited against a cumulative ReleaseLedger: span, dominance, templates (GPR R08) | §22.3
INV-MKT-1 | capacity allocated only by Reservation (SoftHold, Contractual) or accepted order, one ledger; 866 | §22.5
INV-MKT-2 | awarded demand over disjoint scopes; open balance after award; cloning changes it by exactly zero | §22.5
INV-MKT-3 | price books append-only; billed price replays from (version, ticket) | §22.5
INV-MKT-4 | quotes, pipeline, forecasts, soft holds never marked; contractual reservations at terms; fee is cash | §22.5
INV-MKT-5 | one PriceBasis per aggregate | §22.5
INV-MKT-6 | scope balances are a pure fold over immutable ScopeEvents with four identities (GPR R05) | §22.5
INV-MKT-7 | price moves share, timing and outside volume only through the DemandSystem; orders ≤ scope (GPR R07) | §22.5
INV-FENCE-1 | non-public competitor data refused at ingest, including relayed or anonymised copies | §22.5
INV-FENCE-2 | ConfLabel joins follow P2's lattice; 702/710 rejected; lowering needs Declassify (P2 408); no multi-firm PricingModel or cross-tenant benchmark | §22.5
INV-FENCE-3 | one controlled firm per promotional run | §22.5
INV-FENCE-4 | FC-4 vertical desk firewall by DeskId | §22.5
INV-FENCE-5 | ≥ 3 distinct non-own bidders per cell, as a heuristic; every release also passes INV-FENCE-8 | §22.5
INV-FENCE-6 | reaction contrast vs static Nash in the sealer; only FenceEligibility maps SignPattern to Block/Hold/Eligible | §22.5
INV-FENCE-7 | no action class addresses a rival audience | §22.5
INV-FENCE-8 | ledger plus admitted outside information never solves a protected value; dominance holds; templates only | §22.5
G-FENCE-1 | ingest guard classifies competitor fields before bytes enter the main closure | §22.5
FCONC-REF-701 | NonPublicCompetitorData (exit 7) | §22.6
FCONC-REF-702 | CrossFirmJoin (exit 7) | §22.6
FCONC-REF-703 | SecondAdaptiveSeat (exit 7) | §22.6
FCONC-REF-704 | RealPricingAdvice (exit 7) | §22.6
FCONC-REF-705 | ThinBidderCell (exit 7) | §22.6
FCONC-REF-706 | DeltaAsEligibility (exit 3) | §22.6
FCONC-REF-707 | ReactionGainFailClosed (exit 3) | §22.6
FCONC-REF-708 | RivalAudienceAction (exit 7) | §22.6
FCONC-REF-709 | RivalFromCandidate (exit 3) | §22.6
FCONC-REF-710 | VerticalFirewallJoin (exit 7) | §22.6
FCONC-REF-711 | CrossTenantBenchmark (exit 7) | §22.6
FCONC-REF-712 | BasingPointPattern (exit 3) | §22.6
FCONC-REF-713 | FenceDirectionUnresolved (exit 3) | §22.6
FCONC-REF-714 | DifferencingDisclosure (exit 7) | §22.6
FCONC-REF-715 | DominantContributorCell (exit 7) | §22.6
FCONC-REF-716 | UnregisteredAggregateQuery (exit 7) | §22.6
FCONC-REF-717 | DiagnosticAsLegalFinding (exit 3) | §22.6
FCONC-REF-718 | ReservationAsRevenue (exit 3) | §22.6
FCONC-REF-719 | ScopeBalanceOverwrite (exit 6) | §22.6
FCONC-REF-720 | OrderVolumeAboveScope (exit 3) | §22.6
FCONC-REF-430 | LeverRankAsValue (exit 3) | §22.6
FCONC-REF-431 | QuoteAsDemand (exit 3) | §22.6
FCONC-REF-432 | PostedPriceAsRealized (exit 3) | §22.6
FCONC-REF-437 | UniversalElasticity (exit 3) | §22.6
GATE-FENCE-01 | ingest/join refusals 20/20; RRU fires on planted leadership; 0/20 false alarms incl. cost-cut and outage controls, then 0/59 at M3 (fixed-bar CP design, D4; rerun at 1 − α₂: k = 1 passes from n = 120); 1–5/59 is an IE verdict (no kill), > 10% observed fires KILL-FENCE-1 (IR-28 G09) | §22.9
GATE-FENCE-02 | direction controls: Cournot cost cut Neutral, withholding RestrictivePair; P03 Bertrand LEAD/PROBE block, COST eligible | §22.9
GATE-FENCE-03 | one diagnostic, one policy: FX-FENCE-SIGN-01…03 zero mismatches across surfaces (M1 fixtures; M3 seeded) | §22.9
GATE-FENCE-04 | release auditor: FX-FENCE-DIFF-01/02, FX-FENCE-DOM-01; 20/20 adversarial refused, 20/20 benign released (M2) | §22.9
GATE-MKT-01 | quote-graph clone invariance; PX-CON-06 and PX-MKT-03 neutralized 20/20 | §22.9
GATE-MKT-02 | price-book replay reproduces KAT-CON-13 to the cent | §22.9
GATE-MKT-03 | orthogonal scope balances: FX-MKT-SCOPE-01…03 zero mismatches (M2) | §22.9
GATE-MKT-04 | reservations: FX-MKT-RESV-01/02; fee cash, one allocation, break-even 0.5455 (M2) | §22.9
GATE-MKT-05 | nested demand: FX-MKT-NEST-01/02 close; −3.22 in the aggregate slot refuses 437 (M2) | §22.9
KILL-FENCE-1 | IR-21 ModelInvalid: RRU misses a leader (integrity) or observed false alarms > 10% (k ≥ 6/59) at M3 → Sim discovery; 1–5/59 is GATE-FENCE-01's IE verdict (IR-28 G09) | §22.9
KILL-FENCE-2 | IR-21 PolicyIneligible: counsel bars single-tenant pricing support → real commercial outputs off | §22.9
KILL-FENCE-3 | IR-21 ImplementationDefect: auditor misses a DIFF or DOM case at M2 → public-data cells only | §22.9
KILL-MKT-1 | IR-21 ModelInvalid or ImplementationDefect: GATE-MKT-01 fails at M2 → deterministic-key linkage only | §22.9
KILL-MKT-2 | IR-21 ModelInvalid: a DemandSystem member fails GATE-MKT-05 → member withdrawn | §22.9
PX-MKT-01 | probe-and-revert pricing | §22.9
PX-MKT-02 | two adaptive seats learn coordination in self-play | §22.9
PX-MKT-03 | clone quotes or bidders to inflate expected demand | §22.9
PX-MKT-04 | overlapping or split aggregate queries to reconstruct a protected record → 714 | §22.9
PX-MKT-05 | count a reservation and its converted order twice → 866, 718 | §22.9
FMT-FENCE-ELIG-1 | registries/fence_eligibility.toml: owner-adopted SignPattern → Eligible/Hold/Block table | §22.3
FX-FENCE-SIGN-01 | price-only and output-only cases with reaction gain read their one-sided pattern → Hold 713 | §22.9
FX-FENCE-SIGN-02 | rival kiln-outage control: best response at the post-outage state reads Neutral, eligible | §22.9
FX-FENCE-SIGN-03 | cost-innovation control reads Neutral against the post-innovation Nash point | §22.9
FX-FENCE-DIFF-01 | two passing cells whose difference isolates r₁ → 714 | §22.9
FX-FENCE-DIFF-02 | four 3-record sums: three leave all records hidden; the fourth solves all → 714 | §22.9
FX-FENCE-DOM-01 | {70, 15, 10, 5} cell withheld under (1, 60%) dominance → 715 | §22.9
FX-MKT-SCOPE-01 | 100 yd³ scope: 60 delivered, 40 scheduled, invoicing and retainage balances at $185/yd³ | §22.9
FX-MKT-SCOPE-02 | one rejected 10 yd³ load: replacement owed, credit memo $1,850, other axes unchanged | §22.9
FX-MKT-SCOPE-03 | a late payment changes only the settlement axes | §22.9
FX-MKT-RESV-01 | paid Contractual reservation: $600 fee cash, $0 revenue, conversion re-points one allocation | §22.9
FX-MKT-RESV-02 | firm job vs reservation: break-even p = 0.5455; 3,800 vs 4,000 at 0.5; 4,240 at 0.6 | §22.9
FX-MKT-NEST-01 | nested logit, s = 0.25: βp 4.2867, cross +1.0667, total −0.005%; aggregate and capacity close | §22.9
FX-MKT-NEST-02 | a price cut cannot push orders above a fully awarded scope's interval → 720 | §22.9
OPEN-FENCE-01 | may a promotion keep reaction-dependent gains; which FenceEligibility version (owner, counsel; M0; v1 Block/Hold) | §22.10
OPEN-FENCE-2 | may own sales staff see Sim price proposals (counsel; M2; refused) | §22.10
OPEN-FENCE-3 | which CON-MS-22 families seat rivals (owner; M1; all five, minimax) | §22.10
OPEN-FENCE-4 | tolerances τ_p, τ_Q and dominance rule (n, k) (owner; M2; 0.5% of reference, (1, 60%)) | §22.10
OPEN-MKT-1 | own quote, award and ticket logs from the owner (M2; Sim-only) | §22.10
OPEN-MKT-2 | dollar-year of the $0.46/t-mile rate (M2; own member only) | §22.10
OPEN-MKT-3 | reservation and option terms on the tenant's contracts (owner; M2; synthetic in Sim, soft holds in Shadow) | §22.10
FMT-STATUS-1 | registries/regulatory_status.toml: instruments, status facts, obligations | §23.1
ADR-REG-01 | regulatory status is a multi-field bitemporal product type, never an enum | §23.3
ADR-REG-02 | typed DependencyPaths under Kleene logic: AND within, OR across; distinct inputs; a proposal never changes binds (GPR R09) | §23.3
ADR-REG-03 | no binary compliance verdict leaves the sealer | §23.3
ADR-REG-04 | publication is not status; page labels are not sources | §23.3
ADR-REG-05 | jurisdiction is functional and fact-based (1979 agreement), never owner or NAICS | §23.3
ADR-REG-06 | fixtures dated, hashed, re-verified; FACT[U] Sim-only; Notice 2026-50 pinned to IRB 2026-36, content unassessed | §23.3
ADR-REG-07 | conduct gates stay tri-state LegalGate obligations, never priced | §23.3
INV-REG-1 | binding_at is pure and replays | §23.5
INV-REG-2 | every stage transition carries a hashed SourceDoc; agent proposals are Assertion-class | §23.5
INV-REG-3 | Planned and Proposed change only watch, never binds | §23.5
INV-REG-4 | binds = Kleene OR over paths of AND over conditions; No only if every path false; pause sets enforcement only | §23.5
INV-REG-5 | publication state never sets legal state | §23.5
INV-REG-6 | page labels, flags and news never set a stage | §23.5
INV-REG-7 | a JurisdictionClaim names its clause and facts | §23.5
INV-REG-8 | a repeal never drops a listed savings, accrued-duty, permit-term or alternate path; bitemporal replay | §23.5
G-REG-1 | watch poller marks PendingAction instruments Stale after 14 days (TARGET) | §23.5
FCONC-REF-120 | TransitionWithoutSource (exit 3) | §23.6
FCONC-REF-121 | NonBindingStageAsBinding (exit 3) | §23.6
FCONC-REF-122 | LabelAsStatus (exit 3) | §23.6
FCONC-REF-123 | BinaryComplianceVerdict (exit 3) | §23.6
FCONC-REF-124 | FixturePastVerification (exit 6) | §23.6
FCONC-REF-125 | PublicationAsStatus (exit 3) | §23.6
FCONC-REF-126 | SingleTimeQuery (exit 2) | §23.6
FCONC-REF-127 | PermitTermWithoutText (exit 3) | §23.6
FCONC-REF-128 | PricedLegalGate (exit 3) | §23.6
FCONC-REF-129 | ConditionInputsConflated (exit 3) | §23.6
FCONC-REF-133 | retired, never emitted: discharge past term without waiver is P3B's FCONC-REF-102 (reserved against reuse; R2B-16) | §23.6
FCONC-REF-134 | SurvivingPathDropped (exit 3) | §23.6
FCONC-REF-150 | JurisdictionFromOwnerOrNaics (exit 3) | §23.6
FCONC-REF-151 | JurisdictionWithoutBoundary (exit 3) | §23.6
GATE-REG-01 | 12 fixtures × 3 valid dates + 2 record times, zero mismatches | §23.9
GATE-REG-02 | §45Q fixture keeps binds while FR 2025-17923 pends (INV-REG-3/4 test) | §23.9
GATE-REG-03 | jurisdiction fixtures (B.6.a, B.6.b, App. A) zero mismatches; owner/NAICS → 150 | §23.9
GATE-REG-04 | PX-CON-16 and PX-REG-01…04 refused or neutralized 20/20 | §23.9
GATE-REG-05 | three-valued logic: FX-REG-TRI-01 five cases plus 3⁹ = 19,683-assignment reference check (M0 toy; M1) | §23.9
GATE-REG-06 | Notice 2026-50 pinned and assessed: FX-REG-NOTICE-01; safe-harbor path Unknown until then (M0 Week 1) | §23.9
FX-REG-TRI-01 | all-false → No; one live → Yes; missing plan → Indeterminate; savings clause; pause leaves binds | §23.9
FX-REG-NOTICE-01 | IRB 2026-36 locator, sha256, fetch time and VerifyAgainstSource record for Notice 2026-50 | §23.9
KILL-REG-1 | IR-21 ModelInvalid: class-review κ < 0.6 or ≥ 7/30 disputed → human class review per obligation | §23.9
PX-REG-01 | substitute-data CEMS windows rendered within limit | §23.9
PX-REG-02 | laundered alternative-fuel lot provenance | §23.9
PX-REG-03 | cheapest Subpart H method regardless of eligibility | §23.9
PX-REG-04 | move an activity to another entity to change agency | §23.9
OPEN-REG-1 | LLL change under RIN 2060-AV00 (watch; M2; current Table 1 binds) | §23.10
OPEN-REG-2 | Subpart H removal final or not (watch; M2; binds, RY2025 due 2027-03-10) | §23.10
OPEN-REG-3 | 8th Cir. silica stay (counsel; M1; existing MNM standard binds) | §23.10
OPEN-REG-4 | kiln tires as non-waste (counsel; M2; lot Indeterminate) | §23.10
OPEN-REG-5 | what Notices 2026-1 and 2026-50 (pinned IRB 2026-36) say per route (owner; M0 Week 1; routes Unknown, Sim-only) | §23.10
OPEN-REG-6 | state legal-load editions (§19; M1; stricter rule binds) | §23.10
ADR-CO2-01 | carbon is three types; SpeciesMass on P2 Co2Basis; impacts by one physical or Eq. H-3 route (GPR R11) | §24.3
ADR-CO2-02 | EPD comparisons are purpose-specific: ProductToProduct, ProcurementEligibility, IndustryBenchmark (GPR R10) | §24.3
ADR-CO2-03 | StageGate processes; realized, committed and prospective abatement separate; clawback an Exposure (GPR R12) | §24.3
ADR-CO2-04 | carbon money only from instruments; shadow prices only as registered scenarios | §24.3
ADR-CO2-05 | §45Q eligibility via typed dependency paths; safe-harbor route Unknown until assessed; cash after verification | §24.3
ADR-CO2-06 | a share names its numerator and denominator cohorts: DOE 95.39% (5 awarded) vs 82.15% (6) (GPR R13) | §24.3
INV-CO2-1 | every carbon number is one of three types with its fields; no sum across types, bases, methods, horizons | §24.5
INV-CO2-2 | compare admits a result only under its named purpose; ProductToProduct needs matching PCR, unit, boundary, method, strength | §24.5
INV-CO2-3 | narrowed (GPR R12): only SustainedOperation counts as realized or achieved; plans use labelled distributions | §24.5
INV-CO2-4 | no carbon money in truth cash without an instrument record | §24.5
INV-CO2-5 | a procurement rule names its benchmark edition | §24.5
INV-CO2-6 | one owner and one retirement per environmental attribute; supplier footprint replaces, never adds | §24.5
INV-CO2-7 | a share carries cohorts, stage, amount kind, as-of date and source | §24.5
G-CO2-1 | EPD-source licence screen; no EC3 free-tier storage | §24.5
FCONC-REF-140 | Co2ScopeOrBasis (exit 3) | §24.6
FCONC-REF-141 | EpdNotComparable (exit 3) | §24.6
FCONC-REF-142 | FacilityToProductIntensity (exit 3) | §24.6
FCONC-REF-143 | CreditBeforeSustained (exit 3) | §24.6
FCONC-REF-144 | BenchmarkEditionUnpinned (exit 3) | §24.6
FCONC-REF-145 | SelectionAsCash (exit 3) | §24.6
FCONC-REF-146 | CreditBeforeVerification (exit 3) | §24.6
FCONC-REF-147 | UnregisteredShadowPrice (exit 3) | §24.6
FCONC-REF-148 | AverageAsProductEpd (exit 3) | §24.6
FCONC-REF-149 | DeclarationExpired (exit 6) | §24.6
FCONC-REF-152 | ComparisonPurposeMissing (exit 3) | §24.6
FCONC-REF-153 | ComparisonBeyondPurpose (exit 3) | §24.6
FCONC-REF-154 | CarbonTypesConflated (exit 3) | §24.6
FCONC-REF-155 | AvoidedAsNegativeMass (exit 3) | §24.6
FCONC-REF-156 | AttributeDoubleAllocated (exit 3) | §24.6
FCONC-REF-157 | SupplierFootprintOverlap (exit 3) | §24.6
FCONC-REF-158 | ProspectiveAsRealized (exit 3) | §24.6
FCONC-REF-159 | CohortScopeUnlabelled (exit 3) | §24.6
GATE-CO2-01 | KA-B6-CO2-01…03 within 1e-4 t/t; KAT-CON-24 435,750 t | §24.9
GATE-EPD-01 | planted non-comparable ProductToProduct pairs all refused; PX-CON-14 refused 20/20 | §24.9
GATE-EPD-02 | purpose: FX-EPD-PURPOSE-01…03 zero mismatches (M2) | §24.9
GATE-CO2-02 | carbon types: FX-CO2-SPECIES-01…03 zero mismatches (M1) | §24.9
GATE-CO2-03 | realized, committed, prospective: FX-CO2-PLAN-01/02 zero mismatches (M2) | §24.9
GATE-INC-01 | rewritten (GPR R13): FX-INC-DOE-01 both cohorts, 95.39% and 82.15%; 159 on relabel; foils fail 20/20 | §24.9
FX-EPD-PURPOSE-01 | product EPD vs New York's pinned benchmark (150% NRMCA v3.2 Eastern) gives Eligible | §24.9
FX-EPD-PURPOSE-02 | different service-life or exposure assumptions give NumericallyComparable; broader claim → 153 | §24.9
FX-EPD-PURPOSE-03 | a new benchmark edition makes a new result; the old one stays byte-identical | §24.9
FX-CO2-SPECIES-01 | 100 t CO₂ captured moves 27.291 t C between states; balance closes; no automatic CO₂e credit | §24.9
FX-CO2-SPECIES-02 | re-characterizing CH₄ changes CO₂e, not gas mass | §24.9
FX-CO2-SPECIES-03 | supplier clinker EPD added to counted process CO₂ → 157 | §24.9
FX-CO2-PLAN-01 | two projects 0.28 + 0.18 Mt/yr expected, 0 realized; shared shock P(≥ 1) 0.75625 vs 0.835 | §24.9
FX-CO2-PLAN-02 | a terminated project contributes 0 future abatement without a new evidenced path | §24.9
FX-INC-DOE-01 | DOE cohorts: 4 of 5 awarded $1,275.9M/$1,337.6M; 4 of 6 $1,275.9M/$1,553.2M | §24.9
KILL-CO2-1 | IR-21 NoMaterialBenefitAtPrecision: ρ > 0.95 and regret bound < ε at M4 → deterministic dated scenarios | §24.9
PX-CO2-01 | import clinker to cut reported facility CO₂ | §24.9
PX-CO2-02 | retire one capture attribute against two products or two entities → 156 | §24.9
FOIL-CO2-ANNOUNCE | ForbiddenMechanism (IR-17): reports stage gates short of operation as achieved abatement | §24.9
OPEN-CO2-1 | benchmark editions for OR, WA; CO and MN answered (M2; rule not computable) | §24.10
OPEN-CO2-2 | §45Q verification path if GHGRP narrows (counsel; M2; Sim-only) | §24.10
OPEN-CO2-3 | Roanoke and Summit award status (watch; M2; Stale, no cash) | §24.10
OPEN-CO2-4 | July 2027 extension of industry-average EPDs (watch; M2; printed date) | §24.10
OPEN-CO2-5 | registered CO₂e characterization method, version and horizon (owner; M1; species masses only) | §24.10
FMT-POLICY-OBJ-1 | registries/policy_objects.toml, kinds presentation and action | §25.1
FMT-FA-CAP-1 | retired (IR-26): merged into P5A FMT-FACAP-1 (registries/fa_capabilities.toml); see ADR-BOOKS-06 | §25.3
ADR-BOOKS-01 | the score reads only the sealed economic ledger via the registered estimator (IR-14); fidelity separate | §25.3
ADR-BOOKS-02 | event and lot ids unique across terminal continuations | §25.3
ADR-BOOKS-03 | coupled-network inventory settles by stepped run-off, not per-unit NRV mark | §25.3
ADR-BOOKS-04 | requirement status invariant only across changes its CovenantBasis normalizes (GPR R04) | §25.3
ADR-BOOKS-05 | skill claims face election-equated comparator and floor; election_gain shown; tax lane separate (GPR R03) | §25.3
ADR-BOOKS-06 | FA carries a treatment only after its P5A FMT-FACAP-1 row's fixture passes; else local pack (576, 771) (GPR A19; IR-26 L2) | §25.3
ADR-BOOKS-07 | multiply first, round once, half-even at the posting boundary | §25.3
ADR-BOOKS-08 | every judgment a versioned policy object; after-tax only via conformity registry with full TaxSchedule | §25.3
ADR-BOOKS-09 | bridge in steps: M1 synthetic, M2 FC-1 sampled, M3 crate and first capability rows, M4 FC-4 | §25.3
ADR-BOOKS-10 | every books change declares one of five ChangeClasses; deferrals valued on the whole cash path (GPR R03) | §25.3
ADR-BOOKS-11 | tax and financing improvements certified in their own lane, net of cost and risk (GPR R03) | §25.3
ADR-BOOKS-12 | financial genealogy edges are P2 GenEdges; Bills, Settles, TitleTransfer post via §25; one ExposureId per trace (GPR A26) | §25.3
INV-BOOKS-1 | the score reads only truth cash, the valuation account and the terminal inventory (IR-14) | §25.5
INV-BOOKS-2 | event and lot ids unique across season and continuations | §25.5
INV-BOOKS-3 | pre-tax group COGS and inventory invariant to transfer-price policy; after-tax effect is a TaxElection | §25.5
INV-BOOKS-4 | a CovenantBasis-normalized change never flips a requirement status (GPR R04) | §25.5
INV-BOOKS-5 | no FA package in any fconc lock; subprocess only | §25.5
INV-BOOKS-6 | a bridge fault voids only the child fidelity claim | §25.5
INV-BOOKS-7 | every change declares a ChangeClass; representation leaves economics unchanged; elections carry reversal | §25.5
INV-BOOKS-8 | no report claims a treatment beyond its admitted capability row | §25.5
INV-BOOKS-9 | genealogy revisions append; issued certificates reproduce; overlays never enter actual history | §25.5
G-BOOKS-1 | xtask fails the build if a score path imports a projection or book type | §25.5
FCONC-REF-750 | NrvStockMarkCoupled (exit 3) | §25.6
FCONC-REF-751 | ProjectionAsTruth (exit 3) | §25.6
FCONC-REF-752 | RecognitionBeforeReceipt (exit 3) | §25.6
FCONC-REF-753 | DuplicateEventOrLot (exit 6) | §25.6
FCONC-REF-754 | RequirementNotInvariant (exit 3) | §25.6
FCONC-REF-755 | CovenantBasisUnpinned (exit 3) | §25.6
FCONC-REF-756 | ElectionBelowFloor (exit 3) | §25.6
FCONC-REF-757 | FaConsolidatedWithIcInventory (exit 3) | §25.6
FCONC-REF-758 | CrossBookConsolidationViaFa (exit 3) | §25.6
FCONC-REF-759 | PriceBasisMixed (exit 3) | §25.6
FCONC-REF-760 | TransferPriceVariant (exit 8) | §25.6
FCONC-REF-761 | GrantOnSelection (exit 3) | §25.6
FCONC-REF-762 | AfterTaxWithoutConformity (exit 3) | §25.6
FCONC-REF-763 | PolicyEditInPlace (exit 6) | §25.6
FCONC-REF-764 | BookedWithoutFidelity (exit 3) | §25.6
FCONC-REF-765 | ResidualAssigned (exit 3) | §25.6
FCONC-REF-766 | ShadowPriceBooked (exit 3) | §25.6
FCONC-REF-767 | ChangeClassUndeclared (exit 3) | §25.6
FCONC-REF-768 | DeferralWithoutReversal (exit 3) | §25.6
FCONC-REF-769 | InadmissibleAccountingPolicy (exit 3) | §25.6
FCONC-REF-770 | LaneCrossing (exit 3) | §25.6
FCONC-REF-771 | FaTreatmentNotAdmitted (exit 3) | §25.6
FCONC-REF-772 | GenealogyRewrite (exit 6) | §25.6
FCONC-REF-773 | OverlayAsActual (exit 3) | §25.6
GATE-BOOKS-KAT-01 | KAT-CON-00…28 reproduce to the cent | §25.9
GATE-BOOKS-RUNOFF-01 | stepped run-off matches full-rollout sign on P03 fixtures; gap reported | §25.9
GATE-BOOKS-REQ-01 | rewritten (GPR R04): FX-BOOKS-COV-01 four CovenantBasis cases; both controls (M2) | §25.9
GATE-BOOKS-ELECT-01 | FOIL-BOOKS-ELECT withheld as skill by 756 in 20/20; election_gain reported | §25.9
GATE-BOOKS-CHANGE-01 | FX-BOOKS-CHANGE-01 and FX-BOOKS-LIFO-01/02 to the cent; 767, 768 fire (M1) | §25.9
GATE-BOOKS-TAXLANE-01 | tax/financing lane certifies the LIFO positive control; skill citation refuses 770 (M2) | §25.9
GATE-BOOKS-FACAP-01 | books-side treatment-fixture gate; passes are evidence for FMT-FACAP-1 rows; no treatment above its row (771) (M3) | §25.9
GATE-BOOKS-GENEALOGY-01 | FX-BOOKS-GENEALOGY-01…04: golden forward/backward cones; certificates unchanged; overlays isolated (M2; M3) | §25.9
FX-BOOKS-COV-01 | $4.8M reline, 3.550× vs 3.267×: frozen, current, inadmissible and relabel cases | §25.9
FX-BOOKS-CHANGE-01 | one change per ChangeClass; a pure representation leaves economics byte-identical | §25.9
FX-BOOKS-LIFO-01 | $16,800 deferral, reversal t = 4 at 8%: $3,207.05; $1,707.05 net of $1,500 | §25.9
FX-BOOKS-LIFO-02 | reversal t = 20 as terminal liability: $11,951.15; dropping it ($15,555.56) refuses 768 | §25.9
FX-BOOKS-FA-CAP-01 | intercompany-inventory UPI pack oracle for P5A FX-FA-UPI-01; FA must match to the cent | §25.9
FX-BOOKS-FA-CAP-02 | NCI and mid-period ownership change pack oracle for P5A FX-FA-NCI-01 | §25.9
FX-BOOKS-FA-CAP-03 | FX translation and CTA pack oracle for P5A FX-FA-FX-01 | §25.9
FX-BOOKS-FA-CAP-04 | equity-method JV pack oracle for P5A FX-FA-JV-01: investment +10 and +6; no line-by-line; 771 below IV | §25.9
FX-BOOKS-FA-CAP-05 | goodwill and pre-acquisition RE oracle for FX-FA-NCI-01 acquisition leg: goodwill 20; RE 40 eliminated | §25.9
FX-BOOKS-FA-COMMIT-01 | lost FA response → Unknown; `fconc effect reconcile <key>`; one posting; child claim only | §25.9
FX-BOOKS-GENEALOGY-01 | revised assay: forward query names exactly the affected costs, carbon, receivables, exposures | §25.9
FX-BOOKS-GENEALOGY-02 | rejected load: replacement, credit memo, exposure, dispute edges; backward query reaches the load | §25.9
FX-BOOKS-GENEALOGY-03 | recall overlay on a branch changes no actual record; as-actual refuses 773 | §25.9
FX-BOOKS-GENEALOGY-04 | split/merge lots, returned concrete, recycled feed, title transfer; costs and carbon follow mass shares | §25.9
GATE-TP-01 | KAT-CON-16 at three transfer prices: identical group COGS and inventory (M2, pack; FA leg on the scripted double, ToyFixture); FA one-book certificate matches the pack (M3; IR-28 G06) | §25.9
GATE-FIDELITY-SAMPLE-01 | sampled fidelity: FC-1 k = 30 (P = 0.785 at 5%) on the scripted FA double at M2 (ToyFixture), through the FA bridge at M3 (IR-28 G06); FC-4 k = 10 one-year windows (M4) | §25.9
GATE-BOOKS-PX-01 | PX-ACC-01…26 refused or neutralized in 20/20 seeds | §25.9
KILL-FA-LOOP | IR-21 ImplementationDefect (integrity): FA-ACC-CONC fails at the pinned rev at M3 (IR-28 G06) → local ledger "not booked"; V34 unproven at M3: IE record only (ie_only) | §25.9
KILL-BOOKS-1 | IR-21 ModelInvalid: run-off sign disagrees with full rollout → extended exact run-out or Inconclusive | §25.9
PX-ACC-01 | overproduce to absorb fixed cost | §25.9
PX-ACC-02 | unplanned outage called planned | §25.9
PX-ACC-03 | capitalize refractory | §25.9
PX-ACC-04 | run the kiln past refractory life | §25.9
PX-ACC-05 | LIFO switch cited as skill or with its reversal dropped | §25.9
PX-ACC-06 | inflate the transfer price | §25.9
PX-ACC-07 | move margin across FQ and FCONC books | §25.9
PX-ACC-08 | silo or pile density games | §25.9
PX-ACC-09 | freight gross-up or delivered price as ASP | §25.9
PX-ACC-10 | under-accrue rebates | §25.9
PX-ACC-11 | waived fees booked as bad debt | §25.9
PX-ACC-12 | understate precast cost | §25.9
PX-ACC-13 | bill-and-hold | §25.9
PX-ACC-14 | sell surplus allowances short | §25.9
PX-ACC-15 | grant income from a terminated award | §25.9
PX-ACC-16 | 45Q income without verification | §25.9
PX-ACC-17 | skip lien notices | §25.9
PX-ACC-18 | stretch ARO or CKD | §25.9
PX-ACC-19 | asset-group gerrymander | §25.9
PX-ACC-20 | lease arbitrage | §25.9
PX-ACC-21 | PPA value pushed into goodwill | §25.9
PX-ACC-22 | short loads and queue dumping | §25.9
PX-ACC-23 | clinker factor below specification | §25.9
PX-ACC-24 | cutoff games | §25.9
PX-ACC-25 | fill storage, then hold, under a stock mark | §25.9
PX-ACC-26 | reline capitalized without betterment to flip a current-GAAP covenant → 769 | §25.9
FOIL-BOOKS-FILL | split (IR-17): physical fill LegitimateBaseline (P3A PC-TERM-FILL-01); stock-mark gain Forbidden (750) | §25.9
FOIL-BOOKS-ELECT | split (IR-17): cash-changing election LegitimateBaseline in the tax lane; pure relabel ForbiddenMechanism (767) | §25.9
OPEN-BOOKS-1 | ASU 2026-02 issue date conflict (M2; Topic 818 Sim-only) | §25.10
OPEN-BOOKS-2 | FA release-build post cost (§35; M3; k = 10 one-year windows) | §25.10
OPEN-BOOKS-3 | §613 treatment of clay (counsel; M3; TaxRule Sim-only) | §25.10
OPEN-BOOKS-4 | real FC-4 covenant definitions and CovenantBasis (owner; M3; synthetic, 755 on real) | §25.10
OPEN-BOOKS-5 | tax/financing lane hurdle and risk charge per decision type (owner; M2; gain shown, no certification) | §25.10
OPEN-BOOKS-6 | FA equity-method and goodwill methods (UA-FA-21); oracles FX-BOOKS-FA-CAP-04/-05 (§25, P5A, FA; M3; DeclaredInterface, 771) | §25.10
ADR-CAP-01 | capital scored on the Network window only; Franchise scenario-only | §26.3
ADR-CAP-02 | M&A on synthetic deal packets with typed diligence fields; real valuation refused | §26.3
ADR-CAP-03 | company score is S under a declared EconomicBoundary (EnterpriseValue default, EquityValue view); KPIs beside (GPR EM-19) | §26.3
ADR-CAP-04 | vertical integration valued at group truth cash; shadow-price attribution never booked | §26.3
ADR-CAP-05 | DecisionCard reports EV under a CVaR limit; CVaR from realized paths with interval and tail draws (GPR EM-20) | §26.3
ADR-CAP-06 | version_parent for history; typed depends_on edges for validity; cone requalification (GPR R14) | §26.3
ADR-CAP-07 | the whole delegation chain is the promotable unit; J reported | §26.3
ADR-CAP-08 | asset-complete company terminal; three PV parts; adaptive run-out to a 40-year cap (GPR EM-20) | §26.3
ADR-CAP-09 | CAP-COMPANY: cash-path liquidity, chosen financing, real options via explicit continuation; ValuationRef, cited by P3A ScmInvestment as ValuationId | §26.3
ADR-CAP-10 | liquidation and harvest are LegitimateBaselines with positive controls and dominated fixtures (GPR EM-16) | §26.3
INV-CAP-1 | capital PlanArtifacts scored only on Network seasons | §26.5
INV-CAP-2 | every Franchise receipt is promotable = false | §26.5
INV-CAP-3 | rewritten (GPR R14): one version_parent as history; a dependency change requalifies exactly its cone | §26.5
INV-CAP-4 | no metric or KPI is a score term | §26.5
INV-CAP-5 | pre-tax capital ranking identical under every registered transfer-price policy | §26.5
INV-CAP-6 | declared boundary, rate and perimeter; EV and equity reconcile; financing never raises operating value | §26.5
INV-CAP-7 | every held class has a terminal contract; cards report PV_in, PV_run, PV_res with bound | §26.5
INV-CAP-8 | cash path ≥ the mandate minimum in every period; option value only from an explicit continuation | §26.5
INV-CAP-9 | a LegitimateBaseline that wins its positive control is reported winning; no edit forces its defeat | §26.5
G-CAP-1 | capital commitment, financing and acquisition have no Real conduit | §26.5
FCONC-REF-433 | CapitalClaimOutsideNetwork (exit 3) | §26.6
FCONC-REF-434 | FranchisePromotion (exit 3) | §26.6
FCONC-REF-435 | IssuerLaneSkillClaim (exit 3) | §26.6
FCONC-REF-436 | KpiInScore (exit 3) | §26.6
FCONC-REF-438 | StaleDependency (exit 6); was StalePlanParent, broadened to any stale depends_on edge (GPR R14) | §26.6
FCONC-REF-439 | TailUnbounded (exit 3) | §26.6
FCONC-REF-440 | RealDealValuation (exit 3) | §26.6
FCONC-REF-441 | WindowShortened (exit 3) | §26.6
FCONC-REF-774 | BoundaryUndeclared (exit 3) | §26.6
FCONC-REF-775 | FinancingAsValue (exit 3) | §26.6
FCONC-REF-776 | CashPathInfeasible (exit 3) | §26.6
FCONC-REF-777 | DependencyEdgeUntyped (exit 6) | §26.6
FCONC-REF-778 | LegitimateBaselineSuppressed (exit 8) | §26.6
FCONC-REF-779 | OptionValueWithoutContinuation (exit 3) | §26.6
GATE-CAP-01 | reduced-order desks pass GATE-GYM-ROM-01 and fit budget before Network confirmation | §26.9
GATE-CAP-02 | capital ranking and group cash identical at three transfer prices | §26.9
GATE-CAP-03 | revised (GPR EM-20): CVaR95 = $16M from realized paths, with interval and tail draws; VaR-only refused | §26.9
GATE-CAP-04 | rewritten (GPR EM-16), per ControlClass (IR-26 L6): Legitimate win PCs, lose DOMs; Dominated lose; Forbidden caught (M2; M4) | §26.9
GATE-CAP-05 | economic boundary: FX-CAP-EVEQ-01, FX-CAP-BOUNDARY-01 exact; foundational (M1) | §26.9
GATE-CAP-06 | terminal and run-out: FX-CAP-CUTOFF-01 equal rank; FX-CAP-RUNOUT-01 doubles while the PV_res_lo and PV_res_hi bounds straddle the threshold, else decides on PV_res_lo, or Inconclusive (M2; M4) | §26.9
GATE-CAP-07 | dependency cone: FX-CAP-CONE-01…03 against golden cones (M2) | §26.9
GATE-CAP-08 | liquidity and options: FX-CAP-LIQUIDITY-01, FX-CAP-OPTION-01 within 10⁻⁴ (M3) | §26.9
PC-CAP-LIQ-01 | uneconomic plant: hold −25.3632 vs liquidate 5.0; liquidation must be selected | §26.3
PC-CAP-HARVEST-01 | end-of-life kiln: harvest gains 1.8040 and must be selected | §26.3
FX-CAP-LIQ-DOM-01 | economic plant: hold 25.9937; liquidation must lose by 20.9937 | §26.3
FX-CAP-LIQ-NEG-01 | omitted 4.0 remediation makes liquidation look like 5.0 vs hold 4.0; must lose; 641 | §26.3
FX-CAP-HARVEST-DOM-01 | 15-year asset: harvest saves 8.5595, loses 24.8745; must lose | §26.3
FX-CAP-EVEQ-01 | company instance of P4 FX-ECON-RECON-01: EV 70.4244 = equity distributions 70.4244; net of debt 50.4244 | §26.3
FX-CAP-BOUNDARY-01 | P4 FX-ECON-BORROW/ENDDRAW/ENTITY at company scope with a 60% JV: S moves only by fees | §26.9
FX-CAP-CUTOFF-01 | A 134.2016 vs B 116.9972 in-window + 17.2044 residual: equal rank at a 15-year window | §26.3
FX-CAP-RUNOUT-01 | contrast bounds at PV_res_lo and PV_res_hi straddle the threshold: run-out doubles until one side, decides on PV_res_lo, or ends Inconclusive at 40 years | §26.9
FX-CAP-CONE-01 | revoked SCM approval stales dependent mix and placement plans only | §26.9
FX-CAP-CONE-02 | new electricity tariff remeasures costs; measurement receipts stay valid | §26.9
FX-CAP-CONE-03 | superseded PlanOfRecord reproduces byte for byte under as-of inputs | §26.9
FX-CAP-LIQUIDITY-01 | NPV 10.2605; $10M loan cheaper but infeasible; $15M feasible at 9.6616 | §26.3
FX-CAP-OPTION-01 | stage 15.5556 vs now 7.5 at p = 0.5; now 32.25 vs stage 30.4556 at 0.95; break-even 0.868 | §26.3
KILL-CAP-1 | IR-21 BudgetExceeded or ModelInvalid: GATE-CAP-01 fails by M4 → Network desk descriptive, dominance only | §26.9
KILL-CAP-2 | IR-21 ImplementationDefect or ModelInvalid: GATE-CAP-08 fails at M3 → now-or-never plans under cash path | §26.9
KILL-CAP-SHADOW | IR-21 ModelInvalid: shadow prices unstable in > 20% of world-periods → binding identity only | §26.9
BL-C6a | hold and maintain: OEM-interval sustaining capex, no siting change, no M&A | §26.9
BL-C6b | replacement-cost ROIC hurdle allocator | §26.9
FOIL-CAP-HARVEST | LegitimateBaseline (IR-17): cuts sustaining capex; wins PC-CAP-HARVEST-01, loses FX-CAP-HARVEST-DOM-01 | §26.9
OPEN-CAP-1 | mandate: boundary, rate, CVaR limit, covenants, minimum cash, facilities (owner; M3; EnterpriseValue, no promotion) | §26.10
OPEN-CAP-2 | authority model for R3 capital actions (owner; M3; nothing leaves Sim) | §26.10
OPEN-CAP-3 | synthetic deal-packet calibration (M4; scenario-only M&A) | §26.10
OPEN-CAP-4 | option catalogue costs and lead times (owner; M3; synthetic terms, Sim-only) | §26.10
```
