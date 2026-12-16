# std.tensor.Tensor

`Tensor<T>` has any number of dimensions; `Tensor<T, dims: n>` has exactly `n`, and `Tensor<T, shape: [a, b, …]>` exactly that shape (2.9, not built yet). A tensor with the numbers may be given where one without them is asked for; the other way takes `try`, which fails with a `SizeError` when the value doesn't fit. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md), [2.9](../../../../docs/spec/02-types/09-generics.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-number-of-dimensions](basic-a-number-of-dimensions.kav) | basic | positive | `Tensor<Float, dims: 2>` as a parameter (not built yet) |
| [basic-an-exact-shape](basic-an-exact-shape.kav) | basic | positive | `Tensor<Float, shape: [2, 2]>` made with `try` (not built yet) |
| [basic-row-sums-keep-their-dims](basic-row-sums-keep-their-dims.kav) | basic | positive | dims written on a parameter and a result (not built yet) |
| [forms.cases.toml](../forms.cases.toml) | forms | positive, 1 row | the row `tensor`: two ways to write it, as each row's name says |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `tensor`: a value a function gave, in a variable and an expression |
| [types.cases.toml](../types.cases.toml) | types | positive, 2 rows | the rows `tensor-int8`, `tensor-bool`: on another item type, as each row's name says |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `tensor`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `tensor`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `tensor`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `tensor`: worked out in a module constant |
| [mix-records-in-a-loop.cases.toml](../mix-records-in-a-loop.cases.toml) | mix | positive, 1 row | the row `tensor`: on a record's field in a `for` loop over a list, shown in a template |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `tensor`: on a union variant's payload in a `match` arm |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 1 row | the row `tensor-no-dimensions`: at an edge value, as each row's name says |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `tensor`: refused when compiling, with its fix |
| [misuse-numbers-with-a-range](misuse-numbers-with-a-range.kav) | misuse | negative | a tensor of `Int<range: 0..=100>` |
| [fails.cases.toml](../fails.cases.toml) | fails | failure, 1 row | the row `tensor`: a value worked out while running breaks its contract or a shape rule: a panic |
| [recipes-repeat-a-simulation](../random/recipes-repeat-a-simulation.kav) | recipes | positive | repeat a simulation under one seed, with `std.tensor.random` |
| n/a | stages | | its `require`s read the tensor itself, which is never a known value (1.8 names literals and constants of them), so they are checked only while running: see the fails row; every stage gives the same result |
