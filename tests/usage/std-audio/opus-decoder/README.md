# std.audio.opus_decoder

`audio.opus_decoder() -> OpusDecoder` makes a decoder for packets from any Opus encoder, made at 48,000 frames a second. `dec.decode(packet) -> Sound ! AudioError` gives the sound in `packet`, with the packet's channels; an empty packet stands for a lost one, and gives the decoder's guess, as long as the packet before it. Bytes that aren't an Opus packet are `BadSound`. It needs no capability. Spec [14.27](../../../../docs/spec/14-standard-library/27-audio.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-lost-stereo-packet](basic-a-lost-stereo-packet.kav) | basic | positive | a stereo packet, then a lost one guessed |
| [conformance: opus-packets-are-data](../../../conformance/14-standard-library/opus-packets-are-data.kav) | basic | conformance | a mono packet and its guess: already a conformance test, linked, not copied |
| [conformance: bytes-that-are-not-an-opus-packet-are-bad-sound](../../../conformance/14-standard-library/bytes-that-are-not-an-opus-packet-are-bad-sound.kav) | fails | conformance | bytes that aren't a packet |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments passed by name |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside another expression |
| [chain-results-feed-on.cases.toml](../chain-results-feed-on.cases.toml) | chain | positive, 1 row | its result feeds the next call |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 1 row | in a module constant, a lambda, a loop, a `match` arm and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with records, unions, optionals, errors and loops |
| [edges-limits.cases.toml](../edges-limits.cases.toml) | edges | positive, 1 row | the smallest and largest rates and channels, no samples, the shortest and longest packets |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [fails-bad-sound.cases.toml](../fails-bad-sound.cases.toml) | fails | failure, 1 row | `BadSound` passed on to main: exit code 1 |
| [recipes-a-listener-hides-a-lost-packet](recipes-a-listener-hides-a-lost-packet.kav) | recipes | positive | a listener decodes the packets that came in order, with the decoder's guess in place of one that never came, so the sound keeps its length |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | stages | | no contract: `opus_decoder` takes nothing, and a bad packet is an error value found only while running |
