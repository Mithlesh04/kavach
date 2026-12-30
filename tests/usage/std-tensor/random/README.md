# std.tensor.random

`tensor.random<T: Floating>(shape: [Int]) -> Tensor<T> ! MemoryError uses Random`: each number from 0 up to, not including, 1. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor/README.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-repeats-under-a-seed](basic-repeats-under-a-seed.kav) | basic | positive | numbers from 0 below 1 |
| [forms.cases.toml](../forms.cases.toml) | forms | positive, 1 row | the row `random`: two ways to write it, as each row's name says |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `random`: a value a function gave, in a variable and an expression |
| [types.cases.toml](../types.cases.toml) | types | positive, 1 row | the row `random-float32`: on another item type, as each row's name says |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `random`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `random`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `random`: in a spawned task, waited for |
| [mix-records-in-a-loop.cases.toml](../mix-records-in-a-loop.cases.toml) | mix | positive, 1 row | the row `random`: on a record's field in a `for` loop over a list, shown in a template |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 1 row | the row `random-empty`: at an edge value, as each row's name says |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `random`: refused when compiling, with its fix |
| [fails.cases.toml](../fails.cases.toml) | fails | failure, 1 row | the row `random`: a value worked out while running breaks its contract or a shape rule: a panic |
| [recipes-repeat-a-simulation](recipes-repeat-a-simulation.kav) | recipes | positive | repeat a simulation under one seed |
| [stages-known-values.cases.toml](../stages-known-values.cases.toml) | stages | negative, 1 row | the row `random`: known values that break its `require` are a compile error; the `fails` row gives them while running: a panic |
