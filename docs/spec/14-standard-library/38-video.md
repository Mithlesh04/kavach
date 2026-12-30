# 14.38 std.video

*Built: encoding and decoding on Windows (`encoder`, `aac_encoder` and `decoder`); H.264 encoding and decoding on Linux. Not built yet: AV1 and AAC on Linux, other systems.*

Video through the system's own media framework ([decision 0214](../../decisions/0214-video-through-the-systems-frameworks.md)). An **encoder** takes pictures drawn into a canvas (14.24.1) and gives compressed **packets**; a **decoder** takes packets and gives each picture as a texture to draw (14.24). The system's encoders and decoders use the GPU's video hardware where it has some, so Kavach ships no codec of its own.

`std.video` makes and reads packets only. Putting packets into a file (MP4, WebM) and taking them out of one is a Kavach package's work; a clip's buttons, a "last 30 seconds" buffer and a video player's pause, seek and speed are the program's or a package's, built on these calls and on `std.audio`.

```kavach
use std.gpu
use std.video

// The game's own: draws picture `i` of a replay.
fn draw_replay(canvas: Canvas, i: Int) ! GpuError uses Window {
    const frame = try canvas.frame()
    frame.clear(0.1, 0.2, 0.3)
    frame.show()
}

// Ten seconds of a replay, upright for a phone, as H.264 packets.
fn record_clip() -> [Packet] ! Error uses Window {
    const canvas = try gpu.canvas(1080, 1920)
    const enc = try video.encoder(1080, 1920, 30)
    let packets: [Packet] = []
    for i in 0..300 {
        try draw_replay(canvas, i)
        packets += try enc.encode(canvas)      // often none for the first few
    }
    packets += try enc.finish()                // the pictures it still held
    packets
}
```

## Encoding

| Function or method | Gives |
|---|---|
| `video.encoder(width, height, fps, codec: VideoCodec.H264) -> VideoEncoder ! VideoError` | An encoder of pictures `width` × `height` pixels, `fps` a second, into `codec`'s packets. `Unavailable` where the system has no encoder for that codec and size |
| `enc.width`, `enc.height`, `enc.fps: Int`, `enc.codec: VideoCodec` | What it was made with |
| `enc.encode(canvas) -> [Packet] ! VideoError` | Hands the encoder the canvas's picture as its last frame shown left it, as the next picture, and gives the packets that are ready: none, one or more, as the encoder may hold a few pictures before it gives their packets. It waits for the GPU, as `canvas.pixels()` does. Needs `Window` |
| `enc.finish() -> [Packet] ! VideoError` | The packets of the pictures it still holds. The stream ends there: `encode` after it is a panic (a contract) |

