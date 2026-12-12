# std.tensor.Tensor.cumsum

`t.cumsum(axis: Int? = none)`: the running sums along the axis, the last one for `none`. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-of-four](basic-of-four.kav) | basic | positive | running sums |
| [basic-a-matrix-by-rows](basic-a-matrix-by-rows.kav) | basic | positive | a matrix: along each row |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
