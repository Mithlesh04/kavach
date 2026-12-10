# std.audio.decode

`audio.decode(bytes) -> Sound ! AudioError` reads the sound in a WAV file's bytes (whole-number samples of 8, 16, 24 or 32 bits, or 32-bit floats) or an Ogg Vorbis file's, told apart by their first bytes. Bytes that aren't such a file are `BadSound`. Reading a sound needs no capability. Spec [14.27](../../../../docs/spec/14-standard-library/27-audio.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-wav-made-in-the-program](basic-wav-made-in-the-program.kav) | basic | positive | a 52-byte WAV file built from numbers |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments passed by name |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside another expression |
| [chain-results-feed-on.cases.toml](../chain-results-feed-on.cases.toml) | chain | positive, 1 row | its result feeds the next call |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 2 rows | in a module constant, a lambda, a loop, a `match` arm and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with records, unions, optionals, errors and loops |
| [edges-limits.cases.toml](../edges-limits.cases.toml) | edges | positive, 3 rows | the smallest and largest rates and channels, no samples, the shortest and longest packets |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [fails-bad-sound.cases.toml](../fails-bad-sound.cases.toml) | fails | failure, 1 row | `BadSound` passed on to main: exit code 1 |
| [recipes-a-timeline-shows-an-effects-length](recipes-a-timeline-shows-an-effects-length.kav) | recipes | positive | a game's sound editor decodes an effect and shows its length in milliseconds on its timeline |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | stages | | no contract on a value: bytes that aren't a sound file are an error value, found only while running |

Recording reaches the microphone, so no case records; the capabilities of playing and recording (`Audio`, `Microphone`) are checked in the conformance tests ([tests/conformance/14-standard-library](../../../conformance/14-standard-library/README.md)).
