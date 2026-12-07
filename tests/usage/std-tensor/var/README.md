# std.tensor.Tensor.var

`t.var(correction: Int = 1) -> T?`: the variance, dividing by `len - correction`. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-with-and-without-correction](basic-with-and-without-correction.kav) | basic | positive | the variance |
