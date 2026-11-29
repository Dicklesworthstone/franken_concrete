# Round-2 part fixers: brief

You are one of four part fixers working in parallel. Read these files first:

1. `LEAD_RULINGS_R2.md` in this directory. These are the binding rulings G01–G12, which the plan records as IR-28.
   Its "Rules for fixers" section binds you.
2. The five review reports in this directory, `R2-A.md` … `R2-E.md`. Read the findings assigned to you in full, and
   any others that touch your parts.
3. `BRIEF.md` in this directory, which describes the plan's background, owner rulings and tools. Its read-only rule
   does **not** apply to you; your write scope is below.

**Paths.** The repository root is `/Users/jemanuel/projects/franken_concrete`. The parts are
`planning/plan_parts/*.md`. The assembled plan, `COMPREHENSIVE_PLAN_FOR_FRANKEN_CONCRETE.md`, is generated, so never
edit it.

## Write scope (binding)

- **Edit only your own part files**, listed under your assignment below. You also write your FIX file.
- **The lead edits the rest in parallel.** That covers P01_lead, P6_lead, P7_lead, the APP_* files,
  `PLAN_SPINE.md` and the tools. Never touch those. If your fix needs a change there, put it under "Requests to the
  lead" in your FIX file.
- **Other fixers edit the other parts.** If your fix needs a change in another fixer's part, put it under "Requests to
  other parts". Never edit that part.
- Never delete any file, and never delete history from the text. Mark retired items retired, and never reuse a code.
- **How to edit.**
  - Use the Edit tool, or `python3 -I` with assert-once replacements.
  - Never use a shell redirect to a `$VARIABLE` path.
  - Keep prose lines at 118 columns or fewer.
  - Keep each `PART-REGISTERS` row on one line: `ID | meaning | §`.
- **New ids.** Register every new id (kill, OPEN, fixture or type-bearing format) in your part's register block.
  Before you choose a number, check the next free one with `rg` across all the parts.
- **Checking your work.** Run `python3 -I planning/tools/integrate/assemble.py --out <your scratch path> --stats`
  from the repo root, then `python3 -I planning/tools/integrate/xref.py <that output>`.
  - Use `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-concrete/17817593-6063-4605-b28f-cb6731c9abcf/scratchpad/r2fix_<your id>/`
    as your scratch path. Create it with the Write tool, by writing a file into it.
  - Never run `assemble.py` without `--out`.
  - An id the lead or another fixer has not yet registered may show as undefined. List it in your FIX file; it is
    not your error.
- No network, no Agent Mail, no git commands that change state, and no sibling repositories.

## Method

1. **Verify every assigned finding against the current text before you change anything.** A finding that is wrong is
   REJECTED, with the evidence. A finding that is partly right is PARTIAL, with what you changed and why the rest
   stays.
2. **Apply the rulings exactly.** If a ruling is wrong for your part, the text shows that it would break something,
   so do not apply it. Say why under "Requests to the lead".
3. **Audit every kill in your parts against G01**, not only the cited ones:
   - **(a)** A residual exit must not be the failed gate's own pass rule, nor the negation of the trigger. Use the
     default (§36.4), "the disposition is recorded, the quarantine is in force, and the fallback's gates are green",
     or real criteria.
   - **(b)** A reopen condition is labelled Reentry.
   - **(c)** No kill fires with class `InsufficientEvidence`. Make that branch an "IE verdict (no kill)" with its
     fallback.
   - **(d)** An integrity kill says that no dependent claim survives the breach.
4. **Do not oversimplify, and do not drop features.** Keep fixes minimal and local, but complete.

## Report

Write `planning/integrate/fresh_eyes_v11/round2/FIX_R2_<your id>.md`. It holds:
- **A findings table:** `| Finding | Verdict (FIXED, PARTIAL or REJECTED) | Change (part:line) |`, with every assigned
  finding.
- **A G01 kill-audit table:** `| Kill | Part:line | Before (exit, class) | After |`, with every kill in your parts.
- **New ids registered.**
- **Requests to the lead,** and **requests to other parts**.
- **Checks:** the commands you ran and their result lines.

When you finish, reply in at most 12 lines: your counts, any REJECTED items, and the requests to the lead.

---

