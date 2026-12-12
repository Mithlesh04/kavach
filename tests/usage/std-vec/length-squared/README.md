# std.vec.Vec3.length_squared

`a.length_squared()`: the length squared, with no square root; whole numbers too. Spec [14.28](../../../../docs/spec/14-standard-library/28-vec.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.vec` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-whole-numbers](basic-whole-numbers.kav) | basic | positive | the length squared |
| [basic-a-grid-cell](basic-a-grid-cell.kav) | basic | positive | a `Vec2<Int>` grid cell: 25 |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.vec` is experimental (spec 12.8): basic cases only until it is stable |
