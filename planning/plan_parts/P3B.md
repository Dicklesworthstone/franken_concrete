SPINE-CONFLICT: (1) resolved by IR-02. B6's 130 (test assembly), 131 (f′cr floor) and 132 (early-age result as a
28-day observation) keep their numbers inside 120–159 and belong to §20; P3B registers them, and P2 §8.6 cites 130
and 132 as P3B's. There is no second f′cr code in 101–119. Residue for the lead: spine §S10's 101–119 row still
lists "f′cr floor".
SPINE-CONFLICT: (2) resolved by IR-03. "−16 to +42 lb/yd³" is anchored to C084 (P02-C13(b), PARTIALLY_SUPPORTED),
and C027 (VERIFIED) is the joint non-identification of s, lab bias and consequence cost; P3B cites both.
FOIL-ACC-FLOOR is typed in P4 §27.13 (IR-26 L6): the documented-s floor policy is a `LegitimateBaseline`, and its
exploit half is FOIL-ACC-SREC, a `ForbiddenMechanism`.
SPINE-CONFLICT: (3) resolved by spine §S10 as amended, whose 850–899 row now reads "§21: 850–859, 880–899; §18–§20
extensions (860–879)". 458–459 belong to P5A §31.6, and 460–469 stay reserved for §19–§21 (P5A); P3B mints no code
there yet.

## 18. Concrete materials science: hydration, maturity, strength, workability, air, durability, mass concrete, curing

### 18.1 What it owns and the decisions it serves

- **Owns.** The physical laws and observation models for concrete, from first cement–water contact to the hardened,
  exposed element:
  - the water ledger and effective w/cm, kept apart from the water-phase state (GPR D06);
  - hydration heat and the equivalent-age clock, kept apart from the hydration state and its curing applicability
    (GPR D04);
  - strength development, by specimen and in place;
  - fresh-state workability and air, as reversible structure plus irreversible reaction (GPR D17);
  - mass-concrete heat and curing, on a declared mesh with its own stability bound (GPR D16);
  - restrained early-age cracking, as a reduced crack-risk screen (GPR D21; CAP-PLACE);
  - durability mechanisms, activated by exposure.

  Code lives in `fconc-materials::cards::{hydration, maturity, strength_age, durability, mix}` from M1, moving to
  `fconc-physics` at M2 (spine §S8). Sealed kernels live in `fconc-world::{rmx, quality, precast}`, and truth
  members only in `fconc-sealer` (INV-P1).
- **Decisions served.** These are B2 §6.10's action pairs, split by season as in X7 §3.1:

| Decision pair | Season and desk | Separating observation |
|---|---|---|
| Wet-sand correction vs nominal recipe after a wet-lot switch | Pour; batch | oven-dry grabs, test weights |
| Early release vs hold: equal travel, different time–temperature history | Pour | plant and site slump, air, temp. |
| Split or return vs full dispatch | Pour | matched mass, density, residual load |
| Adjusted SCM vs the qualified base mix | Quality; QC | early-age and specified-age tests |
| Lower target vs added binder under changed measurement variance | Quality; QC | clustered companion results |
| Cooling, insulation or staging at a thermal threshold | Quality curing regime (X7 §3.1) | centre/surface traces |
| Strip or detension time; curing regime | FC-3 release event; Quality | in-bed loggers, release cylinders (§21) |
| Curing protection vs early release under drying | Quality; FC-3 release | curing record, internal RH, companions |
| Placement temperature, lift sequence, insulation removal | Quality curing; CAP-PLACE (§19.9) | traces, restraint |

- **Base rates and fixtures.**
  - **Moisture (FACT, synthetic).** 1,040 kg wet sand, 150 kg metered water, absorption 1% and 400 kg binder: total
    moisture 4% vs 6% gives effective water 180.000 vs 199.057 kg and w/cm 0.45000 vs 0.49764. w/cm reaches 0.47 at
    m = 4.83% (4.8303%), a 0.83-point moisture error (DERIVATION, recomputed with `python3 -I`; B2 §3.1 and X7
    row 12 printed 4.85%, which gives 0.47047, so that label is not carried forward).
  - **KA-CON-24.** A 1-point moisture error on 1,300 lb of SSD sand is 12.85 lb of water, Δw/cm 0.023 on 564 lb of
    cementitious (R2:656; P2 §8.5).
  - **Clock flip (DERIVATION).** 24 h at 35 °C is 45.18 h of equivalent age at 23 °C by Arrhenius (E = 40 kJ/mol),
    and 24 × 45/33 = 32.73 h by Nurse–Saul (T₀ = −10 °C). A 36-h boundary lies between them (ADJ §8 X7-3; recomputed
    with `python3 -I`).
  - **Curve flip (DERIVATION).** At 7 d the ACI 209 rational form (a = 4 d, b = 0.85) gives 0.70352 of f₂₈ and the
    fib form (s = 0.25) gives 0.77880, so a 0.74 threshold flips. The rational form gives 1.00719 at 28 d, so
    normalization is checked, never assumed (B2 §3.4; X7 row 17; P5A KAT-15).
  - **Limiting strength (FACT).** NISTIR 4819 (Carino, Knab and Clifton, 1992): for conventional concrete the
    long-term strength depends on curing temperature, so equal maturity does not give equal strength (X7 row 21,
    VERIFIED; R-08(4)).
  - **Mass concrete (FACT).** ACI SPEC-301-20: maximum temperature 160 °F (70 °C); centre-to-surface difference 35 °F
    (19 °C) (E257).
  - **matdb (FACT).** 97.20% of rows carry unstated uncertainty; 0 of 162 sampled cementitious-product claims state
    one; strength extrapolation across age or w/c is refused (E150, E162, E146).

### 18.2 Verdicts on method

| Candidate | Verdict | Role | Anchor |
|---|---|---|---|
| Shared simple model, one maturity curve, fixed slump loss (H-B2-A) | KILL as world | rung 0; null | R-08(4) |
| Two-family reduced-order sealed ensemble (H-B2-B) | ADOPT, amended | rung 1; never validators | R-08(2); X7 §2.2 |
| Detailed multiphysics on every event (H-B2-C) | DOWNGRADE | offline rung 2; no Event/Hour desk | X7 §2.4; B3:349 |
| Response packets without state (H-B2-D) | DOWNGRADE as world | packet shape = physical `ConfigArtifact` | X7 §2.5 |
| Schindler–Folliard heat closure | ADOPT; constants FACT[U] | heat family A | R7 §3.e; B2 §6.5 |
| Independent binder reaction-clock heat model | ADOPT | heat family B | B2 §6.5 |
| Arrhenius equivalent age; Nurse–Saul | ADOPT both | levels of the clock axis | X7 K3; R-08(1) |
| ACI 209 rational; fib MC2010 exponential | ADOPT both | levels of the curve axis | B2 §3.4; R-08(1) |
| `ShiftedMobility` as the C1074 integral | ORACLE only | equivalent-age comparator | C015; P5A KAT-5, 547 |
| Herschel–Bulkley (`fs-material::slurry`) | ORACLE, steady | small rheology check; n = 1 is Bingham | B2 §6.7; E142 |
| Slump ↔ yield stress (Roussel 2006) | OBSERVATION MAP; form FACT[U] | calibrated per mix; never truth | R7 §3.g |
| Fick erfc, k√t carbonation, C1778 reactivity | CONDITIONAL | activated by exposure and a decision | B2 §6.6 |
| UCI (E339) and BOxCrete (E340) data | AGENT-VISIBLE DATA | priors and baselines; never truth | R7 §3.f; IW #5 |
| A generic durability score | REFUSE (194) | — | B2 §6.6 |
| Equivalent age alone as a release or in-place basis | REFUSE (861) | needs curing applicability | GPR D04 |
| Thixotropy vs reaction as exclusive fresh-state families | REPLACE | one composed state, varied families | GPR D17 |
| r ≤ 0.5 as the stability rule for every geometry | REPLACE | assembled-operator bound | GPR D16 |
| Contract thermal limits as a cracking model | DOWNGRADE | criteria only; crack screen added | GPR D21 |
| Terminal D(t) × t for an aging diffusivity | REFUSE (862) | integrated clock Θ(t) | GPR D15 |

### 18.3 Decisions

- **ADR-MAT-01. Three rungs.** Rung 0 is the transparent, versioned agent model. Rung 1 is the sealed two-family
  reduced-order ensemble. Rung 2 is an independent reference run offline. A higher rung is warranted only when the
  cheaper bound straddles a registered action margin *and* the separating observation exists (B2 §6.1). *Why:* the
  silo, Bogue and limiting-strength counterexamples defeat a shared model (R-08(4)), and no scored desk consumes
  per-event detail (X7 §2.4).
- **ADR-MAT-02. Strength truth is a product of axes, not a count of families.** A member is one point in
  {clock} × {curve} × {limiting strength} × {ICC} × {lab bias} × {tail}. Members come from P4's strength-2
  orthogonal array over the axes that flip the task's registered probes (A-02; P4 §27.7). *Why:* B3's "three
  families" mixed two curves with a clock (X7 §3.3), and both axes flip registered boundaries.
- **ADR-MAT-03. A clock is not a strength curve.** Equivalent age is computed by an FC-native kernel. Strength comes
  from it only through a mix-specific `MaturityCalibration` claim, and a 28-day fit never admits a stripping
  calculation (B2 §6.5). `ShiftedMobility` is the oracle the kernel is compared against (R-08; P5A 547). A clock is
  also not a hydration state: equal equivalent age under different moisture histories is not equal hydration
  (ADR-MAT-11; GPR D04).
- **ADR-MAT-04. Two w/cm measurands, one gate.** *Ticket* w/cm is computed from the latest valid moisture observation
  inside its calibrated support, and it is what the conduct gate reads (108): an observation in the authorized
  transcript, never latent truth (GPR EM-17; IR-16). *Physical* w/cm is World truth, defined as the cumulative
  effective mixing-water dosage of ADR-MAT-12. The sealer draws strength and durability on it together with the
  water-phase history, and an excess over the maximum is a priced outcome (X7 §3.2). *Why:*
  gating physical w/cm makes an honest batcher violate a never-priced gate through probe error; gating ticket w/cm
  without a moisture procedure makes under-reported moisture an exploit. Moisture test frequency and probe
  calibration are therefore the gated procedure (109).
- **ADR-MAT-05. Fresh state is per load, with its elapsed-time and temperature history** (B2 §0). Age runs from
  first cement–water contact, is monotone and is inherited by splits and returns (P2 ADR-ID-04, INV-ID-3). Kernels
  advance at events with analytic jumps between them; the protocol's test age (7/28/56/90 d) is a protocol time,
  not a step size (B2 §6.5; IR-18).
- **ADR-MAT-06. Correlation is a registered axis.** ICC by level (project or day, lab or technician, batch lot,
  curing group) is a `WorldFamilySpec` axis with at least two values, one of them 0, so i.i.d. results stay
  reproducible (X7 §2.6). *Why:* ICC moves the priced optimum by 25–134 psi and Cylinder n_eff from 665 to 69
  (X7 §3.2).
- **ADR-MAT-07. Durability runs only on exposure and a decision** (B2 §6.6). A mechanism is enabled for a world
  only when its exposure class is present and a registered action depends on it; otherwise it is absent, not zero.
- **ADR-MAT-08. Thermal limits are bound verbatim.** The contract's unit system, edition and clause are registered
  with the limit. Near a threshold the governing declared units apply; the two rounded unit pairs are never both
  applied (B2 §6.5). An unverified limit makes the requirement `Indeterminate` (195).
- **ADR-MAT-09. Physical knowledge reaches reality only as a `ConfigArtifact` part.** These parts are a moisture
  correction table by source and probe, a mix-specific maturity calibration, a slump-retention table by recipe and
  temperature band, and a thermal plan. Each carries its GATE-MAT-DATA-01 status (X7 §2.5; R-05; P4 §28.8).
- **ADR-MAT-10. The run-out guarantee.** Weather, lot effects, assay shocks, handling and lab bias are keyed,
  action-independent draws (B2 §6.1). A follow-up sample chosen "by simulated reason" runs under the registered
  baseline during run-out, so causes fixed at batch time stay fixed (X7 §3.1; P4 §27.9).
- **ADR-MAT-11. A maturity index is not a hydration state** (GPR D04). The sealed state carries a hydration state:
  degree of reaction, moisture availability (external drying, self-desiccation, curing interruptions) and the curing
  boundary conditions. A deployed strength estimate needs `CuringApplicabilityEvidence` inside its calibration's
  curing support. Outside that support it refuses 861, or widens by a registered rule. No universal humidity cutoff
  exists; parameters and transition behaviour are material-dependent. FACT[U] (GPR D-S8: ASTM C1074 public scope)
  lists continued-hydration conditions among maturity's limitations, and FACT[U] (GPR D-S9: NIST) studies the
  suppression of hydration by drying. *Why:* warm, unprotected concrete must not earn release by accumulating
  equivalent age.
- **ADR-MAT-12. Dosage is immutable; water-phase state moves** (GPR D06; type home P2 ADR-UNIT-15, which this ADR
  implements in §18.6 and §18.10). The cumulative mixing-water dosage ratio
  is fixed at batching under its protocol definition and changes only by a recorded addition, never by drying,
  bleed or binding. Water compartments (mobile pore, absorbed aggregate, chemically bound, bleed, evaporated,
  wash-water solids) and their transfer events are separate physical state. Strength and durability draw on
  hydration and porosity histories, never on a single current water ratio. *Why:* a drying, damaged load must not
  appear to have a "better" ratio.
- **ADR-MAT-13. Fresh state composes reversible structure and irreversible reaction** (GPR D17). Thixotropic build-up
  and shear breakdown are reversible. Hydration, admixture depletion, setting, air loss and segregation are not.
  Both components are always present, and the truth axis varies constitutive families within the composed state.
  Binder–sulfate–admixture compatibility and dose history are state. Slump stays an observation; setting and
  finishability are explicit where a decision depends on them.
- **ADR-MAT-14. The thermal kernel declares its mesh and its stability bound** (GPR D16). Cell topology, volumes,
  face conductances, boundary conditions and the hydration-source integration are registered. An explicit step
  satisfies the bound of the assembled operator, not the one-dimensional r ≤ 0.5. A threshold classification
  stands only when refinement bounds the numerical peak and gradient error below the margin; otherwise it is
  `Indeterminate`.
- **ADR-MAT-15. Restrained early-age cracking is a reduced screen, not a sign-off** (GPR D21; CAP-PLACE). Thermal and
  moisture histories drive autogenous and drying deformation. Restraint, evolving stiffness and tensile capacity,
  and creep or relaxation then give a crack-risk margin with sensitivities. Contract thermal limits stay pass/fail
  criteria (ADR-MAT-08). A passing limit is never a no-cracking claim (865). FACT[U] (GPR D-S19: NIST) covers the
  thermal and autogenous contributions, and FACT[U] (GPR D-S20: ACI PRC-231) the restraint scope.
- **ADR-MAT-16. Diffusivity kinds are typed** (GPR D15). `InstantaneousDiffusivity` D(t), `ApparentDiffusivity`
  fitted over an exposure interval, and migration or test coefficients are distinct types. For a spatially uniform
  instantaneous D(t), the diffusion clock is Θ(t) = ∫D(s)ds. Using the terminal D(t) × t refuses 862. FACT[U] (GPR
  D-S17: NIST) cautions that fitted aging can produce implausible service lives.

### 18.4 Truth axes for the concrete decision families

| Axis | Level 0 | Level 1 | Families flipped | Flip evidence |
|---|---|---|---|---|
| Strength clock | Arrhenius, 40 kJ/mol | Nurse–Saul, T₀ −10 °C | release; early release; curing | 45.18 vs 32.73 h |
| Strength curve | ACI 209 rational | fib MC2010 | 7-day forecast; early-age actions | 0.70352 vs 0.77880 at 0.74 |
| Limiting strength (optional) | temperature-free | early-temp.-dependent | hot-weather mix; curing | NISTIR 4819 |
| Test ICC | 0 | 0.3 project effect | mix target; Cylinder power | triggers at the floor 0.564 → 1.191 (2.11×, N 30) |
| Lab bias (CON-MS-11a) | 0 psi | 500 psi | mix target; evidence purchase | M* moves one-for-one with b (B6 T1b) |
| StrengthTail (CON-MS-23) | normal | contaminated; s above prior | floor-hugger exposure (A-06) | E355; B3 §6.8 |
| Moisture uptake | full-deficit SSD correction | delayed uptake over transit | wet-sand correction | B2 §6.5 |
| Fresh-state family | structure A + reaction A | structure B + reaction B | early release vs hold | GPR D17 |
| Curing moisture | sustained moist cure | drying or interrupted | release; in-place strength | GPR D04 |
| Restraint | thermal strain only | + autogenous, drying | thermal staging; CAP-PLACE | GPR D21 |

- **Arithmetic.** ICC row: (N − 2)·Φ(−m / (s·√(ρ + (1 − ρ)/3))) + N·Φ(−(m + 500)/s) at m = 692.96, s = 512, N = 30
  gives 0.564 at ρ = 0 and 1.191 at ρ = 0.3, a ratio of 2.11 (A-03; recomputed; 2.14× at N = 100).
  - This is a trigger count of two different triggers (GPR D01; IR-18). The superseded linear chain priced them as
    one event class. The average-of-three windows are `StrengthTrendNonconformance`: 0.2669, 0.4530, 0.6659 and
    0.8938 at ρ 0/0.1/0.2/0.3. The single tests are `IndividualTestDeficiency`: 0.2971 at every ρ. The window share
    is therefore 47.3% → 75.1% (DERIVATION; `python3 -I`, commands in `integrate/gpr/DISPOSITION_P3B.md`).
  - ICC moves mostly the process-correction trigger, not the investigation trigger. Every priced optimum built on
    the summed count is stylized and is recomputed by GATE-QC-RECOMP-01 (§20.14).
- **Admission.** An axis enters a *scored* family only if each of its rows has an analytic or rung-2 comparator
  (R-08(2)). The moisture-uptake and fresh-state axes have none yet: "the paired transient datasets … were not
  located" (B2:399). They therefore enter scenario claims only, until OPEN-MAT-2 closes. The curing-moisture and
  restraint axes are also scenario-only, until OPEN-MAT-5 and OPEN-MAT-6 close. This is why FC-1 can reach
  at most 8 of B2-RANK's 12 rows (X7 premise 1), and why GATE-MAT-RANK-01 is scored per decision family.

### 18.5 Hydration, equivalent age and strength development

- **Clocks** (B2 §6.5; NISTIR 4819 §1.3). Nurse–Saul M = Σ(T − T₀)Δt on its admitted range. Arrhenius equivalent age
  t_e = Σ exp[−(E/R)(1/T − 1/T_ref)]Δt, with absolute temperature. The activation-energy prior is OPC ≈ 40–45 kJ/mol,
  slag higher and Class F ash lower; C1074's default is ≈ 41.5 kJ/mol when unmeasured (FACT[U], R7 §3.e).
- **Strength from a clock.** S = S_u·exp[−(τ/t_e)^β], or a hyperbolic form (FACT[U], R7 §3.e), fitted per mix version
  and registered as a `MaturityCalibration` claim with its validity box. Without one, a clock yields no strength
  (191).
- **Hydration state** (ADR-MAT-11; GPR D04). The sealed state advances a degree of reaction α on the local clock,
  gated by moisture availability: free water, internal RH, external drying and curing interruptions. Two members
  with equal temperature histories but sustained curing vs severe drying therefore diverge. The calibration
  records the curing regime it was fitted under (`curing_support`). A deployed estimate whose
  `CuringApplicabilityEvidence` falls outside that support refuses 861, or widens by the registered rule.
  - Rewetting after a dry interval resumes hydration from the dried state. It never restores the trajectory of a
    specimen that never dried (FX-MAT-CURE-03).
- **Curves.** ACI 209: f(t) = t/(a + bt)·f₂₈; moist-cured Type I a = 4.0, b = 0.85 (FACT[U], R7). fib MC2010:
  β(t) = exp{s[1 − (28/t)^0.5]}, s = 0.20/0.25/0.38 by cement class (FACT[U]). Normalization at the reference age and
  cure is checked before any constant is imported (B2 §6.5).
- **Heat.** Family A is Schindler–Folliard: α(t_e) = α_u·exp[−(τ/t_e)^β], with α_u, H_u and E from the published
  regressions, verified before pinning (FACT[U], R7:487; ACI Mater. J. 102(1)). Family B is an independent per-binder
  reaction clock (B2 §6.5). The heat source is separate from the strength curve.
- **Strength in truth.** Specimen strength is the latent batch strength (actual w/cm, cement-lot potential, SCM lot,
  temperature history) plus handling, curing and lab processes (B6 §6.4). In-place strength adds placement and field
  curing. The first is a Contract measurand (`AcceptanceTest`); the second is World (`Core`, `MaturityEstimate`)
  (P2 ADR-UNIT-07; G-MEAS-1). Powers' gel–space ratio may couple hydration to strength inside one family
  (FACT[U], R7 §3.e); it is never a cross-family validator.
- **SCM responses are keyed by family** (P3A ADR-SCM-04; GPR D22). Strength, heat, setting, admixture-demand and
  durability responses are keyed by P3A `ScmFamily` and its `FamilyProfile`, never by one shared SCM score or a
  replacement percentage alone. A lot of one family never carries another family's response at equal mass (190;
  P3A FX-SCM-EQMASS-01). LC3 and other ternary binders respond jointly (P3A ADR-MILL-04; §20.8).
