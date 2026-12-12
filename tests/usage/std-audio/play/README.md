# std.audio.play

`audio.play(sound, volume: 1.0, pan: 0.0, looped: false, at: 0) -> Voice ! AudioError` starts playing `sound` and gives its voice at once: `volume` from 0 (silent) to 4, `pan` from -1 (left) to 1 (right), `at` the frame of the sound clock it starts on (0: at once). It needs `Audio`. It plays through the sound device, so its case says `Needs: audio`: it runs only where a sound device is given to it, never on the host. Spec [14.27](../../../../docs/spec/14-standard-library/27-audio.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-plays-at-once](basic-plays-at-once.kav) | basic | positive | a made sound, playing right after `play` |
| [conformance: playing-sound-needs-audio](../../../conformance/14-standard-library/playing-sound-needs-audio.kav) | misuse | conformance | already a conformance test, linked, not copied |
| n/a | forms, inputs, nest, chain, edges, misuse, fails, stages | | `std.audio` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
