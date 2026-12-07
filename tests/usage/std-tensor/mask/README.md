# std.tensor.Tensor.mask

`t[mask] -> Tensor<T>`: the numbers where `mask` is `true`, in order. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-above-two](basic-above-two.kav) | basic | positive | numbers a mask picks |
