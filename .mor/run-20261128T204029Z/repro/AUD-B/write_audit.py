"""Emit .mor/run-20261128T204029Z/audit/AUD-B.jsonl (auditor cc_2). Usage, from the project root:
python3 -I -B .mor/run-20261128T204029Z/repro/AUD-B/write_audit.py"""
import json, os, datetime

RUN = "20261128T204029Z"
OUT = os.path.join(".mor", "run-" + RUN, "audit", "AUD-B.jsonl")
TS = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
R = ".mor/run-20261128T204029Z/repro"
PT = ("python3 -I -B %s/AUD-B/p02copy/power_tables.py > %s/AUD-B/power_tables.rerun.out (unmodified copy of repro/P02/power_tables.py); "
      "diff against repro/P02/power_tables.out: byte-identical" % (R, R))
MIS = ("python3 -I -B %s/AUD-B/p02copy/mis_rho.py planning/research/R6_samples/USGS-MIS/mis-202608-cemen.xlsx > %s/AUD-B/mis_rho.rerun.out; "
       "diff against repro/P02/mis_rho.out: byte-identical" % (R, R))
PPI = ("python3 -I -B %s/AUD-B/p02copy/ppi_statcan_rho.py planning/research/R6_samples/BLS-PPI/bls_ppi_v1_2025_2026.json "
       "planning/research/R6_samples/STATCAN-CEMENT/statcan_23100216_cement_tonnes_latest24.json > %s/AUD-B/ppi_statcan_rho.rerun.out; "
       "diff against repro/P02/ppi_statcan_rho.out: byte-identical" % (R, R))
EP = ("python3 -I -B %s/AUD-B/p02copy/eproc_iut_check.py > %s/AUD-B/eproc_iut_check.rerun.out; diff against repro/P02/eproc_iut_check.out: "
      "byte-identical" % (R, R))
AC = ("python3 -I -B %s/AUD-B/audb_checks.py planning/research/R6_samples/USGS-MIS/mis-202608-cemen.xlsx > %s/AUD-B/audb_checks.out" % (R, R))
AC2 = "python3 -I -B %s/AUD-B/audb_checks2.py > %s/AUD-B/audb_checks2.out" % (R, R)
AC3 = "python3 -I -B %s/AUD-B/audb_checks3.py > %s/AUD-B/audb_checks3.out" % (R, R)
VS = ("python3 -I -B %s/AUD-B/morccopy/verify_samples.py planning/research/R6_samples > %s/AUD-B/verify_samples.rerun.out; "
      "python3 -I -B %s/AUD-B/morccopy/verify_samples2.py planning/research/R6_samples > %s/AUD-B/verify_samples2.rerun.out; "
      "python3 -I -B %s/AUD-B/morccopy/geo_match.py planning/research/R6_samples > %s/AUD-B/geo_match.rerun.out" % (R, R, R, R, R, R))
DR = ("python3 -I -B %s/AUD-B/morccopy/dr_recompute.py > %s/AUD-B/dr_recompute.rerun.out; diff against repro/mor_c/dr_recompute.out: "
      "byte-identical" % (R, R))

recs = []


def add(cid, outcome, corrected, evidence, execution, resolution, alternative, independence, uncertainty, impact):
    recs.append({
        "run_id": RUN, "audit_id": "AUD-B-" + cid, "claim_id": cid, "auditor": "cc_2", "outcome": outcome,
        "corrected_statement": corrected, "evidence_inspected": evidence, "execution_performed": execution,
        "resolution_analysis": resolution, "alternative_or_defeater_check": alternative,
        "independence_assessment": independence, "remaining_uncertainty": uncertainty, "decision_impact": impact,
        "audit_timestamp_utc": TS})


add("C028", "VERIFIED",
    "Honest skill scoring on the issuer cement volume and price lane (RL-CON-05) is infeasible within a 24-36-month program at any "
    "registered delta <= 0.3 SD. R6's sketch gives 9.4-16.8 effective observations per year and 9.2-16.5 years to n = 155 (R6 §5.2; E327). "
    "Recomputed with k = 4 issuers (only Amrize FACT; R6:591), 2 measurands (r = 0.3) and 10.67 resolved quarters by M36 (registration "
    "from M3, 1-month lag), the MDE (one-sided alpha_1 = 0.025, power 0.8) is 0.48 / 0.67 / 0.97 SD for the paired (rho, phi) sets "
    "(0.3, 0) / (0.5, 0.2) / (0.8, 0.4); rho alone at phi = 0 gives 0.48 / 0.55 / 0.64. With all correlations zero it is 0.30 SD; for "
    "Amrize alone 0.69-1.06 SD (phi 0-0.4). Time to delta = 0.2 (n = 197) is 15-64 years (k = 4) or 32-75 years (k = 1). This restates "
    "the existing calibration-only posture (R6:634; AGG-R1:737).",
    "MOR_CASE rows E086, E220, E221, E325, E327; R6:587-594 (lane table), R6:596-630 (§5.2), R6:634; AGG-R1:731-737; "
    "repro/P02/power_tables.py read in full; power_tables.out §B1-B3, §E.",
    PT + "; " + AC + " (block [C028], rho and phi separated).",
    "Deductive contract. Premises: lane counts and lags (R6:591, E325) and the n_eff/MDE formulas are stated and standard. The derivation "
    "reproduces every figure. The countermodel (a measured n_eff high enough for MDE <= 0.2 by M36) is ruled out even by the "
    "zero-correlation best case (0.30 SD). Correction: the statement attributes 0.48/0.67/0.97 to rho = 0.3/0.5/0.8, but P02's sets also "
    "move phi 0/0.2/0.4. The infeasibility verdict is conditional on a realistic delta of at most ~0.3 SD.",
    "Effects above ~0.5 SD would reopen the lane; the only measured effect on a public lane is a toy MIS forecaster at 0.137 SD "
    "(mis_rho.out [4]), not an issuer measurement. More disclosing issuers: R6:591 names four, three FACT[U]; M&A breaks shorten series. "
    "NONE_IDENTIFIED_AFTER_BOUNDED_CHECK beyond these.",
    "Same code path re-run plus my own recomputation of the rho/phi grid. The R6 digest and the P02 recalculation share R6's inputs, so the "
    "two independence groups are one data source.",
    "Issuer membership beyond Amrize is FACT[U]; issuer loss-differential rho and phi are unmeasured; P02 uses n = 197 (alpha_1 = 0.025) "
    "while the siblings use n = 155 (alpha = 0.05).",
    "Confirms the issuer lane as calibration-only. It cannot gate the wedge or carry a skill claim in the program. No plan change.")

