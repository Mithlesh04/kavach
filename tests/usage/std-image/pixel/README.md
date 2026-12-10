# std.image.pixel

`img.pixel(x, y) -> (UInt8, UInt8, UInt8, UInt8)` gives the pixel at `x` (0 is the left) and `y` (0 is the top): red, green, blue and opacity. Spec [14.29](../../../../docs/spec/14-standard-library/29-image.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-corner-pixels](basic-corner-pixels.kav) | basic | positive | top left and bottom right |
| [nest-read-one-part](nest-read-one-part.kav) | nest | positive | `.0` and `.3` inside a template |
| [chain-sum-of-reds](chain-sum-of-reds.kav) | chain | positive | a row's reds added up |
| [misuse-place-is-whole](misuse-place-is-whole.kav) | misuse | negative | `Float` places |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument passed by name |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 3 rows | the types it takes and gives, written out |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside another call or expression |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 2 rows | in a module constant, a function, a loop, a lambda, a `match` arm and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, errors, optionals, records and tasks |
| [edges-limits.cases.toml](../edges-limits.cases.toml) | edges | positive, 1 row | edge values: the largest side, a `most` of 0 or exactly the size, the last pixel |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 2 rows | arguments missing, extra or of the wrong type |
| [fails-contracts-broken-while-running.cases.toml](../fails-contracts-broken-while-running.cases.toml) | fails | failure, 3 rows | a contract broken by a value worked out while running: a panic |
| [recipes-average-grey](recipes-average-grey.kav) | recipes | positive | a photo tool works out the average grey of a picture from its pixels |
| n/a | stages | | the picture is a call's result, not a known value (1.8, 7.7), so a pixel outside it is found only while running: see the fails table |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
