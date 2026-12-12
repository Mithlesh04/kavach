# std.vec.Mat3.inverse

`m.inverse()`: the matrix that undoes `m`, or `none` when its determinant is 0. Spec [14.28](../../../../docs/spec/14-standard-library/28-vec.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.vec` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-undoes-a-scaling](basic-undoes-a-scaling.kav) | basic | positive | the matrix that undoes |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.vec` is experimental (spec 12.8): basic cases only until it is stable |
