# std.gpu.texture

`gpu.texture(width, height, pixels) -> Texture ! GpuError` makes a picture for fragment fns to read: `pixels` is a `[UInt8]`, four for each pixel, row by row from the top, as `std.image` gives them. Another length is a panic. `texture.width` and `texture.height` give its size. Spec [14.24](../../../../docs/spec/14-standard-library/24-gpu.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-size-of-a-texture](basic-size-of-a-texture.kav) | basic | positive | its width and height |
| [forms-edges-past-the-right](forms-edges-past-the-right.kav) | forms | positive | edges past the right |
| [forms-one-channel-and-layers](forms-one-channel-and-layers.kav) | forms | positive | one channel and layers |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what it means |
| [inputs-pixels-and-spot-worked-out](inputs-pixels-and-spot-worked-out.kav) | inputs | positive | pixels and spot worked out |
| [types-what-a-texture-keeps](types-what-a-texture-keeps.kav) | types | positive | what a texture keeps |
| [nest-two-samples-added](nest-two-samples-added.kav) | nest | positive | two samples added |
| [chain-from-an-image](chain-from-an-image.kav) | chain | positive | from an image |
| [places-made-in-a-loading-task](places-made-in-a-loading-task.kav) | places | positive | made in a loading task |
| [mix-tiles-named-in-a-loop](mix-tiles-named-in-a-loop.kav) | mix | positive | tiles named in a loop |
| [edges-one-pixel-and-the-widest](edges-one-pixel-and-the-widest.kav) | edges | positive | one pixel and the widest |
| [misuse-pixels-are-uint8](misuse-pixels-are-uint8.kav) | misuse | negative | pixels are uint8 |
| [conformance: gpu-texture-pixels-are-four-per-pixel](../../../conformance/15-gpu/README.md) | fails | conformance | another length than `width * height * 4` panics: already a conformance test, linked, not copied |
| [fails-pixels-of-the-wrong-length](fails-pixels-of-the-wrong-length.kav) | fails | failure | pixels of the wrong length |
| [recipes-a-sprite-sheet](recipes-a-sprite-sheet.kav) | recipes | positive | a sprite sheet |
| [recipes-a-viewer-recovers](../lost/recipes-a-viewer-recovers.kav) | recipes | positive | a viewer recovers |
| n/a | stages | | a texture is made on the GPU while running; `check` refuses only a wrong argument type (misuse) |
