# std.audio.Voice.set_pan

`voice.set_pan(pan)` moves a voice between left (-1) and right (1) while it plays; outside that its `require` breaks and it panics. It needs `Audio`. It plays through the sound device, so its case says `Needs: audio`: it runs only where a sound device is given to it, never on the host. Spec [14.27](../../../../docs/spec/14-standard-library/27-audio.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-moved-to-the-left](basic-moved-to-the-left.kav) | basic | positive | all the way left, still playing |
| [conformance: changing-a-voice-needs-audio](../../../conformance/14-standard-library/changing-a-voice-needs-audio.kav) | misuse | conformance | already a conformance test, linked, not copied |
| [forms-device-calls-by-name.cases.toml](../forms-device-calls-by-name.cases.toml) | forms | positive, 1 row | arguments passed by name (only checked: it would play sound) |
| [inputs-device-values-from-elsewhere.cases.toml](../inputs-device-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls (only checked: it would play sound) |
| [types-device-types.cases.toml](../types-device-types.cases.toml) | types | positive, 1 row | the types it takes and gives, written out (only checked: it would play sound) |
| [places-device-calls.cases.toml](../places-device-calls.cases.toml) | places | positive, 1 row | in a function, a loop, a `match` arm and a task (only checked: it would play sound) |
| [mix-device-calls.cases.toml](../mix-device-calls.cases.toml) | mix | positive, 1 row | with unions, `match`, optionals and `catch` (only checked: it would play sound) |
| [edges-device-calls.cases.toml](../edges-device-calls.cases.toml) | edges | positive, 1 row | the ends of each range (only checked: it would play sound) |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [stages-known-while-compiling.cases.toml](../stages-known-while-compiling.cases.toml) | stages | negative, 1 row | a value written in the code outside its range: refused while compiling |
| [recipes-footsteps-follow-the-walker](recipes-footsteps-follow-the-walker.kav) | recipes | positive | a game pans a looped footstep with the walker's place on an 800-pixel screen; only checked, as it plays sound |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | nest, chain | | it gives nothing, so it is neither inside an expression nor has a result to chain from |
| n/a | fails | | a `Voice` comes only from playing sound: a test has no sound device (11.8), and no case plays sound on the host, so a value worked out while running can't reach it; the value written in the code is the stages case |
