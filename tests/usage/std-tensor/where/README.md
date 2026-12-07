# std.tensor.where

`tensor.where(mask, a, b) -> Tensor<T>`: `a`'s number where `mask` is `true`, else `b`'s. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-zero-below-three](basic-zero-below-three.kav) | basic | positive | choosing item by item |
