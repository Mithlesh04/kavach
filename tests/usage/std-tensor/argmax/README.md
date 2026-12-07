# std.tensor.Tensor.argmax

`t.argmax() -> Int?`: the place of the first largest in `t.items`. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-first-of-a-tie](basic-first-of-a-tie.kav) | basic | positive | where the largest is |
