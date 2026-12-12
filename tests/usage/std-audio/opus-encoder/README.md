# std.audio.opus_encoder

`audio.opus_encoder(rate, channels) -> OpusEncoder` makes an Opus encoder tuned for speech, at `rate` frames a second (8,000, 12,000, 16,000, 24,000 or 48,000) with 1 or 2 `channels`; `enc.rate` and `enc.channels` say what it was made with. `enc.encode(samples) -> Bytes` gives one packet of 2.5, 5, 10, 20, 40 or 60 ms of samples. It needs no capability: a packet is data. Spec [14.27](../../../../docs/spec/14-standard-library/27-audio.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-narrowband-speech](basic-narrowband-speech.kav) | basic | positive | 20 ms at 16,000 a second, decoded at 48,000 |
| [conformance: opus-packets-are-data](../../../conformance/14-standard-library/opus-packets-are-data.kav) | basic | conformance | 10 ms at 48,000, no capability: already a conformance test, linked, not copied |
| [conformance: an-opus-encoder-takes-five-rates](../../../conformance/14-standard-library/an-opus-encoder-takes-five-rates.kav) | fails | conformance | a rate of 44,100 panics |
| [conformance: an-opus-packet-of-another-length-panics](../../../conformance/14-standard-library/an-opus-packet-of-another-length-panics.kav) | fails | conformance | 961 samples panic |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.audio` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
