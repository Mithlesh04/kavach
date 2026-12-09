# stdlib/video/

`std.video`: canvases into H.264 or AV1 packets, sound into AAC packets, and packets back into textures, through the system's own encoders and decoders ([spec 14.38](../../docs/spec/14-standard-library/38-video.md), [decision 0214](../../docs/decisions/0214-video-through-the-systems-frameworks.md)). The runtime keeps the encoders and decoders by number (`runtime/video`).

| File | Contents |
|---|---|
| `video.kav` | `VideoError`, `VideoCodec`, `Packet`, `VideoEncoder` and `encoder`, `AacEncoder` and `aac_encoder`, `VideoDecoder`, `VideoPicture` and `decoder` |
