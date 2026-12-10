# std-image

Usage tests for `std.image` ([spec 14.29](../../../docs/spec/14-standard-library/29-image.md)): pictures as values. Every case makes its pictures in the program, and decodes only bytes the program wrote (PNG files from `image.png`, and JPEG and Radiance files written out byte by byte), so none reads a file.

| Item | Covers | Cases |
|---|---|---|
| [new](new/README.md) | `image.new`, `Image` | 6 |
| [decode](decode/README.md) | `image.decode`, `most:`, `max_side:`, EXIF orientation, `ImageError` | 8 |
| [png](png/README.md) | `image.png` | 4 |
| [pixel](pixel/README.md) | `img.pixel` | 5 |
| [decode-frames](decode-frames/README.md) | `image.decode_frames`, `ImageFrame` | 2 |
| [decode-float](decode-float/README.md) | `image.decode_float`, `FloatImage` | 2 |
| [decode16](decode16/README.md) | `image.decode16`, `Image16` | 2 |
| [png16](png16/README.md) | `image.png16` | 2 |
| [chain-results-feed-on.cases.toml](chain-results-feed-on.cases.toml) | chain | 6 | its result feeds the next call |
| [edges-limits.cases.toml](edges-limits.cases.toml) | edges | 10 | edge values: the largest side, a `most` of 0 or exactly the size, the last pixel |
| [fails-bytes-it-cannot-read.cases.toml](fails-bytes-it-cannot-read.cases.toml) | fails | 6 | `BadImage` passed on to main: exit code 1 |
| [fails-contracts-broken-while-running.cases.toml](fails-contracts-broken-while-running.cases.toml) | fails | 11 | a contract broken by a value worked out while running: a panic |
| [forms-named-arguments.cases.toml](forms-named-arguments.cases.toml) | forms | 10 | every argument passed by name |
| [inputs-values-from-elsewhere.cases.toml](inputs-values-from-elsewhere.cases.toml) | inputs | 8 | arguments from variables, expressions and calls |
| [misuse-wrong-arguments.cases.toml](misuse-wrong-arguments.cases.toml) | misuse | 12 | arguments missing, extra or of the wrong type |
| [mix-with-other-features.cases.toml](mix-with-other-features.cases.toml) | mix | 8 | with control flow, errors, optionals, records and tasks |
| [nest-inside-expressions.cases.toml](nest-inside-expressions.cases.toml) | nest | 8 | inside another call or expression |
| [places-where-it-may-appear.cases.toml](places-where-it-may-appear.cases.toml) | places | 10 | in a module constant, a function, a loop, a lambda, a `match` arm and a task |
| [stages-known-while-compiling.cases.toml](stages-known-while-compiling.cases.toml) | stages | 5 | a value written in the code that breaks a contract: refused while compiling |
| [types-each-type.cases.toml](types-each-type.cases.toml) | types | 10 | the types it takes and gives, written out |