add("C029", "PARTIALLY_SUPPORTED",
    "Within a 24-36-month program a pre-registered real-world skill count can be reached, if at all, only on the USGS MIS district lane "
    "(RL-CON-01), possibly the destination lane (RL-CON-02, not recomputed), under low rho_d and phi, or on operator/tenant data. The PPI "
    "family does not reach n = 155 by M36 even under R6's own sketch (18-36 effective observations per year; 49-98 by M36 from M3). Under "
    "P02's parameters MIS reaches delta = 0.2 SD only at ~M34 mid-case (fixed-n), and delta = 0.1 nowhere. Company-level management "
    "improvement cannot be confirmed from free public data within the horizon (C031; issuer lane C028). Sim receipts under the forestry "
    "pattern are family-conditional (E075).",
    "MOR_CASE rows E075, E086, E203, E241, E298, E327, E363; R6:587-637; power_tables.out §B1-B4, §E. DR:267 not re-read.",
    PT + "; " + AC + " (block [C029]: PPI under R6's parameters).",
    "Deductive contract. The necessary-condition core holds: no free lane observes plant- or company-level outcomes (E298, C031), and the "
    "sim receipt is family-conditional (E075). Two premises fail as written. First, the PPI family is listed as a lane that can reach a "
    "count, but R6's own table gives 4.3-8.6 years to 155. Second, the MIS rate of 46-163 per year is R6's assumed-rho figure; C077 "
    "corrects it to 30-311. E241 is cited for the 28-day lag, but that row states the ACI acceptance rule, not the test age [U].",
    "An operator data partnership (OPEN-R2-09; none in evidence) would change this. The MSHA-hours lane (RL-CON-08) is an activity "
    "covariate, not a skill outcome (R6:633). NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for another free lane with company-level outcomes.",
    "Derivation from case rows and R6's digest; my check uses R6's own figures, so it shares the source.",
    "rho_d and phi on first-print vintages are unmeasured; the destination lane's n_eff was not recomputed.",
    "Remove the PPI family from the lanes said to carry a powered skill claim inside the program. Real-lane skill cannot gate the wedge "
    "before ~M34, even on MIS.")

add("C030", "VERIFIED",
    "Open, pivotal first-quarter question, restated. For each concrete decision family (dispatch, kiln campaign, terminal and logistics, mix "
    "and quality, commercial, capital), what is the scored unit? In sealed simulation, what are the CRN paired-difference parameters "
    "(load-level paired SNR s_L, within-season paired correlation rho_p, effect heterogeneity tau, unpaired/paired variance ratio), and "
    "what n do they imply per registered delta? For real lanes, what is the day-level ICC? A unit shorter than ~4 weeks cannot contain its "
    "own 28-day strength outcomes, so it needs a registered continuation or mark (E069). E081's 283/343/681 (SD $3/t) and 785/951/1,891 "
    "(SD $5/t) are paired observations per condition at alpha = 0.05, request 1 and request 10, for a $/t example, not 'paired requests'.",
    "MOR_CASE rows E069, E072, E081, E084, E086, E241; R2:153-163 (finding 19), R2:452 (Pour 2-6 weeks), R2:772 (OPEN-R2-02), R2:777 "
    "(OPEN-R2-07); AGG-R1:668-691.",
    AC + " (block [C070] reproduces 283 one-sided at i = 1 and 343 two-sided at i = 1); 681 two-sided at i = 10 reproduced in the same block.",
    "Question contract. It is pivotal because it sets the compute and sealed-world budget per confirmation. The answer would change unit and "
    "season design. The cheapest step, a sealed dispatch pilot, is feasible before any request. It is still open: C071 gives thresholds, "
    "not measurements, and no gym code exists. The premises are accurate apart from the 'paired requests' label.",
    "C071 shows the sim measurand should be the paired-difference structure, not the raw within-day ICC. The question's own resolution "
    "already includes rho_p. NONE_IDENTIFIED_AFTER_BOUNDED_CHECK otherwise.",
    "Restates case rows; my recomputation of the E081 numbers is independent arithmetic on the same formula.",
    "All parameters are unmeasured until the pilot runs.",
    "Keep it as the open first-quarter question, and add tau and the variance ratio to the pilot measurands (C085 G2).")

add("C031", "VERIFIED",
    "No free North American source examined gives plant-level cement or clinker output. USGS MYB/MIS publish districts only (E225). GHGRP "
    "subpart-H clinker and cement production are CBI (E275), and RY2024 is unpublished (E273). MSHA's quarterly file for active cement ids "
    "has COAL_PRODUCTION = 0 in all 1,853 rows (E281). StatCan 16-10-0042 ends at 2017-03 (E319). The ECCC GHGRP and NEI samples carry "
    "emissions fields only. The only national plant-level capacity list (the ACA Plant Information Summary) is paid (E298, E325). Some "
    "issuer disclosures give partial capacity figures (e.g., E220).",
    "MOR_CASE rows E220, E225, E273, E275, E281, E298, E302, E319, E325; R6:61-66; headers of "
    "R6_samples/ECCC-GHGRP/eccc_ghgrp_facility_naics327310_2004_2024.csv and R6_samples/EPA-NEI/nei2023_facility_naics327310_NOX_SO2_Hg.csv.",
    VS + "; header reads with head -1 | tr. Results: ProdQ 1,853 rows with 0 nonzero; PUB_DIM_FACILITY 2024 = '[]'; 16-10-0042 "
    "2004-01-01 to 2017-03-01; no production column in ECCC or NEI.",
    "Observation contract. Source fidelity was checked against the samples for E273, E281 and E319. CBI status (E275) and the ACA paywall "
    "(E325) are R6 digest rows that I did not re-fetch.",
    "State emission inventories or Title V permit files may carry kiln process throughput [U, not examined]. EIA-923 covers fly ash, not "
    "cement (E304). The 'NEI throughput fields' in the claim's own check are absent from the NEI sample.",
    "Re-run of the case parsers on the same files (same path); the digest rows depend on R6.",
    "State-level throughput sources are unexamined. Low otherwise.",
    "Confirms that plant outputs must be modelled (C034). No change.")

add("C032", "VERIFIED",
    "A free national identity and location layer for cement exists. MSHA lists 96 active cement mine ids (83 Facility, 11 Surface, "
    "2 Underground), all with lat/lon, across 34 jurisdictions (33 states and PR) (E300). FRS/ECHO is a partial crosswalk: 72 of 91 "
    "subpart-H ids appear in ECHO GHGIDs (E307), and key-based TRI/NEI links are given in E313. MSHA and NEI match geographically, with "
    "63 of 84 Facility ids within 2 km (E312). USGS MIS gives monthly district and destination control totals at about a 75-day lag "
    "(E209, E329; R6:587-588). GHGRP RY2023 gives 91 subpart-H facilities' CO2 (E274). Counts differ by source and basis: 93, 91, 84, 97 "
    "and 101 (E299). Dated controller spells and the weekly refresh rest on R6's digest (E302); the controller-history file is not sampled.",
    "MOR_CASE rows E209, E274, E299-E302, E307, E312, E313, E328, E329; R6:587-588.",
    VS + ". Results: 201 ids; 96 Active; 96 with lat/lon; 34 jurisdictions; 72 of 91; 63/73/77 within 2/5/10 km; RY2023 364 rows, "
    "91 facilities, CO2 65,269,611 t.",
    "Observation contract: every sampled count reproduces exactly.",
    "Reproduction passed, so the alternative is a basis error. E312 notes R6's reverse match uses all 96 active ids (70/81), a different "
    "basis. NONE_IDENTIFIED_AFTER_BOUNDED_CHECK.",
    "Same parsers on the same files (same path). No external re-fetch.",
    "The terminal universe ('several hundred', E328) has no single source; controller spells are not sampled.",
    "Supports W-1's entity layer (C049). No change.")

