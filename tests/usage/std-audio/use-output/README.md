# std.audio.use_output

`audio.use_output(name) ! AudioError` plays all of the program's sound, from now on, on the output named `name`, with every voice that plays now; `""` goes back to the system's default. A name the system doesn't list, or an output that can't be opened, is `Unavailable`, and the sound stays where it was. It needs `Audio`. Spec [14.27](../../../../docs/spec/14-standard-library/27-audio.md).

The case opens ALSA's `null` device, which plays nothing aloud, through `KAVACH_FAKE_SOUND_DEVICES` (14.27: a fake entry with a real device's name opens that device), so it runs only on Linux, where a sound device is given to it.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-saved-output-or-the-default](basic-the-saved-output-or-the-default.kav) | basic | positive | an output that is there, and one that isn't |
| [conformance: a-missing-output-is-unavailable](../../../conformance/14-standard-library/a-missing-output-is-unavailable.kav) | fails | conformance | a name the system doesn't list: already a conformance test, linked, not copied |
| [conformance: choosing-an-output-needs-audio](../../../conformance/14-standard-library/choosing-an-output-needs-audio.kav) | misuse | conformance | without `uses Audio` |
| [forms-device-calls-by-name.cases.toml](../forms-device-calls-by-name.cases.toml) | forms | positive, 1 row | arguments passed by name (only checked: it would play sound) |
| [inputs-device-values-from-elsewhere.cases.toml](../inputs-device-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls (only checked: it would play sound) |
| [types-device-types.cases.toml](../types-device-types.cases.toml) | types | positive, 1 row | the types it takes and gives, written out (only checked: it would play sound) |
| [places-device-calls.cases.toml](../places-device-calls.cases.toml) | places | positive, 1 row | in a function, a loop, a `match` arm and a task (only checked: it would play sound) |
| [mix-device-calls.cases.toml](../mix-device-calls.cases.toml) | mix | positive, 1 row | with unions, `match`, optionals and `catch` (only checked: it would play sound) |
| [edges-device-calls.cases.toml](../edges-device-calls.cases.toml) | edges | positive, 1 row | the ends of each range (only checked: it would play sound) |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [misuse-needs-a-capability.cases.toml](../misuse-needs-a-capability.cases.toml) | misuse | negative, 1 row | called where its capability isn't listed |
| [fails-an-output-not-listed.cases.toml](../fails-an-output-not-listed.cases.toml) | fails | failure, 2 rows | a name the system doesn't list: `Unavailable`, exit code 1 |
| [recipes-play-on-the-saved-output](recipes-play-on-the-saved-output.kav) | recipes | positive | a program plays on the output its settings saved, and says so when that output isn't there today; only checked, as it moves the sound |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | nest, chain | | it gives nothing, so it is neither inside an expression nor has a result to chain from |
| n/a | stages | | no contract on a value: a name the system doesn't list is an error value, found only while running |