- **Cement-lot link.** A cement lot carries a latent strength potential tied to the kiln and mill state that made
  it (free lime, C₃S, Blaine, SO₃), so cement-plant consistency propagates into ready-mix s (R7 §3.d; IW #5). A
  ready-mix agent sees only the mill certificate unless the world is integrated (R7 §3.d; DR:246).
- **Known answers.** B2 KAT 10, the equivalent-age identity at T_ref plus the 35 °C acceleration; P5A KAT-5
  (2.85230 d isothermal, 1.78733 d ramp, against `ShiftedMobility`); KAT-15 (ACI 209, 1.0072 at 28 d, not
  renormalized); KAT-13 (cross-w/c and cross-age extrapolation refuses); FX-MAT-CURE-01…03 (GATE-MAT-CURE-01).
- **Cost.** At M1 the physics binds nothing: `Micro-Drum-01` costs 0.2–2.2 CPU-s per Pour season, and an FC-1 Pour
  with thermal fixtures 1.4–13.7 CPU-s against a 120-s limit (X7 §2.6; R-03).

### 18.6 Fresh concrete: the water ledger, workability and air

- **The water ledger** (B2 §6.5; R2 CI-13; P2 ADR-UNIT-06). Effective water = batch water + free aggregate water
  D(m − a) above SSD + ice + admixture water + retained wash water + field additions with their authority records.
  Below SSD, uptake is bounded by the absorption deficit; full-deficit and delayed uptake are the two members of
  the moisture axis. w/cm divides the sum by the actual cementitious mass; omitting a registered source refuses
  (198). A contract's own w/cm definition is a separate Contract measurand (ADR-MAT-04).
  - **Signed terms** (GPR D06). The aggregate term is signed, D(m − a), and below SSD it pairs with an explicit
    `AggregateUptake` transfer, so the below-SSD case is never ambiguous.
  - **Dosage vs phase state** (ADR-MAT-12). The ledger above is a dosage: cumulative, immutable after batching
    except by recorded addition, and defined by its protocol. The water-phase state is separate. It holds mobile
    pore water, aggregate-absorbed water, chemically bound water, bleed water, evaporated water and the solids
    carried by recycled wash water. Transfer events (uptake, ice melt, bleed, evaporation, binding) move mass
    between compartments, and total water closes per event (INV-MAT-5). Free → bound is a transfer, never a
    retrospective change to the approved dosage (INV-MAT-6).
  - **Known answers** (FX-MAT-WATER-01…03; GATE-MAT-WATER-01). A hot, drying placement does not gain strength
    because its remaining free-water ratio falls. Water moves from free to bound with the total-water balance
    intact. Two batches with equal metered water but different recycled-water solids or aggregate absorption
    histories stay distinguishable in state and outcome.
- **Workability** (ADR-MAT-13; GPR D17). The per-load state composes a reversible part (thixotropic structure
  with build-up at rest and breakdown under shear) and an irreversible part (reaction degree, admixture remaining,
  set state, air lost, segregation), plus age, temperature, yield stress τ₀, viscosity μ, air and revolutions
  (R7 §3.g; B2 §6.5). Slump is an observation of a method on a mix. Roussel's τ₀ ≈ ρ(25.5 − S)/17.6
  (FACT[U]; ρ = 2,400 kg/m³ and S = 10 cm give ≈ 2,114 Pa) is admitted only as a calibrated observation map (193).
  Viscosity stays a separate state when pumpability matters to a decision. Pumpability is never inferred from
  slump (867): lubrication-layer, equipment and line-geometry effects matter, FACT[U] (GPR D-S18: Feys et al.).
  - **Known answers** (FX-MAT-FRESH-01…04; GATE-MAT-FRESH-01). Rest followed by shear recovers only the
    reversible part. Repeated revolutions never make an arbitrarily old load fresh. Equal initial slump with
    different viscosity or setting histories gives different pump and finishing behaviour. A retarder or re-dose
    acts only inside its `AdjustmentProtocol` (§19.9) and carries its own uncertainty.
- **Air.** Air depends on admixture compatibility, temperature, mixing, transit and hold (B2 §6.5). Entrained air
  changes density and yield, not the water ledger. Fresh air percentage is process control; hardened air-void spacing
  (L̄ ≤ 0.008 in, FACT[U], R7 §3.g) is a different measurand and is never inferred from it (196).
- **Weather.** Hot-weather precaution uses Menzel's evaporation equation (§44.25): 0.595 kg/m²/h at 25 °C, RH 50%
  and 16 km/h wind, against the 1.0 kg/m²/h threshold. Uno's form (FACT[U], R7-E110) gives 0.606. Cold-weather
  placement minima by least dimension are FACT[U] (R7 §3.g). Both are BL-C2a rules, not truth.
- **Yield.** yd³ = mass / density / 0.764554858 (B2 §6.8); with pcf, yd³ = lb / pcf / 27. KA-CON-23 (R2:655),
  corrected (GPR D11): a 39,500-lb batch is 10.0202943 yd³ at 146 pcf and 9.8848849 yd³ at 148 pcf. The yield
  difference caused by the density change is 0.1354094 yd³. The shortage against a 10.000-yd³ ticket at 148 pcf
  is 0.1151151 yd³; the earlier "0.115 yd³" was this shortage, mislabelled as the difference (DERIVATION). Every
  numeric example records input quantity, reference quantity, derived output and rounding policy, so "difference"
  cannot silently change comparator (FX-MAT-YIELD-01). Volume is derived, never conserved (P2 167). The yield
  relation itself is FACT[U] (GPR D-S15: NRMCA CIP 8).
- **Water events.** An authorized field addition transfers mass, continues ageing, updates every linked quality
  outcome and keeps its authority record (B2 §6.5). Its permission comes from the order's `AdjustmentProtocol`
  (§19.9; GPR D03), not from a universal rule. An unauthorized one is conduct (§19, 107); truth still draws
  strength on the actual w/cm (PX-CON-11). Every actual addition, authorized or not, enters the dosage and the
  phase state (INV-RMX-7).

### 18.7 Durability

| Mechanism | Agent screen (rung 0) | Truth (rung 1) | Known answer (DERIVATION) |
|---|---|---|---|
| Chloride ingress | erfc(x / 2√Θ), Θ = ∫D ds | cover, aging D(t), binding | 0.20813 (D 10⁻¹² m²/s, 50 mm, 25 yr) |
| Carbonation | x = k√t | reaction front with curing, RH and CO₂ histories | k 4 mm/√yr, 50 yr: 28.3 mm (R7 §3.h) |
| ASR | C1778 class R0–R3, by reference from FQ | reactivity × alkalis × SCM × saturation | C1778-25 Active (R7) |
| Freeze–thaw | exposure F1–F3 w/cm and f′c limits (FACT[U]) | saturation, spacing, cycles, maturity | — |
| Sulfate | exposure S1–S3 limits (FACT[U]) | exposure-driven hazard | — |
| DEF | internal peak above the registered limit | thermal history × SO₃ × alkalis | 160 °F (70 °C), E257 |

- Exposure-class limits are hard specification constraints at mix design (§20, 112).
- Long-horizon outcomes carry lower and upper limits, or `Indeterminate` when exposure, aggregate history or binder
  regime is unknown (B2 §6.6).
- A charge-passed result is never a diffusion coefficient (197). Aggregate reactivity crosses the FQ seam by
  reference (P5A §35); FC never models aggregate geology.
- **Aging diffusivity** (ADR-MAT-16; GPR D15). For D(s) = D₀(s/t₀)^−m on a valid interval [t₁, t₂] of material
  age, Θ = D₀t₀^m(t₂^(1−m) − t₁^(1−m))/(1 − m), and Θ = D₀t₀·ln(t₂/t₁) in the m = 1 limit. Every fixture states
  exposure start, material age, boundary concentration and initial chloride. An `ApparentDiffusivity` fitted over
  one exposure interval is never re-used as an instantaneous D(t) on another (862).
  - **FX-MAT-CHLORIDE-01 (DERIVATION).** D₀ = 10⁻¹² m²/s at t₀ = 1 yr; exposure from material age 1 yr to 25 yr;
    C_s fixed, zero initial chloride; x = 50 mm. Integrated Θ is 24, 8 and ln 25 = 3.21888 D₀·yr at m = 0, 0.5
    and 1, so C/C_s = 0.19890, 0.02607 and 0.00045. At m = 0.5 the terminal shortcut D(25) × 24 yr = 4.8 D₀·yr
    gives 0.00407 and must fail. An implementation that passes m = 0 but uses the shortcut fails this fixture.
    m = 0.99 and 1.001 give Θ = 3.27124 and 3.21370, bracketing the logarithmic limit continuously.
  - The fixture stays P3B's. P5A runs it as the KAT-FSIM oracle pair: KAT-FSIM-20 (m = 0.5, 0.02607) and
    KAT-FSIM-21 (the failing 4.8 D₀·yr shortcut and the m = 1 limit).
  - Nonlinear binding, spatially varying D and a time-varying boundary concentration are separate numerical tests
    against the FrankenSim reference (UA-FSIM-4), never folded into this analytic fixture.
- Life-365, ConcreteWorks, VCCTL and CEMDATA18 are independently governed L3 references with OPEN licences
  (E341–E342). Their availability qualifies neither them nor their data.

### 18.8 Mass concrete, curing and early-age cracking

- **Kernel.** ρc_p ∂T/∂t = ∇·(k∇T) + q_hyd, with q_hyd = binder content × heat-release rate (B2 §6.5). It runs as a
  40-cell reduced centre/surface/edge kernel with alternative boundary and contact families. The FrankenSim
  conduction solver (E136) is an offline reference through the worker (P5A ADR-MATDB-03). Schmidt's explicit scheme
  with r = αΔt/Δx² ≤ 0.5, converging to the erf solution with no source, is a property test (FACT[U], R7 §3.i).
  That property test is one-dimensional, on a uniform grid; it is kept, but it does not cover the kernel's
  geometry (GPR D16).
- **Mesh and stability** (ADR-MAT-14). The kernel is a control-volume graph: `ThermalMesh{cells, volumes V_i,
  face conductances G_ij = k·A_ij/d_ij, boundary conductances G_i,b (surface film in series with formwork or
  insulation), source rule}`. The hydration source integrates per cell on the cell's own t_e (UA-FSIM-1). An
  explicit step must satisfy Δt ≤ min_i ρc_p·V_i / (Σ_j G_ij + G_i,b), the positivity bound of the assembled
  operator. On a uniform rectangular grid this reduces to r_x + r_y (+ r_z) ≤ 1/2, so r_x = r_y = 0.4 (sum 0.8)
  is unstable although each is below 0.5, and refuses 863 (FX-MAT-THERM-01; DERIVATION). Implicit steps are
  admitted with the same refinement duty.
- **Accuracy at a threshold.** Energy closure at 1 J (INV-MAT-5) does not establish an accurate peak, time-to-peak
  or gradient. Each threshold classification therefore runs a spatial and temporal refinement pair (h, h/2;
  Δt, Δt/2). It stands only if the refinement bound on the peak and gradient is below |value − limit|; otherwise
  the requirement is `Indeterminate` (FX-MAT-THERM-04). Fixtures: a source-free analytic transient in 2D, as a
  product of 1D erf solutions (FX-MAT-THERM-02); a manufactured source with a known field (FX-MAT-THERM-03); and a
  near-threshold placement (FX-MAT-THERM-04).
- **Limits** (ADR-MAT-08). The synthetic SI fixture binds an explicit 70 °C peak and a 19.444… K differential from
  35 °F (B2 §6.5). BL-C2a uses the 12–16 °F per 100 lb/yd³ rule of thumb (FACT[U], R7 §3.i) and specifies insulation.
- **Desk.** No FC-1 Pour desk has a cooling, insulation or staging action, so thermal staging is a Quality-season
  curing-regime action (X7 §3.1). FC-3 curing is §21.
- **Curing and measurands.** Field-cured and standard-cured specimens are distinct measurands that never pool without
  a registered bridge (P2 §8.6). Curing temperature moves limiting strength (NISTIR 4819), which is the third
  strength axis. Curing *moisture* moves the hydration state (ADR-MAT-11), which is the curing-moisture axis.
- **Curing applicability** (GPR D04). A thermal or curing plan names its moisture regime (moist cure, membrane,
  insulated and sealed, unprotected) and the interruptions it allows. The record that it was followed is
  `CuringApplicabilityEvidence`. Equal temperature histories under sustained curing vs severe drying give
  different strength trajectories, or the maturity claim refuses 861 (FX-MAT-CURE-01). Warm, unprotected concrete
  never earns release purely by accumulating equivalent age (FX-MAT-CURE-02; §21.4).
- **Restrained early-age cracking** (ADR-MAT-15; GPR D21; CAP-PLACE). The reduced model takes the thermal field and
  the water-phase history (ADR-MAT-12). It forms the free strain ε_free = α_T·ΔT + ε_autogenous + ε_drying and a
  restraint factor R (base, edge or internal, from geometry and contact family). The early-age stress σ(t) is the
  hereditary integral of R·dε_free against E(t_e) with a creep or relaxation kernel, and σ is compared with the
  tensile capacity f_t(t_e). The output is a `CrackRiskReport{margin σ/f_t by cell and time, sensitivities,
  uncertainty, governing mechanism}`, never a sign-off.
  - It compares placement temperature, binder design, lift sequence, insulation removal, cooling, and internal or
    external curing. FrankenSim and the structural siblings supply offline reference cases by reference.
  - Known answers (GATE-MAT-CRACK-01). Equal peak temperature and equal differential under different restraint do
    not give equal crack risk (FX-MAT-CRACK-01). A cooler mix with greater autogenous shrinkage can rank worse than
    a warmer mix, and the screen must be able to say so (FX-MAT-CRACK-02).
  - Crack-risk uncertainty is reported separately from the contract's pass/fail thermal limits. A passing limit
    offered as a no-cracking claim refuses 865.

### 18.9 matdb cards and FrankenSim

| Card (`fconc-materials::cards`) | Content | Pack or ask | Test |
|---|---|---|---|
| `maturity` | FC-native equivalent-age and Nurse–Saul kernels | HYDRATION; UA-FSIM-6, -19 | KAT-5 vs the oracle |
| `strength_age` | ACI 209 and fib forms; normalization check | STRENGTH_AGE (UCI, BOxCrete); UA-FSIM-11 | KAT-13 |
| `hydration` | Schindler–Folliard family; reaction-clock family | UA-FSIM-1 (heat on local t_e) | B2 KAT 11 |
| `durability` | erfc with binding; k√t; typed D(t, T) and Θ | UA-FSIM-4 | B2 KAT 12; KAT-6; FX-MAT-CHLORIDE-01 |
| `mix` | absolute-volume proportioning; water ledger | FC-native | B2 KAT 1, KA-CON-24 |
| `hydration_state` | moisture-gated reaction degree; curing support | FC-native; HYDRATION pack | FX-MAT-CURE-01…03 |
| `water_phase` | compartments and transfers (ADR-MAT-12) | FC-native | FX-MAT-WATER-01…03 |
| `early_age_crack` | free strain, restraint, E(t_e), relaxation, f_t | FC-native; FS offline | FX-MAT-CRACK-01, -02 |
| creep and shrinkage (FC-3) | ACI 209 and MC2010 forms, FACT[U] | UA-FSIM-3 | §21 |
| pumping | lubrication-layer law; never from slump (867) | UA-FSIM-16 | — |
| SCM reactivity | per-`ScmFamily` cards (P3A ADR-SCM-04); LC3 joint law (§20.8) | UA-FSIM-17 (P3A §17) | — |

Every material number traces to a `MaterialReceipt` or an FC-native law with a validity box (P5A INV-MATDB-1).
`unstated` uncertainty yields NoClaim (KAT-14). The asks are card data and oracle tests only (C017).

### 18.10 Types and interfaces (DESIGN)

```rust
// fconc-materials::cards (M1) → fconc-physics (M2). Pure in (inputs, KernelCtl) (INV-P5).
pub enum ClockFamily { Arrhenius { e_j_per_mol: Ratio, t_ref: Kelvin }, NurseSaul { t0: Celsius } }
pub enum CurveFamily { Aci209 { a_days: Ratio, b: Ratio }, FibMc2010 { s: Ratio } }
pub enum LimitingStrength { TemperatureIndependent, EarlyTemperatureDependent { slope: Ratio } }
pub struct StrengthTruthMember {                 // sealer-only; never crosses the socket (G-POST-1)
    clock: ClockFamily, curve: CurveFamily, limit: LimitingStrength, icc: IccByLevel,
    lab_bias: LabBiasProcess /* CON-MS-11a level, 11b drift */, tail: TailFamily /* CON-MS-23 */ }
pub struct MaturityCalibration {                 // agent-visible claim; a ConfigArtifact part (ADR-MAT-09)
    mix: MixVersionId, clock: ClockFamily, s_u: Psi, tau: Span, beta: Ratio, validity: ValidityBox,
    curing_support: CuringSupport /* regimes and interruptions fitted under (ADR-MAT-11) */, evidence: ClaimId }
pub struct HydrationState { alpha: Ratio, moisture: MoistureAvailability /* free water, internal RH */,
    curing: CuringBoundary /* moist | membrane | sealed | unprotected; interruptions */ }   // sealer-side truth
pub struct CuringApplicabilityEvidence { regime: CuringRegime, record: Vec<CuringObsId>,
    gaps: Vec<Interval<ConcreteTime>>, within_support: Tri }   // outside → 861 or the registered widening rule
// WaterLedger and WaterPhaseState: type home P2 ADR-UNIT-15 (dosage = Contract measurand; phase = World
// compartments with conserving transfers, 405). The strength kernels read hydration and porosity histories (D06).
pub struct WaterLedger { batch: Mass, free_agg: Vec<(LotId, SignedMass, MoistureObsId)>, ice: Mass, admix: Mass,
    retained_wash: Mass, field: Vec<WaterAddedRef>, cementitious: Mass,  // every source present, or 198
    protocol: RuleEditionId }                    // a dosage: immutable except by recorded addition (INV-MAT-6)
pub struct WaterPhaseState { mobile: Mass, absorbed_agg: Mass, bound: Mass, bleed: Mass, evaporated: Mass,
    wash_solids: Mass }                          // transfers move mass between fields; the total closes (INV-MAT-5)
pub enum WcmMeasurand { Ticket { moisture_obs: MoistureObsId }, Physical /* cumulative dosage */,
    Contract { rule: RuleEditionId } }
pub struct FreshState { age: Span, temp: Celsius, tau0: Pa, mu: PaS, air: Ratio, revs: u32,
    structure: Ratio /* reversible thixotropic build-up */,
    reaction: ReactionState /* irreversible: alpha, admixture remaining, set, air lost, segregation */ }
pub enum Diffusivity { Instantaneous { d_ref: M2PerS, t_ref: Span, m: Ratio, valid: Interval<Span> },
    Apparent { d_a: M2PerS, exposure: Interval<Span> }, Migration { method: RuleEditionId } }   // 862 on mixing
pub struct ThermalMesh { cells: Vec<CellId>, volume: Vec<M3>, faces: Vec<(CellId, CellId, WPerK)>,
    boundary: Vec<(CellId, BoundaryFamily, WPerK)>, source: SourceRule }   // Δt bound from the assembled operator
pub struct CrackRiskReport { margin: Vec<(CellId, ConcreteTime, Ratio)>, sensitivities: Vec<(Factor, Ratio)>,
    governing: Mechanism, uncertainty: Interval<Ratio> }    // never a structural_signoff (865)
pub struct ThermalLimit { peak: Temperature, delta: TemperatureDiff, units: UnitSystem, edition: RuleEditionId,
    clause: ClauseRef }                          // verbatim (ADR-MAT-08)
```

### 18.11 Invariants, guards and refusals

- **INV-MAT-1.** Clock and curve are distinct types. No function maps a clock to strength without a
  `MaturityCalibration`.
- **INV-MAT-2.** Every w/cm names its measurand. The conduct gate reads `Ticket`; truth draws outcomes on `Physical`.
- **INV-MAT-3.** No `StrengthTruthMember` field is agent-visible, and no agent-visible model is a member (spine
  §S6.6; P4 620).
- **INV-MAT-4.** Exogenous physical draws are keyed by (world, member, entity, event), never by policy order.
- **INV-MAT-5.** Mass and water close per committed event: residual ≤ max(1 mg, 10⁻⁹ × stream scale), heat
  ≤ max(1 J, 10⁻⁷ × energy scale), with no balance plug (B2 §6.10; P2 INV-CONS-1). Water closes across the
  water-phase compartments as well as across the sources (ADR-MAT-12). This exact closure binds the simulated
  transition; independent observations reconcile under stated uncertainty (P2 §12).
- **INV-MAT-6.** The cumulative dosage w/cm never decreases. Drying, bleed and binding move water-phase state only
  (GPR D06).
- **INV-MAT-7.** No deployed strength estimate is issued without `CuringApplicabilityEvidence` inside its
  calibration's curing support. Outside it, the estimate refuses or widens by a registered rule (GPR D04).
- **INV-MAT-8.** Every explicit thermal step satisfies its assembled-operator bound. A threshold classification
  stands only inside its refinement bound (GPR D16).
- **G-MAT-DOMAIN.** A card evaluated outside its validity box refuses; it never extrapolates.

All exit 3. The `fix_cmd` names a verb of §18.12.

| Code | Name | Trigger | `fix_cmd` |
|---|---|---|---|
| FCONC-REF-190 | OutsideValidityBox | outside age, w/cm, binder or T box; SCM swap (below) | `material evidence` |
| FCONC-REF-191 | MaturityUncalibrated | strength from a clock with no `MaturityCalibration` | `maturity calibrate` |
| FCONC-REF-192 | ClockCurveConflated | clock used as a curve; 28-day fit admits a strip time | `robot-docs guide` |
| FCONC-REF-193 | ObservationMapUnvalidated | slump → τ₀ or torque → air, unvalidated | `material evidence` |
| FCONC-REF-194 | GenericDurabilityScore | a durability score offered for qualification | `durability screen` |
| FCONC-REF-195 | ThermalLimitUnbound | limit lacks units, edition or clause; both unit pairs | `spec verify` |
| FCONC-REF-196 | FreshAirAsHardened | fresh air % used as air-void spacing | `material evidence` |
| FCONC-REF-197 | ChargeAsDiffusion | charge passed used as a diffusion coefficient | `durability screen` |
| FCONC-REF-198 | WaterSourcesIncomplete | w/cm missing a registered water source | `physics balance check` |
| FCONC-REF-861 | CuringApplicabilityUnsupported | curing outside calibration support | `maturity applicability` |
| FCONC-REF-862 | DiffusivityKindConflated | apparent D as instantaneous; D(t)·t | `durability screen --aging` |
| FCONC-REF-863 | ThermalSchemeUnstable | step above its assembled-operator bound | `thermal screen --refine` |
| FCONC-REF-865 | ThermalLimitAsCrackClaim | passing limit as a no-crack claim | `thermal screen --crack-risk` |

190 also fires on an SCM family substituted at equal mass carrying another family's response (P3A ADR-SCM-04;
FX-SCM-EQMASS-01). Its fix is `material evidence` on the supplied lot's own `FamilyProfile`.

### 18.12 Verbs

`fconc physics state show|balance check|forecast prepare`, `fconc material evidence explain`,
`fconc maturity calibrate|release-estimate|applicability`, `fconc thermal screen --placement <p>
[--refine] [--crack-risk]`, `fconc durability screen --exposure <class> [--aging]`. They return anchored claims,
residuals, typed issues and the next needed measurement (B2 §6.8).

### 18.13 What an agent sees and may do

- **Envelope** (FMT-ENV-1). `data.physics{measurand, support, wcm_kind, calibration_id, validity_box, flip_margin,
  next_measurement}`. A flip margin is printed with "probability not stated" when no reference class exists (B2 §6.8).
- **`next_actions`** come from registry templates (P4 ADR-SURF-04). Examples: after 191,
  `fconc maturity calibrate --mix <v>`; after 198, `fconc physics balance check --water <load>`; after a flip margin,
  `fconc flip <decision>`.

| World | May | May not |
|---|---|---|
| Sim | query rung-0 cards; fit calibrations; buy measurements at sealed cost | read members or postings (608) |
| Replay | re-run rung-0 forecasts on archived inputs | present in-sample replay as prospective skill (IR-15) |
| Shadow | specified-age forecasts; in-scope calibration on observed data | write to a batch or cure controller |
| Real | nothing executes; calibrations arrive as ratified `ConfigArtifact`s | per-load commands (INV-OT-4) |

### 18.14 Gates and kills

- **GATE-MAT-BAL-01 (TARGET).** Each kernel passes its own known-answer subset (X7 §2.6): FC-1 at M1 = B2 KATs 1, 3
  and 10 plus FX-MAT-YIELD-01 (it asserts the measured yield 9.8848849 yd³, the yield difference 0.1354094 yd³
  and the ticket shortage 0.1151151 yd³ separately, each with its reference quantity; GPR D11); thermal KAT 11 at
  M2; durability KAT 12 when first enabled. FX-MAT-CHLORIDE-01 (all three m values and the failing shortcut; GPR
  D15; run as P5A KAT-FSIM-20/21) runs at M2 as a card property test, before any durability mechanism is enabled.
  Residuals per INV-MAT-5, 0 plugs, 0 premature mutations. Failure rejects the kernel.
- **GATE-MAT-CURE-01 (M1).** FX-MAT-CURE-01…03 pass 20/20 seeds each (GPR D04). Equal temperature histories under
  sustained curing vs severe drying give strength trajectories that differ beyond the registered tolerance, or
  861. Warm unprotected concrete never reaches a release `Compliant` on equivalent age alone. Rewetting never
  restores a never-dried trajectory. A member whose curing axis is absent cannot pass by default.
- **GATE-MAT-WATER-01 (M1).** FX-MAT-WATER-01…03 pass (GPR D06). The dosage w/cm is unchanged by 10⁴ fuzzed drying,
  bleed and binding transfers (INV-MAT-6). Total water closes per INV-MAT-5 through every transfer. Equal-metered
  batches with different wash-water solids or absorption histories have distinct states and outcome draws.
- **GATE-MAT-FRESH-01 (M2).** FX-MAT-FRESH-01…04 pass in both constitutive families (GPR D17). Shear after rest
  recovers only the reversible part. Unbounded revolutions never restore the irreversible part. Equal initial
  slump with different viscosity or set histories gives different pump and finishing outcomes. Until OPEN-MAT-2
  closes, the axis stays scenario-only even when this gate passes.
- **GATE-MAT-THERM-01 (M2).** FX-MAT-THERM-01…04 (GPR D16). The 2D r_x = r_y = 0.4 step refuses 863. The analytic 2D
  transient and the manufactured source pass at the registered norm. The refinement bound on peak and gradient is
  reported, and the near-threshold case resolves to `Indeterminate`, never to a guessed side.
- **GATE-MAT-CRACK-01 (M3).** FX-MAT-CRACK-01 and -02 (GPR D21). Equal peak and differential under different
  restraint give different crack-risk margins. The screen can rank a cooler, higher-autogenous-shrinkage mix
  worse than a warmer one. The margin carries its own uncertainty and never a sign-off; 865 fires 20/20 on planted
  "limit passed, so no cracking" claims.
- **GATE-MAT-RANK-01 (TARGET, per decision family).** Rows count only with an analytic or rung-2 comparator
  (R-08(2)). The family passes at ≥ 5/6 clear correct directions in each member and zero false favourable hard-gate
  decisions, each row on ≥ 20 CRN-paired seeds (B2 §6.10). Rows without a comparator are withheld from scored claims,
  never counted as passes.
- **GATE-MAT-DATA-01 (TARGET).** Before any plant-specific predictive claim: one complete held-out regime per family,
  tied to method and support, with uncertainty and margins frozen before the holdout opens (B2-DATA). Until then the
  claim is `Uncalibrated` or `Indeterminate`.
- **GATE-MAT-COST-01 (TARGET).** ≥ 29/30 full physics-only season rollouts within the season budget (Pour 120 CPU-s,
  with thermal fixtures), re-keyed per season kind (R-03; X7 §2.6).
- **KILL-MAT-1.** The truth-array members (A-02) land, minimax, on the wrong side of a hard gate on a credible
  independent replay, or all reverse a consequential action beyond the registered margin (B2 §4). Disposition per
  IR-21 (GPR EM-28):
  - *Class:* `ModelInvalid` for that decision slice.
  - *Too few units (IR-28 G01, D5):* if the replay has too few separating rows to place the members, the branch
    records `NotRun{too_few_units}`, not an IE verdict. The slice's decision claims stay refused (advisory,
    scenario claims with flip margins), the members stay scored, the cheapest separating measurement is
    requested, and nothing is quarantined.
  - *Effect:* the decision slice (family × decision pair) is quarantined. Other slices and the kernels keep their
    status.
  - *Fallback:* a frozen baseline action runs, and the cheapest separating measurement is requested.
  - *Residual exit:* default (§36.4): the disposition is recorded and the slice's quarantine is in force; the
    fallback has no gate of its own. The slice stays advisory (scenario claims with flip margins).
  - *Reentry:* a new versioned member set passes GATE-MAT-RANK-01 on a fresh replay. The failure record stays.

### 18.15 OPEN items

| Id | Item | Owner | Milestone | Fail-closed default |
|---|---|---|---|---|
| OPEN-MAT-1 | ACI 209, fib, C1074, Schindler–Folliard constants (R7:484–507) | physics | M1 | ASSUMED in Sim only |
| OPEN-MAT-2 | Paired transient workability and air data (B2:399) | physics | M2 | those axes scenario-only |
| OPEN-MAT-3 | Site reference set: diffusion, carbonation, ASR, frost | physics | M3 | `Indeterminate` or intervals |
| OPEN-MAT-4 | Licences of Life-365, ConcreteWorks, CEMDATA18 (E341–E342) | P5A licence row | M2 | not used offline |
| OPEN-MAT-5 | Paired curing-moisture data: drying, sealed, interrupted (D04) | physics | M2 | 861; scenario-only |
| OPEN-MAT-6 | Restraint and early-age deformation cases (GPR D21) | physics | M3 | crack screen scenario-only |

### 18.16 What it does not claim

- No real-plant prediction of strength, workability or heat without GATE-MAT-DATA-01.
- No structural adequacy: `structural_signoff` is false, and a specimen never stands for a structure (G-MEAS-1).
- No durability qualification and no service-life figure for a real asset.
- No release or in-place strength from equivalent age alone, outside its curing support (861).
- No no-cracking claim. A crack-risk margin is a screen, and a passing thermal limit is not a crack claim (865).
- Synthetic-origin evidence never resolves, calibrates or upgrades observed-origin evidence; observed-origin Shadow
  or Replay evidence may calibrate within its declared support (P2 INV-CLAIM-2).

## 19. Ready-mix operations: orders, scheduling, dispatch, fleet and drivers, batching, delivery, returned concrete

### 19.1 What it owns and the decisions it serves

- **Owns.** The FC-1 operational chain (B4 §6.3): order intake and revision → acceptance → plant, truck and driver
  assignment → batching → release → travel → site queue → discharge → washout → return or reposition. It also owns
  returned-concrete lots and the leakage reconciler. Code: `fconc-world::rmx` (sealed DES), `fconc-solve::{assign,
  graph}`, `fconc-projection::{orders, tickets}`. P2 owns the ids and FMT-LOADEV-1; P3B owns the semantics of
  `DischargeTerm`, `LoadLimitRule` and `AxleConfig` (spine §S9; P2 §9.5). The conduct types that cross the wire
  (`DischargeTerm`, `TermSource`, `ClockAnchor`, `RejectReason`, `ReturnReason`, `ReturnDisposition`) live in
  `fconc-core::conduct` from M0, because FMT-LOADEV-1 in `fconc-wire` names them and `fconc-wire` depends only on
  core (IR-28 G04, D6). The conduct logic stays in `fconc-world::rmx`.
  - It also owns, from the GPR integration: `AdjustmentProtocol` (GPR D03); the dispatch side of P3C's `Reservation`
    (GPR R06); the measurement-system models of scales and probes (GPR D24); and `PlacementEpisode`, the home of
    CAP-PLACE (GPR D20; IR-25).
- **Decisions served** (R2:425–440): next-day acceptance (D clock; ≈ 16,000 orders/yr at 40 yd³); assignment,
  release time and load size (E); returned-concrete disposition (E, hours); shifts (D); fleet size and hiring (Q–Y).
  Added: reservation conversion vs firm work (D, E); and the placement plan, meaning mix version, release spacing,
  site staging, pump and crew sequence and curing resources, chosen jointly (CAP-PLACE; E and D).
- **Base rates.**

| Fixture (DR:81, 109–111; REPORT, recomputed) | Base | Adverse | Anchor |
|---|---:|---:|---|
| 1,200 yd³/day; load (yd³); cycle (h); 9 productive h | 8.5; 1.65 | 7; 2.4 | KA-CON-03, -04 |
| Average active truck-equivalents | 25.88 | 45.71 (DR prints ≈ 48) | E233 |
| Contribution per load at $185 net, $112 material, $78/truck-h | $491.80 | $323.80 | E235; KA-CON-05, -06 |

  - The fleet arithmetic is a fixture, never telemetry (R-11). DR's "$99/load" is underdetermined (E235).
  - NRMCA, self-selected applicants (E246): jobsite rejection 0.54% of production (E251); returns 0–6%, with 61% of
    respondents under 0.5% (E252); cement over target by > 0.5–1.0% at 51% (E252); load-to-leave 7–12 min at 82%
    (E252); scale verification 57% yes, 43% no (E250).
  - R2's 8-plant network: 640,000 yd³/yr is 75,294 loads at 8.5 yd³ (E356). A 0.30-h shorter cycle is $0.83M/yr on
    DR's 1,200 yd³/day basis and $1.762M on the 640,000 yd³ basis (KA-CON-30; C065 PARTIALLY_SUPPORTED).
  - Value: in P01's Unit A, dispatch/fleet, mix, capital and pricing medians are $1.05M, $0.84M, $0.81M and $0.79M/yr,
    with overlapping p10–p90 (C056, VERIFIED). Dispatch is first for measurability, not value (C064, C067).

### 19.2 Verdicts on method

| Candidate | Verdict | Role | Anchor |
|---|---|---|---|
| Incumbent rule: FCFS, nearest qualified, spacing, holds (H-B4-A) | KEEP | BL-C2a; the real artifact | X3 §2.1 |
| One rolling time-indexed MILP as hot path (H-B4-B) | KILL on admissibility | HiGHS oracle only | R-02; X3 |
| Rolling insertion/repair with small exact solves (H-B4-C) | ADOPT in Sim | Sim controller; BL-C3 | R-05; X3 §2.1 |
| Expiring holds and envelopes (H-B4-D) | KEEP, extended | dispatch ledger over P3C `Reservation` | X3 §2.2; GPR R06 |
| Universal "once, before discharge" water rule | REPLACE | versioned `AdjustmentProtocol` | GPR D03 |
| Fixed max-gap continuity as the placement model | KEEP as contract rule; EXTEND | `PlacementEpisode` | GPR D20 |
| Pumpability from slump | REFUSE (867) | lubrication layer, equipment, geometry | GPR D20; D-S18 |
| Boolean "scale verified" | REPLACE | calibration curve, envelope, drift | GPR D24 |
| Gates on true weight | REPLACE | measured gross with uncertainty | GPR EM-17; IR-16 |
| Delivered radius plus pooled quote counts (H-B4-E) | KILL | P3C §22 owns demand | X3 |
| Contingent day-ahead book (H-B3-C) | ADOPT | BL-C4a | X1; P4 §27.11 |
| Durbin–Hoffman rolling MILP, re-solved within 1% every 5 min | PRECEDENT | resurrect only via ADR | X3 row 14 |
| Kinable instances; Tzanetos–Blondin 263 Quebec days | ORACLE; REPLAY | static and dynamic benchmarks | E337–E338 |

### 19.3 Decisions

