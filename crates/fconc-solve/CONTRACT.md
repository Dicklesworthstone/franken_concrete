# Small linear programs

`Program::solve` minimizes an exact linear objective on nonnegative variables subject to closed linear inequalities.
The bounded two-phase simplex uses rational arithmetic, Bland's pivot rule and a caller-supplied pivot budget.
The result is independently checkable with `Program::verify`. An optimum provides the primal point and matching dual lower bound.
An empty feasible set provides nonnegative Farkas multipliers. An unbounded objective provides a feasible origin
and improving recession direction. Variable bounds are implicit nonnegativity and explicit caller rows.

This exact solver accepts at most 32 columns and 128 rows. Budget exhaustion refuses with 451, malformed dimensions
with 455 and a false certificate with 453. Arithmetic uses the core's checked rational size budget. Larger-scale and
floating-point search remain outside this implementation.
