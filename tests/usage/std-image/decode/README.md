# std.image.decode

`image.decode(bytes, most: 64_000_000, max_side: 65_535) -> Image ! ImageError` reads the picture in a PNG, JPEG, GIF or WebP file's bytes, told apart by their first bytes. A JPEG file is turned upright by its EXIF orientation, and decoded at 1/2, 1/4 or 1/8 of its size when its longer side is past `max_side`. Every picture comes as 8 bits a part, with opacity. A picture whose pixels would take more than `most` bytes, or bytes that aren't a whole PNG or JPEG file, are `BadImage`; a negative `most` breaks `require most >= 0`. It needs no capability. Spec [14.29](../../../../docs/spec/14-standard-library/29-image.md).

The cases decode PNG files the program writes itself with `image.png`, or JPEG bytes written in the program, so they read no file.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-photo-turned-upright](basic-a-photo-turned-upright.kav) | basic | positive | a photo stored on its side comes out upright |
| [basic-a-thumbnail-decoded-smaller](basic-a-thumbnail-decoded-smaller.kav) | basic | positive | thumbnails decoded at 1/8 and 1/4 with `max_side` |
| [conformance: jpeg-exif-orientation-turns-the-picture-upright](../../../conformance/14-standard-library/jpeg-exif-orientation-turns-the-picture-upright.kav) | basic | conformance | which pixels end on top: already a conformance test, linked, not copied |
| [conformance: decode-max-side-reduces-a-jpeg](../../../conformance/14-standard-library/decode-max-side-reduces-a-jpeg.kav) | basic | conformance | each size `max_side` gives |
| [conformance: decode-max-side-leaves-other-formats-whole](../../../conformance/14-standard-library/decode-max-side-leaves-other-formats-whole.kav) | basic | conformance | a PNG file comes out whole |
| [conformance: decode-max-side-below-1-panics](../../../conformance/14-standard-library/decode-max-side-below-1-panics.kav) | fails | conformance | a `max_side` of 0 panics |
| [chain-png-round-trip](chain-png-round-trip.kav) | chain | positive | `decode(png(img)) == img` in one expression |
| [inputs-most-exactly-the-size](inputs-most-exactly-the-size.kav) | inputs | positive | `most:` equal to the pixels' bytes |
| [fails-negative-most](fails-negative-most.kav) | fails | failure | a negative `most:` worked out while running panics |
| [stages-a-known-negative-most](stages-a-known-negative-most.kav) | stages | negative | `most: -1` written in the code is a compile error |
| [misuse-takes-bytes](misuse-takes-bytes.kav) | misuse | negative | a file name instead of bytes |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 2 rows | every argument passed by name |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside another call or expression |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 1 row | in a module constant, a function, a loop, a lambda, a `match` arm and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, errors, optionals, records and tasks |
| [edges-limits.cases.toml](../edges-limits.cases.toml) | edges | positive, 2 rows | edge values: the largest side, a `most` of 0 or exactly the size, the last pixel |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 2 rows | arguments missing, extra or of the wrong type |
| [fails-contracts-broken-while-running.cases.toml](../fails-contracts-broken-while-running.cases.toml) | fails | failure, 2 rows | a contract broken by a value worked out while running: a panic |
| [fails-bytes-it-cannot-read.cases.toml](../fails-bytes-it-cannot-read.cases.toml) | fails | failure, 2 rows | `BadImage` passed on to main: exit code 1 |
| [stages-known-while-compiling.cases.toml](../stages-known-while-compiling.cases.toml) | stages | negative, 1 row | a value written in the code that breaks a contract: refused while compiling |
| [recipes-an-avatar-of-at-most-64-pixels](recipes-an-avatar-of-at-most-64-pixels.kav) | recipes | positive | an avatar upload is accepted up to 64 × 64 pixels' worth of bytes, and anything larger, or not a picture, is refused |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
