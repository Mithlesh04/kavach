# std.time.monotonic_ns

`time.monotonic_ns() -> Int` gives nanoseconds from an unspecified start, from the clock that never jumps, for timing a frame or a piece of work. It never goes back, and needs no capability. On a frozen clock (`time.freeze`) it is `monotonic_ms` times 1,000,000. Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-never-goes-back](basic-never-goes-back.kav) | basic | positive | the second read is never below the first |
| n/a | forms, inputs | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | types | | it takes nothing and gives an `Int`; it has no type parameter |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | inside a subtraction in a template |
| [chain-to-milliseconds](chain-to-milliseconds.kav) | chain | positive | the time taken, in milliseconds, through `min` |
| [places-in-a-spawned-task](places-in-a-spawned-task.kav) | places | positive | the call a spawned task makes |
| [mix-time-each-round](mix-time-each-round.kav) | mix | positive | each round of a `for` loop timed |
| [mix-gaps-between-sleeps-on-a-frozen-clock.cases.toml](mix-gaps-between-sleeps-on-a-frozen-clock.cases.toml) | mix | positive, 3 rows | marks pushed after sleeps in a `for` loop, gaps from a lambda over a range, on a frozen clock |
| [edges-frozen-is-ms-times-a-million](edges-frozen-is-ms-times-a-million.kav) | edges | positive | frozen: `monotonic_ms` times 1,000,000, and no time passes |
| [misuse-not-a-duration](misuse-not-a-duration.kav) | misuse | negative | kept as a `Duration` |
| n/a | fails | | it never fails, and needs no capability (14.4) |
| [recipes-time-a-request](recipes-time-a-request.kav) | recipes | positive | each request timed against a budget |
| [recipes-time-a-step-in-a-test](recipes-time-a-step-in-a-test.kav) | recipes | positive | a step timed exactly on a frozen clock |
| [recipes-frame-times-in-a-test](recipes-frame-times-in-a-test.kav) | recipes | positive | five frames timed against a budget |
| [stages-a-test-counts-only-its-sleep](stages-a-test-counts-only-its-sleep.kav) | stages | positive | frozen: only the 2 ms slept count |
