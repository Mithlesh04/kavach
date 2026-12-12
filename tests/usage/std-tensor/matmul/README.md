# std.tensor.Tensor.matmul

`a @ b`: the matrix product, as NumPy's `matmul`; `a.matmul(b, fast: true)` the same, as fast as the machine allows. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-matrix-and-a-column](basic-a-matrix-and-a-column.kav) | basic | positive | the matrix product |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
