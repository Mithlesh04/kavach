# std.audio.Voice.set_pan

`voice.set_pan(pan)` moves a voice between left (-1) and right (1) while it plays; outside that its `require` breaks and it panics. It needs `Audio`. It plays through the sound device, so its case says `Needs: audio`: it runs only where a sound device is given to it, never on the host. Spec [14.27](../../../../docs/spec/14-standard-library/27-audio.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-moved-to-the-left](basic-moved-to-the-left.kav) | basic | positive | all the way left, still playing |
| [conformance: changing-a-voice-needs-audio](../../../conformance/14-standard-library/changing-a-voice-needs-audio.kav) | misuse | conformance | already a conformance test, linked, not copied |
| n/a | forms, inputs, nest, chain, edges, misuse, fails, stages | | `std.audio` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
