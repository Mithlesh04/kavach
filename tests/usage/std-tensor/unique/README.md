# std.tensor.Tensor.unique

`t.unique()`: every number once, sorted. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-with-repeats](basic-with-repeats.kav) | basic | positive | each number once |
| [basic-floats-sorted](basic-floats-sorted.kav) | basic | positive | floats, each once, sorted |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
