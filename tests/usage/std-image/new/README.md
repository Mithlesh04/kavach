# std.image.new

`image.new(width, height, pixels) -> Image` makes a picture: `pixels` is four `UInt8`s a pixel (red, green, blue, opacity), row by row from the top, `width * height * 4` in all. A width or height outside 1 to 65,535, or the wrong number of pixels, is a panic (a contract). Spec [14.29](../../../../docs/spec/14-standard-library/29-image.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one-pixel](basic-one-pixel.kav) | basic | positive | a 1 by 1 picture |
| [inputs-pixels-built-in-a-loop](inputs-pixels-built-in-a-loop.kav) | inputs | positive | pixels a loop builds |
| [fails-zero-width](fails-zero-width.kav) | fails | failure | a width of 0 |
| [misuse-pixels-are-numbers](misuse-pixels-are-numbers.kav) | misuse | negative | text in the pixels |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 2 rows | every argument passed by name |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside another call or expression |
| [chain-results-feed-on.cases.toml](../chain-results-feed-on.cases.toml) | chain | positive, 1 row | its result feeds the next call |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 2 rows | in a module constant, a function, a loop, a lambda, a `match` arm and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, errors, optionals, records and tasks |
| [edges-limits.cases.toml](../edges-limits.cases.toml) | edges | positive, 1 row | edge values: the largest side, a `most` of 0 or exactly the size, the last pixel |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 2 rows | arguments missing, extra or of the wrong type |
| [fails-contracts-broken-while-running.cases.toml](../fails-contracts-broken-while-running.cases.toml) | fails | failure, 3 rows | a contract broken by a value worked out while running: a panic |
| [stages-known-while-compiling.cases.toml](../stages-known-while-compiling.cases.toml) | stages | negative, 1 row | a value written in the code that breaks a contract: refused while compiling |
| [places-in-a-test-block](places-in-a-test-block.kav) | places | positive | `image.new` in a `test` block: the test checks the pixel it made |
| [recipes-a-plus-sign-icon](recipes-a-plus-sign-icon.kav) | recipes | positive | a toolbar icon drawn in code: a plus sign in a colour on a clear square |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
