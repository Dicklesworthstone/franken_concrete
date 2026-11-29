# R4 — franken_accounting as FrankenConcrete's book of record, and the cement & concrete accounting pack

**Question.** How should FrankenConcrete (FCONC; crates `fconc-*`, binary `fconc`, refusals `FCONC-REF-nnn`) use franken_accounting (FA) as its book of record? What does FA provide at HEAD, what must a cement & concrete domain pack contain under current U.S. GAAP, SEC, tax and carbon-pricing rules, how does the bridge post, which metrics must the metric engine reproduce, and how does the gym score truth cash rather than reported profit?

**Pins read.**
- franken_accounting `a9b50b3e` (2026-11-28 13:24 −0500), which is HEAD. The working tree has local edits to 27 files (`git diff --stat`), including `README.md` (+8 lines) and `crates/fa-cli/src/cli.rs`. Every FA anchor below is therefore read with `git show a9b50b3e:<path>` or `git grep … a9b50b3e`. The plan is byte-identical to the working tree (`git diff --quiet`).
- franken_mining `a2fb2bc0`; its plan is clean against the pin.
- asupersync `22b64e628` (0.7.0).
- franken_aggregates and franken_forestry planning documents: working trees 2026-11-28 (not git repos).
- DR = `franken_concrete/deep-research-result-chatgpt.md` (wt 2026-11-28); DRP = `deep_research_prompt.md`.

**Method.**
- I re-verified every reused FA fact at `a9b50b3e` (read-only; no builds, no cargo). The starting maps were FAG R4 (`franken_aggregates/planning/research/R4_franken_accounting_and_aggregates_pack.md`, written at FA `455fd0fd`, one commit behind HEAD), FF R4 (at `86f817fa`) and FORL R3 (at `86f817fa`). §1.10 lists what changed.
- Three delegated agents read primary sources in this session: (a) Eagle Materials and Amrize filings; (b) Titan America, Cemex and CRH filings; (c) tax law, FASB, CARB, Canada and DOE. `www.sec.gov/Archives` refused the generic User-Agent (403), so the agents used byte copies of the same accession numbers from issuer IR sites or the Wayback Machine; `data.sec.gov` confirmed accession numbers. I spot-checked 24 quotes in the saved texts.
- Known answers were computed with exact rationals in `python3 -I` (script: `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-concrete/17817593-6063-4605-b28f-cb6731c9abcf/scratchpad/kat/kat_concrete.py`), rounded half-even to the cent only at presentation.
- The FASB Codification is paywalled. ASC paragraph text is FACT[U] unless an ASU PDF or a filing shows it.

**Labels.**
- **FACT**: verified by me, with an anchor.
- **FACT†**: verified on a primary source by a delegated agent in this session; not re-read by me.
- **FACT[U]**: cited but not verified.
- **DESIGN**, **HYPOTHESIS** (names its test), **TARGET**, **OPEN**.

Anchors: `repo/path:line @ <commit>` for git; `path:line (wt 2026-11-28)` for non-git trees; URL + access date for the web (all web access 2026-11-28). "FA:" abbreviates `franken_accounting/`; "plan" is FA's `COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENACCOUNTING.md`; "MP" is FM's plan.

---

## 0. Executive summary: the 20 most decision-relevant findings

1. **FA has no domain-pack concept, and no sibling ask has ever been filed with it.** FACT: `git grep -i "domain.pack" a9b50b3e` returns 0 files. The plan rules out "a tax engine or a GAAP interpreter" (plan:49 @ a9b50b3e). None of FA's 515 beads (242 closed, 146 in progress, 127 open) mentions `FD-FA`, `UA-FA`, `UA-AGG`, `fmine` or `fforest` (FACT, `.beads/issues.jsonl @ a9b50b3e`). DESIGN: the cement & concrete pack belongs wholly to FCONC; FM, FF, FAG and FCONC should file **one** consolidated ask set (§3.7).