add("C033", "PARTIALLY_SUPPORTED",
    "Ready-mix can be counted from free data, but no sampled free list is complete. CBP 2023 counts 6,356 establishments and QCEW 2026Q1 "
    "5,893 private units (E309). 1,828 of 2,111 (86.6%) private ready-mix county rows are suppressed (E310). The only establishment list "
    "actually sampled, OSHA ITA CY2024, has 1,139 filers with >= 20 employees (E309). R6's frame design names further free lists that "
    "were not sampled: ECHO/FRS records with NAICS 327320 or SIC 3273, NPDES stormwater coverages for SIC 3273, NRMCA certified plants, "
    "OSM/Overture places and SEC filers' plant lists. It expects their union to cover 60-75% (HYPOTHESIS; R6:559-566). The ~6,800 "
    "figure is an industry estimate that DR says Cemex cites (E224); that it is 'quoted in a filing' is [U].",
    "MOR_CASE rows E224, E307, E309, E310; R6:98, R6:109, R6:559-570; ECHO-327310 sample (50 rows also coded 327320).",
    VS + ". Results: CBP 327320 = 6,356; QCEW US private 5,893 (102,494 jobs, $1,485/wk); 1,828 of 2,111 suppressed; OSHA ITA "
    "327320 rows = 1,139; ECHO 327310 rows with a 327320 code = 50.",
    "Observation contract. Every count reproduces. 'The best address frame, OSHA ITA' is not established: ECHO already holds ready-mix "
    "yards (50 in the 327310 query alone), and R6 itself plans ECHO/FRS-327320 and NPDES-SIC-3273 lists as frame components. 'Counted but "
    "not listed' should read 'counted, and only partially listable'.",
    "Defeater found: R6's own frame design names unsampled free lists that may exceed OSHA ITA's coverage.",
    "Same parsers on the same files; R6's frame text is from the same author pool as the samples.",
    "The coverage of ECHO/FRS-327320 and NPDES-3273 is unmeasured; R6's 60-75% is a HYPOTHESIS.",
    "A metro ready-mix twin can start from a capture-recapture frame (R6:559-570) instead of assuming OSHA ITA is the ceiling. This "
    "supports, and does not block, a sampled metro layer.")

add("C034", "PARTIALLY_SUPPORTED",
    "A national twin built from free data observes no plant-level cement or clinker output. Plant outputs are modelled estimates bound to "
    "district control totals: ModelledUncalibrated in general, and Derived only where a district total pins a single plant, under the "
    "mining-style classes and no-laundering ordering (E017, E019). The free layer it can carry as reported/measured is wider than 'only' "
    "the listed items: identity, location, status and ownership spells; district control totals; RY2023 facility emissions; MSHA "
    "quarterly hours and employment per mine id (E281, E300); EIA-923 8A fly-ash disposition by plant (E304); NEI facility emissions (an "
    "estimated inventory); ECCC GHGRP facility CO2 for 15 Canadian plants; and dated DOT approved-source status (E324). A national "
    "plant-by-plant ready-mix layer would be sampled plus synthetic (R6:559-570). A metro ready-mix twin needs a sampled, estimated frame "
    "or operator data.",
    "MOR_CASE rows E017, E019, E209, E225, E281, E298-E300, E304, E309, E310, E324; R6:559-570; ECCC sample (15 facilities per year "
    "2019-2024 per verify_samples2).",
    VS + " (MSHA NO_EMPLOYEES sum 11,965; ProdQ hours file present; EIA 8A totals; ECCC 15 facilities per year).",
    "Deductive contract. The derivation from C031-C033 and E019 holds for outputs. 'Can carry as measured only ...' omits several free "
    "plant-level reported series that the samples contain. 'Derived at best' is generous: output = facility CO2 / district ratio assumes "
    "plant-equals-district behaviour, a model, so it is ModelledUncalibrated unless calibrated.",
    "A paid capacity list (E325) or operator data would move parts of the plant layer up; neither is in evidence. "
    "NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for a free output source.",
    "Inference on the same case rows; the sample re-run adds direct confirmation of the extra reported series.",
    "How FrankenConcrete maps NEI (estimated) and MSHA hours (reported) to evidence classes is a design choice not yet made.",
    "The measured layer list in the twin spec should include MSHA hours and employment, EIA-923 8A and ECCC CO2. Output estimates stay "
    "modelled.")

add("C035", "VERIFIED",
    "The owner-supplied deep-research report (DR) is REPORT-grade. Its workbook is a sandbox: link that cannot be opened (E200). Verified "
    "sources contradict it on five paired points: C94 timing (E258 -> E260); DOE award status (E287 -> E288-E290); 'USGS plant lists' "
    "(E224 -> E225); the FHWA effective date (E282 -> E284); and EIA-923 fly-ash quantities (E303 -> E304). The EIA-923 point is a "
    "partial contradiction, because DR's 'no quality field' point stands. Three worked examples do not reproduce from printed inputs: the "
    "adverse cases of DR:79 and DR:81, and DR:111's $99 (E231, E233, E235). It is confirmed on national statistics, PPI, Type IL share, "
    "Amrize 9M and the GHGRP deadline (E203, E228, E213, E221, E271). MOR_CASE's summary line 'four factual statements' (MOR_CASE:645) "
    "disagrees with its own five pairs (MOR_CASE:595-600).",
    "MOR_CASE rows E200, E203, E213, E221, E224, E225, E228, E231, E233, E235, E258, E260, E271, E282, E284, E287-E290, E303, E304; "
    "MOR_CASE:576-600, 642-645.",
    DR + "; " + VS + " (PPI y/y and EIA-923 8A totals reproduce E228 and E304).",
    "Observation contract. Every paired row and recomputation is consistent. The EXTERNAL rows were not re-fetched by me.",
    "If the DR workbook were recovered, the three underdetermined examples might reproduce; it is unavailable (E200). "
    "NONE_IDENTIFIED_AFTER_BOUNDED_CHECK otherwise.",
    "Same recompute script; the EXTERNAL rows are the case-builder's fetches, independent of DR.",
    "Low.",
    "Supports C053's provenance rule.")

add("C036", "VERIFIED",
    "Data licence classes differ in ways that constrain a redistributable fixture set. US federal data are public domain, Canadian federal "
    "data are OGL-Canada, and OSM and Overture buildings are ODbL share-alike (E326). EC3 forbids storing, caching or production use on the "
    "free tier and bans redistribution on every tier (E318). matdb's compiler requires `redistribution` = `permitted` plus non-empty "
    "terms and a non-empty `license` text. It has no licence-identifier allowlist, SPDX check or non-commercial screen (0 matches in "
    "xtask/src/matdb_pack.rs and crates/fs-matdb-store/src/lib.rs at 09fa00f3 and at HEAD 6949209bd1). It admitted two CC BY-NC-ND 4.0 "
    "packs (E155), whose restriction matdb records only in prose (crates/fs-matdb/CONTRACT.md:1330 at 09fa00f3).",
    "MOR_CASE rows E153, E155, E318, E326; frankensim git show 09fa00f3:xtask/src/matdb_pack.rs:1215-1255, 1312-1324; fs-matdb-store "
    "lib.rs:525, 1007, 1060 at HEAD; both yilmaz-2026-...-wetting/manifest.tsv files.",
    "Read-only: git -C frankensim show 09fa00f3:xtask/src/matdb_pack.rs | sed -n 1215,1255p;1312,1324p; grep -ciE "
    "'noncommercial|non-commercial|nc-nd|by-nc|allowed_licen|spdx|allowlist' on the two files at 09fa00f3 and HEAD (0 each); grep of the "
    "two manifests' license/redistribution rows.",
    "Observation contract. The code anchors match E153 and the manifests match E155. EC3 and the licence regimes are case EXTERNAL/DIGEST "
    "rows, not re-fetched.",
    "SPDX does appear elsewhere in xtask (source_manifest.rs), but for the code's own source SPDX rendering, not for data packs. "
    "NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for a data-licence screen.",
    "Direct code reading at two commits, independent of the claimant.",
    "Low. The EC3 terms may change.",
    "Supports C037.")

