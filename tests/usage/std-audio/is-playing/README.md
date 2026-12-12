# std.audio.Voice.is_playing

`voice.is_playing() -> Bool` says whether the voice still plays: `false` once it ended or was stopped. It needs `Audio`. It plays through the sound device, so its case says `Needs: audio`: it runs only where a sound device is given to it, never on the host. Spec [14.27](../../../../docs/spec/14-standard-library/27-audio.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-until-stopped](basic-until-stopped.kav) | basic | positive | a looped voice, then stopped |
| [conformance: changing-a-voice-needs-audio](../../../conformance/14-standard-library/changing-a-voice-needs-audio.kav) | misuse | conformance | already a conformance test, linked, not copied |
| n/a | forms, inputs, nest, chain, edges, misuse, fails, stages | | `std.audio` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
