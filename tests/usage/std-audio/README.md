# std-audio

Usage tests for `std.audio` ([spec 14.27](../../../docs/spec/14-standard-library/27-audio.md)). Making and reading sounds, and Opus packets, which are data, needs nothing. Playing them needs a sound device: those cases say `Needs: audio`, and run only where a sound device is given to them, never on the host. No case records.

| Item | Covers | Cases |
|---|---|---|
| [sound](sound/README.md) | `audio.sound`, `Sound`'s fields | 3 |
| [decode](decode/README.md) | `audio.decode` | 2 |
| [play](play/README.md) | `audio.play` | 2 |
| [voice](voice/README.md) | `audio.voice`, `voice.fill`, the spec's `play_tone` | 2 |
| [is-playing](is-playing/README.md) | `voice.is_playing` | 2 |
| [position-ms](position-ms/README.md) | `voice.position_ms` | 2 |
| [seek](seek/README.md) | `voice.seek`, the spec's `skip_ahead` | 2 |
| [set-volume](set-volume/README.md) | `voice.set_volume` | 2 |
| [set-pan](set-pan/README.md) | `voice.set_pan` | 2 |
| [outputs](outputs/README.md) | `audio.outputs`, `SoundDevice` | 2 |
| [inputs](inputs/README.md) | `audio.inputs` | 2 |
| [use-output](use-output/README.md) | `audio.use_output` | 2 |
| [opus-encoder](opus-encoder/README.md) | `audio.opus_encoder`, `enc.encode` | 2 |
| [opus-decoder](opus-decoder/README.md) | `audio.opus_decoder`, `dec.decode` | 2 |
| [chain-device-calls.cases.toml](chain-device-calls.cases.toml) | chain | 3 | its result feeds the next call (only checked: it would play sound) |
| [chain-device-lists.cases.toml](chain-device-lists.cases.toml) | chain | 2 | its result feeds the next call |
| [chain-results-feed-on.cases.toml](chain-results-feed-on.cases.toml) | chain | 4 | its result feeds the next call |
| [edges-device-calls.cases.toml](edges-device-calls.cases.toml) | edges | 8 | the ends of each range (only checked: it would play sound) |
| [edges-device-lists.cases.toml](edges-device-lists.cases.toml) | edges | 3 | no device, a name holding `:`, an entry that doesn't read |
| [edges-limits.cases.toml](edges-limits.cases.toml) | edges | 11 | the smallest and largest rates and channels, no samples, the shortest and longest packets |
| [fails-a-test-breaks-a-require.cases.toml](fails-a-test-breaks-a-require.cases.toml) | fails | 3 | a value outside its range in a test: the require panics, the test fails |
| [fails-an-output-not-listed.cases.toml](fails-an-output-not-listed.cases.toml) | fails | 2 | a name the system doesn't list: `Unavailable`, exit code 1 |
| [fails-bad-sound.cases.toml](fails-bad-sound.cases.toml) | fails | 2 | `BadSound` passed on to main: exit code 1 |
| [fails-contracts-broken-while-running.cases.toml](fails-contracts-broken-while-running.cases.toml) | fails | 6 | a value outside its range worked out while running: a panic |
| [forms-device-calls-by-name.cases.toml](forms-device-calls-by-name.cases.toml) | forms | 8 | arguments passed by name (only checked: it would play sound) |
| [forms-named-arguments.cases.toml](forms-named-arguments.cases.toml) | forms | 4 | arguments passed by name |
| [inputs-device-values-from-elsewhere.cases.toml](inputs-device-values-from-elsewhere.cases.toml) | inputs | 6 | arguments from variables, expressions and calls (only checked: it would play sound) |
| [inputs-values-from-elsewhere.cases.toml](inputs-values-from-elsewhere.cases.toml) | inputs | 4 | arguments from variables, expressions and calls |
| [misuse-needs-a-capability.cases.toml](misuse-needs-a-capability.cases.toml) | misuse | 5 | called where its capability isn't listed |
| [misuse-wrong-arguments.cases.toml](misuse-wrong-arguments.cases.toml) | misuse | 16 | arguments missing, extra or of the wrong type |
| [mix-device-calls.cases.toml](mix-device-calls.cases.toml) | mix | 9 | with unions, `match`, optionals and `catch` (only checked: it would play sound) |
| [mix-device-lists.cases.toml](mix-device-lists.cases.toml) | mix | 2 | with `if let`, dicts and `match` |
| [mix-with-other-features.cases.toml](mix-with-other-features.cases.toml) | mix | 5 | with records, unions, optionals, errors and loops |
| [nest-device-calls.cases.toml](nest-device-calls.cases.toml) | nest | 4 | inside another expression (only checked: it would play sound) |
| [nest-device-lists.cases.toml](nest-device-lists.cases.toml) | nest | 2 | inside another expression |
| [nest-inside-expressions.cases.toml](nest-inside-expressions.cases.toml) | nest | 4 | inside another expression |
| [places-device-calls.cases.toml](places-device-calls.cases.toml) | places | 9 | in a function, a loop, a `match` arm and a task (only checked: it would play sound) |
| [places-device-lists.cases.toml](places-device-lists.cases.toml) | places | 3 | in a function, a lambda and a task |
| [places-where-it-may-appear.cases.toml](places-where-it-may-appear.cases.toml) | places | 8 | in a module constant, a lambda, a loop, a `match` arm and a task |
| [stages-known-while-compiling.cases.toml](stages-known-while-compiling.cases.toml) | stages | 8 | a value written in the code outside its range: refused while compiling |
| [types-device-lists.cases.toml](types-device-lists.cases.toml) | types | 2 | a list of `SoundDevice` |
| [types-device-types.cases.toml](types-device-types.cases.toml) | types | 8 | the types it takes and gives, written out (only checked: it would play sound) |
| [types-each-type.cases.toml](types-each-type.cases.toml) | types | 4 | the types it takes and gives, written out |
