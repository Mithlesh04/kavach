# std.tensor.broadcasting

`a + b` and the other item-by-item operators, after broadcasting `a` and `b` to one shape, as NumPy does. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor/README.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-row-added-to-each-row](basic-a-row-added-to-each-row.kav) | basic | positive | item by item across shapes |
| [basic-a-vector-added-to-each-row](basic-a-vector-added-to-each-row.kav) | basic | positive | the spec example: shape [3] broadcast to [2, 3] |
| [forms.cases.toml](../forms.cases.toml) | forms | positive, 1 row | the row `broadcasting-number-or-tensor`: two ways to write it, as each row's name says |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `broadcasting`: a value a function gave, in a variable and an expression |
| [types.cases.toml](../types.cases.toml) | types | positive, 4 rows | the rows `broadcasting-float32`, `broadcasting-uint8`, `broadcasting-decimal`, `broadcasting-bool`: on another item type, as each row's name says |
| [types-generic.cases.toml](../types-generic.cases.toml) | types | positive, 1 row | the row `broadcasting`: in a generic function, for two item types |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `broadcasting`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `broadcasting`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `broadcasting`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `broadcasting`: worked out in a module constant |
| [mix-records-in-a-loop.cases.toml](../mix-records-in-a-loop.cases.toml) | mix | positive, 1 row | the row `broadcasting`: on a record's field in a `for` loop over a list, shown in a template |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `broadcasting`: on a union variant's payload in a `match` arm |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 3 rows | the rows `broadcasting-no-dimensions`, `broadcasting-ones-both-sides`, `broadcasting-size-zero`: at an edge value, as each row's name says |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `broadcasting`: refused when compiling, with its fix |
| [fails.cases.toml](../fails.cases.toml) | fails | failure, 1 row | the row `broadcasting`: a value worked out while running breaks its contract or a shape rule: a panic |
| [recipes-standardize-features](../std/recipes-standardize-features.kav) | recipes | positive | standardize two features, with `std.tensor.Tensor.std` |
| [recipes-brighten-an-image](../clamp/recipes-brighten-an-image.kav) | recipes | positive | brighten an 8-bit image, with `std.tensor.Tensor.clamp` |
| [recipes-main-direction-of-points](../eig/recipes-main-direction-of-points.kav) | recipes | positive | the main direction of points, with `std.tensor.Tensor.eig` |
| [recipes-fill-a-heat-map](../zeros/recipes-fill-a-heat-map.kav) | recipes | positive | fill a heat map's grid, with `std.tensor.zeros` |
| n/a | stages | | its `require`s read the tensor itself, which is never a known value (1.8 names literals and constants of them), so they are checked only while running: see the fails row; every stage gives the same result |
