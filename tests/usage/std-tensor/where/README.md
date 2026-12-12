# std.tensor.where

`tensor.where(mask, a, b) -> Tensor<T>`: `a`'s number where `mask` is `true`, else `b`'s. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-zero-below-three](basic-zero-below-three.kav) | basic | positive | choosing item by item |
| [basic-numbers-as-branches](basic-numbers-as-branches.kav) | basic | positive | a number as a branch: negatives become 0.0 |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
