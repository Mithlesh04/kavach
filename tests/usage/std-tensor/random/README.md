# std.tensor.random

`tensor.random<T: Floating>(shape: [Int]) -> Tensor<T> ! MemoryError uses Random`: each number from 0 up to, not including, 1. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-repeats-under-a-seed](basic-repeats-under-a-seed.kav) | basic | positive | numbers from 0 below 1 |