## Fixer P2_P3A: `plan_parts/P2.md` and `plan_parts/P3A.md`

**P2:** R2B-04 (the `LoadEvent` side), R2B-06, R2B-07 (cite P4's `Envelope`), R2B-11 (own `Co2Origin`), R2B-15
(`CarbonState`), R2B-17 (P2's register exits), R2B-18 (P2's fix-command examples), R2B-20, R2B-21 (define
`AnchoredTime` once in §12), R2C-05, R2D-01, R2D-02 (OPEN-FCST-1 due in Week 1), R2D-04 (GATE-GEN-01 is
integrity-class), R2E-12 (the P2 side), R2E-16, and G01 for every P2 kill.

**P3A:** R2B-09 (`SeamOwnership` from `fconc-core::seam`), R2B-10, R2B-11 (`CarbonOrigin` gives way to `Co2Origin`),
R2B-03 (the P3A citations of `CertScope`, now `fconc-core::receipt`), R2E-01 (GATE-SCMNET-01's power-register line),
and G01 for every P3A kill. Seven of them use `*Exit:*` as a reopen condition.

## Fixer P3B_P3C: `plan_parts/P3B.md` and `plan_parts/P3C.md`

**P3B:** R2B-04 (`DischargeTerm`, `TermSource` and `ClockAnchor` move to `fconc-core::conduct`, and
`ReturnDisposition` is new), R2B-17 (P3B's register exits), R2C-01, R2E-01 (the power-register lines for GATE-PLACE-02
and GATE-MATLAB-01), and G01 for every P3B kill.

**P3C:** R2A-05 (G06), R2B-11 (`Origin` gives way to `Co2Origin`), R2B-12 (milestone and backing-module tags on verbs;
`fix_cmd: null` for verbs that ship later), R2B-15 (cite P4's `CashClass` and P2's `CarbonState`, and keep
`MarketMode`), R2B-16 (a reserved row for 133), R2B-21, R2C-04, and G01 for every P3C kill. Twelve of them use
"Exit and reentry".

## Fixer P4: `plan_parts/P4.md`

R2A-03 (VOI-01's text, aligned with P5B's statistic), R2A-11 (KILL-SURF-ERGO's workbench arm at M3; an OPEN row and
`NotRun{no_participants}` for GATE-WORKBENCH-01's participants), R2B-01, R2B-03 (the receipt types move to
`fconc-core::receipt`, and the disposition becomes `ReceiptDisposition`), R2B-05, R2B-07 (`pub struct Envelope`),
R2B-08, R2B-13, R2B-15 (cite P3C's `MarketMode`; own `CashClass`), R2B-18 (`explain`, `brief`), R2B-21 (P4's time
types), R2C-03, R2C-06, R2D-04 (KILL-CEGIS-1 and KILL-WORKBENCH-1), R2E-01 (the power-register lines for VOI-01 and
WORKBENCH-01), R2E-02, R2E-03, R2E-04 (K-2, G-POST-1, K-9), R2E-05, R2E-06, R2E-07 (with G01 for every P4 kill;
KILL-GYM-SEAL is an integrity kill), R2E-08 (define `TaskEquivKey`), R2E-09, R2E-11, R2E-14 and R2E-15.

## Fixer P5A_P5B: `plan_parts/P5A.md` and `plan_parts/P5B.md`

**P5A:** R2A-02, R2A-12, R2A-15 (KILL-CORE's denominator), R2B-03 (atlas and module rows for `fconc-core::receipt`,
`conduct` and `seam`), R2B-09 (the law gains the edge `fconc-materials` → `fconc-wire`; `SeamOwnership` moves to
`fconc-core::seam`), R2B-12 (the gen-verbs rule and a maturity row for every crate), R2B-14, R2B-15 (`FaIntentState`),
R2B-18 (`solve explain`), and G01 for every P5A kill.

**P5B:** R2A-03, R2A-06, R2A-07, R2A-13, R2A-16, R2B-02, R2B-19, R2C-02, R2C-07, R2C-08, R2D-01 (P5B:537), R2D-08,
R2E-01 (the power-register lines for OBS-01 and TWIN-LANE-01), R2E-04 (`VoiRealized`), R2E-10, R2E-12 (IW-11's
family), R2E-13, and G01 for every P5B kill.
