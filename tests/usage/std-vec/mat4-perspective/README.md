# std.vec.Mat4.perspective

`Mat4.perspective(fov_y, aspect, near, far) -> Mat4<T>`: a perspective projection with depth from 0 to 1, as GPUs take it; `fov_y` is the view's height in radians, `aspect` its width over its height. Spec [14.28](../../../../docs/spec/14-standard-library/28-vec.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.vec` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-right-angle-view](basic-a-right-angle-view.kav) | basic | positive | the scale of x and y for a view a right angle high |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.vec` is experimental (spec 12.8): basic cases only until it is stable |
