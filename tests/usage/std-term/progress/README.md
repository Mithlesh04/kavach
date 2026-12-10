# std.term.progress

`term.progress(total: Int) -> Progress` gives a bar for a job of `total` steps, drawn at 0% ([spec 14.13](../../../../docs/spec/14-standard-library/13-term.md#progress-bars)). `bar.step(n) -> Progress` marks `n` more steps done and `bar.done()` draws it full and ends its line. The bar is drawn only when output is a terminal; otherwise these print nothing. Usage cases run with their output captured, so the bar prints nothing and only the program's own lines show. It needs `Console`, a default capability.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-bar-for-an-export](basic-bar-for-an-export.kav) | basic | positive | A bar made and finished prints nothing when output is not a terminal |
| [conformance: term-progress-draws-only-on-a-terminal](../../../conformance/14-standard-library/term-progress-draws-only-on-a-terminal.kav) | basic | positive | A bar stepped in a loop prints nothing into a pipe |
| n/a | forms, types | | One form; it takes an `Int` and gives a `Progress` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | The total as a literal, a list's length and an expression; steps of several at once |
| [nest-total-from-a-filter](nest-total-from-a-filter.kav) | nest | positive | The total worked out by a call inside the call |
| [chain-steps-then-done](chain-steps-then-done.kav) | chain | positive | `progress(…).step(…).step(…).done()` in one chain |
| n/a | places | | Covered by the `recipes` case, which steps the bar in a `for` loop |
| [mix-job-that-fails-midway](mix-job-that-fails-midway.kav) | mix | positive | stepped in a function that can fail; `catch` with `continue` in a `for` loop |
| [mix-optional-sizes-in-a-while](mix-optional-sizes-in-a-while.kav) | mix | positive | stepped in a `while` loop over a list of optionals read with `if let` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | One step of one, a million steps at once, and a total of 0, which prints nothing even on a terminal |
| [../progress-step/edges.cases.toml](../progress-step/edges.cases.toml) | edges | positive, 5 rows | Steps past the total leave the bar full (14.13): rows `past-the-total`, `far-past-the-total` |
| [misuse-const-bar](misuse-const-bar.kav) | misuse | negative | `step` gives a new bar, so a `const` bar can't take it |
| [misuse-step-without-count](misuse-step-without-count.kav) | misuse | negative | `step` needs how many steps were done |
| n/a | fails | | It never fails while running; the negative cases are `misuse` |
| [recipes-copy-files-with-a-bar](recipes-copy-files-with-a-bar.kav) | recipes | positive | A copy job steps the bar once per file and prints only its summary |
| [recipes-bar-while-writing-files](recipes-bar-while-writing-files.kav) | recipes | positive | An export steps the bar per file it writes |
| [recipes-nothing-to-do](recipes-nothing-to-do.kav) | recipes | positive | A job of 0 steps draws no bar at all |
| n/a | stages | | the runner's output is never a terminal, so at every stage the bar prints nothing (14.13) |
