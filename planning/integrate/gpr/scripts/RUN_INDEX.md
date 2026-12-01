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

Each output is deterministic across runs on one host. The digest is the sha256 of stdout, first 16 hex digits, under `python3 -I -S`.

**Registered tolerance (GATE-CAPSULE-01, 2026-11-30).** Some lines print a float's full repr, and its last bit
depends on the host's libm. On a Linux build worker (Python 3.14.4, glibc), `P3B/recompute.py` and
`lead/app_d_check.py` differ from the exact digests below in three lines. Each is an `erf`/`erfc` value that
differs in its 16th or 17th significant digit. Every number agrees to 15 significant digits, so no plan number
changes. The pinned digest is therefore the last column: stdout with every decimal float rewritten at 12
significant digits (`%.11e`, exponent written without sign or padding, as Rust's `{:.11e}` does). `xtask
check-capsule` requires that column and reports the exact one. Both columns were taken on macOS (Python 3.15.0, and
Python 3.9.6 gives the same). The 12-digit column was cross-checked against the Linux worker's output.

| Script | Recomputes | Input | stdout sha256 (exact, reference host) | at 12 significant digits (pinned) |
|---|---|---|---|---|
| `P2/nums.py` | P2's GPR numbers, including C081's boundary at its seeds (321/322/145/145), FX-CAL-STRATA-01 and FX-ID-CONF-06 | none | `4ebe9d1eb52df880` | `16b194defe278484` |
| `P3A/recompute.py` | H-3, KAT and cement-chain numbers | none | `9375a74d3ead6bf8` | `e629b88adf542b44` |
| `P3B/recompute.py` | acceptance statistics, the low-strength tree, the yield and moisture crossings | none | `cef10177a201f1fa` | `09bd658a3cf5c7b2` |
| `P3C/capnums.py` | capital and company numbers | none | `f464c619c820403b` | `2b5a781399c669f1` |
| `P3C/numbers.py` | market, regulation and carbon numbers | none | `d55eea7130099f14` | `e06d6bb6306ecd64` |
| `P3C/ghgrp_label.py` | E274: GHGRP Subpart H RY2023 by gas | `research/R6_samples/EPA-GHGRP/envirofacts_H_SUBPART_LEVEL_INFORMATION_RY2023.json` (sha256 `37d5aeed…`, E274's pin) | `9c17dbc20e72717c` | `8897026fbcbd48e8` |
| `P4/checks.py` | gym and agency statistics (sizes, CP bounds, Bonferroni bands, monitor budgets) | none | `a9372b7123c53e69` | `f032faafc6a11d01` |
| `P5A/nums.py` | substrate and wire numbers | none | `9394f49772f1a723` | `40f18b6ed5d9dffd` |
| `P5B/nums.py` | data-lane and twin numbers | none | `bb4c5bdcabfff3af` | `7ebf4344687b733b` |
| `lead/app_d_check.py` | every GPR-changed number in Appendix D | none | `eb9641e0fbbb3944` | `60603ded80b9f1f9` |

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
