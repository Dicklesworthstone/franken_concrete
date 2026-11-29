# Round-2 verification: brief

You are one of two independent verifiers. Round 2 of the fresh-eyes review of the FrankenConcrete plan returned 79
findings. The lead settled them as rulings G01–G12 and decisions D1–D7. Four part fixers then edited the parts, and
the lead edited the lead files. Your job is to check, against the current text, whether each finding assigned to you
is actually resolved, and whether the edits introduced new defects. You are not asked to agree with the rulings.
Report what the text says.

## Paths

- The repository root is `/Users/jemanuel/projects/franken_concrete`. Everything below is relative to
  `planning/`.
- The parts are `plan_parts/*.md`, plus `PLAN_SPINE.md`. The assembled plan,
  `../COMPREHENSIVE_PLAN_FOR_FRANKEN_CONCRETE.md`, is generated from them. Read either one, but cite **part:line**.
- The round-2 records are in `integrate/fresh_eyes_v11/round2/`:
  - `R2-A.md` … `R2-E.md`: the findings;
  - `LEAD_RULINGS_R2.md`: G01–G12 and, at the end, "Round 2b" D1–D7;
  - `FIX_R2_*.md`: what each fixer says it changed, with a "Round 2b" section each.
- The lead's edits are to `P01_lead.md`, `P6_lead.md`, `P7_lead.md`, `APP_D_lead.md`, `APP_G_lead.md`,
  `APP_H_lead.md` and `PLAN_SPINE.md`. The lead's own list of what it changed is not given to you on purpose: check
  the text itself.

## Rules (binding)

- **Read only.** Edit nothing except your one report file. No network, no git commands that change state, no Agent
  Mail, and no sibling repositories.
- Run Python only as `python3 -I`. You may run the checks:
  - `python3 -I tools/integrate/xref.py ../COMPREHENSIVE_PLAN_FOR_FRANKEN_CONCRETE.md` (49 undefined ids is the known
    baseline: source-pass attributions);
  - any small script of your own, kept in
    `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-concrete/17817593-6063-4605-b28f-cb6731c9abcf/scratchpad/r2verify_<your id>/`.
    Create that directory by writing a file into it with the Write tool. Never redirect shell output to a
    `$VARIABLE` path.
- Never run `assemble.py`.
- A fixer's claim is not evidence. Open the cited lines.

## Method

1. For every finding assigned to you, read the finding, its ruling (the G or D that names it), and the current text
   at every place the finding cites. Then search for the same defect elsewhere, because the finding may cite only one
   instance.
2. Give one verdict per finding:
   - **RESOLVED.** The defect is gone everywhere you looked.
   - **PARTIAL.** It is fixed in some places but not others, or fixed in a way that leaves part of the problem. Say
     exactly what remains, with part:line.
   - **OPEN.** Nothing changed, or the change does not address the defect.
   - **REJECTED-OK.** A fixer rejected it with evidence, and you agree with that evidence.
3. **Regression sweep.** The round introduced these rules. Search the whole plan for text that still contradicts
   them, and report each hit with part:line:
   - G01: one exit rule for all milestones (pass, fired kill under the default residual exit, IE verdict, `NotRun`).
     Watch for "all green, or kills … recorded", "different exits", "pre-named fallback" used as an exit, a residual
     exit that is the failed gate's own pass rule, and any kill whose class is `InsufficientEvidence`.
   - G02 and D1: an IE verdict needs `ie_allowed` and a registered design; reruns spend α_i = 2α₁/[i(i+1)] on one
     ledger. Watch for "fresh α" offered as a rerun budget, and for rerun schedules in the old form α/[i(i+1)].
   - D3: an IE verdict never removes modelling content.
   - D7: no "2.94 SD".
   - G04: each type has one home; watch for a type defined twice, or a type cited from a module the atlas does not
     list.
   - G06: no FA certificate or runtime leg at M2.
   - G07: the twin clock counts from t0.
   - Bead table (P7 §43): each gate's bead depends, directly or through ancestors, on the beads that build what the
     gate needs. Spot-check the beads named in R2A-04, R2A-10, R2A-11, R2A-19, R2D-02 and R2D-03.
4. Report anything else you find that is wrong in the round-2 edits: a number that does not reproduce, a reference
   to an id that is not registered, or two parts that now disagree. Severity: high (an implementer would build the
   wrong thing or a gate cannot be evaluated), medium, or low.

## Report

Write `integrate/fresh_eyes_v11/round2/VERIFY_R2_<your id>.md` with:
- a verdict table: `| Finding | Verdict | Evidence (part:line) | What remains |`, one row per assigned finding;
- a regression table: `| Rule | Part:line | Quote | Problem |`;
- new defects: `| Id | Severity | Part:line | Problem | Suggested fix |`, numbered `V<your id>-nn`;
- the commands you ran and their result lines.

When you finish, reply in at most 12 lines: your verdict counts, the regressions and new defects by severity, and
the three most important items.

## Assignments

- **Verifier 1:** every finding in `R2-A.md` (20) and `R2-B.md` (21).
- **Verifier 2:** every finding in `R2-C.md` (9), `R2-D.md` (13) and `R2-E.md` (16).

Both of you run the full regression sweep in step 3.
