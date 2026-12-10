# std.audio.sound

`audio.sound(samples, rate, channels) -> Sound` makes a sound of `samples`, a `[Float32]` each from -1 to 1, at `rate` frames a second (1,000 to 384,000), with 1 or 2 `channels`; with two, left and right take turns. `sound.rate`, `sound.channels`, `sound.frames` and `sound.seconds()` describe it. Making a sound needs nothing: it is data until it plays. Spec [14.27](../../../../docs/spec/14-standard-library/27-audio.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-frames-and-seconds](basic-frames-and-seconds.kav) | basic | positive | 8 samples in 2 channels at 1,000 frames a second |
| [misuse-samples-are-float32](misuse-samples-are-float32.kav) | misuse | negative | a `[Float]` of samples |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments passed by name |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside another expression |
| [chain-results-feed-on.cases.toml](../chain-results-feed-on.cases.toml) | chain | positive, 1 row | its result feeds the next call |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 3 rows | in a module constant, a lambda, a loop, a `match` arm and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 2 rows | with records, unions, optionals, errors and loops |
| [edges-limits.cases.toml](../edges-limits.cases.toml) | edges | positive, 4 rows | the smallest and largest rates and channels, no samples, the shortest and longest packets |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 2 rows | arguments missing, extra or of the wrong type |
| [fails-contracts-broken-while-running.cases.toml](../fails-contracts-broken-while-running.cases.toml) | fails | failure, 3 rows | a value outside its range worked out while running: a panic |
| [stages-known-while-compiling.cases.toml](../stages-known-while-compiling.cases.toml) | stages | negative, 2 rows | a value written in the code outside its range: refused while compiling |
| [recipes-a-click-from-the-centre-speaker](recipes-a-click-from-the-centre-speaker.kav) | recipes | positive | the spec's 5.1 click: 0.01 s of six channels, heard only from the centre, made sample by sample |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