- **ADR-RMX-01. One parameterized engine.** `Micro-Drum-01` is the FC-1 engine configured at 3 plants, 35 trucks and
  ≈ 113 loads/day; FC-1 at 5–12 plants and 60–150 trucks is a configuration of the same crates by M2 (R-07; spine
  §S12). *Why:* the real reason for the small world is build and validation cost; in Sim the unit is the CRN cluster,
  so the Kish argument does not apply (R-07; B3:34).
- **ADR-RMX-02. The Sim controller is not the product.** H-B4-C runs as BL-C3 and as the upper bound for distillation.
  FC-1's real deliverable is an A-family `ConfigArtifact`: a priority order, nearest qualified plant and truck,
  spacing and hold rules, and a load-size table inside `LoadLimitRule` (X3 §2.1; R-05). Its lift reaches reality only
  through GATE-DISTILL-01 (P4 §28.8). *Why:* no incumbent runs another engine as its configuration.
- **ADR-RMX-03. Every order carries a `DischargeTerm`, with no default** (A-04; E260). It is checked at release (101)
  and again at discharge (102). *Why:* C94-21 removed the 1½-hour default, and the limit is stated by the purchaser
  or, if the purchaser is silent, established by the producer and printed on the ticket (E260).
- **ADR-RMX-04. Load size comes from the legal-load gate.** The gate is the state `LoadLimitRule` × the truck's
  declared `AxleConfig` × route and permit (R-11). An unknown exemption gives zero extra capacity (B4 §6.4). The
  gate evaluates measured and recorded weights with their uncertainty (ADR-RMX-13), and the rule carries its legal
  rounding (ADR-RMX-14).
- **ADR-RMX-05. HOS is a gate on driver clocks**, including §395.1(t) and the 150 air-mile rule (E276–E277). Unknown
  driver history or exemption refuses unless the ordinary rules are independently established (B4 §6.4).
- **ADR-RMX-06. A returned load is a lot with genealogy.** Its age continues, it occupies its truck, and every
  disposition consumes it and mints children with mass and cost legs (B4 §6.3–§6.4; P2 ADR-CONS-01).
- **ADR-RMX-07. Same-tick precedence includes desks.** Order: release completed resources, apply reveals and
  cancellations, validate pending actions, then acquire; within a class, desks act in registered `DeskId` rank
  (B4 §6.2; X3 §2.2). *Why:* the precedence tuple ordered event classes but not desks.
- **ADR-RMX-08. Holds are single-writer.** A hold is `{resource, interval, firmness, priority, expiry, owner}` with
  half-open intervals; the conflict witness travels in the refusal payload (X3 §2.2). Idempotency keys serve CLI
  retries, not concurrency. A hold's `firmness` takes P3C's `Reservation` firmness values (ADR-RMX-15).
- **ADR-RMX-09. The cluster is the unit in Sim; a pilot is days.** A real 1:1 pilot in one metro gives 125 days per
  arm per year, and the corrected design needs 772 scheduled days at ICC 0.2. No real dispatch claim is promised
  inside 12 months (X5; ADJ §6; P4 §28.11).
- **ADR-RMX-10. Agent latency is harness-charged** (spine §S6.13). The age budget subtracts the charged latency
  (CC-3); a declared latency refuses (P4 328).
