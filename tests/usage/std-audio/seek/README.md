# std.audio.Voice.seek

`voice.seek(ms)` moves a voice from `play` or `stream` to `ms` milliseconds from its sound's start (`ms` 0 or more). Past the end, a looped voice starts again from its start and another ends. It does nothing for a voice from `audio.voice`. It needs `Audio`. The case is the spec's `skip_ahead`. It plays through the sound device, so its case says `Needs: audio`: it runs only where a sound device is given to it, never on the host. Spec [14.27](../../../../docs/spec/14-standard-library/27-audio.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-skip-ahead-past-the-end](basic-skip-ahead-past-the-end.kav) | basic | positive | the spec's `skip_ahead`, past the end: the voice ends |
| [conformance: seeking-a-voice-needs-audio](../../../conformance/14-standard-library/seeking-a-voice-needs-audio.kav) | misuse | conformance | already a conformance test, linked, not copied |
| n/a | forms, inputs, nest, chain, edges, misuse, fails, stages | | `std.audio` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
