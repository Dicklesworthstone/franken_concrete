# R6 — Public-data catalog for FrankenConcrete: United States and Canada

**Research date:** 2026-11-28 · **Scope:** free, machine-readable data about US and Canadian cement and concrete assets and markets, from governments, regulators and other public bodies. Covered: clinker plants, grinding plants, terminals, SCM sources, ready-mix and precast networks, transport networks to markets, and the price and volume series a forecasting gym can score against. Aggregates data belongs to the sibling `franken_aggregates`; it appears here only as cross-references.

**Companion file:** `planning/research/R6_public_data_catalog.csv` has **198 rows**, one per dataset, in the 20 requested columns (`source_id` … `verified`). Two columns are added at the end: `verification_method` and `sample_sha256`. This report ranks and explains the CSV. It then adds sample records, an entity-resolution blueprint for the national twin, a real-lane design with n_eff arithmetic, a trap taxonomy and evidence rows.

**Inputs:**
- Owner deep research: `deep-research-result-chatgpt.md`, cited as `DR:line`. Its public-data section is DR:155–195.
- The prompt `deep_research_prompt.md` §20 (lines 392–432).
- The 31 sample directories under `planning/research/R6_samples/`. 21 of them hold data and 10 are empty: BTS-FAF, CA-CIMT, DOE-OCED, DOT-APL, EPA-FRS, FED-REG, FHWA-NBI, NOAA-GHCN, USACE-WCSC and USGS-NWIS were verified live instead.

**Labels:**
- **FACT:** checked in this session, with a URL or sample file and the access date 2026-11-28.
- **FACT[U]:** from a search snippet or memory, not opened.
- **DESIGN:** a recommendation.
- **HYPOTHESIS:** testable but untested.
- **OPEN:** unresolved.

---

## 0. Method and how to read the catalog

**Samples first.** Every sample file was inspected as untrusted data. Inspection used `file`, `head` and `shasum -a 256`, and stdlib-only `python3 -I` scripts kept outside the sample tree, in the scratchpad `r6tools/` directory: `xlsx_peek.py`, `xlsx_cells.py`, `csv_peek.py`, `json_peek.py`, `analyze1-3.py`, `er_match.py` and `build_csv.py`. Nothing in a sample was executed. Each sample's sha256 is in the CSV and in §3.

**Live verification.** It ran on 2026-11-28 in four parallel passes: EPA; federal statistics; energy and transport; industry and Canada. A pass used page fetches, REST API calls (StatCan WDS, Envirofacts, the Federal Register API, the Census API and the HTS REST API) and file HEAD requests, with web search only where a site blocked automated clients. Four high-consequence claims were then re-checked directly by the integrator:
- The Census API redirects unkeyed queries to `missing_key.html` (HTTP 302).
- GHGRP subpart H RY2024 returns `[]`.
- The Federal Register API lists the 2025 GHGRP reconsideration only as a *Proposed Rule*, and lists three RY2025 deadline-extension rules. The latest is 2026-20982, published 2026-10-14, which moves the deadline to 2027-03-10.
- MSHA `Mines.zip` has Last-Modified 2026-11-27.

**Verification status:** 188 rows are `verified=Y` and 10 are `N`. Methods are recorded as sample-file, api-call, fetched-page, search-snippet or memory-unverified; rows can combine methods, such as "sample-file+api-call". The 10 `N` rows are memory or search-only items, kept so the gaps are visible: Census exports, ASM, TIGER, PEP, CFS, regional ready-mix PPIs, the WCSC code list, LPMS, EIA diesel and AD/CVD orders.

**`fconc_use`** is any of `gym_calibration`, `national_twin`, `real_lane`, `entity_resolution` and `regulatory_evidence`.

**Plant-level vs regional.** `facility_granularity` says what the *published* record identifies. "none" means aggregates only.

**Rows by family:**

| Family | Rows |
|---|---|
| Canada | 29 |
| EPA | 26 |
| Industry and other (incl. SCM) | 21 |
| USGS | 18 |
| BLS | 18 |
| Census | 16 |
| Transport | 15 |
| FHWA and states | 15 |
| MSHA | 11 |
| EIA | 10 |
| SEC | 10 |
| Trade | 5 |
| OSHA | 4 |

---

## 1. Executive summary

### 1.1 The 18 most decision-relevant findings

1. **No free North American source publishes plant-level cement or clinker output.** Every channel that might carry it is blocked:
   - USGS publishes only districts.
   - GHGRP treats clinker and cement production as confidential business information (CBI).
   - MSHA states "MNM Operators are not required to report production"; the cement rows in `MinesProdQuarterly` have `COAL_PRODUCTION`=0 throughout.
   - StatCan's cement tonnage tables ended in 2017 and 2018.
   - The one plant-level capacity list, the American Cement Association (formerly PCA) *Plant Information Summary*, is paid.

   Plant output in the twin must therefore be *derived*, from GHGRP CO2, NEI throughput and SCC data, MSHA hours and district totals, and labelled as derived (FACT for each blocking source; DESIGN for the consequence).
2. **USGS monthly cement is the best physical lane, and it is regional.** The August 2026 Mineral Industry Survey (MIS) was posted 2026-11-13, about 75 days after month end. It gives:
   - shipments by **19 producing districts of origin**;
   - shipments by **58 destination areas**: states, with CA, IL, NY, PA and TX split, plus DC and PR;
   - clinker production by district;
   - imports by **35 customs districts × country**.

   It does not give plant-level data. August 2026 values: domestic shipments 8,055,614 t, imports 1,809,709 t, clinker 6,916,796 t (FACT, sample sha `1b3039d2…`).
3. **The Minerals Yearbook no longer lists plants.** The 2023 tables (posted 2025-06-05; no 2024 edition is on the page) give counts, capacity and utilisation by district only:
   - 93 active clinker plants including PR, with 126 kilns;
   - apparent clinker capacity 104 Mt excluding PR, at 73.9% utilisation;
   - 101 cement plants;
   - a carrier split: of 107 Mt shipped to customers, 98.8 Mt went by truck.

   DR:188's "USGS plant lists" do not exist in current public USGS products (FACT).
4. **"97 plants" (DR:28) counts cement plants, not clinker plants.** MCS 2026 says "Cement was produced at 97 plants in 34 States and in Puerto Rico", which includes grinding-only plants. The clinker universe is smaller: 93 active plants in 2023 (MYB T5), 91 GHGRP subpart-H reporters in RY2023 and 84 active or idle MSHA "Facility" ids. The national twin's anchor set should be **about 90 clinker sites**, reconciled across sources (FACT counts; the 90 is a HYPOTHESIS).
5. **GHGRP is the strongest plant-level emissions anchor, and it may be ending.** In RY2023, 91 subpart-H facilities reported 65.27 Mt CO2.
   - RY2024 was never published: Envirofacts returns `[]`, and only an NGO's FOIA copy exists.
   - The 2025 reconsideration (FR 2025-17923) would remove subpart H after RY2024. It is still a proposal; its 07/2026 target was missed.
   - RY2025 reporting is deferred to **2027-03-10** (FR 2026-20982).
   - Treat RY2023 as possibly the last official vintage (FACT).
