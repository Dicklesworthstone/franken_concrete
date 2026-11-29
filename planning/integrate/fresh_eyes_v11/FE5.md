# FE5: fresh-eyes review of P5A (§30–§32, §35) and P5B (§33, §34, App. E–F), plan v1.1

Reviewer scope:
- P5A §30–§32 and §35.
- P5B §33, §34 and Appendices E and F.

Read against:
- the IR-01…IR-26 rows (P01_lead.md §0.6, lines 137–162);
- PLAN_SPINE.md;
- the GPR deep review;
- the PART-REGISTERS rows of P2, P3C, P4, P5A and P5B.

Method:
- Read-only. No git, no sibling repos, no network.
- Arithmetic was recomputed with `python3 -I` (script in the session scratchpad; outputs below).
- Line numbers are those of the files as read on 2026-11-29.

18 findings: 2 high, 9 medium, 7 low. No critical finding.

---

## High

### FE5-01 (high): the M0 gate GATE-WIRE-LOSSLESS-01 depends on the M2 MCP sidecar and the M3 workbench

**Where:**
- P5A.md:1629–1630, 1640–1641, 1653, 1985.
- Repeated in P2.md:430 and P4.md:1810; P7_lead.md:40 lists it as an M0 exit.

**Quoted text:**
- 1629–1630: "FX-WIRE-MCP-01 carries P2's FX-WIRE-INT-01 cases … through Rust → JSON → the MCP sidecar → a JavaScript client in the oracle closure → JSON → Rust".
- 1640–1641: "Both fixtures also run through P4's schemas …: the §29 MCP tool inputs and results, the workbench payloads".
- 1653: "GATE-WIRE-LOSSLESS-01 | M0 | FX-WIRE-MCP-01 byte-identical …".
- 1985: "M0: P2's FX-WIRE-INT-01 cases byte-identical via MCP and JS".

**What is wrong.** The pass rule needs:
- the MCP sidecar, which is the `mcp` closure and the `fconc-mcp` crate;
- P4 workbench payloads.

Neither exists at M0. This is the very kind of unsatisfiable edge that ADR-ATLAS-06 forbids (P5A.md:549): "A crate, verb or gate introduced at milestone M may depend only on what has the required level by M." GATE-MS-DAG-01 / `check-atlas-dag` would refuse it with 535.

**Evidence:**
- P5A.md:197: the closure row reads "mcp (M2) | `mcp/` | … | `fconc-mcp`".
- P5A.md:607–608: "M2 adds … one mcp crate (`fconc-mcp`)".
- PLAN_SPINE.md:382 lists `fconc-mcp` under M2.
- P4.md:1796: "`fconc-mcp` (M2)".
- P4.md:1813 and 1846: the workbench is M3, and "GATE-PARITY-01 (… M3 MCP and workbench)".
- P7_lead.md:117: "the MCP parts of GATE-PARITY-01" are at M3.

**Minimal fix.** Split the gate into milestone legs:
- **(a) M0.** Rust → JSON → JavaScript oracle client → JSON → Rust on FC's decoder only. This covers all FX-WIRE-INT-01 cases, the control, and FX-WIRE-MCP-02 at FC's decoder.
- **(b) M2.** The same corpus through the `fconc-mcp` sidecar, including the sidecar's own refusals for FX-WIRE-MCP-02.
- **(c) M3.** The workbench payloads.

Update the register row at P5A:1985, P2:430 and the P7 M0 exit list to match.

### FE5-02 (high): one refusal condition has two codes and two exits (253 exit 7 vs 548 exit 3)

**Where:**
- P5B.md:334, 429, 1420, 1521.
- P5A.md:873, 1032, 1065, 1800, 1815.

**Quoted text:**
- P5B:334 (253): "`LicenceScreenFailed` | 7 | The rights matrix denies the requested operation, e.g. `CommercialAnalysis` on a `CC BY-NC-ND` matdb pack with no recorded permission".
- P5B:429: "`FX-DATA-RIGHTS-02`: `CommercialAnalysis` on a `CC BY-NC-ND` matdb pack refuses `FCONC-REF-253`".
- P5B:1420: "`fconc-materials::licence_screen` … (`FCONC-REF-253`, exit 7)".
- P5A:1032 (548): "MatdbRightNotPermitted | 3 | a source's met right for the operation is Denied, Unknown or ungranted".
- P5A:1065: "FX-LIC-NC-01: internal commercial analysis of an NC source refuses 548".

