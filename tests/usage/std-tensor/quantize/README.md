# std.tensor.Tensor.quantize

`t.quantize(format: Quant) -> Quantized`: the tensor's numbers in blocks of 32, each block's scale chosen from its numbers, then each whole number as the nearest step. For `T: Floating`, with a last size that is a multiple of 32. Spec [14.35](../../../../docs/spec/14-standard-library/35-quantized.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-q8-scale-of-one](basic-q8-scale-of-one.kav) | basic | positive | `Q8`: scale 1.0, numbers rounded to the nearest step |
| [basic-q4-scale-is-negative](basic-q4-scale-is-negative.kav) | basic | positive | `Q4`: scale -1.0, the largest number 8 steps away |
| [basic-q8-of-a-matrix](basic-q8-of-a-matrix.kav) | basic | positive | the spec example: two blocks, and a number near 4.0 |
| [basic-q8-scale-rounded-up](basic-q8-scale-rounded-up.kav) | basic | positive | the spec example: scale 0x2009, then 127 and -63 |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
