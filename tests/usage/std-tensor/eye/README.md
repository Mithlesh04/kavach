# std.tensor.eye

`tensor.eye<T: Number>(n: Int) -> Tensor<T> ! MemoryError`: `n` × `n`, 1 on the diagonal and 0 elsewhere. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-three-by-three](basic-three-by-three.kav) | basic | positive | the identity matrix |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
