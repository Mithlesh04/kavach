# 14.29 std.image

Pictures as values ([decision 0117](../../decisions/0117-images-png-and-jpeg.md), [decision 0192](../../decisions/0192-gif-and-webp-images.md)): read from PNG, JPEG, GIF and WebP files, written as PNG, and given to the GPU as they are. Pictures of floats, for HDR skies and light maps, are read from Radiance and OpenEXR files ([below](#pictures-of-floats)), and pictures of 16-bit parts, for heightmaps and normal maps, from PNG files ([below](#pictures-of-16-bit-parts)). An image is data, so it needs no capability; reading its file needs `Fs.read`.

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
| `image.decode(bytes, most: 64_000_000, max_side: 65_535) -> Image ! ImageError` | The picture in a PNG, JPEG, GIF or WebP file's bytes, told apart by their first bytes; its pixels at most `most` bytes. An animated file gives its first frame. A JPEG file is turned upright, and decoded smaller when its longer side is past `max_side` ([below](#photos-turned-upright-and-decoded-smaller)) |
| `image.decode_frames(bytes, most: 64_000_000) -> [ImageFrame] ! ImageError` | Every frame of an animated GIF or WebP file, in order; a still picture, in any of the four formats, is one frame of 0 ms. All the frames' pixels together are at most `most` bytes |
| `image.size(bytes) -> (width: Int, height: Int) ! ImageError` | The width and height of the picture in a PNG, JPEG, GIF or WebP file's bytes, read from its header without decoding its pixels: the size `image.decode` gives at full size ([below](#a-pictures-size-from-its-header)) |
| `image.new(width, height, pixels) -> Image` | A picture of `pixels`, as `Image`'s field below: four for each pixel, `width * height * 4` in all |
| `image.png(img) -> Bytes` | `img` as a PNG file |
| `img.pixel(x, y) -> (UInt8, UInt8, UInt8, UInt8)` | The pixel at `x` (0 left) and `y` (0 top): red, green, blue and opacity. A pixel outside the image is a panic (a contract) |

- An `Image` is a record of `width: Int`, `height: Int` and `pixels: [UInt8]`: four for each pixel, red, green, blue and opacity, row by row from the top. That is what `gpu.texture` takes (14.24).
- The colour parts are sRGB. A colour profile in the file is ignored, so the parts are the file's numbers as they are.
- Every image is read as 8 bits a part, with opacity: a grey image's parts are the same, an image without opacity is fully opaque, and 16-bit parts keep their high 8 bits; `image.decode16` keeps all 16 ([below](#pictures-of-16-bit-parts)).
- `ImageError` is `BadImage(reason: String)`: the bytes aren't a PNG, JPEG, GIF or WebP file, or the file is cut or damaged.
- A picture whose pixels would take more than `most` bytes (four a pixel: 64,000,000 is 16,000,000 pixels, 4000 × 4000) is `BadImage`, refused from its header before it is decoded, in every format. A file says its size in its header, and a JPEG's missing data is read as zeros, so without this a file of a few hundred bytes could make a picture of gigabytes. A program that reads larger pictures says so: `image.decode(bytes, most: 400_000_000)`. A negative `most` breaks `decode`'s contract, `require most >= 0` (7.1), so it panics, as in `compress.decode` (14.21); a known negative `most` is a compile error (7.7).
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

## Photos: turned upright and decoded smaller

A camera stores a photo as its sensor saw it, and writes in the file which way to turn it to show it: its EXIF orientation. A photo also often has many more pixels than a program shows. `image.decode` turns a JPEG file's picture upright, and `max_side` decodes it smaller:

```kavach
use std.image
use std.fs

// A 4000 × 3000 photo, taken with the phone held upright.
const photo = try image.decode(try fs.read_bytes("photo.jpg"), max_side: 300)
print(`{photo.width} × {photo.height}`)   // 375 × 500: upright, at 1/8
```

- A JPEG file's EXIF orientation is applied by `image.decode` and `image.decode_frames`. Its eight values turn the picture a quarter, a half or three quarters, mirror it, or both; a picture turned a quarter comes out with its width and height swapped. A file without one, or with a damaged one or one outside 1 to 8, comes out as stored: it is not `BadImage`.
- Only JPEG files are turned: cameras and phones write the orientation there. A PNG, GIF or WebP file comes out as stored, even with EXIF data in it (for a maintainer's review).
- `max_side` is the longer side a program will show the picture at. A JPEG file whose longer side is past it is decoded at 1/2, 1/4 or 1/8 of its size, the smallest of these whose longer side is still at least `max_side`; its sides are rounded up. A 4000 × 8 picture with `max_side: 500` comes out 500 × 1, with `max_side: 600` 1000 × 2. Decoding smaller is quicker, and its pixels take less memory. The picture is never smaller than asked, unless the file is, so the program shrinks it the rest of the way (a package's job, Open questions).
- PNG, GIF and WebP files, and lossless JPEG files, can't be decoded smaller: they come out whole, whatever `max_side` is.
- The default `max_side`, 65,535, is an `Image`'s largest side, so a picture comes out whole. A `max_side` below 1 breaks `decode`'s contract, `require max_side >= 1` (7.1), so it panics; a known one is a compile error (7.7).
- `most` counts the picture at its full size, from its header, whatever size it comes out at (for a maintainer's review). A progressive JPEG file keeps data for every pixel of its full size while it is decoded, so a smaller size doesn't make a larger file safe. A program that reads large photos raises `most`, as before.
- `image.decode_frames` has no `max_side`: GIF and WebP files can't be decoded smaller.

## Pictures of floats

A sky, a light map or a photo of the sun holds colours far brighter than white. Radiance (`.hdr`) and OpenEXR (`.exr`) files store them as floats, and `image.decode_float` reads them ([decision 0206](../../decisions/0206-openexr-through-exr.md)):

```kavach
use std.image
use std.fs

// A 4096 × 2048 sky takes 134,217,728 bytes as floats: more than the default.
const sky = try image.decode_float(try fs.read_bytes("sky.hdr"), most: 200_000_000)
print(`{sky.width} × {sky.height}`)
print(sky.pixel(0, 0))   // red, green, blue and opacity, each may be past 1.0
```

| Function or method | Gives |
|---|---|
| `image.decode_float(bytes, most: 64_000_000) -> FloatImage ! ImageError` | The picture in a Radiance or OpenEXR file's bytes, told apart by their first bytes, as linear floats; its pixels at most `most` bytes, sixteen a pixel |
| `img.pixel(x, y) -> (Float32, Float32, Float32, Float32)` | A `FloatImage`'s pixel at `x` (0 left) and `y` (0 top): red, green, blue and opacity. A pixel outside the image is a panic (a contract) |

- A `FloatImage` is a record of `width: Int`, `height: Int` and `pixels: [Float32]`: four for each pixel, red, green, blue and opacity, row by row from the top. Its width and height are 1 to 65,535, and `pixels` has `width * height * 4` items, as an `Image`'s.
- The parts are linear light, as the file stores them, not sRGB: 1.0 is the white of a screen, and a part may be far past it. A file without opacity gives 1.0.
- `most` counts four bytes a part, sixteen a pixel: 64,000,000 is 4,000,000 pixels, 2000 × 2000. A picture past it, or with a side outside 1 to 65,535, is `BadImage`, refused from the file's header before its pixels are read. A negative `most` breaks `decode_float`'s contract, `require most >= 0` (7.1), so it panics; a known one is a compile error (7.7).
- A file that is neither a Radiance nor an OpenEXR file, or one cut or damaged, is `BadImage`. `image.decode` doesn't read these two formats, and `decode_float` doesn't read PNG, JPEG, GIF or WebP files (for a maintainer's review).
- Giving a `FloatImage` to the GPU waits for textures of floats (Open questions).

**Radiance files.** Each pixel is three 8-bit numbers sharing one exponent (RGBE), in rows stored flat or run-length coded.

- A part is its number times 2<sup>exponent − 136</sup>, and 0 when the exponent is 0. Radiance's own reader adds 0.5 to the number first; this one doesn't, so a part written as 1.0 reads as 1.0 (for a maintainer's review).
- The file's `EXPOSURE` line is ignored: the parts come as stored, not divided by it (for a maintainer's review).
- Only rows from the top, each from the left, are read: the size line `-Y height +X width`, as nearly every file has. A file in another order is `BadImage` (for a maintainer's review).
- Colours stored as XYZ (`FORMAT=32-bit_rle_xyze`) are `BadImage`: only RGB is read (for a maintainer's review).

**OpenEXR files.** Read through the `exr` crate.

- The first layer with red, green and blue channels (`R`, `G`, `B`, and `A` if it has one) is read, at its largest size when the file holds smaller ones (mip levels). Its half, float and 32-bit whole channels all come as `Float32`. A file without such a layer is `BadImage`.
- Every compression is read except HTJ2K. Files of deep data (several samples a pixel) and files with subsampled channels are `BadImage`.
- `most` counts every layer in the file together, as their sizes are in its headers: a file with a second large layer needs room for it too.

## Pictures of 16-bit parts

A heightmap or a normal map needs finer steps than 8 bits give: 256 heights make terraces on a hill. A PNG file can store each part in 16 bits, and `image.decode16` keeps all of them, ready for `gpu.texture16` (14.24.1):

```kavach
use std.image
use std.fs

const map = try image.decode16(try fs.read_bytes("height.png"))
print(`{map.width} × {map.height}`)
print(map.pixel(0, 0))   // red, green, blue and opacity, each 0 to 65,535
try fs.write_bytes("copy.png", image.png16(map))
```

| Function or method | Gives |
|---|---|
| `image.decode16(bytes, most: 64_000_000) -> Image16 ! ImageError` | The picture in a PNG file's bytes, 16 bits a part; its pixels at most `most` bytes, eight a pixel |
| `image.png16(img) -> Bytes` | `img`, an `Image16`, as a PNG file of 16 bits a part, which `decode16` reads back as it was |
| `img.pixel(x, y) -> (UInt16, UInt16, UInt16, UInt16)` | An `Image16`'s pixel at `x` (0 left) and `y` (0 top): red, green, blue and opacity. A pixel outside the image is a panic (a contract) |

- An `Image16` is a record of `width: Int`, `height: Int` and `pixels: [UInt16]`: four for each pixel, red, green, blue and opacity, row by row from the top. Its width and height are 1 to 65,535, and `pixels` has `width * height * 4` items, as an `Image`'s. It is a type of its own, as `FloatImage` is, so `Image` stays as every program reads it.
- A part of 16 bits comes as the file stores it. A file of 8 bits a part, or fewer, or with a palette, is widened: a part `v` of 8 bits is `v * 257`, so 255 is 65,535 and the steps stay even (for a maintainer's review). As in `image.decode`, a grey picture's three parts are the same, and a picture without opacity is fully opaque, 65,535.
- The parts are the file's numbers, as they are: sRGB for a colour photo, a value for a heightmap or a normal map. A colour profile in the file is ignored.
- `most` counts two bytes a part, eight a pixel: 64,000,000 is 8,000,000 pixels, about 2828 × 2828. A picture past it, or with a side outside 1 to 65,535, is `BadImage`, refused from the file's header before its pixels are read. A negative `most` breaks `decode16`'s contract, `require most >= 0` (7.1), so it panics; a known one is a compile error (7.7).
- Only PNG files are read: JPEG, GIF and WebP files store 8 bits a part, and `image.decode` reads them (for a maintainer's review). Bytes that aren't a PNG file, or a cut or damaged one, are `BadImage`.
- `image.png16` writes every part in 16 bits, with opacity. `image.decode` reads such a file too, each part's high 8 bits.

## A picture's size from its header

A page lays out a picture before it is decoded, so nothing jumps when it arrives. `image.size` reads only the file's header, which comes before its pixels, so it is quick however large the picture is.

```kavach
use std.image
use std.fs

const s = try image.size(try fs.read_bytes("photo.jpg"))
print(`{s.width} × {s.height}`)   // 3000 × 4000 for a 4000 × 3000 photo taken upright
```

- The size is the one `image.decode` gives with the default `max_side`: a JPEG file's turned upright, its width and height swapped when its EXIF orientation turns it a quarter. An animated file's is the whole picture's, which each frame of `decode_frames` fills.
- It isn't checked against `most`: no pixels are made. A side outside 1 to 65,535 is `BadImage`, as in `decode`.
- Only the header is read, so a file whose pixels are cut or damaged still has a size; `decode` finds it `BadImage`. Bytes that aren't a PNG, JPEG, GIF or WebP file, or a cut header, are `BadImage`.

## Open questions

- Compressed GPU textures are `gpu.compressed_texture` (14.24), and fonts `std.font` (14.31).
- Resizing and other image operations: packages, written in Kavach over `Image`.
- Textures of floats in `std.gpu`, which a `FloatImage` is ready for, come with float canvases (14.24).
