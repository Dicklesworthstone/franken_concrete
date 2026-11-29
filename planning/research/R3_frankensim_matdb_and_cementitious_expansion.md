# R3 — FrankenSim and its materials database (matdb) for cement & concrete, and a cementitious matdb expansion program

**Survey date:** 2026-11-28. **Author role:** research subagent R3 for the FrankenConcrete (FC) planning effort.
**Pins read.**
- `fs:` = `/Users/jemanuel/projects/frankensim` at HEAD `1db0c11699` (full `1db0c116997d5a8fcbd06483c1ecb48b9de44578`, 2026-11-28 11:46 −0500). All `fs:` anchors are `@1db0c116` unless stated. The paths read (`data/matdb`, `xtask/src/matdb_pack*`, `crates/fs-matdb*`, `crates/fs-material/src/{comminution*,healing*,visco*,fiber*,slurry*,porous*,creep*,reaction_batch*}`, `crates/fs-thermochem`, `crates/fs-conduction/src/transient.rs`, `crates/fs-convection`, `capability-maturity.json`, `AGENTS.md`, `constellation.lock`) are clean against HEAD. The working tree's `Cargo.lock` is dirty (`git status`), and that matters for §7.
- `fm:` = `franken_mining` HEAD `a2fb2bc0`. `asupersync` HEAD `22b64e628` (`v0.7.0-231`); tag `v0.7.0` = `d6364ac47` (2026-11-21). `frankensqlite` HEAD `17176dfe4`.
- Non-git trees, cited as working tree 2026-11-28 ("wt"): `ff:` = `franken_forestry`, `fa:` = `franken_aggregates`, `fc:` = `franken_concrete`.
- `DR:n` = line n of `fc:deep-research-result-chatgpt.md`. `AGG-R3` = `fa:planning/research/R3_frankensim_matdb_and_aggregates_expansion.md` (written today at the same frankensim commit). `FP` = `ff:COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md`. `MP` = `fm:COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md`.

**Method.** Read-only everywhere except this file. No cargo, builds or tests. Numbers reused from AGG-R3 and the forestry and oil-refining maps were re-counted at HEAD (§3.4). Web facts carry their URL and the access date 2026-11-28. Scratch downloads went only to the session scratchpad.

**Labels.**
- **FACT**: verified by me this session, with an anchor.
- **FACT[U]**: cited but not verified. Usually this means a paywalled ASTM, ACI or AASHTO standard, or my own domain knowledge.
- **DESIGN**: a proposal for FC.
- **HYPOTHESIS**: testable; the test is named.
- **TARGET**: a proposed number.
- **OPEN**: undecided or unknown.

Every number carries a unit, a basis and a label.

---

## 0. Executive summary: the 20 most decision-relevant findings

1. **FACT — frankensim's size at HEAD differs from the brief.** There are **195** crate directories, not 199. `data/matdb/seed-v1` has **923** tracked entries, not 926: 873 packs, 49 Markdown guides and 1 TSV. The packs carry **6,397 claims** (5,611 scalar, 746 curve, 37 sample, 3 surface2d) and **2,735 observations**. `kitchen-v1` adds 118 packs, 208 constitutive models and 2,466 parameters. (Counted with `git ls-tree` and an awk/Python row census, `fs:data/matdb/**` @1db0c116.)

2. **FACT — matdb covers finished products and pure phases, not cement science.**
   - About **108 packs (12.4 % of 873)** and **≈520 material-TSV claims (8.1 % of 6,397)** are cement/concrete-relevant (§3.6).
   - What they hold: room-state snapshots of finished products (11 concrete/mortar/repair products, 7 AAC grades, 9 boards, 2 bricks, 2 A615 rebar cohorts), plus pure-phase thermochemistry that is point-valid at 298.15 K and 10⁵ Pa (CaCO₃, CaO, Ca(OH)₂, gypsum, anhydrite, dolomite, MgCO₃, MgO, SiO₂, Al₂O₃, Fe₂O₃), plus kiln-gas species.
   - What is missing: **zero** clinker phases (C₃S/C₂S/C₃A/C₄AF), **zero** SCMs (fly ash, slag, silica fume, calcined clay), **zero** hydration, maturity, creep, durability or rheology data, **zero** solid kiln fuels and **zero** refractory bricks (searched by name and property, §4).

3. **FACT — the core kiln reaction is absent, and the data to check it are one row short.**
   - `MineralReaction` has `MagnesiteCalcination` but **no calcite calcination** (`fs:crates/fs-thermochem/src/stoichiometry/minerals.rs:228-404`).
   - From the packs, ΔH°₂₉₈(CaCO₃→CaO+CO₂) = −635.09 − 393.522 + 1206.92 = **178.308 kJ/mol**, i.e. 1,781.5 kJ/kg CaCO₃ or 3,179.6 kJ/kg CaO.
   - **That sum mixes reference sets.** No single elemental-reference set in matdb holds all three species:
     - NBS 1989 has calcite and CaO but no CO₂(g);
     - USGS B2131 has calcite (−1,207.4 kJ/mol) and CO₂ (−393.5 kJ/mol) but no CaO;
     - JANAF has CaO and CO₂ but no calcite.

     USGS calcite + USGS CO₂ + NBS CaO gives 178.81 kJ/mol, a spread of 0.50 kJ/mol (0.28 %) across mixtures (FACT, `source-elemental-reference-*` axes in the manifests). The known-answer test therefore needs one added single-set row (UA-FSIM-2).
   - Temperature coverage stops short of the kiln: calcite cp reaches **500 K** (USGS curve) and CaO cp reaches **1,000 K** (JANAF subset). Calcination runs near 1,170 K and clinkering near 1,720 K (FACT[U]).

4. **FACT — matdb strength and age vocabulary is fragmented.**
   - The same physical property appears as `compression-strength` (12 manifests) and `compressive-strength` (22).
   - Specimen age appears as four different axes: `reported-age` (Quikrete, CTS), `cure-age` (Sika), `water-curing-duration` (Moreno) and `age-after-final-set` (CTS).
   - `water-cement-mass-ratio` exists on only 4 packs (manifest census, §3.7).
   - **DESIGN:** FC must canonicalize before it consumes.

5. **FACT — matdb deliberately refuses strength–age and cross-mix use.** The Moreno 28-day, w/c 0.45 pack refuses a w/c 0.55 query and a 7-day-cure query (`fs:xtask/tests/cementitious_thermal_completion.rs:288-300`). No strength–age law, maturity law or w/c law exists anywhere in matdb or `fs-material` (grep).

6. **FACT — a ready-made maturity integrator exists under another name.**
   - `fs-material::healing::kinetics::ShiftedMobility` integrates `r_ref·∫dt/a_T` along a thermal path (`kinetics.rs:1-16, 62, 140`).
   - Its Arrhenius shift is `ln a_T = (E/R)(1/T − 1/T_ref)` (`visco/temperature.rs:33-46`).
   - With r_ref = 1 s⁻¹ this is the ASTM C1074 equivalent age (FACT[U] for C1074). **HYPOTHESIS:** the dose equals t_e to quadrature tolerance. **Test:** an isothermal step (exact `t·exp(−E/R(1/T−1/T_ref))`) and a linear ramp (closed-form exponential-integral reference).

7. **FACT — mass-concrete thermal analysis has a solver but no heat source.**
   - Transient conduction exists: a θ-method over the steady operator with lumped capacity, with `backward_euler`, `crank_nicolson` and `march` (`fs:crates/fs-conduction/src/transient.rs:1-40, 288, 296, 411`).
   - `fs-convection` has Churchill–Chu horizontal-cylinder and Churchill–Bernstein cross-flow cards (`natural.rs:22`; `lib.rs:57, 83`).
   - Missing: a **hydration heat source coupled to local maturity**. This is UA-FSIM-1.

8. **FACT — chloride ingress has a Life-365-class carrier, with gaps.**
   - `porous::wet::liquid::transient::solute` provides dilute Fick transport with linear and Langmuir sorption (binding) (`fs:crates/fs-material/src/porous/wet/liquid/transient/solute.rs:1-14`).
   - Missing: time-dependent D(t) ("aging factor m"), temperature-dependent D, threshold-to-corrosion logic and carbonation. This is UA-FSIM-4.

9. **FACT — there is no concrete creep law.**
   - What exists: Norton secondary creep for metals (`creep.rs:1-3`), generalized Maxwell and fractional Zener damping for instruments (`visco.rs`), and Mander/Menegotto–Pinto uniaxial fibers (`fiber.rs:261, 299`).
   - Missing: aging viscoelasticity (B3/B4, fib MC2010, ACI 209R). This is UA-FSIM-3.
   - **FACT:** a **CC-BY-4.0** laboratory creep-and-shrinkage database exists (Zenodo 8150177, 2023-07-15; xlsx and MySQL), which makes a licence-clean B4-class calibration corpus possible.

10. **FACT — cement finish grinding is outside the Bond card.**
    - The Bond ball-mill card "refuses P80 below 70 µm" (`fs:crates/fs-material/src/comminution.rs:11, 68, 199`). Finished cement (Blaine ≈ 350–450 m²/kg) has P80 ≈ 30–50 µm (FACT[U]), so **FC's main mill case is refused**.
    - There is no VRM, HPGR, air-separator (Tromp) or Blaine model (grep).
    - Raw-meal grinding (P80 ≈ 90 µm, FACT[U]) sits just inside the domain.

11. **FACT — fresh-concrete rheology has only a first rung.**
    - A Herschel–Bulkley/Bingham laminar pipe card exists (`slurry/rheology.rs:1-14, 235`). It cites NIST SP 946, which also covers cement paste and concrete.
    - There is no lubrication-layer pumping law, no slump/yield-stress correlation and no thixotropy. The LBM regularized HB law (`fs-lbm/src/rheology.rs:95-99`) is a CFD rung, above what is decision-relevant.

12. **FACT — several hits are false friends.**
    - `fs-thermochem::caloric::proximate` is **Choi–Okos food** proximate composition, not ASTM D3172 coal proximate analysis (`proximate.rs:1-10`).
    - `fs-porous` kinetics cards are Maillard, starch and egg (`kinetics.rs:170-584`), under HACCP no-claims (`CONTRACT.md:214-232`).
    - "Janssen" is an acoustics reference (`fs-couple/src/baffled_pressure_head.rs:1005`).
    - `alumina-ad96` is a dense technical ceramic, not a refractory brick.
    - There is no silo, bulk-solids or pneumatic-conveying model.

13. **FACT — licence-clean anchors were verified this session.**
    - 40 CFR 98 Subpart C **Table C-1**: petcoke 30.00 mmBtu/short ton HHV and 102.41 kg CO₂/mmBtu; bituminous coal 24.93 and 93.28; tires 28.00 and 85.97; natural gas 1.026×10⁻³ mmBtu/scf and 53.06.
    - Subpart H **Eq. H-3**: MR_CaO = 0.785, MR_MgO = 1.092. These match the matdb-derived 0.78477 and 1.09193.
    - **NIST SRM 2686a** clinker: alite 63.35 ± 1.29 %, belite 18.68 ± 1.42 %, aluminate 2.46 ± 0.67 %, ferrite 10.76 ± 1.44 % (k = 2). The same certificate gives XRF oxides.
    - **Zenodo CC-BY-4.0** isothermal calorimetry of 65 cements; **CC0** RCM chloride data; **CC-BY** carbonation data for 48 mixes.
    - **VCCTL** is MIT-licensed.

14. **FACT — Bogue is not mineralogy, and an oracle can prove it.** Bogue (ASTM C150 Annex coefficients, FACT[U]) applied to SRM 2686a's XRF oxides gives:
    - C₃S 64.24 % (inside U);
    - **C₂S 13.78 %, which is 4.90 points below** the certified 18.68 ± 1.42 %;
    - **C₃A 3.63 %, which is 1.17 points above** 2.46 ± 0.67 %;
    - C₄AF 11.11 % (inside U).

    **DESIGN:** a Bogue card is `Estimated`, potential-phase only, and must never be relabelled as QXRD phase content.

15. **FACT — restrictive and unresolved licences.**
    - **Life-365** is "© Copyright Life-365™. All Rights Reserved." (life-365.org, accessed 2026-11-28), so it is **Pattern only**.
    - **CEMDATA18:** "can be freely downloaded", but no data licence was found; the accepted manuscript is CC-BY-NC-ND 4.0 (search result). **OPEN.**
    - **Thermoddem:** site unreachable (ECONNRESET). **OPEN.**
    - **TxDOT ConcreteWorks:** behind TxDOT's software licence agreement. **OPEN.**

16. **FACT — evidence discipline binds FC outputs.**
    - Every matdb answer is `Estimated` (`fs:crates/fs-evidence/src/color.rs:728-735`). `Unstated` uncertainty becomes NoClaim (`fs:crates/fs-matdb/src/query.rs:1478-1486`). 6,218 of 6,397 uncertainty rows (97.2 %) are `unstated`.
    - frankensim plans a separate `StandardConformance` class for "a standards formula" (`COMPREHENSIVE_PLAN_TO_EXTEND_FRANKENSIM_TO_NEW_DOMAINS.md`, §5.12 no-claims). It is named only in `fs-vmanifest/src/i14.rs:5636` and is not an `fs-evidence` colour.
    - **DESIGN:** ACI/ASTM formula outputs in FC carry `StandardConformance`-style labels, never `Validated`.

17. **FACT — frankensim's asupersync identity is unpinned and its own records disagree.**
    - The build is path-patched to `../asupersync` (`fs:Cargo.toml:195-201`).
    - The committed `Cargo.lock` says asupersync **0.6.2** (`Cargo.lock:117-118` @HEAD). `constellation.lock` says **0.5.0 @ 7a0f2f55** (line 8). The sibling working tree is **0.7.0+231**.
    - 72 of 195 crates have no non-optional path to asupersync or fsqlite. These include `fs-matdb`, `fs-thermochem`, `fs-evidence`, `fs-rand`, `fs-eproc`, `fs-voi`, `fs-robust` and `fs-dimine`.
    - The `fs-qty` family still needs nightly `generic_const_exprs` (`fs-qty/src/lib.rs:20`). Every physics crate FC wants (`fs-material`, `fs-conduction`, `fs-solid`, `fs-uq`) reaches asupersync through `fs-exec`.
    - **DESIGN:** no Consume posture in FC's main closure (§7).

18. **FACT — the mining precedent.**
    - The owner authored **44 `MINING_*.md` + 2 `MINERAL_*.md` guides** inside frankensim on 2026-11-02 to 11-05. They reference **157 packs** (160 including the 58 `xtask/tests/mining_*.rs`).
    - franken_mining itself stays **lift-only** at `20463525d9`, now **10,907 commits** behind HEAD (`fm:franken-stack.lock:20-29`; MP §27.1 `:6190-6246`).
    - The upstream menu is still "card data, and oracle tests for existing leaf laws" (`fs:AGENTS.md:262-265`).

19. **DESIGN — a joint aggregate interface, `AGG-PROP-v1`.**
    - FC consumes aggregate claims by reference (pack id + blake3) from franken_aggregates' sealed `aggdb`. It never copies them.
    - I checked ten concrete needs against AGG-R3 (FACT, §5.2):
      - **absent (3):** aggregate thermal conductivity and heat capacity; aggregate elastic modulus; lightweight aggregate (C330);
      - **partial (4):** batching-time moisture state; chloride and sulfate on all products (RCA only today); C1778 prevention level; pyrrhotite content of the product;
      - **already planned (3):** CoTE; RCA; lot variance through method precision.

20. **DESIGN — the fidelity rule: decide on reduced models, generate worlds one rung higher.**
    - Agent-visible models are 0-D/1-D: a zone heat-and-mass balance for the kiln; Bond plus fineness–strength for mills; maturity plus strength–age for concrete; erf/√t for durability.
    - The sealed truth model sits one rung up, inside a misspecification family (§10).
    - **No CFD and no DEM** at any rung that scores an agent.

---

## 1. Sources read

| Topic | Paths / URLs |
|---|---|
| frankensim constitution and plans | `fs:COMPREHENSIVE_PLAN_FOR_FRANKENSIM.md` (878 lines; §15.2 `:683-692`); `fs:COMPREHENSIVE_PLAN_TO_EXTEND_FRANKENSIM_TO_NEW_DOMAINS.md` (3,043 lines; D6–D11 `:244-275`; §5.10 `:1771-1812`; §5.12–5.13 `:1939-2000`); `fs:COMPREHENSIVE_BRIDGE_PLAN_FOR_FRANKENSIM.md` (526 lines; superseded as an execution plan, `:3`); `fs:COMPREHENSIVE_ADDENDUM_TO_FRANKENSIM_PLAN.md` (912 lines, headings and grep); `fs:docs/MATERIAL_DATA_EXPANSION_PLAN.md` (`:300-371`); `fs:docs/MATERIAL_REALITY_IMPLEMENTATION_PLAN.md` (grep) |
| Operating rules | `fs:AGENTS.md:211-300, 387-430, 548-560` |
| Maturity | `fs:capability-maturity.json`; `fs:docs/MATURITY_LEVELS.md:74` |
| matdb data | `fs:data/matdb/seed-v1/` (README `:1-40`; every pack listed in §3.6; the `MINING_*.md`/`MINERAL_*.md` git history); `fs:data/matdb/kitchen-v1/kinetics/caramelization-sucrose/*` |
| Compiler and runtime | `fs:xtask/src/matdb_pack.rs:100-125, 2135-2151`; `xtask/src/main.rs:43-44, 8571-8583`; `fs:crates/fs-matdb/src/{query.rs,pack.rs,material_pack.rs}`; `fs:crates/fs-matdb-store/src/lib.rs:965-1215`; `fs:crates/fs-evidence/src/color.rs:726-736` |
| Physics | `fs:crates/fs-material/src/{comminution.rs, healing/kinetics.rs, visco/temperature.rs, creep.rs, fiber.rs, slurry.rs, slurry/rheology.rs, porous/wet/liquid/transient/solute.rs, reaction_batch/shrinking_core.rs, brittle.rs, cohesive.rs}`; `fs-thermochem/src/{lib.rs, equilibrium.rs, kinetics.rs, kinetics/gri30.rs, caloric/proximate.rs, stoichiometry/minerals.rs}`; `fs-conduction/src/{lib.rs,transient.rs,reduced_slab.rs}`; `fs-convection/src/{lib.rs,natural.rs}`; `fs-porous/{src/kinetics.rs,src/solver3d.rs,CONTRACT.md}`; `fs-solid/src/fiber/material.rs`; `fs-frame/src/lib.rs`; `fs-truss/src/lib.rs`; `fs-fab/src/lib.rs`; `fs-lbm/src/rheology.rs`; headers of fs-eproc, fs-voi, fs-robust, fs-uq, fs-assimilate, fs-surrogate, fs-scenario, fs-opt, fs-asbuilt, fs-ledger, fs-session, fs-verify, fs-query, fs-rand, fs-evidence, fs-qty, fs-regime, fs-dimine, fs-control |
| Dependency graph | every `fs:crates/*/Cargo.toml` (Python TOML closure walk); `fs:Cargo.toml`; `fs:Cargo.lock` (HEAD and working tree); `fs:constellation.lock`; `fs:rust-toolchain.toml`; `fs:LICENSE:1-41`; `asupersync/Cargo.toml:24`; `frankensqlite/Cargo.toml:207-216` |
| Siblings | AGG-R3 (all 849 lines); `fm:franken-stack.lock:20-29`; MP `:6173-6246` (§27, §27.1) and `:8755-8800` (F.2 upstream asks); FP `:6979-7130` (§30); `ff:planning/PLAN_SPINE.md:66-80` (S7) |
| Owner research | `fc:deep-research-result-chatgpt.md` (all 272 lines); `fc:planning/STATE.md` |
| Web (2026-11-28) | eCFR API for 40 CFR 98 Subparts C and H (versioner `2026-11-01`); NIST SRM 2686a certificate (`tsapps.nist.gov/srmext/certificates/archives/2686a.pdf`); Zenodo records 8150177, 15212785, 8184530, 19409803 (API); `github.com/jwbullard/VCCTL` `LICENSE.md` (gh API); life-365.org; searches on CEMDATA18, Thermoddem, ConcreteWorks, FHWA reuse and the NU creep database; crates.io API (fs-matdb, fs-thermochem, fs-evidence, frankensim → 404) |