- `VideoCodec` is `H264` or `AV1`. H.264 plays everywhere, so it is the default. AV1 makes smaller files for the same picture, and is `Unavailable` on a GPU without an AV1 encoder.
- A **packet** is `Packet(data: Bytes, at: Int, key: Bool)`: the compressed bytes of one picture, the number of that picture from 0 (so it is shown at `at / fps` seconds), and whether it is a **key** packet, one a decoder can start from with nothing before it.
- The packets come in the order the pictures went in: no picture is held back to be sent after a later one (H.264 without B-frames). So a file's decoding order and showing order are the same. (for a maintainer's review)
- An H.264 packet holds the picture's units in the Annex B form, each after a start code (`00 00 00 01`), and a key packet starts with the stream's parameter sets (SPS and PPS). An MP4 package turns them into the lengths and the `avcC` box MP4 keeps. An AV1 packet is one temporal unit of OBUs, as MP4 and WebM keep them, and a key packet starts with the sequence header. (for a maintainer's review)
- An H.264 stream is of the High profile, which phones and video sites play. A Linux driver without a High profile encoder gives Main, which they play too. (for a maintainer's review)
- A key packet comes every 2 seconds of pictures, and the first packet is one, so a player can start or seek every 2 seconds. (for a maintainer's review)
- The bit rate is chosen from the size: `width * height * fps / 8` bits a second, about 7.8 Mb/s for 1080 × 1920 at 30 a second. It can't be set yet. (for a maintainer's review)
- `width` and `height` are even numbers from 64 to 4,096, and `fps` 1 to 240; another number breaks `encoder`'s `require` (chapter 7), so it panics. The system's encoder may refuse a size inside those, as a large one on an older GPU: that is `Unavailable`. A canvas of another size than the encoder's breaks `encode`'s `require`.
- Each picture's colours are turned from the canvas's sRGB into the video's own form (BT.709, limited range, 4:2:0), as phones and video sites expect. The canvas's opacity is dropped.

## Sound for a clip

A clip's sound goes into its file next to the pictures, as AAC, which every phone and video site plays. `video.aac_encoder` turns a game's mixed sound into AAC packets through the same system framework. Opus, for voice chat, is `std.audio`'s (14.27).

```kavach
use std.audio
use std.video

// The clip's sound: `mix` is the game's own sound, 48,000 frames a second, in stereo.
fn clip_sound(mix: Sound) -> [Packet] ! VideoError {
    const enc = try video.aac_encoder(48_000, 2)
    let packets = try enc.encode(mix)
    packets += try enc.finish()
    packets
}
```

| Function or method | Gives |
|---|---|
| `video.aac_encoder(rate, channels) -> AacEncoder ! VideoError` | An encoder of sound at `rate` frames a second (44,100 or 48,000) with 1 or 2 `channels` into AAC-LC packets. `Unavailable` where the system has no AAC encoder |
| `enc.rate`, `enc.channels: Int` | What it was made with |
| `enc.encode(sound) -> [Packet] ! VideoError` | The packets that are ready, of `sound`, of the encoder's rate and channels, after the sound it was given before: each packet holds 1,024 frames, so the last few frames wait for the next call, and the system's encoder may hold a packet or two more, as a video encoder holds pictures. So 24,000 frames give 21 to 23 packets here, and `finish` gives the rest |
| `enc.finish() -> [Packet] ! VideoError` | The packets of the frames it still holds, the last one filled out with silence. `encode` after it is a panic (a contract) |

- An AAC packet is one raw AAC frame, with no ADTS header, as MP4 keeps it; its `at` is its first frame's number from 0, counted at the encoder's rate, and every AAC packet is a key packet. The MP4 package writes the 2 bytes MP4 wants for the stream (AAC-LC, its rate and its channels) itself.
- The bit rate is 128 kb/s for stereo and 96 kb/s for mono, and can't be set yet. (for a maintainer's review)
- How many packets `encode` holds back is the system encoder's: Windows's holds two (2026-12-10). A program that needs every packet takes `finish`'s too. (for a maintainer's review)
- A `rate` or `channels` other than those, or a sound of another rate or channels than the encoder's, breaks a `require`, so it panics.
- AAC encoding sits in `std.video`, not `std.audio`, as it is there for clips and comes from the same system framework, with the same `Unavailable` on systems without it. (for a maintainer's review) Decoding AAC packets, for a video player, is `audio.aac_decoder` (14.27), on every system.

## Decoding

```kavach
use std.gpu
use std.video

// Shows each picture of a cutscene's packets, read from a file by an MP4 package.
// `Corner` is the program's vertex type, and `flat` draws `quad` with one texture.
fn play(screen: Screen, flat: Pipeline<Corner, NoInput, NoInput, Texture>, quad: [Corner], packets: [Packet]) ! Error uses Window {
    const dec = try video.decoder(VideoCodec.H264)
    for p in packets {
        for picture in try dec.decode(p) {
            const frame = try screen.frame()
            frame.draw(flat, quad, textures: [picture.texture])
            frame.show()
        }
    }
}
```

| Function or method | Gives |
|---|---|
| `video.decoder(codec) -> VideoDecoder ! VideoError` | A decoder of `codec`'s packets. `Unavailable` where the system has no decoder for it |
| `dec.codec: VideoCodec` | What it was made with |
| `dec.decode(packet) -> [VideoPicture] ! VideoError` | The pictures that are ready after `packet`: none, one or more, in the order they are shown. Bytes that aren't a packet of the codec are `BadVideo`. Needs `Window` |
| `dec.finish() -> [VideoPicture] ! VideoError` | The pictures it still holds. Then it takes packets again from a key packet: a player seeks by calling `finish`, dropping what it gives, and going on from the key packet before the place it seeks. Needs `Window` |

- A `VideoPicture` is `VideoPicture(texture: Texture, at: Int)`: the picture as a texture fragment fns read (15.3), and the `at` of the packet it came from, which the program compares with the sound's clock (`audio.now()`, 14.27) to show it on time.
- Each picture's texture is sRGB, as `gpu.texture`'s are, its width and height the stream's own. Each picture is a new texture for now, its pixels copied through the CPU; drawing the decoder's own memory with no copy comes later, if measured to matter. (for a maintainer's review)
- The packets are given in decoding order, the order a file keeps them; the first one is a key packet. A packet before any key packet gives no pictures.
- An H.264 stream that says it shows its pictures in the order they are decoded, as `video.encoder`'s do on Windows and Linux, gives each picture with its own packet. A stream that may reorder them, or doesn't say, may hold some back, about 18 on Windows: decode that far ahead.
- A picture's texture is read only by the GPU, as a canvas's texture is (14.24.1): the program draws it, and `sample` on it breaks its `require`. Keeping each picture's pixels on the CPU too would double the memory a video takes. (for a maintainer's review)
- Each picture's colours are turned from the video's BT.709 in limited range, what phones, video sites and `video.encoder` make, into the texture's sRGB. A stream made for other colours (BT.601, or full range) is shown with them a little off. (for a maintainer's review)
- An H.264 packet that doesn't start with a start code, or an AV1 packet whose first OBU header is broken, is `BadVideo`, and so is a packet the system's decoder refuses. A decoder may also hide a damaged picture's faults and give it as it can, as players do. (for a maintainer's review)
- Pictures of 8 bits a colour are decoded. A 10-bit stream (an HDR video) is `BadVideo` where the system's decoder gives its pictures only in 10 bits. (for a maintainer's review)

