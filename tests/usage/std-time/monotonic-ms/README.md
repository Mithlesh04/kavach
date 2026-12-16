# std.time.monotonic_ms

`time.monotonic_ms() -> Int` gives milliseconds from a clock that never goes back, for measuring durations. Reading it needs no capability. Changing the machine's clock doesn't move it. On a frozen clock (`time.freeze`) it starts at 0 and counts only what the test slept. Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-never-goes-back](basic-never-goes-back.kav) | basic | positive | the second read is never below the first |
| n/a | forms, inputs | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | types | | it takes nothing and gives an `Int`; it has no type parameter |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | inside a subtraction in a template |
| [chain-elapsed-as-a-duration](chain-elapsed-as-a-duration.kav) | chain | positive | the gap made a `Duration` with `.ms` |
| [places-in-a-spawned-task](places-in-a-spawned-task.kav) | places | positive | a spawned task reads the clock around its own sleep |
| [mix-rounds-of-a-frozen-loop.cases.toml](mix-rounds-of-a-frozen-loop.cases.toml) | mix | positive, 2 rows | readings kept in a `for` loop, gaps from a lambda over a range |
| [edges-frozen-starts-at-zero](edges-frozen-starts-at-zero.kav) | edges | positive | starts at 0 and doesn't jump when frozen again |
| [misuse-not-a-duration](misuse-not-a-duration.kav) | misuse | negative | kept as a `Duration` |
| n/a | fails | | it never fails, and needs no capability (14.4) |
| [recipes-a-deadline-for-a-batch](recipes-a-deadline-for-a-batch.kav) | recipes | positive | a batch stops when its time budget is used |
| [recipes-the-slowest-step](recipes-the-slowest-step.kav) | recipes | positive | each step timed, the slowest named |
| [recipes-the-mean-of-three-runs](recipes-the-mean-of-three-runs.kav) | recipes | positive | the mean of three timed runs |
| [stages-a-test-counts-only-its-sleep](stages-a-test-counts-only-its-sleep.kav) | stages | positive | frozen: a minute's sleep reads as 60000 |
