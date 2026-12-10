# std.tensor.Quant

`Quant.Q8`, `Quant.Q4`: the two layouts of a quantized tensor, as GGUF's `Q8_0` and `Q4_0`: 8 bits for each number in a block of 34 bytes, or 4 in a block of 18. Spec [14.35](../../../../docs/spec/14-standard-library/35-quantized.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-both-layouts](basic-both-layouts.kav) | basic | positive | each layout's block size |
| n/a | forms | | one way to write it: the call the basic case shows |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `quant`: a value a function gave, in a variable and an expression |
| n/a | types | | a union of two variants, with no type parameter |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `quant`: inside another expression |
| n/a | chain | | a variant has no method to call; nest passes it to `quantize` |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `quant`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `quant`: worked out in a module constant |
| [mix-records-in-a-loop.cases.toml](../mix-records-in-a-loop.cases.toml) | mix | positive, 1 row | the row `quant`: on a record's field in a `for` loop over a list, shown in a template |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `quant`: on a union variant's payload in a `match` arm |
| n/a | edges | | it has two variants and nothing else: no value is at an edge |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `quant`: refused when compiling, with its fix |
| n/a | fails | | a variant never fails |
| [recipes-a-small-quantized-layer](../quantized-matmul/recipes-a-small-quantized-layer.kav) | recipes | positive | a small quantized layer, with `std.tensor.Quantized.matmul` |
| n/a | stages | | it has no `require` that values known while compiling could break (7.7), so every stage gives the same result |
