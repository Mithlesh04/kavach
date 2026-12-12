# std.tensor.Tensor.sum

`t.sum() -> T`, `t.sum(axis: Int)`: the sum of every number, or along one axis. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-all-and-each-row](basic-all-and-each-row.kav) | basic | positive | the sum, or the sums along an axis |
| [basic-after-adding-a-number](basic-after-adding-a-number.kav) | basic | positive | the sum after `x + 1.0` |
| [basic-of-squares](basic-of-squares.kav) | basic | positive | the sum of `m ** 2.0` |
| [basic-each-column](basic-each-column.kav) | basic | positive | each column with `axis: 0` |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
