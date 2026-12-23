# fconc-mirror CONTRACT (`M0:AP`)

The public-data edge (plan P5B §33.3 to §33.5, `ADR-DATA-01`, `BD-003`). At M0 it holds no capture code: it gives the
core's source-rights rules under this crate's name.

## Inputs

Source rights, grants and requests for use, as the types of `fconc_core::source_rights` and `fconc_core::conf`, which
this crate re-exports.

## Outputs

An `AuditReport`: the effective right for one operation, and every violation with its refusal code.

## Invariants

There is one copy of the rules, in `fconc-core`; see "Source-rights admission" in `crates/fconc-core/CONTRACT.md`. The
only dependency is `fconc-core`, and no crate of the main closure may depend on this one (522). `GATE-DATA-01` (`xtask
check-data-rights`) runs the rules on the real registry.

## Refusals

Those of the two modules, unchanged. This crate adds none.

## What it does not claim

It fetches nothing. The scripts under `tools/week1/` capture first prints; they are Python and do not call this crate.
