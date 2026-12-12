# std.audio.opus_decoder

`audio.opus_decoder() -> OpusDecoder` makes a decoder for packets from any Opus encoder, made at 48,000 frames a second. `dec.decode(packet) -> Sound ! AudioError` gives the sound in `packet`, with the packet's channels; an empty packet stands for a lost one, and gives the decoder's guess, as long as the packet before it. Bytes that aren't an Opus packet are `BadSound`. It needs no capability. Spec [14.27](../../../../docs/spec/14-standard-library/27-audio.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-lost-stereo-packet](basic-a-lost-stereo-packet.kav) | basic | positive | a stereo packet, then a lost one guessed |
| [conformance: opus-packets-are-data](../../../conformance/14-standard-library/opus-packets-are-data.kav) | basic | conformance | a mono packet and its guess: already a conformance test, linked, not copied |
| [conformance: bytes-that-are-not-an-opus-packet-are-bad-sound](../../../conformance/14-standard-library/bytes-that-are-not-an-opus-packet-are-bad-sound.kav) | fails | conformance | bytes that aren't a packet |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.audio` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
