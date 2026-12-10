# std.image.decode_frames

`image.decode_frames(bytes, most: 64_000_000) -> [ImageFrame] ! ImageError` gives every frame of an animated GIF or WebP file, in order, each the whole picture at that moment, as an `ImageFrame` of `image: Image` and `duration_ms: Int`. A still picture, in any of the four formats, is one frame of 0 ms. All the frames' pixels together are at most `most` bytes, and a cut or damaged file is `BadImage`. It needs no capability. Spec [14.29](../../../../docs/spec/14-standard-library/29-image.md#animated-images).

The case decodes a GIF written in the program as bytes, the one the conformance tests use, so it reads no file.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-every-frame-and-its-time](basic-every-frame-and-its-time.kav) | basic | positive | three frames, their size and time, as the spec's loop prints them |
| [conformance: animated-files-give-every-frame-whole](../../../conformance/14-standard-library/animated-files-give-every-frame-whole.kav) | basic | conformance | each frame drawn over the ones before: already a conformance test, linked, not copied |
| [conformance: a-still-picture-is-one-frame](../../../conformance/14-standard-library/a-still-picture-is-one-frame.kav) | edges | conformance | a still picture is one frame of 0 ms: already a conformance test, linked, not copied |
| [conformance: frames-past-most-are-bad-image](../../../conformance/14-standard-library/frames-past-most-are-bad-image.kav) | fails | failure | past `most`: already a conformance test, linked, not copied |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument passed by name |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside another call or expression |
| [chain-results-feed-on.cases.toml](../chain-results-feed-on.cases.toml) | chain | positive, 1 row | its result feeds the next call |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 1 row | in a module constant, a function, a loop, a lambda, a `match` arm and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, errors, optionals, records and tasks |
| [edges-limits.cases.toml](../edges-limits.cases.toml) | edges | positive, 2 rows | edge values: the largest side, a `most` of 0 or exactly the size, the last pixel |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [fails-contracts-broken-while-running.cases.toml](../fails-contracts-broken-while-running.cases.toml) | fails | failure, 1 row | a contract broken by a value worked out while running: a panic |
| [fails-bytes-it-cannot-read.cases.toml](../fails-bytes-it-cannot-read.cases.toml) | fails | failure, 1 row | `BadImage` passed on to main: exit code 1 |
| [stages-known-while-compiling.cases.toml](../stages-known-while-compiling.cases.toml) | stages | negative, 1 row | a value written in the code that breaks a contract: refused while compiling |
| [recipes-how-long-one-loop-lasts](recipes-how-long-one-loop-lasts.kav) | recipes | positive | a player works out how long one loop of an animation lasts, showing a frame of 0 ms for 100 ms as browsers do |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
