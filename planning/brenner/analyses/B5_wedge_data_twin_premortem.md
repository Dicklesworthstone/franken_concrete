# Pass B5 — Wedge, Data, National Twin, and Pre-Mortem

| Field | Value |
|---|---|
| **Pass** | B5 — Wedge, data, national twin and pre-mortem (Phases 3–4 merged) |
| **Pane** | `agy_1` · Session `RS-20261128-how-should-frankenconcrete-be` |
| **Pivotal question** | Which first end-to-end wedge, public-data and licence architecture, national network twin design, real-lane forecast slate, 6/12/24-month build order (with up-front gate arithmetic and kill criteria), and 18-month pre-mortem countermeasures make FrankenConcrete both fast-to-prove and evidence-honest? (PU-5, PU-10; AS-02, AS-05, AS-06, AS-08) |
| **Inputs read** | `intake/question_of_record.md`; `intake/MO-PASS-B1-B7.md`; `MOR_CASE.md` (header, Parts A–C E001–E365, footer/Digest Corrections); `planning/research/R6_public_data_catalog_us_canada.md` + `R6_public_data_catalog.csv` (198 rows) + `R6_samples/*`; `planning/research/R2_mining_subsystems_and_concrete_analogues.md` (§1, §4, §9–§10); `planning/research/R7_technical_methods_and_vendor_landscape.md` (§1, §4–§6); `deep-research-result-chatgpt.md` (:150–271); `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md` (§5, §36–§38, §40); `franken_aggregates/planning/PLAN_SPINE.md` |
| **Commits / snapshots checked** | `franken_mining@11c5ca27`; `frankensim@09fa00f3`; `asupersync@a97b22e9` (`v0.7.0=d6364ac4`); `franken_forestry` (`wt 2026-11-28`); `franken_aggregates/planning/PLAN_SPINE.md` (`wt 2026-11-28`); `R6_samples/` SHA-256 verified per MOR_CASE Part C |
| **Probes executed** | `python3 -I deliverables/scripts/b5_empirical_probes.py`; `python3 -I deliverables/scripts/b5_verify_twin_and_lanes.py`; `python3 -I deliverables/scripts/b5_district_co2_check.py` |
| **Beads filed** | `bb-ooq` (`H-B5-A`, KILLED), `bb-ykn` (`H-B5-B`, DOWNGRADED), `bb-6ts` (`H-B5-C`, KILLED), `bb-d40` (`H-B5-D`, KILLED), `bb-3kl` (`H-B5-E`, SURVIVED amended) |
| **Label legend** | **FACT** verified (cited `E###`, `path:line`, or command output) · **DESIGN** proposed · **HYPOTHESIS** testable, untested · **TARGET** measurable goal · **OPEN** unresolved (owner + deadline + fail-closed default) · **[U]** literature/source not verified locally |

---

## 0. Verdict (one screen)

- **Wedge (`ADR-WEDGE-01`, `H-B5-E` SURVIVED amended).** Adopt a **Dual-Track Coupled Spine** capped at **≤ 12 main crates + 2 ingest crates through M1 (Month 6)**:
  1. **Track 1 — `Micro-Drum-01` (Operational Gym Wedge):** a Kish-optimal **3-plant, 35-truck** synthetic metro ready-mix + **Cylinder** 28-day quality micro-gym (dispatch DES + ACI 318/301 acceptance + returned concrete + canonical `Ticket`/ID spine + OS-separated sealer + `FOIL-CON-02` overdesign foil + 20-seed PX battery), calibrated from free metrology (NRMCA 2026, Tzanetos–Blondin 263 Quebec instances, UCI, BOxCrete). Empirical Kish check proves 8–12 plants add **<1.5% daily `n_eff`** over 3 plants whenever within-day ICC ≥ 0.30 (`3.27 → 3.31` at ICC=0.30; `1.42 → 1.43` at ICC=0.70) while tripling scope and compute.
  2. **Track 2 — `CementSpine-0` (Data Mirror, National Observation Spine & Day-1 Forecast Tape):** Week-1 CAS capture of at-risk public datasets behind a 4-tier licence firewall (`T1–T4`), a bitemporal confidence-scored **national observation spine** (Tier A ≈90 clinker plants reconciled across MSHA/FRS/NEI/GHGRP RY2023 + Tier B/C DOT-list terminals + Tier E EIA-923 fly ash, with capacity stored **only as `Derived` intervals**, never point claims), and **Day-1 externally witnessed prospective forecast registration** on `RL-CON-01` (USGS T1a+T4), `RL-CON-02` (USGS **`T2a+T2b` combined** — empirically catching a fatal Type IL trap in `T2a`-only), `RL-CON-03` (BLS PPI), and `RL-CON-08` (MSHA mill hours covariate).
- **National twin (`ADR-TWIN-01..04`).** Empirical test on all 91 GHGRP RY2023 facilities vs MYB 2023 T5 proves `Subpart-H CO₂ / clinker` spans **0.715–0.974 t/t** (1.36×; 1.24× across exact plant-count-matched districts) and raking single-year CO₂ confounds capacity with utilization × carbon intensity (GCC 5-plant MAE **25.6%** vs implied clinker, **33.0%** flat). Capacity must therefore use **multi-year peak CO₂ (RY2019–2023)** + CEMS stratification + MYB district raking into `Derived{low, point, high}` intervals, overridden only by audited company disclosures, with MSHA hours strictly a covariate ($R^2 = 0.295$, 13.6× spread). Role escalates by milestone: M0–M1 Observation Spine → M2 Delivered-Cost & Scenario Twin → M3 Antitrust-Walled Multi-Producer World (`Fence`).
- **Real lanes & H-000 falsifier (3).** Deseasonalized YoY `RL-CON-01` (`n_eff ≈ 165`/24m), `RL-CON-02` (`244`/24m on `T2a+T2b`, **non-independent** of `RL-CON-01` with $r_{\text{YoY}} = 0.934$ — never pooled!), `RL-CON-03` (`95`/24m), and `RL-CON-08` (`114`/24m) clear ≥80 resolutions in 24 months under 2025–26 empirical $\hat{\rho}$, **but drop to 40–60 under recession-level $\rho = 0.30\text{–}0.35$**. A mandatory M0 10-year historical $\hat{\rho}$ gate (`GATE-DATA-RHO-01`) pins true $\rho$ up front; `KILL-FCST-1` narrows public lanes to descriptive monitors if no lane reaches $n_{\text{req}}$ by M4.
- **Build order & pre-mortem.** M0 (Month 3: spine, mirror, sealer, Day-1 tape, `GATE-DATA-RHO-01`) → M1 (Month 6: `Micro-Drum-01` + `CementSpine-0` closed) → M2 (Month 12: full FC-1 + FC-2 kiln/matdb + delivered-cost FC-5) → M3 (Month 18: FC-3 precast + antitrust-walled FC-5) → M4 (Month 24: FC-4 integrated company + FA bridge). Five pre-mortem kills (`PM-CON-01..05`): breadth/open-M0, synthetic-only gym with no tenant/Command Alkon feed, macro-$\rho$ collapse / GHGRP repeal, capacity laundering, and sealer/licence breach.

---

## 1. The Paradox in B5's Terms

FrankenConcrete's central tension (Q-001) hits hardest at the **wedge, data, and national-twin boundary**:

1. **Fast operational density vs. statistical thinness (⊞ Scale-Check).** Ready-mix dispatch looks abundant (~75,300 loads/yr in an 8-plant metro, E356), yet within-day weather, traffic, and jobsite correlation collapses hundreds of daily loads into **1–3 effective observations/day** under Kish's design effect $n_{\text{eff}} = m / [1 + (m-1)\text{ICC}]$. Meanwhile, strength tests lag 28 days and are biased low by third-party field handling (E246–E249), creating rational industry overdesign of ~1,525 psi (~105 lb/yd³, ~$8.10/yd³, E247–E248).
2. **National-twin mandate vs. legal invisibility (◊ Paradox-Hunt).** The owner explicitly requests a bottom-up national twin of every US plant and its distance to markets from free public data (E001), yet **no free North American source publishes plant-level cement or clinker output** (E225, E275, E281, E298, E319): GHGRP clinker is CBI (E275), RY2024 is unpublished and Subpart H faces proposed repeal (E269–E273), MSHA records hours not tons (E281), USGS MYB has no plant list (E225), and QCEW suppresses 86.6% of ready-mix counties (E310).
3. **Calendar-bound real truth vs. mining's breadth trap (⊘ Level-Split).** Public real-lane $n_{\text{eff}}$ can only be bought with calendar time — every month lost before starting prospective registration permanently deletes monthly USGS/PPI resolutions — and at-risk federal endpoints are actively degrading (NWIS shuts 2027-02-22, HIFLD ended 2025-08-26, Census added keys 2026-05-12, Overture expires in 60 days, E315–E317). Yet trying to build full FC-1 + FC-2 + FC-5 in M0–M1 guarantees repeating `franken_mining`'s open-M0 breadth failure (43 built crates, 16 planned crates absent, M0 still open, E044–E052).

**Hidden mechanism resolving the paradox (𝓛 Recode):** Separate *unit of gym proof* from *unit of national asset observation*, while coupling both to **one canonical ID/Claim/Ledger spine from Day 1**. A Kish-optimal 3-plant ready-mix + Cylinder micro-gym proves anti-exploitation and operating headroom in 6 months without kiln physics or paid data; concurrently, a lightweight tabular national observation spine + Week-1 CAS mirror + Day-1 witnessed forecast tape starts the calendar clock and preserves decaying federal data without committing to premature spatial-IO or national routing solvers.

---

## 2. Hypotheses

Five competing designs span the wedge, data, and national-twin design space (`br create` filed 2026-11-28):