## Where it works

- **Windows:** Media Foundation, which uses NVIDIA's, AMD's or Intel's video hardware when the GPU has it and Microsoft's own software H.264 and AAC encoders and decoders when not. Decoding runs in Microsoft's decoders on the CPU for now: handed the GPU, its H.264 decoder used the video hardware but was slower, as each picture came back from the GPU to be copied into its texture; the GPU's decoders come with drawing the decoder's own memory. (for a maintainer's review) An AV1 decoder comes with Microsoft's AV1 Video Extension, from the Microsoft Store, which many Windows 11 machines have already; without it `decoder(VideoCodec.AV1)` is `Unavailable`. Windows editions without Windows Media Player (N and KN) have none of them until the system's Media Feature Pack is added: every call there is `Unavailable`.
- **Linux:** VA-API, the GPU makers' video drivers (Intel's, and Mesa's for AMD and others), through `libva`, which Kavach opens the first time a program makes an encoder or decoder, so `kavach` and native programs start without it ([decision 0331](../../decisions/0331-video-through-va-api-on-linux.md)). Kavach asks the driver which H.264 encoders and decoders it has, and uses them. The call is `Unavailable` where `libva` isn't installed, the machine has no GPU Kavach can open (no `/dev/dri/renderD*`), no driver is found for it, or the driver has no H.264 encoder or decoder: some distributions build Mesa's drivers without H.264 (decision 0214). AV1, and AAC encoding, which VA-API doesn't do, are `Unavailable` on Linux for now. (for a maintainer's review) An interlaced H.264 stream, one whose pictures are pairs of fields, is `BadVideo` on Linux, as is one with slice groups, which only the Baseline profile allows.

```kavach
use std.video

// On a Linux machine without libva or a GPU, this prints the reason.
fn main() uses Console {
    const enc = video.encoder(640, 360, 30) catch e => {
        print(match e {
            VideoError.Unavailable(why) => `no encoder: {why}`,
            VideoError.BadVideo(why) => why,
        })
        return
    }
    print(`encoding {enc.width} x {enc.height}`)
}
```

- **macOS, phones:** later (VideoToolbox on macOS and iOS, MediaCodec on Android). Until then every `encoder`, `aac_encoder` and `decoder` is `Unavailable`.
- `VideoError` is `Unavailable(reason: String)`, when the system has no encoder or decoder for what was asked, or it stopped working (the GPU was lost); or `BadVideo(reason: String)`, when a packet can't be decoded.
- Encoders and decoders need no capability: they turn data into data, as `audio.opus_encoder` does. Reading a canvas and making a texture need `Window`, as all drawing does (14.24).
- An encoder or decoder ends when the program lets it go; packets and pictures made stay.
- Generated tests (11.5) skip functions that use `Window`, so a test run encodes no canvas.

## Open questions

- Setting the bit rate, the key packet spacing and a quality level, and pictures not at a fixed rate (a game's real frame times).
- Reading the screen's picture back for a clip of live play and for screenshots, with no copy where the system allows (Phase 1 encodes a replay drawn into a canvas).
- Camera pictures drawn with no copy, given as `VideoPicture`s on the same path (UI framework ask 41; `std.camera` is planned in the devices item).
- HEVC and VP9, which the system's frameworks also have: not asked for.
- AV1 on Linux through VA-API: Kavach would read AV1's sequence and frame headers to decode, and write them to encode, as it does H.264's.
- AAC encoding on Linux, where the system has no media framework that every machine carries.
