# std.vec.Mat3.rotation_x

`Mat3.rotation_x(a) -> Mat3<T>`: turning by `a` radians around x, counterclockwise looking down it, as `Mat4`'s. Spec [14.28](../../../../docs/spec/14-standard-library/28-vec.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.vec` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-quarter-turn](basic-a-quarter-turn.kav) | basic | positive | a quarter turn around x |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.vec` is experimental (spec 12.8): basic cases only until it is stable |
