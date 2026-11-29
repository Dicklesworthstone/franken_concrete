# Fresh-eyes round 3 on plan v1.1: common brief

You are one of five independent reviewers. Each reviewer has one lens (A–E, at the end of this file). You have not
seen this plan before, and that is the point. Work only from the files named here.

## The plan

- The assembled plan is `/Users/jemanuel/projects/franken_concrete/COMPREHENSIVE_PLAN_FOR_FRANKEN_CONCRETE.md`:
  17,748 lines, sha256 prefix `b859efc06d9590d1`.
- **It is generated.** The script `planning/tools/integrate/assemble.py` builds it from
  `planning/plan_parts/*.md` plus the binding spine `planning/PLAN_SPINE.md`. Cite every finding at its **part file
  and line** (for example `plan_parts/P5B.md:1197`), because fixes go in the parts. Add the assembled-plan line where
  it helps.
- **The product.** FrankenConcrete is a Rust workspace (crates `fconc-*`, binary `fconc`, refusal codes
  `FCONC-REF-nnn`). It holds a simulation of the US cement and concrete industry and a "gym" that scores decision
  policies in sealed simulated worlds. Milestones run M0 (months 0–3), M1 (6), M2 (12), M3 (18) and M4 (24).
- **Read first:** the integration rulings in P01 §0.6. List them with
  `rg -n '^\| IR-' planning/plan_parts/P01_lead.md`. IR-27 and IR-28 hold the last two review rounds' settlements.
- **What comes next.** The plan's bead table (P7 §43) and work packages (§42) will soon be turned into an issue graph
  that implementation agents execute. Defects there are expensive later, so they matter now.

## Owner rulings that are not findings

- **IR-13.** The franken suite (asupersync, frankensim, franken_accounting, frankensqlite and the rest) is the owner's
  own work. Never propose a licence-rider gate or a model-family gate.
- **Real is closed.** The program runs in Sim, Shadow and its own sealed worlds. Dispatch stays at L1 or below.
- **Scope.** The plan covers cement and concrete. Aggregates are an upstream interface to a separate project.

## The last rounds

- **Round 1** returned 107 findings, all fixed (`planning/integrate/fresh_eyes_v11/DISPOSITION_FE.md`).
- **Round 2** returned 79 findings, all fixed and then independently verified
  (`planning/integrate/fresh_eyes_v11/round2/DISPOSITION_R2.md`). It introduced these rules, recorded as IR-28:
  - **One milestone-exit rule:** a pass; a fired kill under the default residual exit; an `InsufficientEvidence`
    verdict on an `ie_allowed` gate whose run met its registered design; or `NotRun{reason}` for a data-conditional
    gate.
  - **Two labels that are not a gate's verdict:** report gates, and `ie_only` kill records (P6 §36.2 rule 8).
  - **One α ledger per claim:** reruns spend α_i = 2α₁/[i(i+1)].
  - **One home per type.**
- **Do not re-report** anything those files say is fixed, unless the current text still shows the defect. In that
  case, quote the current text.
- The round-2 edits are new text and have had only one verification pass, so they deserve a hard look.

## What to report

- **Severity:**
  - **critical:** the plan cannot be executed as written. Examples: a milestone can never exit, or a binding rule
    contradicts another binding rule on the main path.
  - **high:** an implementer following the plan would build the wrong thing. Also: a gate cannot pass or cannot
    fail as written, two binding statements contradict each other, or a load-bearing number is wrong.
  - **medium:** an ambiguity a careful implementer would have to stop and ask about.
  - **low:** a local error that misleads only slightly.
- Do not report wording or style preferences unless they cause a misreading.
- **Verify every finding against the current text, with an exact quote, before you write it.** Fewer real findings
  beat many weak ones. There is no quota. A checked "no material findings" in your lens is a valid and useful result.
- If a finding depends on a reading you are not sure of, say so and mark it `PLAUSIBLE` rather than `CONFIRMED`.

## Report format

Write your report to `planning/integrate/fresh_eyes_v11/round3/R3-<lens letter>.md`. Start with a one-paragraph scope
statement saying what you read and what you ran. Then give one block per finding:

```
### R3<lens>-nn · <severity> · CONFIRMED|PLAUSIBLE · <short title>
- Where: plan_parts/<file>:<line> (plan:<line>); any other locations involved
- Quote: "<exact current text>"
- Problem: <what is wrong and why it matters, with the evidence: the other quote, the computation, the rule>
- Fix: <the smallest change that resolves it, naming the owning part>
```

End with a table of counts by severity.

## Rules (binding)

- **Read-only.** The only file you may create or change is your own report. Never delete, move or overwrite any other
  file. Do not edit the plan, the parts, the spine, the tools or `AGENTS.md`.
- Write the report with the Write or Edit tool. Never use a shell redirect (`>`, `>>`, `tee`) to a `$VARIABLE` path.
- Run Python only as `python3 -I`. Do not run `assemble.py`; you do not need it.
- Do not open sibling repositories under `~/projects/` other than `franken_concrete`. Use no network and no Agent
  Mail. Run no git command that changes state.
