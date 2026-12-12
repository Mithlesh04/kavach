# std.image.decode_frames

`image.decode_frames(bytes, most: 64_000_000) -> [ImageFrame] ! ImageError` gives every frame of an animated GIF or WebP file, in order, each the whole picture at that moment, as an `ImageFrame` of `image: Image` and `duration_ms: Int`. A still picture, in any of the four formats, is one frame of 0 ms. All the frames' pixels together are at most `most` bytes, and a cut or damaged file is `BadImage`. It needs no capability. Spec [14.29](../../../../docs/spec/14-standard-library/29-image.md#animated-images).

The case decodes a GIF written in the program as bytes, the one the conformance tests use, so it reads no file.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-every-frame-and-its-time](basic-every-frame-and-its-time.kav) | basic | positive | three frames, their size and time, as the spec's loop prints them |
| [conformance: animated-files-give-every-frame-whole](../../../conformance/14-standard-library/animated-files-give-every-frame-whole.kav) | basic | conformance | each frame drawn over the ones before: already a conformance test, linked, not copied |
| [conformance: a-still-picture-is-one-frame](../../../conformance/14-standard-library/a-still-picture-is-one-frame.kav) | edges | conformance | a still picture is one frame of 0 ms: already a conformance test, linked, not copied |
| [conformance: frames-past-most-are-bad-image](../../../conformance/14-standard-library/frames-past-most-are-bad-image.kav) | fails | failure | past `most`: already a conformance test, linked, not copied |
| n/a | forms, inputs, nest, chain, misuse, stages | | `std.image` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
