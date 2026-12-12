# std.vec.Mat4.look_at

`Mat4.look_at(eye, target, up)`: a view from `eye` towards `target`, `up` pointing up. Spec [14.28](../../../../docs/spec/14-standard-library/28-vec.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.vec` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-eye-is-the-origin](basic-the-eye-is-the-origin.kav) | basic | positive | a view from a point |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.vec` is experimental (spec 12.8): basic cases only until it is stable |
