# test

`test "name" { … }`, at the start of a top-level line, is a hand-written test: a story across several calls. It lives beside the code or in `name.test.kav`, runs only under `kavach test`, and fails on a false `assert`, a failing `try`, a `fail` or a panic. It gets no capabilities unless given some with `uses`, and `with` gives a fake or an implementation of its own. Spec [11.8](../../../../docs/spec/11-testing/08-hand-written-tests.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-assert-in-a-test](basic-assert-in-a-test.kav) | basic | positive | a test block with an assert |
| [forms-several-tests-in-one-file](forms-several-tests-in-one-file.kav) | forms | positive | two test blocks beside the code, one with try |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | the name: words, one letter, digits and punctuation, Japanese, an emoji, a backslash |
| [types.matrix.toml](types.matrix.toml) | types | positive; matrix, each | a constant of every type from values.toml checked with `==` and `!=` |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 8 rows | asserts in a `for`, an `if`, a `match` arm; a `while`, a task, a lambda, a block, a `return` inside a test |
| [places-in-a-test-file](places-in-a-test-file.kav) | places | positive | tests in `main.test.kav` see private functions |
| [mix-a-fake-of-its-own](mix-a-fake-of-its-own.kav) | mix | positive | `with Payments = …` gives an implementation of its own |
| [mix-a-device-is-always-its-fake](mix-a-device-is-always-its-fake.kav) | mix | positive | a test given `Serial` always gets its fake, with no ports |
| [misuse-name-not-in-quotes](misuse-name-not-in-quotes.kav) | misuse | negative | a name that isn't quoted text |
| [misuse-inside-a-function](misuse-inside-a-function.kav) | misuse | negative | `test "…" { }` inside a function is no test block |
| [fails-a-false-assert](fails-a-false-assert.kav) | fails | failure | a false assert fails the test |
| [edges-test-as-an-ordinary-name](edges-test-as-an-ordinary-name.kav) | edges | positive | `test` as a function's name |
| [recipes-a-cart-story](recipes-a-cart-story.kav) | recipes | positive | a cart filled and emptied, checked after each step |
| [../try/fails-in-a-test-block](../try/fails-in-a-test-block.kav) | fails | failure | a failing try fails the test |
| [../panic/places-in-a-test-block](../panic/places-in-a-test-block.kav) | fails | failure | a panic fails the test |
| [a-test-that-returns-has-passed](../../../conformance/11-testing/a-test-that-returns-has-passed.kav) | forms | conformance | `return` ends a test that has passed |
| [a-test-may-ask-for-the-fake-disk](../../../conformance/11-testing/a-test-may-ask-for-the-fake-disk.kav) | forms | conformance | `uses Fs with Fs = fake` |
| [tests-use-nothing-unless-given](../../../conformance/11-testing/tests-use-nothing-unless-given.kav) | misuse | conformance | a capability not given |
| [only-window-and-system-fakes-take-arguments](../../../conformance/11-testing/only-window-and-system-fakes-take-arguments.kav) | misuse | conformance | arguments to a fake that takes none |
| [misuse-a-real-device](misuse-a-real-device.kav) | misuse | negative | `with Window = real` |
| [a-test-cancels-the-tasks-it-leaves](../../../conformance/11-testing/a-test-cancels-the-tasks-it-leaves.kav) | mix | conformance | tasks left running are cancelled |
| [stages-a-failing-test-runs-only-under-test](stages-a-failing-test-runs-only-under-test.kav) | stages | positive; failure under test | test blocks are left out of `kavach run`, so a false assert fails only under `kavach test` |
| n/a | layout | | made by the tool from other cases |
| n/a | chain | | a `test` block is a declaration at a file's top level and gives no value (11.8), so nothing chains on it |
