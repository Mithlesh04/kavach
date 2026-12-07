# std.tensor.Tensor.map

`t.map(f: fn(T) -> U) -> Tensor<U>`: each number through `f`, the shape kept. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-squares](basic-squares.kav) | basic | positive | each number through a function |
