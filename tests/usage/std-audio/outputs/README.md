# std.audio.outputs

`audio.outputs() -> [SoundDevice]` gives the sound outputs the system has, its default first, each a `SoundDevice(name:, channels:)`: the name `use_output` takes, and how many channels it plays. None where the system has none. It needs `Audio`. For tests, `KAVACH_FAKE_SOUND_DEVICES` replaces the list: entries split by `;`, each `output:channels:name` or `input:channels:name`. Spec [14.27](../../../../docs/spec/14-standard-library/27-audio.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-settings-screen-lists-outputs](basic-a-settings-screen-lists-outputs.kav) | basic | positive | two fake outputs, in order, an input left out |
| [conformance: choosing-an-output-needs-audio](../../../conformance/14-standard-library/choosing-an-output-needs-audio.kav) | misuse | conformance | without `uses Audio`: already a conformance test, linked, not copied |
| [types-device-lists.cases.toml](../types-device-lists.cases.toml) | types | positive, 1 row | a list of `SoundDevice` |
| [nest-device-lists.cases.toml](../nest-device-lists.cases.toml) | nest | positive, 1 row | inside another expression |
| [chain-device-lists.cases.toml](../chain-device-lists.cases.toml) | chain | positive, 1 row | its result feeds the next call |
| [places-device-lists.cases.toml](../places-device-lists.cases.toml) | places | positive, 2 rows | in a function, a lambda and a task |
| [mix-device-lists.cases.toml](../mix-device-lists.cases.toml) | mix | positive, 1 row | with `if let`, dicts and `match` |
| [edges-device-lists.cases.toml](../edges-device-lists.cases.toml) | edges | positive, 2 rows | no device, a name holding `:`, an entry that doesn't read |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [misuse-needs-a-capability.cases.toml](../misuse-needs-a-capability.cases.toml) | misuse | negative, 1 row | called where its capability isn't listed |
| [recipes-mark-the-default-output](recipes-mark-the-default-output.kav) | recipes | positive | a settings screen lists the outputs and marks the first, the system's default; the fake list gives the devices |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | forms, inputs | | it takes no arguments, so there is one way to write it |
| n/a | fails, stages | | no contract and no error: a system with no device gives `[]` |
