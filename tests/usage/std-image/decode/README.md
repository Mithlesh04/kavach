# std.image.decode

`image.decode(bytes, most: 64_000_000) -> Image ! ImageError` reads the picture in a PNG or JPEG file's bytes, told apart by their first bytes. Every picture comes as 8 bits a part, with opacity. A picture whose pixels would take more than `most` bytes, a negative `most`, or bytes that aren't a whole PNG or JPEG file are `BadImage`. It needs no capability. Spec [14.29](../../../../docs/spec/14-standard-library/29-image.md).

The cases decode PNG files the program writes itself with `image.png`, so they read no file.

| Case | Category | Check | About |
|---|---|---|---|
| [chain-png-round-trip](chain-png-round-trip.kav) | chain | positive | `decode(png(img)) == img` in one expression |
| [inputs-most-exactly-the-size](inputs-most-exactly-the-size.kav) | inputs | positive | `most:` equal to the pixels' bytes |
| [fails-negative-most](fails-negative-most.kav) | fails | failure | `most: -1` |
| [misuse-takes-bytes](misuse-takes-bytes.kav) | misuse | negative | a file name instead of bytes |
| n/a | basic, nest, edges | | the round trip, a cut file, a picture past `most`: in the conformance tests |
