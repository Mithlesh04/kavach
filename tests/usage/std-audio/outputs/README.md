# std.audio.outputs

`audio.outputs() -> [SoundDevice]` gives the sound outputs the system has, its default first, each a `SoundDevice(name:, channels:)`: the name `use_output` takes, and how many channels it plays. None where the system has none. It needs `Audio`. For tests, `KAVACH_FAKE_SOUND_DEVICES` replaces the list: entries split by `;`, each `output:channels:name` or `input:channels:name`. Spec [14.27](../../../../docs/spec/14-standard-library/27-audio.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-settings-screen-lists-outputs](basic-a-settings-screen-lists-outputs.kav) | basic | positive | two fake outputs, in order, an input left out |
| [conformance: choosing-an-output-needs-audio](../../../conformance/14-standard-library/choosing-an-output-needs-audio.kav) | misuse | conformance | without `uses Audio`: already a conformance test, linked, not copied |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.audio` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
