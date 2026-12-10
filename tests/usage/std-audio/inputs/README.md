# std.audio.inputs

`audio.inputs() -> [SoundDevice]` gives the microphones and other inputs, the default first, as `outputs` gives them: each a `SoundDevice(name:, channels:)`, the name `audio.listen(device:)` takes. It needs `Microphone`. For tests, `KAVACH_FAKE_SOUND_DEVICES` replaces the list: entries split by `;`, each `output:channels:name` or `input:channels:name`. Spec [14.27](../../../../docs/spec/14-standard-library/27-audio.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-settings-screen-lists-microphones](basic-a-settings-screen-lists-microphones.kav) | basic | positive | two fake inputs, in order, an output left out |
| [types-device-lists.cases.toml](../types-device-lists.cases.toml) | types | positive, 1 row | a list of `SoundDevice` |
| [nest-device-lists.cases.toml](../nest-device-lists.cases.toml) | nest | positive, 1 row | inside another expression |
| [chain-device-lists.cases.toml](../chain-device-lists.cases.toml) | chain | positive, 1 row | its result feeds the next call |
| [places-device-lists.cases.toml](../places-device-lists.cases.toml) | places | positive, 1 row | in a function, a lambda and a task |
| [mix-device-lists.cases.toml](../mix-device-lists.cases.toml) | mix | positive, 1 row | with `if let`, dicts and `match` |
| [edges-device-lists.cases.toml](../edges-device-lists.cases.toml) | edges | positive, 1 row | no device, a name holding `:`, an entry that doesn't read |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [misuse-needs-a-capability.cases.toml](../misuse-needs-a-capability.cases.toml) | misuse | negative, 1 row | called where its capability isn't listed |
| [recipes-choose-the-saved-microphone](recipes-choose-the-saved-microphone.kav) | recipes | positive | a voice-chat program picks the microphone its settings saved when it is listed, and the default, the first, when it isn't; the fake list gives the devices |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | forms, inputs | | it takes no arguments, so there is one way to write it |
| n/a | fails, stages | | no contract and no error: a system with no device gives `[]` |
