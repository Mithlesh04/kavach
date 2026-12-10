# std.term.Progress.step

`bar.step(n) -> Progress` marks `n` more steps of the bar's job done and gives the bar back; the bar is drawn again only when its percentage changed. Steps past the total leave the bar full; a negative `n` breaks its `require` and panics ([spec 14.13](../../../../docs/spec/14-standard-library/13-term.md#progress-bars)). The bar is drawn only when output is a terminal. Usage cases run with their output captured, so `step` prints nothing and only the program's own lines show.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one-step-at-a-time](basic-one-step-at-a-time.kav) | basic | positive | two steps of one, each given back to the bar |
| n/a | forms | | one form, a method with one argument |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | the count as a literal, a call's result and an expression |
| n/a | types | | it takes an `Int` and gives a `Progress`; it has no type parameter. A `Float` count is [misuse-a-float-count](misuse-a-float-count.kav) |
| [nest-passed-to-a-helper](nest-passed-to-a-helper.kav) | nest | positive | the bar it gives passed straight to a helper |
| [chain-two-steps-in-one-line](chain-two-steps-in-one-line.kav) | chain | positive | `bar.step(1).step(3)` |
| [../progress/chain-steps-then-done](../progress/chain-steps-then-done.kav) | chain | positive | `term.progress(…).step(…).step(…).done()` |
| [places-in-a-match-arm](places-in-a-match-arm.kav) | places | positive | in the blocks of `match` arms |
| [places-in-a-spawned-task](places-in-a-spawned-task.kav) | places | positive | in a loop of a spawned task |
| [mix-steps-from-a-dict-with-a-default](mix-steps-from-a-dict-with-a-default.kav) | mix | positive | the count read from a dict with `??` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | 0 steps, exactly the total, past the total, a billion past it, a total of 0 |
| [misuse-a-float-count](misuse-a-float-count.kav) | misuse | negative | a `Float` count |
| [misuse-result-thrown-away](misuse-result-thrown-away.kav) | misuse | negative | the bar it gives left unused (3.7) |
| [fails-a-negative-count-worked-out](fails-a-negative-count-worked-out.kav) | fails | failure | a negative count worked out while running panics |
| [recipes-step-by-bytes](recipes-step-by-bytes.kav) | recipes | positive | a download stepped by each chunk's size |
| [recipes-skip-what-is-cached](recipes-skip-what-is-cached.kav) | recipes | positive | cached pages stepped over in one go |
| [stages-a-written-negative-count](stages-a-written-negative-count.kav) | stages | negative | a written negative count is a compile error (7.7); worked out, it panics (the `fails` case) |
