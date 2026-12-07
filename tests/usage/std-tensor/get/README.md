# std.tensor.Tensor.get

`t.get(at: [Int]) -> T?`: the number at `at`, or `none` when an index is out of range. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-in-and-out-of-range](basic-in-and-out-of-range.kav) | basic | positive | a number or none |
