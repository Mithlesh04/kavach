# runtime/image/

Images for `std.image` (spec 14.29): PNG, JPEG, GIF and WebP files decoded to RGBA pixels, an animated file's frames each whole, a JPEG turned upright as its EXIF data says and, if asked, decoded smaller, and PNG written, through `png` and `jpeg-decoder` (decision 0117) and `gif` and `image-webp` (decision 0192); Radiance and OpenEXR files read into floats, the latter through `exr` (decision 0206); a PNG file's 16-bit parts kept whole. Apart from `native/`, so a program without images doesn't link the decoders (decision 0024).

| File | Job |
|---|---|
| `Cargo.toml` | The crate `kavach-runtime-image`: `png`, `jpeg-decoder` without its threads, `gif` without its encoder's `color_quant`, `image-webp`, and `exr` without its threads |
| `src/lib.rs` | `decode`, `decode_within` and `decode_reduced` (any PNG, JPEG, GIF or WebP to 8-bit RGBA, its size checked from the header against `most`, a JPEG at 1/2, 1/4 or 1/8 for `max_side`), `decode_frames_within` (every frame), `png` (8 or 16 bits a part), and pictures kept by number for `std.image`: `decode_kept`, `frames_kept`, `size`, `take_pixels` |
| `src/exif.rs` | A JPEG file's EXIF orientation, read with every offset checked, and the picture turned or mirrored to show upright |
| `src/gif.rs` | GIF files: each frame drawn over the ones before it, as its disposal says |
| `src/float.rs` | `FloatImage`, `decode_float_within` (a Radiance or OpenEXR file as linear floats, sixteen bytes a pixel against `most`), and floats kept by number: `decode_float_kept`, `take_float_pixels` |
| `src/sixteen.rs` | `Image16`, `decode16_within` (a PNG file's 16 bits a part, 8 bits or fewer widened, eight bytes a pixel against `most`) and `decode16_kept`; its tests, PNG files of each colour type and depth |
| `src/hdr.rs` | Radiance `.hdr` files read in safe Rust, flat or run-length coded rows, every count checked; its tests |
| `src/openexr.rs` | OpenEXR files through `exr` (decision 0206): every layer's size checked from the headers, then the first RGB layer; its tests, files written by `exr` in each compression |
| `src/webp.rs` | WebP files, still or animated; each picture inside checked against the file's size before it is decoded |
| `src/size.rs` | `size_of`: a PNG, JPEG, GIF or WebP file's size from its header alone, a JPEG's turned as its EXIF data says; its tests |
| `src/tests.rs` | A PNG written and read back, JPEG files of a known color, turned upright and decoded smaller, and what isn't an image refused |
| `src/frames_tests.rs` | GIF files written by hand and WebP files, still and animated: each frame whole, every size checked first, damaged files never panic |
| `src/red.jpg`, `src/grey.jpg` | 8 × 8 JPEG files of one color, made with ImageMagick, for the tests |
| `src/turned.jpg`, `src/wide.jpg` | JPEG files made with Pillow for the tests: 16 × 8, dark and light halves, with EXIF orientation 6; and 4000 × 8 of grey 120 |
| `src/still.webp`, `src/lossy.webp`, `src/anim.webp` | WebP files made with Pillow for the tests: 2 × 2 lossless with opacity, 8 × 8 lossy of one color, and three frames of 2 × 1 |
