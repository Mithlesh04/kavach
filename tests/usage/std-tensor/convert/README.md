# std.tensor.Tensor.convert

`Tensor<U>(t)`: each number converted to `U`, as `U(x)` converts one. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-whole-numbers-to-floats](basic-whole-numbers-to-floats.kav) | basic | positive | each number converted |
