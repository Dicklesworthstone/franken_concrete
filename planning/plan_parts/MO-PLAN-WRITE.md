# Marching order: write one part of COMPREHENSIVE_PLAN_FOR_FRANKEN_CONCRETE.md

Root: `/Users/jemanuel/projects/franken_concrete`. You write ONE part file in `planning/plan_parts/`. The lead integrates the parts into the final plan, so write final plan prose, not notes about the plan.

## What the plan is

FrankenConcrete is a complete bottom-up simulation system and "gym" for running and studying every aspect of US cement and concrete management, with Canada included for data and cross-border flows. AI agents can manage whole cement and concrete companies, their assets and equipment, end to end. The scope covers:

- kiln-feed quarry chemistry;
- the kiln and clinker;
- grinding and blending;
- terminals and bulk logistics;
- SCMs;
- ready-mix, precast, products and packaged goods;
- quality, acceptance and returned concrete;
- regulation, emissions and carbon;
- markets and pricing;
- accounting and capital;
- a national network twin of every plant and terminal and its distance to markets.

It has sealed-truth worlds that score agents honestly. It is built in Rust on asupersync and the franken suite, and it leverages and expands FrankenSim's materials database (matdb). It interoperates with franken_aggregates (prefix `fquarry-`), which owns construction aggregates; never duplicate that work.

Two worked examples of the same pattern:

| Plan | Path | Use it for |
|---|---|---|
| franken_mining | `~/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md` | subsystem style |
| franken_forestry | `~/projects/franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md` | the most mature gym, agency and agent-surface sections (§27–§29) |

Both are read-only references. Copy their structure, never their domain facts.

## Read first, in this order (mandatory)

