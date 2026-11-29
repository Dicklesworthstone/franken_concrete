# R7 — Technical Methods, State of the Art, and Vendor/Software Landscape for FrankenConcrete

**Task:** R7 (planning research for FrankenConcrete, crate prefix `fconc-`) · **Access date for every web anchor:** 2026-11-28 · **Status:** research input to the design plan, not a spec. Scope is the cement and concrete chain. Aggregates belong to `franken_aggregates` and are only an upstream interface here.

**Label legend.**
- **FACT**: verified this pass against the cited source. That means either the page was fetched, or a search result quoted the primary source's own page (vendor press release, regulator page, ASTM catalog, statute).
- **FACT[U]**: cited but not verified this pass. This covers material seen only via a secondary source or search summary, a standard or paper behind a paywall, and textbook equations given with their canonical citation but not re-read from the original. Treat a FACT[U] coefficient as *to be verified before it is pinned as an oracle*.
- **DESIGN**: a proposal for FrankenConcrete (FC).
- **HYPOTHESIS**: a falsifiable claim; its test is named.
- **TARGET**: a performance or quality goal.
- **OPEN**: unresolved.

A number marked "(derived)" is arithmetic done in this pass from labelled inputs, and those inputs are named beside it.

**Anchors.** `DR:n` is line *n* of `/Users/jemanuel/projects/franken_concrete/deep-research-result-chatgpt.md` (272 lines, cutoff 2026-11-26). Full URLs are given in the text and in §7. "Snell 2024" is L. M. Snell, K. H. Obla and N. J. Carino, "Excessive Overdesign of Concrete Mixtures for Strength — Causes and Solutions", *Concrete International*, Nov 2024, pp. 49–53, read in full from https://nrmca.org/wp-content/uploads/CI4611Snell.pdf. "FRR-WP" is Fowlie, Reguant & Ryan, "Market-Based Emissions Regulation and Industry Dynamics", EI @ Haas WP 234R, revised April 2014, the pre-publication version of *JPE* 124(1):249–302 (2016). It was read in full from https://escholarship.org/content/qt8sr365bp/qt8sr365bp.pdf. "CSI-v3" is the WBCSD/CSI *Cement CO2 and Energy Protocol* v3.0 (May 2011), read in full from https://docs.wbcsd.org/2011/05/CSI-CO2-Protocol.pdf.

**How this pass was run, and its limits.** One agent covered all eighteen topic families. Web search worked throughout. Direct fetches failed for MIT DSpace (HTTP 429), the ASTM work-item pages, Technology Review, GlobeNewswire and abb.com (403 or timeout), so some facts rest on search excerpts of primary pages. ASTM, ACI, AASHTO and fib standards are paywalled. Their **equations are therefore mostly FACT[U]**: canonical forms with canonical citations, not re-read from the current edition. Regulatory text was verified against the source (eCFR via LII, EPA, CRS) and is mostly **FACT**, as are vendor ownership and key IO-paper parameters. Two parameter sources were read in full: FRR-WP for the structural-IO parameters and CSI-v3 for the defaults. Section 6 lists the verification backlog.

**Gym roles used throughout** (from the brief):

| Role code | Role | Meaning in FC |
|---|---|---|
| **T** | truth model | Sealed; generates the simulated world. Never shown to the agent. |
| **A** | agent-visible model | A tool the agent may call, such as a calculator, a simulator with *estimated* parameters, or a dataset. |
| **B** | baseline policy | A competent-operator rule. **BL-C1** = naive rule. **BL-C2** = competent operator: a written SOP plus the textbook calculation. **BL-S** = strongest practical baseline: the best published OR/ML method. |
| **O** | oracle / known answer | A published worked example or closed form with a known answer, used in unit and property tests. |

**Fidelity levels** (DESIGN; same ladder as the sibling projects):

| Level | Meaning | Typical use |
|---|---|---|
| L0 | Fixed coefficients, lookup tables, linear rules | Planning LP, long horizons, curriculum warm-up |
| L1 | Published empirical correlations with a few state variables (Bogue, Bond, Arrhenius maturity, Schindler–Folliard, erfc) | **Default in-loop truth and agent tools** |
| L2 | Reduced-order mechanistic models: zone heat/mass/chemistry kiln balance, Austin PBM mill, 1-D finite-difference thermal model, discrete-event dispatch | Hard mode, calibration, validation |
| L3 | Rigorous or third-party models: CFD, GEMS thermodynamics, 3-D microstructure (VCCTL/µic), commercial simulators | Offline only: generate or validate L1/L2 surrogates; never in the loop |

---

## 1. Executive summary — 20 decision-relevant findings