add("C037", "VERIFIED",
    "matdb admission cannot serve as FrankenConcrete's licence-class screen for redistributable or commercial fixtures. It checks only "
    "that redistribution is declared 'permitted' and that the licence text is non-empty. CC BY-NC-ND does permit unaltered non-commercial "
    "redistribution, so the admitted packs are not mislabelled; the gap is that nothing screens the commercial-use and derivative-work "
    "restrictions a fixture pipeline must respect. A FrankenConcrete fixture or pack pipeline therefore needs its own licence-class "
    "screen.",
    "As C036, plus the manifests' own redistribution note ('commercial or adapted reuse requires ...').",
    "As C036 (read-only git show and grep at 09fa00f3 and HEAD).",
    "Deductive contract. The premises are verified (C036). The countermodel, compiler code that rejects NC/ND or unknown licences, is "
    "absent at both commits.",
    "If FrankenConcrete never redistributes fixtures or contributes packs, no screen is needed; but fixtures and matdb expansion are in "
    "scope. The fact/expression distinction for 'factual measurements only' may weaken NC-ND's force over raw facts [U; legal, not "
    "assessed].",
    "Code reading independent of the claimant.",
    "Whether FrankenConcrete outputs count as commercial or derivative is unknown.",
    "Add a licence-class screen (SPDX id plus NC/ND/SA flags) to the FrankenConcrete fixture pipeline before the first fixture set.")

add("C049", "VERIFIED",
    "Design option W-1 is coherent and feasible within months 0-6. It is a public national mirror (MSHA, FRS/ECHO, GHGRP RY2023, NEI, "
    "EIA-923 8A, USGS MIS/MYB, each snapshotted with sha256 and vintage); a dated, confidence-scored cement entity set (about 90 clinker "
    "sites, grinding plants, and partially named terminals); plant outputs as labelled modelled estimates bound to district totals; and "
    "monthly district/destination forecasts registered before each MIS first print (by M+45 days, since no release calendar exists; "
    "R6:587) and scored on release. Registration needs an external timestamp, because host time alone is insufficient (E087). Each "
    "release's first print must be archived from registration day (C080), and backfill is HindcastOnly. It closes a loop on real "
    "outcomes but is not a skill gate: MIS reaches delta = 0.2 SD only at ~M34 (C079).",
    "MOR_CASE rows E023, E064, E075, E083, E087, E209, E299, E315-E317, E324, E326, E328, E329; R6:575-594.",
    None,
    "Design-option contract. The need (a loop on real outcomes with no operator data) is met. The mechanism uses only public-domain US "
    "data (E326). Dependencies (claim and ledger formats only) are stated. Breakpoints are stated, including that forecast skill is not "
    "management skill (E075). The prototype (three forward-registered forecasts against NULL-0) fits a ~75-day lag inside six months. "
    "Missing details (external timestamp, first-print archive) are additions, not defects.",
    "The terminal universe has no single source (E328), so 'named terminals' will be partial. MIS could be discontinued, and the Census "
    "API now needs a key (E315). NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for a blocking defeater.",
    "Design derivation; the premises were checked against case rows and R6.",
    "Release timing is irregular (no calendar); the entity-resolution effort is unmeasured.",
    "A viable first loop for objectives (v)/(vi) that does not advance gym goal (b). Add external timestamping and first-print archiving "
    "to its spec.")

add("C050", "PARTIALLY_SUPPORTED",
    "Design option W-2, a sealed metro ready-mix dispatch gym, is coherent. Its parts: an 8-plant representative world (R2:395; FC-1 spans "
    "5-12 plants, R2:673); a DES on a domain clock; dispatch under HOS rules (E276, E277) and per-order C94 limits (E260); harness-truth "
    "scoring per registered season against frozen baselines including a competent-dispatcher NI anchor (E085 pattern); and foils and "
    "planted exploits run first and refused 20 of 20 (E076). Two corrections. First, 'outcomes resolve the same day' holds only for "
    "logistics measurands. Quality consequences of overbatching, water addition or under-design resolve at 28 days, so a 2-6-week Pour "
    "season (R2:452) needs a registered continuation or terminal mark (E069), or a run-out past the last pour. Second, the power "
    "breakpoint is the CRN paired-difference structure (s_L, rho_p, tau; C071), not raw within-day correlation.",
    "MOR_CASE rows E032, E069, E072, E075, E076, E085, E252, E260, E276, E277, E337, E338, E356, E363; R2:395, R2:424, R2:452, R2:673, "
    "R2:777.",
    None,
    "Design-option contract. The mechanism, constraints and dependencies are accurate. E338 correctly marks the Kinable licence unknown "
    "and the Tzanetos-Blondin CC BY 4.0 as resting on R7. The inference 'outcomes resolve the same day' is a missing premise for the "
    "strength-linked exploits the battery is meant to plant. R2:673 already lists a terminal mark (open orders, churn, fleet condition), "
    "but W-2 omits it.",
    "Pairing breaks if a policy changes order acceptance (R2:425), which C071 raises. The rider ruling is an unresolved dependency. "
    "NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for a defeater of the overall option.",
    "Design derivation against case rows and R2.",
    "No gym code exists; power parameters are unmeasured.",
    "Keep W-2, but add a registered terminal mark or strength run-out to the season definition, and adopt C085's G2 measurands as its "
    "power gate.")

add("C053", "PARTIALLY_SUPPORTED",
    "Treat the DR as REPORT-kind evidence, but split the rule by fixture purpose. (a) Arithmetic known-answer fixtures may reuse DR's "
    "worked examples only as recomputed by the case (E231, E233, E235, E237, E239), with their inputs labelled DESIGN/REPORT, as in "
    "KA-CON-30 (E356). (b) Calibration targets and real-world values come only from EXTERNAL or EXECUTION rows, or DERIVATION rows whose "
    "every input is EXTERNAL/EXECUTION (e.g., E203, E205, E209, E228, E248). They never come from DR's printed figures, nor from "
    "derivations of DR's illustrative inputs. The acceptance test should check the provenance of each input, not just the cited row's "
    "kind.",
    "MOR_CASE rows E200, E205, E231-E239, E247, E248, E297, E356; dr_recompute output.",
    DR + ".",
    "Recommendation contract. The supporting claim (C035) is verified; the owner brief (E297) and loss 2 support it; cost is low; it is "
    "reversible. Gap: E233, E235 and E239 are DERIVATION rows built on DR's illustrative inputs (8.5 yd3, 1.65 h, $185/$112, and so on). "
    "The proposed acceptance test ('cites an E### row of kind EXECUTION, DERIVATION or EXTERNAL') would let them in as calibration "
    "targets, laundering REPORT inputs, which is the loss the rule is meant to prevent.",
    "Alternative: use DR figures with a REPORT label for context only (the claim's own option); compatible with (a).",
    "Built on case rows and a recompute I re-ran.",
    "Low.",
    "Adopt the split rule and an input-provenance acceptance test for fixtures and calibration targets.")

