# std.tensor.random_from

`tensor.random_from<T: Floating>(key: random.Key, shape: [Int]) -> Tensor<T> ! MemoryError`: each number as `key.uniform<T>()` gives it, with no `uses Random`. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md), keys in [14.15](../../../../docs/spec/14-standard-library/15-random.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-numbers-from-a-key](basic-numbers-from-a-key.kav) | basic | positive | the shape asked for, every number from 0.0 up to 1.0 |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
