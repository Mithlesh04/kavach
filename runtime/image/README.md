# runtime/image/

Images for `std.image` (spec 14.29): PNG, JPEG, GIF and WebP files decoded to RGBA pixels, an animated file's frames each whole, and PNG written, through `png` and `jpeg-decoder` (decision 0117) and `gif` and `image-webp` (decision 0192). Apart from `native/`, so a program without images doesn't link the decoders (decision 0024).

| File | Job |
|---|---|
| `Cargo.toml` | The crate `kavach-runtime-image`: `png`, `jpeg-decoder` without its threads, `gif` without its encoder's `color_quant`, and `image-webp` |
| `src/lib.rs` | `decode` and `decode_within` (any PNG, JPEG, GIF or WebP to 8-bit RGBA, its size checked from the header against `most`), `decode_frames_within` (every frame), `png`, and pictures kept by number for `std.image`: `decode_kept`, `frames_kept`, `size`, `take_pixels` |
| `src/gif.rs` | GIF files: each frame drawn over the ones before it, as its disposal says |
| `src/webp.rs` | WebP files, still or animated; each picture inside checked against the file's size before it is decoded |
| `src/tests.rs` | A PNG written and read back, JPEG files of a known color, and what isn't an image refused |
| `src/frames_tests.rs` | GIF files written by hand and WebP files, still and animated: each frame whole, every size checked first, damaged files never panic |
| `src/red.jpg`, `src/grey.jpg` | 8 × 8 JPEG files of one color, made with ImageMagick, for the tests |
| `src/still.webp`, `src/lossy.webp`, `src/anim.webp` | WebP files made with Pillow for the tests: 2 × 2 lossless with opacity, 8 × 8 lossy of one color, and three frames of 2 × 1 |