add("C070", "VERIFIED",
    "The forestry alpha-spending arithmetic is internally consistent. Union bound: sum_{i<=N} alpha_i = alpha(1 - 1/(N+1)) = 0.025, "
    "0.0417, 0.0455 and 0.0495 at N = 1, 5, 10 and 100. n multiplier versus one-sided alpha = 0.05: 1.27, 2.31, 2.80 and 4.48 at "
    "i = 1, 5, 10 and 100; for joint 0.8 power over C = 4 independent conditions, 2.06, 3.33, 3.92 and 5.87. The 80-cluster floor at "
    "i = 1 needs season SNR >= 0.313 (C = 1) or >= 0.399 (C = 4, independence); under the union-bound convention it needs 0.403 (J = 4) "
    "or 0.438 (J = 8). AGG-R1:671 and E081 use the two-sided z_{1-alpha_i/2}. Forestry's power register (now FP §27.20, :6970-6974) uses "
    "the one-sided z_{1-alpha_i}. Two-sided at index i equals one-sided at the index i' with i'(i'+1) = 2i(i+1): +0.56 at i = 1 "
    "(343 vs 283), +1 at i = 2, +4.3 at i = 10. FP's register has been revised since the claim (J = 8, PairedT: 475/586/741/862), so the "
    "'reproduces 242/391/492/745' cross-check cannot be re-verified at the current working tree.",
    "MOR_CASE rows E066, E071, E072, E080, E081; AGG-R1:668-671, 695; franken_forestry plan §27.20 at :6968-6985 (file mtime "
    "2026-11-28 17:14, after the claim's run; not a git repo, so no history); power_tables.out §A1-A4.",
    PT + "; " + AC + " (block [C070]); " + AC3 + " (floor SNR by convention).",
    "Deductive contract: closed-form sums and quantile ratios reproduce exactly. Sibling-anchor drift: FP:6163-6177 no longer holds the "
    "cited register. The sidedness observation still holds at FP:6974, and E072's 4.98% bound matches alpha(1 - 1/201). 'About one "
    "request index' is accurate only near i = 1-2.",
    "Heavy-tailed paired differences would make normal n optimistic (stated by the claim). Current forestry uses PairedT (noncentral t), "
    "which adds ~2-5 clusters. Under dependence, forestry's union-bound joint-power convention differs from the claim's 0.8^(1/C) "
    "independence product; the gap is small for C = 4 (0.399 vs 0.403) and larger for J = 8 (0.438).",
    "My own recomputation of the index equivalence and floor SNRs; same formulas.",
    "Normality of real paired differences is untested; which joint-power convention FrankenConcrete registers is undecided.",
    "Register both the sidedness and the joint-power convention (independence product vs union bound) in the gate arithmetic (L8, E080).")

add("C071", "PARTIALLY_SUPPORTED",
    "In sealed simulation, FC-1 Pour-season power is set by the paired-difference structure under keyed CRN, not by the raw within-day "
    "ICC. The season-level paired SNR obeys 1/SNR^2 = (tau/Delta)^2 + (1 + (L-1)rho_p)/(L s_L^2). The 80-cluster floor (C = 4, i = 1, "
    "SNR >= 0.399) therefore needs both conditions jointly, not separately. At tau = 0 the rho_p threshold is 0.016 / 0.063 / 0.25 for "
    "s_L = 0.05 / 0.10 / 0.20, and it is insensitive to season length (L = 3,000-9,000 changes it by < 0.001). With heterogeneity it "
    "tightens: at s_L = 0.10 it is 0.053 for Delta/tau = 1, 0.035 for 0.6 and 0.014 for 0.45. Delta/tau must exceed 0.399 even at "
    "rho_p = 0, and Delta/tau = 1/3 needs 115 clusters. This reduces OPEN-R2-07 to measurable parameters; it does not answer it.",
    "MOR_CASE rows E066, E072, E074, E086; R2:395, R2:424, R2:452, R2:673, R2:777; power_tables.out §A4-A6; forestry GATE-GYM-PAIR-01 "
    "(now plan :7028).",
    PT + "; " + AC + " (block [C071], threshold vs L); " + AC3 + " (joint condition; MC check: season SNR 0.401 at the joint threshold, "
    "target 0.399).",
    "Deductive contract. The SNR algebra and the separate thresholds reproduce. The 'if and only if' on rho_p is exact only at tau = 0. "
    "The claim states the tau cap as a separate condition, but the two compound, so a world can pass each separately and fail jointly. "
    "Materiality 'answers OPEN-R2-07' is overstated, since s_L, rho_p and tau are unmeasured.",
    "Policies that change order acceptance break pairing (R2:425), which the claim notes. The floor constant 0.399 assumes the "
    "independence joint-power convention; it is 0.438 under forestry's current J = 8 union bound (audb_checks3).",
    "Independent algebra and Monte Carlo on the same model.",
    "s_L, rho_p and tau are unmeasured; keyed-draw feasibility for a dispatch DES is unshown but not contradicted.",
    "G2 (C085) must test the joint condition and register the floor constant's convention.")

add("C072", "PARTIALLY_SUPPORTED",
    "If an LLM made every per-load dispatch decision, one confirmation request at C = 4 would need ~2.9x10^6 candidate-arm decisions at "
    "n = 80 and ~2.7x10^7 at n = 745 (9,000 decisions per 30-day season). An LLM that replans hourly (~10 calls per day) needs "
    "9.6x10^4-8.9x10^5, and one that plans daily needs 9.6x10^3-8.9x10^4. So per-decision LLM scoring is impractical, and the frozen "
    "PolicyArtifact unit (ADR-GYM-01, E066) is the cheap, proven route. A coarse-cadence LLM planner is a feasible-cost alternative, "
    "but not a necessity.",
    "MOR_CASE row E066; power_tables.out §A7; R2:424 (~9,400 loads per site-year, ~75,300 per network-year).",
    PT + "; " + AC + " (block [C072], decision cadence).",
    "Deductive contract: the product of counts is exact. 'Therefore needs the frozen-policy unit' does not follow from the arithmetic "
    "alone. It depends on decision granularity and the compute budget, and both are unregistered.",
    "Defeater found: decision cadence. Hourly or daily LLM planning, with code executing loads, cuts volume 30-300x; that is a hybrid unit "
    "that keeps the agent in the loop.",
    "Arithmetic only; same formula.",
    "The program's compute budget is unknown, as is whether a coarse-cadence planner is an acceptable 'agent' for the owner's goal.",
    "Bears on the rider question and on 'evaluating agents'. The owner can choose between a frozen artifact and a coarse-cadence live "
    "agent; the per-load live agent is ruled out.")

add("C074", "VERIFIED",
    "Under intersection-union promotion with zero true effect against BL-2 in the non-inferiority conditions and margin M = eta x Delta, "
    "each NI leg needs ~n_sup/eta^2 clusters, so the NI legs set the request cost. At C = 4, i = 1 and SNR 0.18: superiority 393; eta = 0.5 "
    "gives 1,569 per NI leg and 5,100 total (vs 1,572 at equal SNR); eta = 0.25 gives 19,221. At the forestry SNR 0.1804: 391, 1,563, "
    "5,080 and 19,141 (equal-SNR 1,564, not 1,572). At SNR 0.4: 320, 1,034 and 3,893. Forestry's current §27.20 already sizes each "
    "contrast at its own gap ('alternative minus its null threshold (minimum effect or negative margin)'), so the sibling has absorbed this "
    "point.",
    "MOR_CASE row E071; forestry plan §27.20 at :6970-6976; eproc_iut_check.py read in full, output §2.",
    EP + "; " + AC + " (block [C074] at SNR 14.747/81.76).",
    "Deductive contract. The NI power algebra (SNR_NI = eta x SNR_sup at a true effect of 0) and every printed cell reproduce. The "
    "attribution '1,572 under the equal-SNR register (FP:6174-6176)' is P02's own recomputation at the rounded SNR 0.18, not an FP figure.",
    "A positive true effect against BL-2 makes NI cheaper (the claim notes this). NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for the arithmetic.",
    "Same script re-run plus an independent recomputation at the forestry SNR.",
    "eta and the NI-condition effects are unknown.",
    "Moderate for physics-heavy tasks. The power register should size each condition by its margin; current forestry practice already "
    "does.")

