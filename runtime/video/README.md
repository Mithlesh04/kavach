# runtime/video/

Video for `std.video` (spec 14.38, decision 0214): pictures into H.264 or AV1 packets, and sound into AAC-LC packets, through the system's own encoders, which use the GPU's video hardware where it has some. Windows has them through Media Foundation; other systems have none yet, so their encoders are refused. Apart from `native/`, so a program without video doesn't link it (decision 0024).

| File | Job |
|---|---|
| `Cargo.toml` | The crate `kavach-runtime-video`: on Windows, the `windows` crate's Media Foundation, COM and `VARIANT` features (no new crate) |
| `src/lib.rs` | Encoders kept by number for the interpreter and native code: `encoder`, `aac_encoder`, `encode`, `aac_encode`, `finish`, `finished`, `take` and `drop_encoder`; the bit rates, picture times and AAC's 1,024-frame packets |
| `src/media_foundation.rs` | Windows: Media Foundation's encoder transforms, the hardware's (asynchronous, driven by their events) first, then Microsoft's; every `unsafe` call of the crate, each with a `SAFETY:` comment |
| `src/convert.rs` | A canvas's sRGB pixels as NV12 in BT.709's limited range, and samples as 16-bit PCM; their tests |
| `src/packets.rs` | Packets in spec 14.38's form: H.264 in Annex B with a key packet's parameter sets first, AV1 without temporal delimiters; their tests |
| `src/tests.rs` | What every system refuses, and on Windows 300 pictures of a moving card into H.264 packets and a second of sound into AAC packets |
