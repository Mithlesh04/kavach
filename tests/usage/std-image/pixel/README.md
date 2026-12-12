# std.image.pixel

`img.pixel(x, y) -> (UInt8, UInt8, UInt8, UInt8)` gives the pixel at `x` (0 is the left) and `y` (0 is the top): red, green, blue and opacity. Spec [14.29](../../../../docs/spec/14-standard-library/29-image.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-corner-pixels](basic-corner-pixels.kav) | basic | positive | top left and bottom right |
| [nest-read-one-part](nest-read-one-part.kav) | nest | positive | `.0` and `.3` inside a template |
| [chain-sum-of-reds](chain-sum-of-reds.kav) | chain | positive | a row's reds added up |
| [misuse-place-is-whole](misuse-place-is-whole.kav) | misuse | negative | `Float` places |
| n/a | inputs, edges | | a place outside the picture: the spec doesn't say what it does, an open question |
| n/a | forms, layout, types, places, mix, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