**What is wrong:**
- The same input refuses with 253 (exit 7, safety) in P5B and with 548 (exit 3, domain law) in P5A. The input is an NC matdb pack used for commercial analysis with no permission record.
- P5B itself says the matdb lane "refuses the same cases as 548" (P5B:294, 1449). That makes its own FX-DATA-RIGHTS-02 and the F.2 row wrong.
- P5A:873 says 548 works "as P5B's 275 does on the data lane". But 275 covers only `Unknown` (P5B:346). A `Denied` right on the data lane is 253, and the two have different exits.
- IR-22 (P01_lead.md:158) requires that "Each refusal has exactly one effect state and one exit". An agent branching on exit 3 vs exit 7 will act differently for one fact.

**Minimal fix.** Pick one owner for matdb-pack rights refusals. The natural choice is 548, since P5A owns the matdb lane. Then:
- re-point P5B FX-DATA-RIGHTS-02, the 253 example and F.2 to 548;
- narrow 253 to non-matdb data-lane sources.

Also choose one exit for the shared rights-denied condition, and reword P5A:873 so it says that 253 (Denied or ungranted) and 275 (Unknown) are the data-lane analogues.

---

## Medium

### FE5-03 (medium): 255 merges the licence axis and the confidentiality axis, and duplicates P2's 211/212

**Where:** P5B.md:292–293, 336 and 1523; F.3.

**Quoted text:**
- P5B:336: "`RestrictedSourceLeak` | 7 | A grant denies `CacheForReuse` or redistribution for an ancestor (EC3 terms, `E318`), or a `ConfLabel` compartment or restriction (`Tenant(t)`, `Cbi{source}`) blocks the flow into a public/gym bundle or reuse cache".
- P5B:292–293: "a `Tenant(t)` compartment refuses a public export (`FCONC-REF-255`)".

**What is wrong:**
- ADR-DATA-02 and IR-15 make confidentiality a separate axis from licence rights. P5B:96–97 says "Confidentiality is not a licence obligation; it travels in P2 §7's product `ConfLabel`", and P5B:1399–1400 says it again. Yet one code covers both a licence-grant denial and a `ConfLabel` flow violation.
- P2 already owns the `ConfLabel` flow refusals:
  - 211 `ConfidentialityDowngrade` (exit 7);
  - 212 `CbiField` exposed (exit 7).

  The sources are P2.md:276, 1334 (NL-7 → 211, 212, 408), 1358 and 1876–1877. A Tenant- or CBI-labelled flow into a public bundle therefore has two codes (IR-22).

**Minimal fix.**
- Restrict 255 to the licence branch: a grant denies `CacheForReuse` or redistribution.
- Route `ConfLabel` flows to P2's 211 or 212.
- Edit P5B:292–293, 336, 1523 and F.3 to match.

### FE5-04 (medium): 252 is keyed on a licence tier, which "no guard reads", and overlaps 275

**Where:** P5B.md:333 and 1520.

**Quoted text:** "`UnratifiedReviewTierExport` | 3 | Exporting a `T2ReviewPending` dataset before `terms_sha256` ratification; its redistribution rights are still `Unknown`".

**What is wrong:**
- The trigger is a `LicenceTier` value. But P5B:179 says "catalog summary only … no guard reads it", P5B:98–99 says "no guard reads them", and P5B:1399 says "no guard reads a tier".
- The condition it actually describes, a redistribution right that is still `Unknown`, is exactly 275 `RightUnknownForOperation` (P5B:346). That makes two codes for one condition (IR-22).

**Minimal fix.**
- Re-key 252 on the met right for the export operation, or retire 252 into 275. Keep its register row as "withdrawn, see 275", as 811/815 do.
- Drop the tier from the trigger.

### FE5-05 (medium): 810 is a capacity-basis refusal outside the canonical set 166/171/162 (IR-26 L3)

**Where:** P5B.md:993 and 1547.

**Quoted text:** "`ImplicitCapacityUnitBasis` | 3 | At ingest, a capacity disclosure lacks an explicit clinker-vs-cement product or capacity kind (`E219`). … Populate a full P2 §8.7 `CapacityMeasure`".

