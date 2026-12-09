# stdlib/video/

`std.video`: canvases into H.264 or AV1 packets, and sound into AAC packets, through the system's own encoders ([spec 14.38](../../docs/spec/14-standard-library/38-video.md), [decision 0214](../../docs/decisions/0214-video-through-the-systems-frameworks.md)). The runtime keeps the encoders by number (`runtime/video`); decoding comes later.

| File | Contents |
|---|---|
| `video.kav` | `VideoError`, `VideoCodec`, `Packet`, `VideoEncoder` and `encoder`, `AacEncoder` and `aac_encoder` |
