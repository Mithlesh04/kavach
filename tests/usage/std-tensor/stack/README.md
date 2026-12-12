# std.tensor.stack

`tensor.stack(parts: [Tensor<T>], axis: Int = 0)`: the parts, all of one shape, along a new axis. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-rows](basic-two-rows.kav) | basic | positive | parts along a new axis |
| [basic-the-shape-of-a-stack](basic-the-shape-of-a-stack.kav) | basic | positive | two vectors of two: shape [2, 2] |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