**What is wrong:**
- IR-26 L3 (P01_lead.md:162) says: "Capacity refusals 166, 171 and 162 are canonical".
- P2's 166 `CapacityBasisUnstated` already covers "capacity without a `CapacityMeasure`, a measure of another product or kind" (P2.md:1350–1351, 1855).
- 810's condition, missing product or kind, and its remedy, populating a `CapacityMeasure`, are 166's.
- P5B withdrew 811 for exactly this reason (P5B:994: "one condition, one code; IR-22") but left 810 live.

**Minimal fix.** Withdraw 810 into 166, in the same way as 811 (reserved row, "emit 166 at ingest"). If an ingest-time distinction is truly needed, state the condition that 166 does not cover.

### FE5-06 (medium): `LaneDataView` is a second lane type, contrary to IR-08

**Where:** P5B.md:174, 177, 263 and 376.

**Quoted text:**
- P5B:263: "`pub struct LaneDataView { // P2 §10's LaneStatus plus the data-lane fields (IR-08)`".
- P5B:376: "`fconc forecast lanes [--json]` — emits a `LaneDataView` per lane and forecaster version".

**What is wrong:**
- IR-08 (P01_lead.md:144) says: "There is one lane type … The type is `LaneStatus` … and §33.4's fields are carried in it."
- P2.md:1035 marks the place where they go: "`LaneStatus {…} // P5B §33.4 adds the data-lane fields`".
- P2.md:1103 says "`lanes --json` returns `LaneStatus` rows".

P5B instead defines a wrapping struct and makes the verb emit it. The result is two types and two JSON shapes for one verb.

**Minimal fix.**
- Delete `LaneDataView`.
- List its fields as `LaneStatus` fields owned by §33.4 (P2 §10.4).
- Make P5B:376 say "emits a `LaneStatus` row".

### FE5-07 (medium): the §33.9 lane table calls RL-CON-01 and RL-CON-02 "Primary skill candidate", contrary to IR-19 and P5B's own rule

**Where:** P5B.md:406–408.

**Quoted text:**
- RL-CON-01: "**73–165** … / stress **60** | Primary skill candidate (pending `GATE-DATA-RHO-01`)".
- RL-CON-02: "**104–244** … / stress **40** | Primary skill candidate + twin spatial check".
- RL-CON-03: "**42–95** | Primary price-index lane".

**What is wrong:**
- IR-19 (P01_lead.md:155) says "RL-CON-01 is planned `DescriptiveOnly{InsufficientEvidence}`".
- P2.md:1076–1079 says "RL-CON-01's planning lower bound 73 < 117, so … it classifies `DescriptiveOnly{InsufficientEvidence}`".
- P7_lead.md:76 says "Public lanes start `DescriptiveOnly{InsufficientEvidence}`".
- P5B's own rule (P5B:481–483) says "A lane whose lower bound misses `n_req` (117 at `α_i`) is `DescriptiveOnly` with `InsufficientEvidence`".

Recomputing gives n_req = ((z₀.₉₉₁₆₇ + z₀.₈)/0.3)² = 116.3 → 117. Against that, the lower bounds are 73, 104 and 42, all below 117. So all three lanes are `DescriptiveOnly{InsufficientEvidence}` at preflight. The status column claims a candidacy that the plan's own preflight denies.

**Minimal fix.** For RL-CON-01/02/03, set the Status column to "`DescriptiveOnly{InsufficientEvidence}` at preflight (LB < 117); primary-lane registration kept; re-classified only by GATE-DATA-RHO-01 / GATE-FCST-SIZE-01". The roles "primary" and "twin spatial check" can stay as roles.

### FE5-08 (medium): GATE-PERF-TWIN-01 gives national plant-day flows a 1 s / 10⁴-node budget, but P5A sizes the national solve at 4.3×10⁴ nodes and 60 s

**Where:** P5B.md:1218–1219 and 1579.

**Quoted text:** "`fconc-solve::netsimplex` solves national plant-day flows in `≤ 1 s` at `10⁴` nodes".

