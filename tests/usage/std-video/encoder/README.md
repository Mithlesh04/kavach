# std.video.encoder

`video.encoder(width, height, fps, codec: VideoCodec.H264) -> VideoEncoder ! VideoError` makes an encoder of pictures `width` × `height` pixels, `fps` a second, into `codec`'s packets (`H264`, the default, or `AV1`). `enc.encode(canvas) -> [Packet] ! VideoError` hands it the canvas's picture and gives the packets that are ready; `enc.finish()` gives the rest, and `encode` after it is a panic. A `Packet(data: Bytes, at: Int, key: Bool)` holds one picture, its number from 0, and whether a decoder can start from it; the first is a key packet. `width` and `height` are even, 64 to 4,096, and `fps` 1 to 240: another number breaks `encoder`'s `require`. Where the system has no encoder it is `Unavailable`. Spec [14.38](../../../../docs/spec/14-standard-library/38-video.md#encoding).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-three-pictures-three-packets](basic-three-pictures-three-packets.kav) | basic | positive, known bug | three pictures give three packets, the first a key |
| [forms-codec-left-out-or-named](forms-codec-left-out-or-named.kav) | forms | positive, known bug | `codec:` left out is `H264` |
| n/a | layout | | made by the tool from the other cases |
| [inputs-size-from-the-canvas](inputs-size-from-the-canvas.kav) | inputs | positive, known bug | the size from a canvas's fields, `fps` from a constant |
| [types-packets-are-data](types-packets-are-data.kav) | types | positive, known bug | a `Packet` made by hand, its fields read |
| [nest-fps-of-a-new-encoder](nest-fps-of-a-new-encoder.kav) | nest | positive, known bug | a field of an encoder made inside a template |
| [chain-encode-then-finish](chain-encode-then-finish.kav) | chain | positive, known bug | `encode`'s packets joined with `finish`'s |
| n/a | places | | an encoder's places, a function and a loop, are in `basic` and `recipes`; generated tests skip functions that use `Window` (14.38) |
| [mix-seek-points-of-a-clip](mix-seek-points-of-a-clip.kav) | mix | positive, known bug | key packets found with `filter` and `map` |
| [edges-smallest-encoder-finished-at-once](edges-smallest-encoder-finished-at-once.kav) | edges | positive, known bug | 64 × 64 at 1 a second, finished with no picture |
| [misuse-size-is-whole-pixels](misuse-size-is-whole-pixels.kav) | misuse | negative, known bug | a `Float` width |
| [misuse-codec-is-a-variant](misuse-codec-is-a-variant.kav) | misuse | negative, known bug | a codec named in text |
| [fails-odd-width-worked-out](fails-odd-width-worked-out.kav) | fails | failure, known bug | an odd width breaks the `require` |
| [fails-encode-after-finish](fails-encode-after-finish.kav) | fails | failure, known bug | `encode` after `finish` panics |
| [stages-a-known-odd-width](stages-a-known-odd-width.kav) | stages | negative, known bug | an odd width written in the code is a compile error |
| [recipes-a-replay-clip](recipes-a-replay-clip.kav) | recipes | positive, known bug | a three-second replay and its length |
