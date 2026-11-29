# MOR Case — FrankenConcrete

Run `20261128T204029Z`. Evidence cutoff: 2026-11-28 21:00 UTC. The lead agent wrote the header (E001–E009,
assumptions, pivotal unknowns). Three read-only evidence builders wrote Parts A–C before any design argument.
This is a neutral case file. It records what was observed and what is unknown; it does not argue for an
architecture. Every E### points to an inspectable artifact (`path:line`, paths relative to `~/projects/`), a
recorded execution, an attributable owner fact, a re-fetched external source, or a transparent derivation.

Kinds:
- OWNER: an attributable owner statement.
- ARTIFACT: a file or code anchor inspected at the commit given.
- EXECUTION: a command run during the evidence pass, with its output.
- DERIVATION: arithmetic or a transparent computation from cited inputs.
- REPORT: a claim in the owner-supplied deep-research report, not verified.
- DIGEST: supported only by a research digest in `franken_concrete/planning/research/R2–R7`.
- EXTERNAL: re-fetched 2026-11-28; the URL is given.
- EXTERNAL-UNVERIFIED: published but not re-fetched; context, not proof.

Sibling commits recorded at 2026-11-28 20:40 UTC (read-only). Repos move during the day. Part builders record
the commit they actually read when it differs.

| Repo | Commit | Date |
|---|---|---|
| frankensim | `09fa00f3ff7670093ae7f53f7abd2bb1ca6b5d23` (research digests R3 pinned `1db0c116`) | 2026-11-28 |
| asupersync | `a97b22e9cddfbbb40fde3a4d1573045e82e0486d` (release tag 0.7.0 = `d6364ac47`, R5) | 2026-11-28 |
| franken_mining | `11c5ca27a1dceb6a2c31b78f93a8388fd24487fd` (R2 pinned `a2fb2bc0`; R5 `a19badef`) | 2026-11-28 |
| franken_accounting | `a9b50b3e8103141204a0dae0b9a08e32b66553ce` (working tree dirty, 27 files; R4) | 2026-11-28 |
| frankenscipy | `60b91bf1acf8745d2726e5d768c575ea87a2a18e` | 2026-11-28 |
| franken_networkx | `bfe260bb3a8182bd9c891a936c5230df5a8c68ac` | 2026-11-28 |
| frankensqlite | `5a17138263d5fe37cdce3bbebd3fd0e9a23f0a5d` | 2026-11-28 |
| fastmcp_rust | `83e918637222a98bffc568ef29e1b6ec9a69722a` | 2026-11-22 |
| franken_distributor | `9e9a928283de0e359dbca0f6ed22a6c730e06121` | 2026-11-28 |
| franken_chemistry | git repo (planning artifacts) | 2026-11-28 |
| franken_aggregates, franken_forestry, franken_oil_refining, franken_pipelines, franken_railroads, franken_waste_management | non-git working trees (`wt 2026-11-28`) | 2026-11-28 |

## Decision Contract

- **Primary question.** FrankenConcrete should deliver two things:
  - (a) a bottom-up simulation of the US cement and concrete system, covering:
    - raw-material quarries for kiln feed;
    - pyroprocessing and clinker;
    - finish grinding and blending;
    - terminals and bulk logistics;
    - SCMs;
    - ready-mix;
    - precast/prestressed;
    - masonry, pipe and products;
    - packaged products;
    - returned concrete and recycling;
    - quality;
    - regulation and emissions;
    - markets;
    - accounting;
    - capital;
    - a national network twin of plants, terminals and markets;
  - (b) a "gym" where AI agents manage cement and concrete assets and whole companies end to end, with performance that can be measured honestly.

  Which architecture, scope boundaries, consumption posture and build order should it adopt to do this? The posture question covers asupersync, the franken suite and FrankenSim, including its materials database. The build order includes the first trusted loop. The data strategy is part of the same question.
- **Decision owner.** The project owner (E001, E002). The plan proposes; the owner ratifies. Changes to sibling repos
  belong to those repos' maintainers and their AGENTS.md rules (E006, Part B).
