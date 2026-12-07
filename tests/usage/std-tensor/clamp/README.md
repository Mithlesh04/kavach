# std.tensor.Tensor.clamp

`t.clamp(lo: T, hi: T) -> Tensor<T>`: each number limited to `lo..=hi`. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-into-a-range](basic-into-a-range.kav) | basic | positive | each number limited |
