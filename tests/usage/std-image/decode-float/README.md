# std.image.decode_float

`image.decode_float(bytes, most: 64_000_000) -> FloatImage ! ImageError` reads a Radiance (`.hdr`) or OpenEXR (`.exr`) file's bytes, told apart by their first bytes, as linear floats. A `FloatImage` is `width`, `height` and `pixels: [Float32]`, four a pixel; `img.pixel(x, y)` gives red, green, blue and opacity, each may be past 1.0. A Radiance part is its number times 2 to the power of its exponent less 136. A file past `most` bytes (sixteen a pixel), or one that is neither format, is `BadImage`. It needs no capability. Spec [14.29](../../../../docs/spec/14-standard-library/29-image.md#pictures-of-floats).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-brighter-than-white](basic-brighter-than-white.kav) | basic | positive | a Radiance row read, its pixels past white counted |
| [conformance: radiance-and-openexr-files-decode-to-floats](../../../conformance/14-standard-library/radiance-and-openexr-files-decode-to-floats.kav) | basic | conformance | flat and run-length Radiance rows, an OpenEXR file: already a conformance test, linked, not copied |
| [conformance: a-cut-or-other-float-file-is-bad-image](../../../conformance/14-standard-library/a-cut-or-other-float-file-is-bad-image.kav) | fails | conformance | a cut file, another format |
| [conformance: a-float-picture-past-most-is-bad-image](../../../conformance/14-standard-library/a-float-picture-past-most-is-bad-image.kav) | fails | conformance | a picture past `most` |
| [conformance: decode-float-requires-a-most-of-zero-or-more](../../../conformance/14-standard-library/decode-float-requires-a-most-of-zero-or-more.kav) | fails | conformance | a negative `most` panics |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument passed by name |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside another call or expression |
| [chain-results-feed-on.cases.toml](../chain-results-feed-on.cases.toml) | chain | positive, 1 row | its result feeds the next call |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 1 row | in a module constant, a function, a loop, a lambda, a `match` arm and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, errors, optionals, records and tasks |
| [edges-limits.cases.toml](../edges-limits.cases.toml) | edges | positive, 2 rows | edge values: the largest side, a `most` of 0 or exactly the size, the last pixel |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 2 rows | arguments missing, extra or of the wrong type |
| [fails-contracts-broken-while-running.cases.toml](../fails-contracts-broken-while-running.cases.toml) | fails | failure, 1 row | a contract broken by a value worked out while running: a panic |
| [fails-bytes-it-cannot-read.cases.toml](../fails-bytes-it-cannot-read.cases.toml) | fails | failure, 1 row | `BadImage` passed on to main: exit code 1 |
| [stages-known-while-compiling.cases.toml](../stages-known-while-compiling.cases.toml) | stages | negative, 1 row | a value written in the code that breaks a contract: refused while compiling |
| [recipes-find-the-sun-in-a-sky](recipes-find-the-sun-in-a-sky.kav) | recipes | positive | a light-map tool finds the brightest pixel of an HDR sky row: the sun, far past white |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