1. **`planning/PLAN_SPINE.md`.** It is binding: names, labels, ID families, settled choices (§S6), the outline (§S7), the crate atlas (§S8), gym unit names (§S9), refusal blocks and exit codes (§S10), invariants (§S11), flagships (§S12) and canonical registries (§S13). Never contradict it. If you must, put `SPINE-CONFLICT:` at the top of your file with the reason, and continue with the spine's choice.
2. **`planning/brenner/analyses/ADJ_lead_X1-X7.md`.** It holds the rulings R-01…R-12 and the addendum A-01…A-12. **Rulings override the text of the B-passes; the addendum overrides the rulings.** Also read `planning/brenner/distillations/meta_synthesis.md`.
3. **Your part's sources**, from the table below:
   - the Brenner passes `planning/brenner/analyses/B*.md` and their cross-exams `X*.md`;
   - the audited MOR claims `MOR_CLAIMS.jsonl` (`jq -c 'select(.claim_id=="C025")' MOR_CLAIMS.jsonl`), cited at their audited status;
   - the report `MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md`;
   - MOR raw passes `.mor/run-20261128T204029Z/raw/P0*.md`, with repro scripts in `.mor/run-20261128T204029Z/repro/`;
   - `MOR_CASE.md` (E-rows; the footer's owner facts, AS-01…10, PU-1…10 and digest corrections);
   - `planning/idea_wizard/IDEA_WIZARD_30_5_15.md` (fold in the ideas mapped to your part, citing `IW-nn` by rank);
   - the research digests `planning/research/R2…R7` (secondary; MOR_CASE lists their known errors);
   - the owner's own documents in the root, `deep_research_prompt.md` and `deep-research-result-chatgpt.md` (DR: owner intent and a domain survey; unverified secondary material, so label it REPORT);
   - the probe scripts in `planning/brenner/deliverables/scripts/`.

## Content rules

- Use the spine §S5 template for each subsystem.
- Use the labels FACT / FACT[U] / DESIGN / HYPOTHESIS / TARGET / OPEN / REPORT.
- Every load-bearing FACT carries an anchor: `E###`, `C###`, `path:line`, a command or a URL. **Never invent a citation, number, statute, standard clause or URL.** If you cannot verify something cheaply, mark it FACT[U] or OPEN. Paywalled ASTM, ACI and AASHTO text was never read, so cite those standards only for what E-rows or digests record.
- You may run cheap read-only checks: grep, sed, git show, `python3 -I` on probe scripts.
- Sibling repos are read-only. No cargo builds. Never delete any file.
- Numbers carry units, support, basis and label. Show the arithmetic for gates, or cite the probe script that computes it.
- **Agent ergonomics is a first-class requirement.** For each subsystem, say what an agent sees: verbs, envelope fields, refusals with fixes, `next_actions`. Say what it may and may not do in each world (Sim, Replay, Shadow, Real).
- **Decisions, not essays.** Short paragraphs, tables for registers, bullets for lists. Wrap lines at ≤ 118 columns.
- **No process history in body prose.** Cite the anchor and state the decision.
- **Headings.** Use `##` for section titles, numbered exactly as spine §S7 (e.g. `## 19. Ready-mix operations: …`), and `###` for numbered subsections (e.g. `### 19.3 Dispatch`). Do not write Part headings (`#`).
- **Registers.** End your file with a fenced block `PART-REGISTERS` that lists every new ID you defined, one per line, as `ID | one-line meaning | section`. Cover ADR, INV, G-, refusal codes from **your** §S10 block only, GATE, KILL, BET, OPEN, FMT, UA-, PX-, FOIL- and BL-. The lead builds the appendices and the gate, kill and OPEN registers from these blocks.
- **Size.** Write the file incrementally, section by section. Do not hold the whole part in one write.

## Parts

| Part | Writer | Sections | Target lines | Primary sources |
|---|---|---|---|---|
| P2 | subagent | Part II §7–§12, epistemic core | 800–1,000 | R2 (mining Part II analogues), B6 (measurands, status, flags) + X6, B7 (envelope, ledger) + X5, B3 (forecast lane) + X1, B5 (Ticket/ID spine, Day-1 tape) + X4, P02, MOR_CASE A; forestry Part II as a pattern |
| P3A | cc_2 | §13–§17: quarry chemistry and raw mix; pyroprocess/kiln/clinker/fuels/refractory/campaigns; finish grinding/blending/cement types/silos; terminals/bulk logistics/imports; SCMs | 950–1,150 | B2 + X7, B4 (campaigns, terminals, replenishment, imports) + X3, B1 (matdb cards, Bond refusal < 70 µm, kiln-feed boundary with FQ) + X2, R3, R7, R6 (EIA-923 fly ash), MOR_CASE C, DR, P01 (plant levers) |
| P3B | cc_1 | §18–§21: concrete materials science; ready-mix operations (orders, dispatch, fleet, batching, delivery, returned concrete); quality (mix design, submittals, acceptance, QC, investigations; **the R-01 doctrine**); precast, products and packaged goods | 1,000–1,250 | B2 + X7, B6 + X6, B4 + X3, B3 Quality season + X1, B7 action classes + X5, R2 KA-CON, P02, P03, IW #1/#5/#6/#12, R7, DR |
| P3C | subagent | §22–§26: markets/pricing/quote-to-project/Fence; regulation, permits, emissions reporting, safety jurisdiction; carbon (EPDs, Buy Clean, decarbonization, incentives); accounting/tax/FA bridge; capital/M&A/company tier/PlanOfRecord | 950–1,150 | B4 + X3, B6 + X6, B7 books + X5, R4 (FA pack, PX-ACC), P01, P03, IW #9/#14/#15, R6, R7, DR |
| P4 | subagent | Part IV §27 gym, §28 agency and assurance, §29 agent surface | 1,100–1,300 | B3 + X1, B7 + X5, B5 gates + X4, B6 gates + X6, P02, P03, IW #1/#3/#4, forestry §27–§29, mining `fmine-gen/src/seal.rs` |
| P5A | subagent | Part V §30 postures/closures/pins/rider, §31 crate atlas and scope control, §32 FrankenSim and matdb expansion (UA-FSIM-*), §35 sibling seams (FQ interface UA-FQ-*, FA bridge UA-FA-*, other asks) | 800–1,000 | B1 + X2, R3, R5, R4, P00, MOR_CASE B, MOR C008–C020/C039, the franken_aggregates plan (read-only) |
| P5B | agy_1 | Part V §33 public-data lane, §34 national network twin (FC-5), **Appendix E** (public-data catalog, US and Canada), **Appendix F** (licensing and confidentiality register) | 750–950 | R6 + `R6_public_data_catalog.csv` + R6_samples (untrusted: read only with `python3 -I`), B5 + X4, MOR_CASE C (E200–E365), P02 (MOR C076–C083), IW #2/#11 |

Output file: `planning/plan_parts/<Part>.md`, for example `planning/plan_parts/P3B.md`.

When done, print exactly: `PART <id> DONE planning/plan_parts/<id>.md <line count>`.
