# std.tensor.Quantized

`Quantized(format: Quant, shape: [Int], blocks: Bytes)`: a quantized tensor of `shape` whose blocks are the bytes `blocks`, as a model file holds them, not copied. `q.format`, `q.shape` and `q.blocks` give them back. Its invariant: a last size that is a multiple of 32, and exactly one block for every 32 numbers. Spec [14.35](../../../../docs/spec/14-standard-library/35-quantized.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-made-from-bytes](basic-made-from-bytes.kav) | basic | positive | made from bytes, its fields read |
| n/a | forms | | one way to write it: the call the basic case shows |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `quantized`: a value a function gave, in a variable and an expression |
| n/a | types | | its fields have fixed types: a `Quant`, an `[Int]` and `Bytes` |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `quantized`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `quantized`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `quantized`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `quantized`: worked out in a module constant |
| [mix-records-in-a-loop.cases.toml](../mix-records-in-a-loop.cases.toml) | mix | positive, 1 row | the row `quantized`: on a record's field in a `for` loop over a list, shown in a template |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `quantized`: on a union variant's payload in a `match` arm |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 2 rows | the rows `quantized-no-rows`, `quantized-inf-scale`: at an edge value, as each row's name says |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `quantized`: refused when compiling, with its fix |
| [fails.cases.toml](../fails.cases.toml) | fails | failure, 1 row | the row `quantized`: a value worked out while running breaks its contract or a shape rule: a panic |
| [recipes-a-small-quantized-layer](../quantized-matmul/recipes-a-small-quantized-layer.kav) | recipes | positive | a small quantized layer, with `std.tensor.Quantized.matmul` |
| n/a | stages | | its `require`s read the tensor itself, which is never a known value (1.8 names literals and constants of them), so they are checked only while running: see the fails row; every stage gives the same result |

Blocks of the wrong length: conformance [quantized-blocks-of-the-wrong-length-panic](../../../conformance/14-standard-library/quantized-blocks-of-the-wrong-length-panic.kav).