**What is wrong.** P5A's solver budgets cover two different cases (P5A.md:731–732):
- H-NS-SCALE-A (M1) is the 1 s at 10⁴ nodes and 10⁵ arcs budget. It is a single-core lifted network-simplex budget, not a national one.
- The national solve is H-NS-SCALE-B (M2): "warm-started multi-product national solve, 4.3 × 10⁴ nodes, 1.25 × 10⁶ arcs: ≤ 60 s".

The M2 twin gate therefore claims either:
- a national graph 4.3× smaller than P5A's; or
- a 60× tighter time budget for the same graph.

**Minimal fix.** Make GATE-PERF-TWIN-01 cite H-NS-SCALE-B for national plant-day flows (≤ 60 s at 4.3×10⁴ nodes and 1.25×10⁶ arcs). Otherwise, state the smaller graph the twin uses and why it is national.

### FE5-09 (medium): FrankenSim is run in an Oracle posture the plan does not allow

**Where:** P5A.md:594–595 and 1051–1052.

**Quoted text:**
- 594–595: "GATE-MATDB-01 at M1 compares FC's reader with frankensim's own compiler at the P-9 pin, run in the oracle closure (`oracle/fsim-matdb/`)".
- 1051–1052: "At M1 the reference is frankensim's own `xtask matdb-pack` at the P-9 pin, run in the oracle closure".

**What is wrong.** Every place that defines FrankenSim's posture excludes this use:
- P5A:185–186: "FrankenSim is never Consume. It is Lift …, Data, Worker and Pattern." Oracle is not among the permitted postures.
- The Oracle posture row (P5A:182) does not list it: "HiGHS; fsci; fnx-algorithms; SciPy; frankenlab".
- Neither does the oracle closure row (P5A:200): "HiGHS, fsci, fnx-algorithms, SciPy, NetworkX".
- INV-SUB-6 (P5A:359) says "No frankensim crate appears in any FC Cargo closure except worker-fsim's", and 518 `FrankenSimLinked` (P5A:388) enforces it.

If `oracle/fsim-matdb/` builds frankensim's xtask, it is an FC Cargo closure containing frankensim crates.

**Minimal fix.** Either:
- add an Oracle posture to the FrankenSim posture line and to the oracle closure row, and state that `xtask matdb-pack` runs as a pinned binary in frankensim's own checkout (no FC Cargo closure), so INV-SUB-6 holds; or
- add a named INV-SUB-6 exception for `oracle/fsim-matdb/`, with its own 518 carve-out.

### FE5-10 (medium): `fconc-fsim-worker` has an M1 cell that is not a maturity level, so P7 and P5A disagree on whether the crate exists at M1

**Where:**
- P5A.md:588 and 607–608.
- Cross-part: P7_lead.md:19, 151 and 202; PLAN_SPINE.md:385.

**Quoted text:**
- P5A:588: "`fconc-fsim-worker` | none | oracle adapter: frankensim's `xtask matdb-pack` at P-9 | AP: the worker".
- P5A:607–608: "M2 adds … the worker crate `fconc-fsim-worker`".
- P7:151: "WP-08 | … | `fconc-materials`, `fconc-fsim-worker` (`workers/fsim/`) | M1".
- P7:19: "GATE-MATDB-01 at M1 runs through the oracle adapter, not the M2 `fconc-fsim-worker`".

**What is wrong:**
- ADR-ATLAS-06 (P5A:548) allows only `DeclaredInterface | ToyFixture | IndependentVerifier | AdmittedProduction`. The M1 cell "oracle adapter" is none of these, so `check-atlas-dag` cannot evaluate an M1 edge to the crate.
- The crate is introduced at M2 (P5A:607–608; spine:385 "worker … M2"), yet it has an M1 row.
- P7 WP-08 puts the crate in an M1 work package, which recreates the "M1 matdb parity needing the M2 worker" edge that FX-ATLAS-DAG-01 must refuse (P5A:1771). P7:19 says the opposite.

**Minimal fix.**
- Set the M1 cell to "none (GATE-MATDB-01 uses the oracle reference, FE5-09)".
- Move `fconc-fsim-worker` out of WP-08 into an M2 work package in P7.

### FE5-11 (medium): the retired licence-tier ladder is still described as the governing control

**Where, in my files:**
- P5A.md:136, 318 and 573.
- P5B.md:72.

