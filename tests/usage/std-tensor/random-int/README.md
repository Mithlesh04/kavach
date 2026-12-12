# std.tensor.random_int

`tensor.random_int(shape: [Int], from: Int, until: Int) -> Tensor<Int> uses Random`: each drawn as `random.int` draws it. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-dice](basic-dice.kav) | basic | positive | whole numbers in a range |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
