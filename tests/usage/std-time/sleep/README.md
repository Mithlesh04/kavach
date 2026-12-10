# std.time.sleep

`time.sleep(d)` waits for the `Duration` `d` (`200.ms`, `2.seconds`, `1.days`). Waiting needs `Clock` (8.1), which `main` has. On a frozen clock (`time.freeze`, in a test) it waits for nothing and moves the clock on by `d` at once. Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-waits-a-duration](basic-waits-a-duration.kav) | basic | positive | a wait never shorter than asked, as `monotonic_ms` measures it |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 6 rows | each unit, `ms` to `days`, and `d:` by name, on a frozen clock |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 7 rows | a written duration, a variable, a module constant, a sum, a difference, a product, a function's result |
| n/a | types | | it takes one `Duration` and gives nothing; it has no type parameter |
| n/a | nest, chain | | it gives nothing to use inside an expression or to chain |
| [places-in-a-helper](places-in-a-helper.kav) | places | positive | a `pub` helper with `uses Clock` |
| [places-in-a-spawned-task](places-in-a-spawned-task.kav) | places | positive | a spawned task sleeps while `main` goes on |
| [mix-backoff-in-a-for-loop](mix-backoff-in-a-for-loop.kav) | mix | positive | a `for` loop backs off longer each round, on a frozen clock |
| [mix-a-match-picks-the-wait.cases.toml](mix-a-match-picks-the-wait.cases.toml) | mix | positive, 3 rows | a `match` on an enum gives the wait |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | `0.ms`, `1.ms`, 30 days and a year, on a frozen clock |
| [misuse-an-int](misuse-an-int.kav) | misuse | negative | a bare `Int` given |
| [misuse-pub-without-uses-clock](misuse-pub-without-uses-clock.kav) | misuse | negative | a `pub` function that sleeps with no `uses` clause |
| n/a | fails | | it never fails (14.4); a duration too large fails where it is made, in `Duration`'s own cases |
| [recipes-a-reminder-after-a-day](recipes-a-reminder-after-a-day.kav) | recipes | positive | daily nudges, checked on a frozen clock |
| [recipes-a-countdown](recipes-a-countdown.kav) | recipes | positive | a second at a time, on a frozen clock |
| [recipes-a-pause-between-batches](recipes-a-pause-between-batches.kav) | recipes | positive | a pause between batches, never before the first |
| [stages-a-month-in-no-time](stages-a-month-in-no-time.kav) | stages | positive | under `kavach test`, 30 days pass at once |

Not written: a negative duration (14.4 doesn't say what a sleep of one does). More frozen-clock uses are in [freeze](../freeze/README.md).
