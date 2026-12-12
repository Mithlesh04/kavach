# std.tensor.Tensor.eq

`a.eq(b)`: a mask, `true` where the numbers are equal. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-ones](basic-ones.kav) | basic | positive | equal, item by item |
| [basic-against-a-number](basic-against-a-number.kav) | basic | positive | a number on the right |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
