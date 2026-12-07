# std.tensor.Tensor.sum

`t.sum() -> T`, `t.sum(axis: Int)`: the sum of every number, or along one axis. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-all-and-each-row](basic-all-and-each-row.kav) | basic | positive | the sum, or the sums along an axis |
