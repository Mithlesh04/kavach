# std.tensor.Quantized.dequantize

`q.dequantize() -> Tensor<Float32>`: the quantized tensor's numbers as `Float32`s, each exactly its block's scale times its whole number. Spec [14.35](../../../../docs/spec/14-standard-library/35-quantized.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-q8-steps-of-a-quarter](basic-q8-steps-of-a-quarter.kav) | basic | positive | a `Q8` block of scale 0.25 |
| [basic-a-q4-byte](basic-a-q4-byte.kav) | basic | positive | Q4: the low and the high four bits of one byte |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |

Known bytes of `Q8` and `Q4` blocks, and numbers within a step after a round trip: conformance `quantized-q8-*.kav` and `quantized-q4-*.kav` ([tests/conformance/14-standard-library](../../../conformance/14-standard-library/README.md)).