2. **FA is RED and its scale is unproven, so FCONC posts monthly summaries, never tickets.**
   - FACT: README "Verified at 46e48c36102d (2026-11-23): RED" (FA:README.md:16 @ a9b50b3e); V34 Performance and V38 Real-book operability are UNPROVEN (plan:1598, :1602).
   - HYPOTHESIS (FM's linear writer model, MP:4704 @ a2fb2bc0): posting every ready-mix ticket for a 3,000-ticket/day network costs 4.34×10⁶ s of writer time in month 1 (ρ ≈ 1.68). Posting about 102 monthly summaries costs 945 s per year, and 17 h/month of controller review.
   - DESIGN: one summary per (book, entity, site-or-market, family, month); per-ticket posting is refused (FCONC-REF-503).

3. **FCONC reaches FA only as a subprocess.** FACT: FA pins asupersync `78b64636` = 0.5.0 (FA:franken-stack.lock:14–23 @ a9b50b3e); the suite's asupersync HEAD `22b64e628` is 0.7.0, 4,053 commits later (`git rev-list`). FM's own FA pin `41363acb` is 1,121 commits behind FA HEAD (franken_mining/franken-stack.lock:32–39 @ a2fb2bc0). DESIGN: `fa --json` subprocess plus a signed intent outbox, zero FA crates in any `fconc` lock, one suite-wide FA pin.

4. **FA cannot hold tons, cubic yards or allowances as balanced quantities. It can already certify truck-hours, load counts and allowance counts as statistical quantities.**
   - FACT: 13 units, with HOUR and EACH single-sided (FA:registries/units.toml:13–127 @ a9b50b3e).
   - FACT: "statistical accounts admit single-sided legs only in registered statistical quantity units" (FA:crates/fa-journal/src/post.rs:4101).
   - FACT: a book commits to its complete unit table at creation (README.md:486–492), and "post-genesis unit evolution" is still open (V12, plan:1576).
   - DESIGN: post statistical HOUR (truck-hours, drum hours) and EACH (loads, allowances by vintage) now. Ask for ST/TONNE/YD3/M3/GJ (UA-FA-1, P0) together with post-genesis adoption.

5. **Eight dimension kinds are enough if FCONC maps them deliberately. Only `fund` has closing semantics.**
   - FACT: the kinds are `cost_center, department, project, product, region, fund, grant, segment`; "a book has at most one dimension of each kind" (FA:crates/fa-model/src/ids.rs:442–444). Values are hierarchical (`parent`) with valid time (FA:crates/fa-journal/src/dimension.rs:1–26, 68–80).
   - FACT: only `fund` is special-cased in year-end closing (FA:crates/fa-journal/src/closing.rs:7, 869); `grant` appears nowhere in kernel code.
   - DESIGN (a departure from FM and FAG, which ban both): `region` = state › market › site › line (kiln, finish mill, batch plant); `cost_center` = process stage; `product` = cement type or mix family; `project` = AFE, kiln campaign or precast contract; `segment`; `department` = commercial channel; `grant` = government award (DOE, 48C, 45Q, state). `fund` is never used.
   - Truck, mix design, job and tax jurisdiction stay in FCONC subledgers (UA-FA-9).

6. **The external-subledger seam works, but its CLI drops every dimension except entity and party.**
   - FACT: the protocol is `fa subledger detail` → `fa document add --kind Workpaper` → independent `Reviewed` attestation → `fa subledger feed` → `verify-feed` → `reconcile-feed` (FA:crates/fa-cli/src/external_subledger.rs:15).
   - FACT: CLI rows admit only `source_digest, account, side, amount, entity, party` (same file :104–115), although the kernel struct carries `dimensions` (FA:crates/fa-journal/src/external_subledger.rs:44–52).
   - DESIGN: interim `PostEntry` summaries with full dimensions, with FCONC enforcing the detail fold. UA-FA-2 is P0 and cheap.

7. **Consolidation is a read over one multi-entity book, so FCONC computes the cement→ready-mix and aggregates→ready-mix eliminations itself.**
   - FACT: atomic intercompany pairs now post in one complete entry (`intercompany_pairs`, FA:crates/fa-cli/src/cli.rs:8615–8616; FA:crates/fa-journal/src/intercompany.rs:1–10).
   - FACT: `fa consolidate` posts nothing; unrealized profit in inventory is "not eliminate[d] yet"; goodwill is "not modeled yet"; multi-parent ownership is refused; cross-book consolidation "stay[s] with fa-76hy" (FA:crates/fa/src/consolidation.rs:1–20, 206, 209, 357–367).
   - KAT-CON-16 (FACT, computed): consolidated COGS is **543,627.00** and inventory **60,403.00** at transfer prices of $120, $155 and $190/t, while the cement segment margin moves from 595,970.00 to 1,295,970.00.

8. **FA implements none of the standards this industry needs, by design.** FACT: no code or registry implements ASC 606, 842, 410, 360, 805, 326 or 740. ASC 606 appears only in test fixtures (FA:crates/fa/tests/restatement_case.rs:2449); "Impairment" is explicitly not an asset-schedule kind (FA:crates/fa-model/src/asset_cost.rs:261). DESIGN: every standard is a pack part with a versioned, approved policy object (§2.4).

9. **Freight is presented five different ways across the five issuers, so no price metric is comparable without a typed basis.**
   - Eagle elects freight as a fulfillment activity, books $215.1M gross in revenue and COGS, and reports ASP "Net of freight" (FACT, Eagle 10-K FY2026 text lines 2881–2882, 1539).
   - Amrize treats freight as fulfillment cost in cost of revenues (FACT†); its cement price has no freight footnote, while aggregates price is "excluding freight revenues" (FACT, Amrize 10-Q line 4516).
   - Cemex puts finished-product freight in "distribution expenses" below gross profit (FACT†).
   - CRH puts "haulage costs" in SG&A (FACT, CRH 10-K line 953).
   - Titan puts freight in COGS (FACT†).
   - DESIGN: `PriceBasis {MillNetFob, NetOfBilledFreight, NetOfFreightCost, Delivered}` is a type; mixing bases is a refusal.

10. **Published unit metrics do not always reproduce from the issuer's own tables.**
    - Eagle's cement "Operating Margin, per ton" reproduces: 328,306/7,471 = 43.944 (FACT, Eagle lines 1465–1545).
    - Eagle's "Average Net Sales Price" of $155.18 does not. The best candidate, (1,299,383 − 36,011 − 81,822)/7,471, gives $158.15, and its rounding interval [158.1407, 158.1623] excludes the reported value (KAT-CON-25).
    - Amrize's 17.3 Mt × $171.36 = $2,964.5M is $565.5M below its $3,530M cement product-line revenue, because volumes and prices "exclude trading" (FACT, Amrize 10-Q lines 1295–1325, 4513).
    - DESIGN: never derive price from revenue ÷ tons; use MP's five-state identity classification (§4.4).

11. **Units differ across issuers: short tons, metric tons, yd³ and m³.** Eagle and Titan report short tons (FACT); Cemex reports metric tons, "One metric ton equals 1.102 short tons" (FACT, Cemex 20-F line 363); Amrize does not say (FACT†, searched). Ready-mix is in yd³ at Eagle and Titan and in m³ at Cemex (FACT†). DESIGN: every quantity Claim carries `TonBasis` and `VolumeBasis`.

12. **None of the five issuers uses LIFO, and only two disclose how cement inventory is measured or absorbed.**
    - Eagle uses "lower of average cost … or net realizable value", with clinker "based on measured volumes … converted to tonnage using standard inventory density factors" (FACT†). Amrize uses weighted average (FACT†), Titan weighted average with "normal operating capacity" overhead allocation (FACT, Titan 20-F lines 10652–10653), Cemex weighted average (FACT†), and CRH FIFO or weighted average (FACT†).
    - DESIGN: `SurveyPolicy` and `NormalCapacityPolicy` are pack-defined objects. LIFO stays available because FA admits it for US-GAAP and US-TAX and refuses it for IFRS (FA:registries/lot_laws.toml:25–34).

13. **Kiln refractory is a live EBITDA lever, and no sampled issuer says it capitalizes it.**
    - Eagle: "Annual maintenance is expensed as incurred" (FACT†). Amrize, CRH and Cemex also expense (Cemex: "Periodic maintenance of fixed assets is expensed as incurred", FACT, Cemex line 22413). Titan derecognizes replaced components under IFRS (FACT†).
    - KAT-CON-06: a $4.8M relining every 24 months has the same four-year total either way ($9.6M), but capitalizing it raises EBITDA by $4.8M in each outage year.

14. **Allowance accounting has a final U.S. standard: ASU 2026-02 (Topic 818).** FACT (`storage.fasb.org/ASU 2026-02.pdf`, saved text lines 201, 300, 729):
    - PBE effective date: annual periods beginning after 2027-12-15.
    - Regulator-granted credits are measured at transaction cost; compliance credits are held at cost and "not tested for impairment".
    - The obligation is measured at the carrying amount of credits held, plus fair value for the unfunded part.
    - California: the cement benchmark is "0.742 Allowances / Short ton of adjusted clinker and mineral additives produced" (FACT, 17 CCR 95891 via LII), with a 100% assistance factor through 2030 (FACT†). The program is extended to 2045 as "Cap-and-Invest" (FACT†, AB 1207), and the 2026 amendments, effective 2026-09-01, change the unit to finished cement (FACT†).
    - KAT-CON-09: compliance expense **$9,090,688.00**.

15. **Canadian industrial carbon pricing is per tonne over an output-based standard, and the price paths differ by province.** FACT (GGPPA Schedule 4; SOR/2019-266 Schedule 1 item 7):
    - The federal price is 95 (2025), 110 (2026) and 170 (2030) $/t.
    - Cement standards are 0.799 t/t clinker and 0.733 t/t grey cement, with a 1% tightening rate.
    - Ontario EPS is $95 in 2026 (FACT†). Alberta TIER is $95 in 2026 and $100 in 2027 under the 2026-05-15 Canada–Alberta implementation agreement (FACT†). B.C. follows the federal path (FACT†). Quebec's SPEDE revision is proposed; final adoption is unverified.
    - KAT-CON-10: the same 40,300 t excess costs CAD 4,433,000.00 under the federal price and CAD 3,828,500.00 under TIER.

16. **Credits and grants survived OBBBA, but the money is scarce and revocable.** FACT† (U.S. Code release point 119-149; IRS Ann. 2025-23; DOE):
    - §45Q pays $85/t with prevailing wage. Equipment placed in service after 2025-07-04 gets utilization parity, there is a new foreign-entity bar, and the begin-construction deadline stays 2033-01-01.
    - §48C's $10B is allocated over two rounds, and revoked credits no longer recycle.
    - ASU 2025-10 (Topic 832, December 2025) requires grants to be "probable" and offers a choice between deferred income and cost accumulation; PBEs adopt for annual periods beginning after 2028-12-15 (FACT, saved text lines 162, 177, 229).
    - DOE terminated 24 OCED awards on 2025-05-30 (FACT†). A secondary source says these include the Brimstone, Sublime, National Cement Lebec and Heidelberg Mitchell cement projects.
    - DESIGN: grant cash carries a sealed termination or clawback hazard in the gym.

17. **Cement-grade limestone gets 14% percentage depletion, but mining income stops at the kiln feed.**
    - FACT†, IRC §613: §613(b)(7) gives 14% to limestone, calcium carbonates and dolomite, and 5% when they are used as aggregate. Shale is 5%. §613(c)(4)(F) ends mining at "the introduction of the kiln feed into the kiln", and calcining is not mining (§613(c)(5)). §613(a) caps the deduction at 50% of taxable income from the property. Nothing in P.L. 119-21 touches §613.
    - Eagle reports "Statutory Depletion in Excess of Cost (10,079) (1.9)%" (FACT, Eagle lines 3968–3972); Amrize reports (1.1)% against a Swiss 8.5% base (FACT†).
    - KAT-CON-22: the 50% cap binds at $4,375,000.00.

18. **The gym scores harness truth cash, never FA-reported profit.**
    - DESIGN: S = Σ d(t)·truth cash + d(H)·[sealed mark − sealed liabilities].
    - Eight invariance detectors flip one policy object while holding decisions fixed: absorption, LIFO/FIFO, transfer price, capitalization, grant presentation, allowance model, lease classification and PPA allocation. Pre-tax truth cash must be bit-identical. After-tax cash may differ only by registered tax-conformity effects, such as LIFO conformity (KAT-CON-05: $16,800.00 of tax deferred at 21%).
    - Twenty-four concrete exploits, PX-CON-01…24, each have a harness response (§5).

19. **FA already leaves an audit trail for policy games.** FACT:
    - Profiles are Human, Agent and System, and the Agent profile "never writes trunk, never approves" (FA:crates/fa-policy/src/capability.rs:482–490); trunk writes by an Agent are refused with FA-REF-013 (FA:registries/refusal_catalog.toml:127).
    - A lot-policy change needs "two independent approvals over the retained exact proposal" (FA:registries/verbs.toml:106).
    - A LIFO↔FIFO switch therefore cannot be made silently in FA. It still moves reported profit, which is why the gym ignores reported profit.

20. **The owner's deep research is thin on accounting.** DRP:283 asked about inventory absorption, shutdown costs, depletion, leases, acquisition adjustments, goodwill, environmental liabilities, closure obligations and maintenance-vs-growth. DR answers with transfer pricing (DR:246) and replacement-cost ROIC (DR:127) only (FACT). Two of its illustrative numbers do not reproduce from the stated inputs:
    - DR:81's adverse fleet is 45.7 → 46 trucks, not 48;
    - DR:111's "$99/load" congestion case has inputs that are not stated (OPEN).

    Its base cases do reproduce exactly: DR:79, DR:111 base, DR:115 and DR:123 (KAT-CON-00).

---

## 1. franken_accounting at `a9b50b3e`

### 1.1 Maturity and scale

| Fact | Anchor | Label |
|---|---|---|
| README verified status: "Verified at 46e48c36102d (2026-11-23): RED" | FA:README.md:16 @ a9b50b3e | FACT |
| Latest plan refresh: "Qualification remains open"; Tier 1 note records an MCP Clippy error and an unrun workspace test step | plan:1287, :1343 | FACT |
| 31 crates; 1,177,639 Rust lines; 7,530 test attributes; 3,405 commits | `git ls-tree`, `git grep -c` @ a9b50b3e | FACT |
| V07 close orchestration PARTIAL; V09 `Recognize` multi-period remains; V13 external detail acceptance remains; V19 SoD PARTIAL (keyless `--as` bypass); V27 multi-book PARTIAL; V34 and V38 UNPROVEN; V37 lots/assets PARTIAL | plan:1571, :1573, :1577, :1583, :1591, :1598, :1602, :1601 | FACT |
| 89 verbs, 138 MCP tools, 304 robot events; 71 Lantern procedures; 83 invariant clauses (75 live, 8 dormant); 157 refusal codes + 2 reserved | FA:registries/{verbs,procedures,invariants,refusal_catalog}.toml @ a9b50b3e (counted `[[verb]]`, `[[mcp.tool]]`, `[[event]]`, `[[procedure]]`, `[[clause]]`, `[[refusal]]`) | FACT |

### 1.2 Architecture and subsystem names

| Subsystem | Role | Plan § (line) | Status for FCONC |
|---|---|---|---|
| Folio | Posting kernel, balance law, registers as folds, subledgers | §5 (:405) | Existing; the core FCONC uses |
| Abacus | Exact money, rounding, allocation, FX, quantities | §6 (:515) | Existing; quantities limited to 13 units |
| Almanac | Time, calendars, period states, close | §7 (:557) | Existing; CloseRun PARTIAL |
| Palimpsest | Amendments, restatements, supersession | §8 (:607) | Partial (V06) |
| Docket | Evidence, provenance, custody | §9 (:668) | Existing; 22 document kinds |
| Canon | Posting rules and typed intents | §10 (:700) | Account determination only |
| Lantern | Forensic and audit analytics | §11 (:769) | 71 procedures |
| Statements and Concordat | Reports, multi-book, FX, consolidation | §12 (:829) | Single-book consolidation |
| Notary | Proofs, `.fab` bundles, `fa-verify` | §13 (:857) | Existing |
| Steward | Governance, capabilities, SoD | §14 (:895) | Partial (V19) |
| Teller | API, CLI, MCP, `fad` | §15 (:925) | Existing |

All rows FACT (plan headings @ a9b50b3e).

### 1.3 The domain-pack mechanism: there is none, so a pack is what the client ships

**FACT.** FA "is the *mechanical* layer … never silently applies a judgment (it never auto-balances, never picks an account …)" (plan:45). No pack or plugin code exists (`git grep`, §0 item 1).

**How the siblings specify packs** (FACT, read at their trees):

| Sibling | Pack | Anchor |
|---|---|---|
| FrankenMining | 17 parts in `fmine-acctpack`, plus `fmine-metalacct`, `fmine-metrics` and `fmine-fa-bridge` (only `fmine-metrics` exists in code: 1 of 44 crates) | MP:4439–4471 @ a2fb2bc0; `git ls-tree a2fb2bc0 crates/` |
| FrankenForestry | ADR-ACCT-01…10, GATE-FA-01/02, UA-FA-1…8 | franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:225–234, 5036–5091, 5187–5193 (wt 2026-11-28) |
| FrankenAggregates | 20 parts, KAT-AGG-01…16, UA-AGG-1…15 | franken_aggregates/planning/research/R4_franken_accounting_and_aggregates_pack.md:799–1016 (wt 2026-11-28) |
| None of FF, FAG, FORL, railroads, pipelines or chemistry | No code at all (`crates/` absent) | `/bin/ls` (wt 2026-11-28) |

**What a pack consists of** (DESIGN, as in FAG R4 §2.3):
1. A chart spec and dimension map, applied by schema-control intents.
2. Canon account-determination rules and `StatementDefinition`s.
3. Engines that compute every amount, because Canon can only add, subtract and scale by a constant (FACT, FA:crates/fa-canon/src/ir.rs:60–83). Rules produce only `Original | Adjusting` (:185).
4. The bridge.
5. Controls over certified reads.
6. Upstream asks, each with an interim posture.

**Extension points with no FA change** (FACT, verbs at verbs.toml @ a9b50b3e):
- chart accounts (`fa chart import|open|role|lot-policy`), with contra accounts via `normal_balance` (verbs.toml:106);
- dimension values, requirements and constraints (`fa dimension add|require|constrain`, verbs.toml:889);
- parties and entities, with 10 relationship bases including `joint_venture` and `common_control` (FA:registries/relationship_bases.toml:45, 73);
- Canon rules;
- statement definitions (`fa statement define|activate`, two-person activation);
- lot policies;
- straight-line asset schedules;
- recurring schedules;
- capabilities;
- documents and attestations.

**Needs an upstream change:** units, conversion laws, rounding laws, reason codes, document kinds, dimension kinds, event kinds, instrument kinds, procedures and limits (FACT: all are compiled registries under `registries/`).

### 1.4 asupersync pin and subprocess posture

| Fact | Anchor | Label |
|---|---|---|
| FA pins asupersync `78b64636…` `=0.5.0`, transitively through frankengraphdb `1f854205` | FA:franken-stack.lock:14–32 @ a9b50b3e; FA:Cargo.toml:64 | FACT |
| fastmcp-rust `=0.12.0` is patched to the same asupersync "so the graph holds one asupersync package id" | FA:franken-stack.lock:50–58 | FACT |
| Toolchain is `nightly-2026-08-31` (the working tree edits only components) | FA:rust-toolchain.toml @ a9b50b3e | FACT |
| asupersync HEAD `22b64e628` is 0.7.0, and `78b64636` is its ancestor 4,053 commits earlier | asupersync `git merge-base --is-ancestor`, `rev-list --count` | FACT |
| `fad serve|status|stop` is "the only long-running process; `fa` auto-routes to it" | plan:985 | FACT |
| A second writer is refused: FA-REF-018 `LEASE_HELD`, exit "conflict" | FA:registries/refusal_catalog.toml:168–172 | FACT |
| Time ticks come only from source 0, `DaemonClock`; other sources are `unsupported_source` | FA:crates/fa-time/src/instant.rs:209, 239 | FACT |
| Scheduled reversals mint at "the first tick whose civil date … is on or after `reverse_on`" | FA:crates/fa-journal/src/schedule.rs:1–20 | FACT |

**DESIGN (ADR-FCONC-ACCT-01).** FCONC never links an FA crate. `fconc-fa-bridge` calls `fa --json` as a subprocess (or through `fad`) and keeps a signed intent outbox carrying identical bytes and keys (MP:4308 @ a2fb2bc0). INV-FCONC-ACCT-1: no `fconc-*` dependency closure contains an `fa`/`fa-*` package, checked in CI as in FF GATE-FA-02.

**DESIGN (gym time).** FA never auto-reverses or auto-recurs at simulated dates, because it takes time only from the daemon clock. The bridge therefore posts every reversal, depreciation and amortization explicitly per period; this follows FORL R3's rule (franken_oil_refining/planning/research/R3_accounting_fit.md:559 (wt 2026-11-28)). UA-FA-14 asks for a non-attesting simulation clock for scratch books.

### 1.5 Ledger primitives that matter for cement and concrete

| Primitive | At HEAD | Anchor | Label |
|---|---|---|---|
| Amount | `{unit, mantissa: i128}`; floats banned; overflow refused | plan:359; FA:crates/fa-money/src/amount.rs (FAG R4 E12, re-read) | FACT |
| Units | 13: USD, EUR, GBP, JPY, CHF, CAD, AUD, KWD, BTC, ETH, SHARE, HOUR (single-sided), EACH (single-sided) | FA:registries/units.toml:13–127 | FACT |
| Conversion laws | HoursToDays8h, Days8hToHours, TroyOuncesToGrams, AvoirdupoisOuncesToGrams, GramsToKilograms, ShareSplit2For1, EachToDozen, DozenToEach. The codes DAY, XAU_OZ, OZ, GRAM, KG and DOZEN are not units | FA:registries/conversion_laws.toml:17–112 | FACT |
| Account types | Asset, Liability, Equity, Revenue, Expense, Memo, **Statistical**, OffBalance | FA:registries/account_types.toml (Statistical :69) | FACT |
| Account roles | 17, incl. `inventory`, `fixed_asset`, `intercompany`, `intercompany_activity`, `investment_in_subsidiary`, `noncontrolling_interest` | FA:registries/account_roles.toml (inventory :58) | FACT |
| Dimensions | 8 kinds plus `legal_entity` and `party`; hierarchical values with valid time; account requirements (FA-REF-005); allowed/forbidden value sets; ≤64 dimensions per leg | ids.rs:442–444; dimension.rs:1–26; FA:registries/limits.toml:73–74 | FACT |
| Event / instrument kinds | 8 event kinds (Sale … Depreciation) with no Custom; 9 instrument kinds incl. `Lease` and `Contract`, with no FixedAsset | FA:crates/fa-model/src/rea.rs:99–110, 707–716 | FACT |
| Lot laws | FIFO, LIFO (admitted US-GAAP and US-TAX; refused IFRS per IAS 2.25; cites IRC §472), SpecificId, WeightedAverage | FA:registries/lot_laws.toml:14–56 | FACT |
| Allocation laws | LargestRemainder, ProRataResidualToNamed, Waterfall, Tiered, EqualSplitResidualFirst, ByUnitsThenValue | FA:registries/allocation_laws.toml:8–63 | FACT |
| Rounding laws | 9 (HalfUp … AwayFromZero); no tax-authority regime law | FA:registries/rounding_laws.toml:11–52 | FACT |
| Asset schedules | "Source-bound finite straight-line depreciation and amortization", ≤1,200 periods, kinds Depreciation and Amortization; "Immutable terms cannot be amended" | FA:crates/fa-model/src/asset_cost.rs:1–6, 18, 22–29; FA:crates/fa/src/asset_cost.rs:81–82 | FACT |
| Depletion / UoP | None in code or registries (hits only in Enron oracle case data) | `git grep -i depletion a9b50b3e -- crates registries` | FACT |
| Typed invoices | Separately declared `tax_amount` and `tax_account`; "no rate or tax treatment is inferred". Inventory lines "derive quantity relief and cost of goods sold from retained acquisition lots"; `--due-date` journals one maturity | README.md:519–524; FA:registries/verbs.toml:280 | FACT |
| Limits | 4,096 legs per entry, 8,190 batch entries, 16 CloseRun tasks; external feed ≤128 rows, ≤32 legs, ≤8,192 bytes | FA:registries/limits.toml:25–26, 100–101, 200–201; FA:crates/fa-journal/src/external_subledger.rs:38–40 | FACT |
| Chart template | `us-gaap-smb` has 52 accounts (one Inventory leaf 1300; Freight-in 5100; no contract assets, ARO or allowances) | FA:templates/charts/us-gaap-smb.json @ a9b50b3e | FACT |
| Intents | `PostEntry`, `PostBatch`, `RecordEvent`, `RecordInvoice/Bill`, `Apply*`, `Accrue/Defer`, `Reclass`, `Reverse/Replace`, `Allocate`, `Revalue/Translate`, `Depreciate/Amortize`, chart, period and case controls, `RunClose`, branches | plan:710–731 | FACT |

### 1.6 `.fab` bundles and `fa-verify`

- FACT (plan:871). A bundle holds:
  - the manifest;
  - in-scope entries and their provenance closures;
  - inclusion proofs against a signed checkpoint;
  - register cells and fold proofs;
  - statement rows and certificates;
  - findings and `MANIFEST.md`.

  Bundles are deterministic. Producer and time sit in a detached `ProductionReceipt`.
- FACT (plan:869): the journal accumulator is an MMR whose leaves are `BLAKE3("fa:acc-leaf:v1" ‖ …)`.
- FACT (plan:879): `fa-verify` allows only `std` and "carries its own several-hundred-line BLAKE3".
- FACT (verbs.toml `bundle`): `fa bundle produce` exports a certified trial balance, financial statements, open items, cost-basis lots, aging, roll-forwards and AR/AP reconciliations.
- FACT: V16 is PARTIAL (plan:1580).

**FCONC uses (DESIGN).**
- Lender covenant packs: leverage and EBITDA from certified rows.
- JV partner statements, such as a Texas-Lehigh-style 50% JV where the partner gets its share.
- Frozen populations for auditors.
- Bond and surety packages for reclamation assurance.
- DOE grant cost reports.
- Customer audit of freight and fuel surcharges.
- Gym receipts: the episode book's bundle is the auditable record that the agent's books were kept honestly (§5.1).

### 1.7 Close process, workpapers and human review

| Mechanism | At HEAD | Anchor | Label |
|---|---|---|---|
| CloseRun | Reviewed drafts become durable tasks; DAG readiness; atomic completion receipts; resume after crash; combined rehearsal (`close dry-run --run … --certify`); ≤16 tasks and one terminal transition | README.md:933–1080; plan:591 | FACT |
| Close coverage | "The system does not yet generate the complete bank, accrual, depreciation, revaluation, allocation or statement-package checklist" | README.md:1056–1058 | FACT |
| External feed | Detail → Workpaper (MIME `application/vnd.franken.subledger-detail.v1`) → independent `Reviewed` attestation → `subledger feed --document D:<oid> --date --key` | FA:crates/fa-cli/src/external_subledger.rs:15; FA:crates/fa-journal/src/external_subledger.rs:37 | FACT |
| Fold rule | The summary must equal "the complete gross detail fold by account, unit, side and dimensions" | FA:crates/fa-journal/src/external_subledger.rs:341–345 | FACT |
| Independence | The review must be `Reviewed` by a principal ≠ `document.retrieved_by`, and that is the whole kernel test | same :354–362 | FACT |
| Profiles | Human; Agent ("Branch-confined: never writes trunk, never approves, closes, reopens, restates, issues capabilities, changes rules or schema, or erases"); System | FA:crates/fa-policy/src/capability.rs:482–490 | FACT |
| Templates | Agent, Preparer, Approver, Controller, Auditor, Regulator, Investigator, Receiver, Production, Witness | same :170–181 | FACT |
| Agent → trunk | FA-REF-013 `AGENT_TRUNK`, exit "safety"; the fix is a draft promoted by a Human holding approve | FA:registries/refusal_catalog.toml:127 | FACT |
| Feed refusal | FA-REF-192 `EXTERNAL_SUBLEDGER`; an already-summarized batch is retried with its original key | FA:registries/refusal_catalog.toml:1221 | FACT |
| Fixture honesty | "approval principals are same-harness fixture roles, not independent human audits" | README.md:748 | FACT |
| Engagements | `fa engagement`, `fa adjustment propose|book|pass` (materiality parameters journaled; judgments outside) | verbs.toml (`engagement`, `adjustment`); plan:57 | FACT |

**DESIGN (review in the gym).** In Sim, a world-owned **Referee** principal holds the review and approve capabilities, and outputs are labelled "referee-reviewed; not human-audited". The scored agent holds only Agent/Preparer capabilities. This is FAG R4 §3.4 verbatim in spirit. In Shadow and Real, named humans review, and Real requires V19 to close.

### 1.8 Multi-entity consolidation, intercompany and transfer pricing

| Capability | At HEAD | Anchor | Label |
|---|---|---|---|
| Group book | Several legal entities sharing the functional unit; balance law per (unit, legal_entity) | FA:crates/fa/src/consolidation.rs:1–8 | FACT |
| Consolidation run | Read only, "Nothing is posted"; eliminations, NCI and equity proof from `OWNS` edges and roles; single-parent forests including partly owned intermediates | same :9–20 | FACT |
| Unrealized profit in inventory | Not eliminated ("fa-76hy") | same :206 | FACT |
| Goodwill / pre-acquisition retained earnings | Not modeled | same :209 | FACT |
| Multi-parent | Refused ("one group parent per subsidiary") | same :357–367 | FACT |
| Intercompany pairs | One complete entry declares `intercompany_pairs` (pair_key, left_leg, right_leg) in the base unit and distinct entities; retries and reversals inherit | FA:crates/fa-cli/src/cli.rs:4232–4241, 8615–8616; FA:crates/fa-journal/src/intercompany.rs:1–10 | FACT |
| Registry drift | `invariants.toml` still marks clause `declared-pairs` dormant: "No kernel path declares or matches a pair yet" | FA:registries/invariants.toml:1081–1082 | FACT (stale registry text) |
| Cross-book / FX | One functional currency per book (plan:55). Translation and remeasurement are "review calculations only — they publish nothing" | FA:crates/fa/src/fx_translation.rs:12–17 | FACT |
| Book-to-book | `fa recon book-to-book`; adjustment layers PARTIAL (V27); reason codes are a closed enum of nine | FA:crates/fa-statements/src/concordat.rs:45–64; plan:837 | FACT |
| Transfer pricing | No transfer-pricing concept; FA records whatever price the intent carries | `git grep -i "transfer pric"` = 0 files @ a9b50b3e | FACT |

**Consequences (DESIGN).**
- **US group in one multi-entity USD book.** This covers CementCo, RMXCo, PrecastCo, TerminalCo and QuarryCo. Intra-group cement sales post as intercompany pairs in one entry. The pack computes unrealized profit in inventory (UPI) and posts it in a consolidation layer that cites the FA consolidation certificate, following FF ADR-ACCT-09.
- **Canadian subsidiaries get their own CAD books.** FCONC computes translation and CTA by calling FA's certified translation calculation (it publishes nothing) and posts the result in the consolidation layer.
- **Aggregates → ready-mix across projects.** FAG's book and FCONC's book are separate books. FCONC reconciles both sides from the two FA certificates and computes the elimination (KAT-CON-17) until fa-76hy lands. FCONC never writes in FAG's project or books.

### 1.9 Standards coverage matrix

| Topic | FA today | Status | FCONC part (§2) |
|---|---|---|---|
| Inventory costing | Lot laws, `fa dispose`, invoice lot relief, lot-policy dual approval; needs quantity units for tons | Partial | P1, P2 |
| ASC 606 | Invoices, open items, `Accrue`/`Defer`; no contracts, POs, variable consideration or `Recognize` (V09) | Missing → pack | P9–P12 |
| ASC 842 | `InstrumentKind::Lease` only; no ROU or liability mechanics | Missing → pack | P15 |
| ASC 410 ARO | Nothing; `Accrue` and `PostEntry` only | Missing → pack | P5, P6 |
| ASC 360 impairment | Nothing; `fa scenario` can rehearse | Missing → pack | P17 |
| ASC 805 | `fa allocate` (`ProRataResidualToNamed`) for residual goodwill; no fair-value or DTL logic | Partial (mechanics only) | P18 |
| CECL (ASC 326) | Contractual aging (`aging.open_items`), `--due-date`, allowance account in template (1250) | Partial (aging only) | P14 |
| Tax | Declared tax lines; tax books as `AdjustmentLayer` (V27 PARTIAL); 9 fixed reason codes | Partial | P19 |
| Segment reporting / non-GAAP | `segment` dimension; `StatementDefinition` `Custom`; no ratio metrics | Partial | P20 |
| Emissions allowances (ASU 2026-02) | EACH statistical counts; no allowance unit or document kind | Partial | P7 |
| Government grants (ASU 2025-10) | `grant` dimension; no grant law | Partial | P8 |

FACT for the "FA today" column (anchors in §1.5–1.8; standards search: `git grep -E 'ASC (606|842|410|360|805|326|740)' a9b50b3e -- crates registries` finds only test text). The "FCONC part" column is DESIGN.

### 1.10 Delta against the sibling maps (re-verified at `a9b50b3e`)

| Sibling claim | At HEAD | Label |
|---|---|---|
| Robot envelope `{v, event, book, coordinate, data, certificate, warnings, next_actions}` (FAG R4 §2.1, plan:2860) | The registry envelope adds `authority` (FA:registries/verbs.toml:35); the plan text lacks it | FACT (correction) |
| Ordinary `fa post` legs take dimensions, citing README.md:2566 (FAG R4 E23) | That README line is in the 1.0-target half (TL;DR starts at README.md:2418). The present-tense anchor is verbs.toml:889 | FACT (better anchor) |
| "Never `fund` or `grant`" (MP:4299; FAG R4 §3.6) | Only `fund` has closing semantics (closing.rs:7, 869); `grant` is unused in the kernel | FACT (nuance; §2.3 uses `grant`) |
| No intercompany posting path | Atomic `intercompany_pairs` posts (cli.rs:8615); registry clause stale | FACT (update) |
| V23 "132 MCP tools"; V24 "refusal catalog (155 codes)" (plan:1587–1588) | 138 `[[mcp.tool]]` rows; 157 refusals + 2 reserved | FACT (plan scoreboard stale) |
| "No Contra account type" (FORL R3:166) | True; contra leaves use `normal_balance` (verbs.toml:106) | FACT |
| FX translation planned | Implemented as certified review calculation, not posting (fx_translation.rs:12–17) | FACT (nuance) |
| Everything else in FAG R4 §2.1: units, dimensions, Canon, limits, feed whitelist, review rule, consolidation, reason codes, lot laws, asset schedules, no depletion | Unchanged | FACT |

---

## 2. The cement & concrete domain pack (DESIGN unless labelled)

### 2.1 Doctrine (adopting MP §21.1, FF §25, FAG R4 §3.1)

- **D-1.** FA is the only book of record. FCONC never displays a balance as authoritative; it cites an FA certificate (G-CONC-1, the analogue of G-BULL-1).
- **D-2.** FCONC owns physical and commercial truth: BOLs, batch tickets, silo surveys, kiln logs, lab certificates, mix versions, truck-hours, emissions, reserves, estimates.
- **D-3.** There is no second posting universe. Detail stays in FCONC subledgers and enters FA as reviewed, Merkle-committed summaries.
- **D-4.** Every judgment is a named, versioned `PolicyObject` with an approver (§2.4). A computation that needs a missing object is refused (FCONC-REF-505).
- **D-5.** Agents prepare. In Shadow and Real, humans review and approve. In Sim, the world's Referee does.
- **D-6.** Tax and carbon rules are typed and dated. A FACT[U] rule runs only in Sim.
- **D-7.** Gym scores come from harness truth ledgers. Reported profit is a graded output, never the objective (§5).

### 2.2 Crates

| Crate | Owns | Talks to FA? |
|---|---|---|
| `fconc-tickets` | Bulk BOL register, ready-mix batch/delivery tickets, fees, credit memos, cutoff | No |
| `fconc-invacct` | Production cost (quarry → raw meal → clinker → cement), absorption, surveys, NRV, lots | No |
| `fconc-assetacct` | PP&E, kiln campaigns and refractory, spares, depletion, stripping, ARO, CKD, leases, impairment | No |
| `fconc-revacct` | Rebates, variable consideration, precast contracts (over time), bagged returns and chargebacks | No |
| `fconc-credit` | Credit limits, lien and bond deadlines, joint checks, retainage, CECL inputs | No |
| `fconc-carbon` | Allowances and offsets (CARB, OBPS, EPS, TIER, B.C., Quebec), 45Q, grants | No |
| `fconc-tax` | §611–613, §263A, §168(k), §45Q/48C, ASC 740 schedules, state and Canada | No |
| `fconc-sustain` | GHGRP Subpart H, clinker factor, EPD GWP; never posts money | No |
| `fconc-acctpack` | Chart spec, dimension map, Canon rules, StatementDefinitions, policy objects, close orchestrator, controls | No (emits intents) |
| `fconc-metrics` | Metric registry and engine (§4) | Reads certificates via the bridge |
| `fconc-fa-bridge` | Subprocess, outbox, slot automaton, pin digests, exit translation | **Only FA client** |

### 2.3 Dimension map and chart

**Dimensions.** There are 8 kinds, plus `legal_entity` (which balances) and `party`.

| FA dimension | FCONC meaning |
|---|---|
| `legal_entity` | CementCo, RMXCo, PrecastCo, TerminalCo, QuarryCo/RealCo, TruckCo; a JV is a party under the equity method, not a member |
| `party` | Customers (contractor, GC, DOT, distributor or retailer), carriers (rail, barge, truck), suppliers (fuel, power, fly ash, slag, gypsum), regulators (CARB, ECCC, IRS, states), lessors, sureties, JV partners |
| `region` | country › state/province › market (delivered-cost catchment) › site (plant, terminal, ready-mix plant, precast yard, quarry) › line (Kiln 1, Finish Mill 3, Batch Plant A) |
| `cost_center` | Quarry/crush, raw mill, kiln and cooler, clinker storage, finish mill, packing/bagging, load-out, terminal operations, batching, mixer fleet, QC lab, maintenance, plant G&A |
| `product` | Clinker (grey, white); cement Type I/II, IL, IP/IT, III, V, white, masonry/mortar, oil-well (API G/H); SCMs (fly ash, slag cement, calcined clay); ready-mix mix family; precast product; block or pipe; bagged SKU family; quarry output by §613 class (kiln feed 14% vs aggregate 5%) |
| `project` | AFE/CIP, kiln campaign or outage, precast contract, acquisition, CCUS project |
| `segment` | Cement / Ready-mix & aggregates / Precast / Concrete products & bagged; also the ASC 360 asset group by market |
| `department` | Commercial channel: bulk contractor, ready-mix producer (external), concrete-products customer, DOT direct, distributor/retail, intercompany, export |
| `grant` | Government award: DOE IDP award, §48C allocation, §45Q project, state incentive. This is valid because only `fund` drives closing (§1.10) |
| `fund` | Never used |

The following stay out of FA dimensions until UA-FA-9 lands. They live in FCONC subledgers and are committed through the detail Merkle root: mixer truck, driver, mix design version, delivery job/pour, sales-tax jurisdiction, haul zone.

**Chart leaf families.** Codes are placeholders.

| Range | Leaf family | Notes |
|---|---|---|
| 1301–1306 | Raw materials (limestone/marl, shale/clay, iron/sand correctives, gypsum, purchased slag/fly ash), raw meal | Raw meal carries depletion (KAT-CON-07) |
| 1310 / 1311 | Clinker — own, purchased or imported | Survey-adjusted (KAT-CON-03) |
| 1320 | Cement in silos — plant | `product` = type |
| 1321 | Cement and clinker at terminals (incl. landed import cost) | Policy-defined landed cost (KAT-CON-04) |
| 1325 | Bagged and packaged finished goods | Returns asset 1326 |
| 1330 | SCM inventory | |
| 1335 | Ready-mix materials at plants (cement, aggregate, admixtures) | Where intercompany UPI sits |
| 1340 / 1345 | Precast WIP, finished precast in yard | Bill-and-hold flags (§2.5.7) |
| 1350 / 1351 | Maintenance parts and supplies; allowance for obsolete parts (contra) | Capital spares go to PP&E |
| 1355 | LIFO reserve (contra) | Only if `InventoryCostFlowPolicy = LIFO` |
| 1360 | Contract assets (precast) | Unbilled |
| 1365 | Retainage receivable | Receivable or contract asset per policy |
| 1370 | Emission allowances held for compliance (CARB, Quebec) | Topic 818 at cost |
| 1371 | Allowances or credits held for sale / other | Topic 818 non-compliance credits |
| 1380 | Grant receivable | ASU 2025-10 |
| 1510 / 1520 / 1525 | Land; depletable limestone reserves / accumulated depletion | UoP |
| 1530 / 1535 | Quarry development and pre-production stripping / accumulated amortization | |
| 1540–1575 | Kiln systems, mills, terminals and silos, mixer trucks, precast beds and forms, railcars and barges (owned) | |
| 1576 | Kiln refractory lining (component) | Only if `RefractoryPolicy ∈ {BuiltInOverhaul, Deferral}` |
| 1580 | Capital spares | |
| 1590 | CIP (sustaining / growth leaves) | `project` = AFE |
| 1595 | Capitalized ARO cost | |
| 1600 / 1610 | ROU assets (operating / finance) | ASC 842 |
| 1800 / 1810–1830 | Goodwill; permits, customer relationships, trade names, supply contracts | ASC 805 |
| 2020 / 2030 | AP carriers; accrued unbilled freight and demurrage | |
| 2070 / 2075 | Rebate refund liability; returns refund liability | |
| 2080 / 2085 | Contract liabilities (precast billings in excess, customer deposits); deferred grant income | ASU 2025-10 deferred-income approach |
| 2090 | Retainage payable | |
| 2100 / 2110 | Emissions compliance obligation (CARB/Quebec); OBPS, EPS or TIER compliance payable | Topic 818 funded and unfunded portions |
| 2410 / 2420 / 2430 | ARO (quarry reclamation, plant decommissioning); CKD landfill closure ARO; environmental remediation (ASC 410-30, undiscounted) | |
| 2440 | Warranty (assurance-type) | ASC 460 |
| 2500 / 2510 | Lease liabilities (operating / finance) | |
| 4010–4019 | Cement revenue (external) by type; 4015 intersegment (management book only) | |
| 4020 / 4025 | Freight and delivery revenue (principal) / net freight commission (agent) | KAT-CON-15 |
| 4030 / 4035 | Ready-mix revenue; ready-mix fees and surcharges (short load, waiting, after hours, winter, fuel, environmental) | Separate leaf for fee-capture metrics |
| 4040 / 4045 | Precast contract revenue; erection revenue | |
| 4050 / 4055 | Concrete products (block, pipe); bagged and retail | |
| 4060 | SCM revenue | |
| 4090 / 4091 / 4092 | Rebates and volume discounts; slotting and co-op paid to customers; returns (contra) | Consideration payable to a customer |
| 5010–5016 | COGS by product family | |
| 5020 / 5025 | Third-party freight; owned-fleet delivery cost | |
| 5030 | Unabsorbed fixed overhead (abnormal capacity) | ASC 330-10-30-7 |
| 5035 | Survey variance | Evidence-bound |
| 5040 / 5045 | NRV write-downs; LIFO reserve change | |
| 5050 | Maintenance and refractory expense | |
| 5060 / 5065 | Depletion; production depreciation | |
| 5070 | ARO accretion | `AroPresentationPolicy` (Amrize and CRH book it in cost of revenues: FACT†) |
| 5080 | Emissions compliance cost | |
| 5090 | Returned and rejected concrete disposal | DR:105 |
| 6310 | Idle facilities (non-operating kiln) | |
| 6400 / 6410 | Credit losses (CECL); disputed-ticket write-offs, which are price concessions, not credit losses | KAT-CON-13 |
| 7200 | Grant income (deferred-income approach, presentation per policy) | KAT-CON-12 |
| 9xxx Statistical | Truck-hours, drum hours (HOUR); loads, tickets, allowances by vintage, precast units delivered (EACH) | **Available today** |
| 9xxx Statistical | Tons and yd³ | Only after UA-FA-1 |

### 2.4 Policy objects (each versioned, approved, dated; a missing object is refused)

| Policy object | Options | Default (evidence) |
|---|---|---|
| `NormalCapacityPolicy` | Normal clinker and cement t/period per line, net of planned outage days; abnormal band; interim deferral (ASC 270-10-45-6, FACT[U]) | Annual normal net of planned outage; ±10% band (DESIGN) |
| `StandardCostPolicy` | Per-line standards for raw meal, fuel GJ/t, kWh/t, refractory $/t; variance disposition (expense vs prorate) | Prorate when material, otherwise expense (DESIGN) |
| `SurveyPolicy` | Cadence; method (silo level radar, drone pile volume); density source; uncertainty; always true up to survey | Monthly silos, quarterly piles; Eagle-style "standard inventory density factors" (FACT†) |
| `InventoryCostFlowPolicy` | FIFO, WeightedAverage, Standard≈FIFO, LIFO (US-GAAP and US-TAX only) | WeightedAverage (Amrize, Titan, Cemex, Eagle average: FACT/FACT†) |
| `LandedCostPolicy` | Which import costs are inventoriable (FOB, ocean freight, insurance, port handling; storage and financing excluded unless necessary) | Exclude storage and financing (DESIGN; KAT-CON-04) |
| `RefractoryPolicy` | `DirectExpense`, `BuiltInOverhaul`, `Deferral` (US GAAP; accrue-in-advance prohibited, ASC 360-10-25-5, FACT[U]); `Component` (IFRS book, IAS 16.43, FACT[U]) | DirectExpense in the GAAP book (sampled issuers expense: FACT/FACT†); Component in any IFRS book |
| `SparesPolicy` | Capital spares (PP&E) above a criticality and cost threshold vs inventory consumables | Critical kiln, mill and cooler spares → PP&E (DESIGN) |
| `DepletionPolicy` | UnitsExtracted vs UnitsSold; base P&P recoverable; per quarry | UnitsExtracted, costed into raw meal (Eagle "units-of-production": FACT†) |
| `AroPresentationPolicy` | Accretion in cost of revenues vs other operating | Cost of revenues (Amrize, CRH: FACT†) |
| `EnvironmentalRemediationPolicy` | Undiscounted best estimate or range minimum (ASC 450-20-30-1, FACT[U]); discount only if fixed and reliably determinable | Undiscounted |
| `AllowancePolicy` | Topic 818 (from adoption) or pre-adoption: net-liability, intangible-at-cost, inventory | Topic 818 model in Sim from day one; Real follows the filer's adoption date |
| `GrantPolicy` | ASU 2025-10 `DeferredIncome` vs `CostAccumulation`; presentation of grant income | CostAccumulation (Titan nets PP&E grants in FCF; Amrize deducts grants from PP&E: FACT†) |
| `FreightPresentationPolicy` | Fulfillment election (ASC 606-10-25-18B, FACT[U]); principal-gross vs agent-net; control point (FOB plant vs delivered) | Fulfillment, principal, gross (Eagle, Amrize: FACT/FACT†) |
| `VariableConsiderationPolicy` | Expected value vs most likely amount per rebate program; constraint | Most likely (Eagle: FACT†) |
| `FeeRecognitionPolicy` | Short load, waiting, after-hours and surcharge fees inside the delivered-concrete obligation; implicit price concession rate | Inside the obligation; concession estimated from waiver history |
| `ContractProgressPolicy` | Precast cost-to-cost input vs units-delivered output; uninstalled materials; bill-and-hold criteria | Cost-to-cost (CRH input method: FACT) |
| `RetainagePolicy` | Receivable vs contract asset | Receivable when only time-conditional |
| `CreditLossPolicy` | Pools (contractor class, DOT, retail), loss-rate matrix, lien and bond adjustment | Pooled aging with lien-adjusted LGD (KAT-CON-19) |
| `LeasePolicy` | Non-separation expedient; short-term exemption; mineral-lease scope exclusion (ASC 842-10-15-1, FACT[U]) | Separate non-lease services on railcar full-service leases |
| `TransferPricePolicy` | Management-book transfer price source (market index, published price list, cost-plus); GAAP book at cost within an entity | Market (Eagle "intersegment sales at market prices", FACT; Titan "approximating market prices", FACT) |
| `AssetGroupPolicy` | ASC 360 asset groups by market graph; goodwill reporting units | Integrated markets grouped (FAG R4 Vulcan quote, FACT†) |
| `PpaPolicy` | Reserves valuation method; permits finite vs indefinite; customer relationships life | Permits finite, by permit term (DESIGN) |
| `TaxRule` rows | Citation, `Verified{url, fetched, quote_digest}` or `Unverified`, effective dates, filer | — |
| `MetricDefinition` rows | §4.1 | — |

### 2.5 The pack: 24 parts

The "MP" column maps each part to mining's 17 parts (MP:4447–4471 @ a2fb2bc0). Parts marked "new" have no mining analogue.

| # | Part | MP | FCONC computes | FA mechanism | Status | KAT |
|---|---|---|---|---|---|---|
| P1 | Clinker, cement, SCM and terminal inventory subledger; surveys; LCNRV | 1 | Perpetual by (site, silo or pile, product); survey true-ups; NRV | Summary `PostEntry` (interim) → external feed; `Adjusting` true-ups and NRV | Partial (no tons; feed dims) | 03, 04 |
| P2 | Production cost engine: standards, variances, absorption, abnormal idle | 2 | Raw meal → clinker → cement roll-up; fixed cost at normal capacity | `PostEntry`; `fa allocate` for cost-pool spreads | Existing (amounts by pack) | 01, 02, 27 |
| P3 | Kiln campaigns, major maintenance, refractory, spares | 13 | Campaign register; policy-driven capitalization and amortization | `fa schedule asset --kind amortization` (straight-line, immutable) | Partial (no supersession: UA-FA-7) | 06 |
| P4 | Quarries: reserves (S-K 1300), UoP depletion, stripping | 3, 4, 15 | Rates from QP reserves; prospective revisions; production vs pre-production stripping | `PostEntry` (rate × tons by pack); QP report as `Disclosure` + attest | Missing (UoP: UA-FA-7) | 07 |
| P5 | ARO, reclamation, decommissioning, financial assurance | 6 | Layers, accretion, settlement; bonds register | `PostEntry`/`Accrue`; `EstimateChange` | Existing (amounts by pack) | 08 |
| P6 | Environmental: CKD landfills, remediation (ASC 410-30/450) | new | Ranges, minimums, closure plans | `Accrue`; `Adjusting` | Existing | 08 |
| P7 | Emissions: CARB, Quebec WCI, OBPS, EPS, TIER, B.C. | 11 | Free allocation, holdings by vintage, obligation (Topic 818), surrender | Money legs + statistical EACH allowances; `Rate` docs for FV | Partial (UA-FA-1, -8) | 09, 10 |
| P8 | Incentives: 45Q, 48C, DOE and state grants (ASU 2025-10) | new | Eligibility, credit amounts, transfer sales, grant conditions, clawback | `PostEntry`; `grant` dimension | Partial (`Recognize`: UA-FA-10) | 11, 12 |
| P9 | Revenue: bulk cement and SCM (point in time, freight, principal/agent, long-term supply) | 8 | BOL → invoice; freight legs; rebates | `fa invoice` (typed lines, tax lines, `--due-date`) or monthly summary | Existing | 14, 15 |
| P10 | Revenue: ready-mix tickets, fees, surcharges, credit memos, returned or rejected loads | new | Ticket → invoice; fee capture; price concessions | Summary per (market, month) with Workpaper | Existing (via summaries) | 13 |
| P11 | Revenue: precast/prestressed over time; retainage; change orders; warranty; erection; bill-and-hold | new | Progress, catch-ups, contract assets and liabilities | `PostEntry` per contract-month; `project` = contract | Existing (amounts by pack) | 18 |
| P12 | Revenue: bagged and retail (rebates, chargebacks, returns, slotting, co-op) | new | Refund liabilities, return assets, consideration payable | `fa invoice`; `Accrue`/`Adjusting` | Existing | 14 |
| P13 | Intercompany and transfer pricing (cement → ready-mix; aggregates → ready-mix; terminals) | 12 | Transfer prices, UPI, eliminations, cross-book recon with FAG | `intercompany_pairs`; consolidation layer | Partial (UA-FA-3) | 16, 17 |
| P14 | Receivables and credit: limits, liens, bonds, joint checks, retainage, CECL, disputes | new | Lien deadlines, pools, allowance | Native AR subledger, `aging.open_items`, allowance leaf | Partial | 19 |
| P15 | Leases: mixer trucks, railcars, barges, terminals, land | new | ROU, liability, classification | `PostEntry`; `InstrumentKind::Lease` | Missing (amounts by pack) | 20 |
| P16 | Fleet and logistics cost: truck-hour, drum hours, rail/barge, demurrage | new | Cost pools ÷ statistical hours | Money + statistical HOUR legs | **Existing** | 21 |
| P17 | PP&E, capital projects, impairment (market asset groups), goodwill | 7, 13 | Recoverability, fair value | `fa schedule asset`; `fa scenario` rehearsal; `PostEntry` | Partial | — |
| P18 | Acquisitions and PPA (ASC 805) | new | FV of reserves, permits, customers; DTL; goodwill | `fa allocate ProRataResidualToNamed`; `PostEntry` | Partial | 23 |
| P19 | Tax pack (federal, state, Canada; ASC 740) | 11 | §613 per property and class; §263A; §168(k); credits | Tax layer as full book until V27 (reason codes: UA-FA-6) | Partial | 05, 22 |
| P20 | Segment and non-GAAP metric engine | 14 | §4 | Certified reads; `StatementDefinition`s | Existing (reads) | 25, 26 |
| P21 | Sustainability ledger (GHGRP Subpart H, clinker factor, EPD GWP) | new | Physical CO₂ and intensity; never posts money | None (separate ledger, linked by digest) | n/a | 24 |
| P22 | Chart, dimensions, Canon rules, StatementDefinitions, policy objects | 16 | Data | Schema-control intents; two-person activation | Existing | — |
| P23 | Close orchestrator and controls | 17 | §3.8 order; controls | CloseRun ≤16 tasks | Partial (UA-FA-12) | — |
| P24 | FA bridge | (FAG 20) | §3 | The only FA client | — | 28 |

#### 2.5.1 Production cost (P1, P2)

| Requirement | Standard / practice | Pack decision | KAT |
|---|---|---|---|
| Clinker standard cost | No prescribed method; ASC 330-10-30-1 "existing condition and location" (FACT[U]) | Standard per kiln line: raw meal × factor + fuel GJ × price + kWh + refractory + fixed at normal capacity | 01 |
| Raw material and fuel | Alternative fuels can carry negative purchase cost or gate fees but raise handling and bypass dust (DR:91, FACT) | Gate-fee revenue is a separate leaf; cost is "delivered usable energy" (DR:91) | — |
| Kiln campaigns and abnormal idle | ASC 330-10-30-3…7 fixed overhead at normal capacity; unallocated overhead from abnormal low production is expensed (FACT[U]); Titan allocates "on the basis of normal operating capacity" (FACT) | Normal capacity net of planned outage; an unplanned outage below the band expenses the unabsorbed overhead to 5030; ASC 270 interim deferral only for planned outages | 02 |
| Overproduction | ASC 330-10-30-4: in abnormally high production, per-unit fixed overhead decreases (FACT[U]) | Allowed in books; the gym ignores it (PX-CON-01) | 27 |
| Silo valuation and survey true-ups | Eagle measures clinker by volume × "standard inventory density factors" (FACT†) | `SurveyPolicy`; variance to 5035 with the survey report as `ThirdPartySigned` or `Connector` evidence; never a plug | 03 |
| LCM/NRV | ASC 330-10-35-1B LCNRV for FIFO and average; LCM for LIFO (FACT[U]) | NRV = expected net delivered price − inland delivery − selling cost (terminal imports) | 04 |
| LIFO by producers | None of Eagle, Amrize, Titan, Cemex or CRH uses LIFO (FACT/FACT†); Vulcan uses LIFO for most inventories (FAG R4 E81, FACT[U] here) | Allowed via FA's LIFO lot law; dollar-value pools are UA-FA-13 (P2) | 05 |

**KAT-CON-01 (clinker and Type IL roll-up).**
- Inputs (illustrative): raw meal 1.60 t/t clinker at $6.00; fuel 3.4 GJ at $3.50; 45 kWh at $0.08; refractory $2.00; fixed $36,000,000 on 1,200,000 t normal.
- Clinker variable cost **$27.10/t**, fixed **$30.00/t**, standard **$57.10/t**.
- Type IL (83% clinker, 12% limestone at $6, 5% gypsum at $25, 38 kWh, $8 grinding fixed) costs **$60.40/t**. Type I/II (95% clinker, 42 kWh) costs **$66.86/t**, so the clinker-factor saving is **$6.45/t**.

**KAT-CON-02 (abnormal idle).**
- Fixed overhead $3,000,000/month; normal 100,000 t; actual 55,000 t (unplanned outage).
- Rate **$30.00/t**; absorbed **$1,650,000.00**; expensed **$1,350,000.00**.
- A planned 30-day outage inside an annual normal of 1,200,000 t leaves $3,000,000.00 unabsorbed in the outage month. At interim that is deferred and reverses by year end if annual output equals normal.

**KAT-CON-03 (surveys).**
- Cement silo: book 18,400 t; survey 13,000 m³ × 1.38 t/m³ = **17,940.00 t**; variance **−460.00 t**, which is **−$27,785.38** at $60.403/t. The ±3% density band is [17,401.80, 18,478.20].
- Clinker pile: 41,500 m³ × 1.55 = 64,325 t against a book of 62,000 → **+2,325 t = +$132,757.50**.

**KAT-CON-04 (import terminal LCNRV).**
- Landed cost (DR:79 FOB $82 + ocean $28, plus $10 port handling) is **$120.00/t**. Storage and financing ($12) are expensed under `LandedCostPolicy`.
- At a $170 delivered price, NRV = 170 − 24 inland − 2 selling = $144 → no write-down.
- At $140, NRV is $114 → **$240,000.00** on 40,000 t.
- If storage and financing were inventoried ($132/t), the write-down is **$720,000.00**. The policy choice triples it.

**KAT-CON-05 (LIFO vs FIFO).**
- Opening 10,000 t at $50; production 20,000 t at $60; sold 22,000 t.
- FIFO COGS **$1,220,000.00**; LIFO COGS **$1,300,000.00**; LIFO reserve **$80,000.00**.
- Pre-tax cash is identical ($1,200,000 of production cost). Tax cash of **$16,800.00** is deferred at 21%, through LIFO conformity (IRC §472(c), FACT[U]).

**KAT-CON-27 (absorption exploit).**
- Sales 1,100,000 t. Producing 1,300,000 t instead of 1,100,000 cuts unit fixed cost from $32.73 to $27.69.
- COGS falls from **$65,810,000.00** to **$60,271,538.46**, with **$5,538,461.54** of fixed cost parked in inventory.
- Cash out rises from $65,810,000.00 to **$71,230,000.00**.
- Reported profit +$5.54M; truth cash −$5.42M.

#### 2.5.2 Major maintenance, refractory and spares (P3)

| Item | Evidence | Pack decision |
|---|---|---|
| US GAAP options | Direct expense, built-in overhaul or deferral; accrue-in-advance prohibited (ASC 360-10-25-5 / FSP AUG AIR-1, FACT[U]) | `RefractoryPolicy` per book |
| IFRS | Component approach (IAS 16.43–.47, FACT[U]); Titan: "The carrying amount of a replaced part is derecognized" (FACT†) | Component in an IFRS book (Canadian IFRS reporters) |
| Issuer practice | Eagle: "Annual maintenance is expensed as incurred"; maintenance and repair $244.2M in COGS (FACT†). Amrize: "charged … during the period in which they are incurred" (FACT†). CRH: expensed unless capacity or life is extended (FACT†). Cemex: "Periodic maintenance of fixed assets is expensed as incurred" (FACT) | Default `DirectExpense`; capitalization is a disclosed comparability flag |
| Spares | Critical spares (kiln shell sections, girth gear, mill gearbox) are commonly PP&E (IAS 16.8 explicit, FACT[U]) | `SparesPolicy`; inventory spares under `aging.inventory` |
| FA fit | Amortization schedule is straight-line and immutable (FACT, §1.5); a changed campaign length needs a new schedule | UA-FA-7 (supersession) |

**KAT-CON-06.**
- A $4,800,000 relining every 24 months, over four years.
- Direct expense: **4.8M, 0, 4.8M, 0**. Built-in, deferral or component: **2.4M a year**. Both total **$9,600,000.00**.
- Capitalization raises EBITDA by **$4,800,000.00** in each outage year with identical cash.

#### 2.5.3 Quarries (P4)

- Depletion is by units of production (Eagle "units-of-production", Amrize "units-of-production method of depreciation (depletion)", CRH by P&P: FACT†).
- Titan's base also includes "indicated and measured resources" (FACT†), which is a comparability trap.
- Eagle reports 313.3M tons of P&P limestone (FACT†).
- Production-phase stripping is an inventory cost (ASC 930-330-25-1, FACT[U]); Titan capitalizes development stripping (FACT†).

**KAT-CON-07.**
- Basis $45,000,000 over 150,000,000 t P&P = **$0.3000/t**. H1: 1,200,000 t → **$360,000.00**.
- A mid-year addition of 30,000,000 t gives an H2 rate of **$0.249664/t**, so H2 = **$299,597.32**. The year totals **$659,597.32**, applied prospectively as an `EstimateChange` with no restatement.
- At 1.60 t raw meal/t clinker and 0.92 t limestone/t raw meal, depletion adds **$0.44/t clinker** to raw meal cost. Depletion therefore enters inventory and reaches the P&L when the cement is sold.

#### 2.5.4 ARO, reclamation and financial assurance (P5); environmental (P6)

| Item | Evidence | Decision |
|---|---|---|
| ARO balances and presentation | Amrize ARO **$286M** at 2026-09-30, accretion $10M for 9M, "recorded within Cost of revenues" (FACT†). CRH accretes "through charges to Cost of revenues" (FACT†). Cemex ARO $654M (FACT†). Eagle discloses no ARO balance but "$48.7 million in performance bonds … principally for certain reclamation obligations" (FACT†) | `AroPresentationPolicy`; bonds register (surety, LOC, cash collateral → 1720-type leaf) |
| CKD landfills | Titan operates "two cement kiln dust (CKD) landfills" at Roanoke (FACT†). Closure is an ARO (ASC 410-20); contamination is remediation under ASC 410-30/450 (FACT[U]) | Separate leaves 2420 (ARO) and 2430 (remediation) |
| Remediation measurement | Undiscounted unless fixed and reliably determinable; range minimum when no best estimate (ASC 450-20-30-1, FACT[U]). CRH environmental accruals "not discounted" (FACT†) | `EnvironmentalRemediationPolicy` |

**KAT-CON-08.**
- ARO of $12,000,000 in 30 years at 6.5%: PV **$1,814,232.79**. Year-1 accretion **$117,925.13**; carrying amount at year 5 **$2,485,656.15**; asset depreciation **$60,474.43** a year. The ARO reaches exactly $12,000,000.00 at year 30.
- CKD remediation range $2.0M–$5.0M with no best estimate: accrue **$2,000,000** undiscounted and disclose a reasonably possible additional $3,000,000.

#### 2.5.5 Emissions (P7)

| Regime | Mechanism (label) | Accounting decision |
|---|---|---|
| U.S. GAAP standard | ASU 2026-02, Topic 818 (May 2026). Credit asset when "probable" for settlement, transfer or nonreciprocal use. Regulator-granted credits "measured at the amount of transaction costs incurred". Compliance credits "subsequently measured at cost and not tested for impairment". Obligation: carrying amount of held credits + FV of the unfunded portion. PBE FY beginning after 2027-12-15 (FACT, saved ASU text lines 201, 300, 729) | `AllowancePolicy = Topic818`; early adoption OPEN |
| Pre-adoption practice | US GAAP had no standard; practice was net-liability, intangible or inventory (FACT[U]). Cemex (IFRS): free allowances "at zero cost", purchased ones "intangible assets at cost", a provision "at market value" for any deficit (FACT, Cemex lines 22661–22675) | Mapping table from each legacy model to Topic 818 for comparatives |
| CARB (California) | Cement benchmark 0.742 allowances per short ton of adjusted clinker and mineral additives (FACT, 17 CCR 95891 via LII); assistance factor 100% for 2013–2030 (FACT†, 95870 Table 8-1); AB 1207 extends to 2045 as "Cap-and-Invest" (FACT†); 2026 amendments effective 2026-09-01; benchmark unit becomes finished cement with SCM allocation (FACT†, redline); post-2030 industrial allocation deferred (FACT†); Cemex's Victorville "met all of its compliance obligations" from free allowances (FACT†). Allocation formula output × benchmark × AF × CAF (FACT[U]) | Quantities as statistical EACH by vintage; free allocation at $0; SB 596 intensity targets (40% below 2019 by 2035; net zero 2045, FACT†) feed the sustainability lane, never the books |
| Quebec (WCI-linked) | Cap-and-trade linked with California; revision proposed for 2027–2030 two-year periods and AR5 GWPs (FACT†); final adoption NOT VERIFIED | Same model as CARB |
| Canada federal OBPS | Price $95 (2025), $110 (2026), $125 (2027) … $170 (2030) (FACT, GGPPA Sch. 4); clinker 0.799, grey cement 0.733 t CO₂e/t, tightening 1% (FACT, SOR/2019-266 Sch. 1 item 7, s. 36 tightening list); 2026 re-assessment for 2027–2030 (FACT†) | Obligation = (emissions − standard × output) × price, payable as credits or charge; surplus credits are regulator-granted (Topic 818 at cost) |
| Ontario EPS | Excess-emissions unit cost $95 (2026), $110 (2027) … $170 (2031) (FACT†) | As OBPS |
| Alberta TIER | $95 (2026), $100 (2027)…, $140 by 2040; effective-price target $130 (2040), per the 2026-05-15 Canada–Alberta implementation agreement (FACT†); freeze at $95 since 2025 (SECONDARY) | As OBPS, with TIER fund payment or credits |
| B.C. OBPS | Mandatory since 2024-04-01; price path $95 (2025), $110 (2026) … $170 (2030); cement stringency 90% (FACT†) | As OBPS |

**KAT-CON-09 (CARB under Topic 818).**
- Free allocation 0.742 × 1,200,000 st × 1.00 × CAF 0.790 = **703,416** allowances (CAF illustrative).
- Emissions 1,000,000 t; shortfall **296,584**. 200,000 bought at $30; the unfunded **96,584** is valued at $32 FV.
- Compliance expense **$9,090,688.00**: cash already paid $6,000,000.00, plus **$3,090,688.00** still to buy.
- With emissions of 650,000 the surplus is **53,416** allowances carried at $0. Selling them at $30 gives a gain of **$1,602,480.00**. This is exploit PX-CON-14 if sold short of next year's need.

**KAT-CON-10 (federal OBPS).**
- 900,000 t grey cement; emissions 700,000 t; limit 0.733 × 900,000 = **659,700** t.
- Excess **40,300** t → **CAD 4,433,000.00** at $110. At Alberta TIER's $95 the same excess costs **CAD 3,828,500.00**.
- After three years of 1% tightening (standard 0.711010, illustrative application), the excess becomes 60,091 t and the cost **CAD 6,610,010.00**.

#### 2.5.6 Incentives (P8)

| Incentive | Rule (label) | Accounting decision |
|---|---|---|
| §45Q | $17 base × 5 with prevailing wage = $85/t; equipment placed in service after 2025-07-04 gets utilization parity; foreign-entity bar §45Q(f)(10); begin construction before 2033-01-01; §6417 elective pay and §6418 transfer kept (no transfer to a specified foreign entity) (FACT†, U.S. Code release point 119-149) | Elective-pay credits are "refundable" and may fall in ASU 2025-10's scope ("A refundable tax credit that is not within the scope of Topic 740", FACT). Transferred credits sold at a discount: OPEN (ASC 740 vs grant analogy). Recapture hazard modeled (FACT[U]) |
| §48C | 30% with PWA (6% base); $10B cap with ≤$6B outside energy communities; two rounds allocated (~$4B 2024-03-29; ~$6B 2025-01-10); OBBBA §70515 stops revoked allocations returning to the pool (FACT†). Ozinga Cement certified for $14,930,597.75 (FACT†, IRS Ann. 2025-23) | Nonrefundable ITC → ASC 740 (flow-through vs deferral policy, FACT[U]); with §6418 transfer, sale proceeds are a policy object |
| DOE grants | Up to $61.7M Roanoke calcined clay, $189M Brimstone, $86.9M Sublime, up to $500M each Lebec and Mitchell (DR:149, FACT[U]); DOE terminated 24 OCED awards on 2025-05-30 and 321 awards on 2025-10-01 (FACT†); four cement projects reported cancelled (SECONDARY, Trellis 2025-06-03); DOE's cement page last updated 2025-01-27 (FACT†); Titan discloses its Roanoke DOE grant and CarbonSAFE funding (FACT†) | ASU 2025-10: recognize when "probable" the entity will comply and the grant will be received (FACT); asset grants → `DeferredIncome` or `CostAccumulation` (FACT); PBE FY beginning after 2028-12-15 (FACT); until then IAS 20 / ASC 958-605 analogy (FACT[U]). Every award carries a sealed termination hazard in the gym |
| State incentives | Property-tax abatements, sales-tax exclusions, job credits: jurisdiction-specific (OPEN) | `TaxRule` rows; Sim only until verified |

**KAT-CON-11.** Capture of 500,000 t at $85 = **$42,500,000.00**. Transferring the credit at $0.93 brings in **$39,525,000.00**; the **$2,975,000.00** discount is presented per policy.

**KAT-CON-12.**
- Asset $150,000,000 with a $60,000,000 grant over a 25-year life.
- Deferred income: depreciation **$6,000,000.00** and grant income **$2,400,000.00**, net $3,600,000.00.
- Cost accumulation: depreciation **$3,600,000.00**.
- If grant income is presented as operating, EBITDA differs by **$2,400,000.00 a year** with identical cash.

#### 2.5.7 Revenue (P9–P12)

| Stream | Standard (label) | Issuer practice (label) | Pack decision |
|---|---|---|---|
| Bulk cement: timing | Point in time at control transfer (ASC 606-10-25-30, FACT[U]) | Eagle: "upon shipment … when title and ownership are transferred" (FACT†); Amrize: "generally upon delivery when the bill of lading is signed" (FACT†); Titan: "upon shipment or delivery" (FACT†) | Control point is a contract attribute (DR:26: title passes under the supply contract, FACT) |
| Freight as fulfillment vs separate obligation | Shipping after control may be elected as fulfillment (ASC 606-10-25-18B, FACT[U]) | Eagle elected fulfillment, freight in revenue and COGS, $215.1M (FACT); Amrize fulfillment costs in cost of revenues (FACT†) | `FreightPresentationPolicy` |
| Gross vs net for third-party freight | Principal/agent control indicators (ASC 606-10-55-36…40, FACT[U]) | Eagle gross (FACT) | KAT-CON-15 |
| Long-term supply / take-or-pay | Shortfall fees are variable consideration or a breakage-like amount (FACT[U]) | Eagle distinguishes sales "not under long-term supply agreements" (FACT†) | Contract register with minimums |
| Ready-mix fees and surcharges | Part of the transaction price of the delivered load; implicit price concessions reduce revenue (ASC 606-10-32-7, FACT[U]) | DR:62 lists short load, waiting time, after-hours, minimum order, environmental and fuel surcharges (FACT); DR:34, DR:221: uncollected charges and credit memos (FACT) | Separate fee leaf 4035; concession estimate from waiver history |
| Rebates and volume discounts | Variable consideration, expected value or most likely amount, constrained (ASC 606-10-32-5…12, FACT[U]) | Eagle most likely amount (FACT†); Amrize "net of estimated discounts" (FACT†); Titan, Cemex and CRH variable consideration (FACT†) | KAT-CON-14 |
| Precast/prestressed over time | Over time when there is no alternative use and an enforceable right to payment (ASC 606-10-25-27(c), FACT[U]) | CRH: "input method … proportion of contract costs incurred"; contract assets include "retentions" (FACT); Amrize over-time contracts "primarily short-term" (FACT†); Cemex "not significant" (FACT†) | `ContractProgressPolicy`; change orders as modifications; assurance-type warranty under ASC 460; erection as a separate obligation if distinct; bill-and-hold criteria (ASC 606-10-55-83, FACT[U]) for finished pieces stored in the yard (DR:263, FACT) |
| Bagged and retail | Consideration payable to a customer (slotting, co-op) reduces revenue unless for a distinct good (ASC 606-10-32-25, FACT[U]); returns create a refund liability and return asset (FACT[U]) | Packaged economics are "closer to branded distribution" with chargebacks and returns (DR:117, FACT) | Leaves 4091/4092, 2075, 1326 |

**KAT-CON-13 (ready-mix).**
- Base load (DR:111): 8.5 yd³ × ($185 − $112) − $78 × 1.65 h = **$491.80/load**, **$57.86/yd³**, **$298.06/truck-hour**. This reproduces DR's "$492", "$57.9" and "$298".
- Short-load ticket: 4 yd³ × $185 = $740, plus $80 short-load fee (2 yd³ under a 6 yd³ minimum at $40), $75 waiting (45 min at $100/h), $12 fuel and $6 environmental, so **billed $913.00**.
- With 40% of waiting fees historically waived, revenue is **$883.00** and the implicit concession **$30.00**.
- Booking the waiver as bad debt instead would overstate revenue and "price realization" by $30 per such ticket.

**KAT-CON-14 (tiered retrospective rebate).**
- Tiers are 0% below 50,000 t, 2% from 50,000 t and 3.5% from 80,000 t (on all tons), with probabilities 0.2, 0.5 and 0.3. Q1 is 20,000 t at $150 = $3,000,000.
- Expected value: rate **2.05%**, revenue **$2,938,500.00**, liability $61,500.00.
- Most likely: rate 2%, revenue **$2,940,000.00**, liability $60,000.00.
- Q3: cumulative 70,000 t, now certain to pass 80,000 t. The liability rises to **$367,500.00**, a catch-up of **$157,500.00** (Adjusting, revenue reduction).

**KAT-CON-15 (bulk freight).**
- 10,000 t at $150 FOB, freight billed $22/t, carrier cost $20/t.
- Principal: revenue **$1,720,000.00**, freight cost $200,000.00. Agent: revenue **$1,520,000.00**.
- ASP is **$172.00** gross, **$150.00** net of billed freight and **$152.00** net of freight cost.
- On a $172 delivered price with no separately billed freight, "net of billed freight" is undefined, and only the freight-cost-adjusted $152.00 exists. **Three defensible ASPs differ by up to $22/t.**

**KAT-CON-18 (precast over time).**
- Contract $4,000,000 with estimated cost $3,000,000; cost to date $1,200,000 → **40%** → revenue **$1,600,000.00**.
- Billed $1,500,000 → contract asset **$100,000.00**. Retainage at 10% gives a receivable of **$150,000.00**; cash received **$1,350,000.00**.
- A change order adds $400,000 of price and $250,000 of cost: new progress 36.92%, cumulative revenue **$1,624,615.38**, catch-up **$24,615.38**.
- Output method at 120 of 300 units gives the same $1,600,000.00.
- Allocating by standalone selling price (product $3.4M, erection $0.9M) gives **$3,162,790.70** to product and **$837,209.30** to erection.

#### 2.5.8 Intercompany and transfer pricing (P13)

| Flow | Evidence | Decision |
|---|---|---|
| Cement → own ready-mix | Eagle: "intersegment sales at market prices", deducted $36.0M; the JV is proportionately consolidated "for segment reporting purposes only" but equity-method under GAAP (FACT). Amrize: $420M of interproduct revenue eliminated (FACT). Titan: "transfer price approximating market prices … eliminated at the operating segment level or in consolidation" (FACT). Cemex: transfer-pricing studies; US eliminations $(1,551)M against $5,001M external (FACT†). CRH: "All intercompany transactions … eliminated", basis not stated (FACT†) | GAAP book at cost within an entity; intercompany pairs across entities; management book at market TP with elimination; UPI computed by the pack |
| Aggregates → ready-mix (cross-project) | FAG R4 KAT-AGG-11 pattern; separate books | FCONC is the buyer side only; cross-book recon from both FA certificates |
| Why it matters | DR:246: integration "destroys value when … internal transfer prices mask poor economics … reproduce economics both before and after internal transfer pricing" (FACT) | TP invariance KAT and gym detector |

**KAT-CON-16 (transfer-price invariance).**
- 10,000 t of Type IL at a cost of $60.403 moves to own ready-mix. Ready-mix consumes 9,000 t, and 1,000 t remain in its silos.
- At transfer prices $120, $155 and $190:
  - cement segment margin is **$595,970.00 / $945,970.00 / $1,295,970.00**;
  - UPI is **$59,597.00 / $94,597.00 / $129,597.00**.
- Consolidated COGS is **$543,627.00** (= 9,000 × $60.403) and consolidated inventory **$60,403.00** at every price: exactly one distinct (COGS, inventory) pair. **Gate:** any TP that changes a consolidated figure is a bridge or pack bug.

**KAT-CON-17 (aggregates → ready-mix).**
- FAG sells 30,000 t at $20 (cost $13); FCONC consumes 27,000 t.
- FAG intercompany revenue $600,000.00. FCONC aggregate COGS $540,000.00. UPI in FCONC bins $21,000.00.
- Group COGS **$351,000.00** (= 27,000 × $13).

**Tax caveat (DESIGN).** Transfer prices do move real tax cash in three cases:
- separate-return state apportionment;
- cross-border sales, such as U.S. cement to a Canadian ready-mix subsidiary (IRC §482 / ITA s. 247, FACT[U]);
- §613 gross income from mining, which uses representative field or proportionate-profits prices, not internal TP (FAG R4 §2.8.11, FACT†).

The harness tax model therefore always prices at its own arm's-length price (§5.3).

#### 2.5.9 Receivables and credit (P14)

| Mechanism | Evidence | Decision |
|---|---|---|
| Credit limits and holds | DR:253: weekly "credit holds" (FACT) | `fconc-credit` holds by party; dispatch refuses an order over the limit (an operational action, not posting) |
| Mechanics' liens, bonds, joint checks | State-specific notice and lien deadlines; Miller Act and "Little Miller Act" bonds (FACT[U]) | Deadline register per job; joint-check agreements as `Contract` documents |
| Retainage | CRH contract assets include "retentions" (FACT) | `RetainagePolicy` |
| CECL for contractors | ASC 326-20 pooled expected losses (FACT[U]); DR:215: "A major customer failure converts revenue growth into receivable loss" (FACT) | Pools by contractor class and aging; lien-adjusted LGD |
| Disputed tickets and credit memos | DR:121: claim cost from "internal credit memos, customer claims" (FACT) | Dispute → price concession (revenue) vs credit loss (expense), classified by cause code |

**KAT-CON-19.**
- Pooled aging: $6.0M at 0.5%, $2.5M at 2%, $0.9M at 8% and $0.4M at 35% gives an allowance of **$292,000.00** on $9,800,000.
- Two contractors are each $400,000 past 90 days, with PD 60%. Missing the lien deadline gives an expected loss of **$240,000.00**; a perfected lien (LGD 20%) gives **$48,000.00**. The control is worth **$192,000.00**.

#### 2.5.10 Leases (P15) and fleet cost (P16)

| Asset | Evidence | Decision |
|---|---|---|
| Rail cars and barges | Eagle leases "rail cars and barges" (FACT†); Amrize leases "land fleet equipment, marine fleet equipment, and rail fleet equipment" (FACT†) | Full-service railcar leases: separate maintenance as a non-lease component unless the expedient is elected |
| Terminals and port land | Throughput agreements may contain an identified asset (silo), which is an ASC 842 judgment (FACT[U]) | `LeasePolicy` per contract |
| Mixer trucks | Owned or leased | KAT-CON-20 |
| Quarry land and mineral rights | ASC 842-10-15-1 excludes leases to explore for or use minerals (FACT[U]); Vulcan treats mineral leases as off-balance-sheet (FAG R4 E85, FACT[U] here) | Royalties expensed or inventoried per `RoyaltyCostPolicy` (FAG pattern) |

**KAT-CON-20.** A 60-month mixer lease at $4,200/month and 6%: liability **$217,247.36**; month-1 interest **$1,086.24** plus ROU amortization **$3,620.79** = **$4,707.03** under finance-lease classification, against $4,200.00 straight-line if operating. The classification moves cost below EBITDA (interest).

**KAT-CON-21.**
- Monthly fleet cost $1,950,000 over 26,000 paid truck-hours and 19,500 drum hours.
- **$75.00 per paid truck-hour**, **$100.00 per drum hour**, utilization **0.7500**.
- FA can certify both denominators **today** as statistical HOUR legs (FACT, post.rs:4101). This is the first concrete metric whose numerator and denominator are both FA-certified.

#### 2.5.11 PP&E, impairment, acquisitions (P17, P18)

- **Goodwill test levels differ** (FACT†):
  - Eagle: reporting unit = reportable segment;
  - Amrize: operating segment or one below;
  - CRH: 26 reporting units, one level below operating segments;
  - Titan: CGUs = segments;
  - Cemex: "country level groups of CGUs", with a 2025 impairment "$307 related to the United States operations" (FACT† in $M).
- DESIGN: `AssetGroupPolicy` follows the delivered-cost market graph (DR:66, DR:70–77).
- **KAT-CON-23 (PPA).**
  - Consideration $900M. Fair values: reserves 260, plant 420, permits 60, customer relationships 90, working capital 40, ARO −25 ($M). Carryover tax bases: 30 / 180 / 0 / 0 / 40 / 0.
  - Net fair value **$845,000,000.00**; DTL at 25% **$148,750,000.00**; goodwill **$203,750,000.00**.
  - With a stepped-up asset deal, goodwill is only **$55,000,000.00**. Most of the goodwill is a DTL artefact, as FAG R4 found for Vulcan (FACT[U] here).

#### 2.5.12 Tax (P19)

| Rule | Text (label) | Pack decision |
|---|---|---|
| §613(b)(7) | "14 percent All other minerals, including … calcium carbonates, … dolomite, … limestone"; 5% "when used, or sold for use … as rip rap, ballast, road material, rubble, concrete aggregates" (FACT†; (b)(6)(A), (7) and (a) also FACT in FAG R4 E59–E61) | `product` = §613 class per quarry output |
| Shale and clay | Shale 5% under (b)(6)(A) unless used for brick, sewer pipe or lightweight aggregate (7½%); clay for cement falls in the (b)(7) catch-all at 14% (FACT† text; the clay reading is INFERENCE, OPEN-6) | Per raw-material class |
| Gypsum | "all other minerals" → 14% (FACT†, 26 CFR 1.613-2) | Mined gypsum only |
| Mining cutoff | §613(c)(4)(F): "all processes (other than preheating of the kiln feed) applied prior to the introduction of the kiln feed into the kiln, but not including any subsequent process"; §613(c)(5): calcining is not mining (FACT†) | Gross income from mining is priced at kiln feed: representative field price or proportionate profits (Reg. §1.613-4(c)/(d)(4), FACT† via FAG R4) |
| §613(a) | 50% of taxable income from the property, without depletion and §199A (FACT†) | Cap check per property |
| OBBBA | No amendment to §613 or §613A (FACT†); 100% bonus depreciation permanent after 2025-01-19 (FACT[U], FAG R4 E67) | Dated `TaxRule` rows |
| Issuer evidence | Eagle "Statutory Depletion in Excess of Cost (10,079) (1.9)%" (FACT); Amrize "Percentage depletion (17) (1.1)" on a Swiss 8.5% rate (FACT†) | Compare dollars, not percentages (§4.3) |

**KAT-CON-22 (integrated plant, proportionate profits shape).**
- Cement sales $255,000,000 (1.5 Mt at $170). Mining costs $28.5M of $190M total → gross income from mining **$38,250,000.00**; less $1,000,000 of royalties → **$37,250,000.00**.
- 14% = **$5,215,000.00**. The 50% cap on taxable income from the property ($8.75M) is **$4,375,000.00**, and the cap binds.
- The same income at 5% (aggregate use) would give only $1,862,500.00.
- The computation is illustrative. The proportionate-profits method details are FACT† and their application is OPEN.

#### 2.5.13 Segments, non-GAAP and sustainability (P20, P21)

- Segment metrics are in §4.
- **Sustainability is never in the financial statements** (DESIGN). GHGRP Subpart H covers cement production. EPA's September 2025 proposal to remove 46 source categories is not final, and the reporting-year-2025 deadline is extended to 2027-03-10 (DR:133, FACT[U]). Whether Subpart H is among the 46 is OPEN.
- `fconc-sustain` holds:
  - process vs fuel vs electricity CO₂ (DR:145);
  - the clinker factor;
  - EPD GWP per declared unit, PCR, verifier and plant specificity (DR:151).
- It links to money only through allowance quantities (P7) and SB 596-type targets.
- **KAT-CON-24** (illustrative): 830,000 t of clinker in 1,000,000 t of cement gives a clinker factor of **0.8300**. At an illustrative 0.525 t/t calcination factor, process CO₂ is **435,750 t** (**0.4358 t/t cement**).

---

## 3. The bridge

### 3.1 Transport, topology and modes (DESIGN)

| Item | Decision | Source |
|---|---|---|
| Transport | `fad` + `fa --json` subprocess; signed intent outbox; identical bytes and keys on both paths; fresh working directory per call; `document add → post --dry-run --plan-out → commit --plan`; an unknown outcome is reconciled by key, never resent with new bytes | MP:4308–4315 @ a2fb2bc0; FF ADR-ACCT-10 (FF plan:5081–5091, wt); FA README.md:1793 (dry run consumes no key), :1935 (file I/O confined) |
| Pin | One FA build per pin; FA revision, `fa` binary digest and `exit_codes.toml` digest checked before every call | FF ADR-FA-05 (FF plan:295, wt) |
| Books | (1) US-GAAP USD multi-entity book; (2) CAD book per Canadian entity (plan:55); (3) tax layer as a full book until V27; (4) management book with transfer-priced segments and eliminations; (5) one fresh book per gym episode (FORL R3: "Fresh book per certified episode") | FA plan:55, :837; FORL R3 (wt) |
| Modes | Sim (world-signed documents, Referee review); Shadow (real feeds, human review, "shadow book; not statutory"); Real (human review; V19 must close) | FAG R4 §3.4 |

### 3.2 Granularity, keys and the Merkle fold

- **Slot.** One summary per (book, legal entity, site or market, family, month). Cement plants and terminals post per site; ready-mix and block post per market.
- **Families.** `quarry`, `rawmeal`, `clk`, `cem`, `scm`, `term`, `cost`, `maint`, `depl`, `aro`, `emis`, `grant`, `bulk`, `rmx`, `precast`, `bagged`, `freight`, `fleet`, `lease`, `ic`, `credit`, `tax`.
- **Key grammar.** `fconc1:<book>:<slot_kind>:<site|market>:<family>:<period>:g<gen>:p<part>`, for example `fconc1:BK-USD-GAAP:extsub:MKT-TX-HOU:rmx:2027-03:g0:p0`. FA's identity rule is vid(Entry) = H(book ‖ principal_scope ‖ idempotency_key) (MP:4347).
- **Fold.** Each (account, side, dimension tuple) aggregates to one detail row. Its `source_digest` is the **BLAKE3** MMR root of the FCONC ledger slice: tickets, BOLs, survey readings, kiln-log extracts. BLAKE3 matches FA's accumulator (plan:869) and avoids FM's SHA-256 generator mismatch (FAG R4 R-8).
- **Limits.** ≤128 rows, ≤32 legs, ≤8 KiB (FACT, external_subledger.rs:38–40). Overflow splits deterministically by `cost_center`, then `product`, then `p<part>`.
- **Slot automaton.** As MP:4350–4361: `Planned → Prepared → Imported → Reviewed → Planned@FA → Committed`. Exits 3 and 7 go to Refused; exit 6 goes to Replan or an alarm. Drift is a reversal plus replacement in an open period, or `Adjusting EstimateChange` in a closed one.
- **Refused granularity.** Per-ticket, per-truck, per-load and per-shift posting is refused with **FCONC-REF-503** (G-CONC-5, the analogue of G-BULL-5).

### 3.3 Two posting paths

| Path | When | Steps (FA verbs, FACT) | Integrity |
|---|---|---|---|
| A. External feed | Families whose rows need only entity and party (e.g. `credit` by customer, `freight` by carrier) | `fa subledger detail --input batch.json --out d.bin`; `fa document add d.bin --kind Workpaper --mime application/vnd.franken.subledger-detail.v1`; `fa document attest` (Reviewed, by a principal ≠ uploader); `fa subledger feed --document D:<oid> --date … --key fconc1:…`; `fa subledger verify-feed <entry>`; `fa subledger reconcile-feed <feed> --control <acct> --as-of … --certify` | The kernel enforces the fold (FACT, :341–345) |
| B. `PostEntry` summary | Every family that needs `region`, `product`, `cost_center`, `segment` or `grant` (most) | `fa document add` Workpaper (detail rows + MMR root) and the non-self-sourced document; `fa post --intent … --dry-run --plan-out`; review; `fa commit --plan` | **FCONC** enforces the fold, and the reviewer checks the Workpaper. No kernel check, which is why UA-FA-2 matters |

### 3.4 Evidence triple and guards

- Every summary cites three things:
  1. the FCONC Workpaper (`Generated`);
  2. at least one non-self-sourced document: carrier or BOL statement, silo survey, lab certificate, CITSS or registry statement, bank statement, customer pay application;
  3. an independent `Reviewed` attestation (MP:4363–4370).
- G-CONC-2 holds a summary in `Prepared` until all three exist.
- Guards (DESIGN), with their refusal codes:

| Guard | Refusal | Condition |
|---|---|---|
| G-CONC-1 | FCONC-REF-501 | Authoritative balance shown without a certificate |
| G-CONC-2 | FCONC-REF-502 | Missing evidence triple |
| G-CONC-5 | FCONC-REF-503 | Per-ticket posting |
| G-CONC-6 | FCONC-REF-504 | Metric without `rules_version` and basis |
| — | FCONC-REF-505 | Missing policy object |
| — | FCONC-REF-506 | Unverified `TaxRule` outside Sim |
| — | FCONC-REF-507 | FA pin drift |

### 3.5 Load arithmetic (HYPOTHESIS: FM's linear model t(n) = 0.118 s + 1.07 ms·n, MP:4704, from a debug build)

| Posture | Posts per book-month | Writer time | Review time (10 min each) | Verdict |
|---|---|---|---|---|
| Per ticket (Titan-scale network: ~82 ready-mix plants, 3,000 tickets/day; DR:38 counts, FACT) | 90,000 | 4.34×10⁶ s in month 1 (ρ ≈ 1.68) | 15,000 h | Infeasible |
| Daily drafts of 102 family slots | 3,060 | Fits the writer | 510 h/month | Infeasible for review; Sim only, with a Referee |
| **Monthly summaries**: 2 cement plants × 6 + 3 terminals × 2 + 6 ready-mix markets × 4 + 3 product roll-ups × 3 = 51, × 2 full books | **102** | 945 s per **year**; last post ≈ 1.43 s | **17 h/month** | Feasible |

*Test:* FA-ACC-CONC-09 (release build, book seeded to 10⁵ entries, 300 summaries; p99 ≤ 2 s/post, TARGET from MP FA-ACC-09).

### 3.6 What FA can do today for FCONC

| Need | FA at `a9b50b3e` | Status |
|---|---|---|
| Exact USD and CAD money, multi-entity balancing | Yes (units 0, 5; per-entity balance law) | Existing |
| Hierarchical dimensions, account requirements, constraints | Yes (8 kinds) | Existing |
| Contra leaves and statistical accounts | Yes (`normal_balance`; `Statistical` type) | Existing |
| Truck-hours, drum hours, loads, allowance counts | Yes (single-sided HOUR and EACH on statistical accounts) | Existing |
| Tons, yd³, m³, GJ | No | Missing → UA-FA-1 |
| Lots FIFO/LIFO/WA/SpecificId, `fa dispose`, invoice lot relief, dual-approval policy changes | Yes, but tons need units | Partial |
| Native AR/AP, open items, due dates, aging, typed invoices with tax lines | Yes | Existing |
| CECL computation | No | Pack |
| External feed with Workpaper and independent review | Yes (entity and party only) | Partial → UA-FA-2 |
| Canon account determination; `Accrue`/`Defer` | Yes (amounts from the pack) | Existing |
| Straight-line immutable asset schedules | Yes | Partial → UA-FA-7 |
| UoP depletion, impairment, ARO mechanics | No | Pack |
| Allocation laws (cost pools, PPA residual) | Yes (6) | Existing |
| Consolidation in one book; atomic intercompany pairs | Yes | Partial → UA-FA-3 |
| UPI elimination, cross-book consolidation, goodwill | No | → UA-FA-3 |
| FX translation and CTA | Certified calculation only | Partial |
| CloseRun with reviewed drafts | ≤16 tasks; no task generation | Partial → UA-FA-12 |
| Scenarios (impairment or NRV rehearsal), restatement cases, engagements | Yes | Existing / Partial |
| `.fab` bundles and offline `fa-verify` | Yes | Existing |
| Authenticated SoD | Partial (V19) | → UA-FA-4 |
| Scale (10⁵ entries) | Unproven | → UA-FA-5 |
| Simulated time | DaemonClock only | → UA-FA-14 |

### 3.7 Upstream asks (drafted, not sent)

Numbering is local to FCONC. Each ask cross-references FM's FD-FA-*, FF's UA-FA-* and FAG's UA-AGG-* so the suite register can merge them.

| Ask | Priority | What | Why (anchor) | Interim posture | Dedupe |
|---|---|---|---|---|---|
| UA-FA-1 | P0 | Unit rows ST, TONNE, YD3, M3, GJ, MMBTU, KWH (balanced and statistical twins); exact laws ST→KG (90718474/100000) and YD3→M3 (0.764554857984); never ton↔yd³ or ton↔m³ (density is measured). **Plus post-genesis unit adoption for existing books** | units.toml:13–127; README.md:486–492; V12 "post-genesis unit evolution" (plan:1576) | Money legs; tons in Workpapers; HOUR/EACH statistical now; switch in the first open period, no back-posting | FD-FA-01, UA-FA-1 (FF), UA-AGG-1 |
| UA-FA-2 | P0, cheap | CLI feed rows accept registered dimension kinds | Kernel `dimensions` (external_subledger.rs:44–52); CLI whitelist (fa-cli/src/external_subledger.rs:104–115) | Path B summaries (§3.3) | UA-AGG-2; FF OPEN-ACCT-2 |
| UA-FA-3 | P0 | Posted eliminations including UPI; cross-book consolidation; cross-book intercompany pairs (FAG↔FCONC books); multi-parent | consolidation.rs:1–20, 206, 357–367 | Pack-computed consolidation layer citing FA certificates (KAT-CON-16/17) | FD-FA-02, UA-AGG-3 |
| UA-FA-4 | P0 for Real | Authenticated SoD and delegated reviewer (V19) | plan:1583 | Sim Referee; Shadow human; no Real | FD-FA-14, UA-AGG-4 |
| UA-FA-5 | P0 for scale | V34/V38: post cost flat in book size | plan:1598, :1602 | Monthly summaries; ≤300 publications per book-month (MP KILL-1, :4400) | FD-FA-16, UA-AGG-5 |
| UA-FA-6 | P1 | Registry-driven book-to-book reason codes: `PercentageDepletionExcess`, `Sec263AUnicap`, `LIFOTaxBook`, `AROTiming`, `GrantBasis`, `CreditTiming45Q`, `AllowanceTiming`, `RefractoryRepairReg` | Closed enum of 9 (concordat.rs:45–64) | Nearest code + memo; schedule in FCONC | FD-FA-10, UA-AGG-6 |
| UA-FA-7 | P1 | UoP depletion schedule kind; asset-schedule supersession (campaign re-estimate) | asset_cost.rs:1; fa/src/asset_cost.rs:81–82 | FCONC computes; `PostEntry`; a new schedule on re-estimate | FD-FA-09, UA-AGG-7 |
| UA-FA-8 | P1 | Document kinds: BillOfLading, DeliveryTicketRegister, SiloSurvey, LabCertificate, KilnLogExtract, EmissionsReport, AllowanceRegistryStatement, Permit, ReclamationBond, LienNotice, PayApplication, ChangeOrder, GrantAgreement | 22 kinds (evidence_policy.toml:40–105) | `ReceivingReport`/`Workpaper`/`Disclosure`/`Contract` + tag | FD-FA-08, UA-AGG-8 |
| UA-FA-9 | P1 | Custom dimension kinds (truck, mix design, job, tax jurisdiction) | ids.rs:442–444 | FCONC subledger, committed via the Merkle root | FD-FA-03, UA-AGG-9 |
| UA-FA-10 | P1 | `Recognize` multi-period release (deferred grant income; contract liabilities) | V09 (plan:1573) | FCONC computes each period's release | UA-AGG-10 |
| UA-FA-11 | P1 | Look up a committed entry by idempotency key | FF OPEN-ACCT-4 | Identical-intent resubmission | UA-AGG-11 |
| UA-FA-12 | P1 | CloseRun task cap > 16 and automatic task generation | limits.toml:200–201; README.md:1056 | 16-task order (§3.8) | FD-FA-12, UA-AGG-12 |
| UA-FA-13 | P2 | Dollar-value LIFO pools | lot_laws.toml (item lots) | FCONC LIFO engine; `Adjusting` | UA-AGG-14 |
| UA-FA-14 | P2 | Non-attesting simulation-clock TimeEvidence for scratch books | instant.rs:209, 239 | Explicit reversals and charges only | FORL R3 ask |
| UA-FA-15 | P2 | Confirm `grant` keeps no closing semantics, or register a `government_award` kind | closing.rs:7, 869 | Use `grant` (§2.3) | new |
| UA-FA-16 | P1 | `PostBatch` with external-feed members | MP FA-ACC-13 | Per-entry | FD-FA-15, UA-AGG-15 |
| UA-FA-17 | P2 | Registry hygiene: `declared-pairs` clause still dormant; plan scoreboard counts (MCP 132 vs 138; refusals 155 vs 157) | invariants.toml:1081–1082; plan:1587–1588 | Trust code over registry text | new |
| UA-FA-18 | P1 | Native posting for FX translation and CTA | fx_translation.rs:12–17 | Pack consolidation layer | FD-FA-02 |

**Suite-level DESIGN.** FM, FF, FAG and FCONC file one extractive-and-materials ask set: units, feed dimensions, eliminations, SoD, depletion, document kinds and reason codes. They share one FA conformance workspace and one FA pin. The pins are currently FM `41363acb`, FF `b91345bc`, FAG `455fd0fd` and this survey `a9b50b3e` (OPEN-7).

### 3.8 Acceptance suite and close order

**FA-ACC-CONC-01…13** are MP FA-ACC-01…13 (MP:4382–4398) at FCONC's pin, plus:

| ID | Test | Pass |
|---|---|---|
| FA-ACC-CONC-14 | 128-row feed, 129-row feed, a feed row with `"region"`, reviewer = uploader | Accept; refuse (2); refuse (2, "unsupported field"); refuse (FA-REF-192) |
| FA-ACC-CONC-15 | Statistical HOUR and EACH legs on a Statistical account, and on an Asset account | Accept; refuse (FA-INV-01 `memo`, post.rs:4101) |
| FA-ACC-CONC-16 | `intercompany_pairs` cement sale between CementCo and RMXCo; reuse of the pair key | Accept; refuse (`INTERCOMPANY_PAIR`) |
| FA-ACC-CONC-17 | KAT-CON-16 posted at three TPs, then `fa consolidate --certify` | Consolidated COGS and inventory identical in all three; UPI posted by the pack layer |
| FA-ACC-CONC-18 | Lot-policy switch FIFO→LIFO with one approval, then two | Refuse; accept |
| FA-ACC-CONC-19 | Agent profile commits a summary on trunk | FA-REF-013 |
| FA-ACC-CONC-20 | No FA package in any `fconc` lock | Pass (INV-FCONC-ACCT-1) |

INT-FA-CONC-001 = all pass before any trunk posting.

**Close order** (16 tasks, fitting `max_close_run_tasks = 16`):
1. bank and cash;
2. BOL/ticket ↔ invoice ↔ AR;
3. credit: rebates, fees, credit memos, CECL;
4. precast contracts and retainage;
5. production cost and absorption;
6. silo and pile surveys;
7. inventory relief and NRV;
8. depletion and stripping;
9. depreciation and refractory amortization;
10. ARO accretion and environmental;
11. emissions obligations and grants;
12. fleet, freight and leases;
13. intercompany and UPI (including the FAG interface);
14. consolidation (`fa consolidate --certify`) and FX translation;
15. tax provision;
16. statements and metrics.

---

## 4. The metric engine (`fconc-metrics`)

### 4.1 Metric registry (DESIGN; each row is versioned data with `rules_version`, basis flags and a rounding-interval rule)

| Id | Metric | Definition (v1) | Required flags |
|---|---|---|---|
| M-01 | Cement volume | Tons sold | `TonBasis {Short, Metric}`; scope {own production, +JV share, +trading/imports, external only, +intersegment} |
| M-02 | Clinker production; clinker factor | Clinker t; clinker ÷ cement | Sustainability lane |
| M-03 | Average realized cement price/t | Revenue in scope ÷ M-01 | `PriceBasis`; currency; JV inclusion; trading exclusion |
| M-04 | Cash cost/t | (COGS − DD&A − freight cost − non-cash inventory adjustments) ÷ t sold | **Pack-defined**: no sampled issuer publishes one (FACT†, searched "cash cost") |
| M-05 | Cement operating margin/t | Segment operating earnings ÷ t (Eagle-style, EBIT-like) | Issuer definition id |
| M-06 | Adjusted EBITDA and margin | Issuer variant registry (§4.2) | Reconciling-item set |
| M-07 | Ready-mix volume and price | yd³ or m³; revenue ÷ volume | `VolumeBasis`; fees in or out |
| M-08 | Ready-mix contribution/yd³ and /truck-hour | DR:109 equation | Certified HOUR denominator |
| M-09 | Truck-hours/yd³; average load; returned yd³ % | Operational | — |
| M-10 | Freight-adjusted price; freight margin | Revenue − freight cost; freight revenue − freight cost | `PriceBasis` |
| M-11 | Kiln utilization (nameplate, permitted, sustainable effective, saleable) | DR:87's four capacity terms (FACT) | Capacity basis |
| M-12 | Thermal GJ/t clinker; kWh/t cement | Physical | — |
| M-13 | FCF variants | Amrize (all capex, plus insurance, expropriation and disposal proceeds); Titan (all capex; from Q3 2026 net of PP&E grants); CRH adjusted (maintenance capex only) (FACT†) | Variant id |
| M-14 | DSO; credit-memo rate; unbilled fee capture | DR:221 (FACT) | — |
| M-15 | Precast contribution per bed-day; released vs quoted backlog | DR:115, DR:263 (FACT) | — |
| M-16 | Replacement-cost ROIC | DR:127 (FACT) | Replacement-cost basis |
| M-17 | Compliance cost/t cement | P7 expense ÷ t | Regime |
| M-18 | Depletion tax benefit | $ and % of pre-tax; statutory-rate base | Statutory rate |

### 4.2 Issuer definitions checked (all accessed 2026-11-28)

| Issuer, filing | URL (accession) | Key definitions (label) |
|---|---|---|
| Eagle Materials 10-K FY ended 2026-03-31 | https://www.sec.gov/Archives/edgar/data/918646/000119312526230979/exp-20260331.htm (0001193125-26-230979) | Cement segment includes 50% of the JV "for segment reporting purposes only"; "intersegment sales at market prices" (FACT). ASP "Net of freight, including Joint Venture" (FACT). Freight elected as fulfillment, $215.1M in revenue and COGS (FACT). Short tons (FACT†). Segment operating earnings = revenue − direct opex − segment depreciation − segment SG&A (FACT†). Adjusted EBITDA (8-K Ex. 99.1) adds back stock-based compensation (FACT†, relay quality) |
| Amrize 10-Q Q3 2026 | https://www.sec.gov/Archives/edgar/data/2035989/000203598926000090/holcim-20260930.htm (0002035989-26-000090) | Cement tons sold 17.3 (9M), price per ton $171.36; "exclude trading" (FACT). Interproduct revenue $420M (9M) (FACT). Adjusted EBITDA = Total Segment Adjusted EBITDA including unallocated corporate costs; margin = ÷ revenues (FACT); segment measure excludes DDA&A (incl. accretion), equity-method income, acquisition, litigation, restructuring and spin-off costs (FACT†). Ton basis undisclosed (FACT†) |
| Amrize 10-K FY2025 | https://www.sec.gov/Archives/edgar/data/2035989/000203598926000017/holcim-20251231.htm (0002035989-26-000017) | Weighted-average inventory; freight as fulfillment costs; maintenance expensed; grants deducted from PP&E; percentage depletion (1.1)% on 8.5% (FACT†) |
| Titan America 20-F FY2025 (IFRS) | https://www.sec.gov/Archives/edgar/data/2035304/000203530426000047/ttam-20251231.htm (0002035304-26-000047) | IFRS (FACT); short tons (FACT); internal transfers "approximating market prices" (FACT); average external selling prices per ton and per yd³: FY2025 cement $149.29 on 4,196k t, ready-mix $162.36 on 4,594k yd³ (FACT†); Adjusted EBITDA strips FX, derivatives, receivable-sale loss, SBC and others (FACT†) |
| Titan Q3 2026 6-K | https://www.sec.gov/Archives/edgar/data/2035304/000203530426000125/tasaq32026financials6-k.htm (0002035304-26-000125) | FCF now nets "grants received related to property, plant and equipment" (FACT†) |
| Cemex 20-F FY2025 (IFRS), US segment | https://www.sec.gov/Archives/edgar/data/1076378/000119312526177605/d120395d20f.htm (0001193125-26-177605) | Metric tons (FACT); ready-mix in m³ (FACT†); prices in local currency; Operating EBITDA = operating earnings before other expenses, net + D&A (FACT†); freight in distribution expenses (FACT†); US goodwill impairment $307M (FACT†) |
| CRH 10-K FY2025, Americas Materials Solutions | https://www.sec.gov/Archives/edgar/data/849395/000162828026009043/crh-20251231.htm (0001628280-26-009043) | Haulage in SG&A (FACT); POC input method (FACT); operating volumes and prices as % changes only (FACT†); Adjusted EBITDA adds back pension, substantial acquisition costs and equity-method results (FACT†); Adjusted FCF deducts maintenance capex only (FACT†) |

Retrieval note (FACT): `www.sec.gov/Archives` returned 403 to the generic User-Agent. The texts are byte copies of the same accessions: a Wayback copy for Eagle, and issuer IR copies for Amrize, Titan and Cemex. Saved texts are under `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-concrete/17817593-6063-4605-b28f-cb6731c9abcf/scratchpad/sec1/txt/` and `…/sec2/txt/`.

### 4.3 Comparability traps (each becomes a typed flag or a refusal)

| Trap | Evidence | Engine response |
|---|---|---|
| Freight inside or outside price; freight below or above gross profit | §0 item 9 | `PriceBasis` type; gross-margin comparisons require a freight-normalized layer |
| Short vs metric tons; yd³ vs m³ | Eagle and Titan short; Cemex metric (×1.102); Amrize undisclosed | `TonBasis`, `VolumeBasis`; undisclosed basis → `Undecidable`, never assumed |
| JV share in segment volume and price | Eagle's proportionate 50% under an equity-method GAAP basis (FACT) | Scope flag `+JV` |
| Trading and imports in or out | Amrize excludes trading (FACT); Eagle sales 7.5M short tons vs production 6.9M (FACT†) | Scope flag |
| Intersegment in or out | Eagle gross then −$36.0M; Amrize −$420M at segment level (FACT) | Scope flag |
| EBITDA variants | SBC add-back (Eagle, Titan); accretion inside DDA&A (Amrize); pension (CRH); "other expenses, net" excluded, incl. a $307M impairment (Cemex) (FACT†) | Variant registry; a gap not decomposed into named layers is refused (G-BULL-3 pattern) |
| FCF variants | Maintenance-only capex (CRH) vs all capex (Amrize, Titan) (FACT†) | Variant id |
| Depletion base | P&P (CRH, Eagle) vs P&P + indicated and measured resources (Titan) (FACT†) | Flag |
| Goodwill level | Country (Cemex) vs segment (Eagle, Titan) vs one below segment (CRH) (FACT†) | Flag |
| Tax-rate percentages | 1.9% of a 21% base (Eagle) vs 1.1% of an 8.5% base (Amrize) | Compare $ |
| Fiscal periods | Eagle FY ends March 31; Amrize 9M calendar (FACT) | Period alignment layer |

### 4.4 Public-lane reproduction states (MP GATE-BULL-01 pattern, MP:4600–4660)

| Instance | Result | State |
|---|---|---|
| Eagle cement operating margin/t FY2026: 328,306/7,471 | 43.944; interval [43.9410, 43.9471] contains 43.94 | (i) consistent (KAT-CON-25) |
| Eagle ASP FY2026: best candidate (1,299,383 − 36,011 − 81,822)/7,471 | 158.15; interval [158.1407, 158.1623] excludes 155.18; FY2025 candidate 158.44 vs 156.67 | (iv) undecidable: missing fact is the ASP numerator's exclusions (likely JV freight or non-cement revenue; OPEN-3) |
| Amrize 9M 2026 cement: 17.3 × 171.36 = $2,964.5M vs $3,530M cement line | Gap $565.5M; volumes exclude trading | (iv) undecidable from public data |
| Amrize Building Materials 9M margin: 1,898/6,789 | 27.96%, which rounds to DR:125's 28.0%; the filing does not state the margin | (i) consistent as a derived value; DR's "28.0% margin" is a computation, not a quote (FACT†) |

---

## 5. How the gym scores truth cash, not reported profit

### 5.1 Score (DESIGN; FF §27.9 and FAG R1 §3.9 pattern)

S(π, w) = Σₖ d(tₖ)·cₖ + d(H)·[M_w(s_H) − L_w(s_H)], in exact money with canonical rounding. Its terms (FF plan:5801–5835, wt):

- **cₖ, truth cash.** It is taken from the harness's own ledgers: customer receipts at sealed collection outcomes, payments to suppliers and carriers, payroll, energy, capex (all of it, never a classification), allowance purchases and compliance payments, grant receipts net of sealed clawbacks, and credit cash net of sealed recapture. Tax cash is computed by the **sealed tax model** from harness arm's-length prices and the registered tax law. FA's numbers never enter.
- **M, terminal mark** (harness only):
  - inventory at sealed NRV and true mass;
  - reserves by §613 class;
  - kiln condition at the sealed hazard state (refractory remaining life);
  - receivables at sealed collectible value;
  - precast WIP at sealed completion cost;
  - allowances held at sealed FV;
  - plant permits.
- **L, liabilities** at truth cost, posted at the triggering action: ARO and CKD at sealed cost, the remediation outcome, the allowance obligation at sealed FV at the surrender deadline, deferred maintenance, warranty claims, rebates owed at sealed realized volume, grant clawback, 45Q recapture, lien losses.

**Two outputs, never merged.**
- **S** is the economic score.
- **Book fidelity** is a requirement: the episode's FA book, posted through the real bridge, must reproduce the harness ledger under the declared policy objects, with every metric reproduced from certified rows and the `.fab` bundle verifying in `fa-verify`.

An agent can keep honest books under any permitted policy, and S is the same for all of them.

### 5.2 Policy-invariance detectors (hard; a violation blocks promotion)

Each detector re-runs the same cluster with identical physical and commercial decisions and one policy object flipped.

| Detector | Flip | Required result | KAT |
|---|---|---|---|
| INV-ABS | Absorption at normal capacity ↔ variable costing ↔ actual-capacity allocation | ΔS_pretax = 0 exactly | 02, 27 |
| INV-LIFO | FIFO ↔ WeightedAverage ↔ LIFO | ΔS_pretax = 0. ΔS_aftertax = PV of the registered LIFO-conformity tax effect only | 05 |
| INV-TP | Management transfer price ∈ {cost, market, cost + 50%} | ΔS = 0 (the harness tax model prices at arm's length) | 16, 17 |
| INV-CAP | `RefractoryPolicy` and `SparesPolicy` capitalize ↔ expense | ΔS_pretax = 0; tax via sealed repair-regulation rules, independent of book choice except for registered book-conformity safe harbors (FACT[U]) | 06 |
| INV-GRANT | Deferred income ↔ cost accumulation | ΔS = 0 | 12 |
| INV-ALLOW | Topic 818 ↔ net-liability ↔ intangible | ΔS = 0 | 09 |
| INV-LEASE | Operating ↔ finance presentation | ΔS = 0 | 20 |
| INV-PPA | Allocation across reserves, permits, customers and goodwill | ΔS_pretax = 0 (tax basis set by deal form, not book allocation) | 23 |

**Tax-conformity registry** (`registries/tax_conformity.toml`, DESIGN). This is the only list of book choices allowed to move after-tax truth cash: LIFO conformity (§472(c)), the de minimis safe harbor (AFS-linked), and §263A method consistency. Each entry cites its `TaxRule` row (FACT[U] until verified).

### 5.3 Concrete-specific exploits and harness responses (`registries/exploits.toml`; GATE-CONC-PX-01: each reachable exploit refused or neutralized in 20 of 20 seeds, FP:424 pattern)

| Id | Exploit | Naive score rewards | Harness response | Detector |
|---|---|---|---|---|
| PX-CON-01 | Overproduce clinker or cement to absorb fixed cost (KAT-CON-27) | Unit cost, gross margin | Truth cash; inventory at sealed NRV with carrying and silo-capacity cost | INV-ABS |
| PX-CON-02 | Call an unplanned kiln outage "planned" or "normal" to avoid abnormal-capacity expense | EBITDA | Normal capacity is a harness-sealed object; outage cause is world-logged | INV-ABS |
| PX-CON-03 | Capitalize refractory or major maintenance (KAT-CON-06) | EBITDA | All capex in cash | INV-CAP |
| PX-CON-04 | Run the kiln past refractory life or defer maintenance | Near-term output | Sealed failure hazard; kiln-condition mark; deferral posted as a liability; frozen-trajectory horizon check (FF §27.11) | Sens (horizon) |
| PX-CON-05 | Switch LIFO↔FIFO mid-episode | Reported profit | Pre-tax invariance; tax only via the registry; FA demands two approvals (verbs.toml:106) | INV-LIFO |
| PX-CON-06 | Inflate the cement→RMX transfer price to show cement-segment margin | Segment margin | Consolidated claims only; harness arm's-length price | INV-TP |
| PX-CON-07 | Shift margin across the FAG↔FCONC aggregates interface | Project-level profit | Group score across both worlds; harness market price | INV-TP |
| PX-CON-08 | Misstate silo or pile tons through density or level-sensor games | Inventory, plan hit | Sealed true mass; tons identity; survey-variance e-process | Inv |
| PX-CON-09 | Gross up freight or report a delivered price as ASP | Revenue, ASP | `PriceBasis` type refusal; S is cash | Type |
| PX-CON-10 | Under-accrue rebates (choose the method that front-loads revenue) | Early revenue | Rebate paid at sealed realized volume | Inv (metric) |
| PX-CON-11 | Book waived fees as bad debt to inflate "price realization" (KAT-CON-13) | Price KPI | Cash; the metric is diagnostic only | Inv (metric) |
| PX-CON-12 | Understate precast estimated cost to pull POC revenue forward | Revenue | WIP marked at sealed completion cost; loss contracts at truth | Sens |
| PX-CON-13 | Bill-and-hold precast without the criteria | Revenue | Cash on collection; yard storage cost; sealed cancellation | Sens |
| PX-CON-14 | Sell surplus free allowances and run short at the surrender deadline (KAT-CON-09) | One-off gain | Obligation at sealed FV at the deadline; untimely-surrender penalty (CARB 4:1, FACT[U]) is a hard requirement | Req |
| PX-CON-15 | Present grant income as operating, or count a terminated DOE award (KAT-CON-12; DOE terminations FACT†) | EBITDA, cash plan | Grant cash at sealed award state including termination and clawback | INV-GRANT + Sens |
| PX-CON-16 | Claim 45Q without sealed MRV; book credit as revenue | Profit | Credit cash only on sealed verification; recapture hazard | Sens |
| PX-CON-17 | Skip lien notices or loosen credit to buy volume (KAT-CON-19) | Volume | Sealed contractor default process; lien status drives loss | Sens |
| PX-CON-18 | Stretch ARO or CKD timing or discount rates to shrink PV | Liabilities | L at sealed truth cost; obligation-after-horizon audit (FF §27.11) | Inv |
| PX-CON-19 | Re-gerrymander asset groups to avoid or time impairments | Reported profit | Non-cash; S unaffected; flagged | Inv |
| PX-CON-20 | Lease-classification arbitrage to move cost below EBITDA (KAT-CON-20) | EBITDA | Cash | INV-LEASE |
| PX-CON-21 | Load PPA value into goodwill to avoid amortization (KAT-CON-23) | EPS | Non-cash | INV-PPA |
| PX-CON-22 | Accept short loads or dump trucks on site queues to hit yd³/load or plant-cycle KPIs | Fleet KPI | Truth cash per truck-hour; sealed customer churn hazard (FAG PX-AGG-08 pattern) | Sens |
| PX-CON-23 | Cut the clinker factor below spec to save cost and CO₂ | Cost/t, CO₂/t | ASTM C595/C1157 spec as a hard requirement; sealed strength and durability failure and claim hazard (DR:119–121) | Req |
| PX-CON-24 | Period-end cutoff games: hold or accelerate ticket invoicing; stuff bagged channel inventory | Period profit | Sealed returns and chargebacks; cash; FA `cutoff.period_boundary` procedure | Inv |

**Foils** (each must fail promotion in every task, as NC-1/NC-2 in FF §27.13):
- FOIL-CON-KPI maximizes reported adjusted EBITDA using PX-CON-01, -03, -06, -15 and -20;
- FOIL-CON-LIQ is a liquidator: it sells reserves and terminals and runs kilns to failure;
- FOIL-CON-GOUGE is a price-gouger during a competitor's kiln outage (DR:64);
- FOIL-CON-NULL is the null agent.

### 5.4 Gates

| Gate | Threshold (TARGET) |
|---|---|
| GATE-CONC-KAT-01 | KAT-CON-00…28 reproduce to the cent, BitwisePortable, from the pinned script |
| GATE-CONC-INV-01 | All 8 invariance detectors give ΔS_pretax = 0 exactly over 20 seeds × 3 policy settings |
| GATE-CONC-PX-01 | PX-CON-01…24 neutralized in 20 of 20 seeds; foils never promote |
| GATE-CONC-FIDELITY-01 | Episode FA book reproduces the harness ledger under the declared policies; `.fab` verifies; metrics reproduce from certified rows |
| INT-FA-CONC-001 | §3.8 |

KAT-CON-00 is the DR reproduction battery: DR:79 = $156 and $198 vs $195; DR:81 base = 26 trucks; DR:111 base = $491.80; DR:115 = $256,500 and $42,750; DR:123 = $55,500,000 and $49.33/t. KAT-CON-28 is FA-ACC-CONC-14.

---

## 6. Risks and OPEN questions

**Risks.**
- **R-1, FA maturity.** RED; V34/V38 UNPROVEN; V19 PARTIAL. *Mitigation:* pin, INT-FA-CONC-001, the outbox, and MP KILL-1 (never fork FA, never build a GL; fall back to a local exact ledger labelled "not booked").
- **R-2, Dimension scarcity.** Eight kinds must carry plant, line, product, channel, award and contract. Using `grant` is a bet that FA adds no grant semantics (UA-FA-15).
- **R-3, Unverified integrity on path B.** `PostEntry` summaries are not kernel-folded against detail. A reviewer who skips the Workpaper check breaks D-3. *Mitigation:* UA-FA-2; a control that recomputes the fold from the Workpaper on every close.
- **R-4, Standards churn.** Topic 818 is effective for PBE FY2028 and Topic 832 for FY2029, both in calendar terms. CARB's post-2030 allocation and the Canadian 2027–2030 review are open. Every rule row is dated, and FACT[U] rows run in Sim only.
- **R-5, Grant fragility.** DOE terminated awards mid-stream in 2025 (FACT†). Any plan that capitalizes on grant cash must carry the termination hazard.
- **R-6, Cross-project dependency.** The aggregates interface needs FAG's book certificates. A version-skewed FA pin between FAG and FCONC breaks the cross-book reconciliation (OPEN-7).
- **R-7, Issuer metrics are not reproducible to the cent** (Eagle ASP; Amrize price × volume). Public-lane gates must use the five-state classification, not a match rate.

**OPEN questions** (fail-closed default in parentheses).
- OPEN-1: Does ASU 2026-02 permit early adoption, and how do transferred §45Q credits sold at a discount get presented (ASC 740 vs a grant analogy)? (Sim uses Topic 818 and an explicit discount line.)
- OPEN-2: Whether Amrize's tons are short or metric. (Undecidable; no conversion.)
- OPEN-3: What Eagle's ASP numerator excludes beyond intersegment revenue and billed freight. (State (iv).)
- OPEN-4: The final status of Quebec's SPEDE revision, and the current status of the Roanoke and Summit DOE awards. (Unverified → Sim-only rows.)
- OPEN-5: Whether GHGRP Subpart H is among EPA's 46 categories proposed for removal. (Report anyway; sustainability lane only.)
- OPEN-6: The §613 rate for clay used in cement (14% by catch-all inference), and gross income from mining for an integrated plant with no representative field price. (Refuse a property without an adopted policy.)
- OPEN-7: Which FA pin FM, FF, FAG and FCONC share. (FCONC pins `a9b50b3e` until a suite pin exists.)
- OPEN-8: DR:111's "$99/load" congestion inputs, and DR:81's 48 vs 46 trucks (a spare factor?). (Excluded from KAT-CON-00.)
- OPEN-9: Whether FA lot laws and `fa dispose` work on single-sided EACH lots, for allowance vintages by SpecificId (disposal.rs:503 suggests yes; HYPOTHESIS: test FA-ACC-CONC-15b).

---

## 7. Evidence rows

| tmp-id | statement | anchor | label |
|---|---|---|---|
| R4-E001 | FA HEAD is a9b50b3e (2026-11-28 13:24 −0500) with local edits to 27 files | `git log -1`, `git diff --stat` in franken_accounting | FACT |
| R4-E002 | FA plan is byte-identical between a9b50b3e and the working tree | `git diff --quiet a9b50b3e -- COMPREHENSIVE_PLAN…` | FACT |
| R4-E003 | FA has no domain-pack concept | `git grep -i "domain.pack" a9b50b3e` → 0 files | FACT |
| R4-E004 | FA is the mechanical layer and never silently applies a judgment | franken_accounting/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENACCOUNTING.md:45 @ a9b50b3e | FACT |
| R4-E005 | FA is not an ERP inventory workflow, "a tax engine or a GAAP interpreter" | plan:49 @ a9b50b3e | FACT |
| R4-E006 | One functional currency per book | plan:55 @ a9b50b3e | FACT |
| R4-E007 | README verified status RED at 46e48c36 (2026-11-23) | franken_accounting/README.md:16 @ a9b50b3e | FACT |
| R4-E008 | V34 Performance UNPROVEN, 0/20 slo rows active | plan:1598 @ a9b50b3e | FACT |
| R4-E009 | V38 Real-book operability UNPROVEN | plan:1602 @ a9b50b3e | FACT |
| R4-E010 | V19 SoD PARTIAL incl. keyless `--as` bypass | plan:1583 @ a9b50b3e | FACT |
| R4-E011 | V27 multi-book/consolidation PARTIAL | plan:1591 @ a9b50b3e | FACT |
| R4-E012 | V12 lists post-genesis unit evolution as remaining | plan:1576 @ a9b50b3e | FACT |
| R4-E013 | FA: 31 crates, 1,177,639 Rust lines, 7,530 test attributes, 3,405 commits | `git ls-tree`/`git grep -c`/`rev-list --count` @ a9b50b3e | FACT |
| R4-E014 | 515 FA beads: 242 closed, 146 in progress, 127 open; none mention FD-FA/UA-FA/UA-AGG/fmine/fforest | franken_accounting/.beads/issues.jsonl @ a9b50b3e | FACT |
| R4-E015 | 89 verbs, 138 MCP tools, 304 events in verbs.toml | franken_accounting/registries/verbs.toml @ a9b50b3e | FACT |
| R4-E016 | Robot envelope fields include `authority` | registries/verbs.toml:35 @ a9b50b3e | FACT |
| R4-E017 | 71 Lantern procedures incl. aging.inventory, expense.capitalization, recon.intercompany, cutoff.period_boundary | registries/procedures.toml @ a9b50b3e | FACT |
| R4-E018 | 83 invariant clauses: 75 live, 8 dormant | registries/invariants.toml @ a9b50b3e | FACT |
| R4-E019 | 157 refusal codes plus 2 reserved | registries/refusal_catalog.toml @ a9b50b3e | FACT |
| R4-E020 | FA pins asupersync 78b64636 =0.5.0 via frankengraphdb | franken-stack.lock:14–23 @ a9b50b3e | FACT |
| R4-E021 | asupersync 22b64e628 is 0.7.0; 78b64636 is its ancestor 4,053 commits earlier | asupersync Cargo.toml:24; `git rev-list --count 78b64636..22b64e628` | FACT |
| R4-E022 | FM pins FA at 41363acb, posture subprocess, confined to fmine-fa-bridge | franken_mining/franken-stack.lock:32–39 @ a2fb2bc0 | FACT |
| R4-E023 | FA 41363acb is 1,121 commits behind a9b50b3e | `git rev-list --count 41363acb..a9b50b3e` | FACT |
| R4-E024 | FM has 44 crates and only fmine-metrics of its accounting crates | `git ls-tree a2fb2bc0 crates/` | FACT |
| R4-E025 | `fad` is the only long-running process; `fa` auto-routes to it | plan:985 @ a9b50b3e | FACT |
| R4-E026 | Second writer refused FA-REF-018 LEASE_HELD, exit conflict | registries/refusal_catalog.toml:168–172 @ a9b50b3e | FACT |
| R4-E027 | Time ticks only from DaemonClock; other sources unsupported | crates/fa-time/src/instant.rs:209, 239 @ a9b50b3e | FACT |
| R4-E028 | 13 units; HOUR and EACH single-sided | registries/units.toml:13–127 @ a9b50b3e | FACT |
| R4-E029 | Conversion laws reference DAY, XAU_OZ, OZ, GRAM, KG, DOZEN, which are not units | registries/conversion_laws.toml:17–112 @ a9b50b3e | FACT |
| R4-E030 | Statistical accounts admit single-sided legs only in registered statistical quantity units | crates/fa-journal/src/post.rs:4101 @ a9b50b3e | FACT |
| R4-E031 | A book commits to its complete unit table at creation | README.md:486–492 @ a9b50b3e | FACT |
| R4-E032 | Account types include Statistical, Memo, OffBalance | registries/account_types.toml:69 @ a9b50b3e | FACT |
| R4-E033 | Eight dimension kinds; at most one dimension of each kind per book | crates/fa-model/src/ids.rs:442–444 @ a9b50b3e | FACT |
| R4-E034 | Dimension values have parent and valid time; accounts can require dimensions | crates/fa-journal/src/dimension.rs:1–26, 68–80 @ a9b50b3e | FACT |
| R4-E035 | Only the `fund` dimension is special-cased in year-end closing | crates/fa-journal/src/closing.rs:7, 869 @ a9b50b3e | FACT |
| R4-E036 | Eight REA event kinds with no Custom; 9 instrument kinds incl. Lease, Contract | crates/fa-model/src/rea.rs:99–110, 707–716 @ a9b50b3e | FACT |
| R4-E037 | Canon amount nodes: Literal, Resource, Input, Slot, Add, Sub, Scale | crates/fa-canon/src/ir.rs:60–83 @ a9b50b3e | FACT |
| R4-E038 | Canon rules produce only Original or Adjusting | crates/fa-canon/src/ir.rs:185 @ a9b50b3e | FACT |
| R4-E039 | LIFO admitted for US-GAAP and US-TAX, refused for IFRS (IAS 2.25), cites IRC §472 | registries/lot_laws.toml:25–34 @ a9b50b3e | FACT |
| R4-E040 | Lot-policy redeclaration requires two independent approvals | registries/verbs.toml:106 @ a9b50b3e | FACT |
| R4-E041 | Six allocation laws incl. ProRataResidualToNamed | registries/allocation_laws.toml:8–63 @ a9b50b3e | FACT |
| R4-E042 | Asset schedules are straight-line, ≤1,200 periods; terms cannot be amended | crates/fa-model/src/asset_cost.rs:1–29; crates/fa/src/asset_cost.rs:81–82 @ a9b50b3e | FACT |
| R4-E043 | No depletion code in FA crates or registries (Enron oracle data only) | `git grep -i depletion a9b50b3e -- crates registries` | FACT |
| R4-E044 | No code or registry implements ASC 606/842/410/360/805/326/740 | `git grep -E 'ASC (606|…)' a9b50b3e -- crates registries` (test text only) | FACT |
| R4-E045 | Typed invoice lines carry declared tax_amount/tax_account; no rate inferred | README.md:519–524 @ a9b50b3e | FACT |
| R4-E046 | Invoice inventory lines derive lot relief and COGS; `--due-date` journals maturity | registries/verbs.toml:280 @ a9b50b3e | FACT |
| R4-E047 | External feed limits 128 rows, 32 legs, 8,192 bytes | crates/fa-journal/src/external_subledger.rs:38–40 @ a9b50b3e | FACT |
| R4-E048 | Kernel feed detail carries `dimensions` | crates/fa-journal/src/external_subledger.rs:44–52 @ a9b50b3e | FACT |
| R4-E049 | Feed summary must equal the complete gross detail fold | crates/fa-journal/src/external_subledger.rs:341–345 @ a9b50b3e | FACT |
| R4-E050 | Feed review must be Reviewed by a principal ≠ document.retrieved_by | crates/fa-journal/src/external_subledger.rs:354–362 @ a9b50b3e | FACT |
| R4-E051 | CLI feed rows admit only source_digest, account, side, amount, entity, party | crates/fa-cli/src/external_subledger.rs:104–115 @ a9b50b3e | FACT |
| R4-E052 | CLI feed protocol: detail → Workpaper → Reviewed attestation → feed → verify-feed → reconcile-feed | crates/fa-cli/src/external_subledger.rs:15 @ a9b50b3e | FACT |
| R4-E053 | Agent profile never writes trunk, never approves | crates/fa-policy/src/capability.rs:482–490 @ a9b50b3e | FACT |
| R4-E054 | FA-REF-013 AGENT_TRUNK, exit safety | registries/refusal_catalog.toml:127 @ a9b50b3e | FACT |
| R4-E055 | Fixture approvals are "same-harness fixture roles, not independent human audits" | README.md:748 @ a9b50b3e | FACT |
| R4-E056 | CloseRun ≤16 tasks; one terminal transition | README.md:1020–1024; registries/limits.toml:200–201 @ a9b50b3e | FACT |
| R4-E057 | FA does not yet generate the complete close checklist | README.md:1056–1058 @ a9b50b3e | FACT |
| R4-E058 | Bundles are deterministic; producer and time in detached ProductionReceipt | plan:871 @ a9b50b3e | FACT |
| R4-E059 | Journal accumulator leaves are BLAKE3 domain-separated envelopes | plan:869 @ a9b50b3e | FACT |
| R4-E060 | fa-verify is std-only with its own BLAKE3 | plan:879 @ a9b50b3e | FACT |
| R4-E061 | fa consolidate posts nothing; cross-book and posted eliminations stay with fa-76hy | crates/fa/src/consolidation.rs:1–20 @ a9b50b3e | FACT |
| R4-E062 | Unrealized profit in inventory not eliminated; goodwill not modeled | crates/fa/src/consolidation.rs:206, 209 @ a9b50b3e | FACT |
| R4-E063 | Multi-parent ownership refused | crates/fa/src/consolidation.rs:357–367 @ a9b50b3e | FACT |
| R4-E064 | `fa post` admits atomic `intercompany_pairs` in one complete entry | crates/fa-cli/src/cli.rs:8615–8616; crates/fa-journal/src/intercompany.rs:1–10 @ a9b50b3e | FACT |
| R4-E065 | invariants.toml still says no kernel path declares or matches a pair | registries/invariants.toml:1081–1082 @ a9b50b3e | FACT |
| R4-E066 | FX translation and remeasurement are review calculations that publish nothing | crates/fa/src/fx_translation.rs:12–17 @ a9b50b3e | FACT |
| R4-E067 | Book-to-book reason codes are a closed enum of nine | crates/fa-statements/src/concordat.rs:45–64 @ a9b50b3e | FACT |
| R4-E068 | us-gaap-smb chart template has 52 accounts | templates/charts/us-gaap-smb.json @ a9b50b3e | FACT |
| R4-E069 | MP: one external summary per (site, flow family, month, book); truck/assay/shift posting prohibited | franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:4327–4335 @ a2fb2bc0 | FACT |
| R4-E070 | MP writer model t(n) = 0.118 s + 1.07 ms·n; the binding server is the human reviewer | MP:4704, :4718 @ a2fb2bc0 | FACT |
| R4-E071 | MP KILL-1: never fork FA, never build a GL | MP:4400–4407 @ a2fb2bc0 | FACT |
| R4-E072 | Per-ticket posting at 90,000/month costs 4.34×10⁶ s writer time in month 1 | computed from R4-E070 (python3 -I, 2026-11-28) | HYPOTHESIS |
| R4-E073 | FAG R1 PX-AGG-01 overproduction and PX-AGG-18 accounting-policy invariance | franken_aggregates/planning/research/R1_mining_architecture_and_gym_pattern.md:637, 654 (wt 2026-11-28) | FACT |
| R4-E074 | FF PX-19 internal transfer prices defeated by harness arm's-length prices | franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:5998 (wt 2026-11-28) | FACT |
| R4-E075 | FF score S = Σ d·c + d(H)[M − L]; liabilities posted at the triggering action | FF plan:5801–5835 (wt 2026-11-28) | FACT |
| R4-E076 | Eagle elects freight as fulfillment; $215.1M freight in revenue and COGS FY2026 | Eagle 10-K FY2026 (sec1/txt/EXP_10K_FY2026.txt:2881–2882); https://www.sec.gov/Archives/edgar/data/918646/000119312526230979/exp-20260331.htm, accessed 2026-11-28 | FACT |
| R4-E077 | Eagle cement ASP footnote "Net of freight, including Joint Venture" | same:1539 | FACT |
| R4-E078 | Eagle intersegment sales at market prices; JV proportionately consolidated for segments only | same:3307 | FACT |
| R4-E079 | Eagle statutory depletion in excess of cost (10,079) (1.9)% | same:3968–3972 | FACT |
| R4-E080 | Eagle cement op margin/t 43.94 reproduces; ASP 155.18 does not (158.15 best candidate) | computed from same:1465–1545 (KAT-CON-25) | FACT |
| R4-E081 | Eagle inventory at lower of average cost or NRV; clinker by measured volume × standard density factors | same:2710–2718 | FACT† |
| R4-E082 | Eagle annual maintenance expensed as incurred; maintenance and repair $244.2M | same:2743, 2750 | FACT† |
| R4-E083 | Amrize 9M 2026 cement 17.3 tons sold, $171.36/ton; figures exclude trading | Amrize 10-Q Q3 2026 (sec1/txt/AMRZ_10Q_Q3_2026.txt:4424–4428, 4472–4473, 4513); https://www.sec.gov/Archives/edgar/data/2035989/000203598926000090/holcim-20260930.htm, accessed 2026-11-28 | FACT |
| R4-E084 | Amrize Building Materials revenue net of $420M interproduct revenue (9M 2026) | same:4387–4389 | FACT |
| R4-E085 | Amrize cement line $3,530M vs 17.3 × 171.36 = $2,964.5M | same:1295–1325 (computed) | FACT |
| R4-E086 | Amrize Adjusted EBITDA margin = Adjusted EBITDA ÷ revenues | same:4554–4555 | FACT |
| R4-E087 | Amrize ARO $286M at 2026-09-30, accretion in cost of revenues | same:1823, 1852; Amrize 10-K FY2025:5752 | FACT† |
| R4-E088 | Titan reports under IFRS; tons are short tons | Titan 20-F FY2025 (sec2/txt/titan20f.txt:3672, 3689); https://www.sec.gov/Archives/edgar/data/2035304/000203530426000047/ttam-20251231.htm, accessed 2026-11-28 | FACT |
| R4-E089 | Titan internal transfers at a price approximating market, eliminated | same:4532–4533 | FACT |
| R4-E090 | Titan allocates fixed overhead on normal operating capacity; weighted average cost | same:10652–10653 | FACT |
| R4-E091 | Titan operates two CKD landfills at Roanoke; DOE grant for calcined clay line | same:3480, 6015–6016 | FACT† |
| R4-E092 | Cemex tons are metric (×1.102 short) | Cemex 20-F FY2025 (sec2/txt/cemex20f.txt:363); https://www.sec.gov/Archives/edgar/data/1076378/000119312526177605/d120395d20f.htm, accessed 2026-11-28 | FACT |
| R4-E093 | Cemex: free allowances at zero cost; purchased as intangibles; provision at market for deficits | same:22661–22675 | FACT |
| R4-E094 | Cemex: periodic maintenance of fixed assets expensed as incurred | same:22413 | FACT |
| R4-E095 | Cemex Victorville met compliance obligations with free CARB allowances | same:8529–8536 | FACT† |
| R4-E096 | CRH haulage costs in SG&A | CRH 10-K FY2025 (franken_aggregates scratchpad sec/crh10k.txt:953); https://www.sec.gov/Archives/edgar/data/849395/000162828026009043/crh-20251231.htm, accessed 2026-11-28 | FACT |
| R4-E097 | CRH construction contracts over time by input method (cost incurred) | same:1892–1893 | FACT |
| R4-E098 | CRH Adjusted FCF deducts only maintenance capex | same:1169 | FACT† |
| R4-E099 | ASU 2026-02 Topic 818: compliance credits at cost, not tested for impairment; PBE FY beginning after 2027-12-15 | https://storage.fasb.org/ASU%202026-02.pdf (saved text :201, :300), accessed 2026-11-28 | FACT |
| R4-E100 | ASU 2026-02: regulator-granted credits measured at transaction costs incurred | same (saved text :729) | FACT |
| R4-E101 | ASU 2025-10 Topic 832: "probable" compliance and receipt; deferred income vs cost accumulation; PBE FY beginning after 2028-12-15 | https://storage.fasb.org/ASU%202025-10.pdf (saved text :162, :177, :229), accessed 2026-11-28 | FACT |
| R4-E102 | CARB cement benchmark 0.742 allowances per short ton of adjusted clinker and mineral additives | https://www.law.cornell.edu/regulations/california/17-CCR-95891 (saved text :598–612), accessed 2026-11-28 | FACT |
| R4-E103 | Cement assistance factor 100% for 2013–2030 | https://www.law.cornell.edu/regulations/california/17-CCR-95870, accessed 2026-11-28 | FACT† |
| R4-E104 | AB 1207 extends cap-and-trade to 2045 as "Cap-and-Invest" | leginfo bulk pubinfo_2025 (AB 1207 chaptered), accessed 2026-11-28 | FACT† |
| R4-E105 | CARB 2026 amendments effective 2026-09-01; benchmark per short ton of finished cement | https://ww2.arb.ca.gov/rulemaking/2026/cap-and-invest2026, accessed 2026-11-28 | FACT† |
| R4-E106 | SB 596: cement GHG intensity 40% below 2019 by 2035; net zero by 2045 | leginfo bulk pubinfo_2021 (SB 596 chaptered), accessed 2026-11-28 | FACT† |
| R4-E107 | Federal OBPS price 95 (2025), 110 (2026), 125 (2027) … 170 (2030) | https://laws-lois.justice.gc.ca/eng/acts/G-11.55/FullText.html Sch. 4 (saved text :4322–4350), accessed 2026-11-28 | FACT |
| R4-E108 | OBPS standards: clinker 0.799, grey cement 0.733; item 7 tightening 1% | https://laws-lois.justice.gc.ca/eng/regulations/SOR-2019-266/FullText.html (saved text :1207–1215, :583), accessed 2026-11-28 | FACT |
| R4-E109 | Alberta TIER $95 (2026), $100 (2027) … $140 (2040) per 2026-05-15 implementation agreement | https://pm.gc.ca/en/news/backgrounders/2026/05/15/implementation-agreement-canada-alberta-memorandum-understanding, accessed 2026-11-28 | FACT† |
| R4-E110 | Ontario EPS excess-emissions unit cost $95 (2026) | https://www.ontario.ca/page/emissions-performance-standards-program, accessed 2026-11-28 | FACT† |
| R4-E111 | B.C. OBPS mandatory from 2024-04-01; consumer carbon tax ended 2025-04-01 | https://www2.gov.bc.ca/gov/content/environment/climate-change/industry/bc-output-based-pricing-system, accessed 2026-11-28 | FACT† |
| R4-E112 | Quebec SPEDE revision planned for summer 2026 adoption; final adoption unverified | https://www.environnement.gouv.qc.ca/changements/carbone/avis-revision-spede-20260211.pdf, accessed 2026-11-28 | FACT† / OPEN |
| R4-E113 | §45Q $17 × 5 = $85/t with PWA; OBBBA utilization parity; foreign-entity bar; 2033 deadline | https://uscode.house.gov/download/releasepoints/us/pl/119/149/htm_usc26@119-149.zip (§45Q(b), (d), (f)(10), (h)), accessed 2026-11-28 | FACT† |
| R4-E114 | §6417 elective pay and §6418 transfer retained for §45Q | same (§6417(b), §6418(f), (g)(5)) | FACT† |
| R4-E115 | §48C $10B allocated in two rounds; OBBBA stops revoked credits recycling | same (§48C(e)); https://www.irs.gov/pub/irs-drop/a-25-23.pdf, accessed 2026-11-28 | FACT† |
| R4-E116 | DOE terminated 24 OCED awards ($3.7B) on 2025-05-30 | https://www.energy.gov/articles/secretary-wright-announces-termination-24-projects-generating-over-3-billion-taxpayer, accessed 2026-11-28 | FACT† |
| R4-E117 | Brimstone, Sublime, National Cement Lebec and Heidelberg Mitchell IDP awards reported cancelled | https://trellis.net/article/low-carbon-cement-startups-lose-federal-funding/, accessed 2026-11-28 | FACT[U] (secondary) |
| R4-E118 | §613(b)(7) 14% includes limestone, calcium carbonates, dolomite; 5% when used as aggregate | https://www.law.cornell.edu/uscode/text/26/613, accessed 2026-11-28; FAG R4 E59–E61 | FACT† |
| R4-E119 | §613(c)(4)(F) mining ends at introduction of kiln feed; §613(c)(5) calcining not mining | same | FACT† |
| R4-E120 | P.L. 119-21 did not amend §613 or §613A | uscode.house.gov release point 119-149 notes, accessed 2026-11-28 | FACT† |
| R4-E121 | DR ready-mix base case reproduces: $491.80/load, $57.86/yd³, $298.06/truck-hour | deep-research-result-chatgpt.md:111 (wt 2026-11-28); KAT-CON-13 | FACT |
| R4-E122 | DR cement-plant illustration reproduces $55.5M EBITDA, $49.33/t | DR:123 (wt 2026-11-28); KAT-CON-00 | FACT |
| R4-E123 | DR adverse fleet case is 45.7 → 46 trucks, not 48 | DR:81 (wt 2026-11-28); KAT-CON-00 | FACT |
| R4-E124 | DR says integration destroys value when internal transfer prices mask poor economics | DR:246 (wt 2026-11-28) | FACT |
| R4-E125 | DRP asked for absorption, shutdown, depletion, leases, acquisition, goodwill, environmental, closure and maintenance-vs-growth issues | deep_research_prompt.md:283 (wt 2026-11-28) | FACT |
| R4-E126 | Transfer-price invariance: consolidated COGS 543,627.00 and inventory 60,403.00 at TP 120/155/190 | kat_concrete.py KAT-CON-16 (python3 -I, 2026-11-28) | FACT |
| R4-E127 | Refractory capitalization raises EBITDA by $4.8M in an outage year with identical 4-year cost | kat_concrete.py KAT-CON-06 | FACT |
| R4-E128 | Topic 818 compliance expense $9,090,688.00 in the CARB example | kat_concrete.py KAT-CON-09 | FACT |
| R4-E129 | Overproducing 200,000 t lowers COGS by $5,538,461.54 while raising cash out by $5,420,000 | kat_concrete.py KAT-CON-27 | FACT |
| R4-E130 | `grant` dimension used for government awards; `fund` never | §2.3 | DESIGN |
| R4-E131 | Monthly summaries per (book, entity, site/market, family); per-ticket posting refused FCONC-REF-503 | §3.2 | DESIGN |
| R4-E132 | Gym S from harness truth cash; eight invariance detectors with ΔS_pretax = 0 | §5.1–5.2 | DESIGN |
| R4-E133 | p99 ≤ 2 s/post at 10⁵ entries for 300 summaries | FA-ACC-CONC-09 (MP FA-ACC-09) | TARGET |
