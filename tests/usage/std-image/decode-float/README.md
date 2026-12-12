# std.image.decode_float

`image.decode_float(bytes, most: 64_000_000) -> FloatImage ! ImageError` reads a Radiance (`.hdr`) or OpenEXR (`.exr`) file's bytes, told apart by their first bytes, as linear floats. A `FloatImage` is `width`, `height` and `pixels: [Float32]`, four a pixel; `img.pixel(x, y)` gives red, green, blue and opacity, each may be past 1.0. A Radiance part is its number times 2 to the power of its exponent less 136. A file past `most` bytes (sixteen a pixel), or one that is neither format, is `BadImage`. It needs no capability. Spec [14.29](../../../../docs/spec/14-standard-library/29-image.md#pictures-of-floats).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-brighter-than-white](basic-brighter-than-white.kav) | basic | positive | a Radiance row read, its pixels past white counted |
| [conformance: radiance-and-openexr-files-decode-to-floats](../../../conformance/14-standard-library/radiance-and-openexr-files-decode-to-floats.kav) | basic | conformance | flat and run-length Radiance rows, an OpenEXR file: already a conformance test, linked, not copied |
| [conformance: a-cut-or-other-float-file-is-bad-image](../../../conformance/14-standard-library/a-cut-or-other-float-file-is-bad-image.kav) | fails | conformance | a cut file, another format |
| [conformance: a-float-picture-past-most-is-bad-image](../../../conformance/14-standard-library/a-float-picture-past-most-is-bad-image.kav) | fails | conformance | a picture past `most` |
| [conformance: decode-float-requires-a-most-of-zero-or-more](../../../conformance/14-standard-library/decode-float-requires-a-most-of-zero-or-more.kav) | fails | conformance | a negative `most` panics |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.image` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
