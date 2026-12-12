# std.tensor.Tensor.std

`t.std(correction: Int = 1) -> T?`: the square root of the variance. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-of-eight](basic-of-eight.kav) | basic | positive | the standard deviation |
| [basic-of-a-matrix](basic-of-a-matrix.kav) | basic | positive | every number of a matrix |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
