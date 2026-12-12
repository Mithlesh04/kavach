# std.gpu.compressed_texture

`gpu.compressed_texture(file) -> Texture ! GpuError` makes a texture of the compressed blocks in a KTX2 file's bytes (BC1 to BC7, or ASTC 4×4), given to the GPU as they are. A file that isn't such a KTX2 file is `BadTexture`; a GPU that can't read its blocks is `Unavailable`. It needs `Window`. Spec [14.24](../../../../docs/spec/14-standard-library/24-gpu.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-text-is-not-ktx2](basic-text-is-not-ktx2.kav) | basic | positive | text bytes are `BadTexture`; plain pixels instead. A case with a real KTX2 file waits until a case can carry a binary file |
| n/a | forms, inputs, nest, chain, edges, misuse, fails, stages | | drawing is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
