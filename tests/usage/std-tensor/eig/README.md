# std.tensor.Tensor.eig

`a.eig() -> Eig<T>`: for a symmetric matrix, `values` smallest first, and `vectors`. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-of-a-diagonal](basic-of-a-diagonal.kav) | basic | positive | eigenvalues and eigenvectors |
| [basic-one-value-per-row](basic-one-value-per-row.kav) | basic | positive | the values of a 2 by 2: shape [2] |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
