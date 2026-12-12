# std.tensor.Tensor.slice

`t[0:2, :, #1]`: a slice, as a new tensor; a slice keeps its dimension. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-block-of-a-matrix](basic-a-block-of-a-matrix.kav) | basic | positive | part of a tensor |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
