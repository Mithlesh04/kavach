# assert

`assert condition` panics when the condition is false. A comparison (`==`, `!=`, `<`, `>`, `<=`, `>=`) shows both sides, each worked out once: `assertion failed: total == 10 (left: 9, right: 10)`. Other conditions show their text. Spec [11.8](../../../../docs/spec/11-testing.md#118-hand-written-tests).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-holds](basic-holds.kav) | basic | positive | an assert that holds |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 6 rows | each comparison shows both sides |
| [forms-a-condition-that-is-no-comparison](forms-a-condition-that-is-no-comparison.kav) | forms | failure | a condition that is no comparison shows its text |
| [places-in-a-loop](places-in-a-loop.kav) | places | failure | the first false round stops the program |
| [mix-each-side-worked-out-once](mix-each-side-worked-out-once.kav) | mix | failure | a call on one side runs once |
| [misuse-not-a-condition](misuse-not-a-condition.kav) | misuse | negative | an assert on a number |
| [recipes-check-rows-before-using-them](recipes-check-rows-before-using-them.kav) | recipes | positive | a script checks its rows before it works out an average |
| [../test/basic-assert-in-a-test](../test/basic-assert-in-a-test.kav) | places | positive | an assert in a test block |
| [a-failing-assert-shows-both-sides](../../../conformance/11-testing/a-failing-assert-shows-both-sides.kav) | fails | conformance | `==` shows both sides |
| n/a | layout | | made by the tool from other cases |
| n/a | stages | | a false `assert` is a panic, found while running or by `kavach test` as [panic's stages case](../panic/stages-test-finds-the-panic.kav) shows; the spec makes no `assert` a compile error |
