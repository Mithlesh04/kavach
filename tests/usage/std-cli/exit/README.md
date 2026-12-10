# std.cli.exit

`cli.exit(code)` ends the program at once with exit code `code`. It needs `Env`. See [spec 14.6](../../../../docs/spec/14-standard-library/06-io-and-cli.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-nothing-to-do](basic-nothing-to-do.kav) | basic | positive | end early with 0 |
| n/a | forms | | not required for a function |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | failure, 3 rows | the code as a literal, a variable and an expression (exit 3) |
| n/a | types | | takes one whole-number code and gives nothing; it has no type parameter |
| n/a | nest | | it gives no value to use inside an expression |
| n/a | chain | | it gives no value to chain |
| [places-in-a-match-arm](places-in-a-match-arm.kav) | places, mix | failure | inside a `match` arm, with `match` on the arguments' count: nothing after the match runs |
| [edges-zero-inside-a-loop](edges-zero-inside-a-loop.kav) | edges | positive | ends a loop part way |
| [edges-no-drop-runs](edges-no-drop-runs.kav) | edges | positive | no `drop` runs: a guard made before the exit never prints |
| [conformance: exit-ends-the-program-while-tasks-wait](../../../conformance/14-standard-library/exit-ends-the-program-while-tasks-wait.kav) | edges | failure | ends while a task waits |
| [misuse-code-as-text](misuse-code-as-text.kav) | misuse | negative | the code as text |
| [misuse-pub-fn-without-uses-env](misuse-pub-fn-without-uses-env.kav) | misuse | negative | a `pub fn` without `uses Env` |
| n/a | fails | | it can't fail: it ends the program with the code given; a non-zero code is its use, in inputs |
| [recipes-stop-without-a-name](recipes-stop-without-a-name.kav) | recipes | failure | the usage, then exit 2, when no name is given |
| [recipes-exit-code-counts-failures](recipes-exit-code-counts-failures.kav) | recipes | failure | the number of failed checks as the exit code |
| [recipes-stop-at-a-bad-line](recipes-stop-at-a-bad-line.kav) | recipes | failure | input read until a line that isn't a number, then exit 3 |
| [stages-test-needs-env.cases.toml](../stages-test-needs-env.cases.toml), row `std.cli.exit` | stages | negative | `main` has every capability; a `test` block without `uses Env` is refused at check |
