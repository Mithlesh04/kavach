# std.audio.Voice.position_ms

`voice.position_ms() -> Int` says where a voice is, in milliseconds from its sound's start, and 0 once it has ended or was stopped. After `seek(ms)` it gives `ms` at once. It needs `Audio`. It plays through the sound device, so its case says `Needs: audio`: it runs only where a sound device is given to it, never on the host. Spec [14.27](../../../../docs/spec/14-standard-library/27-audio.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-after-seek-and-stop](basic-after-seek-and-stop.kav) | basic | positive | 1,500 after a seek, 0 after `stop()` |
| [conformance: seeking-a-voice-needs-audio](../../../conformance/14-standard-library/seeking-a-voice-needs-audio.kav) | misuse | conformance | already a conformance test, linked, not copied |
| [types-device-types.cases.toml](../types-device-types.cases.toml) | types | positive, 1 row | the types it takes and gives, written out (only checked: it would play sound) |
| [nest-device-calls.cases.toml](../nest-device-calls.cases.toml) | nest | positive, 1 row | inside another expression (only checked: it would play sound) |
| [chain-device-calls.cases.toml](../chain-device-calls.cases.toml) | chain | positive, 1 row | its result feeds the next call (only checked: it would play sound) |
| [places-device-calls.cases.toml](../places-device-calls.cases.toml) | places | positive, 1 row | in a function, a loop, a `match` arm and a task (only checked: it would play sound) |
| [mix-device-calls.cases.toml](../mix-device-calls.cases.toml) | mix | positive, 1 row | with unions, `match`, optionals and `catch` (only checked: it would play sound) |
| [edges-device-calls.cases.toml](../edges-device-calls.cases.toml) | edges | positive, 1 row | the ends of each range (only checked: it would play sound) |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [recipes-a-progress-bar](recipes-a-progress-bar.kav) | recipes | positive | a music player's progress bar shows how far a song has played, in whole percent; only checked, as it plays sound |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | forms, inputs | | it takes no arguments, so there is one way to write it |
| n/a | fails, stages | | no contract and no error: it always answers |
