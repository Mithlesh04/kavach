# std.tensor.Quantized.matmul

`q @ x -> Tensor<Float32>`: the product of a quantized matrix, `[n, k]`, and a vector of `Float32`s, `[k]`: a vector `[n]`. Each block's products are added as `Float`s, times its scale, and each row's total is rounded once to `Float32`. Spec [14.35](../../../../docs/spec/14-standard-library/35-quantized.md#the-product).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-rows-of-one-step](basic-rows-of-one-step.kav) | basic | positive | rows of 127 and -127 times ones |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |

The order of its sums, sizes that don't match, and agreeing with the dequantized product: conformance `quantized-product-*.kav` ([tests/conformance/14-standard-library](../../../conformance/14-standard-library/README.md)).
