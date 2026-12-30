# std.tensor.Tensor.slice

`t[0:2, :, #1]`: a slice, as a new tensor; a slice keeps its dimension. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor/README.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-block-of-a-matrix](basic-a-block-of-a-matrix.kav) | basic | positive | part of a tensor |
| [forms.cases.toml](../forms.cases.toml) | forms | positive, 2 rows | the rows `slice-rest-whole`, `slice-a-number-drops-the-dimension`: two ways to write it, as each row's name says |
| [forms-setting-a-slice](forms-setting-a-slice.kav) | forms | positive | a slice is set from a tensor broadcast to its shape, or from one number; the slice is read whole first |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, 1 row | the row `slice`: a value a function gave, in a variable and an expression |
| [types.cases.toml](../types.cases.toml) | types | positive, 2 rows | the rows `slice-float32`, `slice-bool`: on another item type, as each row's name says |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, 1 row | the row `slice`: inside another expression |
| [chain.cases.toml](../chain.cases.toml) | chain | positive, 1 row | the row `slice`: its result feeds the next call |
| [places-in-a-task.cases.toml](../places-in-a-task.cases.toml) | places | positive, 1 row | the row `slice`: in a spawned task, waited for |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | the row `slice`: worked out in a module constant |
| [mix-records-in-a-loop.cases.toml](../mix-records-in-a-loop.cases.toml) | mix | positive, 1 row | the row `slice`: on a record's field in a `for` loop over a list, shown in a template |
| [mix-union-payload.cases.toml](../mix-union-payload.cases.toml) | mix | positive, 1 row | the row `slice`: on a union variant's payload in a `match` arm |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 3 rows | the rows `slice-clamped`, `slice-empty`, `slice-backwards`: at an edge value, as each row's name says |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, 1 row | the row `slice`: refused when compiling, with its fix |
| [fails.cases.toml](../fails.cases.toml) | fails | failure, 1 row | the row `slice`: a value worked out while running breaks its contract or a shape rule: a panic |
| [fails-setting-from-another-shape](fails-setting-from-another-shape.kav) | fails | failure | setting a slice from a shape that doesn't broadcast to it is a panic naming both shapes |
| [recipes-brighten-an-image](../clamp/recipes-brighten-an-image.kav) | recipes | positive | brighten an 8-bit image, with `std.tensor.Tensor.clamp` |
| [recipes-find-the-strongest-frequency](../fft/recipes-find-the-strongest-frequency.kav) | recipes | positive | the strongest frequency of a wave, with `std.tensor.Tensor.fft` |
| [recipes-pick-the-next-word](../sample/recipes-pick-the-next-word.kav) | recipes | positive | pick the next word from logits, with `std.tensor.Tensor.sample` |
| [recipes-fill-a-heat-map](../zeros/recipes-fill-a-heat-map.kav) | recipes | positive | fill a heat map's grid, with `std.tensor.zeros` |
| n/a | stages | | its `require`s read the tensor itself, which is never a known value (1.8 names literals and constants of them), so they are checked only while running: see the fails row; every stage gives the same result |