add("C076", "PARTIALLY_SUPPORTED",
    "Descriptive values from the USGS MIS August 2026 file (one revised vintage; 19 leaf districts; seasonal-naive log errors e = "
    "ln(y2026/y2025), Jan-Aug 2026) reproduce exactly. SD(e) = 0.187; SD of district means = 0.145. ICC across districts: 0.035 for all "
    "19 (bootstrap 5-95% -0.033 to 0.065), 0.122 excluding Puerto Rico, 0.153 district-demeaned (0.008-0.274). Lag-1: 0.11 demeaned, 0.61 "
    "around the grand mean. Clinker-shipment r = 0.196 (n = 144); clinker SD 0.251. Toy: MSE 0.0398 -> 0.0259, standardized d 0.137, ICC "
    "of d -0.015, lag-1 of d 0.28/0.79. Correction: the persistent district-growth share is not ~60%. (0.145/0.187)^2 = 0.60 ignores "
    "within-district noise in 8-month means; one-way ANOVA gives 0.53, and excluding Puerto Rico (mean +0.61) it is 0.20 (naive 0.30). "
    "The persistent share is driven by one district.",
    "R6_samples/USGS-MIS/mis-202608-cemen.xlsx; repro/P02/mis_rho.py and xlsx_dump.py read in full; MOR_CASE rows E209-E211.",
    MIS + "; " + AC + " (block [C076], ANOVA variance components).",
    "Observation contract. Source fidelity is confirmed by an exact re-run; the parser's hard-coded LEAF rows print the 19 district names, "
    "18 US and PR. The '60% of variance' interpretation is the only misstatement.",
    "Puerto Rico dominates several statistics (ICC 0.035 vs 0.122; persistent share 0.53 vs 0.20). Any rho_e used downstream should "
    "state whether PR is included.",
    "Same parser re-run (same path) plus my independent ANOVA on the same cells.",
    "Eight months of one revised vintage; wide intervals; 2026 is a growth year (+5.4% YTD, E210).",
    "The measured inputs for RL-CON-01 stay; the persistent-growth narrative should be restated as ~20% excluding PR.")

add("C077", "PARTIALLY_SUPPORTED",
    "R6's n_eff sketch (R6:596-630) applies an assumed exchangeable rho to the cross-section only. It omits serial correlation and flags "
    "but does not quantify measurand dependence ('Treating the m measurands as independent is optimistic', R6:600). For an agent that "
    "removes the common factor exactly, under squared loss, Gaussian errors and a zero-mean factor, rho_d = rho_e/(2 - rho_e) (my MC: "
    "0.077/0.176/0.340 vs closed 0.081/0.176/0.333; the claimant's MC printed 0.092 at rho_e = 0.15). The mapping is not robust. With "
    "factor kurtosis kappa, rho_d = (kappa-1)rho_e/((kappa-1)rho_e + 4(1-rho_e)): 0.15-0.26 at rho_e 0.12-0.15 for kappa = 6-9. With a "
    "nonzero common mean (all 8 month means positive), rho_d -> rho_e: 0.11-0.14. So the measured rho_e of 0.12-0.15 implies rho_d of "
    "~0.07-0.26, not ~0.07-0.08 (0.018-0.03 if PR is included at rho_e 0.035). The corrected n_eff per year (311 / 84 / 30 for "
    "(rho_d, phi) = (0, 0.1) / (0.08, 0.3) / (0.18, 0.5)) reproduces. The robust correction to R6 is the serial factor (1-phi)/(1+phi) "
    "and the measurand factor 2/(1+r). That R6's cross-sectional rho 'overstates' is not established.",
    "R6:596-630; power_tables.out §B0-B1; mis_rho.out; MOR_CASE row E327.",
    PT + "; " + MIS + "; " + AC + " (block [C077], T = 20,000, Gaussian and t5); " + AC2 + " (nonzero mean and kurtosis, MC vs closed "
    "form).",
    "Deductive contract. The identity is exact under its stated assumptions (re-derived: Cov = Var(b^2), Var(d) = Var(b^2) + "
    "4 sigma_b^2 sigma_u^2). The n_eff arithmetic reproduces. The claim's own defeater check dismissed heavy tails using the toy's "
    "absolute-loss ICC; that does not address the common-factor agent the identity models. Two sub-statements are wrong: R6 does not "
    "fully omit measurand dependence, and 'MC matches within 0.01' fails at rho_e = 0.15 (0.092).",
    "Defeaters found: factor kurtosis and a nonzero factor mean, both checked by closed form and Monte Carlo. Idiosyncratic skill would "
    "lower rho_d (stated by the claim).",
    "My own derivation and Monte Carlo, independent of the claimant's script.",
    "phi_d dominates and is unmeasured; factor kurtosis and mean cannot be estimated from 8 months.",
    "The lane gate must measure rho_d and phi_d directly on first-print vintages (as the claim recommends), and must not infer rho_d from "
    "rho_e via the Gaussian identity. The mid-case 0.08 may be optimistic.")

add("C078", "PARTIALLY_SUPPORTED",
    "Structural point, verified: the common-cycle component of a panel loss differential has at most as many independent observations as "
    "there are effectively independent months of the common series. By M36 (registration from M3, 30.5 resolved months) its n_eff is <= "
    "30.5 for any phi_b, so its MDE is >= 0.51 SD of the monthly common differential (0.69 / 1.01 / 1.52 / 2.21 SD at phi_b = 0.3 / 0.6 / "
    "0.8 / 0.9 when the differential inherits phi_b). Averaging over districts, series, categories or lanes adds no independent "
    "information about that component, so pooling without a measured cross-lane covariance overcounts it. Not established: that "
    "common-cycle skill 'cannot be powered'. The MDE is in SD units of the monthly common differential, not cell-level d. In those units "
    "a simple toy forecaster's monthly-mean d scores 0.70 SD (6 months, noisy), and a perfect national-cycle forecaster in a growth year "
    "can exceed 1 SD. For a zero-mean Gaussian factor, b^2 has lag-1 autocorrelation phi_b^2, so phi_b overstates the serial loss.",
    "power_tables.out §B5; mis_rho.out [1], [3]; R6:632-635; MOR_CASE rows E210, E327.",
    PT + "; " + MIS + "; " + AC + " (block [C078]: lag-1 of b^2 = 0.090/0.355/0.638 at phi_b 0.3/0.6/0.8, zero mean; 0.271/0.569/0.780 "
    "at mean/SD 1.8; toy monthly-mean d mean/SD 0.70).",
    "Deductive contract. The bound on the common component's n_eff is sound, and so is the pooling caution. The infeasibility conclusion "
    "is missing a premise: an effect size in the same units. The claim's MDE units differ from the 0.1-0.2 SD cell-level deltas used "
    "elsewhere, which is a units mismatch rather than a demonstrated power failure.",
    "Defeater found: in common-series units, plausible macro-skill effects (toy 0.70 SD) are at or above the MDE. If skill is purely "
    "idiosyncratic, the component is irrelevant (stated by the claim).",
    "My own MC and a recomputation on the same MIS file; independent of the claimant's B5 arithmetic.",
    "The effect size of common-cycle skill in common-series units is unmeasured; six toy months give a very noisy SD.",
    "Keep G4's separate national and share estimands (C087). State the national component's MDE in its own units, and do not declare it "
    "unpowered without a registered effect size in those units.")

