# std.tensor.Quant

`Quant.Q8`, `Quant.Q4`: the two layouts of a quantized tensor, as GGUF's `Q8_0` and `Q4_0`: 8 bits for each number in a block of 34 bytes, or 4 in a block of 18. Spec [14.35](../../../../docs/spec/14-standard-library/35-quantized.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-both-layouts](basic-both-layouts.kav) | basic | positive | each layout's block size |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
