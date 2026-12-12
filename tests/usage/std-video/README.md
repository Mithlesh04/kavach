# std-video

Usage tests for `std.video` ([spec 14.38](../../../docs/spec/14-standard-library/38-video.md)): pictures drawn into a canvas encoded into packets, sound encoded into AAC packets, and packets decoded into pictures, through the system's own media framework.

`std.video` is not built yet, so every case says `Known-bug: not built (spec 14.38)`. It is not in the list of experimental features (spec [12.8](../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)), so its items get every category that can apply.

Only Windows has encoders and decoders for now, so a case that makes one says `Only: windows`; one that draws or decodes pictures also says `Needs: gpu`. Cases that only check what the compiler refuses, a contract, or packets made by hand run everywhere.

| Item | Covers | Cases |
|---|---|---|
| [encoder](encoder/README.md) | `video.encoder`, `enc.encode`, `enc.finish`, `Packet`, `VideoCodec` | 14 |
| [aac-encoder](aac-encoder/README.md) | `video.aac_encoder`, AAC packets | 9 |
| [decoder](decoder/README.md) | `video.decoder`, `dec.decode`, `dec.finish`, `VideoPicture`, `VideoError` | 6 |

The group's name starts with `std-`, so the tool asks it for no type family's dimensions.