add("C079", "VERIFIED",
    "Conditional on the stated lane parameters (registration from M3, fixed-n single look, one-sided alpha_1 = 0.025, power 0.8, "
    "lo/mid/hi correlation sets), every MDE, years-to-n and decision-month figure reproduces. MDE at M36: MIS 0.10/0.19/0.32, PPI "
    "0.22/0.30/0.48, C30 (k = 7, not R6's 8) 0.31/0.47/0.70, StatCan 0.23/0.37/0.56. At M24: 0.13/0.25/0.41, 0.28/0.38/0.61, "
    "0.39/0.59/0.88, 0.29/0.47/0.71. Mid-case years to delta = 0.1: 9.4/24.5/59.0/35.4. delta = 0.2 is decidable by M36 only on MIS "
    "(~M34 fixed-n, ~M68 anytime-valid), and only if rho_d <= 0.217/0.167/0.091/0.035 at phi = 0/0.1/0.3/0.5. The mid-case rho_d = 0.08 "
    "comes from the Gaussian zero-mean mapping, which C077's audit finds may be optimistic (0.07-0.26), and that would push MIS toward "
    "the hi column.",
    "R6:587-637; AGG-R1:695; power_tables.out §B1-B4, §E; MOR_CASE rows E327, E329.",
    PT + ".",
    "Deductive contract. The derivation reproduces exactly and the claim is explicitly conditional. 'A delta near 0.1 is realistic' rests "
    "on one toy forecaster (0.137 SD). The per-agent alpha_i multipliers (1.27-2.8x) are relative to alpha = 0.05, so relative to the first "
    "agent (alpha_1) the extra cost is 1.33-2.2x.",
    "Scoring district deviations rather than levels (R6:632) lowers the common component; robust scores are unquantified (stated). "
    "NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for an arithmetic error.",
    "Same script re-run; parameters are the claimant's assumptions.",
    "Every rho_d and phi_d is an assumption or a one-vintage estimate.",
    "Real-lane skill cannot gate the wedge before ~M34 even in the best public lane. `fconc forecast lanes` should print these thresholds.")

add("C080", "VERIFIED",
    "None of the sampled R6 time series can reconstruct first prints, so hindcasts and same-anchor first-vintage nulls (R6:581) need "
    "archives of each release from registration day. StatCan 23-10-0216: all 9 Jan-Sep 2026 points carry releaseTime 2026-11-27T08:30, "
    "and all 15 Oct 2024-Dec 2025 points 2026-02-24T08:30. BLS PPI: every series has footnote P ('subject to monthly revisions up to four "
    "months after original publication') on 2026M07-M10 only. Monthly changes are sticky (3-13 of 21 below 0.1%; SD 0.28-0.59%). Mean "
    "cross-series correlation of m/m changes is 0.096 (standardized ICC 0.107). WPU1322 and PCU327310327310 have identical m/m changes "
    "(r = 1.000) but different levels (356.434 vs 353.235 in Oct 2026); WPU1333 vs PCU327320327320 r = 0.998. R6 already flags this "
    "near-duplicate (R6:589). Counting RL-CON-03's 72 'final' re-resolutions as extra n would double-count, but R6's own n_eff sketch "
    "does not count them. Census C30 shows Sep 2026p, Aug 2026r and Jul 2026r. StatCan East/West y/y correlation is -0.23; lag-1 is 0.15 "
    "(East) and 0.47 (West).",
    "R6_samples BLS-PPI/bls_ppi_v1_2025_2026.json, STATCAN-CEMENT/statcan_23100216_cement_tonnes_latest24.json, CEN-C30/release.xlsx "
    "(Table1 rows 5 and 66); ppi_statcan_rho.py, ppi_list.py and statcan_list.py read; R6:581, 587-593; MOR_CASE rows E228, E319, E320.",
    PPI + "; python3 -I -B " + R + "/AUD-B/p02copy/ppi_list.py <PPI json> > " + R + "/AUD-B/ppi_list.rerun.out (prints all 12 series, "
    "then exits 1 on the empty PCU32731032731011 series; a script robustness bug, not a data issue); python3 -I -B " + R +
    "/AUD-B/p02copy/xlsx_dump.py planning/research/R6_samples/CEN-C30/release.xlsx Table1 1 12 and 30 80.",
    "Observation contract. Every figure reproduces. Two framing corrections: 'identical' means identical changes, not levels; and the "
    "double-count is a hazard R6's own sketch avoids, not an error in it. The novelty is partly ELABORATED_KNOWN (R6:589 near-duplicate).",
    "A releaseTime may mark a re-release without a value change (stated by the claim; undeterminable from one pull). "
    "NONE_IDENTIFIED_AFTER_BOUNDED_CHECK otherwise.",
    "Same parsers on the same files, plus direct reads of the PPI footnotes and the C30 header.",
    "21 PPI months and 12 StatCan months.",
    "First-print archiving from registration day (G6) is a precondition for every real lane, and hindcasts from these samples are invalid "
    "as first-print scores.")

add("C081", "VERIFIED",
    "The sibling anytime-valid factor (~2.1-2.3x fixed-n; AGG-R1:695 citing FP:1191; current forestry text says 'ASSUMED 2.1x', plan "
    ":7575) holds when the normal-mixture scale tau is within roughly 0.5-1.5x the registered delta. With the one-sided use of a "
    "two-sided mixture at alpha = 0.05, the horizon for 80% power is 321-322 at delta = 0.2 (tau 0.15-0.20; 2.07x of 155). My independent "
    "seeds give 314-327. At delta = 0.3 it is 145 vs 69 (2.10x); mis-tuned tau = 0.05 costs 2.95x and 3.74x. Under a hard program "
    "deadline, a registered fixed-n single look reaches 80% power ~2x sooner. Under the registered alternative, though, the e-process's "
    "median stop is ~183-196 and its mean ~214-223 (1.2-1.4x of 155), and it stops earlier when effects are larger. So 'efficient' holds "
    "for the deadline-power criterion, not for expected time to decision.",
    "eproc_iut_check.py read in full; AGG-R1:695; forestry plan :7575 (FP:1191 has drifted); MOR_CASE row E072.",
    EP + "; " + AC + " (block [C081], seeds 11 and 12, 3,000 paths each).",
    "Deductive/numerical contract. The boundary is the standard normal-mixture martingale threshold (re-derived), and the MC reproduces "
    "within ~3% on new seeds. The design inference is sound for a fixed-window program, which is the program's actual constraint.",
    "Expected-sample-size criterion (above); a half-normal one-sided mixture would be slightly more efficient (stated by the claim). "
    "E072 already forbids mixing in confirmation.",
    "Independent seeds and stopping-time summaries with my own implementation.",
    "Gaussian increments; real score increments may be heavy-tailed.",
    "Supports G5's fixed-n single look for real lanes inside the program; if monitoring is used, tau is registered with delta.")

