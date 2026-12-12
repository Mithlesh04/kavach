# std.audio.Voice.position_ms

`voice.position_ms() -> Int` says where a voice is, in milliseconds from its sound's start, and 0 once it has ended or was stopped. After `seek(ms)` it gives `ms` at once. It needs `Audio`. It plays through the sound device, so its case says `Needs: audio`: it runs only where a sound device is given to it, never on the host. Spec [14.27](../../../../docs/spec/14-standard-library/27-audio.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-after-seek-and-stop](basic-after-seek-and-stop.kav) | basic | positive | 1,500 after a seek, 0 after `stop()` |
| [conformance: seeking-a-voice-needs-audio](../../../conformance/14-standard-library/seeking-a-voice-needs-audio.kav) | misuse | conformance | already a conformance test, linked, not copied |
| n/a | forms, inputs, nest, chain, edges, misuse, fails, stages | | `std.audio` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
