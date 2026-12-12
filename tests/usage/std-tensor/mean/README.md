# std.tensor.Tensor.mean

`t.mean() -> T?`: the exact sum divided by the count, rounded once. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-of-four](basic-of-four.kav) | basic | positive | the mean |
| [basic-each-column](basic-each-column.kav) | basic | positive | each column with `axis: 0` |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
