# std.audio.use_output

`audio.use_output(name) ! AudioError` plays all of the program's sound, from now on, on the output named `name`, with every voice that plays now; `""` goes back to the system's default. A name the system doesn't list, or an output that can't be opened, is `Unavailable`, and the sound stays where it was. It needs `Audio`. Spec [14.27](../../../../docs/spec/14-standard-library/27-audio.md).

The case opens ALSA's `null` device, which plays nothing aloud, through `KAVACH_FAKE_SOUND_DEVICES` (14.27: a fake entry with a real device's name opens that device), so it runs only on Linux, where a sound device is given to it.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-saved-output-or-the-default](basic-the-saved-output-or-the-default.kav) | basic | positive | an output that is there, and one that isn't |
| [conformance: a-missing-output-is-unavailable](../../../conformance/14-standard-library/a-missing-output-is-unavailable.kav) | fails | conformance | a name the system doesn't list: already a conformance test, linked, not copied |
| [conformance: choosing-an-output-needs-audio](../../../conformance/14-standard-library/choosing-an-output-needs-audio.kav) | misuse | conformance | without `uses Audio` |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.audio` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
