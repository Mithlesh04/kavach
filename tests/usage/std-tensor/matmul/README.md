# std.tensor.Tensor.matmul

`a @ b`: the matrix product, as NumPy's `matmul`; `a.matmul(b, fast: true)` the same, as fast as the machine allows. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor/README.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-matrix-and-a-column](basic-a-matrix-and-a-column.kav) | basic | positive | the matrix product |
| [forms.cases.toml](../forms.cases.toml) | forms | positive, 1 row | the row `matmul-operator-or-fast`: two ways to write it, as each row's name says |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `matmul`: a value a function gave, in a variable and an expression |
| [types.cases.toml](../types.cases.toml) | types | positive, 3 rows | the rows `matmul-int8`, `matmul-float32`, `matmul-decimal`: on another item type, as each row's name says |
| [types-generic.cases.toml](../types-generic.cases.toml) | types | positive, 1 row | the row `matmul`: in a generic function, for two item types |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `matmul`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `matmul`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `matmul`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `matmul`: worked out in a module constant |
| [mix-records-in-a-loop.cases.toml](../mix-records-in-a-loop.cases.toml) | mix | positive, 1 row | the row `matmul`: on a record's field in a `for` loop over a list, shown in a template |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `matmul`: on a union variant's payload in a `match` arm |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 3 rows | the rows `matmul-vectors-no-dimensions`, `matmul-inner-size-zero`, `matmul-batch`: at an edge value, as each row's name says |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `matmul`: refused when compiling, with its fix |
| [fails.cases.toml](../fails.cases.toml) | fails | failure, 1 row | the row `matmul`: a value worked out while running breaks its contract or a shape rule: a panic |
| [recipes-fit-a-line](../solve/recipes-fit-a-line.kav) | recipes | positive | fit a line by least squares, with `std.tensor.Tensor.solve` |
| [recipes-main-direction-of-points](../eig/recipes-main-direction-of-points.kav) | recipes | positive | the main direction of points, with `std.tensor.Tensor.eig` |
| n/a | stages | | its `require`s read the tensor itself, which is never a known value (1.8 names literals and constants of them), so they are checked only while running: see the fails row; every stage gives the same result |