add("C082", "VERIFIED",
    "Whether a tenant ready-mix dispatch lane (day-randomized switchback, no CRN; AGG-R1:562) can be scored depends on ICC_day and on "
    "delta/sigma. N_days = 4(z_{1-alpha_i} + z_0.8)^2 [ICC sigma^2 (1-R^2) + (1-ICC) sigma^2/m]/(c delta)^2. At sigma = 24 min, "
    "delta = 3 min (3% of the 99-min base cycle, E233), m = 300, R^2 = 0.3, c = 0.8 and i = 1, N_days = 55/120/230/448/667 for "
    "ICC = 0.02/0.05/0.1/0.2/0.3. ICC* for 125/250/375 days is 0.052/0.110/0.167 (sigma 24, delta 3), 0.154/0.313/0.471 (delta 5) and "
    "0.021/0.046/0.071 (sigma 36, delta 3). A single plant (m = 60) needs 267 days at ICC 0.1. Starting a pilot at ~M18 leaves <= ~375 "
    "days. Every parameter is an assumption (OPEN-R2-02).",
    "AGG-R1:560-562, 682-689; R2:395, R2:424, R2:772; MOR_CASE rows E086, E232, E233, E363; power_tables.py §C read in full.",
    PT + " (§C, C2).",
    "Deductive contract. The two-arm day-mean variance model is standard; the adherence and covariate terms are applied to the right "
    "components; every printed cell reproduces (e.g., ICC 0.1: 4 x 7.849 x 42.05 / 5.76 = 229.2 -> 230).",
    "Within-day plant randomization raises n but shares a fleet (interference), as the claim notes. Carryover between switchback days is "
    "assumed negligible. NONE_IDENTIFIED_AFTER_BOUNDED_CHECK beyond that.",
    "Same script; my hand recomputation of one cell.",
    "Entirely assumption-driven; tenant access (OPEN-R2-09) is unresolved.",
    "Gate G7: open a tenant dispatch pilot only after shadow data give ICC_day and the projected N_days fits.")

add("C083", "VERIFIED",
    "A tenant strength-forecast lane (a registered predictive distribution per 28-day test, CRPS against the producer's historical mean "
    "and s) is the best-powered real lane at company scale. At ~4,300 tests per year (R2:432, 8-plant network), n_eff per year is "
    "3,071/1,536/642/169 for (cluster size, ICC) = (5, 0.1)/(10, 0.2)/(20, 0.3)/(50, 0.5), with one-year MDE 0.05/0.07/0.11/0.22 SD. At "
    "one site (R2:432's 'up to 533' per site-year, FACT[U] frequency) it is 381/190/80/21 (MDE 0.14/0.20/0.31/0.61). There it beats the "
    "MIS mid case (84/yr) only if cluster ICC is <= ~0.3. The 28-day lag plus ~2 weeks of reporting costs ~1.5 months (4.5% of a 33-month "
    "window). The binding constraints are data access (OPEN-R2-09) and the lab/source/season cluster structure.",
    "R2:402 (column headers 'Volume/yr (site)' and '(company)'), R2:432, R2:779; MOR_CASE rows E241, E249; power_tables.out §D1, §D5.",
    PT + " (§D1, §D5).",
    "Deductive contract: equicorrelated design effect and MDE reproduce. R2's table headers confirm that 533 is per site-year and 4,300 "
    "per company-year. 'Best-powered' holds at company scale in all four scenarios, and at one site only for low ICC.",
    "Lab-quarter clustering with 3-5 labs would collapse n_eff toward the lab-quarter count (stated by the claim). "
    "NONE_IDENTIFIED_AFTER_BOUNDED_CHECK otherwise.",
    "Same script; R2 header check is direct.",
    "Cluster structure unknown; tenant access unresolved.",
    "The strength-forecast lane is the one real lane where skill can plausibly be confirmed in the program, contingent on tenant data and "
    "per-lab ICC.")

add("C085", "PARTIALLY_SUPPORTED",
    "Sealed-gym power gates G1-G2, amended. G1: register one sidedness convention (one-sided z_{1-alpha_i}) and one joint-power convention "
    "(the independence product 0.8^(1/C), or forestry's union bound 1 - 0.20/J). The power register sizes each IUT condition from its own "
    "margin and expected effect, which current forestry §27.20 already does. G2: before any confirmation request, GATE-CON-BL-01 measures "
    "s_L, rho_p, tau and the unpaired/paired variance ratio (>= 2, forestry GATE-GYM-PAIR-01) on FC-1 discovery worlds. The 80-cluster "
    "floor applies only if (tau/Delta)^2 + (1 + (L-1)rho_p)/(L s_L^2) <= 1/SNR80^2, where SNR80 = 0.399 (C = 4, independence) or 0.438 "
    "(J = 8 union bound). 'rho_p <= (s_L/0.399)^2' alone is necessary, not sufficient.",
    "MOR_CASE rows E066, E071, E072, E074, E080; forestry plan §27.20 (:6968-6985) and :7028; R2:667, R2:777.",
    AC3 + ".",
    "Design-option contract. The need (gate arithmetic fixed up front, L8/E080) and the mechanism are sound and cheap in months 0-3. The "
    "promotion threshold as written omits the heterogeneity term, so a world with large tau could pass G2 and still be unpowered at "
    "n = 80.",
    "G2 is the natural home for the joint condition; NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for a competing design.",
    "Design derivation; my joint-condition check is independent algebra and MC.",
    "All parameters are unmeasured; the convention choice is open.",
    "Write G1-G2 with the joint condition and a registered convention before fixtures depend on them.")

add("C087", "PARTIALLY_SUPPORTED",
    "Real-lane gates G4-G8, amended. G4: every lane registers national and share components as separate estimands, and lanes are not "
    "pooled unless a measured cross-lane covariance of loss differentials is registered (C078 supports this, not 'never pooled'). G5: "
    "`fconc forecast lanes` prints rho_d and phi_d (measured directly, not mapped from rho_e; C077 audit), n_eff, MDE at M24 and M36 and "
    "the rho_d threshold. Lanes use a registered fixed-n single look unless monitoring is required, in which case tau is registered with "
    "delta (C081). G6: first-print archives start on registration day, and 'final' re-resolutions are a separate estimand. This largely "
    "restates R6's lane rule (R6:575-581), whose sketch already excludes them. G7: tenant lanes open only after shadow data give ICC_day "
    "(dispatch) or ICC by lab and month (strength), and the projected N_days or n_eff fits the remaining program (C082, C083). The causal "
    "mix-target restriction rests on C084, outside this batch and not audited here. G8: the issuer lane is calibration-only, as R6:634 "
    "and AGG-R1:737 already say.",
    "R6:575-637; AGG-R1:695, 737; outputs of power_tables, mis_rho, ppi_statcan_rho and eproc_iut_check (all re-run).",
    PT + "; " + MIS + "; " + PPI + "; " + EP + ".",
    "Design-option contract. Each gate turns an unknown into a measured precondition, and the supporting claims mostly hold. "
    "Corrections: G4 is stricter than its own support (C078 permits pooling with a measured covariance). G6 and G8 are existing R6/AGG "
    "rules, so 'NOVEL' overstates them. G5 should not inherit the Gaussian rho_e-to-rho_d mapping.",
    "If tenant access is never granted, G7 never opens (stated by the claim). NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for a competing design.",
    "Design derivation; the cited outputs were re-run byte-identically.",
    "Thresholds are exact; the parameters are unmeasured.",
    "Adopt G4-G8 with the pooling clause and the direct-measurement rule. Credit G6/G8 to R6 to avoid duplicate rule IDs.")

assert len(recs) == 27, len(recs)
os.makedirs(os.path.dirname(OUT), exist_ok=True)
if os.path.exists(OUT):
    raise SystemExit("refusing to overwrite existing " + OUT)
with open(OUT, "x", encoding="utf-8") as f:
    for r in recs:
        f.write(json.dumps(r, ensure_ascii=False) + "\n")
print("wrote", len(recs), "records to", OUT)
