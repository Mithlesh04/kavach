# std.audio.voice

`audio.voice(volume: 1.0, pan: 0.0) -> Voice ! AudioError` gives a voice the program fills with sound it makes, 48,000 frames a second; `voice.fill(state, next)` makes the frames it has room for, about 50 ms ahead. It needs `Audio`. The case is the spec's `play_tone`. It plays through the sound device, so its case says `Needs: audio`: it runs only where a sound device is given to it, never on the host. Spec [14.27](../../../../docs/spec/14-standard-library/27-audio.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-play-tone](basic-play-tone.kav) | basic | positive | the spec's `play_tone`: a 440 Hz sine for a second |
| [conformance: making-a-voice-needs-audio](../../../conformance/14-standard-library/making-a-voice-needs-audio.kav) | misuse | conformance | already a conformance test, linked, not copied |
| [conformance: filling-a-voice-needs-audio](../../../conformance/14-standard-library/filling-a-voice-needs-audio.kav) | misuse | conformance | already a conformance test, linked, not copied |
| [forms-device-calls-by-name.cases.toml](../forms-device-calls-by-name.cases.toml) | forms | positive, 2 rows | arguments passed by name (only checked: it would play sound) |
| [inputs-device-values-from-elsewhere.cases.toml](../inputs-device-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls (only checked: it would play sound) |
| [types-device-types.cases.toml](../types-device-types.cases.toml) | types | positive, 1 row | the types it takes and gives, written out (only checked: it would play sound) |
| [nest-device-calls.cases.toml](../nest-device-calls.cases.toml) | nest | positive, 1 row | inside another expression (only checked: it would play sound) |
| [chain-device-calls.cases.toml](../chain-device-calls.cases.toml) | chain | positive, 1 row | its result feeds the next call (only checked: it would play sound) |
| [places-device-calls.cases.toml](../places-device-calls.cases.toml) | places | positive, 1 row | in a function, a loop, a `match` arm and a task (only checked: it would play sound) |
| [mix-device-calls.cases.toml](../mix-device-calls.cases.toml) | mix | positive, 1 row | with unions, `match`, optionals and `catch` (only checked: it would play sound) |
| [edges-device-calls.cases.toml](../edges-device-calls.cases.toml) | edges | positive, 1 row | the ends of each range (only checked: it would play sound) |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [misuse-needs-a-capability.cases.toml](../misuse-needs-a-capability.cases.toml) | misuse | negative, 1 row | called where its capability isn't listed |
| [fails-a-test-breaks-a-require.cases.toml](../fails-a-test-breaks-a-require.cases.toml) | fails | failure, 1 row | a value outside its range in a test: the require panics, the test fails |
| [stages-known-while-compiling.cases.toml](../stages-known-while-compiling.cases.toml) | stages | negative, 1 row | a value written in the code outside its range: refused while compiling |
| [recipes-a-mixer-keeps-ahead](recipes-a-mixer-keeps-ahead.kav) | recipes | positive | the spec's mixer feeds a voice blocks of 10 ms while it has room, so it stays about 50 ms ahead of the speaker without waiting; only checked, as it plays sound |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