**Where, cross-part:**
- PLAN_SPINE.md:380;
- P7_lead.md:29, 149 and 186.

**Quoted text:**
- P5A:318: "Third-party licences stay real and stay gated. … §33's tiers T1–T4 govern them."
- P5A:136: "parses untrusted downloads behind the licence tiers (§33)".
- P5A:573: "non-agent OS account; licence tiers; exchange files into main".
- P5B:72: "Replaced by `fconc-materials::licence_screen` + `fconc-ingest` T1–T4 provenance DAG firewall."
- P7:29: "behind licence tiers T1–T4".
- P7:186: "Licence and CBI firewall, tiers T1–T4".

**What is wrong.** ADR-DATA-02 (GPR A16) makes the per-operation `SourceRights` matrix plus `LicenceObligations` the normative control. The tiers are a "summary column" that "no guard reads" (P5B:98–99, 179, 1398–1399). These lines present the one-dimensional ladder as what gates data. That is the retired concept the brief lists.

**Minimal fix.**
- Replace "licence tiers (T1–T4)" with "per-operation `SourceRights` and `LicenceObligations` (§33, ADR-DATA-02); tiers are a summary column" in P5A:136, 318 and 573, and in P5B:72.
- Ask the owners of the spine and P7 to make the same edit.

---

## Low

### FE5-12 (low): FA exit facts cite an unpinned working tree on two different dates, and two line ranges

**Where:** P5A.md:1133–1135, 1258–1259, 1375–1376, 1400 and 1410–1411. The pin itself is at P5A.md:68.

**Quoted text:**
- 1133: "FACT (FA working tree, 2026-11-28; GPR A19 read the same files at `f32c64a6`)", then 1135: "`exit_codes.toml:31-34`".
- 1258–1259: "FACT at FA `1a8b673b9`, or at FA `3b22d3de6` where marked "wt" (the working tree, read 2026-11-29). The bridge's pin decides."
- 1400: "`exit_codes.toml:31-33`, wt".

**What is wrong:**
- The pin is `1a8b673b9` (P5A:68). The exit-4 meaning, and the FA-REF examples (1375–1376, 1410–1411), are cited "at the FA working tree" with no rev in §35.1.
- The wt is dated 2026-11-28 in one place and is `3b22d3de6` read 2026-11-29 in another.
- The same fact cites lines 31-34 and 31-33.

By the plan's own rule ("the bridge's pin decides"), a fact read only at the wt is not yet backed by the pin.

**Minimal fix.**
- Cite the exit-4 row and the FA-REF examples at `1a8b673b9`, or mark them "wt `3b22d3de6`, 2026-11-29, re-verify at pin".
- Unify the line range.

### FE5-13 (low): P5A restates the integer grammar without P2's "no `-0`", and the regex accepts "-0"

**Where:** P5A.md:1597–1598, 1606–1607 and 1638.

**Quoted text:**
- "a JSON string matching `-?(0|[1-9][0-9]*)`".
- "The grammar also excludes whitespace, an exponent and `+`".

**What is wrong:**
- `re.fullmatch(r"-?(0|[1-9][0-9]*)", "-0")` is True (recomputed). P2 ADR-UNIT-14 (P2.md:420–421) adds "no `-0`" outside the regex, and P2's FX-WIRE-INT-01 (P2.md:453) refuses `-0` and `007`.
- P5A's list of exclusions drops `-0`.
- FX-WIRE-MCP-02 adds "+1", "1e3", " 1" and a duplicate key, but does not name `-0` or `007` for the sidecar leg.

**Minimal fix.**
- Write the grammar as `0|-?[1-9][0-9]*`, or add "and `-0`" to P5A:1606.
- Add `"-0"` and `"007"` to FX-WIRE-MCP-02's sidecar cases.

### FE5-14 (low): KAT-20 says the m → 1 limit "is approached from below", but the values are above it

**Where:** P5A.md:950–951.

**Quoted text:** "The m = 1 limit is ln 25 = 3.21888 D₀·yr, and it is approached from below: m = 0.999 gives 3.22406 and m = 0.9999 gives 3.21939".

**What is wrong.** Recomputed with Θ(m) = (25^(1−m) − 1)/(1 − m):
- Θ(0.999) = 3.224062 and Θ(0.9999) = 3.219394. Both are greater than ln 25 = 3.218876, and Θ falls as m rises.
- So the values approach the limit from above, while m approaches 1 from below.
- The numbers are right; the sentence reads as the opposite.

