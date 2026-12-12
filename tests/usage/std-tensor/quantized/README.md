# std.tensor.Quantized

`Quantized(format: Quant, shape: [Int], blocks: Bytes)`: a quantized tensor of `shape` whose blocks are the bytes `blocks`, as a model file holds them, not copied. `q.format`, `q.shape` and `q.blocks` give them back. Its invariant: a last size that is a multiple of 32, and exactly one block for every 32 numbers. Spec [14.35](../../../../docs/spec/14-standard-library/35-quantized.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-made-from-bytes](basic-made-from-bytes.kav) | basic | positive | made from bytes, its fields read |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |

Blocks of the wrong length: conformance [quantized-blocks-of-the-wrong-length-panic](../../../conformance/14-standard-library/quantized-blocks-of-the-wrong-length-panic.kav).
