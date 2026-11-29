# Capsule run index (GPR scripts), 2026-11-29

This is the run index behind P6 §36.5's GATE-CAPSULE-01 claim, and it applies the fresh-eyes finding FE1-10.

**How to run.** Run every script from any directory with `python3 -I -S <path>`:
- No script takes a required argument.
- No script reads an absolute path; each resolves `planning/` from its own location.
- No script imports anything outside the standard library.
- `P4/checks.py` was ported from SciPy to the stdlib. Its output is byte-identical to the earlier SciPy run, all 75
  lines.
- `P3B/recompute.py` prints one optional SciPy cross-check line when site-packages are visible. Its pinned digest is
  taken under `-S`.

## Recompute set (reproduction is pinned)

Each output is deterministic across runs. The digest is the sha256 of stdout, first 16 hex digits, under `python3 -I -S`.

| Script | Recomputes | Input | stdout sha256 |
|---|---|---|---|
| `P2/nums.py` | P2's GPR numbers, including C081's boundary at its seeds (321/322/145/145), FX-CAL-STRATA-01 and FX-ID-CONF-06 | none | `4ebe9d1eb52df880` |
| `P3A/recompute.py` | H-3, KAT and cement-chain numbers | none | `9375a74d3ead6bf8` |
| `P3B/recompute.py` | acceptance statistics, the low-strength tree, the yield and moisture crossings | none | `cef10177a201f1fa` |
| `P3C/capnums.py` | capital and company numbers | none | `f464c619c820403b` |
| `P3C/numbers.py` | market, regulation and carbon numbers | none | `d55eea7130099f14` |
| `P3C/ghgrp_label.py` | E274: GHGRP Subpart H RY2023 by gas | `research/R6_samples/EPA-GHGRP/envirofacts_H_SUBPART_LEVEL_INFORMATION_RY2023.json` (sha256 `37d5aeed…`, E274's pin) | `9c17dbc20e72717c` |
| `P4/checks.py` | gym and agency statistics (sizes, CP bounds, Bonferroni bands, monitor budgets) | none | `a9372b7123c53e69` |
| `P5A/nums.py` | substrate and wire numbers | none | `9394f49772f1a723` |
| `P5B/nums.py` | data-lane and twin numbers | none | `bb4c5bdcabfff3af` |
| `lead/app_d_check.py` | every GPR-changed number in Appendix D | none | `eb9641e0fbbb3944` |

## Lint tools (no pinned output)

These scripts check the current plan text, so their output changes whenever the parts change. They are not part of
the reproduction set.

| Script | Checks | Default target |
|---|---|---|
| `P2/measure.py` | prose lines over 118 characters | `plan_parts/P2.md` |
| `P3C/widths.py` | lines over 118 characters | `plan_parts/P3C.md` |
| `P5B/width.py` | prose and code lines over 118 characters | `plan_parts/P5B.md` |
| `P4/linelen.py` | line lengths | `plan_parts/P4.md` |
| `P4/ids.py` | ids cited but not registered | `plan_parts/` |
| `P5A/check.py` | register rows across the parts | `plan_parts/` |
| `P5B/undef.py` | undefined ids and refusal codes in P5B | `plan_parts/P5B.md` |

Each lint tool takes an optional path argument that overrides its default target.
