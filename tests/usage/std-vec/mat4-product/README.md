# std.vec.Mat4.product

`a.product(b)`: `b` then `a`, so `a.product(b) @ v` is `a @ (b @ v)`. Spec [14.28](../../../../docs/spec/14-standard-library/28-vec.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.vec` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-scale-then-move](basic-scale-then-move.kav) | basic | positive | one matrix after another |
| [basic-same-as-one-after-another](basic-same-as-one-after-another.kav) | basic | positive | `a.product(b) @ v` is `a @ (b @ v)` |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.vec` is experimental (spec 12.8): basic cases only until it is stable |