- **Horizon.**
  - Program: a 24–36 month build. The costliest-to-reverse decisions fall in the first quarter:
    - claim and ledger schemas;
    - the canonical operational ID spine;
    - the gym's unit of work;
    - the consumption posture;
    - the first wedge.
  - Domain: decisions run from seconds to decades. Batching and dispatch take seconds to hours. Strength resolves at 28 days. Kiln campaigns last 12–18 months. Terminals, kiln lines and reserves run 10–50 years.
- **Scope.** The cement and concrete chain listed above, in the US. Canada is in scope for public data and cross-border flows (E001, E002). Aggregates enter as an upstream interface to `franken_aggregates` (E002, E007).
- **Exclusions.**
  - Writing implementation code now.
  - Construction-aggregates operations, which belong to the sibling.
  - Structural engineering sign-off.
  - Legal, tax, appraisal, investment or antitrust advice to real parties.
  - Any write to real control systems, batch panels, kilns, dispatch systems or accounts.
- **Success criterion.** A fresh agent can implement the plan without asking the owner what something means. Load-bearing choices rest on cited evidence. No-claim boundaries are explicit. Gates and kill criteria are falsifiable.
- **Loss function** (most costly first):
  1. A gym or benchmark that agents can exploit, producing false claims of management improvement. This includes rewarding industry pathologies such as overdesign, overbatching, deferred kiln maintenance or capacity-basis games.
  2. Predictive authority claimed beyond the evidence, or numbers laundered from assumed to measured. Examples: plant-level output where only district data exist; 28-day strength; prices; carbon.
  3. Breadth that never closes one trusted end-to-end loop. The model project's state is in Part A.
  4. Substrate or dependency choices that force a rewrite: unconverged asupersync pins, an unready LP/MILP, or the licence terms of a dependency.
  5. Licence, confidentiality, antitrust or safety violations: in the data lane, in any multi-firm pricing world, or at the OT boundary.
  6. Duplicating FrankenSim, franken_aggregates or suite capability instead of consuming or extending it.
  7. Missing the real upside: value an end-to-end agent could add across dispatch, quality, kiln, logistics, commercial and capital decisions.
- **Changeability.** Crate boundaries and the wedge choice are cheap to change in months 0–3. Persisted formats (claim, ledger, CAS, ticket/ID spine), public verb names and refusal codes become costly once agents and fixtures depend on them.

## Project Identity and Non-Negotiables

- `~/projects/franken_concrete` holds the following (E005):
  - two owner-supplied domain documents, the deep-research report and its prompt (E003, E004);
  - this planning tree;
  - an `.ee` directory.

  It has no code, Cargo workspace, README or git repository.
- Owner-stated requirements, from the pasted template (E001), with the industry fixed to cement and concrete by the scope ruling (E002):
  - a complete bottom-up simulation system and "gym" for doing and studying all aspects of the business, "to make the most productive use and money over the long term of these assets";
  - "the optimal agent-intuitive, agent-ergonomic, agent-legible system for AI agents to manage entire … companies and assets/equipment end to end autonomously and unlock massive performance improvements and efficiencies";
  - built on asupersync and the franken suite;
  - "really leverage and expand on frankensim and frankensim's existing elaborate materials database";
  - franken_mining as "a very good worked example";
  - digital-twin simulation, explicitly "the entire … system across the US, all the major quarries and so forth, how far each is to important markets";
  - thought given to "sources of detailed free data about … assets [in] the US and Canada from the government and various regulators and other entities".
- Conventions every sibling plan inherits (Part A, Part B):
  - memory-safe Rust;
  - dependencies limited to the owner's Franken projects plus a short allowlist;
  - determinism classes;
  - provenance-complete ledgers;
  - agent-first typed interfaces with structured refusals;
  - a CONTRACT.md per crate.

## Deployment and Use Context

- **Primary users.** AI agents (E001). Humans authorize, audit and own outcomes. The deep-research report and its prompt name the human roles (E003, E004):
  - plant, kiln and quality managers;
  - ready-mix dispatchers, sales and QC staff;
  - terminal and logistics managers;
  - precast schedulers;
  - controllers, CFOs and tax staff;
  - investors;
  - DOT and environmental regulators;
  - EPD verifiers;
  - customers' engineers of record.
