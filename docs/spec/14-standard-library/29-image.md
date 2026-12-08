# 14.29 std.image

Pictures as values ([decision 0117](../../decisions/0117-images-png-and-jpeg.md), [decision 0192](../../decisions/0192-gif-and-webp-images.md)): read from PNG, JPEG, GIF and WebP files, written as PNG, and given to the GPU as they are. An image is data, so it needs no capability; reading its file needs `Fs.read`.

```kavach
use std.image
use std.fs
use std.gpu

const img = try image.decode(try fs.read_bytes("grass.png"))
print(`{img.width} × {img.height}`)
const grass = try gpu.texture(img.width, img.height, img.pixels)
try fs.write_bytes("copy.png", image.png(img))
```

| Function or method | Gives |
|---|---|
| `image.decode(bytes, most: 64_000_000) -> Image ! ImageError` | The picture in a PNG, JPEG, GIF or WebP file's bytes, told apart by their first bytes; its pixels at most `most` bytes. An animated file gives its first frame |
| `image.decode_frames(bytes, most: 64_000_000) -> [ImageFrame] ! ImageError` | Every frame of an animated GIF or WebP file, in order; a still picture, in any of the four formats, is one frame of 0 ms. All the frames' pixels together are at most `most` bytes |
| `image.new(width, height, pixels) -> Image` | A picture of `pixels`, as `Image`'s field below: four for each pixel, `width * height * 4` in all |
| `image.png(img) -> Bytes` | `img` as a PNG file |
| `img.pixel(x, y) -> (UInt8, UInt8, UInt8, UInt8)` | The pixel at `x` (0 left) and `y` (0 top): red, green, blue and opacity. A pixel outside the image is a panic (a contract) |

- An `Image` is a record of `width: Int`, `height: Int` and `pixels: [UInt8]`: four for each pixel, red, green, blue and opacity, row by row from the top. That is what `gpu.texture` takes (14.24).
- The colour parts are sRGB. A colour profile in the file is ignored, so the parts are the file's numbers as they are.
- Every image is read as 8 bits a part, with opacity: a grey image's parts are the same, an image without opacity is fully opaque, and 16-bit parts keep their high 8 bits.
- `ImageError` is `BadImage(reason: String)`: the bytes aren't a PNG, JPEG, GIF or WebP file, or the file is cut or damaged.
- A picture whose pixels would take more than `most` bytes (four a pixel: 64,000,000 is 16,000,000 pixels, 4000 × 4000) is `BadImage`, refused from its header before it is decoded, in every format. A file says its size in its header, and a JPEG's missing data is read as zeros, so without this a file of a few hundred bytes could make a picture of gigabytes. A program that reads larger pictures says so: `image.decode(bytes, most: 400_000_000)`. A negative `most` breaks `decode`'s contract, `require most >= 0` (7.1), so it panics, as in `compress.decode` (14.21); a known negative `most` is a compile error (7.7). *Not built yet:* today it is `BadImage`.
- A picture whose width or height is outside 1 to 65,535, as an `Image`'s must be, is `BadImage` too, from its header. A WebP file may claim up to 16,777,216 pixels a side and a PNG file more, so without this a file could break `Image`'s invariant.
- `image.new` with a width or height outside 1 to 65,535, or the wrong number of pixels, is a panic (a contract).

## Animated images

GIF and WebP files can hold an animation: frames shown one after another, each for its own time. `image.decode_frames` gives them all, each as the whole picture at that moment, ready for `gpu.texture` (14.24):

```kavach
use std.image
use std.fs

const frames = try image.decode_frames(try fs.read_bytes("spinner.gif"))
for f in frames {
    print(`{f.image.width} × {f.image.height} for {f.duration_ms} ms`)
}
```

- An `ImageFrame` is a record of `image: Image` and `duration_ms: Int`. It is not named `Frame`: `std.gpu` has a `Frame` (14.24), and a program names a standard library type without its module, as it names `Image` (accepted as built by a maintainer, 2026-12-09).
- Each frame is the whole picture, as wide and high as the file says. A file stores most frames as a smaller part drawn over the frames before it; `decode_frames` draws them as the file says, so a program never does. A GIF frame's transparent pixels leave what is under them; after a frame, the file may clear its part to transparent, or put back the picture from before it. A WebP frame is blended over what is under it, or replaces it, as the file says.
- `duration_ms` is the time the file gives, as it gives it: a GIF counts in hundredths of a second, so it is a multiple of 10, and a frame may say 0. A program chooses how to show a frame of 0 ms; web browsers show it for 100 ms (accepted as built by a maintainer, 2026-12-09).
- How many times the animation repeats is not given: a program chooses.
- `most` counts the pixels of all the frames together, four bytes a pixel: a WebP file says how many frames it has, so it is refused from its header; a GIF file doesn't, so it is refused at the frame that goes past `most`. Either way it is `BadImage`, and no frame is given. One frame's own pixels are at most `most` bytes too.
- For `decode_frames`, a cut or damaged file is `BadImage`, even when its first frames could be read. `image.decode` reads only as far as the first frame, so it reads a GIF file cut after it.

## Open questions

- Compressed GPU textures are `gpu.compressed_texture` (14.24), and fonts `std.font` (14.31).
- Resizing and other image operations: packages, written in Kavach over `Image`.
