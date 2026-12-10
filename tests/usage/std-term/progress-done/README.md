# std.term.Progress.done

`bar.done()` says the bar's job is over: the bar is drawn full, and its line ends ([spec 14.13](../../../../docs/spec/14-standard-library/13-term.md#progress-bars)). The bar is drawn only when output is a terminal, and a bar with a total of 0 prints nothing at all. Usage cases run with their output captured, so `done` prints nothing and only the program's own lines show.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-finish-a-bar](basic-finish-a-bar.kav) | basic | positive | a bar stepped to its end, then ended |
| n/a | forms | | one form, a method with no argument |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs, types | | it takes no argument and gives nothing |
| n/a | nest | | it gives nothing to use inside an expression |
| [../progress/chain-steps-then-done](../progress/chain-steps-then-done.kav) | chain | positive | it ends a chain: `term.progress(…).step(…).step(…).done()` |
| [places-in-a-helper](places-in-a-helper.kav) | places | positive | in a helper given the bar |
| [places-in-an-if-branch](places-in-an-if-branch.kav) | places | positive | in each branch of an `if` |
| [mix-done-before-a-failure](mix-done-before-a-failure.kav) | mix | positive | before `fail`, in a function whose caller catches the error and goes on |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | a bar never stepped, one only part done, a total of 0 |
| not written | edges | | `done` called twice on one bar: the spec doesn't say what it does |
| [misuse-an-argument](misuse-an-argument.kav) | misuse | negative | an argument given |
| [misuse-its-value-used](misuse-its-value-used.kav) | misuse | negative | its value kept, where it gives none |
| n/a | fails | | it has no `require` and never fails (14.13) |
| [recipes-close-the-bar-when-a-row-is-bad](recipes-close-the-bar-when-a-row-is-bad.kav) | recipes | positive | an import that stops at a bad row still ends its bar |
| [recipes-one-bar-per-phase](recipes-one-bar-per-phase.kav) | recipes | positive | two phases, each with its own bar |
| n/a | stages | | the runner's output is never a terminal, so at every stage `done` prints nothing; it has no contract (14.13) |