**Minimal fix.** Write "approached from above as m → 1⁻".

### FE5-15 (low): BET-OBS-1's 2× claim cannot be falsified by the gate it names

**Where:** P5B.md:1236–1238 and 1612.

**Quoted text:** "`EvidencePlan` acquisition achieves at least twice the regret reduction per dollar of equal-cost random acquisition (falsified by `GATE-OBS-01`)".

**What is wrong.**
- GATE-OBS-01 passes when "the paired lower bound at `α = 0.05` is above 0" (P5B:1202).
- The same statistic is shared with P4 GATE-GYM-VOI-01 (P4.md:1088), which also uses LB > 0.
- A true ratio of 1.1× passes GATE-OBS-01, so the gate cannot falsify "≥ 2×".

**Minimal fix.** Do one of the following:
- give BET-OBS-1 its own registered test (paired lower bound on the regret-per-$ ratio ≥ 2, or on log-ratio ≥ ln 2);
- reword the bet as "beats random (GATE-OBS-01); a 2× ratio is reported, not gated".

### FE5-16 (low): GATE-TWIN-LANE-01 and 806 hard-code CRPS, but P2 registers RL-CON-01/02 under QuantileScore

**Where:** P5B.md:989 and 1178–1180.

**Quoted text:**
- 1180: "by its registered proper score (CRPS over full predictive distributions)".
- 989: "Pass 12-month first-print CRPS admission".

**What is wrong:**
- P2 §10.5's lane table registers RL-CON-01 and RL-CON-02 as `QuantileScore` (P2.md:1053–1054).
- P2.md:1065 says "a bare quantile set scores `QuantileScore`".
- P5B:373 and 489 themselves say "CRPS only when integrated over a full predictive distribution".

Naming CRPS in the gate and in the remedy text conflicts with the lane's registered score.

**Minimal fix.**
- Say "by the lane's registered proper score (P2 §10.5)".
- Make 806's remedy read "Pass 12-month first-print `TwinAdmission` under the registered score".

### FE5-17 (low): F.5 denies EC3 non-commercial internal analysis, but the stated EC3 terms deny only commercial use, caching and redistribution

**Where:** P5B.md:1456.

**Quoted text:** "InternalAnalysis (non-commercial purpose) | … | D on free tier; P on a licensed tier".

**What is wrong.** Every other statement of EC3's terms lists commercial use, caching and redistribution, and none bans non-commercial analysis:
- P5B:47: "EC3 which bans commercial use, caching for reuse and redistribution";
- P5B:105: "EC3's terms deny caching for reuse and redistribution";
- P5B:1408: "EC3 bans commercial use & caching on free tier and resale/redistribution on all tiers (`E318`)".

The cell either overstates the grant, or records a term that the text never states.

**Minimal fix.** Set the cell to G on the free tier, so that only `CommercialAnalysis`, `CacheForReuse` and redistribution are D. Otherwise, cite the E318 clause that bars non-commercial internal analysis.

### FE5-18 (low): INV-TWIN-3 still names the retired "identifiability classes"

**Where:** P5B.md:946.

**Quoted text:** "agents see posterior summaries and identifiability classes, never the hidden `WorldDraw`".

**What is wrong.** P5B:824 says "`IdentifiabilityClass {Identified, Constrained, PriorDominated}` is retired (GPR A02): three fields replace it" (IR-20). INV-TWIN-3 still describes the agent view in terms of the retired class.

**Minimal fix.** Replace "identifiability classes" with "the three identifiability fields (`DataIdentifiability`, `PosteriorContraction`, `EmpiricalCalibration`)".

---

## Arithmetic recomputed (`python3 -I`): every figure below matches the plan

