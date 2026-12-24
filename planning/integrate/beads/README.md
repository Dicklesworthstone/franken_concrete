# The br issue graph built from plan §43

The workspace is `.beads/` at the repository root (prefix `fcb`). It was generated from the plan
parts on 2026-11-29 and then polished in twelve rounds (IR-29 records the plan changes those rounds made).

The reality check of 2026-12-22 and the work on the digital twin that followed it added the beads from BD-091 on, and
their gates (IR-31, plan §44).

**What is in it** (493 generated beads, plus the hand-made follow-up `fcb-u4k.18.2`):
- 5 milestone epics M0–M4;
- 122 seed beads, one per plan §43 row; a seed with children is an epic;
- 296 gate sub-beads, one per gate leg named in a seed's "done when";
- 67 kill beads, one per registered kill;
- 3 deliverable beads (the Day-1 tape, the M0 smoke run, BD-054's fixtures).

**Edges.**
- Seed dependencies are copied from §43.
- Every gate and kill bead depends on BD-090, the gate-record harness, and kill beads also depend on BD-060, the
  registry.
- Children inherit their parent's blocking.

**Tools** (`planning/tools/beads/`, run from the repo root with `python3 -I`).
- `model.py` parses the parts into `model.json`.
- `gen.py` writes `specs.json` and `desc/*.md`. It is deterministic.
- `own.py` gives every registered plan id that no §43 row or gate names one owning seed and writes `owners.json`.
  It uses a hand-made chapter-to-seeds map (`CHAPTER`), a few hand placements (`OVERRIDE`, and `HOME` for ids that a
  later bead mentions in passing), and signals from where the plan mentions each id. The next `gen.py` run writes
  each seed's "Plan specifications this bead owns" section.
- `check.py` runs the polish checks and exits 0 only when every check comes back empty: plan coverage, ids explained,
  every planned command owned, no decision due before its bead, §41 gate legs, rendering, structure and edges.
- `load.py` creates the beads and edges that do not exist yet.
- `sync.py` brings the existing beads in line with the specs. It also re-parents kills and reconciles their edges.
- `sync.py` refuses to shrink a description by more than half unless that key is passed as an argument, after review.
- `sync.py` leaves closed beads alone: a closed bead keeps the text it was closed with. A reopened one is updated.
- `counts.py` writes the counts above and those in the main README from `.beads/issues.jsonl`. With `--check` it only
  reports the stale ones, and `tools/head_green.py` refuses a commit that has any.

**State files.**
- `idmap.json` maps each spec key to its bead id: a seed id, `BD-x/GATE-y#n`, `kill/KILL-z` or `BD-x/deliverable`.
- `deps_done.json` records the edges added so far.
- `retired.json` lists the beads closed as not-a-leg.
- `owners.json` records each owned id's seed and why (`own.py`).
- `verb_owners.json` records which seed registers each planned command (`VERB_SEED` in `gen.py`).
- `PASSAGES` in `gen.py` lists plan passages quoted into a seed whose "done when" names them only by section.

**Change the plan, not the beads.** After a plan edit:
1. Run `assemble.py`.
2. Run `model.py`, `gen.py`, `own.py`, `gen.py`, `check.py`, `load.py` and `sync.py`, in that order.
3. Run `br dep cycles`, `br sync --flush-only` and `counts.py`.
