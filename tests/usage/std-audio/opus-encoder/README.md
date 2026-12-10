# std.audio.opus_encoder

`audio.opus_encoder(rate, channels) -> OpusEncoder` makes an Opus encoder tuned for speech, at `rate` frames a second (8,000, 12,000, 16,000, 24,000 or 48,000) with 1 or 2 `channels`; `enc.rate` and `enc.channels` say what it was made with. `enc.encode(samples) -> Bytes` gives one packet of 2.5, 5, 10, 20, 40 or 60 ms of samples. It needs no capability: a packet is data. Spec [14.27](../../../../docs/spec/14-standard-library/27-audio.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-narrowband-speech](basic-narrowband-speech.kav) | basic | positive | 20 ms at 16,000 a second, decoded at 48,000 |
| [conformance: opus-packets-are-data](../../../conformance/14-standard-library/opus-packets-are-data.kav) | basic | conformance | 10 ms at 48,000, no capability: already a conformance test, linked, not copied |
| [conformance: an-opus-encoder-takes-five-rates](../../../conformance/14-standard-library/an-opus-encoder-takes-five-rates.kav) | fails | conformance | a rate of 44,100 panics |
| [conformance: an-opus-packet-of-another-length-panics](../../../conformance/14-standard-library/an-opus-packet-of-another-length-panics.kav) | fails | conformance | 961 samples panic |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments passed by name |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside another expression |
| [chain-results-feed-on.cases.toml](../chain-results-feed-on.cases.toml) | chain | positive, 1 row | its result feeds the next call |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 2 rows | in a module constant, a lambda, a loop, a `match` arm and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with records, unions, optionals, errors and loops |
| [edges-limits.cases.toml](../edges-limits.cases.toml) | edges | positive, 3 rows | the smallest and largest rates and channels, no samples, the shortest and longest packets |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [fails-contracts-broken-while-running.cases.toml](../fails-contracts-broken-while-running.cases.toml) | fails | failure, 3 rows | a value outside its range worked out while running: a panic |
| [stages-known-while-compiling.cases.toml](../stages-known-while-compiling.cases.toml) | stages | negative, 1 row | a value written in the code outside its range: refused while compiling |
| [recipes-a-second-of-speech-as-packets](recipes-a-second-of-speech-as-packets.kav) | recipes | positive | a voice-chat sender cuts one second of mono speech at 48,000 a second into packets of 20 ms, one `encode` call each |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