| Item | Recomputed |
|---|---|
| KAT-6 erfc | 0.20813 / 0.37344 |
| KAT-20 Θ (m = 0, 0.5, 1) | 24 / 8 / 3.218876, with C/Cs 0.19890 / 0.02607 / 0.00045 |
| KAT-20, m = 0.999 and 0.9999 | 3.224062 / 3.219394 |
| KAT-21 | 4.8 → 0.00407 |
| KAT-2 | 0.784799 / 1.091928 |
| KAT-12 | 2.038003 |
| KAT-18 | 2.0221 (−0.0159) |
| KILN-04 | 1.8342 |
| KAT-19 | ΔrH 100.591, heat 0.120047 GJ/t, CO₂ 0.052522 t/t |
| H-3 | 555.63 / 544.71 kg/t |
| petcoke | 3,386.6 kg/t |
| KAT-15 | 1.0072 |
| RRSB P80 | 59.6 / 65.2 / 75.1 / 84.2 |
| SOLVE-01 | 0.905 / 0.366; certificate bound 0.299% |
| SOLVE-02 | 0.991 / 0.584 / 0.079 |
| SOLVE-03 | 0.962 / 0.616 / 0.219 / 0.048 |
| Clopper–Pearson (CP) n = 50 uppers | k = 33 → 0.7879; k = 34 → 0.8048; k = 40 → 0.8997 |
| FQ-IFACE | 0.5987 / 0.1285 / 0.669 |
| PX-SEAM-02 | 0.377378 lb = 171.18 g |
| 10⁹ st | 907184740000000000000 µg (> u64::MAX) |
| ⅓ st | off the µg lattice |
| 5% wet | 1/19 dry |
| 2^53 at each scale | 9,007 t / 90.07 MJ / $9.007e9; float(2^53 + 1) = 9007199254740992 |
| CP 0/200 and 1/200 | 1.4867% / 2.350% |
| zero-error n for 0.5% | 597.65 → 598 |
| recall LB 190/200 | 0.9167 |
| coverage CIs, 45/50 and 36/40 | 0.801–0.960 / 0.786–0.965 |
| Monte Carlo SE | 0.0095 |
| Chapman | 199.0 / 142.7 / 328.1 |
| IdentityEvidence | 0.78 / 0.6662 / 0.879; retired formula 0.9190665 / 0.6321206 |
| α_i | 0.00833 (family-wise error rate, FWER, 0.0731) |
| n_req | 116.3 → 117 |
| MAPE | 6.76% |
| CO₂/clinker | 0.850 − 0.527 = 0.323 |
| collapse fixture | EV 9.6, tail 2.0, regret 2.04% |
| H-NS-SCALE-B timings | 45 / 15 min |
| F.1 tiers | 198 rows |
| FA catalog | 157 rows |

## Checked, no defect found

- **Retired concepts.** Each is marked retired or withdrawn in P5A/P5B and not used as live:
  - MassLb (569, P5A:1154, 1168, 1318);
  - FMT-FA-CAP-1 (merged into FMT-FACAP-1, P5A:1209, 1865);
  - 811 and 815 (withdrawn, P5B:994, 998);
  - 801, now `NonIdentifiedBarePoint`;
  - the duplicate §34 identity formula (FX-TWIN-CONF-01 keeps its wrong values only);
  - shrinkage as identifiability (`PosteriorContraction` is diagnostic only, INV-TWIN-7);
  - the literal serde allowlist (ADR-SUB-12).
- **JSON integers above 2^53.** No JSON example in my files sends an exact integer as a number.
- **First print outside ArchiveAvailability.** The ten-year first-print prerequisite is struck (P5B:76, 474); 278 refuses a planted claim.
- **Refusal tables.** In both P5A (72 codes) and P5B (40 codes), each code's name and exit agree between the §-table and the PART-REGISTERS row (scripted check).
- **Cross-references.** These match their owning registers: 162/166/171/175/211/212/219/222/239/240/241/243 (P2), 711/714–716 (P3C) and 771 (P3C).
- **Outbox states and identity evidence.** These agree with P2:
  - P2 ADR-LEDGER-06 outbox states, with P5A ADR-FAB-06 as the refinement (P2.md:1476–1479);
  - GATE-ID-CAL-01 thresholds;
  - Tier A ≥ 0.90 from ≥ 2 clusters.
- **Atlas counts.** M2 main grows 12 → 20 crates plus `fconc-mcp`, consistent with spine §S8.
- **Other atlas edges.** Apart from FE5-01 and FE5-10, no unsatisfiable edge was found. The M0 sealer reaches world, gym and solve only through DI traits, and the M0 projection check is `fconc-verify`'s rebuild.
