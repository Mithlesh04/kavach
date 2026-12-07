# std.tensor.Tensor.reshape

`t.reshape(shape: [Int]) -> Tensor<T>`: the same numbers in a shape that counts as many. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-six-into-three-rows](basic-six-into-three-rows.kav) | basic | positive | the same numbers in another shape |
