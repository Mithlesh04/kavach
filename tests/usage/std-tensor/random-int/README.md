# std.tensor.random_int

`tensor.random_int(shape: [Int], from: Int, until: Int) -> Tensor<Int> uses Random`: each drawn as `random.int` draws it. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor/README.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-dice](basic-dice.kav) | basic | positive | whole numbers in a range |
| [forms.cases.toml](../forms.cases.toml) | forms | positive, 1 row | the row `random-int`: two ways to write it, as each row's name says |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `random-int`: a value a function gave, in a variable and an expression |
| n/a | types | | it takes `Int`s and gives a `Tensor<Int>` only |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `random-int`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `random-int`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `random-int`: in a spawned task, waited for |
| [mix-records-in-a-loop.cases.toml](../mix-records-in-a-loop.cases.toml) | mix | positive, 1 row | the row `random-int`: on a record's field in a `for` loop over a list, shown in a template |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 2 rows | the rows `random-int-width-one`, `random-int-largest-count`: at an edge value, as each row's name says |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `random-int`: refused when compiling, with its fix |
| [fails.cases.toml](../fails.cases.toml) | fails | failure, 1 row | the row `random-int`: a value worked out while running breaks its contract or a shape rule: a panic |
| [recipes-fill-a-heat-map](../zeros/recipes-fill-a-heat-map.kav) | recipes | positive | fill a heat map's grid, with `std.tensor.zeros` |
| [stages-known-values.cases.toml](../stages-known-values.cases.toml) | stages | negative, 1 row | the row `random-int`: known values that break its `require` are a compile error; the `fails` row gives them while running: a panic |
