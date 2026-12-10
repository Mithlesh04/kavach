# std.tensor.Tensor.quantize

`t.quantize(format: Quant) -> Quantized`: the tensor's numbers in blocks of 32, each block's scale chosen from its numbers, then each whole number as the nearest step. For `T: Floating`, with a last size that is a multiple of 32. Spec [14.35](../../../../docs/spec/14-standard-library/35-quantized.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-q8-scale-of-one](basic-q8-scale-of-one.kav) | basic | positive | `Q8`: scale 1.0, numbers rounded to the nearest step |
| [basic-q4-scale-is-negative](basic-q4-scale-is-negative.kav) | basic | positive | `Q4`: scale -1.0, the largest number 8 steps away |
| [basic-q8-of-a-matrix](basic-q8-of-a-matrix.kav) | basic | positive | the spec example: two blocks, and a number near 4.0 |
| [basic-q8-scale-rounded-up](basic-q8-scale-rounded-up.kav) | basic | positive | the spec example: scale 0x2009, then 127 and -63 |
| n/a | forms | | one way to write it: the call the basic case shows |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `quantize`: a value a function gave, in a variable and an expression |
| [types.cases.toml](../types.cases.toml) | types | positive, 1 row | the row `quantize-float32`: on another item type, as each row's name says |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `quantize`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `quantize`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `quantize`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `quantize`: worked out in a module constant |
| [mix-records-in-a-loop.cases.toml](../mix-records-in-a-loop.cases.toml) | mix | positive, 1 row | the row `quantize`: on a record's field in a `for` loop over a list, shown in a template |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `quantize`: on a union variant's payload in a `match` arm |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 3 rows | the rows `quantize-zeros`, `quantize-q8-largest`, `quantize-q4-largest`: at an edge value, as each row's name says |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `quantize`: refused when compiling, with its fix |
| [fails.cases.toml](../fails.cases.toml) | fails | failure, 3 rows | the rows `quantize-not-32`, `quantize-q8-one-past-largest`, `quantize-q4-one-past-largest`: a value worked out while running breaks its contract or a shape rule: a panic |
| [recipes-a-small-quantized-layer](../quantized-matmul/recipes-a-small-quantized-layer.kav) | recipes | positive | a small quantized layer, with `std.tensor.Quantized.matmul` |
| n/a | stages | | its `require`s read the tensor itself, which is never a known value (1.8 names literals and constants of them), so they are checked only while running: see the fails row; every stage gives the same result |