1. **DR:101 is right that the universal 90-minute rule is gone, but wrong about when it went.**
   - *Timeline.* The 1½-hour discharge limit was removed in **ASTM C94/C94M-21**. The purchaser now states the limit when ordering; if the purchaser does not, the producer sets one. The established limit must be stated on the delivery ticket (FACT, NRMCA newsletter item, https://www.naylornetwork.com/nrc-nwl/articles/print.asp?aid=672559). A universal 300-revolution default existed in earlier editions such as C94-09 and no longer applied as a fixed limit by C94-17/17a (FACT[U], ICC study guide).
   - *Current edition.* ASTM lists **C94/C94M-26d as Active, last updated 2026-10-22** (FACT, https://store.astm.org/c0094_c0094m-26d.html). What changed across 26a–26d was not verified. An ASTM work item proposes making ticket reporting of the revolution and time limits *optional* rather than mandatory (FACT[U], ASTM work-item listing seen via search).
   - *DESIGN.* `discharge_limit` (minutes and/or revolutions) is a **per-order contract attribute** with three possible sources (purchaser, producer, or none). It is not a global constant. The ticket schema carries it as an optional field.

2. **ABB–Alcemy is a memorandum of understanding (late April 2026), not a deployed product.**
   - *What the MoU describes.* Alcemy software reads process and quality data from ABB Knowledge Manager, runs ML quality models, and returns **setpoints to ABB Ability Expert Optimizer** in a closed loop. It covers cement and ready-mix.
   - *What it omits.* There are no performance figures, customers or launch dates (FACT, ABB news 135287 and World Cement 2026-04-29 via search).
   - *Reading of DR:223.* DR:223's "integration effort" wording is accurate. It should not be read as an available integration.

3. **Vendor claims for cement APC/AI cluster at about 2–5% fuel or heat, and none are independently audited.** The claims by vendor:
   - *ABB case studies.* Tokuyama: kiln thermal energy −3%. Nippon Steel Muroran: specific heat −2.2%, from a with/without evaluation. Bursa: −2–3% (FACT, vendor pages).
   - *Fuller PXP.* "Up to 2–5%" production gain and fuel cut (FACT, vendor brochure).
   - *Carbon Re at Heidelberg Mokra.* One-month-on/one-month-off test: fuel-cost index −4.1%, fuel CO2 −2% (4.5 kg/t clinker), heat −2.2%, C3S variance −33% (FACT[U], Cambridge Enterprise).
   - *Holcim "Plants of Tomorrow".* More than 2,100 deployments and more than CHF 80M annualised savings (FACT[U], Holcim page via search).

   *DESIGN.* Use these as wide priors on the agent's achievable improvement over BL-C2. Score kiln-advice agents with switchback (on/off) designs inside the sealed world, the same design Carbon Re used. Never use vendor percentages as truth.

4. **The FLSmidth cement software is now Fuller Technologies.** Pacific Avenue Capital Partners closed its purchase of FLSmidth Cement on 2025-10-31, and the business was renamed **Fuller Technologies** (FACT, GlobeNewswire / Fuller site via search). The current product names are:
   - **ECS/ProcessExpert (PXP) v9.1** for APC;
   - **QCX** (QCX/RoboLab, QCX/BlendExpert) for laboratory and raw-mix quality;
   - a 2026 partnership feeding **Imubit** soft sensors (free lime, Blaine) into PXP;
   - Lin & Associates' DELTUM adaptive controller, being folded into PXP.

   (All FACT, fuller-technologies.com via search.)

5. **Command Alkon, the dominant ready-mix system of record, is changing owner.** Francisco Partners agreed on **2026-08-04** to buy a majority stake from Thoma Bravo, with close expected in H2 2026 (FACT, Thoma Bravo release). **Heidelberg Materials keeps a significant minority stake** (FACT). Further facts:
   - *Scale and products.* Its technology is in more than 14,000 plants in more than 80 countries. Product names are Command Cloud, Batch AI and the agentic "Command Intelligence" (FACT, same release).
   - *Acquisitions.* Analytics start-up C60, announced 2026-11-04; Digital Fleet (2025); Marcotte Systems (2024) (FACT[U], Dealroom via search).

   *DESIGN implication.* Command Alkon is FC's first read-only connector target and also a likely competitor. Because a producer is part-owner, data-neutrality terms matter.

6. **Two open, licensed datasets for concrete ML exist and can serve as oracles.**
   - *UCI Concrete Compressive Strength* (Yeh 1998): 1,030 rows, 8 inputs plus strength, **CC BY 4.0**, DOI 10.24432/C5PK67 (FACT).
   - *Meta BOxCrete* (`facebookresearch/SustainableConcrete`): **MIT** licence (FACT, GitHub API). It uses Gaussian-process strength curves with multi-objective Bayesian optimisation and has 123 mixtures (69 mortar, 54 concrete) with 533 measurements at 1–28 days. Reported fit is **R² 0.94, RMSE 0.69 ksi** (FACT[U], arXiv 2603.21525 abstract via search). Partners are Amrize, UIUC, Mortenson and Quadrel (FACT, Meta Engineering 2026-03-30).
   - *Ozinga.* Ozinga appears only in a *separate* Meta research paper on generative-AI mix discovery for data centres (FACT[U], via search). Treat it as a different project.

7. **Process CO2 has a closed-form oracle, and the federal reporting regime is in flux.**
   - *The equation.* GHGRP Subpart H Eq. H-3 is EF_cli = (CaO − ncCaO)·0.785 + (MgO − ncMgO)·1.092 t CO2/t clinker. The default TOC is 0.2% of raw material (FACT, 40 CFR 98.83). CSI-v3 defaults: **525 kg CO2/t clinker**, raw meal : clinker **1.55**, TOC **0.2%** (FACT, CSI-v3 Table 3).
   - *Oracle.* 65% CaO and 2% MgO with no non-carbonate fraction gives **0.532 t/t** (derived).
   - *Status.* EPA proposed on 2025-09-16 to remove 46 of 47 GHGRP source categories, Subpart H among them. **It was not final** as of CRS R49348 (2026-09-11) (FACT). The reporting-year-2025 deadline moved to 2026-10-30 and then to **2027-03-10** by interim final rule (FACT, EPA pre-publication PDF via search).
   - *DESIGN.* Make federal GHG reporting a regime-switching object (proposed / final / litigated).

8. **The kiln truth model needs the codified air limits as hard constraints.**
   - *NESHAP LLL, existing / new kilns:* PM 0.07 / 0.02 lb/t clinker; Hg **55 / 21 lb per million t clinker**; THC 24 ppmvd; HCl 3 ppmvd; D/F 0.2 ng TEQ/dscm (FACT, 40 CFR 63.1343).
   - *NSPS Subpart F, kilns started after 2008-06-16:* NOx 1.50 lb/t clinker and SO2 0.4 lb/t clinker, both 30-operating-day rolling averages; PM 0.02 lb/t (FACT, 40 CFR 60.62).

   These limits interact with the choice of alternative fuel and raw material (AFR), with CKD bleed, and with the volatile cycle.

9. **The concrete acceptance and overdesign mathematics is exact, and it puts a price on variability.**
   - *Acceptance (ACI 318-19 §26.12.3.1).* Every average of three consecutive tests must be ≥ f′c. No single test may fall below f′c by more than **500 psi when f′c ≤ 5,000 psi**, or by more than **0.10 f′c when f′c > 5,000 psi** (FACT, ACI FAQ 13).
   - *Required average strength (ACI SPEC-301-20 Table 4.2.3.3(a)).* f′cr = max(f′c + 1.34ks, f′c + 2.33ks − 500), or 0.90f′c + 2.33ks when f′c > 5,000 psi (FACT, Snell 2024).
   - *Worked example.* f′c = 4,000 psi and s = 412 psi give **f′cr = 4,550 psi** (FACT, Snell 2024). Snell also states that **every 100 psi of average strength adds about 2% embodied carbon** (FACT, Snell 2024, citing the NRMCA industry LCA).
   - *What variability costs* (derived). Cutting s by 100 psi lowers f′cr by 134 psi when the 1.34 branch governs, or by 233 psi when the 2.33 branch governs. That is ≈2.7–4.7% embodied carbon and the corresponding cement cost.

10. **Mass-concrete limits: use 70 °C internally.**
    - ACI SPEC-301-20 sets **maximum 160 °F (70 °C)** and **maximum centre-to-surface difference 35 °F (19 °C)** (FACT, ACI FAQ 12).
    - The brief's 158 °F is the exact conversion of 70 °C. ACI prints the rounded 160 °F, and the limit exists to prevent delayed ettringite formation (DEF) (FACT, ACI FAQ 889).
    - *DESIGN.* Store limits in °C, as 70.0 and 19.0. Specifications may replace the fixed 35 °F with a performance-based ΔT limit (FACT[U]).

11. **The dispatch truth model must enforce the federal hours-of-service exceptions, verified against the current CFR text.**
    - §395.1(e)(1) short-haul: **150 air-miles, return and release within 14 consecutive hours**, 10 h off-duty, and 6-month time records in place of logs (FACT).
    - §395.1(t): a ready-mixed concrete delivery driver may count **≥30 min of waiting with the vehicle at a job site or terminal** toward the 30-minute break (FACT).
    - §395.1(m): drivers of construction materials may restart with **24 consecutive hours off duty** (FACT).
    - *State weights.* Texas's annual RMCT permit allows +10% over the axle limits up to **69,000 lb gross** (FACT[U], TxDMV via search). Statute text conflicts across sources (OPEN).

12. **Published structural-IO estimates give the competitor and demand models calibration targets.** All from FRR-WP (FACT), in year-2000 dollars where stated:
    - demand elasticity **−2.03** (range −0.9 to −2.0 across specifications);
    - import-supply elasticity **2.47** (SE 1.64);
    - baseline marginal cost **$47/t** against an average price of $75/t, a 37% gross margin;
    - the capacity-cost threshold binds at **87%** of capacity;
    - capacity investment **$171/t**; entry fixed cost mean **$75.0M** (SD $27.9M);
    - "75 percent of domestically produced cement is shipped less than 110 miles".

    From other papers:
    - Miller & Osborne (2014): transport costs of **≈$0.46 per tonne-mile** rationalise the data, and banning price discrimination would add **$30M a year** in consumer surplus (FACT, RePEc abstract).
    - Ryan (2012): the 1990 Clean Air Act Amendments raised sunk entry costs, costing **$810M–$3.2B** in product-market surplus (FACT, Econometric Society abstract).

13. **Pricing agents need an antitrust firewall built into the gym.**
    - *History.* Basing-point pricing in cement was condemned in *FTC v. Cement Institute*, 333 U.S. 683 (1948) (FACT[U]).
    - *Algorithmic pricing, 2024–26.* DOJ's RealPage consent judgment was approved (Law360 report of 2026-05-19, FACT[U]); the Greystar and LivCor judgments were entered (FACT[U]). The Ninth Circuit **affirmed dismissal in *Gibson v. Cendyn*** (2025-08-15): competitors independently using the same software is not enough without an agreement or pooled confidential data (FACT, Baker McKenzie alert). DOJ argues for broader liability (FACT).
    - *DESIGN.* Multi-firm worlds forbid shared non-public competitor data and shared pricing models across rival agents. They run a collusion-signature detector as a scored penalty.

14. **DR:149 is out of date on DOE cement demonstrations.**
    - *Terminated on 2025-05-30:* Brimstone (up to $189M), Sublime ($87M), National Cement / Lebec ($500M) and Heidelberg / Mitchell ($500M) (FACT, Trellis). Sublime paused Holyoke and cut 10% of staff in Dec 2025 (FACT[U]).
    - *Not terminated but unresolved:* Roanoke Cement ($61.7M) and Summit ($215.6M) (FACT, Trellis).
    - *What is operating.* Heidelberg's **Brevik CCS (Norway) has run since June 2025**, designed for about 400 kt CO2/yr, roughly 50% of the plant's emissions (FACT[U], S&P/Heidelberg via search).
    - *45Q.* The credit survived the One Big Beautiful Bill Act (signed 2025-07-04): $85/t for point-source storage and $180/t for DAC (FACT[U], Global CCS Institute); construction must begin before 2033 (FACT[U], Kirkland).

15. **Cement and concrete EPD rules turned over in 2025–26.**
    - *Concrete.* NRMCA's concrete PCR is now **NSF 1112-26 "Concrete, Version 3"** (revision period Oct 2023–May 2025). As v2.3 EPDs expire, v3 EPDs are needed (FACT[U], NSF PDF and trade press via search).
    - *Cement.* The NA cement PCR is **Smart EPD 1000-010 v4.0 (2025-07-02)**. Industry-average cement EPDs are extended to July 2027 (FACT[U], PCA via search).
    - *DESIGN.* An EPD is a versioned document: (PCR, version, LCA database, verifier, validity). Comparisons across PCR versions are refused.

16. **Bogue is a biased estimator, so the truth model must carry mineralogy.**
    - Stutzman (2014) reports 1σ uncertainty of **≈9.6% for alite and belite** due largely to imprecision in the Bogue constants (FACT[U], NIST abstract via search).
    - A later comparison found Bogue alite **7.4% lower** and belite **5.3% higher** than measured on average (FACT[U], secondary review).
    - *DESIGN.* The truth model holds phase fractions. The agent sees XRF oxides plus Bogue, and optionally a noisy XRD/Rietveld reading.

17. **The kiln needs a reduced-order heat/mass/chemistry balance, not CFD.**
    - *Benchmarks.* The best precalciner kilns run at ≈**3.3 GJ/t clinker** (FACT[U], CEMBUREAU). Wet kilns run at ≈6.0 GJ/t (FACT[U], NRCan benchmark). The world average is ≈3.9 GJ/t, ranging 2.9–6.6 (FACT[U], secondary).
    - *Why not CFD.* Planning, fuel and AFR decisions turn on zone balances (preheater/calciner/kiln/cooler), calcination degree, volatile cycles and cooler recuperation. CFD matters only for burner design (DESIGN).

18. **The ready-mix dispatch literature is mature, and public benchmark data exist.**
    - *Canonical papers:* Naso et al. 2007 (EJOR), Asbach, Dorndorf & Pesch 2009 (EJOR 193(3):820–835), Schmid et al. 2009 (*Transp. Sci.* 43(1):70–85) and Kinable, Wauters & Vanden Berghe 2014 (*C&OR* 48:53–68, publicly released instances) (FACT).
    - *Real data:* Tzanetos & Blondin (2023), 263 real daily Quebec instances, **CC BY 4.0** (FACT, Mendeley DOI 10.17632/b78bc94d95.1).
    - *DR arithmetic check.* Recomputing DR:81's second fleet case gives **45.7 trucks, not "roughly 48"** (derived: 1,200/7 × 2.4/9). The first case, 25.9 ≈ 26, reproduces.

19. **Hydration and durability tools are mostly free but not open, so FC reimplements from equations.**
    - *Free, compatible:* CEMDATA18, free to download, is compatible with the free GEM-Selektor (FACT[U], Lothenbach et al. 2019 via search).
    - *Open source:* **VCCTL is now on GitHub under an MIT-style licence** (`jwbullard/VCCTL`, © 2020– J. W. Bullard) (FACT, GitHub).
    - *Free but proprietary:* TxDOT **ConcreteWorks** is a free Windows application with a EULA (FACT[U]). **Life-365** is now an online application under consortium copyright, with licence terms OPEN (FACT, life-365.org).
    - *DESIGN.* FC truth and agent tools are reimplemented in Rust from published equations: Schindler–Folliard, Arrhenius maturity, erfc chloride ingress. The external tools serve only as offline L3 cross-checks.

20. **Read-only overlay vs control integration.**
    - *Read-only connections* cover historians (AVEVA PI), LIMS and QCX, tickets (Command Alkon), telematics and ERP. Over them an overlay can do reconciliation, soft-sensing, quality prediction, dispatch *advice* and pricing analytics (DR:217–227).
    - *Control integration.* Writing setpoints needs the APC layer (ABB EO, Fuller PXP, Siemens CEMAT V9.0) with DCS safeguards (DR:219).
    - *Data standards:* ISA-95/IEC 62264 (FACT[U]); OPC UA/IEC 62541 (FACT[U]); MQTT **ISO/IEC 20922** (FACT); Sparkplug 3.0 = **ISO/IEC 20237:2023** (FACT).
    - *DESIGN.* The FC gym exposes *advice* actions. Simulated "autopilot" actions sit behind an explicit integration gate, so the sim never implies a real write path.

---

## 2. Baseline naming, observation models and scoring conventions (DESIGN)

- **Baselines** follow the sibling convention.
  - **BL-C1** is a naive rule, such as a fixed raw-mix recipe, first-come-first-served (FCFS) dispatch, or a fixed overdesign of 1,200 psi.
  - **BL-C2** is a competent operator: a written SOP plus the textbook calculation. Examples are LSF/SM/AM control from cross-belt analyser readings, ACI 301 f′cr with plant s, priority dispatch with spacing rules, and preventive maintenance at the OEM interval.
  - **BL-S** is the strongest practical baseline: the best published OR/ML method for the decision, such as MPC on an identified model, CP/MIP with logic-based Benders decomposition (LBBD), GP-based Bayesian optimisation, or condition-based maintenance with a Weibull/proportional-hazards model.
  - An agent's score is reported relative to BL-C2 and BL-S on the *same sealed seeds*.
- **Observation models are first-class.** Each L1 truth quantity reaches the agent through a named observation model with published bias and noise. The models are:
  - XRF oxide precision;
  - PGNAA cross-belt bias;
  - Bogue phase bias (§3.a);
  - C109 mortar-cube scatter;
  - ASTM C39 within-test CV;
  - slump-test repeatability;
  - GPS ping cadence;
  - CMMS free-text failure coding.
- **Units.** Internal SI throughout. US customary appears only at the boundary (tickets, specs). Every correlation carries its native units in a typed signature, a lesson taken from the refining R6 report (DESIGN).

---

## 3. Methods by family

Each subsection has the same parts:
- canonical model and equations with source;
- validity domain and data needed;
- known answers;
- open-source implementations and licence;
- maturity;
- gym roles;
- decision-relevant fidelity.

### 3.a Raw mix and kiln chemistry

#### 3.a.1 Moduli, Bogue, mineralogy, burnability, free lime

**Canonical equations** (FACT[U]; Taylor, *Cement Chemistry*, 2nd ed., 1997; Lea's *Chemistry of Cement and Concrete*; ASTM C150 Annex A1 for Bogue). All oxide values are mass % of clinker.

- **Lime saturation factor.** LSF = 100·CaO / (2.8·SiO2 + 1.18·Al2O3 + 0.65·Fe2O3). Some standards use 1.2 for Al2O3 and apply an SO3 correction to CaO.
- **Silica modulus.** SM = SiO2 / (Al2O3 + Fe2O3).
- **Alumina modulus.** AM = Al2O3 / Fe2O3.
- **Typical control ranges (FACT[U]):** LSF 92–98, SM 2.2–2.8, AM 1.2–1.8. Higher LSF and SM make the mix harder to burn. AM controls the amount and viscosity of the liquid phase.
- **Bogue, when A/F ≥ 0.64 (ASTM C150):**
  - C3S = 4.071·CaO − 7.600·SiO2 − 6.718·Al2O3 − 1.430·Fe2O3 − 2.852·SO3
  - C2S = 2.867·SiO2 − 0.7544·C3S
  - C3A = 2.650·Al2O3 − 1.692·Fe2O3
  - C4AF = 3.043·Fe2O3
- **Bogue, when A/F < 0.64:**
  - C3S = 4.071·CaO − 7.600·SiO2 − 4.479·Al2O3 − 2.859·Fe2O3 − 2.852·SO3
  - ss(C4AF + C2F) = 2.100·Al2O3 + 1.702·Fe2O3
  - C3A = 0
  - Clinker calculations subtract free CaO from CaO.
- **Burnability.** Fundal (1979, *World Cement* 10(6)) gives free lime after 30 min at 1,400 °C:
  CaO_f,1400 ≈ 0.33·(LSF − 95) + 1.8·(SM − 2) + 0.93·Q₊₄₅ + 0.56·C₊₁₂₅,
  where Q₊₄₅ is the % quartz coarser than 45 µm and C₊₁₂₅ is the % calcite coarser than 125 µm (FACT[U]; verify the coefficients before pinning). Simpler indices are the burnability index BI = C3S/(C3A + C4AF) and the burnability factor BF = LSF + 10·SM − 3·(MgO + alkalis) (FACT[U]).
- **Free-lime prediction in practice.**
  - The plant measures free lime hourly or every two hours by titration or XRD.
  - APC vendors infer it in between with soft sensors driven by burning-zone temperature proxies: kiln drive torque or amps, NOx, secondary-air temperature, and pyrometer readings. Fuller and Imubit market an AI free-lime soft sensor (FACT, fuller-technologies.com via search).
  - Free-lime standard deviation is the usual APC KPI. One ABB/Holcim Italy reference claims free-lime deviation −25% with clinker +8% (FACT[U], ABB reference title via search).

**Bogue error vs XRD/Rietveld.**
- Stutzman (2014, *Cem. Concr. Res.*) attributes 1σ of ≈9.6% (alite, belite), 2.2% (aluminate) and 1.4% (ferrite) to the Bogue formulation, mostly through imprecision in the Bogue constants (FACT[U], NIST abstract via search).
- A cross-calibration over more than 194 cements maps the C150 Bogue limits onto XRD bounds (FACT[U], NIST TN 2010 via search).
- One review finds Bogue alite 7.4% low and belite 5.3% high on average, because Bogue ignores the Al and Fe substituted into the silicates (FACT[U]).
- XRD reference materials are NIST SRM 2686b (clinker) (FACT[U], NIST SP 260-204) and the ASTM C1365 XRD method (FACT[U]).

**Known answers (O).**
- The Bogue and moduli arithmetic on a fixed oxide vector, recomputed this pass (derived; equations FACT[U]):
  - Input: CaO 64.0, SiO2 21.0, Al2O3 5.5, Fe2O3 3.0, SO3 2.5.
  - Bogue: C3S 52.57, C2S 20.54, C3A 9.50, C4AF 9.13.
  - Moduli: LSF 95.18, SM 2.471, AM 1.833.
- NIST SRM clinkers with certified phase abundances; NISTIR 4785 gives alite 58.47–73.39% across three reference clinkers (FACT[U]). These are true phase oracles for an XRD observation model.

**Open-source implementations.**
- No maintained OSS Bogue/LSF library of note was found (OPEN). The formulas are trivial, so FC implements them.
- For Rietveld analysis, GSAS-II (Argonne; open source, licence not re-checked: FACT[U]) and Profex/BGMN (freeware; FACT[U]) are L3 tools.

**Maturity and roles.**
- Moduli and Bogue are universal (T, A, O).
- Fundal-type burnability is a mature empirical method, so it can be B or A.
- Free-lime soft sensors are commercial (A at L1; T must instead produce free lime from the zone model).

**Decision-relevant fidelity (DESIGN).**
- *Truth (L1/L2).* Raw-mix oxides go to the kiln-feed blend, then into the zone model (temperature/time history), then to phase assemblage and free lime. Phases come from Bogue-with-substitution (Taylor's modified Bogue), with a burnability-dependent free-lime residual.
- *Agent-visible.* XRF oxides, Bogue phases, hourly free lime with lab noise, and optional PGNAA readings.
- *Baseline BL-C2.* PI control of LSF/SM/AM targets on the blend proportions, using cross-belt analyser feedback plus a raw-mill outlet XRF trim.

#### 3.a.2 Volatile cycles: alkali, sulfur, chloride, bypass

**Canonical model** (FACT[U]; structure from Taylor 1997 ch. 3 and standard kiln process-engineering texts). Each volatile element e has:
- an input I_e from raw meal and fuels (kg/t clinker);
- an evaporation factor ε_e in the burning zone (the fraction volatilised from the material reaching it);
- a capture or condensation factor ψ_e in the preheater (the fraction of volatilised mass that recondenses on meal and returns).

At steady state, with a bypass that extracts a fraction b of kiln gas before the preheater:

  K_e = I_e / [1 − ψ_e·ε_e·(1 − b)]   (mass of e entering the burning zone per t clinker)
  Clinker output = (1 − ε_e)·K_e;  bypass dust ≈ b·ε_e·K_e;  stack ≈ (1 − ψ_e)·ε_e·(1 − b)·K_e

The **internal circulation factor** K_e/I_e explodes as ψε → 1, which is why **chloride** (ε ≈ 0.99, ψ ≈ 0.99) needs a bypass even at small inputs. Typical practitioner values:

| Element | Evaporation factor ε (FACT[U]) | Main lever |
|---|---|---|
| Cl | ≈0.99 | Bypass is the only real outlet |
| K2O | ≈0.4–0.8 | Balance against SO3 |
| Na2O | ≈0.25–0.5 | Balance against SO3 |
| SO3 | ≈0.35–0.8, rising with reducing conditions and hot spots | Burner O2 and flame shape |

Treat all these ε values as calibration parameters, not constants.
- **Sulfur/alkali molar balance (FACT[U]).** SAR = SO3 / (1.292·Na2O + 0.85·K2O), by mass, often corrected for Cl. A target of about 0.8–1.2 minimises free SO3 or free alkali volatility and build-ups.
- **Practitioner limits (FACT[U]).** Hot-meal SO3 and Cl limits are set per plant for build-up and ring control. Bypass rates of a few % of kiln gas are typical when chloride-rich alternative fuels are used.
- **DR anchor.** DR:91 notes that cheap AF can be uneconomic once chlorine and sulfur limits and extra bypass dust are counted.

**Data needed.** Element inputs per stream (raw-material XRF; fuel ultimate analysis for S and Cl); hot-meal analyses; bypass dust analyses; build-up and ring events.

**Known answers (O).** The closed-form steady state above, by mass balance: closure of I = clinker + bypass + stack to 1e-12 is a property test (DESIGN). Published plant ε/ψ calibrations: OPEN; none were retrieved this pass.

**OSS.** None found (OPEN). **Maturity.** The structure is textbook; parameters are plant-specific. **Roles:** T (L1/L2 truth with per-plant ε, ψ), A (an agent tool with estimated ε, ψ), B (BL-C2 AFR blending rule that keeps SAR in band and caps Cl input per t clinker).

**Decision-relevant fidelity.** For AFR blending and bypass decisions, steady-state cycles plus a first-order lag (time constant of hours to days, HYPOTHESIS, fit to hot-meal series) are enough. Build-up and ring formation enters as a hazard rate that rises with hot-meal SO3 and Cl (DESIGN; a HYPOTHESIS to calibrate in shadow mode).

#### 3.a.3 Kiln heat balance, calcination kinetics, cooler efficiency

**Specific heat consumption by kiln type**

| Kiln system | GJ/t clinker | Label |
|---|---|---|
| Wet process | ≈6.0 (NRCan benchmark); "up to 85% more than PH-PC" (CEMBUREAU) | FACT[U] |
| Long dry | ≈4–5 | FACT[U] |
| 4-stage suspension preheater | ≈3.3–3.9 | FACT[U] |
| 5–6 stage preheater + precalciner | ≈2.9–3.3; best practice ≈3.3 (CEMBUREAU) | FACT[U] |
| World average | ≈3.9 (range 2.9–6.6) | FACT[U] |
| Canada, 15 plants (older benchmark) | avg 4.69 (range 3.68–6.87) | FACT[U], NRCan BenchmCement |

Sources: CEMBUREAU low-carbon roadmap page, https://lowcarboneconomy.cembureau.eu/?p=805; NRCan, https://prod-natural-resources.azure.cloud.nrcan-rncan.gc.ca/sites/nrcan/files/oee/pdf/publications/industrial/BenchmCement_e.pdf (both via search).

**Heat balance structure** (FACT[U]; standard plant heat-balance practice such as the VDZ/ECRA methods).
- Q_fuel = Q_theoretical clinker formation + Q_moisture evaporation + Q_exhaust gas + Q_clinker discharge + Q_cooler exhaust + Q_shell radiation/convection + Q_bypass + Q_CKD.
- The theoretical heat of clinker formation is ≈1.7–1.8 GJ/t clinker (FACT[U]).
- The calcination enthalpy CaCO3 → CaO + CO2 is ΔH ≈ +178 kJ/mol, about 1.78 GJ/t CaCO3 (FACT[U], standard thermochemistry).
- A precalciner typically reaches 90–95% calcination before the kiln inlet (FACT[U]).

**Calcination kinetics** (FACT[U]). Shrinking-core or nucleation models with an Arrhenius rate k = A·exp(−E/RT). Reported E values for limestone vary widely, roughly 150–200+ kJ/mol depending on CO2 partial pressure and particle size. Rates are suppressed as p_CO2 approaches equilibrium. That matters for oxyfuel and Leilac-type calciners.

**Cooler** (FACT[U]). Recuperation efficiency is η_cooler = (heat returned as secondary + tertiary air) / (heat in clinker leaving the kiln). Older grate coolers run about 60–70% and modern reciprocating or cross-bar coolers about 70–80%. Cooler losses together with exhaust-gas losses are the largest controllable heat loss.

**US benchmarking tool.** EPA ENERGY STAR Cement Plant Energy Performance Indicator (EPI), a regression-based plant energy benchmark (FACT[U]; Boyd et al.). Current version and availability: OPEN.

**Known answers (O).**
- Heat-balance closure on a published plant audit (OPEN; FC needs one public audit to pin).
- Equilibrium calcination temperature at p_CO2 = 1 atm ≈ 894 °C (FACT[U], standard CaCO3 equilibrium) as a thermodynamic property test.

**OSS.** Cantera (BSD) or a hand-rolled NASA-polynomial enthalpy table for gas-phase enthalpies (FACT[U] licence). No open reduced-order kiln model of note was found (OPEN). Academic 1-D rotary-kiln models exist, e.g. Mujumdar & Ranade (FACT[U]).

**Roles.** T at L2 (zone model), A at L1 (heat-balance calculator with estimated losses), O (closure and equilibrium tests).

**Decision-relevant fidelity (DESIGN).**
- *Planning and fuel decisions.* A reduced-order **four-zone model** (preheater, calciner, kiln, cooler) with energy and mass balances, calcination degree, a burning-zone temperature proxy, and volatile cycles is sufficient.
- *Throughput.* Fan, ID-draft and cooler limits set it.
- *Dynamics.* First-order or second-order-plus-dead-time (SOPDT) responses on minute-to-hour scales for APC-style advice.
- *CFD.* Not needed for any gym decision family.

#### 3.a.4 Process CO2 and fuel CO2

**Equations.**
- **GHGRP Subpart H** (FACT, 40 CFR 98.83 via LII):
  - Eq. H-3: EF_cli = (Cli_CaO − Cli_ncCaO)·**0.785** + (Cli_MgO − Cli_ncMgO)·**1.092**.
  - Eq. H-4: CKD factor with the same coefficients.
  - TOC default **0.2%** of raw-material mass.
  - Kilns in §98.83(a), or electing (c), must use a CO2 CEMS under the subpart C Tier 4 methodology.
  - For kilns with CEMS, combined process and combustion CO2 is measured at the stack (FACT[U] for the reporting split).
- **CSI/GCCA Cement CO2 and Energy Protocol v3** (FACT, CSI-v3 Table 3):
  - Clinker-based EF default **525 kg CO2/t clinker**, or calculated from clinker CaO + MgO by method B2.
  - Dust leaving the kiln is counted with its calcination degree d.
  - TOC default **0.2%**; raw meal : clinker default **1.55**.
  - CKD calcination degree d = 1 − [f_CO2,CKD·(1 − f_CO2,RM)] / [(1 − f_CO2,CKD)·f_CO2,RM] (FACT, CSI-v3 Eq. 2).
  - The default d = 0 for dry-process kilns with low CKD calcination (FACT).
  - CSI-v3 is the latest hosted edition found this pass; whether GCCA has issued a newer version is OPEN.
- **IPCC 2006 Tier 1:** 0.52 t CO2/t clinker at 65% CaO (FACT[U]).
- **Fuel CO2:** Σ_f m_f·NCV_f·EF_f. Biogenic CO2 from biomass alternative fuels is reported separately, not as a scope-1 fossil emission, under CSI/GCCA (FACT, CSI-v3 preface mentions mixed-fuel biomass handling; detailed rules FACT[U]). GHGRP Table C-1 default factors (FACT[U]):
  - bituminous coal ≈93.3 kg CO2/mmBtu;
  - petroleum coke ≈102.4 kg CO2/mmBtu;
  - natural gas ≈53.06 kg CO2/mmBtu.

**Known answers (O)** (derived; equations FACT).
- 65.0% CaO, 2.0% MgO, nc = 0 → 0.5321 t CO2/t clinker.
- 65.0% CaO with 0.5% non-carbonate CaO, 1.5% MgO → 0.5227 t/t.
- Both bracket CSI's 525 default and IPCC's 0.52.
- Fuel: 3.4 GJ/t clinker × 95 kg CO2/GJ (an all-coal assumption, FACT[U] EF) ≈ 0.32 t CO2/t clinker (derived).

**GHGRP vs CSI** (HYPOTHESIS; test by computing both on synthetic plants across CaO/MgO/CKD/TOC ranges). For dry kilns with little CKD the two methods differ by less than about 2%. Differences grow with high-calcination CKD wasting and organic-rich shale. **Regulatory status** (FACT): proposed removal not final; RY2025 deadline 2027-03-10; RY2026 deadline 2027-03-31 (FACT[U], B&D law-firm note via search).

**OSS.** None needed: the computation is closed-form.
**Maturity.** Regulatory-grade.
**Roles.** T, A, O. B for carbon reporting is BL-C2 = the CSI B2 method.

**Decision-relevant fidelity.** Truth computes CO2 from the zone model's actual decarbonation and fuel burn. The agent reports by Subpart H, and the gym scores reporting error against truth. This separates *emitting less* from *reporting correctly* (DESIGN).

#### 3.a.5 Emissions control: NOx/SNCR, SO2, Hg (CKD bleed, activated carbon)

| Pollutant | Mechanism | Control and model (FACT[U] unless noted) | Binding limit (FACT) |
|---|---|---|---|
| NOx | Thermal NOx in the burning zone; fuel NOx in the calciner | Staged combustion, low-NOx calciner, **SNCR** (NH3/urea; normalised stoichiometric ratio ~1–1.5; typical reductions ~30–60%; ammonia slip trade-off). SCR rare in US cement. L1 model: NOx = f(BZ temp proxy, O2, staging) × (1 − η_SNCR(NSR, T-window)) | NSPS F (post-2008 kilns): 1.50 lb/t clinker, 30-day rolling |
| SO2 | Oxidation of pyritic or organic sulfur in raw materials in the upper preheater | Raw-material selection; lime or hydrated-lime injection; wet or dry scrubbers. L1: SO2 = S_pyritic,in × (1 − absorption in preheater/raw mill) | NSPS F: 0.4 lb/t clinker or 90% reduction |
| Hg | Volatilised from raw materials and fuels; cycles between raw mill, baghouse and preheater | **CKD bleed or shuttling** (waste dust while the raw mill is off); **activated carbon injection** with a polishing baghouse; wet scrubber co-benefit. L1: monthly Hg mass balance, Hg_stack = Hg_in − Hg_CKD,wasted − Hg_ACI | NESHAP LLL: 55 (existing) / 21 (new) lb/MMt clinker |
| THC, organic HAP | Organics in raw materials (TOC) | Raw-material selection; RTO/thermal oxidiser | LLL: 24 ppmvd THC (or 12 ppmvd organic HAP) |
| HCl | Cl in feed and fuels | Captured by alkaline meal; scrubbers | LLL: 3 ppmvd (major sources) |
| PM, D/F | Dust; de novo synthesis at 200–400 °C | Baghouses; quench below 400 °F | LLL: PM 0.07/0.02 lb/t; D/F 0.2 ng/dscm (0.40 if inlet ≤400 °F) |

**Roles and fidelity (DESIGN).**
- *Truth.* Each pollutant is a mass balance with control efficiency curves. Rolling-average compliance accounting (30-day NOx/SO2, Hg per MMt) is the binding constraint.
- *Agent.* Sees CEMS readings with drift and calibration events.
- *BL-C2.* Rule-based SNCR dosing to a NOx setpoint, plus CKD wasting whenever the Hg rolling average exceeds 80% of the limit.
- *Oracle.* A synthetic month whose rolling-average arithmetic is hand-checkable.
- *DR anchor.* DR:131 notes that the NESHAP remains codified despite 2025 reconsideration announcements. FC treats LLL as in force unless a regime flag changes.

### 3.b Advanced process control and AI in cement

**Canonical methods** (FACT[U] as general practice):
- Expert or rule systems (fuzzy logic; the classic Linkman/ECS heritage).
- **MPC** on identified FOPDT/SOPDT or state-space models (kiln feed, fuel, ID fan, cooler grate speed; mill feed, separator speed, water spray).
- **Soft sensors** for free lime, Blaine and residue, from regressions, neural nets or gradient boosting.
- **Raw-mix control** by least-squares or QP blending against analyser readings.
- **RL/AI co-pilots** layered over APC.
- In every case the DCS keeps interlocks and the APC writes setpoints, not actuator commands (DR:219).

**Vendor landscape and claims**

| Vendor / programme | Product (current naming) | Ownership / status | Public claims (label) | Evidence quality |
|---|---|---|---|---|
| ABB | **ABB Ability Expert Optimizer** (kiln, mills, raw mix, AF); ABB Ability Knowledge Manager (data); 800xA DCS | ABB (FACT) | Tokuyama kiln thermal energy −3%, manual operations −70%; Nippon Steel Muroran SHC −2.2% from a with/without evaluation; Bursa −2–3%; Holcim Italy clinker +8%, free-lime SD −25% (FACT, ABB pages via search) | Vendor case studies; one with/without comparison; no third-party audit |
| ABB × Alcemy | Closed loop: Knowledge Manager → Alcemy ML → EO setpoints | **MoU, late April 2026**; exploring a joint value proposition (FACT) | None stated (FACT) | Announcement only |
| Fuller Technologies (ex-FLSmidth Cement) | **ECS/ProcessExpert (PXP) v9.1**; QCX v9.1 (RoboLab, BlendExpert, AutoSampling); Imubit soft sensors; DELTUM adaptive control | Pacific Avenue Capital, closed 2025-10-31 (FACT) | "Up to 2–5%" production and fuel; one brochure says 4–7% production; a GCC Chihuahua case after a competitor's APC failed (FACT, vendor) | Vendor; mixed brochure figures |
| Siemens | **CEMAT V9.0 (SP1)** on SIMATIC PCS 7 ("MinAS/Cemat") | Siemens; V9.0 is the latest found (FACT[U], Siemens pages via search) | SPC features, interlock modules (FACT[U]) | DCS layer rather than APC; no savings claims retrieved |
| Schneider / AVEVA | AVEVA PI System (historian, ex-OSIsoft); AVEVA APC and analytics | Schneider owns AVEVA fully (FACT[U]) | — | Historian is the de facto data layer |
| Rockwell; Honeywell; AspenTech (Emerson) | PlantPAx; Experion/Profit Suite; DMC3 APC | Vendors (FACT[U]); AspenTech fully owned by Emerson (FACT[U]) | — | Generic process APC, used in cement |
| Petuum | Industrial AI Autopilot (kiln, cooler, mills) | Cemex global deal 2019; later "stable and predictable operation" at several Cemex plants (FACT[U], Global Cement via search). **Current cement activity OPEN** | — | Old, vendor-sourced |
| Carbon Re | Delta Zero (AI kiln co-pilot on top of ABB EO) | Cambridge/UCL spin-out; £4.2M seed 2022 (FACT[U]); a 2026 Series A amount conflicts across aggregators (OPEN) | Mokra: fuel-cost index −4.1%, fuel CO2 −4.5 kg/t (−2%), heat −2.2%, C3S variance −33% in a one-month-on/off test; "average $1.50/t clinker" (FACT[U]) | Best-designed public test found (on/off), but vendor-reported |
| Alcemy | Cement and concrete quality prediction and control | Berlin; Series A about €10M (2024) (FACT[U]); MoU with ABB 2026 (FACT); "Foundation Partnership" programme from autumn 2026 (FACT[U]); footprint claims of 45 cement and 160 concrete plants, or one third of German cement plants (FACT[U], conflicting profiles) | Quality prediction during production (FACT[U]) | Vendor; no independent numbers |
| Fero Labs; Basetwo | Explainable ML (Fero); process-AI platform (Basetwo) | **Cement-specific deployments not found this pass (OPEN)** | — | — |
| Imubit | Closed-loop AI optimisation; soft sensors via Fuller | Partner of Fuller, 2026 (FACT) | — | — |
| Holcim / Amrize "Plants of Tomorrow" | Industry 4.0 rollout since 2019; Swiss "cement plant digital twin" with Hybird | Holcim (FACT[U]) | More than 2,100 deployments, more than CHF 80M annualised savings (FACT[U]); an earlier figure of more than 1,600 applications at 140 sites, CHF 70M, more than 400 kt CO2 (FACT[U], CemNet) | Company-reported; mixes many use-cases |
| Heidelberg Materials digital | Carbon Re + ABB at Mokra; minority owner of Command Alkon | (FACT) | As Carbon Re above | — |

**Claims vs independent evidence (assessment).** No peer-reviewed, third-party, randomised or switchback evaluation of commercial cement APC/AI savings was found this pass (OPEN). The strongest designs are:
- Carbon Re's alternating months;
- ABB Muroran's with/without evaluation.

All headline figures sit in a **2–5%** band for heat or fuel and **5–8%** for throughput. That band is plausible: removing variance lets the plant move setpoints closer to constraints. The confounders are AF mix changes, raw-material shifts, seasonal effects and the Hawthorne effect.

**Gym roles and fidelity (DESIGN).**
- *Truth.* L2 zone kiln with stochastic disturbances (feed chemistry, fuel calorific value, coating fall).
- *Agent-visible.* An identified MPC model with mismatch.
- *BL-C2.* PID plus operator rules.
- *BL-S.* MPC on a correctly identified model plus a soft sensor.
- *Scoring.* Switchback trials over matched seeds; KPIs are GJ/t, free-lime SD, tph and minutes of upset (DR:221).
- **TARGET:** an FC agent's claimed improvement must have a 95% interval that excludes zero under switchback scoring across ≥30 seeds.

### 3.c Grinding

**Bond's law** (FACT[U]; Bond 1961).
- W = 10·W_i·(1/√P80 − 1/√F80), with W in kWh/short ton when W_i is in kWh/st, and P80/F80 in µm.
- For P80 < 75 µm, multiply by Rowland's fineness factor EF5 = (P80 + 10.3)/(1.145·P80) (FACT[U]).
- Typical clinker W_i is about 13–14 kWh/st (FACT[U]).
- **Known answer** (derived): W_i = 13, F80 = 10,000 µm, P80 = 30 µm gives W = 22.43 kWh/st; EF5 = 1.173; W·EF5 = 26.3 kWh/st. That is below observed ball-mill cement power, because separator, mill-system and fineness effects are not in Bond.

**Mill types and specific energy**

| Circuit | kWh/t cement (typical OPC/IL, ≈3,500–4,500 Blaine) | Label | Notes |
|---|---|---|---|
| Closed-circuit 2-compartment ball mill + high-efficiency separator | ≈30–42 | FACT[U] (secondary) | Most robust to feed variability; FLSmidth commentary: still the "most preferred" for new cement installations (FACT[U]) |
| VRM (finish) | ≈20–30; one case ≈16 kWh/t saving vs a ball mill | FACT[U] | More sensitive to feed fineness and feed rate (FACT[U]); PSD steeper → water demand and early strength differ |
| Roller press / HPGR + ball mill (semi-finish or hybrid) | HPGR ≈30–50% of ball-mill specific energy | FACT[U] (InTech chapter) | Common retrofit for throughput |
| Horomill | — | OPEN | Niche |

**Separator Tromp curve** (FACT[U]). Partition to coarse T(d) = a + (1 − a)·T*(d), with bypass a.
- Common reduced forms are a logistic in ln d or Whiten's T*(x) = (e^{αx} − 1)/(e^{αx} + e^{α} − 2), where x = d/d50c.
- Sharpness κ = d25/d75. High-efficiency separators reach about 0.6–0.8 (FACT[U]).
- Circulating load CL = coarse/fines mass ratio.

**PSD models** (FACT[U]).
- **Rosin–Rammler:** R(d) = exp[−(d/d′)^n], with n ≈ 0.8–1.2 for cements.
- **Blaine** (ASTM C204) is air permeability; it is roughly proportional to Σ 6·m_i/(ρ·d_i) with a shape factor.
- **PSD → strength.** The ~3–32 µm fraction dominates 28-day strength, while the <3 µm fraction drives early strength and water demand (FACT[U]; long-standing cement-chemistry rule of thumb). L1 regression: f₂₈ ≈ β₀ + β₁·C3S + β₂·(3–32 µm %) + β₃·SO3_opt-deviation² + β₄·limestone%, refit per plant (DESIGN).

**Population balance (Austin)** (FACT[U]; Austin, Klimpel & Luckie, *Process Engineering of Size Reduction: Ball Milling*, SME 1984).
- Batch grinding: dm_i/dt = −S_i·m_i + Σ_{j<i} b_ij·S_j·m_j.
- Selection function: S_i = A·(x_i/x_0)^α / [1 + (x_i/μ)^Λ].
- Cumulative breakage: B_ij = φ·(x_{i−1}/x_j)^γ + (1 − φ)·(x_{i−1}/x_j)^β.
- The continuous mill adds residence-time distribution (N tanks in series) and a separator partition.
- **Known answer:** for constant S and b the batch equation has the Reid (1965) closed-form solution (FACT[U]), a property test for the ODE integrator.
- SAG/AG models are not relevant to cement (per brief).

**OSS.** No maintained, permissively licensed cement-grinding PBM was confirmed this pass (OPEN). The mining sibling's comminution code may be reusable for the PBM core (DESIGN; see the aggregates R7 §2.1).

**Roles.** Bond (A, B, O); Tromp and Rosin–Rammler (T, A); Austin PBM (T at L2, O via Reid).

**Decision-relevant fidelity (DESIGN).** For product scheduling and kWh decisions use L1:
- mill throughput = f(target Blaine, clinker W_i, limestone %, separator speed);
- kWh/t from a calibrated Bond-plus-system factor;
- a quality vector (Blaine, 45 µm residue, PSD n, SO3) as outputs.

Use the Austin PBM (L2) only to generate those L1 tables and for hard-mode mill-control tasks.

### 3.d Cement quality prediction and variability propagation into concrete

**Methods.**
1. **Early-age → 28-day strength.** Regression or ML on 1-day and 2-day mortar strength (ASTM C109), Blaine, phases, SO3 and limestone % (FACT[U]; this is standard plant QC and the core of Alcemy-type products).
2. **Sulfate optimisation.** Optimum SO3 from isothermal calorimetry (ASTM C563) (FACT[U]).
3. **Variability propagation.** A hierarchical variance model σ²_concrete = σ²_testing + σ²_batching(w/cm, air) + σ²_materials(cement lot strength, SCM lot) + σ²_curing/handling (FACT[U] structure: ACI 214R separates within-test from batch-to-batch). The cement contribution is approximately (∂f_c/∂f_mortar)²·σ²_mortar, with a plant-specific elasticity (DESIGN).
4. **Economic coupling.** Plant s feeds f′cr and therefore binder content (§1 finding 9; DR:119). At s ≈ 400–500 psi, each 100 psi of s costs ≈134 psi of average strength (derived from the ACI 301 equations), which is ≈2.7% embodied carbon by Snell 2024's 2%/100 psi rule (derived).

**Known answers (O).** Snell 2024 Table 1 maps ACI 214 standards of control to required overdesign at f′c = 4,000 psi (FACT): s = 350/450/550/650/750/1,200/1,500 psi → f′cr = 4,470/4,600/4,780/5,020/5,250/6,300/7,000 psi. FC's f′cr function must reproduce every column, to within rounding (derived check this pass: 4,469 / 4,603 / 4,781.5 / 5,014.5 / 5,247.5 / 6,296 / 6,995).

**OSS.** Generic ML stacks only. Of the vendors, Alcemy is closed.

**Roles.** T: a latent cement-lot quality process with autocorrelation. A: lab results with C109 scatter. B: BL-C2 adjusts the cement-plant fineness target on the 7-day moving average of 2-day strength; BL-S uses GP or gradient-boosting 28-day prediction plus a feedforward correction to ready-mix proportions. O: the Snell table.

**Fidelity (DESIGN).**
- One latent "cement strength potential" per lot propagates into concrete.
- Ready-mix producers see only the mill certificate (monthly averages) unless the operator is integrated, an information asymmetry that matters for vertical-integration value (DR:246).

### 3.e Hydration and property development

| Method | Canonical form (source) | Validity and data | Known answers | OSS / licence | Maturity | Roles | Fidelity use |
|---|---|---|---|---|---|---|---|
| **Powers–Brownyard** | Volumetric phase model: capillary porosity p_c = (w/c − 0.36α)/(w/c + 0.32) for OPC (FACT[U]; Powers & Brownyard 1946–47) | OPC pastes; needs w/c and α | Full hydration needs w/c ≈ 0.42; p_c at α = 1, w/c = 0.5 ≈ 0.17 (derived from the FACT[U] form) | Formula | Classic | T, A, O | Porosity → strength/transport inputs |
| **Parrot–Killoh** | Per-phase hydration rate: min(nucleation-growth, diffusion, shell) with fitted constants (FACT[U]; Parrot & Killoh 1984) | OPC phases + fineness | Published constant tables (FACT[U]) | Formula | Mature empirical | T (L1/L2) | Phase-resolved α(t) for blended cements |
| **GEMS + CEMDATA18** | Gibbs-energy minimisation of the hydrate assemblage (FACT[U]; Lothenbach et al. 2019, *CCR* 115:472–506, DOI 10.1016/j.cemconres.2018.04.018) | 0–100 °C; C-S-H, AFm, AFt, hydrogarnet, hydrotalcite, M-S-H | Published phase assemblages vs w/c and limestone (FACT[U]) | CEMDATA18 free to download; GEM-Selektor free (FACT[U]); **explicit licence OPEN** | Research-grade, widely used | O/L3 offline | Phase assemblages for PLC/LC3 offline → L1 tables |
| **µic** | Vector-based microstructure model (FACT[U]; Bishnoi & Scrivener 2009, *CCR* 39(4):266–274) | Paste microstructure | — | Open source (licence not re-checked; FACT[U]) | Research | L3 | Not in loop |
| **CEMHYD3D / VCCTL** | Voxel cellular-automaton hydration (Bentz, NIST) + VCCTL GUI | Paste/mortar; PSD and phase images | NIST validation cases (FACT[U]) | **VCCTL: MIT-style licence, © J. W. Bullard, `github.com/jwbullard/VCCTL` (created 2025-07, pushed 2026-02)** (FACT); legacy NIST code public-domain status OPEN | Research | L3 / O | Cross-check of α(t) and heat curves |
| **HYMOSTRUC** | Expanding-sphere hydration model (van Breugel 1991, TU Delft) (FACT[U]) | Paste | — | Academic; licence OPEN | Research | L3 | — |
| **Schindler & Folliard (2005)** | α(t_e) = α_u·exp[−(τ/t_e)^β]. α_u = 1.031·w/cm/(0.194 + w/cm) + 0.50·p_FA + 0.30·p_slag (≤ 1). H_cem = 500·p_C3S + 260·p_C2S + 866·p_C3A + 420·p_C4AF + 624·p_SO3 + 1186·p_FreeCaO + 850·p_MgO (J/g). H_u = H_cem·p_cem + 461·p_slag + 1800·p_FA,CaO·p_FA. E = 22,100·f_E·p_C3A^0.30·p_C4AF^0.25·Blaine^0.35 J/mol. Adiabatic: dT/dt = H_u·C_c·dα/dt / (ρ·c_p). (FACT[U]; *ACI Mater. J.* 102(1):24–33, DOI 10.14359/14246; constants to verify before pinning) | Portland + FA (F/C) + slag; ASTM-type cements | Paper's validation mixes; ConcreteWorks implements it (FACT[U]) | Formula; ConcreteWorks free (EULA) | Mature, used by DOTs | **T, A, O** | **Default L1 heat model** for mass concrete, precast and maturity |
| **Maturity (ASTM C1074)** | Nurse–Saul M = Σ(T − T₀)·Δt. Arrhenius equivalent age t_e = Σ exp[−(E/R)(1/T − 1/T_r)]·Δt, T_r = 20 or 23 °C; strength–maturity S = S_u·exp[−(τ/t_e)^β] or hyperbolic (FACT[U]) | Same mix as calibrated; needs a strength–maturity curve | **Derived:** 72 h at 20 °C with T₀ = −10 °C → M = 2,160 °C·h. 24 h at 35 °C with E = 40 kJ/mol, T_r = 23 °C → t_e = 45.2 h (factor 1.883); with T_r = 20 °C the factor is 2.223 | Formula; SmartRock, Maturix, Converge implement it (FACT[U]) | Standard | T, A, O | Stripping, release, form-cycle decisions |
| **Activation energies** | OPC ≈40–45 kJ/mol; slag raises E; Class F ash lowers E. ASTM C1074 default Q ≈ 5,000 K (≈41.5 kJ/mol) for Type I without admixtures when not measured (FACT[U]) | — | — | — | — | T, A | Calibration prior |
| **Strength–age (ACI 209R-92)** | f_c(t) = [t/(a + b·t)]·f_c28. Moist-cured Type I a = 4.0, b = 0.85; Type III a = 2.3, b = 0.92; steam-cured Type I a = 1.0, b = 0.95 (FACT[U]) | OPC; generic | **Derived:** 7-day = 0.704·f_c28; 3-day = 0.458·f_c28 | Formula | Mature | A, B, O | Agent tool |
| **fib MC2010 strength–age** | β_cc(t) = exp{s·[1 − (28/t)^0.5]}, s = 0.20/0.25/0.38 by cement class (FACT[U]) | EN cements | — | Formula | Mature | A | Cross-check |
| **Abrams' law** | f_c = A/B^(w/c) (Abrams 1918) (FACT[U]); A, B calibrated per material set | Plastic, compacted concrete | — | Formula | Classic | A, B | Mix-design tool |
| **Powers gel–space ratio** | X = 0.68α/(0.32α + w/c); f_c = A·X³, A ≈ 234 MPa (≈34,000 psi) (FACT[U]) | Pastes; over-predicts concrete | **Derived:** α = 0.7, w/c = 0.5 → X = 0.658, f_c = 66.5 MPa with A = 234 | Formula | Classic | T (with calibrated A) | Couples hydration to strength in truth |
| **Bolomey / Féret** | Bolomey f_c = K·(c/w − 0.5); Féret f_c = K_F·[V_c/(V_c + V_w + V_a)]² (FACT[U]) | Calibrated per aggregate | — | Formula | Classic | A | — |
| **Elastic modulus (ACI 318-19 §19.2.2)** | E_c = w_c^1.5·33·√f′c psi (90 ≤ w_c ≤ 160 lb/ft³); normal-weight E_c = 57,000·√f′c (FACT[U]) | — | **Derived:** f′c = 4,000 psi → 3.605×10⁶ psi (57,000 form); 3.644×10⁶ psi (w_c = 145) | Formula | Code | A, O | Precast camber and deflection |
| **Creep and shrinkage** | ACI 209R-92: φ(t) = t^0.6/(10 + t^0.6)·φ_u, φ_u = 2.35·γ_c; ε_sh(t) = t/(35 + t)·ε_sh,u (moist, after 7 d), t/(55 + t) (steam), ε_sh,u = 780×10⁻⁶·γ_sh (FACT[U]). **RILEM B3** (Bažant & Baweja 1995) and **B4** (RILEM TC-242, 2015); **fib MC2010**; **GL2000** (Gardner & Lockman 2001, *ACI Mater. J.* 98(2)); ACI 209.2R-08 compares them (FACT[U]) | Varies; B4 most data-hungry | NU database (Bažant) as a public validation set (FACT[U]; access OPEN) | Formulas; B4 reference code (FACT[U]) | Mature; prediction CV large (≈20–35%, FACT[U]) | T (B4 or MC2010), A (ACI 209) | Prestress losses, camber in precast |
| **ConcreteWorks (TxDOT)** | Schindler–Folliard + 1/2-D FE thermal model; mass concrete, decks, precast beams, pavements | Free stand-alone Windows app; download via texasconcreteworks.com; installer carries a EULA; TxDOT lists v2.1.3 (2010); Iowa DOT ships a modified build (FACT[U]) | — | **Not open source**; EULA | Mature (DOT use) | L3 cross-check | Validate FC's thermal module |
| **4C-Temp&Stress (DTI, Denmark)**; **b4cast** | Commercial FE thermal/stress | — | — | Commercial (FACT[U]) | Mature | L3 | — |

**Decision-relevant fidelity (DESIGN).** Hydration truth = Schindler–Folliard heat plus Arrhenius maturity plus a calibrated strength–maturity curve per mix. Microstructure models are L3 only.

### 3.f Mix design and optimisation

**ACI 211.1 and its successor (FACT).** ACI's guide is now **ACI PRC-211.1-22**, "Selecting Proportions for Normal-Density and High-Density Concrete—Guide". It supersedes 211.1-91(09) and was published July 2022 (FACT, ACI preview PDF via search). It keeps the **absolute-volume method** and adds SCMs, admixtures and particle packing. It is a *guide*, not a standard practice (FACT[U], ASTM work-item note). The procedure (FACT[U]):
1. choose slump and maximum aggregate size;
2. estimate mixing water and air from tables;
3. set w/cm from the strength table and exposure limits (ACI 318 Table 19.3.2.1);
4. cementitious content = water / (w/cm);
5. coarse-aggregate volume from the table by fineness modulus;
6. fine aggregate by absolute volume;
7. adjust for moisture.

**Packing and gradation**

| Model | Form (FACT[U]) | Use |
|---|---|---|
| **CPM (de Larrard)** | Virtual packing density β with wall and loosening interaction coefficients; actual packing Φ from compaction index K (K = 9 for vibrated concrete). de Larrard, *Concrete Mixture Proportioning*, 1999 | Scientific optimisation (BL-S) |
| **Andreasen–Andersen / modified (Funk–Dinger)** | P(d) = 100·(d^q − d_min^q)/(D^q − d_min^q); q ≈ 0.21–0.37 | Target curve for SCC and UHPC |
| **0.45 power chart** | P(d) = 100·(d/D)^0.45 | Maximum-density line |
| **Shilstone coarseness-factor chart** | CF = 100·(% retained on 3/8 in)/(% retained on No. 8); workability factor WF = % passing No. 8, adjusted +2.5 per 94 lb/yd³ of cementitious above 564 lb/yd³; zones I–V | Field gradation QC |
| **Tarantula curve (Ley, Oklahoma State)** | Per-sieve retained bounds; coarse sand (No. 8–No. 30) ≥15%; fine sand (No. 30–No. 200) 24–34% | Slip-form and pavement mixes with lower paste |

**Multi-objective optimisation under variability** (DESIGN, built on FACT inputs).
- *Decision variables:* binder content and SCM fractions, aggregate blend, w/cm, admixture dosages.
- *Objectives:* cost ($/yd³), GWP (kg CO2e/yd³ via the EPD of each constituent), early-age strength (stripping/release), durability indices.
- *Chance-constrained strength:* μ_f(x) − z·σ_f ≥ f′c, with z set by ACI 301's 1.34 and 2.33 forms.
- *Durability:* exposure-class w/cm and f′c minima as hard constraints (§3.h).
- *Mapping to the ACI branches:* chance constraints of the form P(single test < f′c − 500) ≤ 1% reproduce the 2.33 branch (FACT[U] interpretation; Snell 2024 calls ACI 301 a "99% likelihood" design, FACT).
- *DR anchor:* DR:50 and DR:208 require the binder-cost-vs-acceptance-margin trade.

**ML strength prediction.**
- **UCI Concrete Compressive Strength** (Yeh 1998, *CCR* 28(12)). Inputs: cement, slag, fly ash, water, superplasticiser, coarse and fine aggregate (kg/m³), age 1–365 days. Target: MPa. 1,030 rows, **CC BY 4.0** (FACT). It is a known benchmark (O) for agent-visible regressors; published ANN/GBM R² values are often above 0.9 on random splits (FACT[U]).
- **Meta BOxCrete** (MIT; FACT). GP regression with derived features for strength *curves* and slump, plus multi-objective BO on strength vs GWP (FACT, repo README). Data: 123 mixtures and 533 measurements at 1/3/5/14/28 days; R² 0.94; RMSE 0.69 ksi (FACT[U]). Field use: the Rosemount MN data-centre slab mix reached full strength **43% faster** with **≈10% lower** cracking risk (FACT, Meta 2026-03-30). An earlier version is Ament et al. 2023, "Sustainable Concrete via Bayesian Optimization", arXiv 2310.18288 (FACT[U]). A ready-mix software firm (Quadrel) adapted it (FACT).
- **Gym use (DESIGN).** UCI and BOxCrete data are *agent-visible* public data. The sealed truth uses its own generator (Schindler–Folliard + Powers + noise), so an agent cannot win by memorising public data. Distribution shift between public data and sealed truth is a scored robustness test.

**Statistical QC.**
- **ACI 214R-11 (now PRC-214-11(19))** (FACT[U]).
  - Overall standard-of-control bands for general construction: excellent < 400 psi; very good 400–500; good 500–600; fair 600–700; poor > 700. These are consistent with Snell's 350–750 columns (FACT).
  - It separates within-test CV (from companion cylinders) from batch-to-batch variation.
- **Required average strength** (ACI SPEC-301-20 Table 4.2.3.3(a)) (FACT, Snell 2024):
  - f′cr = f′c + 1.34·k·s;
  - f′cr = f′c + 2.33·k·s − 500 (f′c ≤ 5,000 psi);
  - f′cr = 0.90·f′c + 2.33·k·s (f′c > 5,000 psi);
  - take the larger value.
  - The k factor for fewer than 30 tests (Table 4.2.3.3(a)2) is 15 → 1.16, 20 → 1.08, 25 → 1.03, ≥30 → 1.00 (FACT[U]).
  - With no records (Table 4.2.3.3(b)): f′c < 3,000 → f′c + 1,000; 3,000–5,000 → f′c + 1,200; > 5,000 → 1.10·f′c + 700 psi (FACT[U]).
- **Acceptance (ACI 318-19 §26.12.3.1)** (FACT):
  - every average of three consecutive tests ≥ f′c;
  - no test below f′c − 500 psi (f′c ≤ 5,000) or below f′c − 0.10·f′c (f′c > 5,000).
  - A *test* is the average of two 6×12 in or three 4×8 in cylinders (FACT).
  - Failing the second criterion triggers a low-strength investigation, with three cores per low test (FACT[U]).
  - **ACI 318-25** was released in 2025. Changes to §26.12 were *not* found (OPEN; verify the text).
- **CUSUM** (FACT[U]; K. Day, *Concrete Mix Design, Quality Control and Specification*; UK QSRMC practice).
  - Three CUSUMs: mean strength (x − target), range of successive results (vs expected ≈1.128σ), and correlation (actual vs early-age-predicted 28-day).
  - A truncated V-mask or decision interval triggers a mix adjustment.
  - CUSUM detects a 1σ shift in about 10 results, against far longer for Shewhart charts (FACT[U]).
- **Shewhart** (FACT[U], ACI 214). Charts of individual tests, moving average of 3, and moving range, with limits at f′c, f′cr and the individual-test floor.

**ASTM C94/C94M-26d and returned concrete.**
- **C94/C94M-26d** is Active as of 2026-10-22 (FACT). The changes vs 26c were not verified (OPEN).
- The *substantive* change on discharge time dates from **C94-21** (FACT; see §1 finding 1).
- Ticket content typically includes (FACT[U], study guide on C94-17a): plant; ticket and truck number; job; date; quantity; mix designation; time loaded or first mixing; water added at the purchaser's request, with initials; adjustment and revolution information.
- Field water may be added once, before discharge, within the design maximum, followed by ≥30 drum revolutions at mixing speed, and must be recorded (FACT[U]; DR:103).
- NRMCA public pages still repeat the old 90/300 rule (DR:101). FC's standards registry must be versioned.
- **ASTM C1798/C1798M-24**, "Returned Fresh Concrete for Use in a New Batch of Ready-Mixed Concrete", is Active (2024-06-27). It does not itself permit reuse: the purchase documents must allow it (FACT, ASTM store via search; DR:105).

**Roles.** f′cr and acceptance: T (acceptance logic in truth), A, **O** (Snell example and table). CUSUM/Shewhart: B. Packing models: A and B (BL-C2 = ACI PRC-211.1 absolute volume; BL-S = CPM or BOxCrete-style BO under chance constraints).

### 3.g Fresh concrete

| Topic | Canonical model (label) | Data / validity | Known answers (derived unless noted) | Roles |
|---|---|---|---|---|
| Rheology | Bingham: τ = τ₀ + μ·γ̇. Herschel–Bulkley: τ = τ₀ + K·γ̇ⁿ (n < 1 shear-thinning, n > 1 thickening for some SCC) (FACT[U]) | Rheometer (ICAR, ConTec) | — | T (state: τ₀, μ), A |
| Slump ↔ yield stress | Roussel 2006 (*Mater. Struct.* 39:501–509): τ₀ ≈ ρ·(25.5 − S)/17.6, with S in cm, ρ in kg/m³, τ₀ in Pa (Abrams cone) (FACT[U]). Spread regime (Roussel & Coussot 2005): τ₀ = 225·ρ·g·V²/(128·π²·R⁵) (FACT[U]) | Slump regime 5–25 cm; spread regime for SCC | ρ = 2,400, S = 10 cm → τ₀ ≈ 2,114 Pa; S = 20 → ≈750 Pa. SCC: V = 6 L, R = 0.35 m → τ₀ ≈ 29 Pa | O (property test), T observation model |
| Slump loss vs time and temperature | Empirical; HYPOTHESIS: dS/dt = −k(T, admixture), with k Arrhenius-scaled (E ≈ hydration E) and a retarder offset. Test: fit on producer ticket and slump records in shadow mode | Plant data | — | T (L1), A (estimated k) |
| Pumping pressure | Kaplan, de Larrard & Sedran (2005, *ACI Mater. J.* 102(2)): P = (2L/R)·[Q/(3600·π·R²·k_r)·η + τ₀,i], with interface parameters from a tribometer (FACT[U]) | Pipe lengths, bends as equivalent length | — | A (pump planning), T |
| SCC tests | Slump flow ASTM C1611 (T50, VSI); J-ring C1621; column segregation C1610; L-box, V-funnel (EFNARC) (FACT[U]) | — | — | Observation models |
| Air entrainment | ACI 318 target air by exposure and aggregate size (e.g., ¾ in: F1 ≈5.0%, F2/F3 ≈6.0%; FACT[U]); spacing factor L̄ ≤ 0.008 in (0.20 mm), ACI 201.2R / ASTM C457 (FACT[U]); SAM number (AASHTO T 395) ≤ 0.20 as an alternative (FACT[U]) | — | — | T (air state), A |
| Hot weather (ACI 305R-20 / 305.1) | Max concrete temperature at delivery often 95 °F (35 °C) unless specified (FACT[U]). Evaporation-rate threshold **0.2 lb/ft²/h (1.0 kg/m²/h)** for plastic-shrinkage precautions (FACT[U]). **Uno (1998, *ACI Mater. J.* 95(4)):** E = 5·[(T_c + 18)^2.5 − r·(T_a + 18)^2.5]·(V + 4)×10⁻⁶ kg/m²/h (T in °C, r RH fraction, V wind km/h) (FACT[U]); replaces the ACI nomograph | Weather + concrete temperature | T_c = T_a = 25 °C, r = 0.5, V = 16 km/h → **0.606** kg/m²/h (below threshold). T_c = 30, T_a = 25, r = 0.3, V = 25 → **1.787** (precautions needed) | **O**, T, A |
| Cold weather (ACI 306R / 306.1) | Protect until ≈500 psi. Minimum placement temperatures by least dimension: <12 in 55 °F; 12–36 in 50 °F; 36–72 in 45 °F; >72 in 40 °F (FACT[U]) | — | — | T constraints, B rule |

**Maturity and OSS.** Bingham/HB, the slump–yield relations and Uno are mature, closed-form and need no library. Kaplan's pumping model is used in practice, with interface parameters from tribometers (FACT[U]). Slump-loss models are plant-empirical (HYPOTHESIS).

**Fidelity (DESIGN).**
- *Truth state per load:* (τ₀, μ, air, T, age-since-batch, revolutions).
- *Agent observations:* slump and air tests with repeatability noise, and Verifi-type probe slump (§3.p).
- *Rejection logic:* site rejection = f(spec, observed slump/air/temperature, contractual discharge limit).

### 3.h Durability and service life

| Mechanism | Canonical model (label) | Parameters / data | Known answers (derived unless noted) | OSS | Roles |
|---|---|---|---|---|---|
| Chloride ingress | Fick's 2nd law with C_i = 0: C(x,t) = C_s·erfc[x/(2√(D_a·t))] (FACT[U]). Aging D(t) = D_ref·(t_ref/t)^m (FACT[U]) | **Life-365** (FACT[U], manual v2.x): D₂₈ = 10^(−12.06 + 2.40·w/cm) m²/s; m = 0.2 + 0.4·(%FA/50 + %SG/70) ≤ 0.6; D constant after 25 yr; silica fume factor e^(−0.165·SF); threshold C_t = 0.05% by mass of concrete (black steel); temperature via U = 35 kJ/mol; propagation 6 yr | C_s = 0.6%, D = 1×10⁻¹² m²/s, x = 50 mm, t = 25 yr → z = 0.890, **C = 0.125%** (> 0.05 threshold → initiated) | Life-365 now **online** (FACT); © Life-365 consortium (NRMCA, SCA, SFA, Chryso, Euclid, Master Builders, Sika); version and licence OPEN | T, A, **O** |
| Carbonation | x_c = k·√t (FACT[U]); fib B34 full form x_c(t) = √(2·k_e·k_c·(k_t·R⁻¹_ACC,0 + ε_t)·C_S)·√t·W(t) (FACT[U]) | k by w/cm, binder, exposure | k = 4 mm/√yr, t = 50 yr → **28.3 mm** | Formula | T, A, O |
| Corrosion propagation | **Tuutti (1982)** two-phase: service life = t_initiation + t_propagation (FACT[U]); propagation from corrosion rate i_corr | — | — | — | T |
| Freeze–thaw | ACI 201.2R; air-void spacing L̄ ≤ 0.008 in; ACI 318 exposure F1–F3 limits (F1: w/cm 0.55, f′c 3,500; F2: 0.45, 4,500; F3: 0.40, 5,000 psi) (FACT[U]) | ASTM C666 durability factor | — | — | T constraint |
| ASR | **ASTM C1778-25** (Active, 2026-03-03, FACT). Aggregate reactivity R0–R3 by concrete prism (C1293) or accelerated mortar bar (C1260/C1567) (FACT[U]; NCHRP 1083 proposes 56-day AMBT bounds R0 ≤ 0.030%, R1 0.031–0.120%, R2 0.121–0.240%, R3 > 0.240%, FACT). Prevention level from reactivity × size/exposure × structure class → SCM dose or alkali-loading limit (FACT[U]) | Aggregate tests (interface to franken_aggregates) | Tennessee study of 83 aggregates: 35% R0, 29% R1, 31% R2, 5% R3 (FACT, via search) | — | T (hazard), A (C1778 lookup) |
| Sulfate | ACI 318-19 Table 19.3.1.1 classes. S1: 0.10–0.20% soil SO₄ / 150–1,500 ppm water. S2: 0.20–2.00% / 1,500–10,000. S3: > 2.00% / > 10,000. Limits: S1 w/cm 0.50, f′c 4,000; S2/S3 0.45, 4,500, plus cement-type requirements (FACT[U]) | Soil and water tests | — | — | T constraint |
| DEF | Risk when the internal temperature exceeds ≈70 °C, rising with SO3 and alkalis; ACI 301 uses 160 °F (70 °C) (FACT, ACI FAQ 889/12) | Thermal history | — | — | T (hazard), constraint |
| Probabilistic service life | **fib Bulletin 34 (2006)**, *Model Code for Service Life Design*: limit state g = C_crit − C(x,t) with distributions for D, C_s, aging a, cover; reliability index β targets (≈1.3 for depassivation, FACT[U]); aging exponents a ≈ 0.30 OPC, 0.60 FA, 0.45 GGBS (FACT[U]) | Distributions per parameter | Monte-Carlo vs FORM agreement is a property test (DESIGN) | Formulas; Life-365 has a probabilistic option (FACT[U]) | T, A, O |

**Fidelity (DESIGN).** Durability enters the gym mainly as (a) hard *spec constraints* at mix design, through ACI 318 exposure classes, and (b) warranty or claim hazards over decades for owner-facing decisions (DR:121). The L1 truth is erfc/√t with lognormal parameter uncertainty and seeded draws. Life-365 is the external L3 cross-check.

### 3.i Mass concrete thermal control

- **Documents.**
  - ACI 207.1R (mass concrete guide) and ACI 207.2R (restraint and thermal cracking) (FACT[U]).
  - **ACI SPEC-301-20 §8 (mass concrete):** maximum temperature **160 °F (70 °C)** and maximum centre-to-surface ΔT **35 °F (19 °C)** unless the specification states otherwise (FACT, ACI FAQ 12).
  - The contractor's thermal control plan, based on modelling or a mock-up, is the compliance instrument (FACT[U], Iowa DOT/Gajda).
  - Performance-based ΔT limits tied to strength are an emerging alternative (FACT[U]).
- **Adiabatic temperature rise.** Use Schindler–Folliard (§3.e). A practitioner rule of thumb is ≈12–16 °F per 100 lb/yd³ of portland cement (FACT[U]); fly ash and slag contribute less per lb (FACT[U]).
- **Schmidt method** (FACT[U]; ACI 207 appendices; classic explicit finite difference).
  - 1-D form with Δt = Δx²/(2α): T_i^{n+1} = (T_{i−1}^n + T_{i+1}^n)/2 + ΔT_ad,i^{n→n+1}.
  - Boundaries are convective (insulation R-value) or fixed temperature.
  - **Known answer:** with no heat generation, the Schmidt scheme converges to the analytic erf solution of a semi-infinite slab with a step surface temperature. The error is O(Δx²), giving a property test (DESIGN). The explicit-stability condition r = αΔt/Δx² ≤ 0.5 is itself a test (FACT[U], standard numerical analysis).
- **Tools.** ConcreteWorks (free, EULA) and 4C-Temp&Stress (commercial) are L3 cross-checks (§3.e).
- **Roles.** T at L2 (1-D/2-D finite difference with hydration source); A (Schmidt calculator with estimated parameters); B (BL-C2: use the rule-of-thumb rise, then specify insulation and pre-cooled concrete to hold peak ≤ 70 °C); O (erf and stability tests; ACI limits).
- **Decision fidelity.** For pour sequencing and mix choice (cement vs slag/FA), a 1-D slab or 2-D section model is sufficient. 3-D FE is never needed in the loop.

### 3.j Ready-mix dispatch and scheduling (operations research)

**Canonical literature**

| Paper | Problem framing | Method | Label |
|---|---|---|---|
| Naso, Surico, Turchiano & Kaymak (2007), *EJOR* 177(3):2069–2099 | Supply-chain scheduling of RMC: multi-plant, trucks, just-in-time delivery | GA + constructive heuristics | FACT[U] |
| Asbach, Dorndorf & Pesch (2009), *EJOR* 193(3):820–835 | MILP for allocation + routing + **synchronisation**; too slow for real instances; local search | MILP + LS | FACT (citation via RePEc references) |
| Schmid, Doerner, Hartl, Savelsbergh & Stoecher (2009), *Transp. Sci.* 43(1):70–85 | Multi-plant, heterogeneous fleet; consecutive deliveries must not overlap, with small gaps | Integer multicommodity flow + VNS hybrid | FACT (RePEc) |
| Schmid, Doerner, Hartl & Salazar-González (2010), *C&OR* 37(3):559–574 | Hybridisation of very-large-neighbourhood search for RMC | MIP-based VLNS | FACT[U] |
| Yan & Lai (2007), *Automation in Construction* 16(6):734–744 | Optimal RMC scheduling with overtime | Time–space network MIP | FACT[U] |
| **Kinable, Wauters & Vanden Berghe (2014)**, *C&OR* 48:53–68 | "Fundamental" Concrete Delivery Problem (CDP); notes that varying definitions and no public data hinder comparison | MIP, CP, two heuristics; **public data sets**; lower bounds | FACT |
| Kinable & Trick (2014), CPAIOR | CDP via **logic-based Benders decomposition** | Solves several previously unsolved benchmarks | FACT |
| Moons et al. (2017), *Computers & Industrial Engineering* | Review of integrated production scheduling + VRP, including RMC | Review | FACT[U] |
| Tzanetos & Blondin (2023), Mendeley Data | **263 real daily instances** from a Quebec producer, anonymised, intra-day orders (dynamic CDP) | Dataset, **CC BY 4.0** | FACT |
| "Systematic search and mapping review of the CDP" (authors and year OPEN) | Formulations, objectives, data | Review | FACT[U] (title only) |

**Model structure** (DESIGN, built from the FACT literature).
- **Orders.** Order j has volume V_j, site location, earliest start, an unload rate (site- and crew-specific; pump vs chute), a maximum gap γ_j between consecutive trucks (the cold-joint risk), and a contractual discharge limit L_j (minutes/revolutions; §3.f).
- **Synchronisation.** For consecutive loads k and k+1 at j: s_{k+1} ≥ s_k + u_k (no overlap) and s_{k+1} − (s_k + u_k) ≤ γ_j (no starvation).
- **Perishability.** discharge_end − batch_time ≤ L_j.
- **Plants.** Loading-lane capacity, batch time, and material availability per mix.
- **Trucks.** Capacity (legal payload, §below), driver HOS state, home plant, washout.
- **Rolling horizon.** Re-optimise every Δ minutes, or on events (new order, delay, breakdown), over a 2–4 h look-ahead window (HYPOTHESIS: Δ ≈ 10–15 min is enough; test the regret curve vs Δ on Tzanetos–Blondin instances).
- **Stochasticity.** Travel times lognormal by link and time-of-day; unload times by site and crew type; plant load-time noise. Use sample-average approximation or chance constraints on starvation.
- **Discrete-event simulation (DES)** of the plant–truck–site system is the L2 truth. Queues at the loading lane and site use Allen–Cunneen G/G/c approximations as L1 surrogates (FACT[U]).
- **Cycle-time decomposition.** Load + ticket (~5–10 min), outbound travel, site wait, discharge (~10–20 min for 8–10 yd³), washout, return (HYPOTHESIS ranges; calibrate from GPS/ticket data). This is the denominator of DR:81 and DR:109–111.
- **Fleet sizing.** N = Σ_j (V_j/ℓ)·c̄/H_productive, with ℓ the average load and H the productive hours. **Known answer from DR:81** (derived):
  - case 1: 1,200/8.5 = 141.2 loads × 1.65 h / 9 h = **25.9 trucks** ✓;
  - case 2: 1,200/7 = 171.4 loads × 2.4 h / 9 h = **45.7 trucks** ✗ (DR states ≈48; the gap would equal ≈5% spare, but DR does not state that).
- **Plant assignment and order rebalancing.** Multi-depot assignment with truck sharing across plants (DR:227 says to add it early for multi-plant networks).
- **Contribution per load** (DR:109, DR:111). $185 × 8.5 − $112 × 8.5 − $78 × 1.65 = **$491.8 per load**, $57.86/yd³, $298.06/truck-hour (derived; inputs from DR, illustrative).

**Regulatory constraints (verified).**
- **HOS** (49 CFR 395; FACT): short-haul §395.1(e)(1) gives 150 air-miles, 14-hour release, 10 h off, and 6-month time records; §395.1(t) lets ready-mix waiting time count toward the 30-minute break (§395.3(a)(3)(ii)); §395.1(m) gives a 24-h restart for construction materials. The 2020 HOS rule widened the short-haul radius from 100 to 150 air-miles and the duty period from 12 to 14 h (FACT, 2020-06-01 final rule, FR doc 2020-11469, via search).
- **Federal Bridge Formula** (23 U.S.C. 127): W = 500·[L·N/(N − 1) + 12·N + 36] lb; 20,000 lb single, 34,000 lb tandem, 80,000 lb gross on the Interstate (FACT[U]; verified for aggregates R7 via LII). Mixer trucks are typically single-unit 3–5-axle vehicles operating mainly off-Interstate under **state** law (FACT[U]).
- **State ready-mix provisions.**
  - Texas Transportation Code §622.012: ready-mixed concrete trucks, with an annual RMCT permit allowing up to +10% over the single/tandem axle limits within 69,000 lb gross (FACT[U], TxDMV via search). SB 1394 (89th Legislature) proposed amending it; enrolment OPEN.
  - Other states' mixer exemptions: OPEN. This is a per-state table task, shared with the aggregates per-state legal-payload table (DESIGN).
- **DR:139.** "A 10 yd³ truck is not 10 billable yards on every trip." Legal payload = min(drum volume × density, GVW limit − tare, axle limits). At ≈4,000 lb/yd³ (FACT[U] typical density), axle law matters (DESIGN).

**Roles.**
- T: DES at L2, with the L1 queue surrogate.
- A: a dispatch simulator with estimated travel/unload distributions.
- B: BL-C1 FCFS. BL-C2 is a dispatcher-style priority rule: earliest-due order, nearest available truck, a fixed spacing target u_j, and hold trucks if more than k are queued on site.
- BL-S: rolling-horizon CP/MIP (Kinable–Trick LBBD class) with stochastic travel via sample-average approximation (SAA).
- O: Kinable public instances with known lower bounds and optima; Tzanetos–Blondin instances for dynamic replay; the DR:81 fleet arithmetic.
- **Maturity:** the academic OR is mature (exact MIP/CP/LBBD and metaheuristics, 2007–2014 canon). Commercial dispatch is mostly dispatcher-driven with heuristic assistance (FACT[U]); public evidence of production use of exact RMCDP optimisation was not found (OPEN). **OSS:** OR-Tools (Apache-2.0, FACT[U]) and HiGHS (MIT, FACT[U]) suffice for BL-S; no maintained open RMCDP solver of note was found (OPEN).
- **KPIs** (DR:221): truck-hours/yd³, on-time arrival variance, site waiting, overtime, returned yd³.

### 3.k Cement supply chain

**Production planning MILP** (DESIGN; standard process-industry lot-sizing/scheduling structure, FACT[U], e.g. Kallrath 2002, *OR Spectrum* 24:219–250).
- **Kiln campaigns.** Binary run_k,t; startup cost and startup fuel; minimum run length; a refractory-life budget consumed per run-hour and per thermal cycle (§3.n); clinker output = rate × uptime × (1 − off-spec fraction).
- **Clinker stock** with capacity and outdoor-storage penalty.
- **Finish grinding.** Product-to-mill assignment x_{p,m,t} with **sequence-dependent changeovers**. Examples are Type I/II → IL, and a white or oil-well cement flush producing transition tonnage of downgraded product. Mill rate depends on product Blaine and limestone %. Electricity price (TOU) makes grinding a demand-response asset (FACT[U]).
- **Silos.** Product dedication (one product per silo at a time), min/max levels, segregation and contamination cost on switching. DR:95: specialty cements need dedicated, low-utilisation silos.
- **Multi-echelon terminal inventory.** Plant → rail/barge/ship → terminal → customer. Use base-stock or (s, S) at terminals with lead-time distributions. Service level vs working capital (DR:95). The FC baseline is echelon base-stock (Clark–Scarf class, FACT[U]); BL-S is stochastic MILP or simulation-optimisation.
- **Vessel scheduling.** Berth windows, laytime and **demurrage** = rate × max(0, actual − allowed laytime) (FACT[U], standard charter-party term); unloading rate (pneumatic or screw unloaders); silo headroom at arrival. DR:93: a cheap cargo can be ruined by demurrage.
- **Railcar cycles.** Fleet N_cars = (annual tons / car capacity) × (cycle days / 365). Cycle = load + transit + unload + empty return + dwell. Private-car leases (DESIGN; the STB Waybill/URCS link mirrors the aggregates R7 §2.10.4).
- **Network design and terminal siting.** A capacitated facility-location MILP on delivered cost (production + freight + terminal throughput + inventory) under demand scenarios. Imports via coastal terminals use a landed-cost stack (DR:79). **Known answer from DR:79** (derived): base import landed = 82 + 28 + 22 + 24 = **$156/t** vs domestic 160 + 22 = $182/t; adverse = 95 + 38 + 30 + 35 = **$198/t** vs $195/t. Both reproduce.
- **Delivered vs mill pricing.** Mill (FOB) pricing p_m + t·d; uniform delivered pricing (freight absorption); spatial price discrimination (Miller & Osborne, §3.m). Basing-point pricing is a historical antitrust artefact (§3.m).

**Literature status.** Process-industry planning and scheduling is mature (FACT[U]). **Public cement-specific MILP benchmarks were not found (OPEN)**, so FC must publish its own instance set (DESIGN).

**Roles.** T: plant + logistics DES with MILP-consistent constraints. A: a MILP planner tool with estimated rates. B: BL-C2 runs the kiln at max sustainable rate, grinds to order with a fixed cycle wheel, and refills terminals on a reorder point. BL-S: rolling-horizon MILP (weekly) + LP (daily) with stochastic lead times. O: small instances solved to optimality, plus the DR:79 landed-cost arithmetic.

### 3.l Precast/prestressed scheduling

**Problem** (DR:52, DR:113–115).
- The constrained resource is beds and forms, not concrete.
- Cycle per bed = setup (forms, strand, embeds) + pour + cure-to-release + detension + strip + clean.
- The objective is **contribution per constrained bed-day**.
- **Known answer from DR:115** (derived): 90 cycles × 3 units × $950 = **$256,500/month**; +15 cycles → +**$42,750/month**. Both reproduce.

**Key literature** (FACT[U]; citations from memory of the canonical stream, not re-read this pass):
- Chan & Hu (2002), *J. Comput. Civ. Eng.* 16(3):165–174: flow-shop sequencing for precast plants, solved with a GA.
- Benjaoran & Dawood (2006), *Automation in Construction* 15(6):737–745: production planning for bespoke precast.
- Ko & Wang (2010), *Automation in Construction* 19(7):907–916: GA-based precast production planning.
- Wang & Hu (2017), *J. Comput. Civ. Eng.* 31(4): precast scheduling across the supply chain.

**Model** (DESIGN).
- **Bed scheduling** is a resource-constrained scheduling problem (RCPSP / hybrid flow shop) with:
  - bed-length packing, so several pieces share a long prestressing line;
  - strand pattern compatibility (pieces on one line share strand profile and jacking);
  - **release time** = earliest time maturity reaches f′ci (release strength) under the curing regime, from Arrhenius equivalent age (§3.e);
  - accelerated (steam or radiant) curing with a peak-temperature cap. Many DOTs and owners cap it around 150–160 °F for DEF (FACT[U]); the PCI MNL-116 limits must be checked (OPEN).
- **Form utilisation.** Forms are reusable assets with changeover time, and a custom form has an amortised cost.
- **Yard management.** Storage positions, crane moves, the dunnage and camber growth with age (creep, §3.e), and FIFO vs project-sequence retrieval.
- **Erection coordination.** Just-in-time delivery to the erection sequence. Trucking permits for oversize pieces (FACT[U]).
- **Mix choice.** A faster-strength mix (higher cement or Type III, accelerator) trades material cost against bed-days (DR:52). It is a joint decision with §3.f.

**Maturity.** The academic literature is GA- and heuristic-heavy. Commercial precast MES (UniCAM, ebos, ELiPLAN) handles production data and sequencing; optimisation depth is not public (FACT[U]). No public benchmark instances were found (OPEN).

**Roles.** T: bed and yard DES with a maturity-driven release. A: a scheduler tool. B: BL-C2 runs a fixed 24-h cycle per bed, with the earliest-due-date pour sequence. BL-S: CP-SAT or MIP hybrid flow-shop with maturity-predicted release. O: tiny instances by enumeration; the DR:115 arithmetic; a maturity release-time computation (§3.e).

### 3.m Pricing and market structure: canonical empirical IO models of US cement

**Why it matters.** The gym's competitor, demand and entry/exit models need calibration targets that published structural estimates can supply (DESIGN).

| Paper | Model | Parameters estimated | Reported values | Label |
|---|---|---|---|---|
| **Ryan (2012)**, "The Costs of Environmental Regulation in a Concentrated Industry", *Econometrica* 80(3):1019–1061, DOI 10.3982/ECTA6750 | Dynamic oligopoly (Ericson–Pakes type) in regional US Portland cement markets; two-step BBL (2007) estimator; capacity investment, entry, exit | Demand; production costs with capacity constraints; investment and adjustment costs; entry-cost distribution, before and after the 1990 CAAA | 1990 CAAA "significantly increased the sunk cost of entry", costing **$810M–$3.2B** in product-market surplus. A static analysis misses the consumer penalty and gets the sign wrong for incumbents. The 2005 WP version reported a welfare loss of at least $700M | Headline FACT (Econometric Society / IDEAS abstracts); parameter tables FACT[U] (not read; MIT DSpace returned 429) |
| **Fowlie, Reguant & Ryan (2016)**, *JPE* 124(1):249–302 (read as FRR-WP 2014) | Ryan (2012) extended with imports, divestment and emissions technology; constant-elasticity demand by market; import supply with elasticity ρ₁; market-based CO2 policy counterfactuals (auction/tax, grandfathering, output-based updating, border tax adjustment) | Demand elasticity; import supply elasticity; marginal cost and capacity threshold; investment, entry and exit cost distributions | **Demand elasticity −2.03** (IV; range −0.9 to −2.0 with covariates); **import supply elasticity 2.47** (SE 1.64; robustness runs fix 2.5; EPA used 3.94); **MC $47/t** vs **average price $75/t** (37% gross margin, year-2000 $); capacity costs bind at **87%** of capacity; **capacity investment $171/t** (SE 55), cf. Salvo $200/t and TXI New Braunfels ≈$197/t; adjustment fixed cost mean **$48.5M** (SD $28.5M); **entry fixed cost mean $75.0M** (SD $27.9M), entry total for a 1 Mt plant at the 2% draw ≈$188.6M; exit scrap total ≈$202.4M for a 1 Mt plant at the 2% draw; plant emission rates 0.93–1.16 t CO2/t cement by market. Policy: all four designs **reduce** welfare at SCC < $40/t; auction/tax loses **$18B at $30/t**; updating and BTA are welfare-improving at $38/t. "75 percent of domestically produced cement is shipped less than 110 miles"; imports exceeded 20% of the market in some years | **FACT** (FRR-WP text and tables read this pass) |
| **Miller & Osborne (2014)**, "Spatial differentiation and price discrimination in the cement industry: evidence from a structural model", *RAND J. Econ.* 45(2):221–247 | Structural model of US Southwest cement (1983–2003): spatial differentiation, plants, counties; estimated from aggregated data | Transport cost; demand; plant marginal costs; conduct | Transport costs **≈$0.46 per tonne-mile** rationalise the data (the 2011 BEA WP said $0.30). Banning spatial price discrimination raises consumer surplus by **$30M/yr** (the WP said $12M on a $1.3B volume of commerce). Isolated plants price higher to nearby customers | FACT (RePEc abstract; BEA WP via search) |
| Miller, Osborne & Sheu (2017), "Pass-through in a concentrated industry: empirical evidence and regulatory implications", *RAND J. Econ.* 48(1) | Cost pass-through in cement (fuel, CO2) | Pass-through rates | Values not retrieved (OPEN) | FACT[U] |
| **Hortaçsu & Syverson (2007)**, "Cementing Relationships: Vertical Integration, Foreclosure, Productivity, and Prices", *JPE* 115(2):250–301 | Cement–ready-mix vertical integration | Effect of integration on prices and productivity | Integration associated with *lower* prices and higher productivity; no foreclosure evidence (as commonly summarised) | FACT[U] |
| **Syverson (2004)**, *JPE* 112(6):1181–1222; **Syverson (2008)**, *JEP* 22(1):217–234 | Ready-mix: demand density → productivity dispersion; transport barriers | — | Denser markets → higher average productivity, less dispersion; ready-mix faces among the highest transport barriers of any manufacturing industry | FACT[U] (summarised in aggregates R7 §2.11.2) |
| **Collard-Wexler (2013)**, *Econometrica* 81(3):1003–1037 | Dynamic entry/exit in ready-mix | Entry/exit costs; demand volatility | Demand volatility reduces the number of plants | FACT[U] |
| Jans & Rosenbaum (1997) (cited by FRR) | Cement demand | Elasticity | −0.81 | FACT (as cited in FRR-WP) |

**Calibration rule (DESIGN).** The sealed-world demand and competition generator should yield three things:
- implied market-level price elasticities inside the **[−0.8, −2.1]** envelope that the literature spans;
- an effective freight cost per tonne-mile within ×2 of Miller–Osborne, after deflation (OPEN: which dollar-year that study uses);
- shipment distances whose 75th percentile is about 110 miles for truck-served inland markets (FRR-WP).

DR:66 notes Cemex's ≈200-mile *nominal* market radius as a company heuristic. Barge, rail and ocean lanes must break the truck radius.

**Antitrust**

| Item | Status | Label |
|---|---|---|
| *FTC v. Cement Institute*, 333 U.S. 683 (1948) | The Supreme Court upheld the FTC's finding that the industry's multiple basing-point delivered-pricing system was an unfair method of competition | FACT[U] (canonical) |
| *U.S. v. RealPage* (M.D.N.C.) | DOJ–RealPage settlement approved by the court; reported 2026-05-19. RealPage stops using non-public competitor data to set rents, with no admission. The North Carolina AG's own case continues. Greystar judgment approved in early March 2026; LivCor consent judgment in July 2026 | FACT[U] (Law360 and WSOC via search) |
| *Gibson v. Cendyn* (9th Cir., 2025-08-15) | Affirmed dismissal. Hotels independently licensing the same pricing software, without pooling confidential data or agreeing to follow it, does not plausibly allege a Sherman §1 agreement. DOJ had filed an amicus brief backing broader liability | FACT (Baker McKenzie; Arnold & Porter via search) |
| *Duffy v. Yardi* (W.D. Wash.) and other rent-algorithm cases | Status OPEN (not verified this pass) | OPEN |
| California AB 325 (2025; "common pricing algorithm" amendment to the Cartwright Act) | Believed signed in Oct 2025, effective 2026-01-01; **not verified this pass** | FACT[U] |

**Implications for any FC pricing agent (DESIGN).**
1. **Data firewall.** Agents may use their own transaction data, public data (USGS, BLS PPI, DR:163–180) and their own estimates of rivals' delivered costs. They may not receive rivals' non-public prices, capacities or bids. This matches the aggregates DR rule "no competitor price exchange".
2. **No shared brain.** In multi-firm tournaments, separate firms' pricing agents may not share weights, prompts or a common pricing service that pools data. Each firm is a separately sealed agent instance.
3. **Collusion-signature monitor (scored).** Flag parallel price moves unexplained by cost shocks, signalling behaviour (public announcements followed by matching), and market-allocation patterns (customer or territory splits). Score with a counterfactual competitive benchmark from the IO model.
4. **Basing-point detection.** Delivered prices that track freight from a phantom origin are flagged.
5. **Audit log.** Every quote carries the inputs used. This is also the evidentiary spine for disputes (DR:26).

### 3.n Maintenance and reliability

**Failure-mode catalogue (decision-relevant; ranges are practitioner values labelled FACT[U] or HYPOTHESIS)**

| Asset | Dominant failure modes | Condition signals | Typical life or interval | Label |
|---|---|---|---|---|
| Kiln refractory | Burning-zone spalling, chemical attack (sulfur, alkalis), coating loss, thermal shock on stops | Shell scanner (IR line scan); hot spots; coating thickness inferred from shell temperature | Burning-zone brick campaign often ≈6–12 months; transition zones longer | FACT[U] |
| Kiln shell, tyres, rollers | Shell ovality → refractory failure; tyre migration (creep); roller skew, bearing heat; shell cracks | Ovality gauges (shell tester); tyre migration measurement; roller bearing temperature; axial thrust | Ovality alarm rules of thumb ≈0.3–0.5% of D (verify; FACT[U]) | FACT[U] |
| Kiln drive, girth gear | Tooth wear and pitting; misalignment; lubrication failure | Vibration; gear-mesh thermography; oil analysis | Multi-year | FACT[U] |
| Cooler | Grate plate wear; hydraulic drive; snowman formation | Under-grate pressure; clinker temperature; images | Plates: months–years | FACT[U] |
| Ball mill | Girth gear and pinion; liners and diaphragms; trunnion bearings; mill motor | Vibration, acoustic fill level, oil analysis, liner thickness | Liner life by material and throughput: years | FACT[U] |
| VRM | Roller and table segment wear (hardfacing cycles); gearbox; hydraulic accumulators | Vibration (mill stability), roller pressure, ΔP | Hardfacing every few thousand hours | FACT[U] |
| Fans (ID, cooler, mill) | Imbalance from build-up; bearing failure; blade erosion | Vibration (ISO 20816 severity), bearing temperature | — | FACT[U] |
| Baghouses | Bag blinding, tears; cage corrosion; pulse valves | ΔP; opacity or PM CEMS; broken-bag detectors | Bags ≈2–5 years | FACT[U] |
| Crushers (quarry) | Liners, bearings; tramp metal | Power, vibration, CSS drift | — | Interface to aggregates R7 §2.12 |
| Batch plant | Scale drift; gate and valve sticking; mixer liners and blades; admixture dispenser errors; moisture probes | Calibration checks (NRMCA certification); batch-weight deviation logs | Scale calibration typically semi-annual (FACT[U]) | FACT[U] |
| Mixer truck | Drum shell and fin wear; drum drive (hydraulic pump/motor, gearbox); chassis, brakes, tyres | Drum-speed and pressure sensors (Verifi/telematics); oil analysis; DOT inspections | Drum overhaul/reskin ≈5–10 yr (HYPOTHESIS) | HYPOTHESIS |
| Concrete pumps | Boom cracks (fatigue); S-valve and wear plate/ring; hydraulic system; delivery-line wear | Stroke counts; pipe thickness; boom inspections | Wear parts by m³ pumped | FACT[U] |

**Methods** (FACT[U], standard reliability engineering).
- **Weibull:** R(t) = exp[−(t/η)^β]; β > 1 for wear-out.
- **Competing risks:** h(t) = Σ_k h_k(t), with each mode Weibull or proportional hazards h_k(t|z) = h₀k(t)·exp(γ_kᵀz), using covariates such as shell temperature, vibration RMS or throughput.
- **Age-replacement optimum:** minimise C(T) = [C_p·R(T) + C_f·(1 − R(T))] / ∫₀^T R(t)dt.
- **Condition-based maintenance:** threshold or remaining-useful-life policies.
- **Imperfect repair:** Kijima-type virtual age.
- **PdM methods:** vibration spectra (FFT, envelope), oil debris and particle counting, thermography, acoustic emission, motor-current signature analysis.

**CMMS data realities.**
- Failure codes are often missing or free text; ISO 14224-style taxonomy is rarely applied.
- Work orders are closed late; parts are recorded at issue rather than at use.
- Asset hierarchy changes after acquisitions (DR:225: identifiers, not algorithms, are the integration problem).
- **DESIGN:** FC's observation model for maintenance emits CMMS-grade records: delays, mis-coding with probability p_code, missing downtime minutes. Agents are scored on decisions, not on record cleanliness, but cleaning helps them.

**Asymmetry (DR:89).** A planned refractory outage loses production deliberately. An unplanned upset adds startup fuel, off-spec clinker, downstream shortages and emergency imports. The gym prices both through the plant DES and the supply chain (§3.k).

**Roles.** T: competing-risk hazards with covariates and latent degradation states. A: a Weibull/PH fitting tool on CMMS-grade data. B: BL-C2 is OEM-interval preventive maintenance plus shell-scanner hot-spot rules; BL-S is condition-based maintenance with a PH model and a joint maintenance–production plan (outage windows aligned with demand troughs and inventory build). O: Weibull MLE on synthetic data with known (β, η); age-replacement closed form for exponential vs Weibull (DESIGN property tests).

### 3.o Decarbonisation and CO2 accounting

**Pathways**

| Pathway | Mechanism | Typical effect (label) | US status (label) | Gym model (DESIGN) |
|---|---|---|---|---|
| **PLC / Type IL** (ASTM C595/AASHTO M 240; 5–15% limestone) | Lower clinker factor | ≈10% CO2 reduction vs OPC (PCA claim, FACT[U]) | **Dominant:** blended was 63% of shipments in 9M 2025, of which ≈95% was IL (DR:46, citing USGS) | Clinker factor and grinding (IL is ground finer) |
| **LC3 / calcined clay** | ≈50% clinker + ≈30% calcined clay + ≈15% limestone + gypsum | Up to ≈40% CO2 reduction (EPFL LC3 project, FACT[U]) | DOE awards: Roanoke $61.7M and Summit $215.6M **unresolved**; not cancelled (FACT, Trellis) | Flash or rotary calciner (≈750–850 °C, FACT[U]) + qualification latency (DR:56) |
| **SCMs** (fly ash C618, slag C989, natural pozzolan C1945, C1912 generic) | Replace cement in concrete | Varies by % and type | Fly-ash supply falling with coal retirements; EIA-923 is a proxy, not supply (DR:54) | SCM source-quality processes + approval state machine |
| **Alternative fuels** (tyres, SRF/RDF, biomass, solvents) | Lower fossil CO2 and fuel cost | Biogenic CO2 reported separately under GCCA (FACT[U]) | Widely used; constrained by Cl and S (DR:91) | AFR blend → volatile cycles (§3.a.2) + emissions |
| **CCUS: amine post-combustion** | Capture flue CO2 | Brevik: ≈400 kt/yr, ≈50% of plant emissions; operating since 2025-06-18 (FACT[U], Heidelberg/S&P via search) | US: Heidelberg Mitchell DOE award **cancelled 2025-05-30** (FACT) | Capture rate, steam/power penalty, 45Q revenue |
| **Oxyfuel** | O2 combustion → concentrated CO2 | Pilot and demonstration stage (FACT[U]; ECRA/CI4C projects) | — | L0 option |
| **Leilac (Calix) direct separation** | Indirectly heated calciner keeps process CO2 pure | Leilac-1 pilot at Lixhe (FACT[U]); Leilac-2 status **OPEN** (search failed) | — | L0 option |
| **Calcium looping** | CaO sorbent cycles | Pilot (FACT[U]) | — | L0 option |
| **Mineralisation: CarbonCure** | CO2 injected into fresh concrete forms CaCO3 nano-particles | Company: ≈4% cement reduction "in ≈95% of cases"; more than 250 cement systems assessed since 2023 (FACT, CarbonCure 2026 article via search); AASHTO compliance testing by SGS (2023, FACT[U]); Verra methodology (year conflicts, FACT[U]) | Commercial in US ready-mix | Admixture-like option with cement-reduction distribution |
| **Mineralisation: Blue Planet** | CO2 → synthetic limestone aggregate | Bay Area facility; 2026-01 Hargrove master service contract (FACT[U]) | Early commercial | Aggregate interface (franken_aggregates) |
| Sublime, Brimstone (novel cements) | Electrochemical (Sublime) or rock-based (Brimstone) | — | DOE awards **cancelled** 2025-05-30; Sublime paused Holyoke Dec 2025 (FACT / FACT[U]) | L0 options with high regime risk |

**LCA and EPD methods**

| Item | Content | Label |
|---|---|---|
| ISO 21930:2017 | Core rules for EPDs of construction products (based on ISO 14025/14040/14044); the basis of NA PCRs | FACT[U] |
| EN 15804:2012+A2:2019 | EU core PCR. Mandatory modules include A1–A3, C1–C4 and D. Characterisation per EF 3.0. NA PCRs typically use TRACI 2.1 and are often cradle-to-gate (A1–A3). **Values are not directly comparable across the two** | FACT[U] |
| **NSF 1112-26 (NRMCA) Concrete PCR v3** | New concrete PCR (revision Oct 2023–May 2025); basis of NRMCA's member industry-average EPD; producers move from v2.3 to v3 EPDs | FACT[U] (NSF PDF and trade press via search) |
| **Smart EPD Part B PCR "Cements for Construction" 1000-010 v4.0 (2025-07-02)** | NA cement PCR; PCA's industry-average cement EPDs extended to July 2027 while new data are collected | FACT[U] (PCA and NRMCA EPDs via search) |
| Precast PCR (ASTM/NSF, UN CPC 37550) v3.0 (May 2021) | Precast concrete | FACT[U] |
| Industry-average vs product-specific | Industry average is for benchmarking. Plant- and mix-specific EPDs are needed for Buy Clean and low-embodied-carbon procurement (DR:151) | FACT (DR) / DESIGN |
| Overdesign coupling | ≈2% embodied carbon per 100 psi of extra average strength (Snell 2024, citing the NRMCA LCA) | FACT |

**GHGRP Subpart H methods** (FACT). CEMS (Tier 4) is required for kilns meeting §98.83(a)'s criteria or electing (c). Otherwise process CO2 comes from the clinker and CKD mass balance (Eq. H-3/H-4) plus TOC, and combustion CO2 from subpart C tiers. Regulatory status: §3.a.4.

**45Q after the 2025 legislation.**
- The OBBBA (Pub. L. 119-21, signed 2025-07-04) kept 45Q and transferability (FACT[U], S&P, Global CCS Institute).
- The point-source credit is **$85/t** with geologic storage, and utilisation/EOR is raised to parity (FACT[U]); DAC is **$180/t** (FACT[U]).
- Foreign-entity-of-concern restrictions were added (FACT[U], Payne Institute).
- Construction must begin **before 2033**, with inflation indexing from 2027 (FACT[U], Kirkland).
- *DESIGN.* 45Q is a regime object with value, deadline and FEOC eligibility. It interacts with the GHGRP rescission, because the credit's MRV pathway (subpart RR/PP or alternatives) is OPEN if the GHGRP is narrowed.

**Roles.** T: the CO2 ledger from truth physics. A: EPD/LCA calculator tools with PCR versioning. B: BL-C2 hits a CO2 target via PLC plus fixed SCM %; BL-S jointly optimises clinker factor, SCMs, AF and mix design under cost and acceptance constraints. O: the Subpart H/CSI closed forms (§3.a.4); Snell's 2%/100 psi; a hand-calculated EPD A1–A3 for one mix (DESIGN fixture).

### 3.p Software, OT and data landscape

**Ready-mix and concrete**

| Vendor / product | Category | Owner / status (label) | Data held | Integration surface (label) | Notes |
|---|---|---|---|---|---|
| **Command Alkon:** COMMANDseries (order, dispatch), COMMANDbatch, TrackIt (GPS/fleet), COMMANDqc, Command Cloud, Batch AI, Command Intelligence, CONNEX; Integra; Libra; Marcotte; C60 (→ "Analyst C60") | Order-to-cash, dispatch, batch, QC, telematics, analytics | Thoma Bravo → **Francisco Partners majority (announced 2026-08-04; close H2 2026)**; **Heidelberg Materials significant minority**; EU cleared joint control of Project Potter Holdings (FACT; EU clearance FACT[U]); >14,000 plants, >80 countries (FACT) | Orders, tickets, batch weights, mix designs, GPS, QC tests | CONNEX/Command Cloud APIs and partner integrations (FACT[U]) | DR:223. #1 connector and a likely competitor |
| Marcotte Systems | Batch/dispatch (Canada/US) | Command Alkon since 2024 (FACT[U]) | Batch, dispatch | Via Command Alkon | — |
| Libra Systems | Plant automation / ticketing | Command Alkon since Dec 2020 (FACT[U]) | — | — | — |
| BCMI; Jonel; Sysdyne | Ready-mix dispatch/batch/accounting (BCMI), batch controls (Jonel), dispatch/ERP (Sysdyne) | Independent or regional vendors (FACT[U]; ownership not re-verified) | Tickets, batch | Vendor-specific | Long tail of smaller producers |
| **Verifi** (in-transit concrete management) | Truck-mounted slump/temperature/revolution sensing and auto-dosing of water/admixture | **Saint-Gobain** (via GCP Applied Technologies) (FACT). **Maturix** (wireless curing sensors) acquired 2025-06 (FACT, PR Newswire via search). SRM Concrete partnership (date OPEN) | Probe slump, drum revolutions, water/admixture added, temperature | Vendor platform | Claims: rejected loads −75% (Central Concrete case, vendor, FACT[U]); "cycle times −50%" (Saint-Gobain claim, FACT[U]) |
| **Giatec** (SmartRock, Roomer) | Embedded maturity/temperature sensors; ML strength | Independent (FACT[U]); ">9,000 projects in 85 countries" (vendor claim, FACT[U]) | In-place temperature and maturity | App/cloud | — |
| **Converge** (UK) | Concrete sensors + mix optimisation | Independent; ≈$22.6M round 2025-05-21 (CB Insights, FACT[U]). **Not Hilti:** Hilti bought **Concrete Sensors** (Boston) assets in 2020 (FACT[U]) | Sensors | — | Corrects the brief's "Converge/Hilti" |
| CarbonCure | CO2 injection system + reporting | Independent (FACT[U]) | CO2 dose and credits | Integrates with batch systems (FACT[U]) | §3.o |
| Quadrel | Ready-mix software; adapted Meta's BOxCrete | (FACT, Meta 2026-03-30) | — | — | Shows BO entering commercial mix tools |
| Slabstack; other quoting/pricing tools | Quote and price management | Vendors (FACT[U]) | Quotes, win/loss | Command Alkon partner (FACT[U]) | Project dedup and quote analytics (DR:60) |

**Precast**

| Vendor / product | Category | Owner / status (label) | Notes |
|---|---|---|---|
| Tekla Structures (Trimble) | BIM / precast detailing | Trimble (FACT[U]) | Exports production data to MES (FACT[U]) |
| Allplan Precast (formerly Planbar) | Precast BIM/CAD | Nemetschek group (FACT[U]; renaming not verified) | — |
| Unitechnik (UniCAM master computer, UniControl) | Precast plant MES and automation | **Unitechnik Cieplik & Poppek AG** (Wiehl, DE); owners Cieplik and Poppek (FACT[U], unitechnik.com via search). No Progress Group link found | CAD-CAM to shuttering robots |
| Progress Group (Progress Maschinen & Automation; ebos MES) | Precast machinery and software | Progress Group (FACT[U]) | — |
| Elematic (machinery; ELiPLAN ERP/MES) | Hollow-core and precast machinery | Ownership OPEN (not verified) | — |
| PCI / NPCA standards | QC manuals (PCI MNL-116; NPCA QC Manual 19th ed. effective 2026-02-02) | (DR:52) | 20th ed. NPCA in public comment, Oct 2026 (DR:52) |

**Cement plant**

| Vendor / product | Category | Owner / status (label) |
|---|---|---|
| ABB (800xA, Ability Expert Optimizer, Knowledge Manager) | DCS, APC, data | ABB (FACT) |
| Fuller Technologies (ECS/PXP, QCX, RoboLab) | APC, lab automation, raw-mix | Pacific Avenue (FACT) |
| Siemens (CEMAT V9.0 on PCS 7) | DCS for cement | Siemens (FACT[U]) |
| Rockwell (PlantPAx), Honeywell (Experion), Emerson/AspenTech (DMC3) | DCS/APC | Vendors (FACT[U]); Honeywell corporate separation under way (FACT[U]) |
| **AVEVA PI System** (ex-OSIsoft) | Historian | AVEVA, owned by Schneider Electric (FACT[U]) |
| SAP S/4HANA, Oracle (EBS/Cloud/JDE) | ERP | Vendors (FACT[U]); CRH ERP consolidation to SAP (aggregates DR1:247, FACT[U]) |
| LabWare, STARLIMS | LIMS | Vendors (FACT[U]); STARLIMS ownership OPEN |
| **Thermo Scientific CB Omni Agile** | PGNAA cross-belt analyser: reports LSF, SM, AM, LOI and raw-mix chemistry; 1/2/4 NaI detectors; isotope or neutron-generator source | Thermo Fisher (FACT, datasheet/catalogue via search) |
| Scantech GEOSCAN | PGNAA cross-belt analyser | Scantech (FACT[U]) |
| Malvern Panalytical (Zetium, Axios XRF; Aeris/Empyrean XRD); Bruker (S8 TIGER, D8); Thermo ARL (9900) | Lab XRF/XRD | Vendors (FACT[U]); Malvern Panalytical's parent Spectris was being taken private in 2025 (FACT[U]; status OPEN) |
| thyssenkrupp Polysius (POLAB); Fuller QCX/RoboLab | Robotic sample preparation and analysis | Vendors (FACT[U] / FACT) |
| Carbon Re, Alcemy, Imubit, Petuum | AI layers (§3.b) | §3.b |

**Data and interoperability standards**

| Standard | Scope | Label | FC use (DESIGN) |
|---|---|---|---|
| ASTM C94 ticket fields | Plant, ticket/truck, job, date, quantity, mix ID, time loaded or first mixing, purchaser-requested water with initials, adjustments/revolutions; established discharge limit stated on the ticket (C94-21+) | FACT[U] list; FACT for the time-limit ticket rule | `fconc` ticket schema v1 |
| FHWA e-Ticketing (EDC-6) | Promotes e-ticket best practice and "standardization of ticket content"; implementation plan FHWA-HRT-22-045 (Dec 2021, DOI 10.21949/152173); EDC-6 final report (Apr 2023) | FACT (search excerpts of FHWA documents) | DOT-job ticket export |
| AASHTO provisional practice for Material Delivery Management Systems / e-ticket data dictionary | Planned 2022 publication for aggregate, asphalt and concrete | FACT[U] (FHWA slide deck); **publication status OPEN** | Map when confirmed |
| ISA-95 / IEC 62264 | Enterprise–control integration: levels 0–4, equipment hierarchy, B2MML | FACT[U] | Asset/site hierarchy |
| OPC UA / IEC 62541 | Industrial information modelling and transport | FACT[U] | Read-only historian/DCS access |
| MQTT ISO/IEC 20922:2016; **Sparkplug 3.0 = ISO/IEC 20237:2023** | Pub/sub transport; Sparkplug adds topic namespace, payload encoding and session state | FACT | Telemetry ingest (trucks, sensors) |

**What an overlay can do read-only vs what needs control-system integration** (DR:217–227; DESIGN classification)

| Capability | Read-only overlay? | Needs |
|---|---|---|
| Ticket ↔ invoice ↔ GPS reconciliation; returned-concrete reason codes (DR:105) | Yes | Ticket, ERP, telematics read |
| Project/quote dedup (DR:60) | Yes | CRM/quote read |
| Dispatch *advice* (suggested assignments, ETA, spacing alerts) | Yes, dispatcher-in-the-loop | Dispatch read; optional write-back of *suggestions* via vendor API |
| Mix/QC analytics, f′cr re-optimisation recommendations | Yes | QC/LIMS read; engineer approval and resubmittal workflow (DR:56) |
| Kiln/mill soft sensors and advisory setpoints | Yes, advisory | Historian/LIMS read |
| **Closed-loop kiln/mill setpoints** | **No** | APC layer (EO/PXP/CEMAT) with DCS interlocks, MOC and site safety approval |
| **Truck auto water/admixture dosing** | **No** | In-transit control system (Verifi-type), within ASTM C94 field-water rules |
| Batch weights/recipes | **No** (write) | Batch control (COMMANDbatch, Jonel, …) under plant certification |

### 3.q Digital twins of cement and concrete operations: literature vs reality

| Claim type | What exists (label) | Assessment |
|---|---|---|
| **Visual or 3-D plant twin** | Holcim and Hybird, Switzerland: "first cement plant digital twin", a real-time 3-D virtual model (FACT[U], Holcim/CemNet via search) | Useful for maintenance and navigation; not a predictive process model |
| **APC model "twins"** | Identified MPC models inside ABB EO, Fuller PXP and similar (FACT, vendor) | Real and narrow: local linear dynamics around the operating point; not a world model |
| **Soft-sensor / ML quality twins** | Alcemy, Imubit-in-PXP and Carbon Re (FACT/FACT[U]) | Real; prediction accuracy unpublished |
| **Mechanistic kiln and mill models** | Academic 1-D kiln models (e.g., Mujumdar & Ranade, FACT[U]); CFD of burners and calciners (FACT[U]); Austin PBM mills (FACT[U]) | Research-grade; plant calibration rare in the public domain |
| **Ready-mix fleet twins** | Telematics and in-transit sensing (Command Alkon TrackIt, Verifi) provide state, not counterfactuals (FACT) | State estimation is real; optimisation is mostly heuristic and dispatcher-driven |
| **Precast BIM → MES** | Tekla/Allplan → UniCAM/ebos (FACT[U]) | Real for geometry and production data; schedule optimisation is limited |
| **Company or network twins** | None found that couple plant physics, logistics, market and finance (OPEN; HYPOTHESIS: none exists publicly) | FC's distinguishing lane (DESIGN) |
| **"Autonomous cement plant"** | Marketing language (Petuum "Autopilot", Alcemy "autonomous cement production" strategy, FACT[U]) | Aspirational; DCS interlocks and operators remain |

**Rule for FC (DESIGN).** Call a model a "twin" only if (1) it has a named truth state, (2) it has observation models with published error, (3) it is calibrated against held-out data with published residuals, and (4) it supports counterfactuals. By that bar, today's commercial "twins" are state monitors or local control models.

---

## 4. (r) Recommendation table by gym decision family (DESIGN)

The baseline columns follow the convention in §2: BL-C2 is the competent operator and BL-S the strongest practical baseline. Every family is scored against both on the same sealed seeds.

| Decision family | Truth-model fidelity | Agent-visible tool | Competent baseline (BL-C2) | Strongest baseline (BL-S) | Oracle / known answer |
|---|---|---|---|---|---|
| **Kiln setpoint advice** | L2 four-zone (preheater, calciner, kiln, cooler) heat/mass/chemistry balance; SOPDT dynamics; volatile cycles; emissions mass balances; stochastic feed, fuel and coating disturbances (§3.a.3, §3.b) | Identified MPC model with deliberate plant–model mismatch; heat-balance calculator; free-lime soft sensor with lag and noise | Operator rules and PID: free-lime band, O2 and burning-zone-proxy bands, feed/fuel ratio | MPC plus soft sensor (EO/PXP class) | Heat-balance closure; CaCO3 equilibrium ≈894 °C at 1 atm; Subpart H EF closed form; LLL/NSPS rolling-average arithmetic; **switchback scoring** |
| **AFR blending** | Element-wise volatile cycles (ε, ψ, bypass b), fuel NCV/moisture/Cl/S, NOx/SO2/Hg/HCl balances, build-up hazard (§3.a.2, §3.a.5) | Blend LP/QP with *estimated* ε, ψ; lab fuel analyses | SAR in 0.8–1.2; cap Cl input per t clinker; maximum thermal substitution rate; hold if hot-meal SO3 rises | Chance-constrained blend optimisation (hot-meal Cl/SO3, NOx, Hg) with a cost-of-upset term | Closed-form steady-state circulation K = I/[1 − ψε(1 − b)]; mass-balance closure; fuel CO2 arithmetic |
| **Raw-mix control** | Quarry blocks (aggregates interface) → pre-blending stockpile → raw mill → kiln feed; oxide noise; analyser bias (§3.a.1) | PGNAA cross-belt readings with bias; raw-mill XRF; Bogue and moduli calculator | PI on LSF/SM/AM proportions using analyser feedback | Kalman-estimated stockpile chemistry + QP/MPC blending | Bogue/moduli arithmetic (§3.a.1 example); blend linear-algebra closure |
| **Grinding product schedule** | L1 mill tables (throughput, kWh/t, quality) generated offline from an Austin PBM + separator; sequence-dependent changeovers; TOU power; silo dynamics (§3.c, §3.k) | MILP scheduler with estimated rates | Fixed cycle wheel; grind to order; avoid peak tariff when silos are above target | Rolling-horizon MILP with TOU power and changeover costs | Small instances solved to proven optimality; Bond arithmetic (22.4 → 26.3 kWh/st with EF5) |
| **Silo/terminal replenishment** | Multi-echelon DES; stochastic demand and lead times; silo segregation; working-capital charge (§3.k) | Base-stock and (s, S) calculators; demand forecasts | Reorder point = lead-time demand + z·σ_LT | Echelon base-stock or simulation-optimisation | Newsvendor and base-stock closed forms; Little's-law inventory checks |
| **Vessel/rail scheduling** | Berth and rail DES; charter-party laytime and demurrage; car cycles; river stage and lock outages (DR:93) | MILP with time windows; landed-cost calculator | FCFS berth; fixed car fleet sized at average cycle | MILP (berth + inland) with stochastic arrival scenarios | DR:79 landed-cost arithmetic ($156 vs $182; $198 vs $195); demurrage formula; car-fleet formula |
| **Mix optimisation** | Schindler–Folliard heat + Powers/strength–maturity strength + lot-level cement variability + exposure constraints + EPD GWP (§3.e, §3.f, §3.h) | Optimiser with an *estimated* strength model; public UCI (CC BY 4.0) and BOxCrete (MIT) data; ACI PRC-211.1 calculator | ACI PRC-211.1-22 absolute-volume method + f′cr from plant s | GP-based multi-objective BO (BOxCrete class) with chance-constrained acceptance | Snell 2024 example (4,550 psi) and Table 1; UCI benchmark; BOxCrete dataset; Snell's ≈2% GWP per 100 psi |
| **QC acceptance** | Test process: within-test CV, batch-to-batch variance, curing/handling errors, cores (§3.f) | ACI 318 §26.12 acceptance calculator; CUSUM/Shewhart tools | Shewhart individuals + moving average of 3; f′cr from ACI 301 | CUSUM (mean, range, correlation) with early-age prediction | Acceptance-rule unit tests (f′c ≤ / > 5,000 psi branches); Snell table reproduction |
| **Dispatch** | L2 DES of plant–truck–site; stochastic travel and unload times; HOS rules (§395.1(e)(1), (t), (m)); legal payload by state; discharge limit per order (§3.j) | Dispatch simulator with estimated distributions; ETA model | Priority rule: earliest due order, nearest truck, fixed spacing, site-queue cap | Rolling-horizon CP/MIP (Kinable–Trick LBBD class) + SAA on travel times | Kinable 2014 public instances (bounds and optima); Tzanetos–Blondin 263 real instances (CC BY 4.0); DR:81 fleet arithmetic (25.9 ✓; 45.7 vs DR's 48 ✗) |
| **Pour sequencing** (large and mass pours) | 1-D/2-D finite-difference thermal model with hydration source + delivery DES + weather (Uno) (§3.g, §3.i) | Schmidt calculator; evaporation calculator | Rule-of-thumb adiabatic rise; insulate; pre-cool to keep peak ≤70 °C and ΔT ≤19 °C | Joint optimisation over mix (slag/FA), placement temperature, lift schedule and insulation | Schmidt vs analytic erf solution; stability r ≤ 0.5; ACI 301-20 limits; Uno worked values (0.606 and 1.787 kg/m²/h) |
| **Precast bed scheduling** | Bed and yard DES; maturity-driven release; strand compatibility; cure-temperature cap; crane and truck constraints (§3.l) | CP-SAT/MIP scheduler; maturity calculator | Fixed 24-h cycle per bed; EDD pour order | CP-SAT hybrid flow shop with maturity-predicted release and a contribution-per-bed-day objective | DR:115 arithmetic ($256,500/mo; +$42,750/mo); enumerated tiny instances; Arrhenius t_e example (45.2 h) |
| **Quoting and pricing** | Spatial logit demand over a road network; competitor costs and capacities; IO-calibrated elasticities and freight; entry/exit dynamics (§3.m) | Delivered-cost calculator; own-data demand estimator; public price indices | Cost-plus with zone freight; match the lowest known delivered price | Structural demand estimation + capacity-shadow-price delivered pricing + SSNIP sanity harness | Salop/Hotelling closed forms; FRR elasticity envelope (−0.8 to −2.1); Miller–Osborne $0.46/t-mile; antitrust-firewall tests (no rival non-public data) |
| **Project dedup** | Generator of a project graph with many quote records per physical project (DR:60); noisy names, addresses and dates | Entity-resolution toolkit (blocking, string similarity, geocoding) | Exact/fuzzy name + address match | Probabilistic record linkage (Fellegi–Sunter 1969, *JASA*, FACT[U]) + graph clustering with project-level priors | Synthetic ground-truth clusters → pairwise and cluster F1 |
| **Maintenance** | Competing-risk proportional hazards with covariates and latent degradation; CMMS-grade observation model (§3.n) | Weibull/PH fitting tool; shell-scanner and vibration feeds | OEM-interval PM + shell hot-spot rules | Condition-based maintenance + joint maintenance–production–inventory plan | Weibull MLE recovering known (β, η); age-replacement closed form |
| **Capital** | Multi-year world with regime objects (GHGRP status, 45Q, DOE awards, NESHAP), replacement-cost economics, entry/exit (§3.m, §3.o) | NPV and real-options calculator; public cost anchors | Deterministic NPV at WACC on a base scenario | Stochastic real options / approximate DP on investment timing, using FRR investment and entry costs as priors | DR:123 EBITDA arithmetic ($55.5M; ≈$49/t); FRR $171/t capacity cost; NPV closed forms |

---

## 5. Design implications (DESIGN)

### 5.1 Fidelity ladder per subsystem

| Subsystem | L0 | **L1 (default)** | L2 (hard mode / calibration) | L3 (offline reference) |
|---|---|---|---|---|
| Raw mix and kiln | Fixed clinker factor, fixed GJ/t | Moduli and Bogue with substitution; burnability free lime; volatile cycles at steady state | Four-zone dynamic balance; calcination kinetics; cooler model | CFD (burner, calciner) |
| Emissions | Fixed EFs | Mass balance + control-efficiency curves; rolling-average compliance | Hg cycle with raw-mill on/off; SNCR temperature window | Kinetic NOx |
| Grinding | Fixed kWh/t | Calibrated mill tables (Blaine → tph, kWh/t, PSD n) | Austin PBM + Tromp separator | DEM |
| Cement quality | Fixed strength | Latent lot strength + phase/PSD regression | Hydration-model-derived strength | GEMS, VCCTL |
| Concrete properties | Fixed strength gain | Schindler–Folliard + maturity + Powers strength; ACI 209 creep | B4 / MC2010 creep; 2-D thermal | ConcreteWorks; 4C |
| Durability | Exposure-class lookup | erfc chloride, √t carbonation, lognormal parameters | fib B34 reliability | Life-365 online |
| Dispatch | Fleet formula | Queue surrogates (Allen–Cunneen) + legal payload | DES with stochastic travel and HOS | — |
| Supply chain | Annual LP | Weekly MILP-consistent DES | Stochastic multi-echelon | — |
| Precast | Bed-day contribution | DES with maturity release | CP-SAT-consistent detailed DES | — |
| Market | Salop/Hotelling | Spatial logit + capacity + qualification gating | Dynamic oligopoly (Ryan/FRR-style entry and investment) | — |

### 5.2 Calibration programme (DESIGN; TARGETs)

1. **Kiln.** Fit zone-model loss terms so that simulated GJ/t spans the benchmark range of ≈2.9–6.6 by kiln type (§3.a.3). **TARGET:** heat-balance closure error < 0.5%.
2. **CO2.** Simulated EF_cli must lie within ±3% of Subpart H's closed form for the realised clinker CaO/MgO (TARGET).
3. **Acceptance.** FC's f′cr function reproduces Snell Table 1 within ±10 psi (TARGET). The acceptance-rule simulator reproduces the theoretical ≈1% failure rate of the 2.33 branch when f′cr is set exactly (HYPOTHESIS; test by Monte Carlo with 10⁶ draws).
4. **Dispatch.** Replay the Tzanetos–Blondin instances. **TARGET:** BL-S within 5% of the Kinable–Trick-class optimum on solvable Kinable instances.
5. **Market.** Implied elasticities fall in [−0.8, −2.1]. The 75th-percentile truck shipment distance is ≈110 miles in inland archetypes (FRR-WP). Freight per tonne-mile is within ×2 of Miller–Osborne after deflation (OPEN: the deflator).
6. **Hydration.** Adiabatic curves from FC's Schindler–Folliard implementation should match ConcreteWorks outputs for three reference mixes within ±2 °C peak (TARGET; ConcreteWorks run offline by a human, given its EULA).
7. **Publish all residuals** as gym metadata, consistent with honest scoring (DESIGN, sibling convention).

### 5.3 Standards and regulation registry (DESIGN)

Every standard and rule is a versioned record:
- `(id, edition, status: active|historical|proposed, effective_date, source_url, verified_on)`.

Examples:
- ASTM C94/C94M-26d (active 2026-10-22), C94-21 (history of the time-limit change);
- ACI 318-19 / 318-25; ACI SPEC-301-20; ACI PRC-211.1-22;
- ASTM C1778-25; C1798/C1798M-24;
- GHGRP Subpart H (codified; proposed rescission);
- NESHAP LLL; NSPS F;
- 49 CFR 395.1(e)(1)/(m)/(t);
- 45Q (OBBBA).

Agents query the registry. Truth enforces the edition in force for the scenario date. This prevents the error DR:101 warns about: copying legacy guidance.

---

## 6. Corrections to DR, risks, OPEN items and verification backlog

### 6.1 Corrections and refinements to the owner's deep research

| DR line | DR says | R7 finding | Label |
|---|---|---|---|
| DR:101 | C94/C94M-26d active since 2026-10-22; "NRMCA's 2026 guidance states that the old universal 90-minute limitation has been removed" | Correct that it is gone and that 26d is active (FACT). The removal dates to **C94-21** (FACT); the 300-revolution default was gone as a fixed universal limit by C94-17 (FACT[U]). The 26a–26d changes are unverified (OPEN) | FACT / OPEN |
| DR:149 | DOE awards for Brimstone ($189M), Sublime ($86.9M), Lebec and Mitchell (up to $500M each), Roanoke ($61.7M), Summit (selection) | **Four of six terminated on 2025-05-30** (Brimstone, Sublime $87M, National Cement/Lebec, Heidelberg/Mitchell). Roanoke and Summit ($215.6M) unresolved (FACT, Trellis). Sublime paused Holyoke (FACT[U]) | FACT |
| DR:81 | Second fleet case "roughly 48 trucks" | Inputs give **45.7** (derived); 48 only with an unstated ≈5% spare factor | derived |
| DR:223 | "ABB and Alcemy announced a 2026 integration effort" | It is an **MoU** to explore integration; no product or results yet (FACT) | FACT |
| DR:133 | RY2025 GHGRP deadline extended to 2027-03-10; rescission proposed, not final | **Confirmed** (FACT: CRS 2026-09-11; EPA interim final rule) | FACT |
| DR:223 | Command Alkon stack | Add the Francisco Partners/Heidelberg ownership change (FACT) | FACT |
| (brief) | "Converge/Hilti" | Hilti acquired *Concrete Sensors* (2020), not Converge (FACT[U]) | FACT[U] |
| (brief) | "158 °F max" mass-concrete limit | ACI 301-20 prints **160 °F (70 °C)**; 158 °F is the exact conversion (FACT) | FACT |
| (brief) | "Meta … with Amrize/Ozinga" | BOxCrete partners: Amrize, UIUC, Mortenson, Quadrel. Ozinga appears in a separate Meta generative-AI paper (FACT / FACT[U]) | FACT |

### 6.2 Modelling traps

1. **Bogue as truth.** Using Bogue phases as true mineralogy hides ≈5–10% alite bias (§3.a.1). Truth must carry phases.
2. **Vendor percentages as truth.** APC and AI claims are priors, never calibration targets (§3.b).
3. **Global discharge limit.** Treating 90 min/300 rev as a physical law. It is a contract term (§1 finding 1).
4. **Ignoring the variance → binder → CO2 coupling.** Optimising mean strength alone misses the ≈2.7–4.7% GWP per 100 psi of s (§3.d).
5. **Units.** °F vs °C limits (158 vs 160), kWh/st vs kWh/t in Bond, psi vs MPa in acceptance. Use typed units (§2).
6. **Single-agent pricing in a multi-firm world** without the firewall (§3.m).
7. **Static IO analysis.** Ryan shows that static welfare analysis gets the sign wrong for incumbents. Capital decisions need dynamic entry and exit (§3.m).
8. **Public ML data as truth.** UCI and BOxCrete are agent-visible. The sealed truth must differ (§3.f).

### 6.3 Top OPEN items, with suggested tests

| # | OPEN item | Why it matters | Suggested resolution or test |
|---|---|---|---|
| 1 | Exact C94/C94M-26d text: the 26a→26d changes; required vs optional ticket fields; the work item moving revolution/time reporting to optional | Ticket schema and dispute logic | Buy or obtain C94-26d plus the ASTM redline when available; diff against C94-21 |
| 2 | Independent controlled evidence for cement APC/AI savings | Sets priors for agent-vs-BL-S effect sizes | Seek peer-reviewed switchback studies (ECRA, VDZ, academic); otherwise run FC's own sealed switchback benchmark and publish it |
| 3 | Plant-level ε/ψ volatility parameters and US kiln heat-consumption distribution (PCA, GCCA GNR, ENERGY STAR EPI) | AFR truth model; kiln calibration | Obtain GNR US figures and the ENERGY STAR EPI documentation; literature search for published hot-meal mass balances |
| 4 | Final status of the GHGRP rescission (Subpart H) and of the 45Q MRV pathway; Roanoke and Summit DOE projects; Leilac-2 status | Regime objects for capital decisions | Monitor the Federal Register and DOE OCED pages; re-verify quarterly |
| 5 | Licences: ConcreteWorks EULA, Life-365 online terms, GEMS and CEMDATA18 terms, legacy NIST CEMHYD3D | Whether they can run as CI cross-checks | Read the EULAs and terms; until then treat them as human-run L3 only |
| 6 | Ryan (2012) parameter tables (demand elasticity, cost function, investment costs pre/post-1990) | Second calibration source after FRR | Retrieve the published paper or replication files |
| 7 | Miller–Osborne dollar-year for $0.46/t-mile; Miller–Osborne–Sheu pass-through rates | Freight and cost pass-through calibration | Retrieve the paper |
| 8 | State mixer-truck weight exemptions beyond Texas | Legal payload per state | Build the per-state table jointly with franken_aggregates |
| 9 | Cement-specific production-planning MILP benchmarks | Oracles for grinding and kiln campaigns | None found; FC publishes its own instance set |
| 10 | Fero Labs and Basetwo cement deployments; Petuum's current cement activity | Vendor landscape completeness | Targeted vendor search; primary press releases |
| 11 | ACI 318-25 §26.12 changes; PCI MNL-116 accelerated-curing temperature limit | Acceptance logic edition; precast cure cap | Obtain the 318-25 text and MNL-116 |
| 12 | CSI/GCCA protocol successor to v3.0 (2011), if any | Reporting method edition | Check the GCCA site |

### 6.4 Verification backlog (FACT[U] → FACT)

The equation constants to re-read from the primary source before pinning them as oracles:
- Schindler–Folliard (DOI 10.14359/14246);
- Fundal burnability;
- Life-365 D₂₈ and m;
- ACI 209R-92 a/b;
- ACI 318 E_c and exposure-class tables;
- ACI 301 k-factors and the no-record table;
- Roussel slump;
- Kaplan pumping;
- Uno evaporation;
- Austin PBM forms;
- Tromp forms;
- GHGRP Table C-1 fuel factors.

The vendor and ownership facts to re-check against primary releases:
- Marcotte, Digital Fleet and C60 (Command Alkon);
- Maturix (Saint-Gobain);
- Converge funding;
- Spectris/Malvern Panalytical ownership;
- STARLIMS ownership;
- Elematic ownership;
- Allplan Precast naming;
- the AVEVA and AspenTech parent companies.

---

## 7. Evidence rows

| tmp-id | statement | anchor | label |
|---|---|---|---|
| R7-E001 | ASTM lists C94/C94M-26d as Active, last updated 2026-10-22. | https://store.astm.org/c0094_c0094m-26d.html | FACT |
| R7-E002 | C94/C94M-21 removed the 1½-hour time limit to discharge; the purchaser may state a limit, otherwise the producer should establish one. | https://www.naylornetwork.com/nrc-nwl/articles/print.asp?aid=672559 | FACT |
| R7-E003 | C94/C94M-21 requires the established time limit to be stated on the delivery ticket. | same as R7-E002 | FACT |
| R7-E004 | A 300-revolution default appears in earlier C94 editions (e.g., C94-09) and does not apply as a fixed universal limit in C94-17/17a. | https://open-exam-prep.com/study-guides/icc-reinforced-concrete-inspector/mix-batching/astm-c94-batch-tickets | FACT[U] |
| R7-E005 | An ASTM work item proposes moving reporting of the revolution and time limit on the ticket from mandatory to optional. | ASTM work-item listing (wk88829) via search; page returned 403 | FACT[U] |
| R7-E006 | DR:101 attributes the removal of the 90-minute limit to the 2026 edition/guidance; the substantive change dates from C94-21. | DR:101 vs R7-E002 | FACT |
| R7-E007 | ASTM C1798/C1798M-24 (returned fresh concrete for use in a new batch) is Active, last updated 2024-06-27, and does not itself grant permission to reuse. | https://store.astm.org/c1798_c1798m-24.html | FACT |
| R7-E008 | ABB and Alcemy signed an MoU (late April 2026) to integrate Alcemy's predictive quality software with ABB automation and process control. | https://www.abb.com/global/en/news/135287/abb-and-alcemy-collaborate-to-bring-ai-driven-quality-control-to-cement-production (search excerpt) | FACT |
| R7-E009 | In the ABB–Alcemy concept, Alcemy reads data from ABB Knowledge Manager and sends setpoints back to ABB Ability Expert Optimizer. | same as R7-E008; https://www.automation.com/article/abb-alcemy-ai-driven-quality-control-cement-production | FACT |
| R7-E010 | The ABB–Alcemy announcement contains no performance figures or customer deployments. | same as R7-E008 | FACT |
| R7-E011 | ABB reports a 3% kiln thermal-energy reduction and ≈70% fewer operator manual operations at Tokuyama. | https://new.abb.com/news/detail/106369 (search excerpt) | FACT |
| R7-E012 | ABB reports a 2.2% specific-heat-consumption reduction at Nippon Steel Muroran, from a with/without evaluation. | https://new.abb.com/news/detail/137585 (search excerpt) | FACT |
| R7-E013 | ABB reports a 2–3% thermal-energy improvement at Bursa Çimento with MPC kiln control. | https://new.abb.com/cement/references/mpc-based-solution-for-advanced-kiln-control-at-bursa-cimento-plant (search excerpt) | FACT |
| R7-E014 | Carbon Re + ABB EO at Heidelberg Mokra: fuel-cost index −4.1%, fuel CO2 −4.5 kg/t clinker (−2%), C3S variance −33%, heat −2.2%, in a one-month-on/one-month-off test. | https://www.enterprise.cam.ac.uk/news/heidelberg-materials-adopts-carbon-res-ai-and-abb-ability-for-improved-kiln-operations/ (via search) | FACT[U] |
| R7-E015 | Holcim reports that Plants of Tomorrow has more than 2,100 deployments and more than CHF 80M annualised savings. | https://holcim.com/who-we-are/our-stories/driving-decarbonization-our-plants-of-tomorrow (via search) | FACT[U] |
| R7-E016 | Pacific Avenue Capital Partners completed its acquisition of FLSmidth Cement on 2025-10-31; the business operates as Fuller Technologies. | https://www.globenewswire.com/news-release/2025/10/31/3178146/0/en/FLSmidth-closes-the-sale-of-the-Cement-business-to-Pacific-Avenue-Capital-Partners.html (search excerpt) | FACT |
| R7-E017 | Fuller markets ECS/ProcessExpert (PXP) APC with claims of up to 2–5% production gain and fuel/energy cut. | https://www.fuller-technologies.com/products/ecs-processexpert-advanced-process-control-software (search excerpt) | FACT |
| R7-E018 | Fuller's 2026 Imubit partnership feeds AI soft-sensor predictions (e.g., free lime, Blaine) into PXP. | https://www.fuller-technologies.com/files/ai-powered-soft-sensors-fullers-strategic-partnership-with-imubit.pdf (search excerpt) | FACT |
| R7-E019 | Fuller's QCX suite v9.1 includes instrument drivers and LIMS integration; modules include RoboLab and BlendExpert. | https://www.fuller-technologies.com/cement-hub/posts/leading-automation-and-quality-software-just-got-better (search excerpt) | FACT |
| R7-E020 | Siemens CEMAT's latest version found is V9.0 (with an SP1 upgrade), built on SIMATIC PCS 7. | https://www.siemens.com/us/en/industries/cement-industry/automation.html (search excerpt) | FACT[U] |
| R7-E021 | Petuum announced in 2019 a global agreement with Cemex to deploy its Industrial AI Autopilot in cement plants. | https://globalcement.com/news/item/8992-cemex-strikes-deal-with-petuum-to-implement-autopilot-software-at-plants-worldwide (via search) | FACT[U] |
| R7-E022 | Francisco Partners agreed on 2026-08-04 to acquire a majority stake in Command Alkon from Thoma Bravo; close expected in H2 2026. | https://www.thomabravo.com/press-releases/command-alkon-announces-acquisition-by-francisco-partners-from-thoma-bravo | FACT |
| R7-E023 | Heidelberg Materials retains a significant minority stake in Command Alkon. | same as R7-E022 | FACT |
| R7-E024 | Command Alkon technology is used in more than 14,000 plants in more than 80 countries; products include Command Cloud, Batch AI and Command Intelligence. | same as R7-E022 | FACT |
| R7-E025 | Command Alkon acquired analytics start-up C60 (announced 2026-11-04), after buying Digital Fleet (2025) and Marcotte Systems (2024). | https://dealroom.co/news/169687-command-alkon-buys-analytics-startup-c60-to-plug-margin-leaks-for-concre (via search) | FACT[U] |
| R7-E026 | Verifi in-transit concrete management is part of Saint-Gobain. | https://back-verifi.saint-gobain.com/press/verifi-and-srm-concrete-partnership (via search) | FACT |
| R7-E027 | Saint-Gobain acquired Maturix (wireless curing sensors) in June 2025 to combine with Verifi. | https://www.prnewswire.com/no/pressemeldinger/saint-gobain-enhances-its-digital-construction-chemicals-platform-with-the-acquisition-of-maturix-302486412.html (via search) | FACT |
| R7-E028 | Hilti acquired the assets of Boston-based Concrete Sensors in 2020; Converge is a separate UK company. | https://www.prnewswire.com/news-releases/hilti-expands-smart-product-offering-with-acquisition-of-assets-of-concrete-technology-startup-further-builds-on-the-efficiency-promise-of-end-to-end-connected-jobsites-301021582.html (via search) | FACT[U] |
| R7-E029 | Meta's BOxCrete is released under the MIT licence in facebookresearch/SustainableConcrete. | https://github.com/facebookresearch/SustainableConcrete (GitHub API licence MIT) | FACT |
| R7-E030 | BOxCrete uses Gaussian-process regression for strength curves and slump, with multi-objective Bayesian optimisation of strength vs GWP. | repo README; https://arxiv.org/abs/2603.21525 | FACT |
| R7-E031 | The BOxCrete dataset covers 123 mixtures (69 mortar, 54 concrete) with 533 measurements at 1–28 days; reported R² 0.94 and RMSE 0.69 ksi. | https://arxiv.org/abs/2603.21525 (via search) | FACT[U] |
| R7-E032 | BOxCrete was released alongside the 2026 ACI Spring Convention; partners include Amrize, UIUC, Mortenson and Quadrel. | https://engineering.fb.com/2026/03/30/data-center-engineering/ai-for-american-produced-cement-and-concrete/ | FACT |
| R7-E033 | The Rosemount MN data-centre mix reached full structural strength 43% faster than the original formula and reduced cracking risk by nearly 10%. | same as R7-E032 | FACT |
| R7-E034 | Ozinga Ready Mix appears as the field-mix supplier in a separate Meta research paper using semi-supervised generative AI. | https://research.facebook.com/file/1179166475989179/Accelerated-Design-and-Deployment-of-Low-Carbon-Concrete-for-Data-Centers.pdf (via search) | FACT[U] |
| R7-E035 | The UCI Concrete Compressive Strength dataset has 1,030 instances, 8 inputs and 1 output, and is licensed CC BY 4.0 (DOI 10.24432/C5PK67). | https://archive.ics.uci.edu/dataset/165/concrete+compressive+strength | FACT |
| R7-E036 | GHGRP Eq. H-3: EF_cli = (CaO − ncCaO)·0.785 + (MgO − ncMgO)·1.092. | https://www.law.cornell.edu/cfr/text/40/98.83 | FACT |
| R7-E037 | GHGRP subpart H default TOC is 0.2% of total raw-material weight. | same as R7-E036 | FACT |
| R7-E038 | Kilns under 40 CFR 98.83(a), or electing (c), must use a CO2 CEMS under the Tier 4 methodology. | same as R7-E036 | FACT |
| R7-E039 | CSI Protocol v3 default clinker emission factor is 525 kg CO2/t clinker. | https://docs.wbcsd.org/2011/05/CSI-CO2-Protocol.pdf | FACT |
| R7-E040 | CSI Protocol v3 defaults: raw meal : clinker 1.55; TOC 0.2%. | same as R7-E039 | FACT |
| R7-E041 | CSI Protocol v3 gives the CKD calcination degree d = 1 − f_CO2,CKD(1 − f_CO2,RM)/[(1 − f_CO2,CKD)·f_CO2,RM], with default d = 0 for dry kilns. | same as R7-E039 | FACT |
| R7-E042 | 65% CaO and 2% MgO with no non-carbonate fraction gives EF_cli = 0.532 t CO2/t clinker. | derived from R7-E036 | FACT |
| R7-E043 | EPA proposed on 2025-09-16 to remove reporting obligations for 46 of 47 GHGRP source categories, including subpart H. | https://www.govinfo.gov/content/pkg/FR-2025-09-16/html/2025-17923.htm (via search); CRS R49348 | FACT |
| R7-E044 | As of CRS R49348 (2026-09-11), no further GHGRP actions had been published; the proposal was not final. | https://www.everycrsreport.com/files/2026-09-11_R49348_53e40e685a6ba4ffb36564d91c34868993d79ff5.html | FACT |
| R7-E045 | A February 2026 final rule extended the RY2025 GHGRP deadline from 2026-03-31 to 2026-10-30. | same as R7-E044 | FACT |
| R7-E046 | An interim final rule further extended the RY2025 deadline to 2027-03-10. | https://www.epa.gov/system/files/documents/2026-10/ry2025_reporting_deadline_extension_prepub.pdf (via search) | FACT |
| R7-E047 | NESHAP LLL existing-kiln limits: PM 0.07 lb/t clinker; Hg 55 lb/MM t clinker; THC 24 ppmvd; HCl 3 ppmvd; D/F 0.2 ng/dscm TEQ. | https://www.law.cornell.edu/cfr/text/40/63.1343 | FACT |
| R7-E048 | NESHAP LLL new-kiln limits: PM 0.02 lb/t clinker; Hg 21 lb/MM t clinker. | same as R7-E047 | FACT |
| R7-E049 | Under LLL the D/F limit is 0.40 ng/dscm if the PM-control-device inlet averages ≤400 °F during testing. | same as R7-E047 | FACT |
| R7-E050 | NSPS Subpart F kilns started after 2008-06-16: NOx 1.50 lb/t clinker and SO2 0.4 lb/t clinker (or 90% reduction), 30-operating-day rolling averages. | https://www.law.cornell.edu/cfr/text/40/60.62 | FACT |
| R7-E051 | ACI 318-19 §26.12.3.1: every average of three consecutive strength tests must be ≥ f′c. | https://www.concrete.org/frequentlyaskedquestions.aspx?faqid=13 | FACT |
| R7-E052 | ACI 318-19: no test may fall below f′c by more than 500 psi (f′c ≤ 5,000 psi) or by more than 10% of f′c (f′c > 5,000 psi). | same as R7-E051 | FACT |
| R7-E053 | ACI SPEC-301-20 Table 4.2.3.3(a): f′cr = max(f′c + 1.34ks, f′c + 2.33ks − 500) for f′c ≤ 5,000 psi; 0.90f′c + 2.33ks for f′c > 5,000 psi. | Snell 2024, https://nrmca.org/wp-content/uploads/CI4611Snell.pdf | FACT |
| R7-E054 | Worked example: f′c = 4,000 psi, s = 412 psi, k = 1.0 → f′cr = 4,550 psi (the 1.34 branch governs). | same as R7-E053 | FACT |
| R7-E055 | Snell 2024 Table 1: s = 350/450/550/650/750/1,200/1,500 psi → f′cr = 4,470/4,600/4,780/5,020/5,250/6,300/7,000 psi at f′c = 4,000. | same as R7-E053 | FACT |
| R7-E056 | Every 100 psi increase in average strength contributes about a 2% increase in embodied carbon (NRMCA industry LCA basis). | same as R7-E053 | FACT |
| R7-E057 | The ACI 301-20 equations target ≈99% likelihood of meeting the ACI 318 acceptance criteria. | same as R7-E053 | FACT |
| R7-E058 | Required-average-strength k factors for fewer than 30 tests: 15 → 1.16, 20 → 1.08, 25 → 1.03. | ACI SPEC-301-20 Table 4.2.3.3(a)2 (not read) | FACT[U] |
| R7-E059 | No-record f′cr: f′c < 3,000 → +1,000; 3,000–5,000 → +1,200; > 5,000 → 1.10f′c + 700 psi. | ACI SPEC-301-20 Table 4.2.3.3(b) (not read) | FACT[U] |
| R7-E060 | ACI SPEC-301-20 mass concrete: maximum temperature 160 °F (70 °C); maximum centre-to-surface difference 35 °F (19 °C). | https://www.concrete.org/frequentlyaskedquestions.aspx?faqid=12 | FACT |
| R7-E061 | ACI states the maximum-temperature limit guards against DEF and the ΔT limit against thermal cracking. | https://concrete.org/tools/frequentlyaskedquestions.aspx?faqid=889 (via search) | FACT |
| R7-E062 | ACI PRC-211.1-22 supersedes ACI 211.1-91(09); adopted and published July 2022; absolute-volume method. | https://www.concrete.org/Portals/0/Files/PDF/Previews/211.1-22_preview.pdf (via search) | FACT |
| R7-E063 | 49 CFR 395.1(e)(1) short-haul: 150 air-mile radius, release within 14 consecutive hours, 10 h off, 6-month time records. | https://www.law.cornell.edu/cfr/text/49/395.1 | FACT |
| R7-E064 | 49 CFR 395.1(t): a ready-mixed concrete delivery driver may count ≥30 min of waiting with the vehicle at a job site or terminal toward the 30-minute break, if no other work is done. | same as R7-E063 | FACT |
| R7-E065 | 49 CFR 395.1(m): drivers primarily transporting construction materials may end a 7/8-day period with a 24-hour off-duty restart. | same as R7-E063 | FACT |
| R7-E066 | The 2020 HOS rule extended the short-haul radius from 100 to 150 air-miles and the duty period from 12 to 14 hours. | https://www.federalregister.gov/documents/2020/06/01/2020-11469/hours-of-service-of-drivers (via search) | FACT |
| R7-E067 | TxDMV's annual ready-mixed concrete truck permit allows up to 10% over the §622.012(a) axle limits if gross weight is ≤69,000 lb. | https://prod-origin.txdmv.gov:443/motor-carriers/oversize-weight-permits/rmct-permit (via search) | FACT[U] |
| R7-E068 | FRR (2014 WP) estimate the cement demand elasticity at −2.03 (IV, market fixed effects), varying −0.9 to −2.0 with covariates. | https://escholarship.org/content/qt8sr365bp/qt8sr365bp.pdf | FACT |
| R7-E069 | FRR estimate the import supply elasticity at 2.47 (SE 1.64); EPA's analysis assumed 3.94. | same as R7-E068 | FACT |
| R7-E070 | FRR estimate baseline marginal cost of $47/t cement vs an average price of $75/t (37% gross margin), with capacity costs binding at 87% of capacity. | same as R7-E068 | FACT |
| R7-E071 | FRR estimate capacity investment cost at $171/t (SE 55); entry fixed-cost mean $75.0M (SD $27.9M); adjustment fixed-cost mean $48.5M (SD $28.5M). | same as R7-E068 | FACT |
| R7-E072 | FRR: all four market-based CO2 policy designs reduce welfare at SCC below $40/t; auction/tax losses are $18B at $30/t. | same as R7-E068 | FACT |
| R7-E073 | FRR: output-based updating and border-tax regimes are welfare-improving at $38/t CO2. | same as R7-E068 | FACT |
| R7-E074 | FRR (citing Miller & Osborne): 75% of domestically produced cement is shipped less than 110 miles. | same as R7-E068 | FACT |
| R7-E075 | FRR plant-market emission rates range from about 0.93 to 1.16 t CO2/t cement. | same as R7-E068 (Table 1 excerpt) | FACT |
| R7-E076 | Miller & Osborne (2014): transport costs of about $0.46 per tonne-mile rationalise the US Southwest cement data. | https://econpapers.repec.org/RePEc:bla:randje:v:45:y:2014:i:2:p:221-247 | FACT |
| R7-E077 | Miller & Osborne (2014): disallowing spatial price discrimination would create $30M/yr in consumer surplus. | same as R7-E076 | FACT |
| R7-E078 | Ryan (2012): the 1990 CAAA increased sunk entry costs, costing $810M–$3.2B in product-market surplus. | https://econometricsociety.org/publications/econometrica/2012/05/01/costs-environmental-regulation-concentrated-industry (via search) | FACT |
| R7-E079 | Ryan (2012) uses the two-step Bajari–Benkard–Levin (2007) estimator. | same as R7-E078 | FACT |
| R7-E080 | Jans & Rosenbaum (1997) estimate a US cement demand elasticity of −0.81 (as cited by FRR). | same as R7-E068 | FACT |
| R7-E081 | *FTC v. Cement Institute*, 333 U.S. 683 (1948), condemned the cement industry's multiple basing-point pricing system. | canonical citation (not re-read) | FACT[U] |
| R7-E082 | The Ninth Circuit affirmed dismissal in *Gibson v. Cendyn* on 2025-08-15, the first appellate ruling on algorithmic-pricing §1 claims. | https://www.bakermckenzie.com/en/insight/publications/alerts/2025/08/united-states-ninth-circuit-on-algorithmic-pricing (via search) | FACT |
| R7-E083 | A federal judge in North Carolina approved the DOJ–RealPage settlement (reported 2026-05-19); RealPage stops using non-public competitor data. | https://www.law360.com/real-estate-authority/articles/2479431 (via search) | FACT[U] |
| R7-E084 | DOJ consent judgments with landlords Greystar (approved early March 2026) and LivCor (July 2026) were entered. | Law360 articles 2447822 and 2496152 (via search) | FACT[U] |
| R7-E085 | DOE terminated 24 OCED awards worth about $3.7B on 2025-05-30. | https://www.canarymedia.com/articles/clean-industry/trump-cut-funding-oced (via search) | FACT |
| R7-E086 | Cancelled cement awards: Brimstone (up to $189M), Sublime ($87M), National Cement (Lebec, $500M), Heidelberg Materials (Mitchell IN, up to $500M). | https://trellis.net/article/low-carbon-cement-startups-lose-federal-funding/ | FACT |
| R7-E087 | Roanoke Cement (up to $61.7M) and Summit Materials (up to $215.6M, under negotiation) were not cancelled; their fate was unclear. | same as R7-E086 | FACT |
| R7-E088 | Sublime paused its Holyoke demonstration and cut 10% of its workforce in December 2025. | https://www.spglobal.com/energy/en/news-research/latest-news/fertilizers/121125-us-cement-maker-sublime-systems-pauses-holyoke-plant-after-losing-federal-grant (via search) | FACT[U] |
| R7-E089 | Heidelberg inaugurated Brevik CCS on 2025-06-18, the cement industry's first industrial-scale CCS; ≈400 kt CO2/yr, ≈50% of plant emissions. | https://www.heidelbergmaterials.com/en/pr-2025-06-18 (via search) | FACT[U] |
| R7-E090 | The OBBBA (signed 2025-07-04) preserved 45Q and transferability; point-source storage $85/t, DAC $180/t. | https://www.globalccsinstitute.com/u-s-preserves-and-increases-45q-credit-in-one-big-beautiful-bill-act/ (via search) | FACT[U] |
| R7-E091 | Under the OBBBA, 45Q applies to facilities beginning construction before 2033, with inflation indexing from 2027. | https://www.kirkland.com/publications/kirkland-alert/2025/08/one-big-beautiful-bill-act-brings-big-changes-to-green-energy-tax-credits (via search) | FACT[U] |
| R7-E092 | NRMCA released NSF 1112-26, the Concrete PCR Version 3, as the basis for its member industry-average EPD. | https://d2evkimvhatqav.cloudfront.net/documents/PCR-Product-Category-Rules/NSF-1112-26.pdf (via search) | FACT[U] |
| R7-E093 | The NA cement PCR is Smart EPD Part B 1000-010 v4.0 (2025-07-02); PCA's industry-average cement EPDs are extended to July 2027. | https://www.cement.org/sustainability/pcr-epds (via search) | FACT[U] |
| R7-E094 | CarbonCure states that mineralisation enables ≈4% cement reduction with equivalent performance in ≈95% of cases, with more than 250 cement systems assessed since 2023. | https://www.carboncure.com/wp-content/uploads/2026/07/World-Cement-Article-by-CarbonCures-Dean-Forgeron-June-2026-.pdf (via search) | FACT |
| R7-E095 | Blue Planet executed a master service contract with Hargrove Engineers & Constructors in January 2026. | https://www.businesswire.com/news/home/20260127865405/en/Blue-Planet-and-Hargrove-Execute-Master-Service-Contract (via search) | FACT[U] |
| R7-E096 | Stutzman (2014) reports 1σ Bogue uncertainties of ≈9.6% (alite, belite), 2.2% (aluminate) and 1.4% (ferrite), mainly from imprecise Bogue constants. | https://www.nist.gov/node/568706 (via search) | FACT[U] |
| R7-E097 | A review found Bogue-calculated alite 7.4% lower and belite 5.3% higher on average than measured. | https://pmc.ncbi.nlm.nih.gov/articles/PMC8401079 (via search) | FACT[U] |
| R7-E098 | Bogue on CaO 64.0, SiO2 21.0, Al2O3 5.5, Fe2O3 3.0, SO3 2.5 gives C3S 52.57, C2S 20.54, C3A 9.50, C4AF 9.13; LSF 95.18, SM 2.471, AM 1.833. | derived; Bogue/LSF forms per ASTM C150 Annex A1 and Taylor 1997 | FACT[U] |
| R7-E099 | Best-practice precalciner kilns reach ≈3,300 MJ/t clinker; old wet kilns use up to 85% more energy. | https://lowcarboneconomy.cembureau.eu/?p=805 (via search) | FACT[U] |
| R7-E100 | NRCan's benchmark lists wet kilns at 6.0 GJ/t and a 15-plant Canadian average of 4.69 GJ/t (range 3.68–6.87). | https://prod-natural-resources.azure.cloud.nrcan-rncan.gc.ca/sites/nrcan/files/oee/pdf/publications/industrial/BenchmCement_e.pdf (via search) | FACT[U] |
| R7-E101 | The Thermo Scientific CB Omni Agile PGNAA analyser reports LSF, SM, AM, LOI and raw-mix chemistry for cement raw-mix control. | https://documents.thermofisher.com/TFS-Assets/CAD/Datasheets/thermo-scientific-cb-omni-agile-ds1703-en.pdf (via search) | FACT |
| R7-E102 | CEMDATA18 is freely downloadable from Empa in GEM-Selektor and PHREEQC formats, valid ≈0–100 °C. | https://www.empa.ch/cemdata (via search) | FACT[U] |
| R7-E103 | VCCTL (Python/GTK3) is on GitHub under an MIT-style licence, © 2020–present Jeffrey W. Bullard. | https://github.com/jwbullard/VCCTL (LICENSE.md read) | FACT |
| R7-E104 | ConcreteWorks is a free stand-alone Windows application from TxDOT research; installers present a EULA. | https://library.ctr.utexas.edu/hostedpdfs/txdot/psr/0-4563.pdf; Iowa DOT manual (via search) | FACT[U] |
| R7-E105 | Life-365 now offers an online version of its application; the site shows "© Copyright Life-365™. All Rights Reserved." | http://www.life-365.org/ | FACT |
| R7-E106 | Life-365 consortium members include NRMCA, the Slag Cement Association, the Silica Fume Association, Chryso, Euclid, Master Builders Solutions and Sika. | same as R7-E105 (logo links) | FACT[U] |
| R7-E107 | Schindler & Folliard's heat-of-hydration model appears in *ACI Materials Journal* 102(1):24–33 (2005), DOI 10.14359/14246. | https://www.doi.org/10.14359/14246 | FACT |
| R7-E108 | Schindler–Folliard constants (α_u = 1.031w/cm/(0.194 + w/cm) + 0.50p_FA + 0.30p_slag; E = 22,100·f_E·p_C3A^0.30·p_C4AF^0.25·Blaine^0.35). | same as R7-E107 (paper not read) | FACT[U] |
| R7-E109 | Arrhenius equivalent age at 35 °C for 24 h with E = 40 kJ/mol, T_r = 23 °C is 45.2 h (factor 1.883). | derived; ASTM C1074 form | FACT[U] |
| R7-E110 | The Uno equation gives 0.606 kg/m²/h at T_c = T_a = 25 °C, RH 50%, wind 16 km/h; the ACI precaution threshold is 1.0 kg/m²/h. | derived; Uno 1998 *ACI Mater. J.* 95(4); ACI 305R | FACT[U] |
| R7-E111 | Chloride erfc oracle: C_s 0.6%, D 1×10⁻¹² m²/s, x 50 mm, t 25 yr → C = 0.125%. | derived; Fick's 2nd-law erfc solution | FACT[U] |
| R7-E112 | ASTM C1778-25 (alkali-aggregate reaction risk guide) is Active, last updated 2026-03-03. | https://store.astm.org/c1778-25.html (via search) | FACT |
| R7-E113 | NCHRP 1083 proposes 56-day AMBT reactivity classes R0 ≤ 0.030%, R1 0.031–0.120%, R2 0.121–0.240%, R3 > 0.240%. | https://onlinepubs.trb.org/onlinepubs/nchrp/nchrp_rpt_1083E.pdf (via search) | FACT |
| R7-E114 | A Tennessee DOT study classed 83 aggregates as 35% R0, 29% R1, 31% R2, 5% R3 under C1778. | https://rosap.ntl.bts.gov/view/dot/60916/dot_60916_DS1.pdf (via search) | FACT[U] |
| R7-E115 | Kinable, Wauters & Vanden Berghe (2014), "The concrete delivery problem", *C&OR* 48:53–68, DOI 10.1016/j.cor.2014.02.008, propose MIP/CP models and publish public data sets. | https://www.ri.cmu.edu/publications/the-concrete-delivery-problem (via search) | FACT |
| R7-E116 | Kinable & Trick's logic-based Benders approach (CPAIOR 2014) solves several previously unsolved CDP benchmark instances. | https://ri.cmu.edu/?p=5534 (via search) | FACT |
| R7-E117 | Schmid et al. (2009), *Transp. Sci.* 43(1):70–85, combine integer multicommodity flow and VNS for ready-mixed concrete delivery. | https://econpapers.repec.org/RePEc:inm:ortrsc:v:43:y:2009:i:1:p:70-85 | FACT |
| R7-E118 | Asbach, Dorndorf & Pesch (2009), *EJOR* 193(3):820–835, analyse and model the concrete delivery problem. | RePEc reference list of R7-E117 | FACT |
| R7-E119 | Tzanetos & Blondin (2023) released 263 real daily CDP instances from a Quebec producer under CC BY 4.0. | https://data.mendeley.com/datasets/b78bc94d95/1 | FACT |
| R7-E120 | DR:81's second fleet case recomputes to 45.7 trucks (1,200/7 × 2.4/9), not ≈48; the first case gives 25.9 ≈ 26. | derived from DR:81 inputs | FACT |
| R7-E121 | DR:111 contribution arithmetic reproduces: $491.8/load, $57.86/yd³, $298.06/truck-hour. | derived from DR:111 inputs | FACT |
| R7-E122 | DR:115 precast arithmetic reproduces: $256,500/month; +$42,750 for 15 cycles. | derived from DR:115 inputs | FACT |
| R7-E123 | DR:79 landed-cost arithmetic reproduces: $156 vs $182/t base; $198 vs $195/t adverse. | derived from DR:79 inputs | FACT |
| R7-E124 | Sparkplug 3.0 is published as ISO/IEC 20237:2023 (October 2023); MQTT is ISO/IEC 20922. | https://www.iso.org/standard/86204.html (via search) | FACT |
| R7-E125 | FHWA's e-Ticketing Implementation Plan is FHWA-HRT-22-045 (December 2021), DOI 10.21949/152173; EDC-6 promoted standardisation of ticket content. | https://highways.dot.gov/research-programs/infrastructure/e-ticketing-implementation-plan (via search) | FACT |
| R7-E126 | An AASHTO provisional practice for material delivery management systems was planned for 2022 publication; final status not confirmed. | https://highways.dot.gov/sites/fhwa.dot.gov/files/2022-02/Task%20715_HPA_Presentation_508_FINAL%20%281%29.pdf (via search) | FACT[U] |
| R7-E127 | Unitechnik's precast automation consists of UniControl and the UniCAM production-control system; the company is owner-led (Cieplik & Poppek). | https://www.unitechnik.com/en/concrete.html (via search) | FACT[U] |
| R7-E128 | Holcim launched a real-time 3-D virtual model of a Swiss cement plant, billed as the first cement-plant digital twin. | https://www.holcim.com/media/company-news/first-cement-plant-digital-twin (via search) | FACT[U] |
| R7-E129 | Bond's law with W_i 13, F80 10,000 µm, P80 30 µm gives 22.4 kWh/st, or 26.3 with Rowland EF5 = 1.173. | derived; Bond 1961, Rowland EF5 | FACT[U] |
| R7-E130 | Ball-mill cement grinding is commonly cited at ≈30–42 kWh/t and VRMs at ≈20–30 kWh/t; HPGR needs ≈30–50% of ball-mill specific energy. | https://intechopen.com/chapters/51592; vendor blog (via search) | FACT[U] |
| R7-E131 | Alcemy launched a "Foundation Partnership" programme for cement producers from autumn 2026. | https://www.cemnet.com/News/story/181685/alcemy-shifts-ai-strategy-towards-autonomous-cement-production.html (via search) | FACT[U] |
| R7-E132 | DESIGN: discharge limits are a per-order contract attribute (minutes and/or revolutions; source purchaser/producer/none), not a global constant. | §1 finding 1 | DESIGN |
| R7-E133 | DESIGN: kiln truth is a reduced-order four-zone heat/mass/chemistry balance with volatile cycles; CFD is excluded from the loop. | §3.a.3 | DESIGN |
| R7-E134 | DESIGN: pricing agents in multi-firm worlds may not share non-public competitor data or a common pricing model; a collusion-signature monitor is scored. | §3.m | DESIGN |
| R7-E135 | HYPOTHESIS: for dry kilns with little CKD, Subpart H and CSI B2 process-CO2 results differ by less than 2%; test on synthetic plants. | §3.a.4 | HYPOTHESIS |
| R7-E136 | HYPOTHESIS: re-optimising dispatch every 10–15 min captures most of the value of continuous re-optimisation; test regret vs Δ on Tzanetos–Blondin instances. | §3.j | HYPOTHESIS |
| R7-E137 | TARGET: FC's f′cr function reproduces Snell Table 1 within ±10 psi. | §5.2 | TARGET |
| R7-E138 | OPEN: no peer-reviewed independent controlled evaluation of commercial cement APC/AI savings was found. | §3.b | OPEN |
| R7-E139 | OPEN: no public cement-specific production-planning MILP benchmark was found. | §3.k | OPEN |
| R7-E140 | OPEN: ACI 318-25 changes (if any) to §26.12 acceptance criteria were not found. | https://informedinfrastructure.com/post/code-update-aci-code-318-25-updates-you-need-to-know (via search) | OPEN |
