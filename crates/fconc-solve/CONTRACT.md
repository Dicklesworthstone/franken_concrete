# Exact linear optimization

## Inputs

`Program::solve` accepts an exact linear objective on 1–32 nonnegative variables, up to 128 closed
inequalities and a caller-supplied pivot budget. `Program::inspect` accepts a candidate vector in the
original objective's column order. `rawmix::Blend` binds dry-tonnage targets, nominal cost, custody and
loss-on-ignition references to the assay and modulus constraints.

## Outputs

An optimum carries a feasible point and dual multipliers with equal exact objectives. Infeasibility
carries nonnegative Farkas multipliers. Unboundedness carries a feasible origin and an improving
recession direction. A point audit returns its objective and signed constraint slacks. Raw blends
report achieved moduli, positive denominator margins and multipliers against the original model rows.

`Program::solve_with_budget` can also return a feasible incumbent with its recomputed objective and an
independently verified dual bound when available. Raw-mix calls verify the cost of the cheapest available inventory, using the marginal
unit price on the dry-tonnage lower row and discounts on cheaper stock caps. The original certificate-only solve methods retain their
refusal on interruption.

## Invariants

This public interface reexports the implementation in `fconc_core::solver::lp`. The M0 CLI uses this
same core implementation directly. The two-phase simplex uses checked rational arithmetic, Bland's
rule and one pivot budget across both phases and artificial-variable cleanup. `Program::verify`
checks every returned proof against the original objective, constraints and implicit nonnegativity.

`wide_lp::solve`, `wide_lp::blend` and `wide_lp::blend_in_box` answer as `Program::solve_with_budget`,
`Blend::solve_with_budget` and `Blend::solve_outer_with_budget` do. Where those refuse with 172 they solve once more
with whole numbers of any length over one common denominator (Bareiss 1968), by the same choice of rows and columns.
`wide_lp::verify` checks the proof against the original rows, in numbers of any length if `Program::verify` refuses
with 172. A mix on the way that does not fit two `i128` counts as no mix yet: 451. `wide_lp::solve_long` takes a
`KernelCtl`, of which one step is a pivot. Whoever stops it from outside gets what a budget of as many pivots gives.

## Refusals

Malformed dimensions or model inputs refuse with 455, budget exhaustion with 451, a false certificate
with 453, and an unrepresentable rational operation with 172. `wide_lp::solve` refuses with 172 only where the answer
itself or an input row does not fit two `i128`; `wide_lp::blend` and `wide_lp::blend_in_box` only for an input row, and
give an answer of any length. Raw-mix inputs additionally require declared feed custody, a loss-on-ignition basis and
positive denominator floors.

## What it does not claim

The implementation covers bounded-size exact linear programs. A raw-meal result describes the supplied
pre-fuel dry assays, costs, support and modulus windows. It carries no operational authority, physical
coverage probability or claim about unmodeled fuel ash, plant conditions or minor species.

## Concrete mix proportions

The reexported `mix` module provides the concrete-mix half of the bounded BD-020 solver slice:
minimum-cost absolute-volume proportions over supplied dry powders and oven-dry aggregates, with SSD
aggregate densities and explicit full-deficit water uptake. The model enforces inventory, source minima,
cementitious mass, dosage w/cm and combined SCM limits. It returns the same independently verified
LP certificates and feasible budget outcomes as the raw-meal model. Its batch reconstruction checks
moisture-corrected scale masses, total/dosage water, volume and cost. No strength prediction or material
qualification is inferred from a feasible LP.
