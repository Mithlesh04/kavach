# 0214. Video through the system's own frameworks: `std.video`

- **Status:** Proposed (the way, the system's frameworks with packets in and out, a maintainer's choice, 2026-12-08; the API, the crate features and the points marked in spec 14.38 wait for review)
- **Date:** 2026-12-09
- **Changes:** `std.video` (spec [14.38](../spec/14-standard-library/38-video.md)), a new `runtime/video` crate, and a new `unsafe` exception in `AGENTS.md` section 8 for its Media Foundation calls

## Context

Two lists ask for video. A game wants to record clips: its Phase 1 goal is a 10-second clip of a replay, upright (1080 × 1920) for TikTok, Shorts and Reels, which recommend H.264 video and AAC sound in MP4 (to-do, step 7 item 3, "Video recording in games", and the game session's amendment of 2026-12-08). It also wants to decode video for cutscenes and in-game screens (item 3, part 18). The UI framework wants video playback, and camera pictures on the same path (step 7 item 2, asks 39 and 41).

A maintainer settled the way on 2026-12-08: one design for both lists, through each system's own frameworks. `std.video` takes compressed packets and gives textures (decoding), and takes canvases and gives packets (encoding). H.264 first, AV1 where the hardware has it. MP4 and WebM files are a Kavach package. The codec licences stay the platform's, which this record checks. For Phase 1: encoding only, on Windows, through Media Foundation, from a replay drawn offline into a canvas and read back with `canvas.pixels()` (14.24.1); nothing in real time, no screen read-back, no "last 30 seconds" buffer. Linux comes later.

## Decision

- **`std.video`, spec 14.38**, with three things: `video.encoder(width, height, fps, codec:)` turns canvases into `Packet`s; `video.aac_encoder(rate, channels)` turns a `Sound` into AAC packets for the clip's sound; `video.decoder(codec)` turns packets into `VideoPicture`s, each a `Texture`. A `Packet` is `Packet(data: Bytes, at: Int, key: Bool)`. Encoders and decoders need no capability; reading a canvas and making a texture need `Window`, as all drawing does.
- **Through the system, never a codec of Kavach's own.** On Windows, Media Foundation's encoder and decoder transforms (MFTs): the GPU maker's hardware ones first (NVENC, AMF, Quick Sync under Media Foundation), Microsoft's software H.264 and AAC ones when there are none. Later: VA-API or Vulkan Video on Linux, VideoToolbox on macOS and iOS, MediaCodec on Android. Where the system has no encoder or decoder, the call is `Unavailable`.
- **Packets only.** Muxing and demuxing MP4 and WebM is a Kavach package, as is a video player's clock, pause, seek and speed. The game's mix, its clip UI and a "last 30 seconds" buffer are the engine's.
- **Copied through the CPU first.** `enc.encode(canvas)` reads the canvas back as `canvas.pixels()` does and hands the pixels to the encoder, turned from sRGB to BT.709 4:2:0; `dec.decode` copies each picture into a new texture, as `gpu.update` does. Sharing the GPU's memory with the encoder or decoder (D3D11 textures through a DXGI device manager, which needs a way across from the GPU API wgpu uses) comes after, when measured.
- **The order of work:** H.264 and AAC encoding on Windows (to-do task 51), then decoding on Windows (task 53), then Linux (tasks 52 and 54).

## What the licences say

Written 2026-12-09 from the licence holders' published terms as known then, not read again online for this record: check them against their current text, and perhaps a lawyer's reading, before a release that ships recording. This is not legal advice.

- **H.264.** The patents are pooled by Via LA (formerly MPEG LA). Its AVC licence charges the maker of an encoder or decoder product, and charges nothing for internet video given free to its viewers. Microsoft is the licensee for the encoders and decoders inside Windows, and the GPU makers for their hardware. Kavach calls them and ships no H.264 code, so neither Kavach nor a game built with it makes an H.264 product, and a player's free clip owes nothing.
- **AAC.** The same holds: Via LA's AAC licence is for encoder and decoder products, and Windows' AAC encoder is Microsoft's.
- **AV1.** Its makers (AOMedia) give a royalty-free patent licence. A separate pool (Sisvel) claims AV1 patents too, from hardware makers; the encoders are the GPU makers' and the system's, so the same reasoning holds.
- **Windows N and KN editions** come without these codecs until the user adds the Media Feature Pack: `std.video` is `Unavailable` there, not a crash.
- **Linux, for later:** some distributions build Mesa's VA-API drivers without H.264 and HEVC for patent reasons (Fedora since its release 37), so H.264 can be `Unavailable` on Linux where AV1 is not. Kavach would not work around that by shipping a codec.
- **Rejected because of licences:** x264 (GPL: every program that records would be GPL), FFmpeg's `libavcodec` (LGPL or GPL by build, and Kavach would ship the codecs, so be the patent licensee), OpenH264 built from source (BSD, but Cisco pays the H.264 royalty only for its own binary, fetched at run time; built by Kavach, the royalty would be Kavach's).

