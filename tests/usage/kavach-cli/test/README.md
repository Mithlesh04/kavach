# kavach-cli/test

`kavach test`: replay found cases and save new ones in `tests/found/` ([11.4](../../../../docs/spec/11-testing/04-shrinking-and-found-cases.md)), run examples, generated tests and `test` blocks, for a project, one file, one function (`--fn`) or a workspace; `--seed`, `--deep` and `--env` ([10.5](../../../../docs/spec/10-modules-and-packages/05-command-line.md), [11.9](../../../../docs/spec/11-testing/09-running-tests.md)). Cases expect `test pass` or `test fail`, and a failed run exit code 1 (10.5). The report starts its generated tests with the seed line, `seed 4211` (11.9), but its counts have spacing the spec shows and doesn't fix, so no case compares the report's lines.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-examples-pass](basic-examples-pass.kav) | basic | positive | kavach test runs a function's example and generated tests, and passes when they hold. |
| [forms-env](forms-env.kav) | forms | positive | kavach test --env gives a test that uses Env the variable, as kavach run does. |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 4 rows | `src/main.kav`, `kv test`, `--seed 4211`, `--deep` |
| [forms-ask-in-test-block](forms-ask-in-test-block.kav) | forms | positive | ask in a test block gets a generated answer of its type, so the test runs with no model and no key. |
| [forms-keep-found-case](forms-keep-found-case.kav) | forms | positive | kavach test --keep turns a found case that passes now into an example on its function, saying what the call gives. |
| [inputs-one-file](inputs-one-file.kav) | inputs | positive | kavach test with a file in no project tests that one file. |
| [inputs-one-function](inputs-one-function.kav) | inputs | positive | kavach test file --fn name runs one function's examples and generated tests; the other function's wrong example isn't run. |
| [inputs-test-file-beside](inputs-test-file-beside.kav) | inputs | positive | kavach test runs the test blocks in orders.test.kav, beside the module they test. |
| [inputs-story-in-tests-folder](inputs-story-in-tests-folder.kav) | inputs | positive | A story across modules goes in tests/, and kavach test runs its test block with the rest. |
| [edges-nothing-written](edges-nothing-written.kav) | edges | positive | A project with no example, contract or test block still passes kavach test: generated tests find no panic. |
| [edges-main-not-called](edges-main-not-called.kav) | edges | positive | kavach test never calls main, so a main that would panic doesn't fail the run. |
| [edges-keep-still-failing](edges-keep-still-failing.kav) | edges | failure | A found case that still fails stays in tests/found/ under kavach test --keep, the function gets no example, and the run fails. |
| [edges-found-case-breaks-invariant](edges-found-case-breaks-invariant.kav) | edges | positive | A found case whose value breaks an invariant added after it was saved is taken out of its file; the other found case stays. |
| [misuse-unknown-option](misuse-unknown-option.kav) | misuse | failure | kavach test has no --fast; an option it doesn't take prints its usage with exit code 2. |
| [fails-example-wrong](fails-example-wrong.kav) | fails | failure | An example that doesn't hold fails the run, even when the generated cases pass. |
| [fails-generated-stack-overflow](fails-generated-stack-overflow.kav) | fails | failure | A generated case whose recursion runs out of stack is a failure, not too slow for the budget. |
| [fails-found-case-saved](fails-found-case-saved.kav) | fails | failure | A failing input is shrunk and saved in tests/found/, one file per module, as a call written the way Kavach writes values. |
| [fails-found-case-replayed](fails-found-case-replayed.kav) | fails | failure | Every run replays the found cases first, so a saved input the generated values may never reach again still fails the run. |
| [fails-story-in-tests-folder](fails-story-in-tests-folder.kav) | fails | failure | A test block in tests/ that fails fails the run, with exit code 1, so the folder is tested as the code beside it is. |
| [recipes-workspace](recipes-workspace.kav) | recipes | positive | kavach test at a workspace's root tests each member in the order members lists them, and passes when all pass. |
| [stages-contract-broken-by-generated-value](stages-contract-broken-by-generated-value.kav) | stages | failure | kavach run prints half(4) as 2, but kavach test finds an odd number that breaks the ensure, and fails. |
| n/a | forms | | `--changed`: it needs a git repository with uncommitted changes |
| n/a | forms | | `--suggest`: it asks an AI model |
| n/a | fails | | A file in no project saves no found case and prints it, `found case, not saved (no kavach.toml): …`, under its failure (11.4): the rest of the report has no fixed form, so the line can't be checked alone |
| n/a | misuse | | a `name.test.kav` with no `name.kav`: the spec doesn't say on which line the error goes |
| [chain-after-fix](chain-after-fix.kav) | chain | positive | kavach fix writes var as let, so kavach test after it compiles the program and its example passes. |
| [mix-path-dependency](mix-path-dependency.kav) | mix | positive | An example may call a path dependency's function; kavach test runs it, but none of the dependency's own tests. |
| [mix-env-option-and-a-real-environment](mix-env-option-and-a-real-environment.kav) | mix | positive | `--env` gives a test its variables and no other: what the machine sets stays out |
| [mix-env-option-and-a-tests-own-variables](mix-env-option-and-a-tests-own-variables.kav) | mix | positive | a variable the test sets wins over `--env`, which still gives the others |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
