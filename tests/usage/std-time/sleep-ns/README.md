# std.time.sleep_ns

`time.sleep_ns(ns)` waits `ns` nanoseconds, as precisely as the machine can: the system sleeps until a millisecond before, and the program spins out the rest. It waits on `monotonic_ns`'s clock, so a wait it times is never short. On a frozen clock it moves the clock on by whole milliseconds, rounded up. Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-millisecond](basic-a-millisecond.kav) | basic | positive | a wait never shorter than asked |
| [forms-named-argument](forms-named-argument.kav) | forms | positive | `ns:` by name |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | a literal, a variable, a module constant, an expression |
| n/a | types | | it takes an `Int` of nanoseconds and gives nothing; it has no type parameter |
| n/a | nest, chain | | it gives nothing to use inside an expression or to chain |
| [places-in-a-spawned-task](places-in-a-spawned-task.kav) | places | positive | the call a spawned task makes |
| [mix-pace-three-frames](mix-pace-three-frames.kav) | mix | positive | three frames paced in a `for` loop |
| [mix-frames-in-a-budget-with-while-and-break.cases.toml](mix-frames-in-a-budget-with-while-and-break.cases.toml) | mix | positive, 4 rows | frames counted in a `while` loop until a budget, then `break`, on a frozen clock |
| [edges-zero-and-one](edges-zero-and-one.kav) | edges | positive | 0 and 1 nanosecond, frozen |
| [misuse-a-duration](misuse-a-duration.kav) | misuse | negative | a `Duration` given |
| n/a | fails | | it never fails (14.4) |
| [recipes-frame-pacing](recipes-frame-pacing.kav) | recipes | positive | a game loop sleeps out each frame's time |
| [recipes-sixty-frames-a-second-in-a-test](recipes-sixty-frames-a-second-in-a-test.kav) | recipes | positive | frame waits rounded up to whole ms on a frozen clock |
| [recipes-a-rate-limited-sender](recipes-a-rate-limited-sender.kav) | recipes | positive | waits between messages, not after the last |
| [stages-frozen-rounds-up](stages-frozen-rounds-up.kav) | stages | positive | frozen: 2.5 ms moves the clock 3 ms |
