# std.tensor.Tensor.logsumexp

`t.logsumexp()`: the `ln` of the sum of the numbers' `exp`s. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-zeros](basic-two-zeros.kav) | basic | positive | the log of the sum of exps |
