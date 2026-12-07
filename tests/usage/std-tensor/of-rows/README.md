# std.tensor.of_rows

`tensor.of_rows(rows: [[T]]) -> Tensor<T>`: a matrix from its rows, all of one length. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-rows](basic-two-rows.kav) | basic | positive | a matrix from its rows |
