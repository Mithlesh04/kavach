# std.tensor.Quantized.dequantize

`q.dequantize() -> Tensor<Float32>`: the quantized tensor's numbers as `Float32`s, each exactly its block's scale times its whole number. Spec [14.35](../../../../docs/spec/14-standard-library/35-quantized.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-q8-steps-of-a-quarter](basic-q8-steps-of-a-quarter.kav) | basic | positive | a `Q8` block of scale 0.25 |
| [basic-a-q4-byte](basic-a-q4-byte.kav) | basic | positive | Q4: the low and the high four bits of one byte |
| n/a | forms | | one way to write it: the call the basic case shows |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `quantized-dequantize`: a value a function gave, in a variable and an expression |
| n/a | types | | it always gives a `Tensor<Float32>`, whatever the layout |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `quantized-dequantize`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `quantized-dequantize`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `quantized-dequantize`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `quantized-dequantize`: worked out in a module constant |
| [mix-records-in-a-loop.cases.toml](../mix-records-in-a-loop.cases.toml) | mix | positive, 1 row | the row `quantized-dequantize`: on a record's field in a `for` loop over a list, shown in a template |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `quantized-dequantize`: on a union variant's payload in a `match` arm |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 2 rows | the rows `quantized-dequantize-q4-lowest`, `quantized-dequantize-q4-highest`: at an edge value, as each row's name says |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `quantized-dequantize`: refused when compiling, with its fix |
| n/a | fails | | it never fails: every block gives numbers; an `inf` scale gives `inf` or `NaN` (edges) |
| [recipes-a-small-quantized-layer](../quantized-matmul/recipes-a-small-quantized-layer.kav) | recipes | positive | a small quantized layer, with `std.tensor.Quantized.matmul` |
| n/a | stages | | it has no `require` that values known while compiling could break (7.7), so every stage gives the same result |

Known bytes of `Q8` and `Q4` blocks, and numbers within a step after a round trip: conformance `quantized-q8-*.kav` and `quantized-q4-*.kav` ([tests/conformance/14-standard-library](../../../conformance/14-standard-library/README.md)).
