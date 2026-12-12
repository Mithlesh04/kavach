# std.vec.Quat.around

`Quat.around(axis, angle)`: turning by `angle` radians around the `Vec3` `axis`, normalized first. Spec [14.28](../../../../docs/spec/14-standard-library/28-vec.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.vec` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-quarter-turn-around-z](basic-a-quarter-turn-around-z.kav) | basic | positive | turning around an axis |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.vec` is experimental (spec 12.8): basic cases only until it is stable |
