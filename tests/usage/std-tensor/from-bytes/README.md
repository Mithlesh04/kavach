# std.tensor.from_bytes

`tensor.from_bytes<T: Number>(b: Bytes, shape: [Int]) -> Tensor<T>`: the little-endian numbers in `b`. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-int32s](basic-two-int32s.kav) | basic | positive | numbers stored as bytes |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