- Read the plan with `rg` and ranged reads (`sed -n` or the Read tool with offset and limit). It is too large to read
  in one pass.

## Tools you may run (read-only)

- `python3 -I planning/tools/integrate/xref.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CONCRETE.md` (run from the repo root):
  undefined ids, refusal codes, § references, line widths. The 49 undefined ids it lists are known attributions to
  source-pass ids, and the 7 dangling § refs are external citations. Neither is a finding.
- `python3 -I /Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-concrete/17817593-6063-4605-b28f-cb6731c9abcf/scratchpad/gpr_lead/ms_check.py`:
  registered gates against §41. Two gates are outside §41 by design, and it shows 2 known heuristic mismatches.
- `python3 -I /Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-concrete/17817593-6063-4605-b28f-cb6731c9abcf/scratchpad/fe_lead/post_checks.py`:
  bead coverage, the bead DAG, and the capsule scripts' digests.
- The recompute capsule in `planning/integrate/gpr/scripts/`. Its index is `RUN_INDEX.md`; run a script with
  `python3 -I -S <path>`.
- Your own small scripts, kept in
  `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-concrete/17817593-6063-4605-b28f-cb6731c9abcf/scratchpad/r3_<lens letter>/`.
  Create that directory by writing a file into it with the Write tool.

When you finish, reply in at most 15 lines: your counts by severity and your three most important findings.

---

## Lens A: build order, milestones and the bead seed

Read P7 §41–§43 (`plan_parts/P7_lead.md`), P5A §30–§31 (the crate atlas and the dependency law), spine §S8, P01 §5.4
and §5.5, and P6 §36. Questions:
- Does each gate listed in §41 have the same milestone, and the same staged legs, as in its owning section?
- Are a gate's prerequisites available by its milestone (the GATE-MS-DAG-01 rule)? The prerequisites are its crates
  and modules, its contract maturity, its data clocks and its upstream capabilities.
- **Is the bead seed fit to become an issue graph?**
  - Does every bead have a concrete "done when"?
  - Is any bead too large to be one unit of work, or so vague that two agents would build different things?
  - Do the dependencies give a buildable order, with nothing needed that no bead builds?
  - Do the work packages agree with the beads?
- Is every kill listed at a milestone consistent with its owning text?

## Lens B: types, wire, CLI and refusals

Round 2 moved many types to new homes (`fconc-core::receipt`, `conduct`, `seam`, `units`, `time`, `det`, `status`;
`fconc-wire::fa_intent`). Questions:
- Is each Rust type defined once, and is every use consistent with that definition (field names, variants, types)?
- Does each crate home obey the dependency law (P5A §31), with no cycle?
- Is the wire rule (P2 ADR-GUARD-07) obeyed by every JSON example and every type that crosses the wire?
- For each CLI verb: are its milestone tags consistent with the gates and crates it needs, and do the CLI and MCP
  surfaces agree?
- For refusal codes:
  - Does each code have one meaning?
  - Is its exit class consistent between the owning text and the App I register?
  - Is any retired or withdrawn code still emitted?
  - Does every cited code exist?

## Lens C: numbers and statistics

Check numeric claims against their derivations: the capsule scripts, `RUN_INDEX.md`, the App C claims register and
App D. Recompute a meaningful sample yourself with `python3 -I`, prioritising numbers that decide a gate, a kill or
a bet. Then check:
- the power registers (FMT-POWER-1) that round 2 added: n, α, margin and power;
- α ledgers and FWER sums;
- Clopper–Pearson bounds and the exact-binomial size band;
- units and dates: data clocks against milestone months.

## Lens D: newcomer coherence

Read P01 (§0–§5) from start to end. Then read App G (the glossary), App B, App H and P6 §36. Read as a senior engineer
joining the project. Questions:
- Can you tell what to build in week 1, and why?
- Does every summary claim in P01 match its owning body section? Follow the § references for at least 25 claims and
  record which ones you checked.
- Is any term used before it is defined, or missing from the glossary?
- Does any part contradict an IR row, especially IR-28?
- Is any capability or bet promised with no gate or bead behind it?

## Lens E: integrity red team

Act as an adversary: an agent or a team under schedule pressure that wants a passing gate record or a milestone exit
without the capability behind it. Round 2's rules are the new target. Try to game them:
- **`NotRun` reasons.** Can a team claim `no_participants` or `too_few_units` to avoid a gate it would fail?
- **`ie_only` kill records and report gates.** Can either let a milestone exit without the capability?
- **The α ledger.** Can a registered design or margin be chosen after seeing data? Can a team mint a new
  `TaskEquivKey` or `ClaimKey` to get fresh α?
- **The seal.** Can anything cross it: per-act valuations, VOI aggregates, differencing?
- **Fallbacks.** Can a fallback or a default residual exit let a milestone exit too cheaply?

Cite the guards that already exist, so the report distinguishes real holes from holes the plan already closes. Read
P4 (the gym) §27–§29, P2 §10 (forecast lanes), P6 §36, P7 §41 and the IR rows first. Then follow references.
