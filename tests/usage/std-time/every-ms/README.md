# std.time.every_ms

`time.every_ms(ms)` is an interval: a `for` loop over it runs a round every `ms` milliseconds, counting `0, 1, 2, …`, until the loop ends with `break` or `return`. The first round starts `ms` after the loop begins. On a frozen clock (`time.freeze`) each round moves the clock on at once. Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-three-ticks](basic-three-ticks.kav) | basic | positive | ticks 0 to 2, then `break` |
| [forms-named-argument](forms-named-argument.kav) | forms | positive | `ms:` by name |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-a-constant-and-an-expression](inputs-a-constant-and-an-expression.kav) | inputs | positive | a module constant in an expression |
| n/a | types | | it takes an `Int` and gives an interval for a `for` loop; it has no type parameter |
| n/a | nest, chain | | an interval is read only by a `for` loop (14.4); it isn't used inside another expression or chained |
| [places-in-a-helper-that-returns](places-in-a-helper-that-returns.kav) | places | positive | in a helper that returns from the loop |
| [mix-a-heartbeat-in-a-task](mix-a-heartbeat-in-a-task.kav) | mix | positive | a heartbeat sent on a channel from a task |
| [mix-even-rounds-with-continue-on-a-frozen-clock.cases.toml](mix-even-rounds-with-continue-on-a-frozen-clock.cases.toml) | mix | positive, 3 rows | odd rounds skipped with `continue`, even ones kept with the time, then `break`, on a frozen clock |
| [edges-a-frozen-clock-moves-per-round](edges-a-frozen-clock-moves-per-round.kav) | edges | positive | frozen: three rounds of 1,000 ms are 3,000 ms |
| [misuse-a-duration](misuse-a-duration.kav) | misuse | negative | a `Duration` given |
| n/a | fails | | it never fails (14.4) |
| [recipes-poll-until-ready](recipes-poll-until-ready.kav) | recipes | positive | check until a job is ready |
| [recipes-a-heartbeat-in-a-test](recipes-a-heartbeat-in-a-test.kav) | recipes | positive | five heartbeats on a frozen clock |
| [recipes-drain-a-queue-each-round](recipes-drain-a-queue-each-round.kav) | recipes | positive | one job a round until the queue is empty |
| [stages-a-minute-in-no-time](stages-a-minute-in-no-time.kav) | stages | positive | frozen: three one-minute rounds at once |
