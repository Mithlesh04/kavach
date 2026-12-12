# std-image

Usage tests for `std.image` ([spec 14.29](../../../docs/spec/14-standard-library/29-image.md)): pictures as values. Every case makes its pictures in the program, and decodes only bytes the program wrote (PNG files from `image.png`, and JPEG and Radiance files written out byte by byte), so none reads a file.

| Item | Covers | Cases |
|---|---|---|
| [new](new/README.md) | `image.new`, `Image` | 4 |
| [decode](decode/README.md) | `image.decode`, `most:`, `max_side:`, EXIF orientation, `ImageError` | 7 |
| [png](png/README.md) | `image.png` | 3 |
| [pixel](pixel/README.md) | `img.pixel` | 4 |
| [decode-frames](decode-frames/README.md) | `image.decode_frames`, `ImageFrame` | 1 |
| [decode-float](decode-float/README.md) | `image.decode_float`, `FloatImage` | 1 |