6. **DR:54 is wrong on fly ash.** EIA-923 Schedule 8A *does* report fly ash disposition by power plant, annually. The 2025 final data were released 2026-09-14:
   - 527 plants reporting fly ash, totalling 31,205 thousand short tons (EIA's unit in all four lines; corrected from kt on 2026-12-23);
   - **10,931 sold**, by 119 plants;
   - 11,521 landfilled;
   - FGD gypsum: 12,367 sold out of 17,109.

   What EIA does not report is ash *quality*, ASTM C618 class, or ash harvested from landfills (FACT, sample sha `115ecc9c…`).
7. **MSHA is the best free identity and ownership spine for cement plants.** There are 201 mine ids with SIC 324100 "Cement": 96 Active, 2 Temporarily Idled, 1 Intermittent and 102 Abandoned. All 96 active ids carry lat/lon, and they lie in 33 states plus PR. The data refresh every Friday and include a dated controller/operator history. Current controllers lead with Amrize (13 ids), CRH (11), Cemex (10), Heidelberg (9), Buzzi (9), Quikrete (8) and Eagle (7) (FACT).
8. **NAICS filters overstate cement.**
   - The ECHO NAICS-327310 query returns 324 active facilities. 242 have no GHG id, and many are ready-mix yards such as "A A Concrete Supply" coded `327310 327320`.
   - QCEW 2026Q1 counts 478 private cement *reporting units*; CBP 2023 counts 168 *establishments*.
   - Never use a NAICS code alone to define the plant universe (FACT).
9. **Linkage is good but incomplete.** Match rates measured on the samples:
   - TRI→FRS: 108/108.
   - NEI→TRI: 95/105 NEI facilities carry a TRI id; 90 match RY2024 TRI facility ids (TRIFIDs).
   - GHGRP→ECHO: only **72 of 91** subpart-H facilities appear among the ECHO-327310 GHG ids. The largest emitter, Ste. Genevieve at 2.96 Mt CO2, has an *empty* GHG id in its ECHO row.
   - MSHA→NEI by coordinates: 63 of 84 within 2 km, 73 within 5 km.

   Entity resolution must be multi-key and geographic (FACT; §4).
10. **Ready-mix is countable, not listable.**
    - CBP 2023 has 6,356 establishments in NAICS 327320; QCEW 2026Q1 has 5,893 private units and 102,494 jobs; DR:188 cites an industry estimate of about 6,800 plants.
    - **More than 80% of county cells are suppressed** in QCEW: 1,828 of 2,111 private county rows.
    - The best free address frame is OSHA ITA, with 1,139 ready-mix establishments for CY2024. It covers only establishments of 20 or more employees in designated industries.

    Build the ready-mix layer as a stratified, capture–recapture-estimated sample, not as a census (FACT counts; DESIGN method).
11. **State DOT approved-source lists are the hidden terminal and grinding-plant registry.**
    - Caltrans AML cementitious list (edited 2026-11-23).
    - PennDOT Bulletin 15, sections 701 and 724.
    - IDOT qualified cement plants (2026-08-14) and finely divided minerals (2026-11-13).
    - NYSDOT 701-01 and 701-03.
    - Ontario MTO DSM List 9.25.40 (Oct 2026).

    These name plants *and terminals* by location, include out-of-state sources, and are dated. TxDOT has moved its lists into a dashboard that could not be located (FACT).
12. **Prices are national indexes, not $/t, except in issuer filings.**
    - The October 2026 PPI was preliminary for every series. Cement WPU1322 was −0.40% y/y and ready-mix WPU1333 +2.40% y/y, confirming DR:32. Precast WPU1334 was +9.9%.
    - The only public $/t cement price is in filings and is quarterly. Amrize Q3 2026: $172.85/t vs $170.02, on 6.8 Mt vs 7.1 Mt, filed 29 days after quarter end. USGS's mill value is annual: $160/t in 2025 (FACT).
13. **Canada has no current cement tonnage series.**
    - StatCan 16-10-0042 (monthly) is labelled "CURRENT" but ends 2017-03, and 16-10-0009 (annual) ends 2018.
    - NRCan's 2025p mineral production CSV has no cement row.
    - The usable monthly proxies are rail carloadings of cement, 23-10-0216 member 48 (Canada 264,366 t in September 2026, released 2026-11-27), and MSM sales in $ for 327310 and 327320 by province. Cement is suppressed in most provinces.
    - ECCC GHGRP covers 15 cement plants: 10.31 Mt CO2 in 2024 against 11.01 Mt in 2023 (FACT).
14. **Access regimes shifted in 2025–26, so snapshot everything with vintages.** Changes:
    - The Census Data API needs a key for data calls since 2026-05-12.
    - bls.gov returns 403 to generic clients; FRED or the v1 API work.
    - HIFLD Open was discontinued 2025-08-26.
    - Legacy NWIS shuts 2027-02-22.
    - TRI RY2025 preliminary data are absent and TRI Explorer is offline.
    - enforcedata.dol.gov is retired; the DOL API needs a key.
    - Overture deletes releases after about 60 days (FACT).
15. **Licences constrain what FrankenConcrete can redistribute.** US federal data are public domain and Canadian federal data are under OGL-Canada. OSM and Overture buildings are **ODbL share-alike**. EC3 forbids commercial use and caching on the free tier, and bans resale on every tier. The ACA Plant Information Summary is paid. Ship derived synthetic worlds; keep restricted sources in a private calibration layer (FACT licences; DESIGN policy).
16. **Demand-pull policy is mostly gone at federal level but alive in some states.** Gone federally: the EPA low-embodied-carbon label (funds rescinded by P.L. 119-21 §60015), GSA's low-embodied-carbon concrete rules and FHWA's LCTM programme. The 2025-05-30 DOE terminations hit four cement demonstrations: Heidelberg Mitchell, National Cement Lebec, Brimstone and Sublime. Active in states: NY Buy Clean Concrete (mandatory since 2025-01-01), Colorado's 2026 GWP limits and Minnesota's limits from 2026-07-15. Buy Clean California does **not** cover concrete (FACT).
17. **No compliance holiday or new rule for cement air toxics.** The Portland cement NESHAP (40 CFR 63 subpart LLL) has had no substantive change since 2021-09-17. No 2025–26 presidential 112(i)(4) exemption covers cement kilns. A deregulatory amendment, RIN 2060-AV00, sits on the agenda with an NPRM planned for 11/2026 that had not appeared by 2026-11-28 (FACT).
18. **The strongest real lanes are regional and monthly.** USGS district and destination shipments give about 46–163 effective observations per year, and the PPI family about 18–36. The issuer cement volume/price lane gives only about 9–17 per year and would need 9–16 years to reach n=155. Lead with USGS and PPI; report the issuer and GHGRP lanes as calibration only (HYPOTHESIS ρ; §5).

### 1.2 The 10 best free sources for the national twin

| Rank | Source (CSV id) | Why it ranks |
|---|---|---|
| 1 | MSHA Mines + ControllerOperatorHistory (MSHA-01, MSHA-08) | Every cement plant id, with status, lat/lon, county, controller and operator, and dated ownership spells; weekly |
| 2 | EPA FRS national file + ECHO Exporter (EPA-01, EPA-03) | The crosswalk hub: REGISTRY_ID ↔ AIR / NPDES / TRI / GHG / EIS ids |
| 3 | GHGRP subpart H RY2023 (EPA-09) | 91 kiln facilities with CO2, a capacity and utilisation proxy (last official vintage) |
| 4 | NEI 2023 facility and unit/SCC files (EPA-16, EPA-17) | Kiln and process inventory, TRI and state ids, coordinates |
| 5 | USGS MIS monthly + MYB 2023 tables (USGS-01…09) | Control totals by district and destination, imports by customs district, carrier split |
| 6 | State DOT approved-source lists + MTO DSM (DOT-05…12, CA-26) | Terminals and grinding plants by location, dated |
| 7 | EIA-923 Schedule 8A + EIA-860/860M (EIA-02, EIA-04, EIA-05) | Fly ash and FGD gypsum sources by plant; coal retirement risk |
| 8 | Census CBP + BLS QCEW + OSHA ITA (CEN-02, CEN-03, BLS-16, BLS-17, OSHA-02) | Ready-mix footprint: control totals and an address frame |
| 9 | Transport graph: NTAD rail, USACE waterways, ports and WCSC, FAF5/FAF6, Census trade by district (TRN-01…12, CEN-10) | Delivered-cost distances by road, rail and water; import entry points |
| 10 | SEC filings: Amrize, CRH, Eagle, Cemex, Titan, Knife River (SEC-04…09) | Asset counts and property lists; quarterly cement volume and price |

### 1.3 The 5 biggest traps

| # | Trap | Consequence |
|---|---|---|
| T1 | GHGRP clinker data are CBI; RY2024 is unpublished; subpart H is proposed for removal | There is no plant-level clinker tonnage, and the last official CO2 vintage may be RY2023 |
| T2 | "97 plants" counts cement plants, not clinker plants; MYB has no plant list; the plant capacity list is paid | Plant counts and capacities must be reconciled, never copied |
| T3 | MSHA reports hours, not tons, for metal/nonmetal mines; OSHA ITA covers few cement plants (MSHA jurisdiction) | There is no free plant-level output series; hours are a covariate |
| T4 | NAICS and status labels mislead: ECHO 327310 includes ready-mix; QCEW 478 vs CBP 168; StatCan 16-10-0042 is "CURRENT" but ended in 2017 | Define universes by evidence (kiln SCC, GHGRP, MSHA), not by code |
| T5 | Access regimes are moving: Census key, BLS blocking, HIFLD gone, NWIS sunset, TxDOT dashboard, Overture 60-day retention | Ingest must snapshot raw bytes and sha256 with publication and refresh dates |

---

## 2. Catalog by family

The tables summarise the CSV. Each gives the CSV id, the dataset, whether the published record is **plant-level** (P) or **regional / aggregate** (R), the latest observation as accessed on 2026-11-28, and the main trap. Exact URLs, units, join keys and licences are in the CSV.

### 2.1 USGS (USGS-01…18)

**Answers to the brief:**
- **Is the cement MIS by state or district?** Both, by direction. Origin is by 19 *producing districts*, single states or state groups (Table 1a portland and blended; 1b masonry). Destination is by 58 state or sub-state areas (Tables 2a–2c). Clinker production is by district (Table 4); its grouping differs slightly from 1a and excludes PR (FACT).
- **Does the Minerals Yearbook have plant lists and capacity?** No plant list. It has capacity, kilns, plant counts and utilisation *by district* (T3, T5), plus fuel, electricity, carrier, customer type and mill value (FACT).
- **MCS** covers cement, slag, gypsum and lime for 2025 (estimates). **MRDS** has been frozen since 2011 (FACT).

| Id | Dataset | P/R | Latest (accessed 2026-11-28) | Key trap |
|---|---|---|---|---|
| USGS-01 | MIS T1a shipments by district of origin | R | Aug 2026 (posted 2026-11-13) | Multi-state districts; preliminary; independent importers about 1.6 Mt YTD not surveyed |
| USGS-02 | MIS T2a–c shipments by destination | R | Aug 2026 | Destination = first customer; imports included |
| USGS-03 | MIS T4 clinker by district | R | Aug 2026 (6.92 Mt) | Excludes PR |
| USGS-04 | MIS T5–T7 imports by customs district × country | R (port-level) | Aug 2026 | White-cement mis-registration below about $125/t |
| USGS-05…09 | MYB 2023 ERT tables | R | 2023 (posted 2025-06-05) | No plant list; no 2024 edition |
| USGS-10…13 | MCS 2026 cement, slag, gypsum, lime | R | 2025e | Estimates; "97 plants" includes grinding |
| USGS-14, 15 | Cement, slag and gypsum landing pages | — | MIS Aug 2026 | No release calendar; moving to ScienceBase |
| USGS-16 | MRDS | P (historic sites) | Frozen since 2011 | Not a plant list |
| USGS-17, 18 | Water Data OGC API; legacy NWIS | P (gauges) | Live; NWIS sunset 2027-02-22 | Build on the OGC API |

### 2.2 Census (CEN-01…16)

- **NAICS map** (DR:184): 327310 cement; 327320 ready-mix; 327331 block and brick; 327332 pipe; 327390 other concrete products.
- **Adjacent activity is coded elsewhere**, so it needs product and activity crosswalks rather than one NAICS query. Dry packaged mixes may fall in 327390 or 3255; cement terminals and distribution in 4233 wholesale or 4931 warehousing; concrete trucking in 4842; recycling in 5629 or 2123 (FACT[U] for these placements; DESIGN for the crosswalk).
- **AIES** replaced the ASM; 2024 data were released 2026-09-03. CBP 2024 is not yet out. The Census API needs a key (FACT).

| Id | Dataset | P/R | Latest | Key trap |
|---|---|---|---|---|
| CEN-01 | AIES 2024 national | R | 2024 (2026-09-03); 327310 receipts ≈ $10.58B | State file stops at 4-digit |
| CEN-02, 03 | CBP 2023 county and state | R | 2023 (2025-06-26) | County 327310 has only 7 rows; noise flags |
| CEN-04 | Census Data API | — | Key required since 2026-05-12 | Unkeyed calls → 302 |
| CEN-05…07 | 2022 Economic Census basic, products, materials | R | 2022 (product file 2026-04-23); 327310: 210 establishments, $11.71B | One combined cement product line; (D) cells |
| CEN-08 | C30 construction spending | R (national) | Sep 2026 (2026-11-02); Oct due 2026-12-01 | Dollars, not tons; revisions |
| CEN-09 | BPS county permits | R (county) | Oct 2026 (2026-11-25) | Residential only |
| CEN-10…12 | Trade API imports and exports; USA Trade Online | R (district/port) | Sep 2026; Oct due 2026-12-08 | Origin and port, not terminal |
| CEN-13…16 | CFS 2022, ASM, TIGER, PEP | R | various | Unverified (N) |

### 2.3 BLS (BLS-01…18)

**PPI series ids**, all preliminary for October 2026 and all revisable for 4 months:

| Series | Title | Base year |
|---|---|---|
| WPU1322 | Cement, hydraulic | 1982 |
| WPU13220161 | Hydraulic cement sub-item | Jun 1989 |
| WPU133 | Concrete products | 1982 |
| WPU1331 | Block and brick | 1982 |
| WPU1332 | Pipe | 1982 |
| WPU1333 | Ready-mix | 1982 |
| WPU1334 | Precast | 1982 |
| WPU1335 | Prestressed | 1982 |
| PCU327310327310 | Cement manufacturing | Jun 1982 |
| PCU327320327320 | Ready-mix manufacturing | Jun 1981 |
| PCU327331327331 | Block and brick manufacturing | Jun 1981 |
| PCU327332327332 | Pipe manufacturing | Dec 2003 |
| PCU327390327390 | Other concrete products | Dec 2003 |

`PCU32731032731011` does **not** exist; the BLS API returned "Series does not exist" (FACT). **QCEW** 2026Q1 was released 2026-08-28, and Q2 is due 2026-12-02. **OEWS** May 2025 was released 2026-05-15; only 327000 has a link (FACT).

| Id | Dataset | P/R | Latest | Key trap |
|---|---|---|---|---|
| BLS-01…13 | PPI cement and concrete family | R (national) | Oct 2026 P | Index, not $/t; base years differ |
| BLS-14 | WPU1321 aggregates (sibling) | R | Oct 2026 P | Belongs to franken_aggregates |
| BLS-15 | Regional ready-mix PPI | R | Unverified (N) | Ids not checked |
| BLS-16, 17 | QCEW 327310, 327320 | R (county, mostly suppressed) | 2026Q1 | Reporting units ≠ establishments |
| BLS-18 | OEWS May 2025 | R | May 2025 | 327300 not linked |

### 2.4 EPA (EPA-01…26)

**Answers to the brief:**
- **Is GHGRP subpart H clinker production published, or CBI?** CBI. Monthly clinker by kiln (98.86(a)(1)), annual clinker (98.86(b)(16)), and the clinker and CKD emission factors ((b)(17), (b)(18)) are all CBI under 76 FR 30782 and 79 FR 63750. Annual cement production is CBI under 78 FR 71904. Envirofacts has `H_SUBPART_LEVEL_INFORMATION` (gas totals) and CEMS and non-CEMS detail tables, but no clinker-tonnage column; `H_CLINKER_PRODUCTION` returns 404 (FACT).
- **Status of the September 2025 removal proposal:** FR 2025-17923 (90 FR 44591, 2025-09-16; correction C1-2025-17923; docket EPA-HQ-OAR-2025-0186; RIN 2060-AW76). It would remove 46 source categories, including H, with no reports after RY2024. As of 2026-11-28 it is **not final**. RY2025 is deferred to 2027-03-10 (FACT).
- **CEDRI/WebFIRE:** public report search (performance tests, excess emissions, notices of compliance status) with no bulk download; WebFIRE factors by SCC (FACT).
- **CCR:** there is no central EPA database, only links to about 368 operator websites. Use EIA-923 Schedule 8A for ash quantities (FACT).
- **Low-embodied-carbon label:** defunct. The page returns 404, unobligated funds were rescinded, and about $116M of EPD grants were terminated in March 2025 (FACT; litigation outcome OPEN).

| Id | Dataset | P/R | Latest | Key trap |
|---|---|---|---|---|
| EPA-01, 02 | FRS national and state combined | P | Files 2026-11-04 | Self-reported NAICS |
| EPA-03, 08 | ECHO Exporter; FRS weekly extract | P | 2026-11-22 | Compliance is a snapshot |
| EPA-04 | ECHO facility service (NAICS 327310) | P | 324 active facilities, 82 GHG-flagged | Includes ready-mix |
| EPA-05 | ICIS-Air | P | 2026-11-22 | No permit text |
| EPA-06, 07 | NPDES permits and DMRs | P | 2026-11-22 | Ready-mix sites often on general permits |
| EPA-09…11 | GHGRP subpart H tables | P | RY2023 (91 facilities) | CBI; RY2024 empty |
| EPA-12…15 | GHGRP CBI rules, reconsideration, deadline rules, EIP FOIA copy | — | Still proposed; RY2025 due 2027-03-10 | Lane at risk |
| EPA-16, 17 | NEI 2023 facility and unit/SCC | P (unit) | 2026-07-21; TSD Sep 2026 | No explicit "final" label |
| EPA-18, 19 | TRI RY2024; TRI status | P | RY2024 updated 2025-11 | No RY2025 preliminary data |
| EPA-20, 21 | WebFIRE; CEDRI report search | P (test reports) | Live | PDFs |
| EPA-22, 23 | eCFR subpart LLL; RIN 2060-AV00 | — | No change since 2021; NPRM planned 11/2026 | Agenda slips |
| EPA-24 | CCR compliance website list | P (links) | 2026-11-25 | No database |
| EPA-25 | Low-embodied-carbon label / EPD grants | — | Defunct | — |
| EPA-26 | Federal Register API | — | Live | Phrase-search noise |

### 2.5 MSHA and OSHA (MSHA-01…11, OSHA-01…04)

**Answers to the brief:**
- **Cement code and count:** `PRIMARY_SIC_CD` 324100 "Cement" (canvass "Stone") has 201 ids: 96 Active, 2 Temporarily Idled, 1 Intermittent and 102 Abandoned. The 96 active ids are 83 Facility, 11 Surface and 2 Underground; they span 33 states plus PR and have 11,965 listed employees (FACT).
- **Employment and production:** quarterly by mine × subunit (mill/prep plant, office, quarry, underground), with hours and average employees. Metal/nonmetal production is not required; `COAL_PRODUCTION` is 0 (FACT).
- **Violations and accidents:** separate weekly zips, plus inspections and assessed penalties (FACT).
- **OSHA ITA:** only 40 cement establishments in CY2024, because kiln plants are under MSHA jurisdiction. It has 1,139 ready-mix establishments (FACT).

| Id | Dataset | P/R | Latest | Key trap |
|---|---|---|---|---|
| MSHA-01 | Mines | P | 2026-11-27 | Plant and quarry can be separate ids |
| MSHA-02, 03 | Employment and hours, quarterly and yearly | P | 2026 Q3 | Hours, not tons |
| MSHA-04…07 | Violations, assessed penalties, accidents, inspections | P | 2026-11-27 | Contests change records later |
| MSHA-08 | Controller/operator history | P | 2026-11-27 | Best dated ownership |
| MSHA-09…11 | Open Government Data page; DOL API (key); Mine Data Retrieval System | — | Live | API key needed |
| OSHA-01, 02 | ITA 300A CY2024 (327310, 327320) | P (establishment) | CY2025 now posted | Covers 20+ employee establishments only |
| OSHA-03 | ITA case detail | P | CY2025 | 100+ employees only |
| OSHA-04 | Inspections and violations (DOL API) | P | Live | Key required |

### 2.6 EIA (EIA-01…10) and SCM (SCM-01)

**Answers to the brief:**
- **Schedule 8A** has fly ash sold and landfilled *by plant*, annually: yes, as of the 2025 final release.
- **EIA-860M** gives planned coal retirements by generator.
- **MECS 2022** is final: 327310 used 362 TBtu, of which coal 121, natural gas 90, net electricity 44 and other 100.
- **Prices:** EPM Table 5.6.A (industrial cents/kWh by state, September 2026) and natural gas industrial prices by state (August 2026) (FACT).
- **ACAA:** 2024 survey, 63.6 Mt of coal combustion products, 14.6 Mt of fly ash used in concrete. The PDF is image-only (FACT, values via search).

### 2.7 Trade and transport (TRD-01…05, TRN-01…15)

- **HTS** 2026 Revision 23 (effective 2026-11-10): 2523.10/.21/.29/.30/.90 are all duty-free under the general (NTR) rate. Imported granulated slag enters as 2618.00.00.00; fly ash sits inside 2621.90 (FACT). Section 232/IEEPA surcharges live in chapter 99 (FACT[U]).
- **DataWeb** queries mostly need no login; its API needs a free Login.gov-linked token (FACT).
- **USACE WCSC:** the latest year is CY2024. Cement and concrete are commodity 5220 (FACT[U], archived list). Principal Ports holds CY2023 tonnage without a commodity split. LPMS was unreachable (OPEN).
- **STB:** the Public Use Waybill Sample 2024 is a free download, with geography and revenue masked; the confidential waybill needs a formal request. Freight Commodity Statistics are quarterly per Class I railroad, latest 2026 Q3 (FACT).
- **FAF:** FAF5.7.1 (2018–2024 annual) is still on the ORNL site. The FAF6 benchmark (2022 CFS base) was released 2026-07-31 with a new zone system (FACT). SCTG 31 lumps cement with glass, ceramics and lime (FACT).
- **NTAD:** rail lines modified 2026-10-20. **HIFLD Open** was discontinued 2025-08-26 and survives only as archives (FACT).
- **Weather and water:** NOAA GHCN-Daily is current to about 2026-11-27, with values in tenths of units by default. The USGS Water Data OGC API replaces NWIS (FACT).

### 2.8 FHWA and states (DOT-01…15)

- **NBI** 2025: 624,193 rows, updated 2026-11-02, CC0. It is moving to the SNBI format in 2026–27 (FACT).
- **e-Ticketing (EDC-6)** has ended. There is no public e-ticket dataset, so it is a design input only (FACT[U]).
- **BABA:** cement, cementitious materials and aggregates are "Section 70917(c) materials", excluded from both *construction materials* and *manufactured products* in 2 CFR 184.3 (FACT).
- **Approved-source lists:** TxDOT (now behind a dashboard), FDOT production-facility map, Caltrans AML (cementitious; admixtures under C494 and C260), NYSDOT 701-01 and 701-03, PennDOT Bulletin 15, IDOT, and INDOT apl27 (pozzolans; its cement list was not found) (FACT).
- **Bid tabs:** TxDOT dashboard (rolling 24 months), Caltrans contract cost data (3.48M records, imported through 2026-11-03), FDOT lettings. Installed price includes placement and margin (FACT).

### 2.9 SEC EDGAR (SEC-01…10)

- **Issuers and SIC:** SIC 3241 covers CRH, Eagle, Cemex and Amrize. Titan America and Knife River are coded SIC 1400; Smith-Midland is SIC 3272.
- **Latest Q3 2026 periodic filings:**

  | Issuer | Form | Filed | Accession |
  |---|---|---|---|
  | Amrize | 10-Q | 2026-10-29 | 0002035989-26-000090 (primary document `holcim-20260930.htm`) |
  | CRH | 10-Q | 2026-10-29 | 0000849395-26-000013 |
  | Eagle | 10-Q | 2026-11-04 | 0001193125-26-447386 |
  | Knife River | 10-Q | 2026-11-03 | 0001628280-26-069576 |
  | Titan America | 6-K | 2026-11-04 | 0002035304-26-000125 |
  | Cemex | 6-K | 2026-10-26 | 0001193125-26-430975 |
  | Smith-Midland | 10-Q | 2026-11-16 | 0001654954-26-009855 |

- **XBRL trap:** cement tons and $/t are **not** XBRL tags. They must be parsed from HTML tables (FACT).
- **Frames CY2025 revenue:** CRH $37.447B, Amrize $11.815B, Vulcan $7.941B, Martin Marietta $6.150B. Eagle's frame value ($2.309B) covers its fiscal year to 2026-03-31 (FACT).

### 2.10 Industry and other (IND-01…20)

- **Certification directories:** NRMCA (search-only; Green-Star list as XLS), NPCA (certified filter, no export) and PCI (directory and map) (FACT).
- **EC3:** free web access with registration. The free API needs an institutional email and allows no commercial use or caching (FACT).
- **ACA (ex-PCA):** the Plant Information Summary is paid. Forecast summaries are free (FACT).
- **DOE OCED:** the cement IDP page (last updated 2025-01-27) still shows "Awarded". The terminations of 2025-05-30 say otherwise. Summit/Quikrete's $215.6M and Roanoke/Titan's $61.7M are OPEN.
- **Maps:** OSM Overpass is ODbL, and the sample is very partial: 98 features, 2 with `ref:US:MSHA`. Overture 2026-11-18.0 licenses places under CDLA-Permissive-2.0 and buildings under ODbL (FACT).
- **Buy Clean:** federal programmes terminated; NY, CO, MN, OR and WA active in various forms; NJ is a tax credit; CA excludes concrete (FACT).

### 2.11 Canada (CA-01…29)

- **NRCan:** no cement row in the annual mineral production statistics, 2025p (FACT).
- **StatCan table ids:**
  - Ended: 16-10-0042 and 16-10-0043 (monthly cement, ended 2017-03); 16-10-0009 (annual, ended 2018); 34-10-0049 (1946–2003).
  - Current: 16-10-0048 (MSM by province: 181 cement and concrete products, 182 cement, 183 ready-mix); 16-10-0047 (national MSM); 16-10-0117 (annual principal statistics, 2024); 16-10-0020 (gypsum and lime quantities, no cement); 23-10-0216 (rail carloadings, cement member 48); 23-10-0062 (rail O-D, 2024); 34-10-0292 (building permits); 18-10-0289 (construction price indexes) (FACT).
- **ECCC:** GHGRP 2004–2024 (15 cement facilities, with NPRI id, business number and DUNS); NPRI 2025 data released 2026-11-26 (FACT).
- **Provincial permit registries:** Ontario ERO and Access Environment (no bulk); Quebec Registre LQE and REE (documents not online); BC EMA authorizations XLSX (2026-10-22); Alberta authorization viewer (FACT).
- **Ontario MTO DSM:** List 9.25.40 "Hydraulic Cements and Supplementary Cementing Materials", dated Oct 2026 (FACT).
- **CIMT:** Sep 2026 data (released 2026-11-04) as zipped CSVs; the web app host refused connections (FACT).
- **Transport Canada:** annual report 2025; TDIH addendum 2024 (FACT).
- **Cement Association of Canada:** 14 member plants listed in text; non-members missing (FACT).
- **Licence:** OGL-Canada (FACT).

---

## 3. Sample records for the top 15 sources

The samples were saved before this session. The reproduction line is the public URL or API call that regenerates the same *kind* of file. A fresh pull will hash differently whenever the source has been refreshed, so the sha256 identifies the saved bytes only. Every excerpt is copied from the saved file.

**3.1 USGS MIS cement, August 2026** (`R6_samples/USGS-MIS/mis-202608-cemen.xlsx`; sha256 `1b3039d2c193495b81f37a4cd70ee47008094a7e524607fcbe14ae0541f79a69`)
- Reproduce: `curl -sA "Mozilla/5.0 (research-client)" -O https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/mis-202608-cemen.xlsx` (Last-Modified 2026-11-13).
- Excerpt, sheet T1AP1 row 15: `Missouri | 494501 | 669070 | 850474 | 929575 | 873586 | 995449 | 1024387 | 998040 | 6835082` (t, Jan–Aug 2026 and YTD).
- Excerpt, sheet T1AP2 rows 36 and 39: `U.S. total … August 8055614 … YTD 57054237`; `Grand total … August 9865324 … YTD 69577443`.
- Front Matter row 8: "Includes data available through November 02, 2026".

**3.2 USGS Minerals Yearbook 2023 cement tables** (`R6_samples/USGS-MYB/myb1-2023-cemen-ERT.xlsx`; sha256 `607779aef2cfb024f61ffc059e622850e2845a1c797b6d4e1ca78a57d1064a02`)
- Reproduce: `…/media/files/myb1-2023-cemen-ERT.xlsx` (Last-Modified 2025-06-05).
- Excerpt T5 row 14: `Missouri | 5 plants dry | 5 kilns | 30.2 kt/d | 29.8 maint. days | 10026 kt capacity | 8506 kt production | 84.8% | 246 kt stocks`.
- Excerpt T5 row 28: `Grand total | 86 dry | 7 wet | 93 plants | 126 kilns | W…`.

**3.3 MSHA Mines, filtered to SIC 324100** (`R6_samples/MSHA-MINES/msha_mines_primary_sic_cement_20261127.csv`; sha256 `0755a41d60b2c48c3299e91b39856833c398a6e24e3df05f12a180a3b98893d6`)
- Reproduce: `curl -sO https://arlweb.msha.gov/OpenGovernmentData/DataSets/Mines.zip`, then filter `PRIMARY_SIC_CD=324100` on the pipe-delimited `Mines.txt`.
- Excerpt: `0100016,Demopolis Plant Cemex Inc,Facility,Active,04/12/1976,M09149,Cemex S A,0118327,"CEMEX Southeast, LLC",AL,091,Marengo,324100,Cement,,,Stone,98,-87.8125,32.510277,Demopolis`.

**3.4 MSHA Employment/Production quarterly** (`R6_samples/MSHA-PRODQ/msha_prodq_active_cement_2025_2026.psv`; sha256 `afb0dea8d70ca31b846ec92af85a9f2b82713bc26d88ef10c6145bc92041d3dd`)
- Reproduce: `…/DataSets/MinesProdQuarterly.zip`, filtered to the active cement MINE_IDs.
- Excerpt: `"2400015"|"MONTANA CITY PLANT"|"MT"|"30"|"MILL OPERATION/PREPARATION PLANT"|2025|1|2025|2|71|37701|0|"M"`. The `0` is COAL_PRODUCTION; metal/nonmetal mines report hours only.

**3.5 EPA GHGRP subpart H, RY2023** (`R6_samples/EPA-GHGRP/envirofacts_H_SUBPART_LEVEL_INFORMATION_RY2023.json`; sha256 `37d5aeed373cd6f17892e9df688beed708b264a5a747975d588e05df71dbf0c5`)
- Reproduce: `curl -s https://data.epa.gov/efservice/H_SUBPART_LEVEL_INFORMATION/REPORTING_YEAR/=/2023/JSON`. The same call with `=/2024` returns `[]`, as does `PUB_DIM_FACILITY/YEAR/=/2024` (sha256 `4f53cda1…`).
- Excerpt: `{"facility_id": 1000198, "reporting_year": 2023, "facility_name": "LEHIGH WHITE CEMENT CO LLC", "ghg_quantity": "1.09", "ghg_name": "Methane"}`.
- Largest CO2 row: `HOLCIM (US) INC STE GENEVIEVE PLANT`, facility_id 1007563, 2,960,358.3 t.

**3.6 EPA ECHO facility search, NAICS 327310** (`R6_samples/EPA-ECHO/echo_327310_full.csv`; sha256 `3c7c55007f0581a3a37b051e458020400cb157771481073a75c27725d26cee46`)
- Reproduce: `https://echodata.epa.gov/echo/echo_rest_services.get_facilities?output=JSON&p_ncs=327310`, then `get_download` with the returned QueryID. QueryID 819 returned 324 rows and "TotalPenalties":"$12,500,418".
- Excerpt: `"HOLCIM US INC - STE. GENEVIEVE PLANT","2942 US-61","BLOOMSDALE","MO","63627","110017697429","32731 327310",38.109942,-90.257947,"MO0000002918600044","MO0129518 MO0133787 MORA26010","MOR000531152","6362WHLCMS2942U",,"Major Emissions",…,"Y","N"`. The GHGIDs field is empty although this is the largest subpart-H emitter.

**3.7 EPA NEI 2023 facility summary** (`R6_samples/EPA-NEI/nei2023_facility_naics327310_NOX_SO2_Hg.csv`; sha256 `e1652e1dabfb856aad481ebe2a60ae5b1946335367f90300e13564906c8d0c9c`)
- Reproduce: `https://gaftp.epa.gov/air/nei/2023/data_summaries/eis_report_38234_2023NEI_facility_summary_21jul2026.zip`, filtered to primary NAICS 327310 and pollutants NOX, SO2 and 7439976.
- Excerpt: `FL,12053,Hernando,716011,FLDEP,0530021,34601FLRDC10311,,"CEMEX CONSTRUCTION MATERIALS FLORIDA,LLC",327310,Portland Cement Manufacturing,28.582265,-82.430829,10311 CEMENT PLANT ROAD,BROOKSVILLE,34601,7439976,Mercury,29.98,LB,2023NEI`.

**3.8 EPA TRI RY2024 basic file** (`R6_samples/EPA-TRI/tri_basic_2024_primary_naics327310.csv`; sha256 `21e7ebfdd6dbd0279f8cd9776bab2c77a0b793f6e191b9eb46880e9c2f526de7`)
- Reproduce: `https://data.epa.gov/efservice/downloads/tri/mv_tri_basic_download/2024_US/csv`, filtered to `30. PRIMARY NAICS`=327310.
- Excerpt fields: `YEAR 2024 | TRIFD 78217CPTLG11551 | FRS ID 110000464710 | CAPITOL AGGREGATES INC. | SAN ANTONIO TX | STANDARD PARENT CO NAME ZACHRY CONSTRUCTION & MATERIALS INC | NAICS 327310 | Mercury And Mercury Compounds | TOTAL RELEASES 31.292` (lb).

**3.9 EIA-923 Schedule 8A, 2025 final** (`R6_samples/EIA-923-S8/eia923_2025_sched8A_flyash_fgdgypsum.tsv`; sha256 `115ecc9c18a6dc5f7a663ebaebff26524a1a741de61f9e9b81f055947f8284c5`)
- Reproduce: `https://www.eia.gov/electricity/data/eia923/xls/f923_2025.zip` (zip sha256 `1bff7092…`), sheet "8A Annual Byproduct Disposition" in `EIA923_Schedule_8_Annual_Envir_Infor_2025_Final.xlsx`.
- Excerpt: `2025	3	Fly ash from standard boiler/PCD units	.	.	.	31.7	.	.	.	.	31.7	N` (thousand tons sold).

**3.10 BLS PPI** (`R6_samples/BLS-PPI/bls_ppi_v1_2025_2026.json`; sha256 `f009300b908625aa0a79cfc64e0cea03c49c246073e0553aefd267f9cf381c0e`)
- Reproduce: POST `{"seriesid":["WPU1322","WPU1333",…],"startyear":"2025","endyear":"2026"}` to `https://api.bls.gov/publicAPI/v1/timeseries/data/`.
- Excerpt: `WPU1322 2026 M10 October 356.434 [P: "Preliminary. All indexes are subject to monthly revisions up to four months after original publication."]`.
- The response also carried the message "Series does not exist for Series PCU32731032731011".

**3.11 Census CBP 2023, state × legal form** (`R6_samples/CEN-CBP/cbp23st_naics3273_allLFO.csv`; sha256 `5c5ccfbf798da914bf5a4ce2989533569f4a3af1d4d31b23d954d0603b1413b8`)
- Reproduce: `https://www2.census.gov/programs-surveys/cbp/datasets/2023/` (cbp23st).
- Excerpt: `"01","3273//","-","G",4060,"G",65773,"G",289459,207` (Alabama: employees, Q1 payroll, annual payroll in $1000, establishments).

**3.12 BLS QCEW 2026Q1, NAICS 327320** (`R6_samples/BLS-QCEW/qcew_2026q1_industry_327320.csv`; sha256 `f2202710e9d18dff657d2f9a3f9a6cdf617649530be8a5eb24b1a1994a0b6cac`)
- Reproduce: `https://data.bls.gov/cew/data/api/2026/1/industry/327320.csv`.
- Excerpt: `"US000","5","327320","18","0","2026","1","",5893,100497,99611,102494,1947398416,…,1485,…` (establishments, monthly employment, wages, average weekly wage).

**3.13 Census C30 construction spending** (`R6_samples/CEN-C30/release.xlsx`; sha256 `973ceaea1de831c325eb0d89b42f17c0290b8a061882a453f77552496159ee0d`)
- Reproduce: the "current" release workbook linked from `https://www.census.gov/construction/c30/current/index.html` (Last-Modified 2026-11-02).
- Excerpt, Table 1 row 7: `Total Construction | 2186145 (Sep 2026p) | 2227374 (Aug 2026r) | … | 2245799 (Sep 2025) | -1.9 | -2.7`.

**3.14 SEC EDGAR, Amrize 10-Q for Q3 2026** (`R6_samples/SEC-EDGAR/amrize_10q_q3_2026_volume_price_excerpt.txt`; sha256 `d83cc0ec44134c081d53b5e104b27f7d7c1826d0459b6582cd3d88c1409deaa5`)
- Reproduce: `https://www.sec.gov/Archives/edgar/data/2035989/000203598926000090/holcim-20260930.htm`, using a declared User-Agent.
- Excerpt: "Cement - tons sold 1 6.8 7.1 (4.2%) 17.3 16.7 3.6% … Cement - price per ton 1 $172.85 $170.02 1.7% $173.10 1.8% … 1 Cement volume and pricing figures presented above exclude trading."

**3.15 StatCan 23-10-0216, rail carloadings of cement** (`R6_samples/STATCAN-CEMENT/statcan_23100216_cement_tonnes_latest24.json`; sha256 `278e4ddef9ea8066d5573ddf8a58f8bcd42a1fe08e074b8c2650815bbcb0414e`)
- Reproduce: POST `[{"vectorId":74911,"latestN":24}]` to `https://www150.statcan.gc.ca/t1/wds/rest/getDataFromVectorsAndLatestNPeriods`.
- Excerpt: `vector 74911, coordinate 1.48.2 (Canada, Cement, Tonnes), refPer 2026-09-01, value 264366.0, releaseTime 2026-11-27T08:30, statusCode 0`.
- Eastern division (v783548): 116,275 t. Western division (v783691): 148,091 t.

**Other saved samples (sha256 prefix):**

| Source | File | sha256 prefix | Notes |
|---|---|---|---|
| ECCC GHGRP | `eccc_ghgrp_facility_naics327310_2004_2024.csv` | `c303a2ae` | 332 rows; 15 facilities per year |
| NPRI geolocations | `npri_geolocations_naics3273.csv` | `27ce088d` | — |
| OSHA ITA 327310 | — | `f784eab4` | — |
| OSHA ITA 327320 | — | `3e83e9fb` | — |
| OSM Overpass | — | `79878c19` | OSM base 2026-06-01 |
| HTS 2523 / 2618 / 2621 | — | `7d90c1f1` / `3bf21a55` / `766925cb` | — |
| CBP county | — | `13d596bf` | — |
| BPS county Oct 2026 | — | `967971e1` | — |
| QCEW 327310 | — | `e34b28f2` | — |
| SEC companyfacts | — | `e8cfcfc7` | — |
| SEC frames | — | `468a6bec` | — |
| StatCan 16-10-0042 metadata | — | `cb81cfdd` | — |
| StatCan 16-10-0048 samples | — | `32380664`, `13413a06` | — |
| MCS 2026 cement PDF | scratchpad `dl/usgs_mcs` | `b5412ccc` | — |

---

## 4. Entity-resolution blueprint for the national inventory

### 4.1 Coverage targets and universe definitions

| Tier | Asset class | Expected count | Universe definition | Primary evidence |
|---|---|---|---|---|
| A | Integrated clinker plants (US + PR) | About 90 (HYPOTHESIS) | A site with at least one kiln, evidenced by any two of: GHGRP subpart H; NEI kiln SCC or Hg > 0; MSHA SIC 324100 Facility (Active, Idled or Intermittent); USGS district plant count | 93 (MYB 2023), 91 (GHGRP RY2023), 84 (MSHA active/idle/intermittent Facility ids), 97 (NEI 2023 with Hg > 0 among NAICS 327310) — FACT counts |
| B | Grinding-only and slag-grinding plants | About 8–15 (HYPOTHESIS; MYB T3 101 cement plants minus T5 93 clinker plants gives 8) | Cement or GGBFS output without a kiln | MYB T3 vs T5; DOT approved lists; NEI 327310 without kiln SCC; MCS events (e.g. Indiana plant repurposed for slag grinding in 2024; Texas grinding plant opened October 2025) |
| C | Import and distribution terminals | Several hundred (HYPOTHESIS: Cemex 34, Buzzi 36, plus others) | A storage and transload site shipping cement or SCM to customers | DOT approved lists (PennDOT 701, Caltrans AML, IDOT, NYSDOT, MTO DSM), USGS T5 customs districts, USACE ports, company filings, ICIS-Air minor sources, OSM and Overture |
| D | Ready-mix plants | About 6,800 (DR:188, FACT[U] industry estimate); 6,356 establishments in CBP 2023 and 5,893 QCEW units in 2026Q1 (FACT) | A fixed or portable batch plant | Sampling frame (§4.5) |
| E | SCM sources: fly ash, FGD gypsum, slag | 527 plants report fly ash, 119 sold it in 2025 (FACT); slag via a few granulating furnaces and imports | EIA-923 Schedule 8A plant id with fly ash sold > 0 or used offsite > 0 | EIA-923 8A, EIA-860M retirements, HTS 2618 imports |
| F | Precast, block and pipe plants | 614 + 126 + 1,820 establishments (CBP 2023 for 327331, 327332, 327390; FACT) | — | NPCA and PCI certified directories, OSHA ITA, NPRI (Canada) |

### 4.2 Join order and keys

DESIGN, with measured match rates. "Measured" means computed on the saved samples by `er_match.py` (FACT). "Expected" is a HYPOTHESIS for the full national files.

| Step | Join | Keys | Measured on samples | Expected on full data (HYPOTHESIS) |
|---|---|---|---|---|
| 1 | Seed the hub: FRS national file (EPA-01) → ECHO Exporter (EPA-03) | REGISTRY_ID; PGM_SYS_ACRNM + PGM_SYS_ID | — | Every FRS facility in ECHO |
| 2 | GHGRP subpart H → FRS | GHGRP facility_id ↔ ECHO `GHG_IDS` | 72 of 91 subpart-H ids found in the ECHO-327310 rows; the Ste. Genevieve row has an empty GHG id | ≥95% via the full Exporter or PUB_DIM_FACILITY `frs_id` (RY2023); the rest by coordinates |
| 3 | NEI EIS → TRI | NEI `tri facility id` ↔ TRI `TRIFD` | 95 of 105 EIS facilities carry a TRI id; 90 of those match RY2024 TRIFDs | ≥90%; misses are TRI non-reporters and closed plants |
| 4 | TRI → FRS | TRI `3. FRS ID` ↔ REGISTRY_ID | 108 of 108 have an FRS id; 107 are in the ECHO-327310 set | ≈100% |
| 5 | ICIS-Air and NPDES → hub | ECHO `AIR_IDS`, `NPDES_IDS` | Of the 72 subpart-H-linked ECHO rows: 68 have AIR ids, 65 NPDES, 69 TRI | ≥95% AIR for kilns (all are major sources) |
| 6 | MSHA → hub (no shared key) | Geodesic distance from MSHA lat/lon to NEI or FRS coordinates, plus name and controller tokens and county FIPS | 63 of 84 active MSHA Facility ids within 2 km of an NEI-327310 site; 73 within 5 km; 77 within 10 km. Reverse: 70 of 105 NEI sites within 2 km of an active MSHA id; 81 within 5 km | ≥95% within 5 km after name and county disambiguation; the residue is grinding sites and stale MSHA coordinates |
| 7 | MSHA ownership → company | MSHA `CURRENT_CONTROLLER_ID` + ControllerOperatorHistory spells ↔ SEC CIK (manual alias table) | Top controllers: Amrize 13 ids, CRH 11, Cemex 10, Heidelberg 9, Buzzi 9, Quikrete 8, Eagle 7, GCC 5, Taiheiyo 4 | Covers all controllers of active plants after about 25 aliases |
| 8 | Company disclosures → sites | 10-K/20-F property tables: plant name + city ↔ MSHA name + nearest town | — | High for SEC filers; private operators (e.g. SRM, Ozinga per DR:40) need other sources |
| 9 | OSM and Overture → sites | Geo within 2 km; OSM `ref:US:MSHA` where present | Sample is very partial: 98 features, 2 with `ref:US:MSHA`; only 8 of 84 MSHA Facility ids have an OSM cement feature within 2 km | Use for footprints and rail spurs, not identity |
| 10 | DOT approved lists → sites | Supplier name + city + material class | — | Main source for Tier B and C; dated supersessions give status history |
| 11 | EIA ash sources → hub | EIA plant id ↔ EIA-860 lat/lon; ECHO `EIA` program ids | — | ≈100% (EIA-860 carries coordinates) |
| 12 | Canada | ECCC GHGRP id ↔ NPRI id (published in the GHGRP file) ↔ business number and DUNS | All 15 cement facilities carry an NPRI id (sample) | ≈100% for kilns |

**Rules (DESIGN):**
1. Never overwrite a name. Keep historical names as dated aliases (DR:159).
2. Co-located quarry, kiln and ready-mix records stay separate physical and permit records, linked through a `site_parent`. MSHA "Facility" and "Surface" ids for one plant are such siblings.
3. Match by geography first, then confirm with at least one id or two name tokens. Every link stores its distance and its evidence.
4. Universe membership is evidence-based, as in §4.1. A NAICS code alone never admits a site.

### 4.3 Dated, confidence-scored inventory schema

DESIGN. The schema is bitemporal: `valid_from/valid_to` give real-world time and `recorded_at` gives ingest time.

```
asset(
  asset_id            TEXT PRIMARY KEY,         -- fconc-stable id, e.g. FC-US-CLK-0042
  tier                TEXT,                     -- A..F (§4.1)
  asset_type          TEXT,                     -- clinker_plant | grinding_plant | slag_grinding | import_terminal |
                                                --  rail_terminal | barge_terminal | rmx_fixed | rmx_portable |
                                                --  precast | block | pipe | ash_source | gypsum_source
  site_parent_id      TEXT NULL,
  name                TEXT,  aliases JSON,      -- dated aliases [{name, from, to, source_id}]
  lat REAL, lon REAL, geo_precision_m INTEGER, geo_source TEXT,
  state_fips TEXT, county_fips TEXT, usgs_district TEXT, faf_zone TEXT, census_cbsa TEXT,
  status TEXT, status_asof DATE, status_source TEXT,   -- active | idle | intermittent | closed | planned
  operator TEXT, controller TEXT, controller_from DATE, controller_source TEXT,
  kilns INTEGER NULL, process TEXT NULL,         -- dry/wet/preheater-precalciner where evidenced
  clinker_capacity_tpy REAL NULL, clinker_capacity_basis TEXT, clinker_capacity_ci JSON,
                                                -- basis: disclosed | ghg_derived | nei_derived | district_share | imputed
  cement_capacity_tpy REAL NULL, cement_capacity_basis TEXT,
  modes JSON,                                    -- {rail:{served,railroad,spur_m}, water:{served,waterway,port_code}, road:{interstate_km}}
  ids JSON,                                      -- {frs, ghgrp, msha[], eis, tri, air[], npdes[], eia_plant, osm[], overture_gers[],
                                                --  dot_lists:[{state,list,entry,date}], sec_cik, eccc_ghgrp, npri}
  confidence REAL,                               -- 0..1, see below
  confidence_components JSON,
  valid_from DATE, valid_to DATE NULL, recorded_at TIMESTAMP,
  evidence JSON                                  -- [{source_id (CSV id), vintage, sha256, field, value, label FACT|FACT[U]|DERIVED}]
)
```

**Confidence (DESIGN):** `confidence = 1 − Π_i (1 − w_i · s_i)` over independent evidence items, where:
- `w_i` is a source weight: GHGRP or MSHA identity 0.6; NEI or TRI 0.5; DOT list 0.5; SEC property table 0.6; OSM or Overture 0.2; OSHA ITA 0.3;
- `s_i` is a match-strength score in [0, 1]: id join 1.0; ≤1 km plus a name token 0.9; ≤5 km plus a name 0.7; name only 0.4.

**Decay:** multiply by `exp(−age_years / τ)`, with τ = 3 for ready-mix and 10 for kilns. Status flips need a dated source.

**Gate:** Tier A assets ship to the national twin only at confidence ≥ 0.9. Tier D ready-mix ships as a *sampled, weighted* layer (§4.5), never as a census claim.

**Capacity derivation (DESIGN; labelled DERIVED):**
1. GHGRP RY2023 CO2 divided by an assumed process-plus-fuel factor of about 0.85–0.95 t CO2 per t clinker (HYPOTHESIS; calibrate against disclosed plants), then divided by an assumed utilisation of 0.74 (the MYB 2023 national figure, FACT).
2. District totals from MYB T5 (capacity by district, FACT) are then used to rake plant estimates so that each district sums correctly.
3. Disclosed capacities (e.g. GCC plants, Buzzi's 10.2 Mt for 8 plants, DR:192, FACT[U]) override the derivation.

### 4.4 Delivered-cost distance derivation

DESIGN.

1. **Graphs.**
   - Road: TIGER roads (CEN-15) or Overture transportation (IND-12). Add truck restrictions where the source has them.
   - Rail: NTAD North American Rail Network (TRN-11), with owner, trackage rights and Class I interchange.
   - Water: USACE Waterway Networks and Locks (TRN-04), plus Principal Ports (TRN-03).
   - Imports: Census and USGS customs districts (CEN-10, USGS-04) mapped to terminals, through DOT-list terminals and port polygons.
2. **Origin–destination pairs.**
   - Origins: every Tier A, B and C asset.
   - Destinations: county population-weighted centroids for cement. Tier D ready-mix sites (sampled) for cement-to-RMX. A 6-minute grid for concrete delivery from ready-mix plants.
3. **Cost model:** `cost = handling_origin + Σ_mode (rate_mode × ton-miles) + transload + handling_dest`.
   - Rates are HYPOTHESIS priors, calibrated against public anchors. Rail: STB Public Use Waybill 2024 revenue per ton-mile for STCC 324 (TRN-06; masked, so use distribution shapes). Truck: BLS-18 heavy-truck driver wages plus EIA diesel (EIA-10). Barge: WCSC tonnage and lane shares.
   - The MYB 2023 carrier split is the calibration target. Of 107 Mt shipped to customers, 98.8 Mt went by truck; plant-to-terminal moves were 15.4 Mt rail, 14.2 Mt truck and 8.76 Mt barge (FACT).
   - Ready-mix travel uses time, not distance: an assumed 60–90 minute delivery window (HYPOTHESIS; DR:34 frames the ready-mix product as a time-specific delivery slot).
4. **Validation.**
   - USGS Table 2a destination tonnage by state (58 areas) must equal Σ over plants of modelled flows, each plant capped by derived capacity, plus imports by district.
   - FAF5/FAF6 SCTG 31 flows are a loose cross-check only, because SCTG 31 mixes products.

### 4.5 County demand proxies and the ready-mix sampling strategy

**County cement demand proxy (DESIGN).** Start with state cement consumption: USGS Table 2a destination shipments, monthly. Allocate it to counties with weights `w_c ∝ a·permits_c + b·QCEW_construction_emp_c + c·NBI_bridge_deck_area_c + d·highway_lane_miles_c`:
- `permits_c`: BPS units and valuation, CEN-09.
- `QCEW_construction_emp_c`: NAICS 23.
- `NBI_bridge_deck_area_c`: DOT-01.
- `highway_lane_miles_c`: DOT-04.

Fit a, b, c and d by regressing state-level destination tonnage on state-level proxies for 2016–2025 (HYPOTHESIS: R² ≥ 0.8). Rake so that the county weights in each state sum to that state's USGS total. Keep the national C30 type mix as a time-varying prior.

**Ready-mix sampling (DESIGN).**
1. **Frame:** the union of independent lists:
   - L1 ECHO/FRS records with NAICS 327320 or SIC 3273;
   - L2 OSHA ITA 327320 (1,139 establishments);
   - L3 NPDES industrial stormwater coverages for SIC 3273 (state general permits);
   - L4 NRMCA certified and Green-Star plants;
   - L5 Overture and OSM places with ready-mix categories;
   - L6 SEC filers' plant lists (Cemex 279 RMX plants and Titan 82, DR:38; Buzzi 64 in Texas, DR:192; FACT[U]).
2. **Strata:** state × urbanicity (CBSA core, CBSA fringe, rural). The control total per stratum is CBP 2023 establishments (6,356; FACT) adjusted by QCEW 2026Q1 (5,893; FACT), with DR:188's "about 6,800 plants" carried as an upper prior. Establishments are not plants: one establishment can run several plants, and portable plants are uncounted.
3. **Sample** about 150 counties with probability proportional to CBP 327320 establishments. In each sampled county, verify every candidate from L1–L6 against imagery or footprints and permits.
4. **Estimate:** Lincoln–Petersen or Chapman capture–recapture between pairs of lists, e.g. L2 vs L3, which are plausibly independent. This gives coverage per stratum, and the twin carries the plant count N̂ with a CI per stratum. Expected: L1 ∪ L2 ∪ L3 covers 60–75% of plants (HYPOTHESIS).
5. **Unsampled counties:** synthetic plants placed by population and permit density, labelled `rmx_synthetic`, and never exported as real assets.

---

## 5. Real lanes for register-before-resolve forecast scoring

**Lane rule (DESIGN).** It follows `franken_aggregates/planning/research/R1_mining_architecture_and_gym_pattern.md` §3.10.
- Every lane is a contract measurand: the value *as first published* by the named publisher, under the publisher's own definitions.
- A forecast's digest is committed with an external timestamp before the measurand's first publication.
- Inputs are restricted to first-publication snapshots, stored with sha256, whose publication time precedes registration.
- Hindcasts are `HindcastOnly`.
- Scores: CRPS, interval coverage at 50/80/95%, and Brier for directional events.
- Nulls: seasonal naive, climatology, and the same-anchor first vintage.

### 5.1 Lane table

| Lane | Measurand (first publication) | Cadence and lag | Raw resolutions per year | Revision policy | Main traps |
|---|---|---|---|---|---|
| RL-CON-01 | USGS MIS T1a portland+blended shipments by 19 districts of origin, plus T4 clinker by district | Monthly; about 75 days (Aug 2026 posted 2026-11-13; FACT) | 19 × 2 × 12 = 456 | Preliminary; "May include revisions to previously published data"; superseded by MYB (FACT) | No release calendar, so register by M+45 days (DESIGN); district groupings differ between T1a and T4; `e` estimates for nonrespondents; `W` cells |
| RL-CON-02 | USGS MIS T2a+T2b portland+blended shipments by 58 destination areas | Monthly; about 75 days | 58 × 12 = 696 | As RL-CON-01 | Destination = first customer; Texas-south excludes non-reporting importers (footnote); small states noisy |
| RL-CON-03 | BLS PPI: WPU1322, WPU1333, WPU1331, WPU1332, WPU1334, WPU1335; first (preliminary) month-on-month print | Monthly; about 2 weeks (Oct 2026 out 2026-11-13; Nov due 2026-12-15; FACT) | 6 × 12 = 72, plus 72 "final" re-resolutions | Revised for up to 4 months after first publication (FACT, sample footnote) | Commodity and industry series near-duplicate (WPU1322 ≈ PCU327310), so score one family only; list-price stickiness; base years differ |
| RL-CON-04 | Census C30, 8 categories (total, residential, private nonresidential, public, highway and street, manufacturing, commercial, office), first-print SAAR | Monthly; about 1 month (Sep 2026 out 2026-11-02; Oct due 2026-12-01; FACT) | 8 × 12 = 96 | Revised in the next two monthly releases and annually (FACT[U]) | Dollars, not tons; large revisions; categories correlated |
| RL-CON-05 | Issuer quarterly US/NA cement tons sold and $/t (Amrize FACT; Eagle, Cemex US and Titan America membership FACT[U]) | Quarterly; 29–35 days (Amrize 29 days; Eagle 35 days; FACT) | 4 × 2 × 4 = 32 | Restatements; "excl. trading"; constant-currency non-GAAP | M&A breaks (Holcim→Amrize 2025-06-23 per DR:36; Giant→Heidelberg 2025-04-01); fiscal-year misalignment (Eagle FYE March); North America incl. Canada (Amrize) |
| RL-CON-06 | GHGRP subpart-H facility CO2 (91 facilities), plus ECCC GHGRP cement CO2 (15 facilities) | Annual; US normally about 10 months, but RY2024 unpublished and RY2025 due 2027-03-10; Canada about 17 months (2024 data modified 2026-05-27; FACT) | ≤ 91 + 15 = 106 | Resubmissions; US lane may end (subpart H proposed for removal; FACT) | Lane-extinction risk; ρ across plants high for y/y change; CBI fields |
| RL-CON-07 | StatCan monthly: 23-10-0216 cement tonnes (Eastern, Western divisions) plus 16-10-0048 ready-mix sales (QC, ON, AB, BC) | Monthly; about 44–58 days (MSM 2026-11-13; carloadings 2026-11-27, both for Sep 2026; FACT) | 6 × 12 = 72 | Monthly revisions to previous months (FACT[U]); quality flags A–F | Dollars (MSM) vs tonnes (rail); suppressed cells (ON cement null); rail includes transit and exports |
| RL-CON-08 | MSHA quarterly hours worked at the 84 active, idle or intermittent cement Facility ids (activity covariate lane) | Quarterly; files refreshed weekly (2026 Q3 present on 2026-11-27; FACT) | 84 × 4 = 336 | Late reports change past quarters, so snapshot weekly and freeze "first appearance" | Hours are not tons (MNM production not reported); office and quarry subunits mixed in; plant outages dominate |

### 5.2 n_eff sketch

HYPOTHESIS: the ρ values are assumptions.
- **Per period:** `n_eff = k / (1 + (k − 1)ρ)`, for k cross-sectional units with exchangeable correlation ρ.
- **Per year:** multiply by m measurands and p periods. Treating the m measurands as independent is optimistic.
- **Thresholds:** n = 155 corresponds to δ = 0.2 SD (one-sided α = 0.05, power 0.8, fixed n). About 325 is the anytime-valid requirement, as in the sibling R1 §3.10.
- **Test:** estimate ρ̂ on 2016–2025 first-publication vintages before any lane gate.

| Lane | k, m, p | ρ | n_eff per period | n_eff per year | Years to 155 | Years to about 325 |
|---|---|---:|---:|---:|---:|---:|
| RL-CON-01 USGS districts | 19, 2, 12 | 0.1 | 6.79 | 162.9 | 0.95 | 2.0 |
| | | 0.3 | 2.97 | 71.3 | 2.2 | 4.6 |
| | | 0.5 | 1.90 | 45.6 | 3.4 | 7.1 |
| RL-CON-02 USGS destinations | 58, 1, 12 | 0.1 | 8.66 | 103.9 | 1.5 | 3.1 |
| | | 0.2 | 4.68 | 56.1 | 2.8 | 5.8 |
| | | 0.4 | 2.44 | 29.2 | 5.3 | 11.1 |
| RL-CON-03 PPI family | 6, 1, 12 | 0.2 | 3.00 | 36.0 | 4.3 | 9.0 |
| | | 0.4 | 2.00 | 24.0 | 6.5 | 13.5 |
| | | 0.6 | 1.50 | 18.0 | 8.6 | 18.1 |
| RL-CON-04 C30 | 8, 1, 12 | 0.3 | 2.58 | 31.0 | 5.0 | 10.5 |
| | | 0.5 | 1.78 | 21.3 | 7.3 | 15.2 |
| | | 0.7 | 1.36 | 16.3 | 9.5 | 20.0 |
| RL-CON-05 Issuers | 4, 2, 4 | 0.3 | 2.11 | 16.8 | 9.2 | 19.3 |
| | | 0.5 | 1.60 | 12.8 | 12.1 | 25.4 |
| | | 0.8 | 1.18 | 9.4 | 16.5 | 34.5 |
| RL-CON-06 GHGRP H (US only) | 91, 1, 1 | 0.05 | 16.55 | 16.5 | 9.4 | 19.6 |
| | | 0.1 | 9.10 | 9.1 | 17.0 | 35.7 |
| | | 0.3 | 3.25 | 3.2 | 47.7 | 100 |
| RL-CON-07 StatCan | 6, 1, 12 | 0.2 | 3.00 | 36.0 | 4.3 | 9.0 |
| | | 0.3 | 2.40 | 28.8 | 5.4 | 11.3 |
| | | 0.5 | 1.71 | 20.6 | 7.5 | 15.8 |
| RL-CON-08 MSHA hours | 84, 1, 4 | 0.05 | 16.31 | 65.2 | 2.4 | 5.0 |
| | | 0.1 | 9.03 | 36.1 | 4.3 | 9.0 |
| | | 0.2 | 4.77 | 19.1 | 8.1 | 17.0 |

**Consequences (DESIGN):**
1. **Lead with RL-CON-01, RL-CON-02 and RL-CON-03.** They reach n = 155 within about 1–6 years under plausible ρ. Score district and destination *deviations from a seasonal-naive baseline*, not levels; deviations lower ρ.
2. **RL-CON-08** is the only plant-level, higher-frequency public measurand. It is useful if plant outages dominate (low ρ), but it measures activity, not output, and may never be used to calibrate tonnage claims.
3. **RL-CON-05 and RL-CON-06** publish calibration *reports* with intervals and are never skill claims. RL-CON-06 should be registered as `AtRisk` and auto-retired if subpart H is removed.
4. **RL-CON-07** gives the only current Canadian physical lane (rail cement tonnes). Keep it separate from US lanes in any pooled n_eff calculation, because a cross-border ρ is unknown (OPEN).
5. **`fconc forecast lanes`** prints, for every lane: k, ρ̂, n_eff, n_req, the minimum detectable effect and the projected date (mirrors the sibling pattern).

---

## 6. Traps: open vs registration vs paid vs suppressed vs CBI

| Class | Definition | Examples (CSV id) | Handling (DESIGN) |
|---|---|---|---|
| **Open, no key** | Download or API with no account | USGS MIS, MYB and MCS; MSHA zips; EPA FRS, ECHO, NEI, TRI and Envirofacts; EIA files; STB PUWS; NTAD; USACE webpub; StatCan WDS; ECCC CKAN; HTS REST; Federal Register API; QCEW CSV slices | Snapshot raw bytes and sha256 with publication and refresh dates |
| **Open, free key or account** | Free but identified | Census Data API (key since 2026-05-12); EIA API v2; DOL API v4 (MSHA, OSHA); BLS API v2; USITC DataWeb API (Login.gov token); NOAA CDO v2 token; EC3 web | Per-operator keys in the config; never ship or share keys (DOL terms prohibit sharing) |
| **Blocked to generic clients** | Site returns 403 or a bot check | bls.gov, osha.gov, fhwa.dot.gov (errors), bts.gov, iwr.usace.army.mil, colorado.gov, the StatCan CIMT landing page | Use official mirrors (FRED, DataHub, ArcGIS), declared User-Agents, or manual capture |
| **Paid** | Purchase or subscription | ACA (ex-PCA) Plant Information Summary and Monitor; EC3 practitioner tiers; most fly-ash marketer data (FACT[U]) | Private calibration only; never in the redistributable twin |
| **Licence-restricted (free)** | Free, but terms limit reuse | EC3 free tier (no commercial use or caching); OSM and Overture buildings (ODbL share-alike); ACAA PDF (copyright) | Keep a derived-database boundary; attribute; keep ODbL layers separate |
| **Suppressed (disclosure avoidance)** | Published with cells withheld | QCEW county (298 of 309 cement and 1,828 of 2,111 ready-mix private county rows "N"); CBP noise flags (G/H) and missing county rows; Economic Census (D); USGS `W` (PR clinker); StatCan `..`, nulls and x (ON cement in MSM); EIA MECS `W` | Model as missing-not-at-random; never impute into "observed" fields |
| **CBI / confidential by rule** | Collected but legally withheld | GHGRP subpart H clinker, cement production and emission factors; the STB confidential waybill; USACE terminal-level WCSC detail; LPMS commodity detail; MSHA does not collect MNM production at all | Derive with explicit `DERIVED` labels (§4.3) |
| **Discontinued or frozen** | No longer updated | StatCan 16-10-0042/0043 (2017-03), 16-10-0009 (2018), 34-10-0049 (2003); MRDS (2011); HIFLD Open (2025-08-26); legacy NWIS (sunset 2027-02-22); TRI National Analysis (RY2023); GHGRP RY2024 (unpublished); EPA embodied-carbon label (defunct); FAF5 superseded by FAF6 | HindcastOnly; record the end date |
| **Status label misleading** | Metadata contradicts the data | StatCan 16-10-0042 "CURRENT" yet ends 2017-03; DOE IDP page shows "Awarded" for terminated projects; FRS page "last updated 2026-04-30" while files are dated 2026-11-04; the GHGRP data-sets page was updated 2026-07-30 but its newest file is the 2023 summary | Trust file bytes and dates, not page labels |

**Do the production fields actually contain cement output? (prompt §20, line 429)**

| Source | Production field | Contains cement output? |
|---|---|---|
| USGS MIS | Shipments and clinker production | **Yes** (district) |
| USGS MYB T3 | Production | **Yes** (district) |
| MSHA | `COAL_PRODUCTION` | **No**: 0 for cement |
| GHGRP | Clinker tonnage | **No**: not published |
| StatCan MSM | Sales | **No**: dollars |
| StatCan 23-10-0216 | Rail tonnes | **Partly**: rail only |
| QCEW / CBP | Employment, establishments | **No** |
| EIA-923 8A | Fly ash sold | **Yes, for fly ash** |
| Issuer filings | Tons sold | **Yes** (segment level) |

All entries FACT.

**Reporting dates vs refresh dates (line 431).**

| Source | Data period | Posted or refreshed |
|---|---|---|
| USGS MIS | August 2026 | Posted 2026-11-13, with "data available through November 02, 2026" |
| MSHA | Quarterly data | Files refreshed every Friday |
| FRS | — | Files dated 2026-11-04, page dated 2026-04-30 |
| NEI 2023 | 2023 | Files from 2026-07-21 to 2026-09-01, with no "final" flag |

The CSV keeps `latest_observation` (data period) apart from file dates (FACT).

**Classification and series breaks.**
- AIES replaced the ASM from data year 2023.
- FAF5 zones → FAF6 zones (2026-07-31).
- NBI → SNBI (2026–27).
- NWIS → OGC API.
- StatCan building permits 34-10-0066 → 0285 → 0292.
- NAICS 2017 basis in CBP and AIES.
- Corporate identities: Holcim US → Amrize (CIK 2035989; its 10-Q file is still named `holcim-…`); Giant → Heidelberg (Harleyville); Summit → Quikrete; PCA → ACA (FACT, plus DR:36 and DR:192).

**Survivorship.**
- MSHA keeps 102 abandoned cement ids, which is useful for closures history.
- OSHA ITA covers only filers.
- ECHO's `FacActiveFlag` is all Y in the sample, so closed sites need FRS history (FACT; DESIGN to use MSHA status dates as closure evidence).

---

## 7. Evidence rows

Anchors:
- `R6_samples/<dir>/<file>` (sha256 prefix): a saved sample inspected on 2026-11-28 with r6tools scripts.
- A URL: fetched or called on 2026-11-28.
- `DR:n`: the owner deep research.
- "count": a whole-file computation by `er_match.py` or `analyze*.py`.

| tmp-id | statement | anchor | label |
|---|---|---|---|
| R6-E001 | The USGS cement MIS for August 2026 has Last-Modified 2026-11-13 | `R6_samples/USGS-MIS/mis-202608-cemen.xlsx` (1b3039d2); HTTP header saved in scratchpad dl/usgs_mis/h1.txt | FACT |
| R6-E002 | MIS front matter: "Includes data available through November 02, 2026" | same file, sheet Front Matter row 8 | FACT |
| R6-E003 | MIS Table 1a gives shipments by 19 producing districts of origin, plus an imports line | same file, T1AP1 rows 5–39 (count) | FACT |
| R6-E004 | August 2026 domestic portland+blended shipments 8,055,614 t; imports 1,809,709 t; grand total 9,865,324 t; YTD 69,577,443 t | same file, T1AP2 rows 36–39 | FACT |
| R6-E005 | MIS Table 2a has 58 destination areas (states with CA, IL, NY, PA and TX split, plus DC and PR) | same file, T2AP1 rows 5–62 (count) | FACT |
| R6-E006 | August 2026 clinker production 6,916,796 t; YTD 46,660,628 t; excludes Puerto Rico | same file, T4P2 row 36, footnote 3 | FACT |
| R6-E007 | MIS Table 5 lists 35 customs districts (including USVI) × origin country | same file, T5P1 rows 4–38 (count) | FACT |
| R6-E008 | Footnote: an estimated 1.6 Mt (YTD 2026) of cement imported by independent importers is not in the USGS surveys | same file, T1AP1 row 43 | FACT |
| R6-E009 | White-cement imports below about $125/t are likely misregistered gray cement | same file, T6P1 row 2 | FACT |
| R6-E010 | Clinker imports YTD Aug 2026: 935,804 t worth $80,419,619 CIF | same file, T7 rows 12–15 | FACT |
| R6-E011 | MYB 2023 cement ERT was posted 2025-06-05; no 2024 edition is listed on the cement page | `R6_samples/USGS-MYB/myb1-2023-cemen-ERT.xlsx` (607779ae) Note row 13; https://www.usgs.gov/centers/national-minerals-information-center/cement-statistics-and-information | FACT |
| R6-E012 | MYB 2023 T5: 93 active clinker plants including PR (86 dry, 7 wet), 126 kilns | same file, T5 row 28 | FACT |
| R6-E013 | MYB 2023 T5 excluding PR: apparent capacity 104,000 kt, production 76,789 kt, 73.9% utilised | same file, T5 row 26 | FACT |
| R6-E014 | MYB 2023 T3: 101 cement plants (grand total), grinding capacity 122,000 kt, production 87,800 kt | same file, T3 row 33 | FACT |
| R6-E015 | MYB 2023 T10: 107,000 kt shipped to customers, of which 98,800 kt by truck, 6,690 by rail and 1,690 by barge | same file, T10 rows 14–17 | FACT |
| R6-E016 | The MYB tables have no plant names or plant capacities (T1–T22 titles) | same file, all sheets rows 1–2 | FACT |
| R6-E017 | MCS 2026: "Cement was produced at 97 plants in 34 States and in Puerto Rico" | scratchpad dl/usgs_mcs/mcs2026-cement.pdf (b5412ccc); https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-cement.pdf | FACT |
| R6-E018 | MCS 2026, 2025e: 82 Mt portland+blended, 69,000 kt clinker, $160/t, imports 23,000 kt, consumption 110,000 kt, matching DR:28 | same; DR:28 | FACT |
| R6-E019 | MCS 2026: blended cement was 63% of shipments in the first 9 months of 2025; 95% of blended was Type IL | same | FACT |
| R6-E020 | MRDS stopped systematic updates in 2011 | https://mrdata.usgs.gov/mrds/ | FACT |
| R6-E021 | The DR:188 claim that a national inventory "can be built from USGS plant lists" fails: no current USGS plant list exists | R6-E016; DR:188 | FACT |
| R6-E022 | MSHA Mines has 201 ids with PRIMARY_SIC_CD 324100 "Cement" | `R6_samples/MSHA-MINES/msha_mines_primary_sic_cement_20261127.csv` (0755a41d) (count) | FACT |
| R6-E023 | MSHA status split: 96 Active, 2 Temporarily Idled, 1 Intermittent, 102 Abandoned | same (count) | FACT |
| R6-E024 | The 96 active MSHA cement ids are 83 Facility, 11 Surface and 2 Underground; all carry lat/lon | same (count) | FACT |
| R6-E025 | Active MSHA cement ids span 33 states plus PR; Texas has the most (12) | same (count) | FACT |
| R6-E026 | Active controllers: Amrize 13, CRH 11, Cemex 10, Heidelberg 9, Buzzi 9, Quikrete 8, Eagle 7, GCC 5, Taiheiyo 4 | same (count) | FACT |
| R6-E027 | Sum of NO_EMPLOYEES at active cement ids: 11,965 (MCS 2026 gives about 13,000 mine and mill employment) | same (count); MCS 2026 | FACT |
| R6-E028 | MSHA OGI page: "MNM Operators are not required to report production"; files update every Friday | https://arlweb.msha.gov/OpenGovernmentData/OGIMSHA.asp | FACT |
| R6-E029 | MSHA Mines.zip Last-Modified is 2026-11-27 | HEAD https://arlweb.msha.gov/OpenGovernmentData/DataSets/Mines.zip | FACT |
| R6-E030 | MinesProdQuarterly has 1,853 rows for active cement ids from 2025Q1 to 2026Q3; COAL_PRODUCTION is 0 in every row | `R6_samples/MSHA-PRODQ/msha_prodq_active_cement_2025_2026.psv` (afb0dea8) (count) | FACT |
| R6-E031 | ProdQ subunits: mill/prep plant 665 rows, office 665, strip/quarry 495, underground 14, surface-at-underground 14 | same (count) | FACT |
| R6-E032 | GHGRP subpart H RY2023: 91 facilities, 364 facility-gas rows | `R6_samples/EPA-GHGRP/envirofacts_H_SUBPART_LEVEL_INFORMATION_RY2023.json` (37d5aeed) (count) | FACT |
| R6-E033 | Subpart-H CO2 sum for RY2023: 65,269,611 t; largest is Holcim Ste. Genevieve at 2,960,358 t | same (count) | FACT |
| R6-E034 | Envirofacts H_SUBPART_LEVEL_INFORMATION for RY2024 returns [] | https://data.epa.gov/efservice/H_SUBPART_LEVEL_INFORMATION/REPORTING_YEAR/=/2024/JSON | FACT |
| R6-E035 | PUB_DIM_FACILITY for YEAR 2024 returns [] | `R6_samples/EPA-GHGRP/envirofacts_PUB_DIM_FACILITY_YEAR2024_rows0-2.json` (4f53cda1) | FACT |
| R6-E036 | Subpart H clinker production, cement production and emission factors are CBI (76 FR 30782; 79 FR 63750; 78 FR 71904) | https://www.epa.gov/ghgreporting/data-sets and the EPA reported-data table PDF (2015 snapshot) | FACT |
| R6-E037 | Envirofacts has no H_CLINKER_PRODUCTION, H_KILN_INFO or H_KILN_DETAILS table (404) | https://data.epa.gov/efservice/ (verification pass A) | FACT |
| R6-E038 | The GHGRP reconsideration was published as a Proposed Rule, FR doc 2025-17923, on 2025-09-16 | https://www.federalregister.gov/api/v1/documents.json (query: greenhouse gas reporting program) | FACT |
| R6-E039 | The proposal would remove 46 source categories, including subpart H, after RY2024; docket EPA-HQ-OAR-2025-0186; RIN 2060-AW76 | EPA fact sheet https://www.epa.gov/system/files/documents/2025-09/reconsideration-of-ghgrp-proposal-fact-sheet.pdf | FACT |
| R6-E040 | No final GHGRP reconsideration rule appears in the FR API as of 2026-11-28 | FR API query, newest 6 EPA GHGRP documents | FACT |
| R6-E041 | The RY2025 GHGRP deadline was extended to 2027-03-10 (FR 2026-20982, 2026-10-14) | https://www.federalregister.gov/api/v1/documents/2026-20982.json | FACT |
| R6-E042 | EIP obtained RY2024 GHGRP data by FOIA; EPA has not published it | https://environmentalintegrity.org/2024-greenhouse-gas-reporting-program-data/ | FACT |
| R6-E043 | The ECHO NAICS-327310 query returned 324 active facilities, 82 GHG-flagged, total penalties $12,500,418 | `R6_samples/EPA-ECHO/echo_327310_full.csv` (3c7c5500); scratchpad dl/echo/fac.json | FACT |
| R6-E044 | 242 of the 324 ECHO-327310 rows carry no GHG id; examples include ready-mix yards coded "327310 327320" | same (count) | FACT |
| R6-E045 | Only 72 of 91 subpart-H facility ids appear in the ECHO-327310 GHG ids | er_match.py on EPA-GHGRP + EPA-ECHO samples (count) | FACT |
| R6-E046 | The ECHO row for Holcim Ste. Genevieve (RegistryID 110017697429) has empty GHGIDs and GHGFlag N | `R6_samples/EPA-ECHO/echo_327310_full.csv` | FACT |
| R6-E047 | Of the 72 subpart-H-linked ECHO rows, 68 have AIR ids, 65 NPDES ids and 69 TRI ids | er_match.py (count) | FACT |
| R6-E048 | NEI 2023 sample: 105 EIS facilities with primary NAICS 327310; 97 report Hg > 0 | `R6_samples/EPA-NEI/nei2023_facility_naics327310_NOX_SO2_Hg.csv` (e1652e1d) (count) | FACT |
| R6-E049 | 95 of 105 NEI facilities carry a TRI id; 90 match RY2024 TRIFDs | er_match.py (count) | FACT |
| R6-E050 | NEI 2023 point and facility files are dated 2026-07-21/22; the TSD is dated September 2026 | https://www.epa.gov/air-emissions-inventories/2023-nei-supporting-data-and-summaries | FACT |
| R6-E051 | TRI RY2024 sample: 108 TRIFIDs and 977 chemical rows at primary NAICS 327310; all 108 have an FRS ID | `R6_samples/EPA-TRI/tri_basic_2024_primary_naics327310.csv` (21e7ebfd) (count) | FACT |
| R6-E052 | 107 of 108 TRI FRS ids are present in the ECHO-327310 set | er_match.py (count) | FACT |
| R6-E053 | There is no TRI RY2025 preliminary file (2025_US returns 404); the TRI National Analysis is still RY2023 | https://www.epa.gov/toxics-release-inventory-tri-program/current-status-and-planned-updates-tri-tools | FACT |
| R6-E054 | Within 2 km of an NEI-327310 site lie 63 of 84 active, idle or intermittent MSHA cement Facility ids; within 5 km, 73 | er_match.py (count) | FACT |
| R6-E055 | FRS national combined files have Last-Modified 2026-11-04, matching DR:157's "posted November 4" | https://ordsext.epa.gov/FLA/www3/state_files/national_combined.zip; DR:157 | FACT |
| R6-E056 | Portland cement NESHAP subpart LLL: last substantive eCFR change 2021-09-17; no 2024 amendments | https://www.ecfr.gov/api/versioner/v1/versions/title-40.json?part=63&subpart=LLL | FACT |
| R6-E057 | No 2025–26 presidential 112(i)(4) exemption covers cement kilns | FR API search (verification pass A) | FACT |
| R6-E058 | RIN 2060-AV00 (deregulatory cement amendments): NPRM planned 11/2026, none published by 2026-11-28 | https://www.reginfo.gov/public/do/eAgendaViewRule?pubId=202510&RIN=2060-AV00 | FACT |
| R6-E059 | EPA has no central CCR database; its page links to about 368 operator compliance sites | https://www.epa.gov/coalash/list-publicly-accessible-internet-sites-hosting-compliance-data-and-information-required | FACT |
| R6-E060 | EPA's low-embodied-carbon label page returns 404; P.L. 119-21 §60015 rescinds unobligated §60116 funds | https://www.govinfo.gov/content/pkg/BILLS-119hr1enr/html/BILLS-119hr1enr.htm | FACT |
| R6-E061 | EIA-923 2025 final data (released 2026-09-14) include sheet "8A Annual Byproduct Disposition", in thousand tons | scratchpad dl/eia/f923_2025.zip (1bff7092); https://www.eia.gov/electricity/data/eia923/ | FACT |
| R6-E062 | Schedule 8A 2025: fly ash 31,205 thousand short tons at 527 plants; sold 10,931 by 119 plants; landfilled 11,521 | `R6_samples/EIA-923-S8/eia923_2025_sched8A_flyash_fgdgypsum.tsv` (115ecc9c) (count) | FACT |
| R6-E063 | Schedule 8A 2025: FGD gypsum sold 12,367 of 17,109 thousand short tons | same (count) | FACT |
| R6-E064 | DR:54's statement that EIA-923 "does not report commercial fly-ash production" is contradicted for disposition and sales; quality is indeed absent | R6-E062; DR:54 | FACT |
| R6-E065 | EIA-923 monthly data run through Sep 2026 (released 2026-11-24), matching DR:182 | https://www.eia.gov/electricity/data/eia923/; DR:182 | FACT |
| R6-E066 | EIA-860M October 2026 (released 2026-11-24) carries planned retirement month and year by generator | https://www.eia.gov/electricity/data/eia860m/ | FACT |
| R6-E067 | MECS 2022 Table 3.2, NAICS 327310: 362 TBtu total (coal 121, natural gas 90, net electricity 44) | https://www.eia.gov/consumption/manufacturing/data/2022/ | FACT |
| R6-E068 | October 2026 PPI WPU1322 = 356.434 (P) vs 357.867 a year earlier, −0.40%, matching DR:32 | `R6_samples/BLS-PPI/bls_ppi_v1_2025_2026.json` (f009300b); DR:32 | FACT |
| R6-E069 | October 2026 PPI WPU1333 ready-mix = 394.843 (P) vs 385.591, +2.40%, matching DR:32 | same; DR:32 | FACT |
| R6-E070 | October 2026 PPI WPU1334 precast = 462.367 vs 420.708, +9.9% | same | FACT |
| R6-E071 | Each BLS PPI October 2026 value carries footnote P: revisions for up to four months after original publication | same | FACT |
| R6-E072 | BLS API: "Series does not exist for Series PCU32731032731011" | same, message field | FACT |
| R6-E073 | Titles: WPU1333 ready-mix; WPU1334 precast; WPU1335 prestressed; PCU327332327332 concrete pipe manufacturing (base Dec 2003) | https://fred.stlouisfed.org/series/WPU1333 (and siblings) | FACT |
| R6-E074 | The next PPI release (November 2026 data) is due 2026-12-15 | https://www.bls.gov/schedule/news_release/ppi.htm | FACT |
| R6-E075 | QCEW 2026Q1 US private 327310: 478 establishments, 15,845 jobs (March), average weekly wage $2,123 | `R6_samples/BLS-QCEW/qcew_2026q1_industry_327310.csv` (e34b28f2) | FACT |
| R6-E076 | QCEW 2026Q1 US private 327320: 5,893 establishments, 102,494 jobs, $1,485 per week | `R6_samples/BLS-QCEW/qcew_2026q1_industry_327320.csv` (f2202710) | FACT |
| R6-E077 | QCEW county suppression: 298 of 309 cement and 1,828 of 2,111 ready-mix private county rows have disclosure code N | same two files (count) | FACT |
| R6-E078 | CBP 2023 state file: establishments 327310 = 168; 327320 = 6,356; 327331 = 614; 327332 = 126; 327390 = 1,820 | `R6_samples/CEN-CBP/cbp23st_naics3273_allLFO.csv` (5c5ccfbf) (count) | FACT |
| R6-E079 | The CBP 2023 county file has 7 rows for 327310 and 710 for 327320 | `R6_samples/CEN-CBP/cbp23co_naics327310_327320.csv` (13d596bf) (count) | FACT |
| R6-E080 | The Census Data API redirects an unkeyed CBP query to missing_key.html (HTTP 302) | https://api.census.gov/data/2023/cbp?get=ESTAB,EMP&for=us:*&NAICS2017=327310 | FACT |
| R6-E081 | CBP 2024 is not released; 2023 data were released 2025-06-26 | https://www2.census.gov/programs-surveys/cbp/datasets/2023/ | FACT |
| R6-E082 | AIES 2024 full dataset released 2026-09-03; 327310 receipts about $10.58B | https://www.census.gov/programs-surveys/aies/data/tables.html | FACT |
| R6-E083 | 2022 Economic Census 327310: 210 establishments, $11.71B; one combined cement product line | https://www2.census.gov/programs-surveys/economic-census/data/2022/sector00/EC2200NAPCSINDPRD.zip | FACT |
| R6-E084 | C30 September 2026 total construction $2,186,145M SAAR, −2.7% y/y, matching DR:32 | `R6_samples/CEN-C30/release.xlsx` (973ceaea) Table 1 row 7; DR:32 | FACT |
| R6-E085 | The BPS county file co2610c.txt (October 2026) was posted 2026-11-25 | `R6_samples/CEN-BPS/co2610c.txt` (967971e1); header in scratchpad dl/census/bps_h.txt | FACT |
| R6-E086 | HTS 2026 Revision 23 (effective 2026-11-10): 2523.10/.21/.29/.30/.90 general rate Free; 2618.00.00.00 Free; 2621.90 Free | `R6_samples/USITC-HTS/hts_2523.json` (7d90c1f1); https://hts.usitc.gov/reststop/releaseList; DR:186 | FACT |
| R6-E087 | OSHA ITA CY2024: 40 establishments in 327310 (1,815 average employees) and 1,139 in 327320 (39,164 employees, 4 deaths) | `R6_samples/OSHA-ITA/*.csv` (f784eab4, 3e83e9fb) (count) | FACT |
| R6-E088 | Amrize Q3 2026: cement 6.8 Mt vs 7.1 Mt (−4.2%); $172.85/t vs $170.02 (+1.7%); excludes trading | `R6_samples/SEC-EDGAR/amrize_10q_q3_2026_volume_price_excerpt.txt` (d83cc0ec) | FACT |
| R6-E089 | Amrize 10-Q accession 0002035989-26-000090, filed 2026-10-29 (29 days after quarter end); primary document `holcim-20260930.htm` | https://data.sec.gov/submissions/CIK0002035989.json | FACT |
| R6-E090 | XBRL frames CY2025 revenue: CRH $37.447B; Amrize $11.815B; Vulcan $7.941B; Martin Marietta $6.150B | `R6_samples/SEC-EDGAR/frames_RevenueFromContract_CY2025_cement_issuers.json` (468a6bec) | FACT |
| R6-E091 | Cement tons and $/t are not XBRL tags in Amrize companyfacts (297 tags across dei, srt and us-gaap) | `R6_samples/SEC-EDGAR/companyfacts_amrize_summary.json` (e8cfcfc7); 10-Q HTML | FACT |
| R6-E092 | The OSM Overpass sample has 98 cement-tagged elements (OSM base 2026-06-01); 2 carry ref:US:MSHA; 8 of 84 MSHA Facility ids have one within 2 km | `R6_samples/OSM-OVERPASS/overpass_us_cement_center_tags.json` (79878c19); er_match.py | FACT |
| R6-E093 | Overture places are CDLA-Permissive-2.0 and buildings ODbL; releases are kept about 60 days; latest 2026-11-18.0 | https://docs.overturemaps.org/attribution/; https://docs.overturemaps.org/release-calendar/ | FACT |
| R6-E094 | HIFLD Open was discontinued 2025-08-26 | https://www.datarescueproject.org/hifld-data-saved/ | FACT |
| R6-E095 | Legacy NWIS WaterServices are scheduled for decommission 2027-02-22 | https://waterservices.usgs.gov/ (notice); verification pass C | FACT |
| R6-E096 | The STB Public Use Waybill Sample 2024 is a free download; no 2025 file yet (404) | https://www.stb.gov/wp-content/uploads/PublicUseWaybillSample2024.zip | FACT |
| R6-E097 | The FAF6 benchmark (2022 CFS base) was released 2026-07-31; the ORNL site still shows FAF5.7.1 | https://www.bts.gov/newsroom/freight-analysis-framework-new-benchmark-release-7312026 | FACT[U] |
| R6-E098 | The USACE WCSC webpub years.json lists 2000–2024 | https://ndc.ops.usace.army.mil/wcsc/webpub/ | FACT |
| R6-E099 | NBI 2025: 624,193 rows on DataHub, updated 2026-11-02 | https://datahub.transportation.gov/d/pced-83j4 | FACT |
| R6-E100 | 2 CFR 184.3 treats cement and cementitious materials as Section 70917(c) materials, excluded from construction materials | eCFR 2 CFR 184 (as of 2026-11-01) | FACT |
| R6-E101 | TxDOT MPL PDFs (effective 2026-09-01) now point to an "MPL Dashboard" rather than listing producers | https://www.txdot.gov/business/resources/materials/material-producer-list.html | FACT |
| R6-E102 | The Caltrans AML cementitious list was last edited 2026-11-23 | https://mets.dot.ca.gov/aml/CementitiousList.php | FACT |
| R6-E103 | IDOT qualified cement plants list dated 2026-08-14; finely divided minerals 2026-11-13 | IDOT specialty-lists PDFs (CSV DOT-11) | FACT |
| R6-E104 | MTO DSM List 9.25.40 "Hydraulic Cements and Supplementary Cementing Materials" is dated October 2026 | https://www.library.mto.gov.on.ca/SydneyPLUS/TechPubs/Portal/tp/mtoDSM.aspx | FACT |
| R6-E105 | EC3 free API: institutional email, 4 requests/min, 400/hr; no commercial use, no caching | https://www.buildingtransparency.org/api-terms-of-service | FACT |
| R6-E106 | PCA renamed itself the American Cement Association (May 2025); the Plant Information Summary is paid | https://www.cement.org/market-intelligence/ | FACT |
| R6-E107 | DOE terminated 24 OCED projects on 2025-05-30, including Heidelberg Mitchell ($500M), National Cement Lebec ($500M), Brimstone ($189M) and Sublime ($86.9M) | https://www.energy.gov/articles/secretary-wright-announces-termination-24-projects-generating-over-3-billion-taxpayer | FACT[U] |
| R6-E108 | The DOE IDP cement page (updated 2025-01-27) still lists the projects as awarded | https://www.energy.gov/cmei/oced/industrial-demonstrations-program-selected-and-awarded-projects-cement-and-concrete | FACT |
| R6-E109 | NY Buy Clean Concrete has been mandatory since 2025-01-01, with limits at 150% of the NRMCA v3.2 Eastern average | https://ogs.ny.gov/system/files/documents/2025/07/nys-buy-clean-concrete-guidelines_updated-july-2025_0.pdf | FACT |
| R6-E110 | Buy Clean California covers steel, rebar, flat glass and insulation, not concrete | https://www.dgs.ca.gov/PD/Resources/Page-Content/Procurement-Division-Resources-List-Folder/Buy-Clean-California-Act | FACT |
| R6-E111 | StatCan 16-10-0042 metadata: cubeEndDate 2017-03-01, archiveStatus "CURRENT" | `R6_samples/STATCAN-CEMENT/statcan_16100042_metadata.json` (cb81cfdd) | FACT |
| R6-E112 | StatCan 16-10-0009 (annual cement) ends 2018; 34-10-0049 ends 2003-12 | scratchpad dl/statcan/cubes.json (cube list) | FACT |
| R6-E113 | StatCan 23-10-0216 member 48 = Cement; Canada September 2026 = 264,366 t (released 2026-11-27) | `R6_samples/STATCAN-CEMENT/statcan_23100216_cement_tonnes_latest24.json` (278e4dde); getCubeMetadata | FACT |
| R6-E114 | StatCan 16-10-0048 NAICS members: 181 cement and concrete products, 182 cement, 183 ready-mix; geography has provinces only | getCubeMetadata 16100048 (scratchpad r6out/meta_16100048.json) | FACT |
| R6-E115 | 16-10-0048 September 2026: Quebec cement $76,175k (quality C); Ontario cement null; Ontario 3273 group $503,457k | `R6_samples/STATCAN-CEMENT/statcan_16100048_msm_cement_readymix_provinces_latest12.json` (13413a06) | FACT |
| R6-E116 | The sample named "latest12" is geography member 1 (Newfoundland and Labrador), not Canada | `statcan_16100048_msm_cement_readymix_latest12.json` (32380664) + metadata | FACT |
| R6-E117 | StatCan 16-10-0020 (non-metallic minerals) has gypsum and lime members but no cement member | getCubeMetadata 16100020 | FACT |
| R6-E118 | ECCC GHGRP: 15 cement (NAICS 327310) facilities each year 2019–2024; 2024 CO2 10,312,839 t vs 11,008,324 t in 2023 | `R6_samples/ECCC-GHGRP/eccc_ghgrp_facility_naics327310_2004_2024.csv` (c303a2ae) (count) | FACT |
| R6-E119 | ECCC GHGRP rows carry NPRI ID, business number and DUNS | same, header | FACT |
| R6-E120 | NPRI geolocation sample: 310 NAICS-3273 facilities (228 ready-mix, 35 pipe/block, 27 other, 20 cement) | `R6_samples/ECCC-NPRI/npri_geolocations_naics3273.csv` (27ce088d) (count) | FACT |
| R6-E121 | NRCan annual mineral production 2025p CSV has no cement row | https://sead.nrcan-rncan.gc.ca/prod-prod/ann-ann-eng.aspx | FACT |
| R6-E122 | Cemex US (2025 filing): 8 cement plants, 34 terminals (11 deep-water), 279 ready-mix plants (35 inactive) | DR:38 | FACT[U] |
| R6-E123 | About 6,800 US ready-mix plants and 70,000 mixer trucks (industry estimate cited by Cemex) | DR:188 | FACT[U] |
| R6-E124 | The clinker-plant anchor universe for 2026 is about 90 sites after reconciling MYB, GHGRP, MSHA and NEI | §4.1 | HYPOTHESIS |
| R6-E125 | Full-file GHGRP→FRS linkage will exceed 95% via PUB_DIM_FACILITY frs_id plus coordinates | §4.2 step 2 | HYPOTHESIS |
| R6-E126 | Plant clinker capacity can be derived from RY2023 CO2 at about 0.85–0.95 t CO2 per t clinker and raked to MYB district capacity | §4.3 | HYPOTHESIS |
| R6-E127 | Lists L1 ∪ L2 ∪ L3 cover 60–75% of ready-mix plants per stratum (capture–recapture test) | §4.5 | HYPOTHESIS |
| R6-E128 | A bitemporal asset table with an evidence array and confidence = 1 − Π(1 − w·s) is the inventory schema | §4.3 | DESIGN |
| R6-E129 | Lead real-lane scoring with USGS district and destination shipments plus the PPI family; issuer and GHGRP lanes are calibration reports only | §5.2 | DESIGN |
| R6-E130 | Cross-unit correlations ρ assumed for n_eff (0.05–0.8) must be estimated on 2016–2025 first vintages | §5.2 | HYPOTHESIS |
| R6-E131 | Whether US subpart-H data for RY2024/RY2025 will ever be published by EPA | §5, §8 | OPEN |
| R6-E132 | The TxDOT MPL Dashboard URL and its exportability | §2.8, §8 | OPEN |

---

## 8. OPEN questions and recommended next steps

**Top 5 OPEN questions:**
1. **Will subpart H survive?** Will EPA finalize the GHGRP reconsideration that removes subpart H, and will RY2024 or RY2025 subpart-H data ever be published? This decides whether RL-CON-06 and the CO2-based capacity derivation have any post-2023 vintage.
2. **Which plants are clinker plants in 2026?** The exact plant list has to be reconciled from MYB 2023 (93), GHGRP RY2023 (91), MSHA active/idle/intermittent Facility ids (84) and NEI-327310 with Hg > 0 (97). This needs a full-file pass over FRS, NEI unit/SCC and MSHA, not the filtered samples.
3. **Where is Texas's approved-source data?** The TxDOT MPL now sits in a dashboard whose URL is unknown, and Texas is the largest cement-producing and cement-consuming state. Is there a public export, or do FDOT-style map services exist for it?
4. **Which issuers can form RL-CON-05?** Eagle, Cemex US, Titan America and CRH need checking for consistent quarterly US cement tons and $/t. The lane also needs a rule for how M&A breaks (Quikrete–Summit, Heidelberg–Giant, the Amrize spin) are handled.
5. **Is there any free terminal-level source, and will Canada restore cement tonnage?** WCSC terminal detail is restricted and LPMS was unreachable. Separately: will StatCan or NRCan reinstate a cement tonnage series, or must Canada rely on rail carloadings and MSM dollars?

Also OPEN: the Summit/Quikrete and Roanoke/Titan DOE award status; the WCSC 5220 code against the current list; STCC 324 in the STB PUWS; the regional PPI ids for ready-mix; whether OEWS 327300 sits inside `oesm25in4.zip`; and the cross-border lane correlation.

**Next steps (DESIGN):**
1. Build `registries/sources.toml` straight from the CSV `source_id` values, carrying `verified`, `verification_method` and `sample_sha256`.
2. Write a weekly snapshotter: MSHA, ECHO and FRS weekly; USGS cement page daily, to detect new MIS files; StatCan WDS through `getChangedCubeList`. Store raw bytes, sha256, HTTP Last-Modified and the publisher's stated data period separately.
3. Run the full-file entity-resolution pass in §4.2 and publish `inventory_tierA_v0`, with confidence scores and an evidence array per site.
4. Register RL-CON-01, RL-CON-02 and RL-CON-03 forecasts from the next releases: the PPI on 2026-12-15, and the USGS September 2026 MIS whenever it posts.
5. Keep the private calibration layer separate from the redistributable twin: EC3, the ACA Plant Information Summary and ODbL-derived geometry stay out of the twin.

