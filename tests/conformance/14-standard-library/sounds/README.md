# tests/conformance/14-standard-library/sounds/

Tiny sound files for the std.audio tests ([spec 14.27](../../../../docs/spec/14-standard-library/27-audio.md)). The conformance tests take them in with `embed`, and `runtime/audio/src/tests_coded.rs` with `include_bytes!`. They were written byte by byte by a small script, not by an encoder, so each is exactly as described; the script is not kept.

| File | What it holds |
|---|---|
| `tone.flac` | FLAC, stereo, 16-bit, 8,000 frames a second, 400 frames in two verbatim blocks: a 440 Hz tone at 12,000 / 32,768 on the left, the same upside down on the right |
| `silence.mp3` | MPEG-1 Layer III, mono, 48,000 frames a second, 32 kb/s: an `Info` frame with a LAME tag (delay 576, padding 864), then 20 silent frames: 20 × 1,152 − 1,440 = 21,600 frames |
| `silence.aac` | AAC-LC in ADTS, mono, 48,000 frames a second: 10 silent frames of 1,024, 10,240 frames |
| `silence.m4a` | The same 10 AAC frames in an MP4 file (`ftyp`, `moov`, then `mdat`) |
