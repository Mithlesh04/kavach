# std.tensor.full

`tensor.full(shape: [Int], value: T) -> Tensor<T> ! MemoryError`: every number `value`. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-two-by-two](basic-a-two-by-two.kav) | basic | positive | every number the same |
