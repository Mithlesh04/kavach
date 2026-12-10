# std.process.run

`process.run(program, args, folder: "", env: {:}) -> Finished ! ProcessError` runs `program` to its end and gives `Finished(code:, out:, err:, cpu_ms:, peak_bytes:)`. `args` is a list, never passed through a shell. It needs `Process`, or `Process("name")` for one program ([spec 14.23](../../../../docs/spec/14-standard-library/23-process.md)). The cases run only `git`, as the conformance tests do.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-version-check](basic-version-check.kav) | basic | positive | the exit code, under `uses Process("git")` |
| [conformance: process-run-captures-out-err-and-code](../../../conformance/14-standard-library/process-run-captures-out-err-and-code.kav) | basic | positive | `out`, `err` and `code` |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `run` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | arguments as a literal, an expression, a call; the program from a call; `folder` and `env` given |
| [conformance: process-runs-in-the-folder-given](../../../conformance/14-standard-library/process-runs-in-the-folder-given.kav) | inputs | positive | `folder` |
| [conformance: process-env-adds-variables](../../../conformance/14-standard-library/process-env-adds-variables.kav) | inputs | positive | `env` |
| n/a | types | | it takes a `String`, a `[String]`, a `String` and a `{String: String}`; it has no type parameter |
| [nest-output-ends-each-line](nest-output-ends-each-line.kav) | nest | positive | `out` ends in a line break |
| [chain-out-is-not-empty](chain-out-is-not-empty.kav) | chain | positive | `out.trim().is_empty()` |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | the call a spawned task makes: row `run` |
| [mix-match-on-the-code.cases.toml](../mix-match-on-the-code.cases.toml) | mix | positive, 1 row | a `for` loop and a `match` on the code: row `run` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | an argument with a space, Devanagari, `;`, `$`, a quote |
| [edges-nothing-printed](edges-nothing-printed.kav) | edges | positive | empty `out` |
| [misuse-args-are-a-list](misuse-args-are-a-list.kav) | misuse | negative | one text in place of the list |
| [conformance: process-needs-process](../../../conformance/14-standard-library/process-needs-process.kav) | misuse | negative | it needs `uses Process` |
| [fails-a-path-is-not-the-name](fails-a-path-is-not-the-name.kav) | fails | failure | `./git` under `Process("git")` is `Denied` |
| [conformance: process-a-missing-path-is-not-found](../../../conformance/14-standard-library/process-a-missing-path-is-not-found.kav) | fails | failure | `NotFound(program)` |
| [conformance: process-names-narrow-the-programs](../../../conformance/14-standard-library/process-names-narrow-the-programs.kav) | fails | failure | another name is `Denied` |
| [recipes-has-the-file-changed](recipes-has-the-file-changed.kav) | recipes | positive | compare a file's object id with the known one |
| [recipes-check-branch-names](recipes-check-branch-names.kav) | recipes | positive | valid branch names by `git check-ref-format`'s exit code |
| [recipes-short-ids-of-a-report](recipes-short-ids-of-a-report.kav) | recipes | positive | short ids, `none` when git fails for a missing file |
| [stages-generated-tests-skip-process](stages-generated-tests-skip-process.kav) | stages | positive | Process has no fake yet, so kavach test makes no generated cases for a function that uses it: its ensure, which no result meets, is never tried, and the run passes. |
| [stages-test-needs-process.cases.toml](../stages-test-needs-process.cases.toml), row `std.process.run` | stages | negative | `main` has every capability; a `test` block without `uses Process` is refused at check |
