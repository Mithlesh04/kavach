# std.image.new

`image.new(width, height, pixels) -> Image` makes a picture: `pixels` is four `UInt8`s a pixel (red, green, blue, opacity), row by row from the top, `width * height * 4` in all. A width or height outside 1 to 65,535, or the wrong number of pixels, is a panic (a contract). Spec [14.29](../../../../docs/spec/14-standard-library/29-image.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one-pixel](basic-one-pixel.kav) | basic | positive | a 1 by 1 picture |
| [inputs-pixels-built-in-a-loop](inputs-pixels-built-in-a-loop.kav) | inputs | positive | pixels a loop builds |
| [fails-zero-width](fails-zero-width.kav) | fails | failure | a width of 0 |
| [misuse-pixels-are-numbers](misuse-pixels-are-numbers.kav) | misuse | negative | text in the pixels |
| n/a | nest, chain, edges | | the wrong pixel count and sizes outside the range: in the conformance tests |
| n/a | forms, layout, types, places, mix, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