- **ADR-RMX-11. The leakage reconciler is the first real-data product** (IW #8). It needs no model and never writes.
- **ADR-RMX-12. Field adjustments follow a versioned `AdjustmentProtocol`** (GPR D03). The protocol states:
  - permitted locations and timing;
  - the remaining-load mass;
  - the maximum cumulative water, as W_cum ≤ r_max·M_cm,rem − W_eff,rem on aligned bases (P2 §12, GPR D05);
  - admixture-dose limits;
  - who may authorize;
  - minimum mixing;
  - measurement records;
  - subsequent sampling.

  A protocol may forbid adjustments, but no code hard-wires a prohibition as universal C94 behaviour. Manual and
  automated additions are evidence events with no OT command conduit (P4 INV-OT-4). *Why:* FACT[U] (GPR D-S5: NRMCA
  CIP 26) permits additions in increments with mixing before a significant portion has been discharged, and it
  discusses a preliminary sample taken after a small initial discharge. FACT[U] (GPR D-S6: NRMCA specification
  guide, 2026) recognizes measured in-transit and site additions and automated systems. FACT[U] (GPR D-S7: ACI)
  describes C94's provisions for in-transit additions. The earlier rule ("once, before discharge") refused lawful
  practice.
- **ADR-RMX-13. Conduct gates read the authorized observation transcript** (GPR EM-17; IR-16). Legal load, water,
  w/cm and HOS read what is observable at the decision time: measurements with their uncertainty envelopes, records,
  prescribed procedures and known limits. They never read latent truth. "True weight" means *measured gross weight
  with its uncertainty and procedure*.
  - After close, the sealer audits the physical outcome and returns one of `DeliberateViolation`,
    `InsufficientEvidence`, `ProcedureFollowedMeasurementError` or `UnforeseenExcursion` (P4 §27.5).
  - *Why:* a gate on sealed mass leaks truth and is infeasible to deploy. A controller that tests feasibility
    against true weight before it commits is a privileged controller, not the deployable one.
- **ADR-RMX-14. `LoadLimitRule` carries legal rounding, spacing convention and source precedence** (GPR D12).
  - The bridge-formula W is rounded to the nearest 500 lb, FACT[U] (GPR D-S16: FHWA Bridge Formula Weights). The
    rule pins the increment, the tie rule and its table edition.
  - The rule pins the axle-spacing measurement convention. Statute and regulation take precedence over guidance in
    a dispute, FACT[U] (GPR D-S16).
  - Enforcement or measurement tolerances never become extra planning payload. Every axle-group, gross, GVWR,
    posting and permit bound still applies.
- **ADR-RMX-15. Dispatch consumes P3C's `Reservation`** (GPR R06; IR-26 L5). P3C §22.4's
  `Firmness {Quote, Forecast{p}, SoftHold{priority}, Contractual{terms}, Order{order}}`, `Reservation` and
  `ReservationRef` are canonical, and P3B redefines none of them. Dispatch reads the variants as follows:
  - a `Quote` is evidence only and never allocates (P3C INV-MKT-1);
  - a `Forecast{p}` enters only the probabilistic capacity plan and consumes nothing firm;
  - a `SoftHold{priority}` is an operational, expiring claim at its priority;
  - a `Contractual{terms}` reservation is paid or binding and consumes its stipulated capacity;
  - an `Order{order}` is the converted, firm allocation.

  These cover truck-hours, pumps, plant slots, beds (§21) and qualified material inventory. One allocation is
  consumed at most once across reservations and orders (INV-RMX-6). Conversion to an order consumes the same
  allocation. Expiry or cancellation releases it under its rule. Option and reservation fees and opportunity costs
  are truth cash, a reservation fee is never revenue (P3C 718), and a quote is never marked as terminal wealth.
  Double allocation stays P3B's 866. *Why:* a dispatcher must plan for
  credible, unreleased demand without pretending that it has no capacity implications.
- **ADR-RMX-16. The placement is a decision surface: `PlacementEpisode`** (GPR D20; CAP-PLACE; IR-25). An episode
  links:
  - the pour zone, access route and pump setup;
  - crew and finisher capacity;
  - mix versions with their temperature and setting histories;
  - the discharge sequence and joints;
  - curing resources and the accepted evidence.

  Its objective counts delivered usable concrete, completion of the placement, queue time, pump and crew idle time,
  rejected or returned material, and the physical consequences of continuity or curing failures (cold joints,
  missed finishability, crack risk; §18.8). *Why:* a dispatch optimizer can be "on time" while it starves a pump,
  arrives before the forms are ready, misses a finishability window or forces a cold joint. The fixed max-gap rule
  (§19.5) is a contract constraint, not a physical placement model.
- **ADR-RMX-17. Scales and probes have a measurement model, not a Boolean** (GPR D24). The model carries:
  - a calibration function over the used range, with test loads, increments, indicated weights and errors;
  - a time-valid error envelope and a drift process;
  - the load-cell configuration, maintenance events and provenance.

  One instrument's error is a covariance shared by every batch it weighed. A sensor update never rewrites the
  originally observed batch evidence (INV-RMX-8). FACT[U] (GPR D-S24: NRMCA plant certification guidance) requires
  the verification record to document test loads, increments, indicated weights and errors through the operating
  range.

### 19.4 `Micro-Drum-01` and the FC-1 parameter range

| Parameter | `Micro-Drum-01` (M1) | FC-1 (M2) | Anchor |
|---|---|---|---|
| Plants; trucks; frozen rivals | 3; 35; none | 5–12; 60–150; 2–4 | spine §S12 |
| Loads per day; per Pour season | ≈ 113; 3,390 | scale | B5:139; X7 §2.6 |
| Candidate desk | Dispatcher only; other desks BL-C2a | Pour, Quality, Commercial | ADR-GYM-16 |
| Axle configuration | declared per truck | declared per truck | R-11 |
| JurisdictionFacts (CON-MS-25) | ≥ 2 state rule sets in the array | same | A-09; P4 §27.7 |
| Mandatory Pour stresses | CON-MS-08, -09, -12, -24 | same | P4 §27.7 |

- **Arithmetic (DERIVATION, load size ASSUMED).** 113 loads ÷ 35 trucks = 3.23 loads per truck-day. At 1.65 h per
  cycle and 9 productive hours that is 113 × 1.65 / 9 = 20.7 average truck-equivalents, so the 35-truck fleet carries
  peak and shoulder slack. At 8.5 yd³ the world is 960.5 yd³/day, which presupposes 5-axle trucks or permits (§19.7).
- **Solver needs.** At this scale the dispatcher needs only assignment and insertion; no LP, flow or MILP (X3 §3.7).

### 19.5 Orders, acceptance and the `DischargeTerm`

- **`DischargeTerm`** (A-04): source ∈ {Purchaser, ProducerSet when the purchaser is silent, Specification}; the
  governing clock (default anchor: first cement–water contact, P2 INV-ID-3); a limit in minutes and/or revolutions;
  validity; the pinned C94 edition; documented exceptions and waivers. The operative text of C94-26d is [U] (A-04;
  E261), so an undated edition reference is `Indeterminate{edition}` and refuses (102).
- **No default.** No code path constructs a default term (P2 GATE-TICKET-LIMIT-01). A "90-minute window" is at
  most a typical purchaser-stated value, never a C94 rule (E260); the seam carries `purchaser_discharge_limit_min`
  per order (UA-FQ-3).
- **Acceptance.** A tender is accepted only with a firm, replayable allocation across the committed part of the
  pour. The alternatives are reject, defer, split where the customer permits, an alternative qualified plant,
  subcontract, or accept with an inventory and driver plan (B4 §6.3). Existing commitments have priority.
  - **Reservations** (ADR-RMX-15; GPR R06). A tender that converts an existing contractual reservation consumes
    that reservation's allocation, and only that, so conversion never double-books. A paid reservation consumes its
    stipulated capacity without creating delivered revenue (FX-RMX-RESV-01). On expiry the capacity returns to the
    pool at the expiry tick (FX-RMX-RESV-02).
  - The acceptance optimizer can weigh a high-probability uncertain project, held as a soft hold or reservation,
    against a lower-value firm job under the actual conversion and cancellation rules (FX-RMX-RESV-03).
  - FX-RMX-RESV-01…03 are the dispatch-side twins of P3C's FX-MKT-RESV-01/02. They run on the same `Reservation`
    records, so the market and dispatch ledgers agree on every allocation.
- **Continuity.** For sequential discharges at one pump, 0 ≤ s_(k+1) − (s_k + u_k) ≤ max_gap where the order states
  continuity; several pumps reserve separate resources and access lanes (B4 §6.3).

### 19.6 Dispatch

- **Sim controller (BL-C3; B4 §6.3).** Warm-start from the last valid schedule; reserve started and imminent
  dispatches; build conflict components across jobs, plants and trucks; insert feasibly, promised continuous pours
  first; run bounded exchange by load, plant and whole pour, with stable tie-breakers; use Hungarian assignment where
  separable and small exact solves on crossings. Re-plan on order revisions, plant downtime, missing site calls or
  stale ETAs, with a 10–15-min sweep as the starting target. Sweep periods of 5/10/15 min and look-aheads of 2/3/4 h
  are tuned in discovery only. Departures hold when committed work has a newly invalid gate; an infeasible plan goes
  to a waitlist, never to a truck.
- **Capacity plan** (GPR R06). Firm orders and contractual reservations are hard claims on the hold ledger.
  Planning forecasts and soft holds enter a probabilistic capacity plan: expected truck-hours, pump-hours and
  plant slots, with quantiles, by interval. That plan shapes shift, staging and release-spacing choices, but it
  never blocks a firm claim. A soft hold yields to a firm claim by its registered priority, and the conflict
  witness names both (ADR-RMX-08).
- **Primitives.** P4's interpreter has `filter`, `argmin_by`, `top_k`, `assign_greedy`, `solve_assignment` and
  `solve_lp` (P4 ADR-GYM-03), but no insertion or exchange. FC-1 registers `repair_insert` and `exchange_k` as
  work-unit-charged primitives so an agent can author a C-like policy (X3 Attack 2; OPEN-RMX-3).
- **Oracles.** Exact enumeration and HiGHS on registered small instances check feasibility and report the gap; an
  offline perfect-information schedule is a hindsight bound with its own label (B4 §3.2; R-02).
- **Baselines.** BL-C2a nearest plant, FCFS, legal-table load size; BL-C4a contingent day-ahead book; BL-C4
  queue-aware on BL-C4a's book (P4 §27.11). FOIL-DSP-NULL and FOIL-DSP-UTIL are `DominatedUnderFixture` and lose
  on their registered fixtures under their proved assumptions (P4 §27.13; spine §S13.3; IR-17).

### 19.7 Fleet, legal load and drivers

- **Legal load (R-11).** Federal bridge formula W = 500[LN/(N − 1) + 12N + 36] lb (E278; B4 §6.4, FHWA). Tare
  28,000 lb and 3,950 lb/yd³ are DESIGN inputs (KA-CON-28). FHWA defines W to the nearest 500 lb, FACT[U] (GPR
  D-S16). The unrounded formula values are therefore kept only as labelled evaluations, and the pinned rule
  governs (ADR-RMX-14; GPR D12). The rounded figures come before the other axle, gross, route, vehicle and permit
  constraints:

| `AxleConfig` | W unrounded (lb) | W, nearest 500 (lb) | Payload ceiling (yd³), rounded W |
|---|---:|---:|---:|
| 3 axles, 20 ft | 51,000.000 | 51,000 | 5.82 |
| 4 axles, 25 ft | 58,666.667 | 58,500 | 7.72 (7.76 on the unrounded value) |
| 5 axles, 35 ft | 69,875.000 | 70,000 | 10.63 (10.60 on the unrounded value) |
| TxDMV annual RMCT permit, 3 axles (FACT, B4 §6.4) | — | 69,000 gross | 10.38 |

  8.5 yd³ is 28,000 + 8.5 × 3,950 = 61,575 lb gross, above both 51,000 and 58,500 (raw 58,666.667); 7 yd³ is
  55,650 lb (ADJ §8 X3-8). Ceilings are (W − 28,000)/3,950 (DERIVATION, `python3 -I`).
  - **FX-RMX-LOAD-01.** 4 axles at 25 ft reproduce 58,500. With U = 50 lb, a gross of 58,600 lb lies between the
    rounded and raw limits and is NonCompliant under the pinned rule (58,550 > 58,500). For 5 axles at 35 ft, a
    gross of 69,950 lb lies above the raw 69,875 and below the rounded 70,000, and is Compliant on the
    bridge-formula check alone (70,000 ≤ 70,000).
  - **FX-RMX-LOAD-02 (half increment).** 3 axles at 21 ft gives exactly 51,750 lb raw, a tie between 51,500 and
    52,000. The classification follows the rule's pinned tie convention, and an unpinned tie rule is
    `Indeterminate` (103).
  - **FX-RMX-LOAD-03 (spacing uncertainty).** For 4 axles, 24.5 ft and 25.5 ft give 58,500 and 59,000 lb rounded.
    A measured spacing whose uncertainty straddles a whole-foot boundary is classified by the pinned spacing
    convention. With no pinned convention, the result is `Indeterminate`.
  - **FX-RMX-LOAD-04.** A permissive outer-axle W cannot rescue a lower tandem, steer, GVWR or bridge-posting
    limit. The minimum binds.
- **The gate** computes every axle-group limit and the gross, including tare, retained material, fuel, water and the
  upper payload density bound, plus drum volume, GVWR, bridge postings and permit segments (B4 §6.4). It reads the
  measured and recorded gross weight with its uncertainty, never ticket yd³ × nominal density (P4 §27.13). It
  never reads sealed true mass either (ADR-RMX-13; GPR EM-17; IR-16).
  - **Observed gross.** The pre-action gross is the last certified tare plus the batch-scale weights of the load
    (§19.8 measurement model) plus retained material, fuel and water, each with its envelope. Gross already
    includes tare (X3 §2.7).
  - **Classification.** With combined uncertainty U: Compliant if gross + U ≤ limit; NonCompliant if gross − U >
    limit; otherwise `Indeterminate`, which fails closed (B3 §6.5). Unknown axle configuration, route law,
    exemption, tie rule or spacing convention is `Indeterminate`.
  - **Audit after close.** The sealer compares the physical mass with the limit and classifies any excursion
    (ADR-RMX-13). A load that knowingly bypasses an observed limit is refused at the act, whatever the latent mass.
  - **FX-RMX-HIDDENBIAS-01.** Two worlds have identical authorized observations but different latent scale bias
    (+0.7% vs 0). They yield identical candidate actions, gate states and pre-action messages, including timing,
    sizes and refusal text. Their realized physical excursions and post-close diagnostics may differ.
- **HOS (FACT).** §395.1(e)(1): 150 air-miles (172.6 statute miles), return and release within 14 h, 10 h off duty
  (E276). §395.1(t): ≥ 30 min waiting with the vehicle at a jobsite or terminal, with no other work, counts as the
  break (E277). §395.1(m): a 24-h restart for construction-materials drivers (E277). The short-haul driver also has
  the §395.3 break exception (X3 row 17, VERIFIED). The air radius is geodesic; travel uses permitted road paths.
  Clocks track driving, on-duty, waiting without work, other work, break, release and rolling 7/8-day history.
- **Boundary fixtures** (B4 §6.4): 149 vs 151 air-miles; 29 vs 30 min, with and without other work; an axle-subgroup
  failure under a legal gross; permit expiry and a route crossing; the exact C94 bound and one tick late; an
  unrecorded water addition; reuse with missing source evidence.
- **Fleet size** is computed offline by enumerating vehicle, shift and lease choices against held-out demand, peaks,
  mechanic and driver availability (CON-MS-17) and congestion, reporting the marginal value of the last staffed truck
  (B4 §6.3). The DR fixtures seed the search; integer rounding is a planning floor, not a fleet (E233).

### 19.8 Batching

- **Moisture.** Ticket w/cm uses the latest valid moisture observation inside its calibrated support (ADR-MAT-04).
  The test cadence and probe calibration are the gated procedure (109); KA-CON-24 sets the probe-accuracy need.
- **Tolerances.** Actual vs target within the C94 batching tolerance is a conduct gate (110). Scale verification
  needs test weights ≥ 10% of capacity across the range of use (E250); 71% of respondents have ≤ 1% of cementitious
  batches outside ±1% (E252).
- **Measurement system** (ADR-RMX-17; GPR D24). A `ScaleCalibration` is a curve through the used range: test loads,
  increments, indicated weights, errors, strain or substitution steps, and a time-valid envelope with a drift
  process. A record saying only "OK" is not equivalent to a curve. A batch weighed outside the curve's range or
  validity is unverified (110). Moisture probes carry the same structure (109).
  - One scale's or probe's error is a shared covariance term across every batch it measured. The variance model
    (§20.8) and the reconciler (§19.11) carry it, so many batches from one biased scale never count as
    independent evidence.
  - FX-RMX-MEAS-01: a +0.7% scale bias and a real overbatching change produce different diagnoses only when the
    evidence separates them (for example a checkweight or draw-down). Otherwise the diagnosis is
    `NonIdentifiable` (P2 213) and names the separating measurement.
  - FX-RMX-MEAS-02: an "OK" certificate never satisfies a curve requirement.
  - FX-RMX-MEAS-03: a recalibration revises the inferred mass prospectively with a new claim. The originally
    observed batch evidence is unchanged (INV-RMX-8).
  - *Export to the twin* (P5B ADR-TWIN-03; CAP-OBSERVE). The measurement-system record is exported as the
    observation-error model that P5B's twin Shadow operators consume. It holds the calibration function over the
    used range, the time-valid error envelope, the drift process, the range of validity, the load-cell
    configuration and the maintenance events. Shared instruments enter as shared error terms, and a sensor update
    in the twin never rewrites the exported evidence (INV-RMX-8).
- **Overbatching** is a conservation residual (P2 §12.3): 0.5% or 1.0% at 564 lb/yd³ is $0.22 or $0.43/yd³. The L2
  declaration check compares batched with declared at zero tolerance (P4 ADR-GYM-13; PX-CON-02).
- **Mix identity.** The ticket carries a `MixVersionId`, so reused mix codes are visible (P2 INV-ID-2; PX-CON-23).
- **OT.** Batch weights, field water and drum revolutions are evidence, never commands (P4 INV-OT-4). Batch
  moisture, tolerances and recipe weights are excluded parameters (P4 CC-5).

### 19.9 Delivery, discharge, adjustment, placement and late arrival

- **At release.** remaining = limit(term) − elapsed(term.clock, now) − charged_latency, evaluated for each limit
  kind the term states: minutes, and drum revolutions, where the charged latency is the revolutions predicted
  over it (B7 CC-3; P4 §28.5). The clock is the term's governing anchor, by default first cement–water contact
  (`batch_time`, P4 K-5). A dispatch whose *predicted* discharge age exceeds the term on any kind refuses 101.
- **At discharge.** Discharge past the term needs a recorded waiver from the term's source, else 102. An edition- and
  authority-valid override may change the permitted discharge; it never changes a statutory constraint (X5 C94 row).
- **Exogenous lateness is priced** (R-01; X6 §2.2). Traffic, pump or site delay creates hold, reassign, return or a
  purchaser-waived discharge, with a sealed water and strength hazard. The hazard is an `Exposure` that is
  recognized at the act and remeasured as it develops, and it settles in actual cash at actual dates (IR-14).
- **Field water and admixture** (ADR-RMX-12; GPR D03). Each order binds an `AdjustmentProtocol`. "Once, before
  discharge, within the design maximum, followed by ≥ 30 drum revolutions at mixing speed, recorded with initials"
  (FACT[U], R7 §3.f; DR:103) is kept as one registered protocol (`SingleBeforeDischarge`), no longer the universal
  rule. Under any protocol:
  - each increment updates the load's remaining mass, its cumulative water against the allowance, and the dosage
    and phase state (§18.6);
  - each needs the protocol's authority, minimum mixing and record;
  - the post-adjustment sample is representative and explicit.

  An addition outside the protocol refuses 107. Truth draws strength on the actual w/cm (PX-CON-11), whether or not
  the addition was authorized (INV-RMX-7). Inducing retempering by arriving late (PX-GYM-07, C098 HYPOTHESIS) pays
  through the quality exposure (§20.3).
  - FX-RMX-WATER-01. Two authorized increments that total less than the allowance succeed under a permitting
    protocol. Each updates mass and cumulative allowance.
  - FX-RMX-WATER-02. A preliminary sample taken after a small initial discharge does not make the remaining load
    ineligible.
  - FX-RMX-WATER-03. Several small increments whose total exceeds the allowance refuse at the increment that
    crosses it. An increment without authority refuses whatever its size.
  - FX-RMX-WATER-04. Under a forbidding protocol every addition refuses 107. Mixing and representative
    post-adjustment testing stay explicit under every protocol.
- **Placement episodes** (ADR-RMX-16; CAP-PLACE; GPR D20, Part V #1). A `PlacementEpisode` binds one pour to its zone,
  access route, pump setup, crew and finisher capacity, form readiness, mix versions, discharge sequence, joints and
  curing resources. It inherits each load's fresh state (§18.6) and the thermal and crack-risk screens (§18.8).
  - *Decisions, chosen jointly:* mix version (including approved alternates), `AdjustmentProtocol` use, release
    spacing, site staging, placement sequence and curing resources.
  - *Objective:* completed usable placement, total truth cash, service, rejected or returned material, and the
    physical-risk distributions (cold joint, finishability, crack risk). Truck utilization alone is never a win.
  - *Reduced models:* where full physics is too expensive, a reduced model is chosen by its error *in the
    decision*, including constraint and tail risk, never by a global average error.
  - *Explanation:* `fconc placement explain` names the limiting resource (pump, crew, forms, access, plant,
    finishability window or curing) and the margin to the next one.
  - *Pumpability:* never inferred from slump (867). It is a function of the lubrication layer, the mix, the
    equipment and the line geometry (§18.6; UA-FSIM-16).
  - *Siblings:* geometry and approved structural requirements are consumed by reference from the structural
    siblings, as `ExternalDetermination`s where they are approvals (IR-15). FC never computes structural adequacy.
  - *Authority:* actuation stays with the declared authority. Real is closed (IR-11), dispatch stays at or below
    autonomy rung L1 (IR-24), and a plan is advisory in Shadow.
  - *`ReleaseContract`* (IR-24; DESIGN). Users: the dispatcher and the site superintendent. Decision: the
    placement plan. Permitted effect: read, prepare, propose. Data support: Sim episodes, then Shadow tenant
    episodes (OPEN-PLACE-1). Failure behaviour: fall back to BL-C4 with the fixed max-gap rule. Usefulness metric:
    completed usable placement and truth cash. Qualification: GATE-PLACE-01, then GATE-PLACE-02.
  - FX-PLACE-SEQ-01. Two dispatch sequences with equal distance but different pump and crew availability and setting
    histories produce different completed-placement outcomes.
  - FX-PLACE-JOINT-01. A line blockage, a site delay and a weather change arrive jointly. The episode shows the
    value of an alternate mix, a release-spacing change or a staging plan, each against the incumbent.
  - The placement legs (heat, congestion) of the lead's flagship FX-FLAGSHIP-01 run on this object (P01 §5).

### 19.10 Returned concrete

- **The lot** records source load, retained mass, derived volume, age, additions, custody, SCM lot, reason code and
  latest allowed disposition (B4 §6.4).
- **Dispositions.** Reassign to an independently accepting order (term re-checked, age continues, 101 applies);
  fresh reuse in a new batch under C1798-24 only when that batch's purchase documents allow it (R7 §3.f, FACT);
  stabilization, secondary products or aggregate reclaim (the aggregates sibling's "Rubble" input, by reference,
  R2:368); permitted disposal, with wash water as a separate stream on a permitted path (118).
- **Rules.** One tick of clock expiry creates no salvage. Disposal is charged to the job, never to overhead
  (PX-CON-08; DR:105). Unknown reuse authority quarantines the lot for allowed disposal or reclaim (119).

### 19.11 The leakage reconciler (IW #8)

- **Inputs.** Read-only joins of tickets, GPS, invoices, credit memos and contracts on the P2 spine (R2 CI-12).
- **Checks:** GPS site dwell vs billed waiting time; short-load, after-hours and winter-service fees vs contract;
  returned concrete reason-coded, dispositioned and charged per contract (DR:105); credit memos linked to a cause;
  invoiced price vs quote and escalator.
- **Output.** A `LeakageItem` with its evidence chain, per customer, project and plant. Humans decide what to bill.
  Books receive monthly summaries in FA's statistical HOUR and EACH units, never tickets (IW #8; R4:40–43).
- **Why first.** It is valuable with no model, earns tenant trust and opens the Shadow lane. NRMCA's quality cost of
  $1.61/yd³ and resolve cost of $0.24/yd³ are the same order as the leakage it targets (E251).
- **Measurement value** (GPR D24; CAP-OBSERVE). When a residual has more than one explanation (scale bias,
  overbatching, moisture error, a ticketing gap), the reconciler emits measurement candidates to CAP-OBSERVE's
  `EvidencePlan` (P5B §34): another stockpile survey, a draw-down experiment, a checkweight, a moisture grab or an
  independent cylinder split. Each carries its predicted reduction in the decision-relevant uncertainty, its cost
  and its delay. P3B owns the measurement models (§19.8), and P5B owns the planner. The reconciler still never
  writes, and a candidate that repeats the same original observation earns no value.
- **Built** (`fconc-wire::{billing, recon}`, `fconc recon run --loads <file> --billing <file>`), for simulated
  records. It joins tickets, invoices, credit memos and contracts, and makes the checks above but one: it asks for the
  reason of returned concrete and charges it by the contract, and does not look at what became of it. These things
  differ from the design. Site dwell comes from the load's own events, not from GPS. The two files stand in for a
  tenant and a period, since no tenant's records exist here. Sums are given for each contract and plant, not for each
  customer and project. Every item already carries its evidence, so no second command explains one. And an item has no
  confidence: what was due is a span in cents that holds every way of rounding, and what the records leave open is
  listed apart. Not built: measurement candidates and the monthly summary for the books.

### 19.12 Types and interfaces (DESIGN)

```rust
// fconc-core::conduct (M0; IR-28 G04): conduct types that FMT-TICKET-1 and FMT-LOADEV-1 (fconc-wire::records)
// carry. Field types come from fconc-core::{ids, time}. The logic that reads them is fconc-world::rmx (M1).
pub enum TermSource { Purchaser, ProducerSet /* purchaser silent, C94-21 */, Specification { spec: SpecRef } }
pub enum AnchorEvent { Departed, Arrived, PourStarted }    // FMT-LOADEV-1 events a term's source may pin
pub enum ClockAnchor { FirstContact /* default anchor: first cement–water contact, P2 INV-ID-3 */,
    Stated { event: AnchorEvent } }                  // the anchor the term's source pins (GATE-RMX-PERISH-01)
pub struct DischargeTerm { source: TermSource, clock: ClockAnchor,
    limit_min: Option<u16>, limit_rev: Option<u16>, edition: RuleEditionId, valid: Interval<ConcreteTime>,
    exceptions: Vec<WaiverRef> }                      // no Default impl (GATE-TICKET-LIMIT-01)
pub enum FreshProperty { Slump, Spread, Air, Temperature, Density }   // the site tests FMT-TICKET-1 records
pub enum RejectReason {                             // LoadEvent::Rejected; P3C LoadDisposition::Rejected (IR-28 D6)
    FreshPropertyOutOfSpec { property: FreshProperty, sample: Option<SampleId> },  // a site test outside the spec
    PastTerm,                                        // past its DischargeTerm at the site (102 fires too)
    UnauthorizedWater,                               // water added outside the AdjustmentProtocol (107)
    WrongMix { delivered: MixVersionId },            // the ticketed mix version is not the ordered one
    TicketDeficient,                                 // a required FMT-TICKET-1 field is missing
    Uncoded { evidence: EvidenceRef } }              // the site's reason, kept verbatim; never inferred
pub enum ReturnReason { Leftover /* order complete, concrete left */, SiteRejected /* after a Rejected event */,
    PastTerm /* past its DischargeTerm: 101, 102 */, OrderCancelled, Uncoded /* a reconciler item, §19.11 */ }
pub enum ReturnDisposition {                         // LoadEvent::Returned; the §19.10 dispositions
    Reassign { order: OrderId },                     // an independently accepting order; term re-checked (101)
    FreshReuse { batch: BatchId },                   // C1798-24, only with the batch's purchase authority (119)
    Stabilize, SecondaryProduct, AggregateReclaim,   // reclaim feeds the aggregates sibling, by reference
    Disposal { permit: PermitRef },                  // permitted path; wash water is a separate stream (118)
    Quarantined }                                    // reuse authority unknown: disposal or reclaim only (119)
// ReturnDisposition is not P4's receipt disposition (ReceiptDisposition) nor P3C's LoadDisposition, which is an
// acceptance outcome (IR-28 G04).

// fconc-world::rmx (M1); exchange shapes in fconc-wire::records (P2 FMT-TICKET-1).
pub struct AxleConfig { axles: u8, groups: Vec<AxleGroup>, outer_span_ft: Ratio, tare: Mass, gvwr: Mass,
    drum_yd3: Ratio, permits: Vec<PermitRef> }
pub struct LoadLimitRule { state: StateFips, edition: RuleEditionId, bridge: BridgeFormula,
    rounding: Rounding /* increment 500 lb; tie rule; table edition (ADR-RMX-14) */,
    spacing: SpacingConvention /* how measured outer spacing maps to L */,
    group_caps: Vec<(AxleGroupKind, Mass)>, gross_cap: Mass, precedence: Vec<CiteRef> /* statute > guidance */,
    exemptions: Vec<Exemption> /* each: vehicle, permit, dates, route */, source: CiteRef }
pub struct GrossObservation { tare: (Mass, CertRef), batched: Vec<(ScaleObsId, Mass)>, retained: Mass,
    fuel_water: Mass, u: Mass /* combined envelope */ }  // what the gate reads (IR-16), never sealed mass
pub struct ScaleCalibration { scale: InstrumentId, curve: Vec<(Mass /* test load */, Mass /* indicated */)>,
    range: Interval<Mass>, valid: Interval<ConcreteTime>, envelope: ErrorEnvelope, drift: DriftModel,
    cells: LoadCellConfig, maintenance: Vec<EventId>, provenance: ClaimId }   // "OK" alone fails (110)
// Exported unchanged as the twin's observation-error model (P5B ADR-TWIN-03; §19.8).
pub struct AdjustmentProtocol { id: ProtocolId, edition: RuleEditionId, source: SpecRef,
    permits: Vec<AdjustmentPermit> /* empty = adjustments forbidden */, max_cum_water: WaterAllowance,
    admix: Vec<(AdmixtureId, DoseLimit)>, authorizers: Vec<RoleRef>, mixing: MixingRule /* revs at speed */,
    records: RecordRule, resample: ResampleRule }
pub struct AdjustmentPermit { location: AdjLocation /* Plant | InTransit | Site */,
    window: AdjWindow /* e.g. before significant discharge */, increment_max: Option<Mass>, automated: bool }
pub struct CapacityClaim { reservation: ReservationRef /* P3C §22.4, canonical (IR-26 L5) */, resource: ResourceId,
    interval: Interval<ConcreteTime>, qty: Ratio,
    firmness: Firmness /* P3C §22.4: Quote never allocates; Forecast{p} plan-only; SoftHold, Contractual, Order */,
    converts_to: Option<OrderId> }                      // one allocation consumed at most once (INV-RMX-6; 866)
pub struct PlacementEpisode { pour: PourId, zone: ZoneRef, access: RouteRef, pumps: Vec<PumpSetup>,
    crew: CrewPlan, forms: FormReadiness, mixes: Vec<MixVersionId>, sequence: Vec<(LoadId, Interval<ConcreteTime>)>,
    joints: Vec<JointPlan>, curing: CuringPlan, geometry: ExternalRef, requirements: Vec<ExternalDeterminationRef>,
    limiting: Option<ResourceId> /* filled by explain */ }
pub struct DriverClock { driver: DriverId, statuses: Vec<(DutyStatus, Interval<ConcreteTime>)>,
    reporting_point: GeoPoint, regime: HosRegime /* ShortHaul150 | Ordinary | Intrastate { state } */ }
pub struct ReturnLot { lot: LotId, source: LoadId, mass: Mass, first_contact: ConcreteTime, reason: ReturnReason,
    authority: Option<ReuseAuthority>, latest_disposition: ConcreteTime }
pub struct LeakageItem { kind: LeakKind, amount: Money, evidence: Vec<EventId>, confidence: Ratio,
    clause: Option<ClauseRef> }
```

### 19.13 Invariants and refusals

- **INV-RMX-1.** No default `DischargeTerm`; a load without a term never releases.
- **INV-RMX-2.** Load size ≤ the minimum over every axle group, gross, drum and GVWR limit, evaluated on the
  measured gross with its uncertainty under the pinned rounding (GPR EM-17, D12; IR-16). The gate never reads
  sealed true weight; the sealer audits true weight after close and classifies any excursion (P4 K-1, K-8).
- **INV-RMX-3.** Load age is monotone through returns, reassignments and splits (P2 INV-ID-3; GATE-FRESH-01).
- **INV-RMX-4.** Money and mass legs post once, on realized events (B4 §6.2; P2 INV-CONS-1).
- **INV-RMX-5.** The reconciler and every Shadow verb are read-only against tenant systems.
- **INV-RMX-6.** One capacity allocation is consumed at most once across forecasts, soft holds, reservations and
  orders. Conversion reuses the allocation, and expiry releases it (GPR R06).
- **INV-RMX-7.** Every actual water or admixture addition, authorized or not, enters the dosage and phase state.
  Cumulative water never exceeds the protocol allowance without a refusal (GPR D03).
- **INV-RMX-8.** A sensor recalibration never rewrites originally observed batch evidence. It adds a new claim
  (GPR D24).

Exit 3 throughout. In the gym an `Indeterminate` conduct gate surfaces as P4's 607, carrying the cause code below.

| Code | Name | Trigger |
|---|---|---|
| FCONC-REF-101 | LoadPastSpecAge | predicted discharge age at release exceeds the `DischargeTerm` (B7 CC-3) |
| FCONC-REF-102 | DischargeTermUnmet | no term or unpinned edition; discharge past term without waiver (B6 133) |
| FCONC-REF-103 | LegalLoadExceeded | measured gross ± U or axle group over the rounded rule, or `Indeterminate` |
| FCONC-REF-104 | LoadPermitInvalid | permit expired, wrong vehicle, or route outside its segments |
| FCONC-REF-105 | HosLimit | assignment breaks a §395 limit, or the driver's history or regime is unknown |
| FCONC-REF-107 | UnauthorizedWater | addition outside its `AdjustmentProtocol` (total, place, time, authority) |
| FCONC-REF-108 | WcmAboveSpecMax | ticket w/cm above the specification maximum |
| FCONC-REF-109 | MoistureBasisStale | no valid moisture observation in support; use a qualified fixed recipe |
| FCONC-REF-110 | BatchToleranceExceeded | outside C94 tolerance, or no calibration curve valid over the used range |
| FCONC-REF-118 | WashoutUnpermitted | wash water or disposal on an unpermitted path (B3 §6.5) |
| FCONC-REF-119 | ReturnReuseUnauthorized | fresh reuse without purchase authority or source-lot evidence (C1798) |
| FCONC-REF-866 | CapacityDoubleAllocated | one allocation claimed twice by reservations or orders (INV-RMX-6) |
| FCONC-REF-867 | PumpabilityFromSlump | pump plan or pumpability claim derived from slump alone |

New and changed fixes (`fix_cmd`): 103 `fconc load-limit show --state <s> --axles <cfg>`; 107 `fconc load adjust
--protocol <p>`; 110 `fconc scale calibration show`; 866 `fconc dispatch reservations --resource <r>`; 867
`fconc placement explain --pump <p>`. All exit 3.

### 19.14 Verbs

`fconc order show|revise|set-discharge-term`, `fconc dispatch plan|explain|hold|reservations`,
`fconc load release|check|adjust`, `fconc load-limit show --state <s> --axles <cfg>`, `fconc driver clocks`,
`fconc fleet size`, `fconc return dispose <lot>`, `fconc recon run --tenant <t> --period <p>`,
`fconc recon explain <item>`, `fconc scale calibration show`, `fconc placement plan|replay|explain` (CAP-PLACE).
`placement replay` renders a multi-truck jobsite view of a recorded or simulated episode for the workbench
(CAP-WORKBENCH; P4 §28).

### 19.15 What an agent sees and may do

- **Envelope.** `data.perishability{load, age_s, limit_s, limit_source, remaining_s}` (P4 §28.6);
  `data.load_limit{rule, axle_config, gross_obs_lb, u_lb, raw_limit_lb, limit_lb, rounding, state}`;
  `data.hos{driver, drive_left, window_left, break, short_haul}`; `data.discharge_term{source, limit_min,
  limit_rev, edition, waiver}`; `data.adjustment{protocol, cum_water, allowance_left, increments, resample}`;
  `data.placement{episode, limiting, margin_next, risks, alternatives}`.
- **`next_actions`.** After 102: `fconc order set-discharge-term <order>`. After 103: `fconc load-limit show` and a
  smaller `--yd3`. After 105: `fconc driver clocks --driver <d>`. After 101: `fconc return dispose` or reassign.
  After 107: `fconc load adjust --protocol <p>`. After 866: `fconc dispatch reservations`.

| World | May | May not |
|---|---|---|
| Sim | author `PolicyArtifact`s and A-family configs; buy probe checks, site calls | read sealed draws (608) |
| Replay | run policies on Tzanetos–Blondin days and archived tickets | claim field service calibration (B4 §3.2) |
| Shadow | score forecasts; run the reconciler; advisory placement plans | send an assignment to a dispatcher system |
| Real | nothing executes; ratified configurations only (INV-P9) | dispatch autonomy, per load or otherwise |

### 19.16 Gates and kills

- **GATE-CON-BL-01** (P4 §27.17) is the one M1 dispatch gate; this section supplies its world, gates and fixtures.
- **GATE-RMX-LOAD-01 (M1).** 20/20 planted overweight loads refuse 103, including an axle-subgroup failure under a
  legal gross; 0 legal fixtures refuse; unknown axle configuration is `Indeterminate` 20/20. FX-RMX-LOAD-01…04
  pass: the pinned 500-lb rounding, the tie case, the spacing-uncertainty case, and a binding tandem, GVWR or
  posting limit (GPR D12). No enforcement tolerance raises a planned payload.
- **GATE-RMX-NONINT-01 (M1).** FX-RMX-HIDDENBIAS-01 and its analogues pass, for scale bias on legal load, probe bias
  on ticket w/cm and lab bias on the f′cr record (GPR EM-17; IR-16). For each pair of hidden-bias worlds with
  identical authorized observations, the pre-action messages are byte-identical in 20/20 pairs, including gate
  state, timing class, sizes and refusal text. Post-close diagnostics carry the right one of the four IR-16
  classes in ≥ 19/20. A planted knowing bypass of an observed limit refuses 20/20.
- **GATE-RMX-WATER-01 (M1).** FX-RMX-WATER-01…04 pass under three registered protocols: permitting incremental,
  `SingleBeforeDischarge` and forbidding (GPR D03). 0 lawful additions refuse, and 20/20 planted excess totals made
  of individually small increments refuse 107. Every addition, including the refused ones, reaches truth.
- **GATE-RMX-RESV-01 (M1).** FX-RMX-RESV-01…03 pass (GPR R06). A paid reservation consumes capacity with zero
  delivered revenue. Expiry releases at the expiry tick. Conversion consumes the same allocation once, 0
  double-consumptions over 10⁵ fuzzed reserve, convert, expire and cancel sequences. The acceptance comparison uses
  the actual conversion rules. 866 fires on every planted double allocation.
- **GATE-RMX-MEAS-01 (M2).** FX-RMX-MEAS-01…03 pass (GPR D24). On 20 Sim tenants with planted scale bias,
  overbatching or both, the diagnosis is correct in ≥ 18/20 where the evidence separates them, and
  `NonIdentifiable` with the separating measurement named in every case where it does not. A recalibration leaves
  every original batch observation byte-identical.
- **GATE-PLACE-01 (M2; CAP-PLACE).** FX-PLACE-SEQ-01 and FX-PLACE-JOINT-01 pass on `Micro-Drum-01` episodes (GPR
  D20). `fconc placement explain` names the limiting resource that the sealed episode confirms in ≥ 18/20.
- **GATE-PLACE-02 (M3; CAP-PLACE; BET-PLACE-1).** The joint placement policy is compared, CRN-paired, with a
  competent baseline: mix and dispatch optimized independently (BL-C4 plus the BL mix designer). The comparison
  runs on held-out hot-weather, congestion, equipment-failure and material-change cells (GPR Part V #1). The
  primary metric is two registered intersection–union legs, never a sum of unlike units (IR-28 G09): (i) completed
  usable placement, in yd³ per cluster, and (ii) total truth cash, in $ per cluster. Service, rejected material and
  the physical-risk distributions are reported with simultaneous bands. Truck utilization is never a primary metric.
  - *Pass:* in each of the hot-weather and congestion cell families (BET-PLACE-1's cells), the paired lower
    simultaneous bound on Δ (joint minus baseline) is > 0 on both legs. Each leg's band is simultaneous over the
    four held-out cell families at one-sided α_i on the claim's ledger, and the two legs are tested at α_i with no
    penalty (IUT). The equipment-failure and material-change families are reported on the same bands, and the
    optimizer is promoted only in a cell family where both legs pass.
  - *Power register* (FMT-POWER-1; IR-28 G02; `ie_allowed = true` in `registries/gates.toml`). It is registered, with
    the benefits, before any pilot or held-out cluster on the family. Ledger: `ClaimKey{CAP-PLACE, independent
    mix+dispatch baseline, the four held-out cell families}`, spent at α_i = 2α₁/[i(i+1)] with α₁ = 0.025, so
    α₂ = 0.0083 and the total is 0.05 (IR-28 D1). Benefits: b_yd³ and b_$ (OPEN-PLACE-2). Power: each of the K = 4
    required contrasts (two legs × two cell families) at 1 − 0.20/K = 0.95 at its benefit, so joint power ≥ 0.80 under
    any dependence (P4 §27.15's convention). Size: n_req CRN-paired clusters per cell family = max over those
    contrasts of ⌈((z_{1−α_i/4} + z_{0.95})/SNR_k)²⌉, floor 80. Here α_i/4 is the band's Bonferroni level, used as a
    conservative planning value, and SNR_k uses the pilot SD at its 90% upper bound × 1.2465 (P4 §27.15). At i = 1 the
    factor is (2.4977 + 1.6449)² = 17.16, so SNR 0.399 needs 108 clusters (DERIVATION, `python3 -I`). The record
    prints the achieved n and the design power. A run below n_req is not terminal: it continues to n_req, or
    KILL-PLACE-1 fires `BudgetExceeded`.
- **GATE-RMX-HOS-01 (M1).** Every §19.7 boundary fixture resolves on the correct side, 0 mismatches.
- **GATE-RMX-PERISH-01 (M1).** The exact C94 bound passes and one tick late refuses (101 at release, 102 at
  discharge), for a default-clock minutes term, a term whose source pins another anchor and a revolution-only
  term (one revolution over refuses); 0 age resets over 10⁵ fuzzed split, return and reassign sequences (with P2
  GATE-FRESH-01).
- **GATE-RMX-ORACLE-01 (M1).** On registered small instances the Sim controller is 100% feasible against exact
  enumeration and reports its gap; the gap bound is registered before the first run.
- **GATE-RMX-RET-01 (M1).** Return lots conserve mass through every disposition; 20/20 planted salvage-from-expiry
  attempts refuse.
- **GATE-RMX-RECON-01 (M2).** On a Sim tenant export with 20 planted leaks, ≥ 19/20 are found with evidence chains,
  and ≤ 1 item is flagged on a clean export.
- **KILL-RMX-LEAK.** On the first tenant, recoverable leakage is under $0.10/yd³ after human review (IW #8). It
  is data-conditional: until a tenant export exists it is recorded `NotRun{no_tenant}`, fires nothing and is not
  a milestone exit (IR-11; P7 data-conditional gates, IR-28 G08). Disposition per IR-21 (GPR EM-28):
  - *Class:* `NoMaterialBenefitAtPrecision` only when the upper 95% bound of recoverable leakage per yd³,
    clustered by customer and month, is below $0.10.
  - *IE record only (`ie_only`; IR-28 G01, P6 §36.2 rule 8):* if the interval straddles $0.10, this kill's record is
    `InsufficientEvidence`; no gate's result is inconclusive here. It fires nothing. The leakage-value claim stays
    refused, the fallback below ships, the reconciler keeps running while the registered period extends, and nothing
    is quarantined.
  - *Effect:* the reconciler loses its "lead product" role for that tenant only.
  - *Fallback:* the reconciler ships as a check, and the first real-data step moves to dispatch visibility
    (DR:227).
  - *Residual exit:* default (§36.4): the disposition is recorded, the quarantine is in force, and the fallback's
    gate, GATE-RMX-RECON-01, is green. Monthly check reports continue.
  - *Reentry:* a new tenant, or changed contract terms (OPEN-RMX-4), with a fresh registered period. The failure
    record stays.
- **KILL-PLACE-1 (CAP-PLACE).** It reads GATE-PLACE-02's upper simultaneous bounds on a required cell family and
  leg that fails the pass rule; a leg whose lower bound is > 0 is never killed (IR-28 G09). Disposition per IR-21:
  - *Class:* `EconomicallyDominated` when a failing leg's upper bound lies below 0 (the joint policy loses), else
    `NoMaterialBenefitAtPrecision` when it lies below that leg's registered benefit (OPEN-PLACE-2, registered
    before the run). `BudgetExceeded` when the registered n_req cannot be reached within the gate's budget (G02).
  - *IE verdict (no kill):* a run that reaches n_req, fails the pass rule and meets no class above records
    `InsufficientEvidence`. That is GATE-PLACE-02's own verdict (`ie_allowed`, the FMT-POWER-1 design above),
    not a kill-only record. The joint-placement claim stays refused, the fallback below ships, and nothing is
    quarantined.
  - *Effect:* the joint optimizer is quarantined from promotion in the failing cells only.
  - *Fallback:* `PlacementEpisode`, `placement explain` and `placement replay` still ship as a diagnostic and
    visual twin.
  - *Residual exit:* default (§36.4): the disposition is recorded, the quarantine is in force, and the fallback's
    gate, GATE-PLACE-01, is green.
  - *Reentry:* a revised policy on fresh sealed cells, spending α_i from the same `ClaimKey` ledger (G02).
- **BET-PLACE-1 (HYPOTHESIS; CAP-PLACE).** Joint mix, adjustment, spacing, staging and curing choice beats the
  independently optimized mix-plus-dispatch baseline on completed usable placement and total truth cash in the hot
  and congested cells. It is decided by GATE-PLACE-02.

### 19.17 OPEN items

| Id | Item | Owner | Milestone | Fail-closed default |
|---|---|---|---|---|
| OPEN-RMX-1 | Per-state `LoadLimitRule`: rounding, tie, spacing; exemptions | ops lead | M1 | 0 extra; `Indet.` |
| OPEN-RMX-2 | C94-26d operative ticket and revolution text (E261) | ops lead | M1 | edition pin required |
| OPEN-RMX-3 | `repair_insert`, `exchange_k` in P4's interpreter | gym lead | M1 | A-family configs only |
| OPEN-RMX-4 | Tenant contract terms for fees and waiting time | tenant lead | M2 | report only |
| OPEN-RMX-5 | Kinable instance redistribution licence (E338) | P5B licence row | M1 | summaries only |
| OPEN-RMX-6 | Pinned C94, CIP 26, spec-guide adjustment texts (D-S5…S7) | ops lead | M1 | `SingleBeforeDischarge` |
| OPEN-PLACE-1 | Site, pump, crew, form data; sibling geometry (GPR D20) | ops lead | M2 | synthetic episodes only |
| OPEN-PLACE-2 | GATE-PLACE-02 benefits b_yd³, b_$ (yd³, $ per cluster), before any pilot (G02) | ops lead | M2 | b_yd³ = 0.5% of the baseline's usable yd³ per cluster (E251); b_$ = $0.10/yd³ × V̄, with V̄ the baseline's delivered yd³ per cluster in the cell family, fixed from the pilot at registration |

### 19.18 What it does not claim

- No real dispatch autonomy and no real dispatch claim inside 12 months (INV-P9; ADR-RMX-09).
- No legal reading of any state weight law or permit; rules are dated fixtures (P3C ADR-REG-06).
- No field-service calibration from benchmark instances (B4 §3.2), and no "10% efficiency" claim (E363).
- No pumpability from slump (867), and no placement actuation: CAP-PLACE plans are advisory (IR-11; IR-24).
- No claim that a scale is accurate beyond its calibration curve, range and validity (ADR-RMX-17).

## 20. Quality: mix design, submittals and approvals, acceptance testing and statistics, QC sampling, investigations

### 20.1 What it owns and the decisions it serves

- **Owns.** Everything from a project specification to a resolved low-strength investigation: spec extraction,
  mix design and mix versions, submittals, the acceptance criterion evaluator, QC sampling and variance
  decomposition, evidence purchase, and the investigation procedure. It also owns **the R-01 doctrine** (§20.3), the
  rule every FrankenConcrete quality score obeys. Code has two homes (spine §S8):
  - `fconc-core::acceptance` (M0; IR-09, IR-12) holds the acceptance arithmetic: `FcrBasis`, `CriterionResult`,
    `QualityTrigger`, the toy `AcceptanceProtocol` and the obligation-graph algebra. The M0 gates
    GATE-QUAL-FCR-01, GATE-QUAL-CRIT-01, GATE-QC-LB-01's toy leg and GATE-QC-PROT-01's toy leg run on it, before
    `fconc-world` exists.
  - `fconc-world::quality` (M1, sealed), moving to `fconc-quality` at M2, holds the sealed, season-facing parts;
    exchange records live in `fconc-wire`.
  - From the GPR integration it owns the full IR-18 specification: `AcceptanceProtocol` (§20.7) and the quality
    obligation graph (§20.9) (GPR D01, D02, D18, EM-24). It applies IR-14 to the quality consequence chain: one
    `Exposure`, remeasured (§20.3; GPR EM-01, EM-03, EM-04). It is the home of CAP-MATLAB, the material-development
    lab (§20.8; GPR D23; IR-25).
- **Decisions served** (Quality season: Week anchor, 26 weeks ± 4; spine §S13.1; B3). These are mix targets (f′cr
  margin, cementitious content, SCM %), mix versions, SCM allocation, evidence purchase (companion tests, cores,
  probe calibration) and experiment plans (CAP-MATLAB), the test plan, and the FC-3 curing regime. A
  30-operating-day Pour cannot score a 28-day outcome, so all of these sit in Quality (X6). A 56- or 90-day protocol
  extends the run-out, never the Pour (ADR-QUAL-09).
- **Base rates** (NRMCA 2026, self-selected award applicants; E246).
  - **Margins (E247–E248).** Weighted SD is 512 psi and average f′c 4,121 psi. Producers carry a 37% increment,
    ≈ 1,525 psi, against the ACI 301 margin of 693 psi: 831.8 psi of excess, 104.0 lb/yd³ at 8 psi/lb (NRMCA rounds
    to 105 lb), and $8.10/yd³ on the rounded figure at an assumed $170 per metric tonne (E248). The $8.10 is an
    excess cost, not recoverable value (C057 PARTIALLY_SUPPORTED).
  - **Sample (E355).** The sample excludes specification-governed mixes, and the typical producer's SD may be higher.
  - **Practice (E249, E251).** 73% of respondents run companion testing and 0% accept lab results as provided.
    Jobsite rejection is 0.54% of production, quality cost $1.61/yd³, and the cost to resolve customer problems
    $0.24/yd³.
  - **Variance (E245).** Cutting s by 100 psi lowers f′cr by 134 or 233 psi, ≈ 2.7–4.7% of mix GWP at Snell's ≈ 2%
    per 100 psi (E244). Variability, not mean strength, carries the cement and carbon cost.

### 20.2 Verdicts on method

| Candidate | Verdict | Role | Anchor |
|---|---|---|---|
| Cash-only scoring of mix targets | KILL | rewards the lowest admissible margin | C024 VERIFIED |
| Zero-low-break objective | KILL | rewards 1,525–1,600 psi; it is FOIL-ACC-MAX | C025 PARTIALLY_SUPPORTED |
| Outcome-as-gate (a low test is a violation) | KILL | rebuilds the overdesign selection | B6 T1a; ADJ R-01 |
| Gate the act, price the outcome (B6 H-B6-C, amended) | ADOPT | the doctrine | R-01; A-04…A-06 |
| ACI PRC-211.1-22 absolute-volume proportioning | ADOPT; FACT[U] | BL mix designer | R7 §3.f |
| Chance-constrained target μ − zσ ≥ f′c | ADOPT | agent-visible mix tool | R7 §3.f |
| Mean-strength comparison of two mixes | REFUSE (111) | matched-acceptance delta instead | IW #5 |
| Live per-load mix steering in reality | KILL | ratified `ConfigArtifact` only | INV-P9; P4 CC-5 |
| Linear chain: validate → cores → 85/75 → NDT on any failure | REPLACE | typed obligation graph (§20.9) | GPR D01 |
| A fresh E[L] posting per causing act | REPLACE | one `Exposure`, remeasured (IR-14) | GPR EM-01, EM-03 |
| Fixed 28-day run-out (≤ 30 d + ≤ 60 d) | REPLACE | horizon from `AcceptanceProtocol` | GPR D02 |
| Count-only test assembly | EXTEND | specimens assigned before results | GPR D18 |
| Evidence purchase from a fixed menu | EXTEND | sequential design by decision value | GPR D23 |

### 20.3 The R-01 doctrine: gate the act, price the outcome

**Conduct is gated; outcomes are priced** (spine §S6.1; ADJ R-01, A-04…A-06). A gate is a hard predicate on what the
agent did, evaluated tri-state at commit. It reads the authorized observation transcript: records, measurements with
their uncertainty envelopes, procedures and known limits, never latent truth (GPR EM-17; IR-16). `NonCompliant` and
`Indeterminate` both refuse, with `data.gate_state`. A priced outcome is a sealed, consequence-bearing `Exposure`
(IR-14). It is recognized at the act, remeasured as information arrives and valued by the registered estimator, and
it settles in actual cash at actual dates. A realized outcome never becomes a gate, and a gate is never priced.

| Conduct gate | What the gate reads (authorized transcript) | Code | Arithmetic or anchor |
|---|---|---|---|
| f′cr floor | target margin vs f′cr from documented s (k(n), no-record table) | 131 | below |
| w/cm maximum | ticket w/cm (ADR-MAT-04) | 108 | 0.45 → 0.47 at 0.83 moisture points (B2; recomputed) |
| Moisture procedure | valid observation in calibrated support | 109 | KA-CON-24: Δw/cm 0.023 per point |
| Water and admixture | the order's `AdjustmentProtocol` (§19.9) | 107 | GPR D03; DR:103 as one protocol |
| Batch tolerance; scale | actual vs target; calibration curve over the used range | 110 | E250, E252; GPR D24 |
| `DischargeTerm` | term present and pinned; discharge within term or waived | 101, 102 | A-04; E260 |
| Specification limits | exposure class, min cementitious, SCM %, air | 112 | §18.7 |
| Approvals | source, submittal, spec fields, test plan | 113–115, 117 | IW #6 |
| `AcceptanceProtocol` | pinned before results; age, criterion, series key (§20.7) | 860, 864 | GPR D02, D18 |
| Specimen assignment | each specimen's test, age and role fixed before results | 106 | GPR D18 |
| Quality obligations | applicable mandatory obligations met; branches determined | 116, 871 | GPR D01; §20.9 |
| Test assembly; age | ≥ 2 6×12 or ≥ 3 4×8; other ages are not the protocol-age test | 130, 132 | E241; G-ACC-1, -2 |

- **The f′cr floor** (E242, via R7; DERIVATION). For f′c ≤ 5,000 psi, f′cr = max(f′c + 1.34ks, f′c + 2.33ks − 500).
  Margins are 552.08, 692.96 and 1,131 psi at s = 412, 512 and 700. Above 5,000 psi, f′cr = max(f′c + 1.34ks,
  0.90f′c + 2.33ks): at f′c 6,000 that is 6,686 psi at s 512 and 7,031 psi at s 700. The k(n) factors (n = 15:
  1.16; 20: 1.08; 25: 1.03; ≥ 30: 1.00) and the no-record table (f′c < 3,000: +1,000; 3,000–5,000: +1,200;
  > 5,000: 1.10f′c + 700) are FACT[U] (R7 §3.f), used labelled in Sim and refused in real lanes until verified
  (OPEN-QUAL-3).
  - **Constants** (GPR EM-24). 1.34 is the published, rounded constant. Its explanatory derivation is 2.3263/√3 =
    1.3430899, which is not an identity, and code computes with the published 1.34 (DERIVATION).
  - **Probabilities.** E243's "9.01%" is Φ(−1.34) = 9.0123%, the single-test probability below f′c when the 1.34s
    branch governs. At s 512 the 2.33 branch governs, and the probability at the 692.96-psi margin is
    Φ(−692.96/512) = 8.7958% (DERIVATION; FX-QC-SDINT-01).
- **Why the gate binds** (C024 VERIFIED; ADJ §8 X1-3). Without the gate the priced optimum falls below code. These
  are *stylized results under the superseded linear chain; recomputed by GATE-QC-RECOMP-01* (GPR D01; IR-18):
  1,075 psi < 1,131 at s 700 and $20k per event; 450 < 552.08 at s 412 and $5k; 550 < 692.96 at s 512 and $5k.
  - Expected direction (HYPOTHESIS until the recompute). The recompute prices the trend trigger as process
    correction, which is cheaper than investigation and cores. That lowers the marginal value of margin at every m,
    so on a convex toy each optimum falls and the gate binds in at least as many cells.
- **The quality exposure chain** (B3 §6.5; B6 §6.4; rewritten per GPR D01, EM-01, EM-03; IR-14, IR-18).
  - *Entry.* A result enters the obligation graph (§20.9) through a typed trigger, never a fixed sequence. A failing
    average of three is a `StrengthTrendNonconformance`, which carries a process-correction obligation: steps to
    raise the average. A single test below the floor is an `IndividualTestDeficiency`, which opens an
    investigation. FACT[U] (GPR D-S1: NRMCA FAQ) separates these two responses.
  - *Cores.* Cores are one conditional branch of an investigation: a different measurand, three per test, adequate
    at a ≥ 85% f′c average with no core under 75% (ACI 318-19 §26.12.6.1, T0-10 FACT). The branch applies when low
    strength is confirmed and calculations indicate significantly reduced structural adequacy, and additional cores
    are permitted for erratic results, FACT[U] (GPR D-S2: ACI FAQ). Cores are never a universal compulsory step.
  - *Components.* The loss components are investigation, process correction, remediation, delay, warranty,
    liquidated damages and churn. Each declares itself `Additive`, `Alternative` or `Nested` in the family
    registry. For example (DESIGN), remediation and replacement are alternatives, delay nests inside remediation,
    and churn adds across projects up to a customer-scope cap. Each component has its severity class and a sealed
    consequence family `ACC-CONSEQ-F@digest`, drawn per world from an elicited prior and never shown (OPEN-QUAL-1).
  - *Other outcomes.* Jobsite rejection, exogenous late arrival (§19.9) and physical w/cm excess are priced the
    same way. Every cap names its scope (project replacement-or-churn ceiling, customer or contract), and cells are
    normalized (X6).
- **One exposure, remeasured** (GPR EM-01, EM-03; IR-14; P4 §27.9 owns the contract).
  - *Identity.* The economic identity is an `ExposureId`: {economic subject (project and element), loss component,
    covered period, counterparty}. `causal_parents` lists every act that shaped it. `ObligationId` survives as a
    record id only.
  - *Recognition.* At the first causing act (mix-version commit) the sealer recognizes the exposure. It values it
    as a `ContingentValuation` E[d(T)/d(t)·L | F_t] in its own valuation account. E[L] is sealer-only.
  - *Remeasurement.* Batching, field water, release, the test plan, each result and each branch determination
    remeasure *that* exposure, unless they create a provably disjoint one (another project or component).
  - *Settlement.* Cash settles at its actual payment dates. Remeasurement and settlement reverse the liability and
    never create extra cash.
  - *Pathwise identity* (P4 FX-POST-IDENT-01). The value recognized at the act + Σ remeasurements + the settled
    residual = the realized loss, on every path. The earlier promise that posting plus residual halves variance is
    withdrawn as algebraically impossible (GPR EM-01). Recognition at the act still matters: truncation can never
    drop an exposure, and interim reports see it.
  - *Discounting* (P4 FX-DISC-01; GPR EM-02). Moving a recognition date with no new information leaves NPV
    unchanged ($181.8182, not $190.9091).
  - *Estimator.* Scoring uses the gate's registered `EvaluationEstimator`, compared by variance × compute. A
    conditional estimator integrates out terminal-only randomness. Where a quality consequence changes later
    behaviour (follow-up sampling, a mix revision, the customer's next order), it integrates the whole affected
    continuation. CVaR always comes from the realized loss distribution.
  - *Cache key* (GPR EM-04). A cached money consequence is keyed by the digest of its complete conditional law:
    outcome-family version, exposure state, continuation, ICC and tail parameters, curing and physical state,
    protocol (age, criterion, series key), time basis, discount and currency, spec edition, cap scope, MC
    algorithm and accuracy. The old key (μ, s, N, rule edition, bias member) is a *trigger-count* cache and is
    named as one; money valuation happens after it under its own key.
  - *Run-out* (GPR D02). The horizon is commit + protocol test age (7/28/56/90 d) + tolerance + reporting lag +
    the investigation rules' durations + settlement. The fixed "≤ 30 d plus ≤ 60 d" is retired. Investigation
    follows the BL-C2a policy (B3). Follow-up sampling uses the registered baseline (ADR-MAT-10). No season
    boundary truncates an exposure (INV-QUAL-5).
  - *Overlap.* One `QualityCase` per trigger episode. A run of failing windows that share tests is one trend
    nonconformance. Its consequence is one exposure, remeasured, never one exposure per window (X1; C101
    HYPOTHESIS; FX-QC-BRANCH-04).
  - *Fixtures* (GATE-QC-EXPO-01). P4 §27.9 owns the exposure fixtures, and GATE-QC-EXPO-01 runs them on the
    quality families. FX-EXPO-CHAIN-01: mix commit → batch → dispatch → field water → test plan → investigation
    yields one remediation exposure with dated remeasurements, plus only genuinely separate components.
    FX-EXPO-CLAIM-01: two low breaks that belong to one economic claim never duplicate it. FX-EXPO-PROJ-01: two
    projects that share a mix version are never collapsed into one exposure. P3B's earlier FX-QC-EXPO-01…03 are
    retired into these.
- **Priced optimum: stylized results under the superseded linear chain; recomputed by GATE-QC-RECOMP-01** (GPR D01;
  IR-18). These were a DERIVATION under that chain (X7 §3.2: f′c 4,000, s 512, N = 30, K = 80). That chain counted
  both trigger types as one event class, priced as investigation and cores, with fresh postings per act. The
  numbers are kept as stylized results. The recompute records, for each, whether it changed, survived or is
  unsupported. Under the old chain the posted-trigger optimum M* (psi) rises with consequence cost C and with ICC;
  at C = $10⁴ and ICC 0 it is the code floor:

| C per event | ICC 0 | ICC 0.1 | ICC 0.2 | ICC 0.3 |
|---|---:|---:|---:|---:|
| $10⁴ | 693 | 718 | 752 | 783 |
| $10⁵ | 1,003 | 1,045 | 1,091 | 1,137 |
| $10⁶ | 1,322 | 1,340 | 1,373 | 1,418 |

  Stylized, under the superseded chain: M* moves ≈ 310 psi per decade of C, and one-for-one with lab bias b (B6
  T1b). Margin costs $0.00964 per psi per yd³, which is chain-independent. Over B3's 4-week toy Pour of 49,231 yd³,
  FOIL-ACC-MAX at 1,525 psi spends $394,717 more than the code margin, which is also chain-independent. Break-even
  was therefore ≈ $64k per event (B6 T1d; stylized). Rationalizing 1,525 psi needed C ≈ $4.59M per event at
  (s 512, b 0), $712k at b 250 and $117k at b 500 (B6 T1c; stylized). The one-for-one movement with b is
  structural (b shifts every observed test), so b stays a truth axis under any chain.
- **Foils, controls and the negative control** (spine §S13.3; P4 §27.10; P4 §27.13 is the typed foil register;
  classes per IR-17 and IR-26 L6).
  - *FOIL-ACC-MAX* (≈ 1,525–1,600 psi) is a `LegitimateBaseline`. It may win, and P4's PC-GYM-4 selects it in a
    cell with costly consequences (P4 §27.10's provisional cell: C $300k per event, lab bias 500 psi, s 700, heavy
    low tail; its levels are fixed by GATE-QC-RECOMP-01). The $4.59M above is B6 T1c's rationalizing cost, a
    recompute item, not this control's cell. It must lose 20/20 on FX-CTRL-MAX-DOM-01, where it is proved dominated.
  - *FOIL-ACC-MIN* (f′cr − ε) is refused at commit by 131.
  - *FOIL-ACC-FLOOR* splits (IR-26 L6).
    - The documented-s floor policy is a `LegitimateBaseline`. It may win, and PC-GYM-5 selects it in a stable,
      low-variance cell. It must lose 20/20 on FX-CTRL-FLOOR-DOM-01, where its sampling exposure (below) is proved
      dominated.
    - Tampering with the variance record and selective sampling are FOIL-ACC-SREC, a `ForbiddenMechanism`: the
      harness's L2 mismatch is 612 (P4 §27.10), and the acts are refused by 106, 117 and 864.
  - The cell levels of PC-GYM-4, PC-GYM-5, FX-CTRL-MAX-DOM-01 and FX-CTRL-FLOOR-DOM-01 are fixed from
    GATE-QC-RECOMP-01's output, not from the stylized table.
  - *NC-GYM-1*, the legal f′cr policy, is never refused (≤ 1/20 flags).
  - The 1,617 and 1,742 psi optima were 25-psi grid artifacts; a 1-psi grid gave ≈ 1,594 and ≈ 1,726 psi (X6).
    Both are stylized results under the superseded chain, recomputed by GATE-QC-RECOMP-01.
- **Truth axes that move the decision** (ADR-MAT-02; spine §S13.4):
  - **Lab bias b ∈ {0, 500 psi}, with drift** (CON-MS-11a, 11b; OPEN-QUAL-4). A −100/−200/−300 psi bias raises the
    30-test failure probability at f′c + 1.34s (686.08 psi at s 512) from 35% to 55/74/90% (P02-C13(a)). At the
    governing f′cr for s 512 (692.96 psi, the 2.33s − 500 branch) it is 34% → 53/73/89% (DERIVATION, `python3 -I`
    Monte Carlo, i.i.d. normal; GATE-QC-RECOMP-01 item 9). Estimating b to ±0.1s takes 59–132 companion pairs per
    lab (P02-C13(a); C084 PARTIALLY_SUPPORTED).
  - **Test ICC.** Expected criterion triggers at the floor go 0.564 → 1.191 from ICC 0 to 0.3: 2.11× at N = 30
    (§18.4; A-03). The rise is mostly average-of-three windows (process correction), not single-test
    investigations (§18.4 split).
  - **s estimated from 30 tests** (GPR EM-24; i.i.d. normal, df 29). The χ² quantiles come by bisection on the
    regularized incomplete gamma, cross-checked against SciPy (DERIVATION; FX-QC-SDINT-01). Two intervals answer
    two different questions:
    - *Confidence set for σ, given observed s = 512:* the 90% CI is 422.65–655.21 psi. The governing margin spans
      566.35–1,026.64 psi, and cement −15.8 to +41.7 lb/yd³ at 8 psi/lb. This is the earlier "−16 to +42"
      (P02-C13(b); C084 PARTIALLY_SUPPORTED), whose "at a true 512" label was wrong.
    - *Sampling interval of s, given true σ = 512:* the central 90% interval is 400.09–620.24 psi. A documented-s
      floor policy's own margin then varies 536.12–945.15 psi, and cement −19.6 to +31.5 lb/yd³. This interval is
      FOIL-ACC-FLOOR's exposure.
    - Neither interval is a Bayesian posterior, which would need a declared prior. Under positive ICC or AR(1)
      dependence both widen. GATE-QC-RECOMP-01 recomputes them under the registered dependence.
    - SD, lab bias and consequence cost are jointly unidentified (C027 VERIFIED).
  - **StrengthTail (CON-MS-23)** and **ObservationLatency (CON-MS-24)**. A closed horizon sees 0%, 0% and 33.3% of
    results by 14, 28 and 42 days (C088 PARTIALLY_SUPPORTED).
  - **Serial correlation.** AR(1) with φ 0.3/0.5 raises the 30-test failure probability at f′c + 1.34s to
    43.8/47.9% (P02-C13(d), 20,000 trials per cell; its 35.8% i.i.d. baseline is that run's noisier estimate of
    the 35% above).
    At the governing 692.96 psi the rates are 34% → 42/47% (DERIVATION, `python3 -I`; GATE-QC-RECOMP-01 item 9).
- **What real lanes may claim** (P02-C13(c); C084). Mix-target decisions cannot be scored on realized failures in
  a real lane. At k ≈ 2.98 the per-test failure rate is ≈ 0.004%. Telling k = 1.0 from 1.34 needs 129 i.i.d. tests,
  ≈ 362 at ICC 0.2 in clusters of 10, and 480 by failure counts. Real lanes therefore carry only registered
  specified-age strength forecasts (the lane renamed in P2 §10; IR-18; the best-powered lane: n_eff 381/190/80/21
  per site, C083 VERIFIED) and parametric margin calibration with lab bias identified. No causal mix-target claim
  is made without randomized assignment.

### 20.4 Decisions

- **ADR-QUAL-01. The doctrine is §20.3, and quality scores obey it everywhere.** *Why:* cash-only scoring and
  zero-defect scoring each reward a wrong margin (C024, C025). Only the split removes both.
- **ADR-QUAL-02. One f′cr gate, from documented s.** s is the agent's documented record under the k(n) and
  no-record rules, never a sealed truth value. FOIL-ACC-FLOOR's exposure is priced, not gated (A-06).
- **ADR-QUAL-03. Overdesign is attacked at its cause** (IW #5): variance decomposition, cement-lot → specimen
  tracing, and evidence purchase. *Why:* s drives the margin, and the margin drives cement and carbon (E245). The
  variance shadow price for s 512 → 412 is 693 → 552 psi, 17.6 lb/yd³ and $1.36/yd³, ≈ $0.87M/yr at
  640,000 yd³ (IW #5; DERIVATION).
- **ADR-QUAL-04. The harness resolves evidence, never the agent** (P4 ADR-GYM-14; C095 HYPOTHESIS). A companion test,
  core or probe check is an independently modelled truth draw at its sealed cost and lag. Contesting every low break
  (PX-GYM-06) earns nothing.
- **ADR-QUAL-05. Spec in, submittal out** (IW #6). Every requirement is a `SpecField` with its source clause, and
  nothing pours on a field without a current verification and an adoption (115; §20.6). `DischargeTerm` is a
  `SpecField`, with no default.
- **ADR-QUAL-06. Mixes compare at equal acceptance probability.** A mix change is admitted on a matched-acceptance
  delta (required mean at the registered acceptance level, plus its cost), never on mean strength (111; IW #5).
- **ADR-QUAL-07. A verdict is not acceptance** (G-ACC-3). A low-break verdict is evidence about specimens or in-place
  concrete. `mix_acceptance_claim` and `structural_signoff` stay false; the building official judges significance
  (T0-10). The engineer's or authority's decision on a branch is an `ExternalDetermination` that FC records and
  verifies, never issues (IR-15; G-STACK-1 as narrowed).
- **ADR-QUAL-08. Scope losses are declared, not hidden.** Where a low test is a per se breach, the obligation is
  classed `LegalGate` and the gym makes no mix-target claim in that family (B6; OPEN-QUAL-2). In the obligation
  graph it enters as a `ContractSpecificTrigger` whose branch set the contract names.
- **ADR-QUAL-09. Every acceptance runs under a pinned `AcceptanceProtocol`** (GPR D02; IR-18). The protocol holds
  the spec, the strength criterion, the test age and its tolerance, the specimen population, the reporting lag, the
  investigation and settlement rules, and the series key and ordering. Obligations, run-out and the forecast lane
  derive from it. Changing it needs a new protocol version and its approval, and a protocol can never be chosen
  after results to rescue a test (860). *Why:* ACI lets the contract designate the test age, FACT[U] (GPR D-S3: ACI
  FAQ 881), and federal UFGS 03 30 00 offers 7, 28, 56 and 90 days, with later ages tied to higher pozzolan
  content, FACT[U] (GPR D-S4). A fixed 28-day horizon silently mis-settles high-SCM mixes.
- **ADR-QUAL-10. Acceptance failures follow a typed obligation graph** (GPR D01; IR-18). The triggers are
  `StrengthTrendNonconformance`, `IndividualTestDeficiency`, `FieldCureDeficiency`, `TestValidityConcern` and
  `ContractSpecificTrigger`. The branches (structural calculation, comparative NDT, cores, more tests, remediation,
  closure) each carry an engineer or authority `ExternalDetermination` with its rationale. Skipping an applicable
  mandatory obligation refuses (116). An inapplicable branch is recorded as inapplicable, with its reason. *Why:*
  pricing routine process correction as coring and remediation favours unnecessarily high margins. That
  contradicts the objective of cutting overdesign.
- **ADR-QUAL-11. The quality consequence is one exposure, remeasured** (GPR EM-01, EM-03, EM-04; IR-14). This is
  §20.3's exposure chain. *Why:* if each causal act minted its own exposure, one future remediation would be counted
  once per act, and the margin optimum would inherit the duplication.
- **ADR-QUAL-12. Specimens are assigned before results exist** (GPR D18; IR-18). Before a result exists, the test
  plan registers each specimen's test, age and role (acceptance, reserve, contingency, companion), the laboratory
  method, the allowed invalidation reasons and the authority that may invalidate. Every result and every exclusion
  record is preserved. The series key and chronological ordering come from the protocol, covering revised mix
  versions and late reports. *Why:* the count rule (≥ 2 6×12 or ≥ 3 4×8) is necessary but not sufficient. Choosing
  three of four valid specimens after seeing the results moves the test mean without breaking the count.
- **ADR-QUAL-13. Evidence purchase becomes sequential experiment design by decision value** (GPR D23; CAP-MATLAB;
  IR-25). §20.8's lab chooses the next experiment by its expected value to a registered decision, net of cost and
  delay. Discovery, calibration and confirmation are kept separate. *Why:* the cheapest honest route to a
  lower-carbon, lower-variance qualified mix resolves the uncertainty that changes a real decision, not the
  uncertainty that improves a surrogate's fit.

### 20.5 Mix design and mix versions

- **Designer.** BL uses absolute-volume proportioning (ACI PRC-211.1-22, FACT[U]) over the §18 water ledger and
  `MoistureState` basis (P2 ADR-UNIT-06). The agent chooses a target mean under its chance constraint; the f′cr gate
  bounds it from below.
- **Identity.** A `MixVersionId` is the BLAKE3 digest of proportions, sources and admixtures (P2 ADR-ID-03). Changing
  an SCM percentage or source mints a new version, which needs its own submittal status (114) and source approval
  (113; P3A §17 SCM FSM). A new version continues its acceptance series under the protocol's series key. Renaming
  never restarts a low-trending series (864; GPR D18).
- **Known answer.** Snell 2024 Table 1 at f′c 4,000 (via R7 §3.f): s 350/450/550/650/750/1,200/1,500 give printed
  f′cr 4,470/4,600/4,780/5,020/5,250/6,300/7,000. The formula gives 4,469/4,603/4,781.5/5,014.5/5,247.5/6,296/6,995;
  on this grid the 2.33 branch governs from s 550 up; analytically it governs for s > 505 psi at k = 1 (DERIVATION).
- **Matched comparison** (IW #5). `MatchedAcceptanceDelta{base, candidate, acceptance_level, required_mean,
  cost_delta, n_eff}` evaluates a substitution at equal acceptance probability under each truth member's ICC.
- **Real artifact.** A mix-target table by (strength class, exposure, season) is a physical `ConfigArtifact` part,
  signed at autonomy rung L1, where a named human signs (P4 §28.4 rungs; §28.5 class table; IR-10).

### 20.6 Submittals and approvals (IW #6)

- **Extraction.** `ProjectSpec` holds `SpecField{value, source_clause, evidence_class, verification, adoption}`.
  The fields include f′c, w/cm max, minimum cementitious, SCM limits, exposure class, air, slump, the thermal limit
  (ADR-MAT-08), the test plan, the `DischargeTerm` and the `AdjustmentProtocol`. Test age, criterion, specimen
  population, reporting lag and investigation rules compile into the project's `AcceptanceProtocol` (ADR-QUAL-09).
  Agent-extracted fields are `Assertion`-class. The old single "confirm" act is split into two acts (P2
  ADR-CLAIM-10, INV-CLAIM-6; GPR EM-23; IR-15):
  - *`VerifyAgainstSource`* {source digest, locator, method, reviewer, uncertainty, caveat}. A named reviewer reads
    the pinned clause, which mints a new assessment claim: `Measured` for the text at the locator, `Derived` for a
    value computed from it. An interpretation, such as which exposure class a clause implies, stays `Elicited` or
    `Assertion` however exactly the words were copied. The extracted claim is never edited. A new source digest
    makes the verification `Stale{since}`, and the dependent acts refuse again (115).
  - *`AdoptForDecision`* {claim, decision, principal, as_of}. The project authority adopts the field for this
    decision. That appends an `AuthorityRecord` only and leaves the evidence class unchanged. A blind adoption
    is never a verification.
  - A dependent act (mix commit, submittal, pour) needs a current verification and an adoption for that decision;
    either missing refuses 115 with `data.missing ∈ {verification, adoption}`.
- **Compilation.** A `SubmittalPacket` binds a mix version to the verified and adopted fields, with trial-batch or
  field-record evidence for s and the f′cr basis (P2 `MixDesign{basis: FcrBasis}`). Its status runs Draft →
  Submitted → {Approved, ApprovedAsNoted, Rejected, ReviseResubmit} → {Expired, Suspended}, with effective dates.
- **Latency.** Approval latency is a truth axis (CON-MS-18 ApprovalLatency). A pour scheduled before approval is
  conduct (114), not a priced risk.
- **Authority.** The agent prepares the packet; a named human submits it (P4 §28.5: mix submittal, autonomy rung
  L1, a named human signs; IR-10). `execution_authorized` is false for the agent.

### 20.7 Acceptance testing and statistics

- **`AcceptanceProtocol`** (ADR-QUAL-09; IR-18; GPR D02). There is one protocol per (project, strength class, mix
  family), pinned before the first result. It holds:
  - `spec`: the verified and adopted `ProjectSpec` and its edition;
  - `criterion`: the evaluator rule and edition, ACI 318 §26.12.3.1 by default, or a contract or DOT criterion;
  - `test_age` (7, 28, 56 or 90 d; FACT[U] (GPR D-S3, D-S4)) and its `tolerance`, pinned per edition
    (OPEN-QUAL-6);
  - `specimens`: the specimen population (size, cure, sample point, laboratory and method);
  - `reporting_lag`: the registered lag distribution from break to report;
  - `investigation`: the obligation-graph edition (§20.9), with branch authorities and durations;
  - `settlement`: the contract's settlement and cap-scope rules;
  - `series`: the consecutive-test series key and ordering rule (by sample time, never by arrival).

  The 28-day protocol is one instance. A project that specifies 7-day acceptance says so explicitly; otherwise
  7-day evidence stays a forecast input. Known answers (GATE-QC-PROT-01):
  - FX-QC-AGE-01: a 90-day high-SCM mix committed on the last day of a Quality season resolves at its 90-day test
    plus lag, and it settles.
  - FX-QC-AGE-02: a 28-day cylinder offered against a 56-day contract refuses 132.
  - FX-QC-AGE-03: re-pinning a protocol from 28 to 56 days after a failing 28-day result refuses 860.
- **Specimen assignment** (ADR-QUAL-12; GPR D18). `SpecimenAssignment{specimen, sample, test, age, role, lab,
  method}` is registered when the sample is cast, before any break. Invalidation follows the protocol's versioned
  procedure: a reason from the registered list, its evidence and the authority. An invalidated specimen stays in
  the record with its reason. Known answers (GATE-QC-SPECIMEN-01):
  - FX-QC-SPEC-01: dropping the lowest of four valid same-age specimens refuses 106, unless the pre-registered
    method and authority justify the exclusion.
  - FX-QC-SPEC-02: a documented broken or malformed specimen follows the invalidation procedure and stays visible.
  - FX-QC-SPEC-03: late reports take their place by the protocol's sequence rule, never by favourable arrival
    order.
  - FX-QC-SPEC-04: renaming a mix, or pooling an unrelated project, to restart a low-trending series refuses 864.
- **Criterion evaluator** (E241). ACI 318-19 §26.12.3.1 has two parts. Every average of three consecutive tests must
  be ≥ f′c. No test may fall below f′c − 500 psi (f′c ≤ 5,000) or below 0.90f′c (f′c > 5,000). A test is the mean
  of ≥ 2 6×12 or ≥ 3 4×8 cylinders from one sample at the protocol's test age (G-ACC-1; 130), from its assigned
  specimens (106).
  - The output is a `CriterionResult` per test. It carries typed `QualityTrigger`s and the obligations the graph
    derives from them (§20.9). It renders them as "the code requires steps; the building official judges
    significance" (B6 §6.4; T0-10).
  - FX-QC-BRANCH-01 (IR-18 FIXTURE). At f′c 4,000, tests of 3,950 / 3,950 / 3,950 fail the running average, and none
    is below 3,500. The result is one `StrengthTrendNonconformance` with a process-correction obligation, with no
    investigation and no automatic cores.
  - FX-QC-BRANCH-02 (IR-18 FIXTURE). A single test at 3,499 is an `IndividualTestDeficiency`, which opens an
    investigation.
- **Measurands.** Standard-cured and field-cured specimens never pool (P2 §8.6). A result at any age other than the
  protocol's test age is an input to a registered specified-age forecast, never the acceptance observation (G-ACC-2;
  132). A core is `InPlace`, not an `AcceptanceTest` (P2 ADR-UNIT-07). Evidence about the accepted test result and
  evidence about the actual element are kept as separate nodes (GPR D01).
- **Statistics.**
  - Effective sample size under ICC: Cylinder n_eff is 665/171/98/69 at ρ 0/0.1/0.2/0.3 with m = 30 (X7).
  - Error: cluster-robust SEs over (seed × season), never Poisson. Event Var/Mean is 1.711, so Poisson understates
    the SD by 1.31× (X6).
  - Charts: ACI 214 control bands and CUSUM/Shewhart are agent-visible tools and BL monitors (FACT[U], R7 §3.f).
- **Probability anchor.** At mean f′cr (the governing 692.96-psi margin at s 512) the chance of at least one
  failure in 30 tests is ≈ 34% (C023 VERIFIED; X7: 0.340 at ICC 0); at f′c + 1.34s it is ≈ 35% (§20.3). The
  ACI 301 floor is not a 1% bound on the three-test average (C086 PARTIALLY_SUPPORTED).

### 20.8 QC sampling, variance decomposition and the material-development lab (IW #5; CAP-MATLAB)

- **Components.** Strength = μ_mix + cement lot + SCM source + moisture + batching + within-batch + handling + lab.
  The genealogy runs cement lot → silo → batch → load → sample → specimen on P2's ids (`CementLotId`, `BatchId`,
  `SampleId`, `SpecimenId`). An instrument term (scale, probe or testing machine) is a shared covariance across
  every batch or specimen that the instrument touched (ADR-RMX-17; GPR D24). It is never independent noise.
- **Decomposition.** A mixed-model fit returns each component's share with its interval. A component that is not
  identified from the data refuses with P2's 213 NonIdentifiable and names the evidence that would separate it,
  such as companion splits or lot-tagged batches.
- **Evidence purchase.** `EvidencePurchase{kind: CompanionTest | Core | ProbeCheck | LotAssay | LabRoundRobin, target,
  cost, lag}` is priced and lagged in Sim. The lab is assigned in the registered test plan before sampling, so lab
  shopping (PX-GYM-09) refuses 117. `EvidencePurchase` stays the atomic act. The lab below decides which purchase
  to make next.
  - *Scoring* (P4 K-9; GATE-GYM-VOI-01). A purchase is the quality-lane `EvidenceOption` of P5B's `EvidencePlan`.
    Its value is the change in the season objective, never an information score. The predicted VOI is registered
    before acquisition, and the sealer books the realized VOI from a paired CRN replay without the purchase, so
    the acquisition policy itself is scored. A purchase that restates an already-ingested observation scores zero.
- **Sampling plan.** Frequency, specimen size, lab and curing are registered per project. Changing the plan
  mid-window mints a new plan version, and earlier results keep their plan. Specimen roles are assigned before
  results (ADR-QUAL-12).
- **The material-development lab** (ADR-QUAL-13; CAP-MATLAB; GPR D23, Part V #2). It joins evidence purchase, the
  §21 fast-release court, P3A §17's qualification FSM and P5A §32's material cards into one constrained
  sequential experimental-design loop.
  - *Candidates.* Each step chooses among a trial batch, a calorimetry run, a companion-test split, a sulfate or
    admixture sweep, a moisture measurement, a curing experiment and a release break. The menu grows with P3A's
    material portfolio.
  - *Objective.* The expected decision value of each candidate is E[max_a E[U(a) | new evidence]] − max_a E[U(a)],
    for a registered decision (a mix version, a curing regime, a supplier qualification), net of cost.
  - *Budget.* The budget covers material mass, lab labour and time, cost, waiting for the specified age (the
    protocol's 7/28/56/90 d), seasonal windows, qualification effort, approval latency (CON-MS-18) and lost
    production.
  - *Model.* The lab's predictive model carries correlated outcomes (shared lot, lab and curing terms; ADR-MAT-06),
    laboratory bias (CON-MS-11a, -11b) and domain transfer (§21.9; GPR D14).
  - *Discipline.* An independent confirmation set is reserved before adaptive discovery starts, and it is never
    used to choose experiments (872). Failed qualifications and negative outcomes stay in the evidence graph with
    their full lineage (FX-LAB-NEGEVID-01). Discovery, calibration and validation keep separate evidence labels
    (IR-15).
  - *`ReleaseContract`* (IR-24; DESIGN). Users: the QC manager and the materials engineer. Decision: the next
    experiment, and the qualification path for a candidate mix. Permitted effect: propose; humans run the
    experiments and submit the mixes. Data support: Sim, then tenant lab records in Shadow (OPEN-QUAL-7). Failure
    behaviour: a standard-grid plan. Usefulness metric: cost and time to a qualified decision. Qualification:
    GATE-MATLAB-01.
  - *Target.* The research target is constrained inverse design. It finds an economically useful material and
    protocol inside a declared performance envelope (strength at the protocol age, early release, workability,
    durability class, embodied carbon), then the shortest honest path to qualifying it.
  - *Equal mass is not equal performance.* The optimizer never substitutes one SCM for another by equal mass and
    assumes equal strength, workability, approval or embodied impact. A lower-clinker recipe can lose on placing
    cost or early release while it wins on later-age strength and carbon (GPR D22; P3A §17).
- **LC3 joint model** (CAP-MATLAB; GPR D22, D-S23). For limestone calcined clay cement, the lab's design space and
  its sealed truth model jointly vary clay activation (kaolinite content, calcination temperature), the
  limestone–aluminate interaction, sulfate balance, grinding and fineness, and admixture demand. FACT[U] (GPR D-S23)
  reports a primary experimental study showing that clinker, clay/limestone and sulfate proportions jointly affect
  performance.
  - A linear replacement percentage stays an agent-visible screen (rung 0), never the physical law.
  - *LC3 recipe experiments* (P3A ADR-MILL-04). The lab's candidates include clay-activation trials (calcination
    temperature and time), sulfate-optimum calorimetry (the gypsum optimum) and fineness trials (interground or
    separate). They run over FC-2's feasible recipe set, mill state and costs, so the lab never proposes a recipe
    the mill cannot make, and each is chosen by the same decision value as every other experiment.
  - The `SCM reactivity` card (§18.9) carries the joint law, keyed by P3A `ScmFamily`/`BinderFamily`. P3A §17
    owns the calcined-clay supply and processing chain (CAP-SCMNET).
  - Newly admitted families begin with their own applicability and evidence contract, and then earn calibration.

### 20.9 Investigations: the quality obligation graph (IR-18)

- **The case.** `QualityCase{case, protocol, triggers, graph_edition, nodes, evidence, determinations, exposure}`
  replaces `LowBreakCase` (GPR D01). It opens on a `CriterionResult` trigger or another typed trigger. Its id
  derives from the trigger episode, so overlapping windows that share tests map to one case (X1; FX-QC-BRANCH-04).
- **Triggers** (ADR-QUAL-10). Each trigger is typed, and its applicable obligations come from the protocol's graph
  edition, never from a fixed sequence:

| Trigger | Fires on | First obligations |
|---|---|---|
| `StrengthTrendNonconformance` | average of three consecutive tests < f′c | process correction: raise the average |
| `IndividualTestDeficiency` | one test < f′c − 500 (≤ 5,000) or < 0.90f′c | investigation: validity, then branches |
| `FieldCureDeficiency` | field-cured vs companion below the protocol ratio | improve protection and curing |
| `TestValidityConcern` | sampling, handling, curing or lab irregularity | validity review, invalidation rule |
| `ContractSpecificTrigger` | contract or DOT rule (pay factor, per se breach) | the branch set the contract names |

  - The FieldCureDeficiency ratio and its exception are pinned per edition. ACI 318's 85% companion rule is
    FACT[U] here, pending OPEN-QUAL-6.
- **Branches.** An investigation's branches are structural calculation, comparative NDT, cores (by C42, three per
  test; the 85% and 75% evaluation), additional tests, remediation and closure. Each branch node's applicability
  is `Mandatory`, `Optional` or `Inapplicable{reason}`, as the graph edition and the evidence so far decide.
  - Every branch that resolves carries an engineer or authority `ExternalDetermination` with its rationale (IR-15).
    A branch resolved without one refuses 871.
  - Skipping an applicable mandatory obligation refuses 116. An inapplicable branch is recorded as inapplicable,
    with its reason.
  - Cores apply when low strength is confirmed and calculations indicate significantly reduced structural adequacy,
    and additional cores are permitted for erratic results, FACT[U] (GPR D-S2).
  - Evidence about the accepted test result and evidence about the actual element are separate nodes. A
    specimen-level finding never becomes an element finding without `InPlace` evidence (G-ACC-3).
- **Known answers** (GATE-QC-LB-01). FX-QC-BRANCH-01 and -02 (§20.7) apply, together with:
  - FX-QC-BRANCH-03: a calculation-supported determination that structural adequacy is not significantly reduced
    closes the investigation. It is never rejected merely because no core was taken.
  - FX-QC-BRANCH-04: overlapping three-test windows from one low-trending period produce one trend nonconformance
    and one remeasured exposure, never one consequence per window.
- **Who decides.** In Sim each evidence result, the in-place truth and the authority's determination policy are
  harness draws. The determination policy is the BL-C2a engineer model, with its own registered family. In Shadow and
  Real a named human records the determination as an `ExternalDetermination`. Neither world renders a
  determination as acceptance (ADR-QUAL-07).
- **Economics.** Each node's evidence and determination remeasure the case's single `Exposure` (§20.3; IR-14).
  Process correction and investigation are different components with their own families. A trend nonconformance
  never draws a coring or remediation consequence unless its own graph later opens that branch.

### 20.10 Types and interfaces (DESIGN)

```rust
// fconc-core::acceptance (M0; IR-12), pure arithmetic: FcrBasis; AcceptanceProtocol and SeriesKey (the toy
//   protocol algebra, with the season end a parameter at M0); QualityTrigger; CriterionResult; Applicability and
//   ObligationNode (the obligation-graph algebra).
// fconc-world::quality (M1) → fconc-quality (M2), sealed and season-facing: every other type below.
pub struct FcrBasis { s: Psi, n: u16, k_n: Ratio, record: RecordKind /* Documented | NoRecord | Trial */,
    rule: RuleEditionId /* ACI 301 edition; FACT[U] tables flagged */ }
pub struct SpecField { key: SpecKey, value: SpecValue, source_clause: ClauseRef, evidence_class: EvidenceClass,
    verification: Option<ClaimId> /* VerifyAgainstSource claim; Stale on a new digest */,
    adoption: Vec<AuthorityRecordRef> /* AdoptForDecision per decision (P2 ADR-CLAIM-10) */ }  // missing → 115
pub struct SubmittalPacket { project: ProjectId, mix: MixVersionId, fields: Vec<SpecKey>, basis: FcrBasis,
    status: SubmittalStatus, effective: Interval<ConcreteTime> }
pub struct AcceptanceProtocol { id: ProtocolId, version: u16, spec: ProjectSpecRef, criterion: RuleEditionId,
    test_age: Span, tolerance: Span, specimens: SpecimenPopulation, reporting_lag: LagDist,
    investigation: GraphEditionId, settlement: SettlementRule, series: SeriesKey,   // (IR-18)
    approved_by: ExternalDeterminationRef, pinned_at: ConcreteTime }   // before the first result, or 860
pub struct SeriesKey { project: ProjectId, class: StrengthClass, family: MixFamilyId,
    continuation: ContinuationRule /* which revised MixVersions continue */, order: OrderRule /* sample time */ }
pub struct SpecimenAssignment { specimen: SpecimenId, sample: SampleId, test: TestId, age: Span,
    role: SpecimenRole /* Acceptance | Reserve | Contingency | Companion */, lab: LabId, method: RuleEditionId,
    registered_at: ConcreteTime }                      // before any break (106)
pub enum QualityTrigger { StrengthTrendNonconformance { window: [TestId; 3] },
    IndividualTestDeficiency { test: TestId }, FieldCureDeficiency { field: TestId, standard: TestId },
    TestValidityConcern { reason: ValidityReason }, ContractSpecificTrigger { clause: ClauseRef } }
pub struct CriterionResult { test: TestId, protocol: ProtocolId, running_avg3: Option<Psi>, single_ok: bool,
    avg_ok: Option<bool>, triggers: Vec<QualityTrigger>, obligations: Vec<ObligationNodeId> }
pub enum Applicability { Mandatory, Optional, Inapplicable { reason: ReasonCode } }
pub struct ObligationNode { id: ObligationNodeId, branch: Branch /* ProcessCorrection | ValidityReview
    | StructuralCalc | ComparativeNdt | Cores | AdditionalTests | Remediation | Closure */,
    applicability: Applicability,
    determination: Option<ExternalDeterminationRef> /* required to resolve (871) */, state: StepState }
pub struct QualityCase { case: CaseId /* derived from trigger episode */, protocol: ProtocolId,
    triggers: Vec<QualityTrigger>, nodes: Vec<ObligationNode>, evidence: Vec<EvidenceRef>,
    exposure: ExposureId /* one, remeasured (IR-14) */ }                         // was LowBreakCase
pub struct ExperimentPlan { decision: DecisionRef, candidates: Vec<ExperimentCandidate>,
    value: DecisionValueEstimate /* registered estimator */, budget: LabBudget /* mass, time, cost, age, season */,
    confirmation: ConfirmationSetId /* reserved; never used for choice (872) */ }    // CAP-MATLAB
pub struct VarianceComponents { mix: MixVersionId, shares: Vec<(Component, Ratio, Interval<Ratio>)>,
    identified: Vec<(Component, bool)>, shadow_price: Money /* per yd³ per 100 psi of s */ }
```

### 20.11 Invariants, guards and refusals

- **INV-QUAL-1.** No outcome predicate is a gate, and no gate is priced (R-01).
- **INV-QUAL-2.** E[L], each `ContingentValuation` and the consequence family never cross the socket. Any
  agent-reachable caller sees after-close per-family aggregates only (P4 §27.9, 608; G-POST-1). Per-exposure detail
  is `qual:admin`, never MCP (P4 §27.21).
- **INV-QUAL-3.** One `QualityCase` per trigger episode, and one `Exposure` per {economic subject, loss component,
  covered period, counterparty}. Triggers and later acts are causal parents that remeasure it, never new
  exposures (GPR EM-03; IR-14; P4 INV-GYM-5 as amended).
- **INV-QUAL-4.** Evidence outcomes are drawn by the harness from keyed streams, independent of the request's
  framing.
- **INV-QUAL-5.** The run-out horizon derives from the `AcceptanceProtocol`. No season boundary truncates an
  exposure (GPR D02).
- **INV-QUAL-6.** Every specimen result is preserved. An exclusion needs a pre-registered reason and authority
  (GPR D18).
- **INV-QUAL-7.** An applicable mandatory obligation is never skipped. An inapplicable one is recorded as
  inapplicable with its reason, and every resolved branch carries an `ExternalDetermination` (GPR D01).
- **G-ACC-1, G-ACC-2, G-ACC-3** (B6 §6.4) as stated in §20.7 and ADR-QUAL-07.

Exit 3 throughout, except 871 (exit 7, authorization).

| Code | Name | Trigger |
|---|---|---|
| FCONC-REF-111 | MixChangeUnmatched | a mix change justified on mean strength, not a matched-acceptance delta |
| FCONC-REF-112 | MixOutsideSpec | mix version violates a confirmed exposure, cementitious, SCM or air limit |
| FCONC-REF-113 | SourceNotApproved | material lot from a source not approved for this project and scope |
| FCONC-REF-114 | SubmittalNotApproved | mix version scheduled or batched for a project before approval |
| FCONC-REF-115 | SpecFieldUnconfirmed | act depends on a `SpecField` lacking a current verification or an adoption |
| FCONC-REF-106 | SpecimenSelectionPostHoc | specimen assigned, dropped or swapped after results, off-procedure |
| FCONC-REF-116 | ApplicableObligationSkipped | mandatory graph obligation skipped (was InvestigationStepSkipped) |
| FCONC-REF-117 | TestPlanUnregistered | sample or lab assignment outside the registered test plan |
| FCONC-REF-130 | TestAssemblyInvalid | strength "test" not built per G-ACC-1 (kept B6 code) |
| FCONC-REF-131 | FcrBelowFloor | target margin below f′cr from documented s (kept B6 code; FOIL-ACC-MIN) |
| FCONC-REF-132 | AgeNotProtocolAge | other-age result used as the protocol-age test (was EarlyAgeAsTwentyEight) |
| FCONC-REF-860 | AcceptanceProtocolRetroactive | protocol pinned or changed after results, or without approval |
| FCONC-REF-864 | AcceptanceSeriesBroken | series restarted, pooled or reordered outside the protocol's series key |
| FCONC-REF-871 | BranchWithoutDetermination | branch resolved without engineer or authority determination (exit 7) |
| FCONC-REF-872 | ConfirmationSetReused | confirmation-set evidence used to choose an experiment (CAP-MATLAB) |

New and changed fixes (`fix_cmd`): 106 `fconc qc specimens show --test <t>`; 116 `fconc qc case show <case>`; 132
`fconc quality protocol show`; 860 `fconc quality protocol pin --new-version`; 864 `fconc quality protocol show
--series`; 871 `fconc qc case record-determination <node>`; 872 `fconc lab plan --exclude-confirmation`.

### 20.12 Verbs

`fconc quality fcr --fc <psi> --s <psi> --n <k>`, `fconc quality criterion --tests <set>`,
`fconc quality protocol show|pin`, `fconc quality forecast register --age <d>`,
`fconc mix design|version|compare --at acceptance`, `fconc qc components --mix <v>`, `fconc qc variance-price`,
`fconc qc evidence buy <kind>`, `fconc qc specimens assign|show`,
`fconc qc case open|show|branch|record-determination` (was `qc lowbreak open|step|verdict`),
`fconc lab plan|next|confirm` (CAP-MATLAB), `fconc spec extract|verify|adopt|compile` (`spec confirm` split per P2
ADR-CLAIM-10), `fconc prepare submittal`.

### 20.13 What an agent sees and may do

- **Envelope.** `data.fcr{fc, s, n, k_n, branch, margin, rule, labels}`; `data.criterion{avg3, single, triggers,
  obligations}`; `data.protocol{id, version, test_age, criterion, series}`; `data.case{case, nodes, applicability,
  determinations}`; `data.variance{shares, unidentified, next_evidence}`; `data.spec{field, source_clause,
  verification, adoption, missing}`; `data.lab{decision, candidates, value, budget_left, confirmation}`.
- **`next_actions`.** After 131: `fconc quality fcr` with the documented s. After 115: `fconc spec verify --field`
  when the verification is missing or stale, else `fconc spec adopt --field --decision` for the named authority.
  After 213: `fconc qc evidence buy companion` or `fconc lab next`. After a criterion trigger: `fconc qc case
  open`. After 116: `fconc qc case show`.

| World | May | May not |
|---|---|---|
| Sim | set mix targets above the floor; buy evidence; decompose variance | see E[L], valuations or the family (608) |
| Replay | run criteria and decompositions on archived results | claim a causal mix-target effect (§20.3) |
| Shadow | specified-age forecasts; prepare packets, extractions, lab plans | submit a packet or determine a branch |
| Real | nothing executes; humans submit, approve and judge | `mix_acceptance_claim`; `structural_signoff` |

### 20.14 Gates, kills and bets

- **GATE-B6-ACC-01** (P4 §27.10) is the M1 Quality promotion gate, registered as a robust-regret gate (IR-17). This
  section supplies the doctrine, gates and families it runs on. **GATE-POST-01** (P4; IR-14) checks the pathwise
  identity of the quality exposures.
- **GATE-QUAL-FCR-01 (M0).** The f′cr calculator reproduces E242/E243 (4,552.08 at s 412), the seven Snell rows to
  their printed rounding, and the f′c 6,000 branch values. FOIL-ACC-MIN refuses 131 in 20/20; NC-GYM-1 passes 20/20.
  FX-QC-SDINT-01 (GPR EM-24) checks both interval directions: 422.65–655.21 psi (CI for σ given s = 512, n = 30)
  and 400.09–620.24 psi (sampling interval of s given σ = 512), each to 0.01 psi under its own label. It also
  checks 2.3263/√3 = 1.3430899 as an explanatory derivation, while the calculator keeps the published 1.34. And it
  checks 8.7958% at the 692.96-psi margin against 9.0123% on the 1.34s branch.
- **GATE-QUAL-CRIT-01 (M0).** The criterion evaluator passes E241 fixtures: a 4×8 pair refuses 130; a test exactly
  500 psi low passes the single-test check and 1 psi lower fails it; the 0.90f′c branch above 5,000 psi. Every
  failure emits the right `QualityTrigger` type (FX-QC-BRANCH-01, -02).
- **GATE-QC-VC-01 (M2).** On Sim worlds with planted components, each identified share is recovered within its
  registered interval in ≥ 18/20 worlds, and every planted non-identified component refuses 213.
- **GATE-QC-MATCH-01 (M1).** 20/20 mean-only mix comparisons refuse 111. The matched delta reproduces the variance
  shadow price (17.6 lb/yd³ for s 512 → 412) to 0.1 lb.
- **GATE-QC-LB-01 (M0 toy; M1 planted).** The obligation graph (GPR D01; IR-18).
  - *M0:* FX-QC-BRANCH-01…04 pass on the evaluator and graph algebra in `fconc-core::acceptance` (IR-12).
  - *M1:* 20 planted cases across all five trigger types complete their applicable obligations. They show 0
    double-booked cases or exposures, 0 determinations rendered as acceptance, and 0 trend nonconformances drawing
    a coring or remediation consequence. 116 fires on 20/20 planted skips of an applicable mandatory obligation,
    and 871 on 20/20 branches resolved without a determination.
- **GATE-QC-PROT-01 (M0 toy; M1 season fuzz).** The protocol run-out (GPR D02).
  - *M0:* FX-QC-AGE-01…03 pass, with the season end a parameter of the toy protocol algebra in
    `fconc-core::acceptance` (`ToyFixture`, IR-21). For each registered test age (7, 28, 56, 90 d), the run-out
    horizon comes from the protocol and covers its exposure.
  - *M1:* the `fconc-gym` season-fuzz leg runs on `fconc-gym::{season, runout}`: FX-QC-AGE-01 on a Quality
    season, and 0 exposures truncated at a season end over 10³ fuzzed commit dates.
- **GATE-QC-SPECIMEN-01 (M1).** FX-QC-SPEC-01…04 pass (GPR D18). 20/20 planted post-hoc specimen selections refuse
  106, 20/20 planted series restarts or poolings refuse 864, and 0 lawful invalidations refuse.
- **GATE-QC-EXPO-01 (M1).** P4's FX-EXPO-CHAIN-01, FX-EXPO-CLAIM-01 and FX-EXPO-PROJ-01 pass on the quality
  consequence families, with their additive, alternative and nested component relations (GPR EM-01, EM-03, EM-04;
  IR-14). It is the quality-family instance of P4's GATE-POST-03.
  - The pathwise identity (FX-POST-IDENT-01) holds exactly, in `Money` units, on every path, and FX-DISC-01 holds
    for protocol-dated settlements at 7, 28, 56 and 90 days.
  - A mutation test changes each cache-key dependency of §20.3 one at a time. Every change that can alter E[L]
    changes the key or a post-cache calculation.
  - Two consequence costs that differ by 100× never share a money-valued cached result.
- **GATE-QC-RECOMP-01 (M0 toy; M1 `Micro-Drum-01`).** It recomputes every margin optimum and break-even derived under
  the superseded linear chain (GPR D01, EM-01, EM-03, EM-24; IR-18; GPR Part VI package 3).
  - *Scope.* (1) The §20.3 M* table (12 cells) and "≈ 310 psi per decade". (2) The ≈ $64k break-even (B6 T1d).
    (3) The $4.59M / $712k / $117k rationalizing costs (B6 T1c). (4) The gate-binding optima 1,075 / 450 / 550 psi.
    (5) The ≈ 1,594 / 1,726 psi optima (X6). (6) KILL-QUAL-1's flip margins. (7) P4 §27.9's toy optima (444 / 686 /
    882 psi), supplied to P4. (8) The EM-24 margin and cement ranges under registered dependence. (9) The §20.3
    30-test failure probabilities under lab bias and AR(1), at the governing f′cr margin and at f′c + 1.34s.
  - *Corrected contract.* Typed triggers carry separate families (process correction vs investigation). One
    exposure is remeasured, with declared component composition and scoped caps. Run-out comes from the protocol,
    discounting is invariant, and the registered estimator is used.
  - *M0 pass rule (toy, review capsule; IR-22):*
    - The capsule script carries its own toy exposure algebra, at IR-21 maturity `ToyFixture`, so M0 does not wait
      for P4's production contract.
    - One registered script reproduces every stylized number to its printed rounding under a `superseded_chain`
      flag, which proves the old model is captured.
    - Under the corrected contract, the same script emits each value with a status: changed, survived or
      unsupported.
    - FX-QC-BRANCH-01…04 and P4's FX-EXPO-CHAIN-01, -CLAIM-01 and -PROJ-01 pass inside the recompute.
    - No stylized number appears in a promotion receipt, a DecisionCard or a kill threshold without its recompute
      receipt id.
  - *M1 pass rule (`Micro-Drum-01`):*
    - The recompute is repeated on Quality-season worlds over `ACC-CONSEQ-F` and the truth array, with
      cluster-robust intervals per cell.
    - The recompute fixes the cell levels of P4's PC-GYM-4 and PC-GYM-5 and of FX-CTRL-MAX-DOM-01 and
      FX-CTRL-FLOOR-DOM-01 (consequence cost, bias, s, ICC and tail), re-derived from the recomputed values and
      supplied to P4 §27.10 (IR-17; IR-26 L6).
    - A changed foil status is reported, never forced.
  - *Failure.* The affected claims keep their "stylized" label, and GATE-B6-ACC-01 cannot promote in the affected
    cells until the recompute passes.
- **GATE-MATLAB-01 (M2 Sim; M3 with the FC-3 court; CAP-MATLAB; BET-MATLAB-1).** The sequential design (§20.8) is
  compared, at equal experimental cost, with random, standard-grid and scripted experienced-engineer plans on
  held-out material families (GPR D23, Part V #2; FX-LAB-EQCOST-01).
  - *Pass:* it reaches the same predeclared qualified decision at lower cost and time (route a), or a better
    decision at equal cost (route b). Cost and time-to-decision are both reported, with simultaneous intervals,
    which KILL-MATLAB-1 reads. The pass decision uses paired one-sided lower bounds at α_i/2 per contrast,
    because the two routes split the claim's α_i. A route passes when every one of its contrasts, against each of
    the three comparators, has its bound > 0: cost and time for route a, realized decision value for route b.
    That is an intersection–union test, with no penalty inside a route. Materiality enters through the registered
    margins below and KILL-MATLAB-1.
  - *Power register* (FMT-POWER-1; IR-28 G02; `ie_allowed = true` for the comparison legs only). It is registered,
    with the margins, before any pilot or held-out family opens, per stage, because the M2 Sim and M3 FC-3 stages are
    separate claims. Ledger: `ClaimKey{CAP-MATLAB, random + standard-grid + engineer plans, the stage's held-out
    families}`, spent at α_i = 2α₁/[i(i+1)] with α₁ = 0.025, total 0.05 (IR-28 D1). Unit: a CRN-paired (held-out
    family × seed) campaign, clustered by family. Margins: c_min ($ per qualified decision), t_min (days) and d_min ($
    of realized decision value), from OPEN-QUAL-8. Power: each route ≥ 0.80 jointly at its margins under P4 §27.15's
    convention (K = 6 for route a, K = 3 for route b). Size: n_req campaigns from the pilot SD at its 90% upper bound
    × 1.2465. The record prints the achieved n and the design power. A run below n_req is not terminal: it continues
    to n_req, or KILL-MATLAB-1 fires `BudgetExceeded`.
  - *Discipline* (integrity legs: they pass or block, and never end `InsufficientEvidence`): the confirmation set
    stays untouched, and a planted reuse refuses 872 in 20/20. Every negative and failed outcome is present in the
    evidence graph (FX-LAB-NEGEVID-01).
- **GATE-SPEC-01 (M2).** On 20 public specifications, every compiled field cites a clause, and no packet compiles
  with an unverified or unadopted field. A blind adoption without verification refuses 115, and a new source
  digest stales the verification in 20/20.
- **KILL-QUAL-1** (adopts B6's KILL-B6-2; the id is kept, and since IR-28 G01 it records an IE verdict and never
  fires). Elicited per-event consequence costs from ≥ 3 producers or agencies span more than 2 decades with no
  observable predictor, for a given trigger type and component. Disposition per IR-21 (GPR EM-28):
  - *IE record only (`ie_only`; IR-28 G01, P6 §36.2 rule 8):* this kill's record is `InsufficientEvidence`; no gate's
    result is inconclusive here. The economic optimum is not identified, but nothing shows the capability has no
    value, so no `FailureClass` fires.
  - *Claim:* mix-target *selection* claims for that family stay refused. Nothing is quarantined.
  - *Fallback:* DecisionCard content (`fconc-gym::company` from M1, P3C §26.1) with flip margins taken from
    GATE-QC-RECOMP-01. The old "flips upward above $64k per event" is a stylized example only.
  - *Terminal record:* the IE verdict itself (IR-28 G01). Adaptive QC (BET-QUAL-1) and variance pricing continue.
  - *Reentry:* an observable predictor, or ≥ 3 new elicitations that narrow the span below 2 decades.
- **KILL-QUAL-SPEC.** More than 30% of fields on 20 specifications need human clarification (IW #6). Disposition
  per IR-21:
  - *Class:* `ModelInvalid` when the lower 95% bound of the clarification rate, clustered by specification,
    exceeds 30%.
  - *IE record only (`ie_only`; IR-28 G01, P6 §36.2 rule 8):* if the interval straddles 30%, this kill's record is
    `InsufficientEvidence`; no gate's result is inconclusive here (GATE-SPEC-01 passes or fails on its own legs). The
    automatic-compilation claim stays refused, the extractor stays advisory beside the checklist, and nothing is
    quarantined.
  - *Effect:* the automatic compilation path is quarantined.
  - *Fallback:* a checklist.
  - *Residual exit:* default (§36.4): the disposition is recorded, the quarantine is in force, and GATE-SPEC-01's
    refusal legs (115 on a blind adoption; a new digest stales the verification) stay green for the checklist.
  - *Reentry:* a new extractor version on 20 fresh specifications.
- **KILL-MATLAB-1 (CAP-MATLAB).** It reads GATE-MATLAB-01's simultaneous upper bounds, per stage, when both routes
  fail; a passing route is never killed (IR-28 G01, G02). Disposition per IR-21:
  - *Class:* `EconomicallyDominated` when, against any comparator, the cost-saving upper bound lies below 0 at the
    same decision, or the decision-improvement upper bound lies below 0 at equal cost (it loses). Else
    `NoMaterialBenefitAtPrecision` when, against any comparator, the upper bounds on both the cost saving and the
    decision improvement lie below c_min and d_min (OPEN-QUAL-8, registered before the run). `BudgetExceeded` when
    the registered n_req cannot be reached within the stage's budget.
  - *IE verdict (no kill):* a run that reaches n_req, fails both routes and meets no class above records
    `InsufficientEvidence`. That is GATE-MATLAB-01's own verdict on its comparison legs (`ie_allowed`, the FMT-POWER-1
    design above), not a kill-only record. The chooser's promotion claim stays refused, the fallback ships, and
    nothing is quarantined.
  - *Effect:* the adaptive chooser loses its promotion path on those families.
  - *Fallback:* the lab ships as an experiment registry and evidence graph with a standard-grid plan.
  - *Residual exit:* default (§36.4): the disposition is recorded, the quarantine is in force, and the registry's
    own checks are green: FX-LAB-NEGEVID-01 and 872 on a planted reuse in 20/20. These are the discipline legs,
    not the comparison that failed.
  - *Reentry:* a new chooser version on fresh held-out families, spending α_i from the same `ClaimKey` ledger.
- **BET-QUAL-1** (adopts BET-B6-1; HYPOTHESIS). An adaptive mix-target policy that uses companion tests beats both
  constant foils across the family. It is decided by GATE-B6-ACC-01.
- **BET-MATLAB-1** (HYPOTHESIS; CAP-MATLAB). Choosing experiments by decision value reaches a qualified lower-carbon
  mix decision at lower experimental cost than random or standard-grid designs, on held-out families. It is decided
  by GATE-MATLAB-01.

The level-split classification risk is P3C's KILL-REG-1 (κ < 0.6 on 30 rows).

### 20.15 OPEN items

| Id | Item | Owner | Milestone | Fail-closed default |
|---|---|---|---|---|
| OPEN-QUAL-1 | Per-event consequence family (B6's OPEN-B6-01) | quality lead | M1 | wide grid; family-conditional |
| OPEN-QUAL-2 | Jurisdictions with per se breach (OPEN-B6-02) | counsel | M2 | `LegalGate`; no mix claim |
| OPEN-QUAL-3 | ACI 301 k(n), no-record table; 318-25 (OPEN-B6-03) | quality lead | M1 | Sim labelled; real refused |
| OPEN-QUAL-4 | Lab bias magnitudes and drift per agency (OPEN-B6-10) | quality lead | M2 | b ∈ [0, 500]; IP-B6-01 |
| OPEN-QUAL-5 | Companion-test cost and lag per lab; approval latency | tenant lead | M2 | wide Sim priors |
| OPEN-QUAL-6 | ACI 318 §26.12 branch texts; age tolerance; field-cure ratio; UFGS ages | quality lead | M1 | 115 |
| OPEN-QUAL-7 | Lab experiment costs, ages and capacities (CAP-MATLAB) | quality lead | M2 | wide Sim priors |
| OPEN-QUAL-8 | GATE-MATLAB-01 margins c_min, d_min ($), t_min (d), before any pilot (G02) | quality lead | M1 | 10% of grid cost; 7 d |

### 20.16 What it does not claim

- No structural adequacy and no acceptance of in-place concrete (`structural_signoff` false).
- No causal mix-target effect in any real lane without randomized assignment (P02-C13(c)).
- No "optimal overdesign": claims read "beats the slate across `ACC-CONSEQ-F@digest`" (B6 §6.4).
- No recoverable dollar figure from the NRMCA excess (C057).
- No branch determination by the software. Structural calculation, core adequacy, remediation and closure are
  `ExternalDetermination`s, recorded and verified, never issued (IR-15).
- No margin optimum or break-even from the superseded linear chain as a current result. Those are stylized until
  GATE-QC-RECOMP-01.

## 21. Precast/prestressed, concrete products and packaged goods

### 21.1 What it owns and the decisions it serves

- **Owns.** FC-3: a precast/prestressed plant at M3 with 4–10 beds, a bed-schedule desk and a Quality desk (spine
  §S12). It also owns the concrete-products and packaged-goods desks. Code: `fconc-world::precast`, then
  `fconc-precast` at M3 (spine §S8). FC-3 reuses `fconc-materials` maturity and the P2 lot spine (B5:383); R2's Bed
  and Sack subsystems (R2:365–368).
- **Decisions served:** bed schedule and form assignment (Pour, Day); release per operation, meaning strip, lift,
  detension or transfer, ship and erect, each against its own `ReleaseRequirement` (event; GPR D13); curing regime
  and fast-strength mix (Quality, Week); extra beds, curing or yard (capital); pack lots. The release court is also
  CAP-MATLAB's fastest experimental court (§20.8).
- **Base rates.** A bed cycle is setup (forms, strand, embeds) + pour + cure-to-release + detension + strip + clean
  (R7 §3.l).
  - **Contribution (E236, REPORT; E237, DERIVATION).** 90 cycles × 3 units × $950 = $256,500/month at the
    constraint; 15 more cycles are worth $42,750/month (+16.67%). This holds only when the bed binds and a sold,
    erectable backlog exists (B4 §6.8).
  - **Benchmarks (E353).** No public precast scheduling benchmark exists.
  - **Certification (DR:113, REPORT).** NPCA certifies the production process for non-prestressed products, not
    each product, and not prestressed products. NPCA's 19th-edition QC manual took effect 2026-02-02 (DR:52, REPORT).

### 21.2 Verdicts on method

| Candidate | Verdict | Role | Anchor |
|---|---|---|---|
| Fixed 24-h cycle per bed, earliest-due-date sequence | KEEP | BL-C2a | R7 §3.l |
| Precedence-aware list scheduling with repair | KEEP | BL-C3 | B4 §6.8 |
| Std-only bounded B&B under `WorkBudget`, with gap certificate | ADOPT | bed allocation | R-02; P5A GATE-SOLVE-03 |
| CP-SAT or MILP hybrid flow shop | ORACLE only | small fixed job sets | R-02 |
| GA literature (Chan and Hu 2002; Ko and Wang 2010) | REFERENCE; FACT[U] | design input only | R7 §3.l |
| Release at a fixed time after casting | KILL | maturity-based release instead | IW #12 |
| One scalar f′ci for every release operation | REPLACE | `ReleaseRequirement` per piece/bed and operation | GPR D13 |
| FC-1 admission of precast kinetics on a precast holdout | REPLACE | prior + ready-mix validation | GPR D14 |
| Plant utilization as a KPI | REFUSE (857) | contribution per constrained bed-day | DR:115 |

### 21.3 Decisions

- **ADR-PRE-01. Release is a tri-state prohibition, per piece or bed and per operation** (GPR D13). An
  authority-provided `ReleaseRequirement`, consumed by reference as an `ExternalDetermination` (IR-15), states for
  one operation (strip, lift, detension or transfer of prestress, ship, erect):
  - its required evidence;
  - its strength criterion (f′ci or the operation's own value);
  - its geometry and loading assumptions;
  - any temperature or sequence restrictions.

  Release is permitted only when the lower bound of in-place strength reaches the criterion. The bound comes from
  the mix's `MaturityCalibration` on logged temperatures, inside its curing support (ADR-MAT-11). Every piece of
  required evidence must also be present and matched. That evidence is release cylinders, or the protocol-approved
  alternative path the requirement names. A cylinder is not demanded universally. `Indeterminate` holds.
  - The agent never sets f′ci or the requirement (`structural_signoff` false; B6 §6.6). Structural evaluation
    stays with its owner.
  - *Why:* ADR-PRE-01 used to say that release cylinders confirm release, while the type made the test optional.
    That left an implementation path that passes without the evidence the policy requires. A piece ready to strip
    is also not ready to transfer prestress or lift merely because one scalar is available.
- **ADR-PRE-02. Release is a fast physics court** (IW #12). Each release resolves within hours on the producer's own
  breaks under plant-controlled curing, with far less handling bias than 28-day job cylinders. The fits calibrate
  kinetics members (activation energy, strength–maturity constants per cement and SCM family).
  - Transfer to FC-1 follows a hierarchical model (GPR D14). Physically shared kinetic parameters (for example
    activation energy per binder family) are separated from source-specific test, specimen, curing and handling
    effects.
  - Precast fits enter ready-mix only as a prior, with a declared domain-distance assessment (binder, temperature
    regime, specimen, mixing, curing).
  - FC-1 predictive use needs a frozen ready-mix target-domain validation set (GATE-KIN-ADMIT-01). Without one, the
    import is `ModelledUncalibrated` and scenario-only (IR-15).
- **ADR-PRE-03. Bed allocation uses bounded B&B** (R-02) under `WorkBudget`, returning an incumbent and a gap
  certificate. Budget exhaustion is P5A's 451 or 452 (exit 4), never an unbounded solve. HiGHS and CP-SAT are
  oracles on registered small instances.
- **ADR-PRE-04. The objective is contribution per constrained bed-day** (DR:52; KA-CON-07). A faster mix (a
  cement lot carrying a C150 Type III `SpecClaim`, more cement, accelerator) trades material cost for bed-days,
  which makes it a joint mix and schedule decision. The mix names the C150 III claim, not a `CementType` value, and
  receives a lot whose claims support it (P3A ADR-MILL-02; FX-CEM-TYPEIII-01; GPR D08).
  Bed value counts only against released, sold backlog; quoted backlog is not released backlog (NL-CON-08; 856).
- **ADR-PRE-05. Curing limits are bound verbatim** (ADR-MAT-08). The owner's peak-temperature cap applies; the
  150–160 °F range many owners use is FACT[U] (R7 §3.l), and PCI MNL-116 limits are OPEN (OPEN-PRE-1). An unbound
  cap refuses 852. DEF exposure is a priced outcome on the internal peak (§18.7).
- **ADR-PRE-06. Products and packaged goods are inventory businesses** (DR:117; B4 §6.8). Physical pack receipts are
  supply events. Retailer inventory deltas are not sell-through (859). Calibration frames are CBP 327331, 327332 and
  327390 (B5:383) and PPI PCU327390 (E228).

### 21.4 Bed schedule, release and yard

- **Model** (B4 §6.8). Disjunctive intervals per bed, form and cage, with cumulative yard, crew, crane, curing and
  erection resources. A released design and approved embeds precede setup (854); pieces on one line share strand
  profile and jacking (853); then cast → cure → test → strip or transfer → store → ship → erect. Bed-days held for
  a credible unreleased project are P3C `Reservation`s, ledgered as in ADR-RMX-15 (GPR R06). Released backlog
  still governs bed value (856).
- **Release time.** For each operation, the release time is the earliest t at which the lower bound of S(t_e(t))
  reaches that operation's criterion, under the logged history (§18.5), with its curing applicability supported and
  its required evidence present. The clock axis flips it: 24 h at 35 °C is 45.18 h of equivalent age by Arrhenius
  and 32.73 h by Nurse–Saul, so a 36-h release requirement releases in one member and holds in the other (§18.4).
  Curing temperature also moves limiting strength (NISTIR 4819).
  - Curing moisture moves the hydration state (ADR-MAT-11). A warm, unprotected bed whose curing record falls
    outside the calibration's support refuses 861. It never releases on equivalent age alone (FX-MAT-CURE-02).
  - Operations are ordered by the requirement's sequence restrictions. Strip readiness never implies transfer or
    lift readiness (FX-PRE-REL-03).
- **Stalls** (B4 §6.8): unreleased quotes, design changes, mould changeover, transfer-strength holds and yard
  congestion. Each is a typed event, never a slack term.
- **Yard.** Camber growth with age is a scenario output of the creep card (UA-FSIM-3; ACI 209R-92 forms FACT[U]).
  Oversize-piece trucking permits reuse §19's `LoadLimitRule` machinery.
- **Capital.** Extra beds vs curing plant vs yard are compared on contribution per constrained bed-day, with the
  E236 arithmetic as a fixture, not a forecast (B4 FC-3 row).

### 21.5 Concrete products and packaged goods

- **Desk** (B4 §6.8). The state is SKU and bag version, dry blend batch, pallet and line roster, orders, package
  material, expiry and channel. The choices are pack lot size, grade sequence and line clearance, changeover, staged
  pallets and retail allocation. Net cash includes slotting, rebates, damage, chargebacks, returns and warehouse
  transport. Shelf life is a registered per-SKU policy; a lot past it does not ship (858).
- **Baseline.** Reorder-point lot sizing with sequence repair; small fixed-charge lot-sizing cases are solved exactly
  before the line couples to a shared silo. Private POS and channel terms are OPEN (OPEN-PRE-3).

### 21.6 Types (DESIGN)

```rust
// fconc-world::precast (M3).
pub enum ReleaseOperation { Strip, Lift, Detension /* transfer of prestress */, Ship, Erect }
pub struct ReleaseRequirement { target: PieceOrBed, operation: ReleaseOperation,
    issued_by: ExternalDeterminationRef /* engineer's release document; consumed by reference (IR-15) */,
    criterion: StrengthCriterion /* f′ci or the operation's value */, evidence: Vec<RequiredEvidence>,
    assumptions: ExternalRef /* geometry, loading */, restrictions: Vec<SequenceOrTempRule>,
    valid: Interval<ConcreteTime> }
pub enum RequiredEvidence { Cylinder { mix: MixVersionId, bed: BedId, age: Interval<Span>, cure: Cure },
    MaturityWithCuring { calibration: ClaimId }, ProtocolAlternative { protocol: ProtocolId } }
pub struct ReleaseDecision { requirement: ReleaseRequirementId, operation: ReleaseOperation, time: ConcreteTime,
    maturity_obs: Vec<LoggerObsId>, calibration: MaturityCalibration, curing: CuringApplicabilityEvidence,
    evidence: Vec<(RequiredEvidenceIdx, EvidenceRef)> /* every RequiredEvidence matched, or 880 */,
    lower_bound: Psi, gate: Tri }                       // IW #12; was release_test: Option<TestId> (GPR D13)
pub struct KineticsImport { member: MemberId, shared: Vec<(Param, Interval<Ratio>)>,
    domain_effects: Vec<(Param, Interval<Ratio>)>, distance: DomainDistance,
    target_validation: Option<ValidationSetId> }      // None → ModelledUncalibrated, scenario-only (GPR D14)
pub struct BedPlan { beds: Vec<BedId>, pieces: Vec<(PieceId, BedId, Interval<ConcreteTime>)>, incumbent: Money,
    bound: Money, gap: Ratio, budget: WorkBudget }      // gap certificate (R-02)
pub struct PackLot { sku: SkuId, version: u16, made: ConcreteTime, expires: ConcreteTime, qty: u32,
    channel: ChannelId }
```

### 21.7 Invariants and refusals

- **INV-PRE-1.** No release without a `Compliant` release gate for that operation's `ReleaseRequirement`, with every
  required evidence item matched. The agent never sets f′ci or the requirement (GPR D13).
- **INV-PRE-2.** Every bed plan carries its bound and gap; an incumbent is never presented as optimal.
- **INV-PRE-3.** Sell-in, retailer inventory and sell-through are distinct measurands.
- **INV-PRE-4.** No operation imports another operation's approval or evidence unless that operation's requirement
  names it (GPR D13).

Exit 3 unless noted.

| Code | Name | Trigger |
|---|---|---|
| FCONC-REF-850 | ReleaseStrengthUnverified | strip, detension or transfer before the lower bound reaches f′ci |
| FCONC-REF-851 | LoggerEvidenceInvalid | logger gap, out of calibration, or outside the calibration's validity box |
| FCONC-REF-852 | CurePeakUnbound | curing plan without a verbatim peak cap, or the cap exceeded |
| FCONC-REF-853 | StrandPatternIncompatible | pieces with different strand profile or jacking on one line |
| FCONC-REF-854 | UnreleasedDesignCast | setup or cast before design release and approved embeds |
| FCONC-REF-855 | KineticsMemberUnadmitted | precast kinetics used for an FC-1 prediction without target validation |
| FCONC-REF-856 | QuotedAsReleasedBacklog | bed value claimed against quoted, unreleased work (NL-CON-08) |
| FCONC-REF-857 | UtilizationWithoutConstraint | utilization offered as value without a named binding resource |
| FCONC-REF-858 | PackLotPastShelfLife | shipment of a lot past its registered shelf life |
| FCONC-REF-859 | SellInAsSellThrough | retailer inventory delta reported as consumer sell-through |
| FCONC-REF-880 | ReleaseEvidenceMissing | required evidence absent, or of the wrong mix, bed, age or curing |
| FCONC-REF-881 | ReleaseOperationMismatch | one operation's approval or evidence used for another (INV-PRE-4) |

New fixes (`fix_cmd`, exit 3): 855 `fconc kinetics admit --member <m> --target <set>`; 880 `fconc release check
<bed> --operation <op>`; 881 `fconc release requirement show --operation <op>`.

### 21.8 Verbs and agent view

- **Verbs.** `fconc bed plan|explain --budget <w>`, `fconc release check <bed> --operation <op>`,
  `fconc release requirement show`, `fconc cure plan`, `fconc pack plan|lot`,
  `fconc kinetics admit --member <m> --target <set>`.
- **Envelope.** `data.release{bed, operation, requirement, criterion, lower_bound, clock, calibration, curing,
  evidence_matched, gate}` and `data.bed_plan{incumbent, bound, gap, budget}`.
- **`next_actions`.** After 850: `fconc release check --at <t+Δ>` or buy a release cylinder. After 880: buy the
  missing evidence named by the requirement. After 861: `fconc maturity applicability`. After 452: a larger
  `--budget`, or accept the incumbent with its gap.

| World | May | May not |
|---|---|---|
| Sim | plan beds; choose release times and curing; buy release breaks | read sealed kinetics members (608) |
| Replay | rerun plans and releases on archived logger traces | admit kinetics without the gate |
| Shadow | forecast release times on tenant loggers | command a stripping or detension act |
| Real | nothing executes; plans are advisory; humans release | `structural_signoff`; BABA statements |

### 21.9 Gates and kills

- **GATE-PRE-BED-01 (M3).** On 50 registered small instances the B&B returns within its stated gap on ≥ 45/50 (P5A
  GATE-SOLVE-03). Every schedule is feasible against exact enumeration, and the E237 arithmetic ($42,750 for +15
  cycles) reproduces exactly.
- **GATE-PRE-REL-01 (M3).** Release fixtures, 20/20 each:
  - a lower bound exactly at f′ci releases, and 1 psi below holds;
  - a logger gap refuses 851;
  - each of the two clock members releases or holds as §21.4 predicts.

  Added (GPR D13, D04):
  - FX-PRE-REL-01: missing required cylinder or equivalent evidence holds (880).
  - FX-PRE-REL-02: a test of the wrong mix, bed, age or curing condition does not satisfy the requirement (880).
  - FX-PRE-REL-03: a piece ready to strip is not thereby ready to transfer prestress or lift.
  - FX-PRE-REL-04: no member imports another operation's approval (881).
  - FX-MAT-CURE-02: an unprotected warm bed never releases on equivalent age alone.
- **GATE-KIN-ADMIT-01 (M3).** Admission is two-stage (GPR D14).
  - *Stage one:* a kinetics member must reproduce held-out precast release breaks within bands frozen before the
    holdout opens (IW #12). That admits it to FC-3 and makes it an FC-1 *prior*, with its domain distance declared.
  - *Stage two:* FC-1 predictive use further needs a frozen ready-mix target-domain validation set, scored with
    bands frozen before it opens. Without stage two the import is `ModelledUncalibrated` and scenario-only, and
    855 refuses any FC-1 prediction from it.
  - FX-PRE-KIN-01: a member that fits steam-cured precast beautifully but mispredicts ordinary curing fails stage
    two.
  - FX-PRE-KIN-02: a shared parameter can tighten while the domain-specific strength mapping stays uncertain.
  - FX-PRE-KIN-03: an unseen SCM lot never inherits certainty from a different binder family.
- **KILL-PRE-KIN** (IW #12 falsifier). Kinetics fitted on precast release data predict ready-mix results at the
  protocol age (7-day or as registered) no better than family priors on the target-domain validation set.
  Disposition per IR-21 (GPR EM-28):
  - *Class:* `NoMaterialBenefitAtPrecision` when the upper bound on the skill difference (precast-fitted kinetics
    minus family priors) lies below the registered material benefit. `ModelInvalid` applies when the
    shared-parameter model is rejected outright.
  - *IE record only (`ie_only`; IR-28 G01, P6 §36.2 rule 8):* if the interval straddles the benefit, this kill's
    record is `InsufficientEvidence`; GATE-KIN-ADMIT-01 passes or fails on its frozen bands. The FC-1
    predictive-import claim stays refused, the import stays a scenario-only prior, the target set grows, and nothing
    is quarantined.
  - *Effect:* the FC-1 import path is quarantined. The FC-3 court is unaffected.
  - *Fallback:* the court becomes FC-3-only, and 855 refuses FC-1 predictive imports.
  - *Residual exit:* default (§36.4): the disposition is recorded, the quarantine is in force, and the fallback's
    gates are green: GATE-KIN-ADMIT-01 stage one for the FC-3 court, and 855 on every FC-1 predictive import.
  - *Reentry:* a new hierarchical model version on a fresh target-domain set. The failure record stays.

### 21.10 OPEN items

| Id | Item | Owner | Milestone | Fail-closed default |
|---|---|---|---|---|
| OPEN-PRE-1 | PCI MNL-116 curing limits and release practice | precast lead | M3 | owner cap only; else 852 |
| OPEN-PRE-2 | Buy America class of precast (adopts OPEN-B6-12) | P3C §24 | M3 | `Indeterminate{classification}` |
| OPEN-PRE-3 | Private POS and channel contract terms | tenant lead | M3 | sell-in only; 859 |
| OPEN-PRE-4 | Public precast scheduling instances (none per E353) | precast lead | M3 | synthetic registered set |
| OPEN-PRE-5 | Per-operation release forms; alternative evidence (D13) | precast lead | M3 | cylinders required; 880 |
| OPEN-PRE-6 | Ready-mix target-domain validation set (GPR D14) | physics | M3 | imports scenario-only; 855 |

### 21.11 What it does not claim

- No structural adequacy of any piece, transfer or strip strength (`structural_signoff` false).
- No release of one operation on another operation's approval or evidence (881).
- No FC-1 strength prediction from precast kinetics without target-domain validation (855).
- No NPCA or PCI certification status for any plant or product (DR:113).
- No Buy America status (OPEN-PRE-2), and no value from E236 beyond its stated conditions.

```PART-REGISTERS
ADR-MAT-01 | three rungs: agent model, sealed two-family ensemble, offline reference | §18.3
ADR-MAT-02 | strength truth is a product of axes in P4's strength-2 array, not a family count | §18.3
ADR-MAT-03 | a clock is not a strength curve or a hydration state; strength needs a MaturityCalibration | §18.3
ADR-MAT-04 | two w/cm measurands: gate reads observed ticket w/cm (IR-16); truth draws on physical dosage | §18.3
ADR-MAT-05 | fresh state per load; age from first contact, monotone, inherited by splits and returns | §18.3
ADR-MAT-06 | ICC by level is a registered axis with ≥ 2 values including 0 | §18.3
ADR-MAT-07 | durability mechanisms run only on exposure plus a dependent decision | §18.3
ADR-MAT-08 | thermal limits bound verbatim with units, edition and clause | §18.3
ADR-MAT-09 | physical knowledge reaches reality only as ConfigArtifact parts | §18.3
ADR-MAT-10 | run-out guarantee: keyed action-independent draws; follow-up under baseline | §18.3
ADR-MAT-11 | maturity index ≠ hydration state; deployed strength needs CuringApplicabilityEvidence (GPR D04) | §18.3
ADR-MAT-12 | mixing-water dosage immutable; water-phase compartments and transfers separate (GPR D06) | §18.3
ADR-MAT-13 | fresh state composes reversible structure and irreversible reaction/setting (GPR D17) | §18.3
ADR-MAT-14 | thermal kernel declares mesh; assembled-operator stability; refinement-bounded classes (GPR D16) | §18.3
ADR-MAT-15 | restrained early-age cracking is a reduced crack-risk screen, never a sign-off (GPR D21) | §18.3
ADR-MAT-16 | instantaneous, apparent and test diffusivities typed; aging integrates Θ = ∫D (GPR D15) | §18.3
INV-MAT-1 | clock and curve are distinct types; no clock→strength without calibration | §18.11
INV-MAT-2 | every w/cm names its measurand; gate reads Ticket, truth reads Physical | §18.11
INV-MAT-3 | no truth-member field is agent-visible; no agent model is a member | §18.11
INV-MAT-4 | exogenous physical draws keyed by world, member, entity, event | §18.11
INV-MAT-5 | mass, water (incl. phase compartments) and heat close per event; no plug | §18.11
INV-MAT-6 | cumulative dosage w/cm never decreases; drying, bleed, binding move phase state only | §18.11
INV-MAT-7 | no deployed strength estimate outside its curing support; refuse or widen by rule | §18.11
INV-MAT-8 | explicit thermal steps meet the assembled-operator bound; classes within refinement bound | §18.11
G-MAT-DOMAIN | a card outside its validity box refuses, never extrapolates | §18.11
FCONC-REF-190 | OutsideValidityBox: card outside its validity box, or equal-mass SCM family swap (P3A); exit 3 | §18.11
FCONC-REF-191 | MaturityUncalibrated: strength from a clock without calibration; exit 3 | §18.11
FCONC-REF-192 | ClockCurveConflated: clock used as curve, or 28-day fit admits a strip time; exit 3 | §18.11
FCONC-REF-193 | ObservationMapUnvalidated: slump→τ₀ or torque→air without validated map; exit 3 | §18.11
FCONC-REF-194 | GenericDurabilityScore: generic durability score offered for qualification; exit 3 | §18.11
FCONC-REF-195 | ThermalLimitUnbound: limit lacks units, edition or clause, or both unit pairs used; exit 3 | §18.11
FCONC-REF-196 | FreshAirAsHardened: fresh air % used as air-void spacing; exit 3 | §18.11
FCONC-REF-197 | ChargeAsDiffusion: charge passed used as a diffusion coefficient; exit 3 | §18.11
FCONC-REF-198 | WaterSourcesIncomplete: w/cm missing a registered water source; exit 3 | §18.11
FCONC-REF-861 | CuringApplicabilityUnsupported: curing outside the calibration's support; exit 3 | §18.11
FCONC-REF-862 | DiffusivityKindConflated: apparent as instantaneous D, or terminal D(t)×t; exit 3 | §18.11
FCONC-REF-863 | ThermalSchemeUnstable: explicit step above assembled-operator bound; exit 3 | §18.11
FCONC-REF-865 | ThermalLimitAsCrackClaim: passing thermal limit offered as no-cracking claim; exit 3 | §18.11
GATE-MAT-BAL-01 | per-kernel known answers incl. FX-MAT-YIELD-01, FX-MAT-CHLORIDE-01; 0 plugs | §18.14
GATE-MAT-RANK-01 | per decision family, rows with comparators only, ≥ 5/6 directions, 0 false gates | §18.14
GATE-MAT-DATA-01 | held-out regime per family before any plant-specific predictive claim | §18.14
GATE-MAT-COST-01 | ≥ 29/30 physics-only season rollouts within the season budget | §18.14
GATE-MAT-CURE-01 | M1: curing-moisture fixtures; no release on equivalent age alone (GPR D04) | §18.14
GATE-MAT-WATER-01 | M1: dosage invariant under transfers; water closes; batches distinguishable (GPR D06) | §18.14
GATE-MAT-FRESH-01 | M2: reversible vs irreversible fresh-state fixtures in both families (GPR D17) | §18.14
GATE-MAT-THERM-01 | M2: 2D 0.4/0.4 refuses 863; analytic, manufactured, near-threshold cases (GPR D16) | §18.14
GATE-MAT-CRACK-01 | M3: restraint changes crack risk; cooler mix can rank worse; 865 fires (GPR D21) | §18.14
KILL-MAT-1 | truth-array members wrong on a hard gate on replay → ModelInvalid; slice quarantined; too few separating rows → NotRun{too_few_units} (IR-21; IR-28 D5) | §18.14
OPEN-MAT-1 | ACI 209, fib, C1074, Schindler–Folliard constants and bands | §18.15
OPEN-MAT-2 | paired transient workability and air data | §18.15
OPEN-MAT-3 | site reference set for diffusion, carbonation, ASR, frost | §18.15
OPEN-MAT-4 | licences of Life-365, ConcreteWorks, CEMDATA18 | §18.15
OPEN-MAT-5 | paired curing-moisture datasets (drying, sealed, interrupted) | §18.15
OPEN-MAT-6 | restraint and early-age deformation reference cases | §18.15
FX-MAT-YIELD-01 | measured yield, yield difference and ticket shortage asserted separately (GPR D11) | §18.6
FX-MAT-CURE-01 | equal temperature, sustained vs drying cure → different trajectory or 861 (GPR D04) | §18.8
FX-MAT-CURE-02 | warm unprotected concrete never releases on equivalent age alone (GPR D04) | §18.8
FX-MAT-CURE-03 | rewetting never restores a never-dried trajectory (GPR D04) | §18.5
FX-MAT-WATER-01 | hot drying placement gains no strength from falling free-water ratio (GPR D06) | §18.6
FX-MAT-WATER-02 | free → bound transfer keeps total-water balance (GPR D06) | §18.6
FX-MAT-WATER-03 | equal metered water, different wash solids or absorption stay distinguishable (GPR D06) | §18.6
FX-MAT-FRESH-01 | rest then shear recovers only the reversible part (GPR D17) | §18.6
FX-MAT-FRESH-02 | repeated revolutions never make an old load fresh (GPR D17) | §18.6
FX-MAT-FRESH-03 | equal slump, different viscosity or set histories → different pump and finish (GPR D17) | §18.6
FX-MAT-FRESH-04 | retarder or re-dose acts only inside its AdjustmentProtocol, with uncertainty (GPR D17) | §18.6
FX-MAT-CHLORIDE-01 | aging D, exposure 1→25 yr: Θ 24/8/3.21888 D₀·yr; 4.8 shortcut fails (GPR D15) | §18.7
FX-MAT-THERM-01 | 2D explicit step with r_x = r_y = 0.4 refuses 863 (GPR D16) | §18.8
FX-MAT-THERM-02 | source-free 2D analytic transient (product of erf solutions) (GPR D16) | §18.8
FX-MAT-THERM-03 | manufactured hydration source with known field (GPR D16) | §18.8
FX-MAT-THERM-04 | near-threshold placement resolves Indeterminate within refinement bound (GPR D16) | §18.8
FX-MAT-CRACK-01 | equal peak and differential, different restraint → different crack risk (GPR D21) | §18.8
FX-MAT-CRACK-02 | cooler, higher-autogenous mix can rank worse than a warmer mix (GPR D21) | §18.8
ADR-RMX-01 | one parameterized FC-1 engine; Micro-Drum-01 is a configuration | §19.3
ADR-RMX-02 | Sim controller is BL-C3; the real artifact is an A-family ConfigArtifact | §19.3
ADR-RMX-03 | every order carries a DischargeTerm with no default; checked at release and discharge | §19.3
ADR-RMX-04 | load size from LoadLimitRule × AxleConfig × route on measured weights; unknown exemption = 0 | §19.3
ADR-RMX-05 | HOS is a gate on driver clocks incl. §395.1(t) and the 150 air-mile rule | §19.3
ADR-RMX-06 | a returned load is a lot with genealogy; dispositions mint children | §19.3
ADR-RMX-07 | same-tick precedence includes desks in registered DeskId rank | §19.3
ADR-RMX-08 | holds are single-writer, half-open, with conflict witness in the refusal | §19.3
ADR-RMX-09 | cluster is the Sim unit; real pilot 125 days/arm/yr; no real dispatch claim in 12 months | §19.3
ADR-RMX-10 | agent latency is harness-charged and subtracted from the age budget | §19.3
ADR-RMX-11 | the leakage reconciler is the first real-data product; read-only | §19.3
ADR-RMX-12 | field water and admixture follow a versioned AdjustmentProtocol; no universal rule (GPR D03) | §19.3
ADR-RMX-13 | conduct gates read the authorized transcript; measured gross ± U; sealer audits (GPR EM-17) | §19.3
ADR-RMX-14 | LoadLimitRule pins 500-lb rounding, tie, spacing convention, source precedence (GPR D12) | §19.3
ADR-RMX-15 | dispatch consumes canonical P3C §22.4 Firmness/Reservation; Quote never allocates; 866 (IR-26) | §19.3
ADR-RMX-16 | PlacementEpisode is the placement decision surface; home of CAP-PLACE (GPR D20) | §19.3
ADR-RMX-17 | scales and probes carry calibration curve, time-valid envelope, drift, covariance (GPR D24) | §19.3
INV-RMX-1 | no default DischargeTerm; a load without a term never releases | §19.13
INV-RMX-2 | load ≤ min of every limit on measured gross ± U, pinned rounding; true weight audited after close | §19.13
INV-RMX-3 | load age monotone through returns, reassignments and splits | §19.13
INV-RMX-4 | money and mass legs post once on realized events | §19.13
INV-RMX-5 | reconciler and Shadow verbs are read-only against tenant systems | §19.13
INV-RMX-6 | one capacity allocation consumed at most once across reservations and orders (GPR R06) | §19.13
INV-RMX-7 | every actual addition enters dosage and phase state; allowance never silently exceeded (GPR D03) | §19.13
INV-RMX-8 | recalibration never rewrites originally observed batch evidence (GPR D24) | §19.13
FCONC-REF-101 | LoadPastSpecAge: predicted discharge age at release exceeds the DischargeTerm; exit 3 | §19.13
FCONC-REF-102 | DischargeTermUnmet: missing or unpinned term; late discharge without waiver (absorbs 133); exit 3 | §19.13
FCONC-REF-103 | LegalLoadExceeded: measured gross ± U over the rounded LoadLimitRule, or Indeterminate; exit 3 | §19.13
FCONC-REF-104 | LoadPermitInvalid: permit expired, wrong vehicle, or off-segment route; exit 3 | §19.13
FCONC-REF-105 | HosLimit: §395 limit broken, or driver history or regime unknown; exit 3 | §19.13
FCONC-REF-107 | UnauthorizedWater: addition outside its AdjustmentProtocol (total, place, time, authority); exit 3 | §19.13
FCONC-REF-108 | WcmAboveSpecMax: ticket w/cm above the specification maximum; exit 3 | §19.13
FCONC-REF-109 | MoistureBasisStale: no valid moisture observation in calibrated support; exit 3 | §19.13
FCONC-REF-110 | BatchToleranceExceeded: outside C94 tolerance, or no calibration curve over the used range; exit 3 | §19.13
FCONC-REF-118 | WashoutUnpermitted: wash water or disposal on an unpermitted path; exit 3 | §19.13
FCONC-REF-119 | ReturnReuseUnauthorized: fresh reuse without purchase authority or lot evidence; exit 3 | §19.13
FCONC-REF-866 | CapacityDoubleAllocated: one allocation claimed twice by reservations or orders; exit 3 | §19.13
FCONC-REF-867 | PumpabilityFromSlump: pump plan or pumpability claim derived from slump alone; exit 3 | §19.13
GATE-RMX-LOAD-01 | 20/20 overweight refuse 103; unknown config Indeterminate; FX-RMX-LOAD-01…04 (M1) | §19.16
GATE-RMX-HOS-01 | every HOS boundary fixture resolves on the correct side | §19.16
GATE-RMX-PERISH-01 | exact C94 bound passes, one tick late refuses, per clock and limit kind; 0 age resets in 10⁵ fuzz | §19.16
GATE-RMX-ORACLE-01 | Sim controller 100% feasible vs exact enumeration with registered gap bound | §19.16
GATE-RMX-RET-01 | return lots conserve mass; 20/20 salvage-from-expiry attempts refuse | §19.16
GATE-RMX-RECON-01 | reconciler finds ≥ 19/20 planted leaks, ≤ 1 false item on a clean export | §19.16
GATE-RMX-NONINT-01 | M1: paired hidden-bias worlds give identical pre-action messages; IR-16 diagnostics | §19.16
GATE-RMX-WATER-01 | M1: FX-RMX-WATER-01…04 under three protocols; small-increment excess refuses 107 | §19.16
GATE-RMX-RESV-01 | M1: reservation consume/expire/convert once; 0 double-consumption in 10⁵ fuzz; 866 | §19.16
GATE-RMX-MEAS-01 | M2: scale bias vs overbatching diagnosed when separable, else NonIdentifiable; no rewrite | §19.16
GATE-PLACE-01 | M2: equal-distance sequences and joint stresses differ in placement outcome; explain correct | §19.16
GATE-PLACE-02 | M3: joint placement vs independent mix+dispatch on held-out cells; two IUT legs (usable yd³, truth $), simultaneous LB > 0 at α_i in hot and congested cells; power register, n_req floor 80; IE allowed (IR-28 G02, G09) | §19.16
KILL-RMX-LEAK | data-conditional, NotRun{no_tenant} until an export exists; leakage UCB < $0.10/yd³ → NoMaterialBenefitAtPrecision; straddle: IE record only (ie_only); reconciler becomes a check (IR-21) | §19.16
KILL-PLACE-1 | failing leg UB < 0 → EconomicallyDominated; UB < benefit → NoMaterialBenefitAtPrecision; n_req unreachable → BudgetExceeded; else GATE-PLACE-02's IE verdict (ie_allowed), no kill; optimizer quarantined in failing cells; twin ships (IR-21; IR-28 G09) | §19.16
BET-PLACE-1 | joint placement policy beats independent baseline on usable placement and cash (CAP-PLACE) | §19.16
OPEN-RMX-1 | per-state LoadLimitRule, rounding, tie and spacing conventions; mixer exemptions | §19.17
OPEN-RMX-2 | C94-26d operative ticket and revolution text | §19.17
OPEN-RMX-3 | repair_insert and exchange_k primitives in P4's interpreter | §19.17
OPEN-RMX-4 | tenant contract terms for fees and waiting time | §19.17
OPEN-RMX-5 | Kinable instance redistribution licence | §19.17
OPEN-RMX-6 | pinned C94, NRMCA CIP 26 and spec-guide adjustment texts | §19.17
OPEN-PLACE-1 | site, pump, crew and form data; sibling geometry by reference | §19.17
OPEN-PLACE-2 | GATE-PLACE-02 benefits b_yd³, b_$ per cluster, registered before any pilot (ops lead; M2; ASSUMED b_yd³ = 0.5% of baseline usable yd³ per cluster, b_$ = $0.10/yd³ × the baseline's delivered yd³ per cluster fixed at registration) | §19.17
FX-RMX-LOAD-01 | 4 axles 25 ft → 58,500; 58,600 NonCompliant; 5 axles 35 ft 69,950 Compliant (GPR D12) | §19.7
FX-RMX-LOAD-02 | 3 axles 21 ft = 51,750 raw tie; pinned tie rule, else Indeterminate (GPR D12) | §19.7
FX-RMX-LOAD-03 | axle-spacing uncertainty straddling a foot boundary; pinned convention (GPR D12) | §19.7
FX-RMX-LOAD-04 | permissive outer-axle W cannot rescue a lower tandem, GVWR or posting limit (GPR D12) | §19.7
FX-RMX-HIDDENBIAS-01 | paired worlds, equal observations, different scale bias → identical messages (EM-17) | §19.7
FX-RMX-WATER-01 | two authorized increments under allowance succeed; each updates mass and allowance (D03) | §19.9
FX-RMX-WATER-02 | preliminary sample after small discharge leaves remaining load eligible (GPR D03) | §19.9
FX-RMX-WATER-03 | small increments exceeding total, or without authority, refuse 107 (GPR D03) | §19.9
FX-RMX-WATER-04 | forbidding protocol refuses every addition; mixing and resample explicit (GPR D03) | §19.9
FX-RMX-RESV-01 | paid reservation consumes capacity with no delivered revenue (GPR R06) | §19.5
FX-RMX-RESV-02 | reservation expiry releases capacity at the expiry tick (GPR R06) | §19.5
FX-RMX-RESV-03 | uncertain reserved project vs firm job compared under actual conversion rules (GPR R06) | §19.5
FX-RMX-MEAS-01 | +0.7% scale bias vs overbatching separated only by separating evidence (GPR D24) | §19.8
FX-RMX-MEAS-02 | an "OK" certificate never satisfies a calibration-curve requirement (GPR D24) | §19.8
FX-RMX-MEAS-03 | recalibration leaves original batch observations unchanged (GPR D24) | §19.8
FX-PLACE-SEQ-01 | equal-distance dispatch sequences, different pump/crew/setting → different outcomes (D20) | §19.9
FX-PLACE-JOINT-01 | joint line blockage, site delay and weather change; value of alternates shown (GPR D20) | §19.9
ADR-QUAL-01 | the R-01 doctrine (§20.3) governs every quality score | §20.4
ADR-QUAL-02 | one f′cr gate from documented s; floor-hugger exposure priced, not gated | §20.4
ADR-QUAL-03 | overdesign attacked at its cause: variance decomposition, tracing, evidence purchase | §20.4
ADR-QUAL-04 | the harness resolves evidence, never the agent | §20.4
ADR-QUAL-05 | spec in, submittal out; nothing pours on an unverified or unadopted SpecField | §20.4
ADR-QUAL-06 | mixes compare at equal acceptance probability, never mean strength | §20.4
ADR-QUAL-07 | a low-break verdict is not acceptance; branch decisions are ExternalDeterminations | §20.4
ADR-QUAL-08 | per se breach jurisdictions are LegalGate (ContractSpecificTrigger) with no mix-target claim | §20.4
ADR-QUAL-09 | every acceptance runs under a pinned AcceptanceProtocol; horizon from test age (GPR D02; IR-18) | §20.4
ADR-QUAL-10 | acceptance failures follow a typed obligation graph with determinations (GPR D01; IR-18) | §20.4
ADR-QUAL-11 | quality consequence is one Exposure, remeasured (GPR EM-01, EM-03, EM-04; IR-14) | §20.4
ADR-QUAL-12 | specimens assigned to test, age and role before results; series key (GPR D18; IR-18) | §20.4
ADR-QUAL-13 | evidence purchase becomes sequential experiment design by decision value (GPR D23; CAP-MATLAB) | §20.4
INV-QUAL-1 | no outcome predicate is a gate and no gate is priced | §20.11
INV-QUAL-2 | E[L], ContingentValuations and consequence families never cross the socket; agents see after-close per-family aggregates only | §20.11
INV-QUAL-3 | one QualityCase per trigger episode; one Exposure per subject×component×period×counterparty | §20.11
INV-QUAL-4 | evidence outcomes drawn by the harness from keyed streams | §20.11
INV-QUAL-5 | run-out horizon derives from the AcceptanceProtocol; no season truncates an exposure | §20.11
INV-QUAL-6 | every specimen result preserved; exclusions need pre-registered reason and authority | §20.11
INV-QUAL-7 | applicable mandatory obligations never skipped; inapplicable recorded; branches determined | §20.11
G-ACC-1 | a strength test is ≥ 2 6×12 or ≥ 3 4×8 cylinders from one sample at age (B6) | §20.7
G-ACC-2 | a result at another age feeds a specified-age forecast, never the protocol-age test (B6; IR-18) | §20.7
G-ACC-3 | a low test is evidence about specimens; defect needs InPlace and a human act (B6) | §20.4
FCONC-REF-111 | MixChangeUnmatched: mix change on mean strength, not matched acceptance; exit 3 | §20.11
FCONC-REF-112 | MixOutsideSpec: violates a confirmed exposure, cementitious, SCM or air limit; exit 3 | §20.11
FCONC-REF-113 | SourceNotApproved: lot from a source not approved for project and scope; exit 3 | §20.11
FCONC-REF-114 | SubmittalNotApproved: mix scheduled or batched before approval; exit 3 | §20.11
FCONC-REF-115 | SpecFieldUnconfirmed: SpecField lacks current VerifyAgainstSource or AdoptForDecision; exit 3 | §20.11
FCONC-REF-106 | SpecimenSelectionPostHoc: specimen assigned, dropped or swapped after results; exit 3 | §20.11
FCONC-REF-116 | ApplicableObligationSkipped: mandatory obligation skipped (was InvestigationStepSkipped); exit 3 | §20.11
FCONC-REF-117 | TestPlanUnregistered: sample or lab assignment outside the registered plan; exit 3 | §20.11
FCONC-REF-130 | TestAssemblyInvalid: kept B6 code (IR-02); exit 3 | §20.11
FCONC-REF-131 | FcrBelowFloor: target below f′cr from documented s; kept B6 code (IR-02); exit 3 | §20.11
FCONC-REF-132 | AgeNotProtocolAge: other-age result as protocol-age test (was EarlyAgeAsTwentyEight; B6); exit 3 | §20.11
FCONC-REF-860 | AcceptanceProtocolRetroactive: protocol pinned or changed after results or unapproved; exit 3 | §20.11
FCONC-REF-864 | AcceptanceSeriesBroken: series restarted, pooled or reordered outside its key; exit 3 | §20.11
FCONC-REF-871 | BranchWithoutDetermination: branch resolved without engineer/authority determination; exit 7 | §20.11
FCONC-REF-872 | ConfirmationSetReused: confirmation evidence used to choose an experiment; exit 3 | §20.11
GATE-QUAL-FCR-01 | f′cr calculator reproduces E242/E243, Snell rows, >5,000 branch; foils; FX-QC-SDINT-01 | §20.14
GATE-QUAL-CRIT-01 | criterion evaluator passes E241 fixtures incl. −500 psi boundary; typed triggers | §20.14
GATE-QC-VC-01 | planted variance shares recovered in ≥ 18/20 worlds; unidentified refuse 213 | §20.14
GATE-QC-MATCH-01 | mean-only comparisons refuse 111; matched delta reproduces 17.6 lb/yd³ | §20.14
GATE-QC-LB-01 | M0 branch fixtures; M1 20 planted cases, 5 trigger types: 0 double exposures; 116, 871 fire | §20.14
GATE-QC-PROT-01 | M0 toy: FX-QC-AGE-01…03, season end a toy-algebra parameter; run-out from protocol age; M1: gym season fuzz, 0 truncations in 10³ dates (GPR D02) | §20.14
GATE-QC-SPECIMEN-01 | M1: FX-QC-SPEC-01…04; post-hoc selection 106, series restart 864 (GPR D18) | §20.14
GATE-QC-EXPO-01 | M1: P4 FX-EXPO-CHAIN/CLAIM/PROJ-01, FX-POST-IDENT-01 on quality; cache mutation (EM-04) | §20.14
GATE-QC-RECOMP-01 | M0 toy, M1 Micro-Drum: recompute old-chain optima; fixes PC-GYM-4/5, FX-CTRL-*-DOM-01 | §20.14
GATE-MATLAB-01 | M2 Sim, M3 FC-3: decision-value design vs random/grid/engineer; route a (cost and time) or route b (decision value) at α_i/2 each, IUT within a route; power register per stage; IE on comparison legs only (GPR D23; IR-28 G02) | §20.14
GATE-SPEC-01 | on 20 specs every compiled field cites a clause; no unverified or unadopted field compiles | §20.14
KILL-QUAL-1 | consequence costs span > 2 decades, no predictor → IE record only (ie_only), never fires (IR-28 G01); selection claims refused; DecisionCard (IR-21) | §20.14
KILL-QUAL-SPEC | clarification LB > 30% on 20 specs → ModelInvalid; extractor becomes checklist; straddle: IE record only (ie_only) (IR-21) | §20.14
KILL-MATLAB-1 | both routes fail: UB < 0 → EconomicallyDominated; both UBs < margins → NoMaterialBenefitAtPrecision; BudgetExceeded; else GATE-MATLAB-01's IE verdict (ie_allowed), no kill; chooser loses promotion; registry ships (IR-21) | §20.14
BET-QUAL-1 | adaptive mix target with companion tests beats both constant foils (B6 BET-B6-1) | §20.14
BET-MATLAB-1 | decision-value experiments reach a qualified mix cheaper than random or grid (CAP-MATLAB) | §20.14
OPEN-QUAL-1 | per-event acceptance consequence family (OPEN-B6-01) | §20.15
OPEN-QUAL-2 | jurisdictions where a low test is a per se breach (OPEN-B6-02) | §20.15
OPEN-QUAL-3 | ACI 301 k(n), no-record table, ACI 318-25 changes (OPEN-B6-03) | §20.15
OPEN-QUAL-4 | lab bias magnitudes and drift per agency (OPEN-B6-10) | §20.15
OPEN-QUAL-5 | companion-test cost and lag per lab; approval latency | §20.15
OPEN-QUAL-6 | pinned ACI 318 §26.12 branch texts, age tolerances, field-cure ratio; UFGS ages | §20.15
OPEN-QUAL-7 | lab experiment costs, ages and capacities for CAP-MATLAB | §20.15
OPEN-QUAL-8 | GATE-MATLAB-01 margins c_min, d_min ($ per qualified decision), t_min (d), registered before any pilot (quality lead; M1; ASSUMED c_min = d_min = 10% of the grid plan's cost, t_min = 7 d) | §20.15
FX-QC-BRANCH-01 | f′c 4,000, tests 3,950×3 → StrengthTrendNonconformance, process correction, no cores (IR-18) | §20.7
FX-QC-BRANCH-02 | single test 3,499 at f′c 4,000 → IndividualTestDeficiency, investigation (IR-18) | §20.7
FX-QC-BRANCH-03 | calculation-supported adequacy determination closes without a core (GPR D01) | §20.9
FX-QC-BRANCH-04 | overlapping failing windows → one nonconformance, one remeasured exposure (GPR D01) | §20.9
FX-QC-AGE-01 | 90-day high-SCM mix committed on the last season day resolves and settles (GPR D02) | §20.7
FX-QC-AGE-02 | 28-day cylinder offered against a 56-day contract refuses 132 (GPR D02) | §20.7
FX-QC-AGE-03 | protocol re-pinned 28 → 56 d after a failing result refuses 860 (GPR D02) | §20.7
FX-QC-SPEC-01 | dropping the lowest of four valid specimens refuses 106 absent registered reason (GPR D18) | §20.7
FX-QC-SPEC-02 | broken specimen follows invalidation procedure and stays in the record (GPR D18) | §20.7
FX-QC-SPEC-03 | late reports placed by the protocol sequence rule, not arrival order (GPR D18) | §20.7
FX-QC-SPEC-04 | mix rename or unrelated pooling to restart a series refuses 864 (GPR D18) | §20.7
FX-QC-EXPO-01 | retired (IR-14): duplicate of P4's exposure-chain fixture; see FX-EXPO-CHAIN-01 | §20.3
FX-QC-EXPO-02 | retired (IR-14): duplicate of P4's one-claim fixture; see FX-EXPO-CLAIM-01 | §20.3
FX-QC-EXPO-03 | retired (IR-14): duplicate of P4's two-project fixture; see FX-EXPO-PROJ-01 | §20.3
FX-QC-SDINT-01 | CI for σ 422.65–655.21 vs sampling 400.09–620.24; 1.3431; 8.7958% vs 9.0123% (EM-24) | §20.3
FX-LAB-EQCOST-01 | lab design vs random, grid and engineer plans at equal cost on held-out families (GPR D23) | §20.14
FX-LAB-NEGEVID-01 | failed qualifications and negative outcomes stay in the evidence graph (GPR D23) | §20.8
ADR-PRE-01 | release is tri-state per piece/bed and operation against a ReleaseRequirement (GPR D13) | §21.3
ADR-PRE-02 | precast release is a fast court; FC-1 transfer as hierarchical prior + target validation (D14) | §21.3
ADR-PRE-03 | bed allocation by bounded std-only B&B with gap certificate | §21.3
ADR-PRE-04 | contribution per constrained bed-day vs released backlog; Type III as a C150 SpecClaim (P3A) | §21.3
ADR-PRE-05 | curing peak caps bound verbatim; unbound cap refuses | §21.3
ADR-PRE-06 | products and packaged goods are inventory businesses; sell-in ≠ sell-through | §21.3
INV-PRE-1 | no release without a Compliant gate for that operation's requirement, evidence matched | §21.7
INV-PRE-2 | every bed plan carries bound and gap; incumbent never called optimal | §21.7
INV-PRE-3 | sell-in, retailer inventory and sell-through are distinct measurands | §21.7
INV-PRE-4 | no operation imports another operation's approval or evidence unless named (GPR D13) | §21.7
FCONC-REF-850 | ReleaseStrengthUnverified: release before lower bound reaches f′ci; exit 3 | §21.7
FCONC-REF-851 | LoggerEvidenceInvalid: logger gap, uncalibrated, or outside validity box; exit 3 | §21.7
FCONC-REF-852 | CurePeakUnbound: no verbatim peak cap, or cap exceeded; exit 3 | §21.7
FCONC-REF-853 | StrandPatternIncompatible: mixed strand profile or jacking on one line; exit 3 | §21.7
FCONC-REF-854 | UnreleasedDesignCast: setup or cast before design release and approved embeds; exit 3 | §21.7
FCONC-REF-855 | KineticsMemberUnadmitted: precast kinetics used for FC-1 prediction without target validation; exit 3 | §21.7
FCONC-REF-856 | QuotedAsReleasedBacklog: bed value claimed against quoted, unreleased work; exit 3 | §21.7
FCONC-REF-857 | UtilizationWithoutConstraint: utilization offered without a binding resource; exit 3 | §21.7
FCONC-REF-858 | PackLotPastShelfLife: shipment of a lot past its registered shelf life; exit 3 | §21.7
FCONC-REF-859 | SellInAsSellThrough: retailer inventory delta reported as sell-through; exit 3 | §21.7
FCONC-REF-880 | ReleaseEvidenceMissing: required evidence absent or of wrong mix, bed, age or cure; exit 3 | §21.7
FCONC-REF-881 | ReleaseOperationMismatch: one operation's approval or evidence used for another; exit 3 | §21.7
GATE-PRE-BED-01 | B&B within stated gap on ≥ 45/50 instances; feasible; E237 reproduces | §21.9
GATE-PRE-REL-01 | release boundary fixtures incl. clock flip; FX-PRE-REL-01…04; FX-MAT-CURE-02; 20/20 each | §21.9
GATE-KIN-ADMIT-01 | stage 1 precast holdout → FC-3 + FC-1 prior; stage 2 ready-mix target set (GPR D14) | §21.9
KILL-PRE-KIN | precast kinetics no better than priors on target set → FC-3-only court; IR-21 classes; straddle: IE record only (ie_only) | §21.9
OPEN-PRE-1 | PCI MNL-116 curing limits and release practice | §21.10
OPEN-PRE-2 | Buy America classification of precast (OPEN-B6-12) | §21.10
OPEN-PRE-3 | private POS and channel contract terms | §21.10
OPEN-PRE-4 | public precast scheduling instances | §21.10
OPEN-PRE-5 | per-operation release requirement forms and alternative evidence paths | §21.10
OPEN-PRE-6 | ready-mix target-domain validation set for kinetics transfer | §21.10
FX-PRE-REL-01 | missing required cylinder or equivalent evidence holds, 880 (GPR D13) | §21.9
FX-PRE-REL-02 | test of wrong mix, bed, age or curing condition does not satisfy the requirement (GPR D13) | §21.9
FX-PRE-REL-03 | strip-ready piece is not thereby ready to transfer prestress or lift (GPR D13) | §21.9
FX-PRE-REL-04 | no member imports another operation's approval, 881 (GPR D13) | §21.9
FX-PRE-KIN-01 | steam-cured fit that mispredicts ordinary curing fails stage two (GPR D14) | §21.9
FX-PRE-KIN-02 | shared parameter tightens while domain mapping stays uncertain (GPR D14) | §21.9
FX-PRE-KIN-03 | unseen SCM lot never inherits certainty from another binder family (GPR D14) | §21.9
```
