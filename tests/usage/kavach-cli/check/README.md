# kavach-cli/check

`kavach check`: find every error and warning without running, in a project, one file or a workspace, and `--format json`, one line per message with its code ([10.5](../../../../docs/spec/10-modules-and-packages/05-command-line.md), [13.6](../../../../docs/spec/13-ai-tooling.md#136-errors-that-carry-their-fix), [10.14](../../../../docs/spec/10-modules-and-packages/14-workspaces.md)). A refused case marks each error's line with its code; the JSON line's `message` is wording, which may change, so no case compares the whole line.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-project](basic-project.kav) | basic | positive | kavach check with no file, inside a project, finds nothing wrong in correct code and ends with exit code 0. |
| [forms-format-json-error](forms-format-json-error.kav) | forms | negative | kavach check --format json gives one line per message, with the line and the code unknown-name for a misspelled name. |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 4 rows | `src/main.kav`, `kv check`, `--format json`, with and without a file |
| [inputs-error-in-module](inputs-error-in-module.kav) | inputs | negative | kavach check in a project checks every module main uses, and finds the error in one of them. |
| [inputs-one-file](inputs-one-file.kav) | inputs | negative | kavach check with a file in no project checks that file alone, and finds its error. |
| [edges-syntax-errors-only](edges-syntax-errors-only.kav) | edges | negative | A file with a syntax error gets only that error: the misspelled name after it isn't reported. |
| [edges-two-errors](edges-two-errors.kav) | edges | negative | kavach check reports every error it finds in one run, each on its own line. |
| [edges-warning-only](edges-warning-only.kav) | edges | warning | A variable never used is a warning, not an error, so kavach check passes and shows it. |
| [misuse-format-value](misuse-format-value.kav) | misuse | failure | --format takes json; another value is an argument kavach check doesn't take, so it prints its usage with exit code 2. |
| [recipes-workspace-member-error](recipes-workspace-member-error.kav) | recipes | negative | kavach check at a workspace's root checks every member, and fails when one member has an error. |
| [stages-index-known-past-end](stages-index-known-past-end.kav) | stages | negative | An index past the end of a list whose length is known is found by kavach check, before anything runs. |
| [stages-value-known-while-running](stages-value-known-while-running.kav) | stages | positive | A conversion whose value is known only while running passes kavach check; kavach run panics on 300 (run/stages-value-known-while-running). |
| n/a | edges | | an empty `src/main.kav`: the spec doesn't say whether an entry file with nothing in it is a program |
| [edges-a-program-with-its-packages-name](edges-a-program-with-its-packages-name.kav) | edges | positive | with no `src/lib.kav`, it may |
| [fails-errors-exit-code](fails-errors-exit-code.kav) | fails | failure | kavach check that finds an error in the code ends with exit code 1. |
| [misuse-missing-file](misuse-missing-file.kav) | misuse | failure | kavach check given a file that doesn't exist says so and ends with exit code 1. |
| [misuse-a-module-with-the-packages-name](misuse-a-module-with-the-packages-name.kav) | misuse | failure | beside a `src/lib.kav` |
| [chain-after-fix](chain-after-fix.kav) | chain | positive | kavach fix writes var as let, so kavach check after it finds no error and ends with exit code 0. |
| [mix-dependency-warning-not-shown](mix-dependency-warning-not-shown.kav) | mix | positive | Warnings in a dependency's code are its authors' to fix, so kavach check shows none for an unused constant there, and the program runs. |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
