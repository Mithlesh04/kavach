# std.image.png

`image.png(img) -> Bytes` gives the picture as a PNG file's bytes, which `image.decode` reads back as the same picture. Spec [14.29](../../../../docs/spec/14-standard-library/29-image.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-writes-a-png-file](basic-writes-a-png-file.kav) | basic | positive | written and read back at its size |
| [edges-transparent-pixel-kept](edges-transparent-pixel-kept.kav) | edges | positive | opacity 0 and 128 kept |
| [misuse-gives-bytes](misuse-gives-bytes.kav) | misuse | negative | kept in a `String` |
| n/a | inputs, nest, chain | | it takes one `Image`; chained in [decode](../decode/chain-png-round-trip.kav) |
| n/a | forms, layout, types, places, mix, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
