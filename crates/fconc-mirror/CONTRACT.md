# fconc-mirror CONTRACT (`M0:AP`)

The public-data edge (plan P5B §33.3 to §33.5, `ADR-DATA-01`, `BD-003`). At M0 it holds no capture code: it gives the
core's source-rights rules under this crate's name.

## Inputs, outputs, invariants and refusals

Those of `fconc_core::source_rights` and `fconc_core::conf`, which this crate re-exports; see "Source-rights admission"
in `crates/fconc-core/CONTRACT.md`. There is one copy of the rules. `GATE-DATA-01` (`xtask check-data-rights`) runs on it.

The only dependency is `fconc-core`. No crate of the main closure may depend on this one (522).

## What it does not claim

It fetches nothing. The scripts under `tools/week1/` capture first prints; they are Python and do not call this crate.