| ID (Bead) | Origin | Claim | Mechanism | Sharp Falsifier | Expected Evidence | Cheapest Discriminating Test |
|---|---|---|---|---|---|---|
| **H-B5-A** (`bb-ooq`) | `proposed` (status-quo / mining H-f copy) | Build the public-data mirror, entity-resolved national twin (FC-5), and public forecast ledger in M0–M1; defer the operational gym to M2+. | Zero private-data dependence delivers immediate national coverage with no kiln physics or vendor connectors. | (1) Plant output/capacity cannot be identified within ±25% from public data alone; **and** (2) public lanes cannot test operational gym pathologies (overdesign, dispatch, refractory deferral) or reach skill power inside 12 months. | MYB T5 vs GHGRP CO₂/clinker variance; GCC error; MSHA $R^2$; 12-month real-lane $n_{\text{eff}}$. | District CO₂/clinker ratio test & 12-month real-lane MDE on `R6_samples/`. |
| **H-B5-B** (`bb-ykn`) | `proposed` (R2 §9.1 recommendation) | Make full **FC-1** (5–12 plants, 60–150 trucks, 2–4 competitors, dispatch + Cylinder + quoting + returns) the M0–M1 wedge; defer national twin and public lanes to M4+. | ~75,300 same-day loads/yr and $8.10/yd³ overdesign prove the gym fast without kiln physics. | (1) Within-day ICC ≥ 0.30 makes 8–12 plants add <5% daily $n_{\text{eff}}$ over 3 plants while tripling scope/compute; **or** (2) deferring public mirror/registration past M0 forfeits ≥12 months of real-lane $n_{\text{eff}}$ and loses at-risk federal data. | Kish DEFF for $m=113$ vs $m=301$; M0 vs M2 start MDE; deprecation dates (E315–E318). | Compute Kish DEFF across ICC ∈ [0.1, 0.7] and 24-month real-lane MDE under M0 vs M2 start. |
| **H-B5-C** (`bb-6ts`) | `proposed` (upstream physics first) | Build **FC-2** (quarry, kiln, mills, 2–4 terminals) + FrankenSim/matdb cementitious expansion as the M0–M1 wedge, then expand downstream. | Kiln utilization ($55.5M → $10.5M EBITDA, E239) and process CO₂ (0.527 t/t, E268) anchor every downstream cost/carbon card. | (1) matdb has zero cementitious cards and FrankenSim is unpublished/nightly-only, blocking M0–M1; **and** (2) 12–18 month Campaign seasons with 1–2 outages/yr and unaudited APC priors cannot power confirmation. | MOR_CASE Part B matdb audit (E126–E164); R2 §4 decision volumes; R7 finding 3 (E344). | Dependency critical-path audit and season confirmation power check from MOR_CASE Parts B–C. |
| **H-B5-D** (`bb-d40`) | `proposed` (narrow single-track micro-wedge) | Build a 1–3 plant RMX dispatch + mix-target micro-gym plus USGS/PPI public forecast lanes in M0–M1; defer the national plant/terminal twin entirely to M4. | Minimal crate count closes M0 on schedule while starting the public forecast clock Day 1. | Scoring USGS/PPI lanes without an underlying facility/district spine prevents bottom-up outage/retirement features and forces M4 schema rewrites across MSHA/FRS/DOT/aggregates seams while federal snapshots decay. | E001 mandate; data-rot dates (E271, E273, E315–E317); ER gaps (19/91 GHGRP absent from ECHO). | Measure marginal cost of tabular Tier-A/B/C/E observation spine vs M4 schema rewrite + data loss. |
| **H-B5-E** (`bb-3kl`) | **`third_alternative`** (Dual-Track Coupled Spine) | Simultaneously close **Track 1 (`Micro-Drum-01`:** Kish-optimal 3-plant, 35-truck RMX + Cylinder micro-gym + OS-separated sealer + Ticket/ID spine) and **Track 2 (`CementSpine-0`:** Week-1 CAS mirror under T1–T4 firewall + bitemporal Tier-A/B/C/E national observation spine with interval-bounded `Derived` capacity + Day-1 witnessed forecast tape on USGS T1a/T4, `T2a+T2b`, PPI, MSHA hours), all within ≤ 12 main crates through M1. | Decouples fast synthetic gym proof from slow calendar-bound real-lane $n_{\text{eff}}$ and national identity preservation while binding both to one canonical ID/Claim/Ledger schema. | (1) Violates ≤ 12 main crates through M1 or leaves M0 open past Month 3; (2) Track 1 cannot separate BL-C4 from BL-C2 in ≤ 200 CRN seasons or promotes `FOIL-CON-02`; (3) 10-yr historical $\hat{\rho}$ puts every public lane <80 $n_{\text{eff}}$ in 24m; (4) multi-year peak-CO₂ raking exceeds ±25% MAE on disclosed plants. | Kish equivalence; empirical USGS `T2a+T2b` & T1a/T4 $\hat{\rho}$; MYB×GHGRP calibration; ≤12-crate atlas. | Run all 4 empirical checks on `R6_samples/` and verify crate atlas fits ≤ 12 main crates. |

---

## 3. Tests, Refuter-First

All probes ran read-only with `python3 -I` against `planning/research/R6_public_data_catalog.csv` and `R6_samples/`.

### Test T1 — Public Data Catalog, Licence & Access-Decay Audit (targets `H-B5-B`, `H-B5-C`, `H-B5-D`)

Command: `python3 -I deliverables/scripts/b5_empirical_probes.py` (Section 1; **FACT**).
- **Census of 198 catalog rows:** 188 verified (`Y`), 10 unverified (`N`); 98 aggregate/NA, 95 facility/point, 5 counts-only. Multi-label uses: `gym_calibration` (123), `national_twin` (64), `regulatory_evidence` (53), `real_lane` (50), `entity_resolution` (41).
- **Licence fragmentation:** 137 US/state federal public domain (`T1`); 22 open-attribution OGL-Canada/CC0/CC BY/CDLA (`T2`); **2 ODbL share-alike** (`IND-11` OSM, `IND-12` Overture buildings/transport — `T3`); **7 restricted/paid/copyright** (`IND-06` EC3, `IND-07/08` ACA Plant Info Summary/forecasts, `IND-03` NRMCA EPD, `SCM-01` ACAA PDF, `CA-28` CAC, `EIA-01` partial copyright note — `T4`); plus **30 unstated/public-record/provincial-terms** rows (DOT lists, NRMCA/NPCA/PCI directories, EPA-15 EIP FOIA copy, provincial registries) that must be explicitly governed before ingestion.
- **Active access decay (36 key/token, 24 403/bot-blocked, 14 CBI/suppressed, 11 discontinued/sunset):**
  - Census Data API requires a key since `2026-05-12` (unkeyed → HTTP 302, E315);
  - `bls.gov` returns 403 to generic clients (v1 API / FRED work, E317);
  - HIFLD Open discontinued `2025-08-26` (E317);
  - Legacy USGS NWIS WaterServices permanently shuts **`2027-02-22`** (throttled now, intentional outages Jan 2027, E316);
  - GHGRP RY2024 returns `[]`, RY2025 deferred to **`2027-03-10`**, Subpart H proposed for removal (E269–E273);
  - Overture deletes releases after ~60 days (E317); EC3 free tier prohibits commercial use, caching for reuse, and redistribution (E318).
- **Refutation outcome:** Any build order that defers mirroring and licence firewalling to M2/M4 (`H-B5-B`, `H-B5-C`, `H-B5-D`) guarantees data loss across active 2026–2027 deprecations and risks ODbL/EC3 contamination of redistributable artifacts.

### Test T2 — National Twin Output & Capacity Identifiability Probe (targets `H-B5-A`, tests `H-B5-E`)

Command: `python3 -I deliverables/scripts/b5_district_co2_check.py` + `b5_empirical_probes.py` Section 2 (**FACT**).
We mapped 90 of 91 GHGRP RY2023 Subpart-H facilities to their exact MYB 2023 T5 districts (72 via ECHO GHGIDs, 18 via verified NEI/MSHA/TRI exact plant matches; 1 left `UNMAPPED`: `1002517`, Heidelberg Materials US Cement LLC, `67.5 kt` CO₂) and compared district totals against MYB 2023 T5 clinker capacity and production:

| MYB T5 District | MYB Plants | GHGRP Fac | MYB Cap (kt) | MYB Prod (kt) | GHGRP CO₂ (kt) | CO₂ / Prod | (CO₂+Bio) / Prod |
|---|---:|---:|---:|---:|---:|---:|---:|
| Missouri | 5 | 5 | 10,026 | 8,506 | 6,665.2 | **0.784** | 0.805 |
| Florida | 7 | 6 | 7,598 | 5,663 | 4,048.6 | **0.715** | 0.738 |
| Colorado, Wyoming | 4 | 4 | 3,919 | 2,538 | 2,099.3 | 0.827 | 0.833 |
| GA, MD, VA, WV | 5 | 5 | 6,759 | 5,177 | 4,298.6 | 0.830 | 0.841 |
| Texas (N+S) | 11 | 11 | 13,800 | 10,407 | 8,655.8 | 0.832 | 0.837 |
| California | 7 | 7 | 10,400 | 8,259 | 6,938.0 | 0.840 | 0.879 |
| Arizona, New Mexico | 4 | 4 | 3,099 | 2,776 | 2,337.8 | 0.842 | 0.842 |
| ME, NY, PA | 10 | 10 | 7,950 | 4,966 | 4,286.5 | 0.863 | 0.872 |
| AL, KY, TN | 8 | 8 | 10,438 | 6,958 | 6,165.2 | 0.886 | 0.892 |
| IA, NE, SD | 4 | 4 | 3,897 | 3,050 | 2,707.4 | 0.888 | 0.914 |
| IN, OH | 6 | 5 | 6,521 | 3,402 | 3,054.2 | 0.898 | 0.920 |
| MT, NV, OR, UT, WA | 7 | 7 | 4,158 | 3,352 | 3,020.1 | 0.901 | 0.901 |
| AR, OK | 4 | 4 | 3,186 | 2,275 | 2,051.4 | 0.902 | 0.904 |
| South Carolina | 3 | 3 | 3,397 | 2,558 | 2,314.9 | 0.905 | 0.905 |
| Kansas | 2 | 2 | 2,692 | 2,420 | 2,235.1 | 0.924 | 0.924 |
| Illinois | 3 | 2 | 1,765 | 1,212 | 1,138.6 | 0.939 | 0.939 |
| Michigan | 2 | 2 | 4,113 | 3,269 | 3,185.3 | **0.974** | 0.976 |
| Puerto Rico | 1 | 1 | W | W | **0.0** | — | — |

