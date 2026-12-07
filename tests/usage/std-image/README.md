# std-image

Usage tests for `std.image` ([spec 14.29](../../../docs/spec/14-standard-library/29-image.md)): pictures as values. Every case makes its pictures in the program, and decodes only PNG bytes the program wrote, so none reads a file.

| Item | Covers | Cases |
|---|---|---|
| [new](new/README.md) | `image.new`, `Image` | 4 |
| [decode](decode/README.md) | `image.decode`, `most:`, `ImageError` | 4 |
| [png](png/README.md) | `image.png` | 3 |
| [pixel](pixel/README.md) | `img.pixel` | 4 |
