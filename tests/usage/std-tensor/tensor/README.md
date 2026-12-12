# std.tensor.Tensor

`Tensor<T>` has any number of dimensions; `Tensor<T, dims: n>` has exactly `n`, and `Tensor<T, shape: [a, b, …]>` exactly that shape (2.9, not built yet). A tensor with the numbers may be given where one without them is asked for; the other way takes `try`, which fails with a `SizeError` when the value doesn't fit. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md), [2.9](../../../../docs/spec/02-types/09-generics.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-number-of-dimensions](basic-a-number-of-dimensions.kav) | basic | positive | `Tensor<Float, dims: 2>` as a parameter (not built yet) |
| [basic-an-exact-shape](basic-an-exact-shape.kav) | basic | positive | `Tensor<Float, shape: [2, 2]>` made with `try` (not built yet) |
| [basic-row-sums-keep-their-dims](basic-row-sums-keep-their-dims.kav) | basic | positive | dims written on a parameter and a result (not built yet) |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.tensor` is experimental (spec 12.8): basic cases only until it is stable |
