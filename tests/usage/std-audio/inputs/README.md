# std.audio.inputs

`audio.inputs() -> [SoundDevice]` gives the microphones and other inputs, the default first, as `outputs` gives them: each a `SoundDevice(name:, channels:)`, the name `audio.listen(device:)` takes. It needs `Microphone`. For tests, `KAVACH_FAKE_SOUND_DEVICES` replaces the list: entries split by `;`, each `output:channels:name` or `input:channels:name`. Spec [14.27](../../../../docs/spec/14-standard-library/27-audio.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-settings-screen-lists-microphones](basic-a-settings-screen-lists-microphones.kav) | basic | positive | two fake inputs, in order, an output left out |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.audio` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