## Crates

- **Windows, chosen:** the `windows` crate 0.62, already in the build (through `gpu-allocator`, and named by `runtime/window`), with its features for Media Foundation, COM and the `VARIANT`s `ICodecAPI` takes (`Win32_Media_MediaFoundation`, `Win32_System_Com`, `Win32_System_Ole`, `Win32_System_Variant`; the DXGI device manager's when the no-copy path comes). No new crate, only new features, in a new crate of ours, `runtime/video`. Its Media Foundation and COM calls are `unsafe`, so they are all in two files, `runtime/video/src/media_foundation.rs` (the encoders, and what encoders and decoders share) and `runtime/video/src/mf_decoder.rs` (the decoders, added 2026-12-09), each call with a `SAFETY:` comment, as `runtime/window`'s OLE calls are (decision 0203); `AGENTS.md` section 8 names them.
- **Linux, later:** `cros-libva` (BSD-3-Clause, ChromeOS's bindings over `libva`), or Vulkan Video through `ash`, already in the build through wgpu. The choice waits for task 52 and a machine with an Intel or AMD GPU.
- **Testing the encoder:** (a) Media Foundation's own decoder on the same PC, no new crate, which task 53 builds anyway; (b) the `openh264` crate as a dev-dependency only, never shipped, as a decoder from another maker. Recommended: (a), with one clip checked by hand in a second player. Until task 53 builds (a), the tests check each packet's form: the order, the key packets and their parameter sets. (Built 2026-12-09: 90 pictures of a moving test card, 1,080 × 1,920, encoded to H.264 and decoded back on the same PC come back in order, each within 0.4 of 255 of the card on average.)
- **A device manager, tried 2026-12-09 and left out:** on the PC the work was tested on (an Intel UHD iGPU and an NVIDIA RTX 4050 laptop GPU), NVIDIA's H.264 and AV1 encoder transforms refuse to start (`E_UNEXPECTED` from `ActivateObject`, also when found for the NVIDIA adapter through `MFTEnum2`), and Intel's AV1 encoder fails `BEGIN_STREAMING` (its GPU has no AV1 encoding), with a Direct3D 11 device manager handed to them or not; Intel's Quick Sync H.264 encoder works without one. Handed one, Microsoft's H.264 decoder decoded 300 pictures of 1,080 × 1,920 in 3.5 s against 2.7 s on the CPU, as each picture came back from the GPU. So AV1 encoding is `Unavailable` there, and the manager waits for the no-copy path; why NVIDIA's transforms refuse is noted for later.

## Consequences

- A game records clips any phone and video site plays, with the GPU's own encoder, and Kavach carries no codec code, licence or patent risk of its own.
- Video works only where the system has it: on Windows now, on Windows N not without the Media Feature Pack, on Linux later and not with every distribution's drivers. The same program may get `Unavailable` on one machine and packets on another; the spec says so.
- Pictures differ a little between machines (each encoder compresses its own way), so tests check that the packets decode to pictures near the canvas, not their exact bytes.
- `runtime/video` brings a new place with `unsafe` code, kept to the Media Foundation calls.
- A Kavach MP4 package is needed before a clip is a file. It is small: boxes around the packets, `avcC` from the parameter sets in each key packet, and the 2 bytes of AAC's configuration.

## Alternatives considered

- **A bundled software codec** (as UI ask 39's option b): the same pictures everywhere and no `Unavailable`, but a codec's licence and patents become Kavach's (see above), the binary grows by megabytes, and a software encoder is too slow to record while a game runs later.
- **Packages over C libraries** (ask 39's option c): each package carries its own codec and licence, and C calls don't run under `kavach run` or `--hot`.
- **A file-level API** (`video.record(path)`, `video.open(path)`, with Media Foundation's sink writer and source reader doing MP4 too): fewer calls for the first clip, but Windows-only file handling, no WebM, and nothing a game can stream or a package can mux; the settled design keeps containers in Kavach.
- **AAC in `std.audio`**, beside `audio.opus_encoder`: one place for sound codecs, but AAC encoding exists only for clips, only where the video framework has it, and through the same Media Foundation code, so it sits in `std.video` (marked for review in 14.38).
- **Opus sound in the clip** (as the first plan said): MP4 can hold Opus, but the video sites recommend AAC, and some phones' galleries don't play Opus in MP4.
