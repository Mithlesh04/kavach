# std.tensor.Quantized.matmul

`q @ x -> Tensor<Float32>`: the product of a quantized matrix, `[n, k]`, and a vector of `Float32`s, `[k]`: a vector `[n]`. Each block's products are added as `Float`s, times its scale, and each row's total is rounded once to `Float32`. Spec [14.35](../../../../docs/spec/14-standard-library/35-quantized.md#the-product).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-rows-of-one-step](basic-rows-of-one-step.kav) | basic | positive | rows of 127 and -127 times ones |
| n/a | forms | | one way to write it: the call the basic case shows |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `quantized-matmul`: a value a function gave, in a variable and an expression |
| n/a | types | | it takes a `Tensor<Float32>` only, and gives one; a `Float` vector is misuse |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `quantized-matmul`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `quantized-matmul`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `quantized-matmul`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `quantized-matmul`: worked out in a module constant |
| [mix-records-in-a-loop.cases.toml](../mix-records-in-a-loop.cases.toml) | mix | positive, 1 row | the row `quantized-matmul`: on a record's field in a `for` loop over a list, shown in a template |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `quantized-matmul`: on a union variant's payload in a `match` arm |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 2 rows | the rows `quantized-matmul-zero-vector`, `quantized-matmul-q4`: at an edge value, as each row's name says |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `quantized-matmul`: refused when compiling, with its fix |
| [fails.cases.toml](../fails.cases.toml) | fails | failure, 1 row | the row `quantized-matmul`: a value worked out while running breaks its contract or a shape rule: a panic |
| [recipes-a-small-quantized-layer](recipes-a-small-quantized-layer.kav) | recipes | positive | a small quantized layer |
| n/a | stages | | its `require`s read the tensor itself, which is never a known value (1.8 names literals and constants of them), so they are checked only while running: see the fails row; every stage gives the same result |

The order of its sums, sizes that don't match, and agreeing with the dequantized product: conformance `quantized-product-*.kav` ([tests/conformance/14-standard-library](../../../conformance/14-standard-library/README.md)).
