# std.time.sleep_ms

`time.sleep_ms(ms)` waits `ms` milliseconds. Waiting needs `Clock` (8.1), which `main` has. While a task sleeps, other tasks take their turns, and sleeping tasks wake in the order their sleeps end; sleeps that end together, in the order they began (9.7). Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md), [9.7](../../../../docs/spec/09-concurrency/07-taking-turns.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-waits-at-least](basic-waits-at-least.kav) | basic | positive | a wait never shorter than asked, as `monotonic_ms` measures it |
| [forms-named-argument](forms-named-argument.kav) | forms | positive | `ms:` by name |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | a literal, a variable, a module constant, an expression, zero |
| n/a | types | | it takes an `Int` of milliseconds and gives nothing; it has no type parameter |
| n/a | nest, chain | | it gives nothing to use inside an expression or to chain |
| [places-in-a-helper](places-in-a-helper.kav) | places | positive | a `pub` helper with `uses Clock` |
| [places-in-a-spawned-task](places-in-a-spawned-task.kav) | places | positive | the call a spawned task makes |
| [mix-two-tasks-wake-in-order](mix-two-tasks-wake-in-order.kav) | mix | positive | spec 9.7's example: the shorter sleep prints first |
| [mix-sleeps-end-in-time-order.cases.toml](mix-sleeps-end-in-time-order.cases.toml) | mix | positive, 4 rows | three tasks print as their sleeps end; ties keep the order they began in |
| [edges-zero](edges-zero.kav) | edges | positive | a sleep of 0 ms |
| [misuse-a-duration](misuse-a-duration.kav) | misuse | negative | a `Duration` given, which `time.sleep` takes |
| [misuse-pub-without-uses-clock](misuse-pub-without-uses-clock.kav) | misuse | negative | a `pub` function that sleeps with no `uses` clause |
| n/a | fails | | it never fails (14.4) |
| [recipes-retry-until-ready](recipes-retry-until-ready.kav) | recipes | positive | poll a status with a short pause between tries |
| [recipes-a-status-line-per-step](recipes-a-status-line-per-step.kav) | recipes | positive | a pause between status lines |
| [recipes-pace-three-requests](recipes-pace-three-requests.kav) | recipes | positive | requests paced 5 ms apart |
| [stages-check-needs-no-clock](stages-check-needs-no-clock.kav) | stages | positive | `kavach check` waits for nothing, even for an hour's sleep |

Not written: a negative `ms` (14.4 doesn't say what it does), and `sleep_ms` on a frozen clock: 14.4 and 11.5 say `sleep`, `sleep_ns` and the rounds of `every` move a frozen clock on, and don't name `sleep_ms`. `sleep_ms` in timeouts and cancelling is in [syntax/timeout](../../syntax/timeout/README.md) and [task/cancel](../../task/cancel/README.md).