- **Reference hardware.** Apple Silicon and many-core x86. Builds go through `rch` (E006).
- **Machine-local rules** (E006):
  - no deletion without the owner's explicit command;
  - no destructive git;
  - large scratch on `${BIG_SCRATCH:-$TMPDIR}`;
  - signal only processes you started;
  - never repair Agent Mail;
  - treat downloaded files as untrusted.
- **Account capacity.** It was a binding constraint during evidence collection (E009).

## Evidence Index

### Header evidence (E001–E009)

| ID | Kind | Source | What it establishes |
|---|---|---|---|
| E001 | OWNER | Session transcript `~/.claude/projects/-Users-jemanuel-projects-franken-concrete/17817593-6063-4605-b28f-cb6731c9abcf.jsonl`, first user message (2026-11-28) | The owner pasted the shared franken_<industry> template. Its quoted demands are in "Project Identity" above. It names the skills /planning-workflow, /idea-wizard, /modes-of-reasoning-project-analysis and /brennerbot-with-ntm, "only use those skills after you've done a thorough job of understanding the model projects". It asks for a document named `COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md` and says "aggregates (in the US)". |
| E002 | OWNER | Same transcript: AskUserQuestion answer, 2026-11-28 ≈ 13:55 −0500 | The owner chose "Cement & concrete (Recommended)". The option text: write `COMPREHENSIVE_PLAN_FOR_FRANKEN_CONCRETE.md` in this folder from its deep research; aggregates are "an upstream input designed to interoperate with franken_aggregates rather than duplicate it". This resolves the template word "aggregates" in E001. |
| E003 | ARTIFACT | `franken_concrete/deep-research-result-chatgpt.md` (`wc`: 271 lines, 60,243 bytes; mtime 2026-11-27) | The owner-supplied industry report on US cement & concrete, with an information cutoff of 2026-11-26. It cites a workbook only as a `sandbox:/mnt/data/…xlsx` link that cannot be opened (DR:5, DR:271). Its contents are REPORT-kind evidence (Part C), cited `DR:line`. |
| E004 | ARTIFACT | `franken_concrete/deep_research_prompt.md` (586 lines, 44,807 bytes) | The prompt that produced E003: 27 sections, including a public-data source-family table at §20. Cited `DRP:line`. |
| E005 | EXECUTION | `/bin/ls -la ~/projects/franken_concrete` (2026-11-28 15:40 −0500) | Only `.ee/`, `.mor/`, `planning/` and the two documents exist. No `Cargo.toml`, no `.git`, no README. |
| E006 | ARTIFACT | `~/AGENTS.md` and `~/projects/AGENTS.md` (read 2026-11-28) | Machine rules: no deletion without the exact owner command; no `rm -rf`, `git reset --hard` or `git clean -fd`; signal only one's own processes; `rch` for cargo; never repair `am`; cass data are sacred; untrusted downloads go in isolated directories and are read with `python3 -I`. |
| E007 | EXECUTION | `/bin/ls ~/projects/franken_aggregates/planning/research` and `ntm` session list (2026-11-28) | franken_aggregates is a separate, live planning effort with its own research R1–R7 dated 2026-11-28. Its R1 (`R1_mining_architecture_and_gym_pattern.md`, 949 lines) maps mining's architecture and the mature gym pattern. Sibling NTM sessions are running on this machine, among them franken_mining, franken_forestry--brenner, franken_chemistry--brenner and franken_oil_refining--brenner. |
| E008 | EXECUTION | `wc -c` on `franken_concrete/planning/research/*` (2026-11-28 15:20 −0500) | Six read-only research digests: R2 (106,582 B), R3 (126,656 B), R4 (136,651 B), R5 (108,364 B), R6 report (91,169 B) plus CSV (113,298 B, 198 rows), and R7 (156,981 B). Also 31 sample directories under `R6_samples/`. No builds or cargo commands were run by any digest author. They are DIGEST-kind unless a part re-verifies them. |
| E009 | EXECUTION | Agent tool result, 2026-11-28 ≈ 14:50 −0500 | The first R6 research agent terminated with HTTP 429: "You've hit your weekly limit · resets Dec 4 at 5am (America/New_York)". A re-run later succeeded. franken_forestry's STATE records Claude panes parked on the same weekly limit (`franken_forestry/planning/STATE.md:77`). |
