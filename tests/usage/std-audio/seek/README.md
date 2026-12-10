# std.audio.Voice.seek

`voice.seek(ms)` moves a voice from `play` or `stream` to `ms` milliseconds from its sound's start (`ms` 0 or more). Past the end, a looped voice starts again from its start and another ends. It does nothing for a voice from `audio.voice`. It needs `Audio`. The case is the spec's `skip_ahead`. It plays through the sound device, so its case says `Needs: audio`: it runs only where a sound device is given to it, never on the host. Spec [14.27](../../../../docs/spec/14-standard-library/27-audio.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-skip-ahead-past-the-end](basic-skip-ahead-past-the-end.kav) | basic | positive | the spec's `skip_ahead`, past the end: the voice ends |
| [conformance: seeking-a-voice-needs-audio](../../../conformance/14-standard-library/seeking-a-voice-needs-audio.kav) | misuse | conformance | already a conformance test, linked, not copied |
| [forms-device-calls-by-name.cases.toml](../forms-device-calls-by-name.cases.toml) | forms | positive, 1 row | arguments passed by name (only checked: it would play sound) |
| [inputs-device-values-from-elsewhere.cases.toml](../inputs-device-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls (only checked: it would play sound) |
| [types-device-types.cases.toml](../types-device-types.cases.toml) | types | positive, 1 row | the types it takes and gives, written out (only checked: it would play sound) |
| [places-device-calls.cases.toml](../places-device-calls.cases.toml) | places | positive, 1 row | in a function, a loop, a `match` arm and a task (only checked: it would play sound) |
| [mix-device-calls.cases.toml](../mix-device-calls.cases.toml) | mix | positive, 1 row | with unions, `match`, optionals and `catch` (only checked: it would play sound) |
| [edges-device-calls.cases.toml](../edges-device-calls.cases.toml) | edges | positive, 1 row | the ends of each range (only checked: it would play sound) |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [recipes-resume-the-music](recipes-resume-the-music.kav) | recipes | positive | a game saves where its music was when the player quit, and picks it up there next time; only checked, as it plays sound |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | nest, chain | | it gives nothing, so it is neither inside an expression nor has a result to chain from |
| n/a | fails, stages | | the spec gives `seek` no `require` (14.27 lists none for it), so what a negative `ms` does is not said |
