# std.image.decode16

`image.decode16(bytes, most: 64_000_000) -> Image16 ! ImageError` reads a PNG file's bytes at 16 bits a part. An `Image16` is `width`, `height` and `pixels: [UInt16]`, four a pixel; `img.pixel(x, y)` gives its four parts. A file of 8 bits a part is widened, each part `v` as `v * 257`. Only PNG files are read; other bytes, a cut file, or a picture past `most` bytes (eight a pixel) are `BadImage`; a negative `most` breaks `require most >= 0`. It needs no capability. Spec [14.29](../../../../docs/spec/14-standard-library/29-image.md#pictures-of-16-bit-parts).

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
| [fails-contracts-broken-while-running.cases.toml](../fails-contracts-broken-while-running.cases.toml) | fails | failure, 1 row | a contract broken by a value worked out while running: a panic |
| [fails-bytes-it-cannot-read.cases.toml](../fails-bytes-it-cannot-read.cases.toml) | fails | failure, 2 rows | `BadImage` passed on to main: exit code 1 |
| [stages-known-while-compiling.cases.toml](../stages-known-while-compiling.cases.toml) | stages | negative, 1 row | a value written in the code that breaks a contract: refused while compiling |
| [basic-widened-to-16-bits](basic-widened-to-16-bits.kav) | basic | positive | `image.decode16` reads a PNG file of 8 bits a part, each part widened to 16 bits as v × 257 |
| [recipes-highest-point-of-a-heightmap](recipes-highest-point-of-a-heightmap.kav) | recipes | positive | a terrain tool saves a heightmap at 16 bits and finds its highest point again after reading it back |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
