# std.app.keep_awake

`app.keep_awake(on: Bool)` asks the system not to dim or turn off the screen, or put the machine to sleep, until `keep_awake(false)` or the program's end. The last call wins: calls are not counted. It gives nothing and never fails. It needs `Window`. Under `kavach test` it does nothing. Spec [14.30](../../../../docs/spec/14-standard-library/30-app.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-awake-while-slides-show](basic-awake-while-slides-show.kav) | basic | positive | on before the slides, off after |
| [conformance: app-keep-awake-does-nothing-under-test](../../../conformance/14-standard-library/app-keep-awake-does-nothing-under-test.kav) | basic | conformance | many calls, the last wins: already a conformance test, linked, not copied |
| [conformance: app-keep-awake-needs-window](../../../conformance/14-standard-library/app-keep-awake-needs-window.kav) | misuse | conformance | without `uses Window` |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 2 rows | in a function, a lambda, a loop, a `match` arm and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with files, dicts, records, optionals, `catch` and loops |
| [edges-limits.cases.toml](../edges-limits.cases.toml) | edges | positive, 1 row | Unicode and one-letter names, the ends of each limit, nothing scripted |
| [misuse-wrong-arguments-or-capability.cases.toml](../misuse-wrong-arguments-or-capability.cases.toml) | misuse | negative, 2 rows | arguments of the wrong type or number, a missing capability, or a secret printed |
| [recipes-a-video-player](recipes-a-video-player.kav) | recipes | positive | a video player keeps the screen awake while a video plays and lets it sleep when paused; under the fake window both calls do nothing |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | stages | | no contract on a value: every mistake is an error value (`AppError.Unavailable`) found only while running, so a value known while compiling and one worked out while running give the same |
| n/a | nest, chain | | it gives nothing, so it is neither inside an expression nor has a result to chain from |
| n/a | forms | | its one parameter has no name in the spec, so there is one way to write it |
| n/a | fails | | it never fails: where the system can't keep the screen awake, it does nothing (14.30) |
