# std.tensor.normal_from

`tensor.normal_from<T: Floating>(key: random.Key, shape: [Int], mean: T = 0.0, std: T = 1.0) -> Tensor<T> ! MemoryError`: each number `mean + std * z`, `z` as `key.normal<T>()` gives it, with no `uses Random`. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md), keys in [14.15](../../../../docs/spec/14-standard-library/15-random.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-layer-weights](basic-layer-weights.kav) | basic | positive | the spec's layer of weights: a key folded, `std: 0.02`, shape [256, 256] |
| [basic-no-spread-gives-the-mean](basic-no-spread-gives-the-mean.kav) | basic | positive | `std: 0.0`: every number is the mean |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
