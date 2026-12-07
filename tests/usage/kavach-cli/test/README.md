# kavach-cli/test

`kavach test`: replay found cases, run examples, generated tests and `test` blocks, for a project, one file, one function (`--fn`) or a workspace; `--seed`, `--deep` and `--env` ([10.5](../../../../docs/spec/10-modules-and-packages/05-command-line.md), [11.9](../../../../docs/spec/11-testing.md#119-running-tests)). Cases expect `test pass` or `test fail`: the report's lines hold a seed and counts whose spacing the spec shows but doesn't fix, so no case compares them.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-examples-pass](basic-examples-pass.kav) | basic | positive | kavach test runs a function's example and generated tests, and passes when they hold. |
| [forms-env](forms-env.kav) | forms | positive | kavach test --env gives a test that uses Env the variable, as kavach run does. |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 4 rows | `src/main.kav`, `kv test`, `--seed 4211`, `--deep` |
| [inputs-one-file](inputs-one-file.kav) | inputs | positive | kavach test with a file in no project tests that one file. |
| [inputs-one-function](inputs-one-function.kav) | inputs | positive | kavach test file --fn name runs one function's examples and generated tests; the other function's wrong example isn't run. |
| [inputs-test-file-beside](inputs-test-file-beside.kav) | inputs | positive | kavach test runs the test blocks in orders.test.kav, beside the module they test. |
| [edges-nothing-written](edges-nothing-written.kav) | edges | positive | A project with no example, contract or test block still passes kavach test: generated tests find no panic. |
| [misuse-unknown-option](misuse-unknown-option.kav) | misuse | failure | kavach test has no --fast; an option it doesn't take prints its usage with exit code 2. |
| [fails-example-wrong](fails-example-wrong.kav) | fails | failure | An example that doesn't hold fails the run, even when the generated cases pass. |
| [recipes-workspace](recipes-workspace.kav) | recipes | positive | kavach test at a workspace's root tests each member in the order members lists them, and passes when all pass. |
| [stages-contract-broken-by-generated-value](stages-contract-broken-by-generated-value.kav) | stages | failure | kavach run prints half(4) as 2, but kavach test finds an odd number that breaks the ensure, and fails. |
| n/a | forms | | `--changed`: it needs a git repository with uncommitted changes |
| n/a | forms | | `--suggest`: it asks an AI model |
| n/a | misuse | | a `name.test.kav` with no `name.kav`: the spec doesn't say on which line the error goes |
