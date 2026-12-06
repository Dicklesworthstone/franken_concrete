# Small linear programs

`Program::solve` minimizes an exact linear objective on nonnegative variables subject to closed linear inequalities.
The bounded two-phase simplex uses rational arithmetic, Bland's pivot rule and a caller-supplied pivot budget.
The result is independently checkable with `Program::verify`. An optimum provides the primal point and matching dual lower bound.
An empty feasible set provides nonnegative Farkas multipliers. An unbounded objective provides a feasible origin
and improving recession direction. Variable bounds are implicit nonnegativity and explicit caller rows.

This exact solver accepts at most 32 columns and 128 rows. Budget exhaustion refuses with 451, malformed dimensions
with 455 and a false certificate with 453. Arithmetic uses the core's checked rational size budget. Larger-scale and
floating-point search remain outside this implementation.

## Dry raw-meal blending

`rawmix::Blend::solve` chooses nonnegative dry metric tonnes from up to twelve stockpiled lots to meet a specified tonnage
at minimum nominal cost. It enforces each supplied simultaneous assay member's LSF, SM and AM windows and a separate
positive denominator floor for each ratio. Every lot carries supplied custody and loss-on-ignition references.
Achieved moduli, denominator concentrations and row multipliers are reported against the original problem.
The support is the declared finite set of up to twelve pre-fuel dry assay members. This scope excludes fuel ash,
minor-species limits, and population-level tolerance or physical coverage claims.

## Independent oxide bounds

`Blend::solve_outer` optimizes on a supplied conservative outer box. For nonnegative dry draws, each ratio
inequality reaches its limiting value at an explicit face of the independent oxide bounds. The result includes
the attained ratio extrema and minimum denominator for each modulus. A contradiction applies to the box and
cannot establish infeasibility on a narrower physical joint set.
