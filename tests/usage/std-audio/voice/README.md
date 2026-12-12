# std.audio.voice

`audio.voice(volume: 1.0, pan: 0.0) -> Voice ! AudioError` gives a voice the program fills with sound it makes, 48,000 frames a second; `voice.fill(state, next)` makes the frames it has room for, about 50 ms ahead. It needs `Audio`. The case is the spec's `play_tone`. It plays through the sound device, so its case says `Needs: audio`: it runs only where a sound device is given to it, never on the host. Spec [14.27](../../../../docs/spec/14-standard-library/27-audio.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-play-tone](basic-play-tone.kav) | basic | positive | the spec's `play_tone`: a 440 Hz sine for a second |
| [conformance: making-a-voice-needs-audio](../../../conformance/14-standard-library/making-a-voice-needs-audio.kav) | misuse | conformance | already a conformance test, linked, not copied |
| [conformance: filling-a-voice-needs-audio](../../../conformance/14-standard-library/filling-a-voice-needs-audio.kav) | misuse | conformance | already a conformance test, linked, not copied |
| n/a | forms, inputs, nest, chain, edges, misuse, fails, stages | | `std.audio` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