---

## 2. frankensim survey for cement and concrete

### 2.1 State, maturity and acceptance

- **FACT.** The workspace is `version = "0.0.1"` with `license-file = "LICENSE"` (`fs:Cargo.toml:187,191`). The LICENSE is "MIT License (with OpenAI/Anthropic Rider)" (`fs:LICENSE:1,12-41`). No fs-* crate is on crates.io (HTTP 404 for fs-matdb, fs-thermochem, fs-evidence and frankensim, accessed 2026-11-28).
- **FACT.** `capability-maturity.json` registers 27 capabilities: 17 at L2 and 10 at L1, none at L3 or above. It says "Nothing here is L4 or L5, because the external V&V corpus … do[es] not exist yet" (`fs:capability-maturity.json:4`). L4 is "the first level at which the word 'validated' may appear in user-facing" prose (`fs:docs/MATURITY_LEVELS.md:74`).
- **FACT.** The registered capabilities that touch FC's needs:

  | Capability | Level | Crates |
  |---|---|---|
  | `thermal.conduction-solve` | L2 | fs-conduction, fs-feec, fs-solid |
  | `solvers.krylov` | L2 | fs-solver |
  | `numerics.sparse-assembly` | L2 | fs-sparse |
  | `evidence.colour-algebra` | L2 | fs-evidence |
  | `coupled.multiphysics` | L1 | fs-couple, fs-system, fs-ports, fs-material, fs-thermal |
  | `ledger.design-ledger` | L1 | fs-ledger |
  | `cli.cooling-cht` | L2 | lists fs-matdb |

  **Unregistered:** matdb query, comminution, fiber (Mander), healing (maturity pattern), slurry rheology, porous solute transport, thermochemistry stoichiometry.
- **FACT.** The upstream menu is fixed "until the Component contract is frozen at v1": "compile repairs, Component implementations for existing physics owners, adapters, the kernel slices, card data, and oracle tests for existing leaf laws" (`fs:AGENTS.md:262-265`).
  - The enumeration ratchet caps `fs-material` at errors 303, candidates 125, traits 62 and `with_fns` 424 (`fs:enumeration-ratchet.json`).
  - Rule 3 bars uncompiled source from `main` and routes it as an UNCOMPILED `format-patch` (`fs:AGENTS.md:283-297`).
  - Production dependencies are Franken-only (`fs:AGENTS.md:387-405`).
  - Foreign tools enter only as quarantined out-of-process adapters with "Estimate-only authority" (`fs:AGENTS.md:407-427`).

### 2.2 Crate-by-crate table

Posture codes (defined in §7): **D** = Data, **L** = Lift, **W** = Worker (subprocess or `worker-fsim` closure), **O** = Oracle, **P** = Pattern. "async" means a non-optional dependency path to asupersync. "Lines" counts `src/**/*.rs` including inline tests.

