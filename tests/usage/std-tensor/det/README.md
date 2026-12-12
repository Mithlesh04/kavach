# std.tensor.Tensor.det

`a.det() -> T`: the determinant of a square matrix. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-of-a-diagonal](basic-of-a-diagonal.kav) | basic | positive | the determinant |
| [basic-of-a-full-matrix](basic-of-a-full-matrix.kav) | basic | positive | a matrix with no zeros |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
