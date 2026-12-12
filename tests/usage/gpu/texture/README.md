# std.gpu.texture

`gpu.texture(width, height, pixels) -> Texture ! GpuError` makes a picture for fragment fns to read: `pixels` is a `[UInt8]`, four for each pixel, row by row from the top, as `std.image` gives them. Another length is a panic. `texture.width` and `texture.height` give its size. Spec [14.24](../../../../docs/spec/14-standard-library/24-gpu.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-size-of-a-texture](basic-size-of-a-texture.kav) | basic | positive | its width and height |
| [chain-from-an-image](chain-from-an-image.kav) | chain | positive | made from an `Image`'s fields |
| [conformance: gpu-texture-pixels-are-four-per-pixel](../../../conformance/15-gpu/README.md) | fails | conformance | another length than `width * height * 4` panics: already a conformance test, linked, not copied |
| [misuse-pixels-are-uint8](misuse-pixels-are-uint8.kav) | misuse | negative | a `[Float32]` of pixels |
| n/a | edges | | `sample` gives the GPU's colours only up to rounding (15.3), so no exact output; an experimental item needs only `basic` (12.8) |
| n/a | forms, layout, inputs, types, nest, places, mix, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
