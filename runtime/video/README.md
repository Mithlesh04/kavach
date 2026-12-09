# runtime/video/

Video for `std.video` (spec 14.38, decision 0214): pictures into H.264 or AV1 packets, sound into AAC-LC packets, and packets back into pictures, through the system's own encoders and decoders, which use the GPU's video hardware where it has some. Windows has them through Media Foundation; other systems have none yet, so their encoders and decoders are refused. Apart from `native/`, so a program without video doesn't link it (decision 0024).

| File | Job |
|---|---|
| `Cargo.toml` | The crate `kavach-runtime-video`: on Windows, the `windows` crate's Media Foundation, COM and `VARIANT` features (no new crate) |
| `src/lib.rs` | Encoders kept by number for the interpreter and native code (decoders are in `decoding.rs`): `encoder`, `aac_encoder`, `encode`, `aac_encode`, `finish`, `finished`, `take` and `drop_encoder`; the bit rates, picture times and AAC's 1,024-frame packets |
| `src/decoding.rs` | Decoders kept by number: `decoder`, `decode`, `finish_decoding`, `picture` and `drop_decoder`; a packet's form checked, packets before a key one skipped, each picture kept as sRGB pixels until it is taken for a texture; `Fault`, `VideoError`'s two variants |
| `src/mf_decoder.rs` | Windows: Media Foundation's decoder transforms, NV12 pictures read out of the decoder's memory and cut to their shown part; its `unsafe` calls, each with a `SAFETY:` comment |
| `src/media_foundation.rs` | Windows: Media Foundation's start, its media types and samples, and its encoder transforms, the hardware's (asynchronous, driven by their events) first, then Microsoft's; its `unsafe` calls, each with a `SAFETY:` comment |
| `src/convert.rs` | A canvas's sRGB pixels as NV12 in BT.709's limited range and back, a decoded picture's shown part, and samples as 16-bit PCM; their tests |
| `src/packets.rs` | Packets in spec 14.38's form: H.264 in Annex B with a key packet's parameter sets first, AV1 without temporal delimiters; whether bytes for a decoder have that form; their tests |
| `src/tests.rs` | What every system refuses, and on Windows 300 pictures of a moving card into H.264 packets, a second of sound into AAC packets, and the card's H.264 and AV1 packets decoded back to pictures near it |
