# std.image.png

`image.png(img) -> Bytes` gives the picture as a PNG file's bytes, which `image.decode` reads back as the same picture. Spec [14.29](../../../../docs/spec/14-standard-library/29-image.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-writes-a-png-file](basic-writes-a-png-file.kav) | basic | positive | written and read back at its size |
| [edges-transparent-pixel-kept](edges-transparent-pixel-kept.kav) | edges | positive | opacity 0 and 128 kept |
| [misuse-gives-bytes](misuse-gives-bytes.kav) | misuse | negative | kept in a `String` |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument passed by name |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside another call or expression |
| [chain-results-feed-on.cases.toml](../chain-results-feed-on.cases.toml) | chain | positive, 1 row | its result feeds the next call |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 1 row | in a module constant, a function, a loop, a lambda, a `match` arm and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, errors, optionals, records and tasks |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [recipes-save-a-colour-swatch](recipes-save-a-colour-swatch.kav) | recipes | positive | a palette tool saves a swatch of its colours as PNG bytes and checks they read back the same |
| n/a | fails | | `image.png` has no contract and no error: every `Image` can be written |
| n/a | stages | | no contract and no error, so a picture known while compiling and one made while running give the same |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
