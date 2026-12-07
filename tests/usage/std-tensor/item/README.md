# std.tensor.Tensor.item

`t.item() -> T`: the one number of a tensor that holds exactly one, of any shape. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-of-a-one-by-one](basic-of-a-one-by-one.kav) | basic | positive | the one number |
