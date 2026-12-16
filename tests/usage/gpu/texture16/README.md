# std.gpu.texture16

`gpu.texture16(width, height, pixels, channels: 4, nearest: false) -> Texture ! GpuError` makes a texture of 16-bit parts, for heightmaps and normal maps: `pixels` is a `[UInt16]`, four for each pixel or one. `sample` gives each part as `part / 65_535`, a value as it is, not changed from sRGB. Spec [14.24.1](../../../../docs/spec/14-standard-library/24-gpu.md), [14.29](../../../../docs/spec/14-standard-library/29-image.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): covered in every category, as a stable item is ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-heights](basic-two-heights.kav) | basic | positive | its size, its bits and one height |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 5 rows | four channels or one, blended or nearest, every argument by name |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | a const list, a map over a range, converted `Int`s |
| [types-bits-of-each-texture](types-bits-of-each-texture.kav) | types | positive | `gpu.texture16` and `gpu.texture` both give a `Texture` |
| [nest-a-height-in-metres](nest-a-height-in-metres.kav) | nest | positive | inside arithmetic in a template |
| [chain-from-a-16-bit-picture](chain-from-a-16-bit-picture.kav) | chain | positive | from `image.decode16` |
| [places-in-a-task-and-a-loop](places-in-a-task-and-a-loop.kav) | places | positive | made in a task and in a loop |
| [mix-snow-line-on-the-gpu](mix-snow-line-on-the-gpu.kav) | mix | positive | read by a fragment fn |
| [edges-finer-than-a-byte](edges-finer-than-a-byte.kav) | edges | positive | 0, 65 535 and two heights one step apart |
| [edges-the-widest](edges-the-widest.kav) | edges | positive | 8192 pixels wide |
| [misuse.cases.toml](misuse.cases.toml) | misuse | negative, 3 rows | `UInt8` pixels, `mipmaps:`, no `try` |
| [misuse-needs-window](misuse-needs-window.kav) | misuse | negative | a `pub` function without `uses Window` |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 4 rows | too few parts, two channels, no width, past the widest |
| [fails-a-kernel-stores-into-it](fails-a-kernel-stores-into-it.kav) | fails | failure | `store` into a 16-bit texture |
| [conformance: gpu-update-of-a-16-bit-texture-panics](../../../conformance/14-standard-library/gpu-update-of-a-16-bit-texture-panics.kav) | fails | conformance | `gpu.update` on one |
| [recipes-walk-over-a-hill](recipes-walk-over-a-hill.kav) | recipes | positive | heights read along a path |
| [stages-known-arguments.cases.toml](stages-known-arguments.cases.toml) | stages | negative, 3 rows | known arguments that break its contract are compile errors |
