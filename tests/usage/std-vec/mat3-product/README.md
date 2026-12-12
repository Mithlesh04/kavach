# std.vec.Mat3.product

`a.product(b) -> Mat3<T>`: the matrix product, `b` then `a`, as `Mat4`'s. Spec [14.28](../../../../docs/spec/14-standard-library/28-vec.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.vec` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-scale-then-scale](basic-scale-then-scale.kav) | basic | positive | one scaling after another |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.vec` is experimental (spec 12.8): basic cases only until it is stable |
