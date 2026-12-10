# std.tensor.Tensor.sum

`t.sum() -> T`, `t.sum(axis: Int)`: the sum of every number, or along one axis. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-all-and-each-row](basic-all-and-each-row.kav) | basic | positive | the sum, or the sums along an axis |
| [basic-after-adding-a-number](basic-after-adding-a-number.kav) | basic | positive | the sum after `x + 1.0` |
| [basic-of-squares](basic-of-squares.kav) | basic | positive | the sum of `m ** 2.0` |
| [basic-each-column](basic-each-column.kav) | basic | positive | each column with `axis: 0` |
| [forms.cases.toml](../forms.cases.toml) | forms | positive, 1 row | the row `sum-axis-of-one-dimension`: two ways to write it, as each row's name says |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `sum`: a value a function gave, in a variable and an expression |
| [types.cases.toml](../types.cases.toml) | types | positive, 4 rows | the rows `sum-int8`, `sum-float32`, `sum-decimal`, `sum-uint8-axis`: on another item type, as each row's name says |
| [types-generic.cases.toml](../types-generic.cases.toml) | types | positive, 1 row | the row `sum`: in a generic function, for two item types |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `sum`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `sum`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `sum`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `sum`: worked out in a module constant |
| [mix-records-in-a-loop.cases.toml](../mix-records-in-a-loop.cases.toml) | mix | positive, 1 row | the row `sum`: on a record's field in a `for` loop over a list, shown in a template |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `sum`: on a union variant's payload in a `match` arm |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 5 rows | the rows `sum-empty`, `sum-largest-int`, `sum-exact`, `sum-inf`, `sum-inf-and-minus-inf`: at an edge value, as each row's name says |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `sum`: refused when compiling, with its fix |
| [fails.cases.toml](../fails.cases.toml) | fails | failure, 1 row | the row `sum`: a value worked out while running breaks its contract or a shape rule: a panic |
| [recipes-standardize-features](../std/recipes-standardize-features.kav) | recipes | positive | standardize two features, with `std.tensor.Tensor.std` |
| [recipes-fill-a-heat-map](../zeros/recipes-fill-a-heat-map.kav) | recipes | positive | fill a heat map's grid, with `std.tensor.zeros` |
| [stages-known-dims.cases.toml](../stages-known-dims.cases.toml) | stages | negative, 1 row | the row `sum`: with its dimensions known while compiling: a compile error (not built yet) |