| Crate (lines; async?) | What it provides (FACT, with an API anchor) | Maturity | Concrete use (DESIGN) | Posture |
|---|---|---|---|---|
| **fs-thermochem** (114,146; no, but needs fs-qty nightly) | NASA-9 standard state, ideal-gas mixtures, ideal-gas equilibrium only (`equilibrium.rs:1-10`); elementary gas kinetics (`kinetics.rs`); GRI-Mech 3.0, 53 species and 325 channels (`kinetics/gri30.rs:1`); `MineralReaction` endpoints incl. `LimeHydration`, `AnhydriteHydration`, `CalcitePrecipitation`, `MagnesiteCalcination`. No calcite calcination (`stoichiometry/minerals.rs:228-404`); "Their standard reaction heats do not determine a decomposition temperature, kiln duty…" (`:122-125`) | unregistered | Kiln gas-side enthalpy (CO₂, H₂O, N₂, O₂, CO, CH₄ NASA-9 at 200–6,000 K); calcination and process-CO₂ stoichiometry KATs; lime hydration heat | D (coefficients) + P (evaluator) + O |
| **fs-gas** (225,668; yes) | Evolving gas systems; experimental 1-D reactive Euler (`lib.rs:1-9`) | — | False friend for a kiln (shock-capturing, inviscid) | none |
| **fs-thermal** (122,378; yes) | Conservative enthalpy timeline; "reduced, fixed-geometry control-volume model" (`lib.rs:1-10`) | L1 (via coupled.multiphysics) | Template for a zone heat balance of kiln, cooler, preheater | P |
| **fs-conduction** (110,406; yes) | Steady P1 FEM (`lib.rs:1-10`); **transient θ-method** with lumped capacity: `backward_euler`, `crank_nicolson`, `march`, `march_with_capacity` (`transient.rs:1-40, 288, 296, 411, 478`); first-mode slab-cooling screen (`reduced_slab.rs`); radiation | L2 | Mass-concrete temperature fields; precast/steam-curing temperature; kiln shell and refractory wall conduction. **Gap: no maturity-coupled hydration source** | W (truth surfaces offline) + O |
| **fs-convection** (9,179; yes) | Regime-bounded correlation cards with validity domains: Churchill–Chu horizontal cylinder, Churchill–Bernstein cylinder, flat plate, Gnielinski, Dittus–Boelter (`lib.rs:57-123`; `natural.rs:1-28`) | unregistered | Kiln shell loss (natural or cross-wind); form and slab surface h for curing; steam-curing enclosures. **Gap: no mixed-convection combination rule** | P (re-implement cards) + O |
| **fs-multiphase** (10,326; yes) | Wall boiling and condensation (`lib.rs:1-9`), kitchen-motivated | — | None, except a remote pattern for steam curing | none |
| **fs-porous** (12,053; yes) | 1-D ALE multiphase reactive porous solver; food kinetics cards (`kinetics.rs:110-584`); ice-Ih +9.06 % expansion (`solver3d.rs:1133`); HACCP no-claims (`CONTRACT.md:214-232`) | — | False friend for freeze–thaw. Particle-scale calcination is at best HYPOTHESIS (test: one CaCO₃ sphere against shrinking-core analytic) | P only |
| **fs-material** (633,720; yes) | See §2.3. Comminution (Bond, JK, Austin PBM, circuits); `healing::kinetics` (equivalent-time integrator); `visco::temperature` (Arrhenius/WLF shift); `creep` (Norton); `fiber` (Mander, Menegotto–Pinto); `slurry::rheology` (HB/Bingham pipe); `porous::wet::liquid::transient::solute` (Fick + sorption); `reaction_batch::shrinking_core`; `brittle`, `cohesive`, `fatigue` | unregistered (strong module tests) | Raw-meal grinding; maturity; chloride rung; pumping rung; RC fiber sections | W + O; L only small pure formulas |
| **fs-solid** (217,358; yes) | Elasticity core, hyperelasticity, fiber sections; "no strength-to-modulus or confinement relationship is inferred" for Mander (`fiber/material.rs:47-50`) | L2 (with conduction) | Precast and prestressed member checks (out of FC v1 scope); thermal-stress truth for mass concrete (P2) | O |
| **fs-contact** (82,676; yes) | Certified rigid-body contact (`lib.rs:1-10`) | — | None (not granular) | none |
| **fs-tribo** (62,386; yes) | Archard with a caller-supplied coefficient, "no calibration claim" (AGG-R3 E67; same commit) | — | Grinding-media and liner wear pattern (FC fits its own coefficients) | P |
| **fs-lbm** (349,216; yes) | Regularized Herschel–Bulkley (`rheology.rs:95-99`) | L2 (cli.cooling-cht) | Above decision fidelity for fresh concrete | O at most |
| **fs-fmm** (5,745; yes) | Black-box FMM (`lib.rs:1-10`) | — | None | none |
| **fs-solver / fs-sparse** (12,345 / 9,974; fs-sparse no) | Krylov; CSR/BSR, AMG; fs-sparse optional fnx/fnp interop (`fs-sparse/Cargo.toml`) | L2 / L2 | Truth-model linear algebra | L (fs-sparse, as mining did) or P |
| **fs-opt** (17,562; yes) | Optimization IR (`lib.rs:1-3`) | — | Mix-design and raw-mix optimisation IR pattern | P |
| **fs-robust** (570; no) | `empirical_cvar`, `cvar`, `weakest_color` (`lib.rs:124,170,181`) | — | CVaR of the strength-acceptance shortfall; weakest-colour propagation | L |
| **fs-surrogate** (13,448; async only via optional deps) | Certified surrogates, POD (`lib.rs:70-95`) | — | Reduced surfaces of truth models (mass concrete, kiln) | P |
| **fs-assimilate** (14,242; yes) | `Belief` (scalar or diagonal; EnSRF) (`lib.rs:331-383`) | — | Lot-level strength and Blaine belief update from lab results | P (mining lifted the EnSRF core) |
| **fs-scenario** (51,238; yes) | Boundary-condition and load-case algebra (`lib.rs:1-3`) | — | Weather and placement scenarios for curing | P |
| **fs-rand** (7,356; no) | Philox streams "keyed by LOGICAL work identity" (`lib.rs:1-3`); `stream()` (`:440`) | — | Deterministic per-entity world streams | L |
| **fs-uq** (15,887; yes) | KL (`kl.rs:20`), MLMC (`mlmc.rs:90`), PCE, copulas, Kanai–Tajimi (`seismic.rs:26-29`) | — | Random fields of D₂₈, cover and surface chloride; MLMC of service life | P |
| **fs-voi** (1,723; no) | `Uncertainty`, `DesignEstimate`, `ranking_flip_probability` (`lib.rs:69-157`) | — | Which test to run next (C1260 vs C1293, extra cylinders, calorimetry) | L |
| **fs-eproc** (1,399; no) | `BettingEProcess::{new,observe,e_value,rejects_at}` (`lib.rs:60-143`) | — | Anytime-valid strength-drift and SCM source-change monitors | L |
| **fs-evidence** (37,120; no, fs-qty) | `color_of` → Estimated for carded models (`color.rs:728-735`) | L2 | Colour algebra for every FC claim | L (mining precedent, stable shim) |
| **fs-qty** (8,950; no) | Dimensional analysis; `#![feature(generic_const_exprs)]` (`lib.rs:20`) | — | Units | P (FC uses stable units, as mining's `fmine-units`) |
| **fs-matdb** (14,678; no, fs-qty) | `QueryPoint` (`query.rs:223`), `SelectionPolicy` (`:310`), `PropertyUsageReceipt` (`:506`), `query` (`:1729`), `from_bytes_verified` (`material_pack.rs:195`) | unregistered | Query and refusal semantics | P + W (parity) |
| **fs-matdb-store** (2,001; yes, fsqlite) | `open`, `ingest_pack`, `seal_corpus`, `require_sealed`; empty-licence gate (`lib.rs:965-1215, 1007-1008, 1057`) | unregistered | Sealed corpus pattern | P |
| **fs-query** (14,232; yes) | Geometry queries | — | None in v1 | none |
| **fs-session** (26,913; yes) | Budgets, capability tokens, idempotency keys (`lib.rs:1-3`) | — | Agent surface pattern | P |
| **fs-ledger** (39,440; yes, fsqlite) | `fork(name,parent)` (`travel.rs:410`) | L1 | Branching what-if worlds | P |
| **fs-verify** (10,891) | Certified-speculation verifier | — | None v1 | none |
| **fs-asbuilt** (10,802; yes) | Point-cloud registration | — | Stockpile and silo-level scans (P2) | P |
| **fs-cli** (145,110; yes) | Cooling-network and electrothermal CLIs | L2 | None | none |
| **fs-dimine** (278; no) | `fit_power_law` → Estimated, refuses extrapolation (`lib.rs:149`) | — | Strength–age, Blaine–strength and Abrams-law fits | L |
| **fs-regime** (2,277; no) | "WHICH SOLVER IS EVEN VALID" refusal kernel (`lib.rs:1-9`) | — | Pattern for refusing out-of-domain maturity or creep use | P |
| **fs-fab** (355; no) | `rebar_spacing_aci` → `ConstraintKind::Code("ACI-318")` (`lib.rs:236-242`) | — | Precast detailing checks (P2); `Code{standard}` pattern | P |
| **fs-truss / fs-frame** (10,152 / 3,103; yes) | Seismic frame flagship: Mander concrete + Menegotto–Pinto steel, Kanai–Tajimi, e-stopped fragility, CVaR (`fs-frame/src/lib.rs:1-14`) | — | Out of FC scope (structural design); O for a precast member sanity check | O |
| **fs-control** (971) | Sampled d/q PI motor control (`lib.rs:1-14`) | — | False friend for kiln MPC | none |
| **fs-system** (32,855; yes) | `step(dt_max_s, cx)` (`system.rs:4650`) | L1 | Pattern for the gym step | P |

### 2.3 fs-material modules that matter, in detail

| Module | FACT (anchor) | Concrete mapping (DESIGN / HYPOTHESIS) |
|---|---|---|
| `comminution` (15,003 lines incl. submodules) | Bond baseline "refuses P80 below 70 µm" (`comminution.rs:11, 68, 199`); `resolve_bond_ball_mill` (`comminution/source.rs:143`); JK `energy_for_t10`/`resolve_jk_drop_weight` (`drop_weight.rs:223, 264`); Austin PBM `time_to_target` (`kinetics/target.rs:170`); triangular closed-circuit solve (AGG-R3 E54, same commit) | **Raw mill** (P80 ≈ 90 µm, FACT[U]): admissible with a raw-mix Wi card. **Finish mill** (P80 < 70 µm): refused, so FC needs its own fine-grinding card (Rowland EF5, FACT[U]) or UA-FSIM-7. **Separator:** none; a cyclone Rosin–Rammler classifier relabelled as an air separator is laundering |
| `healing::kinetics` | Dose `r_ref·∫dt/a_T` with the same `TemperatureShift` as viscoelasticity; optional cutoff; adaptive Simpson with declared tolerance (`kinetics.rs:1-16, 62-80, 140`) | **Equivalent age** (C1074 FHP form) with r_ref = 1 s⁻¹ and the Arrhenius shift at T_ref = 293.15 K. The cutoff mimics a datum temperature, but Nurse–Saul (T − T₀) is **linear**, a different law. HYPOTHESIS in finding 6 |
| `visco::temperature` | `TemperatureShiftModel::{WilliamsLandelFerry, Arrhenius{activation_energy_j_mol}}`; `TemperatureShift{model, reference_temperature_k, validity_k}` (`temperature.rs:33-50`) | Card carrier for E_a (J/mol) with a validity band, the exact shape a C1074 E_a card needs |
| `creep` | Norton secondary creep with an Arrhenius shift (`creep.rs:1-12`) | Not concrete creep (no aging, no basic/drying split). Using it for concrete is a false friend |
| `visco` | Rayleigh, fractional Zener, generalized Maxwell (`visco.rs:1-12`) | A Kelvin-chain *structure* is reusable; aging moduli are missing (UA-FSIM-3) |
| `fiber` | `ManderConcrete::new(fcc, eps_cc, ec, eps_cu)` (`fiber.rs:261, 299`); `MenegottoPintoSteel` (`:42, 90`) | Precast/RC section response (P2); f′c→Ec is **not** inferred, consistent with FC doctrine |
| `slurry::rheology` | `HerschelBulkleyCard` (`rheology.rs:235`); laminar pipe; cites NIST SP 946 (`:9-12`) | Grout and paste pumping rung; concrete pumping needs a lubrication layer (UA-FSIM-16) |
| `porous::wet::liquid::transient::solute` | Dilute Fick, `J = qc − (θD/τ)∇c`; linear and Langmuir sorption; dispersion (`solute.rs:1-40`) | Chloride ingress in saturated concrete: binding isotherm = sorption; **missing** D(t) aging and D(T) |
| `reaction_batch::shrinking_core` | Finite-bath aqueous leaching, resistances in series (`shrinking_core.rs:1-16`) | Pattern only for gas–solid calcination of a limestone particle (different boundary semantics) |
| `brittle`, `cohesive` | Fixed-plane crack bands; bilinear cohesive (`brittle.rs:1-12`; `cohesive.rs:1-12`) | Thermal cracking truth (P2) |

### 2.4 Process-by-process map (candidate concrete uses)

| Process | Carrier at HEAD (FACT) | Verdict (DESIGN) |
|---|---|---|
| Kiln heat and mass balance | NASA-9 gas enthalpies (8 `nasa9-v1` packs); 298 K solid thermochemistry; `fs-thermal` CV timeline | **Partial**: FC builds a zone balance; calcite and CaO high-T cp and clinker phases are missing |
| Calcination kinetics | none (`MagnesiteCalcination` endpoint only; `minerals.rs:404`) | FC card (e.g. a shrinking-core or nucleation law fitted to TGA; licence OPEN) |
| Clinker cooler | `fs-convection` (no packed-bed correlation) | FC efficiency card |
| Kiln shell heat loss | Churchill–Bernstein / Churchill–Chu + radiation | **Yes** as a pattern; mixed-convection rule missing |
| Ball mill / VRM (Bond, Austin) | Bond P80 ≥ 70 µm; Austin and circuits | Raw mill yes; finish mill **refused**; VRM none |
| Mass-concrete temperature (ACI 207) | Transient conduction + convection | **Yes**, plus an FC hydration-source card (UA-FSIM-1) |
| Maturity and strength (C1074) | `ShiftedMobility` + Arrhenius shift | **Yes** as integrator (HYPOTHESIS); strength–maturity law is FC's |
| Drying shrinkage | none (wood shrinkage only: `tangential_shrinkage_green_to_ovendry`, 33 manifests) | FC card (ACI 209/B4/MC2010 forms) |
| Chloride ingress (Fick/Life-365) | Fick + sorption solute transport | **Partial**; D(t), D(T), threshold missing |
| Carbonation | none (grep: 0 code hits) | FC √t card |
| Freeze–thaw | none (food ice expansion) | FC empirical card (C666 DF, air-void) |
| Rebar corrosion | none (corrosion appears only in governance and electrolysis files) | FC propagation-time card |
| Fresh-concrete rheology and pumping | HB/Bingham pipe; LBM HB | Partial; lubrication layer missing |
| Precast steam curing | Transient conduction + maturity pattern | **Yes** with FC cards |
| Silo flow (Janssen) | none | FC card |
| Pneumatic conveying | none | FC card |


---

## 3. matdb: schema, compiler, licensing doctrine, admission, mining contribution, census

### 3.1 Pipeline and schema (FACT)

```
manifest.tsv  (frankensim.matdb-manifest.v3)  +  properties.tsv (frankensim.matdb-source.v1|v3|v5|v6|v9 ...)
      |  cargo xtask matdb-pack   (offline compiler; MATDB_PACK_COMPILER_SEMANTICS_VERSION = 13)
      v
FSMATPK binary pack  (not committed; "the compiler must reproduce them from the pinned manifest and source record")
      |  fs-matdb-store: open -> ingest_pack (licence gate) -> seal_corpus -> require_sealed   (FrankenSQLite)
      v
fs_matdb::query(QueryPoint, SelectionPolicy) -> Evidence<PropertySample> + PropertyUsageReceipt   (always Estimated)
```

| Element | Content (FACT) | Anchor |
|---|---|---|
| Manifest records | `pack_id`; `redistribution permitted <terms>`; `citation`; `license`; `source <id> <path> <profile>` (at least 1, at most `MAX_SOURCES`); `property <name> <canonical-key> <dimension-class>`; `axis <name> <canonical-key> <class>`. Any other record → `unknown_manifest_record` | `fs:xtask/src/matdb_pack.rs:1215-1290`; example `fs:data/matdb/seed-v1/concrete-ca25-wc045-moreno2019/manifest.tsv:1-25` |
| Source records | `observation <id> <label> <protocol> <notes>`; `scalar <key> <obs-refs> <property> <value> <unit> constant`; `curve` (`x:y` pairs); `uncertainty <key> unstated\|absolute\|relative`; `validity <key> <axis> <lo> <hi> <unit>` | `.../concrete-ca25-wc045-moreno2019/properties.tsv:1-6`; `.../magnesium-oxide-solid-janaf-mining/properties.tsv:4-13`; `matdb_pack.rs:2135-2151` |
| Source header versions | v1 base; v2 mapping; v3 typed axis; v4 hardness; v5 sample; v6 tensor; v7 strain; v8 stress; v9 surface2d. Other profiles: `nasa9`, `kinetics`, `species`, `interface`, `contact`; `frankensim.constitutive-source.v1` (kitchen models, which admit `bounded`) | `matdb_pack.rs:108-116`; `xtask/src/constitutive.rs:79` |
| Constitutive card template | `model … kitchen-caramelization-arrhenius 1 1 zero bounded`; `parameter … pre_exponential_a 4.2e14 s^-1`; `parameter … activation_energy_ea 148000 J/mol`; `validity … T 413.15 513.15 K`; `validity … a_w 0 0.65 1` | `fs:data/matdb/kitchen-v1/kinetics/caramelization-sucrose/constitutive.tsv` |
| Runtime | `QueryPoint` `:223`; `SelectionPolicy` `:310`; `PropertyUsageReceipt` `:506`; `query` `:1729`; `material_answer` `:1971`; `Unstated` uncertainty → no_claim `:1478-1486`; `MaterialPack::from_bytes_verified` | `fs:crates/fs-matdb/src/query.rs`; `material_pack.rs:195` |
| Store | `open` `:965`; claim-licence gate `:1007-1008, 1057` (`claim.provenance.license.trim().is_empty()` → refuse); `ingest_pack` `:1013`; `seal_corpus` `:1198`; `require_sealed` `:1215` | `fs:crates/fs-matdb-store/src/lib.rs` |
| Evidence colour | carded or model answers → `Estimated`; `Validated` awaits "a future typed anchored-source receipt" | `fs:crates/fs-evidence/src/color.rs:726-736` |

### 3.2 xtask commands and validators (FACT)

| Command or test | Role | Anchor |
|---|---|---|
| `cargo xtask matdb-pack` | "compile licensed material TSV or NASA-9 sources into normalized packs" | `fs:xtask/src/main.rs:43, 8571` |
| `cargo xtask matdb-catalog` | "search shipped material sources and inspect compiled properties/conditions" | `main.rs:44, 8581` |
| `check-goldens`, `check-enumeration`, `check-constellation` | governance gates (ratchet, constellation head) | `main.rs:8870`; `fs:Cargo.toml:195-201` |
| Compiler refusals | `redistribution_refused` (`:1221-1228`); `missing_pack_id` (`:1315`); `missing_citation` (`:1326`); `missing_license` (`:1332`); `missing_sources`; `duplicate_*`; `resource_limit` | `fs:xtask/src/matdb_pack.rs` |
| Concrete regression tests | `cementitious_thermal_completion.rs` (320 lines): refuses w/c 0.55 and a 7-day cure on the w/c 0.45, 28-day Moreno pack (`:288-300`); refuses static modulus taken from a dynamic one. `concrete_materials_followthrough.rs` (341 lines, AAC). `building_products_expansion.rs:237-267` (cement-bonded board) | `fs:xtask/tests/` |
| Mining tests | 58 `xtask/tests/mining_*.rs`; `mining_reaction_balances.rs:498` contains the "kiln" no-claim | `fs:xtask/tests/` |

### 3.3 Licensing doctrine as matdb applies it, and the admission process

| # | Rule | FACT / DESIGN | Anchor |
|---|---|---|---|
| L1 | Redistribution must be **explicitly `permitted`, with written terms**; anything else is a compile refusal | FACT | `matdb_pack.rs:1221-1228` |
| L2 | `citation` and `license` records are mandatory | FACT | `:1326, :1332` |
| L3 | Every claim's licence is re-checked non-empty at store ingest | FACT | `fs-matdb-store/src/lib.rs:1057` |
| L4 | The licence is **free text**, not SPDX. The census finds `CC-BY-4.0` in 46 packs plus 13 packs with other spellings | FACT (census) | §3.4 |
| L5 | Licence classes in use, by pack count: `Attributed-Numerical-Facts-Only` 461; `Work-of-the-US-Government` 110; `Published-Scientific-Facts` 103; `NIST-Public-Information` 55; CC-BY-4.0 59 in all spellings; `NASA-NTRS` 27; NIST software notice 11 | FACT (census) | `seed-v1/*/manifest.tsv` |
| L6 | Generated binaries are never committed; packs must reproduce from source | FACT | `seed-v1/README.md:3-6` |
| L7 | "A source citation alone does not automatically make a handbook value `Validated`"; "A standards formula earns `StandardConformance`" | FACT | `fs:COMPREHENSIVE_PLAN_TO_EXTEND_FRANKENSIM_TO_NEW_DOMAINS.md:1800-1812`, §5.12 (`:1939-1980`) |
| L8 | Production dependencies are Franken-only; foreign tools enter only as quarantined adapters with "Estimate-only authority" | FACT | `fs:AGENTS.md:387-427` |
| L9 | Admission is convention, not a written gate. Each mining increment shipped (a) a `*.md` guide naming the source identity, selected rows, commands and limits; (b) a manifest and source; (c) an xtask test exercising the query **and at least one refusal**. AGENTS.md mentions matdb on only one line | FACT (git history and file reads) | `fs:AGENTS.md:487`; `fs:data/matdb/seed-v1/MINING_PYRRHOTITE.md:1-12` |
| L10 | The accepted upstream menu (until Component contract v1) is "card data, and oracle tests for existing leaf laws" | FACT | `fs:AGENTS.md:262-265` |

**DESIGN: FC's admission routing.**
- (a) **Upstream (frankensim `seed-v1`):** only data whose redistribution is permitted: US Government works (CFR, NIST, FHWA in-house, USGS), CC0, CC-BY-4.0, and attributed numerical facts from peer-reviewed papers. Each goes in as a guide, a pack and a refusal test, following mining.
- (b) **FC-private sealed corpus `cemdb`:** anything without a verified redistribution grant. This covers CEMDATA18 and Thermoddem until their licences are found, mill certificates, vendor admixture sheets, and the owner's plant data. It uses the fs-matdb-store *pattern* (licence non-empty, seal), re-implemented in FC.
- (c) **Pattern only, never data:** Life-365 (all rights reserved), ConcreteWorks (licence OPEN), and ASTM, ACI and AASHTO standard texts.
- Numeric coefficients taken from standards (Bogue, ACI 209 a/b, C1074 defaults) are encoded as `StandardConformance`-style formula cards with a citation. They are not reproduced tables. Whether that is permissible is OPEN (O-4).

### 3.4 Counts at HEAD (FACT unless marked)

| Quantity | Value | Basis |
|---|---|---|
| Crate directories under `crates/` | **195** (STATE.md says 199) | `/bin/ls crates`, excluding files |
| `seed-v1` tracked entries | **923** (STATE.md says 926) = 873 pack dirs + 46 guides (44 `MINING_*` + 2 `MINERAL_*`) + `README.md`, `CFAST_NOTICE.md`, `VIOLIN_VARNISHES.md` + `instrument-axis-convention.tsv` | `git ls-tree 1db0c11699 data/matdb/seed-v1/` |
| Pack profiles | material-tsv-v1 814; interface 35; species 10; nasa9 8; contact 6 (sum 873) | manifest `source` rows |
| Claims | 6,397 = 5,611 scalar + 746 curve + 37 sample + 3 surface2d | properties.tsv row census |
| Observations | 2,735 | same |
| Uncertainty rows | unstated 6,218 (**97.2 %**); absolute 172; relative 5; plus 2 `bounded` tokens in one constitutive-style pack | same |
| Source header versions | v1 228; v3 637; v5 3; v6 1; v9 4 | same |
| Distinct property canonical keys | **462**, of which 53 contain `_` | manifest `property` col 3 |
| Distinct axis canonical keys | **886**, of which 13 contain `_` | manifest `axis` col 3 |
| Packs added per month (2026) | Jul 46; Aug 64; Sep 73; Oct 478; Nov 212 (sum 873) | `git log --diff-filter=A` |
| `kitchen-v1` | 118 packs; 208 models; 2,466 parameters; 116 constitutive-v1 | census |
| `textile-examples` | 0 packs | census |

### 3.5 The mining contribution (the precedent FC follows)

| Fact | Value | Anchor / label |
|---|---|---|
| Guides | 44 `MINING_*.md` + `MINERAL_PROCESSING.md` (`8f933174de`; 41 commits; 1,294 lines) + `MINERAL_THERMOCHEMISTRY.md` (`b23c0fb1fc`; 6 commits) | FACT, git log |
| Author and window | Owner-authored inside frankensim, 2026-11-02 to 2026-11-05 | FACT, git log |
| Concrete-adjacent guides | `MINING_LIMESTONE_SULFATE` (`421dbe1887`, 11-05); `MINING_LIME_EQUILIBRIUM` (`73f2f540d0`, 11-03); `MINING_CARBONATE_BUFFERING` (`f1c75b8d1c`, 11-03); `MINING_CALCIUM_SULFATE` (`fb9725111d`, 11-03); `MINING_BOND_WORK_INDEX` (`197a837fca`, 11-03); `MINING_AUSTIN_GRINDING` (`dd92e999b4`, 11-04); `MINING_DROP_WEIGHT` (`408f3216dc`, 11-04); `MINING_GRINDING_MEDIA` (`10e35677ca`, 11-03); `MINING_CONTINUOUS_GRINDING_CIRCUIT` (`6bd9a3fa4e`, 11-03); **`MINING_PYRRHOTITE`** (α-FeS vs Fe₇S₈; relevant to pyrrhotite-bearing aggregate, §5) | FACT |
| Packs added 2026-11-01..06 | 176, of which ≈165 are mining and the rest instruments | FACT (add-date census) |
| Packs referenced | 157 by the guides; 150 by the 58 mining tests; union 160 | FACT (name cross-reference) |
| Upstream-ask rows in the guides | **none**. Mining's asks live in MP Appendix F.2 as FD-FSIM-01..06 | FACT (`MP:8755-8800`) |
| FD-FSIM-04 (Bingham/HB) | Now satisfied by `fs-lbm/src/rheology.rs:95-99` | FACT |
| Mining's own posture | **Lift-only** at `20463525d9`, now **10,907 commits** behind HEAD; `admission_gate = "GATE-FSIM-DRIFT"`; fallback "KILL-3: Permanent lift-only" | FACT (`fm:franken-stack.lock:20-29`; `git rev-list --count`) |
| Lesson for FC | Domain data was added **upstream by the owner in bursts**, documented by guides. The domain repo stayed lift-only. FC should do the same: a cementitious guide series upstream, and FC consuming it as Data at a pin | DESIGN |

### 3.6 Cement/concrete-relevant pack census (108 packs in 11 groups)

| Group (packs; ≈claims) | Representative packs (FACT) | Key properties and values (FACT) | Axes (FACT) | Licence (FACT) | FC use (DESIGN) |
|---|---|---|---|---|---|
| Concrete, mortar, repair products (11; 84) | `concrete-nsc-mix-iv-nistir6475`; Moreno 2019 ×4 (`concrete-ca25-wc045-moreno2019`, `-argex`, `-nac`, `cement-mortar-wc045`); CFAST ×3; `quikrete-5000-concrete-1007-2022`; `cts-cement-all-ds024-2026`; `sika-monotop-412n-nz-2026` | NIST mix IV: compressive 51.9 MPa; dynamic E 3.67×10¹⁰ Pa; static E 30,169 MPa; density 2,307.04 kg/m³; w/c 0.57. Moreno CA25: wet/dry density 2.15/1.99 g/cm³; k 1.39 W/(m·K); cp 743.5 J/(kg·K); fc 54.7 MPa; flexural 10.0 MPa; Ed 30.9 GPa. Quikrete: 10.3/17.2/24.1/34.4 MPa at 1/3/7/28 d. CTS: 20.7 MPa at 1 h after final set → 62.1 MPa at 28 d; set 900/2,100 s. CFAST normal-weight: 1.75 W/(m·K), 1,000 J/(kg·K), 2,200 kg/m³ | `water-cement-mass-ratio`, `water-curing-duration`, `reported-age`, `cure-age`, `age-after-final-set`, `conditioning-temperature`, `conditioning-relative-humidity`, `source-*-known` qualifiers | NIST unmarked public info; CC-BY-4.0 (Moreno); NIST software notice (CFAST); attributed facts (vendors) | Oracle and anchor rows only. Room-state snapshots; no age law |
| AAC (7; 68) | `hh-celcon-*-bba-2026` ×5; `bauroc-classic`, `bauroc-ecoterm-plus` | Celcon standard: 600 kg/m³ (550–650); mean compressive 3.6 MPa | `cure-age`, moisture | attributed facts | Out of scope v1 (AAC is a product line) |
| Boards (9; 59) | fsri fiber-cement ×2; gypsum wallboard ×4; fermacell ×2; calcium-silicate CFAST | fermacell powerpanel H2O (cement-bonded): 1,000 kg/m³; 0.17 W/(m·K); `source-elastic-modulus` 4,200 MPa, refused as `young-modulus` | moisture state, temperature | mixed | Gypsum and cement-board demand is a P3 product line |
| Masonry (2; ~6) | `brick-clay-cfast`, `brick-common-cfast` | 0.72 W/(m·K), 835 J/(kg·K), 1,920 kg/m³ | — | NIST software notice | none v1 |
| Reinforcement and structural steel (7; 44) | `rebar-a615-grade60-zhao2016-m1`, `-m4`; A36, A572 ×2, A992, A500 | Grade 60 yield, ultimate, uniform and fracture means as curves over bar number | `source-us-bar-number`, `gauge-length`, `source-test-rate-known` | attributed facts | Rebar price and spec identity only; no strand (A416), no fibers |
| Ca/Mg carbonate and sulfate thermochemistry (18; 69) | calcite NBS/USGS/crystran; CaO NBS and NIST-mining; Ca(OH)₂ NBS and NIST-mining; portlandite USGS; gypsum USGS; selenite NBS; anhydrite USGS and NBS; dolomite ×2; magnesite JANAF; MgO JANAF and Shomate; periclase crystran | calcite NBS Δ_fH° −1,206.92 kJ/mol, S° 92.9 J/(mol·K), M 100.0894 g/mol; USGS Δ_fH° −1,207.4 kJ/mol; CaO NBS −635.09 kJ/mol, M 56.0794 g/mol; portlandite −986.1 ± 1.3 kJ/mol; anhydrite −1,434.4 kJ/mol; dolomite −2,324.5 ± 1.5 kJ/mol. **cp ranges:** calcite to 500 K; CaO to 1,000 K; Ca(OH)₂ to 500 K; anhydrite to 1,000 K; MgO (Shomate) to 3,105 K | `temperature`, `pressure`, `source-phase-*`, `source-standard-state` | US Gov; NIST public; JANAF | Calcination and lime KATs; kiln thermochemistry only to ≤1,000 K |
| Raw-mix oxides and minerals (11) | quartz ×3; alumina Shomate; hematite ×3; kaolinite ×2; Na₂CO₃; granite | cp curves: quartz-α 298–847 K; Al₂O₃ 298–2,327 K; hematite 298–950 K | `source-phase-quartz-alpha`, `-hematite`, `-alumina-alpha` | NIST / US Gov | Raw-mix enthalpy (partial) |
| Kiln gases (21) | CO₂ JANAF/USGS/NASA-9 (200–1,000 K and 1,000–6,000 K)/transport; CO; H₂O NASA-9; O₂; N₂; CH₄; SO₂ JANAF/USGS; SO₃ JANAF; air (USSA 1976); Ar | CO₂ Δ_fH° −393.522 kJ/mol, M 44.0095 g/mol; SO₂ −296.842 kJ/mol | `temperature`, `pressure` | US Gov; NASA-NTRS | Flue-gas enthalpy; **no NO, NO₂ or HCl** |
| Water (5) and aqueous ions (15) | water liquid (IAPWS SR6-08, JANAF, NBS, USGS, NMK2014); Ca²⁺, Mg²⁺, Na⁺, H⁺, OH⁻, SO₄²⁻, HSO₄⁻, CO₃²⁻, HCO₃⁻ (NBS 1989 and USGS B2131 series) | — | `source-phase-aqueous`, ionic reference | US Gov | Pore-solution and wash-water chemistry (P3) |
| Grinding media (2) | `gerdau` forged balls; `molycop` | apparent packing density; nominal mass; diameter and out-of-round specs; surface and volumetric Rockwell C | — | attributed facts | Media charge only; no high-chrome cement-mill media wear |
| **Total** | **108 packs; ≈520 material-TSV claims** | | | | |

**Searched and absent** (FACT, `rg -i` over `data/matdb` and `crates/`): alite, belite, C3S, C2S, aluminate (cement phase), ferrite (clinker sense), ettringite, monosulfate, C-S-H, pozzolan, fly ash, slag cement/GGBFS, silica fume, metakaolin, calcined clay, Bogue, Blaine, carbonation, Life-365, chloride diffusion (concrete), ASR, freeze–thaw, creep compliance, shrinkage (non-wood), petroleum coke, bituminous coal, tire-derived fuel, magnesia-spinel/chrome refractory, high-chrome media, A416 strand, steel fiber, admixture (C494), superplasticizer, silo, Janssen (granular).

### 3.7 Vocabulary census for concrete keys (FACT, manifest col 3)

| Concept | Variants at HEAD (manifest count) | DESIGN canonical for FC cards |
|---|---|---|
| Compressive strength | `compressive-strength` 22; `compression-strength` 12; plus `-minimum`, `-requirement`, `-declared-minimum`, `-method-unspecified`, `characteristic-compression-strength` (qualified variants) | `compressive-strength` + selector axes `test-method` (`astm-c39`, `astm-c109`, `en-12390-3`) and `specimen-geometry` |
| Young's modulus | `young-modulus` 46; `dynamic-youngs-modulus` 5; `dynamic-young-modulus` 3; `static-compressive-youngs-modulus` 1 | `young-modulus` + `modulus-method` selector (`static-chord-astm-c469`, `dynamic-resonant-c215`, `ultrasonic`); static and dynamic never interchange (existing refusal) |
| Specimen age | `cure-age` 17 (adhesives, AAC, Sika); `reported-age` 2; `water-curing-duration` 4; `age-after-final-set` 1 | `cure-age` (s, from mixing) as canonical; `age-after-final-set` kept distinct (different datum); `water-curing-duration` kept as a protocol axis, not an age |
| Curing environment | `cure-temperature` 8; `cure-relative-humidity` 1; `conditioning-temperature` 2; `conditioning-relative-humidity` 3; `relative-humidity` 3 | `cure-temperature` (K), `cure-relative-humidity` (1); new `equivalent-age-at-reference-temperature` (s) + `maturity-reference-temperature` (K) |
| Mix proportions | `water-cement-mass-ratio` 4 | keep; add `water-cementitious-mass-ratio` (1) **as a different axis** (w/c ≠ w/cm when SCM > 0); `scm-mass-fraction` (1) + `scm-type` selector; `binder-mass-content` (kg/m³); `air-content` (1) |
| Thermal expansion | `mean-linear-thermal-expansion-coefficient` 15; `linear-thermal-expansion-coefficient` 6; `thermal-expansion` 2; ≥5 one-off spellings | `linear-thermal-expansion-coefficient` (K⁻¹) + `cte-method` selector (`aashto-t336-concrete`, `aggregate-dilatometer`) |
| Case style | 53 of 462 property keys and 13 of 886 axis keys use `_` (e.g. `moisture_content` 28 vs `moisture-content` 8) | kebab-case only |

**DESIGN:** FC's consumer maps variants to canonical keys through an explicit alias table. Each alias is a signed row with a refusal test. FC asks upstream for the same aliasing (UA-FSIM-11) rather than silently merging.


---

## 4. Gap analysis for cement and concrete, with licences checked

**Licence-status codes:**
- **OK-PD**: US federal work or regulation. FACT[U] for the copyright rule (17 U.S.C. §105); FACT for the source.
- **OK-CC**: CC0 or CC-BY-4.0, as read from the Zenodo API licence field (FACT, accessed 2026-11-28).
- **OK-MIT**: verified LICENSE text.
- **ATTR**: attributed numerical facts from a copyrighted paper, the matdb `Attributed-Numerical-Facts-Only` class (FACT for the class). Per-source counsel is OPEN.
- **RESTRICTED**: verified all rights reserved.
- **OPEN**: not found or not reachable.

| Area | Gym decision served (DR anchor) | At HEAD (FACT) | Gap | Candidate sources (licence) | Route (DESIGN) |
|---|---|---|---|---|---|
| **Clinker phases** (C₃S, C₂S, C₃A, C₄AF, free lime, periclase, alkali sulfates) | Raw-mix and kiln setpoints, clinker quality vs fuel (DR:48, DR:252 daily kiln setpoints) | none | Phase thermochemistry (Δ_fH°, S°, cp(T)), densities, Bogue potential composition, QXRD reference values | **NIST SRM 2686a** certificate: certified alite 63.35 ± 1.29 %, belite 18.68 ± 1.42 %, aluminate 2.46 ± 0.67 %, ferrite 10.76 ± 1.44 %, periclase 3.40 ± 0.40 %, alkali sulfates 0.87 ± 0.27 % (k = 2); reference aphthitalite 0.74 ± 0.08 %, arcanite 0.27 ± 0.07 %; information values SiO₂ 21.71 %, Al₂O₃ 3.70 %, Fe₂O₃ 3.65 %, CaO 64.09 %, MgO 4.81 %, SO₃ 0.56 %, LOI 0.51 %. Certification "valid until 01 January 2018" (**OK-PD**, FACT read). SRM 2686b (FACT[U]). CEMDATA18 (**OPEN**). Thermoddem (**OPEN**). Clinker-phase thermochemistry papers (**ATTR**, OPEN per paper) | Upstream `CEMENT_CLINKER_PHASES.md`: SRM rows as `sample`-profile claims with method axes. Thermochemistry for the phases from ATTR papers only after counsel |
| **Raw mix and kiln thermochemistry** | Kiln fuel rate, calcination degree, heat consumption (DR:48, DR:85, DR:145) | 298 K Δ_fH° for calcite, CaO, MgO, SiO₂, Al₂O₃, Fe₂O₃; cp curves: calcite to 500 K, CaO to 1,000 K, quartz to 847 K, hematite to 950 K, Al₂O₃ to 2,327 K, MgO to 3,105 K | cp(T) for calcite to ≈1,200 K and CaO, SiO₂ and Fe₂O₃ to ≈1,750 K; **no calcite calcination reaction**; no clay dehydroxylation enthalpy; no clinker-formation enthalpy | NIST-JANAF (CaO; FACT[U] coverage) (**OK-PD**); USGS B2131 Robie–Hemingway (**OK-PD**, FACT that matdb already uses it) | Upstream (UA-FSIM-2). Card data plus a `MineralReaction::CalciteCalcination` endpoint |
| **Kiln fuels** | Fuel mix and AF substitution; Cl/S bypass limits; GHGRP (DR:85-91, DR:133, DR:145) | none (gas species only) | HHV and CO₂ factor per fuel; moisture, ash, S, Cl, volatile matter; tire and plastics composition | **40 CFR 98 Subpart C Table C-1** (eCFR API, versioner 2026-11-01): bituminous 24.93 mmBtu/short ton and 93.28 kg CO₂/mmBtu; petcoke 30.00 and 102.41; tires 28.00 and 85.97; plastics 38.00 and 75.00; natural gas 1.026×10⁻³ mmBtu/scf and 53.06; wood (dry) 17.48 and 93.80 (**OK-PD**, FACT). Coal S, ash and Cl from USGS COALQUAL and EIA-923 (**OK-PD**, FACT[U]) | Upstream `CEMENT_KILN_FUELS.md` (UA-FSIM-13). Cl, S and ash ranges kept FC-private until a US Gov source row is read |
| **Process CO₂ and GHGRP** | Compliance reporting; CO₂ per tonne (DR:133, DR:145) | CO₂, CaO and MgO molar masses | Regulatory constants and equations | **Subpart H Eq. H-3**: 0.785 t CO₂/t CaO, 1.092 t CO₂/t MgO; default raw-material TOC 0.2 % (eCFR API; **OK-PD**, FACT) | FC-native formula cards (`StandardConformance`) plus KAT parity with matdb molar masses (KAT-2) |
| **Refractories** | Kiln campaign length and shutdown planning (DR:85) | none (AD96 alumina is a technical ceramic) | k(T), density, cp, max service temperature, wear rate for magnesia-spinel, alumina and fireclay brick, castables, coating | Manufacturer datasheets (**ATTR**; terms OPEN); ASTM C201 and C182 methods (FACT[U]) | FC-private first. Upstream only for sources with explicit redistribution |
| **Grinding media and liners** | Mill maintenance and wear cost (DR:85) | 2 forged-ball packs (spec values) | High-chrome cast media for cement; wear g/t | Vendor sheets (**ATTR**, OPEN); papers (ATTR) | FC-private; Archard pattern (`fs-tribo`) |
| **Cement finish grinding** | Mill setpoints, Blaine target, energy (DR:85, DR:217-219) | Bond (P80 ≥ 70 µm), Austin PBM, circuits | Fine-grinding correction, separator Tromp curve, Blaine ↔ PSD, VRM and HPGR | Rowland/Bond EF5 (FACT[U], ATTR); open separator papers (ATTR) | UA-FSIM-7. Meanwhile an FC card with its own refusal |
| **Cement products** | Product schedule, Type I/II vs IL, inventory (DR:46) | none | Composition envelopes for C150 types, C595 IL/IS/IP/IT, C1157 GU/HE/MS/HS/MH/LH | ASTM C150/C595/C1157 (copyrighted; numbers FACT[U]); mill certificates (private) | FC-native spec cards (`StandardConformance`), citation only |
| **SCMs** | SCM substitution, supply shocks (DR:54, DR:207) | none | Oxide composition, density, Blaine, LOI, strength activity index, R3 reactivity, glass content | Zenodo LC³ hydration 17715703 (**OK-CC**, CC-BY-4.0); Zenodo 24108549 "SCMs Dataset – Cylinder Compressive Strength" (**OK-CC**); ASTM C618-26/C989-26/C1240 limits (FACT[U] per DR:54) | Upstream `CEMENT_SCM_REACTIVITY.md` from CC sources; spec limits FC-native |
| **Hydration (heat, degree)** | Mass-concrete placement, precast cycle, cold-weather (DR:50, DR:52) | none (only `LimeHydration` and `AnhydriteHydration` endpoints) | Isothermal calorimetry curves; Schindler–Folliard α(t_e) parameters (α_u, τ, β); Hu from Bogue phases; E_a | **Zenodo 15212785** "Isothermal calorimetry database of 65 cements and approximations", Šmilauer and Reiterman, 2025-04-14, 20 °C, w/c mostly 0.40–0.45, ≥237 h (**OK-CC**, CC-BY-4.0, FACT); VCCTL (**OK-MIT**; bundled-data provenance OPEN); Schindler & Folliard 2005 (ATTR, FACT[U]) | Upstream `CEMENT_HYDRATION.md`: curves as `curve` claims over `cure-age`, axis `isothermal-temperature`; α(t_e) as a constitutive-v1 card |
| **Strength and maturity** | Stripping and form cycling; acceptance risk; target mean margin (DR:52, DR:119, DR:207) | Room-state strength snapshots (§3.6); refusals for cross-mix and cross-age; `ShiftedMobility` integrator | Strength–age law (ACI 209 t/(a+bt), CEB exponential); strength–maturity (C1074 FHP, Nurse–Saul); w/cm law (Abrams); E_a | Zenodo 18205021 curing-temperature effects (**OK-CC**); 24108549 (**OK-CC**); UCI "Concrete Compressive Strength" (Yeh 1998; CC-BY-4.0 per UCI, FACT[U]); ACI 209R-92 coefficients (FACT[U]) | Strength laws are **FC-native cards** (Rule 1: law, not data). Upstream asks only for the maturity oracle (UA-FSIM-6) and the coupling (UA-FSIM-1) |
| **Mechanical properties** | Precast design check; customer spec (P2) | Mander fiber law; `young-modulus` snapshots | Ec–f′c (ACI 318 57,000√f′c psi, FACT[U]); tensile and flexural from f′c; Poisson; CTE by aggregate type | ACI 318 (copyright; FACT[U]); joint aggregate CTE (§5) | FC-native `StandardConformance` cards; **never** a matdb correlation (D6, no promotion of correlations) |
| **Creep and shrinkage** | Precast/prestressed camber; slab curling claims (P2–P3) | none for concrete (Norton is for metals; `fs-porous` "drying shrinkage coupling" at `solver1d.rs:604` is food) | Aging-viscoelastic compliance J(t,t′); drying and autogenous shrinkage | **Zenodo 8150177** "Creep and Shrinkage Database of Laboratory Data", 2023-07-15, xlsx and MySQL, CC-BY-4.0 (**OK-CC**, FACT); B4 equations (RILEM, ATTR) | UA-FSIM-3 (law) plus upstream data pack. FC v1 uses ACI 209 cards |
| **Chloride and corrosion** | Spec compliance and service-life bids, durability claims (DR:121) | Fick + Langmuir solute transport | D(t) aging, D(T), surface concentration build-up, threshold, propagation | **Zenodo 8184530** RCM chloride migration (NT Build 492 and others) (**OK-CC**, CC0, FACT); Life-365 (**RESTRICTED**: "© Copyright Life-365™. All Rights Reserved.", FACT) | UA-FSIM-4. Life-365 is Pattern only |
| **Carbonation** | Embodied-CO₂ uptake claims; durability (DR:121, DR:145) | none | k_c (mm/√yr) by binder and exposure | **Zenodo 19409803**, 48 mixes, slag series (**OK-CC**, CC-BY-4.0, FACT) | Upstream data; FC √t card |
| **ASR, freeze–thaw, sulfate** | Aggregate–SCM pairing; warranty risk (DR:121) | none (`water_freeze_thaw` example is water phase change; FACT) | C1260/C1293 expansion, C1778 prevention level, C666 durability factor, C1012 expansion | ASTM (copyright, FACT[U]); FHWA ASR reference reports (**OPEN**: disclaimer, not licence) | FC-native classification cards; joint with aggregates (§5) |
| **Reinforcement** | Rebar procurement for precast; corrosion bids (P3) | A615 Gr 60 ×2 cohorts; structural steels | A706, A1035, epoxy-coated, galvanized, GFRP, A416 strand, steel and macro-synthetic fibers | Mill test-report statistics (ATTR); FHWA/NIST (**OPEN**) | P3. FC-private price and spec identity first |
| **Admixtures** | Mix optimisation, set control in hot/cold weather (DR:50, DR:207) | none | C494 type A–G, C260, C1017: dosage range, water reduction, set shift, air | Vendor PDS (ATTR; terms OPEN); papers (ATTR) | FC-private `cemdb`. Effects as FC response cards |
| **Fresh concrete and rheology** | Dispatch, retempering, the removed 90-minute rule (DR:101, DR:217) | HB/Bingham pipe card (NIST SP 946 cited) | Slump ↔ yield stress; slump loss vs time and temperature; pumping lubrication layer | NIST SP 946 (**OK-PD**, FACT[U]); papers (ATTR) | FC-native slump-loss card; UA-FSIM-16 for pumping |
| **Mass-concrete thermal** | Placement temperature, cooling, insulation (DR:50) | Transient conduction; convection cards | Hydration source term; ACI 207 limits (FACT[U]) | Hydration sources above; ConcreteWorks (**OPEN**) | UA-FSIM-1 + Worker truth surfaces |
| **Bulk handling (silos, pneumatic)** | Terminal and silo inventory, truck loading (DR:85) | none (Janssen hit is acoustic) | Cement and fly-ash bulk density, wall friction, Janssen K, flowability | Papers (ATTR); standards (FACT[U]) | FC card (Janssen KAT-8); UA-FSIM-15 |
| **Embodied carbon and GWP** | Low-carbon mix bids, EPDs (DR:145) | CO₂ molar mass only | Grid factors (EPA eGRID, **OK-PD**, FACT[U]); industry EPD values (licence **OPEN**) | eGRID; Table C-1; Subpart H | FC-native accounting (R4 owns this); matdb gives only stoichiometry |

**FACT: false friends that FC must not consume.**

| Item | Why it looks relevant | Why it is not |
|---|---|---|
| `caloric/proximate.rs` | "proximate analysis" | Choi–Okos food composition |
| `fs-porous` kinetics | reaction cards | food cards |
| `fs-porous solver1d.rs:604` | "drying shrinkage" | bread/food shrinkage coupling |
| `fs-material/examples/water_freeze_thaw.rs` | "freeze–thaw" | water phase change |
| `fs-couple` "Janssen" | silo pressure name | acoustics reference |
| `fs-control` | "control" | motor d/q PI loop |
| `fs-gas` reactive Euler | "reactive gas" | shock-capturing, inviscid |
| `alumina-ad96/ad995` | "alumina" | technical ceramics, not refractory brick |
| `creep.rs` Norton | "creep" | metal creep |
| CFAST concrete rows | "concrete" | fire-model inputs, not specimens |

---

## 5. Joint aggregate interface with franken_aggregates (`AGG-PROP-v1`, DESIGN)

**FACT.**
- AGG-R3 (same frankensim HEAD) proposes:
  - a four-identity model (mineral ≠ lithology ≠ source/facility/bench ≠ product at a sampling point);
  - method-keyed property names (e.g. `la-abrasion-loss-astm-c131-grading-b-500rev`);
  - a method-precision pack;
  - a sealed local corpus `aggdb`;
  - a correlation card `agg-concrete-water-demand-v1`.
- It also records that **no ASTM aggregate method appears anywhere in matdb**.
- The aggregates R5 mentions franken_concrete only as "demand-side research for ready-mix customers". **No interface exists yet.**
- I made no write in `~/projects/franken_aggregates`.

### 5.1 What FC consumes, by reference

| Field | Method (FACT[U] for method identities) | Concrete decision | Owner |
|---|---|---|---|
| Identity: source / facility / bench / product / sampling point | AGG four-identity model | Lot traceability; pit change → e-process alarm | Aggregates |
| Gradation, FM | C136, C33 limits | Mix proportioning, water demand | Aggregates |
| Bulk SG (OD, SSD), absorption | C127, C128 | Yield; batch-water correction | Aggregates |
| Dry-rodded unit weight | C29 | ACI 211 coarse-aggregate volume | Aggregates |
| LA abrasion, soundness, Micro-Deval | C131/C535, C88, D6928 | Spec compliance (C33 class) | Aggregates |
| ASR reactivity | C1260, C1293, C1778 classification inputs | Prevention level, SCM dose | Aggregates (measurement); FC (C1778 prevention level, which needs structure class and exposure) |
| CoTE | TxDOT CRSQC column (unit unprinted, AGG-R3) | Thermal cracking risk; paving | Joint; unit OPEN |
| Flat/elongated, angularity | D4791, C1252 | Water demand, pumpability | Aggregates |

### 5.2 Concrete needs checked against AGG-R3 (DESIGN asks to aggregates; coverage is FACT, from reading AGG-R3 (wt 2026-11-28))

| # | Need | Why concrete needs it | AGG-R3 coverage (FACT, anchor) | Proposed key (kebab-case, method-keyed) |
|---|---|---|---|---|
| A1 | **Total and surface moisture as a time-varying stockpile state at batching time** | Batch-water correction is a leading daily source of w/cm error (FACT[U]) | **Partial.** Moisture is an *input axis* to screen and dryer cards (`AGG-R3:612, 627`), not a state stream at the batch plant | `total-moisture-content-astm-c566` (1) with axes `sampling-time`, `stockpile-id`, `weather-state`, delivered as a state stream rather than a static claim |
| A2 | Aggregate thermal conductivity and heat capacity | Mass-concrete and steam-cure models; aggregate dominates concrete k (FACT[U]) | **Absent** (no conductivity or heat-capacity hits in AGG-R3) | `thermal-conductivity` + `lithology` selector; `specific-heat-capacity` |
| A3 | Aggregate elastic modulus | Concrete E, restraint and shrinkage | **Absent** (`young-modulus` appears only as a granite *refusal*, `AGG-R3:763`) | `young-modulus` + `modulus-method` |
| A4 | Acid-soluble chloride and sulfate on all products | ACI 318 chloride limits; sulfate attack | **Partial**: RCA only (`AGG-R3:407`) | `acid-soluble-chloride-mass-fraction-astm-c1152`; `sulfate-mass-fraction` |
| A5 | C1778 prevention level (reactivity × structure class × exposure) | Picks SCM dose and low-alkali cement | **Partial**: C1778 thresholds noted as FACT[U] (`AGG-R3:462`). Prevention level needs structure data, which FC owns | Aggregates: reactivity class. FC: `asr-prevention-level` |
| A6 | CoTE with method identity | Thermal cracking; paving | **Planned**: "CoTE of aggregate / concrete (Tex-428-A; AASHTO T336)" with unit refusal (`AGG-R3:528-531`) | Co-own the unit test; `linear-thermal-expansion-coefficient` + `cte-method` |
| A7 | Sulfide (pyrrhotite) content of the *product* | Pyrrhotite-bearing aggregate damages concrete (FACT[U]); matdb already distinguishes α-FeS and Fe₇S₈ (`MINING_PYRRHOTITE.md`, FACT) | **Partial**: pyrrhotite listed under clay/shale contaminants (`AGG-R3:409`) | `total-sulfur-mass-fraction`; `pyrrhotite-mass-fraction` + `mineral-quantification-method` |
| A8 | Lightweight aggregate (C330) | Lightweight mixes; all four Moreno packs are lightweight-aggregate concretes (FACT) | **Absent** (no lightweight or C330 hits) | `aggregate-class` selector (`normal-weight`, `lightweight-c330`, `rca`) |
| A9 | RCA (attached mortar, high absorption) | Recycled-content mixes | **Planned** (`AGG-R3:407, 598`) | reuse aggregates' keys |
| A10 | Lot-to-lot variance, not only means | Strength SD drives the target mean (DR:119) | **Planned**: method-precision pack (`AGG-R3:562-565`) | Every claim carries `uncertainty absolute` or a sample profile; FC's consumer refuses `unstated` for batching use |

### 5.3 Interface mechanics (DESIGN)

- **By reference, never by copy.** FC stores `(aggdb_corpus_id, pack_id, pack_blake3, property_key, axis_point, evidence_colour)`. FC's sealed `cemdb` may cache the value only with that tuple attached.
- **Ownership.**
  - Aggregates owns measurement keys and their method-precision.
  - FC owns concrete-response cards (water demand → w/cm, ASR prevention level, thermal-mass inputs).
  - `agg-concrete-water-demand-v1` should be **co-owned**: aggregates defines inputs, FC defines response and validity. This is OPEN (O-5).
- **Refusal.** If a key is absent or `unstated`, FC falls back to an FC-default class card, marked `Estimated` with a widened prior. FC never silently uses another lithology's values.
- **Version handshake.** Interface version `AGG-PROP-v1`, with a JSON schema in each repo and a golden fixture of 10 rows. Gate **GATE-FC-AGG-IFACE**: both repos' golden fixtures match bit-for-bit.
- **Transport.** A file drop at a pinned corpus id. No shared process and no shared crates (an asupersync-free boundary).


---

## 6. Expansion program (DESIGN unless labelled)

Doctrine (FACT, §3.3): Rule 1 "compose, do not enumerate"; the upstream menu is "card data + oracle tests for existing leaf laws"; D6 bars promoting correlations. FC therefore splits its work three ways:
- **(i) Upstream card data and oracle tests**, following the mining pattern: guide, manifest/source, xtask test with a refusal.
- **(ii) FC-native laws and formula cards**: strength–age, Bogue, ACI spec cards, kiln zone balance.
- **(iii) Upstream capability asks** (§9), which wait on owner acceptance.

### 6.1 Proposed guides (upstream in `fs:data/matdb/seed-v1/`, mirroring `MINING_*.md`)

| Guide | Scope | First packs | KAT | Gym decision | Priority |
|---|---|---|---|---|---|
| `CEMENT_KILN_FUELS.md` | Table C-1 HHV and CO₂ factors; Subpart H constants | `fuel-*-40cfr98-c1` (14 fuels) | KAT-10, KAT-11 | Daily fuel mix and AF substitution; GHGRP (DR:91, DR:133) | **P0** |
| `CEMENT_CALCINATION.md` | Single-set CaCO₃ → CaO + CO₂; MgCO₃ and dolomite; high-T cp | `carbon-dioxide-gas-nbs1989-thermochemistry`; high-T cp packs for calcite and CaO | KAT-1, KAT-2, KAT-3, KAT-12 | Kiln heat balance; process CO₂ (DR:48, DR:145) | **P0** |
| `CEMENT_HYDRATION.md` | Isothermal calorimetry curves; hydration-card parameters | `cement-calorimetry-smilauer2025-*` (65 cements, CC-BY-4.0) | KAT-5 (via `ShiftedMobility`) | Precast cycle, mass placement, cold weather (DR:52) | **P0** |
| `CONCRETE_STRENGTH_AGE.md` | Strength curves over `cure-age`, `cure-temperature`, w/cm, SCM | CC-BY strength datasets (Zenodo 24108549, 18205021) | KAT-13, KAT-15 | Mix design, target-mean margin, stripping (DR:119, DR:207) | **P0** |
| `CEMENT_CLINKER_PHASES.md` | SRM 2686a/b certified, reference and information values | `clinker-srm2686a-nist` | KAT-4 | Kiln quality and Bogue control (DR:48) | P1 |
| `CEMENT_SCM_REACTIVITY.md` | SCM oxides, fineness, activity index, R3 | LC³ (Zenodo 17715703) and others | KAT-4-style composition closure | SCM substitution under supply shocks (DR:54) | P1 |
| `CEMENT_FINISH_GRINDING.md` | Fine-grinding regime, Blaine ↔ PSD, separator | — (needs UA-FSIM-7) | KAT-9 (refusal today) | Mill setpoints; energy (DR:217-219) | P1 |
| `CONCRETE_CHLORIDE_CARBONATION.md` | RCM D_nssm; carbonation depth | Zenodo 8184530 (CC0); 19409803 (CC-BY) | KAT-6, KAT-16 | Durability spec and bids (DR:121) | P1 |
| `CONCRETE_THERMAL_MASS.md` | Concrete and aggregate k, cp, CTE; hydration source | existing Moreno and CFAST rows, plus AGG-PROP-v1 references | KAT-5 coupling | Mass placements (DR:50) | P1 |
| `CEMENT_REFRACTORIES.md` | Brick and castable k(T), density | only sources with redistribution granted | — | Kiln campaign planning | P2 |
| `CONCRETE_CREEP_SHRINKAGE.md` | NU/RILEM laboratory database | Zenodo 8150177 (CC-BY-4.0) | B4 or ACI 209 parity (after UA-FSIM-3) | Precast camber (P2) | P2 |
| `CONCRETE_ASR_FREEZE_THAW.md` | Expansion and durability-factor data | sources with OK-CC licences only | classification cards | Aggregate–SCM pairing (DR:121) | P2 |
| `FRESH_CONCRETE_RHEOLOGY.md` | Yield stress and plastic viscosity vs time and temperature | NIST SP 946 (OK-PD) and others | KAT-7 | Dispatch and retempering (DR:101) | P2 |
| `CEMENT_BULK_HANDLING.md` | Bulk density, wall friction, Janssen | ATTR papers | KAT-8 | Terminal and silo inventory | P3 |
| `CONCRETE_REINFORCEMENT.md` | A706, strand, fibers | ATTR/OPEN | — | Precast procurement | P3 |
| (FC-private) `cemdb/ADMIXTURES` | C494 types: dosage response | vendor PDS | — | Mix optimisation (DR:207) | P2 |

### 6.2 Pack families and keys, aligned to the existing vocabulary (§3.7)

| Family | Header / profile | Properties (canonical, unit) | Axes (canonical) | Licence route |
|---|---|---|---|---|
| Fuels (C-1) | material-tsv v3 | `higher-heating-value-per-mass` (J/kg; source mmBtu/short ton kept as an observation), `higher-heating-value-per-volume` (J/m³, gases), `co2-emission-factor-per-energy` (kg/J; source kg/mmBtu) | `fuel-type` selector; `heating-value-basis` (`hhv`); `regulatory-source` (`40cfr98-subpart-c-table-c1`); `source-standard-state` | `Work-of-the-US-Government` |
| Process-CO₂ constants | material-tsv v1 | `co2-per-oxide-mass-ratio` (1) | `oxide` (`cao`, `mgo`); `regulatory-source` (`40cfr98-subpart-h-eq-h3`) | US Gov |
| Calcination thermochemistry | existing thermochem form | `standard-molar-formation-enthalpy`, `standard-molar-isobaric-heat-capacity` (curve over `temperature`), `standard-molar-entropy` | `source-elemental-reference-nbs1989` (or `-janaf`, `-usgs-b2131`), `source-phase-calcite`, `source-standard-state`, `temperature`, `pressure` | NBS/NIST (OK-PD) |
| Clinker SRM | v5 sample | `phase-mass-fraction` (1); `oxide-mass-fraction` (1); `loss-on-ignition` (1) | `clinker-phase` selector (`alite`, `belite`, `aluminate`, `ferrite`, `periclase`, `alkali-sulfate`, `aphthitalite`, `arcanite`); `phase-quantification-method` (`qxrd-rietveld`, `sem-image`); `certification-class` (`certified`, `reference`, `information`); `oxide` selector; `oxide-method` (`xrf-fused-bead`, `aas`) | NIST (OK-PD) |
| Bogue potential (FC-native) | constitutive-v1 | `potential-phase-mass-fraction` (1), **a different key from `phase-mass-fraction`** | `clinker-phase`; validity `alumina-ferrite-ratio` ≥ 0.64 | citation to ASTM C150 (counsel OPEN) |
| Calorimetry | v3 curve | `heat-flow-per-binder-mass` (W/kg) and `cumulative-heat-per-binder-mass` (J/kg) over `cure-age` (s) | `isothermal-temperature` (K); `water-cement-mass-ratio`; `cement-class` selector (`cem-i`, `cem-ii-s-l`, `cem-iii`, `cem-v`, `aas`, `csa`); `cement-identity` | CC-BY-4.0 |
| Hydration card (FC/upstream) | constitutive-v1 | params `ultimate-degree-of-hydration` (1), `hydration-time-parameter` (s), `hydration-shape-parameter` (1), `apparent-activation-energy` (J/mol), `total-heat-of-hydration` (J/kg) | validity `cure-temperature` (K), `water-cementitious-mass-ratio`, `scm-mass-fraction` | DESIGN; values from CC data fits |
| Strength | v3 curve | `compressive-strength` (Pa) over `cure-age` | `cure-temperature`; `cure-relative-humidity`; `water-cementitious-mass-ratio`; `scm-mass-fraction` + `scm-type`; `binder-mass-content` (kg/m³); `air-content`; `test-method`; `specimen-geometry` | CC-BY / CC0 |
| Creep and shrinkage | v3 curve | `creep-compliance` (Pa⁻¹) over `load-duration`; `drying-shrinkage-strain` (1) over `drying-duration` | `loading-age`; `cure-relative-humidity`; `specimen-volume-to-surface-ratio` (m); `cement-class` | CC-BY-4.0 |
| Chloride | v3 | `chloride-migration-coefficient-nt-build-492` (m²/s); `apparent-chloride-diffusion-coefficient` (m²/s); `surface-chloride-mass-fraction` (1) | `cure-age`; `water-cementitious-mass-ratio`; `scm-type`; `moisture-state` (`saturated`) | CC0 |
| Carbonation | v3 curve | `carbonation-depth` (m) over `exposure-duration`; `carbonation-coefficient` (m·s⁻⁰·⁵) | `co2-volume-fraction`; `cure-relative-humidity`; `exposure-regime` (`accelerated`, `natural-sheltered`, `natural-unsheltered`) | CC-BY-4.0 |
| SCM | v3 | `oxide-mass-fraction`; `blaine-specific-surface` (m²/kg); `strength-activity-index` (1); `loss-on-ignition` | `scm-type` (`fly-ash-class-f`, `fly-ash-class-c`, `slag-grade-100`, `slag-grade-120`, `silica-fume`, `calcined-clay`, `natural-pozzolan`, `ground-glass`, `limestone`); `cure-age` | CC-BY or ATTR |
| Refractory | v3 curve | `thermal-conductivity` over `temperature`; `density`; `maximum-service-temperature` (K) | `refractory-class` selector | redistribution-granted only |
| Bulk solids | v3 | `bulk-density` (kg/m³); `wall-friction-angle` (rad); `effective-angle-of-internal-friction` (rad); `janssen-lateral-pressure-ratio` (1) | `consolidation-stress` (Pa); `wall-material` | ATTR |
| Fresh rheology | v3 curve | `yield-stress` (Pa), `plastic-viscosity` (Pa·s) over `elapsed-time-since-batching` | `fresh-concrete-temperature`; admixture class | OK-PD / ATTR |

All keys are kebab-case. Existing keys are reused: `compressive-strength`, `young-modulus`, `cure-age`, `cure-temperature`, `cure-relative-humidity`, `water-cement-mass-ratio`, `thermal-conductivity`, `specific-heat-capacity`, `standard-molar-*`. New keys are introduced only where the meaning differs, e.g. `water-cementitious-mass-ratio` and `potential-phase-mass-fraction`.

### 6.3 Validity-domain axes per card (declared bounds; queries outside them refuse)

| Card | Validity axes and bounds | Label |
|---|---|---|
| Bond ball mill (existing) | product P80 ≥ 70 µm | FACT (`comminution.rs:68, 197-200`) |
| Calcination ΔH° | 298.15 K, 10⁵ Pa only, until high-T cp lands; then `temperature` 298–1,200 K for calcite | FACT for today; TARGET for the extension |
| Calorimetry-fitted hydration card | `water-cement-mass-ratio` 0.40–0.45, `isothermal-temperature` 293.15 K (the Zenodo 15212785 data range: "mostly 0.40–0.45", 20 °C) | FACT[U] (record description); DESIGN bound |
| Maturity E_a card | `cure-temperature` limited to the calibrating isotherms; TARGET 278–333 K once multi-temperature data exist | TARGET |
| Strength–age (ACI 209 form) | `cure-age` 1–90 d; `cure-temperature` 293 ± 2 K; moist cure; Type I/IL | FACT[U] (ACI 209R-92 basis); DESIGN bound |
| Chloride Fick | `moisture-state` = saturated; `cure-age` ≥ 28 d at test; constant D unless the D(t) card is declared | DESIGN |
| Carbonation √t | `exposure-regime` must match; `accelerated` is never queried as `natural` | DESIGN |
| Janssen | cohesionless powder; height/diameter ratio declared; quasi-static | DESIGN |
| Table C-1 | HHV basis; Tier 1/2 default use only | FACT[U] (40 CFR 98.33) |
| Bogue potential | A/F ≥ 0.64; never a measured phase | FACT[U] (C150 Annex) |

### 6.4 Known-answer oracle tests (KAT)

Values were computed this session from matdb FACT rows and verified web FACTs. The arithmetic is shown so that anyone can recompute it.

| KAT | Statement | Expected value | Tolerance | Label |
|---|---|---|---|---|
| KAT-1 | Single-set calcination ΔH°₂₉₈ (NBS 1989: calcite −1,206.92, CaO −635.09, CO₂(g) −393.509 kJ/mol; the CO₂ row is FACT[U] and must be added) | 178.321 kJ/mol. Today's mixed-set value is 178.308 kJ/mol (NBS calcite and CaO + JANAF CO₂) | exact arithmetic (≤10⁻⁹ relative) | DESIGN; value FACT (computed) |
| KAT-2 | CO₂/CaO = 44.0095/56.0794 and CO₂/MgO = 44.0095/40.3044 (matdb molar masses) vs Eq. H-3 | 0.784771 → 0.785 (Δ 0.03 %); 1.091928 → 1.092 (Δ 0.007 %) | rounding to 3 decimals | FACT (computed and eCFR) |
| KAT-3 | Mixed-reference reaction (NBS calcite + JANAF CO₂) must refuse or be declared mixed | refusal | — | HYPOTHESIS. Test: construct the endpoint with mismatched `source-elemental-reference-*` axes and expect a refusal (the doctrine "Neither is silently relabeled to combine reference sets" is FACT, `MINING_ACID_GENERATION.md`) |
| KAT-4 | Bogue on SRM 2686a XRF oxides (CaO 64.09, SiO₂ 21.71, Al₂O₃ 3.70, Fe₂O₃ 3.65, SO₃ 0.56 %) | C₃S 64.24 %, C₂S 13.78 %, C₃A 3.63 %, C₄AF 11.11 %. Certified QXRD: belite 18.68 ± 1.42 % (Bogue −4.90 points, outside U); aluminate 2.46 ± 0.67 % (+1.17 points, outside U) | 0.01 % points; the "outside U" assertion is mandatory | FACT (computed; certificate read); C150 coefficients FACT[U] |
| KAT-5 | Equivalent age via `ShiftedMobility` (r_ref = 1 s⁻¹, Arrhenius, E_a = 40,000 J/mol, T_ref = 293.15 K, R = 8.314462618 J/(mol·K)) | isothermal 313.15 K for 1 d → 2.85230 d; linear ramp 293.15 → 313.15 K over 1 d → 1.78733 d | 10⁻⁶ relative (the declared quadrature tolerance governs) | HYPOTHESIS (finding 6); values FACT (computed) |
| KAT-6 | Fick erfc: C/C_s = erfc(x/(2√(Dt))) with D = 1.0×10⁻¹² m²/s, x = 50 mm | t = 25 yr → 0.20813; t = 50 yr → 0.37344 (Julian years) | 10⁻⁶ absolute | DESIGN; values FACT (computed) |
| KAT-7 | Buckingham–Reiner: τ_y → 0 recovers Hagen–Poiseuille; plug radius r_p = 2τ_y L/ΔP | identities | 10⁻¹² relative | DESIGN, against `slurry/rheology.rs` |
| KAT-8 | Janssen asymptote σ_v∞ = ρ_b g D/(4 μ_w K), with ρ_b = 1,200 kg/m³, D = 10 m, μ_w = 0.4, K = 0.5 | 147.10 kPa | 10⁻⁹ relative | DESIGN (illustrative inputs) |
| KAT-9 | `BondSizeDomain::new` with product minimum 40 µm | refusal "uncorrected Bond model requires P80 >= 70 micrometres" | exact message | FACT (code); test DESIGN |
| KAT-10 | Table C-1 products | petcoke 3,072.3 kg CO₂/short ton = 3,386.6 kg/t; bituminous 2,325.5 kg/short ton = 2,563.4 kg/t; tires 2,407.2 kg/short ton = 2,653.4 kg/t; natural gas 54.44 kg CO₂/Mscf | 0.1 kg | FACT (computed from eCFR) |
| KAT-11 | Eq. H-3 vector with SRM 2686a oxides as a test vector: 0.785 × 640.9 + 1.092 × 48.1 kg/t | 555.63 kg CO₂/t clinker (regulatory); 555.48 (stoichiometric). Upper bound (all CaO and MgO carbonate-derived) | 0.01 kg | FACT (computed) |
| KAT-12 | Calcination heat per tonne clinker at 298 K: 0.6409 × 3,179.6 kJ/kg CaO | 2.038 GJ/t clinker. Must **not** be reported as kiln duty (`minerals.rs:122-125`); net clinker-formation heat is ≈1.7–1.8 GJ/t (FACT[U]) because silicate formation is exothermic | 0.001 GJ/t | FACT (computed) |
| KAT-13 | Moreno w/c 0.45, 28 d pack: w/c 0.55 or 7-day queries refuse through FC's consumer | refusal | — | FACT (existing upstream test `:288-300`); FC parity DESIGN |
| KAT-14 | `Unstated` uncertainty → no-claim | NoClaim | — | FACT (`query.rs:1478-1486`) |
| KAT-15 | ACI 209 strength–age, a = 4.0 d, b = 0.85 (moist-cured Type I) | f(3)/f₂₈ = 0.4580; f(7)/f₂₈ = 0.7035; **f(28)/f₂₈ = 1.0072** (the form is not exactly normalised; the test catches silent renormalisation); f(90)/f₂₈ = 1.1180 | 10⁻⁴ | coefficients FACT[U]; values FACT (computed) |
| KAT-16 | D(t) = D_ref (t_ref/t)^m with m = 0 reduces to KAT-6 | equality | 10⁻¹² | DESIGN |
| KAT-17 | Static modulus is never taken from a dynamic modulus | refusal | — | FACT (existing upstream test) |

### 6.5 Priority order tied to gym decisions (DR:252 decision calendar)

| Priority | Items | Gym decisions unlocked | Why now |
|---|---|---|---|
| **P0** (gym v0) | KAT-1/2/10/11/12; `CEMENT_KILN_FUELS`; `CEMENT_CALCINATION`; vocabulary alias table (UA-FSIM-11); maturity oracle (KAT-5, UA-FSIM-6); calorimetry data (`CEMENT_HYDRATION`); strength–age data | Daily kiln fuel mix and setpoints; GHGRP CO₂; mix design target mean; precast stripping time (DR:52, DR:119, DR:133, DR:252) | All sources are OK-PD or OK-CC and verified. Only matdb data plus FC-native cards are needed, so no capability ask blocks P0 |
| **P1** | Clinker SRM; SCM; chloride and carbonation; finish-grinding card (UA-FSIM-7); mass-concrete coupling (UA-FSIM-1); method precision (UA-FSIM-8, joint with aggregates) | Clinker quality vs fuel; SCM substitution; durability bids; mill energy; mass placements | Licences verified; capability asks pending |
| **P2** | Refractories; creep and shrinkage (UA-FSIM-3); ASR/F-T; admixtures (private); rheology and slump loss | Campaign planning; precast camber; warranty risk; hot-weather retempering | Licence or capability blockers |
| **P3** | Bulk handling; reinforcement; pumping (UA-FSIM-16); boards and AAC; pore chemistry | Terminal logistics; precast procurement | Low decision leverage in v1 |


---

## 7. Postures and the asupersync 0.7.0 question

### 7.1 Taxonomy

FACT:
- Forestry fixes six postures: "Consume, Lift, Data, Worker, Oracle, Pattern" (`ff:planning/PLAN_SPINE.md:68`, S7 #1).
- Forestry requires "Exactly one asupersync package id (`=0.7.0`) in the main closure … kernels never see a `Cx`" (`:69-70`, S7 #2).
- Forestry's matdb rule is "upstream only physical-property card data + oracle tests …; forestry data-consumes seed-v1 at a pinned commit" (`:72-73`, S7 #4).
- Forestry runs FrankenSim physics in a `worker-fsim` workspace on nightly-2026-07-06 and exchanges offline-fitted surfaces (FP §30, ADR-SUB-04, `:6979-7130`).
- Mining uses five postures (Consume, Subprocess, Lift, Oracle, Pattern) and is lift-only until GATE-FSIM-RECONV (MP §27-27.1, `:6173-6246`).

| Posture | Meaning for FC (DESIGN; follows forestry) |
|---|---|
| **Consume** | Normal Cargo dependency in FC's main closure. **Not allowed for any fs-* crate in v1** (see §7.3) |
| **Lift** | Copy a small pure kernel at a pinned commit into an `fconc-*` crate, with a `registries/lifts.toml` row (commit, path, blake3) and golden-hash tests (mining's pattern) |
| **Data** | Read `seed-v1` TSV sources at a pinned commit with FC's own reader. Licences and citations travel with every claim |
| **Worker** | Run frankensim code in a separate `worker-fsim` workspace (nightly-2026-07-06, frankensim's lock) that emits sealed artefacts (surfaces, query-answer fixtures). Never linked into `fconc` |
| **Oracle** | Use frankensim outputs, produced in the Worker, as known answers that FC's lifted or native code must match |
| **Pattern** | Re-implement the idea; no code or data copied |

### 7.2 Asupersync and toolchain facts

| Fact | Anchor | Label |
|---|---|---|
| Root `[patch.crates-io] asupersync = { path = "../asupersync" }`; comment says `xtask check-constellation` verifies the sibling head | `fs:Cargo.toml:195-201` | FACT |
| `fs-exec` uses `path = "../../../asupersync"`; fs-ledger and fs-matdb-store use `../../../frankensqlite` | `fs:crates/fs-exec/Cargo.toml:26` | FACT |
| 34 crates name asupersync directly | manifest grep | FACT |
| Committed lock: asupersync **0.6.2** (path) and fsqlite 0.5.0 | `fs:Cargo.lock:117-118` @HEAD | FACT |
| Working-tree lock (dirty, +286/−89): **two** asupersync ids: 0.6.2 (registry, via fsqlite 0.5.1 crates) and 0.7.0 (path) | `git diff --stat Cargo.lock` | FACT |
| `constellation.lock` pins asupersync **0.5.0 @ `7a0f2f55`** (v0.5.0-113, 2026-09-16); file last changed `70f21501c5` (2026-10-20) | `fs:constellation.lock` | FACT |
| frankensqlite HEAD `17176dfe4` declares `asupersync = { version = "0.7.0", default-features = false }` (since `2fd94f0f7`, 2026-11-27) | `frankensqlite/Cargo.toml:216` | FACT |
| asupersync working tree `22b64e628` = v0.7.0-231; tag `v0.7.0` = `d6364ac47` (2026-11-21) | `git describe` | FACT |
| Toolchain `nightly-2026-07-06`; `fs-qty` uses `#![feature(generic_const_exprs)]`; fs-evidence, fs-matdb and fs-thermochem depend on fs-qty | `fs:rust-toolchain.toml`; `fs:crates/fs-qty/src/lib.rs:20` | FACT |
| No fs-* crate is published on crates.io (404) | crates.io API | FACT |
| 72 of 195 crates have no non-optional path to asupersync or fsqlite | TOML closure walk | FACT |
| Physics crates FC wants (`fs-material`, `fs-conduction`, `fs-solid`, `fs-uq`, `fs-porous`, `fs-thermal`, `fs-lbm`, `fs-assimilate`, `fs-opt`, `fs-scenario`) all reach asupersync | same | FACT |
| LICENSE is "MIT License (with OpenAI/Anthropic Rider)" | `fs:LICENSE:1, 12-41` | FACT; effect on FC is OPEN (as forestry's OPEN-SUB-RIDER) |

**Answer to "can fs-* crates live in a closure pinned to asupersync 0.7.0?"**

- **Async-free crates (72):** yes, as far as asupersync goes, because they never pull it. This covers fs-matdb, fs-thermochem, fs-evidence, fs-rand, fs-eproc, fs-voi, fs-robust, fs-dimine, fs-sparse, fs-regime, fs-fab and fs-blake3. **However:**
  - fs-matdb, fs-thermochem, fs-evidence, fs-voi, fs-robust, fs-dimine, fs-regime and fs-fab need nightly `generic_const_exprs` through fs-qty (FACT);
  - none are on crates.io, so they would enter by git or path (FACT).

  A path dependency to a sibling breaks FC's pinned-closure rule, and a git dependency pins a 195-crate workspace. Classification: **DESIGN — Lift for the stable-toolchain kernels (fs-rand, fs-eproc, fs-voi/fs-robust formula cores); Data for matdb; never Consume.**
- **Physics crates:** asupersync arrives through `fs-exec` by path. Whether frankensim at `1db0c116` builds with a *single* asupersync 0.7.0 id once frankensqlite HEAD is used is a **HYPOTHESIS**.
  - Test, run by someone with build permission in a sandbox: `git archive` frankensim@1db0c116, asupersync@v0.7.0 and frankensqlite@17176dfe4 into sibling dirs.
  - Then `cargo +nightly-2026-07-06 tree -i asupersync -e normal` and `cargo check -p fs-material -p fs-conduction -p fs-matdb`.
  - Pass criterion: exactly one `asupersync v0.7.0` in the tree and green checks.
  - Even if it passes, the nightly toolchain and `../../../` paths keep these crates in the **Worker** posture.

### 7.3 Posture per frankensim asset for FC v1 (DESIGN)

| Asset | Posture | Reason |
|---|---|---|
| `seed-v1` TSV (the 108 relevant packs and future CEMENT_* packs) | **Data** (pinned commit; FC reader; parity Oracle) | Forestry S7 #4 precedent; licences travel per claim |
| `fs-matdb` query semantics (refusals, NoClaim, receipts) | **Pattern + Oracle** (worker emits query-answer fixtures) | Nightly fs-qty; FC must reproduce the refusals (KAT-13, KAT-14, KAT-17) |
| `fs-evidence` colour algebra | **Lift** (mining precedent with a stable shim) | Small and pure; Estimated/NoClaim semantics |
| `fs-rand` Philox streams | **Lift** | Determinism of world generation |
| `fs-eproc`, `fs-voi`, `fs-robust` | **Lift** | Pure std; monitoring, VOI, CVaR |
| `fs-dimine::fit_power_law` | **Pattern** | Nightly via fs-qty; trivial to re-implement |
| `fs-thermochem` NASA-9 evaluator and stoichiometry | **Pattern + Oracle** (worker evaluates gas enthalpies for the KAT fixtures) | Nightly; FC needs only a few species |
| `fs-material::healing::kinetics` (equivalent age) | **Oracle** (worker) + **Pattern** (FC's maturity integrator) | asupersync via fs-exec |
| `fs-material::comminution` | **Oracle** for raw-mill Bond/Austin; **Pattern** for FC's fine-grinding card | Refusal semantics preserved |
| `fs-material::porous…solute` | **Oracle** (erfc parity) + **Pattern** | Chloride rung |
| `fs-material::slurry::rheology` | **Oracle** + **Pattern** | Paste and grout rung |
| `fs-conduction` transient + `fs-convection` cards | **Worker** (mass-concrete and kiln-shell truth surfaces) + **Pattern** (FC's 1-D rung) | Truth model only |
| `fs-uq` (KL, MLMC) | **Worker** + **Pattern** | Random fields for durability truth |
| `fs-ledger`, `fs-session`, `fs-system`, `fs-matdb-store` | **Pattern** | FC's own fsqlite and asupersync stack (R5 owns this) |
| `fs-frame`, `fs-solid` fiber | **Oracle** (P2 precast sanity) | Out of v1 scope |

**Gate GATE-FC-FSIM-RECONV** (DESIGN, mirrors mining's GATE-FSIM-RECONV). FC may move any fs-* crate from Lift or Worker to Consume only when all of the following hold:
1. frankensim's committed lock and `constellation.lock` agree on one asupersync id equal to FC's (`=0.7.0`);
2. no `../../../` path dependencies remain on the consumed crates (FD-FSIM-06 precedent);
3. the consumed crates build on stable or on FC's toolchain;
4. the crates are published or git-pinnable without the full workspace.

**KILL-FC-FSIM:** if the gate is not met by FC milestone M3 (OPEN), FC stays permanently Lift/Data/Worker.

---

## 8. frankensim's own roadmap for concrete-relevant physics

| Plan item | Anchor | Concrete relevance | Label |
|---|---|---|---|
| Flagship §15.2: seismic-minimal building frame with Mander concrete, Menegotto–Pinto steel, Kanai–Tajimi ground motion, e-stopped fragility and CVaR | `fs:COMPREHENSIVE_PLAN_FOR_FRANKENSIM.md:683-692`; `fs-frame/src/lib.rs:1-14` | The **only** concrete content in the main plan; structural, outside FC v1 | FACT |
| Doctrines D6 (no promotion of correlations), D7 (reduced fidelity is a lane), D9 (verification ≠ validation), D10 (things age) | `NEW_DOMAINS.md:244-275` | Constrain how FC labels strength–age, Bogue and durability outputs | FACT |
| §5.10 materials: vocabulary includes creep, aging and corrosion; "A source citation alone does not automatically make a handbook value `Validated`" | `NEW_DOMAINS.md:1771-1812` | Evidence ceiling for FC data | FACT |
| §5.12 degradation: "A standards formula earns `StandardConformance`" | `NEW_DOMAINS.md:1939-1980`; `StandardConformance` appears only in `fs-vmanifest/src/i14.rs:5636` | The class FC needs for ACI/ASTM formula outputs; not yet an fs-evidence colour | FACT |
| §5.13 porous media: Darcy, Fick, Maxwell–Stefan, sorption, Richards, Biot planned [F→M] | `NEW_DOMAINS.md:1981-2000` | Moisture and chloride transport in concrete could ride this later | FACT |
| No cement, kiln, civil-construction or mining domain chapter | `NEW_DOMAINS.md` headings | FC cannot wait on upstream | FACT |
| Material data expansion: A615 Gr 60 rebar priority A, "Rebar remains a separate reinforcement constituent; it does not turn concrete into one isotropic material" | `fs:docs/MATERIAL_DATA_EXPANSION_PLAN.md:305` | Matches FC's identity rules | FACT |
| "B / medium–high: Concrete, cement paste/mortar, brick and gypsum … Complete one documented normal-weight concrete mix … Fire, dehydration, cracking and creep require their own supported models. Cement powder, cured paste, mortar and concrete remain different identities." | `MATERIAL_DATA_EXPANSION_PLAN.md:310` | **An upstream hook for FC's packs.** The "one documented normal-weight concrete mix" item is open (checklist `:365`) | FACT |
| Asphalt, sand, gravel, limestone at priority B–C; "asphalt/soil for civil simulation" | `:316, :371` | Aggregate overlap; coordinate with franken_aggregates | FACT |
| Bridge plan superseded 2026-11-24 by epic `frankensim-rc-1109-root-3gc12` | `fs:COMPREHENSIVE_BRIDGE_PLAN_FOR_FRANKENSIM.md:3` | Execution is tracked in beads, not plan prose | FACT |
| Capability maturity: nothing above L2; matdb, comminution and healing are unregistered | `fs:capability-maturity.json:4` | FC must quote L-levels and never say "validated" | FACT |
| **Net reading:** no visible upstream plan delivers cement chemistry, hydration, maturity coupling, aging creep, kiln or silo physics | above | FC builds these (Lift/Pattern) and offers card data and oracles upstream | DESIGN |


---

## 9. Upstream asks UA-FSIM-n (DESIGN)

Types:
- **CARD** = card data;
- **ORC** = oracle test for an existing leaf law;
- **CAP** = new capability or law;
- **INFRA** = build or governance.

"Menu" records whether the ask fits `fs:AGENTS.md:262-265` before Component contract v1. CAP asks need an owner exception or must wait for v1.

| ID | Ask | Type | Menu | Priority | Rationale (anchor) | Gym decision served |
|---|---|---|---|---|---|---|
| **UA-FSIM-1** | A hydration heat-source term driven by local equivalent age (Schindler–Folliard-class α(t_e) card) and coupled into `fs-conduction::transient` | CAP + CARD | partial (card yes, coupling no) | P1 | Transient conduction exists, but no source term (`transient.rs:1-40`); the maturity integrator exists (`healing/kinetics.rs:62`) | Mass-concrete placement temperature, insulation and cooling; precast steam-cure cycle (DR:50, DR:52) |
| **UA-FSIM-2** | Add a `CalciteCalcination` endpoint to `MineralReaction`; add `carbon-dioxide-gas-nbs1989-thermochemistry` (single reference set); add calcite and CaO high-T cp packs | CARD + small CAP | yes for the cards; endpoint OPEN | **P0** | No calcite calcination at `minerals.rs:228-404`; no single-set calcination (finding 3); cp coverage stops at 500/1,000 K | Kiln heat balance, fuel rate, process CO₂ (DR:48, DR:145) |
| **UA-FSIM-3** | Aging viscoelastic creep and shrinkage law (B3/B4 or MC2010 solidification) as a `fs-material` constitutive card, calibrated on the CC-BY NU/RILEM database | CAP | no | P2 | Only Norton (metals) and Maxwell/Zener exist (`creep.rs:1-12`; `visco.rs`) | Precast/prestressed camber and loss; slab curling claims |
| **UA-FSIM-4** | Time- and temperature-dependent D(t, T) for `porous…solute`; surface build-up; threshold event; carbonation √t card | CAP + CARD | partial | P1 | The solute carrier has constant D (`solute.rs:1-40`) | Service-life bids; durability spec compliance (DR:121) |
| **UA-FSIM-5** | Clinker-phase thermochemistry cards (C₃S, β-C₂S, C₃A, C₄AF: Δ_fH°, S°, cp(T)) from sources with redistribution granted | CARD | yes | P1 | Zero clinker phases in matdb (§3.6) | Clinker quality vs fuel; Bogue control |
| **UA-FSIM-6** | Oracle tests for existing leaf laws, framed as concrete KATs: `ShiftedMobility` = C1074 equivalent age (KAT-5); solute erfc (KAT-6); Buckingham–Reiner identities (KAT-7); Bond refusal at 40 µm (KAT-9) | ORC | **yes** | **P0** | Exactly the accepted menu; locks semantics FC lifts or patterns | Stripping time; durability; paste pumping; mill domain honesty |
| **UA-FSIM-7** | Fine-grinding regime: Rowland-class correction below 70 µm, or a separate VRM/air-separator (Tromp) card plus a Blaine ↔ PSD relation | CAP | no | P1 | Bond refuses P80 < 70 µm (`comminution.rs:68, 197-200`); no separator or Blaine (grep) | Finish-mill setpoints, Blaine target, kWh/t (DR:85, DR:217-219) |
| **UA-FSIM-8** | Method-precision profile (repeatability and reproducibility per test method: C39, C109, C204, C1260, C566…) as a pack family, shared with aggregates | CARD | yes | P1 | 97.2 % of uncertainty rows are `unstated` → NoClaim (§3.4) | Acceptance risk and target-mean margin (DR:119) |
| **UA-FSIM-9** | Machine-readable licence field (SPDX or a controlled enum) next to the free-text `license`; optional namespace `seed-v1/cementitious/` | INFRA | yes (data hygiene) | P1 | Licence is free text with 13+ CC-BY spellings (§3.3 L4) | Redistribution audit for FC's Data posture |
| **UA-FSIM-10** | Mixed-convection combination rule (horizontal cylinder in cross-wind) in `fs-convection` | CAP | no | P3 | `natural.rs` forbids summing independently fitted coefficients (FACT); kiln shells sit in mixed convection | Kiln shell-loss monitoring, refractory hot-spot detection |
| **UA-FSIM-11** | Canonical alias table for property and axis keys (`compression-strength` → `compressive-strength`; `dynamic-young-modulus` ↔ `dynamic-youngs-modulus`; `_` → `-`) with a ratchet test | INFRA + CARD | yes | **P0** | 462 property keys with 53 underscore forms; strength split 22/12 (§3.7) | Every strength-based decision (mix design, acceptance) |
| **UA-FSIM-12** | One asupersync identity: reconcile `constellation.lock` (0.5.0), `Cargo.lock` (0.6.2) and path (0.7.0+231); remove `../../../` paths (echoes FD-FSIM-06) | INFRA | yes (compile repair) | **P0** | §7.2 | Unblocks any future Consume (GATE-FC-FSIM-RECONV) |
| **UA-FSIM-13** | `fuel-*-40cfr98-c1` packs (14 fuels) and Subpart H constants as US-Gov card data | CARD | yes | **P0** | Verified OK-PD source (§4) | Daily fuel mix; GHGRP (DR:91, DR:133) |
| **UA-FSIM-14** | Refractory brick and castable cards with k(T) | CARD | yes | P2 | None today; AD96 is not a refractory | Campaign length; shell-temperature alarms |
| **UA-FSIM-15** | Bulk-solids cards (bulk density vs consolidation, wall friction, Janssen K) and a Janssen ORC | CARD + ORC | yes | P3 | No silo model; only an acoustic "Janssen" (`baffled_pressure_head.rs:1005`) | Silo inventory, loadout, terminal throughput |
| **UA-FSIM-16** | Concrete-pumping lubrication-layer law on top of the HB pipe card | CAP | no | P3 | HB laminar pipe only (`slurry/rheology.rs`) | Pump-truck dispatch; pumpability of mixes |
| **UA-FSIM-17** | SCM composition and reactivity cards (fly ash F/C, slag, silica fume, calcined clay, natural pozzolan, limestone) | CARD | yes | P1 | Zero SCM packs (§3.6) | SCM substitution and supply shocks (DR:54) |
| **UA-FSIM-18** | NASA-9 species NO, NO₂, HCl (and KCl/NaCl vapour) | CARD | yes | P2 | Kiln-gas set lacks them (§3.6) | NOx compliance; chloride-bypass decisions (DR:91) |
| **UA-FSIM-19** | Register `materials.matdb-query`, `materials.comminution`, `materials.shifted-mobility` in `capability-maturity.json` | INFRA | yes | P2 | Unregistered today (`capability-maturity.json`) | Lets FC cite an L-level for every reused law |
| **UA-FSIM-20** | Promote `StandardConformance` from `fs-vmanifest` into the `fs-evidence` colour algebra | CAP | no | P2 | Named only at `fs-vmanifest/src/i14.rs:5636`; §5.12 doctrine | Labelling ACI/ASTM formula outputs honestly to agents |

**Mining's asks, as they bear on FC.**
- FD-FSIM-04 (Bingham/HB) is satisfied.
- FD-FSIM-06 (green builds, path removal, stable fs-qty) is still open and is subsumed by UA-FSIM-12.
- FD-FSIM-01 (rock/ore/liner/Bond Wi bundles) overlaps with FC's raw-mix grindability and liners.

(FACT for the status; `MP:8755-8800`.)

---

## 10. Fidelity ladder per process: sealed truth model vs agent-visible model (DESIGN)

Rules:
- **R-a.** Agents decide on the model a competent plant or QC engineer uses (rung 0). The sealed truth generator runs one rung higher (rung 1), inside a misspecification family. Rung 2 is offline Worker physics used only to calibrate or stress rung 1. It is never in the scoring loop.
- **R-b.** Agents never see truth state directly. They see test results through method-precision noise (UA-FSIM-8) and at test-method cadence (C39 at 7 and 28 d, Blaine per shift, XRF per hour).
- **R-c.** Simulation never overwrites an observation (the kitchen plan's No-Simulation-Overwriting-Observation, `fs:COMPREHENSIVE_PLAN_FOR_COMMERCIAL_KITCHEN_DIGITAL_TWINS.md:108`, FACT).
- **R-d.** Every agent-visible output is `Estimated`. Formula outputs are `StandardConformance`-labelled. Nothing is `Validated` (`capability-maturity.json:4`, FACT).

| Process | Rung 0: agent-visible decision model | Rung 1: sealed truth | Rung 2: offline Worker (calibration only) | Misspecification knobs | What the agent observes |
|---|---|---|---|---|---|
| Quarry and raw mix | LSF, SM and AM moduli from XRF; linear blending | Stockpile chemistry as a random field (KL) with lot drift | `fs-uq` KL | Variogram range; drift rate | Hourly XRF with precision noise |
| Raw mill | Bond kWh/t (P80 ≥ 70 µm) + residue target | Austin PBM with circuit and moisture | `fs-material` comminution (Oracle) | Wi drift; S/B parameters | Residue on 90 µm sieve; kW; t/h |
| Preheater, precalciner, kiln | Zone heat-and-mass balance: calcination degree, specific heat consumption, CO₂ split (process vs fuel) | 1-D axial kiln with zoned reactions, coating and refractory conduction | `fs-conduction` shell and refractory; NASA-9 gas enthalpy | Calcination kinetics E_a; air leakage; coating growth | Shell scanner temperatures, O₂/CO/NOx, kiln amps, free lime (hourly), CO₂ by Eq. H-3 |
| Fuels and AF | Table C-1 HHV and CO₂; Cl/S input balance with bypass | Fuel-lot variability; Cl/S/K cycles (volatile recirculation) | — | AF lot heterogeneity | Fuel-lot assays; bypass rate; build-up events |
| Clinker cooler | Recuperation efficiency card | Grate bed heat transfer | — | Efficiency drift | Secondary-air temperature; clinker temperature |
| Clinker quality | Bogue potential (**labelled potential**) | Phase assemblage with Bogue bias (KAT-4 shows ±5 points) | SRM-anchored | Bias per phase | XRF; free lime; periodic QXRD |
| Finish mill and separator | FC fine-grinding card: Blaine ↔ kWh/t, separator efficiency | PBM + Tromp separator | UA-FSIM-7 when available | Separator cut drift; media wear | Blaine (per shift), 45 µm residue, kWh/t, SO₃ |
| Cement silos and terminals | Mass balance + Janssen-limited discharge | Segregation, hang-ups | — | Flowability drift | Level radar; loadout rate |
| Ready-mix batching | Mix-design cards (w/cm, binder, SCM, admixture) with moisture correction | True aggregate moisture state (A1) and cement lot strength | — | Moisture sensor bias | Batch tickets, moisture probes, slump/air/temp at plant and site |
| Fresh concrete and dispatch | Slump-loss vs time and temperature card | HB rheology with thixotropy | `slurry::rheology` (Oracle) | Admixture-cement compatibility | Site slump, air, temperature, rejected loads |
| Strength and acceptance | Maturity (C1074) + strength–age cards; ACI 318 acceptance arithmetic | Hydration α(t_e) per cement lot; specimen and curing variance | `ShiftedMobility` (Oracle) | E_a error; lot-strength shifts | Cylinder breaks (C39) at 3/7/28 d with method precision; maturity loggers |
| Mass concrete | 1-D slab conduction with an FC hydration source | 2-D/3-D transient with UA-FSIM-1 coupling | `fs-conduction` transient (Worker) | Placement temperature; h coefficients | Thermocouples; ΔT alarms |
| Precast curing and stripping | Maturity-to-stripping-strength card | Steam-cure enclosure thermal truth | Worker | Enclosure leakage | Bed temperatures; stripping breaks |
| Durability (chloride, carbonation) | erfc (D const or D(t)) and √t cards | Random-field D, cover and C_s; MLMC service life | `fs-uq` MLMC; `solute` (Oracle) | Aging exponent m; binding | RCM/C1202 results; cover surveys (years later) |
| Creep and shrinkage (P2) | ACI 209 cards | B4-class law (UA-FSIM-3) | Worker | Humidity history | Camber surveys |

**HYPOTHESIS H-FID-1:** rung-0 decisions trained against rung-1 truth transfer under misspecification.
- Test: CRN-paired comparison of policy rankings across ≥3 misspecification settings per process, with α spending as in forestry S7 #5 (`ff:PLAN_SPINE.md:74-75`, FACT for the pattern).
- Fail criterion: a ranking flip probability above a TARGET of 0.2 (computed with the `fs-voi::ranking_flip_probability` pattern).

---

## 11. Risks and OPEN questions

| ID | Item | Label | Next action |
|---|---|---|---|
| O-1 | CEMDATA18 and Thermoddem licences (empa.ch 403; thermoddem.brgm.fr ECONNRESET; CEMDATA18 manuscript CC-BY-NC-ND 4.0) | OPEN | Owner or counsel email to Empa and BRGM; until then, FC-private only |
| O-2 | Does frankensim resolve a single asupersync 0.7.0 with frankensqlite HEAD? Three disagreeing records (0.5.0 / 0.6.2 / 0.7.0) | OPEN (HYPOTHESIS §7.2) | Sandbox check by an agent with build rights; UA-FSIM-12 |
| O-3 | Will the owner accept cementitious guides upstream, and are hydration, maturity coupling and creep "card data" or new capability under Rule 1? | OPEN | Present UA-FSIM-2/6/11/13 (menu-OK) first; CAP asks later |
| O-4 | Counsel: may FC encode ASTM/ACI/AASHTO coefficients (Bogue, ACI 209, C1074 defaults) as cited formula cards? FHWA contractor-report copyright; ConcreteWorks licence | OPEN | Counsel memo; Pattern-only meanwhile |
| O-5 | Joint `AGG-PROP-v1` with franken_aggregates: CoTE unit, moisture state stream (A1), ACR, co-ownership of `agg-concrete-water-demand-v1` | OPEN | Send through the operator to the live aggregates session; never write there |
| O-6 | STATE.md counts (199 crates, 926 entries) vs measured (195, 923) | OPEN (FACT for my counts) | Re-count at the next pin; record the method in STATE |
| O-7 | Effect of the LICENSE "OpenAI/Anthropic Rider" on FC's Data and Lift postures | OPEN | Same as forestry OPEN-SUB-RIDER |
| O-8 | VCCTL bundled cement data provenance (repo LICENSE.md is MIT; GitHub API says NOASSERTION) | OPEN | Read the data README before any Data use |
| O-9 | SRM 2686b certificate values (NIST SP 260-204) | OPEN (FACT[U] alite 64.82 %) | Fetch the certificate |
| O-10 | Zenodo dataset quality (CC licence ≠ fitness); calorimetry w/c 0.40–0.45 at 20 °C only | OPEN | Admission review per pack, with a refusal test |

| Risk | Consequence | Mitigation (DESIGN) |
|---|---|---|
| R-1 Vocabulary fragmentation | Silent non-matches, or silent merges across meanings | Alias table with refusal tests (UA-FSIM-11) |
| R-2 Bogue laundering | Agents learn a ±5-point phase error as truth | Distinct `potential-phase-mass-fraction` key; KAT-4 |
| R-3 Bond outside its domain | Wrong finish-mill energy | KAT-9 refusal; FC fine-grinding card |
| R-4 Upstream drift (mining's pin is 10,907 commits behind) | Lifted code rots | `lifts.toml` + quarterly GATE-FSIM-DRIFT-style audit |
| R-5 97.2 % `unstated` uncertainty | Most matdb answers are NoClaim for agent use | FC widens priors explicitly; UA-FSIM-8 |
| R-6 False friends (§4 table) | Food, metal or acoustic laws misused for concrete | Denylist in FC's lift registry |
| R-7 Mixed reference sets | Hidden 0.5 kJ/mol enthalpy inconsistencies | KAT-1/KAT-3; UA-FSIM-2 |


---

## 12. Evidence rows

Anchor conventions:
- `fs:` = frankensim @`1db0c116`; `fm:` = franken_mining @`a2fb2bc0`.
- Non-git trees are cited as working tree 2026-11-28 ("wt").
- Web rows were accessed 2026-11-28.
- "census" means a row count over `fs:data/matdb/seed-v1/*/manifest.tsv` or `properties.tsv` @`1db0c116`.

| tmp-id | statement | anchor | label |
|---|---|---|---|
| R3-E001 | frankensim HEAD is `1db0c116997d5a8fcbd06483c1ecb48b9de44578`, 2026-11-28 11:46 −0500 | `git -C frankensim log -1` | FACT |
| R3-E002 | 195 crate directories exist under `crates/`; FC STATE.md says 199 | `fs:crates/` @1db0c116; `fc:planning/STATE.md:22` (wt 2026-11-28) | FACT |
| R3-E003 | `seed-v1` has 923 tracked entries (873 packs, 46 MINING/MINERAL guides, 3 other .md, 1 .tsv); STATE.md says 926 | `git ls-tree 1db0c11699 data/matdb/seed-v1/`; `fc:planning/STATE.md:22-23` (wt) | FACT |
| R3-E004 | 6,397 claims (5,611 scalar, 746 curve, 37 sample, 3 surface2d) and 2,735 observations | census | FACT |
| R3-E005 | Uncertainty rows: unstated 6,218 (97.2 %), absolute 172, relative 5 | census | FACT |
| R3-E006 | Pack profiles: material-tsv-v1 814, interface 35, species 10, nasa9 8, contact 6 | census | FACT |
| R3-E007 | 462 distinct property keys (53 with `_`) and 886 distinct axis keys (13 with `_`) | census, manifest col 3 | FACT |
| R3-E008 | `compressive-strength` appears in 22 manifests and `compression-strength` in 12 | census | FACT |
| R3-E009 | Age axes: `cure-age` 17, `water-curing-duration` 4, `reported-age` 2, `age-after-final-set` 1 | census | FACT |
| R3-E010 | `water-cement-mass-ratio` appears in 4 manifests; no `water-cementitious-mass-ratio` exists | census | FACT |
| R3-E011 | Modulus keys: `young-modulus` 46, `dynamic-youngs-modulus` 5, `dynamic-young-modulus` 3, `static-compressive-youngs-modulus` 1 | census | FACT |
| R3-E012 | Packs added per month (2026): Jul 46, Aug 64, Sep 73, Oct 478, Nov 212 | `git log --diff-filter=A -- data/matdb/seed-v1` | FACT |
| R3-E013 | kitchen-v1 holds 118 packs, 208 models and 2,466 parameters | census of `fs:data/matdb/kitchen-v1` | FACT |
| R3-E014 | `MATDB_PACK_COMPILER_SEMANTICS_VERSION = 13` | `fs:xtask/src/matdb_pack.rs:107` | FACT |
| R3-E015 | Source header versions v1–v9: v2 mapping, v3 typed axis, v4 hardness, v5 sample, v6 tensor, v7 strain, v8 stress, v9 surface2d | `fs:xtask/src/matdb_pack.rs:108-116` | FACT |
| R3-E016 | A manifest whose redistribution is not `permitted` fails with `redistribution_refused` | `fs:xtask/src/matdb_pack.rs:1221-1228` | FACT |
| R3-E017 | `citation` and `license` records are mandatory (`missing_citation`, `missing_license`) | `fs:xtask/src/matdb_pack.rs:1326, 1332` | FACT |
| R3-E018 | The store refuses a claim whose licence is empty after trim | `fs:crates/fs-matdb-store/src/lib.rs:1057` | FACT |
| R3-E019 | Uncertainty kinds are `unstated`, `absolute` and `relative` | `fs:xtask/src/matdb_pack.rs:2135-2151` | FACT |
| R3-E020 | xtask exposes `matdb-pack` (compile licensed sources) and `matdb-catalog` (search and inspect) | `fs:xtask/src/main.rs:43-44, 8571-8583` | FACT |
| R3-E021 | Generated binary packs are deliberately not committed and must reproduce from source | `fs:data/matdb/seed-v1/README.md:3-6` | FACT |
| R3-E022 | `Unstated` uncertainty maps to no-claim in query certificates | `fs:crates/fs-matdb/src/query.rs:1478-1486` | FACT |
| R3-E023 | Query API anchors: `QueryPoint` :223, `SelectionPolicy` :310, `PropertyUsageReceipt` :506, `query` :1729, `material_answer` :1971 | `fs:crates/fs-matdb/src/query.rs` | FACT |
| R3-E024 | Carded and model answers are `Estimated`; `Validated` awaits an anchored-source receipt | `fs:crates/fs-evidence/src/color.rs:726-736` | FACT |
| R3-E025 | Licence classes by pack: Attributed-Numerical-Facts-Only 461; Work-of-the-US-Government 110; Published-Scientific-Facts 103; NIST-Public-Information 55; CC-BY-4.0 46 + 13 variant spellings; NASA-NTRS 27; NIST software notice 11 | census | FACT |
| R3-E026 | 44 `MINING_*.md` and 2 `MINERAL_*.md` guides were owner-authored inside frankensim, 2026-11-02 to 11-05 | `git log -- data/matdb/seed-v1/MIN*` | FACT |
| R3-E027 | `MINERAL_PROCESSING.md` was added at `8f933174de`; 41 commits; 1,294 lines | `git log`; `wc -l` | FACT |
| R3-E028 | 176 packs were added 2026-11-01..06; guides reference 157 packs, the 58 mining tests 150, union 160 | census + name cross-reference | FACT |
| R3-E029 | Mining guides contain no upstream-ask rows; mining asks live in MP Appendix F.2 as FD-FSIM-01..06 | `fm:COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:8755-8800` @a2fb2bc0 | FACT |
| R3-E030 | franken_mining pins frankensim `20463525d9` in Lift posture, gate GATE-FSIM-DRIFT, fallback KILL-3 permanent lift-only | `fm:franken-stack.lock:20-29` @a2fb2bc0 | FACT |
| R3-E031 | HEAD is 10,907 commits after mining's pin | `git rev-list --count 20463525d..1db0c11699` | FACT |
| R3-E032 | Mining ask FD-FSIM-04 (Bingham/HB) is satisfied by a regularized HB law in fs-lbm | `fs:crates/fs-lbm/src/rheology.rs:95-99` | FACT |
| R3-E033 | Accepted upstream work before Component contract v1 includes "card data, and oracle tests for existing leaf laws" | `fs:AGENTS.md:262-265` | FACT |
| R3-E034 | Production deps are Franken-only; foreign tools enter only as quarantined adapters with Estimate-only authority | `fs:AGENTS.md:387-427` | FACT |
| R3-E035 | capability-maturity.json has 27 capabilities (17 L2, 10 L1) and says nothing is L4 or L5 | `fs:capability-maturity.json:4` | FACT |
| R3-E036 | L4 is the first level at which "validated" may appear in user-facing prose | `fs:docs/MATURITY_LEVELS.md:74` | FACT |
| R3-E037 | `MineralReaction` has `MagnesiteCalcination` and `LimeHydration` but no calcite calcination | `fs:crates/fs-thermochem/src/stoichiometry/minerals.rs:228-404` | FACT |
| R3-E038 | fs-thermochem disclaims that reaction heats do not determine "a decomposition temperature, kiln duty…" | `fs:crates/fs-thermochem/src/stoichiometry/minerals.rs:122-125` | FACT |
| R3-E039 | `caloric/proximate.rs` is Choi–Okos food proximate composition, not coal proximate analysis | `fs:crates/fs-thermochem/src/caloric/proximate.rs:1-10` | FACT |
| R3-E040 | `ShiftedMobility` integrates r_ref·∫dt/a_T along a thermal path with adaptive Simpson | `fs:crates/fs-material/src/healing/kinetics.rs:1-16, 62, 140` | FACT |
| R3-E041 | `TemperatureShiftModel::Arrhenius{activation_energy_j_mol}` with a reference temperature and validity band | `fs:crates/fs-material/src/visco/temperature.rs:33-50` | FACT |
| R3-E042 | `ShiftedMobility` with r_ref = 1 s⁻¹ reproduces C1074 equivalent age (KAT-5: 2.85230 d isothermal; 1.78733 d ramp) | §6.4 KAT-5 | HYPOTHESIS |
| R3-E043 | fs-conduction offers transient θ-method marching (`backward_euler` :288, `crank_nicolson` :296, `march` :411) | `fs:crates/fs-conduction/src/transient.rs` | FACT |
| R3-E044 | fs-convection carries Churchill–Bernstein and Churchill–Chu horizontal-cylinder cards and forbids summing independently fitted coefficients | `fs:crates/fs-convection/src/lib.rs:57-123`; `natural.rs:1-28` | FACT |
| R3-E045 | Porous solute transport is dilute Fick with linear and Langmuir sorption and constant D | `fs:crates/fs-material/src/porous/wet/liquid/transient/solute.rs:1-40` | FACT |
| R3-E046 | fs-material creep is Norton secondary creep (metals); no aging-viscoelastic or B4 law exists | `fs:crates/fs-material/src/creep.rs:1-12`; grep | FACT |
| R3-E047 | `ManderConcrete::new(fcc, eps_cc, ec, eps_cu)` and `MenegottoPintoSteel` exist | `fs:crates/fs-material/src/fiber.rs:42, 261, 299` | FACT |
| R3-E048 | `ConcreteFiberProperties` infers no strength-to-modulus or confinement relationship | `fs:crates/fs-solid/src/fiber/material.rs:47-50` | FACT |
| R3-E049 | The Herschel–Bulkley/Bingham pipe card cites NIST SP 946 | `fs:crates/fs-material/src/slurry/rheology.rs:9-12, 235` | FACT |
| R3-E050 | `BondSizeDomain::new` refuses product P80 below 70 µm ("uncorrected Bond model requires P80 >= 70 micrometres") | `fs:crates/fs-material/src/comminution.rs:11, 68, 197-200` | FACT |
| R3-E051 | No VRM, HPGR, air-separator, Tromp or Blaine model exists in crates | `rg -i` over `fs:crates` | FACT |
| R3-E052 | Zero hits in matdb and crates for belite, ettringite, pozzolan, fly ash, GGBFS, Bogue, Blaine, Life-365, alkali–silica, petcoke, bituminous, silo; other hits (alite, carbonation, A416, C494) are false positives or negative statements | `rg -i -l` over `fs:data/matdb`, `fs:crates` | FACT |
| R3-E053 | The only "Janssen" hit is an acoustics reference | `fs:crates/fs-couple/src/baffled_pressure_head.rs:1005` | FACT |
| R3-E054 | fs-porous "drying shrinkage" is a food-model coupling coefficient | `fs:crates/fs-porous/src/solver1d.rs:604` | FACT |
| R3-E055 | fs-porous carries non-waivable HACCP and food no-claims | `fs:crates/fs-porous/CONTRACT.md:214-232` | FACT |
| R3-E056 | 108 cement/concrete-relevant packs in 11 groups carry about 520 material-TSV claims | census §3.6 | FACT |
| R3-E057 | Calcite Δ_fH°: NBS −1,206.92 kJ/mol, USGS −1,207.4 kJ/mol; CaO NBS −635.09; CO₂ JANAF −393.522; CO₂ USGS −393.5 ± 0.1 | `fs:data/matdb/seed-v1/{calcite-solid-nbs1989-thermochemistry, calcite-solid-usgs-b2131-thermochemistry, calcium-oxide-solid-nbs1989-thermochemistry, carbon-dioxide-gas-janaf-mining, carbon-dioxide-gas-usgs-b2131}/properties.tsv` | FACT |
| R3-E058 | No single elemental-reference set in matdb holds calcite, CaO and CO₂(g) together | manifest axes `source-elemental-reference-{nbs1989,janaf,usgs-b2131}` | FACT |
| R3-E059 | Mixed-set calcination ΔH°₂₉₈ = 178.308 kJ/mol (NBS + JANAF CO₂); 178.81 kJ/mol with USGS calcite and CO₂ | computed from R3-E057 | FACT |
| R3-E060 | cp curve upper limits: calcite 500 K; CaO 1,000 K; quartz-α 847 K; hematite 950 K; Al₂O₃ 2,327 K; MgO 3,105 K | `curve` rows in the respective packs | FACT |
| R3-E061 | MgO molar mass in matdb is 40.3044 g/mol | `fs:data/matdb/seed-v1/magnesium-oxide-solid-janaf-mining/properties.tsv:4` | FACT |
| R3-E062 | The kiln-gas set lacks NO, NO₂ and HCl | pack directory listing | FACT |
| R3-E063 | The Moreno w/c 0.45, 28-day pack refuses w/c 0.55 and 7-day-cure queries | `fs:xtask/tests/cementitious_thermal_completion.rs:288-300` | FACT |
| R3-E064 | The Moreno pack is CC-BY-4.0 with redistribution permitted | `fs:data/matdb/seed-v1/concrete-ca25-wc045-moreno2019/manifest.tsv:1-5` | FACT |
| R3-E065 | `MINING_PYRRHOTITE.md` distinguishes α-FeS from Fe₇S₈ | `fs:data/matdb/seed-v1/MINING_PYRRHOTITE.md:1-12` | FACT |
| R3-E066 | "Neither is silently relabeled to combine reference sets" | `fs:data/matdb/seed-v1/MINING_ACID_GENERATION.md:35` | FACT |
| R3-E067 | The A615 rebar packs use axes `source-us-bar-number`, `gauge-length`, `source-test-rate-known` | `fs:data/matdb/seed-v1/rebar-a615-grade60-zhao2016-m1/manifest.tsv` | FACT |
| R3-E068 | MATERIAL_DATA_EXPANSION_PLAN puts concrete, paste, mortar, brick and gypsum at priority B, with "Cement powder, cured paste, mortar and concrete remain different identities" | `fs:docs/MATERIAL_DATA_EXPANSION_PLAN.md:310` | FACT |
| R3-E069 | The same plan puts A615 Gr 60 rebar at priority A as a separate reinforcement constituent | `fs:docs/MATERIAL_DATA_EXPANSION_PLAN.md:305` | FACT |
| R3-E070 | The main plan's only concrete content is the §15.2 seismic frame flagship | `fs:COMPREHENSIVE_PLAN_FOR_FRANKENSIM.md:683-692` | FACT |
| R3-E071 | "A source citation alone does not automatically make a handbook value `Validated`" | `fs:COMPREHENSIVE_PLAN_TO_EXTEND_FRANKENSIM_TO_NEW_DOMAINS.md:1800-1812` | FACT |
| R3-E072 | `StandardConformance` appears in code only in fs-vmanifest | `fs:crates/fs-vmanifest/src/i14.rs:5636` | FACT |
| R3-E073 | The root workspace patches asupersync to path `../asupersync` | `fs:Cargo.toml:195-201` | FACT |
| R3-E074 | The committed Cargo.lock records asupersync 0.6.2 | `fs:Cargo.lock:117-118` | FACT |
| R3-E075 | constellation.lock pins asupersync 0.5.0 at `7a0f2f55` | `fs:constellation.lock` | FACT |
| R3-E076 | frankensqlite HEAD declares asupersync 0.7.0 (since `2fd94f0f7`, 2026-11-27) | `frankensqlite/Cargo.toml:216` @17176dfe4 | FACT |
| R3-E077 | asupersync tag v0.7.0 = `d6364ac47` (2026-11-21); working tree `22b64e628` = v0.7.0-231 | `git -C asupersync describe` | FACT |
| R3-E078 | fs-qty enables `#![feature(generic_const_exprs)]` (nightly-only) | `fs:crates/fs-qty/src/lib.rs:20` | FACT |
| R3-E079 | 72 of 195 crates have no non-optional path to asupersync or fsqlite | TOML closure walk over `fs:crates/*/Cargo.toml` | FACT |
| R3-E080 | fs-matdb, fs-thermochem, fs-evidence and frankensim are not on crates.io (HTTP 404) | https://crates.io/api/v1/crates/fs-matdb (and the others), accessed 2026-11-28 | FACT |
| R3-E081 | frankensim LICENSE is "MIT License (with OpenAI/Anthropic Rider)" | `fs:LICENSE:1, 12-41` | FACT |
| R3-E082 | Forestry settles six postures and exactly one asupersync `=0.7.0` id in the main closure | `ff:planning/PLAN_SPINE.md:68-70` (wt 2026-11-28) | FACT |
| R3-E083 | Forestry data-consumes seed-v1 at a pinned commit; upstream gets card data and oracle tests only | `ff:planning/PLAN_SPINE.md:72-73` (wt) | FACT |
| R3-E084 | frankensim at 1db0c116 builds with a single asupersync 0.7.0 when paired with frankensqlite 17176dfe4 | §7.2 sandbox test | HYPOTHESIS |
| R3-E085 | 40 CFR 98 Table C-1: petcoke 30.00 mmBtu/short ton and 102.41 kg CO₂/mmBtu; bituminous 24.93 and 93.28; tires 28.00 and 85.97; natural gas 1.026×10⁻³ mmBtu/scf and 53.06 | eCFR versioner API, title 40 part 98 subpart C, version 2026-11-01 (https://www.ecfr.gov/api/versioner/v1/full/2026-11-01/title-40.xml?part=98&subpart=C), accessed 2026-11-28 | FACT |
| R3-E086 | Subpart H Eq. H-3 uses 0.785 (CO₂/CaO) and 1.092 (CO₂/MgO) | eCFR versioner API, part 98 subpart H, version 2026-11-01, accessed 2026-11-28 | FACT |
| R3-E087 | SRM 2686a certified: alite 63.35 ± 1.29 %, belite 18.68 ± 1.42 %, aluminate 2.46 ± 0.67 %, ferrite 10.76 ± 1.44 %, periclase 3.40 ± 0.40 %, alkali sulfates 0.87 ± 0.27 % (k = 2); valid until 2018-01-01 | https://tsapps.nist.gov/srmext/certificates/archives/2686a.pdf pp. 1-2, accessed 2026-11-28 | FACT |
| R3-E088 | SRM 2686a information values: SiO₂ 21.71, Al₂O₃ 3.70, Fe₂O₃ 3.65, CaO 64.09, MgO 4.81, SO₃ 0.56 %, LOI 0.51 %; reference aphthitalite 0.74 ± 0.08, arcanite 0.27 ± 0.07 % | same PDF, p. 3 | FACT |
| R3-E089 | Bogue on SRM 2686a oxides gives C₂S 13.78 % (−4.90 points vs certified, outside U) and C₃A 3.63 % (+1.17, outside U) | computed; Bogue coefficients from ASTM C150 Annex | FACT (computed); coefficients FACT[U] |
| R3-E090 | Zenodo 8150177 "Creep and Shrinkage Database of Laboratory Data" (2023-07-15; xlsx and MySQL) is CC-BY-4.0 | https://zenodo.org/api/records/8150177, accessed 2026-11-28 | FACT |
| R3-E091 | Zenodo 15212785 "Isothermal calorimetry database of 65 cements and approximations" is CC-BY-4.0; 20 °C; w/c mostly 0.40–0.45 | https://zenodo.org/api/records/15212785, accessed 2026-11-28 | FACT |
| R3-E092 | Zenodo 8184530 RCM chloride-migration data (NT Build 492 and others) is CC0 | https://zenodo.org/api/records/8184530, accessed 2026-11-28 | FACT |
| R3-E093 | Zenodo 19409803 accelerated carbonation of 48 concrete mixes (slag series) is CC-BY-4.0 | https://zenodo.org/api/records/19409803, accessed 2026-11-28 | FACT |
| R3-E094 | VCCTL's repository LICENSE.md is an MIT text (GitHub API reports NOASSERTION) | https://github.com/jwbullard/VCCTL (gh API), accessed 2026-11-28 | FACT |
| R3-E095 | Life-365 states "© Copyright Life-365™. All Rights Reserved." | https://www.life-365.org, accessed 2026-11-28 | FACT |
| R3-E096 | CEMDATA18 "can be freely downloaded", but no data licence was found; the empa.ch page returned 403 | http://www.empa.ch/cemdata (403), accessed 2026-11-28; search result | OPEN |
| R3-E097 | The Thermoddem site was unreachable (ECONNRESET); the licence is unverified | http://thermoddem.brgm.fr, accessed 2026-11-28 | OPEN |
| R3-E098 | DR states USGS 2025 US production of 82 Mt portland and blended cement and 69 Mt clinker | `fc:deep-research-result-chatgpt.md:28` (wt) | FACT[U] |
| R3-E099 | DR states ASTM C94 no longer universally imposes the 90-minute and 300-revolution limit | `fc:deep-research-result-chatgpt.md:101` (wt) | FACT[U] |
| R3-E100 | DR ranks kiln and mill MPC and mix optimisation among the top AI opportunities, after dispatch | `fc:deep-research-result-chatgpt.md:217-219` (wt) | FACT[U] |
| R3-E101 | DR's daily decision set includes kiln and mill setpoints, product schedule, dispatch and material substitution | `fc:deep-research-result-chatgpt.md:252` (wt) | FACT[U] |
| R3-E102 | AGG-R3 records no ASTM/AASHTO aggregate test method anywhere in matdb | `fa:planning/research/R3_frankensim_matdb_and_aggregates_expansion.md:758` (wt) | FACT[U] (sibling-verified) |
| R3-E103 | AGG-R3 plans CoTE of aggregate and concrete (Tex-428-A; AASHTO T336) with a unit refusal | `fa:planning/research/R3_frankensim_matdb_and_aggregates_expansion.md:528-531` (wt) | FACT |
| R3-E104 | AGG-R3 plans RCA (attached mortar, sulfate and chloride) and lists pyrrhotite only among clay/shale contaminants | `fa:.../R3_frankensim_matdb_and_aggregates_expansion.md:407, 409` (wt) | FACT |
| R3-E105 | AGG-R3 proposes a method-precision pack per standard and edition | `fa:.../R3_frankensim_matdb_and_aggregates_expansion.md:562-565` (wt) | FACT |
| R3-E106 | The franken_aggregates R5 mentions franken_concrete only as demand-side research for ready-mix customers | `fa:planning/research/R5_asupersync_suite_inventory_for_aggregates.md:612` (wt) | FACT |
| R3-E107 | Equivalent-age isothermal factor at 313.15 K, E_a 40 kJ/mol, T_ref 293.15 K is 2.85230 | computed (§6.4) | FACT (computed) |
| R3-E108 | erfc(x/(2√(Dt))) for D = 10⁻¹² m²/s, x = 50 mm, t = 50 yr is 0.37344 | computed (§6.4) | FACT (computed) |
| R3-E109 | Petcoke combustion CO₂ from Table C-1 defaults is 3,386.6 kg per metric tonne | computed from R3-E085 | FACT (computed) |
| R3-E110 | Eq. H-3 on SRM 2686a oxides gives 555.63 kg CO₂/t clinker (upper bound, all carbonate-derived) | computed from R3-E086, R3-E088 | FACT (computed) |
| R3-E111 | ACI 209 strength–age with a = 4.0 d and b = 0.85 yields f(28)/f₂₈ = 1.0072, not 1 | computed; coefficients ACI 209R-92 | FACT (computed); coefficients FACT[U] |
| R3-E112 | FC should consume fs-* only as Lift/Data/Worker/Oracle/Pattern until GATE-FC-FSIM-RECONV passes | §7.3 | DESIGN |
| R3-E113 | P0 expansion is fuels (Table C-1), calcination (single set), vocabulary aliasing, the maturity oracle, calorimetry and strength–age data | §6.5 | DESIGN |
| R3-E114 | Rung-0 decisions trained on rung-1 truth keep ranking-flip probability ≤ 0.2 across misspecification | §10 H-FID-1 | HYPOTHESIS / TARGET |
| R3-E115 | No-Simulation-Overwriting-Observation is a frankensim kitchen-plan rule | `fs:COMPREHENSIVE_PLAN_FOR_COMMERCIAL_KITCHEN_DIGITAL_TWINS.md:108` | FACT |
