# std.vec.Vec2.length

`a.length()`: how long it is; needs `Float` or `Float32` parts. Spec [14.28](../../../../docs/spec/14-standard-library/28-vec.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.vec` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-six-and-eight](basic-six-and-eight.kav) | basic | positive | how long a vector is |
| [basic-a-point-in-space](basic-a-point-in-space.kav) | basic | positive | a `Vec3`: (3, 4, 0) is 5 long |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.vec` is experimental (spec 12.8): basic cases only until it is stable |
