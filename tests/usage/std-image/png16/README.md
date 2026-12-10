# std.image.png16

`image.png16(img) -> Bytes` writes an `Image16` as a PNG file of 16 bits a part, with opacity, which `image.decode16` reads back as it was; `image.decode` reads it too, each part's high 8 bits. It needs no capability. Spec [14.29](../../../../docs/spec/14-standard-library/29-image.md#pictures-of-16-bit-parts).

| Case | Category | Check | About |
|---|---|---|---|
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument passed by name |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside another call or expression |
| [chain-results-feed-on.cases.toml](../chain-results-feed-on.cases.toml) | chain | positive, 1 row | its result feeds the next call |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 1 row | in a module constant, a function, a loop, a lambda, a `match` arm and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, errors, optionals, records and tasks |
| [edges-limits.cases.toml](../edges-limits.cases.toml) | edges | positive, 1 row | edge values: the largest side, a `most` of 0 or exactly the size, the last pixel |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [basic-round-trip](basic-round-trip.kav) | basic | positive | `image.png16` writes an `Image16` as a PNG file of 16 bits a part, which `decode16` reads back as it was |
| [recipes-preview-a-normal-map](recipes-preview-a-normal-map.kav) | recipes | positive | an editor saves a normal map at 16 bits and shows a preview of it, read back at 8 bits a part |
| n/a | fails | | `image.png16` has no contract and no error: every `Image16` can be written |
| n/a | stages | | no contract and no error, so a picture known while compiling and one made while running give the same |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
