# std.tensor.concatenate

`tensor.concatenate(parts: [Tensor<T>], axis: Int = 0)`: the parts one after another along the axis. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-vectors](basic-two-vectors.kav) | basic | positive | parts one after another |
