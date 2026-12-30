# std.tensor.Tensor.eig

`a.eig() -> Eig<T>`: for a symmetric matrix, `values` smallest first, and `vectors`. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor/README.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-of-a-diagonal](basic-of-a-diagonal.kav) | basic | positive | eigenvalues and eigenvectors |
| [basic-one-value-per-row](basic-one-value-per-row.kav) | basic | positive | the values of a 2 by 2: shape [2] |
| n/a | forms | | one way to write it: the call the basic case shows |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `eig`: a value a function gave, in a variable and an expression |
| [types.cases.toml](../types.cases.toml) | types | positive, 1 row | the row `eig-float32`: on another item type, as each row's name says |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `eig`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `eig`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `eig`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `eig`: worked out in a module constant |
| [mix-records-in-a-loop.cases.toml](../mix-records-in-a-loop.cases.toml) | mix | positive, 1 row | the row `eig`: on a record's field in a `for` loop over a list, shown in a template |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `eig`: on a union variant's payload in a `match` arm |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 1 row | the row `eig-identity`: at an edge value, as each row's name says |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `eig`: refused when compiling, with its fix |
| [fails.cases.toml](../fails.cases.toml) | fails | failure, 1 row | the row `eig`: a value worked out while running breaks its contract or a shape rule: a panic |
| [recipes-main-direction-of-points](recipes-main-direction-of-points.kav) | recipes | positive | the main direction of points |
| n/a | stages | | its `require`s read the tensor itself, which is never a known value (1.8 names literals and constants of them), so they are checked only while running: see the fails row; every stage gives the same result |
