# std.tensor.Tensor.norm

`t.norm()`: the square root of the sum of the squares. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-six-and-eight](basic-six-and-eight.kav) | basic | positive | the Euclidean norm |
| [basic-three-four-five](basic-three-four-five.kav) | basic | positive | the norm of [3.0, 4.0] |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