Key empirical findings from T2 (**FACT**):
1. **Plant-count reconciliation resolves cleanly:** 15 of 19 districts match `MYB_n == GHGRP_n` exactly; only IL (3 vs 2), IN/OH (6 vs 5), and FL (7 vs 6) differ by 1 plant each (explaining 93 vs 91).
2. **Flat-factor CO₂ inversion is biased across districts and technologies:** Across exact-matched districts ($n=14$), `Subpart-H CO₂ / MYB clinker` spans **0.784** (MO, modern precalciner kilns incl. Ste. Genevieve) to **0.974** (MI, older long kilns) — a **1.24× systematic span** (1.36× including FL's missing reporter). Further, 4 of 91 facilities report `CH4 = 0, N2O = 0` in Subpart H (Monarch, GCC Dacotah, Lehigh Waco, Argos PR `CO₂ = 0.0`), reflecting CEMS vs non-CEMS reporting boundary differences under 40 CFR 98.83.
3. **Mathematical bias of single-year raking (✂ Exclusion-Test):** Raking MYB district capacity by single-year plant CO₂ yields $\hat{C}_i^{\text{raked}} = C_i \cdot (u_i / \bar{u}_d) \cdot (e_i / \bar{e}_d)$, confounding capacity with relative utilization and relative CO₂ intensity. Tested on GCC's 5 disclosed US plants (E218–E219, total `3,242 kt`), flat `CO₂ / 0.85 / 0.739` gives **33.0% MAE** vs implied clinker capacity (`0.85 × disclosed`), and district-raking gives **25.6% MAE** vs implied clinker (`3,535 kt` vs `2,756 kt`; or **6.8% MAE** if GCC's disclosed figure is clinker capacity directly, exposing DR:87's unstated clinker-vs-cement basis!).
4. **MSHA hours cannot substitute for output:** Across 55 geo-matched (≤5 km) active cement facilities, MSHA 2025 subunit-30 mill hours vs GHGRP RY2023 CO₂ has $r = 0.543$ (**$R^2 = 0.295$**; log-log $R^2 = 0.410$), with `CO₂ / mill-hour` spanning **0.68 to 9.22 t/h** (13.6× range, median `2.97`, IQR `[2.23, 3.71]`).
- **Refutation outcome:** **Kills `H-B5-A`** as a point-accurate plant-output twin (and because public data cannot test dispatch, overdesign, or refractory exploits). **Amends `H-B5-E`:** capacity in `CementSpine-0` MUST use **multi-year peak CO₂ (RY2019–2023 max)** to remove single-year outage dips ($u_i / \bar{u}_d$), store `Derived{low, point, high}` intervals with typed `CapacityBasis`, and override with audited company disclosures where available.

### Test T3 — Real-Lane Empirical $\hat{\rho}$, Type IL `T2a` Trap, and `n_eff` Power (targets `H-B5-A`, `H-B5-B`, tests `H-B5-E` & `H-000`)

Command: `python3 -I deliverables/scripts/b5_verify_twin_and_lanes.py` (Parts 2–3; **FACT**).
Direct measurement on `mis-202608-cemen.xlsx` (20 months Jan 2025–Aug 2026), `bls_ppi_v1_2025_2026.json` (22 months), `statcan_23100216` (24 months), and `msha_prodq` (7 quarters):

1. **Fatal `T2a`-only data trap discovered:** Scoring USGS MIS `T2a` (Portland only) without adding `T2b` (Blended/Type IL) measures specification conversion, not demand: `T2a`'s share of `(T2a+T2b)` fell from **46.1% (Jan 2025) to 41.2% (Aug 2026)**, producing a spurious **$-0.3045$** national YoY correlation against `T1a`. Summing **`T2a + T2b`** restores national correlation with `T1a` to **$r_{\text{MoM}} = +0.9954$** and **$r_{\text{YoY}} = +0.9337$**.
2. **Non-independence of `RL-CON-01` and `RL-CON-02`:** Because `corr(T1a_sum, (T2a+T2b)_sum) = 0.934` YoY, **`RL-CON-01` and `RL-CON-02` must NEVER have their `n_eff` pooled**; they are origin and destination decompositions of the same physical monthly tonnage. Likewise, within `RL-CON-01`, exact-matched T1a shipments and T4 clinker have mean YoY $r = 0.225$, giving $m_{\text{eff}} = 2/(1+0.225) = 1.63$ (not R6 §5.2's optimistic `2.00`).
3. **Seasonality destroys raw MoM `n_eff`; deseasonalized YoY rescues it:** Raw MoM cross-sectional correlation is $\bar{\rho} = 0.547$ (T1a) and $0.499$ (T2a+T2b), cutting T1a to only `21 n_eff/yr`. Scoring **YoY log-changes** (deviations from seasonal naive) drops empirical $\bar{\rho}$ to `0.166` (T1a, $\text{ac}_1 = -0.003$), `0.037` (T4 clinker, $\text{ac}_1 = -0.218$), and `0.055` (T2a+T2b, $\text{ac}_1 = 0.108$).
4. **24-month `n_eff` and MDE (fixed-$n$, one-sided $\alpha_1 = 0.025$, power 0.80, accounting for publication lags — e.g. 21.5 resolved months for USGS's 75-day lag):**

| Lane | Measurand | Regime | $k$ | $\rho$ | $\text{ac}_1$ | $n_{\text{eff}}/\text{yr}$ | 24m $n_{\text{eff}}$ | $\text{MDE}_{24m}$ ($\alpha_1$) | Years to $\delta=0.3\sigma$ ($n=88$) |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| **RL-CON-01** | USGS T1a + T4 (origin + clinker, $m_{\text{eff}}=1.63$) | 2025–26 empirical | 18 | 0.17 | 0.00 | 92.2 | **165.1** | 0.218 | 0.95 |
| **RL-CON-01** | USGS T1a + T4 (recession stress) | Conservative | 19 | 0.30 | 0.20 | 33.3 | **59.6** | 0.363 | 2.65 |
| **RL-CON-02** | USGS `T2a+T2b` combined (destination) | 2025–26 empirical | 58 | 0.055 | 0.11 | 136.4 | **244.4** | 0.179 | 0.65 |
| **RL-CON-02** | USGS `T2a+T2b` (recession stress) | Conservative | 56 | 0.35 | 0.20 | 22.1 | **39.6** | 0.445 | 3.98 |
| **RL-CON-03** | BLS PPI 6 WPU series (MoM) | 2025–26 empirical | 6 | 0.096 | 0.00 | 48.6 | **95.3** | 0.287 | 1.81 |
| **RL-CON-03** | BLS PPI 6 WPU (inflation-shock stress) | Conservative | 6 | 0.35 | 0.10 | 21.4 | **42.0** | 0.433 | 4.11 |
| **RL-CON-04** | Census C30 (8 construction cats) | Assumed stress | 8 | 0.50 | 0.20 | 14.2 | 27.3 | 0.537 | 6.19 |
| **RL-CON-05** | Issuers (4 × 2, quarterly) | Calibration only | 4 | 0.50 | 0.15 | 6.1 | 11.5 | 0.825 | 14.31 |
| **RL-CON-06** | GHGRP Subpart H (91, annual, `AtRisk`) | Calibration only | 91 | 0.10 | 0.00 | 9.1 | 9.1 | 0.929 | 9.67 |
| **RL-CON-07** | StatCan Rail + MSM (6, monthly) | Conservative | 6 | 0.30 | 0.26 | 16.9 | 31.0 | 0.503 | 5.20 |
| **RL-CON-08** | MSHA Mill Hours (83, QoQ, covariate only) | 2025–26 empirical | 83 | 0.05 | 0.00 | 65.1 | **113.9** | 0.262 | 1.35 |

- **Refutation outcome:**
  - **Kills `H-B5-A`'s 12-month skill premise** (even empirically, no lane reaches anytime-valid $n_{\text{req}} \approx 185\text{–}414$ in 12 months, and under conservative $\rho$, 12-month $n_{\text{eff}}$ is only 18–30).
  - **Kills `H-B5-B`'s delay of public registration to M2/M4** (starting at Month 12 cuts 24-month USGS resolved months from 21.5 to 9.5 — wiping out >55% of prospective resolutions!).
  - **Sharp warning on `H-000` falsifier (3):** 2025–26 had only $T=8$ YoY months with no national recession; if full-cycle 2016–2025 $\hat{\rho}$ equals 0.30–0.35, every public lane falls below 80 $n_{\text{eff}}$ in 24 months! Therefore `H-B5-E` requires an M0 historical $\hat{\rho}$ check (`GATE-DATA-RHO-01`) over 2016–2025 vintages before treating public lanes as skill-claiming rather than descriptive monitors.

### Test T4 — Kish Design Effect & Wedge Power Comparison (targets `H-B5-B` & `H-B5-C`, supports `H-B5-E`)

Command: `python3 -I deliverables/scripts/b5_empirical_probes.py` (Sections 4B–4C; **FACT** arithmetic on **DESIGN** priors: paired per-load SD = `$45/load`, target $\delta = \$7.80/\text{load}$ = `0.10 h × $78/h`, 20-workday Pour season with day-level $\rho_{\text{day}} = 0.15 \implies \text{VIF} = 1.35$):

| Wedge Topology | Daily Loads $m$ | ICC = 0.10 ($n_{\text{eff}}$/d · seasons $i=1/10$) | ICC = 0.30 ($n_{\text{eff}}$/d · seasons $i=1/10$) | ICC = 0.50 ($n_{\text{eff}}$/d · seasons $i=1/10$) | ICC = 0.70 ($n_{\text{eff}}$/d · seasons $i=1/10$) |
|---|---:|---:|---:|---:|---:|
| **Micro-Drum-01** (3 plants, 35 trucks) | 113 | 9.26 · 2 / 5 | **3.27** · 6 / 12 | **1.98** · 9 / 20 | **1.42** · 13 / 28 |
| **Full FC-1** (8 plants, 90 trucks) | 301 | 9.71 · 2 / 5 | **3.31** · 6 / 12 | **1.99** · 9 / 20 | **1.43** · 13 / 28 |

- **Cylinder 28-day strength lane:** Detecting a 20% SD cut ($s: 512 \to 412\text{ psi}$, saving ~`$2.60–$4.50/yd³` and ~`2.7–4.7%` GWP, E245–E248) via variance-ratio test at $\alpha_1 = 0.025$, 80% power requires **`n = 85` independent tests** (+28-day lag = **1.64 months** at 3 plants @ 133 tests/mo vs 1.24 months at 8 plants). With the 80-pair confirmation floor (E072), both dispatch and Cylinder are comfortably powered inside 3-plant `Micro-Drum-01`.
- **Why `H-B5-C` (FC-2 first) is killed:** (1) `frankensim/data/matdb` currently has **zero** clinker-phase, SCM, hydration, maturity, kiln-fuel, or refractory cards and 97% unstated uncertainty (E145–E164), while FrankenSim is unpublished, nightly-only (`nightly-2026-07-06`), with 3 conflicting asupersync records (E126–E133) — blocking M0–M1 on an upstream repo we do not control; (2) FC-2's Campaign season spans 12–18 months with only **1–2 major refractory outages/yr** (R2 §4:411), and **no peer-reviewed independent evaluation of commercial kiln APC/AI savings exists** (E344).
- **Refutation outcome:** **Kills `H-B5-C` as M0–M1 wedge** (moves FC-2 to M2 once matdb packs land or downstream fallback ships). **Downgrades `H-B5-B`:** scaling from 3 plants to 8–12 plants + 2–4 strategic competitors in M0–M1 adds **<1.5% statistical power per day** at ICC ≥ 0.30 while tripling simulation cost and adding quoting/antitrust complexity that risks mining's open-M0 failure. Full FC-1 belongs at M2.

### Test T5 — Entity-Resolution & Schema-Coupling Check (targets `H-B5-D`, supports `H-B5-E`)

Evidence from `R6_public_data_catalog_us_canada.md` §4 and MOR_CASE E299–E313 (**FACT**):
- **19 of 91** GHGRP RY2023 Subpart-H facilities are absent from ECHO's NAICS-327310 GHGIDs, including the largest US emitter (**Holcim Ste. Genevieve**, `2.96 Mt` CO₂, empty `GHGIDs` and `GHGFlag = N`, E307).
- MSHA has **no shared key** with EPA (63/84 active Facility IDs within 2 km of NEI-327310, 73/84 within 5 km, E312).
- Plant counts disagree across five sources (`84` MSHA active Facility / `91` GHGRP / `93` MYB clinker / `97` NEI Hg>0 / `101` MYB cement, E299), and EIA-923 Schedule 8A has `527` fly-ash rows, `216` numeric, `119` selling (`10,931 kt` sold, E304–E305).
- **Refutation outcome:** **Kills `H-B5-D`'s deferral of the national observation spine to M4.** Building a tabular bitemporal Tier-A/B/C/E spine (~90 clinker plants + ~15 grinding + DOT-list terminals + 119 ash sellers) in M0–M1 takes **zero spatial-routing or IO solvers** (reusing the `fconc-ingest` closure already needed for the USGS/PPI forecast mirror), immediately serves owner requirement E001, feeds plant-outage/coal-retirement features into the real-lane forecasters, and locks the canonical `AssetId` / `SiteParentId` schema with `franken_aggregates` before M2.

---

## 4. Self-Attack on Favoured Hypothesis (`H-B5-E`)

Acting as an adversary trying to kill `H-B5-E` (Dual-Track Coupled Spine):

1. **Attack 1 — "Dual-track IS mining's breadth creep in nicer clothes."** Mining left M0 open while building 43 crates across off-wedge subsystems (E044–E052). Doesn't running *both* `Micro-Drum-01` and `CementSpine-0` in M0–M1 double the surface area and guarantee an open M0 at Month 3?
   - *Steelman vulnerability:* If Track 2 includes road/rail/barge routing graphs, spatial-IO equilibrium, or ready-mix street geocoding in M0–M1, M0 **will** slip (forestry's GIS-sinkhole `PM-3`).
   - *Required amendment:* Lock Track 2 in M0–M1 to **strictly tabular** capture + ER + forecast registration inside the isolated 2-crate `ingest` closure (`fconc-mirror`, `fconc-ingest`), with **zero routing graphs, zero GIS geometry, and zero spatial-IO** until M2 (`GATE-SCOPE-01`, ≤ 12 main crates).
2. **Attack 2 — "A 3-plant metro misses the real ready-mix economics (cross-plant load rebalancing and competitor response)."** DR:227 emphasizes cross-plant rebalancing for multi-plant networks; with only 3 plants and no active rival pricing, isn't `Micro-Drum-01` a toy dispatch problem?
   - *Steelman vulnerability:* Three plants *do* allow cross-plant order assignment (3×2 plant-transfer choices per order, enough to exercise plant-to-jobsite routing, HOS §395.1(e)(1)/(t), C94 per-order delivery limits, returned concrete, and Cylinder 28-day overdesign), **but** 3 plants cannot test metro-wide competitive price books or quote deduplication across 10+ overlapping yards.
   - *Required amendment:* State explicitly in M1's claim ceiling that `Micro-Drum-01` certifies **dispatch + Cylinder quality + returns headroom only**, NOT commercial quoting/pricing skill (which unlocks at M2 full FC-1).
3. **Attack 3 — "What if 2016–2025 full-cycle $\hat{\rho}$ kills real-lane power (`H-000` falsifier 3)?"** Our empirical $\hat{\rho} = 0.05\text{–}0.17$ came from 8 YoY months in 2025–26 with no recession. In a national downturn (2020 or 2022–23), all 19 USGS districts fall together ($\rho \to 0.35\text{–}0.50$), pushing 24-month $n_{\text{eff}}$ below 60 on every public lane.
   - *Observation that forces abandonment of real-lane skill claims:* If `GATE-DATA-RHO-01` (Month 3, computed on 2016–2025 USGS/PPI historical vintages) shows $\hat{\rho}_{\text{10yr}} \ge 0.30$ across `RL-CON-01`, `RL-CON-02`, and `RL-CON-03` such that projected 24-month $n_{\text{eff}} < 80$ for all three, **fire `KILL-FCST-1` early** — reclassify public lanes as descriptive calibration monitors (`NotPoweredForSkill`) and rely on sealed worlds + tenant Shadow lanes for skill claims.
4. **Attack 4 — "What if EPA finalizes GHGRP Subpart H repeal in 2027?"** Subpart H RY2024 is already empty `[]`, and RY2025 is deferred to 2027-03-10 (E271–E273). Doesn't `CementSpine-0`'s capacity derivation rot into a permanent 2023 fossil?
   - *Observation that forces fallback:* Final rule in Federal Register removing Subpart H (or RY2025 returning `[]` after 2027-03-10). Pre-committed fallback (`KILL-DATA-GHGRP`): freeze RY2019–2023 GHGRP as historical capacity baseline, switch active status/outage tracking to **MSHA weekly + NEI triennial + Title V / CEDRI + SEC filings + DOT lists**, widen plant-capacity CI by +10 pp/yr decay ($\tau = 10$ yr), and auto-retire `RL-CON-06`.
5. **Attack 5 — "No real tenant data (Command Alkon wall) traps `Micro-Drum-01` in simulation forever."** Command Alkon runs 14,000+ plants and is partly owned by Heidelberg Materials under Francisco Partners (E347); private operators guard dispatch/ticket data. If no tenant provides real batch/dispatch/QC exports by Month 18, `Micro-Drum-01` proves simulator skill, never real-world concrete skill.
   - *Observation that forces abandonment of real-ops skill claims:* Zero signed read-only tenant export feeds by M3 (Month 18) triggers `KILL-FIELD-1` (no Shadow operational skill claim; product narrows honestly to offline simulation gym, decision-support workbench, and public national-twin intelligence).

---

## 5. Verdicts and Bead Updates

| Hypothesis | Bead | Verdict | Confidence (updated) | Role in Final Design |
|---|---|---|---|---|
| **H-B5-A** (Mining H-f public assurance & twin first) | `bb-ooq` | **KILL** | `high` (refuted) | Killed as wedge: public data cannot identify plant output within ±25% (T2) or power skill claims / operational exploits inside 12 months (T3). Its Week-1 mirror + public ledger discipline survives inside Track 2. |
| **H-B5-B** (Full FC-1 + Cylinder first, twin at M4) | `bb-ykn` | **DOWNGRADE** | `high` | Downgraded from M0–M1 wedge to **M2 (Month 12)** expansion: 8–12 plants add <1.5% daily $n_{\text{eff}}$ over 3 plants at ICC ≥ 0.30 (T4), and deferring public capture/registration forfeits 12+ months of real-lane clock and decaying federal sources (T1, T3). |
| **H-B5-C** (FC-2 cement plant + matdb first) | `bb-6ts` | **KILL** | `high` (refuted) | Killed as M0–M1 wedge: blocked by 0 cementitious matdb cards, nightly-only unpublished FrankenSim, 1–2 outages/yr, and unaudited APC priors (T4). FC-2 enters at **M2** behind downstream-card fallback (`KILL-SUB-CARDS`). |
| **H-B5-D** (Micro-RMX + public lanes, twin at M4) | `bb-d40` | **KILL** | `medium` (refuted) | Killed: separating public forecast lanes from the tabular Tier-A/B/C/E facility spine loses outage/retirement covariates, leaves E001 unaddressed until Year 2, and risks M4 schema rewrites across MSHA/FRS/DOT/aggregates seams (T5). |
| **H-B5-E** (Dual-Track Coupled Spine: `Micro-Drum-01` + `CementSpine-0`) | `bb-3kl` | **SURVIVE (amended)** | `medium` | **Adopted as `ADR-WEDGE-01`**, amended with: (i) strict tabular-only cap on Track 2 in M0–M1 (no GIS/routing); (ii) multi-year RY2019–2023 peak-CO₂ interval estimator for capacity; (iii) `T2a+T2b` combined measurand and non-pooling rule for `RL-CON-01/02`; (iv) M0 10-yr historical $\hat{\rho}$ gate (`GATE-DATA-RHO-01`). |

---

## 6. Recommended Design

### 6.1 The Wedge (`ADR-WEDGE-01`, DESIGN)

**Decision.** Months 0–6 execute a **Dual-Track Coupled Spine** enforced by a CI crate/verb allowlist (`GATE-SCOPE-01`, ≤ 12 main crates + 2 ingest crates through M1, zero back-edges, zero LOC budgets — mining lessons L1–L2, E059, E080):

1. **Track 1 — `Micro-Drum-01` (Operational Gym Wedge, M0–M1):**
   - **Scope:** 3 ready-mix plants, 35 mixer trucks, 1 synthetic metro (parameterized from DR:68–77 congested/growth archetypes, NRMCA 2026 Quality Benchmark E246–E252, Tzanetos–Blondin 263 real daily Quebec dispatch instances E337–E338, UCI + BOxCrete E339–E340, and exogenous cement/aggregate supply on a registered baseline).
   - **Decisions:** order acceptance, plant/truck assignment, load size and release timing, returned-concrete disposition (C1798), and mix-design strength target ($f'_{cr}$, cementitious lb/yd³, SCM %).
   - **Hard gates (never priced):** HOS 49 CFR §395.1(e)(1)/(t)/(m) (E276–E277), federal bridge formula + state exemption table (E278), per-order C94 discharge limits (E258–E260), ACI 318 §26.12 acceptance handling (`mix_acceptance_claim = false` ZST), NPDES washout.
   - **Anti-exploitation proof:** OS-separated `fconc-sealer` (forestry ADR-GYM-04, E067), CRN-paired 20-workday Pour seasons with $\alpha_i = 0.05/[i(i+1)]$ spending, `FOIL-CON-02` (zero-low-breaks overdesign foil) MUST fail promotion, and applicable PX fixtures (`PX-CON-01, 02, 07, 08, 09, 10, 11, 22, 23, 24`) MUST be refused 20/20 seeds.
   - **Explicitly OUT of M0–M1:** kiln/grinding physics (M2), FrankenSim linkage, multi-firm strategic pricing/quoting (M2), precast (M3), FA accounting bridge (M4).
2. **Track 2 — `CementSpine-0` (Mirror, Tabular National Observation Spine & Day-1 Forecast Tape, M0–M1):**
   - **Week-1 CAS Mirror:** `fconc-mirror` (non-agent account, isolated `ingest` closure) captures at-risk public datasets with immutable raw bytes, SHA-256, HTTP `Last-Modified`, and publisher data-period metadata separated (E297).
   - **Tabular National Observation Spine:** Tier A (≈90 clinker plants), Tier B (grinding/slag plants), Tier C (DOT-list terminals), and Tier E (119 EIA-923 fly-ash sellers) compiled into a bitemporal SQLite/segment projection with `Derived` capacity intervals. **Strictly zero routing graphs, GIS polygons, or spatial-IO solvers in M0–M1.**
   - **Day-1 Witnessed Forecast Tape:** externally timestamped prospective forecasts registered before first publication on `RL-CON-01`, `RL-CON-02` (`T2a+T2b`), `RL-CON-03`, and `RL-CON-08` from M0 Month 1.

**Canonical M0–M1 Crate Allowlist (DESIGN; ≤ 12 main + 2 ingest; modules earn crates at unlock):**
- `main` (11 crates + `xtask`): `fconc-wire` (envelope, `NoClaimFlags` ZST, exchange types), `fconc-core` (canonical IDs `AssetId`/`SiteParentId`/`TicketId`/`MixVersionId`, typed units `Qty` with wet/dry & metric/short bases, `QuadTemporalStamp`, `Claim`, `CapacityBasis`, refusals), `fconc-ledger` (append-only journal, CAS, forecast registry), `fconc-runtime` (sole `asupersync` owner), `fconc-sealer` (own OS user binary), `fconc-verify` (std-only offline KA/score/gate auditor), `fconc-cli` (`fconc`, registry-generated verbs), `fconc-ticket` (canonical operational ID spine: customer/project/order/load/ticket/mix_version/lot/truck/driver/plant, E364), `fconc-cylinder` (ACI 318/301 acceptance, maturity/strength cards, companion-test bias model), `fconc-drum` (3-plant RMX DES, HOS/bridge/C94 guards, washout/returns), `fconc-gym` (PolicyArtifact, ConfirmationRequest, baselines BL-C0..C4, foils, PX harness).
- `ingest` (2 crates, isolated closure): `fconc-mirror` (non-agent capture daemon/CLI), `fconc-ingest` (licence firewall T1–T4, ER linker, Tier A/B/C/E tabular spine compiler, real-lane snapshot normalizer).
- `oracle` (dev-only, never in prod/CI graph): `fconc-oracles` (HiGHS, SciPy/NetworkX, Kinable/Tzanetos–Blondin replay).

### 6.2 Public-Data Architecture, Licence Firewall, and Access-Shift Hardening (`ADR-DATA-01..03`)

**Four-Tier Licence & Confidentiality Firewall (`ADR-DATA-01`, DESIGN; grounded in E315–E326, T1):**

| Tier | Scope (198-row R6 catalog, FACT) | Redistributable in Twin / Fixtures? | Enforcement Guard |
|---|---|---|---|
| **T1 — Public Domain** | 137 US federal/state public-domain datasets (USGS, Census, BLS, EPA, MSHA, OSHA, EIA, USACE, STB, NTAD, FHWA, SEC) | **Yes**, raw CAS snapshot + derived artifacts with publisher attribution | `G-DATA-LIC`: verifies `source_id` in `registries/sources.toml` + `sha256` |
| **T2 — Open Attribution / Public Record** | 22 OGL-Canada / CC0 / CC BY 4.0 / CDLA-Permissive-2.0 (`UCI`, `Tzanetos–Blondin`, `Overture Places`, `StatCan`, `ECCC`) + 30 state DOT/provincial/directory records pending terms verification (`T2-REVIEW`) | **Yes** for verified T2 with `NOTICE` attribution; `T2-REVIEW` stays **ingest-only** until `terms_sha256` ratified | `G-DATA-ATTR` emits `NOTICE`; `FCONC-REF-252` blocks unratified `T2-REVIEW` export |
| **T3 — Share-Alike (ODbL)** | 2 rows (`IND-11` OSM, `IND-12` Overture buildings & transport) | **Never merged** into T1/T2 derived DBs; isolated optional geometry overlay only | `G-DATA-ODBL` rejects any provenance DAG mixing T3 leaf into a T1/T2 export (`FCONC-REF-254`, exit 3) |
| **T4 — Restricted / Paid / Copyright** | 7 rows (`IND-06` EC3, `IND-07/08` ACA, `IND-03` NRMCA EPD, `SCM-01` ACAA, `CA-28` CAC, `EIA-01` copyrighted subsets) + tenant private data | **Never redistributed or cached for reuse**; private calibration / human-run L3 cross-check only | `G-DATA-PRIV`: `FCONC-REF-255` (exit 7) blocks T4 digest in any public/gym bundle; **EC3 free API banned from caching/commercial paths (E318)** |

**Access-Shift Hardening (`ADR-DATA-02`, DESIGN; E315–E318):**
- **Census API key (`2026-05-12`, E315):** read from per-operator env/config (`FCONC_CENSUS_KEY`); never committed or shared; bulk `www2.census.gov` CSVs used as keyless primary for CBP/BPS/C30.
- **BLS 403 blocking (E317):** ingest exclusively via BLS Public Data API v1/v2 (`api.bls.gov`) and official FRED mirrors; never scrape `bls.gov` HTML.
- **HIFLD discontinuation (`2025-08-26`, E317):** banned as live source; NTAD (`TRN-11`), USACE (`TRN-03/04`), and FRS (`EPA-01`) replace it; frozen HIFLD archives tagged `HindcastOnly`.
- **USGS NWIS shutdown (`2027-02-22`, E316):** build strictly on **USGS Water Data OGC API (`USGS-17`, `api.waterdata.usgs.gov`)** from Day 1; `USGS-18` marked `Forbidden` in `registries/sources.toml`.
- **Overture 60-day release deletion (E317) & DOL/EIA/MSHA churn:** `fconc-mirror` runs weekly on MSHA/ECHO/FRS, daily on the USGS cement landing page (no release calendar, E329), and snapshots each Overture release into CAS before expiry.
- **CBI and disclosure suppression (`ADR-DATA-03`, DESIGN; E275, E310):** Every suppressed cell (`QCEW` "N": 86.6% of RMX counties, `CBP` G/H noise, `USGS` "W", `StatCan` null/`x`, `GHGRP` CBI clinker) maps to typed `KnowledgeState::Redacted` or `NotObservable` (`MissingNotAtRandom`). Imputing into an `Observed` field triggers `FCONC-REF-258` (exit 3).

### 6.3 The National Network Twin (`ADR-TWIN-01..04`)

**Inventory Schema (`ADR-TWIN-01`, DESIGN — bitemporal, confidence-scored, claim-backed):**

```rust
pub struct AssetRecord {
    pub asset_id: AssetId,                       // e.g. FC-US-CLK-0042 (immutable)
    pub tier: AssetTier,                         // A_Clinker | B_Grinding | C_Terminal | D_RmxSample | E_ScmSource | F_Products
    pub site_parent_id: Option<SiteParentId>,    // links co-located quarry (fquarry seam), kiln, RMX
    pub canonical_name: String,
    pub aliases: Vec<DatedAlias>,                // append-only; never overwrite (DR:159)
    pub location: GeoClaim,                      // lat, lon, precision_m, geo_source, fips, usgs_district, faf6_zone
    pub status: DatedStatus,                     // Active | Idle | Intermittent | Closed | Planned; valid_from/asof/source
    pub controller: DatedEntityRef,              // MSHA CURRENT_CONTROLLER_ID + ControllerOperatorHistory -> SEC CIK
    pub clinker_capacity: Option<CapacityEstimate>, // NEVER a bare f64
    pub cement_capacity: Option<CapacityEstimate>,
    pub cems_reporting_mode: CemsMode,           // CombinedSubpartH | ProcessOnlySubpartH | Unknown (40 CFR 98.83)
    pub modes: ModalAccess,                      // rail (NTAD), water (USACE/port), road (interstate_km)
    pub external_ids: ExternalIdSet,             // msha[], frs, ghgrp, eis, tri, air[], npdes[], eia_plant, dot_lists[], sec_cik, eccc, npri
    pub confidence: ConfidenceScore,             // 1 - prod(1 - w_i * s_i) * exp(-age_yr / tau)
    pub valid_time: ValidityWindow,              // bitemporal valid_from .. valid_to
    pub recorded_at: RecordTimestamp,            // QuadTemporalStamp ingest time
    pub evidence: Vec<EvidenceItem>,             // [{source_id, vintage, sha256, field, evidence_class}]
}

pub enum CapacityBasis { DisclosedAudited, PermitCeiling, MultiYearGhgRaked, DistrictSharePrior, Unidentified }
pub struct CapacityEstimate {
    pub basis: CapacityBasis,
    pub unit_basis: MassUnit,                    // MetricTonne | ShortTon (never implicit, E219/E239)
    pub low_tpy: f64, pub point_tpy: f64, pub high_tpy: f64,
    pub evidence_class: EvidenceClass,           // Measured only if DisclosedAudited; else Derived / Assumed
    pub vintage_years: (u16, u16),               // e.g. (2019, 2023)
}
```

**Entity Resolution & Universe Rules (`ADR-TWIN-02`, DESIGN; grounded in E299–E313, T2, T5):**
- **Identity backbone:** **MSHA `Mines.zip` (`PRIMARY_SIC_CD = 324100`, 201 IDs: 96 Active, 2 Idled, 1 Intermittent, 102 Abandoned for survivorship/closure history) + `ControllerOperatorHistory`** (weekly refresh, E300–E302).
- **Evidence-based admission (never NAICS alone, E307–E308):** Tier A clinker plant requires **≥ 2 independent signals** among: GHGRP Subpart H, NEI kiln SCC or Hg > 0, MSHA SIC 324100 `Facility` (Active/Idle/Intermittent), and SEC/DOT confirmation; ships to national twin only at `confidence ≥ 0.90` (`tau = 10 yr` kilns, `3 yr` RMX).
- **12-step join pipeline:** (1) FRS national file → ECHO Exporter; (2) GHGRP `PUB_DIM_FACILITY.frs_id` + coordinate match (fixing the 19/91 ECHO-327310 drop including Ste. Genevieve, E307); (3) NEI EIS → TRI (95/105); (4) TRI → FRS (108/108); (5) ICIS-Air/NPDES → hub; (6) MSHA → hub by geodesic distance (≤5 km + name/county token; 73/84 on raw sample, E312); (7) MSHA controller → SEC CIK (~25 aliases); (8) SEC 10-K/20-F property lists → sites; (9) State DOT approved-source lists (Caltrans AML, IDOT, PennDOT B15, NYSDOT 701, FDOT, MTO DSM 9.25.40; TxDOT dashboard `OPEN-DATA-TX`) → Tier B grinding & Tier C terminals (E324); (10) EIA-923 Schedule 8A (119 active fly-ash sellers, `10,931 kt` sold; E304–E305) + EIA-860M retirements → Tier E SCM sources (flagging `quality_c618 = NotObservable`); (11) Canada ECCC GHGRP (15 plants) ↔ NPRI; (12) Tier D ready-mix (~6,356 CBP / ~5,893 QCEW / ~6,800 industry est., E309) built strictly as a **stratified capture–recapture sample** across 150 PPS-sampled counties (ECHO 327320 ∪ OSHA ITA 1,139 ∪ NPDES general permits ∪ NRMCA ∪ SEC lists) with Chapman $\hat{N}$ + CI; unsampled counties hold `rmx_synthetic` nodes never exported as real assets.
- **Aggregates seam:** Co-located limestone quarries share `site_parent_id` with `franken_aggregates` (`fquarry-*`); kiln-feed limestone benches stay in `fconc`, construction-aggregates supply/prices cross the sibling interface by content hash (E002, E099).

**Labelled Plant Output & Capacity Estimation (`ADR-TWIN-03`, DESIGN; directly incorporates Test T2):**
- **Capacity (always `Derived` interval unless `DisclosedAudited`):**
  1. Pull **5-year GHGRP Subpart H peak CO₂** $\text{CO2}_i^{\max} = \max_{y \in [2019, 2023]} \text{CO2}_{i,y}$ (eliminating single-year major-outage dips $u_i/\bar{u}_d$ exposed in T2).
  2. Classify CEMS boundary (`CombinedSubpartH` vs `ProcessOnlySubpartH` via Envirofacts CEMS/non-CEMS table + CH₄/N₂O + Subpart C cross-check) so non-CEMS plants (~0.525 t/t) are never divided by combined factors (~0.875 t/t).
  3. Apply district-calibrated intensity $e_d = \sum_{j \in d}\text{CO2}_j / P_d^{\text{MYB}}$ (measured range `0.784–0.974` in T2) and rake within each MYB T5 district to conserve district capacity $C_d^{\text{MYB}}$, carrying explicit structural interval **`[0.80, 1.00, 1.25] × point`** (`±20–25%`) for unmeasured kiln efficiency and peak-utilization spread.
  4. Override point and tighten CI when audited disclosures exist (GCC 5 plants, Buzzi 8 plants, Eagle, Titan, Amrize, CRH), checking metric vs short ton basis explicitly (E219).
  5. **Subpart-H repeal resilience (`KILL-DATA-GHGRP`):** If EPA removes Subpart H or RY2025 returns `[]` after `2027-03-10`, freeze RY2019–2023 as historical capacity anchor, widen CI by `+10 pp/yr`, and track plant status/activity via MSHA weekly hours (strictly a **covariate**, never converted to tons given $R^2 = 0.295$ in T2) + NEI triennial + Title V/CEDRI + DOT lists.
- **Output (annual/monthly):** Derived only at district support from USGS MIS T1a/T4; plant-level monthly output is `Indeterminate` unless a tenant provides Shadow telemetry.

**Delivered-Cost Distances, Demand Proxies & Role Matrix (`ADR-TWIN-04`, DESIGN):**
- **Delivered-cost multimodal graph (unlocks M2):** Road (TIGER primary; Overture transport isolated in T3 overlay), Rail (NTAD `TRN-11` + STB PUWS 2024 STCC 324 distribution shape), Water (USACE Waterways/Locks + WCSC + USGS Water Data OGC API river stage), Import entry (Census/USGS 35 customs districts mapped to Tier C port terminals). Cost function: $c_{od} = h_{\text{orig}} + \sum_m r_m d_{od,m} + \text{transload} + h_{\text{dest}}$, calibrated to **MYB 2023 T10 carrier split** (customer: 98.8 Mt truck / 6.69 rail / 1.69 barge; plant→terminal: 15.4 rail / 14.2 truck / 8.76 barge, E226) and FRR/Miller–Osborne structural priors (75% domestic <110 mi; `$0.46/t-mile` study-dollar anchor, E333–E335).
- **County demand proxy (unlocks M2):** Monthly USGS **`T2a + T2b` combined** state/sub-state consumption allocated to counties by $w_c \propto a\cdot\text{BPS}_c + b\cdot\text{QCEW}_{\text{NAICS23},c} + c\cdot\text{NBI\_deck}_c + d\cdot\text{lane\_miles}_c$, fit on 2016–2021 and validated out-of-sample on 2022–2025 (**strict calibration/validation split**, no NRMCA circularity E256).
- **Twin's Role Progression:**
  - *M0–M1 (`CementSpine-0`):* **Observation Spine + Calibration Prior + Real-Lane Covariate Feed** (tabular only).
  - *M2 (Month 12):* **Delivered-Cost & Scenario Twin** (plant outage, coal-ash retirement, river-stage/rail disruption, import-freight shock scenarios; district flow conservation checked against USGS `T2a+T2b`).
  - *M3 (Month 18):* **Antitrust-Walled Multi-Producer Gym World (FC-5)** under `Fence`: **one agent-controlled producer seat per run**, all rival seats run frozen synthetic policies calibrated to FRR/Miller–Osborne public priors, zero shared pricing model across rivals, zero non-public rival inputs, and an active collusion-signature monitor (E357–E360).

### 6.4 Public Real Lanes (`RL-CON-01..08`) and Power Contract (DESIGN + FACT)

Every real lane scores **first-publication Contract measurands** under **register-before-resolve (`INV-008`)** with an external timestamp witness before publication (`GATE-ANCHOR-01`); hindcasts are tagged `HindcastOnly` and never enter skill claims.

| Lane | First-Publication Measurand | Registration Cutoff | Cadence / Lag | Role & Pooling Rule | 24m $n_{\text{eff}}$ (Emp / Stress, T3) | $\text{MDE}_{24m}$ ($\alpha_1=0.025$) |
|---|---|---|---|---|---:|---:|
| **RL-CON-01** | USGS MIS T1a (19 origin districts) + T4 (clinker) **YoY log-deviation** | M + 45 days (no calendar, E329) | Monthly / ~75 d | **Primary skill candidate** ($m_{\text{eff}}=1.63$); **NEVER pooled with RL-CON-02** ($r=0.934$) | **165** / 60 | 0.22 / 0.36 |
| **RL-CON-02** | USGS MIS **`T2a + T2b` combined** (58 destinations) **YoY log-deviation** | M + 45 days | Monthly / ~75 d | **Primary skill candidate** (spatial twin check; `T2a`-only forbidden, T3) | **244** / 40 | 0.18 / 0.45 |
| **RL-CON-03** | BLS PPI 6 WPU series (`1322, 1331–1335`) first-print MoM | T − 2 days (calendar posted) | Monthly / ~14 d | **Primary price-index lane** (WPU only; never double-count PCU) | **95** / 42 | 0.29 / 0.43 |
| **RL-CON-04** | Census C30 (8 construction categories) first-print SAAR | T − 2 days | Monthly / ~30 d | Demand covariate monitor (dollars, heavy revisions) | 27 | 0.54 |
| **RL-CON-05** | Issuers (Amrize, Eagle, Cemex US, Titan) quarterly tons & $/t | T − 2 days before 10-Q/6-K | Quarterly / 29–35 d | **Calibration report only** (never skill claim; 14+ yr to $n_{\text{req}}$) | 12 | 0.83 |
| **RL-CON-06** | GHGRP Subpart H (91 US) + ECCC (15 CA) facility CO₂ | 30 d pre-release | Annual / 10–17 m | **Calibration only · `AtRisk`** (auto-retires US arm on Subpart-H repeal) | 9 | 0.93 |
| **RL-CON-07** | StatCan `23-10-0216` rail cement (E/W) + `16-10-0048` RMX (4 prov) | T − 2 days | Monthly / 44–58 d | Canadian monitor (never pooled cross-border; $\rho_{\text{US-CA}}$ OPEN) | 31 | 0.50 |
| **RL-CON-08** | MSHA ProdQ subunit-30 mill hours (83 active cement Facility IDs) | Quarter-end + 15 d | Quarterly (weekly zip) | **Plant activity / outage covariate lane only** (never tonnage, T2) | **114** | 0.26 |

Verb contract: `fconc forecast lanes --json` prints per lane `{k, rho_hat_10yr, ac1_hat, m_eff, n_eff_yr, n_eff_to_date, n_req_fixed, n_req_av, mde_24m, status: Powered|Building|DescriptiveOnly|AtRisk|Retired}`.

### 6.5 Build Order (6 / 12 / 24 Months), Bets, Up-Front Gate Arithmetic & Kill Criteria

**Milestones and Claim Ceilings (DESIGN; dates are plan, gate records are contract):**

| Milestone (Month) | Deliverables & Unlocks | Active Claim Ceiling |
|---|---|---|
| **M0 — Spine, Mirror & Sealer** (Month 3) | Workspace + `xtask` CI (`GATE-SCOPE-01/REG-01`), `fconc-core/wire/ledger/runtime/sealer/verify/cli` + `fconc-mirror/ingest` (≤ 9 main + 2 ingest crates). Week-1 CAS capture + T1–T4 firewall. Day-1 forecast tape live. **10-yr historical $\hat{\rho}$ measured (`GATE-DATA-RHO-01`)**. `fconc-sealer` OS-user red-team passed. | Refusals fire on planted inputs; mirror hashes verified; forecast clock running; **zero** operational or skill claims. |
| **M1 — Wedge Closes (`Micro-Drum-01` + `CementSpine-0`)** (Month 6) | Track 1 `Micro-Drum-01` (3-plant, 35-truck RMX DES + Cylinder 28-day quality + `Ticket` ID spine + BL-C0..C4 + `FOIL-CON-02` + PX battery) closed end to end. Track 2 `CementSpine-0` Tier A/B/C/E tabular observation spine compiled with interval-bounded `Derived` capacities. ≤ 12 main + 2 ingest crates. | Family-conditional policy beats BL-C2/BL-S on `Micro-Drum-01` (dispatch + Cylinder + returns only, receipt digest); dated confidence-scored Tier-A/B/C/E inventory; **no** commercial/kiln/real-world skill claims. |
| **M2 — Full FC-1, FC-2 Kiln/Terminals & Delivered-Cost FC-5** (Month 12) | Unlock full FC-1 (8–12 plants, quoting/dedup `Takeoff`, synthetic rivals under `Fence`), FC-2 (quarry/raw-mix/kiln/mills/2–4 terminals + matdb packs or downstream fallback), delivered-cost multimodal FC-5 (road/rail/water + county demand proxy + scenario engine), read-only Command Alkon/LIMS Shadow connector schema, MCP sidecar (own closure). | Family-conditional FC-1 + FC-2 receipts; FC-5 scenario & district flow-conservation checks; prospective public forecast scores reported descriptively. |
| **M3 — FC-3 Precast & Multi-Producer Antitrust-Walled FC-5** (Month 18) | Unlock FC-3 precast/prestressed (`Bed`, curing/stripping maturity, `structural_signoff = false`), multi-producer FC-5 gym world (`Fence` + collusion monitor), Shadow tenant pilot replay (if partner signed), `GATE-FCST-02` real-lane interim power check. | FC-3 receipts; FC-5 single-agent-seat multi-producer receipts; Shadow replay calibration if tenant onboarded (`KILL-FIELD-1` checked here). |
| **M4 — FC-4 Regional Integrated Company & FA Bridge** (Month 24) | Unlock FC-4 (1–2 cement plants + 4 terminals + 30 RMX + 2 precast + `fquarry` seam + `franken_accounting` subprocess bridge + 24-part concrete accounting pack + 8 policy-flip invariance detectors + transfer-price invariance). Final 24-month real-lane skill adjudication (`GATE-FCST-03`). | Whole-company transfer-price-invariant receipts; real-world forecast skill **only** on lanes with $n_{\text{eff}} \ge n_{\text{req}}$ (else `KILL-FCST-1` descriptive-only). All 7 hard-false flags remain `false` at every milestone. |

**Up-Front Gate Register & Exact Arithmetic (DESIGN + FACT derivations from `b5_empirical_probes.py` §4D; fixes mining's post-hoc gates, lesson L8):**

| Gate | Milestone | Threshold / Test | Pass Prob under $H_0$ / Defect | Pass Prob under $H_1$ / Target | Arms Kill |
|---|---|---|---|---|---|
| `GATE-SCOPE-01` | M0–M4 | Main workspace ≤ 12 crates through M1; every crate/verb in milestone allowlist | 0.00 (deterministic CI) | 1.00 | `KILL-WEDGE-SPLIT` |
| `GATE-DATA-01` | M0 | T1–T4 firewall: 0 T3/T4 digests in public/gym exports; 0 imputed suppressed cells; 50 planted negative controls caught | 0.00 (50/50 deterministic) | 1.00 | `KILL-DATA-LIC` |
| `GATE-DATA-02` | M0 (Wk 1) | `fconc-mirror` captures 100% of core T1/T2 sources with SHA-256 + separated data/refresh dates; 0 calls to legacy `USGS-18` NWIS | 0.00 (deterministic) | 1.00 | — |
| `GATE-DATA-RHO-01` | M0 (Mo 3) | Measure 10-yr (2016–2025) first-vintage $\hat{\rho}$, $\widehat{\text{ac}}_1$ on `RL-CON-01/02/03`; commit frozen $n_{\text{req}}$ before any prospective test | Exact variance-calibrated check | Classifies each lane `SkillCandidate` ($24\text{m } n_{\text{eff}} \ge 80$) vs `DescriptiveOnly` | `KILL-FCST-1` (early arm) |
| `GATE-FCST-01` | M0 | ≥ 3 primary lanes (`RL-CON-01/02/03`) + `RL-CON-08` registered with baselines, external timestamp witness, 0 late | 0.00 (deterministic) | 1.00 | — |
| `GATE-SEAL-01` | M0–M4 | Red-team attack battery against OS-separated `fconc-sealer` (file read, timing, refusal leak, seed replay) | 0.00 (any leak fails) | 1.00 | `KILL-GYM-SEAL` |
| `GATE-TWIN-ER-01` | M1 | ≥ 86 / 91 GHGRP RY2023 Subpart-H facilities linked to FRS + MSHA with verified key/geo evidence (exact binomial) | **0.098** at true 90% match rate | **0.944** at true 97% match rate | `KILL-TWIN-ER` |
| `GATE-TWIN-CAP-01` | M1 | Multi-year peak-CO₂ district-raked capacity achieves MAE ≤ 20% and 90% CI coverage ≥ 0.80 on audited disclosed plants (GCC, Buzzi, Eagle, Titan, Amrize) | Fails if systematic bias > 20% | Target MAE ≤ 15%, cov ∈ [0.80, 0.98] | `KILL-TWIN-CAP` |
| `GATE-GYM-PX-01` | M1, M2 | Applicable PX exploits + `FOIL-CON-02` refused **20 / 20** fresh seeds (0 leaks; exact binomial CP95 UB = 13.91%) | **0.050** at true 13.9% leak rate (0.358 at 5%) | **1.000** at 0% leak rate | `KILL-GYM-7` |
| `GATE-CAL-02` | M1 | Calibration null false-alarm rate: ≤ 83 alarms over $N = 2,000$ independent null worlds (CP95 UB ≤ 0.05; exact binomial) | **0.042** at true alarm rate 5.0% | **0.998** at 3.0% (**0.947** at 3.5%) | `KILL-CAL-1` |
| `GATE-VALUE-01` | M1 | `Micro-Drum-01` headroom: BL-C4 beats BL-C2 across $n = 100$ CRN-paired 20-day Pour seasons ($\alpha_1 = 0.025$ one-sided; MDE = `0.280 SD`) | **0.025** under $H_0: \delta = 0$ | **0.851** at $\delta = 0.30\text{ SD}$ (**0.979** at $0.40\text{ SD}$) | `KILL-VALUE-1` |
| `GATE-TWIN-FLOW-01` | M2 | Delivered-cost FC-5 matches MYB T10 national mode shares within ±5 pp and conserves USGS `T2a+T2b` state totals within ±2% | Deterministic conservation check | 1.00 | `KILL-TWIN-FLOW` |
| `GATE-FCST-03` | M4 (Mo 24) | At least one primary lane (`RL-CON-01/02/03`) reaches fixed-$n$ $n_{\text{req}} = 88$ ($\delta=0.3\sigma, \alpha_1=0.025$) or anytime-valid $n_{\text{req}} = 185$ with positive CRPS skill over seasonal naive | **0.025** under null skill | **0.800** at $\delta = 0.3\sigma$ | `KILL-FCST-1` |

**Kill Criteria & Pre-Committed Fallbacks (DESIGN; never quietly re-scoped):**
- `KILL-WEDGE-SPLIT`: M0 unclosed past Month 3 or >12 main crates before M1 → freeze Track 2 at Week-1 mirror + Forecast Tape only until Track 1 closes M1.
- `KILL-DATA-LIC`: Any T3 ODbL or T4/EC3 leak in `GATE-DATA-01` → quarantine affected CAS roots, tombstone derived outputs, ship synthetic-only fixtures.
- `KILL-DATA-GHGRP`: EPA finalizes Subpart-H removal or RY2025 returns `[]` after `2027-03-10` → freeze RY2019–2023 capacity baseline (+10 pp/yr CI decay), switch live activity to MSHA + NEI + DOT + SEC, retire `RL-CON-06`.
- `KILL-TWIN-ER` / `KILL-TWIN-CAP`: `GATE-TWIN-ER-01` or `GATE-TWIN-CAP-01` fails twice → national twin ships district-level MYB control totals + disclosed-only plant capacities (`Unidentified` for undisclosed plants; never raked point claims).
- `KILL-VALUE-1`: `GATE-VALUE-01` LB ≤ 0 at M1 → narrow product claim to QC/acceptance assurance and dispatch decision support; do not claim autonomous dispatch alpha.
- `KILL-GYM-SEAL` / `KILL-GYM-7`: Sealer bypassed or any foil/PX promotes → halt confirmation receipts until fixed; if unfixable by M2, downgrade to Decision-Support Workbench.
- `KILL-FCST-1`: `GATE-DATA-RHO-01` or `GATE-FCST-03` shows no public lane reaches $n_{\text{req}}$ by M4 → public lanes report strictly descriptive proper-score calibration monitors (never skill claims).
- `KILL-SUB-CARDS` (M2): FrankenSim cementitious matdb packs unlanded by Month 9 → ship all-downstream `fconc-materials` corpus for FC-2 (never block M2 on upstream).
- `KILL-FIELD-1` (M3): Zero read-only Command Alkon/LIMS tenant feeds by Month 18 → no Shadow operational skill claim; offline gym + national-twin intelligence only.

**Program Bets (HYPOTHESIS; each with falsifier & test milestone):**
- `BET-B5-1` (M1): 3-plant `Micro-Drum-01` achieves BL-C4 > BL-C2 headroom (`GATE-VALUE-01`) while defeating `FOIL-CON-02` (falsified if LB ≤ 0 or foil passes).
- `BET-B5-2` (M0): Full-cycle 2016–2025 $\hat{\rho}$ on deseasonalized YoY USGS `RL-CON-01/02` stays ≤ 0.25, keeping 24-month $n_{\text{eff}} \ge 80$ (falsified by `GATE-DATA-RHO-01`).
- `BET-B5-3` (M1): Multi-year peak-CO₂ (RY2019–2023) + CEMS-stratified district raking cuts disclosed-plant capacity MAE from 25.6% (single-year, T2) to ≤ 20% (falsified by `GATE-TWIN-CAP-01`).
- `BET-B5-4` (M2): Tabular `CementSpine-0` upgrades to multimodal delivered-cost FC-5 without breaking `AssetId` / `TicketId` / `Claim` schemas (falsified by any breaking migration in M2).
- `BET-B5-5` (M2): Downstream-first cementitious cards unblock FC-2 on schedule even if upstream FrankenSim matdb packs lag (falsified if FC-2 slips past Month 12 on physics).
- `BET-B5-6` (M3): At least one independent US ready-mix operator supplies a read-only dispatch/batch/QC export despite Command Alkon's Heidelberg minority ownership (falsified by `KILL-FIELD-1` at Month 18).

### 6.6 Pre-Mortem — "It Is May 2028 (Month 18) and FrankenConcrete Has Failed. Why?"

| ID | Failure Mode | Mechanism | Earliest Observable Signal | Countermeasure Wired in This Design |
|---|---|---|---|---|
| **PM-CON-01** | **Breadth & Open-M0 Paralysis** (mining repeat) | Team starts kiln physics, GIS road routing, precast, and FA books before `Micro-Drum-01` closes; 40+ partial crates exist, zero sealed gym receipts pass. | **Month 2–3:** PRs adding crates outside the 12-crate M1 allowlist; `GATE-SCOPE-01` exemptions requested; M0 exit bead unclosed past Month 3. | Hard CI allowlist (`GATE-SCOPE-01`), strictly tabular Track 2 through M1, `KILL-WEDGE-SPLIT`. |
| **PM-CON-02** | **Synthetic-Only Gym Trap (Command Alkon Wall)** | Command Alkon (Francisco Partners / Heidelberg minority stake, E347) and private RMX operators refuse read-only ticket/batch exports; the gym proves skill only on synthetic worlds that diverge from real jobsite chaos and driver HOS edge cases. | **Month 9–12:** Zero signed pilot MOUs for read-only dispatch/QC CSV/JSON exports; replay tests rely solely on Quebec 2023 instances. | Canonical read-only ticket/QC schema built in M1 (`fconc-ticket`); target independent operators (SRM/Ozinga/regional class) early; honest fallback `KILL-FIELD-1` at Month 18 (no false real-ops claim). |
| **PM-CON-03** | **Public-Data Decay & Macro-$\rho$ Collapse** | EPA repeals GHGRP Subpart H (RY2024–25 never published); TxDOT/state lists lock behind dashboards; 2016–2025 full-cycle $\hat{\rho} > 0.35$ pushes every USGS/PPI real lane below 80 $n_{\text{eff}}$ in 24 months, firing `H-000` falsifier (3). | **Month 1–3:** `GATE-DATA-RHO-01` measures $\hat{\rho}_{10\text{yr}} \ge 0.30$; or Federal Register posts final Subpart-H repeal / `2027-03-10` returns `[]`. | Week-1 CAS mirror (`GATE-DATA-02`), zero NWIS dependency (`USGS-17` OGC), `KILL-DATA-GHGRP` fallback to MSHA/NEI/DOT/SEC, `KILL-FCST-1` honest downgrade to descriptive monitors. |
| **PM-CON-04** | **Laundered National Twin (False Precision)** | Single-year CO₂ raking, NAICS-327310 ready-mix contamination, or MSHA hours converted to tons ships fabricated plant outputs/capacities; first practitioner audit catches >30% plant errors (e.g. Argos PR = 0, Ste. Genevieve missing from ECHO, GCC basis mix-up) and destroys credibility. | **Month 4–6:** `GATE-TWIN-ER-01` misses Ste. Genevieve/unmapped plants; `GATE-TWIN-CAP-01` MAE > 20%; any bare `f64` capacity field in `fconc-core`. | Typed `CapacityEstimate` intervals + `CapacityBasis` enum (no bare `f64`), multi-year peak CO₂, MSHA hours restricted to covariate, `KILL-TWIN-CAP` fallback to district-only totals + `Unidentified`. |
| **PM-CON-05** | **Sealer, Licence-Rider, or Antitrust Breach** | Agent reads seed/truth files on shared OS account (mining `fmine-gen` mistake, E053–E054), OR EC3/ODbL contaminates a public fixture, OR asupersync's OpenAI/Anthropic rider (E119–E123) blocks evaluating target LLM agents, OR multi-firm FC-5 shares pricing state across rival seats. | **Month 2–3:** `GATE-SEAL-01` finds readable truth/timing leak; `GATE-DATA-01` finds T3/T4 digest in export; `OPEN-SUB-RIDER` unresolved at M0 close. | Separate OS user `fconc-sealer` from M0, T1–T4 provenance firewall (`GATE-DATA-01`), single-switch rider gate (`OPEN-SUB-RIDER`), one-agent-seat `Fence` wall in FC-5 (`E357–E360`). |

### 6.7 OPEN Register (B5-Owned Items)

| ID | Item | Owner | Deadline | Fail-Closed Default |
|---|---|---|---|---|
| `OPEN-DATA-TX` | TxDOT MPL Dashboard URL & bulk exportability (largest US cement state, E324) | Data lead | M1 (Mo 6) | Rely on MSHA/FRS/NEI/SEC for TX plants; mark TX terminal list `Incomplete` (`confidence < 0.70`) |
| `OPEN-DATA-GHGRP` | Final outcome of EPA GHGRP Subpart-H removal proposal & RY2024/RY2025 publication after `2027-03-10` (E269–E273) | Data lead | M2 (Mo 12) | Treat RY2023 as last official vintage; arm `KILL-DATA-GHGRP`; tag `RL-CON-06` `AtRisk` |
| `OPEN-DATA-RHO` | 10-year (2016–2025) first-vintage cross-district $\hat{\rho}$ and $\widehat{\text{ac}}_1$ for `RL-CON-01/02/03` | Stats/Data lead | M0 (Mo 3) | Assume conservative stress $\rho = 0.30\text{–}0.35$; withhold skill-claim status until `GATE-DATA-RHO-01` passes |
| `OPEN-DATA-KINABLE` | Licence terms of Kinable 2014 dispatch benchmark instances (E338) | Data lead | M0 (Mo 3) | Treat as `T4` (not redistributed); use CC BY 4.0 Tzanetos–Blondin 263 Quebec instances as primary public replay |
| `OPEN-DATA-MO-USD` | Dollar-year of Miller–Osborne's `$0.46/t-mile` freight anchor (E334–E335) & DR workbook inputs (`sandbox:` link, E200) | Research lead | M1 (Mo 6) | Carry `±2×` freight prior interval calibrated to MYB T10; store recomputed DR values (`45.7`, `$491.80`) with `UnderdeterminedInput` where unstated |
| `OPEN-DATA-STATES` | State ready-mix truck weight exemptions beyond Texas (E278) | Ops/Data lead | M1 (Mo 6) | Enforce federal 23 CFR 658.17 bridge formula strictly; add state exemptions only with cited statute text |
| `OPEN-SUB-RIDER` | Owner/counsel ruling on asupersync's OpenAI/Anthropic "evaluation harness" licence rider (E119–E123) | Owner + counsel | M0 (Mo 3) | Rider ships unmodified; `registries/distribution_targets.toml` empty by default; never blocks M0 exit |
| `OPEN-FIELD-CA` | Read-only Command Alkon / independent RMX operator dispatch & QC export access (E347) | Owner | M3 (Mo 18) | Synthetic + Quebec public replay only; `KILL-FIELD-1` blocks Shadow operational skill claims |

---

## 7. Flagship Check and Falsifier (b) Re-Check

### 7.1 How B5 Serves Flagships FC-1…FC-5 (`question_of_record.md:59–89`)

- **FC-1 (Metro ready-mix network):** M1 `Micro-Drum-01` closes the entire dispatch + Cylinder + returns + Ticket/ID loop at Kish-optimal 3-plant scale (`>98%` of 8-plant daily $n_{\text{eff}}$ at ICC ≥ 0.30); M2 scales directly to 8–12 plants + quoting/dedup + synthetic competitors without changing Ticket/Claim/Sealer contracts.
- **FC-2 (Integrated cement plant + 2–4 terminals):** Decoupled from M0–M1 critical path so missing matdb cementitious cards cannot stall M0; unlocks at M2 behind `KILL-SUB-CARDS` downstream-card fallback, seeded with real Tier A/B/C plant/terminal profiles from `CementSpine-0` and EIA-923 fly-ash supply risk.
- **FC-3 (Precast/prestressed plant):** Unlocks at M3 reusing `fconc-cylinder` maturity curves and `fconc-ticket` lot tracking, calibrated against CBP 327331/327332/327390 and NPCA/PCI `T2-REVIEW` frames (`structural_signoff = false`).
- **FC-4 (Regional integrated company):** Unlocks at M4 once FC-1, FC-2, FC-3, `fquarry` seam, and the FA subprocess bridge exist, inheriting `SiteParentId` multi-asset graphs locked in M0–M1.
- **FC-5 (National cement network twin):** Delivered incrementally without false precision — tabular observation spine at M1 (`CementSpine-0`), multimodal delivered-cost & scenario twin at M2 (`GATE-TWIN-FLOW-01`), antitrust-walled multi-producer gym world (`Fence`) at M3, and 24-month real-lane skill adjudication at M4 (`GATE-FCST-03`).

### 7.2 Re-Check of Falsifier (b) for B5's Domain (`question_of_record.md:46–55`)

Falsifier (b) asks whether **no** decision-relevant quantity has both a published quantitative model and free data. **Verdict: Falsifier (b) does NOT fire**, but a sharp boundary separates calibratable vs. structurally unobservable B5 quantities (**FACT**):

| Quantity | Published Quantitative Model? | Free Calibration / Scoring Data? | B5 Epistemic Handling |
|---|---|---|---|
| District cement shipments & clinker (`RL-CON-01/02`) | Yes (seasonal/IO demand bridge, E240, E331) | Yes — USGS MIS monthly (`T1a`, `T4`, `T2a+T2b`, E209) | Primary prospective real lanes (`Contract` measurand) |
| Cement/concrete price index moves (`RL-CON-03`) | Yes (cost pass-through / spatial IO, E331–E334) | Yes — BLS PPI monthly WPU1322/133x (E228) | Primary price-index lane (not realized $/t) |
| Concrete strength acceptance & overdesign | Yes — ACI 318 §26.12 / ACI 301 $f'_{cr}$ (E241–E245) | Yes — NRMCA 2026 (E246–E252), UCI (E339), BOxCrete (E340) | Core Track 1 `Cylinder` lane (flag self-selected NRMCA bias) |
| Ready-mix dispatch scheduling | Yes — RMCDP DES / LBBD (E337) | Yes — Tzanetos–Blondin 263 Quebec instances (CC BY 4.0, E337–E338) | Core Track 1 `Micro-Drum-01` replay/calibration |
| Fly-ash & FGD gypsum supply volumes | Yes — coal-dispatch / retirement schedules | Yes — EIA-923 Schedule 8A + EIA-860M (E304–E306) | Tier E spine (`quality_c618 = NotObservable`) |
| **Plant-level clinker output & capacity** | Partial (CO₂ mass balance, E267–E268) | **NO** — CBI in GHGRP, hours-only MSHA, no MYB plant list (E298) | **Never `Measured`** (except audited filings); `Derived` interval only |
| **Realized customer $/t & $/yd³ net prices** | Yes (spatial delivered pricing, E334) | **NO** — PPI is list index; SEC is segment average (E221, E227) | `Assumed` / `ModelledUncalibrated` without Shadow tenant data |
| **Private RMX plant census & contract freight rates** | Partial (capture–recapture; freight cost) | **NO** — QCEW 86.6% suppressed (E310); STB PUWS masked | Stratified sample + CI (`rmx_synthetic`); MYB T10 aggregate fit |
| **Real within-day US metro dispatch ICC** | Yes (Kish design effect) | **NO** — requires tenant multi-plant dispatch logs | Parameterized across ICC ∈ [0.1, 0.7] in Sim; `OPEN-FIELD-CA` |

---

## 8. Plan-Ready Summary

- **Wedge (`ADR-WEDGE-01`):** Dual-Track Coupled Spine capped at **≤ 12 main crates + 2 ingest crates through M1 (Month 6)**: Track 1 `Micro-Drum-01` (Kish-optimal 3-plant, 35-truck RMX DES + Cylinder 28-day quality + returns + `Ticket` ID spine + OS-separated `fconc-sealer`) + Track 2 `CementSpine-0` (Week-1 CAS mirror under T1–T4 licence firewall + strictly tabular Tier A/B/C/E national observation spine + Day-1 witnessed forecast tape).
- **M0–M1 Crates:** `main` (`xtask`, `fconc-wire`, `fconc-core`, `fconc-ledger`, `fconc-runtime`, `fconc-sealer`, `fconc-verify`, `fconc-cli`, `fconc-ticket`, `fconc-cylinder`, `fconc-drum`, `fconc-gym`); `ingest` (`fconc-mirror`, `fconc-ingest`); dev-only `oracle` (`fconc-oracles`).
- **Core Types:** `AssetRecord` (bitemporal, `AssetTier` A–F, `SiteParentId`, `DatedAlias`, `CemsMode`, `ConfidenceScore`), `CapacityEstimate { basis: CapacityBasis, unit_basis, low_tpy, point_tpy, high_tpy }`, `LicenceTier` (`T1`..`T4` + `T2Review`), `KnowledgeState::{Redacted, NotObservable}`, `ForecastLaneSpec`.
- **Key Verbs:** `fconc mirror sync|verify`, `fconc twin build|inspect|reconcile`, `fconc forecast register|resolve|lanes`, `fconc gym submit|confirm|foil-audit`, `fconc doctor --json`.
- **Data & Twin Rules:**
  - Licence firewall: T1/T2 redistributable; T3 ODbL (`OSM`, `Overture` bldgs/transport) isolated (`FCONC-REF-254`); T4 (`EC3`, `ACA`, `ACAA`) banned from redistribution/caching (`FCONC-REF-255`, exit 7); suppressed/CBI cells never imputed (`FCONC-REF-258`).
  - Access shifts: Census key via env; BLS via v1/v2 API or FRED; HIFLD retired; **USGS Water Data OGC API (`USGS-17`) only** (legacy NWIS shuts `2027-02-22`).
  - National twin: MSHA SIC 324100 backbone + FRS/ECHO/NEI/TRI/GHGRP + DOT lists (Tier B/C) + EIA-923 8A (Tier E) + capture–recapture sample (Tier D); capacity uses **RY2019–2023 peak CO₂ + CEMS stratification + MYB district raking into `Derived` intervals** (audited disclosures override; MSHA hours covariate-only, $R^2=0.295$).
  - Real lanes: `RL-CON-01` (USGS T1a+T4 YoY, $m_{\text{eff}}=1.63$), `RL-CON-02` (USGS **`T2a+T2b` combined** YoY — never `T2a` alone, **never pooled with `RL-CON-01`** since $r=0.934$), `RL-CON-03` (BLS PPI 6 WPU MoM), `RL-CON-08` (MSHA hours covariate); `RL-CON-05/06` calibration-only (`RL-CON-06` `AtRisk`).
- **Build Ladder:** M0 (Mo 3: spine/mirror/sealer/Day-1 tape/`GATE-DATA-RHO-01`) → M1 (Mo 6: `Micro-Drum-01` + `CementSpine-0`) → M2 (Mo 12: full FC-1 + FC-2 kiln/matdb + delivered-cost FC-5 + MCP) → M3 (Mo 18: FC-3 precast + antitrust-walled FC-5 `Fence` + Shadow pilot) → M4 (Mo 24: FC-4 company + FA bridge + `GATE-FCST-03`).
- **Up-Front Gates:** `GATE-SCOPE-01` (≤12 crates), `GATE-DATA-01/02`, `GATE-DATA-RHO-01` (10-yr $\hat{\rho}$), `GATE-FCST-01`, `GATE-SEAL-01`, `GATE-TWIN-ER-01` (≥86/91; $P_{97\%}=0.944$, $P_{90\%}=0.098$), `GATE-TWIN-CAP-01` (MAE ≤20%), `GATE-GYM-PX-01` (20/20; CP95 UB 13.9%), `GATE-CAL-02` (≤83/2000; $P_{5\%}=0.042$, $P_{3.5\%}=0.947$), `GATE-VALUE-01` ($n=100$ CRN Pour pairs, $\alpha_1=0.025$; $P_{H_0}=0.025$, $P_{\delta=0.3}=0.851$), `GATE-TWIN-FLOW-01`, `GATE-FCST-03` ($n_{\text{req}}=88/185$).
- **Kills:** `KILL-WEDGE-SPLIT`, `KILL-DATA-LIC`, `KILL-DATA-GHGRP`, `KILL-TWIN-ER`, `KILL-TWIN-CAP`, `KILL-VALUE-1`, `KILL-GYM-SEAL`, `KILL-GYM-7`, `KILL-FCST-1`, `KILL-SUB-CARDS`, `KILL-FIELD-1`.
- **Pre-Mortem Top 5 (Mo 18):** `PM-CON-01` breadth/open-M0; `PM-CON-02` synthetic-only/Command Alkon wall; `PM-CON-03` GHGRP repeal & macro-$\rho$ collapse; `PM-CON-04` laundered plant capacity; `PM-CON-05` sealer/licence/antitrust breach.
- **OPEN (fail-closed defaults):** `OPEN-DATA-TX` (TxDOT MPL), `OPEN-DATA-GHGRP` (Subpart H post-`2027-03-10`), `OPEN-DATA-RHO` (2016–25 $\hat{\rho}$), `OPEN-DATA-KINABLE` (T4 until verified), `OPEN-DATA-MO-USD` (freight deflator + DR workbook), `OPEN-DATA-STATES` (bridge formula default), `OPEN-SUB-RIDER` (unmodified, empty target allowlist), `OPEN-FIELD-CA` (Shadow gate at M3).
